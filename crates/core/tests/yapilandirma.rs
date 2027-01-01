//! Yapılandırma doğrulamaları ve hücre uzunluğu sınırı (sentetik veri).

use equiset_core::Tur::{Kullanilamaz, Sayi, Secenek};
use equiset_core::{
    AcceptanceProb, Alfa, AllocationConfig, Allocator, ColumnSpec, CoreError, EXCEL_HUCRE_SINIRI,
    GRUP_ETIKETI_SINIRI, LevelMerge, MissingMethod, Role, analyze_sheet, parse_sheet,
};
use rust_xlsxwriter::{Formula, Workbook};

const KUCUK: &[u8] = include_bytes!("../../../testdata/ornek-kucuk.xlsx");
const SAYFA: &str = "Katılımcılar";

/// ornek-kucuk: Kimlik, Yaş, Cinsiyet (Kadın/Erkek), Öğrenim düzeyi, İl, Şube.
/// Kimlik 0; Yaş sayı ve Cinsiyet seçenek, ikisi dengelenir; gerisi kapalı.
fn yapilandirma() -> AllocationConfig {
    let p = parse_sheet(KUCUK, SAYFA, 1).unwrap();
    let alanlar = [
        (Kullanilamaz, false),
        (Sayi, true),
        (Secenek, true),
        (Kullanilamaz, false),
        (Kullanilamaz, false),
        (Kullanilamaz, false),
    ];
    AllocationConfig {
        input_name: "test.xlsx".into(),
        sheet: SAYFA.into(),
        header_row: 1,
        kimlik_sutunu: Some(0),
        columns: p
            .headers
            .iter()
            .zip(alanlar)
            .enumerate()
            .map(|(i, (h, (tur, dengelensin)))| ColumnSpec {
                index: i as u32,
                header: h.clone(),
                tur,
                dengelensin,
                esit_dagit: false,
                merges: vec![],
                ondalik_ayirici: Default::default(),
                apa_goster: true,
            })
            .collect(),
        n_t: 10,
        n_c: 10,
        group_labels: ("Deney".into(), "Kontrol".into()),
        p_a: AcceptanceProb::P05,
        alfa: Alfa::A05,
        missing: MissingMethod::MeanIndicator,
        seed: 1,
        created_at_unix_ms: 0,
        dil: equiset_core::Dil::Tr,
    }
}

/// `Allocator::new` hatası (Allocator `Debug` değildir).
fn kurulum_hatasi(bayt: &[u8], c: AllocationConfig) -> CoreError {
    match Allocator::new(bayt, c) {
        Ok(_) => panic!("hata bekleniyordu"),
        Err(e) => e,
    }
}

fn gecersiz_mi(e: &CoreError) {
    assert!(
        matches!(e, CoreError::GecersizYapilandirma(_)),
        "GecersizYapilandirma bekleniyordu: {e:?}"
    );
    assert_eq!(e.kod(), "GECERSIZ_YAPILANDIRMA");
}

fn birlesme(from: &[&str], to: &str) -> LevelMerge {
    LevelMerge {
        from: from.iter().map(|s| (*s).into()).collect(),
        to: to.into(),
    }
}

#[test]
fn gecerli_yapilandirma_kurulur() {
    assert!(Allocator::new(KUCUK, yapilandirma()).is_ok());
}

/// Yapılandırma kuralı ihlali: hem `dogrula` hem `Allocator::new` (dosya okunmadan) reddeder.
fn kural_ihlali(c: AllocationConfig, beklenen: &str) {
    let e = c.dogrula().unwrap_err();
    gecersiz_mi(&e);
    assert!(e.ayrinti().contains(beklenen), "{}", e.ayrinti());
    gecersiz_mi(&kurulum_hatasi(b"bozuk", c));
}

#[test]
fn esit_dagit_sayi_turunde_reddedilir() {
    let mut c = yapilandirma();
    c.columns[1].esit_dagit = true;
    kural_ihlali(c, "Yaş: orantılı dağıtılan bilgi seçenekli olmalı");
}

#[test]
fn esit_dagit_kapali_bilgide_reddedilir() {
    let mut c = yapilandirma();
    c.columns[3].tur = Secenek;
    c.columns[3].esit_dagit = true;
    kural_ihlali(c, "Öğrenim düzeyi: orantılı dağıtılan bilgi dengelenmeli");
}

