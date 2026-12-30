//! Paylaşılan yapılandırma tipleri.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::encode::Duzey;
use crate::error::{Ayrinti, CoreError, ayrinti};
use crate::metin::{Dil, EN, Metinler, TR};

/// Türkçe varsayılan grup etiketleri (deney, kontrol; `Metinler::grup`).
pub const VARSAYILAN_ETIKETLER_TR: (&str, &str) =
    (TR.grup.varsayilan_deney, TR.grup.varsayilan_kontrol);
/// İngilizce varsayılan grup etiketleri (kesin; proje sahibi, 27 Aralık 2026, K6). Bir dilin çiftine
/// birebir eşit adlar varsayılan sayılır ve arayüzün diline uyar (spec §12/4; arayüzde
/// `varsayilanCiftMi`).
pub const VARSAYILAN_ETIKETLER_EN: (&str, &str) =
    (EN.grup.varsayilan_deney, EN.grup.varsayilan_kontrol);

/// Dilin varsayılan grup etiketleri.
pub fn varsayilan_etiketler(dil: Dil) -> (&'static str, &'static str) {
    match dil {
        Dil::Tr => VARSAYILAN_ETIKETLER_TR,
        Dil::En => VARSAYILAN_ETIKETLER_EN,
    }
}

/// Etiketler bir dilin varsayılan çiftine birebir (sırasıyla) eşitse o dil (arayüzde
/// `varsayilanCiftMi`; spec §12/4).
pub fn varsayilan_cift(etiketler: &(String, String)) -> Option<Dil> {
    [Dil::Tr, Dil::En].into_iter().find(|&d| {
        let v = varsayilan_etiketler(d);
        etiketler.0 == v.0 && etiketler.1 == v.1
    })
}

/// Varsayılan çift `dil`in çiftine döner; öteki etiketler olduğu gibi kalır (spec §12/4).
pub fn dile_uyan_etiketler(etiketler: &(String, String), dil: Dil) -> (String, String) {
    match varsayilan_cift(etiketler) {
        Some(_) => {
            let v = varsayilan_etiketler(dil);
            (v.0.into(), v.1.into())
        }
        None => etiketler.clone(),
    }
}
/// Grup adı olarak kullanılamayan sözcükler: atanmayanların Grup hücresi, iki dilde de
/// (spec §4.3; Türkçe arayüzde İngilizcesi de reddedilir).
pub const YASAK_GRUP_ADLARI: [&str; 2] = [TR.deger.atanmadi, EN.deger.atanmadi];
/// Bir grup etiketinin en çok UTF-16 birimi (Atama sayfasının her satırına yazılır).
pub const GRUP_ETIKETI_SINIRI: usize = 255;

/// Bir atama çalışmasının tüm yapılandırması.
/// Bilinmeyen alan reddedilir; sonuç dosyasına bu yapının `serde_json` yazımı girer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(deny_unknown_fields)]
pub struct AllocationConfig {
    pub input_name: String,
    pub sheet: String,
    pub header_row: u32,
    /// Kişileri tanıtan sütunun `index`'i ya da yok; sütun `columns` içinde kalır.
    pub kimlik_sutunu: Option<u32>,
    pub columns: Vec<ColumnSpec>,
    pub n_t: u32,
    pub n_c: u32,
    pub group_labels: (String, String),
    pub p_a: AcceptanceProb,
    /// APA tablolarının anlamlılık düzeyi; atamayı etkilemez.
    pub alfa: Alfa,
    pub missing: MissingMethod,
    /// Tohum; JSON'da ondalık metin (bkz. `tohum`).
    #[serde(with = "crate::tohum::seed_serde")]
    #[cfg_attr(feature = "ts", ts(type = "string"))]
    pub seed: u64,
    /// JSON'da sayı (güvenli tamsayı aralığında).
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub created_at_unix_ms: i64,
    /// Sonuç dosyasının dili (spec §4.1): arayüzün o anki dili. Şablondan alınmaz; alanı
    /// olmayan (sürüm 1–2) dosyalarda Türkçe.
    #[serde(default)]
    pub dil: Dil,
}

/// `created_at_unix_ms` için geçerli aralık (ms): 1900–9999; rust_xlsxwriter
/// `ExcelDateTime::from_timestamp` saniye aralığı `[-2_209_075_200, 253_402_300_800)` ile aynı.
pub const CREATED_AT_ARALIGI: std::ops::Range<i64> = -2_209_075_200_000..253_402_300_800_000;

