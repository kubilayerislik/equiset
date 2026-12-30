//! Ayar şablonu: JSON ve sonuç xlsx'inden okuma (sentetik veri).
#![allow(dead_code)]

mod senaryolar;

use equiset_core::Role::{Categorical, Id, Numeric, Unused};
use equiset_core::io::sayfa::parametreler_sayfasi;
use equiset_core::io::sonuc::{SAYFA_PARAMETRELER, sonuc_yaz};
use equiset_core::{
    AcceptanceProb, Alfa, AllocationConfig, CoreError, LevelMerge, MissingMethod, OndalikAyirici,
    SABLON_SURUMU, Sablon, SablonSutunu, Tur, sablon_oku, sablon_yaz,
};
use rust_xlsxwriter::Workbook;
use senaryolar::{atayici, testdata, yapilandirma};

fn kucuk_config() -> AllocationConfig {
    let b = testdata("ornek-kucuk.xlsx");
    let roller = [Id, Numeric, Categorical, Unused, Unused, Unused];
    let mut c = yapilandirma(&b, "Katılımcılar", &roller, 10, 10, 1);
    c.p_a = AcceptanceProb::P05;
    c.created_at_unix_ms = 1_700_000_000_000;
    c
}

fn sablon_sutunu(baslik: &str, tur: Option<Tur>, dengelensin: bool) -> SablonSutunu {
    SablonSutunu {
        baslik: baslik.into(),
        tur,
        dengelensin,
        esit_dagit: false,
        birlestirmeler: vec![],
        ondalik_ayirici: OndalikAyirici::Otomatik,
        apa_goster: true,
    }
}

fn ornek() -> Sablon {
    Sablon {
        sablon_surumu: SABLON_SURUMU,
        kimlik_sutunu: Some("No".into()),
        sutunlar: vec![
            sablon_sutunu("No", Some(Tur::Kullanilamaz), false),
            SablonSutunu {
                ondalik_ayirici: OndalikAyirici::Virgul,
                ..sablon_sutunu("Yaş", Some(Tur::Sayi), true)
            },
            SablonSutunu {
                esit_dagit: true,
                birlestirmeler: vec![LevelMerge {
                    from: vec!["K".into(), "Kadın".into()],
                    to: "K".into(),
                }],
                ..sablon_sutunu("Cinsiyet", Some(Tur::Secenek), true)
            },
            sablon_sutunu("Not", Some(Tur::Sayi), false),
        ],
        p_a: AcceptanceProb::P05,
        alfa: Alfa::A01,
        eksik: MissingMethod::MeanIndicator,
        grup_etiketleri: ("Deney".into(), "Kontrol".into()),
    }
}

/// `ornek_kucuk` senaryosunun sürüm 1 dosyalarından (v0.1.0–v0.3.0 sonuç xlsx'i ve v0.2.0/v0.3.0
/// şablon JSON'u) beklenen şablon: `id` → `kimlik_sutunu`, kendisi ve `unused`'lar tür
/// "bilinmiyor" ve kapalı; α = 0,05.
fn v1_ornek_kucuk() -> Sablon {
    Sablon {
        sablon_surumu: SABLON_SURUMU,
        kimlik_sutunu: Some("Kimlik".into()),
        sutunlar: vec![
            sablon_sutunu("Kimlik", None, false),
            sablon_sutunu("Yaş", Some(Tur::Sayi), true),
            sablon_sutunu("Cinsiyet", Some(Tur::Secenek), true),
            sablon_sutunu("Öğrenim düzeyi", None, false),
            sablon_sutunu("İl", None, false),
            sablon_sutunu("Şube", None, false),
        ],
        p_a: AcceptanceProb::P05,
        alfa: Alfa::A05,
        eksik: MissingMethod::MeanIndicator,
        grup_etiketleri: ("Deney".into(), "Kontrol".into()),
    }
}

fn kod(r: Result<Sablon, CoreError>) -> &'static str {
    r.unwrap_err().kod()
}

#[test]
fn json_gidis_donus() {
    let s = ornek();
    let t = sablon_yaz(&s).unwrap();
    assert!(t.ends_with("}\n"));
    assert_eq!(sablon_oku(t.as_bytes()).unwrap(), s);
}

