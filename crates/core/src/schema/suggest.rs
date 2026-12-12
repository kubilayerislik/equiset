//! Sütun türü önerisi ve şema uyarıları.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::cell::Cell;
use crate::config::{LevelMerge, Role};
use crate::encode::{build_levels, level_key, rare_suggestion};
use crate::error::CoreError;
use crate::io::{ParsedSheet, parse_sheet};
use crate::schema::{Ayirici, OndalikCikarim, Value, interpret_with, ondalik_cikar};
use crate::uyari::{Uyari, YinelenenDeger};

/// Bir sayfanın sütun türü önerileri.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct SheetSchema {
    pub headers: Vec<String>,
    pub n_rows: u32,
    pub columns: Vec<ColumnSchema>,
    pub warnings: Vec<Uyari>,
}

/// Tek sütunun önerisi ve özeti.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct ColumnSchema {
    pub index: u32,
    pub header: String,
    pub suggested: Role,
    pub missing: u32,
    pub distinct: u32,
    /// `build_levels` sırasıyla (eksik düzey hariç); sayısal önerilen sütunda boş.
    pub levels: Vec<(String, u32)>,
    pub rare_merge: Option<LevelMerge>,
    /// Sütundaki sayı metinlerinin ondalık ayırıcı çıkarımı (bütün satırlar).
    pub ondalik: OndalikCikarim,
    /// Sayı gibi okunmayan (metin ya da DOĞRU/YANLIŞ) dolu hücrelerin Excel satırları (1 tabanlı,
    /// `SayiOlmayanDeger.satirlar` ile aynı), sütun sayısal olsaydı `encode`un okuyacağı gibi.
    /// Boş ve Excel hata hücreleri girmez. Ondalık ayırıcı `Belirsiz` ise iki seçimde de sayı
    /// olmayanlar (örn. "bilinmiyor"); `Celiski` ise ayırıcısız yorumla (`encode` bu durumda hata verir).
    pub sayi_olmayan_satirlar: Vec<u32>,
    /// Sayı olmayan ilk değerin kırpılmış metni (satır listesi boşsa `None`).
    pub sayi_olmayan_ornek: Option<String>,
}

const KIMLIK_SOZCUKLERI: [&str; 5] = ["kimlik", "id", "no", "numara", "sicil"];

fn baslik_kimlik_mi(baslik: &str) -> bool {
    // 'İ' küçültülünce birleştirici nokta (U+0307) kalmasın; 'I' → 'i' (ID eşleşir).
    let kucuk = baslik.replace('İ', "i").to_lowercase();
    kucuk
        .split(|c: char| !c.is_alphanumeric())
        .any(|w| KIMLIK_SOZCUKLERI.contains(&w))
}

/// Kimlik hücresinin kırpılmış ham metni; boşsa `None`.
fn kimlik_metni(c: &Cell) -> Option<String> {
    let m = match c {
        Cell::Empty | Cell::Error(_) => return None,
        Cell::String(s) | Cell::DateTimeIso(s) | Cell::DurationIso(s) => s.trim().to_string(),
        Cell::Float(f) | Cell::DateTime(f) => (f + 0.0).to_string(),
        Cell::Int(i) => i.to_string(),
        Cell::Bool(true) => "DOĞRU".to_string(),
        Cell::Bool(false) => "YANLIŞ".to_string(),
    };
    (!m.is_empty()).then_some(m)
}

/// Sütunun sayı gibi okunmayan dolu hücreleri: (Excel satırları, ilk değerin metni).
fn sayi_olmayanlar(
    sheet: &ParsedSheet,
    j: usize,
    ondalik: &OndalikCikarim,
) -> (Vec<u32>, Option<String>) {
    let okunmaz = |c: &Cell, a: Option<Ayirici>| {
        matches!(interpret_with(c, a), Value::Text(_) | Value::Bool(_))
    };
    let mut satirlar = Vec::new();
    let mut ornek = None;
    for r in &sheet.rows {
        let Some(c) = r.cells.get(j) else { continue };
        let bad = match ondalik {
            OndalikCikarim::Kesin(a) => okunmaz(c, Some(*a)),
            OndalikCikarim::Gereksiz => okunmaz(c, Some(Ayirici::Nokta)),
            OndalikCikarim::Belirsiz { .. } => {
                okunmaz(c, Some(Ayirici::Nokta)) && okunmaz(c, Some(Ayirici::Virgul))
            }
            OndalikCikarim::Celiski { .. } => okunmaz(c, None),
        };
        if bad {
            satirlar.push(r.excel_row);
            if ornek.is_none() {
                ornek = kimlik_metni(c);
            }
        }
    }
    (satirlar, ornek)
}

/// Dosyayı okur ve sütun türlerini önerir.
pub fn analyze_sheet(bytes: &[u8], sheet: &str, header_row: u32) -> Result<SheetSchema, CoreError> {
    Ok(suggest(&parse_sheet(bytes, sheet, header_row)?))
}

