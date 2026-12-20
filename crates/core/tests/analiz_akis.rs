//! Analiz modu, Görev 8: uçtan uca analiz akışı (`Analiz::kur` → ön çekim → bloklar → `bitir`).
//!
//! Fikstürler sentetiktir:
//! - `ornek-kucuk`: `testdata/surumler/v0.3.0-ornek-kucuk-sonuc.xlsx` (25 satır; 10 deney,
//!   10 kontrol, 5 atanmadı; tabakasız);
//! - `tabakali-600`: `testdata/tabakali-600.xlsx`, R doğrulamasındaki "tabakali" senaryosunun
//!   yapılandırmasıyla (100/100) test içinde atanır ve sonuç dosyası yazılır.
//!
//! Sonuç sütunu Atama sayfasının en sağına test içinde eklenir. Değerler sabit tohumlu bir
//! üreteçten gelir; etki, Deney satırlarına bilinen bir sabit eklenerek kurulur.

mod senaryolar;

use calamine::{Data, Reader, Xlsx, open_workbook_from_rs};
use equiset_core::Role::{Categorical, Id, Numeric, Stratum, Unused};
use equiset_core::analiz::{
    Analiz, AnalizAlfa, AnalizHatasi, AnalizIstegi, AnalizSonucu, Aralik, BlokSonucu, FarkTuru,
    SonucTuru, TauYokNedeni, analiz_dosyasi_oku,
};
use equiset_core::{Allocator, sonuc_yaz};
use rand_chacha::ChaCha20Rng;
use rand_chacha::rand_core::SeedableRng;
use rust_xlsxwriter::{Format, Formula, Workbook};
use std::io::Cursor;

/// Sonuç sütununun başlığı.
const SUTUN: &str = "Son test";

// ---------------------------------------------------------------------------------------------
// Fikstürler
// ---------------------------------------------------------------------------------------------

fn ornek_kucuk() -> Vec<u8> {
    senaryolar::testdata("surumler/v0.3.0-ornek-kucuk-sonuc.xlsx")
}

/// `tabakali-600` girdisi, R doğrulamasındaki "tabakali" senaryosunun yapılandırmasıyla (100/100,
/// sabit tohum) atanır; sonuç dosyası döner.
fn tabakali_600() -> Vec<u8> {
    let b = senaryolar::testdata("tabakali-600.xlsx");
    let roller = [
        Id,
        Numeric,
        Numeric,
        Numeric,
        Categorical,
        Categorical,
        Stratum,
        Unused,
    ];
    let c = senaryolar::yapilandirma(&b, "Sheet1", &roller, 100, 100, senaryolar::TOHUM);
    let mut a = Allocator::new(&b, c).unwrap();
    assert!(a.step(u32::MAX).unwrap().accepted);
    sonuc_yaz(&a.finish().unwrap()).unwrap()
}

/// Çalışma kitabının bütün sayfaları, sırasıyla; ızgara (0, 0)'dan başlar.
fn kitap_oku(xlsx: &[u8]) -> Vec<(String, Vec<Vec<Data>>)> {
    let mut kitap: Xlsx<_> = open_workbook_from_rs(Cursor::new(xlsx)).unwrap();
    let mut sayfalar = Vec::new();
    for ad in kitap.sheet_names() {
        let aralik = kitap.worksheet_range(&ad).unwrap();
        let mut izgara: Vec<Vec<Data>> = Vec::new();
        if let Some((r0, c0)) = aralik.start() {
            for (r, c, d) in aralik.used_cells() {
                let (r, c) = (r0 as usize + r, c0 as usize + c);
                if izgara.len() <= r {
                    izgara.resize(r + 1, Vec::new());
                }
                if izgara[r].len() <= c {
                    izgara[r].resize(c + 1, Data::Empty);
                }
                izgara[r][c] = d.clone();
            }
        }
        sayfalar.push((ad, izgara));
    }
    sayfalar
}

