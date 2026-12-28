//! JS sınırındaki tipler: core tiplerinin tsify'lı aynaları.
//! core'a tsify eklenmez; dönüşümler `From` ile yapılır.

use serde::{Deserialize, Serialize};
use tsify::Tsify;

/// Ham hücre değeri; core `Cell` ile aynı biçim (`tur` / `deger`).
#[derive(Debug, Clone, PartialEq, Tsify, Serialize, Deserialize)]
#[serde(tag = "tur", content = "deger")]
pub enum CellView {
    Empty,
    String(String),
    Float(f64),
    /// TS'te `number`; güvenli tamsayı aralığı dışı serileştirmede hata verir.
    Int(i64),
    Bool(bool),
    DateTime(f64),
    DateTimeIso(String),
    DurationIso(String),
    Error(String),
}

/// Bir sayfanın özeti.
#[derive(Debug, Clone, PartialEq, Tsify, Serialize, Deserialize)]
pub struct SheetView {
    pub name: String,
    pub rows: u32,
    pub cols: u32,
    pub preview: Vec<Vec<CellView>>,
}

/// `inspect` sonucu; core `WorkbookInfo` ile aynı şekil.
#[derive(Debug, Clone, PartialEq, Tsify, Serialize, Deserialize)]
pub struct InspectResult {
    pub sheets: Vec<SheetView>,
}

/// `Atayici.step` sonucu.
#[derive(Debug, Clone, PartialEq, Tsify, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IlerlemeView {
    /// Şimdiye dek yapılan çekim sayısı (≤ 1.000.000).
    #[tsify(type = "number")]
    pub cekim: u64,
    /// Şimdiye dek görülen en küçük M; çekim yapılmadıysa `null`.
    #[tsify(type = "number | null")]
    pub en_iyi_m: Option<f64>,
    pub kabul: bool,
}

/// `Atayici.finish` sonucu. Metin alanları çekirdek tiplerinin `serde_json` yazımıdır:
/// `rapor` → `BalanceReport`, `uyarilar` → `Uyari[]`, `kriter` → `KriterOzeti`
/// (TS tipleri `web/src/tipler/cekirdek/`). α'ya bağlı olanlar (sonuç dosyası ve APA
/// tabloları) `sonuclar`da, her α için bir öğe (tasarım §6.1).
#[derive(Debug, Clone, PartialEq, Tsify, Serialize)]
pub struct SonucView {
    /// Yalnızca dengelenen bilgilerin satırları (grafik ve ayrıntılı tablo için).
    pub rapor: String,
    pub uyarilar: String,
    pub kriter: String,
    /// `GrafikDegeri[]` JSON'u (rapor satırlarıyla aynı uzunluk ve sıra), Türkçe ekran için
    /// (`ApaBicimi::TrVirgul`: "%33,3", "0,250", ",457").
    pub grafik_tr: String,
    /// Aynısı İngilizce ekran için (`ApaBicimi::En`: "33.3%", "0.250", ".457"; Görev 15a).
    pub grafik_en: String,
    /// `Alfa::HEPSI` sırasıyla: 0.05, 0.01, 0.001.
    pub sonuclar: Vec<SonucAlfaView>,
    /// Eksik bilgi yüzünden gruplara alınmayanların sütun başına sayısı (Görev 32). Yalnızca
    /// "gruplara alma" (`exclude_rows`) yönteminde dolar; o yöntemde çekirdeğin sütun eksik sayısı
    /// dışarıda kalanlar arasında o sütunda eksik olanların sayısına eşittir. Dengelenen sütunların
    /// dosya sırasıyla, yalnızca `sayi > 0` olanlar; başka yöntemde boş.
    pub eksik_sayilari: Vec<EksikSayisiView>,
}

/// Bir sütunun eksik sayısı: `bilgi` dosyadaki başlık metnidir.
#[derive(Debug, Clone, PartialEq, Tsify, Serialize)]
pub struct EksikSayisiView {
    pub bilgi: String,
    pub sayi: u32,
}

