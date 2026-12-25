//! Değişken matrisi: sayısal sütunlar, kukla değişkenler, eksik veri yöntemleri.

use serde::{Deserialize, Serialize};

use super::levels::{Duzey, build_levels, duzey_veride_yok, level_key_surumle};
use crate::config::{
    AllocationConfig, ColumnSpec, LevelMerge, MissingMethod, OndalikAyirici, Role, Tur,
};
use crate::error::CoreError;
use crate::io::ParsedSheet;
use crate::kriter::{AZAMI_DEGISKEN, AZAMI_HUCRE};
use crate::schema::{Ayirici, OndalikCikarim, Value, interpret_with, ondalik_cikar};
use crate::uyari::Uyari;

/// Kodlanmış matrisin bir sütununun kaynağı.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum EncodedColumn {
    Numeric { source: u32 },
    MissingIndicator { source: u32 },
    Dummy { source: u32, level: Duzey },
}

/// Bir denge değişkeninin kodlama bilgisi.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VariableEncoding {
    pub source: u32,
    pub header: String,
    pub role: Role,
    /// Kategorik/tabaka: `build_levels` sırası, `levels[0]` referans; sayısalda boş.
    pub levels: Vec<Duzey>,
    /// MeanIndicator ve sütunda eksik varsa ortalama.
    pub imputed_mean: Option<f64>,
    /// Uygun havuzdaki eksik hücre sayısı (çıkarmadan önce).
    pub missing: u32,
}

/// Kodlanmış değişken matrisi.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EncodedMatrix {
    /// Uygun kişiler: `ParsedSheet::rows` dizinleri, dosya sırasıyla.
    pub persons: Vec<u32>,
    /// ExcludeRows ile çıkanlar (`ParsedSheet::rows` dizinleri).
    pub excluded: Vec<u32>,
    /// `persons` ile aynı sırada Excel satır numaraları (1'den başlar).
    pub person_rows: Vec<u32>,
    /// `excluded` ile aynı sırada Excel satır numaraları.
    pub excluded_rows: Vec<u32>,
    pub k: u32,
    /// `persons.len() × k`, satır öncelikli.
    pub data: Vec<f64>,
    pub columns: Vec<EncodedColumn>,
    pub variables: Vec<VariableEncoding>,
    pub strata_columns: Vec<u32>,
    /// Kişi başına (persons sırasıyla) her tabaka sütununun düzey dizini.
    pub strata_keys: Vec<Vec<u32>>,
}

/// Bir denge değişkeninin ham (yorumlanmış) sütunu; tüm satırlar için.
pub(crate) enum RawColumn {
    Numeric(Vec<Option<f64>>),
    Categorical(Vec<Option<Duzey>>),
}

impl RawColumn {
    pub(crate) fn is_missing(&self, row: usize) -> bool {
        match self {
            RawColumn::Numeric(v) => v[row].is_none(),
            RawColumn::Categorical(v) => v[row].is_none(),
        }
    }
}

/// Bir sütunun ondalık ayırıcısını çözer (encode ve veri özetleri ortak kullanır).
///
/// Sayısal sütunda (`rol == Numeric`) belirsizlik ve çelişki hatadır. Kategorik ve tabaka
/// sütununda hata verilmez: belirsiz metin olduğu gibi düzey metni kalır.
pub(crate) fn sutun_ayiricisi(
    sheet: &ParsedSheet,
    spec: &crate::config::ColumnSpec,
    rol: Role,
    ci: usize,
) -> Result<Option<Ayirici>, CoreError> {
    let sayisal = rol == Role::Numeric;
    match spec.ondalik_ayirici {
        OndalikAyirici::Nokta => return Ok(Some(Ayirici::Nokta)),
        OndalikAyirici::Virgul => return Ok(Some(Ayirici::Virgul)),
        OndalikAyirici::Otomatik => {}
    }
    match ondalik_cikar(sheet.rows.iter().filter_map(|r| r.cells.get(ci))) {
        OndalikCikarim::Kesin(a) => Ok(Some(a)),
        OndalikCikarim::Gereksiz if sayisal => Ok(Some(Ayirici::Nokta)),
        OndalikCikarim::Gereksiz => Ok(None),
        OndalikCikarim::Belirsiz { ornekler } if sayisal => {
            Err(CoreError::OndalikAyiriciBelirsiz {
                sutun: spec.header.clone(),
                ornekler,
            })
        }
        OndalikCikarim::Celiski { nokta, virgul } if sayisal => {
            Err(CoreError::OndalikAyiriciCeliski {
                sutun: spec.header.clone(),
                nokta,
                virgul,
            })
        }
        OndalikCikarim::Belirsiz { .. } | OndalikCikarim::Celiski { .. } => Ok(None),
    }
}