/// Bir sütunun türü, dengelenip dengelenmeyeceği ve düzey birleştirmeleri.
/// `index`: `ParsedSheet::headers` içindeki 0 tabanlı sıra (Excel sütunu değil).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(deny_unknown_fields)]
pub struct ColumnSpec {
    pub index: u32,
    pub header: String,
    pub tur: Tur,
    /// Atamada dengelenir (kodlanır).
    pub dengelensin: bool,
    /// Seçenekleri gruplara orantılı dağıtılır (tabaka); `tur = secenek` ve `dengelensin` ister.
    pub esit_dagit: bool,
    pub merges: Vec<LevelMerge>,
    /// Sayı metinlerinin ondalık ayırıcısı; yoksa `otomatik` okunur.
    #[serde(default)]
    pub ondalik_ayirici: OndalikAyirici,
    /// "APA tablosunda göster" (spec §13). Yalnızca kapalı (`dengelensin = false`), kimlik
    /// olmayan, `tur ∈ {sayi, secenek}` sütunda etkilidir: `false` ise sütun APA tablosuna, veri
    /// özetlerine ve okuma uyarılarına girmez. Açık sütunda ve kimlikte yok sayılır. Alanı olmayan
    /// dosyalarda `true`.
    #[serde(default = "dogru")]
    pub apa_goster: bool,
}

/// `serde` varsayılanı: `true`.
pub(crate) fn dogru() -> bool {
    true
}

/// Sütun başına ondalık ayırıcı seçimi.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum OndalikAyirici {
    /// Sütundaki metinlerden çıkarılır.
    #[default]
    Otomatik,
    Nokta,
    Virgul,
}

/// Sütun türü.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum Tur {
    Sayi,
    Secenek,
    /// Tarih, çok fazla farklı değerli metin, boş ya da sabit sütun: hesaba girmez.
    Kullanilamaz,
}

/// Kodlamanın rolü (`VariableEncoding.role`); `ColumnSpec`'te yer almaz,
/// `AllocationConfig::kodlama_rolu` ile türetilir.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Id,
    Numeric,
    Categorical,
    Stratum,
    Unused,
}

/// Birden çok düzeyin tek düzeye birleştirilmesi.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(deny_unknown_fields)]
pub struct LevelMerge {
    pub from: Vec<Duzey>,
    pub to: Duzey,
}

impl ColumnSpec {
    /// Kodlama rolü; `kimlik`: yapılandırmanın kimlik sütunu (`AllocationConfig::kodlama_rolu`).
    pub(crate) fn rol(&self, kimlik: Option<u32>) -> Role {
        if kimlik == Some(self.index) {
            Role::Id
        } else if !self.dengelensin {
            Role::Unused
        } else if self.esit_dagit {
            Role::Stratum
        } else {
            match self.tur {
                Tur::Sayi => Role::Numeric,
                Tur::Secenek => Role::Categorical,
                // Doğrulama `kullanilamaz` + `dengelensin`'i reddeder.
                Tur::Kullanilamaz => Role::Unused,
            }
        }
    }
}

impl AllocationConfig {
    /// Sütunun kodlama rolü: kimlik → `Id`; kapalı → `Unused`; orantılı dağıtılan → `Stratum`;
    /// sayı → `Numeric`; seçenek → `Categorical`.
    pub fn kodlama_rolu(&self, c: &ColumnSpec) -> Role {
        c.rol(self.kimlik_sutunu)
    }

    /// Dosyaya bakmadan yapılabilen denetimler: grup etiketleri, kimlik, sütun alanları ve
    /// birleştirmeler.
    pub fn dogrula(&self) -> Result<(), CoreError> {
        self.dogrula_surumle(crate::io::sonuc::BICIM_SURUMU)
    }

