//! Sonuç çalışma kitabı: Atama, Denge raporu, Parametreler, APA Tablo ve APA Table sayfaları.

use crate::apa::{APA_SUTUN_SAYISI, ApaBicimi, ApaTablosu, Hucre, Parca, apa_tablosu};
use crate::balance::{Ozet, TestTuru};
use crate::encode::{Duzey, EncodedColumn};
use crate::io::sayfa::SayfaGorevi;
use crate::kriter::Grup;
use crate::metin::{Dil, ExcelMetinleri, TR};
use crate::rerand::AllocationResult;
use crate::schema::iso_to_serial;
use crate::sonlu_denetle_yapili;
use crate::{Cell, CoreError, VERSION, tohum_metni};
use rust_xlsxwriter::{
    DocProperties, ExcelDateTime, Format, FormatAlign, FormatBorder, FormatScript, Workbook,
    Worksheet, XlsxError,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Türkçe dosyanın sayfa adları (`TR.sayfa`); dosya kendi dilindeki adlarla yazılır
/// (`SayfaGorevi::varsayilan_ad`).
pub const SAYFA_ATAMA: &str = TR.sayfa.atama;
/// Atama sayfasına eklenen sütunların Türkçe dosyadaki adları (metin kümesi: `ExcelMetinleri`;
/// İngilizce dosyada `EN.excel`).
pub const SUTUN_SATIR_NO: &str = TR.excel.satir_no;
pub const SUTUN_GRUP: &str = TR.excel.grup;
pub const SUTUN_TABAKA: &str = TR.excel.tabaka;
pub const SUTUN_NEDEN: &str = TR.excel.neden;
/// Türkçe dosyadaki atanmama nedeni (metin kümesi: `DegerMetinleri::eksik_veri`).
pub const NEDEN_EKSIK: &str = TR.deger.eksik_veri;
/// Türkçe dosyadaki atanmama nedeni (`DegerMetinleri::secilmedi`).
pub const NEDEN_SECILMEDI: &str = TR.deger.secilmedi;
/// Türkçe dosyadaki atanmayanların Grup hücresi (`DegerMetinleri::atanmadi`).
pub const GRUP_ATANMADI: &str = TR.deger.atanmadi;
pub const SAYFA_DENGE: &str = TR.sayfa.denge;
pub const SAYFA_PARAMETRELER: &str = TR.sayfa.parametreler;
/// APA 7 tablosu, Türkçe (ondalık virgül); adı her dilde aynı.
pub const SAYFA_APA_TR: &str = TR.sayfa.apa_tr;
/// APA 7 tablosu, İngilizce (ondalık nokta); adı her dilde aynı.
pub const SAYFA_APA_EN: &str = TR.sayfa.apa_en;
/// Sonuç dosyası biçim sürümü (Parametreler: `bicim_surumu`).
/// 2 (v0.3.1): sütunda `role` yerine `tur`/`dengelensin`/`esit_dagit`; `kimlik_sutunu`, `alfa`.
/// 3 (v0.4.0): `config.dil`, `sayfalar` (görev → sayfa adı), işaretli düzeyler (`Duzey`) ve
/// yapılı tabaka etiketleri (`TabakaEtiketi`).
pub const BICIM_SURUMU: u32 = 3;
/// Bir JSON hücresinin en çok UTF-16 birimi; Excel sınırı 32.767 birimdir.
pub const JSON_HUCRE_SINIRI: usize = 30_000;
const YOK: &str = "—";

/// Tarih hücrelerinin sayı biçimi.
const TARIH_BICIMI: &str = "yyyy-mm-dd hh:mm:ss";

/// Atama sayfasına eklenen dört sütunun gerçek (çakışmasız) adları.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AtamaSutunlari {
    pub satir_no: String,
    pub grup: String,
    pub tabaka: String,
    pub neden: String,
}

/// Ek sütun adlarını dosyanın dilinde, girdi başlıklarına göre çakışmasız hesaplar:
/// `"<ad>"`, çakışırsa `"<ad> (atama)"`, `"<ad> (atama 2)"`, … (İngilizce dosyada `"<ad>
/// (assignment)"`, …; K11). Türkçe dosyanın adları v0.3.1'dekiyle aynıdır.
pub(crate) fn atama_sutunlari(headers: &[String], dil: Dil) -> AtamaSutunlari {
    let x = &dil.metinler().excel;
    let mut kullanilan: BTreeSet<String> = headers.iter().cloned().collect();
    let mut sec = |ad: &str| -> String {
        let mut aday = ad.to_string();
        let mut n = 1u32;
        while kullanilan.contains(&aday) {
            aday = (x.atama_eki)(ad, n);
            n += 1;
        }
        kullanilan.insert(aday.clone());
        aday
    };
    AtamaSutunlari {
        satir_no: sec(x.satir_no),
        grup: sec(x.grup),
        tabaka: sec(x.tabaka),
        neden: sec(x.neden),
    }
}

pub(crate) fn yazilamadi(e: XlsxError) -> CoreError {
    CoreError::Yazilamadi(e.to_string())
}

fn sira_u32(i: usize) -> Result<u32, CoreError> {
    u32::try_from(i).map_err(|e| CoreError::Yazilamadi(e.to_string()))
}

fn sutun_u16(i: usize) -> Result<u16, CoreError> {
    u16::try_from(i).map_err(|e| CoreError::Yazilamadi(e.to_string()))
}