/// K ve N·K sınırları (`Kriter::kur` ile aynı); matris verisi ayrılmadan önce çağrılır.
fn sinir_denetle(n: usize, k: usize) -> Result<(), CoreError> {
    if k > AZAMI_DEGISKEN as usize {
        return Err(CoreError::DegiskenSayisiCokFazla {
            k: k.min(u32::MAX as usize) as u32,
            sinir: AZAMI_DEGISKEN,
        });
    }
    if (n as u64) * (k as u64) > AZAMI_HUCRE {
        return Err(CoreError::MatrisCokBuyuk {
            n: n.min(u32::MAX as usize) as u32,
            k: k as u32,
        });
    }
    Ok(())
}

/// Sütun yapılandırmasının sayfayla eşleşmesi (`encode` ve `kalan_kisi` ortak kullanır).
/// Kimlik tek bir `kimlik_sutunu` alanıdır; iki kimlik yapı gereği kurulamaz.
pub(crate) fn sutunlari_denetle(
    sheet: &ParsedSheet,
    columns: &[ColumnSpec],
) -> Result<(), CoreError> {
    // 1. Sütun eşleşmesi.
    if columns.len() != sheet.headers.len() {
        return Err(CoreError::SutunYapilandirmasiUyumsuz {
            ayrinti: format!(
                "sütun sayısı uyuşmuyor: yapılandırmada {}, sayfada {}",
                columns.len(),
                sheet.headers.len()
            ),
        });
    }
    for (i, (spec, header)) in columns.iter().zip(&sheet.headers).enumerate() {
        if spec.index as usize != i || &spec.header != header {
            return Err(CoreError::SutunYapilandirmasiUyumsuz {
                ayrinti: format!(
                    "{}. sütun: yapılandırmada \"{}\", dosyada \"{}\"",
                    i + 1,
                    spec.header,
                    header
                ),
            });
        }
    }
    Ok(())
}

/// Tek sütunun bütün satırlardaki ham (yorumlanmış) değerleri. `rol == Numeric` ise sayı olmayan
/// (metin, DOĞRU/YANLIŞ) hücreler eksik sayılır ve `SayiOlmayanDeger` uyarısı döner; değilse
/// değerler düzey anahtarıdır (`bicim_surumu`'nun kuralıyla, `level_key_surumle`). Dengelenen ve
/// kapalı sütunlar ortak kullanır.
pub(crate) fn ham_sutun(
    sheet: &ParsedSheet,
    spec: &ColumnSpec,
    ci: usize,
    rol: Role,
    ayirici: Option<Ayirici>,
    bicim_surumu: u32,
) -> (RawColumn, Option<Uyari>) {
    let values = sheet.rows.iter().map(|r| {
        r.cells
            .get(ci)
            .map_or(Value::Missing, |c| interpret_with(c, ayirici))
    });
    if rol != Role::Numeric {
        return (
            RawColumn::Categorical(
                values
                    .map(|v| level_key_surumle(&v, bicim_surumu))
                    .collect(),
            ),
            None,
        );
    }
    let mut bad: Vec<u32> = Vec::new();
    let mut col = Vec::with_capacity(sheet.rows.len());
    for (r, v) in values.enumerate() {
        col.push(match v {
            Value::Number { value, .. } => Some(value),
            Value::Date(s) => Some(s),
            Value::Missing => None,
            Value::Text(_) | Value::Bool(_) => {
                bad.push(sheet.rows[r].excel_row);
                None
            }
        });
    }
    let uyari = (!bad.is_empty()).then(|| Uyari::SayiOlmayanDeger {
        sutun: spec.header.clone(),
        satirlar: bad,
    });
    (RawColumn::Numeric(col), uyari)
}

/// Kapalı bir sütunun (kimlik değil, dengelenmiyor, türü sayı ya da seçenek: APA tablosuna
/// dengelenmeden giren sütun) okunuşu.
pub(crate) enum KapaliOkuma {
    /// Okunur: kodlama rolü gibi kullanılacak rol (`Numeric` ya da `Categorical`) ve ayırıcı.
    Oku { rol: Role, ayirici: Option<Ayirici> },
    /// Sayı sütununun ondalık ayırıcısı belirsiz ya da çelişkili ve seçilmemiş: APA tablosuna
    /// girmez (`KapaliSutunAtlandi`); atamayı durdurmaz.
    Atla,
}

