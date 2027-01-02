//! Görev 20d: analiz metinlerinin dili (proje sahibi, 2 Ocak 2027; plan, Task 20, "20d kararları").
//!
//! - Analiz Excel'i indirme anındaki arayüz dilinde yazılır; tabaka etiketleri, işaretli
//!   seçenekler ve eksik göstergesi satırının adı ("Eksik: {başlık}" / "Missing: {başlık}", K7)
//!   sonuçta yapıdır, adları yazıcıda kurulur.
//! - İletiler arayüzün dilindedir; içlerindeki sayfa ve sütun adları dosyadaki adlardır (S2).
//! - Eksik Atama ve Parametreler sayfası yönlendirmedir (kesin metinler).
//! - Yeniden üretimde çekirdek hatası: "dosya değiştirilmiş görünüyor" (satır 12); ayrıntı
//!   yalnızca "Ayrıntı" / "Details" altında.
//!
//! Girdiler davranış sınadığı için test sırasında kurulur ya da sabit fikstürlerden türetilir.

mod analiz_senaryolar;

use analiz_senaryolar::{istek, kitap_oku, kitap_yaz};
use calamine::Data;
use equiset_core::analiz::{
    Analiz, AnalizHatasi, AnalizIstegi, AnalizSonucu, CalismaOlcumleri, Kimlik, OnCekimDurumu,
    OnCekimOzeti, SonucTuru, UretimNedeni, analiz_dosyasi_oku, analiz_yaz, sure_tahmini,
    tasarim_kur,
};
use equiset_core::balance::SatirTuru;
use equiset_core::io::sayfa::SayfaGorevi;
use equiset_core::{CoreError, Dil, TabakaEtiketi};

const TR: &[u8] = include_bytes!("../../../testdata/surumler/v0.4.0-tr-grup-group-sonuc.xlsx");
const EN: &[u8] = include_bytes!("../../../testdata/surumler/v0.4.0-en-grup-group-sonuc.xlsx");
const TR_SONUCLU: &[u8] =
    include_bytes!("../../../testdata/surumler/v0.4.0-tr-grup-group-sonuclu.xlsx");
const EN_SONUCLU: &[u8] =
    include_bytes!("../../../testdata/surumler/v0.4.0-en-grup-group-sonuclu.xlsx");

const OLCUM: CalismaOlcumleri = CalismaOlcumleri {
    zaman_unix_ms: 1_797_854_400_000,
    sure_sn: 1.5,
    on_cekim: OnCekimOzeti {
        deneme: 1_000,
        kabul: 100,
        kabul_orani: 0.1,
        farkli_atama: 97,
    },
};

const TURKCE_HARFLER: [char; 12] = ['ç', 'ğ', 'ı', 'ö', 'ş', 'ü', 'Ç', 'Ğ', 'İ', 'Ö', 'Ş', 'Ü'];

/// Hızlı analiz (B = 200; `Analiz::b_ile`).
fn analiz(xlsx: &[u8], ist: AnalizIstegi) -> AnalizSonucu {
    let mut a = Analiz::kur(xlsx, ist).unwrap_or_else(|e| panic!("{e}"));
    while !a.on_cekim().step(1_000).bitti {}
    a.b_ile(200).unwrap_or_else(|e| panic!("{e}"))
}

fn sayfa<'a>(kitap: &'a [(String, Vec<Vec<Data>>)], ad: &str) -> &'a Vec<Vec<Data>> {
    &kitap
        .iter()
        .find(|(a, _)| a == ad)
        .unwrap_or_else(|| panic!("{ad} sayfası yok"))
        .1
}

fn metin(d: &Data) -> Option<&str> {
    match d {
        Data::String(s) => Some(s),
        _ => None,
    }
}

