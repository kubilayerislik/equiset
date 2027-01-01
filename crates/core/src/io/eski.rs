//! Sürüm 1 (v0.1.0–v0.3.0) dosyalarının `role` alanlı yapılandırmasını bugünkü alanlara
//! çeviren tek yer (spec §5). Sonuç dosyası (Parametreler) ve şablon okuyucuları aynı
//! `rol_cevir`'i kullanır.

use serde::Deserialize;

use crate::config::{
    AcceptanceProb, Alfa, AllocationConfig, ColumnSpec, LevelMerge, MissingMethod, OndalikAyirici,
    Tur,
};
use crate::encode::Duzey;
use crate::error::{Ayrinti, CoreError, ayrinti};
use crate::sablon::{SABLON_SURUMU, Sablon, SablonSutunu};
use crate::strata::TabakaEtiketi;

/// Sürüm 1'in sütun rolü (`ColumnSpec.role`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum RolV1 {
    Id,
    Numeric,
    Categorical,
    Stratum,
    Unused,
}

/// Bir eski rolün bugünkü karşılığı. `tur: None`: tür eski dosyada yok ("bilinmiyor");
/// okuyucu kendi kuralıyla doldurur. `kimlik`: sütun `kimlik_sutunu` olur.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct EskiRol {
    pub tur: Option<Tur>,
    pub dengelensin: bool,
    pub esit_dagit: bool,
    pub kimlik: bool,
}

/// Spec §5 tablosu; eski rolün tek çeviri fonksiyonu.
pub(crate) fn rol_cevir(r: RolV1) -> EskiRol {
    let (tur, dengelensin, esit_dagit, kimlik) = match r {
        RolV1::Id => (None, false, false, true),
        RolV1::Numeric => (Some(Tur::Sayi), true, false, false),
        RolV1::Categorical => (Some(Tur::Secenek), true, false, false),
        RolV1::Stratum => (Some(Tur::Secenek), true, true, false),
        RolV1::Unused => (None, false, false, false),
    };
    EskiRol {
        tur,
        dengelensin,
        esit_dagit,
        kimlik,
    }
}

/// Sürüm 1'in `ColumnSpec`'i.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SutunV1 {
    index: u32,
    header: String,
    role: RolV1,
    merges: Vec<LevelMerge>,
    #[serde(default)]
    ondalik_ayirici: OndalikAyirici,
}

/// Sürüm 1'in `AllocationConfig`'i (`kimlik_sutunu` ve `alfa` yok).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct YapilandirmaV1 {
    input_name: String,
    sheet: String,
    header_row: u32,
    columns: Vec<SutunV1>,
    n_t: u32,
    n_c: u32,
    group_labels: (String, String),
    p_a: AcceptanceProb,
    missing: MissingMethod,
    #[serde(with = "crate::tohum::seed_serde")]
    seed: u64,
    created_at_unix_ms: i64,
}

/// Sonuç dosyasının (Parametreler) sürüm 1 `config`'i: önerinin dayanacağı dosya olmadığından
/// türü bilinmeyen sütun (`unused`, kimlik) `kullanilamaz` olur; α = 0,05. Birden fazla `id`
/// `ParametrelerOkunamadi` ile reddedilir.
pub(crate) fn v1_yapilandirma(deger: serde_json::Value) -> Result<AllocationConfig, CoreError> {
    let okunamadi = CoreError::ParametrelerOkunamadi;
    let v: YapilandirmaV1 =
        serde_json::from_value(deger).map_err(|e| okunamadi(Ayrinti::ham(e)))?;
    let mut kimlikler: Vec<&SutunV1> = Vec::new();
    let mut columns = Vec::with_capacity(v.columns.len());
    for s in &v.columns {
        let r = rol_cevir(s.role);
        if r.kimlik {
            kimlikler.push(s);
        }
        columns.push(ColumnSpec {
            index: s.index,
            header: s.header.clone(),
            tur: r.tur.unwrap_or(Tur::Kullanilamaz),
            dengelensin: r.dengelensin,
            esit_dagit: r.esit_dagit,
            merges: s.merges.clone(),
            ondalik_ayirici: s.ondalik_ayirici,
            // Eski dosyalarda "APA tablosunda göster" yoktu: göster (spec §13).
            apa_goster: true,
        });
    }
    if kimlikler.len() > 1 {
        let adlar: Vec<&str> = kimlikler.iter().map(|s| s.header.as_str()).collect();
        return Err(okunamadi(ayrinti!(birden_fazla_kimlik(&adlar.join(", ")))));
    }
    Ok(AllocationConfig {
        input_name: v.input_name,
        sheet: v.sheet,
        header_row: v.header_row,
        kimlik_sutunu: kimlikler.first().map(|s| s.index),
        columns,
        n_t: v.n_t,
        n_c: v.n_c,
        group_labels: v.group_labels,
        p_a: v.p_a,
        alfa: Alfa::A05,
        missing: v.missing,
        seed: v.seed,
        created_at_unix_ms: v.created_at_unix_ms,
        dil: crate::metin::Dil::Tr,
    })
}