#[test]
fn kullanilamaz_dengelenemez() {
    let mut c = yapilandirma();
    c.columns[4].dengelensin = true;
    kural_ihlali(c, "İl: kullanılamaz bilgi dengelenemez");
}

#[test]
fn kimlik_dengelenemez() {
    let mut c = yapilandirma();
    c.columns[0].tur = Secenek;
    c.columns[0].dengelensin = true;
    kural_ihlali(c, "Kimlik: kişileri tanıtan sütun dengelenemez");
}

#[test]
fn kimlik_esit_dagitilamaz() {
    let mut c = yapilandirma();
    c.columns[0].tur = Secenek;
    c.columns[0].esit_dagit = true;
    kural_ihlali(c, "Kimlik: kişileri tanıtan sütun orantılı dağıtılamaz");
}

#[test]
fn kimlik_listede_olmali() {
    let mut c = yapilandirma();
    c.kimlik_sutunu = Some(99);
    kural_ihlali(c, "Kişileri tanıtan sütun (99) sütun listesinde yok");
}

#[test]
fn kimliksiz_yapilandirma_gecerli() {
    let mut c = yapilandirma();
    c.kimlik_sutunu = None;
    assert!(c.dogrula().is_ok());
    assert!(Allocator::new(KUCUK, c).is_ok());
}

#[test]
fn bilinmeyen_alan_reddedilir_role() {
    let j = serde_json::to_string(&yapilandirma()).unwrap();
    assert!(!j.contains("\"role\""), "{j}");
    let eski = j.replacen("{\"index\":0,", "{\"index\":0,\"role\":\"id\",", 1);
    assert_ne!(eski, j);
    let e = serde_json::from_str::<AllocationConfig>(&eski).unwrap_err();
    assert!(e.to_string().contains("role"), "{e}");
}

#[test]
fn alfa_varsayilan_005() {
    assert_eq!(Alfa::default(), Alfa::A05);
    assert_eq!(Alfa::HEPSI, [Alfa::A05, Alfa::A01, Alfa::A001]);
    for (a, m, v) in [
        (Alfa::A05, "\"0.05\"", 0.05),
        (Alfa::A01, "\"0.01\"", 0.01),
        (Alfa::A001, "\"0.001\"", 0.001),
    ] {
        assert_eq!(serde_json::to_string(&a).unwrap(), m);
        assert_eq!(serde_json::from_str::<Alfa>(m).unwrap(), a);
        assert_eq!(a.value(), v);
    }
}

#[test]
fn yeni_alanlar_json_adlari() {
    let mut c = yapilandirma();
    c.columns[2].esit_dagit = true;
    c.alfa = Alfa::A001;
    let j = serde_json::to_string(&c).unwrap();
    for parca in [
        "\"kimlik_sutunu\":0",
        "\"alfa\":\"0.001\"",
        "\"tur\":\"sayi\"",
        "\"tur\":\"secenek\"",
        "\"tur\":\"kullanilamaz\"",
        "\"dengelensin\":true",
        "\"esit_dagit\":true",
    ] {
        assert!(j.contains(parca), "{parca}: {j}");
    }
    assert_eq!(serde_json::from_str::<AllocationConfig>(&j).unwrap(), c);
    c.kimlik_sutunu = None;
    let j = serde_json::to_string(&c).unwrap();
    assert!(j.contains("\"kimlik_sutunu\":null"), "{j}");
}

#[test]
fn kodlama_rolu_eslemesi() {
    let mut c = yapilandirma();
    c.columns[2].esit_dagit = true;
    let roller: Vec<Role> = c.columns.iter().map(|s| c.kodlama_rolu(s)).collect();
    assert_eq!(
        roller,
        [
            Role::Id,
            Role::Numeric,
            Role::Stratum,
            Role::Unused,
            Role::Unused,
            Role::Unused
        ]
    );
    // Kapalı sayı ve kapalı seçenek de kodlanmaz.
    c.columns[1].dengelensin = false;
    c.columns[2].dengelensin = false;
    c.columns[2].esit_dagit = false;
    assert_eq!(c.kodlama_rolu(&c.columns[1]), Role::Unused);
    assert_eq!(c.kodlama_rolu(&c.columns[2]), Role::Unused);
    c.columns[2].dengelensin = true;
    assert_eq!(c.kodlama_rolu(&c.columns[2]), Role::Categorical);
}

