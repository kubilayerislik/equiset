//! Sayfaları bulma (spec §4.2, §4.5): Parametreler içeriğinden, öteki sayfalar görevle
//! (eşleme → Türkçe varsayılan ad → İngilizce varsayılan ad). Sentetik veri.
#![allow(dead_code)]

mod senaryolar;

use calamine::{Data, Reader, Xlsx, open_workbook_from_rs};
use equiset_core::Role::{Categorical, Id, Numeric, Unused};
use equiset_core::io::sayfa::{SayfaBulunamadi, SayfaGorevi, parametreler_sayfasi, sayfa_bul};
use equiset_core::io::sonuc::{
    SAYFA_APA_EN, SAYFA_APA_TR, SAYFA_ATAMA, SAYFA_DENGE, SAYFA_PARAMETRELER, sonuc_yaz,
};
use equiset_core::metin::{EN, TR};
use equiset_core::{AcceptanceProb, parametreler_oku};
use rust_xlsxwriter::Workbook;
use senaryolar::{atayici, testdata, yapilandirma};
use std::collections::BTreeMap;
use std::io::Cursor;

const SURUMLER: [&str; 3] = [
    "surumler/v0.1.0-ornek-kucuk-sonuc.xlsx",
    "surumler/v0.2.0-ornek-kucuk-sonuc.xlsx",
    "surumler/v0.3.0-ornek-kucuk-sonuc.xlsx",
];

fn kitap(bayt: &[u8]) -> Xlsx<Cursor<Vec<u8>>> {
    open_workbook_from_rs(Cursor::new(bayt.to_vec())).unwrap()
}

/// Altın `ornek_kucuk` senaryosunun sonuç kitabı (tests/altin.rs ile aynı yapılandırma).
fn ornek_kucuk_xlsx() -> Vec<u8> {
    let b = testdata("ornek-kucuk.xlsx");
    let roller = [Id, Numeric, Categorical, Unused, Unused, Unused];
    let mut c = yapilandirma(&b, "Katılımcılar", &roller, 10, 10, 1);
    c.p_a = AcceptanceProb::P05;
    c.created_at_unix_ms = 1_700_000_000_000;
    sonuc_yaz(&atayici(&b, c).0).unwrap()
}

/// Kitabın bütün sayfalarını, hücre değerleriyle, `adlar`'daki adlarla yeniden yazar
/// (biçim kopyalanmaz; okuyucu yalnızca değerlere bakar).
fn yeniden_adlandir(bayt: &[u8], adlar: &BTreeMap<&str, &str>) -> Vec<u8> {
    veri_sayfasiyla(bayt, adlar, &[])
}

/// `yeniden_adlandir` gibi; kitabın başına, A sütununda `a_sutunu` değerleri olan bir
/// katılımcı veri sayfası ("Veri") ekler. `a_sutunu` boşsa sayfa eklenmez.
fn veri_sayfasiyla(bayt: &[u8], adlar: &BTreeMap<&str, &str>, a_sutunu: &[&str]) -> Vec<u8> {
    yeniden_yaz(bayt, adlar, a_sutunu, |_| false)
}

/// `veri_sayfasiyla` gibi; ayrıca Parametreler sayfasında A sütunu `sil`'e uyan satırları
/// yazmaz (satırın bütün hücreleriyle).
fn yeniden_yaz(
    bayt: &[u8],
    adlar: &BTreeMap<&str, &str>,
    a_sutunu: &[&str],
    sil: impl Fn(&str) -> bool,
) -> Vec<u8> {
    let mut kaynak = kitap(bayt);
    let mut wb = Workbook::new();
    if !a_sutunu.is_empty() {
        let ws = wb.add_worksheet();
        ws.set_name("Veri").unwrap();
        ws.write_string(0, 0, "Kod").unwrap();
        ws.write_string(0, 1, "Yaş").unwrap();
        for (i, a) in a_sutunu.iter().enumerate() {
            ws.write_string(i as u32 + 1, 0, *a).unwrap();
            ws.write_number(i as u32 + 1, 1, 20.0 + i as f64).unwrap();
        }
    }
    for ad in kaynak.sheet_names() {
        let aralik = kaynak.worksheet_range(&ad).unwrap();
        let ws = wb.add_worksheet();
        ws.set_name(adlar.get(ad.as_str()).copied().unwrap_or(&ad))
            .unwrap();
        for (satir, sutun, d) in aralik.used_cells() {
            let (bas_satir, bas_sutun) = aralik.start().unwrap();
            let (s, k) = (bas_satir + satir as u32, (bas_sutun + sutun as u32) as u16);
            if ad == SAYFA_PARAMETRELER
                && let Some(Data::String(a)) = aralik.get_value((s, 0))
                && sil(a)
            {
                continue;
            }
            match d {
                Data::String(m) => ws.write_string(s, k, m).map(|_| ()),
                Data::Float(f) => ws.write_number(s, k, *f).map(|_| ()),
                Data::Int(i) => ws.write_number(s, k, *i as f64).map(|_| ()),
                Data::Bool(b) => ws.write_boolean(s, k, *b).map(|_| ()),
                Data::Empty => Ok(()),
                d => ws.write_string(s, k, d.to_string()).map(|_| ()),
            }
            .unwrap();
        }
    }
    wb.save_to_buffer().unwrap()
}

