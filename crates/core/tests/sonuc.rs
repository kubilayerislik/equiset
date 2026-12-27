//! Sonuç çalışma kitabı: beş sayfa, Parametreler anahtarları, kayıpsız değerler (sentetik veri).

mod ortak;

use calamine::{Data, Reader, Xlsx, open_workbook_from_rs};
use equiset_core::MissingMethod::{self, MeanIndicator};
use equiset_core::Role::{Categorical, Id, Numeric, Stratum, Unused};
use equiset_core::io::sayfa::{SayfaGorevi, sayfa_bul};
use equiset_core::io::sonuc::{
    BICIM_SURUMU, JSON_HUCRE_SINIRI, SAYFA_APA_EN, SAYFA_APA_TR, SAYFA_ATAMA, SAYFA_DENGE,
    SAYFA_PARAMETRELER, sayi_metni, sonuc_yaz,
};
use equiset_core::metin::{EN, TR, alanlar};
use equiset_core::{
    AcceptanceProb, Alfa, AllocationConfig, AllocationResult, Allocator, Cell, Dil, Role,
    TabakaEtiketi, Uyari, parametreler_oku, parse_sheet, tohum_coz, tohum_metni,
};
use ortak::{kimlik, sutunlar};
use rust_xlsxwriter::Workbook;
use std::io::Cursor;
use std::path::PathBuf;

fn oku(ad: &str) -> Vec<u8> {
    let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata");
    std::fs::read(d.join(ad)).expect("testdata dosyası okunamadı")
}

fn yapilandirma(
    bayt: &[u8],
    sayfa: &str,
    roller: &[Role],
    n_t: u32,
    n_c: u32,
    tohum: u64,
) -> AllocationConfig {
    let p = parse_sheet(bayt, sayfa, 1).unwrap();
    AllocationConfig {
        input_name: "test.xlsx".into(),
        sheet: sayfa.into(),
        header_row: 1,
        kimlik_sutunu: kimlik(roller),
        columns: sutunlar(&p.headers, roller),
        n_t,
        n_c,
        group_labels: ("Deney".into(), "Kontrol".into()),
        p_a: AcceptanceProb::P01,
        alfa: Alfa::A05,
        missing: MeanIndicator,
        seed: tohum,
        created_at_unix_ms: 1_700_000_000_000,
        dil: equiset_core::Dil::Tr,
    }
}

fn calistir(bayt: &[u8], c: AllocationConfig) -> AllocationResult {
    let mut a = Allocator::new(bayt, c).unwrap();
    let p = a.step(u32::MAX).unwrap();
    assert!(p.accepted);
    a.finish().unwrap()
}

fn kucuk(tohum: u64) -> AllocationResult {
    let b = oku("ornek-kucuk.xlsx");
    let c = yapilandirma(
        &b,
        "Katılımcılar",
        &[Id, Numeric, Categorical, Unused, Stratum, Unused],
        12,
        13,
        tohum,
    );
    calistir(&b, c)
}

/// Görevin sayfasının dosyadaki adı (ürünün bulma işleviyle; spec §4.2).
fn sayfa_adi(bayt: &[u8], gorev: SayfaGorevi) -> String {
    let wb: Xlsx<_> = open_workbook_from_rs(Cursor::new(bayt.to_vec())).unwrap();
    sayfa_bul(&wb, gorev, None).unwrap()
}

fn satirlar(bayt: &[u8], gorev: SayfaGorevi) -> Vec<Vec<Data>> {
    let mut wb: Xlsx<_> = open_workbook_from_rs(Cursor::new(bayt.to_vec())).unwrap();
    let ad = sayfa_bul(&wb, gorev, None).unwrap();
    let r = wb.worksheet_range(&ad).unwrap();
    r.rows().map(|s| s.to_vec()).collect()
}

fn metin(h: &Data) -> String {
    match h {
        Data::String(s) => s.clone(),
        Data::Empty => String::new(),
        x => panic!("metin değil: {x:?}"),
    }
}

/// Parametreler: anahtar-değer bloğu (ilk boş satıra dek) ve ardından gelen bloklar.
fn bloklar(bayt: &[u8]) -> Vec<Vec<Vec<Data>>> {
    let mut sonuc: Vec<Vec<Vec<Data>>> = vec![vec![]];
    for s in satirlar(bayt, SayfaGorevi::Parametreler) {
        if s.iter().all(|h| matches!(h, Data::Empty)) {
            sonuc.push(vec![]);
        } else {
            sonuc.last_mut().unwrap().push(s);
        }
    }
    sonuc.retain(|b| !b.is_empty());
    sonuc
}

fn deger(bayt: &[u8], anahtar: &str) -> String {
    for b in bloklar(bayt) {
        for s in b {
            if matches!(&s[0], Data::String(a) if a == anahtar) {
                return metin(&s[2]);
            }
        }
    }
    panic!("anahtar yok: {anahtar}");
}