#[test]
fn atanmadi_etiketi_reddedilir() {
    // Yeni atama (`Allocator::new`) iki dildeki adı da reddeder; şablon okuyucusu reddetmediği
    // için tek kapı budur.
    for ad in ["Atanmadı", "Not assigned"] {
        for etiketler in [(ad, "Kontrol"), ("Deney", ad)] {
            let mut c = yapilandirma();
            c.group_labels = (etiketler.0.into(), etiketler.1.into());
            let e = kurulum_hatasi(KUCUK, c);
            gecersiz_mi(&e);
            assert_eq!(
                e.alanlar().ayrinti_anahtari.as_deref(),
                Some("etiket_ayrilmis")
            );
            assert!(e.ayrinti().contains(ad), "{}", e.ayrinti());
        }
    }
}

#[test]
fn ayni_iki_etiket_reddedilir() {
    let mut c = yapilandirma();
    c.group_labels = ("A".into(), "A".into());
    gecersiz_mi(&kurulum_hatasi(KUCUK, c));
}

#[test]
fn bos_etiket_reddedilir() {
    for etiketler in [("", "Kontrol"), ("Deney", "   ")] {
        let mut c = yapilandirma();
        c.group_labels = (etiketler.0.into(), etiketler.1.into());
        gecersiz_mi(&kurulum_hatasi(KUCUK, c));
    }
}

#[test]
fn uzun_grup_etiketi_reddedilir() {
    assert_eq!(GRUP_ETIKETI_SINIRI, 255);
    // Sınırda: 255 birim (127 vekil çift + 1 BMP karakteri = 255 birim) geçerli.
    let mut c = yapilandirma();
    c.group_labels = ("a".repeat(255), format!("{}b", "😀".repeat(127)));
    assert!(Allocator::new(KUCUK, c).is_ok());
    // 256 birim: deney ya da kontrol etiketi.
    for etiketler in [
        ("a".repeat(256), "Kontrol".to_string()),
        ("Deney".to_string(), "😀".repeat(128)),
    ] {
        let mut c = yapilandirma();
        c.group_labels = etiketler;
        let e = kurulum_hatasi(KUCUK, c);
        gecersiz_mi(&e);
        assert!(e.ayrinti().contains("255"), "{}", e.ayrinti());
    }
    // Dosya okunmadan önce denetlenir.
    let mut c = yapilandirma();
    c.group_labels = ("a".repeat(256), "Kontrol".into());
    gecersiz_mi(&kurulum_hatasi(b"bozuk", c));
}

#[test]
fn etiket_dogrulamasi_dosyadan_once() {
    // Yapılandırma denetimleri dosya okunmadan yapılır: bozuk dosyada bile etiket hatası gelir.
    let mut c = yapilandirma();
    c.group_labels = ("Atanmadı".into(), "Kontrol".into());
    gecersiz_mi(&kurulum_hatasi(b"bozuk", c));
}

#[test]
fn zincirleme_birlestirme_reddedilir() {
    let mut c = yapilandirma();
    c.columns[2].merges = vec![birlesme(&["Kadın"], "Erkek"), birlesme(&["Erkek"], "X")];
    let e = kurulum_hatasi(KUCUK, c);
    gecersiz_mi(&e);
    assert!(e.ayrinti().contains("zincirleme"), "{}", e.ayrinti());
    // Veride olmayan düzeylerle de (dosyaya bakılmadan) aynı hata.
    let mut c = yapilandirma();
    c.columns[2].merges = vec![birlesme(&["a"], "b"), birlesme(&["b"], "c")];
    let e = kurulum_hatasi(KUCUK, c);
    gecersiz_mi(&e);
    assert!(e.ayrinti().contains("zincirleme"), "{}", e.ayrinti());
}

#[test]
fn cakisan_birlestirme_reddedilir() {
    let mut c = yapilandirma();
    c.columns[2].merges = vec![birlesme(&["Kadın"], "x"), birlesme(&["Kadın"], "y")];
    let e = kurulum_hatasi(KUCUK, c);
    gecersiz_mi(&e);
    assert!(e.ayrinti().contains("birden fazla"), "{}", e.ayrinti());
    let mut c = yapilandirma();
    c.columns[2].merges = vec![birlesme(&["a"], "x"), birlesme(&["a"], "y")];
    gecersiz_mi(&kurulum_hatasi(KUCUK, c));
}

