//! Equiset WASM bağlaması: `equiset-core` üzerinde ince bir katman.
//!
//! Sınır tipleri `tsify::Ts<T>` ile geçer (tsify 0.5.8'de `into_wasm_abi` /
//! `from_wasm_abi` hata yolunda bellek sızdırdığı için kullanımdan kalktı);
//! üretilen TypeScript tipleri aynıdır.

#[doc(hidden)]
pub mod ic;
mod types;

pub use types::{CellView, IlerlemeView, InspectResult, SheetView, SonucView, WasmHata};

use tsify::Ts;
use wasm_bindgen::prelude::*;

/// `{ kod, ayrinti }` nesnesini JS değerine çevirir (atılacak hata).
fn hata_degeri(h: WasmHata) -> JsValue {
    match serde_wasm_bindgen::to_value(&h) {
        Ok(v) => v,
        Err(se) => se.into(),
    }
}

/// core hatasını JS'e atılacak `{ kod, ayrinti }` nesnesine çevirir.
fn hata(e: equiset_core::CoreError) -> JsValue {
    hata_degeri(WasmHata::from(&e))
}

/// Çalışma kitabını okur; sayfa adları, boyutları ve ilk satırlar.
#[wasm_bindgen]
pub fn inspect(bytes: &[u8]) -> Result<Ts<InspectResult>, JsValue> {
    let sonuc = InspectResult::from(equiset_core::inspect(bytes).map_err(hata)?);
    // Serileştirme yalnızca JS'te temsil edilemeyen bir değerde (ör. 2^53 üstü
    // tamsayı) başarısız olur; atılan değer yine `{ kod, ayrinti }` biçimindedir.
    Ts::from_rust(&sonuc).map_err(|e| {
        hata_degeri(WasmHata {
            kod: "OKUNAMADI".into(),
            ayrinti: e.to_string(),
        })
    })
}

/// Sınır değerini JS'e çevirir; serileştirme hatası da `{ kod, ayrinti }` olarak atılır.
fn ts<T: serde::Serialize + tsify::Tsify>(t: &T) -> Result<Ts<T>, JsValue> {
    Ts::from_rust(t).map_err(|e| {
        hata_degeri(WasmHata {
            kod: "IC_HATA".into(),
            ayrinti: e.to_string(),
        })
    })
}

/// Sayfanın sütun türü önerileri: `SheetSchema`'nın JSON metni.
#[wasm_bindgen(js_name = analyzeSheet)]
pub fn analyze_sheet(bytes: &[u8], sheet: &str, header_row: u32) -> Result<String, JsValue> {
    ic::analiz_json(bytes, sheet, header_row).map_err(hata_degeri)
}

/// Adım adım atayıcı. `finish`ten sonra `step`/`kriter`/`finish` `GECERSIZ_DURUM` atar;
/// bellek `free()` ile bırakılır.
#[wasm_bindgen]
pub struct Atayici {
    ic: ic::IcAtayici,
}

#[wasm_bindgen]
impl Atayici {
    /// `config_json`: `AllocationConfig`'in JSON metni (tohum ondalık metin).
    #[wasm_bindgen(constructor)]
    pub fn new(bytes: &[u8], config_json: &str) -> Result<Atayici, JsValue> {
        Ok(Atayici {
            ic: ic::atayici_yeni(bytes, config_json).map_err(hata_degeri)?,
        })
    }

    /// En çok `max_draws` çekim yapar.
    pub fn step(&mut self, max_draws: u32) -> Result<Ts<IlerlemeView>, JsValue> {
        ts(&self.ic.step(max_draws).map_err(hata_degeri)?)
    }

    /// `KriterOzeti`'nin JSON metni.
    pub fn kriter(&mut self) -> Result<String, JsValue> {
        self.ic.kriter().map_err(hata_degeri)
    }

    /// Sonuç xlsx'i ve JSON metinleri.
    pub fn finish(&mut self) -> Result<Ts<SonucView>, JsValue> {
        ts(&self.ic.finish().map_err(hata_degeri)?)
    }
}

/// Girdiyi yeniden okur ve iki sayfalı önizleme xlsx'ini döner.
/// (`export` JS'te ayrılmış söz olduğu için Rust adı `export_xlsx`.)
#[wasm_bindgen(js_name = exportXlsx)]
pub fn export_xlsx(
    bytes: &[u8],
    file_name: String,
    created_at_ms: f64,
) -> Result<Vec<u8>, JsValue> {
    let info = equiset_core::inspect(bytes).map_err(hata)?;
    let meta = equiset_core::ExportMeta {
        input_name: file_name,
        created_at_unix_ms: created_at_ms as i64,
    };
    equiset_core::export(&info, &meta).map_err(hata)
}

/// Araç sürümü (core paket sürümü).
#[wasm_bindgen]
pub fn version() -> String {
    equiset_core::VERSION.to_string()
}