/// Kullanıcı hücresini ham türüyle yazar; metin her zaman `write_string`.
fn kullanici_hucresi(
    ws: &mut Worksheet,
    r: u32,
    c: u16,
    h: &Cell,
    tarih: &Format,
) -> Result<(), XlsxError> {
    match h {
        Cell::Empty | Cell::Error(_) => {}
        Cell::String(s) | Cell::DurationIso(s) => {
            ws.write_string(r, c, s)?;
        }
        Cell::Float(f) => {
            if f.is_finite() {
                ws.write_number(r, c, *f)?;
            }
        }
        Cell::Int(i) => {
            ws.write_number(r, c, *i as f64)?;
        }
        Cell::Bool(b) => {
            ws.write_boolean(r, c, *b)?;
        }
        Cell::DateTime(s) => {
            if s.is_finite() {
                ws.write_number_with_format(r, c, *s, tarih)?;
            }
        }
        Cell::DateTimeIso(s) => match iso_to_serial(s) {
            Some(seri) => {
                ws.write_number_with_format(r, c, seri, tarih)?;
            }
            None => {
                ws.write_string(r, c, s)?;
            }
        },
    }
    Ok(())
}

/// Atama sayfasını yazar: özgün sütunlar, ardından `Satır no`, `Grup`, `Tabaka`,
/// `Atanmama nedeni` (adlar çakışmasızdır, bkz. [`atama_sutunlari`]).
pub(crate) fn atama_sayfasi_yaz(
    ws: &mut Worksheet,
    result: &AllocationResult,
) -> Result<(), CoreError> {
    let sayfa = &result.sayfa;
    let n = sayfa.headers.len();
    let dil = result.config.dil;
    let x = &dil.metinler().excel;
    let ek = atama_sutunlari(&sayfa.headers, dil);
    let tarih = Format::new().set_num_format(TARIH_BICIMI);
    let deger = &dil.metinler().deger;

    for (c, h) in sayfa.headers.iter().enumerate() {
        ws.write_string(0, sutun_u16(c)?, h).map_err(yazilamadi)?;
    }
    for (j, ad) in [&ek.satir_no, &ek.grup, &ek.tabaka, &ek.neden]
        .into_iter()
        .enumerate()
    {
        ws.write_string(0, sutun_u16(n + j)?, ad)
            .map_err(yazilamadi)?;
    }

    // Satır dizini -> (persons konumu); persons konumu -> tabaka etiketi.
    let mut konum: Vec<Option<usize>> = vec![None; sayfa.rows.len()];
    for (k, &s) in result.kodlama.persons.iter().enumerate() {
        konum[s as usize] = Some(k);
    }
    let metinler: Vec<String> = result
        .plan
        .tabakalar
        .iter()
        .map(|t| t.etiket.goster(dil))
        .collect();
    let mut etiket: Vec<Option<&str>> = vec![None; result.kodlama.persons.len()];
    for (t, m) in result.plan.tabakalar.iter().zip(&metinler) {
        for &u in &t.uyeler {
            etiket[u as usize] = Some(m.as_str());
        }
    }

    for (i, satir) in sayfa.rows.iter().enumerate() {
        let r = sira_u32(i + 1)?;
        for (c, h) in satir.cells.iter().enumerate() {
            kullanici_hucresi(ws, r, sutun_u16(c)?, h, &tarih).map_err(yazilamadi)?;
        }
        let (grup, tab, neden) = match konum[i] {
            None => (deger.atanmadi, None, Some(deger.eksik_veri)),
            Some(k) => {
                let (g, neden) = match result.atama.gruplar[k] {
                    Grup::Deney => (result.config.group_labels.0.as_str(), None),
                    Grup::Kontrol => (result.config.group_labels.1.as_str(), None),
                    Grup::Atanmadi => (deger.atanmadi, Some(deger.secilmedi)),
                };
                (g, etiket[k], neden)
            }
        };
        ws.write_number(r, sutun_u16(n)?, f64::from(satir.excel_row))
            .map_err(yazilamadi)?;
        ws.write_string(r, sutun_u16(n + 1)?, grup)
            .map_err(yazilamadi)?;
        if let Some(t) = tab {
            // Tabaka etiketi düzey adlarının birleşimidir; Excel sınırını aşabilir.
            ws.write_kisa(r, sutun_u16(n + 2)?, t, x)
                .map_err(yazilamadi)?;
        }
        if let Some(x) = neden {
            ws.write_string(r, sutun_u16(n + 3)?, x)
                .map_err(yazilamadi)?;
        }
    }
    Ok(())
}

/// Kayan noktayı 17 anlamlı basamakla yazar; `str::parse::<f64>` aynı bitleri verir.
pub fn sayi_metni(x: f64) -> String {
    format!("{x:.16e}")
}

/// Metni, her parçası en çok `sinir` UTF-16 birimi olacak biçimde karakter
/// sınırlarında böler (vekil çiftler bölünmez); birleşim özgün metindir.
pub fn json_parcala(s: &str, sinir: usize) -> Vec<String> {
    let mut parcalar = Vec::new();
    let mut simdiki = String::new();
    let mut birim = 0usize;
    for ch in s.chars() {
        let u = ch.len_utf16();
        if birim + u > sinir && !simdiki.is_empty() {
            parcalar.push(std::mem::take(&mut simdiki));
            birim = 0;
        }
        simdiki.push(ch);
        birim += u;
    }
    if !simdiki.is_empty() {
        parcalar.push(simdiki);
    }
    parcalar
}

/// Unix zamanını (saniye) UTC ISO 8601 metnine çevirir; tamsayı aritmetiği. Analiz Excel'i de
/// kullanır (`analiz::yaz`).
pub(crate) fn iso_utc(saniye: i64) -> String {
    let gun = saniye.div_euclid(86_400);
    let sn = saniye.rem_euclid(86_400);
    // Howard Hinnant, civil_from_days.
    let z = gun + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let g = doy - (153 * mp + 2) / 5 + 1;
    let ay = if mp < 10 { mp + 3 } else { mp - 9 };
    let yil = yoe + era * 400 + i64::from(ay <= 2);
    format!(
        "{yil:04}-{ay:02}-{g:02}T{:02}:{:02}:{:02}Z",
        sn / 3600,
        (sn % 3600) / 60,
        sn % 60
    )
}

