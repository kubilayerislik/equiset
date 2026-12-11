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

/// Ondalık ayırıcı (diğeri binlik ayırıcıdır).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub enum Ayirici {
    Nokta,
    Virgul,
}

/// Bir sayı metninin ayırıcı bakımından sınıfı.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SayiBicimi {
    Ayiricisiz,
    Kesin(Ayirici),
    Belirsiz,
}

/// Bir sütunun ondalık ayırıcı çıkarımı.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub enum OndalikCikarim {
    Gereksiz,
    Kesin(Ayirici),
    Belirsiz {
        ornekler: Vec<String>,
    },
    Celiski {
        nokta: Vec<String>,
        virgul: Vec<String>,
    },
}

/// Ayırıcı karakteri.
fn ayirici_char(a: Ayirici) -> char {
    match a {
        Ayirici::Nokta => '.',
        Ayirici::Virgul => ',',
    }
}

fn diger(a: Ayirici) -> Ayirici {
    match a {
        Ayirici::Nokta => Ayirici::Virgul,
        Ayirici::Virgul => Ayirici::Nokta,
    }
}

fn yalniz_rakam(p: &str) -> bool {
    !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit())
}

/// İşareti atar; yalnızca ASCII rakam, `.` ve `,` içeren boş olmayan gövdeyi döndürür.
/// İkinci değer sayının negatif olup olmadığıdır.
fn govde(t: &str) -> Option<(&str, bool)> {
    let t = t.trim();
    let negatif = t.starts_with('-');
    let g = t.strip_prefix(['+', '-']).unwrap_or(t);
    if g.is_empty()
        || !g
            .bytes()
            .all(|b| b.is_ascii_digit() || b == b'.' || b == b',')
    {
        return None;
    }
    Some((g, negatif))
}

/// Binlik gruplaması: ilk grup 1–3 rakam ve `0` ile başlamaz, sonrakiler tam 3 rakam.
/// En az iki grup gerekir (`sep` ile ayrılmış).
fn binlik_gruplu(kisim: &str, sep: char) -> bool {
    let mut gruplar = kisim.split(sep);
    let ilk = gruplar.next().unwrap_or("");
    if !yalniz_rakam(ilk) || ilk.len() > 3 || ilk.starts_with('0') {
        return false;
    }
    let mut sayi = 0;
    for g in gruplar {
        if g.len() != 3 || !yalniz_rakam(g) {
            return false;
        }
        sayi += 1;
    }
    sayi > 0
}

/// Metni sayı kalıbına göre sınıflar; kalıba uymuyorsa `None`.
pub fn sayi_bicimi(t: &str) -> Option<SayiBicimi> {
    let (g, _) = govde(t)?;
    let nokta = g.matches('.').count();
    let virgul = g.matches(',').count();
    if nokta == 0 && virgul == 0 {
        return Some(SayiBicimi::Ayiricisiz);
    }
    if g.split(['.', ',']).any(str::is_empty) {
        return None;
    }
    if nokta > 0 && virgul > 0 {
        // Sonda tek kez geçen ayırıcı ondalıktır; öncesi diğerinin binlik gruplamasıdır.
        let son = g.chars().rev().find(|c| matches!(c, '.' | ','))?;
        let (ondalik, binlik, adet) = if son == '.' {
            (Ayirici::Nokta, ',', nokta)
        } else {
            (Ayirici::Virgul, '.', virgul)
        };
        if adet != 1 {
            return None;
        }
        let (tam, kesir) = g.rsplit_once(son)?;
        return (binlik_gruplu(tam, binlik) && yalniz_rakam(kesir))
            .then_some(SayiBicimi::Kesin(ondalik));
    }
    let (sep, adet, ondalik) = if nokta > 0 {
        ('.', nokta, Ayirici::Nokta)
    } else {
        (',', virgul, Ayirici::Virgul)
    };
    if adet == 1 {
        let (onceki, sonraki) = g.split_once(sep)?;
        if sonraki.len() == 3 && (1..=3).contains(&onceki.len()) && !onceki.starts_with('0') {
            return Some(SayiBicimi::Belirsiz);
        }
        return Some(SayiBicimi::Kesin(ondalik));
    }
    // Birden çok kez: yalnızca binlik olabilir.
    binlik_gruplu(g, sep).then_some(SayiBicimi::Kesin(diger(ondalik)))
}

