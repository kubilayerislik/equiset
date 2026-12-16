//! `Atayici` ve `analyzeSheet` bağlamalarının JS dışı iç işlevleri (yerel rlib testi).

use calamine::{Data, Reader, Xlsx, open_workbook_from_rs};
use equiset_core::Role::{Categorical, Id, Numeric, Unused};
use equiset_core::{
    AcceptanceProb, AllocationConfig, Allocator, ColumnSpec, MissingMethod, OndalikAyirici,
    SheetSchema, analyze_sheet, parse_sheet, sonuc_yaz,
};
use equiset_wasm::ic::{IcAtayici, analiz_json, atayici_yeni};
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
        columns: p
            .headers
            .iter()
            .zip(roller)
            .enumerate()
            .map(|(i, (h, r))| ColumnSpec {
                index: i as u32,
                header: h.clone(),
                role: r,
                merges: vec![],
                ondalik_ayirici: OndalikAyirici::Otomatik,
            })
            .collect(),
        n_t: 10,
        n_c: 10,
        group_labels: ("Deney".into(), "Kontrol".into()),
        p_a: AcceptanceProb::P05,
        missing: MissingMethod::MeanIndicator,
        seed: 1,
        created_at_unix_ms: 1_700_000_000_000,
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
    a.finish().unwrap().xlsx
}

fn dogrudan() -> Vec<u8> {
    let mut a = Allocator::new(KUCUK, ornek_kucuk()).unwrap();
    assert!(a.step(u32::MAX).unwrap().accepted);
    sonuc_yaz(&a.finish().unwrap()).unwrap()
}

#[test]
fn atayici_cekirdekle_ayni_bayt() {
    let xlsx = kos(&kanonik(), 7);
    assert_eq!(xlsx, dogrudan());
    // v0.3.1 geçiş modu: altın dosyalar Görev 11'de tek seferde yenilenir (bkz. core
    // `tests/altin.rs` `V031_GECIS`); o zamana kadar yalnızca doğrudan çekirdek çıktısıyla eşitlik.
    if V031_GECIS {
        return;
    }
    let altin: serde_json::Value = serde_json::from_str(A_KUCUK).unwrap();
    assert_eq!(sha(&xlsx), altin["xlsx_sha256"].as_str().unwrap());
}

/// v0.3.1 geçiş modu; Görev 11'de `false` yapılır.
const V031_GECIS: bool = true;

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
    let r = wb.worksheet_range("Parametreler").unwrap();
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
    assert!(!s.xlsx.is_empty());
    let r: serde_json::Value = serde_json::from_str(&s.rapor).unwrap();
    assert!(r["satirlar"].is_array());
    let u: serde_json::Value = serde_json::from_str(&s.uyarilar).unwrap();
    assert!(u.is_array());
    let k: serde_json::Value = serde_json::from_str(&s.kriter).unwrap();
    assert!(k["p_a"].is_number());
    let apa: serde_json::Value = serde_json::from_str(&s.apa).unwrap();
    for anahtar in ["tr_virgul", "tr_nokta", "en"] {
        assert!(!apa[anahtar]["satirlar"].as_array().unwrap().is_empty());
    }
    assert_eq!(apa.as_object().unwrap().len(), 3);
    let g: serde_json::Value = serde_json::from_str(&s.grafik).unwrap();
    assert_eq!(
        g.as_array().unwrap().len(),
        r["satirlar"].as_array().unwrap().len()
    );
    assert_eq!(a.finish().unwrap_err().kod, "GECERSIZ_DURUM");
    assert_eq!(a.step(1).unwrap_err().kod, "GECERSIZ_DURUM");
    assert_eq!(a.kriter().unwrap_err().kod, "GECERSIZ_DURUM");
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
            assert!(h.ayrinti.contains("Atanmadı"));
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