fn json_hata(e: serde_json::Error) -> CoreError {
    CoreError::Yazilamadi(e.to_string())
}

fn json<T: Serialize + ?Sized>(x: &T) -> Result<String, CoreError> {
    serde_json::to_string(x).map_err(json_hata)
}

/// Serde ile kalıcı etiketli bir sayımın (rol, ayırıcı, yöntem) metni.
fn etiket<T: Serialize>(x: &T) -> Result<String, CoreError> {
    match serde_json::to_value(x).map_err(json_hata)? {
        serde_json::Value::String(s) => Ok(s),
        v => Ok(v.to_string()),
    }
}

/// Sabit basamaklı gösterim metni (yalnızca ekranda okunmak için); ondalık ayırıcı dile göre.
fn gosterim(x: f64, basamak: usize, dil: Dil) -> String {
    if !x.is_finite() {
        return YOK.to_string();
    }
    let s = format!("{x:.basamak$}");
    match dil {
        Dil::Tr => s.replace('.', ","),
        Dil::En => s,
    }
}

fn ozet_metni(o: &Ozet, dil: Dil) -> String {
    let g = |x, basamak| gosterim(x, basamak, dil);
    match o {
        Ozet::Sayisal { ortalama, ss, .. } => match ortalama {
            None => YOK.to_string(),
            Some(m) => match ss {
                Some(s) => format!("{} ({})", g(*m, 3), g(*s, 3)),
                None => format!("{} ({YOK})", g(*m, 3)),
            },
        },
        Ozet::Oran { oran, .. } => match oran {
            Some(p) => match dil {
                Dil::Tr => format!("{} %", g(p * 100.0, 1)),
                Dil::En => format!("{}%", g(p * 100.0, 1)),
            },
            None => YOK.to_string(),
        },
    }
}

fn test_adi(t: TestTuru, x: &ExcelMetinleri) -> &'static str {
    match t {
        TestTuru::WelchT => x.welch_t,
        TestTuru::KiKare => x.ki_kare,
        TestTuru::FisherKesin => x.fisher_kesin,
        TestTuru::Permutasyon => x.permutasyon,
    }
}

fn sayi_ya_da_yok(ws: &mut Worksheet, r: u32, c: u16, x: Option<f64>) -> Result<(), CoreError> {
    match x.filter(|v| v.is_finite()) {
        Some(v) => ws.write_number(r, c, v),
        None => ws.write_string(r, c, YOK),
    }
    .map(|_| ())
    .map_err(yazilamadi)
}

/// Ekranda okunacak hücreyi `JSON_HUCRE_SINIRI` UTF-16 birimine indirir (karakter
/// sınırında) ve dosyanın dilindeki kısaltma notunu ekler; toplam Excel sınırının (32.767)
/// altında kalır.
fn kisalt<'a>(s: &'a str, x: &ExcelMetinleri) -> std::borrow::Cow<'a, str> {
    if s.encode_utf16().count() <= JSON_HUCRE_SINIRI {
        return std::borrow::Cow::Borrowed(s);
    }
    let mut p = json_parcala(s, JSON_HUCRE_SINIRI);
    let mut ilk = p.swap_remove(0);
    ilk.push_str(x.kisaltma_soneki);
    std::borrow::Cow::Owned(ilk)
}

trait KisaYaz {
    /// Hücreyi gerekirse kısaltarak yazar; `x`: dosyanın dilindeki Excel metinleri.
    fn write_kisa(
        &mut self,
        r: u32,
        c: u16,
        s: impl AsRef<str>,
        x: &ExcelMetinleri,
    ) -> Result<&mut Self, XlsxError>;
}

impl KisaYaz for Worksheet {
    fn write_kisa(
        &mut self,
        r: u32,
        c: u16,
        s: impl AsRef<str>,
        x: &ExcelMetinleri,
    ) -> Result<&mut Self, XlsxError> {
        self.write_string(r, c, kisalt(s.as_ref(), x).as_ref())
    }
}

fn s3(
    ws: &mut Worksheet,
    x: &ExcelMetinleri,
    r: u32,
    a: &str,
    b: &str,
    c: &str,
) -> Result<(), CoreError> {
    ws.write_kisa(r, 0, a, x).map_err(yazilamadi)?;
    ws.write_kisa(r, 1, b, x).map_err(yazilamadi)?;
    ws.write_kisa(r, 2, c, x).map_err(yazilamadi)?;
    Ok(())
}

fn a_metni(result: &AllocationResult, yok: &str) -> String {
    result.kriter.a.map_or_else(|| yok.to_string(), sayi_metni)
}

