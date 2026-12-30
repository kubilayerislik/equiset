//! Şablonun bir dosyanın şemasıyla eşleştirilmesi.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{Sablon, SablonSutunu};
use crate::schema::{ColumnSchema, OndalikCikarim, SheetSchema};
use crate::{AcceptanceProb, Alfa, Duzey, LevelMerge, MissingMethod, OndalikAyirici, Tur};

/// Bir dosya sütununun şablonla eşleşme durumu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum EslesmeDurumu {
    /// Şablonda var; ayarları uygulandı.
    Eslesen,
    /// Şablonda var, ama şablondaki tür dosyadaki veriyle çelişiyor olabilir.
    GozdenGecir,
    /// Şablonda yok; dosyanın önerisi kullanıldı.
    Yeni,
}

/// Bir dosya sütunu için önerilen ayarlar (yapılandırmanın doğrulama kurallarına uyar).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct EslesenSutun {
    pub index: u32,
    pub baslik: String,
    pub durum: EslesmeDurumu,
    pub tur: Tur,
    pub dengelensin: bool,
    pub esit_dagit: bool,
    pub birlestirmeler: Vec<LevelMerge>,
    pub ondalik_ayirici: OndalikAyirici,
    /// "APA tablosunda göster": şablondaki seçim (eski şablonlarda `true`); şablonda olmayan
    /// sütunda dosyanın önerisi (kimlik benzeri sütunda `false`, spec §13); kimlikte `true`.
    pub apa_goster: bool,
}

/// Şablon birleştirmelerinde geçip dosyanın sütununda bulunmayan düzeyler.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct BulunamayanDuzey {
    pub sutun: String,
    pub duzeyler: Vec<Duzey>,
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
    /// `true`: yeni sütunun kimlik önerisi geri çekildi (kimlik şablonunkidir, yeni sütun
    /// kapalı); `false`: şablonun kimliği dosyada yok, öneri korundu.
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
    /// Kişileri tanıtan dosya sütununun `index`'i ya da yok (en çok bir).
    pub kimlik_sutunu: Option<u32>,
    pub p_a: AcceptanceProb,
    /// Şablonun son kullanılan α'sı.
    pub alfa: Alfa,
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

    // Şablonun kimlik sütununun şablon sırası.
    let sablon_kimligi = s
        .kimlik_sutunu
        .as_deref()
        .and_then(|k| sira.get(k.trim()).copied());

    let mut kullanilan = vec![false; s.sutunlar.len()];
    let mut bulunamayan: Vec<(usize, BulunamayanDuzey)> = Vec::new();
    let mut sutunlar = Vec::with_capacity(sema.columns.len());
    // Şablonun kimliğiyle eşleşen ilk dosya sütunu.
    let mut eslesen_kimlik: Option<u32> = None;

    for (i, cs) in sema.columns.iter().enumerate() {
        let baslik = sema.headers.get(i).unwrap_or(&cs.header);
        match sira.get(baslik.trim()) {
            Some(&k) => {
                kullanilan[k] = true;
                let kimlik = sablon_kimligi == Some(k) && eslesen_kimlik.is_none();
                if kimlik {
                    eslesen_kimlik = Some(cs.index);
                }
                let (sutun, eksik) = eslesen(cs, baslik, &s.sutunlar[k], kimlik);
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
            // Şablonda yok: dosyanın önerisi. Kimlik önerilen, kimlik benzeri (spec §13),
            // kullanılamaz ve tek değerli (tek dolu değer + boş hücreler) sütun kapalı; arayüzün
            // şablonsuz varsayılanıyla aynı.
            None => sutunlar.push(EslesenSutun {
                index: cs.index,
                baslik: baslik.clone(),
                durum: EslesmeDurumu::Yeni,
                tur: cs.tur,
                dengelensin: !cs.kimlik_adayi
                    && !cs.kimlik_benzeri
                    && cs.tur != Tur::Kullanilamaz
                    && cs.distinct > 1,
                esit_dagit: false,
                birlestirmeler: cs.rare_merge.iter().cloned().collect(),
                ondalik_ayirici: OndalikAyirici::Otomatik,
                apa_goster: !cs.kimlik_benzeri,
            }),
        }
    }
    // Kimlik çakışması: şablonun kimliği ile dosyanın yeni sütununun kimlik önerisi.
    let (kimlik_sutunu, kimlik_cakismasi) = kimlik_coz(s, sema, eslesen_kimlik, &mut sutunlar);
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
        kimlik_sutunu,
        p_a: s.p_a,
        alfa: s.alfa,
        eksik: s.eksik,
        grup_etiketleri: s.grup_etiketleri.clone(),
    }
}

