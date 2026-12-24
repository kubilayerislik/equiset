//! Sayfaları bulma (spec §4.2, §4.5): Parametreler içeriğinden, öteki sayfalar görevle
//! (eşleme → Türkçe varsayılan ad → İngilizce varsayılan ad). Sentetik veri.
#![allow(dead_code)]

mod senaryolar;

use calamine::{Data, Reader, Xlsx, open_workbook_from_rs};
use equiset_core::Role::{Categorical, Id, Numeric, Unused};
use equiset_core::io::sayfa::{SayfaBulunamadi, SayfaGorevi, parametreler_sayfasi, sayfa_bul};
use equiset_core::io::sonuc::{
    SAYFA_APA_EN, SAYFA_APA_TR, SAYFA_ATAMA, SAYFA_DENGE, SAYFA_PARAMETRELER, sonuc_yaz,
};
use equiset_core::metin::{EN, TR};
use equiset_core::{AcceptanceProb, parametreler_oku};
use rust_xlsxwriter::Workbook;
use senaryolar::{atayici, testdata, yapilandirma};
use std::collections::BTreeMap;
use std::io::Cursor;

const SURUMLER: [&str; 3] = [
    "surumler/v0.1.0-ornek-kucuk-sonuc.xlsx",
    "surumler/v0.2.0-ornek-kucuk-sonuc.xlsx",
    "surumler/v0.3.0-ornek-kucuk-sonuc.xlsx",
];

fn kitap(bayt: &[u8]) -> Xlsx<Cursor<Vec<u8>>> {
    open_workbook_from_rs(Cursor::new(bayt.to_vec())).unwrap()
}

/// Altın `ornek_kucuk` senaryosunun sonuç kitabı (tests/altin.rs ile aynı yapılandırma).
fn ornek_kucuk_xlsx() -> Vec<u8> {
    let b = testdata("ornek-kucuk.xlsx");
    let roller = [Id, Numeric, Categorical, Unused, Unused, Unused];
    let mut c = yapilandirma(&b, "Katılımcılar", &roller, 10, 10, 1);
    c.p_a = AcceptanceProb::P05;
    c.created_at_unix_ms = 1_700_000_000_000;
    sonuc_yaz(&atayici(&b, c).0).unwrap()
}

/// Kitabın bütün sayfalarını, hücre değerleriyle, `adlar`'daki adlarla yeniden yazar
/// (biçim kopyalanmaz; okuyucu yalnızca değerlere bakar).
fn yeniden_adlandir(bayt: &[u8], adlar: &BTreeMap<&str, &str>) -> Vec<u8> {
    let mut kaynak = kitap(bayt);
    let mut wb = Workbook::new();
    for ad in kaynak.sheet_names() {
        let aralik = kaynak.worksheet_range(&ad).unwrap();
        let ws = wb.add_worksheet();
        ws.set_name(adlar.get(ad.as_str()).copied().unwrap_or(&ad))
            .unwrap();
        for (satir, sutun, d) in aralik.used_cells() {
            let (bas_satir, bas_sutun) = aralik.start().unwrap();
            let (s, k) = (bas_satir + satir as u32, (bas_sutun + sutun as u32) as u16);
            match d {
                Data::String(m) => ws.write_string(s, k, m).map(|_| ()),
                Data::Float(f) => ws.write_number(s, k, *f).map(|_| ()),
                Data::Int(i) => ws.write_number(s, k, *i as f64).map(|_| ()),
                Data::Bool(b) => ws.write_boolean(s, k, *b).map(|_| ()),
                Data::Empty => Ok(()),
                d => ws.write_string(s, k, d.to_string()).map(|_| ()),
            }
            .unwrap();
        }
    }
    wb.save_to_buffer().unwrap()
}

fn ad_kitabi(adlar: &[&str]) -> Vec<u8> {
    let mut wb = Workbook::new();
    for ad in adlar {
        wb.add_worksheet().set_name(*ad).unwrap();
    }
    wb.save_to_buffer().unwrap()
}

#[test]
fn varsayilan_adlar_yazicinin_adlariyla_ayni() {
    let t = &TR.sayfa;
    assert_eq!(
        [t.atama, t.denge, t.parametreler, t.apa_tr, t.apa_en],
        [
            SAYFA_ATAMA,
            SAYFA_DENGE,
            SAYFA_PARAMETRELER,
            SAYFA_APA_TR,
            SAYFA_APA_EN
        ]
    );
    let e = &EN.sayfa;
    assert_eq!(
        [e.atama, e.denge, e.parametreler, e.apa_tr, e.apa_en],
        [
            "Assignment",
            "Balance report",
            "Parameters",
            "APA Tablo",
            "APA Table"
        ]
    );
}

#[test]
fn sayfa_gorevi_serde_bicimi() {
    let hepsi = [
        (SayfaGorevi::Atama, "atama"),
        (SayfaGorevi::Denge, "denge"),
        (SayfaGorevi::Parametreler, "parametreler"),
        (SayfaGorevi::ApaTr, "apa_tr"),
        (SayfaGorevi::ApaEn, "apa_en"),
    ];
    for (g, ad) in hepsi {
        assert_eq!(serde_json::to_string(&g).unwrap(), format!("\"{ad}\""));
        assert_eq!(
            serde_json::from_str::<SayfaGorevi>(&format!("\"{ad}\"")).unwrap(),
            g
        );
    }
}

