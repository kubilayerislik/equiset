//! Testlerin ortak kısaltması: v0.3.0 rol listesinden v0.3.1 sütun alanları.
//! `crates/wasm/tests` de `#[path]` ile kullanır.
#![allow(dead_code)]

use equiset_core::{ColumnSpec, Role, Tur};

/// Rolün v0.3.1 karşılığı: `Id` ve `Unused` → kullanılamaz + kapalı (kimlik ayrıca
/// `kimlik_sutunu`'na yazılır, bkz. `kimlik`); `Numeric` → sayı + açık; `Categorical` → seçenek
/// + açık; `Stratum` → seçenek + açık + orantılı dağıt.
pub fn sutun(index: u32, header: impl Into<String>, rol: Role) -> ColumnSpec {
    let (tur, dengelensin, esit_dagit) = match rol {
        Role::Id | Role::Unused => (Tur::Kullanilamaz, false, false),
        Role::Numeric => (Tur::Sayi, true, false),
        Role::Categorical => (Tur::Secenek, true, false),
        Role::Stratum => (Tur::Secenek, true, true),
    };
    ColumnSpec {
        index,
        header: header.into(),
        tur,
        dengelensin,
        esit_dagit,
        merges: vec![],
        ondalik_ayirici: Default::default(),
        apa_goster: true,
    }
}

/// Başlıklar ve rollerden sayfa sırasıyla sütunlar.
pub fn sutunlar(basliklar: &[String], roller: &[Role]) -> Vec<ColumnSpec> {
    assert_eq!(basliklar.len(), roller.len());
    basliklar
        .iter()
        .zip(roller)
        .enumerate()
        .map(|(i, (h, r))| sutun(i as u32, h.clone(), *r))
        .collect()
}

/// Rol listesindeki tek `Id`'nin dizini (iki kimlik kurulamaz).
pub fn kimlik(roller: &[Role]) -> Option<u32> {
    let mut idler = roller.iter().enumerate().filter(|(_, r)| **r == Role::Id);
    let k = idler.next().map(|(i, _)| i as u32);
    assert!(idler.next().is_none(), "birden fazla kimlik");
    k
}
