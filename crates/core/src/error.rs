//! Çekirdeğin tipli hataları. Her varyantın kalıcı bir kodu vardır.
//!
//! Hata arayüze yapı olarak geçer (spec §6): kod, `HataAlanlari` (satır, sütun, örnekler, grup
//! büyüklükleri …) ve iki dilde kurulmuş teknik ayrıntı. Arayüz iletiyi kendi dilinde kurar;
//! ayrıntı metinleri `metin::AyrintiMetinleri`'ndedir.

use serde::Serialize;

use crate::esik::GostergeTuru;
use crate::metin::{Dil, EN, Metinler, TR};

/// Hata ayrıntısı, iki dilde. Doğrulama ayrıntıları metin kümesinden kurulur (`ayrinti!`);
/// alttaki kütüphanenin iletisi (serde, calamine) iki dilde aynı kalır (`Ayrinti::ham`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ayrinti {
    /// Metnin geldiği `AyrintiMetinleri` alanının adı; ham iletide `None`.
    pub anahtar: Option<&'static str>,
    pub tr: String,
    pub en: String,
}

/// serde iletisine gömülen geçersiz tohumun işaretleri (`tohum::seed_serde`). serde iletisi tek
/// metinlidir; `Ayrinti::ham` gömülü bölümü her dilin kendi metniyle
/// (`AyrintiMetinleri::tohum_serde`) yazar.
const GOMULU_TOHUM: (char, char) = ('\u{1}', '\u{2}');

/// Geçersiz tohum metninin serde iletisine gömülecek biçimi.
pub(crate) fn gomulu_tohum(s: &str) -> String {
    let s: String = s
        .chars()
        .filter(|c| *c != GOMULU_TOHUM.0 && *c != GOMULU_TOHUM.1)
        .collect();
    format!("{}{s}{}", GOMULU_TOHUM.0, GOMULU_TOHUM.1)
}

/// İletideki gömülü tohumu metin kümesinin kalıbıyla yazar. Yalnızca `seed_serde`'nin ürettiği
/// biçim çözülür: serde'nin özel iletisi (`Error::custom`) iletinin başındadır. İletinin
/// içinde geçen işaretler (ör. elle yazılmış bir şablon değerinde, serde'nin alıntıladığı
/// metin) olduğu gibi kalır; böylece "tohum geçersiz" diye yanıltıcı bir ayrıntı çıkmaz
/// (Görev 7b gözden geçirmesi M2).
fn gomuluyu_yaz(m: &str, t: &Metinler) -> String {
    let Some(kalan) = m.strip_prefix(GOMULU_TOHUM.0) else {
        return m.to_string();
    };
    let Some((tohum, sonra)) = kalan.split_once(GOMULU_TOHUM.1) else {
        return m.to_string();
    };
    format!("{}{sonra}", (t.ayrinti.tohum_serde)(tohum))
}

/// `Duzey`'in serde "expecting" metni iletiye Türkçe yazılır (`encode::levels`); İngilizce
/// ayrıntıda İngilizcesiyle değiştirilir (Görev 7b gözden geçirmesi M3). Yalnızca serde'nin
/// "expected …" kalıbındaki metin değişir.
fn beklenen_metni_yaz(m: String, t: &Metinler) -> String {
    let tr = TR.ayrinti.duzey_bekleniyor;
    let hedef = t.ayrinti.duzey_bekleniyor;
    if tr == hedef {
        return m;
    }
    m.replace(&format!("expected {tr}"), &format!("expected {hedef}"))
}

impl Ayrinti {
    /// Alttaki kütüphanenin iletisi: iki dilde aynı. İletinin başına gömülmüş geçersiz tohum
    /// (`gomulu_tohum`) ve `Duzey`'in "expecting" metni her dilde kendi metniyle yazılır.
    pub fn ham(m: impl std::fmt::Display) -> Self {
        let m = m.to_string();
        Ayrinti {
            anahtar: None,
            tr: beklenen_metni_yaz(gomuluyu_yaz(&m, &TR), &TR),
            en: beklenen_metni_yaz(gomuluyu_yaz(&m, &EN), &EN),
        }
    }

    /// Metin kümesinin `anahtar` alanından, her dilin kendi metniyle. `ayrinti!` makrosu alan
    /// adını anahtar olarak kendisi yazar.
    pub fn metinden(anahtar: &'static str, f: impl Fn(&Metinler) -> String) -> Self {
        Ayrinti {
            anahtar: Some(anahtar),
            tr: f(&TR),
            en: f(&EN),
        }
    }