/// Denge raporu sayfasını yazar.
fn denge_sayfasi_yaz(ws: &mut Worksheet, result: &AllocationResult) -> Result<(), CoreError> {
    let g = &result.rapor.genel;
    let dil = result.config.dil;
    let x = &dil.metinler().excel;
    s3(ws, x, 0, x.anahtar, x.ayar, x.deger)?;
    let genel = [
        ("m", x.m, sayi_metni(result.atama.m)),
        ("a", x.a, a_metni(result, YOK)),
        ("r", x.r, g.r.to_string()),
        ("k", x.k, g.k.to_string()),
        ("p_a", x.p_a, result.config.p_a.value().to_string()),
        ("cekim", x.cekim, result.atama.cekim.to_string()),
        ("n_t", x.n_t, g.n_t.to_string()),
        ("n_c", x.n_c, g.n_c.to_string()),
    ];
    for (i, (k, ayar, d)) in genel.iter().enumerate() {
        s3(ws, x, sira_u32(i + 1)?, k, ayar, d)?;
    }
    let ust = sira_u32(genel.len() + 2)?;
    let basliklar = [
        x.degisken,
        x.duzey,
        x.deney,
        x.kontrol,
        "SMD",
        x.smd_isareti,
        x.p_degeri,
        "Test",
        x.eksik_dk,
    ];
    for (c, b) in basliklar.iter().enumerate() {
        ws.write_kisa(ust, sutun_u16(c)?, *b, x)
            .map_err(yazilamadi)?;
    }
    for (i, s) in result.rapor.satirlar.iter().enumerate() {
        let r = ust + 1 + sira_u32(i)?;
        ws.write_kisa(r, 0, s.gorunen_ad(dil), x)
            .map_err(yazilamadi)?;
        if let Some(d) = &s.duzey {
            ws.write_kisa(r, 1, d.goster(dil), x).map_err(yazilamadi)?;
        }
        ws.write_kisa(r, 2, ozet_metni(&s.deney, dil), x)
            .map_err(yazilamadi)?;
        ws.write_kisa(r, 3, ozet_metni(&s.kontrol, dil), x)
            .map_err(yazilamadi)?;
        sayi_ya_da_yok(ws, r, 4, s.smd)?;
        if s.smd_isareti {
            ws.write_kisa(r, 5, "✓", x).map_err(yazilamadi)?;
        }
        sayi_ya_da_yok(ws, r, 6, s.test.as_ref().and_then(|t| t.p))?;
        if let Some(t) = &s.test {
            ws.write_kisa(r, 7, test_adi(t.tur, x), x)
                .map_err(yazilamadi)?;
        }
        ws.write_kisa(r, 8, format!("{}/{}", s.eksik_t, s.eksik_c), x)
            .map_err(yazilamadi)?;
    }
    Ok(())
}

/// Sabit sütun dizinini okunur ada çevirir.
fn sutun_adi(result: &AllocationResult, i: u32) -> String {
    match result.kodlama.columns.get(i as usize) {
        Some(EncodedColumn::Numeric { source }) => baslik_kaynak(result, *source),
        Some(EncodedColumn::MissingIndicator { source }) => {
            (result.config.dil.metinler().excel.eksik_gostergesi)(&baslik_kaynak(result, *source))
        }
        Some(EncodedColumn::Dummy { source, level }) => {
            format!(
                "{} = {}",
                baslik_kaynak(result, *source),
                level.goster(result.config.dil)
            )
        }
        None => i.to_string(),
    }
}

fn baslik_kaynak(result: &AllocationResult, source: u32) -> String {
    result
        .sayfa
        .headers
        .get(source as usize)
        .cloned()
        .unwrap_or_else(|| source.to_string())
}

#[derive(Serialize)]
struct YapilandirmaJson<'a> {
    bicim_surumu: u32,
    sayfalar: &'a BTreeMap<SayfaGorevi, String>,
    config: &'a crate::AllocationConfig,
    kriter: &'a crate::KriterOzeti,
    atama: &'a crate::Allocation,
    plan: &'a crate::StrataPlan,
    girdi_sha256: &'a str,
    veri_ozetleri: &'a crate::VeriOzetleri,
    atama_sutunlari: &'a AtamaSutunlari,
    atama_basliklari: &'a [String],
    degiskenler: &'a [crate::VariableEncoding],
    uyarilar: &'a [crate::Uyari],
}

/// Sonuç dosyasının sayfa adları, görev başına (Parametreler'de `sayfalar`; spec §4.2): dosyanın
/// dilindeki varsayılan adlar (`Metinler::sayfa`). APA sayfalarının adları her dilde aynıdır.
fn sayfa_adlari(dil: Dil) -> BTreeMap<SayfaGorevi, String> {
    [
        SayfaGorevi::Atama,
        SayfaGorevi::Denge,
        SayfaGorevi::Parametreler,
        SayfaGorevi::ApaTr,
        SayfaGorevi::ApaEn,
    ]
    .into_iter()
    .map(|g| (g, g.varsayilan_ad(dil).to_string()))
    .collect()
}

/// Parametreler tablosunda bir birleştirmenin görünen biçimi: düzeyler dosyanın dilinde (makine
/// biçimi yapılandırma JSON'undadır).
#[derive(Serialize)]
struct GorunenBirlestirme<'a> {
    from: Vec<std::borrow::Cow<'a, str>>,
    to: std::borrow::Cow<'a, str>,
}

/// Düzeylerin dosyanın dilindeki adlarının JSON dizisi (Parametreler tablosu için).
fn gorunen_duzeyler(d: &[Duzey], dil: Dil) -> Result<String, CoreError> {
    json(&d.iter().map(|x| x.goster(dil)).collect::<Vec<_>>())
}