/// Sütun kapalıysa okunuşu, değilse (kimlik, dengelenen, kullanılamaz ya da "APA tablosunda
/// göster" kapalı, spec §13) `None`.
/// Ayırıcı, dengelenen sütundaki kuralla çözülür; sayıdaki belirsizlik/çelişki burada hata değil
/// `Atla`dır.
pub(crate) fn kapali_okuma(
    sheet: &ParsedSheet,
    config: &AllocationConfig,
    spec: &ColumnSpec,
    ci: usize,
) -> Result<Option<KapaliOkuma>, CoreError> {
    if config.kodlama_rolu(spec) != Role::Unused || !spec.apa_goster {
        return Ok(None);
    }
    let rol = match spec.tur {
        Tur::Sayi => Role::Numeric,
        Tur::Secenek => Role::Categorical,
        Tur::Kullanilamaz => return Ok(None),
    };
    match sutun_ayiricisi(sheet, spec, rol, ci) {
        Ok(ayirici) => Ok(Some(KapaliOkuma::Oku { rol, ayirici })),
        Err(CoreError::OndalikAyiriciBelirsiz { .. } | CoreError::OndalikAyiriciCeliski { .. }) => {
            Ok(Some(KapaliOkuma::Atla))
        }
        Err(e) => Err(e),
    }
}

/// Sütun "kullanılan" mı: kimlik, dengelenen ya da APA tablosuna giren kapalı sütun. Veri
/// özetleri ve okuma uyarılarının özetlenmesi bu kuralı kullanır. Dönüş: kullanılıyorsa
/// değerlerin okunduğu ondalık ayırıcı.
pub(crate) fn kullanilan_sutun(
    sheet: &ParsedSheet,
    config: &AllocationConfig,
    spec: &ColumnSpec,
    ci: usize,
) -> Result<Option<Option<Ayirici>>, CoreError> {
    let rol = config.kodlama_rolu(spec);
    if rol != Role::Unused {
        return sutun_ayiricisi(sheet, spec, rol, ci).map(Some);
    }
    Ok(match kapali_okuma(sheet, config, spec, ci)? {
        Some(KapaliOkuma::Oku { ayirici, .. }) => Some(ayirici),
        Some(KapaliOkuma::Atla) | None => None,
    })
}

/// Ham sütunlar: denge sütunlarının yorumlanmış değerleri ve ilgili uyarılar.
pub(crate) struct HamSutunlar {
    pub(crate) raws: Vec<RawColumn>,
    /// Denge sütunlarının `columns` içindeki dizinleri.
    pub(crate) denge: Vec<usize>,
    pub(crate) uyarilar: Vec<Uyari>,
}

/// Kodlama rolü sayısal, kategorik ya da tabaka olan (dengelenen) sütunların ham değerlerini
/// çıkarır (ondalık ayırıcı denetimi dahil; `encode` ve `kalan_kisi` ortak kullanır).
/// `kimlik`: yapılandırmanın kimlik sütunu; `bicim_surumu`: düzey anahtarlarının kuralı
/// (`level_key_surumle`).
pub(crate) fn ham_sutunlar(
    sheet: &ParsedSheet,
    columns: &[ColumnSpec],
    kimlik: Option<u32>,
    bicim_surumu: u32,
) -> Result<HamSutunlar, CoreError> {
    let mut warnings: Vec<Uyari> = Vec::new();
    let roller: Vec<Role> = columns.iter().map(|c| c.rol(kimlik)).collect();
    let balance: Vec<usize> = roller
        .iter()
        .enumerate()
        .filter(|(_, r)| matches!(r, Role::Numeric | Role::Categorical | Role::Stratum))
        .map(|(i, _)| i)
        .collect();

    // 4. Ondalık ayırıcı (sütun sırasıyla, ilk hatalı sütun).
    let mut ayiricilar: Vec<Option<Ayirici>> = Vec::with_capacity(balance.len());
    for &ci in &balance {
        ayiricilar.push(sutun_ayiricisi(sheet, &columns[ci], roller[ci], ci)?);
    }

    // Ham sütunlar.
    let mut raws: Vec<RawColumn> = Vec::with_capacity(balance.len());
    for (b, &ci) in balance.iter().enumerate() {
        let (ham, uyari) = ham_sutun(
            sheet,
            &columns[ci],
            ci,
            roller[ci],
            ayiricilar[b],
            bicim_surumu,
        );
        warnings.extend(uyari);
        raws.push(ham);
    }

    Ok(HamSutunlar {
        raws,
        denge: balance,
        uyarilar: warnings,
    })
}

