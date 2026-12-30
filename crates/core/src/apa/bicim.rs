//! APA sayı yazımı: en kısa ondalık gösterimden, sıfırdan uzağa yuvarlama.

use serde::{Deserialize, Serialize};

use crate::config::Alfa;
use crate::metin::Dil;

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

impl ApaBicimi {
    /// Tablonun metin dili: `En` İngilizce, ikisi de Türkçe (ayırıcıları farklı).
    pub fn dil(self) -> Dil {
        match self {
            ApaBicimi::En => Dil::En,
            ApaBicimi::TrVirgul | ApaBicimi::TrNokta => Dil::Tr,
        }
    }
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
    yuvarla_kaydirmali(x, 0, basamak)
}

/// `yuvarla_metin`, ama önce ondalık noktayı en kısa gösterim metni üzerinde
/// `kaydir` hane sağa kaydırır (kayan nokta çarpımı yapılmaz).
fn yuvarla_kaydirmali(x: f64, kaydir: usize, basamak: u32) -> String {
    if !x.is_finite() {
        return String::new();
    }
    let basamak = basamak as usize;
    // Rust Display f64 için üstel gösterim kullanmaz; en kısa gidiş-dönüş
    // gösterimini verir.
    let tam = format!("{}", x.abs());
    let (tam_kisim, kesir) = tam.split_once('.').unwrap_or((tam.as_str(), ""));
    let mut tam_kisim = tam_kisim.to_string();
    let mut kesir = kesir.to_string();
    for _ in 0..kaydir {
        let r = if kesir.is_empty() {
            '0'
        } else {
            kesir.remove(0)
        };
        tam_kisim.push(r);
    }
    let tam_kisim = tam_kisim.trim_start_matches('0');
    let tam_kisim = if tam_kisim.is_empty() { "0" } else { tam_kisim };
    let mut rakamlar: Vec<u8> = tam_kisim.bytes().collect();
    let kesir = kesir.as_bytes();
    for i in 0..basamak {
        rakamlar.push(kesir.get(i).copied().unwrap_or(b'0'));
    }
    if kesir.get(basamak).is_some_and(|&r| r >= b'5') {
        bir_artir(&mut rakamlar);
    }
    let yeni_tam = rakamlar.len() - basamak;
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
    sayi_metninden(&yuvarla_metin(x, basamak), bicim)
}