/// Atama sayfasının adı (eşlemeden) ve ızgarası üzerinde değişiklik.
fn atama_degistir(xlsx: &[u8], f: impl FnOnce(&mut Vec<Vec<Data>>)) -> Vec<u8> {
    let p = analiz_dosyasi_oku(xlsx).unwrap().parametreler;
    let ad = p
        .sayfalar
        .get(&SayfaGorevi::Atama)
        .map_or("Atama", String::as_str)
        .to_string();
    let mut kitap = kitap_oku(xlsx);
    f(&mut kitap.iter_mut().find(|(a, _)| *a == ad).unwrap().1);
    kitap_yaz(&kitap)
}

// ---------------------------------------------------------------------------------------------
// Gösterge satırı (seçenek ii; K7).

/// Debug takımında hızlı: gösterge satırı analiz sonucunda yapıdır ("Yaş", `Gosterge`); Excel'de
/// Türkçe arayüzde "Eksik: Yaş", İngilizce arayüzde "Missing: Yaş" yazar.
#[test]
fn gosterge_satiri_iki_dilde() {
    let girdi = analiz_senaryolar::gosterge_dosyasi(Dil::Tr);
    let s = analiz(&girdi, istek());
    let d = s.analiz_ornegi_dengesi.as_ref().expect("denge verilmedi");
    let g: Vec<_> = d
        .satirlar
        .iter()
        .filter(|r| r.tur == SatirTuru::Gosterge)
        .collect();
    assert_eq!(g.len(), 1, "{:?}", d.satirlar);
    assert_eq!((g[0].degisken.as_str(), &g[0].duzey), ("Yaş", &None));
    for (dil, ad, sayfa_adi) in [
        (Dil::Tr, "Eksik: Yaş", "Analiz örneğinde denge"),
        (Dil::En, "Missing: Yaş", "Balance (analysis sample)"),
    ] {
        let kitap = kitap_oku(&analiz_yaz(&s, &OLCUM, dil).unwrap());
        let a_sutunu: Vec<&str> = sayfa(&kitap, sayfa_adi)
            .iter()
            .filter_map(|r| r.first().and_then(metin))
            .collect();
        assert!(a_sutunu.contains(&ad), "{dil:?}: {a_sutunu:?}");
        assert!(a_sutunu.contains(&"Yaş"), "{dil:?}: sayı satırı yok");
    }
}

// ---------------------------------------------------------------------------------------------
// Tabaka etiketleri ve işaretli seçenekler: yapı; ad indirme dilinde.

/// İngilizce dosyanın analizi: tabaka etiketleri yapıdır (Türkçe dosyanınkiyle aynı); Excel'de
/// arayüzün dilinde yazılır.
#[test]
fn tabaka_etiketleri_indirme_dilinde() {
    let (tr, en) = (analiz(TR_SONUCLU, istek()), analiz(EN_SONUCLU, istek()));
    let etiketler = |s: &AnalizSonucu| -> Vec<TabakaEtiketi> {
        s.tabakalar.iter().map(|t| t.etiket.clone()).collect()
    };
    assert_eq!(etiketler(&tr), etiketler(&en));
    assert!(
        etiketler(&en)
            .iter()
            .any(|e| matches!(e, TabakaEtiketi::KucukArti(_))),
        "{:?}",
        etiketler(&en)
    );
    for (s, dosya) in [(&tr, "TR"), (&en, "EN")] {
        for (dil, beklenen, sayfa_adi) in [
            (Dil::Tr, "Az kişili seçenekler + ", "Tabakalar"),
            (Dil::En, "Small categories + ", "Strata"),
        ] {
            let kitap = kitap_oku(&analiz_yaz(s, &OLCUM, dil).unwrap());
            let a: Vec<&str> = sayfa(&kitap, sayfa_adi)[1..]
                .iter()
                .filter_map(|r| r.first().and_then(metin))
                .collect();
            assert!(
                a.iter().any(|h| h.starts_with(beklenen)),
                "{dosya} dosya, {dil:?} arayüz: {a:?}"
            );
        }
    }
}

