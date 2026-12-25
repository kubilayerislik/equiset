//! Sayfa ayrıştırma: başlık satırı, birleştirilmiş hücreler, boş ve hatalı hücreler.

use crate::cell::Cell;
use crate::error::CoreError;
use crate::uyari::Uyari;
use calamine::{Data, Dimensions, Reader, Sheets, open_workbook_auto_from_rs};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::io::Cursor;

/// Ayrıştırılmış veri satırı; `cells.len() == headers.len()`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ParsedRow {
    pub excel_row: u32,
    pub cells: Vec<Cell>,
}

/// Ayrıştırılmış sayfa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ParsedSheet {
    pub headers: Vec<String>,
    pub rows: Vec<ParsedRow>,
    pub warnings: Vec<Uyari>,
}

/// Excel'in bir hücredeki azami metin uzunluğu (UTF-16 birimi).
pub const EXCEL_HUCRE_SINIRI: usize = 32_767;

/// 0 tabanlı sütun indeksinin Excel harfi: 0 → "A", 25 → "Z", 26 → "AA".
pub fn sutun_harfi(sutun0: u32) -> String {
    let mut n = u64::from(sutun0) + 1;
    let mut harfler = Vec::new();
    while n > 0 {
        let kalan = ((n - 1) % 26) as u8;
        harfler.push(char::from(b'A' + kalan));
        n = (n - 1) / 26;
    }
    harfler.iter().rev().collect()
}

fn okunamadi(e: impl std::fmt::Display) -> CoreError {
    CoreError::Okunamadi(e.to_string())
}

fn hucre(d: &Data) -> Cell {
    match d {
        Data::Empty => Cell::Empty,
        Data::String(s) => Cell::String(s.clone()),
        Data::Float(f) => Cell::Float(*f),
        Data::Int(i) => Cell::Int(*i),
        Data::Bool(b) => Cell::Bool(*b),
        Data::DateTime(t) => Cell::DateTime(t.as_f64()),
        Data::DateTimeIso(s) => Cell::DateTimeIso(s.clone()),
        Data::DurationIso(s) => Cell::DurationIso(s.clone()),
        Data::Error(e) => Cell::Error(e.to_string()),
    }
}

/// Hata hücresini boşa çevirir; sonlu olmayan sayıyı (Excel'in sayı olarak saklayamadığı,
/// ör. `1E+400`) metne çevirir; ikinci değer "dönüştürüldü mü" (`HATALI_HUCRE`).
/// calamine özgün metni vermez; metin kanonik biçimdir (`inf`, `-inf`, `NaN`).
pub fn hucre_temizle(c: Cell) -> (Cell, bool) {
    match c {
        Cell::Error(_) => (Cell::Empty, true),
        Cell::Float(f) if !f.is_finite() => (Cell::String(f.to_string()), true),
        diger => (diger, false),
    }
}

fn bos_mu(c: &Cell) -> bool {
    match c {
        Cell::Empty => true,
        Cell::String(s) => s.trim().is_empty(),
        _ => false,
    }
}

fn baslik_metni(c: &Cell) -> String {
    match c {
        Cell::Empty | Cell::Error(_) => String::new(),
        Cell::String(s) => s.trim().to_string(),
        Cell::Float(f) => f.to_string(),
        Cell::Int(i) => i.to_string(),
        // Başlık metni dilden bağımsızdır: şablon sütunları başlıkla eşlenir ve aynı dosya her
        // arayüz dilinde aynı başlıkları vermelidir (spec §4.3, §12/5).
        Cell::Bool(true) => crate::metin::TR.deger.dogru.to_string(),
        Cell::Bool(false) => crate::metin::TR.deger.yanlis.to_string(),
        Cell::DateTime(f) => f.to_string(),
        Cell::DateTimeIso(s) | Cell::DurationIso(s) => s.trim().to_string(),
    }
}

/// Metin hücresinin UTF-16 uzunluğu Excel sınırını aşıyorsa hata.
/// `satir`: Excel satırı (1 tabanlı); `sutun`: 0 tabanlı Excel sütunu.
fn uzunluk_denetle(c: &Cell, satir: u32, sutun: u32) -> Result<(), CoreError> {
    let metin = match c {
        Cell::String(s) | Cell::DateTimeIso(s) | Cell::DurationIso(s) => s,
        _ => return Ok(()),
    };
    // Hızlı yol: UTF-8 bayt sayısı UTF-16 birim sayısından küçük olamaz.
    if metin.len() <= EXCEL_HUCRE_SINIRI {
        return Ok(());
    }
    let uzunluk = metin.encode_utf16().count();
    if uzunluk > EXCEL_HUCRE_SINIRI {
        return Err(CoreError::HucreCokUzun {
            satir,
            sutun,
            uzunluk: u32::try_from(uzunluk).unwrap_or(u32::MAX),
        });
    }
    Ok(())
}