    /// Ayrıntının verilen dildeki metni.
    pub fn dilde(&self, dil: Dil) -> &str {
        match dil {
            Dil::Tr => &self.tr,
            Dil::En => &self.en,
        }
    }
}

/// `Display` Türkçe metindir (hata iletisinin `{0}`'ı; v0.3.1 ile aynı).
impl std::fmt::Display for Ayrinti {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.tr)
    }
}

/// `AyrintiMetinleri`'nin bir alanından `Ayrinti`: `ayrinti!(etiket_bos)` sabit metin,
/// `ayrinti!(tohum_gecersiz(s))` kalıp işlevi. Anahtar alanın adıdır.
macro_rules! ayrinti {
    ($alan:ident) => {
        $crate::error::Ayrinti::metinden(stringify!($alan), |m| m.ayrinti.$alan.to_string())
    };
    ($alan:ident ( $($arg:expr),* $(,)? )) => {
        $crate::error::Ayrinti::metinden(stringify!($alan), |m| (m.ayrinti.$alan)($($arg),*))
    };
}
pub(crate) use ayrinti;

/// Hatanın arayüze giden alanları (spec §6). Alanı olmayan varyantta boş; ileti kurulurken
/// arayüz kodla birlikte bu alanları kullanır, ayrıntı metnini ayrıştırmaz.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct HataAlanlari {
    /// Excel satırı (1 tabanlı): `BASLIK_SATIRI_GECERSIZ` (seçilen satır), `HUCRE_COK_UZUN`.
    pub satir: Option<u32>,
    /// Sütun: `ONDALIK_AYIRICI_*` ve `ESIK_ULASILAMAZ` (başlık), `HUCRE_COK_UZUN` (Excel sütun
    /// harfi).
    pub sutun: Option<String>,
    /// `ONDALIK_AYIRICI_BELIRSIZ` örnekleri; `BIRDEN_FAZLA_KIMLIK`'te kimlik sütunlarının
    /// adları.
    pub ornekler: Vec<String>,
    /// Deney grubu büyüklüğü: `GRUP_BUYUKLUGU_ASIMI`, `GRUP_COK_KUCUK`.
    pub n_t: Option<u32>,
    /// Kontrol grubu büyüklüğü: `GRUP_BUYUKLUGU_ASIMI`, `GRUP_COK_KUCUK`.
    pub n_c: Option<u32>,
    /// Kişi sayısı: `GRUP_BUYUKLUGU_ASIMI` (gruplara alınabilecek), `AZAMI_CEKIM_ASILDI`,
    /// `MATRIS_COK_BUYUK`.
    pub n: Option<u32>,
    /// Sayfa adı: `SAYFA_YOK` (katılımcı dosyasında seçilen sayfa; sonuç dosyasında görevin
    /// aranan ilk adı, eşlemedeki ad ya da Türkçe varsayılan ad).
    pub sayfa: Option<String>,
    /// Denenen sayfa adları: `SAYFA_YOK`'ta sonuç dosyasındaki görevin iki dildeki varsayılan
    /// adı, Türkçe önce, yinelenmeden (spec §4.5; katılımcı dosyasının sayfasında boş).
    pub denenen: Vec<String>,
    /// `PARAMETRELER_BIRDEN_COK`: Parametreler ölçütünü sağlayan sayfalar, kitap sırasıyla
    /// (K3, proje sahibi 27 Aralık 2026).
    pub sayfalar: Vec<String>,
    /// Ayrıntı metin kümesinden geldiyse `AyrintiMetinleri` alanının adı.
    pub ayrinti_anahtari: Option<String>,
    /// `ESIK_ULASILAMAZ`: sınırı aşan gösterge (sütunun eksik göstergesi ya da bir seçeneği).
    pub gosterge: Option<GostergeTuru>,
    /// `ESIK_ULASILAMAZ`: göstergenin M'ye koyduğu alt sınır, d_j,min² / V_jj (spec §5).
    pub sinir: Option<f64>,
    /// `ESIK_ULASILAMAZ`: kabul eşiği a.
    pub a: Option<f64>,
    /// `ESIK_ULASILAMAZ`: engelleyen bütün göstergelerin sınırı pₐ = 0,05'teki eşiği aşmıyor;
    /// denge hassasiyetini "0,05" yapmak bütün engelleri kaldırır (K1, iletinin R3a satırı;
    /// Görev 12b, proje sahibi 27 Aralık 2026).
    pub p05_yeter: Option<bool>,
    /// `ESIK_ULASILAMAZ`: eşiği engelleyen öteki bilgilerin başlıkları, sütun sırasıyla,
    /// yinelenmeden; `sutun` içinde değildir (Görev 12b: iletinin sonundaki liste cümlesi).
    pub diger_sutunlar: Vec<String>,
    /// `ONDALIK_AYIRICI_CELISKI`: ondalık için nokta kullanan örnekler.
    pub nokta: Vec<String>,
    /// `ONDALIK_AYIRICI_CELISKI`: ondalık için virgül kullanan örnekler.
    pub virgul: Vec<String>,
}