/// İngilizce arayüzde İngilizce dosyanın analiz Excel'i (gösterge senaryosunun İngilizce ikizi):
/// sayfa adları İngilizce; hiçbir hücrede Türkçe harf yok; gösterge satırı "Missing: Age".
#[test]
fn ingilizce_excel() {
    let girdi = analiz_senaryolar::gosterge_dosyasi(Dil::En);
    let s = analiz(
        &girdi,
        AnalizIstegi {
            sutun: "Post test".into(),
            ..istek()
        },
    );
    let kitap = kitap_oku(&analiz_yaz(&s, &OLCUM, Dil::En).unwrap());
    let a_sutunu: Vec<&str> = sayfa(&kitap, "Balance (analysis sample)")
        .iter()
        .filter_map(|r| r.first().and_then(metin))
        .collect();
    assert!(a_sutunu.contains(&"Missing: Age"), "{a_sutunu:?}");
    let adlar: Vec<&str> = kitap.iter().map(|(a, _)| a.as_str()).collect();
    assert_eq!(
        adlar,
        [
            "Summary",
            "Attrition",
            "Balance (analysis sample)",
            "Strata",
            "Randomization distribution",
            "Parameters"
        ]
    );
    for (ad, izgara) in &kitap {
        for h in izgara.iter().flatten().filter_map(metin) {
            assert!(
                !h.chars().any(|c| TURKCE_HARFLER.contains(&c)),
                "{ad}: Türkçe harfli hücre: {h}"
            );
        }
    }
    turkce_metin_yok(&kitap);
}

/// Bir metnin sözcükleri (harf dizileri, en az 4 harf).
fn sozcukler(s: &str) -> impl Iterator<Item = &str> {
    s.split(|c: char| !c.is_alphabetic())
        .filter(|w| w.chars().count() >= 4)
}

/// Türkçe metin kümesine özgü sözcükler: `metin::alanlar(&TR)`'nin bütün metinlerinin (kalıplar
/// örnek argümanlarıyla) sözcüklerinden İngilizce metin kümesinde de geçenler çıkarılır. Türkçe
/// harf aramasına dayanmaz: "Analiz", "Sonucu", "Tabaka", "Atanan", "Eksik" gibi ASCII Türkçe
/// sözcükler de kümededir (gözden geçirme M5, proje sahibi, 2 Ocak 2027).
fn turkceye_ozgu_sozcukler() -> std::collections::BTreeSet<String> {
    let en: std::collections::BTreeSet<String> =
        equiset_core::metin::alanlar(&equiset_core::metin::EN)
            .iter()
            .flat_map(|(_, m)| sozcukler(m).map(str::to_string).collect::<Vec<_>>())
            .collect();
    equiset_core::metin::alanlar(&equiset_core::metin::TR)
        .iter()
        .flat_map(|(_, m)| sozcukler(m).map(str::to_string).collect::<Vec<_>>())
        .filter(|w| !en.contains(w))
        .collect()
}

/// İngilizce analiz Excel'inin hiçbir hücresinde Türkçe metin kümesine özgü bir sözcük yoktur.
/// Hariç: Parametreler'in A sütunu (makine anahtarları, iki dilde aynı), analiz JSON'unun
/// parçaları (makine içindir, dilden bağımsız) ve `sonuc_turu`'nun makine değeri. Verinin kendi değerleri bu dosyada İngilizcedir; donmuş adlar da (Missing, Other, …)
/// İngilizce yazılmalıdır, bu yüzden hariç tutulmaz.
fn turkce_metin_yok(kitap: &[(String, Vec<Vec<Data>>)]) {
    let yasak = turkceye_ozgu_sozcukler();
    assert!(
        yasak.contains("Analiz") && yasak.contains("Tabaka"),
        "{yasak:?}"
    );
    let mut bulunan = Vec::new();
    for (ad, izgara) in kitap {
        for satir in izgara {
            let json = satir
                .first()
                .and_then(metin)
                .is_some_and(|a| a.starts_with("analiz_json_"));
            for (c, h) in satir.iter().enumerate() {
                let Some(h) = metin(h) else { continue };
                if ad == "Parameters"
                    && (c == 0 || (c == 2 && json) || h == "Sayi" || h == "EvetHayir")
                {
                    continue;
                }
                for w in sozcukler(h).filter(|w| yasak.contains(*w)) {
                    bulunan.push(format!("{ad}: {w} ({h})"));
                }
            }
        }
    }
    assert!(
        bulunan.is_empty(),
        "İngilizce Excel'de Türkçe sözcükler: {bulunan:#?}"
    );
}

