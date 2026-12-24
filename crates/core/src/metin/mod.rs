//! Kullanıcıya dönük metinler, dil başına bir küme (spec §2.1).
//!
//! `Metinler` yapısının iki örneği vardır: `TR` (tr.rs) ve `EN` (en.rs). İki örnek aynı tiptedir;
//! bir dilde bir alan eksikse derleme durur. Yapılar `metin_yapilari!` ile tanımlanır; makro her
//! alanı `alanlar` için de sayar, böylece eksiksizlik testleri (tests/metin.rs) yeni alanları
//! kendiliğinden gezer.
//!
//! Alan türleri:
//! - `metin ad: &'static str;` — sabit metin. APA metinlerinde '*' ile çevrili bölümler italiktir.
//! - `kalip ad: fn(...) -> String => (örnek argümanlar);` — içinde sayı ya da ad geçen metin
//!   (kalıp işlevi; parça birleştirmesi değildir). Testler alanı örnek argümanlarla çağırır.
//! - `grup ad: AltYapi;` — alan grubu (alt yapı).

use serde::{Deserialize, Serialize};

mod en;
mod tr;

pub use en::EN;
pub use tr::TR;

/// Arayüzün ve dosyanın dili.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Dil {
    #[default]
    Tr,
    En,
}

impl Dil {
    /// Dilin metin kümesi.
    pub fn metinler(self) -> &'static Metinler {
        match self {
            Dil::Tr => &TR,
            Dil::En => &EN,
        }
    }
}

/// Metin yapılarını tanımlar ve her yapıya alanlarını sayan `alanlari_topla`'yı ekler.
macro_rules! metin_yapilari {
    ($(
        $(#[$ym:meta])*
        pub struct $ad:ident {
            $(
                $(#[$am:meta])*
                $tur:ident $alan:ident : $ty:ty $(=> ($($ornek:expr),* $(,)?))? ;
            )*
        }
    )*) => {
        $(
            $(#[$ym])*
            pub struct $ad {
                $( $(#[$am])* pub $alan: $ty, )*
            }

            impl $ad {
                fn alanlari_topla(m: &Self, v: &mut Vec<(&'static str, String)>) {
                    $( metin_yapilari!(@alan $tur m, v, $ad, $alan [$($($ornek),*)?]); )*
                }
            }
        )*
    };
    (@alan metin $m:ident, $v:ident, $ad:ident, $alan:ident []) => {
        $v.push((concat!(stringify!($ad), ".", stringify!($alan)), $m.$alan.to_string()));
    };
    (@alan kalip $m:ident, $v:ident, $ad:ident, $alan:ident [$($ornek:expr),*]) => {
        $v.push((concat!(stringify!($ad), ".", stringify!($alan)), ($m.$alan)($($ornek),*)));
    };
    (@alan grup $m:ident, $v:ident, $ad:ident, $alan:ident []) => {
        AlanSayici::topla(&$m.$alan, $v);
    };
}

/// Alt yapıları `grup` alanı olarak gezmek için.
trait AlanSayici {
    fn topla(&self, v: &mut Vec<(&'static str, String)>);
}

macro_rules! alan_sayici {
    ($($ad:ident),*) => {
        $(impl AlanSayici for $ad {
            fn topla(&self, v: &mut Vec<(&'static str, String)>) {
                $ad::alanlari_topla(self, v);
            }
        })*
    };
}

metin_yapilari! {
    /// Bir dilin bütün metinleri.
    pub struct Metinler {
        /// APA tablosunun metinleri.
        grup apa: ApaMetinleri;
        /// Sonuç dosyasının varsayılan sayfa adları (spec §4.2).
        grup sayfa: SayfaAdlari;
    }

    /// Sonuç dosyasının varsayılan sayfa adları, sayfa görevi başına (spec §4.2, §4.3).
    /// Okuyucu bir görevin sayfasını eşlemedeki ad, Türkçe ad, İngilizce ad sırasıyla arar
    /// (`io::sayfa::sayfa_bul`). APA sayfalarının ikisi her dilde dosyada kalır; adları her
    /// dilde aynıdır.
    pub struct SayfaAdlari {
        metin atama: &'static str;
        metin denge: &'static str;
        metin parametreler: &'static str;
        metin apa_tr: &'static str;
        metin apa_en: &'static str;
    }

    /// APA tablosunun pilot sonrası kesinleşen metinleri (v0.3.1 tasarım §10). Kesin metinler
    /// `docs/superpowers/specs/2026-12-20-v031-metin-tablosu.md`'nin "Kararlar" bölümündedir
    /// (proje sahibi, 20 Aralık 2026). '*' ile çevrili bölümler italik yazılır.
    pub struct ApaMetinleri {
        /// Karar sütununun başlığı; ardından " (*α* = .05)" gelir (§10/1).
        metin karar_baslik: &'static str;
        /// Ham *p* < α (§10/1).
        metin karar_anlamli: &'static str;
        /// Ham *p* ≥ α (§10/1).
        metin karar_anlamsiz: &'static str;
        /// Sayı satırının adının eki (§10/2): Türkçe "Ort. (SS)", İngilizce "*M* (*SD*)".
        metin sayi_satiri: &'static str;
        /// Tabloda herhangi bir bilgide eksik varsa Not'a eklenen cümle (§7.3, §10/5).
        metin not_eksik: &'static str;
        /// Dengelemede kullanılmayan (kapalı) bilgilerin dipnotu (§7.4, §10/6).
        metin dipnot_kapali: &'static str;
        /// Birleşik Not cümlesi (§7.5, §10/4): *p* değerlerinin betimleyici olduğu, dengeyi SMD'nin
        /// gösterdiği ve Karar sütununun nasıl okunacağı. Not'ta test cümlelerinden sonra gelir.
        metin not_p: &'static str;
    }
}

alan_sayici!(Metinler, ApaMetinleri, SayfaAdlari);

/// Bir metin kümesinin bütün alanları, tanım sırasıyla: (`Yapı.alan`, metin). Kalıp işlevleri
/// örnek argümanlarıyla çağrılır. Eksiksizlik testleri içindir.
pub fn alanlar(m: &Metinler) -> Vec<(&'static str, String)> {
    let mut v = Vec::new();
    Metinler::alanlari_topla(m, &mut v);
    v
}

#[cfg(test)]
mod tests {
    // Kalıp ve grup alanlarının sayılması; gerçek metin uydurmamak için deneme yapısıyla.
    use super::AlanSayici;

    metin_yapilari! {
        pub struct Deneme {
            metin duz: &'static str;
            kalip iki: fn(&str, u32) -> String => ("a", 2);
            grup alt: AltDeneme;
        }

        pub struct AltDeneme {
            kalip sifir: fn() -> String => ();
        }
    }

    alan_sayici!(AltDeneme);

    fn iki(a: &str, n: u32) -> String {
        format!("{a}{n}")
    }

    fn sifir() -> String {
        "0".into()
    }

    #[test]
    fn makro_butun_alan_turlerini_sayar() {
        let d = Deneme {
            duz: "x",
            iki,
            alt: AltDeneme { sifir },
        };
        let mut v = Vec::new();
        Deneme::alanlari_topla(&d, &mut v);
        assert_eq!(
            v,
            vec![
                ("Deneme.duz", "x".to_string()),
                ("Deneme.iki", "a2".to_string()),
                ("AltDeneme.sifir", "0".to_string()),
            ]
        );
    }
}
