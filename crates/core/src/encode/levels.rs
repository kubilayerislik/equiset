//! Kategorik düzeylerin anahtarı, sırası, birleştirmeleri ve nadir düzey önerisi.

use std::borrow::Cow;
use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::config::LevelMerge;
use crate::error::CoreError;
use crate::metin::{Dil, Metinler};
use crate::schema::Value;

/// Bir seçenekli sütunun düzeyi (spec §4.3). Verideki değer düz metindir; çekirdeğin ayırdığı
/// düzeyler işaretlidir, görünen adları dosyanın ya da arayüzün dilinden gelir. Veride işaretli
/// bir düzeyin adıyla birebir aynı yazılmış metin (ör. "Eksik") o düzeye katılır
/// (`level_key_surumle`, Görev 5b; v0.3.1'in davranışı).
///
/// JSON: `Deger(x)` düz metin `"x"`; ötekiler `{"ozel": "diger" | "eksik" | "dogru" | "yanlis"}`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(
    feature = "ts",
    derive(ts_rs::TS),
    ts(type = "string | { ozel: \"diger\" | \"eksik\" | \"dogru\" | \"yanlis\" }")
)]
pub enum Duzey {
    /// Verideki değer (metin; sayılar ve tarihler `level_key` biçiminde).
    Deger(String),
    /// Birleştirilmiş nadir seçenekler.
    Diger,
    /// Eksik değerler (eksik değer seçenek sayıldığında).
    Eksik,
    /// Mantıksal doğru hücre.
    Dogru,
    /// Mantıksal yanlış hücre.
    Yanlis,
}

/// İşaretli düzeylerin JSON adları.
const OZEL: [(&str, Duzey); 4] = [
    ("diger", Duzey::Diger),
    ("eksik", Duzey::Eksik),
    ("dogru", Duzey::Dogru),
    ("yanlis", Duzey::Yanlis),
];

impl Duzey {
    /// Düzeyin verilen dildeki görünen adı.
    pub fn goster(&self, dil: Dil) -> Cow<'_, str> {
        self.metinle(dil.metinler())
    }

    /// Düzeyin verilen metin kümesindeki görünen adı.
    pub fn metinle(&self, m: &Metinler) -> Cow<'_, str> {
        match self {
            Duzey::Deger(s) => Cow::Borrowed(s),
            Duzey::Diger => Cow::Borrowed(m.deger.diger),
            Duzey::Eksik => Cow::Borrowed(m.deger.eksik),
            Duzey::Dogru => Cow::Borrowed(m.deger.dogru),
            Duzey::Yanlis => Cow::Borrowed(m.deger.yanlis),
        }
    }

    /// İşaretli düzeyin JSON adı; değerde `None`.
    fn ozel_adi(&self) -> Option<&'static str> {
        OZEL.iter().find(|(_, d)| d == self).map(|(a, _)| *a)
    }

    /// Sürüm 1–2 dosyalarındaki metin: çekirdeğin Türkçe yazdığı dört ad işaretli düzeye
    /// çevrilir, öteki metinler değerdir (spec §4.3).
    pub(crate) fn eski_metinden(s: &str) -> Duzey {
        isaretli_duzey_adi(s, 2).unwrap_or_else(|| Duzey::Deger(s.to_string()))
    }
}

/// Metin işaretli bir düzeyin adıyla birebir aynıysa o düzey (spec §4.3, Görev 5b). Adlar
/// `metin::TANINAN`'dan gelir; karşılaştırma v0.3.1'deki gibi tam eşitliktir (büyük/küçük harfe
/// duyarlı; hücre metni önceden `interpret`'te baştan ve sondan kırpılır). Arayüzün diline bağlı
/// değildir: `bicim_surumu` 1–2'de yalnızca Türkçe adlar, 3 ve sonrasında Türkçe ve İngilizce
/// adlar tanınır.
fn isaretli_duzey_adi(t: &str, bicim_surumu: u32) -> Option<Duzey> {
    let a = &crate::metin::TANINAN.isaretli_duzey;
    let iki_dil = bicim_surumu >= 3;
    [
        (a.diger, Duzey::Diger),
        (a.eksik, Duzey::Eksik),
        (a.dogru, Duzey::Dogru),
        (a.yanlis, Duzey::Yanlis),
    ]
    .into_iter()
    .find(|(ad, _)| t == ad.tr || (iki_dil && t == ad.en))
    .map(|(_, d)| d)
}