/// Sayfaları değerleriyle yazar (biçimler kopyalanmaz; tarih hücresi tarih biçimli sayıdır).
fn kitap_yaz(sayfalar: &[(String, Vec<Vec<Data>>)]) -> Vec<u8> {
    let mut wb = Workbook::new();
    let tarih = Format::new().set_num_format("yyyy-mm-dd");
    for (ad, izgara) in sayfalar {
        let ws = wb.add_worksheet();
        ws.set_name(ad).unwrap();
        for (r, satir) in izgara.iter().enumerate() {
            for (c, d) in satir.iter().enumerate() {
                let (r, c) = (r as u32, c as u16);
                match d {
                    Data::Empty => {}
                    Data::Error(e) => {
                        ws.write_formula(r, c, Formula::new("=NA()").set_result(e.to_string()))
                            .unwrap();
                    }
                    Data::String(s) => {
                        ws.write_string(r, c, s).unwrap();
                    }
                    Data::Float(f) => {
                        ws.write_number(r, c, *f).unwrap();
                    }
                    Data::Int(i) => {
                        ws.write_number(r, c, *i as f64).unwrap();
                    }
                    Data::Bool(b) => {
                        ws.write_boolean(r, c, *b).unwrap();
                    }
                    Data::DateTime(t) => {
                        ws.write_number_with_format(r, c, t.as_f64(), &tarih)
                            .unwrap();
                    }
                    Data::DateTimeIso(s) | Data::DurationIso(s) => {
                        ws.write_string(r, c, s).unwrap();
                    }
                }
            }
        }
    }
    wb.save_to_buffer().unwrap()
}

/// Satırın grubu (Atama sayfasındaki Grup hücresinden).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum G {
    Deney,
    Kontrol,
    Atanmadi,
}

/// Atama sayfasının en sağına `SUTUN` başlıklı sonuç sütunu ekler. `deger(i, g)`: dosyadaki i.
/// kişi satırının (0 tabanlı) değeri; `None` boş hücredir.
fn sonuc_ekle(xlsx: &[u8], mut deger: impl FnMut(usize, G) -> Option<f64>) -> Vec<u8> {
    sonuc_ekle_tabakali(xlsx, |i, g, _| deger(i, g))
}

/// `sonuc_ekle` gibi; `deger(i, g, tabaka)` satırın Tabaka hücresinin metnini de alır.
fn sonuc_ekle_tabakali(
    xlsx: &[u8],
    mut deger: impl FnMut(usize, G, &str) -> Option<f64>,
) -> Vec<u8> {
    let p = analiz_dosyasi_oku(xlsx).unwrap().parametreler;
    let (deney, kontrol) = p.config.group_labels.clone();
    let grup_basligi = p.atama_sutunlari.grup.clone();
    let tabaka_basligi = p.atama_sutunlari.tabaka.clone();
    let mut sayfalar = kitap_oku(xlsx);
    let izgara = &mut sayfalar
        .iter_mut()
        .find(|(ad, _)| ad == "Atama")
        .expect("Atama yok")
        .1;
    let genislik = izgara.iter().map(Vec::len).max().unwrap();
    for satir in izgara.iter_mut() {
        satir.resize(genislik, Data::Empty);
    }
    let j = izgara[0]
        .iter()
        .position(|h| *h == Data::String(grup_basligi.clone()))
        .expect("Grup sütunu yok");
    let jt = izgara[0]
        .iter()
        .position(|h| *h == Data::String(tabaka_basligi.clone()))
        .expect("Tabaka sütunu yok");
    izgara[0].push(Data::String(SUTUN.into()));
    for (i, satir) in izgara[1..].iter_mut().enumerate() {
        let g = match &satir[j] {
            Data::String(s) if *s == deney => G::Deney,
            Data::String(s) if *s == kontrol => G::Kontrol,
            _ => G::Atanmadi,
        };
        let tabaka = match &satir[jt] {
            Data::String(s) => s.clone(),
            _ => String::new(),
        };
        satir.push(deger(i, g, &tabaka).map_or(Data::Empty, Data::Float));
    }
    kitap_yaz(&sayfalar)
}

/// Sentetik gürültü: 12 tekdüze değerin toplamı − 6 (yaklaşık standart normal).
fn gurultu(r: &mut ChaCha20Rng) -> f64 {
    (0..12).map(|_| senaryolar::tekduze(r)).sum::<f64>() - 6.0
}

