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

/// `ornek_kucuk` senaryosu (25 kişi, 12 + 12: bir kişi gruplara alınmaz), verilen arayüz diliyle.
fn yapilandirma(dil: Dil) -> String {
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
        group_labels: ("Deney".into(), "Kontrol".into()),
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
    let mut a = atayici_yeni(KUCUK, &yapilandirma(dil)).unwrap();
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
    assert_eq!(VARSAYILAN_ETIKETLER_TR, ("Deney", "Kontrol"));
    // İngilizce çift taslaktır (spec §4.3; kesin metni proje sahibi verir, plan Görev 12).
    assert_eq!(VARSAYILAN_ETIKETLER_EN, ("Treatment", "Control"));
    assert_eq!(
        VARSAYILAN_ETIKETLER_TR,
        (TR.grup.varsayilan_deney, TR.grup.varsayilan_kontrol)
    );
    assert_eq!(
        VARSAYILAN_ETIKETLER_EN,
        (EN.grup.varsayilan_deney, EN.grup.varsayilan_kontrol)
    );
}

#[test]
fn iki_dilin_dosyasi_ayni_atama() {
    let s = sonuc(Dil::Tr);
    // Atanmayan bir kişi var: Grup hücresi dile göre değişir.
    let mut atanmayan = 0;
    for (o, alfa) in s.sonuclar.iter().zip(Alfa::HEPSI) {
        assert_ne!(o.xlsx_tr, o.xlsx_en, "{}", o.alfa);
        let p_tr = parametreler_oku(&o.xlsx_tr).unwrap();
        let p_en = parametreler_oku(&o.xlsx_en).unwrap();
        assert_eq!(p_tr.config.dil, Dil::Tr);
        assert_eq!(p_en.config.dil, Dil::En);
        assert_eq!(p_tr.config.alfa, alfa);
        // `atama` (kişi başına grup) bayt bayt aynı.
        assert_eq!(
            serde_json::to_string(&p_tr.atama).unwrap(),
            serde_json::to_string(&p_en.atama).unwrap(),
            "{}",
            o.alfa
        );
        // Parametreler'in geri kalanında fark yalnızca `dil`.
        let mut p = p_en.clone();
        p.config.dil = Dil::Tr;
        assert_eq!(p, p_tr, "{}", o.alfa);

        // Atama sayfası: aynı biçim; farklı her hücre bir dile bağlı değerin iki dildeki yazımı.
        let ceviriler = [
            (TR.deger.atanmadi, EN.deger.atanmadi),
            (TR.deger.eksik_veri, EN.deger.eksik_veri),
            (TR.deger.secilmedi, EN.deger.secilmedi),
            (TR.deger.tum_katilimcilar, EN.deger.tum_katilimcilar),
        ];
        let (a_tr, a_en) = (atama_sayfasi(&o.xlsx_tr), atama_sayfasi(&o.xlsx_en));
        assert_eq!(a_tr.len(), a_en.len());
        atanmayan = 0;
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
        // Türkçe dosya çekirdeğin Türkçe yazımıyla aynı (Türkçe altınlar değişmez).
        let mut r = equiset_core::Allocator::new(
            KUCUK,
            serde_json::from_str(&yapilandirma(Dil::Tr)).unwrap(),
        )
        .unwrap();
        assert!(r.step(u32::MAX).unwrap().accepted);
        let r = r.finish().unwrap();
        assert_eq!(o.xlsx_tr, sonuc_yaz(&alfa_ile(&r, alfa)).unwrap());
    }
    assert_eq!(atanmayan, 1);
}

#[test]
fn atamanin_yapildigi_dil_dosyalari_degistirmez() {
    // Arayüz dili atamadan sonra değişebilir: iki dilin dosyası, atama hangi dilde yapılmış olursa
    // olsun aynıdır.
    let (tr, en) = (sonuc(Dil::Tr), sonuc(Dil::En));
    for (a, b) in tr.sonuclar.iter().zip(&en.sonuclar) {
        assert_eq!(a.xlsx_tr, b.xlsx_tr, "{}", a.alfa);
        assert_eq!(a.xlsx_en, b.xlsx_en, "{}", a.alfa);
        assert_eq!(a.apa, b.apa, "{}", a.alfa);
    }
}