#[test]
fn tohum_satiri_baslangic_sayisi() {
    let bayt = sonuc_yaz(&kucuk(12345)).unwrap();
    let satir = bloklar(&bayt)
        .into_iter()
        .flatten()
        .find(|s| matches!(&s[0], Data::String(a) if a == "tohum"))
        .expect("tohum satırı");
    assert_eq!(metin(&satir[1]), "Başlangıç sayısı");
    assert_eq!(metin(&satir[2]), tohum_metni(12345));
}

#[test]
fn bes_sayfa_sirasiyla() {
    let bayt = sonuc_yaz(&kucuk(7)).unwrap();
    let wb: Xlsx<_> = open_workbook_from_rs(Cursor::new(bayt)).unwrap();
    assert_eq!(
        wb.sheet_names(),
        vec![
            SAYFA_ATAMA,
            SAYFA_DENGE,
            SAYFA_PARAMETRELER,
            SAYFA_APA_TR,
            SAYFA_APA_EN
        ]
    );
    assert_eq!(BICIM_SURUMU, 3);
}

#[test]
fn ayni_sonuc_ayni_bayt() {
    // İki bağımsız Allocator geçişi; aynı girdi, yapılandırma ve tohum.
    assert_eq!(sonuc_yaz(&kucuk(7)).unwrap(), sonuc_yaz(&kucuk(7)).unwrap());
}

