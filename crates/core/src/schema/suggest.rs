//! Sütun türü önerisi ve şema uyarıları.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::cell::Cell;
use crate::config::{LevelMerge, Role, Tur};
use crate::encode::{Duzey, build_levels, level_key, rare_suggestion};
use crate::error::CoreError;
use crate::io::{ParsedSheet, parse_sheet};
use crate::schema::{Ayirici, OndalikCikarim, Value, interpret_with, ondalik_cikar};
use crate::uyari::{Uyari, YinelenenDeger};

/// Bir sayfanın sütun türü önerileri.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct SheetSchema {
    pub headers: Vec<String>,
    pub n_rows: u32,
    /// Bugün kimlik önerilen sütunun `index`i (en çok bir).
    pub kimlik_onerisi: Option<u32>,
    pub columns: Vec<ColumnSchema>,
    pub warnings: Vec<Uyari>,
}

/// Tek sütunun önerisi ve özeti.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct ColumnSchema {
    pub index: u32,
    pub header: String,
    /// Önerilen tür. `Kullanilamaz`: n = 0, boş hücresiz d = 1, tarih ya da 20'den fazla
    /// farklı değer. Tek dolu değer + boş hücreler `Secenek`tir.
    /// Kimlik önerilen sütunda, kimlik olmasaydı alacağı tür.
    pub tur: Tur,
    /// Sütun kimlik olarak önerildi mi (`SheetSchema.kimlik_onerisi` ile aynı sütun).
    pub kimlik_adayi: bool,
    /// Kimlik benzeri mi (spec §13): ya en az bir dolu hücre var, bütün dolu hücreler ondalıksız,
    /// hepsi birbirinden farklı ve her biri en az 9 basamaklı (baştaki sıfır dahil); ya da önerilen
    /// tür `Secenek`, en az iki dolu hücre var ve dolu hücrelerin hepsi farklı (her seçenek tek
    /// kişiye ait: ad soyad, e-posta, telefon). Tek dolu hücre ve "tek değer + boş" sütunu
    /// ikinci koşula girmez (Görev 17).
    /// Arayüz kapalı satırda "APA tablosunda göster" kutusunu bu sütunda kapalı önerir.
    /// `kimlik_adayi`dan bağımsızdır.
    pub kimlik_benzeri: bool,
    pub missing: u32,
    pub distinct: u32,
    /// `build_levels` sırasıyla (eksik düzey hariç); sayısal önerilen sütunda boş.
    pub levels: Vec<(Duzey, u32)>,
    pub rare_merge: Option<LevelMerge>,
    /// Sütundaki sayı metinlerinin ondalık ayırıcı çıkarımı (bütün satırlar).
    pub ondalik: OndalikCikarim,
    /// Sayı gibi okunmayan (metin ya da DOĞRU/YANLIŞ) dolu hücrelerin sayısı; sütun sayısal
    /// olsaydı `encode`un okuyacağı gibi. Boş ve Excel hata hücreleri sayılmaz. Ondalık ayırıcı
    /// `Belirsiz` ise iki seçimde de sayı olmayanlar (örn. "bilinmiyor"); `Celiski` ise 0
    /// (`encode` bu sütunu zaten reddeder).
    pub sayi_olmayan_sayisi: u32,
    /// Bunların ilk `SAYI_OLMAYAN_SATIR_SINIRI` kadarının Excel satırı (1 tabanlı, dosya sırasıyla;
    /// `SayiOlmayanDeger.satirlar`ın öneki).
    pub sayi_olmayan_satirlar: Vec<u32>,
    /// Sayı olmayan ilk değerin kırpılmış metni (en çok 30 karakter; uzunsa sonuna "…").
    pub sayi_olmayan_ornek: Option<String>,
    /// Sayı olmayan bütün değerler aynı metin mi (cümlede tek örnek verilebilir mi).
    pub sayi_olmayan_tek_deger: bool,
}

const KIMLIK_SOZCUKLERI: [&str; 5] = ["kimlik", "id", "no", "numara", "sicil"];

fn baslik_kimlik_mi(baslik: &str) -> bool {
    // 'İ' küçültülünce birleştirici nokta (U+0307) kalmasın; 'I' → 'i' (ID eşleşir).
    let kucuk = baslik.replace('İ', "i").to_lowercase();
    kucuk
        .split(|c: char| !c.is_alphanumeric())
        .any(|w| KIMLIK_SOZCUKLERI.contains(&w))
}