/// Parametreler sayfasını yazar. Anahtarlar (A) ve yapılandırma JSON'u makine içindir; tablo
/// hücrelerindeki düzey ve tabaka adları dosyanın dilinde görünen metindir.
fn parametreler_yaz(
    ws: &mut Worksheet,
    result: &AllocationResult,
    sayfalar: &BTreeMap<SayfaGorevi, String>,
) -> Result<(), CoreError> {
    let c = &result.config;
    let dil = c.dil;
    let k = &result.kriter;
    let ek = atama_sutunlari(&result.sayfa.headers, dil);
    let x = &dil.metinler().excel;
    let mut r = 0u32;
    s3(ws, x, r, x.anahtar, x.ayar, x.deger)?;
    r += 1;
    let mut satir = |ws: &mut Worksheet, a: &str, b: &str, d: &str| -> Result<(), CoreError> {
        // Boş metin hücresi yazılamadığından (xlsx boş dizeyi atlar) `-` yazılır.
        s3(ws, x, r, a, b, if d.is_empty() { "-" } else { d })?;
        r += 1;
        Ok(())
    };

    satir(
        ws,
        "bicim_surumu",
        x.bicim_surumu,
        &BICIM_SURUMU.to_string(),
    )?;
    satir(ws, "arac_surumu", x.arac_surumu, VERSION)?;
    satir(ws, "dil", x.dil, &etiket(&dil)?)?;
    satir(ws, "sayfalar", x.sayfalar, &json(sayfalar)?)?;
    satir(
        ws,
        "olusturma_zamani",
        x.olusturma_zamani,
        &iso_utc(c.created_at_unix_ms.div_euclid(1000)),
    )?;
    satir(ws, "girdi_dosyasi", x.girdi_dosyasi, &c.input_name)?;
    satir(ws, "girdi_sayfasi", x.girdi_sayfasi, &c.sheet)?;
    satir(
        ws,
        "baslik_satiri",
        x.baslik_satiri,
        &c.header_row.to_string(),
    )?;
    satir(ws, "girdi_sha256", x.girdi_sha256, &result.girdi_sha256)?;
    satir(
        ws,
        "veri_ozeti_toplam",
        x.veri_ozeti_toplam,
        &result.veri_ozetleri.toplam,
    )?;
    for o in &result.veri_ozetleri.sutunlar {
        satir(ws, &format!("veri_ozeti_{}", o.index), &o.baslik, &o.sha256)?;
    }
    satir(ws, "tohum", x.tohum, &tohum_metni(c.seed))?;
    satir(ws, "p_a", x.p_a, &c.p_a.value().to_string())?;
    satir(ws, "a", x.a, &a_metni(result, "-"))?;
    satir(ws, "m", x.m, &sayi_metni(result.atama.m))?;
    satir(ws, "k", x.k, &k.k.to_string())?;
    satir(ws, "r", x.r, &k.r.to_string())?;
    satir(
        ws,
        "k_etkin_denge",
        x.k_etkin_denge,
        &k.k_etkin_denge.to_string(),
    )?;
    satir(ws, "r_denge", x.r_denge, &k.r_denge.to_string())?;
    let sabit: Vec<String> = k
        .sabit_sutunlar
        .iter()
        .map(|&i| sutun_adi(result, i))
        .collect();
    satir(ws, "sabit_sutunlar", x.sabit_sutunlar, &sabit.join("; "))?;
    let yontem = etiket(&c.missing)?;
    let yontem_ayar = match c.missing {
        crate::MissingMethod::MeanIndicator => x.eksik_ortalama,
        crate::MissingMethod::ExcludeRows => x.eksik_disarida,
    };
    satir(ws, "eksik_veri_yontemi", yontem_ayar, &yontem)?;
    satir(ws, "n_t", x.n_t, &c.n_t.to_string())?;
    satir(ws, "n_c", x.n_c, &c.n_c.to_string())?;
    satir(
        ws,
        "n_toplam",
        x.n_toplam,
        &result.sayfa.rows.len().to_string(),
    )?;
    satir(
        ws,
        "n_uygun",
        x.n_uygun,
        &result.kodlama.persons.len().to_string(),
    )?;
    satir(ws, "grup_etiketi_deney", x.etiket_deney, &c.group_labels.0)?;
    satir(
        ws,
        "grup_etiketi_kontrol",
        x.etiket_kontrol,
        &c.group_labels.1,
    )?;
    satir(ws, "cekim", x.cekim, &result.atama.cekim.to_string())?;
    let (durum, durum_ayar) = if !result.plan.istendi {
        ("istenmedi", x.tabakalama_istenmedi)
    } else if !result.plan.etkin {
        ("istendi_devre_disi", x.tabakalama_devre_disi)
    } else {
        ("etkin", x.tabakalama_etkin)
    };
    satir(ws, "tabakalama_durumu", durum_ayar, durum)?;
    satir(ws, "atama_sutun_satir_no", x.satir_no, &ek.satir_no)?;
    satir(ws, "atama_sutun_grup", x.grup, &ek.grup)?;
    satir(ws, "atama_sutun_tabaka", x.tabaka, &ek.tabaka)?;
    satir(ws, "atama_sutun_neden", x.neden, &ek.neden)?;
    let mut basliklar = result.sayfa.headers.clone();
    basliklar.extend([
        ek.satir_no.clone(),
        ek.grup.clone(),
        ek.tabaka.clone(),
        ek.neden.clone(),
    ]);
    satir(
        ws,
        "atama_basliklari",
        x.atama_basliklari,
        &json(&basliklar)?,
    )?;

    // Değişkenler.
    r += 1;
    for (j, b) in [
        "index",
        "baslik",
        "rol",
        "ondalik_ayirici",
        "duzeyler",
        "referans",
        "doldurma_ortalamasi",
        "birlestirmeler",
    ]
    .iter()
    .enumerate()
    {
        ws.write_kisa(r, sutun_u16(j)?, *b, x).map_err(yazilamadi)?;
    }
    r += 1;
    for v in &result.kodlama.variables {
        let sutun = c.columns.iter().find(|s| s.index == v.source);
        ws.write_number(r, 0, f64::from(v.source))
            .map_err(yazilamadi)?;
        ws.write_kisa(r, 1, &v.header, x).map_err(yazilamadi)?;
        ws.write_kisa(r, 2, etiket(&v.role)?, x)
            .map_err(yazilamadi)?;
        if let Some(s) = sutun {
            ws.write_kisa(r, 3, etiket(&s.ondalik_ayirici)?, x)
                .map_err(yazilamadi)?;
            let gorunen: Vec<GorunenBirlestirme> = s
                .merges
                .iter()
                .map(|m| GorunenBirlestirme {
                    from: m.from.iter().map(|f| f.goster(dil)).collect(),
                    to: m.to.goster(dil),
                })
                .collect();
            ws.write_kisa(r, 7, json(&gorunen)?, x)
                .map_err(yazilamadi)?;
        }
        ws.write_kisa(r, 4, gorunen_duzeyler(&v.levels, dil)?, x)
            .map_err(yazilamadi)?;
        if let Some(l) = v.levels.first() {
            ws.write_kisa(r, 5, l.goster(dil), x).map_err(yazilamadi)?;
        }
        if let Some(m) = v.imputed_mean {
            ws.write_kisa(r, 6, sayi_metni(m), x).map_err(yazilamadi)?;
        }
        r += 1;
    }

    // Tabakalar.
    r += 1;
    for (j, b) in ["sira", "etiket", "n_s", "m_s", "n_t", "n_c", "ozgun"]
        .iter()
        .enumerate()
    {
        ws.write_kisa(r, sutun_u16(j)?, *b, x).map_err(yazilamadi)?;
    }
    r += 1;
    for (i, t) in result.plan.tabakalar.iter().enumerate() {
        ws.write_number(r, 0, (i + 1) as f64).map_err(yazilamadi)?;
        ws.write_kisa(r, 1, t.etiket.goster(dil), x)
            .map_err(yazilamadi)?;
        for (j, sayi) in [t.n_s, t.m_s, t.n_t, t.n_c].into_iter().enumerate() {
            ws.write_number(r, sutun_u16(j + 2)?, f64::from(sayi))
                .map_err(yazilamadi)?;
        }
        ws.write_kisa(r, 6, json(&t.ozgun)?, x)
            .map_err(yazilamadi)?;
        r += 1;
    }

    // Birleştirmeler.
    r += 1;
    for (j, b) in ["kaynak", "hedef", "kaynak_etiketler", "hedef_etiket"]
        .iter()
        .enumerate()
    {
        ws.write_kisa(r, sutun_u16(j)?, *b, x).map_err(yazilamadi)?;
    }
    r += 1;
    for b in &result.plan.birlesmeler {
        ws.write_kisa(r, 0, json(&b.kaynak)?, x)
            .map_err(yazilamadi)?;
        ws.write_number(r, 1, f64::from(b.hedef))
            .map_err(yazilamadi)?;
        let kaynak: Vec<String> = b.kaynak_etiketler.iter().map(|e| e.goster(dil)).collect();
        ws.write_kisa(r, 2, json(&kaynak)?, x).map_err(yazilamadi)?;
        ws.write_kisa(r, 3, b.hedef_etiket.goster(dil), x)
            .map_err(yazilamadi)?;
        r += 1;
    }

    // Uyarılar.
    r += 1;
    ws.write_kisa(r, 0, "kod", x).map_err(yazilamadi)?;
    ws.write_kisa(r, 1, "ayrinti", x).map_err(yazilamadi)?;
    r += 1;
    for u in &result.uyarilar {
        ws.write_kisa(r, 0, u.kod(), x).map_err(yazilamadi)?;
        ws.write_kisa(r, 1, json(u)?, x).map_err(yazilamadi)?;
        r += 1;
    }

    // Tam yapılandırma JSON'u.
    r += 1;
    let tam = json(&YapilandirmaJson {
        bicim_surumu: BICIM_SURUMU,
        sayfalar,
        config: &result.config,
        kriter: &result.kriter,
        atama: &result.atama,
        plan: &result.plan,
        girdi_sha256: &result.girdi_sha256,
        veri_ozetleri: &result.veri_ozetleri,
        atama_sutunlari: &ek,
        atama_basliklari: &basliklar,
        degiskenler: &result.kodlama.variables,
        uyarilar: &result.uyarilar,
    })?;
    let parcalar = json_parcala(&tam, JSON_HUCRE_SINIRI);
    for (i, p) in parcalar.iter().enumerate() {
        s3(
            ws,
            x,
            r,
            &format!("yapilandirma_json_{}", i + 1),
            &(x.yapilandirma_parcasi)(i + 1, parcalar.len()),
            p,
        )?;
        r += 1;
    }
    Ok(())
}

