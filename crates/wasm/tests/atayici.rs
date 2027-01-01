//! `Atayici` ve `analyzeSheet` bağlamalarının JS dışı iç işlevleri (yerel rlib testi).

#[path = "../../core/tests/ortak/mod.rs"]
mod ortak;

use calamine::{Data, Reader, Xlsx, open_workbook_from_rs};
use equiset_core::Role::{Categorical, Id, Numeric, Unused};
use equiset_core::apa::{ApaBicimi, apa_tablosu};
use equiset_core::io::sayfa::{SayfaGorevi, parametreler_sayfasi, sayfa_bul};
use equiset_core::{
    AcceptanceProb, Alfa, AllocationConfig, AllocationResult, Allocator, MissingMethod,
    SheetSchema, alfa_ile, analyze_sheet, parametreler_oku, parse_sheet, sonuc_yaz,
};
use equiset_wasm::ic::{IcAtayici, analiz_json, atayici_yeni};
use ortak::{kimlik, sutunlar};
use sha2::{Digest, Sha256};
use std::io::Cursor;

const KUCUK: &[u8] = include_bytes!("../../../testdata/ornek-kucuk.xlsx");
const A_KUCUK: &str = include_str!("../../../testdata/altin/1c-ornek_kucuk.json");
const SAYFA: &str = "Katılımcılar";

/// `crates/core/tests/altin.rs`'teki `ornek_kucuk` senaryosunun yapılandırması.
fn ornek_kucuk() -> AllocationConfig {
    let p = parse_sheet(KUCUK, SAYFA, 1).unwrap();
    let roller = [Id, Numeric, Categorical, Unused, Unused, Unused];
    AllocationConfig {
        input_name: "altin.xlsx".into(),
        sheet: SAYFA.into(),
        header_row: 1,
        kimlik_sutunu: kimlik(&roller),
        columns: sutunlar(&p.headers, &roller),
        n_t: 10,
        n_c: 10,
        group_labels: ("Deney".into(), "Kontrol".into()),
        p_a: AcceptanceProb::P05,
        alfa: Alfa::A05,
        missing: MissingMethod::MeanIndicator,
        seed: 1,
        created_at_unix_ms: 1_700_000_000_000,
        dil: equiset_core::Dil::Tr,
    }
}

fn kanonik() -> String {
    serde_json::to_string(&ornek_kucuk()).unwrap()
}

fn sha(b: &[u8]) -> String {
    Sha256::digest(b)
        .iter()
        .map(|x| format!("{x:02x}"))
        .collect()
}

/// Kabul edene dek `dilim`lik adımlarla sürer ve sonucun xlsx'ini döner.
fn kos(json: &str, dilim: u32) -> Vec<u8> {
    let mut a = atayici_yeni(KUCUK, json).unwrap();
    let mut onceki = 0;
    loop {
        let p = a.step(dilim).unwrap();
        assert!(p.cekim > onceki, "her adım ilerlemeli");
        onceki = p.cekim;
        if p.kabul {
            break;
        }
    }
    // α = 0,05 (ilk öğe) yapılandırmanın kendi α'sıdır.
    a.finish().unwrap().sonuclar.swap_remove(0).xlsx_tr
}

fn dogrudan_sonuc() -> AllocationResult {
    let mut a = Allocator::new(KUCUK, ornek_kucuk()).unwrap();
    assert!(a.step(u32::MAX).unwrap().accepted);
    a.finish().unwrap()
}

fn dogrudan() -> Vec<u8> {
    sonuc_yaz(&dogrudan_sonuc()).unwrap()
}

/// Bir sayfanın bütün hücreleri, satır satır (`Data`'nın `Debug` yazımı).
fn sayfa_dokumu(xlsx: &[u8], gorev: SayfaGorevi) -> Vec<Vec<String>> {
    let mut wb: Xlsx<_> = open_workbook_from_rs(Cursor::new(xlsx)).unwrap();
    let ad = sayfa_bul(&wb, gorev, None).unwrap();
    let r = wb.worksheet_range(&ad).unwrap();
    r.rows()
        .map(|s| s.iter().map(|d| format!("{d:?}")).collect())
        .collect()
}

