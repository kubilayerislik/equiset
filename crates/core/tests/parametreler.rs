//! Ortak Parametreler okuyucusu (sentetik veri).
#![allow(dead_code)]

mod senaryolar;

use equiset_core::Role::{Categorical, Id, Numeric, Unused};
use equiset_core::io::sonuc::{JSON_HUCRE_SINIRI, SAYFA_PARAMETRELER, sonuc_yaz};
use equiset_core::{
    AcceptanceProb, Alfa, AllocationResult, CoreError, MissingMethod, SonucParametreleri, Tur,
    parametreler_oku,
};
use rust_xlsxwriter::Workbook;
use senaryolar::{TOHUM, atayici, tekduze, testdata, yapilandirma};
use sha2::{Digest, Sha256};

fn ornek_kucuk() -> AllocationResult {
    let b = testdata("ornek-kucuk.xlsx");
    let roller = [Id, Numeric, Categorical, Unused, Unused, Unused];
    let mut c = yapilandirma(&b, "Katılımcılar", &roller, 10, 10, 1);
    c.p_a = AcceptanceProb::P05;
    c.created_at_unix_ms = 1_700_000_000_000;
    atayici(&b, c).0
}

fn eksik_veri(missing: MissingMethod) -> AllocationResult {
    let b = testdata("eksik-veri.xlsx");
    let roller = [Id, Numeric, Numeric, Categorical, Unused, Unused, Unused];
    let mut c = yapilandirma(&b, "Sheet1", &roller, 8, 8, 7);
    c.p_a = AcceptanceProb::P01;
    c.missing = missing;
    c.created_at_unix_ms = 1_700_000_000_000;
    atayici(&b, c).0
}

fn esit(ad: &str, r: &AllocationResult, p: &SonucParametreleri) {
    assert_eq!(p.bicim_surumu, 3, "{ad}");
    assert_eq!(p.config, r.config, "{ad}: config");
    assert_eq!(p.kriter, r.kriter, "{ad}: kriter");
    assert_eq!(p.atama, r.atama, "{ad}: atama");
    assert_eq!(p.plan, r.plan, "{ad}: plan");
    assert_eq!(p.girdi_sha256, r.girdi_sha256, "{ad}: girdi_sha256");
    assert_eq!(p.veri_ozetleri, r.veri_ozetleri, "{ad}: veri_ozetleri");
    assert_eq!(p.degiskenler, r.kodlama.variables, "{ad}: degiskenler");
    assert_eq!(p.uyarilar, r.uyarilar, "{ad}: uyarilar");
}

#[test]
fn sonuc_gidis_donus() {
    let mut hepsi: Vec<(String, AllocationResult)> = vec![
        ("ornek_kucuk".into(), ornek_kucuk()),
        (
            "eksik_veri_ortalama".into(),
            eksik_veri(MissingMethod::MeanIndicator),
        ),
        (
            "eksik_veri_disarida".into(),
            eksik_veri(MissingMethod::ExcludeRows),
        ),
    ];
    for s in senaryolar::tumu() {
        hepsi.push((s.ad.to_string(), s.sonuc));
    }
    hepsi.push(("cokme".into(), senaryolar::cokme()));
    for (ad, r) in &hepsi {
        let p = parametreler_oku(&sonuc_yaz(r).unwrap()).unwrap_or_else(|e| panic!("{ad}: {e}"));
        esit(ad, r, &p);
    }
}

/// Yayımlanan sürümlerin `ornek_kucuk` sonuç fikstürleri ve etiketlerindeki altın `xlsx_sha256`.
const FIKSTURLER: [(&str, &str); 3] = [
    (
        "surumler/v0.1.0-ornek-kucuk-sonuc.xlsx",
        "9419eb0e4e939e3c7b29256b408e2dc2d5ab59f8befd5acd54b45cc8d3f426ff",
    ),
    (
        "surumler/v0.2.0-ornek-kucuk-sonuc.xlsx",
        "c62a7643f933633ee11c88626b9f6703dc07cfe4f746ca3f2c23e5200ff7d27d",
    ),
    (
        "surumler/v0.3.0-ornek-kucuk-sonuc.xlsx",
        "cbf105783fa93aa1a4169fb9d7a789609f9848add3f495a038a0f2621470a92d",
    ),
];

