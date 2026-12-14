//! APA sayı yazımı: en kısa ondalık gösterimden, sıfırdan uzağa yuvarlama.

use serde::{Deserialize, Serialize};

/// Tablonun sayı ve ayırıcı biçimi.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub enum ApaBicimi {
    /// Ondalık virgül, binlik nokta.
    TrVirgul,
    /// Ondalık nokta, binlik virgül (Türkçe metin).
    TrNokta,
    /// Ondalık nokta, binlik virgül (İngilizce metin).
    En,
}

const EKSI: char = '\u{2212}';
const TANIMSIZ: &str = "—";

/// Ondalık sayı metnini (yalnızca rakamlar) bir artırır.
fn bir_artir(rakamlar: &mut Vec<u8>) {
    for r in rakamlar.iter_mut().rev() {
        if *r == b'9' {
            *r = b'0';
        } else {
            *r += 1;
            return;
        }
    }
    rakamlar.insert(0, b'1');
}

/// Sayının en kısa ondalık gösteriminden, yarım değerleri sıfırdan uzağa
/// yuvarlar. Ayırıcısız, "." ondalıklı, "-" eksili; sıfıra yuvarlanan negatif
/// sayı eksisiz yazılır. Sonlu olmayan girdi için boş metin döner.
pub fn yuvarla_metin(x: f64, basamak: u32) -> String {
    if !x.is_finite() {
        return String::new();
    }
    let basamak = basamak as usize;
    // Rust Display f64 için üstel gösterim kullanmaz; en kısa gidiş-dönüş
    // gösterimini verir.
    let tam = format!("{}", x.abs());
    let (tam_kisim, kesir) = tam.split_once('.').unwrap_or((tam.as_str(), ""));
    let mut rakamlar: Vec<u8> = tam_kisim.bytes().collect();
    let tam_uzunluk = rakamlar.len();
    let kesir = kesir.as_bytes();
    for i in 0..basamak {
        rakamlar.push(kesir.get(i).copied().unwrap_or(b'0'));
    }
    if kesir.get(basamak).is_some_and(|&r| r >= b'5') {
        bir_artir(&mut rakamlar);
    }
    let yeni_tam = rakamlar.len() - basamak;
    debug_assert!(yeni_tam >= tam_uzunluk);
    let sifir = rakamlar.iter().all(|&r| r == b'0');
    let mut metin = String::new();
    if x < 0.0 && !sifir {
        metin.push('-');
    }
    for (i, &r) in rakamlar.iter().enumerate() {
        if i == yeni_tam {
            metin.push('.');
        }
        metin.push(r as char);
    }
    metin
}

fn ayiricilar(bicim: ApaBicimi) -> (char, char) {
    match bicim {
        ApaBicimi::TrVirgul => ('.', ','),
        ApaBicimi::TrNokta | ApaBicimi::En => (',', '.'),
    }
}

/// Biçime göre ondalık ve binlik ayırıcılı, U+2212 eksili sayı. Tanımsız ya da
/// sonlu olmayan değer "—" olur.
pub fn sayi(x: Option<f64>, basamak: u32, bicim: ApaBicimi) -> String {
    let Some(x) = x.filter(|v| v.is_finite()) else {
        return TANIMSIZ.to_string();
    };
    let metin = yuvarla_metin(x, basamak);
    let (eksi, govde) = match metin.strip_prefix('-') {
        Some(g) => (true, g),
        None => (false, metin.as_str()),
    };
    let (tam, kesir) = match govde.split_once('.') {
        Some((t, k)) => (t, Some(k)),
        None => (govde, None),
    };
    let (binlik, ondalik) = ayiricilar(bicim);
    let mut cikti = String::new();
    if eksi {
        cikti.push(EKSI);
    }
    let n = tam.len();
    for (i, c) in tam.chars().enumerate() {
        if i > 0 && (n - i) % 3 == 0 {
            cikti.push(binlik);
        }
        cikti.push(c);
    }
    if let Some(k) = kesir {
        cikti.push(ondalik);
        cikti.push_str(k);
    }
    cikti
}

