//! `SayfaAnalizi`, `girdiOzeti` ve şablon bağlamalarının JS dışı iç işlevleri (yerel rlib testi).

#[path = "../../core/tests/ortak/mod.rs"]
mod ortak;

use equiset_core::Role::{Categorical, Id, Numeric, Unused};
use equiset_core::{
    AcceptanceProb, Alfa, AllocationConfig, ColumnSpec, EslesmeDurumu, KalanKisi, MissingMethod,
    Sablon, SablonEslesmesi, encode, parse_sheet,
};
use equiset_wasm::ic::{
    IcSayfaAnalizi, analiz_json, atayici_yeni, girdi_ozeti_metni, sablon_oku_json,
    sablon_yapilandirmadan_json, sablon_yaz_metni,
};
use ortak::kimlik;

const KUCUK: &[u8] = include_bytes!("../../../testdata/ornek-kucuk.xlsx");
const EKSIK: &[u8] = include_bytes!("../../../testdata/eksik-veri.xlsx");
const SAYFA: &str = "Katılımcılar";

fn sutunlar(b: &[u8], sayfa: &str, roller: &[equiset_core::Role]) -> Vec<ColumnSpec> {
    let p = parse_sheet(b, sayfa, 1).unwrap();
    ortak::sutunlar(&p.headers, roller)
}

fn yapilandirma(
    b: &[u8],
    sayfa: &str,
    roller: &[equiset_core::Role],
    eksik: MissingMethod,
) -> AllocationConfig {
    AllocationConfig {
        input_name: "altin.xlsx".into(),
        sheet: sayfa.into(),
        header_row: 1,
        kimlik_sutunu: kimlik(roller),
        columns: sutunlar(b, sayfa, roller),
        n_t: 10,
        n_c: 10,
        group_labels: ("Deney".into(), "Kontrol".into()),
        p_a: AcceptanceProb::P05,
        alfa: Alfa::A05,
        missing: eksik,
        seed: 1,
        created_at_unix_ms: 1_700_000_000_000,
        dil: equiset_core::Dil::Tr,
    }
}

fn kucuk() -> AllocationConfig {
    yapilandirma(
        KUCUK,
        SAYFA,
        &[Id, Numeric, Categorical, Unused, Unused, Unused],
        MissingMethod::MeanIndicator,
    )
}

#[test]
fn sema_analyze_sheet_ile_ayni() {
    let s = IcSayfaAnalizi::yeni(KUCUK, SAYFA, 1).unwrap();
    assert_eq!(s.sema().unwrap(), analiz_json(KUCUK, SAYFA, 1).unwrap());
}

fn eksik_sayfa() -> String {
    let wb = equiset_core::inspect(EKSIK).unwrap();
    wb.sheets[0].name.clone()
}

#[test]
fn kalan_kisi_json() {
    let sayfa = eksik_sayfa();
    let p = parse_sheet(EKSIK, &sayfa, 1).unwrap();
    let mut roller = vec![Unused; p.headers.len()];
    roller[0] = Id;
    for r in roller.iter_mut().skip(1).take(2) {
        *r = Numeric;
    }
    let c = yapilandirma(EKSIK, &sayfa, &roller, MissingMethod::ExcludeRows);
    let istek = serde_json::json!({ "columns": c.columns, "missing": c.missing }).to_string();
    let s = IcSayfaAnalizi::yeni(EKSIK, &sayfa, 1).unwrap();
    let k: KalanKisi = serde_json::from_str(&s.kalan_kisi(&istek).unwrap()).unwrap();
    let (m, _) = encode(&p, &c).unwrap();
    assert_eq!(k.kalan as usize, m.persons.len());
    assert_eq!(k.eksik_nedeniyle as usize, m.excluded.len());
    assert!(k.eksik_nedeniyle > 0, "veri eksik içermeli");
    let ham: serde_json::Value = serde_json::from_str(&s.kalan_kisi(&istek).unwrap()).unwrap();
    assert!(ham["kalan"].is_number() && ham["eksik_nedeniyle"].is_number());
}

#[test]
fn kalan_kisi_bilinmeyen_alan() {
    let c = kucuk();
    let istek =
        serde_json::json!({ "columns": c.columns, "missing": c.missing, "fazla": 1 }).to_string();
    let s = IcSayfaAnalizi::yeni(KUCUK, SAYFA, 1).unwrap();
    assert_eq!(
        s.kalan_kisi(&istek).unwrap_err().kod,
        "GECERSIZ_YAPILANDIRMA"
    );
    assert_eq!(s.kalan_kisi("{").unwrap_err().kod, "GECERSIZ_YAPILANDIRMA");
}

