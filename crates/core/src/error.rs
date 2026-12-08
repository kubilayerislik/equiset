//! Çekirdeğin tipli hataları. Her varyantın kalıcı bir kodu vardır.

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
}

impl CoreError {
    /// Kalıcı hata kodu.
    pub fn kod(&self) -> &'static str {
        match self {
            CoreError::Okunamadi(_) => "OKUNAMADI",
            CoreError::BosDosya => "BOS_DOSYA",
            CoreError::Yazilamadi(_) => "YAZILAMADI",
        }
    }

    /// Alttaki ayrıntı (ör. calamine iletisi); ayrıntısı olmayan varyantta boş.
    /// Arayüz kodu kendi Türkçe başlığıyla birlikte gösterdiği için `Display`
    /// önekini ("dosya okunamadı: ") içermez; böylece metin yinelenmez.
    pub fn ayrinti(&self) -> &str {
        match self {
            CoreError::Okunamadi(m) | CoreError::Yazilamadi(m) => m,
            CoreError::BosDosya => "",
        }
    }
}