/// Kişileri ve dışarıda kalanları ayırır (`ParsedSheet::rows` dizinleri, dosya sırasıyla).
/// Yalnızca `ExcludeRows` ile eksik içeren satırlar dışarıda kalır.
pub(crate) fn kisileri_ayir(
    raws: &[RawColumn],
    n_rows: usize,
    missing: MissingMethod,
) -> (Vec<usize>, Vec<usize>) {
    let exclude = missing == MissingMethod::ExcludeRows;
    let mut persons: Vec<usize> = Vec::new();
    let mut excluded: Vec<usize> = Vec::new();
    for r in 0..n_rows {
        if exclude && raws.iter().any(|c| c.is_missing(r)) {
            excluded.push(r);
        } else {
            persons.push(r);
        }
    }
    (persons, excluded)
}

/// Kodlama: doğrulama, eksik veri işleme, kukla değişkenler; bugünkü biçim sürümünün
/// (`BICIM_SURUMU`) kuralıyla. Yeni atamalar bunu kullanır.
pub fn encode(
    sheet: &ParsedSheet,
    config: &AllocationConfig,
) -> Result<(EncodedMatrix, Vec<Uyari>), CoreError> {
    encode_surumle(sheet, config, crate::io::sonuc::BICIM_SURUMU)
}