/// `CoreError::kod()`'un bütün değerleri (sırası varyant sırasıyla). WASM'a özgü
/// `GECERSIZ_DURUM` burada yoktur; TS `HataKodu` birleşimi bunun üzerine kurulur.
pub const HATA_KODLARI: &[&str] = &[
    "OKUNAMADI",
    "BOS_DOSYA",
    "YAZILAMADI",
    "SAYFA_YOK",
    "BASLIK_SATIRI_GECERSIZ",
    "SUTUN_YAPILANDIRMASI_UYUMSUZ",
    "BIRDEN_FAZLA_KIMLIK",
    "GRUP_BUYUKLUGU_ASIMI",
    "GRUP_COK_KUCUK",
    "AZAMI_CEKIM_ASILDI",
    "KABUL_YOK",
    "GECERSIZ_YAPILANDIRMA",
    "ONDALIK_AYIRICI_CELISKI",
    "ONDALIK_AYIRICI_BELIRSIZ",
    "DEGISKEN_SAYISI_COK_FAZLA",
    "MATRIS_COK_BUYUK",
    "HUCRE_COK_UZUN",
    "BICIM_SURUMU_YENI",
    "PARAMETRELER_OKUNAMADI",
    "PARAMETRELER_BIRDEN_COK",
    "SABLON_SURUMU_YENI",
    "SABLON_OKUNAMADI",
    "ESIK_ULASILAMAZ",
    "IC_HATA",
];