#[test]
fn finish_uc_alfa_doner() {
    let mut a = atayici_yeni(KUCUK, &kanonik()).unwrap();
    assert!(a.step(u32::MAX).unwrap().kabul);
    let s = a.finish().unwrap();
    let alfalar: Vec<&str> = s.sonuclar.iter().map(|o| o.alfa.as_str()).collect();
    assert_eq!(alfalar, ["0.05", "0.01", "0.001"]);
    let r = dogrudan_sonuc();
    for (o, alfa) in s.sonuclar.iter().zip(Alfa::HEPSI) {
        // Her dosya çekirdeğin o α ile yazdığı dosyayla bayt bayt aynı.
        assert_eq!(
            o.xlsx_tr,
            sonuc_yaz(&alfa_ile(&r, alfa)).unwrap(),
            "{}",
            o.alfa
        );
        assert_eq!(parametreler_oku(&o.xlsx_tr).unwrap().config.alfa, alfa);
        // APA tabloları o α ile: üç biçim, Karar başlığında α'nın metni.
        // Varsayılan grup adları biçimin dilinden gelir (Görev 13b); beklenen aynı işlevle kurulur.
        let apa: serde_json::Value = serde_json::from_str(&o.apa_tr).unwrap();
        assert_eq!(apa.as_object().unwrap().len(), 3);
        let beklenen =
            serde_json::to_value(apa_tablosu(&alfa_ile(&r, alfa), ApaBicimi::En)).unwrap();
        assert_eq!(apa["en"], beklenen, "{}", o.alfa);
    }
    // Üç dosya ayrı; Atama ve Denge raporu sayfaları aynı.
    let [x05, x01, x001] = [0, 1, 2].map(|i| &s.sonuclar[i].xlsx_tr);
    assert_ne!(x05, x01);
    assert_ne!(x05, x001);
    assert_ne!(x01, x001);
    for sayfa in [SayfaGorevi::Atama, SayfaGorevi::Denge] {
        let d = sayfa_dokumu(x05, sayfa);
        assert!(!d.is_empty());
        assert_eq!(d, sayfa_dokumu(x01, sayfa), "{sayfa:?}");
        assert_eq!(d, sayfa_dokumu(x001, sayfa), "{sayfa:?}");
    }
    // Parametreler'de fark yalnızca `alfa` alanında.
    let p05 = parametreler_oku(x05).unwrap();
    for x in [x01, x001] {
        let mut p = parametreler_oku(x).unwrap();
        assert_ne!(p.config.alfa, p05.config.alfa);
        p.config.alfa = p05.config.alfa;
        assert_eq!(p, p05);
    }
}

#[test]
fn atayici_cekirdekle_ayni_bayt() {
    let xlsx = kos(&kanonik(), 7);
    assert_eq!(xlsx, dogrudan());
    let altin: serde_json::Value = serde_json::from_str(A_KUCUK).unwrap();
    assert_eq!(sha(&xlsx), altin["xlsx_sha256"].as_str().unwrap());
}

#[test]
fn dilim_boyundan_bagimsiz() {
    let j = kanonik();
    let a = kos(&j, 1);
    assert_eq!(a, kos(&j, 2000));
    assert_eq!(a, kos(&j, u32::MAX));
}

/// Parametreler sayfasındaki `yapilandirma_json_*` parçalarının birleşimi.
fn yapilandirma_json(xlsx: &[u8]) -> String {
    let mut wb: Xlsx<_> = open_workbook_from_rs(Cursor::new(xlsx)).unwrap();
    let ad = parametreler_sayfasi(&mut wb).unwrap();
    let r = wb.worksheet_range(&ad).unwrap();
    let mut parcalar = String::new();
    for satir in r.rows() {
        if let Some(Data::String(k)) = satir.first()
            && k.starts_with("yapilandirma_json_")
        {
            match &satir[2] {
                Data::String(s) => parcalar.push_str(s),
                d => panic!("beklenmeyen hücre: {d:?}"),
            }
        }
    }
    assert!(!parcalar.is_empty());
    parcalar
}

#[test]
fn kanonik_yapilandirma_yazilir() {
    let a = kanonik();
    // Alan sırası karıştırılmış (serde_json::Value anahtarları alfabetik sıralar), girintili
    // ve kaçışlı biçim.
    let deger: serde_json::Value = serde_json::from_str(&a).unwrap();
    let b = serde_json::to_string_pretty(&deger)
        .unwrap()
        .replace(SAYFA, "Kat\\u0131l\\u0131mc\\u0131lar")
        .replace("Öğrenim", "\\u00d6\\u011frenim");
    assert_ne!(a, b);
    assert!(b.contains("\\u0131") && b.contains('\n'));
    assert!(!b.starts_with("{\"input_name\""));
    let xa = kos(&a, 100);
    let xb = kos(&b, 100);
    assert_eq!(xa, xb);
    let tam = yapilandirma_json(&xa);
    let beklenen = format!("\"config\":{a},\"kriter\":");
    assert!(tam.contains(&beklenen), "kanonik yapılandırma yok: {tam}");
}