#[test]
fn girdi_ozeti_parametrelerle_ayni() {
    let mut a = atayici_yeni(KUCUK, &serde_json::to_string(&kucuk()).unwrap()).unwrap();
    assert!(a.step(u32::MAX).unwrap().kabul);
    let xlsx = a.finish().unwrap().sonuclar.swap_remove(0).xlsx_tr;
    let p = equiset_core::parametreler_oku(&xlsx).unwrap();
    let ozet = girdi_ozeti_metni(KUCUK);
    assert_eq!(ozet.len(), 64);
    assert!(ozet.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f')));
    assert_eq!(ozet, p.girdi_sha256);
}

#[test]
fn sablon_xlsx_gidis() {
    let mut a = atayici_yeni(KUCUK, &serde_json::to_string(&kucuk()).unwrap()).unwrap();
    assert!(a.step(u32::MAX).unwrap().kabul);
    let sonuclar = a.finish().unwrap().sonuclar;
    // Sonuç dosyasından okunan şablon o dosyanın α'sını taşır.
    for (o, alfa) in sonuclar.iter().zip(Alfa::HEPSI) {
        let sablon: Sablon = serde_json::from_str(&sablon_oku_json(&o.xlsx_tr).unwrap()).unwrap();
        assert_eq!(sablon.alfa, alfa);
    }
    let sablon_json = sablon_oku_json(&sonuclar[0].xlsx_tr).unwrap();
    let sablon: Sablon = serde_json::from_str(&sablon_json).unwrap();
    assert_eq!(sablon.sutunlar.len(), 6);
    let s = IcSayfaAnalizi::yeni(KUCUK, SAYFA, 1).unwrap();
    let e: SablonEslesmesi =
        serde_json::from_str(&s.sablon_eslestir(&sablon_json).unwrap()).unwrap();
    assert_eq!(e.sutunlar.len(), 6);
    assert!(e.sutunlar.iter().all(|c| c.durum == EslesmeDurumu::Eslesen));
    assert!(e.dosyada_olmayan.is_empty());
}

#[test]
fn sablon_yaz_yapilandirmadan_gidis() {
    let c = serde_json::to_string(&kucuk()).unwrap();
    let k = kucuk();
    // Şablona yapılandırmanınki değil, parametre olarak verilen α (seçili α) yazılır.
    for alfa in Alfa::HEPSI {
        let metin_alfa = serde_json::to_value(alfa).unwrap();
        let sablon_json = sablon_yapilandirmadan_json(&c, metin_alfa.as_str().unwrap()).unwrap();
        let metin = sablon_yaz_metni(&sablon_json).unwrap();
        assert!(metin.ends_with('\n'));
        let geri: Sablon =
            serde_json::from_str(&sablon_oku_json(metin.as_bytes()).unwrap()).unwrap();
        assert_eq!(geri, Sablon::yapilandirmadan(&k, alfa));
        assert_eq!(geri.alfa, alfa);
    }
    assert_eq!(
        sablon_yapilandirmadan_json("{", "0.05").unwrap_err().kod,
        "GECERSIZ_YAPILANDIRMA"
    );
    for gecersiz in ["0.02", "0,05", "", "0.050"] {
        assert_eq!(
            sablon_yapilandirmadan_json(&c, gecersiz).unwrap_err().kod,
            "GECERSIZ_YAPILANDIRMA",
            "{gecersiz:?}"
        );
    }
}

#[test]
fn sablon_hata_kodlari() {
    assert_eq!(sablon_oku_json(b"{").unwrap_err().kod, "SABLON_OKUNAMADI");
    let sablon =
        sablon_yapilandirmadan_json(&serde_json::to_string(&kucuk()).unwrap(), "0.05").unwrap();
    let yeni = sablon.replace("\"sablon_surumu\":3", "\"sablon_surumu\":4");
    assert_ne!(yeni, sablon);
    assert_eq!(
        sablon_oku_json(yeni.as_bytes()).unwrap_err().kod,
        "SABLON_SURUMU_YENI"
    );
    let s = IcSayfaAnalizi::yeni(KUCUK, SAYFA, 1).unwrap();
    assert_eq!(s.sablon_eslestir("{").unwrap_err().kod, "SABLON_OKUNAMADI");
    assert_eq!(
        s.sablon_eslestir(&yeni).unwrap_err().kod,
        "SABLON_SURUMU_YENI"
    );
    assert_eq!(
        sablon_yaz_metni(&yeni).unwrap_err().kod,
        "SABLON_SURUMU_YENI"
    );
}
