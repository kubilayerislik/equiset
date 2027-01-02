//! Görev 20b: analiz, v0.4.0'ın İngilizce arayüzle yazdığı sonuç dosyasını okur (plan, Task 20,
//! "Atama sütunlarının çakışma eki" ve "Görev 20 kararları", "20b'ye ek"; proje sahibi, 1 Ocak
//! 2027).
//!
//! Fikstürler v0.4.0'ın koduyla (v0.4.0 etiketinden derlenen çekirdek) üretilmiş sabit
//! dosyalardır (`testdata/surumler/README.md`): aynı girdi (`v0.4.0-grup-group-girdi.xlsx`; "Grup"
//! ve "Group" sütunları var), aynı yapılandırma ve tohum; biri Türkçe, biri İngilizce arayüzle
//! (`config.dil`), her biri kendi dilinin varsayılan grup adlarıyla (Deney/Kontrol,
//! Treatment/Control). İngilizce dosyada sayfa adları "Assignment", "Parameters"; ek sütunlar
//! "Row number", "Group (assignment)" ("Group" girdide var), "Stratum", "Reason not assigned";
//! atanmayanlar "Not assigned", nedenleri "Missing data" (eksik veriden dışarıda kalan 2 kişi) ve
//! "Left out at random" (12 kişi); tabakalar "Small categories + North" ve "South".
//!
//! Beklenen: İngilizce dosyanın okunan içeriği, yeniden üretilen tasarımı ve analizi Türkçe
//! dosyanınkiyle aynıdır (analizde her hesap alanı bit düzeyinde); yalnızca dile bağlı adlar
//! (sayfa ve ek sütun adları, grup adları, `dil`) ve dosyanın SHA-256'sı farklıdır. Analiz sonuç
//! sütunlu sabit dosyalarla yapılır (`…-sonuclu.xlsx`; sütun testte yazılmaz). Analiz okuyucusu
//! Tabaka ve Atanmama nedeni hücrelerini okumaz; tabakalar yeniden üretilen plandan gelir. Bu
//! hücrelerin İngilizce değerleri ("Small categories + North", "Missing data", "Left out at
//! random") bu yüzden sonucu etkilemez; analizin aynı çıkması bunu sınar.
//!
//! Görev 20b'den önce (`39cdeae`) İngilizce dosya ilk adımda reddediliyordu:
//! `PARAMETRELER_OKUNAMADI`, “Parametreler” sayfası yok (kanıt: görev kaydı).

mod analiz_senaryolar;

use analiz_senaryolar::{istek, kitap_oku, kitap_yaz};
use calamine::Data;
use equiset_core::Grup;
use equiset_core::analiz::{
    Analiz, AnalizDosyasi, AnalizHatasi, BlokSonucu, analiz_dosyasi_oku, tasarim_kur,
};
use equiset_core::metin::Dil;
use equiset_core::tohum::tohum_metni;
use serde_json::Value;
use sha2::{Digest, Sha256};

const TR: &[u8] = include_bytes!("../../../testdata/surumler/v0.4.0-tr-grup-group-sonuc.xlsx");
const EN: &[u8] = include_bytes!("../../../testdata/surumler/v0.4.0-en-grup-group-sonuc.xlsx");
/// Aynı dosyalar, Atama sayfasının en sağında "Son test" sonuç sütunuyla (sabit dosyalar;
/// `testdata/surumler/README.md`).
const TR_SONUCLU: &[u8] =
    include_bytes!("../../../testdata/surumler/v0.4.0-tr-grup-group-sonuclu.xlsx");
const EN_SONUCLU: &[u8] =
    include_bytes!("../../../testdata/surumler/v0.4.0-en-grup-group-sonuclu.xlsx");
/// Grup adı "Not assigned" olmayan bir sürüm 2 (v0.3.1) dosyası: 10 Deney, 10 Kontrol, 5 "Atanmadı".
const V031: &[u8] = include_bytes!("../../../testdata/surumler/v0.3.1-ornek-kucuk-sonuc.xlsx");