/// Sürüm 1 şablonunun sütunu (`SablonSutunu`, `rol` alanlı).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SablonSutunuV1 {
    baslik: String,
    rol: RolV1,
    birlestirmeler: Vec<LevelMerge>,
    ondalik_ayirici: OndalikAyirici,
}

/// Sürüm 1 şablonu (v0.2.0–v0.3.0 `sablon_yaz` çıktısı).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SablonV1 {
    #[allow(dead_code)]
    sablon_surumu: u32,
    sutunlar: Vec<SablonSutunuV1>,
    p_a: AcceptanceProb,
    eksik: MissingMethod,
    grup_etiketleri: (String, String),
}

fn sablon_okunamadi(m: impl std::fmt::Display) -> CoreError {
    CoreError::SablonOkunamadi(Ayrinti::ham(m))
}

/// Sürüm 1 sütunlarından şablon: tür bilinmeyen (`unused`, kimlik) `None` kalır ve eşleştirmede
/// dosyadan önerilir (spec §5); `id` → `kimlik_sutunu`; α = 0,05. Birden fazla `id` reddedilir.
fn v1_sablon_kur(
    sutunlar: Vec<SablonSutunuV1>,
    p_a: AcceptanceProb,
    eksik: MissingMethod,
    grup_etiketleri: (String, String),
) -> Result<Sablon, CoreError> {
    let kimlikler: Vec<&str> = sutunlar
        .iter()
        .filter(|s| rol_cevir(s.rol).kimlik)
        .map(|s| s.baslik.as_str())
        .collect();
    if kimlikler.len() > 1 {
        return Err(CoreError::SablonOkunamadi(ayrinti!(
            sablonda_birden_fazla_kimlik(&kimlikler.join(", "))
        )));
    }
    let kimlik_sutunu = kimlikler.first().map(|s| s.to_string());
    Ok(Sablon {
        sablon_surumu: SABLON_SURUMU,
        kimlik_sutunu,
        sutunlar: sutunlar
            .into_iter()
            .map(|s| {
                let r = rol_cevir(s.rol);
                SablonSutunu {
                    baslik: s.baslik,
                    tur: r.tur,
                    dengelensin: r.dengelensin,
                    esit_dagit: r.esit_dagit,
                    birlestirmeler: s.birlestirmeler,
                    ondalik_ayirici: s.ondalik_ayirici,
                    // Eski dosyalarda "APA tablosunda göster" yoktu: göster (spec §13).
                    apa_goster: true,
                }
            })
            .collect(),
        p_a,
        alfa: Alfa::A05,
        eksik,
        grup_etiketleri,
    })
}

/// Sürüm 1 şablon JSON'u (`sablon_surumu: 1`).
pub(crate) fn v1_sablon_json(deger: serde_json::Value) -> Result<Sablon, CoreError> {
    let v: SablonV1 = serde_json::from_value(deger).map_err(sablon_okunamadi)?;
    v1_sablon_kur(v.sutunlar, v.p_a, v.eksik, v.grup_etiketleri)
}

