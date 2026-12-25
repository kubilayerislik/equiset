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
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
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
        /// Hata ayrıntıları (spec §6): arayüzün "Ayrıntı" bölmesinde gösterilen metin.
        grup ayrinti: AyrintiMetinleri;
        /// Dosyaya yazılan ve makinenin geri tanıdığı değerlerin görünen adları (spec §4.3).
        grup deger: DegerMetinleri;
        /// Hata ve yönlendirme iletileri (spec §5.3, §7).
        grup hata: HataMetinleri;
    }

    /// Hata ve yönlendirme iletilerinin kendisi (kodun yanındaki teknik ayrıntı değil;
    /// o `AyrintiMetinleri`'ndedir). **Taslak:** TR ve EN metinler taslaktır; kesin metinleri
    /// proje sahibi verir (plan Görev 12).
    pub struct HataMetinleri {
        /// `ESIK_ULASILAMAZ` (yönlendirme; spec §5.3): sütunun adı ve üç çözüm (boş hücreyi
        /// doldurmak, «Gruplara alma», o bilgiyi kapatmak). Taslak.
        kalip esik_ulasilamaz: fn(&str) -> String => ("A");
    }

    /// Makinenin okuduğu dile bağlı değerlerin görünen adları (spec §4.3, karar 7). Dosyada
    /// dosyanın dilindeki ad yazılır; çekirdek bunları yapı olarak taşır (`Duzey`,
    /// `TabakaEtiketi`, `GostergeSatiri`) ve metni yazarken kurar. İngilizce metinler taslaktır
    /// (kesin metinleri proje sahibi verir; plan Görev 12).
    pub struct DegerMetinleri {
        /// Atama sayfasındaki Grup hücresi: gruplara alınmayan kişi. Her iki dildeki biçimi de
        /// grup adı olarak yasaktır (`config::YASAK_GRUP_ADLARI`).
        metin atanmadi: &'static str;
        /// Atanmama nedeni: bilgisi eksik.
        metin eksik_veri: &'static str;
        /// Atanmama nedeni: rastgele seçilmedi.
        metin secilmedi: &'static str;
        /// Tek tabaka (`TabakaEtiketi::Tum`).
        metin tum_katilimcilar: &'static str;
        /// Az kişili seçeneklerin birleşik tabakası (`TabakaEtiketi::Kucuk`).
        metin az_kisili: &'static str;
        /// Az kişili seçeneklerin katıldığı tabaka (`TabakaEtiketi::KucukArti`): katılınan
        /// tabakanın etiketi.
        kalip az_kisili_arti: fn(&str) -> String => ("A");
        /// Birleştirilmiş nadir seçenekler (`Duzey::Diger`).
        metin diger: &'static str;
        /// Eksik değerlerin seçeneği (`Duzey::Eksik`).
        metin eksik: &'static str;
        /// Mantıksal doğru hücre (`Duzey::Dogru`).
        metin dogru: &'static str;
        /// Mantıksal yanlış hücre (`Duzey::Yanlis`).
        metin yanlis: &'static str;
        /// Eksik göstergesinin satır adı (`GostergeSatiri`): sütunun başlığı.
        kalip gosterge: fn(&str) -> String => ("A");
    }

    /// Çekirdek hatalarının ayrıntı metinleri (spec §6; `CoreError::ayrinti_dilde`). Arayüz
    /// iletinin kendisini kendi metinleriyle kurar; buradaki metin, kodun yanında gösterilen
    /// teknik ayrıntıdır. Yapılandırma ve şablon doğrulamasının ayrıntıları `error::Ayrinti`
    /// ile kurulur; alanın adı arayüze `HataAlanlari::ayrinti_anahtari` olarak gider.
    /// İngilizce metinler taslaktır (kesin metinleri proje sahibi verir; plan Görev 12).
    pub struct AyrintiMetinleri {
        /// `SAYFA_YOK`: sayfanın adı.
        kalip sayfa: fn(&str) -> String => ("S");
        /// `BASLIK_SATIRI_GECERSIZ`: seçilen satır ve sayfanın son satırı.
        kalip baslik_satiri: fn(u32, u32) -> String => (5, 3);
        /// `BIRDEN_FAZLA_KIMLIK`: virgülle ayrılmış sütun adları.
        kalip sutunlar: fn(&str) -> String => ("A, B");
        /// `BICIM_SURUMU_YENI`, `SABLON_SURUMU_YENI`: dosyanın sürümü ve desteklenen sürüm.
        kalip surum: fn(u32, u32) -> String => (4, 3);
        /// `AZAMI_CEKIM_ASILDI`: çekim sayısı, r, K, N.
        kalip azami_cekim: fn(u64, u32, u32, u32) -> String => (10, 2, 3, 40);
        /// `ONDALIK_AYIRICI_CELISKI`: sütun, nokta örnekleri, virgül örnekleri.
        kalip ondalik_celiski: fn(&str, &str, &str) -> String => ("S", "1.5", "2,5");
        /// `ONDALIK_AYIRICI_BELIRSIZ`: sütun ve örnekler.
        kalip ondalik_belirsiz: fn(&str, &str) -> String => ("S", "1.500");
        /// `DEGISKEN_SAYISI_COK_FAZLA`: kodlanmış değişken sayısı ve sınır.
        kalip degisken_sayisi: fn(u32, u32) -> String => (201, 200);
        /// `MATRIS_COK_BUYUK`: katılımcı ve değişken sayısı.
        kalip matris: fn(u32, u32) -> String => (50_001, 200);
        /// `HUCRE_COK_UZUN`: Excel satırı, sütun harfi, UTF-16 uzunluğu.
        kalip hucre: fn(u32, &str, u32) -> String => (3, "B", 32_768);
        /// Oluşturulma zamanı aralık dışında.
        metin olusturma_zamani: &'static str;
        /// Kimlik sütunu (dizini ya da başlığı) sütun listesinde yok.
        kalip kimlik_listede_yok: fn(&str) -> String => ("No");
        /// Kimlik sütunu dengelensin işaretli (sütun başlığı).
        kalip kimlik_dengelenemez: fn(&str) -> String => ("No");
        /// Kimlik sütunu orantılı dağıtılsın işaretli.
        kalip kimlik_orantili_dagitilamaz: fn(&str) -> String => ("No");
        /// Orantılı dağıtılan sütun seçenekli değil.
        kalip orantili_secenekli_olmali: fn(&str) -> String => ("S");
        /// Orantılı dağıtılan sütun dengelenmiyor.
        kalip orantili_dengelenmeli: fn(&str) -> String => ("S");
        /// Kullanılamaz sütun dengelensin işaretli.
        kalip kullanilamaz_dengelenemez: fn(&str) -> String => ("S");
        /// Şablonda türü bilinmeyen ya da kullanılamaz sütun dengelensin işaretli.
        kalip turu_bilinmeyen_dengelenemez: fn(&str) -> String => ("S");
        /// Grup etiketi boş.
        metin etiket_bos: &'static str;
        /// İki grup etiketi aynı.
        metin etiketler_ayni: &'static str;
        /// Grup etiketi çok uzun: deney grubu mu (değilse kontrol), uzunluk, sınır.
        kalip etiket_cok_uzun: fn(bool, usize, usize) -> String => (true, 256, 255);
        /// Grup etiketi atanmayanlara ayrılmış değer (değer argümandır).
        kalip etiket_ayrilmis: fn(&str) -> String => ("X");
        /// Bir düzey birden fazla birleştirmede: sütun, düzey, önceki hedef, yeni hedef.
        kalip duzey_cok_birlestirmede: fn(&str, &str, &str, &str) -> String => ("S", "a", "b", "c");
        /// Zincirleme birleştirme: sütun ve hem hedef hem kaynak olan düzey.
        kalip zincirleme_birlestirme: fn(&str, &str) -> String => ("S", "b");
        /// Birleştirilecek düzey veride yok.
        kalip duzey_veride_yok: fn(&str) -> String => ("a");
        /// Tohum metni geçersiz.
        kalip tohum_gecersiz: fn(&str) -> String => ("12a");
        /// Şablonda yinelenen başlık.
        kalip baslik_yinelenmis: fn(&str) -> String => ("S");
        /// Sürüm 1 sonuç dosyasında birden fazla kimlik sütunu (virgülle ayrılmış adlar).
        kalip birden_fazla_kimlik: fn(&str) -> String => ("A, B");
        /// Sürüm 1 şablonunda birden fazla kimlik sütunu (virgülle ayrılmış adlar).
        kalip sablonda_birden_fazla_kimlik: fn(&str) -> String => ("A, B");
        /// Sonuç dosyasının makine JSON'unda `config` yok.
        metin config_yok: &'static str;
        /// Şablon JSON'unda `sablon_surumu` yok ya da sayı değil.
        metin sablon_surumu_yok: &'static str;
        /// Şablon JSON'unda desteklenmeyen `sablon_surumu`.
        kalip gecersiz_sablon_surumu: fn(u64) -> String => (0);
        /// Sonuç dosyasının makine JSON'unda 0 ya da negatif `bicim_surumu`.
        kalip gecersiz_bicim_surumu: fn(i64) -> String => (0);
        /// WASM atayıcısı `finish`ten sonra kullanıldı (`GECERSIZ_DURUM`).
        metin gecersiz_durum: &'static str;
        /// `ESIK_ULASILAMAZ`: sütun, seçenek (seçenek göstergesiyse görünen adı; eksik
        /// göstergesinde yok), sınır d_j,min² / V_jj ve eşik a. Taslak (Görev 12).
        kalip esik_ulasilamaz: fn(&str, Option<&str>, f64, f64) -> String => ("A", Some("B"), 1.0, 0.5);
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

alan_sayici!(
    Metinler,
    ApaMetinleri,
    SayfaAdlari,
    AyrintiMetinleri,
    DegerMetinleri,
    HataMetinleri
);

/// Bir metnin iki dildeki biçimi (`TANINAN` satırı).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IkiDilde {
    pub tr: &'static str,
    pub en: &'static str,
}