/// Evet/hayır sonuçta güven aralığı verilmez: analiz sonucunda (`aralik` yok) ve iki dildeki
/// Excel'de (aralık satırında sayı yok, yerinde `aralik_ikili_yok`'un cümlesi; `aralik_varsayimi`
/// yazılmaz). Girdi `evet_hayir_en` altınınınki (proje sahibi, 2 Ocak 2027).
#[test]
fn evet_hayir_aralik_iki_dilde_yok() {
    let girdi =
        include_bytes!("../../../testdata/surumler/v0.4.0-en-tabakali-60-sonuclu-evet-hayir.xlsx");
    let s = analiz(
        girdi,
        AnalizIstegi {
            sutun: "Post test".into(),
            tur: SonucTuru::EvetHayir,
            ..istek()
        },
    );
    assert_eq!(s.etki.as_ref().expect("etki yok").aralik, None);
    for (dil, ozet) in [(Dil::En, "Summary"), (Dil::Tr, "Özet")] {
        let m = &dil.metinler().analiz.excel;
        let kitap = kitap_oku(&analiz_yaz(&s, &OLCUM, dil).unwrap());
        let izgara = sayfa(&kitap, ozet);
        let etiket = (m.aralik)(95);
        let satir = izgara
            .iter()
            .find(|r| r.first().and_then(metin) == Some(etiket.as_str()))
            .unwrap_or_else(|| panic!("{dil:?}: aralık satırı yok"));
        assert_eq!(
            satir.get(1).and_then(metin),
            Some(m.aralik_ikili_yok),
            "{dil:?}"
        );
        assert!(
            !satir
                .iter()
                .any(|h| matches!(h, Data::Float(_) | Data::Int(_))),
            "{dil:?}: aralık satırında sayı var: {satir:?}"
        );
        let metinler: Vec<&str> = izgara.iter().flatten().filter_map(metin).collect();
        assert!(!metinler.contains(&m.aralik_varsayimi), "{dil:?}");
    }
}

// ---------------------------------------------------------------------------------------------
// Eksik sayfalar (yönlendirme; kesin metinler).

#[test]
fn atama_sayfasi_yok() {
    for (bayt, ad) in [(TR, "Atama"), (EN, "Assignment")] {
        let mut kitap = kitap_oku(bayt);
        kitap.iter_mut().find(|(a, _)| a == ad).unwrap().0 = "Sayfa X".into();
        let e = analiz_dosyasi_oku(&kitap_yaz(&kitap)).unwrap_err();
        assert!(
            matches!(&e, AnalizHatasi::AnalizSayfaYok { sayfa } if sayfa == ad),
            "{e:?}"
        );
        assert_eq!(
            e.ileti(Dil::Tr),
            format!(
                "Bu dosyada \u{201c}{ad}\u{201d} sayfası bulunamadı. Analiz için Equiset'in yazdığı \
                 sonuç dosyasının değiştirilmemiş bir kopyasını kullanın: sonuç sütununu o kopyanın \
                 \u{201c}{ad}\u{201d} sayfasına ekleyin ve dosyayı yeniden seçin."
            )
        );
        assert_eq!(
            e.ileti(Dil::En),
            format!(
                "The sheet \u{201c}{ad}\u{201d} was not found in this file. For the analysis, use an \
                 unchanged copy of the result file that Equiset produced: add the outcome column to \
                 the \u{201c}{ad}\u{201d} sheet of that copy and choose the file again."
            )
        );
        assert_eq!(e.ayrinti_dilde(Dil::En), None);
    }
}

