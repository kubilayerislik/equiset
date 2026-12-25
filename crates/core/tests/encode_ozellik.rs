//! `encode` özellik testleri (sentetik veri, proptest).

mod ortak;

use equiset_core::MissingMethod::{ExcludeRows, MeanIndicator};
use equiset_core::Role::{Categorical, Id, Numeric};
use equiset_core::{
    AcceptanceProb, Alfa, AllocationConfig, Cell, EncodedColumn, MissingMethod, ParsedRow,
    ParsedSheet, Role, encode,
};
use ortak::sutun;
use proptest::prelude::*;

/// (sayısal sütunlar, kategorik sütunlar), satır öncelikli üretilir.
fn sayfa_stratejisi() -> impl Strategy<Value = ParsedSheet> {
    (2usize..=60, 1usize..=4, 1usize..=3).prop_flat_map(|(n, ns, nk)| {
        let sayisal = proptest::collection::vec(
            proptest::collection::vec(prop::option::weighted(0.9, -1e6f64..1e6), ns),
            n,
        );
        let kategorik = proptest::collection::vec(
            proptest::collection::vec(prop::option::weighted(0.9, 0usize..6), nk),
            n,
        );
        (sayisal, kategorik).prop_map(move |(sy, kt)| {
            let mut headers = vec!["Kimlik".to_string()];
            headers.extend((0..ns).map(|i| format!("S{i}")));
            headers.extend((0..nk).map(|i| format!("K{i}")));
            let rows = (0..n)
                .map(|r| {
                    let mut cells = vec![Cell::String(format!("P{r:03}"))];
                    cells.extend(sy[r].iter().map(|v| v.map_or(Cell::Empty, Cell::Float)));
                    cells.extend(
                        kt[r]
                            .iter()
                            .map(|v| v.map_or(Cell::Empty, |l| Cell::String(format!("D{l}")))),
                    );
                    ParsedRow {
                        excel_row: r as u32 + 2,
                        cells,
                    }
                })
                .collect();
            ParsedSheet {
                headers,
                rows,
                warnings: vec![],
            }
        })
    })
}

fn yapilandirma_2_2(s: &ParsedSheet, missing: MissingMethod) -> AllocationConfig {
    let ns = s.headers.iter().filter(|h| h.starts_with('S')).count();
    AllocationConfig {
        input_name: "test.xlsx".into(),
        sheet: "Sheet1".into(),
        header_row: 1,
        kimlik_sutunu: Some(0),
        columns: s
            .headers
            .iter()
            .enumerate()
            .map(|(i, h)| {
                let rol = if i == 0 {
                    Id
                } else if i <= ns {
                    Numeric
                } else {
                    Categorical
                };
                sutun(i as u32, h.clone(), rol)
            })
            .collect(),
        n_t: 2,
        n_c: 2,
        group_labels: ("Deney".into(), "Kontrol".into()),
        p_a: AcceptanceProb::P05,
        alfa: Alfa::A05,
        missing,
        seed: 1,
        created_at_unix_ms: 0,
        dil: equiset_core::Dil::Tr,
    }
}

proptest! {
    #[test]
    fn kodlama_degismezleri(
        s in sayfa_stratejisi(),
        yontem in prop_oneof![Just(MeanIndicator), Just(ExcludeRows)],
    ) {
        let c = yapilandirma_2_2(&s, yontem);
        match encode(&s, &c) {
            Err(e) => prop_assert!(matches!(e.kod(), "GRUP_BUYUKLUGU_ASIMI")),
            Ok((m, _)) => {
                prop_assert_eq!(m.data.len(), m.persons.len() * m.k as usize);
                prop_assert_eq!(m.persons.len() + m.excluded.len(), s.rows.len());
                prop_assert!(m.persons.windows(2).all(|w| w[0] < w[1]));
                prop_assert_eq!(m.person_rows.len(), m.persons.len());
                prop_assert_eq!(m.excluded_rows.len(), m.excluded.len());
                for (i, &r) in m.person_rows.iter().enumerate() {
                    prop_assert_eq!(r, s.rows[m.persons[i] as usize].excel_row);
                }
                for (i, &r) in m.excluded_rows.iter().enumerate() {
                    prop_assert_eq!(r, s.rows[m.excluded[i] as usize].excel_row);
                }
                prop_assert!(m.data.iter().all(|x| x.is_finite()));

                // Her kategorik değişkenin kuklalarının kişi başına toplamı 0 ya da 1.
                for v in m.variables.iter().filter(|v| v.role == Role::Categorical) {
                    let sutunlar: Vec<usize> = m
                        .columns
                        .iter()
                        .enumerate()
                        .filter(|(_, c)| matches!(c, EncodedColumn::Dummy { source, .. } if *source == v.source))
                        .map(|(j, _)| j)
                        .collect();
                    for i in 0..m.persons.len() {
                        let t: f64 = sutunlar.iter().map(|&j| m.data[i * m.k as usize + j]).sum();
                        prop_assert!(t == 0.0 || t == 1.0);
                    }
                }

                // ExcludeRows'ta MissingIndicator sütunu yok.
                if yontem == ExcludeRows {
                    let gosterge_var = m.columns.iter().any(|c| matches!(c, EncodedColumn::MissingIndicator { .. }));
                    prop_assert!(!gosterge_var);
                }

                // Aynı girdi iki kez: bit düzeyinde aynı data.
                let (m2, _) = encode(&s, &c).unwrap();
                let a: Vec<u64> = m.data.iter().map(|x| x.to_bits()).collect();
                let b: Vec<u64> = m2.data.iter().map(|x| x.to_bits()).collect();
                prop_assert_eq!(a, b);
            }
        }
    }
}