/// Verideki metnin katıldığı işaretli düzeylerin adları (spec §4.3, Görev 5b).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IsaretliDuzeyAdlari {
    pub diger: IkiDilde,
    pub eksik: IkiDilde,
    pub dogru: IkiDilde,
    pub yanlis: IkiDilde,
}

/// Okuyucunun geri tanıdığı metinler, iki dilde (spec §4.3, `metin::TANINAN`). Her metin `TR` ve
/// `EN` kümelerinden alınır; burada yeni metin yazılmaz. Şimdilik yalnızca verideki işaretli
/// düzey adları vardır (Görev 5b); öteki satırlar (sayfa adları, Grup hücresi, atama başlıkları
/// …) okuyucuları geldikçe eklenir.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Taninan {
    /// Veride bu adlarla birebir yazılmış metin ilgili işaretli düzeye katılır
    /// (`encode::level_key_surumle`): `bicim_surumu` 1–2'de yalnızca Türkçe ad, 3'te iki dil.
    pub isaretli_duzey: IsaretliDuzeyAdlari,
}

/// Okuyucunun geri tanıdığı metinlerin tablosu (spec §4.3).
pub const TANINAN: Taninan = Taninan {
    isaretli_duzey: IsaretliDuzeyAdlari {
        diger: IkiDilde {
            tr: TR.deger.diger,
            en: EN.deger.diger,
        },
        eksik: IkiDilde {
            tr: TR.deger.eksik,
            en: EN.deger.eksik,
        },
        dogru: IkiDilde {
            tr: TR.deger.dogru,
            en: EN.deger.dogru,
        },
        yanlis: IkiDilde {
            tr: TR.deger.yanlis,
            en: EN.deger.yanlis,
        },
    },
};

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
