//! Atama dilden bağımsızdır (spec §11; plan Görev 13): aynı girdi, ayar ve tohumla Türkçe ve
//! İngilizce sonuç dosyalarında yapılandırma JSON'undaki `atama` bayt bayt aynıdır. Altın
//! senaryoların her biri (`altin_senaryolari::hepsi`) iki arayüz dilinde ayrı ayrı koşturulur.

mod altin_senaryolari;

use altin_senaryolari::{AltinSenaryo, ata, dilde, hepsi};
use calamine::{Data, Reader, Xlsx, open_workbook_from_rs};
use equiset_core::io::sayfa::parametreler_sayfasi;
use equiset_core::io::sonuc::sonuc_yaz;
use equiset_core::{Dil, parametreler_oku};
use std::io::Cursor;

/// Parametreler'deki yapılandırma JSON'u: `yapilandirma_json_N` parçaları sırayla birleştirilir.
fn yapilandirma_json(xlsx: &[u8]) -> serde_json::Value {
    let mut wb: Xlsx<_> = open_workbook_from_rs(Cursor::new(xlsx.to_vec())).unwrap();
    let ad = parametreler_sayfasi(&mut wb).unwrap();
    let r = wb.worksheet_range(&ad).unwrap();
    let mut parcalar: Vec<(u32, String)> = r
        .rows()
        .filter_map(|s| match (&s[0], &s[2]) {
            (Data::String(a), Data::String(c)) => a
                .strip_prefix("yapilandirma_json_")
                .map(|n| (n.parse().unwrap(), c.clone())),
            _ => None,
        })
        .collect();
    parcalar.sort_by_key(|(n, _)| *n);
    let tam: String = parcalar.into_iter().map(|(_, p)| p).collect();
    serde_json::from_str(&tam).unwrap()
}

/// `atama` alanının JSON metni (kişi başına grup, M, çekim …).
fn atama_metni(xlsx: &[u8]) -> String {
    let v = yapilandirma_json(xlsx);
    assert!(v["atama"].is_object());
    serde_json::to_string(&v["atama"]).unwrap()
}

fn iki_dilde(s: &AltinSenaryo) -> (Vec<u8>, Vec<u8>) {
    let tr = ata(s.ad, s.bayt, dilde(&s.config, Dil::Tr));
    let en = ata(s.ad, s.bayt, dilde(&s.config, Dil::En));
    (sonuc_yaz(&tr).unwrap(), sonuc_yaz(&en).unwrap())
}

/// Türkçe arayüzde ve İngilizce arayüzde ayrı ayrı yapılan atama: `atama` bayt bayt aynı; dosyalar
/// dile göre ayrışır. Yapılandırmada yalnızca `dil` ve (varsayılan çift olduğu için) grup adları
/// farklıdır; ölçüt, tabaka planı ve kodlama aynıdır.
#[test]
fn altin_senaryolarinda_atama_iki_dilde_ayni() {
    let senaryolar = hepsi();
    assert_eq!(senaryolar.len(), 6);
    for s in &senaryolar {
        let (tr, en) = iki_dilde(s);
        assert_ne!(tr, en, "{}", s.ad);
        assert_eq!(atama_metni(&tr), atama_metni(&en), "{}", s.ad);

        let (p_tr, p_en) = (
            parametreler_oku(&tr).unwrap(),
            parametreler_oku(&en).unwrap(),
        );
        assert_eq!(p_tr.config.dil, Dil::Tr, "{}", s.ad);
        assert_eq!(p_en.config.dil, Dil::En, "{}", s.ad);
        assert_eq!(p_tr.atama, p_en.atama, "{}", s.ad);
        assert_eq!(p_tr.atama.m.to_bits(), p_en.atama.m.to_bits(), "{}", s.ad);
        assert_eq!(p_tr.kriter, p_en.kriter, "{}", s.ad);
        assert_eq!(p_tr.plan, p_en.plan, "{}", s.ad);
        assert_eq!(p_tr.degiskenler, p_en.degiskenler, "{}", s.ad);
        assert_eq!(p_tr.uyarilar, p_en.uyarilar, "{}", s.ad);
        let mut c = p_en.config.clone();
        c.dil = Dil::Tr;
        c.group_labels = p_tr.config.group_labels.clone();
        assert_eq!(c, p_tr.config, "{}", s.ad);
    }
}

/// Dil atamadan sonra değişebilir (Sonuç ekranında): Türkçe arayüzde yapılan atamanın İngilizce
/// dosyası (`finish`in yaptığı gibi `config.dil` ve varsayılan grup adları değişir), İngilizce
/// arayüzde yapılan atamanın dosyasıyla bayt bayt aynıdır.
#[test]
fn atamadan_sonra_dil_degisince_dosya_ayni() {
    for s in hepsi() {
        let mut tr = ata(s.ad, s.bayt, dilde(&s.config, Dil::Tr));
        let en = ata(s.ad, s.bayt, dilde(&s.config, Dil::En));
        tr.config = dilde(&tr.config, Dil::En);
        assert_eq!(sonuc_yaz(&tr).unwrap(), sonuc_yaz(&en).unwrap(), "{}", s.ad);
    }
}