#[test]
fn bom_ve_crlf_kabul() {
    let t = sablon_yaz(&ornek()).unwrap().replace('\n', "\r\n");
    let b = format!("\u{FEFF}{t}");
    assert_eq!(sablon_oku(b.as_bytes()).unwrap(), ornek());
}

fn json_degistir(f: impl FnOnce(&mut serde_json::Value)) -> Vec<u8> {
    let mut v: serde_json::Value = serde_json::from_str(&sablon_yaz(&ornek()).unwrap()).unwrap();
    f(&mut v);
    serde_json::to_vec(&v).unwrap()
}

#[test]
fn bilinmeyen_alan_reddedilir() {
    let b = json_degistir(|v| v["fazla"] = 1.into());
    assert_eq!(kod(sablon_oku(&b)), "SABLON_OKUNAMADI");
    let b = json_degistir(|v| v["sutunlar"][0]["fazla"] = 1.into());
    assert_eq!(kod(sablon_oku(&b)), "SABLON_OKUNAMADI");
}

#[test]
fn eksik_alan_reddedilir() {
    let b = json_degistir(|v| {
        v.as_object_mut().unwrap().remove("p_a");
    });
    assert_eq!(kod(sablon_oku(&b)), "SABLON_OKUNAMADI");
}

#[test]
fn yinelenen_baslik_reddedilir() {
    let mut s = ornek();
    s.sutunlar[0].baslik = "Yaş".into();
    s.sutunlar[1].baslik = " Yaş ".into();
    let t = sablon_yaz(&s).unwrap();
    assert_eq!(kod(sablon_oku(t.as_bytes())), "SABLON_OKUNAMADI");
}

/// Sürüm 1 şablon JSON'u (`rol` alanlı); iki `id` `kimlik_sutunu`'na sığmaz, reddedilir.
#[test]
fn v1_birden_fazla_kimlik_reddedilir() {
    let mut v: serde_json::Value =
        serde_json::from_slice(&testdata("surumler/v0.3.0-sablon.json")).unwrap();
    v["sutunlar"][1]["rol"] = "id".into();
    let e = sablon_oku(&serde_json::to_vec(&v).unwrap()).unwrap_err();
    assert_eq!(e.kod(), "SABLON_OKUNAMADI");
    assert!(e.ayrinti().contains("Kimlik, Yaş"), "{}", e.ayrinti());
}

/// Sürüm 2 şablonu, yapılandırmanın doğrulama kurallarını taşır (spec §4.1).
#[test]
fn v2_dogrulama_kurallari() {
    let reddedilir = |ad: &str, f: &dyn Fn(&mut Sablon)| {
        let mut s = ornek();
        f(&mut s);
        let t = sablon_yaz(&s).unwrap();
        let e = sablon_oku(t.as_bytes()).unwrap_err();
        assert_eq!(e.kod(), "SABLON_OKUNAMADI", "{ad}");
    };
    reddedilir("kimlik başlığı sütunlarda yok", &|s| {
        s.kimlik_sutunu = Some("Okul no".into())
    });
    reddedilir("kimlik dengelenemez", &|s| s.sutunlar[0].dengelensin = true);
    reddedilir("kimlik orantılı dağıtılamaz", &|s| {
        s.sutunlar[0].tur = Some(Tur::Secenek);
        s.sutunlar[0].dengelensin = true;
        s.sutunlar[0].esit_dagit = true;
    });
    reddedilir("orantılı dağıt seçenek ister", &|s| {
        s.sutunlar[1].esit_dagit = true
    });
    reddedilir("orantılı dağıt dengelensin ister", &|s| {
        s.sutunlar[2].dengelensin = false
    });
    reddedilir("kullanılamaz dengelenemez", &|s| {
        s.sutunlar[3].tur = Some(Tur::Kullanilamaz);
        s.sutunlar[3].dengelensin = true;
    });
    reddedilir("türü bilinmeyen dengelenemez", &|s| {
        s.sutunlar[3].tur = None;
        s.sutunlar[3].dengelensin = true;
    });
    // Kırpılmış başlıkla eşleşir; kimliksiz şablon geçerlidir.
    let mut s = ornek();
    s.kimlik_sutunu = Some(" No ".into());
    sablon_oku(sablon_yaz(&s).unwrap().as_bytes()).unwrap();
    s.kimlik_sutunu = None;
    sablon_oku(sablon_yaz(&s).unwrap().as_bytes()).unwrap();
}

