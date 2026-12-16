//! Şablonun bir dosyanın şemasıyla eşleştirilmesi.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{Sablon, SablonSutunu};
use crate::schema::{ColumnSchema, OndalikCikarim, SheetSchema};
use crate::{AcceptanceProb, LevelMerge, MissingMethod, OndalikAyirici, Role, Tur};

/// Bir dosya sütununun şablonla eşleşme durumu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum EslesmeDurumu {
    /// Şablonda var; ayarları uygulandı.
    Eslesen,
    /// Şablonda var, ama şablondaki rol dosyadaki veriyle çelişiyor olabilir.
    GozdenGecir,
    /// Şablonda yok; dosyanın önerisi kullanıldı.
    Yeni,
}

/// Bir dosya sütunu için önerilen ayarlar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct EslesenSutun {
    pub index: u32,
    pub baslik: String,
    pub durum: EslesmeDurumu,
    pub rol: Role,
    pub birlestirmeler: Vec<LevelMerge>,
    pub ondalik_ayirici: OndalikAyirici,
}

/// Şablon birleştirmelerinde geçip dosyanın sütununda bulunmayan düzeyler.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct BulunamayanDuzey {
    pub sutun: String,
    pub duzeyler: Vec<String>,
}

/// Şablondaki kimlik sütunu ile dosyada yeni önerilen kimlik sütunu arasındaki çakışma.
/// Eşleştirme asla iki kimlik üretmez; çakışma burada kaydedilir, kullanıcı gözden geçirir.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct KimlikCakismasi {
    /// Şablondaki kimlik sütununun başlığı.
    pub sablondaki: String,
    /// Dosyada kimlik olarak önerilen yeni sütunun başlığı.
    pub yeni: String,
    /// `true`: yeni sütunun kimlik önerisi geri çekildi (rol `Unused`);
    /// `false`: şablonun kimliği dosyada yok, öneri korundu.
    pub geri_cekildi: bool,
}

/// Şablonun dosyaya uygulanmış hali.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct SablonEslesmesi {
    /// Dosyanın sütun sırasıyla; her dosya sütunu bir kez.
    pub sutunlar: Vec<EslesenSutun>,
    /// Şablonda olup dosyada olmayan başlıklar, şablon sırasıyla.
    pub dosyada_olmayan: Vec<String>,
    /// Sütun başına bir kayıt, şablon sırasıyla.
    pub bulunamayan_duzeyler: Vec<BulunamayanDuzey>,
    /// Şablonun kimlik sütunu ile dosyada yeni önerilen kimlik sütunu çakışıyorsa kaydı.
    pub kimlik_cakismasi: Option<KimlikCakismasi>,
    pub p_a: AcceptanceProb,
    pub eksik: MissingMethod,
    pub grup_etiketleri: (String, String),
}

/// Şablonu dosyanın şemasıyla eşleştirir. Başlıklar kırpılıp birebir karşılaştırılır
/// (harf dönüşümü yok).
pub fn sablon_eslestir(s: &Sablon, sema: &SheetSchema) -> SablonEslesmesi {
    // Kırpılmış başlık → şablon sırası (şablon başlıkları kırpılmış hâliyle tekildir).
    let mut sira: BTreeMap<&str, usize> = BTreeMap::new();
    for (i, c) in s.sutunlar.iter().enumerate() {
        sira.entry(c.baslik.trim()).or_insert(i);
    }

    let mut kullanilan = vec![false; s.sutunlar.len()];
    let mut bulunamayan: Vec<(usize, BulunamayanDuzey)> = Vec::new();
    let mut sutunlar = Vec::with_capacity(sema.columns.len());

    for (i, cs) in sema.columns.iter().enumerate() {
        let baslik = sema.headers.get(i).unwrap_or(&cs.header);
        match sira.get(baslik.trim()) {
            Some(&k) => {
                kullanilan[k] = true;
                let (sutun, eksik) = eslesen(cs, baslik, &s.sutunlar[k]);
                if !eksik.is_empty() {
                    bulunamayan.push((
                        k,
                        BulunamayanDuzey {
                            sutun: baslik.clone(),
                            duzeyler: eksik,
                        },
                    ));
                }
                sutunlar.push(sutun);
            }
            None => sutunlar.push(EslesenSutun {
                index: cs.index,
                baslik: baslik.clone(),
                durum: EslesmeDurumu::Yeni,
                rol: onerilen_rol(cs),
                birlestirmeler: cs.rare_merge.iter().cloned().collect(),
                ondalik_ayirici: OndalikAyirici::Otomatik,
            }),
        }
    }
    // Kimlik çakışması: şablonun kimliği ile dosyanın yeni sütununun kimlik önerisi.
    let kimlik_cakismasi = kimlik_cakismasi_coz(s, &kullanilan, &mut sutunlar);
    // Kararlı sıralama: aynı şablon sütunu birden çok dosya sütununa denk gelirse dosya sırası korunur.
    bulunamayan.sort_by_key(|(k, _)| *k);

    SablonEslesmesi {
        sutunlar,
        dosyada_olmayan: s
            .sutunlar
            .iter()
            .zip(&kullanilan)
            .filter(|(_, k)| !**k)
            .map(|(c, _)| c.baslik.clone())
            .collect(),
        bulunamayan_duzeyler: bulunamayan.into_iter().map(|(_, b)| b).collect(),
        kimlik_cakismasi,
        p_a: s.p_a,
        eksik: s.eksik,
        grup_etiketleri: s.grup_etiketleri.clone(),
    }
}

