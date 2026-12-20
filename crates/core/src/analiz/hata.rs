//! Analiz hataları. Çekirdeğin `CoreError`'ından ayrı bir türdür; çekirdek hataları
//! [`AnalizHatasi::Cekirdek`] ile sarılır. İletiler `metinler.rs`'ten gelir.

use std::fmt;

use crate::CoreError;
use crate::analiz::metinler as m;

/// `Satır no` değerinin neden geçersiz olduğu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SatirNoNedeni {
    /// Değer başka bir satırda da var.
    Yinelenen,
    /// Değer pozitif tam sayı değil (boş, 0, kesirli, metin…).
    PozitifTamSayiDegil,
}

/// Analiz hatası.
#[derive(Debug)]
pub enum AnalizHatasi {
    /// Çekirdeğin hatası (dosya okunamadı, Parametreler çözülemedi…).
    Cekirdek(CoreError),
    /// Dosya v0.2.0'dan eski bir sürümle üretilmiş; `surum`, Parametreler'deki `arac_surumu`.
    AnalizSurumDesteklenmiyor { surum: String },
    /// `Satır no` kuralı bozulmuş. `satir`: sonuç dosyasının Atama sayfasındaki Excel satırı;
    /// `deger`: hücrenin metni.
    AnalizSatirNo {
        satir: u32,
        deger: String,
        neden: SatirNoNedeni,
    },
    /// Sonuç sütununda sayı olmayan değer. En çok 20 `(kimlik, değer)`; `kalan`: listelenmeyen
    /// sorunlu hücre sayısı.
    AnalizSayiDegil {
        hucreler: Vec<(String, String)>,
        kalan: u32,
    },
    /// Evet/hayır sonucunda 0 ve 1 dışında değer. Liste `AnalizSayiDegil` gibidir.
    AnalizIkiDegerliKod {
        hucreler: Vec<(String, String)>,
        kalan: u32,
    },
    /// Dosya ile tasarım uyuşmuyor; `neden` ayrıntıyı söyler.
    AnalizYenidenUretilemedi { neden: String },
    /// Çağıranın ya da çekirdeğin iç tutarsızlığı.
    IcHata(String),
}

fn liste(f: &mut fmt::Formatter<'_>, hucreler: &[(String, String)], kalan: u32) -> fmt::Result {
    for (kimlik, deger) in hucreler {
        write!(f, "\n{kimlik}: \u{201c}{deger}\u{201d}")?;
    }
    if kalan > 0 {
        write!(f, "\n{}: {kalan}", m::VE_KALAN)?;
    }
    Ok(())
}

impl fmt::Display for AnalizHatasi {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AnalizHatasi::Cekirdek(e) => write!(f, "{e}"),
            AnalizHatasi::AnalizSurumDesteklenmiyor { surum } => write!(
                f,
                "{} ({surum}). {}",
                m::SURUM_DESTEKLENMIYOR,
                m::SURUM_DESTEKLENEN
            ),
            AnalizHatasi::AnalizSatirNo {
                satir,
                deger,
                neden,
            } => {
                let neden = match neden {
                    SatirNoNedeni::Yinelenen => m::SATIR_NO_YINELENEN,
                    SatirNoNedeni::PozitifTamSayiDegil => m::SATIR_NO_TAM_SAYI_DEGIL,
                };
                write!(
                    f,
                    "{} Satır {satir}: \u{201c}{deger}\u{201d}, {neden}.",
                    m::SATIR_NO_GECERSIZ
                )
            }
            AnalizHatasi::AnalizSayiDegil { hucreler, kalan } => {
                write!(f, "{}", m::SAYI_DEGIL)?;
                liste(f, hucreler, *kalan)
            }
            AnalizHatasi::AnalizIkiDegerliKod { hucreler, kalan } => {
                write!(f, "{} {}", m::IKI_DEGERLI_KOD, m::IKIDEN_FAZLA_SECENEK)?;
                liste(f, hucreler, *kalan)
            }
            AnalizHatasi::AnalizYenidenUretilemedi { neden } => {
                write!(f, "{}: {neden}", m::YENIDEN_URETILEMEDI)
            }
            AnalizHatasi::IcHata(ayrinti) => write!(f, "{}: {ayrinti}", m::IC_HATA),
        }
    }
}

impl std::error::Error for AnalizHatasi {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            AnalizHatasi::Cekirdek(e) => Some(e),
            _ => None,
        }
    }
}

impl From<CoreError> for AnalizHatasi {
    fn from(e: CoreError) -> Self {
        AnalizHatasi::Cekirdek(e)
    }
}
