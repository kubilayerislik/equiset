//! Okuma/şema/kodlama uyarıları. Bütün `satirlar` alanları Excel satır numarasıdır (1 tabanlı).

use serde::{Deserialize, Serialize};

use crate::encode::Duzey;
use crate::strata::TabakaEtiketi;

/// Yinelenen bir kimlik değeri ve geçtiği satırlar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct YinelenenDeger {
    pub deger: String,
    pub satirlar: Vec<u32>,
}

/// Engellemeyen uyarı; `kod` serde etiketidir.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(tag = "kod", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Uyari {
    YinelenenKimlik {
        sutun: String,
        degerler: Vec<YinelenenDeger>,
    },
    SabitSutun {
        sutun: String,
    },
    BosSutun {
        sutun: String,
    },
    CokDuzeyli {
        sutun: String,
        duzey_sayisi: u32,
    },
    NadirDuzey {
        sutun: String,
        duzeyler: Vec<Duzey>,
    },
    BirlesikHucre {
        bolge_sayisi: u32,
    },
    HataliHucre {
        sutun: String,
        satirlar: Vec<u32>,
    },
    BosSatir {
        sayi: u32,
    },
    YinelenenBaslik {
        baslik: String,
        yeni_ad: String,
    },
    /// Başlık satırındaki hata hücresi; ad "Sütun X" olarak korundu. `sutun`: 1 tabanlı sütun numarası.
    HataliBaslik {
        sutun: u32,
        yeni_ad: String,
    },
    SayiOlmayanDeger {
        sutun: String,
        satirlar: Vec<u32>,
    },
    EksikNedeniyleDisarida {
        sayi: u32,
    },
    /// 1b kullanır. Etiketler yapıdır (spec §4.3); metni arayüz kendi dilinde kurar.
    TabakaBirlestirildi {
        ozgun: Vec<TabakaEtiketi>,
        hedef: TabakaEtiketi,
    },
    /// 1b kullanır.
    TabakalamaKapali,
    /// 1b kullanır.
    OlcutYok,
    /// Ölçütün sayısal ranku r, etkin değişken sayısından küçük: değişkenler birbirini belirliyor.
    RankDusuk {
        k_etkin_denge: u32,
        r_denge: u32,
    },
    /// Betimleyici bir istatistik beklenmedik biçimde NaN/±∞ çıktı ve "—" (`None`) yapıldı.
    /// `alan`: `smd`, `p`, `istatistik`, `df`, `ortalama`, `ss`, `oran`.
    SonluOlmayanIstatistik {
        /// Sütunun başlığı; gösterge satırında "Eksik: " öneki metni kuranındır.
        degisken: String,
        /// Satır eksik göstergesi satırı mı. Eski dosyalarda alan yoktur (ad önekiyle yazılıdır).
        #[serde(default)]
        gosterge: bool,
        alan: String,
    },
    /// Rolü "kullanılmayacak" olan sütunlara ait okuma uyarılarının tek satırlık özeti.
    /// `uyari_sayisi`: özetlenen uyarı sayısı; `sutun_sayisi`: bunların ait olduğu farklı sütun sayısı.
    KullanilmayanSutunUyarilari {
        uyari_sayisi: u32,
        sutun_sayisi: u32,
    },
    /// Kapalı bir sayı sütununun ondalık ayırıcısı belirsiz ya da çelişkili ve seçilmemiş:
    /// sütun atamayı durdurmaz, APA tablosuna (kapalı satırlara) girmez.
    KapaliSutunAtlandi {
        sutun: String,
    },
}

