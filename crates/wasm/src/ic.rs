//! Bağlamaların JS'ten bağımsız iç işlevleri; `#[wasm_bindgen]` sarmalayıcıları yalnızca
//! dönüştürür. Yerelde (`cargo test -p equiset-wasm`) sınanabilsin diye `pub`tur.

use equiset_core::apa::{ApaBicimi, ApaTablosu, apa_tablosu, grafik_degerleri};
use equiset_core::{
    Alfa, AllocationConfig, AllocationResult, Allocator, Ayrinti, CoreError, Dil, KalanKisiIstegi,
    MissingMethod, ParsedSheet, Sablon, SheetSchema, alfa_ile, dile_uyan_etiketler, kalan_kisi,
    sablon_eslestir, sablon_oku, sablon_yaz, sonlu_denetle_yapili, sonuc_yaz,
};
use serde::Serialize;

use crate::types::{EksikSayisiView, IlerlemeView, SonucAlfaView, SonucView, WasmHata};

/// `SonucAlfaView.apa` JSON'u: üç biçimin tablo modeli.
#[derive(Serialize)]
struct ApaUcBicim {
    tr_virgul: ApaTablosu,
    tr_nokta: ApaTablosu,
    en: ApaTablosu,
}

/// Atayıcı `finish` sonrası (ya da başka bir nedenle) kullanılamaz durumda.
pub const GECERSIZ_DURUM: &str = "GECERSIZ_DURUM";

fn json<T: Serialize + ?Sized>(t: &T) -> Result<String, WasmHata> {
    // Son savunma hattı: serde_json NaN/∞'yi sessizce `null` yazar.
    sonlu_denetle_yapili(t).map_err(|e| {
        WasmHata::from(CoreError::IcHata(
            e.ayrinti("sonlu_degil", |_, ileti| ileti.to_string()),
        ))
    })?;
    serde_json::to_string(t).map_err(|e| WasmHata::from(CoreError::IcHata(Ayrinti::ham(e))))
}

fn gecersiz_durum() -> WasmHata {
    WasmHata::yeni(
        GECERSIZ_DURUM,
        Ayrinti::metinden("gecersiz_durum", |m| m.ayrinti.gecersiz_durum.into()),
    )
}

/// serde çözümleme iletisiyle `GECERSIZ_YAPILANDIRMA`.
fn gecersiz_yapilandirma(e: impl std::fmt::Display) -> WasmHata {
    WasmHata::from(CoreError::GecersizYapilandirma(Ayrinti::ham(e)))
}

/// Şema analizi: `SheetSchema`'nın `serde_json` metni.
pub fn analiz_json(bytes: &[u8], sheet: &str, header_row: u32) -> Result<String, WasmHata> {
    json(&equiset_core::analyze_sheet(bytes, sheet, header_row)?)
}

/// Bir sayfanın çözümlenmiş hali ve şema önerisi; `parse_sheet` bir kez çalışır.
pub struct IcSayfaAnalizi {
    sayfa: ParsedSheet,
    sema: SheetSchema,
}

impl IcSayfaAnalizi {
    /// Dosyayı çözümler ve şema önerisini hesaplar.
    pub fn yeni(bytes: &[u8], sheet: &str, header_row: u32) -> Result<Self, WasmHata> {
        let sayfa = equiset_core::parse_sheet(bytes, sheet, header_row)?;
        let sema = equiset_core::suggest(&sayfa);
        Ok(Self { sayfa, sema })
    }

    /// `SheetSchema`'nın `serde_json` metni (`analiz_json` ile aynı).
    pub fn sema(&self) -> Result<String, WasmHata> {
        json(&self.sema)
    }

    /// `KalanKisiIstegi` JSON'undan `KalanKisi` JSON'u. Çözümleme hatası
    /// `GECERSIZ_YAPILANDIRMA` olur.
    pub fn kalan_kisi(&self, istek_json: &str) -> Result<String, WasmHata> {
        let istek: KalanKisiIstegi =
            serde_json::from_str(istek_json).map_err(gecersiz_yapilandirma)?;
        json(&kalan_kisi(&self.sayfa, &istek.columns, istek.missing)?)
    }

