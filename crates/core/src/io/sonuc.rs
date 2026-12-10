//! Sonuç çalışma kitabı: Atama sayfası ve ortak yardımcılar.

// `sonuc_yaz` (sonraki görev) bu işlevleri kullanana kadar.
#![allow(dead_code)]

use crate::kriter::Grup;
use crate::rerand::AllocationResult;
use crate::schema::iso_to_serial;
use crate::{Cell, CoreError};
use rust_xlsxwriter::{Format, Worksheet, XlsxError};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub const SAYFA_ATAMA: &str = "Atama";
pub const SUTUN_SATIR_NO: &str = "Satır no";
pub const SUTUN_GRUP: &str = "Grup";
pub const SUTUN_TABAKA: &str = "Tabaka";
pub const SUTUN_NEDEN: &str = "Atanmama nedeni";
pub const NEDEN_EKSIK: &str = "Eksik veri";
pub const NEDEN_SECILMEDI: &str = "Rastgele seçilmedi";
pub const GRUP_ATANMADI: &str = "Atanmadı";

/// Tarih hücrelerinin sayı biçimi.
const TARIH_BICIMI: &str = "yyyy-mm-dd hh:mm:ss";

/// Atama sayfasına eklenen dört sütunun gerçek (çakışmasız) adları.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AtamaSutunlari {
    pub satir_no: String,
    pub grup: String,
    pub tabaka: String,
    pub neden: String,
}

/// Ek sütun adlarını girdi başlıklarına göre çakışmasız hesaplar:
/// `"<ad>"`, çakışırsa `"<ad> (atama)"`, `"<ad> (atama 2)"`, …
pub(crate) fn atama_sutunlari(headers: &[String]) -> AtamaSutunlari {
    let mut kullanilan: BTreeSet<String> = headers.iter().cloned().collect();
    let mut sec = |ad: &str| -> String {
        let mut aday = ad.to_string();
        let mut n = 1u32;
        while kullanilan.contains(&aday) {
            aday = if n == 1 {
                format!("{ad} (atama)")
            } else {
                format!("{ad} (atama {n})")
            };
            n += 1;
        }
        kullanilan.insert(aday.clone());
        aday
    };
    AtamaSutunlari {
        satir_no: sec(SUTUN_SATIR_NO),
        grup: sec(SUTUN_GRUP),
        tabaka: sec(SUTUN_TABAKA),
        neden: sec(SUTUN_NEDEN),
    }
}

pub(crate) fn yazilamadi(e: XlsxError) -> CoreError {
    CoreError::Yazilamadi(e.to_string())
}

fn sira_u32(i: usize) -> Result<u32, CoreError> {
    u32::try_from(i).map_err(|e| CoreError::Yazilamadi(e.to_string()))
}

fn sutun_u16(i: usize) -> Result<u16, CoreError> {
    u16::try_from(i).map_err(|e| CoreError::Yazilamadi(e.to_string()))
}

/// Kullanıcı hücresini ham türüyle yazar; metin her zaman `write_string`.
fn kullanici_hucresi(
    ws: &mut Worksheet,
    r: u32,
    c: u16,
    h: &Cell,
    tarih: &Format,
) -> Result<(), XlsxError> {
    match h {
        Cell::Empty | Cell::Error(_) => {}
        Cell::String(s) | Cell::DurationIso(s) => {
            ws.write_string(r, c, s)?;
        }
        Cell::Float(f) => {
            if f.is_finite() {
                ws.write_number(r, c, *f)?;
            }
        }
        Cell::Int(i) => {
            ws.write_number(r, c, *i as f64)?;
        }
        Cell::Bool(b) => {
            ws.write_boolean(r, c, *b)?;
        }
        Cell::DateTime(s) => {
            if s.is_finite() {
                ws.write_number_with_format(r, c, *s, tarih)?;
            }
        }
        Cell::DateTimeIso(s) => match iso_to_serial(s) {
            Some(seri) => {
                ws.write_number_with_format(r, c, seri, tarih)?;
            }
            None => {
                ws.write_string(r, c, s)?;
            }
        },
    }
    Ok(())
}

/// Atama sayfasını yazar: özgün sütunlar, ardından `Satır no`, `Grup`, `Tabaka`,
/// `Atanmama nedeni` (adlar çakışmasızdır, bkz. [`atama_sutunlari`]).
pub(crate) fn atama_sayfasi_yaz(
    ws: &mut Worksheet,
    result: &AllocationResult,
) -> Result<(), CoreError> {
    let sayfa = &result.sayfa;
    let n = sayfa.headers.len();
    let ek = atama_sutunlari(&sayfa.headers);
    let tarih = Format::new().set_num_format(TARIH_BICIMI);

    for (c, h) in sayfa.headers.iter().enumerate() {
        ws.write_string(0, sutun_u16(c)?, h).map_err(yazilamadi)?;
    }
    for (j, ad) in [&ek.satir_no, &ek.grup, &ek.tabaka, &ek.neden]
        .into_iter()
        .enumerate()
    {
        ws.write_string(0, sutun_u16(n + j)?, ad)
            .map_err(yazilamadi)?;
    }

    // Satır dizini -> (persons konumu); persons konumu -> tabaka etiketi.
    let mut konum: Vec<Option<usize>> = vec![None; sayfa.rows.len()];
    for (k, &s) in result.kodlama.persons.iter().enumerate() {
        konum[s as usize] = Some(k);
    }
    let mut etiket: Vec<Option<&str>> = vec![None; result.kodlama.persons.len()];
    for t in &result.plan.tabakalar {
        for &u in &t.uyeler {
            etiket[u as usize] = Some(t.etiket.as_str());
        }
    }

    for (i, satir) in sayfa.rows.iter().enumerate() {
        let r = sira_u32(i + 1)?;
        for (c, h) in satir.cells.iter().enumerate() {
            kullanici_hucresi(ws, r, sutun_u16(c)?, h, &tarih).map_err(yazilamadi)?;
        }
        let (grup, tab, neden) = match konum[i] {
            None => (GRUP_ATANMADI, None, Some(NEDEN_EKSIK)),
            Some(k) => {
                let (g, neden) = match result.atama.gruplar[k] {
                    Grup::Deney => (result.config.group_labels.0.as_str(), None),
                    Grup::Kontrol => (result.config.group_labels.1.as_str(), None),
                    Grup::Atanmadi => (GRUP_ATANMADI, Some(NEDEN_SECILMEDI)),
                };
                (g, etiket[k], neden)
            }
        };
        ws.write_number(r, sutun_u16(n)?, f64::from(satir.excel_row))
            .map_err(yazilamadi)?;
        ws.write_string(r, sutun_u16(n + 1)?, grup)
            .map_err(yazilamadi)?;
        if let Some(t) = tab {
            ws.write_string(r, sutun_u16(n + 2)?, t)
                .map_err(yazilamadi)?;
        }
        if let Some(x) = neden {
            ws.write_string(r, sutun_u16(n + 3)?, x)
                .map_err(yazilamadi)?;
        }
    }
    Ok(())
}

/// Yalnızca testler: Atama sayfasını tek başına içeren çalışma kitabı baytları.
#[cfg(feature = "test-helpers")]
pub fn atama_sayfasi_bayt(result: &AllocationResult) -> Result<Vec<u8>, CoreError> {
    let mut wb = rust_xlsxwriter::Workbook::new();
    let ws = wb.add_worksheet();
    ws.set_name(SAYFA_ATAMA).map_err(yazilamadi)?;
    atama_sayfasi_yaz(ws, result)?;
    wb.save_to_buffer().map_err(yazilamadi)
}