#[test]
fn parametreler_sayfasi_yok() {
    for (bayt, ad) in [(TR, "Parametreler"), (EN, "Parameters")] {
        let kitap: Vec<_> = kitap_oku(bayt)
            .into_iter()
            .filter(|(a, _)| a != ad)
            .collect();
        let e = analiz_dosyasi_oku(&kitap_yaz(&kitap)).unwrap_err();
        assert!(matches!(e, AnalizHatasi::AnalizParametrelerYok), "{e:?}");
        assert_eq!(
            e.ileti(Dil::Tr),
            "Bu dosyada Equiset'in Parametreler sayfası (\u{201c}Parametreler\u{201d} / \
             \u{201c}Parameters\u{201d}) bulunamadı. Analiz için Equiset'in yazdığı sonuç dosyasının \
             değiştirilmemiş bir kopyasını kullanın: sonuç sütununu o kopyaya ekleyin ve dosyayı \
             yeniden seçin."
        );
        assert_eq!(
            e.ileti(Dil::En),
            "Equiset's Parameters sheet (\u{201c}Parameters\u{201d} / \u{201c}Parametreler\u{201d}) \
             was not found in this file. For the analysis, use an unchanged copy of the result file \
             that Equiset produced: add the outcome column to that copy and choose the file again."
        );
    }
}

// ---------------------------------------------------------------------------------------------
// İletilerdeki adlar dosyadaki adlardır; ileti arayüzün dilinde.

/// `Satır no` bozulmuş İngilizce dosya.
#[test]
fn satir_no_iletisi_dosyanin_adlariyla() {
    let x = atama_degistir(EN, |izgara| {
        let j = izgara[0]
            .iter()
            .position(|h| metin(h) == Some("Row number"))
            .unwrap();
        izgara[3][j] = Data::String("x".into());
    });
    let e = analiz_dosyasi_oku(&x).unwrap_err();
    assert_eq!(
        e.ileti(Dil::En),
        "The \u{201c}Row number\u{201d} column on the Assignment sheet has been changed. It holds \
         each person's Excel row number in the original file; every value must be a distinct \
         positive whole number. Row 4: \u{201c}x\u{201d}, not a positive whole number."
    );
    assert_eq!(
        e.ileti(Dil::Tr),
        "Assignment sayfasındaki \u{201c}Row number\u{201d} sütunu değiştirilmiş. Bu sütun her \
         kişinin özgün dosyadaki Excel satır numarasını tutar; her değer birbirinden farklı bir \
         pozitif tam sayı olmalıdır. Satır 4: \u{201c}x\u{201d}, pozitif tam sayı değil."
    );
}

/// Tanınmayan grup adı ve sütun düzeni: gerçek sütun adları (çakışma ekiyle).
#[test]
fn grup_ve_sutun_iletileri_dosyanin_adlariyla() {
    for (bayt, grup, dil, beklenen) in [
        (
            EN,
            "Group (assignment)",
            Dil::En,
            "The file does not match the recorded design; the assignment cannot be reproduced: \
             The Group (assignment) column contains an unrecognized group name: row ",
        ),
        (
            TR,
            "Grup (atama)",
            Dil::Tr,
            "Dosya, kaydedilen tasarımla uyuşmuyor; atama yeniden üretilemiyor: Grup (atama) \
             sütununda tanınmayan bir grup adı var: satır ",
        ),
    ] {
        let x = atama_degistir(bayt, |izgara| {
            let j = izgara[0]
                .iter()
                .position(|h| metin(h) == Some(grup))
                .unwrap();
            izgara[2][j] = Data::String("Xyz".into());
        });
        let e = analiz_dosyasi_oku(&x).unwrap_err();
        let ileti = e.ileti(dil);
        assert!(
            ileti.starts_with(beklenen) && ileti.ends_with(", \u{201c}Xyz\u{201d}"),
            "{ileti}"
        );
    }
    // Sütun düzeni: son sütun silinmiş İngilizce dosya.
    let x = atama_degistir(EN, |izgara| {
        for s in izgara.iter_mut() {
            s.pop();
        }
    });
    let ileti = analiz_dosyasi_oku(&x).unwrap_err().ileti(Dil::En);
    assert!(
        ileti.starts_with(
            "The file does not match the recorded design; the assignment cannot be reproduced: \
             The columns of the Assignment sheet are not in the order Equiset wrote them: expected \
             \u{201c}Reason not assigned\u{201d}, found \u{201c}(no column)\u{201d}. Add the outcome \
             column at the far right, after the four columns Equiset added (Row number, Group \
             (assignment), Stratum, Reason not assigned)"
        ),
        "{ileti}"
    );
}

