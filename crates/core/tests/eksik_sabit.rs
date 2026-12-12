//! Tek değerli, boş hücreli sayısal sütun, "ortalama + eksik göstergesi" (sentetik veri):
//! doldurulan ortalama gözlenen değerle bit düzeyinde aynı olmalı; sütun havuzda sabit
//! sayılmalı ve gösterge sütunuyla sahte bir doğrusal bağımlılık (RANK_DUSUK) doğmamalı.

use equiset_core::Role::{Id, Numeric};
use equiset_core::{
    AcceptanceProb, AllocationConfig, Allocator, ColumnSpec, EncodedColumn, MissingMethod, Role,
    Uyari, parse_sheet,
};
use rust_xlsxwriter::Workbook;

const DEGER: f64 = 36.6;
const GOZLENEN: usize = 13;
const BOS: usize = 7;

/// Kimlik, Ateş (13 × 36.6 + 7 boş, karışık sırada), Puan (değişken).
fn xlsx() -> Vec<u8> {
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    ws.write_string(0, 0, "Kimlik").unwrap();
    ws.write_string(0, 1, "Ateş").unwrap();
    ws.write_string(0, 2, "Puan").unwrap();
    let mut bos = 0usize;
    for i in 0..GOZLENEN + BOS {
        let r = i as u32 + 1;
        ws.write_string(r, 0, format!("K{i}")).unwrap();
        // Her üçüncü satır boş (7 tane), kalanlar 36.6.
        if i % 3 == 1 && bos < BOS {
            bos += 1;
        } else {
            ws.write_number(r, 1, DEGER).unwrap();
        }
        ws.write_number(r, 2, ((i * 7) % 11) as f64 + 0.5 * i as f64)
            .unwrap();
    }
    assert_eq!(bos, BOS);
    wb.save_to_buffer().unwrap()
}

fn yapilandirma(bayt: &[u8]) -> AllocationConfig {
    let p = parse_sheet(bayt, "Sheet1", 1).unwrap();
    let roller: [Role; 3] = [Id, Numeric, Numeric];
    AllocationConfig {
        input_name: "test.xlsx".into(),
        sheet: "Sheet1".into(),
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
                ondalik_ayirici: Default::default(),
            })
            .collect(),
        n_t: 6,
        n_c: 6,
        group_labels: ("Deney".into(), "Kontrol".into()),
        p_a: AcceptanceProb::P05,
        missing: MissingMethod::MeanIndicator,
        seed: 20261212,
        created_at_unix_ms: 0,
    }
}

#[test]
fn tek_degerli_bos_hucreli_sutun_ortalama_gosterge_sabit_rank_dusuk_yok() {
    // Ön koşul: düz toplam/n bu veride 36.6'dan bit düzeyinde farklıdır
    // (aksi hâlde test hiçbir şeyi sınamaz).
    let mut duz = 0.0f64;
    for _ in 0..GOZLENEN {
        duz += DEGER;
    }
    let duz = duz / GOZLENEN as f64;
    assert_ne!(
        duz.to_bits(),
        DEGER.to_bits(),
        "düz ortalama 36.6'ya eşit çıktı"
    );

    let b = xlsx();
    let mut a = Allocator::new(&b, yapilandirma(&b)).unwrap();
    let p = a.step(u32::MAX).unwrap();
    assert!(p.accepted);
    let s = a.finish().unwrap();

    // Ateş sütunu (kaynak 1) kodlanmış ve göstergesi var.
    let ates = s
        .kodlama
        .columns
        .iter()
        .position(|c| *c == EncodedColumn::Numeric { source: 1 })
        .expect("Ateş sayısal sütunu kodlanmadı") as u32;
    assert!(
        s.kodlama
            .columns
            .contains(&EncodedColumn::MissingIndicator { source: 1 }),
        "Ateş için eksik göstergesi yok"
    );
    let rank: Vec<&Uyari> = s
        .uyarilar
        .iter()
        .filter(|u| matches!(u, Uyari::RankDusuk { .. }))
        .collect();
    assert!(rank.is_empty(), "RANK_DUSUK çıktı: {rank:?}");
    assert!(
        s.kriter.sabit_sutunlar.contains(&ates),
        "Ateş ({ates}) sabit sayılmadı: sabit_sutunlar = {:?}",
        s.kriter.sabit_sutunlar
    );

    let ortalama = s
        .kodlama
        .variables
        .iter()
        .find(|v| v.source == 1)
        .and_then(|v| v.imputed_mean)
        .expect("doldurulan ortalama yok");
    assert_eq!(
        ortalama.to_bits(),
        DEGER.to_bits(),
        "doldurulan ortalama {ortalama:?} ≠ {DEGER:?}"
    );
}
