//! Görev 32: `SonucView.eksik_sayilari`, çekirdeğin "gruplara alma" yönteminde gerçekten dışarıda
//! bıraktığı kişilerin sütun başına eksik sayılarıdır (sentetik veri; bir kişi iki sütunda eksik).

#[path = "../../core/tests/ortak/mod.rs"]
mod ortak;

use equiset_core::Role::{Categorical, Id, Numeric};
use equiset_core::uyari::Uyari;
use equiset_core::{
    AcceptanceProb, Alfa, AllocationConfig, AllocationResult, Allocator, Cell, MissingMethod, Tur,
    parse_sheet,
};
use equiset_wasm::SonucView;
use equiset_wasm::ic::atayici_yeni;
use ortak::{kimlik, sutunlar};
use rust_xlsxwriter::Workbook;

const SAYFA: &str = "Liste";
const SATIR: u32 = 60;

/// 60 satır: Kimlik, Cinsiyet (boşsuz), Yaş (sayı; 23–25. satırlar boş, 40. satırda sayı olmayan
/// metin "bilinmiyor"), Burs (Evet/Hayır; 0–23. satırlar boş). 23. satırda hem Yaş hem Burs boş;
/// çekirdek metin hücresini de eksik sayar: Yaş 4, Burs 24, dışarıda 24 + 4 − 1 = 27 kişi.
fn dosya() -> Vec<u8> {
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    ws.set_name(SAYFA).unwrap();
    for (c, b) in ["Kimlik", "Cinsiyet", "Yaş", "Burs"].iter().enumerate() {
        ws.write_string(0, c as u16, *b).unwrap();
    }
    for i in 0..SATIR {
        let r = i + 1;
        ws.write_string(r, 0, format!("K{:03}", i + 1)).unwrap();
        ws.write_string(r, 1, if i % 2 == 0 { "Kadın" } else { "Erkek" })
            .unwrap();
        if i == 40 {
            ws.write_string(r, 2, "bilinmiyor").unwrap();
        } else if !(23..=25).contains(&i) {
            ws.write_number(r, 2, f64::from(20 + i % 30)).unwrap();
        }
        if i >= 24 {
            ws.write_string(r, 3, if i % 3 == 0 { "Evet" } else { "Hayır" })
                .unwrap();
        }
    }
    wb.save_to_buffer().unwrap()
}

fn yapilandirma(b: &[u8], n: u32, eksik: MissingMethod) -> AllocationConfig {
    let p = parse_sheet(b, SAYFA, 1).unwrap();
    let roller = [Id, Categorical, Numeric, Categorical];
    AllocationConfig {
        input_name: "eksik.xlsx".into(),
        sheet: SAYFA.into(),
        header_row: 1,
        kimlik_sutunu: kimlik(&roller),
        columns: sutunlar(&p.headers, &roller),
        n_t: n,
        n_c: n,
        group_labels: ("Deney".into(), "Kontrol".into()),
        p_a: AcceptanceProb::P05,
        alfa: Alfa::A05,
        missing: eksik,
        seed: 7,
        created_at_unix_ms: 1_700_000_000_000,
        dil: equiset_core::Dil::Tr,
    }
}

fn wasm_sonucu(b: &[u8], c: &AllocationConfig) -> SonucView {
    let mut a = atayici_yeni(b, &serde_json::to_string(c).unwrap()).unwrap();
    assert!(a.step(u32::MAX).unwrap().kabul);
    a.finish().unwrap()
}

fn cekirdek_sonucu(b: &[u8], c: &AllocationConfig) -> AllocationResult {
    let mut a = Allocator::new(b, c.clone()).unwrap();
    assert!(a.step(u32::MAX).unwrap().accepted);
    a.finish().unwrap()
}

/// Bu testin eksik kuralı, çekirdekten bağımsız yazılmış: boş hücre (ya da satırda hücre yok)
/// eksiktir; sayı türündeki sütunda sayıya çevrilemeyen metin ve mantıksal değer de eksiktir
/// (çekirdek bunları `SAYI_OLMAYAN_DEGER` ile bildirir ve eksik sayar).
fn eksik_mi(h: Option<&Cell>, tur: Tur) -> bool {
    match h {
        None | Some(Cell::Empty) => true,
        Some(Cell::String(s)) if tur == Tur::Sayi => {
            s.trim().replace(',', ".").parse::<f64>().is_err()
        }
        Some(Cell::Bool(_)) => tur == Tur::Sayi,
        Some(_) => false,
    }
}

