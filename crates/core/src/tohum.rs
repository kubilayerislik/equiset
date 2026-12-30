//! Tohumun metin gösterimi: JSON ve Excel 2^53 üstü tamsayıları bozabildiği için
//! tohum ondalık metin olarak taşınır.

use serde::{Deserialize, Deserializer, Serializer};

use crate::error::CoreError;

/// Tohumun ondalık metni (baştaki sıfırsız).
pub fn tohum_metni(t: u64) -> String {
    t.to_string()
}

/// Ondalık metni tohuma çevirir. Yalnızca ASCII rakamlar; `"0"` dışında baştaki
/// sıfır, boşluk, işaret ve `u64` aralığı dışı reddedilir.
pub fn tohum_coz(s: &str) -> Result<u64, CoreError> {
    let gecersiz = || CoreError::GecersizYapilandirma(crate::error::ayrinti!(tohum_gecersiz(s)));
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) || (s.len() > 1 && s.starts_with('0'))
    {
        return Err(gecersiz());
    }
    s.parse::<u64>().map_err(|_| gecersiz())
}

/// `#[serde(with = ...)]` için: tohum JSON'da metin.
pub(crate) mod seed_serde {
    use super::*;

    pub fn serialize<S: Serializer>(t: &u64, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&tohum_metni(*t))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<u64, D::Error> {
        let metin = String::deserialize(d)?;
        // İleti iki dilde yazılsın diye tohum gömülür (`error::gomulu_tohum`); Türkçesi
        // v0.3.1'deki `CoreError` metniyle aynıdır.
        tohum_coz(&metin).map_err(|_| serde::de::Error::custom(crate::error::gomulu_tohum(&metin)))
    }
}