/// Eşleşen sütunun türü, dengeleme alanları ve durumu (spec §4.2, tür anlaşmazlıkları):
/// - kimlik: tür dosyadan, kapalı (kimliğin türü hesaba girmez);
/// - şablonda tür bilinmiyor ya da `kullanilamaz`: tür dosyadan önerilir, kapalı;
/// - şablonda `sayi`/`secenek`, dosya `kullanilamaz`: `kullanilamaz`, kapalı, gözden geçir;
/// - şablonda `sayi`, dosya sayı bulmuyor (ya da kimlik öneriyor): şablonunki, gözden geçir;
/// - diğer: şablonunki.
fn tur_coz(cs: &ColumnSchema, sc: &SablonSutunu, kimlik: bool) -> (Tur, bool, bool, EslesmeDurumu) {
    use EslesmeDurumu::{Eslesen, GozdenGecir};
    if kimlik {
        return (cs.tur, false, false, Eslesen);
    }
    match sc.tur {
        None | Some(Tur::Kullanilamaz) => (cs.tur, false, false, Eslesen),
        Some(_) if cs.tur == Tur::Kullanilamaz => (Tur::Kullanilamaz, false, false, GozdenGecir),
        Some(Tur::Sayi) if cs.kimlik_adayi || cs.tur != Tur::Sayi => {
            (Tur::Sayi, sc.dengelensin, sc.esit_dagit, GozdenGecir)
        }
        Some(t) => (t, sc.dengelensin, sc.esit_dagit, Eslesen),
    }
}

/// Eşleşen sütunun ayarları ve dosyada bulunmayan birleştirme düzeyleri.
/// `kimlik`: sütun şablonun kimlik sütunuyla eşleşti.
fn eslesen(
    cs: &ColumnSchema,
    baslik: &str,
    sc: &SablonSutunu,
    kimlik: bool,
) -> (EslesenSutun, Vec<Duzey>) {
    let (tur, dengelensin, esit_dagit, durum) = tur_coz(cs, sc, kimlik);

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
            tur,
            dengelensin,
            esit_dagit,
            birlestirmeler,
            ondalik_ayirici,
            apa_goster: kimlik || sc.apa_goster,
        },
        eksik,
    )
}

/// Eşleşmenin kimlik sütunu ve kimlik çakışması. Dosyanın kimlik önerisi şablonda olmayan (yeni)
/// bir sütundaysa:
/// - şablonda kimlik yoksa öneri kimlik olur;
/// - şablonun kimliği dosyada eşleştiyse öneri geri çekilir, kimlik şablonunkidir;
/// - şablonun kimliği dosyada yoksa öneri korunur.
///
/// Son iki durumda çakışma kaydedilir ve yeni sütun `GozdenGecir` olur. Yeni sütun her durumda
/// kapalıdır; sonuçta en çok bir kimlik vardır.
fn kimlik_coz(
    s: &Sablon,
    sema: &SheetSchema,
    eslesen_kimlik: Option<u32>,
    sutunlar: &mut [EslesenSutun],
) -> (Option<u32>, Option<KimlikCakismasi>) {
    let yeni = sema.kimlik_onerisi.and_then(|i| {
        sutunlar
            .iter_mut()
            .find(|c| c.index == i && c.durum == EslesmeDurumu::Yeni)
    });
    let Some(sablondaki) = &s.kimlik_sutunu else {
        return (yeni.map(|c| c.index), None);
    };
    let Some(yeni) = yeni else {
        return (eslesen_kimlik, None);
    };
    yeni.durum = EslesmeDurumu::GozdenGecir;
    let sablondaki = s
        .sutunlar
        .iter()
        .find(|c| c.baslik.trim() == sablondaki.trim())
        .map_or_else(|| sablondaki.clone(), |c| c.baslik.clone());
    (
        eslesen_kimlik.or(Some(yeni.index)),
        Some(KimlikCakismasi {
            sablondaki,
            yeni: yeni.baslik.clone(),
            geri_cekildi: eslesen_kimlik.is_some(),
        }),
    )
}