/// Kimlik hücresinin kırpılmış ham metni; boşsa `None`.
fn kimlik_metni(c: &Cell) -> Option<String> {
    let m = match c {
        Cell::Empty | Cell::Error(_) => return None,
        Cell::String(s) | Cell::DateTimeIso(s) | Cell::DurationIso(s) => s.trim().to_string(),
        Cell::Float(f) | Cell::DateTime(f) => (f + 0.0).to_string(),
        Cell::Int(i) => i.to_string(),
        // Kimlik karşılaştırması içindir; arayüz dilinden bağımsız tek metin (parse.rs ile aynı).
        Cell::Bool(true) => crate::metin::TR.deger.dogru.to_string(),
        Cell::Bool(false) => crate::metin::TR.deger.yanlis.to_string(),
    };
    (!m.is_empty()).then_some(m)
}

/// Kimlik benzeri sütunun en az basamak sayısı (spec §13).
pub const KIMLIK_BENZERI_BASAMAK: usize = 9;

/// Hücrenin ondalıksız, işaretsiz sayı olarak basamakları (baştaki sıfırlar dahil); değilse `None`.
/// Metin hücresi kırpılır ve yalnızca rakamlardan oluşmalıdır (boşluk, artı, ayırıcı yok).
fn basamaklar(c: &Cell) -> Option<String> {
    match c {
        Cell::Int(i) if *i >= 0 => Some(i.to_string()),
        // 1e15'ten büyük Excel sayıları tam sayı olarak güvenilir değildir.
        Cell::Float(f) if f.is_finite() && f.fract() == 0.0 && *f >= 0.0 && *f < 1e15 => {
            Some(format!("{f:.0}"))
        }
        Cell::String(s) => {
            let t = s.trim();
            (!t.is_empty() && t.bytes().all(|b| b.is_ascii_digit())).then(|| t.to_string())
        }
        _ => None,
    }
}

/// Spec §13 kuralı: boş ve Excel hata hücreleri sayılmaz.
fn kimlik_benzeri_mi(sheet: &ParsedSheet, j: usize) -> bool {
    let mut gorulen = std::collections::HashSet::new();
    for r in &sheet.rows {
        let c = match r.cells.get(j) {
            None | Some(Cell::Empty | Cell::Error(_)) => continue,
            Some(Cell::String(s)) if s.trim().is_empty() => continue,
            Some(c) => c,
        };
        let Some(b) = basamaklar(c) else {
            return false;
        };
        if b.len() < KIMLIK_BENZERI_BASAMAK || !gorulen.insert(b) {
            return false;
        }
    }
    !gorulen.is_empty()
}

/// Ekranda gösterilecek en çok satır sayısı (`SayiOlmayanDeger` metnindeki liste uzunluğu).
pub const SAYI_OLMAYAN_SATIR_SINIRI: usize = 10;
const ORNEK_UZUNLUGU: usize = 30;

/// Bu sayıdan fazla farklı değeri olan metin sütunu seçenek önerilmez ("çok seçenek"). Arayüzdeki
/// aynı adlı sabit bununla eşit tutulur (web/src/model/sonuc.ts; birim testi denetler).
pub const COK_SECENEK_ESIGI: u32 = 20;

#[derive(Default)]
struct SayiOlmayan {
    sayisi: u32,
    satirlar: Vec<u32>,
    ornek: Option<String>,
    tek_deger: bool,
}

/// Sütunun sayı gibi okunmayan dolu hücreleri. `okunan`, `encode`un kullanacağı ayırıcıyla
/// (`Belirsiz` için `Nokta`) yorumlanmış değerlerdir; `suggest` bunları zaten üretir.
fn sayi_olmayanlar(
    sheet: &ParsedSheet,
    j: usize,
    ondalik: &OndalikCikarim,
    okunan: &[Value],
) -> SayiOlmayan {
    let mut o = SayiOlmayan {
        tek_deger: true,
        ..Default::default()
    };
    let mut ilk: Option<String> = None;
    if matches!(ondalik, OndalikCikarim::Celiski { .. }) {
        return o;
    }
    for (r, v) in sheet.rows.iter().zip(okunan) {
        if !matches!(v, Value::Text(_) | Value::Bool(_)) {
            continue;
        }
        let Some(c) = r.cells.get(j) else { continue };
        // `Belirsiz`: Nokta'da sayı olmayan, Virgül'de sayı olabilir mi diye de bakılır.
        if matches!(ondalik, OndalikCikarim::Belirsiz { .. })
            && !matches!(
                interpret_with(c, Some(Ayirici::Virgul)),
                Value::Text(_) | Value::Bool(_)
            )
        {
            continue;
        }
        o.sayisi += 1;
        if o.satirlar.len() < SAYI_OLMAYAN_SATIR_SINIRI {
            o.satirlar.push(r.excel_row);
        }
        let metin = kimlik_metni(c);
        match &ilk {
            None => ilk = metin,
            Some(i) if o.tek_deger && Some(i) != metin.as_ref() => o.tek_deger = false,
            _ => {}
        }
    }
    o.ornek = ilk.map(|t| {
        if t.chars().count() > ORNEK_UZUNLUGU {
            let k: String = t.chars().take(ORNEK_UZUNLUGU).collect();
            format!("{k}…")
        } else {
            t
        }
    });
    o
}