/// Sürüm 1 (`role` alanlı) dosyalar tek çeviriden geçer (spec §5): kimlik → `kimlik_sutunu`,
/// `numeric` → sayı + açık, `categorical` → seçenek + açık, `unused` → kullanılamaz + kapalı,
/// α = 0,05.
#[test]
fn v010_v020_v030_fikstur_okunur() {
    // Altın senaryo `ornek_kucuk` (tohum 1, n_t = n_c = 10, %5, ortalama + gösterge).
    let mut beklenen = ornek_kucuk().config;
    beklenen.input_name = "altin.xlsx".into();
    for (ad, _) in FIKSTURLER {
        let p = parametreler_oku(&testdata(ad)).unwrap_or_else(|e| panic!("{ad}: {e}"));
        assert_eq!(p.bicim_surumu, 1, "{ad}");
        let c = &p.config;
        assert_eq!(c.kimlik_sutunu, Some(0), "{ad}");
        assert_eq!(c.alfa, Alfa::A05, "{ad}");
        let alanlar: Vec<(Tur, bool, bool)> = c
            .columns
            .iter()
            .map(|s| (s.tur, s.dengelensin, s.esit_dagit))
            .collect();
        assert_eq!(
            alanlar,
            [
                (Tur::Kullanilamaz, false, false), // id
                (Tur::Sayi, true, false),          // numeric
                (Tur::Secenek, true, false),       // categorical
                (Tur::Kullanilamaz, false, false), // unused
                (Tur::Kullanilamaz, false, false),
                (Tur::Kullanilamaz, false, false),
            ],
            "{ad}"
        );
        assert_eq!(*c, beklenen, "{ad}");
        c.dogrula().unwrap_or_else(|e| panic!("{ad}: {e}"));
        // Sürüm 1'in kodlama dökümü (`degiskenler`) rol alanıyla olduğu gibi okunur.
        assert_eq!(p.degiskenler.len(), 2, "{ad}");
    }
}

/// v0.3.1'in sonuç dosyası (`bicim_surumu` 2).
const V031: (&str, &str) = (
    "surumler/v0.3.1-ornek-kucuk-sonuc.xlsx",
    "19c75d6067a1f99b6000428cd2523778d7497d9da93087986d8c005588d52370",
);

/// Sürüm 2 (v0.3.1) dosyası: alanlar olduğu gibi okunur; dil Türkçe, sayfa eşlemesi yok.
#[test]
fn v031_fikstur_okunur() {
    let mut beklenen = ornek_kucuk().config;
    beklenen.input_name = "altin.xlsx".into();
    let p = parametreler_oku(&testdata(V031.0)).unwrap();
    assert_eq!(p.bicim_surumu, 2);
    assert_eq!(p.config, beklenen);
    assert!(p.sayfalar.is_empty());
    assert_eq!(p.degiskenler.len(), 2);
    p.config.dogrula().unwrap();
}

/// v0.3.1 çekirdeğiyle üretilmiş işaretli düzey adları fikstürü (Görev 5b; üretimi
/// `testdata/surumler/README.md`'de) ve girdisi.
const V031_OZEL: [(&str, &str); 2] = [
    (
        "surumler/v0.3.1-ozel-duzeyler-sonuc.xlsx",
        "e6fea3c77f8a23add9a9527e3f81f23e990aab33ef71d18282f3eb3ad55c9acd",
    ),
    (
        "ozel-duzeyler.xlsx",
        "7bd51f3662114ec3e55c0b07bf7d9fb1d057056e0ad02e9940264856c610f037",
    ),
];

/// v0.3.1 çekirdeğiyle üretilmiş, Deney grubunun adı "Not assigned" olan fikstür (Görev 20a;
/// üretimi `testdata/surumler/README.md`'de).
const V031_NOT_ASSIGNED: (&str, &str) = (
    "surumler/v0.3.1-not-assigned-sonuc.xlsx",
    "7a3d986938c7c9e40d8583495763aa8f309c4ee969ba0c216154638ded4511fb",
);

/// v0.3.1 çekirdeğiyle üretilmiş, verisinde düz metin "Other" ve birleştirilmiş "Diğer" olan
/// fikstür (Görev 20e; üretimi `testdata/surumler/README.md`'de) ve girdisi.
const V031_DIGER_OTHER: [(&str, &str); 2] = [
    (
        "surumler/v0.3.1-diger-other-sonuc.xlsx",
        "04b0c5c3e9c75655c033aee9fad75550f95a49073d4e60092c735a3575ecf3a8",
    ),
    (
        "surumler/v0.3.1-diger-other-girdi.xlsx",
        "c534a601f5ca021ea4ae8bee7ef869945bb1c69b7a03b7a46c83d22896d7f780",
    ),
];