const APA_YAZI_TIPI: &str = "Times New Roman";
const APA_PUNTO: f64 = 12.0;
/// APA sayfalarının en küçük sütun genişlikleri (A: Değişken, B–G: deney, kontrol, Test, Karar,
/// *p*, SMD).
const APA_SUTUN_GENISLIGI: [f64; APA_SUTUN_SAYISI] = [36.0, 18.0, 18.0, 18.0, 18.0, 10.0, 10.0];
/// Not ve dipnotların birleştirildiği son sütun (0 tabanlı; G).
const APA_SON_SUTUN: u16 = APA_SUTUN_SAYISI as u16 - 1;
/// APA sayfalarında bir sütunun en büyük genişliği.
const APA_SUTUN_UST_SINIR: f64 = 60.0;
/// Times New Roman 12'de karakter başına genişlik birimi (pay dahil) ve sabit kenar payı.
const APA_KARAKTER_CARPANI: f64 = 1.2;
const APA_KENAR_PAYI: f64 = 2.0;
/// Girintili satır varsa A sütununa eklenen pay.
const APA_GIRINTI_PAYI: f64 = 3.0;
/// Times New Roman 12 için bir satırın yüksekliği (punto).
const APA_SATIR_YUKSEKLIGI: f64 = 15.75;

/// Kenarlık konumu: APA tablosunda yalnız üç yatay çizgi.
#[derive(Clone, Copy, PartialEq)]
enum Cizgi {
    Yok,
    Ust,
    Alt,
}

fn apa_temel() -> Format {
    Format::new()
        .set_font_name(APA_YAZI_TIPI)
        .set_font_size(APA_PUNTO)
}

/// Tablo gövdesi hücre biçimi: sütun 0 sola (girintiyle), diğerleri ortaya.
fn apa_hucre_bicimi(sutun: u16, cizgi: Cizgi, girinti: bool) -> Format {
    let mut f = apa_temel();
    f = if sutun == 0 {
        f.set_align(FormatAlign::Left)
    } else {
        f.set_align(FormatAlign::Center)
    };
    if girinti {
        f = f.set_indent(1);
    }
    match cizgi {
        Cizgi::Yok => f,
        Cizgi::Ust => f.set_border_top(FormatBorder::Thin),
        Cizgi::Alt => f.set_border_bottom(FormatBorder::Thin),
    }
}