/// Çekirdek hatası; Türkçe mesaj eşlemesi arayüzde yapılır.
#[derive(Debug, thiserror::Error)]
pub enum CoreError {
    /// Dosya çözümlenemedi (biçim tanınmadı ya da bozuk).
    #[error("dosya okunamadı: {0}")]
    Okunamadi(String),
    /// Girdi hiç bayt içermiyor.
    #[error("dosya boş")]
    BosDosya,
    /// Çıktı dosyası yazılamadı.
    #[error("dosya yazılamadı: {0}")]
    Yazilamadi(String),
    /// İstenen sayfa çalışma kitabında yok. Katılımcı dosyasında `sayfa` seçilen sayfadır ve
    /// `denenen` boştur; sonuç dosyasında (`io::sayfa::SayfaBulunamadi`'dan) `sayfa` aranan
    /// ilk ad, `denenen` görevin iki dildeki varsayılan adıdır, Türkçe önce (spec §4.5).
    #[error("sayfa bulunamadı: {sayfa}")]
    SayfaYok { sayfa: String, denenen: Vec<String> },
    /// Başlık satırı sayfa sınırları dışında.
    #[error("başlık satırı geçersiz: {satir} (son satır {son_satir})")]
    BaslikSatiriGecersiz { satir: u32, son_satir: u32 },
    /// Sütun yapılandırması sayfayla uyumsuz.
    #[error("sütun yapılandırması sayfayla uyumsuz: {ayrinti}")]
    SutunYapilandirmasiUyumsuz { ayrinti: Ayrinti },
    /// Birden fazla kimlik sütunu seçildi.
    #[error("birden fazla kimlik sütunu: {}", sutunlar.join(", "))]
    BirdenFazlaKimlik { sutunlar: Vec<String> },
    /// Grup büyüklükleri toplamı katılımcı sayısını aşıyor.
    #[error("grup büyüklükleri katılımcı sayısını aşıyor: {n_t} + {n_c} > {n}")]
    GrupBuyukluguAsimi { n_t: u32, n_c: u32, n: u32 },
    /// Gruplardan biri çok küçük.
    #[error("grup çok küçük: {n_t} / {n_c}")]
    GrupCokKucuk { n_t: u32, n_c: u32 },
    /// Azami çekim sayısına ulaşıldı, kabul edilen atama bulunamadı.
    #[error("azami çekim sayısı aşıldı: {cekim} (r = {r}, K = {k}, N = {n})")]
    AzamiCekimAsildi { cekim: u64, r: u32, k: u32, n: u32 },
    /// Hiçbir atama kabul edilmedi.
    #[error("kabul edilen atama yok")]
    KabulYok,
    /// Yapılandırma geçersiz.
    #[error("geçersiz yapılandırma: {0}")]
    GecersizYapilandirma(Ayrinti),
    /// Sütunda hem nokta hem virgül ondalık ayırıcı kanıtı var.
    #[error("sütunda çelişkili ondalık ayırıcı: {sutun}")]
    OndalikAyiriciCeliski {
        sutun: String,
        nokta: Vec<String>,
        virgul: Vec<String>,
    },
    /// Sütundaki sayı metinlerinin ondalık ayırıcısı belirlenemiyor.
    #[error("sütunda ondalık ayırıcı belirsiz: {sutun}")]
    OndalikAyiriciBelirsiz {
        sutun: String,
        ornekler: Vec<String>,
    },
    /// Kodlanmış sütun sayısı K azami sınırı aşıyor.
    #[error("değişken sayısı çok fazla: {k} (sınır {sinir})")]
    DegiskenSayisiCokFazla { k: u32, sinir: u32 },
    /// Kodlanmış matrisin hücre sayısı (N·K) azami sınırı aşıyor.
    #[error("veri matrisi çok büyük: {n} × {k}")]
    MatrisCokBuyuk { n: u32, k: u32 },
    /// Girdi hücresi Excel'in hücre sınırını (32.767 UTF-16 birimi) aşıyor.
    /// `satir`: Excel satırı (1 tabanlı); `sutun`: 0 tabanlı Excel sütunu; `uzunluk`: UTF-16 birimi.
    #[error("hücre çok uzun: satır {satir}, sütun {sutun}, uzunluk {uzunluk}")]
    HucreCokUzun {
        satir: u32,
        sutun: u32,
        uzunluk: u32,
    },
    /// Sonuç dosyasının biçim sürümü bu araçtan yeni.
    #[error("sonuç dosyasının biçim sürümü yeni: {surum} (desteklenen {desteklenen})")]
    BicimSurumuYeni { surum: u32, desteklenen: u32 },
    /// Parametreler sayfası ya da makine JSON'u okunamadı.
    #[error("parametreler okunamadı: {0}")]
    ParametrelerOkunamadi(Ayrinti),
    /// Parametreler ölçütünü (spec §4.2) birden çok sayfa sağlıyor; hangisinin okunacağı
    /// belli değil (proje sahibi, 25 Aralık 2026). `sayfalar` kitap sırasıyla.
    #[error("birden çok parametreler sayfası: {}", sayfalar.join(", "))]
    ParametrelerBirdenCok { sayfalar: Vec<String> },
    /// Ayar şablonunun sürümü bu araçtan yeni.
    #[error("şablon sürümü yeni: {surum} (desteklenen {desteklenen})")]
    SablonSurumuYeni { surum: u32, desteklenen: u32 },
    /// Ayar şablonu okunamadı ya da geçersiz.
    #[error("şablon okunamadı: {0}")]
    SablonOkunamadi(Ayrinti),
    /// Tek bir 0/1 göstergenin M'ye koyduğu alt sınır kabul eşiğini aşıyor: hiçbir atama kabul
    /// edilemez (spec §5, karar 6). Çekilişten önce saptanır. Alanlar kodlanmış sütun sırasıyla
    /// ilk engelleyen göstergeye aittir; öteki engelleyen bilgiler `diger_sutunlar`'dadır.
    #[error("eşik ulaşılamaz: {sutun} (sınır {sinir}, a {a})")]
    EsikUlasilamaz {
        /// Göstergenin geldiği özgün sütunun başlığı.
        sutun: String,
        gosterge: GostergeTuru,
        /// d_j,min² / V_jj.
        sinir: f64,
        a: f64,
        /// Engelleyen bütün göstergelerin sınırı pₐ = 0,05'teki eşiği aşmıyor
        /// (`esik::esik_denetle`; K1, Görev 12b).
        p05_yeter: bool,
        /// Engelleyen öteki bilgilerin başlıkları (sütun sırasıyla, yinelenmeden; `sutun`
        /// hariç).
        diger_sutunlar: Vec<String>,
    },
    /// Beklenmeyen iç hata. Ayrıntı iki dildedir (`AyrintiMetinleri::ic_*`); alttaki
    /// kütüphanenin iletisi `Ayrinti::ham`.
    #[error("iç hata: {0}")]
    IcHata(Ayrinti),
}