#[test]
fn v2_json_alanlari() {
    let t = sablon_yaz(&ornek()).unwrap();
    let v: serde_json::Value = serde_json::from_str(&t).unwrap();
    assert_eq!(v["sablon_surumu"], 3);
    assert_eq!(v["kimlik_sutunu"], "No");
    assert_eq!(v["alfa"], "0.01");
    assert_eq!(v["sutunlar"][0]["tur"], "kullanilamaz");
    assert_eq!(v["sutunlar"][2]["esit_dagit"], true);
    assert!(v["sutunlar"][0].get("rol").is_none());
    let mut s = ornek();
    s.sutunlar[3].tur = None;
    let v: serde_json::Value = serde_json::from_str(&sablon_yaz(&s).unwrap()).unwrap();
    assert!(v["sutunlar"][3]["tur"].is_null());
    assert_eq!(sablon_oku(sablon_yaz(&s).unwrap().as_bytes()).unwrap(), s);
}

#[test]
fn gecersiz_birlestirme_reddedilir() {
    let mut s = ornek();
    s.sutunlar[1].birlestirmeler = vec![
        LevelMerge {
            from: vec!["A".into()],
            to: "B".into(),
        },
        LevelMerge {
            from: vec!["B".into()],
            to: "C".into(),
        },
    ];
    let t = sablon_yaz(&s).unwrap();
    assert_eq!(kod(sablon_oku(t.as_bytes())), "SABLON_OKUNAMADI");
}

#[test]
fn sablon_surumu_4_reddedilir() {
    let b = json_degistir(|v| v["sablon_surumu"] = 4.into());
    match sablon_oku(&b).unwrap_err() {
        CoreError::SablonSurumuYeni { surum, desteklenen } => {
            assert_eq!((surum, desteklenen), (4, 3))
        }
        e => panic!("beklenmeyen hata: {e:?}"),
    }
}

#[test]
fn sablon_surumu_gecersiz_reddedilir() {
    for v in [serde_json::Value::from(0), "2".into()] {
        let b = json_degistir(|j| j["sablon_surumu"] = v.clone());
        assert_eq!(kod(sablon_oku(&b)), "SABLON_OKUNAMADI", "{v}");
    }
}

/// v0.2.0 ve v0.3.0'ın `sablon_yaz` çıktısı (sürüm 1, `rol` alanlı) tek çeviriden geçer:
/// `unused`'ın türü "bilinmiyor" kalır, kimlik başlığı `kimlik_sutunu`'na geçer.
#[test]
fn v020_v030_sablon_json_okunur() {
    for ad in ["surumler/v0.2.0-sablon.json", "surumler/v0.3.0-sablon.json"] {
        let s = sablon_oku(&testdata(ad)).unwrap_or_else(|e| panic!("{ad}: {e}"));
        assert_eq!(s, v1_ornek_kucuk(), "{ad}");
        assert_eq!(s.sutunlar[3].tur, None, "{ad}: unused");
        assert_eq!(s.kimlik_sutunu.as_deref(), Some("Kimlik"), "{ad}");
    }
    // Sürüm 1'de de bilinmeyen alan reddedilir.
    let mut v: serde_json::Value =
        serde_json::from_slice(&testdata("surumler/v0.3.0-sablon.json")).unwrap();
    v["sutunlar"][1]["tur"] = "sayi".into();
    assert_eq!(
        kod(sablon_oku(&serde_json::to_vec(&v).unwrap())),
        "SABLON_OKUNAMADI"
    );
}

/// Fikstürlerin baytları donmuştur (README'deki SHA-256).
#[test]
fn sablon_fiksturleri_donmus() {
    use sha2::{Digest, Sha256};
    for ad in ["surumler/v0.2.0-sablon.json", "surumler/v0.3.0-sablon.json"] {
        let ozet: String = Sha256::digest(testdata(ad))
            .iter()
            .map(|x| format!("{x:02x}"))
            .collect();
        assert_eq!(
            ozet, "a7df9bde69006fc250990335693df1506d3994d3bb6d068a454370cfc1120803",
            "{ad}"
        );
    }
}