#[test]
fn hedefi_kaynaginda_olan_birlestirme_gecerli() {
    // {Kadın, K} → K biçimi zincir değildir (K kendine eşlenir).
    let mut c = yapilandirma();
    c.columns[2].merges = vec![birlesme(&["Kadın", "Erkek"], "Kadın")];
    // Tek düzeye inen kategorik sütun kurulumu bozmamalı ya da yalnızca başka bir
    // gerekçeyle hata vermeli; zincir/çakışma hatası vermemeli.
    if let Err(e) = Allocator::new(KUCUK, c) {
        assert!(
            !e.ayrinti().contains("zincirleme") && !e.ayrinti().contains("birden fazla"),
            "{e:?}"
        );
    }
}

#[test]
fn sayi_tohum_json_reddedilir() {
    let j = serde_json::to_string(&yapilandirma()).unwrap();
    assert!(j.contains("\"seed\":\"1\""));
    let sayi = j.replace("\"seed\":\"1\"", "\"seed\":5");
    assert!(serde_json::from_str::<AllocationConfig>(&sayi).is_err());
}

#[test]
fn bilinmeyen_alan_reddedilir() {
    let j = serde_json::to_string(&yapilandirma()).unwrap();
    assert!(serde_json::from_str::<AllocationConfig>(&j).is_ok());
    let ust = j.replacen('{', "{\"fazla\":1,", 1);
    assert!(serde_json::from_str::<AllocationConfig>(&ust).is_err());
    let sutun = j.replacen("{\"index\":0,", "{\"index\":0,\"fazla\":1,", 1);
    assert_ne!(sutun, j);
    assert!(serde_json::from_str::<AllocationConfig>(&sutun).is_err());
    let mut c = yapilandirma();
    c.columns[2].merges = vec![birlesme(&["Kadın"], "K")];
    let j = serde_json::to_string(&c).unwrap();
    let birlesme = j.replacen("\"to\":\"K\"", "\"to\":\"K\",\"fazla\":1", 1);
    assert_ne!(birlesme, j);
    assert!(serde_json::from_str::<AllocationConfig>(&birlesme).is_err());
}

#[test]
fn bilinmeyen_enum_reddedilir() {
    let j = serde_json::to_string(&yapilandirma()).unwrap();
    let p = j.replace("\"p_a\":\"0.05\"", "\"p_a\":\"0.02\"");
    assert_ne!(p, j);
    assert!(serde_json::from_str::<AllocationConfig>(&p).is_err());
    let tur = j.replacen("\"tur\":\"sayi\"", "\"tur\":\"tarih\"", 1);
    assert_ne!(tur, j);
    assert!(serde_json::from_str::<AllocationConfig>(&tur).is_err());
    let alfa = j.replace("\"alfa\":\"0.05\"", "\"alfa\":\"0.1\"");
    assert_ne!(alfa, j);
    assert!(serde_json::from_str::<AllocationConfig>(&alfa).is_err());
}

/// İki sütunlu sayfa; `metin` (satır, sütun) hücresine önbellekli formül sonucu olarak yazılır.
/// rust_xlsxwriter 32.767 birimden uzun düz metni reddeder; formül sonucu denetlenmez ve
/// calamine onu metin hücresi olarak okur (Excel dışı araçların ürettiği dosyaları taklit eder).
fn uzun_hucreli(satir: u32, sutun: u16, metin: &str) -> Vec<u8> {
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    ws.set_name("S").unwrap();
    ws.write_string(0, 0, "A").unwrap();
    ws.write_string(0, 1, "B").unwrap();
    for r in 1..4 {
        ws.write_string(r, 0, format!("k{r}")).unwrap();
        ws.write_string(r, 1, "x").unwrap();
    }
    ws.write_formula(satir, sutun, Formula::new("=\"x\"").set_result(metin))
        .unwrap();
    wb.save_to_buffer().unwrap()
}

fn uzun_mu(sonuc: Result<impl std::fmt::Debug, CoreError>, satir: u32, sutun: u32, uzunluk: u32) {
    match sonuc {
        Err(CoreError::HucreCokUzun {
            satir: s,
            sutun: c,
            uzunluk: u,
        }) => assert_eq!((s, c, u), (satir, sutun, uzunluk)),
        diger => panic!("HucreCokUzun bekleniyordu: {diger:?}"),
    }
}