/// Fikstürler sabittir (SHA-256'ları `testdata/surumler/README.md`'de).
#[test]
fn fiksturler_donmus() {
    let girdi: &[u8] = include_bytes!("../../../testdata/surumler/v0.4.0-grup-group-girdi.xlsx");
    for (bayt, beklenen) in [
        (
            girdi,
            "418709b8f29ef84eb85b2355d8033857b28a21afbfa4f4c9d7b60b71f97aa9e6",
        ),
        (
            TR,
            "577bebaef97603e5eb3ff649b969ea5f165376b82021e22bb4128b558dca9e4b",
        ),
        (
            EN,
            "a419f4ba68af7a61fde766701e2cc9d673ecf27d7ab57fa55d1b3aa749598021",
        ),
        (
            TR_SONUCLU,
            "febe95a8242d7efcea45c5f55885a4a735cfb82810d25e79a67912ff7d2d0bb3",
        ),
        (
            EN_SONUCLU,
            "5de83b196b05838fcd07d547b7e629618db7a92553724e3f4ece803b2ec37a6d",
        ),
    ] {
        let ozet: String = Sha256::digest(bayt)
            .iter()
            .map(|x| format!("{x:02x}"))
            .collect();
        assert_eq!(ozet, beklenen);
    }
}

fn oku(xlsx: &[u8]) -> AnalizDosyasi {
    analiz_dosyasi_oku(xlsx).unwrap_or_else(|e| panic!("{e:?}"))
}

fn say(d: &AnalizDosyasi) -> (usize, usize, usize) {
    let n = |g| d.gruplar.iter().filter(|&&x| x == g).count();
    (n(Grup::Deney), n(Grup::Kontrol), n(Grup::Atanmadi))
}

/// Türkçe dosya: 15 Deney, 15 Kontrol, 14 atanmayan (2 eksik veri, 12 rastgele).
#[test]
fn v040_turkce_okunur() {
    let d = oku(TR);
    assert_eq!(d.parametreler.bicim_surumu, 3);
    assert_eq!(d.parametreler.config.dil, Dil::Tr);
    assert_eq!(d.parametreler.atama_sutunlari.grup, "Grup (atama)");
    assert_eq!(say(&d), (15, 15, 14));
    assert_eq!(
        d.sayfa.headers,
        ["ID", "Age", "Sex", "Site", "Grup", "Group"]
    );
    assert!(d.adaylar.is_empty());
}

/// İngilizce dosya: sayfalar ve ek sütunlar İngilizce adlarıyla, "Not assigned" atanmamış
/// olarak tanınır.
#[test]
fn v040_ingilizce_okunur() {
    let d = oku(EN);
    assert_eq!(d.parametreler.bicim_surumu, 3);
    assert_eq!(d.parametreler.config.dil, Dil::En);
    assert_eq!(d.parametreler.atama_sutunlari.grup, "Group (assignment)");
    assert_eq!(
        d.parametreler.config.group_labels,
        ("Treatment".to_string(), "Control".to_string())
    );
    assert_eq!(say(&d), (15, 15, 14));
    assert_eq!(
        d.sayfa.headers,
        ["ID", "Age", "Sex", "Site", "Grup", "Group"]
    );
    assert!(d.adaylar.is_empty());
}

/// İki dosyanın okunan içeriği, dile bağlı adlar dışında aynıdır.
#[test]
fn v040_ingilizce_turkceyle_ayni_okunur() {
    let (tr, en) = (oku(TR), oku(EN));
    assert_eq!(en.sayfa, tr.sayfa, "özgün sütunlar");
    assert_eq!(en.gruplar, tr.gruplar, "gruplar");
    assert_eq!(en.kimlikler, tr.kimlikler, "kimlikler");
    assert_eq!(en.adaylar, tr.adaylar, "adaylar");
    assert_eq!(en.n_toplam, tr.n_toplam, "n_toplam");
    assert_eq!(en.atama_zamani, tr.atama_zamani, "atama zamanı");

    let (mut p_en, p_tr) = (en.parametreler.clone(), tr.parametreler.clone());
    assert_eq!(p_en.atama.m.to_bits(), p_tr.atama.m.to_bits(), "M");
    // Dile bağlı alanlar Türkçe dosyanınkilerle değiştirilince parametreler aynıdır.
    p_en.config.dil = p_tr.config.dil;
    p_en.config.group_labels = p_tr.config.group_labels.clone();
    p_en.sayfalar = p_tr.sayfalar.clone();
    p_en.atama_sutunlari = p_tr.atama_sutunlari.clone();
    p_en.atama_basliklari = p_tr.atama_basliklari.clone();
    assert_eq!(p_en, p_tr, "parametreler (dile bağlı alanlar dışında)");
}