#[test]
fn parametreler_anahtarlari_sabit_ve_ascii() {
    let r = kucuk(7);
    let bayt = sonuc_yaz(&r).unwrap();
    let b = bloklar(&bayt);

    let mut beklenen: Vec<String> = [
        "bicim_surumu",
        "arac_surumu",
        "dil",
        "sayfalar",
        "olusturma_zamani",
        "girdi_dosyasi",
        "girdi_sayfasi",
        "baslik_satiri",
        "girdi_sha256",
        "veri_ozeti_toplam",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    for o in &r.veri_ozetleri.sutunlar {
        beklenen.push(format!("veri_ozeti_{}", o.index));
    }
    beklenen.extend(
        [
            "tohum",
            "p_a",
            "a",
            "m",
            "k",
            "r",
            "k_etkin_denge",
            "r_denge",
            "sabit_sutunlar",
            "eksik_veri_yontemi",
            "n_t",
            "n_c",
            "n_toplam",
            "n_uygun",
            "grup_etiketi_deney",
            "grup_etiketi_kontrol",
            "cekim",
            "tabakalama_durumu",
            "atama_sutun_satir_no",
            "atama_sutun_grup",
            "atama_sutun_tabaka",
            "atama_sutun_neden",
            "atama_basliklari",
        ]
        .iter()
        .map(|s| s.to_string()),
    );
    let anahtarlar: Vec<String> = b[0].iter().skip(1).map(|s| metin(&s[0])).collect();
    assert_eq!(anahtarlar, beklenen);
    for s in b[0].iter().skip(1) {
        assert!(metin(&s[0]).is_ascii());
        assert!(matches!(s[2], Data::String(_)), "Değer metin değil: {s:?}");
    }

    // Alt tablo başlıkları ASCII ve sabit.
    let baslik = |blok: &Vec<Vec<Data>>| -> Vec<String> {
        blok[0]
            .iter()
            .map(metin)
            .filter(|x| !x.is_empty())
            .collect()
    };
    assert_eq!(
        baslik(&b[1]),
        [
            "index",
            "baslik",
            "rol",
            "ondalik_ayirici",
            "duzeyler",
            "referans",
            "doldurma_ortalamasi",
            "birlestirmeler"
        ]
    );
    assert_eq!(
        baslik(&b[2]),
        ["sira", "etiket", "n_s", "m_s", "n_t", "n_c", "ozgun"]
    );
    assert_eq!(
        baslik(&b[3]),
        ["kaynak", "hedef", "kaynak_etiketler", "hedef_etiket"]
    );
    assert_eq!(baslik(&b[4]), ["kod", "ayrinti"]);

    // Son blok: yapilandirma_json_1, _2, …
    let son = b.last().unwrap();
    for (i, s) in son.iter().enumerate() {
        assert_eq!(metin(&s[0]), format!("yapilandirma_json_{}", i + 1));
        assert!(matches!(s[2], Data::String(_)));
    }
}

#[test]
fn kritik_degerler_metin_ve_kayipsiz() {
    let r = kucuk(u64::MAX);
    let bayt = sonuc_yaz(&r).unwrap();
    assert_eq!(tohum_coz(&deger(&bayt, "tohum")).unwrap(), u64::MAX);
    assert_eq!(deger(&bayt, "tohum"), tohum_metni(u64::MAX));
    let m: f64 = deger(&bayt, "m").parse().unwrap();
    assert_eq!(m.to_bits(), r.atama.m.to_bits());
    let a: f64 = deger(&bayt, "a").parse().unwrap();
    assert_eq!(a.to_bits(), r.kriter.a.unwrap().to_bits());
    assert_eq!(deger(&bayt, "n_t"), "12");
    assert_eq!(deger(&bayt, "olusturma_zamani"), "2023-11-14T22:13:20Z");
    for x in [0.0, 1.0 / 3.0, -2.5e-300, f64::MAX, 123456.789] {
        assert_eq!(sayi_metni(x).parse::<f64>().unwrap().to_bits(), x.to_bits());
    }
}

#[test]
fn p_a_nominal_notu() {
    let bayt = sonuc_yaz(&kucuk(7)).unwrap();
    assert_eq!(deger(&bayt, "p_a"), "0.01");
    let ayar: Vec<String> = bloklar(&bayt)[0]
        .iter()
        .filter(|s| matches!(&s[0], Data::String(a) if a == "p_a"))
        .map(|s| metin(&s[1]))
        .collect();
    assert!(ayar[0].contains("nominal"));
    let denge = satirlar(&bayt, SayfaGorevi::Denge);
    assert!(denge.iter().any(|s| {
        matches!(&s[0], Data::String(a) if a == "p_a")
            && s.iter()
                .any(|h| matches!(h, Data::String(t) if t.contains("nominal")))
    }));
}

#[test]
fn tabakalama_durumu_uc_hal() {
    // Çöken: A(7), B(1).
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    for (c, h) in ["Kimlik", "Puan", "Grup"].iter().enumerate() {
        ws.write_string(0, c as u16, *h).unwrap();
    }
    for (i, (p, t)) in [
        (1.0, "A"),
        (2.5, "A"),
        (4.0, "A"),
        (3.0, "B"),
        (7.5, "A"),
        (5.0, "A"),
        (9.0, "A"),
        (6.0, "A"),
    ]
    .iter()
    .enumerate()
    {
        ws.write_number(i as u32 + 1, 0, i as f64 + 1.0).unwrap();
        ws.write_number(i as u32 + 1, 1, *p).unwrap();
        ws.write_string(i as u32 + 1, 2, *t).unwrap();
    }
    let bayt = wb.save_to_buffer().unwrap();
    let c = yapilandirma(&bayt, "Sheet1", &[Id, Numeric, Unused], 3, 3, 3);
    let yok = calistir(&bayt, c);
    assert!(!yok.plan.istendi);
    assert_eq!(
        deger(&sonuc_yaz(&yok).unwrap(), "tabakalama_durumu"),
        "istenmedi"
    );
    let c = yapilandirma(&bayt, "Sheet1", &[Id, Numeric, Stratum], 3, 3, 3);
    let cok = calistir(&bayt, c);
    assert!(cok.plan.istendi && !cok.plan.etkin);
    let x = sonuc_yaz(&cok).unwrap();
    assert_eq!(deger(&x, "tabakalama_durumu"), "istendi_devre_disi");
    let ayar = bloklar(&x)[0]
        .iter()
        .find(|s| matches!(&s[0], Data::String(a) if a == "tabakalama_durumu"))
        .map(|s| metin(&s[1]))
        .unwrap();
    assert_eq!(ayar, "Tabakalama: istendi, devre dışı kaldı");

    // Etkin.
    let b = oku("tabakali-600.xlsx");
    let c = yapilandirma(
        &b,
        "Sheet1",
        &[
            Id, Numeric, Numeric, Numeric, Unused, Unused, Stratum, Unused,
        ],
        100,
        100,
        1,
    );
    let et = calistir(&b, c);
    assert!(et.plan.etkin);
    assert_eq!(
        deger(&sonuc_yaz(&et).unwrap(), "tabakalama_durumu"),
        "etkin"
    );
}

#[test]
fn yapilandirma_json_birlesince_gecerli() {
    let r = kucuk(u64::MAX);
    let bayt = sonuc_yaz(&r).unwrap();
    let parcalar: Vec<String> = bloklar(&bayt)
        .last()
        .unwrap()
        .iter()
        .map(|s| metin(&s[2]))
        .collect();
    let j: serde_json::Value = serde_json::from_str(&parcalar.concat()).unwrap();
    assert_eq!(j["bicim_surumu"], 3);
    let c: AllocationConfig = serde_json::from_value(j["config"].clone()).unwrap();
    assert_eq!(c, r.config);
    let m = j["atama"]["m"].as_f64().unwrap();
    assert_eq!(m.to_bits(), r.atama.m.to_bits());
    assert!(j["atama"]["gruplar"].is_array());
    assert!(j.get("rapor").is_none());
    for k in [
        "sayfalar",
        "kriter",
        "plan",
        "girdi_sha256",
        "veri_ozetleri",
        "atama_sutunlari",
    ] {
        assert!(j.get(k).is_some(), "{k}");
    }
    for p in &parcalar {
        assert!(p.encode_utf16().count() <= JSON_HUCRE_SINIRI);
    }
}

#[test]
fn uzun_json_hucrelere_bolunur() {
    use equiset_core::io::sonuc::json_parcala;
    let mut s = String::new();
    while s.encode_utf16().count() < 70_000 {
        s.push_str("çğıöşü İ🙂abc🙂");
    }
    let p = json_parcala(&s, JSON_HUCRE_SINIRI);
    assert!(p.len() >= 3);
    for x in &p {
        assert!(x.encode_utf16().count() <= JSON_HUCRE_SINIRI);
        assert!(!x.is_empty());
    }
    assert_eq!(p.concat(), s);
    // Sınırda vekil çifti bölünmez: sınır 3, "a🙂" -> ["a", "🙂"] (2 birim sığar).
    assert_eq!(json_parcala("aa🙂", 3), vec!["aa", "🙂"]);
    assert_eq!(json_parcala("", 3), Vec::<String>::new());
}

#[test]
fn denge_sayfasi_satirlari_rapora_uyar() {
    let r = kucuk(7);
    let bayt = sonuc_yaz(&r).unwrap();
    let s = satirlar(&bayt, SayfaGorevi::Denge);
    let genel: Vec<(String, String)> = s
        .iter()
        .take_while(|x| !matches!(&x[0], Data::Empty))
        .skip(1)
        .map(|x| (metin(&x[0]), metin(&x[2])))
        .collect();
    let m = genel.iter().find(|(k, _)| k == "m").unwrap();
    assert_eq!(m.1, sayi_metni(r.atama.m));
    assert_eq!(
        genel.iter().map(|(k, _)| k.as_str()).collect::<Vec<_>>(),
        ["m", "a", "r", "k", "p_a", "cekim", "n_t", "n_c"]
    );
    let bas = s
        .iter()
        .position(|x| matches!(&x[0], Data::String(a) if a == "Değişken"))
        .unwrap();
    let tablo = &s[bas + 1..];
    assert_eq!(tablo.len(), r.rapor.satirlar.len());
    for (x, y) in tablo.iter().zip(&r.rapor.satirlar) {
        assert_eq!(metin(&x[0]), y.gorunen_ad(Dil::Tr));
        assert_eq!(
            metin(&x[1]),
            y.duzey
                .as_ref()
                .map(|d| d.goster(Dil::Tr).into_owned())
                .unwrap_or_default()
        );
    }
}

#[test]
fn cok_uzun_uyari_kisaltilir_json_tam_kalir() {
    use equiset_core::Uyari;
    let mut r = kucuk(7);
    r.uyarilar.push(Uyari::SayiOlmayanDeger {
        sutun: "Puan".into(),
        satirlar: (100_000..108_000).collect(),
    });
    let tam = serde_json::to_string(r.uyarilar.last().unwrap()).unwrap();
    assert!(tam.encode_utf16().count() > 40_000);

    let bayt = sonuc_yaz(&r).unwrap();
    let b = bloklar(&bayt);
    let uyari_blogu = &b[b.len() - 2];
    let hucre = metin(&uyari_blogu.last().unwrap()[1]);
    assert!(hucre.encode_utf16().count() <= 32_767);
    assert!(hucre.ends_with("(kısaltıldı; tam değer yapılandırma JSON'unda)"));

    let parcalar: Vec<String> = b.last().unwrap().iter().map(|s| metin(&s[2])).collect();
    let j: serde_json::Value = serde_json::from_str(&parcalar.concat()).unwrap();
    let u: Vec<Uyari> = serde_json::from_value(j["uyarilar"].clone()).unwrap();
    assert_eq!(u, r.uyarilar);
    assert!(j["atama_basliklari"].is_array() && j["degiskenler"].is_array());
}

#[test]
fn cok_uzun_tabaka_etiketi_kisaltilir_json_tam_kalir() {
    // İki tabaka sütunu, düzey adları 20.001 birim: birleşik etiket 40.005 birim olur.
    let d = |on: char, son: char| format!("{}{son}", on.to_string().repeat(20_000));
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    for (c, h) in ["Kimlik", "Puan", "T1", "T2"].iter().enumerate() {
        ws.write_string(0, c as u16, *h).unwrap();
    }
    for i in 0..40u32 {
        let r = i + 1;
        ws.write_number(r, 0, f64::from(r)).unwrap();
        ws.write_number(r, 1, f64::from((i * 7) % 11)).unwrap();
        ws.write_string(r, 2, d('x', if i % 2 == 0 { 'A' } else { 'B' }))
            .unwrap();
        ws.write_string(r, 3, d('y', if (i / 2) % 2 == 0 { 'C' } else { 'D' }))
            .unwrap();
    }
    let bayt = wb.save_to_buffer().unwrap();
    let c = yapilandirma(&bayt, "Sheet1", &[Id, Numeric, Stratum, Stratum], 4, 4, 5);
    let r = calistir(&bayt, c);
    assert!(r.plan.etkin);
    assert!(
        r.plan
            .tabakalar
            .iter()
            .all(|t| t.etiket.goster(Dil::Tr).encode_utf16().count() > 32_767)
    );

    let x = sonuc_yaz(&r).unwrap();
    let ek = "(kısaltıldı; tam değer yapılandırma JSON'unda)";
    // Atama: Tabaka sütunu (özgün 4 sütun + Satır no, Grup -> dizin 6).
    let atama = satirlar(&x, SayfaGorevi::Atama);
    assert_eq!(metin(&atama[0][6]), "Tabaka");
    let mut dolu = 0;
    for s in &atama[1..] {
        let t = metin(&s[6]);
        if !t.is_empty() {
            assert!(t.encode_utf16().count() <= 32_767);
            assert!(t.ends_with(ek), "kısaltma soneki yok");
            dolu += 1;
        }
    }
    assert_eq!(dolu, 40);
    // Parametreler: tabaka bloğu etiketleri kısaltılmış.
    for s in satirlar(&x, SayfaGorevi::Parametreler) {
        for h in &s {
            if let Data::String(t) = h {
                assert!(t.encode_utf16().count() <= 32_767);
            }
        }
    }
    // Yapılandırma JSON'u tam etiketleri taşır.
    let parcalar: Vec<String> = bloklar(&x)
        .last()
        .unwrap()
        .iter()
        .map(|s| metin(&s[2]))
        .collect();
    let j: serde_json::Value = serde_json::from_str(&parcalar.concat()).unwrap();
    let etiketler: Vec<TabakaEtiketi> = j["plan"]["tabakalar"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| serde_json::from_value(t["etiket"].clone()).unwrap())
        .collect();
    assert_eq!(
        etiketler,
        r.plan
            .tabakalar
            .iter()
            .map(|t| t.etiket.clone())
            .collect::<Vec<_>>()
    );
}

/// Kullanılmayan sütunda sonlu olmayan girdi hücresi (`<v>1E+309</v>`; Excel sayı olarak
/// saklayamaz): ayrıştırma `HATALI_HUCRE` uyarısı verir, hücre metne çevrilir (özgün metin
/// calamine'den alınamadığından kanonik biçim `inf`), tüm atama tamamlanır, sonuç dosyası yazılır
/// ve geri okunur; Atama sayfasında hücre metindir. Girdi sentetiktir: Kimlik, Yaş, Not.
#[test]
fn sonlu_olmayan_kullanilmayan_hucre_metin_olarak_yazilir() {
    let bayt = oku("ozel/sonlu-olmayan-hucre.xlsx");
    let p = parse_sheet(&bayt, "S", 1).unwrap();
    assert!(
        p.warnings.contains(&Uyari::HataliHucre {
            sutun: "Not".into(),
            satirlar: vec![4]
        }),
        "{:?}",
        p.warnings
    );
    assert_eq!(p.rows[2].cells[2], Cell::String("inf".into()));

    let c = yapilandirma(&bayt, "S", &[Id, Numeric, Unused], 5, 5, 1);
    let mut a = Allocator::new(&bayt, c).unwrap();
    loop {
        if a.step(1000).unwrap().accepted {
            break;
        }
    }
    let r = a.finish().unwrap();
    assert!(r.sayfa.warnings.contains(&Uyari::HataliHucre {
        sutun: "Not".into(),
        satirlar: vec![4]
    }));
    let sonuc = sonuc_yaz(&r).expect("sonuç yazılmalı");
    parametreler_oku(&sonuc).expect("Parametreler okunmalı");
    let atama = parse_sheet(&sonuc, &sayfa_adi(&sonuc, SayfaGorevi::Atama), 1)
        .expect("Atama sayfası okunmalı");
    let j = atama.headers.iter().position(|h| h == "Not").unwrap();
    assert_eq!(atama.rows[2].cells[j], Cell::String("inf".into()));
}

/// `sonlu-olmayan-hucre.xlsx` (sayfa `S`: Kimlik, Yaş, Not; `Not` 4. satırda sonlu olmayan hücre).
fn sonlu_olmayan(not_rolu: Role) -> AllocationResult {
    let b = oku("ozel/sonlu-olmayan-hucre.xlsx");
    let c = yapilandirma(&b, "S", &[Id, Numeric, not_rolu], 5, 5, 1);
    calistir(&b, c)
}

fn kodlar(r: &AllocationResult) -> Vec<&'static str> {
    r.uyarilar.iter().map(Uyari::kod).collect()
}