fn ad_kitabi(adlar: &[&str]) -> Vec<u8> {
    let mut wb = Workbook::new();
    for ad in adlar {
        wb.add_worksheet().set_name(*ad).unwrap();
    }
    wb.save_to_buffer().unwrap()
}

#[test]
fn varsayilan_adlar_yazicinin_adlariyla_ayni() {
    let t = &TR.sayfa;
    assert_eq!(
        [t.atama, t.denge, t.parametreler, t.apa_tr, t.apa_en],
        [
            SAYFA_ATAMA,
            SAYFA_DENGE,
            SAYFA_PARAMETRELER,
            SAYFA_APA_TR,
            SAYFA_APA_EN
        ]
    );
    let e = &EN.sayfa;
    assert_eq!(
        [e.atama, e.denge, e.parametreler, e.apa_tr, e.apa_en],
        [
            "Assignment",
            "Balance report",
            "Parameters",
            "APA Tablo",
            "APA Table"
        ]
    );
}

#[test]
fn sayfa_gorevi_serde_bicimi() {
    let hepsi = [
        (SayfaGorevi::Atama, "atama"),
        (SayfaGorevi::Denge, "denge"),
        (SayfaGorevi::Parametreler, "parametreler"),
        (SayfaGorevi::ApaTr, "apa_tr"),
        (SayfaGorevi::ApaEn, "apa_en"),
    ];
    for (g, ad) in hepsi {
        assert_eq!(serde_json::to_string(&g).unwrap(), format!("\"{ad}\""));
        assert_eq!(
            serde_json::from_str::<SayfaGorevi>(&format!("\"{ad}\"")).unwrap(),
            g
        );
    }
}

#[test]
fn parametreler_icerikten() {
    // Yayımlanmış sürümlerin dosyaları: üçünde de Parametreler, A sütununda `bicim_surumu`
    // satırıyla bulunur.
    for ad in SURUMLER {
        let mut k = kitap(&testdata(ad));
        assert_eq!(
            parametreler_sayfasi(&mut k).unwrap(),
            "Parametreler",
            "{ad}"
        );
    }

    // Altın dosyanın Parametreler sayfası "Ayarlar" adına yeniden adlandırılmış kopyası.
    let ozgun = ornek_kucuk_xlsx();
    let kopya = yeniden_adlandir(&ozgun, &BTreeMap::from([(SAYFA_PARAMETRELER, "Ayarlar")]));
    let mut k = kitap(&kopya);
    assert!(!k.sheet_names().iter().any(|n| n == SAYFA_PARAMETRELER));
    assert_eq!(parametreler_sayfasi(&mut k).unwrap(), "Ayarlar");
    // Okuyucunun tamamı da adı değişmiş sayfayı okur.
    assert_eq!(
        parametreler_oku(&kopya).unwrap(),
        parametreler_oku(&ozgun).unwrap()
    );

    // Yalnızca adla değil içerikle: "Parametreler" adlı ama `bicim_surumu`'suz bir sayfa
    // atlanır, sonraki içerikli sayfa bulunur.
    let karisik = yeniden_adlandir(
        &ozgun,
        &BTreeMap::from([
            (SAYFA_ATAMA, "Parametreler"),
            (SAYFA_PARAMETRELER, "Ayarlar"),
        ]),
    );
    assert_eq!(
        parametreler_sayfasi(&mut kitap(&karisik)).unwrap(),
        "Ayarlar"
    );
}