/// "-" eksili, "." ondalıklı yuvarlanmış metni biçime göre yazar.
fn sayi_metninden(metin: &str, bicim: ApaBicimi) -> String {
    let (eksi, govde) = match metin.strip_prefix('-') {
        Some(g) => (true, g),
        None => (false, metin),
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

/// APA *p* değeri (proje sahibinin kararı, 14 Aralık 2026): her zaman üç
/// ondalık, 1'in altında baştaki sıfırsız; .001 altı "< .001"; üç ondalıkta
/// 1'e yuvarlanan değer "1.000"; tanımsızsa "—".
pub fn p_degeri(p: Option<f64>, bicim: ApaBicimi) -> String {
    let Some(p) = p.filter(|v| v.is_finite() && *v >= 0.0) else {
        return TANIMSIZ.to_string();
    };
    let (_, ondalik) = ayiricilar(bicim);
    if p < 0.001 {
        return format!("< {ondalik}001");
    }
    let uc = yuvarla_metin(p, 3);
    match uc.strip_prefix("0.") {
        Some(kuyruk) if p < 1.0 => format!("{ondalik}{kuyruk}"),
        _ => format!("1{ondalik}000"),
    }
}

/// α'nın tablodaki yazımı: baştaki sıfırsız, biçimin ondalık ayırıcısıyla (",05", ".001").
pub fn alfa_metni(alfa: Alfa, bicim: ApaBicimi) -> String {
    let (_, ondalik) = ayiricilar(bicim);
    let kuyruk = match alfa {
        Alfa::A05 => "05",
        Alfa::A01 => "01",
        Alfa::A001 => "001",
    };
    format!("{ondalik}{kuyruk}")
}

/// APA tablosunun *p* hücresi: `p_degeri`, ama metin Karar ile çelişmesin (proje sahibi kararı,
/// tasarım §6.2). Karar ham *p* ile verilir (*p* < α → anlamlı). Üç ondalıklı metnin değeri ham
/// *p*'nin α'ya göre tarafıyla çelişiyorsa (ör. *p* = 0,0496 → ".050") ondalık, çelişki kalkana
/// kadar artırılır (en çok 6; aynı yuvarlama kuralı: en kısa ondalık gösterimden, yarım değer
/// sıfırdan uzağa). Altı ondalıkta da çelişiyorsa ve ham *p* < α ise APA'nın eşitsizlik biçimi
/// yazılır: "< .05". ".001" altı her zaman "< .001"dir (α ≥ .001 olduğundan Karar ile uyumlu).
/// Yalnızca APA tablosu kullanır; Denge raporu ve ayrıntılı tablo `p_degeri` ile kalır.
pub fn p_degeri_alfa(p: Option<f64>, alfa: Alfa, bicim: ApaBicimi) -> String {
    let uc = p_degeri(p, bicim);
    let Some(p) = p.filter(|v| v.is_finite() && *v >= 0.001) else {
        return uc;
    };
    let anlamli = p < alfa.value();
    // α, binde birlerle tam sayı.
    let alfa_binde: u64 = match alfa {
        Alfa::A05 => 50,
        Alfa::A01 => 10,
        Alfa::A001 => 1,
    };
    // Yuvarlanmış metnin değeri α'dan küçük görünüyor mu (ondalık tam sayı karşılaştırması).
    let kucuk_gorunur = |metin: &str, basamak: u32| -> bool {
        let rakamlar: String = metin.chars().filter(char::is_ascii_digit).collect();
        match rakamlar.parse::<u64>() {
            Ok(v) => v < alfa_binde * 10u64.pow(basamak - 3),
            // 1'e yakın p'nin bu kadar uzun rakam dizisi olmaz; güvenli taraf: çelişmez say.
            Err(_) => !anlamli,
        }
    };
    if kucuk_gorunur(&yuvarla_metin(p, 3), 3) == anlamli {
        return uc;
    }
    let (_, ondalik) = ayiricilar(bicim);
    for basamak in 4..=6 {
        let m = yuvarla_metin(p, basamak);
        if kucuk_gorunur(&m, basamak) == anlamli
            && let Some(kuyruk) = m.strip_prefix("0.")
        {
            return format!("{ondalik}{kuyruk}");
        }
    }
    if anlamli {
        format!("< {}", alfa_metni(alfa, bicim))
    } else {
        // Ulaşılmaz: α üç ondalıkta tam yazıldığından ham p ≥ α'nın metni α'dan küçük görünmez.
        uc
    }
}

/// Oran × 100, bir ondalıkla.
pub fn yuzde(oran: Option<f64>, bicim: ApaBicimi) -> String {
    let Some(o) = oran.filter(|v| v.is_finite()) else {
        return TANIMSIZ.to_string();
    };
    sayi_metninden(&yuvarla_kaydirmali(o, 2, 1), bicim)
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
        // Proje sahibinin kararı (14 Aralık 2026): her zaman üç ondalık.
        let t = [
            (0.7349, ".735"),
            (0.0493, ".049"),
            (0.0049, ".005"),
            (0.0012, ".001"),
            // .001'in altı her zaman "< .001" (0,0005 de; yuvarlanınca .001
            // olsa bile).
            (0.0005, "< .001"),
            (0.00049, "< .001"),
            (0.00099, "< .001"),
            (0.0009, "< .001"),
            // Üç ondalıkta 1'e yuvarlanan p "1.000" (proje sahibi, 14 Aralık 2026).
            (0.9995, "1.000"),
            (0.9996, "1.000"),
            (0.9994, ".999"),
            (0.999, ".999"),
            (0.995, ".995"),
            (0.05, ".050"),
            (0.0499, ".050"),
            (0.001, ".001"),
            (1.0, "1.000"),
            (0.0, "< .001"),
        ];
        for (p, beklenen) in t {
            assert_eq!(p_degeri(Some(p), En), beklenen, "p = {p}");
            assert_eq!(p_degeri(Some(p), TrNokta), beklenen, "p = {p}");
        }
        assert_eq!(p_degeri(None, En), "—");
        assert_eq!(p_degeri(Some(f64::NAN), TrVirgul), "—");
        assert_eq!(p_degeri(Some(0.0493), TrVirgul), ",049");
        assert_eq!(p_degeri(Some(0.7349), TrVirgul), ",735");
        assert_eq!(p_degeri(Some(0.00049), TrVirgul), "< ,001");
        assert_eq!(p_degeri(Some(0.9996), TrVirgul), "1,000");
        assert_eq!(p_degeri(Some(1.0), TrVirgul), "1,000");
        assert_eq!(p_degeri(Some(0.9994), TrVirgul), ",999");
    }

    #[test]
    fn p_degeri_hic_bozuk_cikti_vermez() {
        for i in 0..=10_000 {
            let p = f64::from(i) / 10_000.0;
            for bicim in [En, TrNokta, TrVirgul] {
                let s = p_degeri(Some(p), bicim);
                let bir = if bicim == TrVirgul { "1,000" } else { "1.000" };
                if p >= 0.9995 {
                    assert_eq!(s, bir, "p = {p}");
                    continue;
                }
                for yasak in [".000", ",000", "1.000", "1,000", "0.", "0,", ">"] {
                    assert!(!s.contains(yasak), "p = {p}: {s}");
                }
                let govde = s.trim_start_matches("< ");
                assert_eq!(govde.chars().count(), 4, "p = {p}: {s}");
            }
        }
    }

    #[test]
    fn yuzde_kayan_nokta_carpimi_olmadan() {
        assert_eq!(yuzde(Some(0.0045), En), "0.5");
        assert_eq!(yuzde(Some(0.0185), En), "1.9");
        assert_eq!(yuzde(Some(0.0515), TrVirgul), "5,2");
        assert_eq!(yuzde(Some(0.0295), En), "3.0");
        for k in 0..=10_000_u32 {
            let oran = f64::from(k) / 10_000.0;
            let onda_bir = (k + 5) / 10;
            let beklenen = format!("{}.{}", onda_bir / 10, onda_bir % 10);
            assert_eq!(yuzde(Some(oran), En), beklenen, "oran = {oran}");
        }
    }

    #[test]
    fn p_sinirlari() {
        assert_eq!(p_degeri(Some(0.0095), En), ".010");
        assert_eq!(p_degeri(Some(0.00095), En), "< .001");
        assert_eq!(p_degeri(Some(0.0009999), En), "< .001");
        assert_eq!(p_degeri(Some(0.9949), En), ".995");
        assert_eq!(p_degeri(Some(0.99949), En), ".999");
        assert_eq!(p_degeri(Some(0.99951), En), "1.000");
        assert_eq!(p_degeri(Some(0.99951), TrNokta), "1.000");
        assert_eq!(p_degeri(Some(0.0095), TrVirgul), ",010");
        assert_eq!(p_degeri(Some(0.9949), TrVirgul), ",995");
        assert_eq!(p_degeri(Some(0.0009999), TrVirgul), "< ,001");
    }

    #[test]
    fn uc_degerler() {
        assert_eq!(yuvarla_metin(5e-324, 2), "0.00");
        let s = yuvarla_metin(f64::MAX, 2);
        assert!(s.ends_with(".00"), "{s}");
        assert_eq!(s.len(), 309 + 3);
    }

    #[test]
    fn yuzde_bir_ondalik() {
        assert_eq!(yuzde(Some(0.42), TrVirgul), "42,0");
        assert_eq!(yuzde(Some(1.0 / 3.0), En), "33.3");
    }
}