/// Mantıksal hücre ve `Satır N` arayüzün dilinde (hata listesi).
#[test]
fn mantiksal_hucre_ve_satir_no_dilde() {
    let girdi = analiz_senaryolar::ORNEK_KUCUK_V030_SONUCLU;
    let p = analiz_dosyasi_oku(girdi).unwrap().parametreler;
    let (deney, _) = p.config.group_labels.clone();
    let x = atama_degistir(girdi, |izgara| {
        let jg = izgara[0]
            .iter()
            .position(|h| metin(h) == Some("Grup"))
            .unwrap();
        let js = izgara[0].len() - 1;
        let satirlar: Vec<usize> = (1..izgara.len())
            .filter(|&i| metin(&izgara[i][jg]) == Some(deney.as_str()))
            .take(2)
            .collect();
        izgara[satirlar[0]][js] = Data::Bool(true);
        izgara[satirlar[1]][js] = Data::Bool(false);
    });
    let e = Analiz::kur(&x, istek()).err().expect("analiz durmalıydı");
    let (tr, en) = (e.ileti(Dil::Tr), e.ileti(Dil::En));
    assert!(matches!(e, AnalizHatasi::AnalizSayiDegil { .. }), "{e:?}");
    assert!(
        tr.contains(": \u{201c}DOĞRU\u{201d}") && tr.contains(": \u{201c}YANLIŞ\u{201d}"),
        "{tr}"
    );
    assert!(
        en.contains(": \u{201c}TRUE\u{201d}") && en.contains(": \u{201c}FALSE\u{201d}"),
        "{en}"
    );
    assert!(
        en.starts_with("The outcome column contains values that are not numbers."),
        "{en}"
    );
    // Kimliği olmayan kişi `Satır no` ile.
    assert_eq!(Kimlik::SatirNo(17).metin(Dil::Tr), "Satır 17");
    assert_eq!(Kimlik::SatirNo(17).metin(Dil::En), "Row 17");
    assert_eq!(
        Kimlik::Hucre(equiset_core::Cell::Bool(true)).metin(Dil::En),
        "TRUE"
    );
}

// ---------------------------------------------------------------------------------------------
// Satır 12: yeniden üretimde çekirdek hatası (yönlendirme; ayrıntı "Ayrıntı" altında).

#[test]
fn yeniden_uretimde_cekirdek_hatasi() {
    // ornek-kucuk (10/10, 25 satır): altı satır silinince 19 kişi kalır; 10 + 10 grup büyüklüğü
    // yeniden üretimde çekirdeğin hatasıdır. Satır sayısı azaldığı için son cümle eklenir.
    let girdi = analiz_senaryolar::ORNEK_KUCUK_V030_SONUCLU;
    let x = atama_degistir(girdi, |izgara| {
        izgara.truncate(izgara.len() - 6);
    });
    let e = tasarim_kur(&analiz_dosyasi_oku(&x).unwrap()).unwrap_err();
    assert!(
        matches!(
            &e,
            AnalizHatasi::AnalizYenidenUretilemedi {
                neden: UretimNedeni::Cekirdek(CoreError::GrupBuyukluguAsimi { .. }),
                satir_silmeyin: true,
                ..
            }
        ),
        "{e:?}"
    );
    assert_eq!(
        e.ileti(Dil::Tr),
        "Dosya, kaydedilen tasarımla uyuşmuyor; atama yeniden üretilemiyor: atamadan sonra \
         değiştirilmiş görünüyor. Analiz için Equiset'in yazdığı sonuç dosyasının değiştirilmemiş \
         bir kopyasını kullanın. Sonucu olmayan kişinin satırını silmeyin; sonuç hücresini boş \
         bırakın."
    );
    assert_eq!(
        e.ileti(Dil::En),
        "The file does not match the recorded design; the assignment cannot be reproduced: the file \
         appears to have been changed after Equiset created it. For the analysis, use an unchanged \
         copy of the result file that Equiset produced. Do not delete the row of a person without \
         an outcome; leave the outcome cell empty."
    );
    // Ayrıntı iletinin metninde değil; "Ayrıntı" / "Details" altında.
    let ayrinti = e.ayrinti_dilde(Dil::En).expect("ayrıntı yok");
    assert_eq!(ayrinti, "n_t: 10, n_c: 10, n: 19");
    assert!(!e.ileti(Dil::En).contains(&ayrinti));
}