/// Yayımlanmış sürümlerin Parametreler sayfalarında yapı denetiminin iki işareti de var:
/// A sütununda `bicim_surumu` ve `yapilandirma_json_` ile başlayan hücre.
#[test]
fn surumlerde_yapi_isaretleri_var() {
    for ad in SURUMLER {
        let mut k = kitap(&testdata(ad));
        let r = k.worksheet_range("Parametreler").unwrap();
        let a: Vec<String> = r.rows().map(|s| s[0].to_string()).collect();
        assert!(a.iter().any(|x| x == "bicim_surumu"), "{ad}");
        assert!(
            a.iter().any(|x| x.starts_with("yapilandirma_json_")),
            "{ad}"
        );
    }
}

/// Önce gelen bir veri sayfasındaki rastlantısal işaretler gerçek Parametreler'i gölgelemez.
#[test]
fn veri_sayfasi_parametreleri_golgelemez() {
    let ozgun = ornek_kucuk_xlsx();
    // (a) İlk sayfa katılımcı verisi; A sütununda iki işaret de değer olarak geçiyor.
    // Gerçek sayfa varsayılan adıyla sonra geliyor: o seçilir.
    let a = veri_sayfasiyla(
        &ozgun,
        &BTreeMap::new(),
        &["bicim_surumu", "yapilandirma_json_1", "K3"],
    );
    let mut k = kitap(&a);
    assert_eq!(k.sheet_names()[0], "Veri");
    assert_eq!(parametreler_sayfasi(&mut k).unwrap(), "Parametreler");
    assert_eq!(
        parametreler_oku(&a).unwrap(),
        parametreler_oku(&ozgun).unwrap()
    );
    // (b) Veri sayfasında yalnızca `bicim_surumu` (parça işareti yok); gerçek sayfanın adı
    // değişmiş: tarama veri sayfasını atlar, adı değişmiş gerçek sayfayı seçer.
    let b = veri_sayfasiyla(
        &ozgun,
        &BTreeMap::from([(SAYFA_PARAMETRELER, "Ayarlar")]),
        &["bicim_surumu", "K2"],
    );
    let mut k = kitap(&b);
    assert_eq!(k.sheet_names()[0], "Veri");
    assert_eq!(parametreler_sayfasi(&mut k).unwrap(), "Ayarlar");
    assert_eq!(
        parametreler_oku(&b).unwrap(),
        parametreler_oku(&ozgun).unwrap()
    );
    // Varsayılan adlı sayfa yapıya uymuyorsa (yalnızca `bicim_surumu`) atlanır.
    let c = veri_sayfasiyla(
        &ozgun,
        &BTreeMap::from([(SAYFA_PARAMETRELER, "Ayarlar")]),
        &["bicim_surumu"],
    );
    let c = yeniden_adlandir(&c, &BTreeMap::from([("Veri", "Parameters")]));
    assert_eq!(parametreler_sayfasi(&mut kitap(&c)).unwrap(), "Ayarlar");
}

/// Ayrıntı iki dilde (K4, kesin metin; proje sahibi 27 Aralık 2026): ölçütün iki işareti de
/// söylenir.
#[test]
fn parametreler_yok_ayrintisi_iki_dilde() {
    let e = parametreler_oku(&testdata("ornek-kucuk.xlsx")).unwrap_err();
    assert_eq!(
        e.ayrinti_dilde(equiset_core::Dil::Tr),
        "Equiset ayar sayfası bulunamadı: hiçbir sayfanın A sütununda hem bicim_surumu hem yapilandirma_json_… satırı yok (varsayılan adlar: \"Parametreler\" / \"Parameters\")"
    );
    assert_eq!(
        e.ayrinti_dilde(equiset_core::Dil::En),
        "No Equiset settings sheet was found: no sheet has both a bicim_surumu row and a yapilandirma_json_… row in column A (default names: \"Parameters\" / \"Parametreler\")"
    );
}

#[test]
fn parametreler_yok() {
    // Katılımcı dosyasında `bicim_surumu` satırı yok.
    let mut k = kitap(&testdata("ornek-kucuk.xlsx"));
    let e = parametreler_sayfasi(&mut k).unwrap_err();
    assert_eq!(e.kod(), "PARAMETRELER_OKUNAMADI");
    let m = e.to_string();
    assert!(
        m.contains("Parametreler") && m.contains("Parameters"),
        "ileti iki dildeki adı söylemeli: {m}"
    );
}