    /// `dogrula`, verilen `bicim_surumu`'nun grup adı kuralıyla (yeniden üretim:
    /// `Allocator::surumle`).
    pub(crate) fn dogrula_surumle(&self, bicim_surumu: u32) -> Result<(), CoreError> {
        etiketleri_dogrula_surumle(&self.group_labels, bicim_surumu)?;
        let gecersiz = |a: Ayrinti| Err(CoreError::GecersizYapilandirma(a));
        if !CREATED_AT_ARALIGI.contains(&self.created_at_unix_ms) {
            return gecersiz(ayrinti!(olusturma_zamani));
        }
        if let Some(k) = self.kimlik_sutunu {
            let Some(c) = self.columns.iter().find(|c| c.index == k) else {
                return gecersiz(ayrinti!(kimlik_listede_yok(&k.to_string())));
            };
            if c.dengelensin {
                return gecersiz(ayrinti!(kimlik_dengelenemez(&c.header)));
            }
            if c.esit_dagit {
                return gecersiz(ayrinti!(kimlik_orantili_dagitilamaz(&c.header)));
            }
        }
        for c in &self.columns {
            if c.esit_dagit && c.tur != Tur::Secenek {
                return gecersiz(ayrinti!(orantili_secenekli_olmali(&c.header)));
            }
            if c.esit_dagit && !c.dengelensin {
                return gecersiz(ayrinti!(orantili_dengelenmeli(&c.header)));
            }
            if c.tur == Tur::Kullanilamaz && c.dengelensin {
                return gecersiz(ayrinti!(kullanilamaz_dengelenemez(&c.header)));
            }
            birlestirmeleri_dogrula(&c.header, &c.merges)?;
        }
        Ok(())
    }
}

/// Grup etiketi kuralları, yasaklı adlar dahil (ayar şablonu yalnızca
/// `etiket_bicimini_dogrula`'yı uygular).
pub fn etiketleri_dogrula(etiketler: &(String, String)) -> Result<(), CoreError> {
    etiketleri_dogrula_surumle(etiketler, crate::io::sonuc::BICIM_SURUMU)
}

/// `etiketleri_dogrula`, verilen `bicim_surumu`'nun yasak adlarıyla: 1–2'de yalnızca
/// "Atanmadı" (v0.3.1 ve öncesi başka adı reddetmiyordu), 3'te `YASAK_GRUP_ADLARI`.
fn etiketleri_dogrula_surumle(
    etiketler: &(String, String),
    bicim_surumu: u32,
) -> Result<(), CoreError> {
    etiket_bicimini_dogrula(etiketler)?;
    let yasaklar = if bicim_surumu >= 3 {
        &YASAK_GRUP_ADLARI[..]
    } else {
        &YASAK_GRUP_ADLARI[..1]
    };
    for etiket in [etiketler.0.trim(), etiketler.1.trim()] {
        if let Some(yasak) = yasaklar.iter().find(|y| **y == etiket) {
            return Err(CoreError::GecersizYapilandirma(ayrinti!(etiket_ayrilmis(
                yasak
            ))));
        }
    }
    Ok(())
}

/// Yasaklı ad dışındaki grup etiketi kuralları: boş, aynı, çok uzun. Ayar şablonu yalnızca
/// bunları uygular; yasaklı adlı şablon yüklenir, adı Gruplar adımı gösterir ve yeni atama
/// reddeder (proje sahibi, 28 Aralık 2026).
pub(crate) fn etiket_bicimini_dogrula(etiketler: &(String, String)) -> Result<(), CoreError> {
    let gecersiz = |a: Ayrinti| Err(CoreError::GecersizYapilandirma(a));
    let (l_t, l_c) = (etiketler.0.trim(), etiketler.1.trim());
    if l_t.is_empty() || l_c.is_empty() {
        return gecersiz(ayrinti!(etiket_bos));
    }
    if l_t == l_c {
        return gecersiz(ayrinti!(etiketler_ayni));
    }
    for (deney, etiket) in [(true, &etiketler.0), (false, &etiketler.1)] {
        let birim = etiket.encode_utf16().count();
        if birim > GRUP_ETIKETI_SINIRI {
            return gecersiz(ayrinti!(etiket_cok_uzun(deney, birim, GRUP_ETIKETI_SINIRI)));
        }
    }
    Ok(())
}

/// Bir sütunun birleştirmeleri: bir düzey en çok bir hedefe gider (çakışma yok) ve bir
/// birleştirmenin hedefi başka bir birleştirmenin kaynağı olamaz (zincirleme yok).
/// Hedefin kendi kaynakları arasında olması (`{K, Kadın} → K`) geçerlidir.
pub fn birlestirmeleri_dogrula(sutun: &str, merges: &[LevelMerge]) -> Result<(), CoreError> {
    birlestirmeleri_dogrula_adla(|_| sutun, merges)
}