/// Parçanın yazı biçimini (italik, üst simge, kalın) biçime ekler.
fn parca_bicimi(mut f: Format, p: &Parca, kalin: bool) -> Format {
    if p.italik {
        f = f.set_italic();
    }
    if p.ust_simge {
        f = f.set_font_script(FormatScript::Superscript);
    }
    if kalin {
        f = f.set_bold();
    }
    f
}

/// Model hücresini olduğu gibi yazar (sayılar yeniden biçimlenmez; hepsi metin hücresi).
/// Tek parça düz metin hücresi, çok parça zengin metin olur; boş hücreye yalnız
/// kenarlık gerekiyorsa biçimli boşluk yazılır.
fn apa_hucresi_yaz(
    ws: &mut Worksheet,
    r: u32,
    c: u16,
    h: &Hucre,
    bicim: &Format,
    kalin: bool,
    kenarlik: bool,
) -> Result<(), CoreError> {
    let parcalar: Vec<&Parca> = h.iter().filter(|p| !p.metin.is_empty()).collect();
    match parcalar.as_slice() {
        [] if kenarlik => ws.write_blank(r, c, bicim).map(|_| ()),
        [] => Ok(()),
        [p] => ws
            .write_string_with_format(r, c, &p.metin, &parca_bicimi(bicim.clone(), p, kalin))
            .map(|_| ()),
        _ => {
            let bicimler: Vec<Format> = parcalar
                .iter()
                .map(|p| parca_bicimi(apa_temel(), p, kalin))
                .collect();
            let dilimler: Vec<(&Format, &str)> = bicimler
                .iter()
                .zip(&parcalar)
                .map(|(f, p)| (f, p.metin.as_str()))
                .collect();
            ws.write_rich_string_with_format(r, c, &dilimler, bicim)
                .map(|_| ())
        }
    }
    .map_err(yazilamadi)
}

fn apa_satiri_yaz(
    ws: &mut Worksheet,
    r: u32,
    hucreler: &[Hucre; APA_SUTUN_SAYISI],
    cizgi: Cizgi,
    girinti: bool,
) -> Result<(), CoreError> {
    for (c, h) in (0u16..).zip(hucreler) {
        let bicim = apa_hucre_bicimi(c, cizgi, girinti && c == 0);
        apa_hucresi_yaz(ws, r, c, h, &bicim, false, cizgi != Cizgi::Yok)?;
    }
    Ok(())
}

/// Not ya da dipnot: A:G birleşik tek satır, metin kaydırmalı; satır yüksekliği metin
/// uzunluğundan kestirilir (Excel birleşik hücrede yüksekliği kendisi ayarlamaz).
fn apa_not_yaz(ws: &mut Worksheet, r: u32, h: &Hucre, toplam: f64) -> Result<(), CoreError> {
    let bicim = apa_temel()
        .set_align(FormatAlign::Left)
        .set_align(FormatAlign::Top)
        .set_text_wrap();
    ws.merge_range(r, 0, r, APA_SON_SUTUN, "", &bicim)
        .map_err(yazilamadi)?;
    apa_hucresi_yaz(ws, r, 0, h, &bicim, false, false)?;
    let karakter = h.iter().map(|p| p.metin.chars().count()).sum::<usize>();
    // Times New Roman 12'de bir genişlik birimine yaklaşık bir karakter sığar; pay bırakılır.
    let satir_basina = ((toplam * 0.9) as usize).max(1);
    let satir = karakter.div_ceil(satir_basina).max(1);
    ws.set_row_height(r, APA_SATIR_YUKSEKLIGI * satir as f64)
        .map_err(yazilamadi)?;
    Ok(())
}

/// APA 7 tablosu sayfası: numara (kalın), başlık (italik), üst ve alt başlık, veri
/// satırları, Not ve dipnotlar. Yalnız üç yatay çizgi: üst başlığın üstü, alt başlığın
/// altı, son veri satırının altı.
fn apa_sayfasi_yaz(
    ws: &mut Worksheet,
    result: &AllocationResult,
    bicim: ApaBicimi,
) -> Result<(), CoreError> {
    let t = apa_tablosu(result, bicim);
    let genislikler = apa_sutun_genislikleri(&t);
    for (c, g) in (0u16..).zip(genislikler) {
        ws.set_column_width(c, g).map_err(yazilamadi)?;
    }
    let toplam = genislikler.iter().sum::<f64>();
    let sol = apa_temel().set_align(FormatAlign::Left);
    apa_hucresi_yaz(ws, 0, 0, &t.numara, &sol, true, false)?;
    apa_hucresi_yaz(ws, 1, 0, &t.baslik, &sol, false, false)?;
    apa_satiri_yaz(ws, 2, &t.ust_baslik, Cizgi::Ust, false)?;
    apa_satiri_yaz(ws, 3, &t.alt_baslik, Cizgi::Alt, false)?;
    let mut r = 4u32;
    for (i, s) in t.satirlar.iter().enumerate() {
        let cizgi = if i + 1 == t.satirlar.len() {
            Cizgi::Alt
        } else {
            Cizgi::Yok
        };
        apa_satiri_yaz(ws, r, &s.hucreler, cizgi, s.girinti)?;
        r += 1;
    }
    apa_not_yaz(ws, r, &t.not, toplam)?;
    for d in &t.dipnotlar {
        r += 1;
        apa_not_yaz(ws, r, d, toplam)?;
    }
    Ok(())
}

