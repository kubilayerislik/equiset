//! Hücre değerlerini çözümlenmiş değerlere çevirir (sayı, metin, tarih, mantıksal).

use serde::{Deserialize, Serialize};

use crate::cell::Cell;

/// Yorumlanmış hücre değeri.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Value {
    Missing,
    Number { value: f64, leading_zero: bool },
    Text(String),
    Bool(bool),
    Date(f64),
}

/// Bir ham hücreyi yorumlar.
pub fn interpret(c: &Cell) -> Value {
    match c {
        Cell::Empty | Cell::Error(_) => Value::Missing,
        Cell::Float(f) => Value::Number {
            value: *f,
            leading_zero: false,
        },
        Cell::Int(i) => Value::Number {
            value: *i as f64,
            leading_zero: false,
        },
        Cell::String(s) => interpret_text(s),
        Cell::Bool(b) => Value::Bool(*b),
        Cell::DateTime(f) => Value::Date(*f),
        Cell::DateTimeIso(s) => match iso_to_serial(s) {
            Some(serial) => Value::Date(serial),
            None => Value::Text(s.clone()),
        },
        Cell::DurationIso(s) => Value::Text(s.trim().to_string()),
    }
}

/// Metin hücresini: boşsa eksik, sayı kalıbındaysa sayı, değilse kırpılmış metin olarak yorumlar.
fn interpret_text(s: &str) -> Value {
    let t = s.trim();
    if t.is_empty() {
        return Value::Missing;
    }
    match scan_number(t) {
        Some(leading_zero) => {
            let normalized = t.replace(',', ".");
            match normalized.parse::<f64>() {
                Ok(value) => Value::Number {
                    value,
                    leading_zero,
                },
                Err(_) => Value::Text(t.to_string()),
            }
        }
        None => Value::Text(t.to_string()),
    }
}

/// `^[+-]?\d+([.,]\d+)?$` kalıbını elle tarar. Uyuyorsa baştaki sıfır bayrağını döndürür.
fn scan_number(t: &str) -> Option<bool> {
    let unsigned = t.strip_prefix(['+', '-']).unwrap_or(t);
    let (int_part, frac_part) = match unsigned.find([',', '.']) {
        Some(pos) => (&unsigned[..pos], Some(&unsigned[pos + 1..])),
        None => (unsigned, None),
    };
    let tamam = |p: &str| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit());
    if !tamam(int_part) {
        return None;
    }
    if frac_part.is_some_and(|frac| !tamam(frac)) {
        return None;
    }
    Some(int_part.len() > 1 && int_part.starts_with('0'))
}

/// Howard Hinnant'ın `days_from_civil` algoritması: 1970-01-01'den bu yana gün sayısı.
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = (if y >= 0 { y } else { y - 399 }) / 400;
    let yoe = y - era * 400;
    let mp = if m > 2 { m - 3 } else { m + 9 };
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn gun_sayisi(y: i64, m: i64) -> i64 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ => {
            let artik = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
            if artik { 29 } else { 28 }
        }
    }
}

/// `n` tam uzunluklu ondalık rakam bloğunu okur.
fn sayi_oku(b: &[u8], n: usize) -> Option<i64> {
    if b.len() < n || !b[..n].iter().all(u8::is_ascii_digit) {
        return None;
    }
    Some(
        b[..n]
            .iter()
            .fold(0i64, |acc, &c| acc * 10 + i64::from(c - b'0')),
    )
}

/// ISO tarih ya da tarih-saat metnini Excel seri numarasına çevirir.
///
/// Kabul edilen biçimler: `YYYY-MM-DD` ve `YYYY-MM-DDTHH:MM:SS[.fff]`.
pub fn iso_to_serial(s: &str) -> Option<f64> {
    let b = s.as_bytes();
    let y = sayi_oku(b, 4)?;
    if b.get(4) != Some(&b'-') {
        return None;
    }
    let m = sayi_oku(b.get(5..)?, 2)?;
    if b.get(7) != Some(&b'-') {
        return None;
    }
    let d = sayi_oku(b.get(8..)?, 2)?;
    if !(1..=12).contains(&m) || d < 1 || d > gun_sayisi(y, m) {
        return None;
    }
    let gun = days_from_civil(y, m, d) - days_from_civil(1899, 12, 30);

    let rest = &b[10..];
    if rest.is_empty() {
        return Some(gun as f64);
    }
    let rest = rest.strip_prefix(b"T")?;
    let hh = sayi_oku(rest, 2)?;
    if rest.get(2) != Some(&b':') {
        return None;
    }
    let mi = sayi_oku(rest.get(3..)?, 2)?;
    if rest.get(5) != Some(&b':') {
        return None;
    }
    let ss = sayi_oku(rest.get(6..)?, 2)?;
    if hh > 23 || mi > 59 || ss > 59 {
        return None;
    }
    let mut kesir = 0.0;
    let frac_bytes = rest.get(8..)?;
    if !frac_bytes.is_empty() {
        let frac = frac_bytes.strip_prefix(b".")?;
        if frac.is_empty() || !frac.iter().all(u8::is_ascii_digit) {
            return None;
        }
        let metin = format!("0.{}", std::str::from_utf8(frac).ok()?);
        kesir = metin.parse::<f64>().ok()?;
    }
    let saniye = (hh * 3600 + mi * 60 + ss) as f64 + kesir;
    Some(gun as f64 + saniye / 86400.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use Value::*;

    #[test]
    fn yorumlama_tablosu() {
        let n = |v| Number {
            value: v,
            leading_zero: false,
        };
        let durumlar = [
            (Cell::Empty, Missing),
            (Cell::String("   ".into()), Missing),
            (Cell::Error("#DIV/0!".into()), Missing),
            (Cell::Int(3), n(3.0)),
            (Cell::Float(3.0), n(3.0)),
            (Cell::String(" 12 ".into()), n(12.0)),
            (Cell::String("3,5".into()), n(3.5)),
            (Cell::String("-0.25".into()), n(-0.25)),
            (
                Cell::String("012".into()),
                Number {
                    value: 12.0,
                    leading_zero: true,
                },
            ),
            (Cell::String("0".into()), n(0.0)),
            (Cell::String("0,5".into()), n(0.5)),
            (Cell::String("1.234,5".into()), Text("1.234,5".into())),
            (Cell::String("1e3".into()), Text("1e3".into())),
            (Cell::String(" Kadın ".into()), Text("Kadın".into())),
            (Cell::Bool(true), Bool(true)),
            (Cell::DateTime(45658.0), Date(45658.0)),
            (Cell::DateTimeIso("2025-01-01".into()), Date(45658.0)),
            (
                Cell::DateTimeIso("2025-01-01T12:00:00".into()),
                Date(45658.5),
            ),
            (Cell::DateTimeIso("bozuk".into()), Text("bozuk".into())),
        ];
        for (c, beklenen) in durumlar {
            assert_eq!(interpret(&c), beklenen, "{c:?}");
        }
    }

    #[test]
    fn iso_seri_sinirlar() {
        assert_eq!(iso_to_serial("1900-03-01"), Some(61.0));
        assert_eq!(iso_to_serial("2024-02-29"), Some(45351.0));
        assert_eq!(iso_to_serial("2024-02-30"), None);
    }
}
