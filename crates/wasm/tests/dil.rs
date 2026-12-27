//! Sonuç dosyasının dili (spec §4.1, §11, §12/4; plan Görev 11): `finish` her α için aynı atamanın
//! Türkçe ve İngilizce dosyasını verir. Dosyanın dili atamayı değiştirmez: Parametreler'deki
//! `atama` iki dilde bayt bayt aynıdır; Atama sayfasında yalnızca dile bağlı değerler değişir.

#[path = "../../core/tests/ortak/mod.rs"]
mod ortak;

use calamine::{Data, Reader, Xlsx, open_workbook_from_rs};
use equiset_core::Role::{Categorical, Id, Numeric, Unused};
use equiset_core::io::sayfa::{SayfaGorevi, sayfa_bul};
use equiset_core::metin::{EN, TR};
use equiset_core::{
    AcceptanceProb, Alfa, AllocationConfig, Dil, MissingMethod, VARSAYILAN_ETIKETLER_EN,
    VARSAYILAN_ETIKETLER_TR, alfa_ile, parametreler_oku, parse_sheet, sonuc_yaz,
};
use equiset_wasm::SonucView;
use equiset_wasm::ic::atayici_yeni;
use ortak::{kimlik, sutunlar};
use std::io::Cursor;

const KUCUK: &[u8] = include_bytes!("../../../testdata/ornek-kucuk.xlsx");
const SAYFA: &str = "Katılımcılar";

/// `ornek_kucuk` senaryosu (25 kişi, 12 + 12: bir kişi gruplara alınmaz), verilen arayüz diliyle
/// ve Türkçe varsayılan adlarla.
fn yapilandirma(dil: Dil) -> String {
    yapilandirma_adlarla(dil, VARSAYILAN_ETIKETLER_TR)
}

fn yapilandirma_adlarla(dil: Dil, adlar: (&str, &str)) -> String {
    let p = parse_sheet(KUCUK, SAYFA, 1).unwrap();
    let roller = [Id, Numeric, Categorical, Unused, Unused, Unused];
    let c = AllocationConfig {
        input_name: "dil.xlsx".into(),
        sheet: SAYFA.into(),
        header_row: 1,
        kimlik_sutunu: kimlik(&roller),
        columns: sutunlar(&p.headers, &roller),
        n_t: 12,
        n_c: 12,
        group_labels: (adlar.0.into(), adlar.1.into()),
        p_a: AcceptanceProb::P05,
        alfa: Alfa::A05,
        missing: MissingMethod::MeanIndicator,
        seed: 1,
        created_at_unix_ms: 1_700_000_000_000,
        dil,
    };
    serde_json::to_string(&c).unwrap()
}

fn sonuc(dil: Dil) -> SonucView {
    sonuc_json(&yapilandirma(dil))
}

fn sonuc_json(json: &str) -> SonucView {
    let mut a = atayici_yeni(KUCUK, json).unwrap();
    assert!(a.step(u32::MAX).unwrap().kabul);
    a.finish().unwrap()
}

fn atama_sayfasi(xlsx: &[u8]) -> Vec<Vec<Data>> {
    let mut wb: Xlsx<_> = open_workbook_from_rs(Cursor::new(xlsx)).unwrap();
    let ad = sayfa_bul(&wb, SayfaGorevi::Atama, None).unwrap();
    let r = wb.worksheet_range(&ad).unwrap();
    r.rows().map(<[Data]>::to_vec).collect()
}

#[test]
fn varsayilan_etiketler_iki_dilde() {
    // Değerler arayüzün çiftiyle tek denetimde bağlıdır (crates/core/tests/metin.rs,
    // `varsayilan_grup_adlari_arayuzle_ayni`; K6, proje sahibi 27 Aralık 2026).
    assert_ne!(VARSAYILAN_ETIKETLER_TR, VARSAYILAN_ETIKETLER_EN);
    assert_eq!(
        VARSAYILAN_ETIKETLER_TR,
        (TR.grup.varsayilan_deney, TR.grup.varsayilan_kontrol)
    );
    assert_eq!(
        VARSAYILAN_ETIKETLER_EN,
        (EN.grup.varsayilan_deney, EN.grup.varsayilan_kontrol)
    );
}