#[test]
fn kullanilan_sutunun_okuma_uyarisi_sonucta() {
    let r = sonlu_olmayan(Categorical);
    assert_eq!(
        r.uyarilar.first(),
        Some(&Uyari::HataliHucre {
            sutun: "Not".into(),
            satirlar: vec![4]
        }),
        "{:?}",
        r.uyarilar
    );
    let bayt = sonuc_yaz(&r).unwrap();
    let uyari_satiri = satirlar(&bayt, SayfaGorevi::Parametreler)
        .into_iter()
        .any(|s| matches!(&s[0], Data::String(a) if a == "HATALI_HUCRE"));
    assert!(
        uyari_satiri,
        "Parametreler uyarı tablosunda HATALI_HUCRE yok"
    );
}

#[test]
fn kullanilmayan_sutunun_okuma_uyarisi_ozetlenir() {
    let r = sonlu_olmayan(Unused);
    let kod = kodlar(&r);
    assert!(!kod.contains(&"HATALI_HUCRE"), "{:?}", r.uyarilar);
    assert!(
        r.uyarilar.contains(&Uyari::KullanilmayanSutunUyarilari {
            uyari_sayisi: 1,
            sutun_sayisi: 1
        }),
        "{:?}",
        r.uyarilar
    );
    // Ham okuma uyarısı yine de `sayfa`'da durur.
    assert!(r.sayfa.warnings.iter().any(|u| u.kod() == "HATALI_HUCRE"));
}