/// Sütun genişlikleri içerikten: başlık ve gövde satırlarındaki (Not ve dipnotlar
/// birleşik olduğundan hariç) en uzun hücrenin karakter sayısı × 1,2 + 2; en az
/// `APA_SUTUN_GENISLIGI`, en çok `APA_SUTUN_UST_SINIR`. Girintili satır varsa A'ya pay.
fn apa_sutun_genislikleri(t: &ApaTablosu) -> [f64; APA_SUTUN_SAYISI] {
    let mut en_uzun = [0usize; APA_SUTUN_SAYISI];
    let satirlar = [&t.ust_baslik, &t.alt_baslik]
        .into_iter()
        .chain(t.satirlar.iter().map(|s| &s.hucreler));
    for hucreler in satirlar {
        for (m, h) in en_uzun.iter_mut().zip(hucreler) {
            *m = (*m).max(h.iter().map(|p| p.metin.chars().count()).sum());
        }
    }
    let girinti = t.satirlar.iter().any(|s| s.girinti);
    std::array::from_fn(|c| {
        let mut g = en_uzun[c] as f64 * APA_KARAKTER_CARPANI + APA_KENAR_PAYI;
        if c == 0 && girinti {
            g += APA_GIRINTI_PAYI;
        }
        g.max(APA_SUTUN_GENISLIGI[c]).min(APA_SUTUN_UST_SINIR)
    })
}

/// Sonuç çalışma kitabını `config.dil` dilinde üretir: `Atama`/`Assignment`, `Denge raporu`/
/// `Balance report`, `Parametreler`/`Parameters`, `APA Tablo`, `APA Table`. Sayfa adları, başlıklar,
/// Ayar sütunu, test adları ve çakışma eki dosyanın dilindedir; makine anahtarları ve JSON alan
/// adları dilden bağımsızdır (spec §4.4). Türkçe dosya v0.4.0 öncesiyle aynı metinleri taşır.
/// Aynı sonuç aynı baytları verir; oluşturulma zamanı `created_at_unix_ms`'ten gelir.
pub fn sonuc_yaz(result: &AllocationResult) -> Result<Vec<u8>, CoreError> {
    // Yazılan dosya kritiktir: serde_json NaN/∞'yi sessizce `null` yazardı. Yalnızca hesaplanan/
    // yazılan kısımlar denetlenir; ham girdi sayfası (`sayfa`) dışarıda kalır: hoşgörüyle
    // okunan sonlu olmayan bir girdi hücresi (Missing sayılır, yazılmaz) sonucu bozmamalı.
    let denetle = |r: Result<(), crate::sonlu::Hata>| {
        r.map_err(|e| {
            CoreError::IcHata(e.ayrinti("sonuc_sonlu_degil", |m, ileti| {
                (m.ayrinti.sonuc_sonlu_degil)(ileti)
            }))
        })
    };
    denetle(sonlu_denetle_yapili(&result.config))?;
    denetle(sonlu_denetle_yapili(&result.kodlama))?;
    denetle(sonlu_denetle_yapili(&result.plan))?;
    denetle(sonlu_denetle_yapili(&result.kriter))?;
    denetle(sonlu_denetle_yapili(&result.atama))?;
    denetle(sonlu_denetle_yapili(&result.uyarilar))?;
    denetle(sonlu_denetle_yapili(&result.veri_ozetleri))?;
    denetle(sonlu_denetle_yapili(&result.rapor))?;
    let tarih = ExcelDateTime::from_timestamp(result.config.created_at_unix_ms.div_euclid(1000))
        .map_err(yazilamadi)?;
    let mut wb = Workbook::new();
    wb.set_properties(&DocProperties::new().set_creation_datetime(&tarih));
    let sayfalar = sayfa_adlari(result.config.dil);
    let ad = |g: SayfaGorevi| sayfalar.get(&g).map_or("", String::as_str);

    let ws = wb.add_worksheet();
    ws.set_name(ad(SayfaGorevi::Atama)).map_err(yazilamadi)?;
    atama_sayfasi_yaz(ws, result)?;
    let ws = wb.add_worksheet();
    ws.set_name(ad(SayfaGorevi::Denge)).map_err(yazilamadi)?;
    denge_sayfasi_yaz(ws, result)?;
    let ws = wb.add_worksheet();
    ws.set_name(ad(SayfaGorevi::Parametreler))
        .map_err(yazilamadi)?;
    parametreler_yaz(ws, result, &sayfalar)?;
    let ws = wb.add_worksheet();
    ws.set_name(ad(SayfaGorevi::ApaTr)).map_err(yazilamadi)?;
    apa_sayfasi_yaz(ws, result, ApaBicimi::TrVirgul)?;
    let ws = wb.add_worksheet();
    ws.set_name(ad(SayfaGorevi::ApaEn)).map_err(yazilamadi)?;
    apa_sayfasi_yaz(ws, result, ApaBicimi::En)?;

    wb.save_to_buffer().map_err(yazilamadi)
}

/// Yalnızca testler: Atama sayfasını tek başına içeren çalışma kitabı baytları.
#[cfg(feature = "test-helpers")]
pub fn atama_sayfasi_bayt(result: &AllocationResult) -> Result<Vec<u8>, CoreError> {
    let mut wb = rust_xlsxwriter::Workbook::new();
    let ws = wb.add_worksheet();
    ws.set_name(SayfaGorevi::Atama.varsayilan_ad(result.config.dil))
        .map_err(yazilamadi)?;
    atama_sayfasi_yaz(ws, result)?;
    wb.save_to_buffer().map_err(yazilamadi)
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn ozet_gosterimi_dile_gore() {
        let sayisal = Ozet::Sayisal {
            n: 3,
            ortalama: Some(-1234.5),
            ss: Some(0.25),
        };
        let oran = Ozet::Oran {
            n: 8,
            sayi: 1,
            oran: Some(0.125),
        };
        // Türkçe çıktı v0.3.1 ile aynıdır (eksi ASCII, "%" boşlukla sonda).
        assert_eq!(ozet_metni(&sayisal, Dil::Tr), "-1234,500 (0,250)");
        assert_eq!(ozet_metni(&oran, Dil::Tr), "12,5 %");
        assert_eq!(ozet_metni(&sayisal, Dil::En), "-1234.500 (0.250)");
        assert_eq!(ozet_metni(&oran, Dil::En), "12.5%");
    }
}