#[test]
fn uzun_hucre_cozumlemede_durur() {
    assert_eq!(EXCEL_HUCRE_SINIRI, 32_767);
    let uzun = "é".repeat(32_768);
    // Veri hücresi: Excel satırı 3 (0 tabanlı 2), sütun B (0 tabanlı 1).
    let b = uzun_hucreli(2, 1, &uzun);
    uzun_mu(parse_sheet(&b, "S", 1), 3, 1, 32_768);
    uzun_mu(analyze_sheet(&b, "S", 1), 3, 1, 32_768);
    let e = parse_sheet(&b, "S", 1).unwrap_err();
    assert_eq!(e.kod(), "HUCRE_COK_UZUN");
    assert!(e.ayrinti().contains("satır: 3"), "{}", e.ayrinti());
    // Başlık hücresi.
    let b = uzun_hucreli(0, 0, &uzun);
    uzun_mu(parse_sheet(&b, "S", 1), 1, 0, 32_768);
}

#[test]
fn uzun_hucre_atamayi_baslatmaz() {
    let b = uzun_hucreli(2, 1, &"é".repeat(32_768));
    let p = parse_sheet(&uzun_hucreli(2, 1, "x"), "S", 1).unwrap();
    let mut c = yapilandirma();
    c.sheet = "S".into();
    c.kimlik_sutunu = Some(0);
    c.columns = p
        .headers
        .iter()
        .enumerate()
        .map(|(i, h)| ColumnSpec {
            index: i as u32,
            header: h.clone(),
            tur: if i == 0 { Kullanilamaz } else { Secenek },
            dengelensin: i != 0,
            esit_dagit: false,
            merges: vec![],
            ondalik_ayirici: Default::default(),
            apa_goster: true,
        })
        .collect();
    c.n_t = 1;
    c.n_c = 1;
    assert_eq!(kurulum_hatasi(&b, c).kod(), "HUCRE_COK_UZUN");
}

/// İki sütunun başlığı da aynı `baslik` (önbellekli formül sonucu); üç veri satırı.
fn ayni_basliklar(baslik: &str) -> Vec<u8> {
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    ws.set_name("S").unwrap();
    for c in 0..2 {
        ws.write_formula(0, c, Formula::new("=\"x\"").set_result(baslik))
            .unwrap();
    }
    for r in 1..4 {
        ws.write_string(r, 0, format!("k{r}")).unwrap();
        ws.write_string(r, 1, "x").unwrap();
    }
    wb.save_to_buffer().unwrap()
}

#[test]
fn yinelenen_baslik_soneki_siniri_asarsa_durur() {
    // Ham başlık sınırda (32.767); ikinci sütunun adı " (2)" ile 32.771 birime çıkar.
    let b = ayni_basliklar(&"é".repeat(32_767));
    uzun_mu(parse_sheet(&b, "S", 1), 1, 1, 32_771);
    uzun_mu(analyze_sheet(&b, "S", 1), 1, 1, 32_771);
    // Sonekle sınıra tam oturan başlık geçerlidir.
    let b = ayni_basliklar(&"é".repeat(32_763));
    let p = parse_sheet(&b, "S", 1).unwrap();
    assert_eq!(p.headers[1].encode_utf16().count(), 32_767);
}

#[test]
fn sinirdaki_hucre_kabul_edilir() {
    let b = uzun_hucreli(2, 1, &"é".repeat(32_767));
    assert!(parse_sheet(&b, "S", 1).is_ok());
    let b = uzun_hucreli(0, 1, &"é".repeat(32_767));
    assert!(parse_sheet(&b, "S", 1).is_ok());
}

#[test]
fn vekil_cift_iki_birim_sayilir() {
    // 16.384 karakter, 32.768 UTF-16 birimi.
    let b = uzun_hucreli(1, 1, &"😀".repeat(16_384));
    uzun_mu(parse_sheet(&b, "S", 1), 2, 1, 32_768);
    // 16.383 vekil çift + 1 BMP karakteri = 32.767 birim.
    let mut m = "😀".repeat(16_383);
    m.push('a');
    let b = uzun_hucreli(1, 1, &m);
    assert!(parse_sheet(&b, "S", 1).is_ok());
}