/// Bir atamanın TR ve EN dosyasını karşılaştırır: Parametreler'de fark yalnızca `dil`, (adlar
/// varsayılan çiftse) grup adları ve dosyanın dilinde yazılan adlarda (sayfa adları, eklenen Atama
/// sütunlarının adları; plan Görev 13); `atama` bu karşılaştırmanın içindedir, bayt bayt aynı.
/// Atama sayfasında farklı her hücre bir dile bağlı değerin, eklenen sütun adının ya da varsayılan
/// grup adının iki dildeki yazımı. Her α'nın dosyasında tam bir atanmayan kişi vardır.
fn karsilastir(s: &SonucView, adlar_tr: (&str, &str), adlar_en: (&str, &str)) {
    for (o, alfa) in s.sonuclar.iter().zip(Alfa::HEPSI) {
        assert_ne!(o.xlsx_tr, o.xlsx_en, "{}", o.alfa);
        let p_tr = parametreler_oku(&o.xlsx_tr).unwrap();
        let p_en = parametreler_oku(&o.xlsx_en).unwrap();
        assert_eq!(p_tr.config.dil, Dil::Tr);
        assert_eq!(p_en.config.dil, Dil::En);
        assert_eq!(p_tr.config.alfa, alfa);
        let etiket = |p: &(String, String)| (p.0.clone(), p.1.clone());
        assert_eq!(
            etiket(&p_tr.config.group_labels),
            (adlar_tr.0.into(), adlar_tr.1.into())
        );
        assert_eq!(
            etiket(&p_en.config.group_labels),
            (adlar_en.0.into(), adlar_en.1.into())
        );
        // Dosyanın dilinde yazılan adlar: sayfalar ve eklenen Atama sütunları.
        let gorevler = [
            SayfaGorevi::Atama,
            SayfaGorevi::Denge,
            SayfaGorevi::Parametreler,
            SayfaGorevi::ApaTr,
            SayfaGorevi::ApaEn,
        ];
        for (p, dil) in [(&p_tr, Dil::Tr), (&p_en, Dil::En)] {
            for g in gorevler {
                assert_eq!(p.sayfalar[&g], g.varsayilan_ad(dil), "{dil:?} {g:?}");
            }
        }
        let sutunlar = |p: &equiset_core::SonucParametreleri| {
            let s = &p.atama_sutunlari;
            [
                s.satir_no.clone(),
                s.grup.clone(),
                s.tabaka.clone(),
                s.neden.clone(),
            ]
        };
        let ek_tr = [
            TR.excel.satir_no,
            TR.excel.grup,
            TR.excel.tabaka,
            TR.excel.neden,
        ];
        let ek_en = [
            EN.excel.satir_no,
            EN.excel.grup,
            EN.excel.tabaka,
            EN.excel.neden,
        ];
        assert_eq!(sutunlar(&p_tr), ek_tr.map(String::from));
        assert_eq!(sutunlar(&p_en), ek_en.map(String::from));
        let mut p = p_en.clone();
        p.config.dil = Dil::Tr;
        p.config.group_labels = p_tr.config.group_labels.clone();
        p.sayfalar = p_tr.sayfalar.clone();
        p.atama_sutunlari = p_tr.atama_sutunlari.clone();
        p.atama_basliklari = p_tr.atama_basliklari.clone();
        assert_eq!(p, p_tr, "{}", o.alfa);

        let mut ceviriler = vec![
            (TR.deger.atanmadi, EN.deger.atanmadi),
            (TR.deger.eksik_veri, EN.deger.eksik_veri),
            (TR.deger.secilmedi, EN.deger.secilmedi),
            (TR.deger.tum_katilimcilar, EN.deger.tum_katilimcilar),
            (adlar_tr.0, adlar_en.0),
            (adlar_tr.1, adlar_en.1),
        ];
        ceviriler.extend(ek_tr.into_iter().zip(ek_en));
        let (a_tr, a_en) = (atama_sayfasi(&o.xlsx_tr), atama_sayfasi(&o.xlsx_en));
        assert_eq!(a_tr.len(), a_en.len());
        let mut atanmayan = 0;
        for (s_tr, s_en) in a_tr.iter().zip(&a_en) {
            assert_eq!(s_tr.len(), s_en.len());
            for (h_tr, h_en) in s_tr.iter().zip(s_en) {
                if h_tr == h_en {
                    continue;
                }
                let cift = match (h_tr, h_en) {
                    (Data::String(t), Data::String(e)) => (t.as_str(), e.as_str()),
                    d => panic!("dile bağlı olmayan hücre değişti: {d:?}"),
                };
                assert!(
                    ceviriler.iter().any(|&(t, e)| cift == (t, e)),
                    "beklenmeyen fark: {cift:?}"
                );
                if cift.0 == TR.deger.atanmadi {
                    atanmayan += 1;
                }
            }
        }
        // Atanmayan bir kişi var: Grup hücresi her α'nın dosyasında dile göre değişir.
        assert_eq!(atanmayan, 1, "{}", o.alfa);
    }
}

