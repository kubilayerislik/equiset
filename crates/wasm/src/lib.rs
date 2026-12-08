//! Equiset WASM bağlaması: `equiset-core` üzerinde ince bir katman.
//!
//! Sınır tipleri `tsify::Ts<T>` ile geçer (tsify 0.5.8'de `into_wasm_abi` /
//! `from_wasm_abi` hata yolunda bellek sızdırdığı için kullanımdan kalktı);
//! üretilen TypeScript tipleri aynıdır.

mod types;

pub use types::{CellView, InspectResult, SheetView, WasmHata};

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