/// Çözülmüş sayı: değer ve (binlikler atıldıktan sonra) baştaki sıfır bilgisi.
fn coz_ayrintili(t: &str, ondalik: Ayirici) -> Option<(f64, bool)> {
    let (g, negatif) = govde(t)?;
    let on = ayirici_char(ondalik);
    let bin = ayirici_char(diger(ondalik));
    if g.matches(on).count() > 1 {
        return None;
    }
    let (tam, kesir) = match g.split_once(on) {
        Some((tam, kesir)) => (tam, Some(kesir)),
        None => (g, None),
    };
    if kesir.is_some_and(|k| !yalniz_rakam(k)) {
        return None;
    }
    let tam_rakam: String = if tam.contains(bin) {
        if !binlik_gruplu(tam, bin) {
            return None;
        }
        tam.chars().filter(|c| *c != bin).collect()
    } else if yalniz_rakam(tam) {
        tam.to_string()
    } else {
        return None;
    };
    let leading_zero = tam_rakam.len() > 1 && tam_rakam.starts_with('0');
    let metin = match kesir {
        Some(k) => format!("{tam_rakam}.{k}"),
        None => tam_rakam,
    };
    let deger = metin.parse::<f64>().ok().filter(|v| v.is_finite())?;
    let deger = if deger == 0.0 {
        0.0
    } else if negatif {
        -deger
    } else {
        deger
    };
    Some((deger, leading_zero))
}

/// Metni verilen ondalık ayırıcıya göre çözer.
///
/// Diğer ayırıcı yalnızca tamsayı kısmında, binlik gruplamasına uyarak geçebilir.
pub fn sayi_metni_coz(t: &str, ondalik: Ayirici) -> Option<f64> {
    coz_ayrintili(t, ondalik).map(|(v, _)| v)
}

/// Hücreyi verilen ondalık ayırıcıyla yorumlar; `None` ise sayı metni kendi
/// ayırıcısıyla çözülür, belirsiz metin `Text` kalır.
pub fn interpret_with(c: &Cell, ondalik: Option<Ayirici>) -> Value {
    match c {
        Cell::String(s) => interpret_text(s, ondalik),
        diger => interpret_digeri(diger),
    }
}

/// Sütun hücrelerinden ondalık ayırıcıyı çıkarır (yalnızca metin hücrelerine bakar).
pub fn ondalik_cikar<'a>(hucreler: impl IntoIterator<Item = &'a Cell>) -> OndalikCikarim {
    const EN_FAZLA: usize = 5;
    let mut nokta: Vec<String> = Vec::new();
    let mut virgul: Vec<String> = Vec::new();
    let mut belirsiz: Vec<String> = Vec::new();
    let mut nokta_var = false;
    let mut virgul_var = false;
    let ekle = |liste: &mut Vec<String>, t: &str| {
        if liste.len() < EN_FAZLA && !liste.iter().any(|x| x == t) {
            liste.push(t.to_string());
        }
    };
    for c in hucreler {
        let Cell::String(s) = c else { continue };
        let t = s.trim();
        match sayi_bicimi(t) {
            Some(SayiBicimi::Kesin(Ayirici::Nokta)) => {
                nokta_var = true;
                ekle(&mut nokta, t);
            }
            Some(SayiBicimi::Kesin(Ayirici::Virgul)) => {
                virgul_var = true;
                ekle(&mut virgul, t);
            }
            Some(SayiBicimi::Belirsiz) => ekle(&mut belirsiz, t),
            Some(SayiBicimi::Ayiricisiz) | None => {}
        }
    }
    match (nokta_var, virgul_var) {
        (true, true) => OndalikCikarim::Celiski { nokta, virgul },
        (true, false) => OndalikCikarim::Kesin(Ayirici::Nokta),
        (false, true) => OndalikCikarim::Kesin(Ayirici::Virgul),
        (false, false) if !belirsiz.is_empty() => OndalikCikarim::Belirsiz { ornekler: belirsiz },
        (false, false) => OndalikCikarim::Gereksiz,
    }
}

/// Bir ham hücreyi yorumlar (`interpret_with(c, None)`).
pub fn interpret(c: &Cell) -> Value {
    interpret_with(c, None)
}

