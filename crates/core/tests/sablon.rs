//! Ayar şablonu: JSON ve sonuç xlsx'inden okuma (sentetik veri).
#![allow(dead_code)]

mod senaryolar;

use equiset_core::Role::{Categorical, Id, Numeric, Unused};
use equiset_core::io::sonuc::{SAYFA_PARAMETRELER, sonuc_yaz};
use equiset_core::{
    AcceptanceProb, AllocationConfig, CoreError, LevelMerge, MissingMethod, OndalikAyirici,
    SABLON_SURUMU, Sablon, SablonSutunu, sablon_oku, sablon_yaz,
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

fn ornek() -> Sablon {
    Sablon {
        sablon_surumu: SABLON_SURUMU,
        sutunlar: vec![
            SablonSutunu {
                baslik: "Yaş".into(),
                rol: Numeric,
                birlestirmeler: vec![],
                ondalik_ayirici: OndalikAyirici::Virgul,
            },
            SablonSutunu {
                baslik: "Cinsiyet".into(),
                rol: Categorical,
                birlestirmeler: vec![LevelMerge {
                    from: vec!["K".into(), "Kadın".into()],
                    to: "K".into(),
                }],
                ondalik_ayirici: OndalikAyirici::Otomatik,
            },
        ],
        p_a: AcceptanceProb::P05,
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

#[test]
fn birden_fazla_kimlik_reddedilir() {
    let mut s = ornek();
    s.sutunlar[0].rol = Id;
    s.sutunlar[1].rol = Id;
    let t = sablon_yaz(&s).unwrap();
    let e = sablon_oku(t.as_bytes()).unwrap_err();
    assert_eq!(e.kod(), "SABLON_OKUNAMADI");
    assert!(e.ayrinti().contains("Yaş, Cinsiyet"), "{}", e.ayrinti());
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
fn yeni_surum_reddedilir() {
    let b = json_degistir(|v| v["sablon_surumu"] = 2.into());
    match sablon_oku(&b).unwrap_err() {
        CoreError::SablonSurumuYeni { surum, desteklenen } => {
            assert_eq!((surum, desteklenen), (2, 1))
        }
        e => panic!("beklenmeyen hata: {e:?}"),
    }
}

#[test]
fn bozuk_json() {
    assert_eq!(kod(sablon_oku(b"{")), "SABLON_OKUNAMADI");
}

#[test]
fn atanmadi_etiketi_reddedilir() {
    let mut s = ornek();
    s.grup_etiketleri = ("Atanmadı".into(), "Kontrol".into());
    let t = sablon_yaz(&s).unwrap();
    assert_eq!(kod(sablon_oku(t.as_bytes())), "SABLON_OKUNAMADI");
}

#[test]
#[ignore = "v0.3.1 Görev 2/4: sürüm 1 (role alanlı) sonuç dosyası çevirisi gelene kadar okunamaz"]
fn v010_sonucu_sablon_olur() {
    let bayt = testdata("surumler/v0.1.0-ornek-kucuk-sonuc.xlsx");
    let s = sablon_oku(&bayt).unwrap();
    assert_eq!(s, Sablon::yapilandirmadan(&kucuk_config()));
    // Unused sütunlar dahil, dosya sırasıyla.
    assert_eq!(s.sutunlar.len(), 6);
}

#[test]
fn sonuc_xlsx_ten_okunur() {
    let b = testdata("ornek-kucuk.xlsx");
    let c = kucuk_config();
    let (r, _) = atayici(&b, c.clone());
    let s = sablon_oku(&sonuc_yaz(&r).unwrap()).unwrap();
    assert_eq!(s, Sablon::yapilandirmadan(&c));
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
    ws.write_string(1, 0, "yapilandirma_json_1").unwrap();
    ws.write_string(1, 2, "{\"bicim_surumu\":3}").unwrap();
    let b = wb.save_to_buffer().unwrap();
    assert_eq!(kod(sablon_oku(&b)), "SABLON_SURUMU_YENI");
}

/// Gerçek bir sonuç kitabının Parametreler JSON'unu değiştirip yalnızca
/// Parametreler sayfası olan sentetik bir kitaba yeniden yazar.
fn parametreleri_degistir(f: impl FnOnce(&mut serde_json::Value)) -> Vec<u8> {
    use calamine::{Reader, Xlsx, open_workbook_from_rs};
    let b = testdata("ornek-kucuk.xlsx");
    let (r, _) = atayici(&b, kucuk_config());
    let bayt = sonuc_yaz(&r).unwrap();
    let mut kaynak: Xlsx<_> = open_workbook_from_rs(std::io::Cursor::new(bayt)).unwrap();
    let a = kaynak.worksheet_range(SAYFA_PARAMETRELER).unwrap();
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
    for (i, parca) in karakterler.chunks(30_000).enumerate() {
        let satir = i as u32 + 1;
        ws.write_string(satir, 0, format!("yapilandirma_json_{satir}"))
            .unwrap();
        ws.write_string(satir, 2, parca.iter().collect::<String>())
            .unwrap();
    }
    wb.save_to_buffer().unwrap()
}

#[test]
fn sonuc_xlsx_atanmadi_etiketi_reddedilir() {
    let b = parametreleri_degistir(|d| {
        d["config"]["group_labels"][0] = "Atanmadı".into();
    });
    assert_eq!(kod(sablon_oku(&b)), "SABLON_OKUNAMADI");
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
    assert_eq!(
        sablon_oku(&b).unwrap(),
        Sablon::yapilandirmadan(&kucuk_config())
    );
}