#[test]
fn yeni_sablon_alfa_yazilir_ve_okunur() {
    let c = kucuk_config();
    assert_eq!(c.alfa, Alfa::A05);
    for alfa in Alfa::HEPSI {
        // Parametre, yapılandırmanınkinin önüne geçer (Sonuç ekranında seçili α).
        let s = Sablon::yapilandirmadan(&c, alfa);
        assert_eq!(s.alfa, alfa);
        let t = sablon_yaz(&s).unwrap();
        let v: serde_json::Value = serde_json::from_str(&t).unwrap();
        assert_eq!(v["alfa"], serde_json::to_value(alfa).unwrap());
        assert_eq!(sablon_oku(t.as_bytes()).unwrap().alfa, alfa);
    }
    // Sürüm 2'de alfa zorunludur.
    let b = json_degistir(|v| {
        v.as_object_mut().unwrap().remove("alfa");
    });
    assert_eq!(kod(sablon_oku(&b)), "SABLON_OKUNAMADI");
}

#[test]
fn yapilandirmadan_alanlar() {
    let mut c = kucuk_config();
    c.columns[2].esit_dagit = true;
    let s = Sablon::yapilandirmadan(&c, Alfa::A05);
    assert_eq!(s.sablon_surumu, 3);
    assert_eq!(s.kimlik_sutunu.as_deref(), Some("Kimlik"));
    let alanlar: Vec<(Option<Tur>, bool, bool)> = s
        .sutunlar
        .iter()
        .map(|c| (c.tur, c.dengelensin, c.esit_dagit))
        .collect();
    let k = Some(Tur::Kullanilamaz);
    assert_eq!(
        alanlar,
        [
            (k, false, false),
            (Some(Tur::Sayi), true, false),
            (Some(Tur::Secenek), true, true),
            (k, false, false),
            (k, false, false),
            (k, false, false),
        ]
    );
    c.kimlik_sutunu = None;
    assert_eq!(Sablon::yapilandirmadan(&c, Alfa::A05).kimlik_sutunu, None);
}

#[test]
fn bozuk_json() {
    assert_eq!(kod(sablon_oku(b"{")), "SABLON_OKUNAMADI");
}

/// Yasaklı grup adı şablonun okunmasını engellemez (proje sahibi, 28 Aralık 2026): ayarlar
/// yüklenir, adı Gruplar adımı ve yeni atama (`Allocator::new`) reddeder.
#[test]
fn yasakli_grup_adli_json_sablon_okunur() {
    for ad in ["Atanmadı", "Not assigned"] {
        for surum in [2, SABLON_SURUMU] {
            let mut s = ornek();
            s.grup_etiketleri = (ad.into(), "Kontrol".into());
            let mut v = serde_json::to_value(&s).unwrap();
            v["sablon_surumu"] = surum.into();
            let okunan =
                sablon_oku(v.to_string().as_bytes()).unwrap_or_else(|e| panic!("{ad}: {e}"));
            assert_eq!(okunan.grup_etiketleri.0, ad);
            assert_eq!(okunan.sutunlar, s.sutunlar);
        }
    }
}

/// Okuyucunun öteki grup adı denetimleri yerindedir: boş, aynı, çok uzun.
#[test]
fn json_sablon_oteki_grup_adi_denetimleri_surer() {
    let uzun = "x".repeat(256);
    for (cift, neden) in [
        ((" ", "Kontrol"), "etiket_bos"),
        (("A", " A "), "etiketler_ayni"),
        ((uzun.as_str(), "Kontrol"), "etiket_cok_uzun"),
    ] {
        let mut s = ornek();
        s.grup_etiketleri = (cift.0.into(), cift.1.into());
        let t = sablon_yaz(&s).unwrap();
        okunamadi_nedeni(t.as_bytes(), neden);
    }
}

/// `SABLON_OKUNAMADI` ve hangi denetimin reddettiği.
fn okunamadi_nedeni(bayt: &[u8], neden: &str) {
    let e = sablon_oku(bayt).unwrap_err();
    assert_eq!(e.kod(), "SABLON_OKUNAMADI");
    assert_eq!(e.alanlar().ayrinti_anahtari.as_deref(), Some(neden), "{e}");
}