/// Ayrıştırılmış sayfadan sütun türü önerir.
pub fn suggest(sheet: &ParsedSheet) -> SheetSchema {
    let n_rows = sheet.rows.len() as u32;
    let mut warnings = sheet.warnings.clone();
    let mut columns = Vec::with_capacity(sheet.headers.len());
    let mut id_verildi = false;

    for (j, header) in sheet.headers.iter().enumerate() {
        let ondalik = ondalik_cikar(sheet.rows.iter().filter_map(|r| r.cells.get(j)));
        // Kategorik sütunda `encode`un kullanacağı ayırıcı: düzeyler, nadir birleştirme,
        // farklı değer sayısı ve kimlik denetimi buna göre hesaplanır.
        let ayirici = match &ondalik {
            OndalikCikarim::Kesin(a) => Some(*a),
            _ => None,
        };
        // Belirsiz için `Nokta` yalnızca sayısal kuralı (kural 3) içindir: iki yorum da sayıdır.
        let sayisal_ayirici = match &ondalik {
            OndalikCikarim::Belirsiz { .. } => Some(Ayirici::Nokta),
            _ => ayirici,
        };
        let yorumla = |a: Option<Ayirici>| -> Vec<Value> {
            sheet
                .rows
                .iter()
                .map(|r| {
                    r.cells
                        .get(j)
                        .map_or(Value::Missing, |c| interpret_with(c, a))
                })
                .collect()
        };
        let values = yorumla(ayirici);
        let sayisal_values = yorumla(sayisal_ayirici);
        let sayisal_d = sayisal_values
            .iter()
            .filter_map(level_key)
            .collect::<std::collections::HashSet<_>>()
            .len() as u32;
        let keys: Vec<Option<String>> = values.iter().map(level_key).collect();
        let n = keys.iter().flatten().count() as u32;
        let missing = n_rows - n;
        let mut seen: HashMap<&str, ()> = HashMap::new();
        for k in keys.iter().flatten() {
            seen.insert(k.as_str(), ());
        }
        let d = seen.len() as u32;

        let role;
        let mut rare_merge = None;
        let sutun = header.clone();
        let hepsi_sayi = sayisal_values
            .iter()
            .filter(|v| !matches!(v, Value::Missing))
            .all(|v| matches!(v, Value::Number { .. }));
        let id_turu = values.iter().all(|v| match v {
            Value::Missing | Value::Text(_) => true,
            Value::Number { value, .. } => value.is_finite() && value.fract() == 0.0,
            _ => false,
        });
        let id_adayi = id_turu && (baslik_kimlik_mi(header) || (j == 0 && d == n));

        if n == 0 {
            role = Role::Unused;
            warnings.push(Uyari::BosSutun { sutun });
        } else if d == 1 {
            role = Role::Unused;
            warnings.push(Uyari::SabitSutun { sutun });
        } else if !id_verildi && id_adayi {
            id_verildi = true;
            role = Role::Id;
            // Yinelenen kimlik: düzey anahtarı değil, kırpılmış ham metin ("012" ≠ "12").
            let ham: Vec<Option<String>> = sheet
                .rows
                .iter()
                .zip(&values)
                .map(|(r, v)| match v {
                    Value::Missing => None,
                    _ => r.cells.get(j).and_then(kimlik_metni),
                })
                .collect();
            {
                let mut sirali: Vec<(&str, Vec<u32>)> = Vec::new();
                let mut idx: HashMap<&str, usize> = HashMap::new();
                for (row, k) in sheet.rows.iter().zip(&ham) {
                    if let Some(k) = k {
                        let e = *idx.entry(k.as_str()).or_insert_with(|| {
                            sirali.push((k.as_str(), Vec::new()));
                            sirali.len() - 1
                        });
                        sirali[e].1.push(row.excel_row);
                    }
                }
                let degerler: Vec<YinelenenDeger> = sirali
                    .into_iter()
                    .filter(|(_, s)| s.len() > 1)
                    .map(|(k, s)| YinelenenDeger {
                        deger: k.to_string(),
                        satirlar: s,
                    })
                    .collect();
                if !degerler.is_empty() {
                    warnings.push(Uyari::YinelenenKimlik { sutun, degerler });
                }
            }
        } else if hepsi_sayi
            && !sayisal_values.iter().any(|v| {
                matches!(
                    v,
                    Value::Number {
                        leading_zero: true,
                        ..
                    }
                )
            })
            && sayisal_d > 10.min(n / 2)
        {
            role = Role::Numeric;
        } else if values.iter().any(|v| matches!(v, Value::Date(_))) {
            role = Role::Unused;
        } else if d <= 20 {
            role = Role::Categorical;
        } else {
            role = Role::Unused;
            if values.iter().any(|v| matches!(v, Value::Text(_))) && d < n {
                warnings.push(Uyari::CokDuzeyli {
                    sutun,
                    duzey_sayisi: d,
                });
            }
        }

        let mut levels = Vec::new();
        if role != Role::Numeric
            && n > 0
            && let Ok(t) = build_levels(&keys, &[], false)
        {
            if role == Role::Categorical {
                rare_merge = rare_suggestion(&t, n_rows);
                if let Some(m) = &rare_merge {
                    warnings.push(Uyari::NadirDuzey {
                        sutun: header.clone(),
                        duzeyler: m.from.clone(),
                    });
                }
            }
            levels = t.order.into_iter().zip(t.counts).collect();
        }

        let (sayi_olmayan_satirlar, sayi_olmayan_ornek) = sayi_olmayanlar(sheet, j, &ondalik);
        if role == Role::Numeric && !sayi_olmayan_satirlar.is_empty() {
            warnings.push(Uyari::SayiOlmayanDeger {
                sutun: header.clone(),
                satirlar: sayi_olmayan_satirlar.clone(),
            });
        }

        columns.push(ColumnSchema {
            index: j as u32,
            header: header.clone(),
            suggested: role,
            missing,
            distinct: d,
            levels,
            rare_merge,
            ondalik,
            sayi_olmayan_satirlar,
            sayi_olmayan_ornek,
        });
    }

    SheetSchema {
        headers: sheet.headers.clone(),
        n_rows,
        columns,
        warnings,
    }
}