fn birlesik_bolgeler<RS: std::io::Read + std::io::Seek>(
    kitap: &mut Sheets<RS>,
    sayfa: &str,
) -> Result<Vec<Dimensions>, CoreError> {
    match kitap {
        Sheets::Xlsx(x) => x.merge_cells_by_sheet_name(sayfa).map_err(okunamadi),
        Sheets::Xls(x) => x.merge_cells_by_sheet_name(sayfa).map_err(okunamadi),
        Sheets::Xlsb(x) => x.merge_cells_by_sheet_name(sayfa).map_err(okunamadi),
        _ => Ok(Vec::new()),
    }
}

/// Birleştirilmiş bölgeyi aralığın (mutlak, dahil) sınırlarına kırpar; kesişmiyorsa `None`.
fn bolgeyi_kirp(
    bolge: &Dimensions,
    baslangic: (u32, u32),
    bitis: (u32, u32),
) -> Option<((u32, u32), (u32, u32))> {
    let r0 = bolge.start.0.max(baslangic.0);
    let c0 = bolge.start.1.max(baslangic.1);
    let r1 = bolge.end.0.min(bitis.0);
    let c1 = bolge.end.1.min(bitis.1);
    (r0 <= r1 && c0 <= c1).then_some(((r0, c0), (r1, c1)))
}