/// `birlestirmeleri_dogrula`; ayrıntıdaki sütun adı her dilin metin kümesinden gelir
/// (`encode::build_levels`: `AyrintiMetinleri::birlestirme`).
pub(crate) fn birlestirmeleri_dogrula_adla<'a>(
    sutun_adi: impl Fn(&Metinler) -> &'a str,
    merges: &[LevelMerge],
) -> Result<(), CoreError> {
    let mut hedefler: BTreeMap<&Duzey, &Duzey> = BTreeMap::new();
    for m in merges {
        for f in &m.from {
            if let Some(onceki) = hedefler.insert(f, &m.to)
                && *onceki != m.to
            {
                // Düzeyler her dilin metniyle yazılır (işaretli düzeyin adı dile göre).
                return Err(CoreError::GecersizYapilandirma(Ayrinti::metinden(
                    "duzey_cok_birlestirmede",
                    |t| {
                        (t.ayrinti.duzey_cok_birlestirmede)(
                            sutun_adi(t),
                            &f.metinle(t),
                            &onceki.metinle(t),
                            &m.to.metinle(t),
                        )
                    },
                )));
            }
        }
    }
    let kaynaklar: BTreeSet<&Duzey> = hedefler
        .iter()
        .filter(|(f, t)| f != t)
        .map(|(f, _)| *f)
        .collect();
    for m in merges {
        if kaynaklar.contains(&m.to) {
            return Err(CoreError::GecersizYapilandirma(Ayrinti::metinden(
                "zincirleme_birlestirme",
                |t| (t.ayrinti.zincirleme_birlestirme)(sutun_adi(t), &m.to.metinle(t)),
            )));
        }
    }
    Ok(())
}

/// Kabul olasılığı eşiği.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub enum AcceptanceProb {
    #[serde(rename = "0.05")]
    P05,
    #[serde(rename = "0.01")]
    P01,
    #[serde(rename = "0.001")]
    P001,
}

impl AcceptanceProb {
    /// Sayısal değer.
    pub fn value(self) -> f64 {
        match self {
            AcceptanceProb::P05 => 0.05,
            AcceptanceProb::P01 => 0.01,
            AcceptanceProb::P001 => 0.001,
        }
    }
}

/// APA tablolarının anlamlılık düzeyi (α); `p_a` ile aynı metin anahtarları.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub enum Alfa {
    #[default]
    #[serde(rename = "0.05")]
    A05,
    #[serde(rename = "0.01")]
    A01,
    #[serde(rename = "0.001")]
    A001,
}

impl Alfa {
    /// Seçilebilen bütün α değerleri, büyükten küçüğe.
    pub const HEPSI: [Alfa; 3] = [Alfa::A05, Alfa::A01, Alfa::A001];

    /// Sayısal değer.
    pub fn value(self) -> f64 {
        match self {
            Alfa::A05 => 0.05,
            Alfa::A01 => 0.01,
            Alfa::A001 => 0.001,
        }
    }
}