/// Şablon (v0.3.0 biçimi) için önerinin eski rol karşılığı; Görev 4'te şablon yeniden yazılır.
fn onerilen_rol(cs: &ColumnSchema) -> Role {
    if cs.kimlik_adayi {
        return Role::Id;
    }
    match cs.tur {
        Tur::Sayi => Role::Numeric,
        Tur::Secenek => Role::Categorical,
        Tur::Kullanilamaz => Role::Unused,
    }
}

/// Eşleşen sütunun ayarları ve dosyada bulunmayan birleştirme düzeyleri.
fn eslesen(cs: &ColumnSchema, baslik: &str, sc: &SablonSutunu) -> (EslesenSutun, Vec<String>) {
    let durum = if sc.rol == Role::Numeric && onerilen_rol(cs) != Role::Numeric {
        EslesmeDurumu::GozdenGecir
    } else {
        EslesmeDurumu::Eslesen
    };

    let mut eksik = Vec::new();
    let birlestirmeler = if cs.levels.is_empty() {
        sc.birlestirmeler.clone()
    } else {
        sc.birlestirmeler
            .iter()
            .filter_map(|m| {
                let mut from = Vec::with_capacity(m.from.len());
                for f in &m.from {
                    if cs.levels.iter().any(|(d, _)| d == f) {
                        from.push(f.clone());
                    } else {
                        eksik.push(f.clone());
                    }
                }
                (!from.is_empty()).then(|| LevelMerge {
                    from,
                    to: m.to.clone(),
                })
            })
            .collect()
    };

    let ondalik_ayirici = match cs.ondalik {
        OndalikCikarim::Belirsiz { .. } => sc.ondalik_ayirici,
        _ => OndalikAyirici::Otomatik,
    };

    (
        EslesenSutun {
            index: cs.index,
            baslik: baslik.to_string(),
            durum,
            rol: sc.rol,
            birlestirmeler,
            ondalik_ayirici,
        },
        eksik,
    )
}

/// Şablonda kimlik sütunu varsa ve dosyada yeni bir sütun kimlik önerildiyse çakışmayı kaydeder;
/// sonuçta en fazla bir kimlik kalır. Çakışan yeni sütunun durumu `GozdenGecir` olur.
fn kimlik_cakismasi_coz(
    s: &Sablon,
    kullanilan: &[bool],
    sutunlar: &mut [EslesenSutun],
) -> Option<KimlikCakismasi> {
    let (k, sablondaki) = s
        .sutunlar
        .iter()
        .enumerate()
        .find(|(_, c)| c.rol == Role::Id)
        .map(|(k, c)| (k, c.baslik.clone()))?;
    let eslesti = kullanilan[k];
    let mut yeni: Option<String> = None;
    for c in sutunlar
        .iter_mut()
        .filter(|c| c.durum == EslesmeDurumu::Yeni && c.rol == Role::Id)
    {
        c.durum = EslesmeDurumu::GozdenGecir;
        if yeni.is_none() {
            yeni = Some(c.baslik.clone());
            if !eslesti {
                continue;
            }
        }
        // Şablonun kimliği eşleşti ya da bu zaten ikinci öneri: tek kimlik kuralı.
        c.rol = Role::Unused;
    }
    yeni.map(|yeni| KimlikCakismasi {
        sablondaki,
        yeni,
        geri_cekildi: eslesti,
    })
}