impl From<&str> for Duzey {
    /// Verideki değer.
    fn from(s: &str) -> Self {
        Duzey::Deger(s.to_string())
    }
}

/// Verideki değerle karşılaştırma: yalnızca `Deger(s)` ve `s` eşittir; işaretli düzey hiçbir
/// metne eşit değildir (`Duzey::Eksik != "Eksik"`).
impl PartialEq<str> for Duzey {
    fn eq(&self, s: &str) -> bool {
        matches!(self, Duzey::Deger(x) if x == s)
    }
}

impl PartialEq<&str> for Duzey {
    fn eq(&self, s: &&str) -> bool {
        self == *s
    }
}

impl Serialize for Duzey {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        match (self, self.ozel_adi()) {
            (Duzey::Deger(x), _) => s.serialize_str(x),
            // Yapı olarak (eşlem değil): serde_wasm_bindgen eşlemi JS `Map`'e çevirir, yapıyı
            // düz nesneye.
            (_, Some(ad)) => {
                let mut m = s.serialize_struct("Duzey", 1)?;
                m.serialize_field("ozel", ad)?;
                m.end()
            }
            (_, None) => Err(serde::ser::Error::custom("düzeyin JSON adı yok")),
        }
    }
}

impl<'de> Deserialize<'de> for Duzey {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct Ziyaretci;
        impl<'de> serde::de::Visitor<'de> for Ziyaretci {
            type Value = Duzey;

            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                // serde iletisi tek metinlidir: Türkçesi yazılır, `Ayrinti::ham` İngilizce
                // ayrıntıda İngilizcesine çevirir.
                f.write_str(crate::metin::TR.ayrinti.duzey_bekleniyor)
            }

            fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<Duzey, E> {
                Ok(Duzey::Deger(v.to_string()))
            }

            fn visit_string<E: serde::de::Error>(self, v: String) -> Result<Duzey, E> {
                Ok(Duzey::Deger(v))
            }

            fn visit_map<A: serde::de::MapAccess<'de>>(self, mut m: A) -> Result<Duzey, A::Error> {
                use serde::de::Error;
                let Some(anahtar) = m.next_key::<String>()? else {
                    return Err(A::Error::missing_field("ozel"));
                };
                if anahtar != "ozel" {
                    return Err(A::Error::unknown_field(&anahtar, &["ozel"]));
                }
                let ad: String = m.next_value()?;
                if let Some(fazla) = m.next_key::<String>()? {
                    return Err(A::Error::unknown_field(&fazla, &["ozel"]));
                }
                OZEL.iter()
                    .find(|(a, _)| *a == ad)
                    .map(|(_, d)| d.clone())
                    .ok_or_else(|| {
                        A::Error::unknown_variant(&ad, &["diger", "eksik", "dogru", "yanlis"])
                    })
            }
        }
        d.deserialize_any(Ziyaretci)
    }
}

/// Yorumlanmış değerin düzey anahtarı, bugünkü biçim sürümünün (`BICIM_SURUMU`) kuralıyla;
/// eksik değer için `None`. Yeni atamalar bunu kullanır.
pub fn level_key(v: &Value) -> Option<Duzey> {
    level_key_surumle(v, crate::io::sonuc::BICIM_SURUMU)
}