#[test]
fn finish_sonrasi_gecersiz_durum() {
    let mut a: IcAtayici = atayici_yeni(KUCUK, &kanonik()).unwrap();
    assert!(a.step(u32::MAX).unwrap().kabul);
    let s = a.finish().unwrap();
    assert_eq!(s.sonuclar.len(), 3);
    assert!(
        s.sonuclar
            .iter()
            .all(|o| !o.xlsx_tr.is_empty() && !o.xlsx_en.is_empty())
    );
    let r: serde_json::Value = serde_json::from_str(&s.rapor).unwrap();
    assert!(r["satirlar"].is_array());
    let u: serde_json::Value = serde_json::from_str(&s.uyarilar).unwrap();
    assert!(u.is_array());
    let k: serde_json::Value = serde_json::from_str(&s.kriter).unwrap();
    assert!(k["p_a"].is_number());
    let apa: serde_json::Value = serde_json::from_str(&s.sonuclar[0].apa_tr).unwrap();
    for anahtar in ["tr_virgul", "tr_nokta", "en"] {
        assert!(!apa[anahtar]["satirlar"].as_array().unwrap().is_empty());
    }
    assert_eq!(apa.as_object().unwrap().len(), 3);
    // Ekran değerleri iki dilde (Görev 15a): aynı uzunluk; Türkçede virgül, İngilizcede nokta.
    let g_tr: serde_json::Value = serde_json::from_str(&s.grafik_tr).unwrap();
    let g_en: serde_json::Value = serde_json::from_str(&s.grafik_en).unwrap();
    for g in [&g_tr, &g_en] {
        assert_eq!(
            g.as_array().unwrap().len(),
            r["satirlar"].as_array().unwrap().len()
        );
    }
    let farklar = |g: &serde_json::Value| -> Vec<String> {
        g.as_array()
            .unwrap()
            .iter()
            .map(|d| d["fark"].as_str().unwrap().to_string())
            .filter(|f| f != "—")
            .collect()
    };
    let (f_tr, f_en) = (farklar(&g_tr), farklar(&g_en));
    assert!(!f_tr.is_empty());
    for (t, e) in f_tr.iter().zip(&f_en) {
        assert!(t.contains(',') && !t.contains('.'), "{t}");
        assert_eq!(*e, t.replace(',', "."));
    }
    assert_eq!(a.finish().unwrap_err().kod, "GECERSIZ_DURUM");
    assert_eq!(a.step(1).unwrap_err().kod, "GECERSIZ_DURUM");
    let h = a.kriter().unwrap_err();
    assert_eq!(h.kod, "GECERSIZ_DURUM");
    // Ayrıntı metin kümesinden, iki dilde; anahtar alanın adıdır.
    assert_eq!(
        h.alanlar.ayrinti_anahtari.as_deref(),
        Some("gecersiz_durum")
    );
    assert_eq!(h.ayrinti_tr, equiset_core::metin::TR.ayrinti.gecersiz_durum);
    assert_eq!(h.ayrinti_en, equiset_core::metin::EN.ayrinti.gecersiz_durum);
}

#[test]
fn kabulsuz_finish_durumu_bozmaz() {
    let mut a = atayici_yeni(KUCUK, &kanonik()).unwrap();
    // Henüz çekim yok: KABUL_YOK, ama nesne kullanılabilir kalır.
    assert_eq!(a.finish().unwrap_err().kod, "KABUL_YOK");
    let k: serde_json::Value = serde_json::from_str(&a.kriter().unwrap()).unwrap();
    assert!(k["k"].is_number());
    assert!(a.step(u32::MAX).unwrap().kabul);
    assert!(a.finish().is_ok());
}

#[test]
fn bozuk_json_gecersiz_yapilandirma() {
    for j in [
        "{".to_string(),
        kanonik().replace("\"seed\":\"1\"", "\"seed\":1"),
        kanonik().replacen('{', "{\"fazla\":1,", 1),
        kanonik().replace("\"p_a\":\"0.05\"", "\"p_a\":\"0.02\""),
    ] {
        match atayici_yeni(KUCUK, &j) {
            Ok(_) => panic!("hata bekleniyordu: {j}"),
            Err(h) => assert_eq!(h.kod, "GECERSIZ_YAPILANDIRMA", "{j}"),
        }
    }
}

#[test]
fn cekirdek_hatasi_kodu_gecer() {
    let mut c = ornek_kucuk();
    c.group_labels = ("Atanmadı".into(), "Kontrol".into());
    match atayici_yeni(KUCUK, &serde_json::to_string(&c).unwrap()) {
        Ok(_) => panic!("hata bekleniyordu"),
        Err(h) => {
            assert_eq!(h.kod, "GECERSIZ_YAPILANDIRMA");
            assert!(h.ayrinti_tr.contains("Atanmadı"));
            assert!(h.ayrinti_en.contains("Atanmadı"));
            assert_eq!(
                h.alanlar.ayrinti_anahtari.as_deref(),
                Some("etiket_ayrilmis")
            );
        }
    }
    match atayici_yeni(b"", &kanonik()) {
        Ok(_) => panic!("hata bekleniyordu"),
        Err(h) => assert_eq!(h.kod, "BOS_DOSYA"),
    }
}

#[test]
fn analiz_json_gidis_donus() {
    let metin = analiz_json(KUCUK, SAYFA, 1).unwrap();
    let geri: SheetSchema = serde_json::from_str(&metin).unwrap();
    assert_eq!(geri, analyze_sheet(KUCUK, SAYFA, 1).unwrap());
    assert_eq!(analiz_json(KUCUK, "Yok", 1).unwrap_err().kod, "SAYFA_YOK");
}