/// Birden çok uyan sayfa (proje sahibi, 25 Aralık 2026; spec §4.2): adı değiştirilmiş
/// Parametreler'in önünde iki işareti de taşıyan bir veri sayfası varsa dosya reddedilir;
/// ilk uyan sayfa seçilmez. Hata yönlendirme kodudur ve iki sayfanın adını taşır.
#[test]
fn birden_cok_uyan_sayfa_reddedilir() {
    let ozgun = ornek_kucuk_xlsx();
    let b = veri_sayfasiyla(
        &ozgun,
        &BTreeMap::from([(SAYFA_PARAMETRELER, "Ayarlar")]),
        &["bicim_surumu", "yapilandirma_json_1", "K3"],
    );
    let e = parametreler_sayfasi(&mut kitap(&b)).unwrap_err();
    assert_eq!(e.kod(), "PARAMETRELER_BIRDEN_COK");
    // K3: adlar ayrı `sayfalar` alanında; `denenen` boş.
    assert_eq!(e.alanlar().sayfalar, adlar(&["Veri", "Ayarlar"]));
    assert!(e.alanlar().denenen.is_empty());
    // Okuyucunun tamamı ve şablon okuyucu da aynı kodla reddeder (şablon okuyucu bu kodu
    // `SABLON_OKUNAMADI`'ya çevirmez: iki sayfanın adı kullanıcıya ulaşır).
    let e = parametreler_oku(&b).unwrap_err();
    assert_eq!(e.kod(), "PARAMETRELER_BIRDEN_COK");
    let e = equiset_core::sablon_oku(&b).unwrap_err();
    assert_eq!(e.kod(), "PARAMETRELER_BIRDEN_COK");
    assert_eq!(e.alanlar().sayfalar, adlar(&["Veri", "Ayarlar"]));
}

fn adlar(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| s.to_string()).collect()
}

/// Varsayılan adlı sayfa ölçütü sağlıyorsa tarama yapılmaz: aynı veri sayfası varken de hata
/// yok (Türkçe ve İngilizce varsayılan ad; Görev 3 gözden geçirmesi M-2).
#[test]
fn varsayilan_adli_uyan_sayfa_varken_tarama_yok() {
    let ozgun = ornek_kucuk_xlsx();
    for ad in ["Parametreler", "Parameters"] {
        let b = veri_sayfasiyla(
            &ozgun,
            &BTreeMap::from([(SAYFA_PARAMETRELER, ad)]),
            &["bicim_surumu", "yapilandirma_json_1", "K3"],
        );
        let mut k = kitap(&b);
        assert_eq!(k.sheet_names()[0], "Veri");
        assert_eq!(parametreler_sayfasi(&mut k).unwrap(), ad);
        assert_eq!(
            parametreler_oku(&b).unwrap(),
            parametreler_oku(&ozgun).unwrap()
        );
    }
}