/// Sonuç xlsx'inin (Parametreler) sürüm 1 `config`'ini doğrudan şablona çevirir. Parametreler
/// okuyucusunun çevirisinden (`v1_yapilandirma`, `unused` → `kullanilamaz`) geçmez: şablonda
/// tür "bilinmiyor" kalır.
pub(crate) fn v1_sablon(deger: serde_json::Value) -> Result<Sablon, CoreError> {
    let v: YapilandirmaV1 = serde_json::from_value(deger).map_err(sablon_okunamadi)?;
    let sutunlar = v
        .columns
        .into_iter()
        .map(|s| SablonSutunuV1 {
            baslik: s.header,
            rol: s.role,
            birlestirmeler: s.merges,
            ondalik_ayirici: s.ondalik_ayirici,
        })
        .collect();
    v1_sablon_kur(sutunlar, v.p_a, v.missing, v.group_labels)
}

/// Metin hücresini (`"Diğer"`, …) sürüm 3'ün düzey JSON'una çevirir; metin değilse dokunmaz.
fn duzey_cevir(v: &mut serde_json::Value) {
    if let serde_json::Value::String(s) = v
        && let Ok(yeni) = serde_json::to_value(Duzey::eski_metinden(s))
    {
        *v = yeni;
    }
}

/// Tabaka etiketi metnini sürüm 3'ün yapısına çevirir; metin değilse dokunmaz.
fn etiket_cevir(v: &mut serde_json::Value) {
    if let serde_json::Value::String(s) = v
        && let Ok(yeni) = serde_json::to_value(TabakaEtiketi::eski_metinden(s))
    {
        *v = yeni;
    }
}

/// `v[alan]` dizisinin her öğesine `f`.
fn her_oge(v: &mut serde_json::Value, alan: &str, f: impl Fn(&mut serde_json::Value)) {
    if let Some(dizi) = v.get_mut(alan).and_then(serde_json::Value::as_array_mut) {
        dizi.iter_mut().for_each(f);
    }
}

/// Birleştirme listesi (`[{from, to}]`): kaynaklar ve hedef.
fn birlestirmeleri_cevir(v: &mut serde_json::Value) {
    if let Some(dizi) = v.as_array_mut() {
        for m in dizi {
            her_oge(m, "from", duzey_cevir);
            if let Some(to) = m.get_mut("to") {
                duzey_cevir(to);
            }
        }
    }
}

/// Sürüm 1–2 sonuç dosyasının makine JSON'unda Türkçe yazılmış makine değerlerini sürüm 3'ün
/// yapısına çevirir (spec §4.3): `Diğer`, `Eksik`, `DOĞRU`, `YANLIŞ` işaretli düzeye; tabaka
/// etiketleri (`Tüm katılımcılar`, `Az kişili seçenekler[ + …]`, `a × b`) `TabakaEtiketi`'ne.
/// Yerler: sütun birleştirmeleri, değişken düzeyleri, plan etiketleri, `TABAKA_BIRLESTIRILDI` ve
/// `NADIR_DUZEY` uyarıları. Sürüm 1'in `config`'i de aynı yolda (`config.columns[].merges`).
pub(crate) fn sonuc_duzeylerini_cevir(deger: &mut serde_json::Value) {
    if let Some(config) = deger.get_mut("config") {
        her_oge(config, "columns", |c| {
            if let Some(m) = c.get_mut("merges") {
                birlestirmeleri_cevir(m);
            }
        });
    }
    her_oge(deger, "degiskenler", |d| her_oge(d, "levels", duzey_cevir));
    if let Some(plan) = deger.get_mut("plan") {
        her_oge(plan, "tabakalar", |t| {
            if let Some(e) = t.get_mut("etiket") {
                etiket_cevir(e);
            }
        });
        her_oge(plan, "birlesmeler", |b| {
            her_oge(b, "kaynak_etiketler", etiket_cevir);
            if let Some(e) = b.get_mut("hedef_etiket") {
                etiket_cevir(e);
            }
        });
    }
    her_oge(deger, "uyarilar", |u| {
        match u.get("kod").and_then(serde_json::Value::as_str) {
            Some("TABAKA_BIRLESTIRILDI") => {
                her_oge(u, "ozgun", etiket_cevir);
                if let Some(e) = u.get_mut("hedef") {
                    etiket_cevir(e);
                }
            }
            Some("NADIR_DUZEY") => her_oge(u, "duzeyler", duzey_cevir),
            _ => {}
        }
    });
}