#[test]
fn v010_sonucu_sablon_olur() {
    let bayt = testdata("surumler/v0.1.0-ornek-kucuk-sonuc.xlsx");
    let s = sablon_oku(&bayt).unwrap();
    // Unused sütunlar dahil, dosya sırasıyla; türü bilinmeyenler `None`.
    assert_eq!(s, v1_ornek_kucuk());
    assert_eq!(s.sutunlar.len(), 6);
}

/// Sürüm 1 sonuç xlsx'i Parametreler çevirisinden değil (o `unused`'ı `kullanilamaz` yapar),
/// şablonun kendi sürüm 1 çevirisinden geçer: `unused` → tür "bilinmiyor" (spec §5).
#[test]
fn v030_sonuc_xlsx_sablon_olarak_okunur() {
    for ad in [
        "surumler/v0.2.0-ornek-kucuk-sonuc.xlsx",
        "surumler/v0.3.0-ornek-kucuk-sonuc.xlsx",
    ] {
        let s = sablon_oku(&testdata(ad)).unwrap_or_else(|e| panic!("{ad}: {e}"));
        assert_eq!(s, v1_ornek_kucuk(), "{ad}");
        assert_eq!(s.sutunlar[3].tur, None, "{ad}: unused");
        assert_eq!(s.kimlik_sutunu.as_deref(), Some("Kimlik"), "{ad}");
    }
}

/// Sürüm 1 sonuç xlsx'inde iki `id`: şablon okunamaz (bugünkü kural sürer).
#[test]
fn v1_sonuc_xlsx_iki_kimlik_reddedilir() {
    let b =
        parametreleri_degistir_kaynak(testdata("surumler/v0.3.0-ornek-kucuk-sonuc.xlsx"), |d| {
            d["config"]["columns"][1]["role"] = "id".into()
        });
    let e = sablon_oku(&b).unwrap_err();
    assert_eq!(e.kod(), "SABLON_OKUNAMADI");
    assert!(e.ayrinti().contains("Kimlik, Yaş"), "{}", e.ayrinti());
}

#[test]
fn sonuc_xlsx_ten_okunur() {
    let b = testdata("ornek-kucuk.xlsx");
    let mut c = kucuk_config();
    c.alfa = Alfa::A001;
    let (r, _) = atayici(&b, c.clone());
    let s = sablon_oku(&sonuc_yaz(&r).unwrap()).unwrap();
    // Sürüm 2: yapılandırmanın türü ve α'sı olduğu gibi geçer (`kullanilamaz` dahil).
    assert_eq!(s, Sablon::yapilandirmadan(&c, Alfa::A001));
    assert_eq!(s.sutunlar[3].tur, Some(Tur::Kullanilamaz));
    let t = sablon_yaz(&s).unwrap();
    for yasak in [
        "seed",
        "created_at",
        "n_t",
        "n_c",
        "input_name",
        "header_row",
    ] {
        assert!(!t.contains(yasak), "{yasak} şablonda geçmemeli");
    }
}

#[test]
fn parametreler_yok() {
    assert_eq!(
        kod(sablon_oku(&testdata("ornek-kucuk.xlsx"))),
        "SABLON_OKUNAMADI"
    );
}

#[test]
fn yeni_bicim_surumu() {
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    ws.set_name(SAYFA_PARAMETRELER).unwrap();
    // Sayfa içeriğinden tanınır: A sütununda `bicim_surumu` (spec §4.2).
    ws.write_string(0, 0, "bicim_surumu").unwrap();
    ws.write_string(1, 0, "yapilandirma_json_1").unwrap();
    ws.write_string(1, 2, "{\"bicim_surumu\":4}").unwrap();
    let b = wb.save_to_buffer().unwrap();
    assert_eq!(kod(sablon_oku(&b)), "SABLON_SURUMU_YENI");
}

/// Gerçek bir sonuç kitabının Parametreler JSON'unu değiştirip yalnızca
/// Parametreler sayfası olan sentetik bir kitaba yeniden yazar.
fn parametreleri_degistir(f: impl FnOnce(&mut serde_json::Value)) -> Vec<u8> {
    let b = testdata("ornek-kucuk.xlsx");
    let (r, _) = atayici(&b, kucuk_config());
    parametreleri_degistir_kaynak(sonuc_yaz(&r).unwrap(), f)
}