/// Sayı sonucu: 50 + 2·gürültü + τ·W; atanmayanlar boş.
fn sayi_sonucu(xlsx: &[u8], tau: f64, tohum: u64) -> Vec<u8> {
    let mut r = ChaCha20Rng::seed_from_u64(tohum);
    sonuc_ekle(xlsx, |_, g| {
        let e = 50.0 + 2.0 * gurultu(&mut r);
        match g {
            G::Deney => Some(e + tau),
            G::Kontrol => Some(e),
            G::Atanmadi => None,
        }
    })
}

fn istek(tur: SonucTuru, alfa: AnalizAlfa) -> AnalizIstegi {
    AnalizIstegi {
        sutun: SUTUN.into(),
        tur,
        alfa,
    }
}

/// Bütün akış, tek işçide: ön çekim bitene kadar, bloklar 0..100 sırasıyla, `bitir`.
fn calistir(xlsx: &[u8], istek: AnalizIstegi) -> AnalizSonucu {
    let mut a = Analiz::kur(xlsx, istek).unwrap_or_else(|e| panic!("{e}"));
    while !a.on_cekim().step(1_000).bitti {}
    let bloklar: Vec<BlokSonucu> = (0..100).map(|i| a.blok(i)).collect();
    a.bitir(bloklar, 1.5).unwrap_or_else(|e| panic!("{e}"))
}

/// Her sonuçta geçerli olan tutarlılıklar.
fn tutarli(s: &AnalizSonucu) {
    assert_eq!(s.b, 10_000);
    assert_eq!(s.surum, equiset_core::VERSION);
    assert_eq!(s.dosya_sha256.len(), 64);
    assert_eq!(s.parmak_izi.len(), 64);
    assert_eq!(s.alfa, s.istek.alfa.value());
    let (a, so, g) = (
        s.sayimlar.atanan,
        s.sayimlar.sonuclu,
        s.sayimlar.analize_giren,
    );
    assert!(
        g.deney <= so.deney && so.deney <= a.deney,
        "{:?}",
        s.sayimlar
    );
    assert!(
        g.kontrol <= so.kontrol && so.kontrol <= a.kontrol,
        "{:?}",
        s.sayimlar
    );
    // Tabakaların toplamları sayımlarla aynı; ağırlıkların toplamı 1.
    let top = |f: &dyn Fn(&equiset_core::analiz::TabakaSatiri) -> u32| {
        s.tabakalar.iter().map(f).sum::<u32>()
    };
    assert_eq!(top(&|t| t.atanan.deney), a.deney);
    assert_eq!(top(&|t| t.atanan.kontrol), a.kontrol);
    assert_eq!(top(&|t| t.sonuclu.deney), so.deney);
    assert_eq!(top(&|t| t.sonuclu.kontrol), so.kontrol);
    assert_eq!(top(&|t| t.m_s), a.deney + a.kontrol);
    let w: f64 = s.tabakalar.iter().map(|t| t.w_s).sum();
    assert!((w - 1.0).abs() < 1e-12, "{w}");
    // Her zaman uç ve düşen tabakalı çekilişler.
    let h = s.her_zaman_uc;
    assert!(s.dusen_cekilis >= h.tanimsiz);
    assert!(s.dusen_cekilis <= s.b);
    let a_top = h.tanimsiz + h.ayni_bolunme;
    let beklenen = (2.0 * (1.0 + f64::from(a_top)) / (f64::from(s.b) + 1.0)).min(1.0);
    assert_eq!(s.en_kucuk_p, beklenen);
    // Farklı atama sayıları.
    assert!(s.farkli_atama >= 1 && s.farkli_atama <= s.b);
    let o = s.on_cekim;
    assert!(o.kabul >= 1 && o.kabul <= 100 && o.deneme >= o.kabul);
    assert_eq!(o.kabul_orani, o.kabul as f64 / o.deneme as f64);
    assert!(o.farkli_atama >= 1 && u64::from(o.farkli_atama) <= o.kabul);
    assert_eq!(s.sure_sn, 1.5);
    // Ayrılma.
    let r = s.ayrilma;
    let atanan = f64::from(a.deney + a.kontrol);
    let sonuclu = f64::from(so.deney + so.kontrol);
    assert_eq!(r.genel, (atanan - sonuclu) / atanan);
    let oran = |sonuclu: u32, atanan: u32| f64::from(atanan - sonuclu) / f64::from(atanan);
    assert_eq!(
        r.fark,
        oran(so.deney, a.deney) - oran(so.kontrol, a.kontrol)
    );
    assert!(r.p.p > 0.0 && r.p.p <= 1.0);
    // Etki.
    match &s.etki {
        Some(e) => {
            assert!(s.tau_yok.is_none());
            assert_eq!(e.deney.n, g.deney);
            assert_eq!(e.kontrol.n, g.kontrol);
            assert!(e.p.p >= s.en_kucuk_p);
            assert_eq!(e.anlamli, e.p.p <= s.alfa);
            assert_eq!(e.duyarli, (e.p.p - s.alfa).abs() < 2.0 * e.mc_se);
            if let Some(Aralik::Sinirli { alt, ust }) = e.aralik {
                assert!(alt <= ust);
                // Aralık ve test tutarlı: 0 aralıkta değil ⇔ p(0) ≤ α.
                assert_eq!(!(alt <= 0.0 && 0.0 <= ust), e.anlamli);
            }
            assert_eq!(e.histogram.tanimsiz, h.tanimsiz);
            assert_eq!(e.histogram.gozlenen, e.tau);
        }
        None => assert!(s.tau_yok.is_some()),
    }
}

