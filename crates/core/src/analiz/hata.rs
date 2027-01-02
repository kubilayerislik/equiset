//! Analiz hataları. Çekirdeğin `CoreError`'ından ayrı bir türdür; çekirdek hataları
//! [`AnalizHatasi::Cekirdek`] ile sarılır.
//!
//! **İletiler** (Görev 20d). Metinler `Metinler::analiz`'dendir. İleti iletinin kurulduğu dilde
//! ([`AnalizHatasi::ileti`]: arayüzün dili) yazılır; içindeki sayfa ve sütun adları dosyadaki
//! adlardır (hata kurulurken saklanır; S2). Teknik ayrıntı (çekirdek hatasının ayrıntısı, iç hata)
//! iletinin metnine girmez; katlanan "Ayrıntı" / "Details" altında gösterilir
//! ([`AnalizHatasi::ayrinti_dilde`]; v0.4.0 B3 kuralı).

use std::fmt;

use crate::error::Ayrinti;
use crate::metin::{AnalizIcMetinleri, Dil, Metinler};
use crate::{Cell, CoreError, sayi_metni};

/// `Satır no` değerinin neden geçersiz olduğu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SatirNoNedeni {
    /// Değer başka bir satırda da var.
    Yinelenen,
    /// Değer pozitif tam sayı değil (boş, 0, kesirli, metin…).
    PozitifTamSayiDegil,
}

/// İletilerde geçen, dosyadaki adlar: Atama sayfası ve Equiset'in eklediği dört sütun
/// (Parametreler'deki `atama_sutunlari`; çakışma ekiyle birlikte).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AtamaAdlari {
    pub sayfa: String,
    pub satir_no: String,
    pub grup: String,
    pub tabaka: String,
    pub neden: String,
}

/// Sorunlu hücre listesinde kişinin kimliği: kimlik hücresi ya da (kimlik yoksa ya da hücre
/// boşsa) `Satır no`. Metni iletinin dilinde kurulur ("Satır 17" / "Row 17").
#[derive(Debug, Clone, PartialEq)]
pub enum Kimlik {
    Hucre(Cell),
    SatirNo(u32),
}

/// Yeniden üretimin neden tutmadığı.
#[derive(Debug)]
pub enum UretimNedeni {
    /// Atama sayfasının ilk farklı sütunu: beklenen ve bulunan başlık (yoksa `None`).
    SutunDuzeni {
        beklenen: String,
        bulunan: Option<String>,
    },
    /// Grup sütununda tanınmayan ad: Excel satırı ve hücre.
    GrupTaninmiyor { satir: u32, hucre: Cell },
    /// Grup sütunu yeniden üretimden farklı: Excel satırı, dosyadaki ve yeniden üretilen grubun
    /// etiketi (atanmayanlarınki dosyanın dilinde).
    GrupFarkli {
        satir: u32,
        dosyada: String,
        uretilen: String,
    },
    /// Veri özetleri farklı: ilk farklı sütunun adı (bulunursa).
    VeriOzeti { sutun: Option<String> },
    /// Yeniden üretimde çekirdeğin hatası (satır 12; yönlendirme). Ayrıntısı "Ayrıntı" altında.
    Cekirdek(CoreError),
}