/// Yayımlanmış sürümlerin, Excel'de kaydedilmiş kopyanın ve testdata'daki bütün katılımcı
/// dosyalarının hiçbiri birden çok uyan sayfa nedeniyle reddedilmez; sonuç dosyalarında
/// varsayılan adlı Parametreler bulunur.
#[test]
fn testdata_dosyalari_birden_cok_reddine_takilmaz() {
    let kok = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata");
    let mut dosyalar = Vec::new();
    let mut klasorler = vec![kok.clone()];
    while let Some(d) = klasorler.pop() {
        for g in std::fs::read_dir(&d).unwrap() {
            let y = g.unwrap().path();
            if y.is_dir() {
                klasorler.push(y);
            } else if y.extension().is_some_and(|u| u == "xlsx") {
                dosyalar.push(y);
            }
        }
    }
    dosyalar.sort();
    assert!(dosyalar.len() >= 20, "{dosyalar:?}");
    let mut sonuc_dosyasi = 0;
    for y in &dosyalar {
        let bayt = std::fs::read(y).unwrap();
        let mut k = kitap(&bayt);
        let ad = y.strip_prefix(&kok).unwrap().display().to_string();
        if ad.starts_with("surumler/") && !ad.ends_with("-girdi.xlsx") {
            sonuc_dosyasi += 1;
            // Varsayılan ad dosyanın dilindedir; dil dosyanın adından değil Parametreler'den
            // okunur (Görev 20d; İngilizce v0.4.0 dosyalarında "Parameters").
            let dil = parametreler_oku(&bayt).unwrap().config.dil;
            let beklenen = equiset_core::io::sayfa::SayfaGorevi::Parametreler.varsayilan_ad(dil);
            assert_eq!(parametreler_sayfasi(&mut k).unwrap(), beklenen, "{ad}");
        } else if let Err(e) = parametreler_sayfasi(&mut k) {
            assert_eq!(e.kod(), "PARAMETRELER_OKUNAMADI", "{ad}");
        }
    }
    // 12: Görev 20a'nın `v0.3.1-not-assigned-sonuc.xlsx`'i ve Görev 20b'nin dört v0.4.0 sonuç
    // dosyası (Türkçe, İngilizce; sonuç sütunlu kopyaları) dahil; girdi dosyası sayılmaz. 22:
    // Görev 20e'nin `v0.3.1-diger-other-sonuc.xlsx`'i ve dokuz sonuç sütunlu kopyası
    // (`…-sonuclu*.xlsx`) eklendi. 25: Görev 20e'nin A ve B fikstürleri
    // (`v0.3.1-diger-other-sonuclu-etki15.xlsx`, `v0.4.0-tabakali-60-sonuc.xlsx` ve sonuç sütunlu
    // kopyası). 29: Görev 20d'nin gösterge senaryosu (Türkçe ve İngilizce; sonuç dosyası ve sonuç
    // sütunlu kopyası). 31: `evet_hayir`'in İngilizce ikizinin atama dosyası ve sonuç sütunlu kopyası.
    assert_eq!(sonuc_dosyasi, 31);
}

/// v0.3.1'in sonuç dosyası (`bicim_surumu` 2).
const V031: &str = "surumler/v0.3.1-ornek-kucuk-sonuc.xlsx";

/// v0.3.1 dosyasının `ad` adlı Parametreler sayfasında A sütunundaki `bicim_surumu` satırı
/// olmayan kopyası: sayfa ölçütü sağlamaz, geri dönüşe kalır.
fn surum_satirsiz(ad: &str) -> Vec<u8> {
    let b = yeniden_yaz(
        &testdata(V031),
        &BTreeMap::from([(SAYFA_PARAMETRELER, ad)]),
        &[],
        |a| a == "bicim_surumu",
    );
    let r = kitap(&b).worksheet_range(ad).unwrap();
    let a: Vec<String> = r.rows().map(|s| s[0].to_string()).collect();
    assert!(!a.iter().any(|x| x == "bicim_surumu"));
    assert!(a.iter().any(|x| x.starts_with("yapilandirma_json_")));
    b
}

/// Geri dönüş (proje sahibi, 26 Aralık 2026; spec §4.2): v0.3.1 A sütunundaki `bicim_surumu`
/// satırına bakmaz; sürüm JSON'dan gelir ve sonuç satır varkenkiyle aynıdır.
#[test]
fn geri_donus_v031_gibi() {
    let b = surum_satirsiz(SAYFA_PARAMETRELER);
    assert_eq!(
        parametreler_sayfasi(&mut kitap(&b)).unwrap(),
        SAYFA_PARAMETRELER
    );
    let p = parametreler_oku(&b).unwrap();
    assert_eq!(p.bicim_surumu, 2);
    assert_eq!(p, parametreler_oku(&testdata(V031)).unwrap());
}

/// Geri dönüşte de JSON'da `bicim_surumu` yoksa dosya v0.3.1'deki gibi reddedilir; sürüm
/// varsayılmaz.
#[test]
fn geri_donus_json_surumsuz_reddedilir() {
    let r = kitap(&testdata(V031))
        .worksheet_range(SAYFA_PARAMETRELER)
        .unwrap();
    let tam: String = r
        .rows()
        .filter(|s| s[0].to_string().starts_with("yapilandirma_json_"))
        .map(|s| s[2].to_string())
        .collect();
    let mut json: serde_json::Value = serde_json::from_str(&tam).unwrap();
    assert!(
        json.as_object_mut()
            .unwrap()
            .remove("bicim_surumu")
            .is_some()
    );
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    ws.set_name(SAYFA_PARAMETRELER).unwrap();
    ws.write_string(0, 0, "yapilandirma_json_1").unwrap();
    ws.write_string(0, 2, json.to_string()).unwrap();
    let e = parametreler_oku(&wb.save_to_buffer().unwrap()).unwrap_err();
    assert_eq!(e.kod(), "PARAMETRELER_OKUNAMADI");
    assert_eq!(
        e.alanlar().ayrinti_anahtari.as_deref(),
        Some("bicim_surumu_yok")
    );
    assert_eq!(e.ayrinti(), "bicim_surumu yok ya da sayı değil");
}