/// Yeniden üretim iki dosyada da tutar; tasarım aynıdır (M, parmak izi, tabakalar, gözlenen
/// atama).
#[test]
fn v040_ingilizce_tasarimi_turkceyle_ayni() {
    let (tr, en) = (oku(TR), oku(EN));
    let t_tr = tasarim_kur(&tr).unwrap_or_else(|e| panic!("{e:?}"));
    let t_en = tasarim_kur(&en).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(
        t_en.sonuc.atama.m.to_bits(),
        en.parametreler.atama.m.to_bits()
    );
    assert_eq!(t_en.sonuc.atama.m.to_bits(), t_tr.sonuc.atama.m.to_bits());
    assert_eq!(t_en.parmak_izi, t_tr.parmak_izi, "parmak izi");
    assert_eq!(t_en.atanan, t_tr.atanan, "tabaka başına atananlar");
    assert_eq!(t_en.gozlenen_deney, t_tr.gozlenen_deney, "gözlenen atama");
    assert_eq!(t_en.satir_kisi, t_tr.satir_kisi, "satır → kişi");
    assert_eq!(t_en.sonuc.plan, t_tr.sonuc.plan, "tabaka planı");
}

/// Atama sayfasının Grup sütununda `eski` değerli ilk hücreyi `yeni` yapar (öbür sayfalar olduğu
/// gibi yeniden yazılır).
fn grup_degistir(xlsx: &[u8], eski: &str, yeni: &str) -> Vec<u8> {
    let p = oku(xlsx).parametreler;
    let atama = p
        .sayfalar
        .get(&equiset_core::io::sayfa::SayfaGorevi::Atama)
        .map_or("Atama", String::as_str)
        .to_string();
    let mut sayfalar = kitap_oku(xlsx);
    let izgara = &mut sayfalar.iter_mut().find(|(ad, _)| *ad == atama).unwrap().1;
    let j = izgara[0]
        .iter()
        .position(|h| *h == Data::String(p.atama_sutunlari.grup.clone()))
        .unwrap();
    let satir = izgara[1..]
        .iter_mut()
        .find(|s| s[j] == Data::String(eski.into()))
        .unwrap();
    satir[j] = Data::String(yeni.into());
    kitap_yaz(&sayfalar)
}

/// Sürüm 3'te atanmayanların hücresi dosyanın dilinden bağımsız olarak iki dilde tanınır: Türkçe
/// dosyada "Not assigned" yazan atanmamış satır da atanmamış sayılır ve atama aynı üretilir.
#[test]
fn surum3_atanmadi_iki_dilde_taninir() {
    let x = grup_degistir(TR, "Atanmadı", "Not assigned");
    let d = oku(&x);
    assert_eq!(say(&d), (15, 15, 14));
    assert_eq!(d.gruplar, oku(TR).gruplar);
    tasarim_kur(&d).unwrap_or_else(|e| panic!("{e:?}"));

    let x = grup_degistir(EN, "Not assigned", "Atanmadı");
    let d = oku(&x);
    assert_eq!(d.gruplar, oku(EN).gruplar);
    tasarim_kur(&d).unwrap_or_else(|e| panic!("{e:?}"));
}

/// Sürüm 1–2'de yalnızca "Atanmadı" tanınır (v0.3.1 "Not assigned"ı grup adı olarak kabul
/// ediyordu; Görev 19, 20a).
#[test]
fn surum2_not_assigned_atanmamis_sayilmaz() {
    assert_eq!(oku(V031).parametreler.bicim_surumu, 2);
    let x = grup_degistir(V031, "Atanmadı", "Not assigned");
    match analiz_dosyasi_oku(&x) {
        Err(e @ AnalizHatasi::AnalizYenidenUretilemedi { .. }) => {
            let neden = e.to_string();
            let neden = neden
                .strip_prefix("Dosya, kaydedilen tasarımla uyuşmuyor; atama yeniden üretilemiyor: ")
                .unwrap_or_else(|| panic!("{neden}"));
            assert!(
                neden.starts_with("Grup sütununda tanınmayan bir grup adı var")
                    && neden.ends_with("\u{201c}Not assigned\u{201d}"),
                "{neden}"
            );
        }
        diger => panic!("{diger:?}"),
    }
}