/// Analiz hatası.
#[derive(Debug)]
pub enum AnalizHatasi {
    /// Çekirdeğin hatası (dosya okunamadı, Parametreler çözülemedi…). Arayüz bunu çekirdek
    /// hatası olarak (kodu ve alanlarıyla) gösterir.
    Cekirdek(CoreError),
    /// Dosya v0.2.0'dan eski bir sürümle üretilmiş; `surum`, Parametreler'deki `arac_surumu`.
    AnalizSurumDesteklenmiyor { surum: String },
    /// Atama sayfası yok (yönlendirme; Görev 20d). `sayfa`: dosyanın dilindeki ad (eşlemedeki ad
    /// ya da varsayılan ad).
    AnalizSayfaYok { sayfa: String },
    /// Parametreler sayfası yok (yönlendirme; Görev 20d). Dosyanın dili bilinmediği için ileti iki
    /// dildeki adı söyler.
    AnalizParametrelerYok,
    /// `Satır no` kuralı bozulmuş. `satir`: sonuç dosyasının Atama sayfasındaki Excel satırı;
    /// `deger`: hücre.
    AnalizSatirNo {
        adlar: Box<AtamaAdlari>,
        satir: u32,
        deger: Cell,
        neden: SatirNoNedeni,
    },
    /// Sonuç sütununda sayı olmayan değer. En çok 20 `(kimlik, hücre)`; `kalan`: listelenmeyen
    /// sorunlu hücre sayısı.
    AnalizSayiDegil {
        hucreler: Vec<(Kimlik, Cell)>,
        kalan: u32,
    },
    /// Evet/hayır sonucunda 0 ve 1 dışında değer. Liste `AnalizSayiDegil` gibidir.
    AnalizIkiDegerliKod {
        hucreler: Vec<(Kimlik, Cell)>,
        kalan: u32,
    },
    /// Dosya ile tasarım uyuşmuyor. `satir_silmeyin`: Atama'daki satır sayısı Parametreler'deki
    /// kişi sayısından az ve neden yeniden üretimden (iletinin sonuna `satir_silmeyin` eklenir).
    AnalizYenidenUretilemedi {
        adlar: Box<AtamaAdlari>,
        neden: UretimNedeni,
        satir_silmeyin: bool,
    },
    /// Yeniden üretilen M, Parametreler'deki M ile bit düzeyinde aynı değil (spec §5.7).
    /// `dosyada`: Parametreler'deki; `uretilen`: yeniden üretimin.
    AnalizMTutmadi { dosyada: f64, uretilen: f64 },
    /// Atama sayfasında birleştirilmiş hücre bölgesi var (proje sahibi, 20 Aralık 2026).
    /// `sayfa`: Atama sayfasının dosyadaki adı; `bolge`: bölgenin yeri, "F12:F13" biçiminde.
    AnalizBirlesikHucre { sayfa: String, bolge: String },
    /// Ön çekimde hiçbir atama kabul edilmedi (spec §5.6); `deneme`: ön çekimin deneme sayısı.
    AnalizOnCekimKabulYok { deneme: u64 },
    /// Çağıranın ya da çekirdeğin iç tutarsızlığı; ayrıntı iki dilde.
    IcHata(Ayrinti),
}

/// Hücrenin iletilerdeki metni; mantıksal hücre metin kümesinin adıyla (DOĞRU / TRUE).
pub(crate) fn hucre_metni(c: &Cell, m: &Metinler) -> String {
    match c {
        Cell::Empty => String::new(),
        Cell::String(s) | Cell::DateTimeIso(s) | Cell::DurationIso(s) | Cell::Error(s) => s.clone(),
        Cell::Float(f) | Cell::DateTime(f) => f.to_string(),
        Cell::Int(i) => i.to_string(),
        Cell::Bool(true) => m.deger.dogru.to_string(),
        Cell::Bool(false) => m.deger.yanlis.to_string(),
    }
}

/// Sorunlu hücreler listesindeki değer: görünmeyen değerler adıyla, hata hücreleri kendi
/// metniyle (`#N/A`), öbürleri hücre metniyle (proje sahibi, 20 Aralık 2026).
fn liste_degeri(c: &Cell, m: &Metinler) -> String {
    let h = &m.analiz.hata;
    match c {
        Cell::String(s) if s.is_empty() => h.deger_bos_metin.to_string(),
        Cell::String(s) if s.trim().is_empty() => h.deger_bosluk.to_string(),
        Cell::DateTime(_) | Cell::DateTimeIso(_) => h.deger_tarih.to_string(),
        diger => hucre_metni(diger, m),
    }
}

fn kimlik_metni(k: &Kimlik, m: &Metinler) -> String {
    match k {
        Kimlik::Hucre(c) => hucre_metni(c, m),
        Kimlik::SatirNo(no) => format!("{} {no}", m.analiz.hata.satir),
    }
}