    /// Şablon JSON'unu saklanan şemayla eşleştirir; `SablonEslesmesi` JSON'u.
    pub fn sablon_eslestir(&self, sablon_json: &str) -> Result<String, WasmHata> {
        json(&sablon_eslestir(&sablon_coz(sablon_json)?, &self.sema))
    }
}

/// Şablon JSON metnini şablon okuyucusuyla çözer (sürüm ve doğrulama denetimi dahil).
fn sablon_coz(sablon_json: &str) -> Result<Sablon, WasmHata> {
    Ok(sablon_oku(sablon_json.as_bytes())?)
}

/// Girdi dosyasının SHA-256'sı (64 küçük harf onaltılık).
pub fn girdi_ozeti_metni(bytes: &[u8]) -> String {
    equiset_core::girdi_ozeti(bytes)
}

/// Şablon JSON dosyasından ya da sonuç xlsx'inden `Sablon` JSON'u.
pub fn sablon_oku_json(bytes: &[u8]) -> Result<String, WasmHata> {
    json(&sablon_oku(bytes)?)
}

/// `Sablon` JSON'unu indirilecek şablon dosyasının metnine çevirir.
pub fn sablon_yaz_metni(sablon_json: &str) -> Result<String, WasmHata> {
    Ok(sablon_yaz(&sablon_coz(sablon_json)?)?)
}

/// `AllocationConfig` JSON'undan `Sablon` JSON'u. `alfa` (`"0.05" | "0.01" | "0.001"`)
/// şablona yazılacak α'dır, yapılandırmanınki değil: Sonuç ekranında seçili α (§6.1, §4.2).
pub fn sablon_yapilandirmadan_json(config_json: &str, alfa: &str) -> Result<String, WasmHata> {
    let c = yapilandirma_coz(config_json)?;
    json(&Sablon::yapilandirmadan(&c, alfa_coz(alfa)?))
}

/// Yapılandırma JSON metnini çekirdeğin serde biçimiyle çözer. Çözümleme hatası (bozuk
/// JSON, sayı tohum, bilinmeyen alan/enum) `GECERSIZ_YAPILANDIRMA` olur.
pub fn yapilandirma_coz(config_json: &str) -> Result<AllocationConfig, WasmHata> {
    serde_json::from_str(config_json).map_err(gecersiz_yapilandirma)
}

/// Adım adım atayıcı. Sonuç dosyasına tarayıcının metni değil, çözülmüş yapılandırmanın
/// çekirdekteki `serde_json` yazımı girer (kanonik yapılandırma).
pub struct IcAtayici {
    a: Option<Allocator>,
    kabul: bool,
}

/// Dosya baytları ve yapılandırma JSON'undan atayıcı kurar.
pub fn atayici_yeni(bytes: &[u8], config_json: &str) -> Result<IcAtayici, WasmHata> {
    let c = yapilandirma_coz(config_json)?;
    Ok(IcAtayici {
        a: Some(Allocator::new(bytes, c)?),
        kabul: false,
    })
}

impl IcAtayici {
    fn atayici(&mut self) -> Result<&mut Allocator, WasmHata> {
        self.a.as_mut().ok_or_else(gecersiz_durum)
    }

    /// En çok `max_draws` çekim.
    pub fn step(&mut self, max_draws: u32) -> Result<IlerlemeView, WasmHata> {
        let p = self.atayici()?.step(max_draws)?;
        self.kabul = p.accepted;
        Ok(p.into())
    }

    /// `KriterOzeti`'nin `serde_json` metni.
    pub fn kriter(&mut self) -> Result<String, WasmHata> {
        json(self.atayici()?.kriter())
    }