/// Sayfayı ayrıştırır; `header_row` 1 tabanlı Excel satırıdır.
pub fn parse_sheet(bytes: &[u8], sheet: &str, header_row: u32) -> Result<ParsedSheet, CoreError> {
    if bytes.is_empty() {
        return Err(CoreError::BosDosya);
    }
    let mut kitap = open_workbook_auto_from_rs(Cursor::new(bytes)).map_err(okunamadi)?;
    if !kitap.sheet_names().iter().any(|n| n == sheet) {
        return Err(CoreError::SayfaYok {
            sayfa: sheet.to_string(),
            denenen: Vec::new(),
        });
    }
    let bolgeler = birlesik_bolgeler(&mut kitap, sheet)?;
    let aralik = kitap.worksheet_range(sheet).map_err(okunamadi)?;

    let (Some(baslangic), Some(bitis)) = (aralik.start(), aralik.end()) else {
        return Err(CoreError::BaslikSatiriGecersiz {
            satir: header_row,
            son_satir: 0,
        });
    };
    let ilk_satir = baslangic.0 + 1;
    let son_satir = bitis.0 + 1;
    if header_row == 0 || header_row < ilk_satir || header_row > son_satir {
        return Err(CoreError::BaslikSatiriGecersiz {
            satir: header_row,
            son_satir,
        });
    }

    let mut izgara: Vec<Vec<Cell>> = aralik
        .rows()
        .map(|s| s.iter().map(hucre).collect())
        .collect();
    let sutun_sayisi = izgara.first().map_or(0, Vec::len);

    // Birleştirilmiş bölgeler: sol üst değer bölgedeki bütün hücrelere kopyalanır.
    let mut uyarilar = Vec::new();
    let baslik_mutlak = header_row - 1;
    let mut baslik_alti_bolge = 0u32;
    for b in &bolgeler {
        // Yalnızca okunan aralıkla (başlık satırı ve altı, kullanılan sütunlar) kesişenler sayılır.
        if bolgeyi_kirp(b, (baslik_mutlak.max(baslangic.0), baslangic.1), bitis).is_some() {
            baslik_alti_bolge += 1;
        }
        let (Some(r), Some(c)) = (
            b.start.0.checked_sub(baslangic.0),
            b.start.1.checked_sub(baslangic.1),
        ) else {
            continue;
        };
        let Some(deger) = izgara
            .get(r as usize)
            .and_then(|s| s.get(c as usize))
            .cloned()
        else {
            continue;
        };
        let Some(((r0, c0), (r1, c1))) = bolgeyi_kirp(b, baslangic, bitis) else {
            continue;
        };
        for mr in r0..=r1 {
            let Some(satir) = izgara.get_mut((mr - baslangic.0) as usize) else {
                continue;
            };
            for mc in c0..=c1 {
                if let Some(h) = satir.get_mut((mc - baslangic.1) as usize) {
                    *h = deger.clone();
                }
            }
        }
    }
    if baslik_alti_bolge > 0 {
        uyarilar.push(Uyari::BirlesikHucre {
            bolge_sayisi: baslik_alti_bolge,
        });
    }

    let baslik_idx = (header_row - ilk_satir) as usize;

    // Excel hücre sınırı: başlık ve veri satırları (sonuç dosyasına yazılacak hücreler),
    // satır sırasıyla ilk aşan hücrede durur; atama başlamadan önce.
    for (i, satir) in izgara.iter().enumerate().skip(baslik_idx) {
        for (j, c) in satir.iter().enumerate() {
            uzunluk_denetle(c, ilk_satir + i as u32, baslangic.1 + j as u32)?;
        }
    }

    // Başlıklar.
    let mut basliklar: Vec<String> = Vec::with_capacity(sutun_sayisi);
    let mut kullanilan: BTreeSet<String> = BTreeSet::new();
    for (i, c) in izgara[baslik_idx].iter().enumerate() {
        let harf = sutun_harfi(baslangic.1 + i as u32);
        let mut ad = baslik_metni(c);
        if ad.is_empty() {
            ad = format!("Sütun {harf}");
            if matches!(c, Cell::Error(_)) {
                uyarilar.push(Uyari::HataliBaslik {
                    sutun: baslangic.1 + i as u32 + 1,
                    yeni_ad: ad.clone(),
                });
            }
        }
        if kullanilan.contains(&ad) {
            let mut n = 2u32;
            let yeni_ad = loop {
                let aday = format!("{ad} ({n})");
                if !kullanilan.contains(&aday) {
                    break aday;
                }
                n += 1;
            };
            // Sonek, sınırdaki bir başlığı Excel sınırının üstüne taşıyabilir.
            uzunluk_denetle(
                &Cell::String(yeni_ad.clone()),
                header_row,
                baslangic.1 + i as u32,
            )?;
            uyarilar.push(Uyari::YinelenenBaslik {
                baslik: ad,
                yeni_ad: yeni_ad.clone(),
            });
            ad = yeni_ad;
        }
        kullanilan.insert(ad.clone());
        basliklar.push(ad);
    }

    // Veri satırları.
    let mut satirlar = Vec::new();
    let mut atlanan = 0u32;
    let mut hatalar: Vec<Vec<u32>> = vec![Vec::new(); sutun_sayisi];
    for (i, satir) in izgara.drain(..).enumerate().skip(baslik_idx + 1) {
        let excel_row = ilk_satir + i as u32;
        let mut hucreler = Vec::with_capacity(sutun_sayisi);
        let mut satir_hatalari: Vec<usize> = Vec::new();
        for (j, c) in satir.into_iter().enumerate() {
            let (c, hata) = hucre_temizle(c);
            if hata {
                satir_hatalari.push(j);
            }
            hucreler.push(c);
        }
        if hucreler.iter().all(bos_mu) {
            atlanan += 1;
        } else {
            // Hata hücreleri yalnızca tutulan satırlar için listelenir.
            for j in satir_hatalari {
                hatalar[j].push(excel_row);
            }
            satirlar.push(ParsedRow {
                excel_row,
                cells: hucreler,
            });
        }
    }
    if atlanan > 0 {
        uyarilar.push(Uyari::BosSatir { sayi: atlanan });
    }
    for (j, rows) in hatalar.into_iter().enumerate() {
        if !rows.is_empty() {
            uyarilar.push(Uyari::HataliHucre {
                sutun: basliklar[j].clone(),
                satirlar: rows,
            });
        }
    }

    Ok(ParsedSheet {
        headers: basliklar,
        rows: satirlar,
        warnings: uyarilar,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kirpma_dev_bolgeyi_araliga_indirir() {
        // A1:XFD1048576, küçük aralık C3:E5 (mutlak 0 tabanlı).
        let b = Dimensions::new((0, 0), (1_048_575, 16_383));
        assert_eq!(bolgeyi_kirp(&b, (2, 2), (4, 4)), Some(((2, 2), (4, 4))));
    }

    #[test]
    fn kirpma_disarida_none() {
        let b = Dimensions::new((10, 0), (20, 3));
        assert_eq!(bolgeyi_kirp(&b, (2, 2), (4, 4)), None);
        let b = Dimensions::new((2, 10), (4, 12));
        assert_eq!(bolgeyi_kirp(&b, (2, 2), (4, 4)), None);
    }

    #[test]
    fn kirpma_kismi_kesisim() {
        let b = Dimensions::new((3, 0), (9, 3));
        assert_eq!(bolgeyi_kirp(&b, (2, 2), (6, 6)), Some(((3, 2), (6, 3))));
    }
}