#[test]
fn sutunsuz_okuma_uyarisi_tam_yazilir() {
    let b = oku("birlesik-hucreler.xlsx");
    let mut c = yapilandirma(&b, "Sheet1", &[Id, Numeric, Numeric, Unused], 7, 8, 1);
    let p = parse_sheet(&b, "Sheet1", 2).unwrap();
    c.header_row = 2;
    for (s, h) in c.columns.iter_mut().zip(&p.headers) {
        s.header = h.clone();
    }
    let r = calistir(&b, c);
    assert!(
        r.uyarilar
            .contains(&Uyari::BirlesikHucre { bolge_sayisi: 3 }),
        "{:?}",
        r.uyarilar
    );
}

#[test]
fn okuma_uyarilari_once() {
    // Boş satır (okuma uyarısı BOS_SATIR) + eksik Yaş değeri (kodlama uyarısı, "Gruplara alma").
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    ws.write_string(0, 0, "Kimlik").unwrap();
    ws.write_string(0, 1, "Yaş").unwrap();
    for i in 1..=13u32 {
        ws.write_number(i, 0, f64::from(i)).unwrap();
        if i != 4 {
            ws.write_number(i, 1, f64::from(20 + i * 3 % 7)).unwrap();
        }
    }
    ws.write_number(15, 0, 99.0).unwrap();
    ws.write_number(15, 1, 30.0).unwrap();
    let b = wb.save_to_buffer().unwrap();
    let mut c = yapilandirma(&b, "Sheet1", &[Id, Numeric], 6, 6, 1);
    c.missing = MissingMethod::ExcludeRows;
    let r = calistir(&b, c);
    let kod = kodlar(&r);
    let bos = kod
        .iter()
        .position(|k| *k == "BOS_SATIR")
        .expect("BOS_SATIR");
    let eksik = kod
        .iter()
        .position(|k| *k == "EKSIK_NEDENIYLE_DISARIDA")
        .expect("EKSIK_NEDENIYLE_DISARIDA");
    assert!(bos < eksik, "{kod:?}");
}