/// Yorumlanmış değerin düzey anahtarı, verilen `bicim_surumu`'nun kuralıyla; eksik değer için
/// `None`. Veride işaretli bir düzeyin adıyla birebir aynı yazılmış metin o düzeye katılır
/// (`isaretli_duzey_adi`); eski sürüm dosyaları kendi sürümlerinin kuralıyla yeniden üretilir
/// (spec §4.3, genel ilke). Boş hücre (`Value::Missing`) burada düzeye çevrilmez: eksik düzeyi
/// `build_levels`'te, `missing_as_level` iken kurulur.
pub fn level_key_surumle(v: &Value, bicim_surumu: u32) -> Option<Duzey> {
    match v {
        Value::Missing => None,
        Value::Text(t) => {
            Some(isaretli_duzey_adi(t, bicim_surumu).unwrap_or_else(|| Duzey::Deger(t.clone())))
        }
        // `+ 0.0`: -0.0 → 0.0, böylece "0" ve "-0" tek düzey olur.
        Value::Number { value, .. } => Some(Duzey::Deger(format!("{}", value + 0.0))),
        Value::Bool(true) => Some(Duzey::Dogru),
        Value::Bool(false) => Some(Duzey::Yanlis),
        Value::Date(s) => Some(Duzey::Deger(format!("{}", s + 0.0))),
    }
}

/// Düzey tablosu: sıra, sıklıklar ve kişi başına atama.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LevelTable {
    /// Düzeyler; `order[0]` referans düzeydir.
    pub order: Vec<Duzey>,
    /// `counts[j]` = `order[j]` sıklığı.
    pub counts: Vec<u32>,
    /// Kişinin `order` dizini; atanmamışsa `None`.
    pub assignment: Vec<Option<u32>>,
}

/// Düzeyleri kurar: birleştirmeler, sıklığa göre sıra (eşitlikte ilk görülme),
/// `Duzey::Diger` ve `Duzey::Eksik` en sonda.
pub fn build_levels(
    keys: &[Option<Duzey>],
    merges: &[LevelMerge],
    missing_as_level: bool,
) -> Result<LevelTable, CoreError> {
    crate::config::birlestirmeleri_dogrula_adla(|m| m.ayrinti.birlestirme, merges)?;
    let mut map: HashMap<&Duzey, &Duzey> = HashMap::new();
    for m in merges {
        for f in &m.from {
            if !keys.iter().any(|k| k.as_ref() == Some(f)) {
                return Err(duzey_veride_yok(f));
            }
            map.insert(f, &m.to);
        }
    }

    // (düzey, sayaç, ilk görülme dizini); yineleme sırası yalnızca Vec'e bağlıdır.
    let mut entries: Vec<(Duzey, u32, usize)> = Vec::new();
    let mut index: HashMap<Duzey, usize> = HashMap::new();
    let mut raw: Vec<Option<usize>> = Vec::with_capacity(keys.len());
    let eksik = Duzey::Eksik;
    for (i, k) in keys.iter().enumerate() {
        let name = match k {
            Some(s) => Some(map.get(s).copied().unwrap_or(s)),
            None if missing_as_level => Some(&eksik),
            None => None,
        };
        raw.push(name.map(|n| match index.get(n) {
            Some(&e) => {
                entries[e].1 += 1;
                e
            }
            None => {
                entries.push((n.clone(), 1, i));
                index.insert(n.clone(), entries.len() - 1);
                entries.len() - 1
            }
        }));
    }

    let mut perm: Vec<usize> = (0..entries.len()).collect();
    let rank = |d: &Duzey| match d {
        Duzey::Diger => 1,
        Duzey::Eksik => 2,
        _ => 0,
    };
    perm.sort_by(|&a, &b| {
        let (ea, eb) = (&entries[a], &entries[b]);
        rank(&ea.0)
            .cmp(&rank(&eb.0))
            .then(eb.1.cmp(&ea.1))
            .then(ea.2.cmp(&eb.2))
    });
    let mut pos = vec![0u32; entries.len()];
    for (p, &e) in perm.iter().enumerate() {
        pos[e] = p as u32;
    }
    Ok(LevelTable {
        order: perm.iter().map(|&e| entries[e].0.clone()).collect(),
        counts: perm.iter().map(|&e| entries[e].1).collect(),
        assignment: raw.into_iter().map(|r| r.map(|e| pos[e])).collect(),
    })
}