/// Sürüm 1–2 şablon JSON'unun birleştirmelerindeki Türkçe makine değerlerini işaretli düzeye
/// çevirir (`sonuc_duzeylerini_cevir` ile aynı kural).
pub(crate) fn sablon_duzeylerini_cevir(deger: &mut serde_json::Value) {
    her_oge(deger, "sutunlar", |s| {
        if let Some(m) = s.get_mut("birlestirmeler") {
            birlestirmeleri_cevir(m);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rol_cevir_tablosu() {
        let e = |tur, dengelensin, esit_dagit, kimlik| EskiRol {
            tur,
            dengelensin,
            esit_dagit,
            kimlik,
        };
        let tablo = [
            (RolV1::Id, e(None, false, false, true)),
            (RolV1::Numeric, e(Some(Tur::Sayi), true, false, false)),
            (
                RolV1::Categorical,
                e(Some(Tur::Secenek), true, false, false),
            ),
            (RolV1::Stratum, e(Some(Tur::Secenek), true, true, false)),
            (RolV1::Unused, e(None, false, false, false)),
        ];
        for (r, beklenen) in tablo {
            assert_eq!(rol_cevir(r), beklenen, "{r:?}");
        }
    }

    #[test]
    fn rol_metinleri() {
        for (m, r) in [
            ("\"id\"", RolV1::Id),
            ("\"numeric\"", RolV1::Numeric),
            ("\"categorical\"", RolV1::Categorical),
            ("\"stratum\"", RolV1::Stratum),
            ("\"unused\"", RolV1::Unused),
        ] {
            assert_eq!(serde_json::from_str::<RolV1>(m).unwrap(), r);
        }
    }

    fn json(sutunlar: &str) -> serde_json::Value {
        serde_json::from_str(&format!(
            r#"{{"input_name":"x.xlsx","sheet":"S","header_row":1,"columns":[{sutunlar}],"n_t":2,"n_c":2,"group_labels":["Deney","Kontrol"],"p_a":"0.01","missing":"exclude_rows","seed":"7","created_at_unix_ms":5}}"#
        ))
        .unwrap()
    }

    #[test]
    fn tabaka_ve_birlestirme_cevrilir() {
        let c = v1_yapilandirma(json(
            r#"{"index":0,"header":"No","role":"id","merges":[]},
               {"index":1,"header":"Okul","role":"stratum","merges":[{"from":["A","a"],"to":"A"}],"ondalik_ayirici":"virgul"},
               {"index":2,"header":"Tarih","role":"unused","merges":[]}"#,
        ))
        .unwrap();
        assert_eq!(c.kimlik_sutunu, Some(0));
        assert_eq!(c.alfa, Alfa::A05);
        assert_eq!(
            (c.p_a, c.missing, c.seed),
            (AcceptanceProb::P01, MissingMethod::ExcludeRows, 7)
        );
        let okul = &c.columns[1];
        assert_eq!(
            (okul.tur, okul.dengelensin, okul.esit_dagit),
            (Tur::Secenek, true, true)
        );
        assert_eq!(okul.merges.len(), 1);
        assert_eq!(okul.ondalik_ayirici, OndalikAyirici::Virgul);
        assert_eq!(c.columns[2].tur, Tur::Kullanilamaz);
        c.dogrula().unwrap();
    }

    #[test]
    fn kimliksiz_ve_bilinmeyen_alan() {
        let c = v1_yapilandirma(json(
            r#"{"index":0,"header":"Yaş","role":"numeric","merges":[]}"#,
        ))
        .unwrap();
        assert_eq!(c.kimlik_sutunu, None);
        let e = v1_yapilandirma(json(
            r#"{"index":0,"header":"Yaş","role":"numeric","merges":[],"tur":"sayi"}"#,
        ))
        .unwrap_err();
        assert_eq!(e.kod(), "PARAMETRELER_OKUNAMADI");
    }
}