// ---------------------------------------------------------------------------------------------
// Dosyanın dili (plan Görev 13; spec §4.2–4.4; metin tablosu bölüm 3, K7, K11): sayfa adları,
// başlıklar, Ayar sütunu, test adları ve çakışma eki dosyanın dilinde (`config.dil`). Makine
// anahtarları (A sütunu, alt tablo başlıkları) ve JSON alan adları iki dilde aynıdır.

/// `kucuk` senaryosunun verilen dildeki sonucu (12 + 12: bir kişi gruplara alınmaz); grup adları
/// varsayılan çiftse dile uyar.
fn kucuk_dilde(dil: Dil) -> AllocationResult {
    let b = oku("ornek-kucuk.xlsx");
    let mut c = yapilandirma(
        &b,
        "Katılımcılar",
        &[Id, Numeric, Categorical, Unused, Stratum, Unused],
        12,
        12,
        7,
    );
    c.dil = dil;
    c.group_labels = equiset_core::dile_uyan_etiketler(&c.group_labels, dil);
    calistir(&b, c)
}

/// Bir sayfanın bütün metin hücreleri.
fn metin_hucreleri(bayt: &[u8], gorev: SayfaGorevi) -> Vec<String> {
    satirlar(bayt, gorev)
        .into_iter()
        .flatten()
        .filter_map(|h| match h {
            Data::String(s) => Some(s),
            _ => None,
        })
        .collect()
}