/// `encode`, verilen `bicim_surumu`'nun düzey kuralıyla (`level_key_surumle`): eski sürüm bir
/// sonuç dosyasının atamasını yeniden üretmek için dosyanın sürümü verilir (spec §4.3).
pub fn encode_surumle(
    sheet: &ParsedSheet,
    config: &AllocationConfig,
    bicim_surumu: u32,
) -> Result<(EncodedMatrix, Vec<Uyari>), CoreError> {
    // 1-2. Sütun eşleşmesi ve kimlik.
    sutunlari_denetle(sheet, &config.columns)?;
    // 3. Etiketler ve birleştirmeler (dosyadan bağımsız denetimler).
    config.dogrula()?;

    let n_rows = sheet.rows.len();
    let HamSutunlar {
        raws,
        denge: balance,
        uyarilar: mut warnings,
    } = ham_sutunlar(sheet, &config.columns, config.kimlik_sutunu, bicim_surumu)?;

    // Eksik sayıları (çıkarmadan önce) ve dışarıda bırakma.
    let missing_counts: Vec<u32> = raws
        .iter()
        .map(|c| (0..n_rows).filter(|&r| c.is_missing(r)).count() as u32)
        .collect();
    let exclude = config.missing == MissingMethod::ExcludeRows;
    let (persons, excluded) = kisileri_ayir(&raws, n_rows, config.missing);
    if !excluded.is_empty() {
        warnings.push(Uyari::EksikNedeniyleDisarida {
            sayi: excluded.len() as u32,
        });
    }

    // Grup büyüklükleri.
    let n = persons.len();
    if config.n_t < 2 || config.n_c < 2 {
        return Err(CoreError::GrupCokKucuk {
            n_t: config.n_t,
            n_c: config.n_c,
        });
    }
    if u64::from(config.n_t) + u64::from(config.n_c) > n as u64 {
        return Err(CoreError::GrupBuyukluguAsimi {
            n_t: config.n_t,
            n_c: config.n_c,
            n: n as u32,
        });
    }

    // Sütun blokları (her değişken için, kişi sırasıyla).
    let mut columns: Vec<EncodedColumn> = Vec::new();
    let mut blocks: Vec<Vec<Vec<f64>>> = Vec::new(); // değişken → sütun → kişi
    let mut variables: Vec<VariableEncoding> = Vec::new();
    let mut strata_columns: Vec<u32> = Vec::new();
    let mut strata_keys: Vec<Vec<u32>> = vec![Vec::new(); n];

    // Çalışan K: sınırlar, sütun verisi ayrılmadan önce her değişkende denetlenir.
    let mut k_toplam: usize = 0;

    for (b, &ci) in balance.iter().enumerate() {
        let spec = &config.columns[ci];
        let source = spec.index;
        let mut var = VariableEncoding {
            source,
            header: spec.header.clone(),
            role: config.kodlama_rolu(spec),
            levels: Vec::new(),
            imputed_mean: None,
            missing: missing_counts[b],
        };
        match &raws[b] {
            RawColumn::Numeric(col) => {
                // Kaydırılmış ortalama (denge raporundaki `sayisal_ozet` ile aynı biçim ve
                // toplama sırası): m = x0 + Σ(xi − x0)/n, x0 = dosya sırasıyla ilk gözlenen
                // değer. Tek değerli sütunda m bit düzeyinde x0 olur; doldurulan sütun sabit kalır.
                let x0 = persons.iter().find_map(|&p| col[p]).unwrap_or(0.0);
                let mut fark = 0.0_f64;
                let mut cnt = 0u32;
                for &p in &persons {
                    if let Some(x) = col[p] {
                        fark += x - x0;
                        cnt += 1;
                    }
                }
                let has_missing = persons.iter().any(|&p| col[p].is_none());
                let ek = if !exclude && has_missing { 2 } else { 1 };
                k_toplam += ek;
                sinir_denetle(n, k_toplam)?;
                let mean = if cnt == 0 {
                    0.0
                } else {
                    x0 + fark / f64::from(cnt)
                };
                let mut values = Vec::with_capacity(n);
                let mut indicator = Vec::with_capacity(n);
                for &p in &persons {
                    match col[p] {
                        Some(x) => {
                            values.push(x);
                            indicator.push(0.0);
                        }
                        None => {
                            values.push(mean);
                            indicator.push(1.0);
                        }
                    }
                }
                columns.push(EncodedColumn::Numeric { source });
                let mut block = vec![values];
                if !exclude && has_missing {
                    var.imputed_mean = Some(mean);
                    columns.push(EncodedColumn::MissingIndicator { source });
                    block.push(indicator);
                }
                blocks.push(block);
            }
            RawColumn::Categorical(col) => {
                let keys: Vec<Option<Duzey>> = persons.iter().map(|&p| col[p].clone()).collect();
                // Birleştirmelerin `from` değerleri tüm satırlarda aranır; yalnızca
                // uygun kişilerde bulunanlar `build_levels`e geçirilir.
                let mut merges: Vec<LevelMerge> = Vec::with_capacity(spec.merges.len());
                for m in &spec.merges {
                    let mut from = Vec::with_capacity(m.from.len());
                    for f in &m.from {
                        if !col.iter().any(|k| k.as_ref() == Some(f)) {
                            return Err(duzey_veride_yok(f));
                        }
                        if keys.iter().any(|k| k.as_ref() == Some(f)) {
                            from.push(f.clone());
                        }
                    }
                    if !from.is_empty() {
                        merges.push(LevelMerge {
                            from,
                            to: m.to.clone(),
                        });
                    }
                }
                let table = build_levels(&keys, &merges, !exclude)?;
                k_toplam += table.order.len().saturating_sub(1);
                sinir_denetle(n, k_toplam)?;
                let mut block = Vec::new();
                for (j, level) in table.order.iter().enumerate().skip(1) {
                    columns.push(EncodedColumn::Dummy {
                        source,
                        level: level.clone(),
                    });
                    block.push(
                        table
                            .assignment
                            .iter()
                            .map(|a| if *a == Some(j as u32) { 1.0 } else { 0.0 })
                            .collect(),
                    );
                }
                if var.role == Role::Stratum {
                    strata_columns.push(source);
                    for (i, a) in table.assignment.iter().enumerate() {
                        // Eksik düzey varsa atanmıştır; ExcludeRows'ta eksik kalmaz.
                        let a = a.ok_or_else(|| {
                            CoreError::IcHata("Tabaka değeri atanmamış kişi".to_string())
                        })?;
                        strata_keys[i].push(a);
                    }
                }
                var.levels = table.order;
                blocks.push(block);
            }
        }
        variables.push(var);
    }

    let k = columns.len();
    let k_u32 =
        u32::try_from(k).map_err(|_| CoreError::IcHata("kodlama: sütun sayısı taştı".into()))?;
    let mut data = vec![0.0_f64; n * k];
    let mut c = 0;
    for block in &blocks {
        for col in block {
            for (i, x) in col.iter().enumerate() {
                data[i * k + c] = *x;
            }
            c += 1;
        }
    }

    let person_rows = persons.iter().map(|&i| sheet.rows[i].excel_row).collect();
    let excluded_rows = excluded.iter().map(|&i| sheet.rows[i].excel_row).collect();
    let u32_cevir = |v: &[usize]| -> Result<Vec<u32>, CoreError> {
        v.iter()
            .map(|&x| {
                u32::try_from(x)
                    .map_err(|_| CoreError::IcHata("kodlama: satır sayısı taştı".into()))
            })
            .collect()
    };
    let persons_u32 = u32_cevir(&persons)?;
    let excluded_u32 = u32_cevir(&excluded)?;
    Ok((
        EncodedMatrix {
            persons: persons_u32,
            excluded: excluded_u32,
            person_rows,
            excluded_rows,
            k: k_u32,
            data,
            columns,
            variables,
            strata_columns,
            strata_keys,
        },
        warnings,
    ))
}