/// v0.4.0 çekirdeğiyle üretilmiş `tabakali_60` ataması (Görev 20e, B; üretimi
/// `testdata/surumler/README.md`'de).
const V040_TABAKALI_60: (&str, &str) = (
    "surumler/v0.4.0-tabakali-60-sonuc.xlsx",
    "de37a23d9daef09dcaecc298241cdce33dfd0df9495967e523a39b9b07dbf24c",
);

/// v0.4.0 çekirdeğiyle üretilmiş Görev 20d atamaları ve girdileri (`tabakali_60`'ın İngilizce
/// ikizi, gösterge senaryosu; üretimi
/// `testdata/surumler/README.md`'de).
const V040_GOSTERGE: [(&str, &str); 6] = [
    (
        "surumler/v0.4.0-en-tabakali-60-sonuc.xlsx",
        "3dfe8c9ee87fc656a908c1d983aa0bd09f27131aacb5bada3c143be5493c4772",
    ),
    (
        "surumler/v0.4.0-en-tabakali-60-girdi.xlsx",
        "ca950b5d2c044a83fe65b2752aac91b317f203f3567d18ac5907b4cdc14d7189",
    ),
    (
        "surumler/v0.4.0-gosterge-sonuc.xlsx",
        "adbbf9bb2e998626d2cda7b56fc972b202016c72cbd083517e9a511ca6081a90",
    ),
    (
        "surumler/v0.4.0-gosterge-girdi.xlsx",
        "bb5489ab2858cba903271106314f6c48329b92f909b1cd56d30a377ae53d065e",
    ),
    (
        "surumler/v0.4.0-en-gosterge-sonuc.xlsx",
        "2fe759de863d3028db5a6f6d813c73a67f8c4f9422751c4010a67a9e71228766",
    ),
    (
        "surumler/v0.4.0-en-gosterge-girdi.xlsx",
        "b639870d5df23fff99435038d723b5c3430e93a70a0705a4eafbaf772df86e5f",
    ),
];

/// Fikstürlerin baytları donmuştur (her etiketteki altın `xlsx_sha256`; Görev 5b, 20a, 20e ve 20d
/// fikstürleri üretildiği andaki değer).
#[test]
fn fiksturler_donmus() {
    for (ad, beklenen) in FIKSTURLER
        .into_iter()
        .chain([V031, V031_NOT_ASSIGNED, V040_TABAKALI_60])
        .chain(V031_OZEL)
        .chain(V031_DIGER_OTHER)
        .chain(V040_GOSTERGE)
    {
        let ozet: String = Sha256::digest(testdata(ad))
            .iter()
            .map(|x| format!("{x:02x}"))
            .collect();
        assert_eq!(ozet, beklenen, "{ad}");
    }
}