#[test]
fn ingilizce_dosyanin_sayfa_adlari() {
    let bayt = sonuc_yaz(&kucuk_dilde(Dil::En)).unwrap();
    let wb: Xlsx<_> = open_workbook_from_rs(Cursor::new(bayt.clone())).unwrap();
    // APA sayfalarının ikisi her dilde dosyada kalır; adları her dilde aynıdır.
    assert_eq!(
        wb.sheet_names(),
        vec![
            "Assignment",
            "Balance report",
            "Parameters",
            "APA Tablo",
            "APA Table"
        ]
    );
    // Parametreler'deki eşleme dosyadaki adları söyler; anahtarlar dilden bağımsız.
    assert_eq!(
        deger(&bayt, "sayfalar"),
        r#"{"atama":"Assignment","denge":"Balance report","parametreler":"Parameters","apa_tr":"APA Tablo","apa_en":"APA Table"}"#
    );
    let p = parametreler_oku(&bayt).unwrap();
    assert_eq!(p.sayfalar.get(&SayfaGorevi::Atama).unwrap(), "Assignment");
}

#[test]
fn ingilizce_dosyanin_basliklari_ve_aciklamalari() {
    let r = kucuk_dilde(Dil::En);
    let bayt = sonuc_yaz(&r).unwrap();

    // Atama: eklenen dört sütun (K7 donmuş adlar).
    let atama = satirlar(&bayt, SayfaGorevi::Atama);
    let n = r.sayfa.headers.len();
    let ek: Vec<String> = atama[0][n..].iter().map(metin).collect();
    assert_eq!(
        ek,
        ["Row number", "Group", "Stratum", "Reason not assigned"]
    );
    let grup: Vec<String> = atama[1..].iter().map(|s| metin(&s[n + 1])).collect();
    assert!(grup.iter().any(|g| g == "Treatment") && grup.iter().any(|g| g == "Control"));
    assert_eq!(grup.iter().filter(|g| *g == "Not assigned").count(), 1);
    assert!(
        atama[1..]
            .iter()
            .any(|s| metin(&s[n + 3]) == "Left out at random")
    );

    // Denge raporu: üç sütunun başlığı, Ayar sütunu ve tablo başlıkları.
    let denge = satirlar(&bayt, SayfaGorevi::Denge);
    let ilk: Vec<String> = denge[0][..3].iter().map(metin).collect();
    assert_eq!(ilk, ["Key", "Setting", "Value"]);
    let ayar: Vec<(String, String)> = denge[1..9]
        .iter()
        .map(|s| (metin(&s[0]), metin(&s[1])))
        .collect();
    assert_eq!(
        ayar,
        [
            ("m", "Imbalance criterion (M)"),
            ("a", "Threshold (a)"),
            ("r", "Criterion rank (r)"),
            ("k", "Number of variable columns (k)"),
            ("p_a", "Acceptance probability (nominal, χ² approximation)"),
            ("cekim", "Number of draws"),
            ("n_t", "Treatment group size"),
            ("n_c", "Control group size"),
        ]
        .map(|(a, b)| (a.to_string(), b.to_string()))
    );
    let tablo: Vec<String> = denge[10].iter().map(metin).collect();
    assert_eq!(
        tablo,
        [
            "Variable",
            "Category",
            "Treatment",
            "Control",
            "SMD",
            "|SMD| ≥ 0.1",
            "p-value",
            "Test",
            "Missing (T/C)"
        ]
    );
    let testler: Vec<String> = denge[11..]
        .iter()
        .map(|s| metin(&s[7]))
        .filter(|t| !t.is_empty())
        .collect();
    assert!(!testler.is_empty());
    for t in &testler {
        assert!(
            [
                "Welch t",
                "Chi-square",
                "Fisher exact",
                "Permutation (10,000)"
            ]
            .contains(&t.as_str()),
            "{t}"
        );
    }

    // Parametreler: başlık ve Ayar sütunu İngilizce; A sütunu ve değerler makine içindir.
    let b = bloklar(&bayt);
    let ilk: Vec<String> = b[0][0][..3].iter().map(metin).collect();
    assert_eq!(ilk, ["Key", "Setting", "Value"]);
    let aciklama = |anahtar: &str| -> String {
        b[0].iter()
            .find(|s| metin(&s[0]) == anahtar)
            .map(|s| metin(&s[1]))
            .unwrap_or_else(|| panic!("{anahtar}"))
    };
    for (anahtar, beklenen) in [
        ("bicim_surumu", "Format version"),
        ("dil", "File language"),
        ("sayfalar", "Sheet names (role → name)"),
        ("tohum", "Seed"),
        (
            "eksik_veri_yontemi",
            "Missing data: mean and missing indicator",
        ),
        ("grup_etiketi_deney", "Treatment group label"),
        ("tabakalama_durumu", "Stratification: active"),
        ("atama_sutun_satir_no", "Row number"),
        ("atama_basliklari", "Assignment sheet headers"),
    ] {
        assert_eq!(aciklama(anahtar), beklenen, "{anahtar}");
    }
    assert_eq!(deger(&bayt, "dil"), "en");
    assert_eq!(deger(&bayt, "atama_sutun_grup"), "Group");
    let json_satiri = b
        .iter()
        .flatten()
        .find(|s| matches!(&s[0], Data::String(a) if a == "yapilandirma_json_1"))
        .unwrap();
    assert_eq!(
        metin(&json_satiri[1]),
        "Configuration JSON, part 1/1 — concatenate the parts in order"
    );
    let p = parametreler_oku(&bayt).unwrap();
    assert_eq!(
        p.atama_sutunlari.satir_no, "Row number",
        "makine JSON'u dosyadaki başlıkları söyler"
    );
    assert_eq!(&p.atama_basliklari[n..], ek.as_slice());
}