/// `parametreleri_degistir`'in verilen sonuç kitabıyla çalışanı.
fn parametreleri_degistir_kaynak(bayt: Vec<u8>, f: impl FnOnce(&mut serde_json::Value)) -> Vec<u8> {
    use calamine::{Reader, Xlsx, open_workbook_from_rs};
    let mut kaynak: Xlsx<_> = open_workbook_from_rs(std::io::Cursor::new(bayt)).unwrap();
    let ad = parametreler_sayfasi(&mut kaynak).unwrap();
    let a = kaynak.worksheet_range(&ad).unwrap();
    let mut parcalar: Vec<(u32, String)> = a
        .rows()
        .filter_map(|s| {
            let no = s[0]
                .to_string()
                .strip_prefix("yapilandirma_json_")?
                .parse()
                .ok()?;
            Some((no, s[2].to_string()))
        })
        .collect();
    parcalar.sort();
    let tam: String = parcalar.into_iter().map(|(_, m)| m).collect();
    let mut deger: serde_json::Value = serde_json::from_str(&tam).unwrap();
    f(&mut deger);
    let yeni = serde_json::to_string(&deger).unwrap();
    let karakterler: Vec<char> = yeni.chars().collect();
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    ws.set_name(SAYFA_PARAMETRELER).unwrap();
    ws.write_string(0, 0, "Anahtar").unwrap();
    // Sayfa içeriğinden tanınır: A sütununda `bicim_surumu` (spec §4.2).
    ws.write_string(1, 0, "bicim_surumu").unwrap();
    for (i, parca) in karakterler.chunks(30_000).enumerate() {
        let no = i as u32 + 1;
        let satir = no + 1;
        ws.write_string(satir, 0, format!("yapilandirma_json_{no}"))
            .unwrap();
        ws.write_string(satir, 2, parca.iter().collect::<String>())
            .unwrap();
    }
    wb.save_to_buffer().unwrap()
}

/// Sürüm 3 ve sürüm 2 (v0.3.1 fikstürü) sonuç dosyası, yasaklı grup adıyla şablon olarak okunur.
#[test]
fn yasakli_grup_adli_sonuc_xlsx_sablon_olarak_okunur() {
    for ad in ["Atanmadı", "Not assigned"] {
        let degistir = |d: &mut serde_json::Value| d["config"]["group_labels"][0] = ad.into();
        let v031 = testdata("surumler/v0.3.1-ornek-kucuk-sonuc.xlsx");
        for b in [
            parametreleri_degistir(degistir),
            parametreleri_degistir_kaynak(v031, degistir),
        ] {
            let s = sablon_oku(&b).unwrap_or_else(|e| panic!("{ad}: {e}"));
            assert_eq!(s.grup_etiketleri.0, ad);
            assert_eq!(s.sutunlar.len(), 6);
        }
    }
}

#[test]
fn sonuc_xlsx_oteki_grup_adi_denetimleri_surer() {
    for (ad, neden) in [("", "etiket_bos"), ("Kontrol", "etiketler_ayni")] {
        let b = parametreleri_degistir(|d| d["config"]["group_labels"][0] = ad.into());
        okunamadi_nedeni(&b, neden);
    }
}

#[test]
fn sonuc_xlsx_yinelenen_baslik_reddedilir() {
    let b = parametreleri_degistir(|d| {
        let ilk = d["config"]["columns"][0]["header"]
            .as_str()
            .unwrap()
            .to_owned();
        d["config"]["columns"][1]["header"] = format!("  {ilk} ").into();
    });
    assert_eq!(kod(sablon_oku(&b)), "SABLON_OKUNAMADI");
}

#[test]
fn sonuc_xlsx_degistirilmeden_okunur() {
    // Yardımcının kendisi geçerli bir kitap üretir (negatif testler anlamlı).
    let b = parametreleri_degistir(|_| {});
    let c = kucuk_config();
    assert_eq!(sablon_oku(&b).unwrap(), Sablon::yapilandirmadan(&c, c.alfa));
}