/// Metin dışı hücrelerin yorumu.
fn interpret_digeri(c: &Cell) -> Value {
    match c {
        Cell::Empty | Cell::Error(_) => Value::Missing,
        Cell::Float(f) if !f.is_finite() => Value::Missing,
        // -0.0, +0.0'a normalleştirilir (bit düzeyinde eşitlik denetimleri için).
        Cell::Float(f) => Value::Number {
            value: if *f == 0.0 { 0.0 } else { *f },
            leading_zero: false,
        },
        Cell::Int(i) => Value::Number {
            value: *i as f64,
            leading_zero: false,
        },
        Cell::String(s) => Value::Text(s.trim().to_string()),
        Cell::Bool(b) => Value::Bool(*b),
        Cell::DateTime(f) => Value::Date(*f),
        Cell::DateTimeIso(s) => match iso_to_serial(s) {
            Some(serial) => Value::Date(serial),
            None => Value::Text(s.trim().to_string()),
        },
        Cell::DurationIso(s) => Value::Text(s.trim().to_string()),
    }
}

/// Metin hücresini: boşsa eksik, sayı kalıbındaysa sayı, değilse kırpılmış metin olarak yorumlar.
fn interpret_text(s: &str, ondalik: Option<Ayirici>) -> Value {
    let t = s.trim();
    if t.is_empty() {
        return Value::Missing;
    }
    let ayirici = match ondalik {
        Some(a) => Some(a),
        None => match sayi_bicimi(t) {
            Some(SayiBicimi::Ayiricisiz) => Some(Ayirici::Nokta),
            Some(SayiBicimi::Kesin(a)) => Some(a),
            Some(SayiBicimi::Belirsiz) | None => None,
        },
    };
    // Aşırı uzun rakam dizileri taşarak sonsuza gider; metin olarak tutulur.
    match ayirici.and_then(|a| coz_ayrintili(t, a)) {
        Some((value, leading_zero)) => Value::Number {
            value,
            leading_zero,
        },
        None => Value::Text(t.to_string()),
    }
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
///
/// Excel'in var olmayan 1900-02-29 gününü (Lotus 1-2-3 uyumluluğu hatası) desteklemez:
/// `1900-02-29` `None` döner; 1900 yılı normal kurala göre artık yıl değildir.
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
            (Cell::String("1.234,5".into()), n(1234.5)),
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
            (Cell::DateTimeIso(" bozuk ".into()), Text("bozuk".into())),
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

    #[test]
    fn sayi_kalibi_reddedilenler() {
        for metin in ["+", "1,", ",5", "1,2,3", "\u{0661}\u{0662}", "-", ""] {
            let beklenen = if metin.is_empty() {
                Missing
            } else {
                Text(metin.into())
            };
            assert_eq!(
                interpret(&Cell::String(metin.into())),
                beklenen,
                "{metin:?}"
            );
        }
    }

    #[test]
    fn asiri_uzun_rakam_metin_olur() {
        let metin = format!("1{}", "0".repeat(400));
        assert_eq!(interpret(&Cell::String(metin.clone())), Text(metin));
    }

    #[test]
    fn sonlu_olmayan_float_eksik_olur() {
        assert_eq!(interpret(&Cell::Float(f64::NAN)), Missing);
        assert_eq!(interpret(&Cell::Float(f64::INFINITY)), Missing);
        assert_eq!(interpret(&Cell::Float(f64::NEG_INFINITY)), Missing);
    }

    #[test]
    fn eksi_sifir_float_artiya_normallesir() {
        match interpret(&Cell::Float(-0.0)) {
            Number { value, .. } => assert_eq!(value.to_bits(), 0.0f64.to_bits()),
            diger => panic!("{diger:?}"),
        }
        match interpret(&Cell::Int(0)) {
            Number { value, .. } => assert_eq!(value.to_bits(), 0.0f64.to_bits()),
            diger => panic!("{diger:?}"),
        }
    }

    #[test]
    fn eksi_isaretli_bastaki_sifir() {
        assert_eq!(
            interpret(&Cell::String("-012".into())),
            Number {
                value: -12.0,
                leading_zero: true
            }
        );
    }

    #[test]
    fn bozuk_iso_metinleri_none() {
        for metin in [
            "2025-01-01T",
            "2025-0\u{e9}-01",
            "2025-01-01T12:00",
            "2025-13-01",
            "2025-01-01T25:00:00",
        ] {
            assert_eq!(iso_to_serial(metin), None, "{metin:?}");
        }
    }

    #[test]
    fn kesirli_saniye() {
        let s = iso_to_serial("2025-01-01T12:00:00.5").expect("geçerli");
        let beklenen = 45658.0 + 43200.5 / 86400.0;
        assert!((s - beklenen).abs() < 1e-12, "{s}");
    }

    #[test]
    fn excel_hayali_1900_subati_desteklenmez() {
        assert_eq!(iso_to_serial("1900-02-29"), None);
    }

    fn n(v: f64) -> Value {
        Number {
            value: v,
            leading_zero: false,
        }
    }

    #[test]
    fn sayi_bicimi_tablosu() {
        use Ayirici::{Nokta, Virgul};
        use SayiBicimi::*;
        let durumlar: [(&str, Option<SayiBicimi>); 20] = [
            ("3,5", Some(Kesin(Virgul))),
            ("12.5", Some(Kesin(Nokta))),
            ("1.234,5", Some(Kesin(Virgul))),
            ("1,234.5", Some(Kesin(Nokta))),
            ("12.500", Some(Belirsiz)),
            ("12,500", Some(Belirsiz)),
            ("1.000", Some(Belirsiz)),
            ("1234,567", Some(Kesin(Virgul))),
            ("0,500", Some(Kesin(Virgul))),
            ("1.234.567", Some(Kesin(Virgul))),
            ("1,234,567", Some(Kesin(Nokta))),
            ("1.23,5", None),
            ("1,", None),
            (",5", None),
            ("1..2", None),
            ("12", Some(Ayiricisiz)),
            ("-12.500", Some(Belirsiz)),
            ("1.2.3", None),
            ("1.234,5,6", None),
            ("abc", None),
        ];
        for (t, beklenen) in durumlar {
            assert_eq!(sayi_bicimi(t), beklenen, "{t:?}");
        }
        assert_eq!(sayi_bicimi(" +0,25 "), Some(SayiBicimi::Kesin(Virgul)));
        assert_eq!(sayi_bicimi(""), None);
        assert_eq!(sayi_bicimi("-"), None);
    }

    #[test]
    fn sayi_metni_coz_tablosu() {
        use Ayirici::{Nokta, Virgul};
        // (metin, Nokta ile, Virgul ile)
        let durumlar: [(&str, Option<f64>, Option<f64>); 19] = [
            ("3,5", None, Some(3.5)),
            ("12.5", Some(12.5), None),
            ("1.234,5", None, Some(1234.5)),
            ("1,234.5", Some(1234.5), None),
            ("12.500", Some(12.5), Some(12500.0)),
            ("12,500", Some(12500.0), Some(12.5)),
            ("1.000", Some(1.0), Some(1000.0)),
            ("1234,567", None, Some(1234.567)),
            ("0,500", None, Some(0.5)),
            ("1.234.567", None, Some(1234567.0)),
            ("1,234,567", Some(1234567.0), None),
            ("1.23,5", None, None),
            ("1,", None, None),
            (",5", None, None),
            ("1..2", None, None),
            ("12", Some(12.0), Some(12.0)),
            ("-12.500", Some(-12.5), Some(-12500.0)),
            ("1.2.3", None, None),
            ("-0", Some(0.0), Some(0.0)),
        ];
        for (t, nokta, virgul) in durumlar {
            assert_eq!(sayi_metni_coz(t, Nokta), nokta, "{t:?} Nokta");
            assert_eq!(sayi_metni_coz(t, Virgul), virgul, "{t:?} Virgul");
        }
        let sifir = sayi_metni_coz("-0", Nokta).unwrap();
        assert!(sifir.is_sign_positive());
        assert_eq!(sayi_metni_coz("+7,5", Virgul), Some(7.5));
        assert_eq!(sayi_metni_coz("1e3", Nokta), None);
        let uzun = "9".repeat(400);
        assert_eq!(sayi_metni_coz(&uzun, Nokta), None);
    }

    #[test]
    fn baslangic_sifiri_binlik_atildiktan_sonra() {
        let lz = |t: &str, a| match interpret_with(&Cell::String(t.into()), Some(a)) {
            Number { leading_zero, .. } => leading_zero,
            baska => panic!("{baska:?}"),
        };
        assert!(lz("012", Ayirici::Nokta));
        assert!(!lz("0,5", Ayirici::Virgul));
        assert!(!lz("12.500", Ayirici::Virgul));
        assert!(!lz("0", Ayirici::Nokta));
    }

    #[test]
    fn interpret_with_none_ve_some() {
        let s = |t: &str| Cell::String(t.into());
        // None: belirsiz metin, Text kalır; kesin olanlar kendi yönleriyle.
        assert_eq!(interpret_with(&s("12.500"), None), Text("12.500".into()));
        assert_eq!(interpret_with(&s("1.234,5"), None), n(1234.5));
        assert_eq!(interpret_with(&s("1,234.5"), None), n(1234.5));
        assert_eq!(interpret_with(&s("3,5"), None), n(3.5));
        assert_eq!(interpret_with(&s("12"), None), n(12.0));
        // Some: belirsiz metin seçilen yönle çözülür; çözülemeyen Text.
        assert_eq!(
            interpret_with(&s("12.500"), Some(Ayirici::Virgul)),
            n(12500.0)
        );
        assert_eq!(interpret_with(&s("12.500"), Some(Ayirici::Nokta)), n(12.5));
        assert_eq!(
            interpret_with(&s(" 3,5 "), Some(Ayirici::Nokta)),
            Text("3,5".into())
        );
        assert_eq!(interpret_with(&s("  "), Some(Ayirici::Nokta)), Missing);
        // Metin dışı hücreler ayırıcıdan etkilenmez.
        assert_eq!(
            interpret_with(&Cell::Float(12500.0), Some(Ayirici::Nokta)),
            n(12500.0)
        );
        assert_eq!(interpret_with(&Cell::Int(3), Some(Ayirici::Virgul)), n(3.0));
        assert_eq!(
            interpret_with(&Cell::Float(f64::NAN), Some(Ayirici::Virgul)),
            Missing
        );
        assert_eq!(interpret_with(&Cell::Bool(true), None), Bool(true));
        assert_eq!(interpret(&s("12.500")), interpret_with(&s("12.500"), None));
    }

    #[test]
    fn ondalik_cikar_dort_sonuc() {
        let s = |t: &str| Cell::String(t.into());
        assert_eq!(
            ondalik_cikar(&[s("12"), s("abc"), Cell::Float(1.5), Cell::Empty]),
            OndalikCikarim::Gereksiz
        );
        assert_eq!(
            ondalik_cikar(&[s("12.500"), s("3,5"), s("9.800")]),
            OndalikCikarim::Kesin(Ayirici::Virgul)
        );
        assert_eq!(
            ondalik_cikar(&[s("12.500"), s("9.800"), s(" 12.500 ")]),
            OndalikCikarim::Belirsiz {
                ornekler: vec!["12.500".into(), "9.800".into()]
            }
        );
        assert_eq!(
            ondalik_cikar(&[s("12.5"), s("12.500"), s("3,5"), s("12.5"), s("1,234.5")]),
            OndalikCikarim::Celiski {
                nokta: vec!["12.5".into(), "1,234.5".into()],
                virgul: vec!["3,5".into()],
            }
        );
    }

    #[test]
    fn ondalik_cikar_en_fazla_bes_ornek() {
        let hucreler: Vec<Cell> = (1..=8).map(|i| Cell::String(format!("{i}.000"))).collect();
        match ondalik_cikar(&hucreler) {
            OndalikCikarim::Belirsiz { ornekler } => {
                assert_eq!(ornekler, ["1.000", "2.000", "3.000", "4.000", "5.000"]);
            }
            diger => panic!("{diger:?}"),
        }
    }

    #[test]
    fn ondalik_cikar_gercek_sayilari_yok_sayar() {
        // Excel'in gerçek sayıları (12.5 gibi) metin ayırıcı kanıtı sayılmaz.
        let h = [
            Cell::Float(12.5),
            Cell::Int(3),
            Cell::String("9.800".into()),
        ];
        assert_eq!(
            ondalik_cikar(&h),
            OndalikCikarim::Belirsiz {
                ornekler: vec!["9.800".into()]
            }
        );
    }
}