/// İngilizce dosyada Türkçe Excel metni, Türkçe dosyada İngilizce Excel metni yok (iki dilde aynı
/// olan metinler — "Welch t", "SMD", "Test" — dışında).
#[test]
fn dosyada_oteki_dilin_excel_metni_yok() {
    let excel = |m: &equiset_core::metin::Metinler| -> Vec<(&'static str, String)> {
        alanlar(m)
            .into_iter()
            .filter(|(ad, _)| ad.starts_with("ExcelMetinleri.") || ad.starts_with("SayfaAdlari."))
            .collect()
    };
    let (tr, en) = (excel(&TR), excel(&EN));
    assert_eq!(tr.len(), en.len());
    let farkli: Vec<(String, String)> = tr
        .into_iter()
        .zip(en)
        .filter(|((_, t), (_, e))| t != e)
        .map(|((_, t), (_, e))| (t, e))
        .collect();
    assert!(farkli.len() > 50, "{}", farkli.len());
    for (dil, yasak) in [
        (Dil::En, farkli.iter().map(|(t, _)| t).collect::<Vec<_>>()),
        (Dil::Tr, farkli.iter().map(|(_, e)| e).collect()),
    ] {
        let r = kucuk_dilde(dil);
        let bayt = sonuc_yaz(&r).unwrap();
        let wb: Xlsx<_> = open_workbook_from_rs(Cursor::new(bayt.clone())).unwrap();
        for ad in wb.sheet_names() {
            assert!(!yasak.contains(&&ad), "{dil:?}: sayfa adı {ad}");
        }
        for g in [
            SayfaGorevi::Atama,
            SayfaGorevi::Denge,
            SayfaGorevi::Parametreler,
        ] {
            for h in metin_hucreleri(&bayt, g) {
                // Grup adları ("Deney"/"Treatment") dile uyar; öteki dilin adı kalmaz.
                assert!(!yasak.contains(&&h), "{dil:?} {g:?}: {h}");
            }
        }
    }
}

/// K11: eklenen Atama sütununun adı girdi başlığıyla çakışırsa ek dosyanın dilindedir; çakışma da
/// dosyanın dilindeki adlarla denetlenir ("Group" İngilizce dosyada çakışır, Türkçede çakışmaz).
#[test]
fn cakisma_eki_dosyanin_dilinde() {
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    for (c, b) in ["Kimlik", "Group", "Group (assignment)", "Row number", "Yaş"]
        .iter()
        .enumerate()
    {
        ws.write_string(0, c as u16, *b).unwrap();
    }
    for i in 1..=12u32 {
        ws.write_number(i, 0, f64::from(i)).unwrap();
        ws.write_string(i, 1, "x").unwrap();
        ws.write_string(i, 2, "y").unwrap();
        ws.write_number(i, 3, f64::from(i)).unwrap();
        ws.write_number(i, 4, f64::from(20 + i * 3 % 7)).unwrap();
    }
    let b = wb.save_to_buffer().unwrap();
    let roller = [Id, Unused, Unused, Unused, Numeric];
    let ek = |dil: Dil| -> Vec<String> {
        let mut c = yapilandirma(&b, "Sheet1", &roller, 6, 6, 1);
        c.dil = dil;
        let bayt = sonuc_yaz(&calistir(&b, c)).unwrap();
        let p = parametreler_oku(&bayt).unwrap();
        let ust: Vec<String> = satirlar(&bayt, SayfaGorevi::Atama)[0][5..]
            .iter()
            .map(metin)
            .collect();
        assert_eq!(&p.atama_basliklari[5..], ust.as_slice(), "{dil:?}");
        ust
    };
    assert_eq!(
        ek(Dil::En),
        [
            "Row number (assignment)",
            "Group (assignment 2)",
            "Stratum",
            "Reason not assigned"
        ]
    );
    assert_eq!(
        ek(Dil::Tr),
        ["Satır no", "Grup", "Tabaka", "Atanmama nedeni"]
    );
}