/// Geri dönüş yalnızca "Parametreler" adını kabul eder: v0.3.1 "Parameters" adını tanımıyordu.
#[test]
fn geri_donus_parameters_adini_kapsamaz() {
    let b = surum_satirsiz("Parameters");
    let e = parametreler_oku(&b).unwrap_err();
    assert_eq!(e.kod(), "PARAMETRELER_OKUNAMADI");
    assert_eq!(
        e.alanlar().ayrinti_anahtari.as_deref(),
        Some("parametreler_sayfasi_yok")
    );
}

/// Spec §4.5: "ayar sayfası yok" ayrıntısında varsayılan adlar ayrıntının dilinin adıyla başlar.
#[test]
fn ayar_sayfasi_yok_ayrintisinda_once_dilin_adi() {
    let e = parametreler_oku(&ad_kitabi(&["Başka"])).unwrap_err();
    assert_eq!(
        e.alanlar().ayrinti_anahtari.as_deref(),
        Some("parametreler_sayfasi_yok")
    );
    for (dil, adlar) in [
        (equiset_core::Dil::Tr, "\"Parametreler\" / \"Parameters\""),
        (equiset_core::Dil::En, "\"Parameters\" / \"Parametreler\""),
    ] {
        let a = e.ayrinti_dilde(dil);
        assert!(a.contains(adlar), "{dil:?}: {a}");
    }
}

/// Görev 3 gözden geçirmesi M-1: Parametreler sayfası var ama `yapilandirma_json_` satırları
/// silinmiş ya da yeniden yazılmışsa ileti "sayfa yok" demez; v0.3.1'deki gibi parçanın
/// olmadığını söyler. "Parameters" adlı sayfa geri dönüşe girmez (Görev 9b).
#[test]
fn parametreler_var_json_satirlari_yok() {
    let ozgun = ornek_kucuk_xlsx();
    let silinmis = yeniden_yaz(&ozgun, &BTreeMap::new(), &[], |a| {
        a.starts_with("yapilandirma_json_")
    });
    let mut k = kitap(&silinmis);
    assert!(k.sheet_names().iter().any(|n| n == SAYFA_PARAMETRELER));
    let e = parametreler_oku(&silinmis).unwrap_err();
    assert_eq!(e.kod(), "PARAMETRELER_OKUNAMADI");
    assert_eq!(e.alanlar().ayrinti_anahtari.as_deref(), Some("parca_yok"));
    assert_eq!(e.ayrinti(), "yapılandırma JSON'u parçası yok");
    assert_eq!(
        e.ayrinti_dilde(equiset_core::Dil::En),
        "no configuration JSON part"
    );
    assert_eq!(parametreler_sayfasi(&mut k).unwrap(), SAYFA_PARAMETRELER);
    // İngilizce varsayılan adlı sayfa ölçütü sağlamıyorsa eksik sayfa sayılır.
    let en = yeniden_adlandir(
        &silinmis,
        &BTreeMap::from([(SAYFA_PARAMETRELER, "Parameters")]),
    );
    let e = parametreler_oku(&en).unwrap_err();
    assert_eq!(
        e.alanlar().ayrinti_anahtari.as_deref(),
        Some("parametreler_sayfasi_yok")
    );
}