/// Bir α için sonuç dosyası (iki dilde) ve APA tabloları.
#[derive(Debug, Clone, PartialEq, Tsify, Serialize)]
pub struct SonucAlfaView {
    /// `"0.05" | "0.01" | "0.001"` (yapılandırmadaki `alfa` yazımı).
    #[tsify(type = "\"0.05\" | \"0.01\" | \"0.001\"")]
    pub alfa: String,
    /// Bu α ile yazılmış Türkçe sonuç çalışma kitabı (`config.dil = "tr"`); JS'te `Uint8Array`.
    /// Arayüz indirme anındaki dilin dosyasını indirir (spec §4.1, §12/4); iki dosyada atama aynı.
    #[serde(serialize_with = "bayt_yaz")]
    #[tsify(type = "Uint8Array")]
    pub xlsx_tr: Vec<u8>,
    /// Aynı atamanın İngilizce sonuç çalışma kitabı (`config.dil = "en"`).
    #[serde(serialize_with = "bayt_yaz")]
    #[tsify(type = "Uint8Array")]
    pub xlsx_en: Vec<u8>,
    /// APA tabloları (Türkçe dosyayla birlikte üretilen):
    /// `{ "tr_virgul": ApaTablosu, "tr_nokta": ApaTablosu, "en": ApaTablosu }` JSON'u. Biçim
    /// kullanıcının seçimidir. Varsayılan grup adları dosyanın diline değil tablonun biçiminin
    /// diline uyar (Görev 13b).
    pub apa_tr: String,
    /// İngilizce dosyayla birlikte üretilen APA tabloları (aynı biçim; içeriği `apa_tr` ile aynı).
    pub apa_en: String,
}

/// Baytları `serialize_bytes` ile yazar (serde-wasm-bindgen'de `Uint8Array`).
fn bayt_yaz<S: serde::Serializer>(b: &[u8], s: S) -> Result<S::Ok, S::Error> {
    s.serialize_bytes(b)
}

impl From<equiset_core::Progress> for IlerlemeView {
    fn from(p: equiset_core::Progress) -> Self {
        IlerlemeView {
            cekim: p.draws,
            en_iyi_m: p.best_m,
            kabul: p.accepted,
        }
    }
}

/// JS'e atılan hata nesnesi (spec §6): kod, arayüzün iletiyi kurduğu alanlar ve iki dilde
/// teknik ayrıntı; arayüz ayrıntıyı kendi diline göre seçer. Yalnızca atılır (`Ts<T>` ile
/// dönmez); TS tarafı `wasm-istemci-cekirdek.ts`'teki `isciHataYaniti` ile çözer.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct WasmHata {
    pub kod: String,
    /// Kutulu: `Result<_, WasmHata>` dönüşleri küçük kalsın (clippy `result_large_err`).
    pub alanlar: Box<equiset_core::HataAlanlari>,
    pub ayrinti_tr: String,
    pub ayrinti_en: String,
}

impl From<equiset_core::Cell> for CellView {
    fn from(c: equiset_core::Cell) -> Self {
        use equiset_core::Cell;
        match c {
            Cell::Empty => CellView::Empty,
            Cell::String(s) => CellView::String(s),
            Cell::Float(f) => CellView::Float(f),
            Cell::Int(i) => CellView::Int(i),
            Cell::Bool(b) => CellView::Bool(b),
            Cell::DateTime(f) => CellView::DateTime(f),
            Cell::DateTimeIso(s) => CellView::DateTimeIso(s),
            Cell::DurationIso(s) => CellView::DurationIso(s),
            Cell::Error(s) => CellView::Error(s),
        }
    }
}

impl From<equiset_core::SheetInfo> for SheetView {
    fn from(s: equiset_core::SheetInfo) -> Self {
        SheetView {
            name: s.name,
            rows: s.rows,
            cols: s.cols,
            preview: s
                .preview
                .into_iter()
                .map(|row| row.into_iter().map(CellView::from).collect())
                .collect(),
        }
    }
}

impl From<equiset_core::WorkbookInfo> for InspectResult {
    fn from(w: equiset_core::WorkbookInfo) -> Self {
        InspectResult {
            sheets: w.sheets.into_iter().map(SheetView::from).collect(),
        }
    }
}

impl WasmHata {
    /// Çekirdekte karşılığı olmayan hata (ör. `GECERSIZ_DURUM`); alanları boş.
    pub fn yeni(kod: &str, ayrinti: equiset_core::Ayrinti) -> Self {
        WasmHata {
            kod: kod.into(),
            alanlar: Box::new(equiset_core::HataAlanlari {
                ayrinti_anahtari: ayrinti.anahtar.map(str::to_string),
                ..Default::default()
            }),
            ayrinti_tr: ayrinti.tr,
            ayrinti_en: ayrinti.en,
        }
    }
}

impl From<equiset_core::CoreError> for WasmHata {
    fn from(e: equiset_core::CoreError) -> Self {
        WasmHata::from(&e)
    }
}