/// APA *p* değeri: baştaki sıfırsız; ".00" yerine üç ondalık; .001 altı
/// "< .001"; 1,00 olacaksa "> .99"; tanımsızsa "—".
pub fn p_degeri(p: Option<f64>, bicim: ApaBicimi) -> String {
    let Some(p) = p.filter(|v| v.is_finite() && *v >= 0.0) else {
        return TANIMSIZ.to_string();
    };
    let (_, ondalik) = ayiricilar(bicim);
    let sifirsiz = |metin: String| {
        let kuyruk = metin.strip_prefix("0.").unwrap_or(&metin).to_string();
        format!("{ondalik}{kuyruk}")
    };
    if p < 0.001 {
        return format!("< {ondalik}001");
    }
    let iki = yuvarla_metin(p, 2);
    if p >= 1.0 || iki == "1.00" {
        return format!("> {ondalik}99");
    }
    if iki == "0.00" {
        return sifirsiz(yuvarla_metin(p, 3));
    }
    sifirsiz(iki)
}

/// Oran × 100, bir ondalıkla.
pub fn yuzde(oran: Option<f64>, bicim: ApaBicimi) -> String {
    sayi(oran.map(|o| o * 100.0), 1, bicim)
}

#[cfg(test)]
mod tests {
    use super::ApaBicimi::{En, TrNokta, TrVirgul};
    use super::*;

    #[test]
    fn yuvarla_metin_yarimlar_sifirdan_uzaga() {
        assert_eq!(yuvarla_metin(2.675, 2), "2.68");
        assert_eq!(yuvarla_metin(0.125, 2), "0.13");
        assert_eq!(yuvarla_metin(-0.125, 2), "-0.13");
        assert_eq!(yuvarla_metin(9.995, 2), "10.00");
        assert_eq!(yuvarla_metin(-0.004, 2), "0.00");
        assert_eq!(yuvarla_metin(1e-7, 2), "0.00");
        assert_eq!(yuvarla_metin(1234567.891, 2), "1234567.89");
        assert_eq!(yuvarla_metin(2.5, 0), "3");
        assert_eq!(yuvarla_metin(1e21, 1), "1000000000000000000000.0");
    }

    #[test]
    fn sayi_ayiricilar_ve_eksi() {
        assert_eq!(sayi(Some(1234567.891), 2, TrVirgul), "1.234.567,89");
        assert_eq!(sayi(Some(1234567.891), 2, TrNokta), "1,234,567.89");
        assert_eq!(sayi(Some(1234567.891), 2, En), "1,234,567.89");
        assert_eq!(sayi(Some(1234.5), 2, TrVirgul), "1.234,50");
        assert_eq!(sayi(Some(-0.005), 2, TrVirgul), "\u{2212}0,01");
        assert_eq!(sayi(Some(-0.004), 2, En), "0.00");
        assert_eq!(sayi(None, 2, En), "—");
        assert_eq!(sayi(Some(f64::NAN), 2, En), "—");
        assert_eq!(sayi(Some(f64::INFINITY), 2, En), "—");
        assert_eq!(sayi(Some(1234.0), 0, TrVirgul), "1.234");
        assert_eq!(sayi(Some(999.996), 2, En), "1,000.00");
    }

    #[test]
    fn p_degeri_kurallari() {
        let t = [
            (0.7349, ".73"),
            (0.0049, ".005"),
            (0.0012, ".001"),
            (0.00099, "< .001"),
            (0.995, "> .99"),
            (0.999, "> .99"),
            (0.994, ".99"),
            (0.05, ".05"),
            (0.0499, ".05"),
            (0.001, ".001"),
            (1.0, "> .99"),
        ];
        for (p, beklenen) in t {
            assert_eq!(p_degeri(Some(p), En), beklenen, "p = {p}");
            assert_eq!(p_degeri(Some(p), TrNokta), beklenen, "p = {p}");
        }
        assert_eq!(p_degeri(None, En), "—");
        assert_eq!(p_degeri(Some(0.7349), TrVirgul), ",73");
        assert_eq!(p_degeri(Some(0.00099), TrVirgul), "< ,001");
        assert_eq!(p_degeri(Some(0.995), TrVirgul), "> ,99");
    }

    #[test]
    fn p_degeri_hic_bozuk_cikti_vermez() {
        for i in 0..=10_000 {
            let p = f64::from(i) / 10_000.0;
            let s = p_degeri(Some(p), En);
            for yasak in [".000", ",000", "1.00", "0."] {
                assert!(!s.contains(yasak), "p = {p}: {s}");
            }
            assert!(!s.is_empty());
        }
    }

    #[test]
    fn yuzde_bir_ondalik() {
        assert_eq!(yuzde(Some(0.42), TrVirgul), "42,0");
        assert_eq!(yuzde(Some(1.0 / 3.0), En), "33.3");
    }
}