// ---------------------------------------------------------------------------------------------
// Testler
// ---------------------------------------------------------------------------------------------

/// τ = 5 eklenmiş sayı sonucunda p(0) küçüktür ve aralık 5'i içerir; iki fikstürde.
#[test]
fn etki_bulunur() {
    for (ad, xlsx) in [
        ("ornek-kucuk", ornek_kucuk()),
        ("tabakali-600", tabakali_600()),
    ] {
        let dosya = sayi_sonucu(&xlsx, 5.0, 11);
        let s = calistir(&dosya, istek(SonucTuru::Sayi, AnalizAlfa::Bes));
        tutarli(&s);
        assert_eq!(s.fark_turu, FarkTuru::OrtalamaFarki, "{ad}");
        let e = s.etki.as_ref().unwrap_or_else(|| panic!("{ad}: etki yok"));
        println!(
            "{ad}: τ̂ = {}, p = {}, aralık = {:?}, g = {:?}, ön çekim {:?}, dusen_cekilis {}",
            e.tau, e.p.p, e.aralik, e.g, s.on_cekim, s.dusen_cekilis
        );
        assert!(e.p.p < 0.01, "{ad}: p = {}", e.p.p);
        assert!(e.anlamli, "{ad}");
        match e.aralik {
            Some(Aralik::Sinirli { alt, ust }) => {
                assert!(alt <= 5.0 && 5.0 <= ust, "{ad}: [{alt}, {ust}]");
                assert!(alt > 0.0, "{ad}: [{alt}, {ust}]");
            }
            diger => panic!("{ad}: {diger:?}"),
        }
        assert!(e.g.is_some_and(|g| g > 0.0), "{ad}: {:?}", e.g);
        // Ayrılma yok: genel ve fark 0, analiz örneğinde denge verilmez.
        assert_eq!(s.ayrilma.genel, 0.0, "{ad}");
        assert_eq!(s.ayrilma.fark, 0.0, "{ad}");
        assert_eq!(s.ayrilma.p.p, 1.0, "{ad}");
        assert!(s.analiz_ornegi_dengesi.is_none(), "{ad}");
        assert!(s.tabakalar.iter().all(|t| !t.dustu), "{ad}");
    }
}

/// Etkisiz (rastgele) sonuçta aralık 0'ı içerir. Tek bir tohumdur; geliştirmede yapılan geçici bir
/// taramada (1.600 tohum, sürüm derlemesi) α = 0,05'te 81 ret (%5,1) görüldü. Tohum 12'nin verisi
/// bu %5'e düşüyordu (p = 0,0096); tohum 1000 kullanılır.
#[test]
fn etki_yok() {
    let dosya = sayi_sonucu(&ornek_kucuk(), 0.0, 1000);
    let s = calistir(&dosya, istek(SonucTuru::Sayi, AnalizAlfa::Bes));
    tutarli(&s);
    let e = s.etki.as_ref().unwrap();
    println!("τ̂ = {}, p = {}, aralık = {:?}", e.tau, e.p.p, e.aralik);
    assert!(!e.anlamli);
    match e.aralik {
        Some(Aralik::Sinirli { alt, ust }) => assert!(alt <= 0.0 && 0.0 <= ust, "[{alt}, {ust}]"),
        diger => panic!("{diger:?}"),
    }
}