#[test]
fn iki_dilin_dosyasi_ayni_atama() {
    let s = sonuc(Dil::Tr);
    // Türkçe varsayılan çift İngilizce dosyada İngilizce çifte döner (spec §12/4, seçenek (b)).
    karsilastir(&s, VARSAYILAN_ETIKETLER_TR, VARSAYILAN_ETIKETLER_EN);
    // Türkçe dosya çekirdeğin Türkçe yazımıyla aynı (Türkçe altınlar değişmez).
    let mut r =
        equiset_core::Allocator::new(KUCUK, serde_json::from_str(&yapilandirma(Dil::Tr)).unwrap())
            .unwrap();
    assert!(r.step(u32::MAX).unwrap().accepted);
    let r = r.finish().unwrap();
    for (o, alfa) in s.sonuclar.iter().zip(Alfa::HEPSI) {
        assert_eq!(o.xlsx_tr, sonuc_yaz(&alfa_ile(&r, alfa)).unwrap());
    }
}

#[test]
fn ozel_adlar_iki_dilde_oldugu_gibi_kalir() {
    let adlar = ("Uygulama", "Karşılaştırma");
    karsilastir(
        &sonuc_json(&yapilandirma_adlarla(Dil::Tr, adlar)),
        adlar,
        adlar,
    );
    // Yalnızca biri varsayılan olan çift de varsayılan sayılmaz.
    let karisik = ("Deney", "Control");
    karsilastir(
        &sonuc_json(&yapilandirma_adlarla(Dil::En, karisik)),
        karisik,
        karisik,
    );
}

/// APA JSON'undaki (`ApaUcBicim`) her biçimin grup sütunlarının başlıkları.
fn apa_grup_sutunlari(apa: &str) -> Vec<(String, String, String)> {
    let v: serde_json::Value = serde_json::from_str(apa).unwrap();
    let hucre = |h: &serde_json::Value| -> String {
        h.as_array()
            .unwrap()
            .iter()
            .map(|p| p["metin"].as_str().unwrap())
            .collect()
    };
    ["tr_virgul", "tr_nokta", "en"]
        .into_iter()
        .map(|b| {
            let ust = &v[b]["ust_baslik"];
            (b.to_string(), hucre(&ust[1]), hucre(&ust[2]))
        })
        .collect()
}

#[test]
fn apa_tablolari_varsayilan_ciftte_tablonun_dilinde() {
    // Görev 13b (proje sahibi, 27 Aralık 2026): varsayılan çiftte her APA tablosu kendi dilinin
    // çiftini kullanır, dosyanın dilinden bağımsız (önizleme ve "Tabloyu kopyala" bu JSON'dan).
    let (tr, en) = (VARSAYILAN_ETIKETLER_TR, VARSAYILAN_ETIKETLER_EN);
    let beklenen = |b: &str| if b == "en" { en } else { tr };
    for s in [
        sonuc(Dil::Tr),
        sonuc_json(&yapilandirma_adlarla(Dil::En, en)),
    ] {
        for o in &s.sonuclar {
            for apa in [&o.apa_tr, &o.apa_en] {
                for (b, d, k) in apa_grup_sutunlari(apa) {
                    assert_eq!((d.as_str(), k.as_str()), beklenen(&b), "{b} {}", o.alfa);
                }
            }
        }
    }
    let ozel = ("Uygulama", "Karşılaştırma");
    for o in &sonuc_json(&yapilandirma_adlarla(Dil::Tr, ozel)).sonuclar {
        assert_eq!(o.apa_tr, o.apa_en, "{}", o.alfa);
        for (b, d, k) in apa_grup_sutunlari(&o.apa_tr) {
            assert_eq!((d.as_str(), k.as_str()), ozel, "{b} {}", o.alfa);
        }
    }
}

#[test]
fn atamanin_yapildigi_dil_dosyalari_degistirmez() {
    // Arayüz dili atamadan sonra değişebilir: Türkçe arayüzde Türkçe çiftle ve İngilizce arayüzde
    // İngilizce çiftle yapılan aynı atamanın iki dildeki dosyaları ve APA tabloları aynıdır.
    let tr = sonuc(Dil::Tr);
    let en = sonuc_json(&yapilandirma_adlarla(Dil::En, VARSAYILAN_ETIKETLER_EN));
    for (a, b) in tr.sonuclar.iter().zip(&en.sonuclar) {
        assert_eq!(a.xlsx_tr, b.xlsx_tr, "{}", a.alfa);
        assert_eq!(a.xlsx_en, b.xlsx_en, "{}", a.alfa);
        assert_eq!(a.apa_tr, b.apa_tr, "{}", a.alfa);
        assert_eq!(a.apa_en, b.apa_en, "{}", a.alfa);
    }
}