impl Uyari {
    /// Kalıcı uyarı kodu (serde etiketiyle aynı).
    pub fn kod(&self) -> &'static str {
        match self {
            Uyari::YinelenenKimlik { .. } => "YINELENEN_KIMLIK",
            Uyari::SabitSutun { .. } => "SABIT_SUTUN",
            Uyari::BosSutun { .. } => "BOS_SUTUN",
            Uyari::CokDuzeyli { .. } => "COK_DUZEYLI",
            Uyari::NadirDuzey { .. } => "NADIR_DUZEY",
            Uyari::BirlesikHucre { .. } => "BIRLESIK_HUCRE",
            Uyari::HataliHucre { .. } => "HATALI_HUCRE",
            Uyari::BosSatir { .. } => "BOS_SATIR",
            Uyari::YinelenenBaslik { .. } => "YINELENEN_BASLIK",
            Uyari::HataliBaslik { .. } => "HATALI_BASLIK",
            Uyari::SayiOlmayanDeger { .. } => "SAYI_OLMAYAN_DEGER",
            Uyari::EksikNedeniyleDisarida { .. } => "EKSIK_NEDENIYLE_DISARIDA",
            Uyari::TabakaBirlestirildi { .. } => "TABAKA_BIRLESTIRILDI",
            Uyari::TabakalamaKapali => "TABAKALAMA_KAPALI",
            Uyari::OlcutYok => "OLCUT_YOK",
            Uyari::RankDusuk { .. } => "RANK_DUSUK",
            Uyari::SonluOlmayanIstatistik { .. } => "SONLU_OLMAYAN_ISTATISTIK",
            Uyari::KullanilmayanSutunUyarilari { .. } => "KULLANILMAYAN_SUTUN_UYARILARI",
            Uyari::KapaliSutunAtlandi { .. } => "KAPALI_SUTUN_ATLANDI",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ornek_uyarilar() -> Vec<Uyari> {
        let s = || "x".to_string();
        let ornekler = vec![
            Uyari::YinelenenKimlik {
                sutun: s(),
                degerler: vec![YinelenenDeger {
                    deger: s(),
                    satirlar: vec![2, 3],
                }],
            },
            Uyari::SabitSutun { sutun: s() },
            Uyari::BosSutun { sutun: s() },
            Uyari::CokDuzeyli {
                sutun: s(),
                duzey_sayisi: 9,
            },
            Uyari::NadirDuzey {
                sutun: s(),
                duzeyler: vec![Duzey::Deger(s())],
            },
            Uyari::BirlesikHucre { bolge_sayisi: 1 },
            Uyari::HataliHucre {
                sutun: s(),
                satirlar: vec![4],
            },
            Uyari::BosSatir { sayi: 1 },
            Uyari::YinelenenBaslik {
                baslik: s(),
                yeni_ad: s(),
            },
            Uyari::HataliBaslik {
                sutun: 2,
                yeni_ad: s(),
            },
            Uyari::SayiOlmayanDeger {
                sutun: s(),
                satirlar: vec![5],
            },
            Uyari::EksikNedeniyleDisarida { sayi: 2 },
            Uyari::TabakaBirlestirildi {
                ozgun: vec![TabakaEtiketi::Degerler(vec![Duzey::Deger(s())])],
                hedef: TabakaEtiketi::Kucuk,
            },
            Uyari::TabakalamaKapali,
            Uyari::OlcutYok,
            Uyari::RankDusuk {
                k_etkin_denge: 3,
                r_denge: 2,
            },
            Uyari::SonluOlmayanIstatistik {
                degisken: s(),
                gosterge: false,
                alan: s(),
            },
            Uyari::KullanilmayanSutunUyarilari {
                uyari_sayisi: 2,
                sutun_sayisi: 1,
            },
            Uyari::KapaliSutunAtlandi { sutun: s() },
        ];
        // Yeni varyant eklenince bu eşleme derlenmez; ornekler listesini de güncelle.
        for u in &ornekler {
            match u {
                Uyari::YinelenenKimlik { .. }
                | Uyari::SabitSutun { .. }
                | Uyari::BosSutun { .. }
                | Uyari::CokDuzeyli { .. }
                | Uyari::NadirDuzey { .. }
                | Uyari::BirlesikHucre { .. }
                | Uyari::HataliHucre { .. }
                | Uyari::BosSatir { .. }
                | Uyari::YinelenenBaslik { .. }
                | Uyari::HataliBaslik { .. }
                | Uyari::SayiOlmayanDeger { .. }
                | Uyari::EksikNedeniyleDisarida { .. }
                | Uyari::TabakaBirlestirildi { .. }
                | Uyari::TabakalamaKapali
                | Uyari::OlcutYok
                | Uyari::RankDusuk { .. }
                | Uyari::SonluOlmayanIstatistik { .. }
                | Uyari::KullanilmayanSutunUyarilari { .. }
                | Uyari::KapaliSutunAtlandi { .. } => {}
            }
        }
        assert_eq!(ornekler.len(), 19);
        ornekler
    }

    #[test]
    fn uyari_kodlari_sabit() {
        let beklenen = [
            "YINELENEN_KIMLIK",
            "SABIT_SUTUN",
            "BOS_SUTUN",
            "COK_DUZEYLI",
            "NADIR_DUZEY",
            "BIRLESIK_HUCRE",
            "HATALI_HUCRE",
            "BOS_SATIR",
            "YINELENEN_BASLIK",
            "HATALI_BASLIK",
            "SAYI_OLMAYAN_DEGER",
            "EKSIK_NEDENIYLE_DISARIDA",
            "TABAKA_BIRLESTIRILDI",
            "TABAKALAMA_KAPALI",
            "OLCUT_YOK",
            "RANK_DUSUK",
            "SONLU_OLMAYAN_ISTATISTIK",
            "KULLANILMAYAN_SUTUN_UYARILARI",
            "KAPALI_SUTUN_ATLANDI",
        ];
        let gercek: Vec<&str> = ornek_uyarilar().iter().map(|u| u.kod()).collect();
        assert_eq!(gercek, beklenen);
    }

    #[test]
    fn uyari_kod_serde_etiketiyle_ayni() {
        for u in ornek_uyarilar() {
            let v = serde_json::to_value(&u).unwrap();
            assert_eq!(v["kod"], u.kod());
        }
    }

    #[test]
    fn rank_dusuk_alan_adlari_denge_sutunlarini_belirtir() {
        let v = serde_json::to_value(Uyari::RankDusuk {
            k_etkin_denge: 3,
            r_denge: 2,
        })
        .unwrap();
        assert_eq!(v["k_etkin_denge"], 3);
        assert_eq!(v["r_denge"], 2);
    }
}