/// Bir grubun bütün sonuçları boş: analiz çökmez; etki ve p `None`, ayrılma raporu verilir
/// (Review Focus 3).
#[test]
fn bos_grup_tanimsiz() {
    let mut r = ChaCha20Rng::seed_from_u64(13);
    let dosya = sonuc_ekle(&ornek_kucuk(), |_, g| {
        let e = 50.0 + 2.0 * gurultu(&mut r);
        (g == G::Kontrol).then_some(e)
    });
    let s = calistir(&dosya, istek(SonucTuru::Sayi, AnalizAlfa::Bes));
    tutarli(&s);
    assert!(s.etki.is_none());
    assert_eq!(s.tau_yok, Some(TauYokNedeni::TumTabakalarDustu));
    assert_eq!(s.sayimlar.sonuclu.deney, 0);
    assert_eq!(s.sayimlar.analize_giren.deney, 0);
    assert_eq!(s.sayimlar.analize_giren.kontrol, 0);
    assert!(s.analiz_ornegi_dengesi.is_none());
    assert!(s.tabakalar.iter().all(|t| t.dustu));
    // Ayrılma raporu: Deney'in hepsi ayrıldı, Kontrol'ün hiçbiri.
    assert_eq!(s.ayrilma.genel, 0.5);
    assert_eq!(s.ayrilma.fark, 1.0);
    assert_eq!(
        (s.ayrilma.wwc_temkinli, s.ayrilma.wwc_iyimser),
        (
            equiset_core::analiz::wwc::Sinif::Yuksek,
            equiset_core::analiz::wwc::Sinif::Yuksek
        )
    );
    assert!(s.ayrilma.p.p < 0.01, "{:?}", s.ayrilma.p);
    println!("ayrılma {:?}, her zaman uç {:?}", s.ayrilma, s.her_zaman_uc);
}

/// Evet/hayır (0/1) sonuçta aralık ve g `None`; fark etiketi oran farkıdır; p verilir.
#[test]
fn ikili_aralik_yok() {
    let mut r = ChaCha20Rng::seed_from_u64(14);
    let dosya = sonuc_ekle(&ornek_kucuk(), |_, g| {
        let u = senaryolar::tekduze(&mut r);
        match g {
            G::Deney => Some(f64::from(u8::from(u < 0.7))),
            G::Kontrol => Some(f64::from(u8::from(u < 0.3))),
            G::Atanmadi => None,
        }
    });
    let s = calistir(&dosya, istek(SonucTuru::EvetHayir, AnalizAlfa::Bes));
    tutarli(&s);
    assert_eq!(s.fark_turu, FarkTuru::OranFarki);
    let e = s.etki.as_ref().unwrap();
    assert!(e.aralik.is_none());
    assert!(e.g.is_none());
    assert!(e.p.p > 0.0 && e.p.p <= 1.0);
    // Oranlar: tabakasız tasarımda grup ortalamaları oranlardır, farkları τ̂.
    let (d, k) = (e.deney.ortalama.unwrap(), e.kontrol.ortalama.unwrap());
    assert!((0.0..=1.0).contains(&d) && (0.0..=1.0).contains(&k));
    assert!((d - k - e.tau).abs() < 1e-12);
}

