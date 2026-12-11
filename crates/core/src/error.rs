//! Çekirdeğin tipli hataları. Her varyantın kalıcı bir kodu vardır.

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
    "SABLON_SURUMU_YENI",
    "SABLON_OKUNAMADI",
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
    /// İstenen sayfa çalışma kitabında yok.
    #[error("sayfa bulunamadı: {sayfa}")]
    SayfaYok { sayfa: String },
    /// Başlık satırı sayfa sınırları dışında.
    #[error("başlık satırı geçersiz: {satir} (son satır {son_satir})")]
    BaslikSatiriGecersiz { satir: u32, son_satir: u32 },
    /// Sütun yapılandırması sayfayla uyumsuz.
    #[error("sütun yapılandırması sayfayla uyumsuz: {ayrinti}")]
    SutunYapilandirmasiUyumsuz { ayrinti: String },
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
    GecersizYapilandirma(String),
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
    ParametrelerOkunamadi(String),
    /// Ayar şablonunun sürümü bu araçtan yeni.
    #[error("şablon sürümü yeni: {surum} (desteklenen {desteklenen})")]
    SablonSurumuYeni { surum: u32, desteklenen: u32 },
    /// Ayar şablonu okunamadı ya da geçersiz.
    #[error("şablon okunamadı: {0}")]
    SablonOkunamadi(String),
    /// Beklenmeyen iç hata.
    #[error("iç hata: {0}")]
    IcHata(String),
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
            CoreError::SablonSurumuYeni { .. } => "SABLON_SURUMU_YENI",
            CoreError::SablonOkunamadi(_) => "SABLON_OKUNAMADI",
            CoreError::IcHata(_) => "IC_HATA",
        }
    }

    /// Alttaki ayrıntı (ör. calamine iletisi) ya da yapılandırılmış alanların
    /// kısa dökümü; ayrıntısı olmayan varyantta boş.
    /// Arayüz kodu kendi Türkçe başlığıyla birlikte gösterdiği için `Display`
    /// önekini ("dosya okunamadı: ") içermez; böylece metin yinelenmez.
    pub fn ayrinti(&self) -> String {
        match self {
            CoreError::Okunamadi(m)
            | CoreError::Yazilamadi(m)
            | CoreError::GecersizYapilandirma(m)
            | CoreError::ParametrelerOkunamadi(m)
            | CoreError::SablonOkunamadi(m)
            | CoreError::IcHata(m) => m.clone(),
            CoreError::BosDosya | CoreError::KabulYok => String::new(),
            CoreError::SayfaYok { sayfa } => format!("sayfa: {sayfa}"),
            CoreError::BaslikSatiriGecersiz { satir, son_satir } => {
                format!("satır: {satir}, son satır: {son_satir}")
            }
            CoreError::SutunYapilandirmasiUyumsuz { ayrinti } => ayrinti.clone(),
            CoreError::BirdenFazlaKimlik { sutunlar } => {
                format!("sütunlar: {}", sutunlar.join(", "))
            }
            CoreError::GrupBuyukluguAsimi { n_t, n_c, n } => {
                format!("n_t: {n_t}, n_c: {n_c}, n: {n}")
            }
            CoreError::GrupCokKucuk { n_t, n_c } => format!("n_t: {n_t}, n_c: {n_c}"),
            CoreError::BicimSurumuYeni { surum, desteklenen }
            | CoreError::SablonSurumuYeni { surum, desteklenen } => {
                format!("sürüm: {surum}, desteklenen: {desteklenen}")
            }
            CoreError::AzamiCekimAsildi { cekim, r, k, n } => {
                format!("çekim: {cekim}, r: {r}, K: {k}, N: {n}")
            }
            CoreError::OndalikAyiriciCeliski {
                sutun,
                nokta,
                virgul,
            } => format!(
                "sütun: {sutun}; nokta örnekleri: {}; virgül örnekleri: {}",
                nokta.join(", "),
                virgul.join(", ")
            ),
            CoreError::OndalikAyiriciBelirsiz { sutun, ornekler } => {
                format!("sütun: {sutun}; örnekler: {}", ornekler.join(", "))
            }
            CoreError::DegiskenSayisiCokFazla { k, sinir } => format!(
                "kodlanmış değişken sayısı: {k}, sınır: {sinir}; çok düzeyli kategorik sütunlarda nadir düzeyleri birleştirin"
            ),
            CoreError::MatrisCokBuyuk { n, k } => {
                format!("katılımcı: {n}, değişken: {k}; hücre sayısı en çok 10.000.000 olabilir")
            }
            CoreError::HucreCokUzun {
                satir,
                sutun,
                uzunluk,
            } => format!(
                "satır: {satir}, sütun: {}, uzunluk: {uzunluk}",
                crate::io::sutun_harfi(*sutun)
            ),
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
            CoreError::SayfaYok { sayfa: s() },
            CoreError::BaslikSatiriGecersiz {
                satir: 5,
                son_satir: 3,
            },
            CoreError::SutunYapilandirmasiUyumsuz { ayrinti: s() },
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
            CoreError::GecersizYapilandirma(s()),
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
            CoreError::ParametrelerOkunamadi(s()),
            CoreError::SablonSurumuYeni {
                surum: 2,
                desteklenen: 1,
            },
            CoreError::SablonOkunamadi(s()),
            CoreError::IcHata(s()),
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
                | CoreError::SablonSurumuYeni { .. }
                | CoreError::SablonOkunamadi(_)
                | CoreError::IcHata(_) => {}
            }
        }
        assert_eq!(ornekler.len(), 22);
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
            "SABLON_SURUMU_YENI",
            "SABLON_OKUNAMADI",
            "IC_HATA",
        ];
        let gercek: Vec<&str> = ornek_hatalar().iter().map(|e| e.kod()).collect();
        assert_eq!(gercek, beklenen);
    }

    #[test]
    fn ayrinti_yapilandirilmis() {
        assert_eq!(
            CoreError::SayfaYok {
                sayfa: "Veri2".into()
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
        assert_eq!(CoreError::SablonOkunamadi("ham".into()).ayrinti(), "ham");
        assert_eq!(CoreError::BosDosya.ayrinti(), "");
        assert_eq!(CoreError::Okunamadi("ham".into()).ayrinti(), "ham");
    }
}