    /// Sonuç. Kabul yoksa `KABUL_YOK` döner ve atayıcı kullanılabilir kalır; başarılı
    /// `finish`ten sonra her çağrı `GECERSIZ_DURUM` verir.
    pub fn finish(&mut self) -> Result<SonucView, WasmHata> {
        self.atayici()?;
        if !self.kabul {
            return Err(CoreError::KabulYok.into());
        }
        let a = self.a.take().ok_or_else(gecersiz_durum)?;
        let r = a.finish()?;
        // α yalnızca sonuç dosyasını ve APA tablolarını değiştirir; üç α önceden üretilir,
        // ekran ve indirme seçili α'nınkini kullanır (tasarım §6.1).
        let sonuclar = Alfa::HEPSI
            .into_iter()
            .map(|alfa| alfa_sonucu(alfa_ile(&r, alfa)))
            .collect::<Result<_, _>>()?;
        Ok(SonucView {
            rapor: json(&r.rapor)?,
            uyarilar: json(&r.uyarilar)?,
            kriter: json(&r.kriter)?,
            grafik_tr: json(&grafik_degerleri(&r, ApaBicimi::TrVirgul))?,
            grafik_en: json(&grafik_degerleri(&r, ApaBicimi::En))?,
            sonuclar,
            eksik_sayilari: eksik_sayilari(&r),
        })
    }
}

/// Görev 32: "gruplara alma" yönteminde dengelenen sütunların eksik sayıları (dosya sırasıyla,
/// sıfırlar atlanır); başka yöntemde boş. Kodlama, dışarıda bırakmadan önce sayar ve o yöntemde
/// eksiği olan her satır dışarıda kalır; sayı, dışarıda kalanlardan o sütunda eksik olanlardır.
fn eksik_sayilari(r: &AllocationResult) -> Vec<EksikSayisiView> {
    if r.config.missing != MissingMethod::ExcludeRows {
        return Vec::new();
    }
    r.kodlama
        .variables
        .iter()
        .filter(|v| v.missing > 0)
        .map(|v| EksikSayisiView {
            bilgi: v.header.clone(),
            sayi: v.missing,
        })
        .collect()
}

/// `r.config.alfa` ile yazılmış sonuç dosyası ve üç APA biçimi, iki dilde.
fn alfa_sonucu(mut r: AllocationResult) -> Result<SonucAlfaView, WasmHata> {
    let (xlsx_tr, apa_tr) = dilde(&mut r, Dil::Tr)?;
    let (xlsx_en, apa_en) = dilde(&mut r, Dil::En)?;
    Ok(SonucAlfaView {
        alfa: alfa_metni(r.config.alfa),
        xlsx_tr,
        xlsx_en,
        apa_tr,
        apa_en,
    })
}

/// Aynı atamanın verilen dildeki sonuç dosyası ve APA tabloları (spec §4.1, §12/4): `config.dil`
/// değişir; grup adları bir dilin varsayılan çiftiyse o dilin çiftine döner, değilse olduğu gibi
/// kalır. Atama (kim hangi grupta) değişmez. Dil atamadan sonra değişebildiği için (Sonuç
/// ekranında dil seçimi) iki dil `finish`te birlikte yazılır; arayüz o anki dilinkini kullanır.
fn dilde(r: &mut AllocationResult, dil: Dil) -> Result<(Vec<u8>, String), WasmHata> {
    r.config.dil = dil;
    r.config.group_labels = dile_uyan_etiketler(&r.config.group_labels, dil);
    let apa = json(&ApaUcBicim {
        tr_virgul: apa_tablosu(r, ApaBicimi::TrVirgul),
        tr_nokta: apa_tablosu(r, ApaBicimi::TrNokta),
        en: apa_tablosu(r, ApaBicimi::En),
    })?;
    Ok((sonuc_yaz(r)?, apa))
}

/// α'nın yapılandırmadaki serde yazımı (`"0.05"` gibi).
fn alfa_metni(alfa: Alfa) -> String {
    match serde_json::to_value(alfa) {
        Ok(serde_json::Value::String(s)) => s,
        // `Alfa` birim varyantlı bir enum; serde yazımı her zaman metindir.
        d => unreachable!("Alfa metin olarak yazılmalı: {d:?}"),
    }
}

/// `"0.05" | "0.01" | "0.001"` metnini çözer; başka her metin `GECERSIZ_YAPILANDIRMA` olur.
fn alfa_coz(alfa: &str) -> Result<Alfa, WasmHata> {
    serde_json::from_value(serde_json::Value::String(alfa.into()))
        .map_err(|e| gecersiz_yapilandirma(format!("alfa: {e}")))
}