/// Yeniden üretimle uyuşmayan Grup hücresinin iletisi atanmayanları dosyanın dilindeki adla
/// yazar.
#[test]
fn grup_farki_iletisi_dosyanin_dilinde() {
    let x = grup_degistir(EN, "Treatment", "Not assigned");
    let d = oku(&x);
    assert_eq!(say(&d), (14, 15, 15));
    match tasarim_kur(&d) {
        Err(e @ AnalizHatasi::AnalizYenidenUretilemedi { .. }) => {
            let neden = e.to_string();
            assert!(
                neden.contains("dosyada \u{201c}Not assigned\u{201d}")
                    && neden.contains("yeniden üretimde \u{201c}Treatment\u{201d}"),
                "{neden}"
            )
        }
        diger => panic!("{:?}", diger.map(|_| ())),
    }
}

/// Ürün akışıyla analiz (ön çekim, 100 blok, `bitir`; B = 10 000); sonucun JSON'u.
fn analiz(girdi: &[u8]) -> Value {
    let mut a = Analiz::kur(girdi, istek()).unwrap_or_else(|e| panic!("{e}"));
    while !a.on_cekim().step(1_000).bitti {}
    let bloklar: Vec<BlokSonucu> = (0..100).map(|i| a.blok(i)).collect();
    let s = a.bitir(bloklar).unwrap_or_else(|e| panic!("{e}"));
    let mut sonuc = serde_json::to_value(&s).unwrap();
    sonuc["analiz_tohumu"] = Value::String(tohum_metni(s.analiz_tohumu));
    sonuc
}

/// İki JSON'un farklı yaprakları: (yol, Türkçe, İngilizce). Sayılar bit düzeyinde karşılaştırılır.
fn farklar(yol: &str, a: &Value, b: &Value, v: &mut Vec<(String, String, String)>) {
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => {
            let mut anahtarlar: Vec<&String> = x.keys().chain(y.keys()).collect();
            anahtarlar.sort();
            anahtarlar.dedup();
            for k in anahtarlar {
                let bos = Value::Null;
                farklar(
                    &format!("{yol}.{k}"),
                    x.get(k).unwrap_or(&bos),
                    y.get(k).unwrap_or(&bos),
                    v,
                );
            }
        }
        (Value::Array(x), Value::Array(y)) if x.len() == y.len() => {
            for (i, (p, q)) in x.iter().zip(y).enumerate() {
                farklar(&format!("{yol}[{i}]"), p, q, v);
            }
        }
        (Value::Number(x), Value::Number(y))
            if x.as_f64().map(f64::to_bits) == y.as_f64().map(f64::to_bits)
                && x.is_f64() == y.is_f64() => {}
        _ if a == b => {}
        _ => v.push((yol.to_string(), a.to_string(), b.to_string())),
    }
}

/// İngilizce dosyanın analizi Türkçe dosyanınkiyle hesaplanan her alanda bit düzeyinde aynıdır
/// (p, güven aralığı, g, τ, MC hatası, sayımlar, tabakalar, parmak izi, analiz tohumu …); yalnızca
/// dosyanın SHA-256'sı ve grup adları (Deney/Kontrol, Treatment/Control) farklıdır.
#[test]
fn v040_ingilizce_analizi_turkceyle_ayni() {
    let tr = analiz(TR_SONUCLU);
    let en = analiz(EN_SONUCLU);
    let mut v = Vec::new();
    farklar("", &tr, &en, &mut v);
    for (yol, a, b) in &v {
        eprintln!("fark: {yol}: TR {a} | EN {b}");
    }
    let yollar: Vec<&str> = v.iter().map(|(y, _, _)| y.as_str()).collect();
    assert_eq!(
        yollar,
        [
            ".dosya_sha256",
            ".grup_adlari.deney",
            ".grup_adlari.kontrol"
        ],
        "beklenmeyen farklar"
    );
    assert_eq!(en["grup_adlari"]["deney"], "Treatment");
    assert_eq!(en["grup_adlari"]["kontrol"], "Control");
    // Sayımlar: 14 atanmayan (2 eksik veri, 12 rastgele); ikisinin sonucu var.
    assert_eq!(tr["atanmayan_degerli"], 2);
    eprintln!(
        "p = {}, GA = {}, tabakalar = {}",
        en["etki"]["p"]["p"], en["etki"]["aralik"], en["tabakalar"]
    );
}