impl CoreError {
    /// Kalıcı hata kodu.
    pub fn kod(&self) -> &'static str {
        match self {
            CoreError::Okunamadi(_) => "OKUNAMADI",
            CoreError::BosDosya => "BOS_DOSYA",
            CoreError::Yazilamadi(_) => "YAZILAMADI",
            CoreError::SayfaYok { .. } => "SAYFA_YOK",
            CoreError::BaslikSatiriGecersiz { .. } => "BASLIK_SATIRI_GECERSIZ",
            CoreError::SutunYapilandirmasiUyumsuz { .. } => "SUTUN_YAPILANDIRMASI_UYUMSUZ",
            CoreError::BirdenFazlaKimlik { .. } => "BIRDEN_FAZLA_KIMLIK",
            CoreError::GrupBuyukluguAsimi { .. } => "GRUP_BUYUKLUGU_ASIMI",
            CoreError::GrupCokKucuk { .. } => "GRUP_COK_KUCUK",
            CoreError::AzamiCekimAsildi { .. } => "AZAMI_CEKIM_ASILDI",
            CoreError::KabulYok => "KABUL_YOK",
            CoreError::GecersizYapilandirma(_) => "GECERSIZ_YAPILANDIRMA",
            CoreError::OndalikAyiriciCeliski { .. } => "ONDALIK_AYIRICI_CELISKI",
            CoreError::OndalikAyiriciBelirsiz { .. } => "ONDALIK_AYIRICI_BELIRSIZ",
            CoreError::DegiskenSayisiCokFazla { .. } => "DEGISKEN_SAYISI_COK_FAZLA",
            CoreError::MatrisCokBuyuk { .. } => "MATRIS_COK_BUYUK",
            CoreError::HucreCokUzun { .. } => "HUCRE_COK_UZUN",
            CoreError::BicimSurumuYeni { .. } => "BICIM_SURUMU_YENI",
            CoreError::ParametrelerOkunamadi(_) => "PARAMETRELER_OKUNAMADI",
            CoreError::ParametrelerBirdenCok { .. } => "PARAMETRELER_BIRDEN_COK",
            CoreError::SablonSurumuYeni { .. } => "SABLON_SURUMU_YENI",
            CoreError::SablonOkunamadi(_) => "SABLON_OKUNAMADI",
            CoreError::EsikUlasilamaz { .. } => "ESIK_ULASILAMAZ",
            CoreError::IcHata(_) => "IC_HATA",
        }
    }

    /// Türkçe ayrıntı (`ayrinti_dilde(Dil::Tr)`; v0.3.1 ile aynı metin).
    pub fn ayrinti(&self) -> String {
        self.ayrinti_dilde(Dil::Tr)
    }

    /// Alttaki ayrıntı (ör. calamine iletisi) ya da yapılandırılmış alanların kısa dökümü,
    /// verilen dilde; ayrıntısı olmayan varyantta boş. Arayüz kodu kendi başlığıyla birlikte
    /// gösterdiği için `Display` önekini ("dosya okunamadı: ") içermez; böylece metin
    /// yinelenmez.
    pub fn ayrinti_dilde(&self, dil: Dil) -> String {
        let a = &dil.metinler().ayrinti;
        match self {
            CoreError::Okunamadi(m) | CoreError::Yazilamadi(m) => m.clone(),
            CoreError::GecersizYapilandirma(d)
            | CoreError::ParametrelerOkunamadi(d)
            | CoreError::SablonOkunamadi(d)
            | CoreError::IcHata(d)
            | CoreError::SutunYapilandirmasiUyumsuz { ayrinti: d } => d.dilde(dil).to_string(),
            CoreError::BosDosya | CoreError::KabulYok => String::new(),
            CoreError::SayfaYok { sayfa, .. } => (a.sayfa)(sayfa),
            CoreError::ParametrelerBirdenCok { sayfalar } => (a.parametreler_birden_cok)(
                &sayfalar
                    .iter()
                    .map(|s| format!("\"{s}\""))
                    .collect::<Vec<_>>()
                    .join(", "),
            ),
            CoreError::BaslikSatiriGecersiz { satir, son_satir } => {
                (a.baslik_satiri)(*satir, *son_satir)
            }
            CoreError::BirdenFazlaKimlik { sutunlar } => (a.sutunlar)(&sutunlar.join(", ")),
            CoreError::GrupBuyukluguAsimi { n_t, n_c, n } => {
                format!("n_t: {n_t}, n_c: {n_c}, n: {n}")
            }
            CoreError::GrupCokKucuk { n_t, n_c } => format!("n_t: {n_t}, n_c: {n_c}"),
            CoreError::BicimSurumuYeni { surum, desteklenen }
            | CoreError::SablonSurumuYeni { surum, desteklenen } => (a.surum)(*surum, *desteklenen),
            CoreError::AzamiCekimAsildi { cekim, r, k, n } => (a.azami_cekim)(*cekim, *r, *k, *n),
            CoreError::OndalikAyiriciCeliski {
                sutun,
                nokta,
                virgul,
            } => (a.ondalik_celiski)(sutun, &nokta.join(", "), &virgul.join(", ")),
            CoreError::OndalikAyiriciBelirsiz { sutun, ornekler } => {
                (a.ondalik_belirsiz)(sutun, &ornekler.join(", "))
            }
            CoreError::DegiskenSayisiCokFazla { k, sinir } => (a.degisken_sayisi)(*k, *sinir),
            CoreError::MatrisCokBuyuk { n, k } => (a.matris)(*n, *k),
            CoreError::HucreCokUzun {
                satir,
                sutun,
                uzunluk,
            } => (a.hucre)(*satir, &crate::io::sutun_harfi(*sutun), *uzunluk),
            CoreError::EsikUlasilamaz {
                sutun,
                gosterge,
                sinir,
                a: esik,
                ..
            } => {
                let secenek = match gosterge {
                    GostergeTuru::Eksik => None,
                    GostergeTuru::Secenek(d) => Some(d.goster(dil)),
                };
                (a.esik_ulasilamaz)(sutun, secenek.as_deref(), *sinir, *esik)
            }
        }
    }

    /// Arayüzün iletiyi kurarken kullandığı alanlar (spec §6).
    pub fn alanlar(&self) -> HataAlanlari {
        let bos = HataAlanlari::default;
        match self {
            CoreError::Okunamadi(_)
            | CoreError::BosDosya
            | CoreError::Yazilamadi(_)
            | CoreError::SutunYapilandirmasiUyumsuz { .. }
            | CoreError::KabulYok
            | CoreError::DegiskenSayisiCokFazla { .. }
            | CoreError::BicimSurumuYeni { .. }
            | CoreError::SablonSurumuYeni { .. }
            | CoreError::IcHata(_) => bos(),
            CoreError::GecersizYapilandirma(d)
            | CoreError::ParametrelerOkunamadi(d)
            | CoreError::SablonOkunamadi(d) => HataAlanlari {
                ayrinti_anahtari: d.anahtar.map(str::to_string),
                ..bos()
            },
            CoreError::SayfaYok { sayfa, denenen } => HataAlanlari {
                sayfa: Some(sayfa.clone()),
                denenen: denenen.clone(),
                ..bos()
            },
            CoreError::ParametrelerBirdenCok { sayfalar } => HataAlanlari {
                sayfalar: sayfalar.clone(),
                ..bos()
            },
            CoreError::BaslikSatiriGecersiz { satir, .. } => HataAlanlari {
                satir: Some(*satir),
                ..bos()
            },
            CoreError::BirdenFazlaKimlik { sutunlar } => HataAlanlari {
                ornekler: sutunlar.clone(),
                ..bos()
            },
            CoreError::GrupBuyukluguAsimi { n_t, n_c, n } => HataAlanlari {
                n_t: Some(*n_t),
                n_c: Some(*n_c),
                n: Some(*n),
                ..bos()
            },
            CoreError::GrupCokKucuk { n_t, n_c } => HataAlanlari {
                n_t: Some(*n_t),
                n_c: Some(*n_c),
                ..bos()
            },
            CoreError::AzamiCekimAsildi { n, .. } | CoreError::MatrisCokBuyuk { n, .. } => {
                HataAlanlari {
                    n: Some(*n),
                    ..bos()
                }
            }
            CoreError::OndalikAyiriciCeliski {
                sutun,
                nokta,
                virgul,
            } => HataAlanlari {
                sutun: Some(sutun.clone()),
                nokta: nokta.clone(),
                virgul: virgul.clone(),
                ..bos()
            },
            CoreError::OndalikAyiriciBelirsiz { sutun, ornekler } => HataAlanlari {
                sutun: Some(sutun.clone()),
                ornekler: ornekler.clone(),
                ..bos()
            },
            CoreError::HucreCokUzun { satir, sutun, .. } => HataAlanlari {
                satir: Some(*satir),
                sutun: Some(crate::io::sutun_harfi(*sutun)),
                ..bos()
            },
            CoreError::EsikUlasilamaz {
                sutun,
                gosterge,
                sinir,
                a,
                p05_yeter,
                diger_sutunlar,
            } => HataAlanlari {
                sutun: Some(sutun.clone()),
                gosterge: Some(gosterge.clone()),
                sinir: Some(*sinir),
                a: Some(*a),
                p05_yeter: Some(*p05_yeter),
                diger_sutunlar: diger_sutunlar.clone(),
                ..bos()
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ornek_hatalar() -> Vec<CoreError> {
        let s = || "x".to_string();
        let ornekler = vec![
            CoreError::Okunamadi(s()),
            CoreError::BosDosya,
            CoreError::Yazilamadi(s()),
            CoreError::SayfaYok {
                sayfa: s(),
                denenen: vec![],
            },
            CoreError::BaslikSatiriGecersiz {
                satir: 5,
                son_satir: 3,
            },
            CoreError::SutunYapilandirmasiUyumsuz {
                ayrinti: Ayrinti::ham("x"),
            },
            CoreError::BirdenFazlaKimlik {
                sutunlar: vec![s()],
            },
            CoreError::GrupBuyukluguAsimi {
                n_t: 1,
                n_c: 2,
                n: 2,
            },
            CoreError::GrupCokKucuk { n_t: 1, n_c: 1 },
            CoreError::AzamiCekimAsildi {
                cekim: 10,
                r: 2,
                k: 3,
                n: 40,
            },
            CoreError::KabulYok,
            CoreError::GecersizYapilandirma(Ayrinti::ham("x")),
            CoreError::OndalikAyiriciCeliski {
                sutun: s(),
                nokta: vec![s()],
                virgul: vec![s()],
            },
            CoreError::OndalikAyiriciBelirsiz {
                sutun: s(),
                ornekler: vec![s()],
            },
            CoreError::DegiskenSayisiCokFazla { k: 201, sinir: 200 },
            CoreError::MatrisCokBuyuk { n: 50_001, k: 200 },
            CoreError::HucreCokUzun {
                satir: 3,
                sutun: 1,
                uzunluk: 32_768,
            },
            CoreError::BicimSurumuYeni {
                surum: 2,
                desteklenen: 1,
            },
            CoreError::ParametrelerOkunamadi(Ayrinti::ham("x")),
            CoreError::ParametrelerBirdenCok {
                sayfalar: vec![s(), s()],
            },
            CoreError::SablonSurumuYeni {
                surum: 2,
                desteklenen: 1,
            },
            CoreError::SablonOkunamadi(Ayrinti::ham("x")),
            CoreError::EsikUlasilamaz {
                sutun: s(),
                gosterge: GostergeTuru::Eksik,
                sinir: 1.0,
                a: 0.5,
                p05_yeter: false,
                diger_sutunlar: vec![],
            },
            CoreError::IcHata(Ayrinti::ham("x")),
        ];
        // Yeni varyant eklenince bu eşleme derlenmez; ornekler listesini de güncelle.
        for e in &ornekler {
            match e {
                CoreError::Okunamadi(_)
                | CoreError::BosDosya
                | CoreError::Yazilamadi(_)
                | CoreError::SayfaYok { .. }
                | CoreError::BaslikSatiriGecersiz { .. }
                | CoreError::SutunYapilandirmasiUyumsuz { .. }
                | CoreError::BirdenFazlaKimlik { .. }
                | CoreError::GrupBuyukluguAsimi { .. }
                | CoreError::GrupCokKucuk { .. }
                | CoreError::AzamiCekimAsildi { .. }
                | CoreError::KabulYok
                | CoreError::GecersizYapilandirma(_)
                | CoreError::OndalikAyiriciCeliski { .. }
                | CoreError::OndalikAyiriciBelirsiz { .. }
                | CoreError::DegiskenSayisiCokFazla { .. }
                | CoreError::MatrisCokBuyuk { .. }
                | CoreError::HucreCokUzun { .. }
                | CoreError::BicimSurumuYeni { .. }
                | CoreError::ParametrelerOkunamadi(_)
                | CoreError::ParametrelerBirdenCok { .. }
                | CoreError::SablonSurumuYeni { .. }
                | CoreError::SablonOkunamadi(_)
                | CoreError::EsikUlasilamaz { .. }
                | CoreError::IcHata(_) => {}
            }
        }
        assert_eq!(ornekler.len(), 24);
        ornekler
    }

    #[test]
    fn hata_kodlari_benzersiz_ve_buyuk_harf() {
        let kodlar: Vec<&str> = ornek_hatalar().iter().map(|e| e.kod()).collect();
        let mut tekil = kodlar.clone();
        tekil.sort();
        tekil.dedup();
        assert_eq!(tekil.len(), kodlar.len());
        assert!(
            kodlar
                .iter()
                .all(|k| k.chars().all(|c| c.is_ascii_uppercase() || c == '_'))
        );
    }

    #[test]
    fn hata_kodlari_listesi_kod_ile_tutarli() {
        let kodlar: Vec<&str> = ornek_hatalar().iter().map(|e| e.kod()).collect();
        assert_eq!(kodlar, HATA_KODLARI);
    }

    #[test]
    fn hata_kodlari_sabit() {
        let beklenen = [
            "OKUNAMADI",
            "BOS_DOSYA",
            "YAZILAMADI",
            "SAYFA_YOK",
            "BASLIK_SATIRI_GECERSIZ",
            "SUTUN_YAPILANDIRMASI_UYUMSUZ",
            "BIRDEN_FAZLA_KIMLIK",
            "GRUP_BUYUKLUGU_ASIMI",
            "GRUP_COK_KUCUK",
            "AZAMI_CEKIM_ASILDI",
            "KABUL_YOK",
            "GECERSIZ_YAPILANDIRMA",
            "ONDALIK_AYIRICI_CELISKI",
            "ONDALIK_AYIRICI_BELIRSIZ",
            "DEGISKEN_SAYISI_COK_FAZLA",
            "MATRIS_COK_BUYUK",
            "HUCRE_COK_UZUN",
            "BICIM_SURUMU_YENI",
            "PARAMETRELER_OKUNAMADI",
            "PARAMETRELER_BIRDEN_COK",
            "SABLON_SURUMU_YENI",
            "SABLON_OKUNAMADI",
            "ESIK_ULASILAMAZ",
            "IC_HATA",
        ];
        let gercek: Vec<&str> = ornek_hatalar().iter().map(|e| e.kod()).collect();
        assert_eq!(gercek, beklenen);
    }

    #[test]
    fn ayrinti_yapilandirilmis() {
        assert_eq!(
            CoreError::SayfaYok {
                sayfa: "Veri2".into(),
                denenen: vec![],
            }
            .ayrinti(),
            "sayfa: Veri2"
        );
        assert_eq!(
            CoreError::OndalikAyiriciBelirsiz {
                sutun: "Maaş".into(),
                ornekler: vec!["12.500".into(), "9.800".into()]
            }
            .ayrinti(),
            "sütun: Maaş; örnekler: 12.500, 9.800"
        );
        assert_eq!(
            CoreError::OndalikAyiriciCeliski {
                sutun: "Maaş".into(),
                nokta: vec!["12.5".into()],
                virgul: vec!["3,5".into()]
            }
            .ayrinti(),
            "sütun: Maaş; nokta örnekleri: 12.5; virgül örnekleri: 3,5"
        );
        assert_eq!(
            CoreError::HucreCokUzun {
                satir: 3,
                sutun: 1,
                uzunluk: 32_768
            }
            .ayrinti(),
            "satır: 3, sütun: B, uzunluk: 32768"
        );
        assert_eq!(
            CoreError::SablonSurumuYeni {
                surum: 2,
                desteklenen: 1
            }
            .ayrinti(),
            "sürüm: 2, desteklenen: 1"
        );
        assert_eq!(
            CoreError::SablonOkunamadi(Ayrinti::ham("ham")).ayrinti(),
            "ham"
        );
        assert_eq!(CoreError::BosDosya.ayrinti(), "");
        assert_eq!(CoreError::Okunamadi("ham".into()).ayrinti(), "ham");
    }
}