/// Spec §4.5: bulunamayan görev sayfası `SAYFA_YOK` olur; alanlar sayfanın aranan adını ve
/// görevin iki dildeki varsayılan adını (Türkçe önce) taşır.
#[test]
fn bulunamayan_sayfa_sayfa_yok_hatasi() {
    let k = kitap(&ad_kitabi(&["Başka"]));
    let e: equiset_core::CoreError = sayfa_bul(&k, SayfaGorevi::Atama, None).unwrap_err().into();
    assert_eq!(e.kod(), "SAYFA_YOK");
    let a = e.alanlar();
    assert_eq!(a.sayfa.as_deref(), Some("Atama"));
    assert_eq!(a.denenen, adlar(&["Atama", "Assignment"]));
    // Eşlemedeki ad aranan addır; varsayılan adlar yine iki dilde, Türkçe önce.
    for eslemedeki in ["Benim", "Assignment"] {
        let esleme = BTreeMap::from([(SayfaGorevi::Atama, eslemedeki.to_string())]);
        let e: equiset_core::CoreError = sayfa_bul(&k, SayfaGorevi::Atama, Some(&esleme))
            .unwrap_err()
            .into();
        let a = e.alanlar();
        assert_eq!(a.sayfa.as_deref(), Some(eslemedeki));
        assert_eq!(a.denenen, adlar(&["Atama", "Assignment"]));
    }
    // APA sayfalarının adı iki dilde aynı: tek ad.
    let e: equiset_core::CoreError = sayfa_bul(&k, SayfaGorevi::ApaTr, None).unwrap_err().into();
    assert_eq!(e.alanlar().denenen, vec!["APA Tablo".to_string()]);
}

#[test]
fn esleme_once_sonra_varsayilan() {
    let esleme = BTreeMap::from([(SayfaGorevi::Atama, "Benim".to_string())]);
    // Eşlemedeki ad varsa o.
    let b = ad_kitabi(&["Atama", "Assignment", "Benim"]);
    assert_eq!(
        sayfa_bul(&kitap(&b), SayfaGorevi::Atama, Some(&esleme)).unwrap(),
        "Benim"
    );
    // Eşlemedeki ad yoksa Türkçe varsayılan ad.
    let b = ad_kitabi(&["Assignment", "Atama"]);
    assert_eq!(
        sayfa_bul(&kitap(&b), SayfaGorevi::Atama, Some(&esleme)).unwrap(),
        "Atama"
    );
    // Türkçe ad da yoksa İngilizce varsayılan ad.
    let b = ad_kitabi(&["Assignment"]);
    assert_eq!(
        sayfa_bul(&kitap(&b), SayfaGorevi::Atama, Some(&esleme)).unwrap(),
        "Assignment"
    );
    // Eşleme yoksa (eski dosyalar) doğrudan varsayılan adlar.
    assert_eq!(
        sayfa_bul(&kitap(&b), SayfaGorevi::Atama, None).unwrap(),
        "Assignment"
    );
    // Eşlemede başka bir görev olması bu görevi etkilemez.
    let b = ad_kitabi(&["Denge raporu", "Benim"]);
    assert_eq!(
        sayfa_bul(&kitap(&b), SayfaGorevi::Denge, Some(&esleme)).unwrap(),
        "Denge raporu"
    );
    // Sürüm dosyalarında her görev varsayılan adıyla bulunur.
    let k = kitap(&testdata(SURUMLER[2]));
    for (g, ad) in [
        (SayfaGorevi::Atama, "Atama"),
        (SayfaGorevi::Denge, "Denge raporu"),
        (SayfaGorevi::Parametreler, "Parametreler"),
        (SayfaGorevi::ApaTr, "APA Tablo"),
        (SayfaGorevi::ApaEn, "APA Table"),
    ] {
        assert_eq!(sayfa_bul(&k, g, None).unwrap(), ad);
    }
}

#[test]
fn hicbiri_yok() {
    let b = ad_kitabi(&["Başka"]);
    let k = kitap(&b);
    let esleme = BTreeMap::from([(SayfaGorevi::Atama, "Benim".to_string())]);
    assert_eq!(
        sayfa_bul(&k, SayfaGorevi::Atama, Some(&esleme)).unwrap_err(),
        SayfaBulunamadi {
            gorev: SayfaGorevi::Atama,
            denenen: vec!["Benim".into(), "Atama".into(), "Assignment".into()],
        }
    );
    // Eşleme yoksa yalnızca iki varsayılan ad.
    assert_eq!(
        sayfa_bul(&k, SayfaGorevi::Denge, None).unwrap_err().denenen,
        vec!["Denge raporu".to_string(), "Balance report".to_string()]
    );
    // Aynı ad bir kez denenir (APA sayfalarının adı iki dilde aynı; eşlemedeki ad
    // varsayılanla aynı olabilir).
    let esleme = BTreeMap::from([(SayfaGorevi::ApaTr, "APA Tablo".to_string())]);
    assert_eq!(
        sayfa_bul(&k, SayfaGorevi::ApaTr, Some(&esleme))
            .unwrap_err()
            .denenen,
        vec!["APA Tablo".to_string()]
    );
}