/// Elle kurulmuş sürüm 1 JSON'u: iki `id` sütunu `kimlik_sutunu`'na sığmaz, reddedilir.
#[test]
fn v1_iki_kimlik_reddedilir() {
    let sutun = |i: u32, ad: &str, rol: &str| {
        format!(r#"{{"index":{i},"header":"{ad}","role":"{rol}","merges":[]}}"#)
    };
    let json = format!(
        r#"{{"bicim_surumu":1,"config":{{"input_name":"x.xlsx","sheet":"S","header_row":1,"columns":[{},{},{}],"n_t":2,"n_c":2,"group_labels":["Deney","Kontrol"],"p_a":"0.05","missing":"mean_indicator","seed":"1","created_at_unix_ms":0}}}}"#,
        sutun(0, "No", "id"),
        sutun(1, "Okul no", "id"),
        sutun(2, "Yaş", "numeric"),
    );
    let e = parametreler_oku(&kitap(&[("yapilandirma_json_1", &json)])).unwrap_err();
    assert_eq!(e.kod(), "PARAMETRELER_OKUNAMADI");
    let m = e.ayrinti();
    assert!(
        m.contains("birden fazla kimlik") && m.contains("No") && m.contains("Okul no"),
        "{m}"
    );
}

/// Çok sütunlu sentetik sayfa: makine JSON'u tek hücreye sığmaz.
fn genis_sonuc() -> AllocationResult {
    let mut r = {
        use rand_chacha::rand_core::SeedableRng;
        rand_chacha::ChaCha20Rng::from_seed([9u8; 32])
    };
    let sutun = 120usize;
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    ws.write_string(0, 0, "Kimlik").unwrap();
    for j in 0..sutun {
        let b = format!("Ölçüm değişkeni numarası {j:04} (uzun başlık)");
        ws.write_string(0, (j + 1) as u16, b).unwrap();
    }
    for i in 0..300u32 {
        ws.write_string(i + 1, 0, format!("K{i:03}")).unwrap();
        for j in 0..sutun {
            ws.write_number(i + 1, (j + 1) as u16, tekduze(&mut r) * 10.0)
                .unwrap();
        }
    }
    let bayt = wb.save_to_buffer().unwrap();
    let mut roller = vec![Id];
    roller.extend(std::iter::repeat_n(Numeric, sutun));
    atayici(
        &bayt,
        yapilandirma(&bayt, "Sheet1", &roller, 100, 100, TOHUM),
    )
    .0
}

#[test]
fn cok_parcali() {
    let r = genis_sonuc();
    let bayt = sonuc_yaz(&r).unwrap();
    // Parça sayısı: `yapilandirma_json_2` anahtarı var olmalı.
    let metin = {
        use calamine::{Reader, Xlsx, open_workbook_from_rs};
        let mut wb: Xlsx<_> = open_workbook_from_rs(std::io::Cursor::new(bayt.clone())).unwrap();
        let ad = equiset_core::io::sayfa::parametreler_sayfasi(&mut wb).unwrap();
        let a = wb.worksheet_range(&ad).unwrap();
        a.rows()
            .filter(|s| s[0].to_string().starts_with("yapilandirma_json_"))
            .count()
    };
    assert!(metin >= 2, "tek parça: sınır {JSON_HUCRE_SINIRI}");
    let p = parametreler_oku(&bayt).unwrap();
    esit("genis", &r, &p);
}

#[test]
fn sayfa_yok() {
    let e = parametreler_oku(&testdata("ornek-kucuk.xlsx")).unwrap_err();
    assert_eq!(e.kod(), "PARAMETRELER_OKUNAMADI");
}

/// Parametreler sayfasında (A, C) çiftleri yazan sentetik kitap. Sayfa içeriğinden tanınsın
/// diye `bicim_surumu` satırı (A sütunu) yazıcıdaki gibi ilk satırdadır (spec §4.2).
fn kitap(satirlar: &[(&str, &str)]) -> Vec<u8> {
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    ws.set_name(SAYFA_PARAMETRELER).unwrap();
    ws.write_string(0, 0, "Anahtar").unwrap();
    ws.write_string(1, 0, "bicim_surumu").unwrap();
    for (i, (a, c)) in satirlar.iter().enumerate() {
        ws.write_string(i as u32 + 2, 0, *a).unwrap();
        ws.write_string(i as u32 + 2, 2, *c).unwrap();
    }
    wb.save_to_buffer().unwrap()
}

#[test]
fn eksik_parca() {
    let b = kitap(&[
        ("yapilandirma_json_1", "{\"bicim"),
        ("yapilandirma_json_3", "_surumu\":1}"),
    ]);
    let e = parametreler_oku(&b).unwrap_err();
    assert_eq!(e.kod(), "PARAMETRELER_OKUNAMADI");
}

#[test]
fn parca_yok_ve_bozuk_json() {
    let e = parametreler_oku(&kitap(&[("m", "x")])).unwrap_err();
    assert_eq!(e.kod(), "PARAMETRELER_OKUNAMADI");
    let e = parametreler_oku(&kitap(&[("yapilandirma_json_1", "{")])).unwrap_err();
    assert_eq!(e.kod(), "PARAMETRELER_OKUNAMADI");
    let e = parametreler_oku(b"degil bir xlsx").unwrap_err();
    assert_eq!(e.kod(), "PARAMETRELER_OKUNAMADI");
}

#[test]
fn yeni_bicim_surumu() {
    let b = kitap(&[
        ("yapilandirma_json_1", "{\"bicim_surumu\":4,"),
        ("yapilandirma_json_2", "\"gelecek\":true}"),
    ]);
    match parametreler_oku(&b).unwrap_err() {
        CoreError::BicimSurumuYeni { surum, desteklenen } => {
            assert_eq!((surum, desteklenen), (4, 3));
        }
        e => panic!("beklenmeyen hata: {e:?}"),
    }
}