/// Aynı istekle iki çalıştırmanın `AnalizSonucu` JSON'u bayt bayt aynıdır (ayrılmalı sonuç).
#[test]
fn ayni_sonuc_bit() {
    let mut r = ChaCha20Rng::seed_from_u64(15);
    let dosya = sonuc_ekle(&ornek_kucuk(), |i, g| {
        let e = 50.0 + 2.0 * gurultu(&mut r) + if g == G::Deney { 1.0 } else { 0.0 };
        (g != G::Atanmadi && i % 6 != 1).then_some(e)
    });
    let i = istek(SonucTuru::Sayi, AnalizAlfa::Bes);
    let a = serde_json::to_vec(&calistir(&dosya, i.clone())).unwrap();
    let b = serde_json::to_vec(&calistir(&dosya, i)).unwrap();
    assert_eq!(a, b);
    let s = calistir(&dosya, istek(SonucTuru::Sayi, AnalizAlfa::Bes));
    tutarli(&s);
    // Ayrılma var: analiz örneğinde denge verilir.
    assert!(s.ayrilma.genel > 0.0);
    assert!(s.analiz_ornegi_dengesi.is_some());
}

/// Tabakalı tasarımda bir tabakada yalnızca iki Deney kişisinin sonucu var: gözlenen atamada tabaka
/// düşer; referans atamalarında iki kişi aynı gruba düştükçe (yaklaşık yarısında) tabaka düşer ve
/// "en az bir tabakası düşen çekiliş sayısı" sayacına girer. Tanımsız atama yoktur.
#[test]
fn dusen_tabaka_sayaci() {
    let xlsx = tabakali_600();
    let mut secilen: Option<String> = None;
    let mut kalan_iki = 0;
    let mut r = ChaCha20Rng::seed_from_u64(19);
    let dosya = sonuc_ekle_tabakali(&xlsx, |_, g, tabaka| {
        let e = 50.0 + 2.0 * gurultu(&mut r);
        if g == G::Atanmadi {
            return None;
        }
        let s = secilen.get_or_insert_with(|| tabaka.to_string());
        if tabaka != s {
            return Some(e);
        }
        if g == G::Deney && kalan_iki < 2 {
            kalan_iki += 1;
            return Some(e);
        }
        None
    });
    let secilen = secilen.unwrap();
    assert_eq!(kalan_iki, 2);
    let s = calistir(&dosya, istek(SonucTuru::Sayi, AnalizAlfa::Bes));
    tutarli(&s);
    println!(
        "seçilen tabaka {secilen:?}; düşen tabakalı çekiliş {}, her zaman uç {:?}",
        s.dusen_cekilis, s.her_zaman_uc
    );
    assert_eq!(s.her_zaman_uc.tanimsiz, 0);
    assert!(
        s.dusen_cekilis > 3_000 && s.dusen_cekilis < 7_000,
        "{}",
        s.dusen_cekilis
    );
    for t in &s.tabakalar {
        assert_eq!(t.dustu, t.etiket == secilen, "{}", t.etiket);
    }
    let so = s.sayimlar.sonuclu;
    let g = s.sayimlar.analize_giren;
    assert_eq!(g.deney + g.kontrol + 2, so.deney + so.kontrol);
    assert!(s.etki.is_some());
    assert!(s.analiz_ornegi_dengesi.is_some());
}

/// α 0,05 ile 0,01 arasında p ve histogram aynı; aralık ve karar değişebilir (0,01 aralığı
/// 0,05 aralığını içerir).
#[test]
fn alfa_p_degismez() {
    let dosya = sayi_sonucu(&ornek_kucuk(), 1.5, 16);
    let s05 = calistir(&dosya, istek(SonucTuru::Sayi, AnalizAlfa::Bes));
    let s01 = calistir(&dosya, istek(SonucTuru::Sayi, AnalizAlfa::Bir));
    tutarli(&s05);
    tutarli(&s01);
    let (e05, e01) = (s05.etki.as_ref().unwrap(), s01.etki.as_ref().unwrap());
    assert_eq!(e05.p, e01.p);
    assert_eq!(e05.mc_se, e01.mc_se);
    assert_eq!(e05.histogram, e01.histogram);
    assert_eq!(s05.en_kucuk_p, s01.en_kucuk_p);
    assert_eq!(s05.ayrilma, s01.ayrilma);
    assert_eq!((s05.alfa, s01.alfa), (0.05, 0.01));
    println!(
        "p = {}, aralık 0,05 {:?}, 0,01 {:?}",
        e05.p.p, e05.aralik, e01.aralik
    );
    match (e05.aralik, e01.aralik) {
        (
            Some(Aralik::Sinirli { alt: a5, ust: u5 }),
            Some(Aralik::Sinirli { alt: a1, ust: u1 }),
        ) => {
            assert!(a1 <= a5 && u5 <= u1);
        }
        (_, Some(Aralik::TumGercek)) => {}
        diger => panic!("{diger:?}"),
    }
}