// ---------------------------------------------------------------------------------------------
// Ayrıntılar iki dilde.

#[test]
fn parametreler_okunamadi_ayrintisi_iki_dilde() {
    let mut kitap = kitap_oku(TR);
    let izgara = &mut kitap
        .iter_mut()
        .find(|(a, _)| a == "Parametreler")
        .unwrap()
        .1;
    let satir = izgara
        .iter_mut()
        .find(|s| s.first().and_then(metin) == Some("arac_surumu"))
        .unwrap();
    satir[2] = Data::Float(4.0);
    let e = analiz_dosyasi_oku(&kitap_yaz(&kitap)).unwrap_err();
    let AnalizHatasi::Cekirdek(c @ CoreError::ParametrelerOkunamadi(_)) = &e else {
        panic!("{e:?}");
    };
    assert_eq!(c.ayrinti_dilde(Dil::Tr), "arac_surumu değeri metin değil");
    assert_eq!(
        c.ayrinti_dilde(Dil::En),
        "the arac_surumu value is not text"
    );
}

#[test]
fn ic_hata_ayrintisi_iki_dilde() {
    let d = OnCekimDurumu {
        deneme: 10,
        kabul: 5,
        bitti: true,
    };
    let e = sure_tahmini(&d, 1.0, 0).unwrap_err();
    assert!(matches!(e, AnalizHatasi::IcHata(_)), "{e:?}");
    assert_eq!(e.ileti(Dil::En), "Internal error");
    assert_eq!(
        e.ayrinti_dilde(Dil::En).as_deref(),
        Some("time estimate: worker count is 0")
    );
    assert_eq!(
        e.ayrinti_dilde(Dil::Tr).as_deref(),
        Some("süre tahmini: işçi sayısı 0")
    );
    assert_eq!(e.to_string(), "İç hata: süre tahmini: işçi sayısı 0");
}

/// Türkçe iletiler bugünkü metinlerle bayt bayt aynıdır: sonuç türü tanınmayan sütun (evet/hayır
/// iletisi) ve ön çekim.
#[test]
fn turkce_iletiler_aynen() {
    let girdi = analiz_senaryolar::ORNEK_KUCUK_V030_SONUCLU;
    let e = Analiz::kur(
        girdi,
        AnalizIstegi {
            tur: SonucTuru::EvetHayir,
            ..istek()
        },
    )
    .err()
    .expect("analiz durmalıydı");
    let ileti = e.ileti(Dil::Tr);
    assert!(
        ileti.starts_with(
            "Evet/hayır sonucu yalnızca 0 ve 1 olabilir; 1, olayın gerçekleştiğini gösterir. \
             Sütunu 0/1 olarak yeniden kodlayın. İkiden fazla seçenekli sonuç desteklenmez.\nK0"
        ),
        "{ileti}"
    );
    assert_eq!(
        AnalizHatasi::AnalizOnCekimKabulYok { deneme: 7 }.ileti(Dil::Tr),
        "Analiz yapılamıyor: ön çekimde, atamadaki denge eşiğini karşılayan hiçbir referans \
         ataması bulunamadı (7 deneme)."
    );
}