#[test]
fn parametreler_icerikten() {
    // Yayımlanmış sürümlerin dosyaları: üçünde de Parametreler, A sütununda `bicim_surumu`
    // satırıyla bulunur.
    for ad in SURUMLER {
        let mut k = kitap(&testdata(ad));
        assert_eq!(
            parametreler_sayfasi(&mut k).unwrap(),
            "Parametreler",
            "{ad}"
        );
    }

    // Altın dosyanın Parametreler sayfası "Ayarlar" adına yeniden adlandırılmış kopyası.
    let ozgun = ornek_kucuk_xlsx();
    let kopya = yeniden_adlandir(&ozgun, &BTreeMap::from([(SAYFA_PARAMETRELER, "Ayarlar")]));
    let mut k = kitap(&kopya);
    assert!(!k.sheet_names().iter().any(|n| n == SAYFA_PARAMETRELER));
    assert_eq!(parametreler_sayfasi(&mut k).unwrap(), "Ayarlar");
    // Okuyucunun tamamı da adı değişmiş sayfayı okur.
    assert_eq!(
        parametreler_oku(&kopya).unwrap(),
        parametreler_oku(&ozgun).unwrap()
    );

    // Yalnızca adla değil içerikle: "Parametreler" adlı ama `bicim_surumu`'suz bir sayfa
    // atlanır, sonraki içerikli sayfa bulunur.
    let karisik = yeniden_adlandir(
        &ozgun,
        &BTreeMap::from([
            (SAYFA_ATAMA, "Parametreler"),
            (SAYFA_PARAMETRELER, "Ayarlar"),
        ]),
    );
    assert_eq!(
        parametreler_sayfasi(&mut kitap(&karisik)).unwrap(),
        "Ayarlar"
    );
}

#[test]
fn parametreler_yok() {
    // Katılımcı dosyasında `bicim_surumu` satırı yok.
    let mut k = kitap(&testdata("ornek-kucuk.xlsx"));
    let e = parametreler_sayfasi(&mut k).unwrap_err();
    assert_eq!(e.kod(), "PARAMETRELER_OKUNAMADI");
    let m = e.to_string();
    assert!(
        m.contains("Parametreler") && m.contains("Parameters"),
        "ileti iki dildeki adı söylemeli: {m}"
    );
}

#[test]
fn esleme_once_sonra_varsayilan() {
    let esleme = BTreeMap::from([(SayfaGorevi::Atama, "Benim".to_string())]);
    // Eşlemedeki ad varsa o.
    let b = ad_kitabi(&["Atama", "Assignment", "Benim"]);
    assert_eq!(
        sayfa_bul(&kitap(&b), SayfaGorevi::Atama, Some(&esleme)).unwrap(),
        "Benim"
    );
    // Eşlemedeki ad yoksa Türkçe varsayılan ad.
    let b = ad_kitabi(&["Assignment", "Atama"]);
    assert_eq!(
        sayfa_bul(&kitap(&b), SayfaGorevi::Atama, Some(&esleme)).unwrap(),
        "Atama"
    );
    // Türkçe ad da yoksa İngilizce varsayılan ad.
    let b = ad_kitabi(&["Assignment"]);
    assert_eq!(
        sayfa_bul(&kitap(&b), SayfaGorevi::Atama, Some(&esleme)).unwrap(),
        "Assignment"
    );
    // Eşleme yoksa (eski dosyalar) doğrudan varsayılan adlar.
    assert_eq!(
        sayfa_bul(&kitap(&b), SayfaGorevi::Atama, None).unwrap(),
        "Assignment"
    );
    // Eşlemede başka bir görev olması bu görevi etkilemez.
    let b = ad_kitabi(&["Denge raporu", "Benim"]);
    assert_eq!(
        sayfa_bul(&kitap(&b), SayfaGorevi::Denge, Some(&esleme)).unwrap(),
        "Denge raporu"
    );
    // Sürüm dosyalarında her görev varsayılan adıyla bulunur.
    let k = kitap(&testdata(SURUMLER[2]));
    for (g, ad) in [
        (SayfaGorevi::Atama, "Atama"),
        (SayfaGorevi::Denge, "Denge raporu"),
        (SayfaGorevi::Parametreler, "Parametreler"),
        (SayfaGorevi::ApaTr, "APA Tablo"),
        (SayfaGorevi::ApaEn, "APA Table"),
    ] {
        assert_eq!(sayfa_bul(&k, g, None).unwrap(), ad);
    }
}

#[test]
fn hicbiri_yok() {
    let b = ad_kitabi(&["Başka"]);
    let k = kitap(&b);
    let esleme = BTreeMap::from([(SayfaGorevi::Atama, "Benim".to_string())]);
    assert_eq!(
        sayfa_bul(&k, SayfaGorevi::Atama, Some(&esleme)).unwrap_err(),
        SayfaBulunamadi {
            gorev: SayfaGorevi::Atama,
            denenen: vec!["Benim".into(), "Atama".into(), "Assignment".into()],
        }
    );
    // Eşleme yoksa yalnızca iki varsayılan ad.
    assert_eq!(
        sayfa_bul(&k, SayfaGorevi::Denge, None).unwrap_err().denenen,
        vec!["Denge raporu".to_string(), "Balance report".to_string()]
    );
    // Aynı ad bir kez denenir (APA sayfalarının adı iki dilde aynı; eşlemedeki ad
    // varsayılanla aynı olabilir).
    let esleme = BTreeMap::from([(SayfaGorevi::ApaTr, "APA Tablo".to_string())]);
    assert_eq!(
        sayfa_bul(&k, SayfaGorevi::ApaTr, Some(&esleme))
            .unwrap_err()
            .denenen,
        vec!["APA Tablo".to_string()]
    );
}