/// 40 sınıf; sıklıkların toplamı tanımlı kayıt sayısı; gözlenen değer aralıkta.
#[test]
fn histogram_40() {
    let dosya = sayi_sonucu(&ornek_kucuk(), 2.0, 17);
    let s = calistir(&dosya, istek(SonucTuru::Sayi, AnalizAlfa::Bes));
    tutarli(&s);
    let h = &s.etki.as_ref().unwrap().histogram;
    assert_eq!(h.sinirlar.len(), 41);
    assert_eq!(h.sikliklar.len(), 40);
    assert!(h.sinirlar.windows(2).all(|w| w[0] <= w[1]));
    assert!(h.sinirlar[0] < h.sinirlar[40]);
    assert_eq!(h.sikliklar.iter().sum::<u32>(), s.b - h.tanimsiz);
    assert!(h.sinirlar[0] <= h.gozlenen && h.gozlenen <= h.sinirlar[40]);
    // Uçlar dolu: en küçük ve en büyük değer bir referans atamasından ya da τ̂'dan gelir.
    assert!(h.sikliklar[0] > 0 || h.gozlenen == h.sinirlar[0]);
    assert!(h.sikliklar[39] > 0 || h.gozlenen == h.sinirlar[40]);
}

/// Bloklar herhangi bir işçide çalışır: `Analiz` iş parçacıkları arasında paylaşılabilir, sonuçlar
/// taşınabilir (derleme denetimi).
#[test]
fn isciler_arasinda_paylasilir() {
    fn paylasilir<T: Send + Sync>() {}
    paylasilir::<Analiz>();
    paylasilir::<BlokSonucu>();
    paylasilir::<AnalizSonucu>();
}

/// `bitir`, blokları 0..100 sırasıyla ve 100'er kayıtla bekler; değilse `IcHata`. Ön çekim
/// yapılmadıysa da `IcHata`.
#[test]
fn bitir_sira_ve_sayi() {
    let dosya = sayi_sonucu(&ornek_kucuk(), 0.0, 18);
    let kur = || Analiz::kur(&dosya, istek(SonucTuru::Sayi, AnalizAlfa::Bes)).unwrap();
    let a = kur();
    let bloklar: Vec<BlokSonucu> = (0..100).map(|i| a.blok(i)).collect();
    assert!(bloklar.iter().all(|b| b.kayitlar.len() == 100));
    assert!(bloklar.iter().enumerate().all(|(i, b)| b.i == i as u32));
    let ic_hata = |r: Result<AnalizSonucu, AnalizHatasi>| match r {
        Err(AnalizHatasi::IcHata(_)) => {}
        diger => panic!("IcHata beklenirdi: {:?}", diger.map(|_| ())),
    };
    // Sıra yanlış.
    let mut ters = bloklar.clone();
    ters.swap(3, 4);
    let mut a = kur();
    while !a.on_cekim().step(1_000).bitti {}
    ic_hata(a.bitir(ters, 0.0));
    // Sayı yanlış: 99 blok.
    let mut a = kur();
    while !a.on_cekim().step(1_000).bitti {}
    ic_hata(a.bitir(bloklar[..99].to_vec(), 0.0));
    // Bir blokta 99 kayıt.
    let mut eksik = bloklar.clone();
    eksik[7].kayitlar.pop();
    let mut a = kur();
    while !a.on_cekim().step(1_000).bitti {}
    ic_hata(a.bitir(eksik, 0.0));
    // Ön çekim yapılmadı.
    ic_hata(kur().bitir(bloklar.clone(), 0.0));
    // Doğru sırayla geçer; blok saf: aynı blok iki kez aynı sonucu verir.
    assert_eq!(kur().blok(5), bloklar[5]);
    let mut a = kur();
    while !a.on_cekim().step(1_000).bitti {}
    assert!(a.bitir(bloklar, 0.0).is_ok());
}