/// Çekirdeğin dışarıda bıraktığı satırlardan, dengelenen her sütunda hücresi eksik olanların
/// sayısı (sütun sırasıyla, sıfırlar atlanır).
fn disaridakilerin_eksikleri(r: &AllocationResult) -> Vec<(String, u32)> {
    r.config
        .columns
        .iter()
        .filter(|c| c.dengelensin)
        .map(|c| {
            let n = r
                .kodlama
                .excluded
                .iter()
                .filter(|&&s| eksik_mi(r.sayfa.rows[s as usize].cells.get(c.index as usize), c.tur))
                .count() as u32;
            (c.header.clone(), n)
        })
        .filter(|(_, n)| *n > 0)
        .collect()
}

fn ciftler(s: &SonucView) -> Vec<(String, u32)> {
    s.eksik_sayilari
        .iter()
        .map(|e| (e.bilgi.clone(), e.sayi))
        .collect()
}

fn uyari_sayisi(r: &AllocationResult) -> Option<u32> {
    r.uyarilar.iter().find_map(|u| match u {
        Uyari::EksikNedeniyleDisarida { sayi } => Some(*sayi),
        _ => None,
    })
}

#[test]
fn gruplara_almada_sayilar_cekirdegin_disarida_biraktiklariyla_ayni() {
    let b = dosya();
    for n in [16, 12] {
        let c = yapilandirma(&b, n, MissingMethod::ExcludeRows);
        let s = wasm_sonucu(&b, &c);
        let r = cekirdek_sonucu(&b, &c);
        // Metin hücresi yolu gerçekten çalıştı: çekirdek 42. Excel satırını "sayı olmayan" saydı.
        assert!(r.uyarilar.iter().any(|u| matches!(
            u,
            Uyari::SayiOlmayanDeger { sutun, satirlar } if sutun == "Yaş" && satirlar == &[42]
        )));
        // Toplam: çekirdeğin dışarıda bıraktığı kişi sayısı, uyarının sayısıyla aynı.
        assert_eq!(r.kodlama.excluded.len(), 27, "{n}");
        assert_eq!(uyari_sayisi(&r), Some(27), "{n}");
        // Sütun başına: dosya sırasıyla, eksiksiz Cinsiyet yok.
        assert_eq!(
            ciftler(&s),
            [("Yaş".to_string(), 4), ("Burs".to_string(), 24)],
            "{n}"
        );
        assert_eq!(ciftler(&s), disaridakilerin_eksikleri(&r));
        // Bir kişi iki sütunda eksik: sütun toplamı dışarıda kalanlardan büyük.
        let toplam: u32 = s.eksik_sayilari.iter().map(|e| e.sayi).sum();
        assert_eq!(toplam, 28);
    }
}

#[test]
fn baska_yontemde_bos() {
    let b = dosya();
    let s = wasm_sonucu(&b, &yapilandirma(&b, 17, MissingMethod::MeanIndicator));
    assert!(s.eksik_sayilari.is_empty());
}

#[test]
fn kimse_disarida_degilse_bos() {
    let b = dosya();
    let mut c = yapilandirma(&b, 17, MissingMethod::ExcludeRows);
    // Yalnızca boşsuz Cinsiyet dengelenir.
    for s in &mut c.columns {
        if s.header != "Cinsiyet" {
            s.dengelensin = false;
            s.tur = Tur::Kullanilamaz;
        }
    }
    let s = wasm_sonucu(&b, &c);
    assert!(s.eksik_sayilari.is_empty());
    assert!(!s.uyarilar.contains("EKSIK_NEDENIYLE_DISARIDA"));
}

#[test]
fn serilestirme_bicimi() {
    let b = dosya();
    let s = wasm_sonucu(&b, &yapilandirma(&b, 16, MissingMethod::ExcludeRows));
    assert_eq!(
        serde_json::to_value(&s.eksik_sayilari).unwrap(),
        serde_json::json!([{ "bilgi": "Yaş", "sayi": 4 }, { "bilgi": "Burs", "sayi": 24 }])
    );
}