impl Kimlik {
    /// Kimliğin iletideki metni, verilen dilde ("K001", "Satır 17" / "Row 17").
    pub fn metin(&self, dil: Dil) -> String {
        kimlik_metni(self, dil.metinler())
    }
}

fn liste(s: &mut String, hucreler: &[(Kimlik, Cell)], kalan: u32, m: &Metinler) {
    for (kimlik, deger) in hucreler {
        s.push_str(&format!(
            "\n{}: \u{201c}{}\u{201d}",
            kimlik_metni(kimlik, m),
            liste_degeri(deger, m)
        ));
    }
    if kalan > 0 {
        s.push_str(&format!("\n{}: {kalan}", m.analiz.hata.ve_kalan));
    }
}

impl AnalizHatasi {
    /// İç hata, `AnalizIcMetinleri`'nin bir alanından (iki dilde).
    pub(crate) fn ic(anahtar: &'static str, f: impl Fn(&AnalizIcMetinleri) -> String) -> Self {
        AnalizHatasi::IcHata(Ayrinti::metinden(anahtar, |m| f(&m.analiz.ic)))
    }

    /// İletinin metni, verilen dilde (arayüzün dili). Teknik ayrıntı içermez
    /// ([`Self::ayrinti_dilde`]). `Cekirdek` için çekirdeğin `Display`'idir: arayüz çekirdek
    /// hatasını kendi metin tablosuyla gösterir, bu metin yalnızca günlük içindir.
    pub fn ileti(&self, dil: Dil) -> String {
        let m = dil.metinler();
        let h = &m.analiz.hata;
        match self {
            AnalizHatasi::Cekirdek(e) => e.to_string(),
            AnalizHatasi::AnalizSurumDesteklenmiyor { surum } => format!(
                "{} ({surum}). {}",
                h.surum_desteklenmiyor, h.surum_desteklenen
            ),
            AnalizHatasi::AnalizSayfaYok { sayfa } => (h.sayfa_yok)(sayfa),
            AnalizHatasi::AnalizParametrelerYok => {
                // İki dildeki ad, arayüzün dilindeki önce (S6).
                let obur = if dil == Dil::Tr { Dil::En } else { Dil::Tr };
                let (a, b) = (m.sayfa.parametreler, obur.metinler().sayfa.parametreler);
                (h.parametreler_yok)(&format!("\u{201c}{a}\u{201d} / \u{201c}{b}\u{201d}"))
            }
            AnalizHatasi::AnalizSatirNo {
                adlar,
                satir,
                deger,
                neden,
            } => {
                let neden = match neden {
                    SatirNoNedeni::Yinelenen => h.satir_no_yinelenen,
                    SatirNoNedeni::PozitifTamSayiDegil => h.satir_no_tam_sayi_degil,
                };
                format!(
                    "{} {} {satir}: \u{201c}{}\u{201d}, {neden}.",
                    (h.satir_no_gecersiz)(&adlar.sayfa, &adlar.satir_no),
                    h.satir,
                    hucre_metni(deger, m)
                )
            }
            AnalizHatasi::AnalizSayiDegil { hucreler, kalan } => {
                let mut s = h.sayi_degil.to_string();
                liste(&mut s, hucreler, *kalan, m);
                s
            }
            AnalizHatasi::AnalizIkiDegerliKod { hucreler, kalan } => {
                let mut s = format!("{} {}", h.iki_degerli_kod, h.ikiden_fazla_secenek);
                liste(&mut s, hucreler, *kalan, m);
                s
            }
            AnalizHatasi::AnalizYenidenUretilemedi {
                adlar,
                neden,
                satir_silmeyin,
            } => {
                let neden = match neden {
                    UretimNedeni::SutunDuzeni { beklenen, bulunan } => format!(
                        "{}: {} \u{201c}{beklenen}\u{201d}, {} \u{201c}{}\u{201d}. {}",
                        (h.sutunlar_uyusmuyor)(&adlar.sayfa),
                        h.sutun_beklenen,
                        h.sutun_bulunan,
                        bulunan.as_deref().unwrap_or(h.sutun_yok),
                        (h.sonuc_sutunu_en_saga)(
                            &adlar.satir_no,
                            &adlar.grup,
                            &adlar.tabaka,
                            &adlar.neden
                        )
                    ),
                    UretimNedeni::GrupTaninmiyor { satir, hucre } => format!(
                        "{}: {} {satir}, \u{201c}{}\u{201d}",
                        (h.grup_taninmiyor)(&adlar.grup),
                        h.satir_kucuk,
                        hucre_metni(hucre, m)
                    ),
                    UretimNedeni::GrupFarkli {
                        satir,
                        dosyada,
                        uretilen,
                    } => format!(
                        "{}: {} {satir}, {} \u{201c}{dosyada}\u{201d}, {} \u{201c}{uretilen}\u{201d}",
                        (h.grup_farkli)(&adlar.grup),
                        h.satir,
                        h.grup_dosyada,
                        h.grup_uretilen
                    ),
                    UretimNedeni::VeriOzeti { sutun: Some(s) } => {
                        format!("{}: \u{201c}{s}\u{201d}", h.veri_ozeti_farkli)
                    }
                    UretimNedeni::VeriOzeti { sutun: None } => h.veri_ozeti_farkli.to_string(),
                    UretimNedeni::Cekirdek(_) => h.dosya_degismis.to_string(),
                };
                let mut s = format!("{}: {neden}", h.yeniden_uretilemedi);
                if *satir_silmeyin {
                    s.push_str(if neden.ends_with('.') { " " } else { ". " });
                    s.push_str(h.satir_silmeyin);
                }
                s
            }
            AnalizHatasi::AnalizMTutmadi { dosyada, uretilen } => format!(
                "{}: {} {}, {} {}.",
                h.m_tutmadi,
                h.grup_dosyada,
                sayi_metni(*dosyada),
                h.grup_uretilen,
                sayi_metni(*uretilen)
            ),
            AnalizHatasi::AnalizBirlesikHucre { sayfa, bolge } => format!(
                "{}: {bolge}. {}",
                (h.birlesik_hucre)(sayfa),
                h.birlesik_hucre_kaldir
            ),
            AnalizHatasi::AnalizOnCekimKabulYok { deneme } => {
                format!("{} ({deneme} {}).", h.on_cekim_kabul_yok, h.deneme)
            }
            AnalizHatasi::IcHata(_) => h.ic_hata.to_string(),
        }
    }