/// Dosyayı okur ve sütun türlerini önerir.
pub fn analyze_sheet(bytes: &[u8], sheet: &str, header_row: u32) -> Result<SheetSchema, CoreError> {
    Ok(suggest(&parse_sheet(bytes, sheet, header_row)?))
}

/// Ayrıştırılmış sayfadan sütun türü önerir.
pub fn suggest(sheet: &ParsedSheet) -> SheetSchema {
    let n_rows = sheet.rows.len() as u32;
    let mut warnings = sheet.warnings.clone();
    let mut columns = Vec::with_capacity(sheet.headers.len());
    let mut id_verildi = false;

    for (j, header) in sheet.headers.iter().enumerate() {
        let ondalik = ondalik_cikar(sheet.rows.iter().filter_map(|r| r.cells.get(j)));
        // Kategorik sütunda `encode`un kullanacağı ayırıcı: düzeyler, nadir birleştirme,
        // farklı değer sayısı ve kimlik denetimi buna göre hesaplanır.
        let ayirici = match &ondalik {
            OndalikCikarim::Kesin(a) => Some(*a),
            _ => None,
        };
        // Belirsiz için `Nokta` yalnızca sayısal kuralı (kural 3) içindir: iki yorum da sayıdır.
        let sayisal_ayirici = match &ondalik {
            OndalikCikarim::Belirsiz { .. } => Some(Ayirici::Nokta),
            _ => ayirici,
        };
        let yorumla = |a: Option<Ayirici>| -> Vec<Value> {
            sheet
                .rows
                .iter()
                .map(|r| {
                    r.cells
                        .get(j)
                        .map_or(Value::Missing, |c| interpret_with(c, a))
                })
                .collect()
        };
        let values = yorumla(ayirici);
        let sayisal_values = yorumla(sayisal_ayirici);
        let sayisal_d = sayisal_values
            .iter()
            .filter_map(level_key)
            .collect::<std::collections::HashSet<_>>()
            .len() as u32;
        let keys: Vec<Option<Duzey>> = values.iter().map(level_key).collect();
        let n = keys.iter().flatten().count() as u32;
        let missing = n_rows - n;
        let mut seen: HashMap<&Duzey, ()> = HashMap::new();
        for k in keys.iter().flatten() {
            seen.insert(k, ());
        }
        let d = seen.len() as u32;

        let role;
        let mut rare_merge = None;
        let sutun = header.clone();
        let hepsi_sayi = sayisal_values
            .iter()
            .filter(|v| !matches!(v, Value::Missing))
            .all(|v| matches!(v, Value::Number { .. }));
        let id_turu = values.iter().all(|v| match v {
            Value::Missing | Value::Text(_) => true,
            Value::Number { value, .. } => value.is_finite() && value.fract() == 0.0,
            _ => false,
        });
        let id_adayi = id_turu && (baslik_kimlik_mi(header) || (j == 0 && d == n));
        let sayisal_kural = hepsi_sayi
            && !sayisal_values.iter().any(|v| {
                matches!(
                    v,
                    Value::Number {
                        leading_zero: true,
                        ..
                    }
                )
            })
            && sayisal_d > 10.min(n / 2);
        let tarih_var = values.iter().any(|v| matches!(v, Value::Date(_)));
        // Kimlik olmasaydı sütunun alacağı tür (kimlik dalından sonraki kurallar). Tek dolu değer
        // + boş hücreler herkeste aynı sayılmaz: seçenektir ("Eksik" ayrı seçenek olur; kapalıyken
        // APA tablosuna girer). Kodlama rolü (`Unused`) değişmez; "herkeste aynı" (`SabitSutun`)
        // uyarısı yalnızca boş hücresiz tek değerli sütunda verilir (Görev 17).
        let kimliksiz_tur = if n == 0 || (d == 1 && missing == 0) {
            Tur::Kullanilamaz
        } else if d == 1 {
            Tur::Secenek
        } else if sayisal_kural {
            Tur::Sayi
        } else if tarih_var || d > 20 {
            Tur::Kullanilamaz
        } else {
            Tur::Secenek
        };

        if n == 0 {
            role = Role::Unused;
            warnings.push(Uyari::BosSutun { sutun });
        } else if d == 1 {
            role = Role::Unused;
            if missing == 0 {
                warnings.push(Uyari::SabitSutun { sutun });
            }
        } else if !id_verildi && id_adayi {
            id_verildi = true;
            role = Role::Id;
            // Yinelenen kimlik: düzey anahtarı değil, kırpılmış ham metin ("012" ≠ "12").
            let ham: Vec<Option<String>> = sheet
                .rows
                .iter()
                .zip(&values)
                .map(|(r, v)| match v {
                    Value::Missing => None,
                    _ => r.cells.get(j).and_then(kimlik_metni),
                })
                .collect();
            {
                let mut sirali: Vec<(&str, Vec<u32>)> = Vec::new();
                let mut idx: HashMap<&str, usize> = HashMap::new();
                for (row, k) in sheet.rows.iter().zip(&ham) {
                    if let Some(k) = k {
                        let e = *idx.entry(k.as_str()).or_insert_with(|| {
                            sirali.push((k.as_str(), Vec::new()));
                            sirali.len() - 1
                        });
                        sirali[e].1.push(row.excel_row);
                    }
                }
                let degerler: Vec<YinelenenDeger> = sirali
                    .into_iter()
                    .filter(|(_, s)| s.len() > 1)
                    .map(|(k, s)| YinelenenDeger {
                        deger: k.to_string(),
                        satirlar: s,
                    })
                    .collect();
                if !degerler.is_empty() {
                    warnings.push(Uyari::YinelenenKimlik { sutun, degerler });
                }
            }
        } else if sayisal_kural {
            role = Role::Numeric;
        } else if tarih_var {
            role = Role::Unused;
        } else if d <= COK_SECENEK_ESIGI {
            role = Role::Categorical;
        } else {
            role = Role::Unused;
            if values.iter().any(|v| matches!(v, Value::Text(_))) && d < n {
                warnings.push(Uyari::CokDuzeyli {
                    sutun,
                    duzey_sayisi: d,
                });
            }
        }

        let mut levels = Vec::new();
        if role != Role::Numeric
            && n > 0
            && let Ok(t) = build_levels(&keys, &[], false)
        {
            if role == Role::Categorical {
                rare_merge = rare_suggestion(&t, n_rows);
                if let Some(m) = &rare_merge {
                    warnings.push(Uyari::NadirDuzey {
                        sutun: header.clone(),
                        duzeyler: m.from.clone(),
                    });
                }
            }
            levels = t.order.into_iter().zip(t.counts).collect();
        }

        let okunan = if matches!(ondalik, OndalikCikarim::Belirsiz { .. }) {
            &sayisal_values
        } else {
            &values
        };
        let so = sayi_olmayanlar(sheet, j, &ondalik, okunan);

        columns.push(ColumnSchema {
            index: j as u32,
            header: header.clone(),
            tur: kimliksiz_tur,
            kimlik_adayi: role == Role::Id,
            kimlik_benzeri: kimlik_benzeri_mi(sheet, j)
                || (kimliksiz_tur == Tur::Secenek && d >= 2 && d == n),
            missing,
            distinct: d,
            levels,
            rare_merge,
            ondalik,
            sayi_olmayan_sayisi: so.sayisi,
            sayi_olmayan_satirlar: so.satirlar,
            sayi_olmayan_ornek: so.ornek,
            sayi_olmayan_tek_deger: so.tek_deger,
        });
    }

    let kimlik_onerisi = columns.iter().find(|c| c.kimlik_adayi).map(|c| c.index);
    SheetSchema {
        headers: sheet.headers.clone(),
        n_rows,
        kimlik_onerisi,
        columns,
        warnings,
    }
}
