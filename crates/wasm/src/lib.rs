//! Equiset WASM bağlaması: `equiset-core` üzerinde ince bir katman.
//!
//! Sınır tipleri `tsify::Ts<T>` ile geçer (tsify 0.5.8'de `into_wasm_abi` /
//! `from_wasm_abi` hata yolunda bellek sızdırdığı için kullanımdan kalktı);
//! üretilen TypeScript tipleri aynıdır.

#[doc(hidden)]
pub mod ic;
mod types;

pub use types::{
    CellView, IlerlemeView, InspectResult, SheetView, SonucAlfaView, SonucView, WasmHata,
};

use tsify::Ts;
use wasm_bindgen::prelude::*;

/// `{ kod, alanlar, ayrinti_tr, ayrinti_en }` nesnesini JS değerine çevirir (atılacak hata).
/// Boş alan (`Option::None`) `null` olur (TS tipi `T | null`).
fn hata_degeri(h: WasmHata) -> JsValue {
    let ser = serde_wasm_bindgen::Serializer::new().serialize_missing_as_null(true);
    match serde::Serialize::serialize(&h, &ser) {
        Ok(v) => v,
        Err(se) => se.into(),
    }
}

/// core hatasını JS'e atılacak hata nesnesine çevirir.
fn hata(e: equiset_core::CoreError) -> JsValue {
    hata_degeri(WasmHata::from(&e))
}

/// Serileştirme hatası: ayrıntı alttaki iletidir (iki dilde aynı).
fn serilestirme_hatasi(kod: &str, e: impl std::fmt::Display) -> JsValue {
    hata_degeri(WasmHata::yeni(kod, equiset_core::Ayrinti::ham(e)))
}

/// Çalışma kitabını okur; sayfa adları, boyutları ve ilk satırlar.
#[wasm_bindgen]
pub fn inspect(bytes: &[u8]) -> Result<Ts<InspectResult>, JsValue> {
    let sonuc = InspectResult::from(equiset_core::inspect(bytes).map_err(hata)?);
    // Serileştirme yalnızca JS'te temsil edilemeyen bir değerde (ör. 2^53 üstü
    // tamsayı) başarısız olur; atılan değer yine yapılı hata nesnesidir.
    Ts::from_rust(&sonuc).map_err(|e| serilestirme_hatasi("OKUNAMADI", e))
}

/// Sınır değerini JS'e çevirir; serileştirme hatası da yapılı hata nesnesi olarak atılır.
fn ts<T: serde::Serialize + tsify::Tsify>(t: &T) -> Result<Ts<T>, JsValue> {
    // `Option::None` JS'te `undefined` değil `null` olmalı (TS tipi `T | null`).
    let ser = serde_wasm_bindgen::Serializer::new().serialize_missing_as_null(true);
    t.serialize(&ser)
        .map(Ts::new_unchecked)
        .map_err(|e| serilestirme_hatasi("IC_HATA", e))
}

/// Sayfanın sütun türü önerileri: `SheetSchema`'nın JSON metni.
#[wasm_bindgen(js_name = analyzeSheet)]
pub fn analyze_sheet(bytes: &[u8], sheet: &str, header_row: u32) -> Result<String, JsValue> {
    ic::analiz_json(bytes, sheet, header_row).map_err(hata_degeri)
}

/// Bir sayfanın çözümlenmiş hali: dosya bir kez okunur; şema, kalan kişi sayısı ve şablon
/// eşleştirmesi bellekteki sonuçtan hesaplanır. Bellek `free()` ile bırakılır.
#[wasm_bindgen]
pub struct SayfaAnalizi {
    ic: ic::IcSayfaAnalizi,
}

#[wasm_bindgen]
impl SayfaAnalizi {
    #[wasm_bindgen(constructor)]
    pub fn new(bytes: &[u8], sheet: &str, header_row: u32) -> Result<SayfaAnalizi, JsValue> {
        Ok(SayfaAnalizi {
            ic: ic::IcSayfaAnalizi::yeni(bytes, sheet, header_row).map_err(hata_degeri)?,
        })
    }

    /// `SheetSchema`'nın JSON metni (`analyzeSheet` ile aynı).
    pub fn sema(&self) -> Result<String, JsValue> {
        self.ic.sema().map_err(hata_degeri)
    }

    /// `istek_json`: `KalanKisiIstegi`; sonuç `KalanKisi` JSON'u.
    #[wasm_bindgen(js_name = kalanKisi)]
    pub fn kalan_kisi(&self, istek_json: &str) -> Result<String, JsValue> {
        self.ic.kalan_kisi(istek_json).map_err(hata_degeri)
    }

    /// `Sablon` JSON'unu bu sayfanın şemasıyla eşleştirir; `SablonEslesmesi` JSON'u.
    #[wasm_bindgen(js_name = sablonEslestir)]
    pub fn sablon_eslestir(&self, sablon_json: &str) -> Result<String, JsValue> {
        self.ic.sablon_eslestir(sablon_json).map_err(hata_degeri)
    }
}

/// Girdi dosyasının SHA-256'sı (64 küçük harf onaltılık).
#[wasm_bindgen(js_name = girdiOzeti)]
pub fn girdi_ozeti(bytes: &[u8]) -> String {
    ic::girdi_ozeti_metni(bytes)
}

/// Şablon JSON dosyasından ya da sonuç xlsx'inden `Sablon` JSON'u.
#[wasm_bindgen(js_name = sablonOku)]
pub fn sablon_oku(bytes: &[u8]) -> Result<String, JsValue> {
    ic::sablon_oku_json(bytes).map_err(hata_degeri)
}

/// `Sablon` JSON'unu indirilecek dosya metnine çevirir.
#[wasm_bindgen(js_name = sablonYaz)]
pub fn sablon_yaz(sablon_json: &str) -> Result<String, JsValue> {
    ic::sablon_yaz_metni(sablon_json).map_err(hata_degeri)
}

/// `AllocationConfig` JSON'undan `Sablon` JSON'u; `alfa` (`"0.05" | "0.01" | "0.001"`)
/// şablona yazılacak α'dır. Geçersiz α `GECERSIZ_YAPILANDIRMA` atar.
#[wasm_bindgen(js_name = sablonYapilandirmadan)]
pub fn sablon_yapilandirmadan(config_json: &str, alfa: &str) -> Result<String, JsValue> {
    ic::sablon_yapilandirmadan_json(config_json, alfa).map_err(hata_degeri)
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

    /// JSON metinleri ve her α için sonuç xlsx'i ile APA tabloları.
    pub fn finish(&mut self) -> Result<Ts<SonucView>, JsValue> {
        ts(&self.ic.finish().map_err(hata_degeri)?)
    }
}

/// Araç sürümü (core paket sürümü).
#[wasm_bindgen]
pub fn version() -> String {
    equiset_core::VERSION.to_string()
}