/// Birleştirilecek düzey veride yok (`GecersizYapilandirma`); ayrıntı her dilde düzeyin o dildeki
/// adıyla.
pub(crate) fn duzey_veride_yok(f: &Duzey) -> CoreError {
    CoreError::GecersizYapilandirma(crate::error::Ayrinti::metinden("duzey_veride_yok", |m| {
        (m.ayrinti.duzey_veride_yok)(&f.metinle(m))
    }))
}

/// Payı %5'ten küçük düzeyleri `Duzey::Diger`e birleştirme önerisi.
/// `Duzey::Eksik` ve `Duzey::Diger` önerinin dışında kalır.
pub fn rare_suggestion(table: &LevelTable, n_rows: u32) -> Option<LevelMerge> {
    let mut rare = Vec::new();
    let mut common = 0;
    for (name, &c) in table.order.iter().zip(&table.counts) {
        if *name == Duzey::Eksik {
            continue;
        }
        if 20 * u64::from(c) < u64::from(n_rows) {
            if *name != Duzey::Diger {
                rare.push(name.clone());
            }
        } else {
            common += 1;
        }
    }
    (rare.len() >= 2 && common >= 1).then_some(LevelMerge {
        from: rare,
        to: Duzey::Diger,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cell::Cell;
    use crate::schema::interpret;

    fn k(v: &[Option<&str>]) -> Vec<Option<Duzey>> {
        v.iter().map(|x| x.map(Duzey::from)).collect()
    }

    fn d(v: &[&str]) -> Vec<Duzey> {
        v.iter().map(|x| Duzey::from(*x)).collect()
    }

    #[test]
    fn siklik_sirasi_ve_esitlikte_ilk_gorulme() {
        let t = build_levels(
            &k(&[Some("B"), Some("A"), Some("A"), Some("C"), Some("B")]),
            &[],
            false,
        )
        .unwrap();
        assert_eq!(t.order, d(&["B", "A", "C"]));
        assert_eq!(t.counts, [2, 2, 1]);
        assert_eq!(t.assignment, [Some(0), Some(1), Some(1), Some(2), Some(0)]);
    }

    #[test]
    fn diger_ve_eksik_sonda() {
        let m = [LevelMerge {
            from: vec!["C".into(), "D".into()],
            to: Duzey::Diger,
        }];
        let t = build_levels(
            &k(&[Some("C"), Some("D"), None, Some("A"), Some("C"), None, None]),
            &m,
            true,
        )
        .unwrap();
        assert_eq!(t.order, [Duzey::from("A"), Duzey::Diger, Duzey::Eksik]);
    }

    /// Verideki işaretli düzey adları o düzeye katılır (Görev 5b): sürüm 1–2'de yalnızca Türkçe,
    /// 3'te iki dil; büyük/küçük harfe duyarlı. Boş hücre düzey anahtarı almaz.
    #[test]
    fn veri_metni_isaretli_duzeye_katilir() {
        let metin = |s: &str| Value::Text(s.into());
        for surum in [1, 2, 3] {
            assert_eq!(
                level_key_surumle(&metin("Eksik"), surum),
                Some(Duzey::Eksik)
            );
            assert_eq!(
                level_key_surumle(&metin("Diğer"), surum),
                Some(Duzey::Diger)
            );
            assert_eq!(
                level_key_surumle(&metin("DOĞRU"), surum),
                Some(Duzey::Dogru)
            );
            assert_eq!(
                level_key_surumle(&metin("YANLIŞ"), surum),
                Some(Duzey::Yanlis)
            );
            assert_eq!(
                level_key_surumle(&metin("eksik"), surum),
                Some(Duzey::from("eksik"))
            );
            assert_eq!(level_key_surumle(&Value::Missing, surum), None);
            let en = |s: &str, d: Duzey| {
                let beklenen = if surum >= 3 { d } else { Duzey::from(s) };
                assert_eq!(
                    level_key_surumle(&metin(s), surum),
                    Some(beklenen),
                    "{s} {surum}"
                );
            };
            en("Missing", Duzey::Eksik);
            en("Other", Duzey::Diger);
            en("TRUE", Duzey::Dogru);
            en("FALSE", Duzey::Yanlis);
        }
        let t = build_levels(
            &[
                level_key(&metin("Eksik")),
                None,
                level_key(&metin("Diğer")),
                level_key(&metin("A")),
            ],
            &[],
            true,
        )
        .unwrap();
        assert_eq!(t.order, [Duzey::from("A"), Duzey::Diger, Duzey::Eksik]);
        assert_eq!(t.counts, [1, 1, 2]);
    }

    #[test]
    fn eksik_duzey_degilse_atama_yok() {
        let t = build_levels(&k(&[Some("A"), None]), &[], false).unwrap();
        assert_eq!(t.assignment, [Some(0), None]);
    }

    #[test]
    fn olmayan_duzey_birlestirmesi_hata() {
        let m = [LevelMerge {
            from: vec!["Z".into()],
            to: Duzey::Diger,
        }];
        assert_eq!(
            build_levels(&k(&[Some("A")]), &m, false).unwrap_err().kod(),
            "GECERSIZ_YAPILANDIRMA"
        );
    }

    #[test]
    fn bosluk_ve_sayi_bicimi_tek_duzey() {
        let anahtarlar: Vec<Option<Duzey>> = [
            Cell::String("Kadın ".into()),
            Cell::String("Kadın".into()),
            Cell::Int(3),
            Cell::Float(3.0),
            Cell::String("3".into()),
        ]
        .iter()
        .map(|c| level_key(&interpret(c)))
        .collect();
        assert_eq!(
            build_levels(&anahtarlar, &[], false).unwrap().order.len(),
            2
        );
    }

    #[test]
    fn negatif_sifir_tek_duzey() {
        let n = |v: f64| Value::Number {
            value: v,
            leading_zero: false,
        };
        assert_eq!(level_key(&n(-0.0)), Some(Duzey::from("0")));
        assert_eq!(level_key(&n(0.0)), Some(Duzey::from("0")));
        assert_eq!(level_key(&Value::Bool(true)), Some(Duzey::Dogru));
        assert_eq!(level_key(&Value::Bool(false)), Some(Duzey::Yanlis));
        assert_eq!(level_key(&Value::Missing), None);
    }

    #[test]
    fn nadir_duzey_onerisi() {
        // 40 kişi: A 20, B 17, C/D/E birer → 20·1 < 40 (C=2 olsaydı 40 < 40 yanlış olurdu).
        let mut v = vec![Some("A"); 20];
        v.extend(vec![Some("B"); 17]);
        v.extend([Some("C"), Some("D"), Some("E")]);
        let t = build_levels(&k(&v), &[], false).unwrap();
        assert_eq!(
            rare_suggestion(&t, 40),
            Some(LevelMerge {
                from: d(&["C", "D", "E"]),
                to: Duzey::Diger
            })
        );
    }

    #[test]
    fn tek_nadir_ya_da_hepsi_nadirse_oneri_yok() {
        let mut v = vec![Some("A"); 39];
        v.push(Some("B"));
        assert_eq!(
            rare_suggestion(&build_levels(&k(&v), &[], false).unwrap(), 40),
            None
        );
        let hepsi: Vec<Option<Duzey>> = (0..40)
            .map(|i| Some(Duzey::Deger(format!("D{i}"))))
            .collect();
        assert_eq!(
            rare_suggestion(&build_levels(&hepsi, &[], false).unwrap(), 40),
            None
        );
    }
}