    /// Katlanan "Ayrıntı" / "Details" altındaki teknik ayrıntı, verilen dilde; yoksa `None`
    /// (satır 12: yalnızca ayrıntı varsa görünür).
    pub fn ayrinti_dilde(&self, dil: Dil) -> Option<String> {
        let a = match self {
            AnalizHatasi::Cekirdek(e)
            | AnalizHatasi::AnalizYenidenUretilemedi {
                neden: UretimNedeni::Cekirdek(e),
                ..
            } => e.ayrinti_dilde(dil),
            AnalizHatasi::IcHata(a) => a.dilde(dil).to_string(),
            _ => String::new(),
        };
        (!a.is_empty()).then_some(a)
    }
}

/// Türkçe iletinin metni (günlük ve testler için); iç hatada ayrıntı ": " ile eklenir.
impl fmt::Display for AnalizHatasi {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.ileti(Dil::Tr))?;
        if let AnalizHatasi::IcHata(a) = self {
            write!(f, ": {}", a.dilde(Dil::Tr))?;
        }
        Ok(())
    }
}

impl std::error::Error for AnalizHatasi {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            AnalizHatasi::Cekirdek(e)
            | AnalizHatasi::AnalizYenidenUretilemedi {
                neden: UretimNedeni::Cekirdek(e),
                ..
            } => Some(e),
            _ => None,
        }
    }
}

impl From<CoreError> for AnalizHatasi {
    fn from(e: CoreError) -> Self {
        AnalizHatasi::Cekirdek(e)
    }
}