impl From<&equiset_core::CoreError> for WasmHata {
    fn from(e: &equiset_core::CoreError) -> Self {
        use equiset_core::Dil;
        WasmHata {
            kod: e.kod().into(),
            alanlar: Box::new(e.alanlar()),
            ayrinti_tr: e.ayrinti_dilde(Dil::Tr),
            ayrinti_en: e.ayrinti_dilde(Dil::En),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use equiset_core::{Cell, CoreError, SheetInfo, WorkbookInfo};

    #[test]
    fn hucre_donusumu_tum_varyantlar() {
        let cases = [
            (Cell::Empty, CellView::Empty),
            (Cell::String("a".into()), CellView::String("a".into())),
            (Cell::Float(1.5), CellView::Float(1.5)),
            (Cell::Int(42), CellView::Int(42)),
            (Cell::Bool(true), CellView::Bool(true)),
            (Cell::DateTime(45000.25), CellView::DateTime(45000.25)),
            (
                Cell::DateTimeIso("2026-01-01T00:00:00".into()),
                CellView::DateTimeIso("2026-01-01T00:00:00".into()),
            ),
            (
                Cell::DurationIso("PT1H".into()),
                CellView::DurationIso("PT1H".into()),
            ),
            (
                Cell::Error("#DIV/0!".into()),
                CellView::Error("#DIV/0!".into()),
            ),
        ];
        for (core, view) in cases {
            assert_eq!(CellView::from(core), view);
        }
    }

    #[test]
    fn hucre_serde_bicimi_core_ile_ayni() {
        let cases = [
            Cell::Empty,
            Cell::String("Katılımcı 001".into()),
            Cell::Float(1.5),
            Cell::Int(42),
            Cell::Bool(false),
            Cell::DateTime(45000.5),
            Cell::DateTimeIso("2026-01-01T00:00:00".into()),
            Cell::DurationIso("PT1H".into()),
            Cell::Error("#N/A".into()),
        ];
        for core in cases {
            let view = CellView::from(core.clone());
            assert_eq!(
                serde_json::to_value(&core).unwrap(),
                serde_json::to_value(&view).unwrap(),
                "tur/deger biçimi core ile aynı olmalı: {core:?}"
            );
        }
    }

    #[test]
    fn sayfa_ve_kitap_donusumu() {
        let info = WorkbookInfo {
            sheets: vec![SheetInfo {
                name: "Katılımcılar".into(),
                rows: 2,
                cols: 2,
                preview: vec![
                    vec![Cell::String("Kimlik".into()), Cell::String("Yaş".into())],
                    vec![Cell::String("Katılımcı 001".into()), Cell::Int(30)],
                ],
            }],
        };
        let r = InspectResult::from(info);
        assert_eq!(r.sheets.len(), 1);
        let s = &r.sheets[0];
        assert_eq!(s.name, "Katılımcılar");
        assert_eq!((s.rows, s.cols), (2, 2));
        assert_eq!(s.preview[1][0], CellView::String("Katılımcı 001".into()));
        assert_eq!(s.preview[1][1], CellView::Int(30));
    }

    #[test]
    fn hata_donusumu_kod_ve_ayrinti() {
        let h = WasmHata::from(&CoreError::BosDosya);
        assert_eq!(h.kod, "BOS_DOSYA");
        assert_eq!((h.ayrinti_tr.as_str(), h.ayrinti_en.as_str()), ("", ""));
        let h = WasmHata::from(&CoreError::Okunamadi("x".into()));
        assert_eq!(h.kod, "OKUNAMADI");
        assert_eq!((h.ayrinti_tr.as_str(), h.ayrinti_en.as_str()), ("x", "x"));
        let h = WasmHata::from(&CoreError::Yazilamadi("y".into()));
        assert_eq!(h.kod, "YAZILAMADI");
        assert_eq!(h.ayrinti_tr, "y");
    }

    /// Yapılı hata: alanlar çekirdeğinkidir, ayrıntı iki dilde kurulur (spec §6).
    #[test]
    fn hata_donusumu_alanlar_ve_iki_dil() {
        let e = CoreError::HucreCokUzun {
            satir: 12,
            sutun: 2,
            uzunluk: 40_000,
        };
        let h = WasmHata::from(&e);
        assert_eq!(*h.alanlar, e.alanlar());
        assert_eq!(h.ayrinti_tr, "satır: 12, sütun: C, uzunluk: 40000");
        assert_eq!(h.ayrinti_en, "row: 12, column: C, length: 40000");
        let j = serde_json::to_value(&h).unwrap();
        let mut anahtarlar: Vec<&String> = j.as_object().unwrap().keys().collect();
        anahtarlar.sort();
        assert_eq!(anahtarlar, ["alanlar", "ayrinti_en", "ayrinti_tr", "kod"]);
        assert_eq!(j["alanlar"]["satir"], 12);
        assert_eq!(j["alanlar"]["sutun"], "C");
    }
}