/// Eksik değer yöntemi.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum MissingMethod {
    #[default]
    MeanIndicator,
    ExcludeRows,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn p_a_serde_metin() {
        assert_eq!(
            serde_json::to_string(&AcceptanceProb::P01).unwrap(),
            "\"0.01\""
        );
        assert_eq!(
            serde_json::from_str::<AcceptanceProb>("\"0.001\"").unwrap(),
            AcceptanceProb::P001
        );
        assert_eq!(AcceptanceProb::P05.value(), 0.05);
    }

    #[test]
    fn yapilandirma_gidis_donus() {
        let c = AllocationConfig {
            input_name: "ornek.xlsx".into(),
            sheet: "Veri".into(),
            header_row: 1,
            kimlik_sutunu: Some(0),
            columns: vec![
                ColumnSpec {
                    index: 0,
                    header: "Kimlik".into(),
                    tur: Tur::Kullanilamaz,
                    dengelensin: false,
                    esit_dagit: false,
                    merges: vec![],
                    ondalik_ayirici: OndalikAyirici::Otomatik,
                    apa_goster: true,
                },
                ColumnSpec {
                    index: 1,
                    header: "Cinsiyet".into(),
                    tur: Tur::Secenek,
                    dengelensin: true,
                    esit_dagit: false,
                    merges: vec![LevelMerge {
                        from: vec!["K".into(), "Kadın".into()],
                        to: "K".into(),
                    }],
                    ondalik_ayirici: OndalikAyirici::Virgul,
                    apa_goster: false,
                },
            ],
            n_t: 10,
            n_c: 12,
            group_labels: ("Deney".into(), "Kontrol".into()),
            p_a: AcceptanceProb::P001,
            alfa: Alfa::A01,
            missing: MissingMethod::MeanIndicator,
            seed: u64::MAX,
            created_at_unix_ms: 1_700_000_000_000,
            dil: Dil::En,
        };
        let j = serde_json::to_string(&c).unwrap();
        assert!(j.ends_with(",\"dil\":\"en\"}"), "{j}");
        assert_eq!(serde_json::from_str::<AllocationConfig>(&j).unwrap(), c);
        assert!(j.contains("\"seed\":\"18446744073709551615\""));
        assert!(j.contains("\"mean_indicator\"") && j.contains("\"tur\":\"secenek\""));
        assert!(j.contains("\"alfa\":\"0.01\"") && j.contains("\"kimlik_sutunu\":0"));
    }

    fn ornek_yapilandirma(created_at: i64) -> AllocationConfig {
        AllocationConfig {
            input_name: "ornek.xlsx".into(),
            sheet: "Veri".into(),
            header_row: 1,
            kimlik_sutunu: None,
            columns: vec![],
            n_t: 10,
            n_c: 12,
            group_labels: ("Deney".into(), "Kontrol".into()),
            p_a: AcceptanceProb::P05,
            alfa: Alfa::A05,
            missing: MissingMethod::MeanIndicator,
            seed: 1,
            created_at_unix_ms: created_at,
            dil: Dil::Tr,
        }
    }

    #[test]
    fn created_at_alt_sinir_gecerli() {
        assert!(ornek_yapilandirma(-2_209_075_200_000).dogrula().is_ok());
    }

    #[test]
    fn created_at_ust_sinir_disarida() {
        let e = ornek_yapilandirma(253_402_300_800_000)
            .dogrula()
            .unwrap_err();
        assert_eq!(e.kod(), "GECERSIZ_YAPILANDIRMA");
    }

    #[test]
    fn created_at_cok_kucuk() {
        let e = ornek_yapilandirma(-2_209_075_200_001)
            .dogrula()
            .unwrap_err();
        assert_eq!(e.kod(), "GECERSIZ_YAPILANDIRMA");
    }

    #[test]
    fn eksik_yontemi_varsayilan() {
        assert_eq!(MissingMethod::default(), MissingMethod::MeanIndicator);
    }

    #[test]
    fn ondalik_ayirici_eski_json_otomatik() {
        let j = r#"{"index":0,"header":"A","tur":"sayi","dengelensin":true,"esit_dagit":false,"merges":[]}"#;
        let c: ColumnSpec = serde_json::from_str(j).unwrap();
        assert_eq!(c.ondalik_ayirici, OndalikAyirici::Otomatik);
    }

    #[test]
    fn ondalik_ayirici_serde_gidis_donus() {
        for (a, m) in [
            (OndalikAyirici::Otomatik, "\"otomatik\""),
            (OndalikAyirici::Nokta, "\"nokta\""),
            (OndalikAyirici::Virgul, "\"virgul\""),
        ] {
            assert_eq!(serde_json::to_string(&a).unwrap(), m);
            assert_eq!(serde_json::from_str::<OndalikAyirici>(m).unwrap(), a);
        }
        let c = ColumnSpec {
            index: 0,
            header: "A".into(),
            tur: Tur::Sayi,
            dengelensin: true,
            esit_dagit: false,
            merges: vec![],
            ondalik_ayirici: OndalikAyirici::Virgul,
            apa_goster: true,
        };
        let j = serde_json::to_string(&c).unwrap();
        assert!(j.contains("\"ondalik_ayirici\":\"virgul\""));
        assert!(j.contains("\"apa_goster\":true"));
        assert_eq!(serde_json::from_str::<ColumnSpec>(&j).unwrap(), c);
    }
}
