//! Analiz modu, Görev 8: uçtan uca analiz akışı (`Analiz::kur` → ön çekim → bloklar → `bitir`).
//!
//! Fikstürler sentetiktir:
//! - `ornek-kucuk`: `testdata/surumler/v0.3.0-ornek-kucuk-sonuc.xlsx` (25 satır; 10 deney,
//!   10 kontrol, 5 atanmadı; tabakasız);
//! - `tabakali-600`: `testdata/tabakali-600.xlsx`, R doğrulamasındaki "tabakali" senaryosunun
//!   yapılandırmasıyla (100/100) test içinde atanır ve sonuç dosyası yazılır.
//!
//! Test düzeni (proje sahibi, 21 Aralık 2026; Görev 10b kuralı): debug'da 10 saniyeden uzun
//! süren testler `#[ignore]`'dır; CI'da `istatistik` işinde sürüm derlemesiyle, yerelde
//! `EQUISET_YAVAS=1 pnpm ci:yerel` ile koşar:
//! `cargo test -p equiset-core --release --test analiz_akis -- --ignored`. Analiz akışını baştan
//! sona, Excel yazımı dahil koşan normal takım testi `analiz_yaz.rs`'tedir (`tabakasiz`).
//!
//! Sonuç sütunu Atama sayfasının en sağına test içinde eklenir. Değerler sabit tohumlu bir
//! üreteçten gelir; etki, Deney satırlarına bilinen bir sabit eklenerek kurulur.

mod senaryolar;

use calamine::{Data, Reader, Xlsx, open_workbook_from_rs};
use equiset_core::Role::{Categorical, Id, Numeric, Stratum, Unused};
use equiset_core::analiz::{
    Analiz, AnalizAlfa, AnalizHatasi, AnalizIstegi, AnalizSonucu, Aralik, BlokSonucu,
    DENGE_AZ_AYRILAN, DengeYokNedeni, FarkTuru, KUCUK_ORNEK, Kaynak, Ornek, SonucTuru,
    TauYokNedeni, analiz_dosyasi_oku, analiz_ornegi, analiz_ornegi_dengesi, sonuc_degerleri,
    tasarim_kur, tau,
};
use equiset_core::{Allocator, BalanceReport, Dil, Duzey, Ozet, RaporSatiri, SatirTuru, sonuc_yaz};
use std::borrow::Cow;

/// Düzeyin Türkçe görünen adı (analiz sonucundaki `duzey` metni); işaretli düzeyler metin
/// kümesinden.
fn duzey_tr(d: &Option<Duzey>) -> Option<&str> {
    d.as_ref().map(|d| match d.goster(Dil::Tr) {
        Cow::Borrowed(s) => s,
        Cow::Owned(_) => unreachable!("Duzey::goster ödünç metin döner"),
    })
}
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
    a.bitir(bloklar).unwrap_or_else(|e| panic!("{e}"))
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
    // K3d: gizlenen tabaka yoksa sonucu olanların toplamı sayımlarla aynı; varsa gösterilenlerin
    // toplamı ondan büyük değil.
    let gosterilen = |f: &dyn Fn(&equiset_core::analiz::GrupSayilari) -> u32| {
        s.tabakalar
            .iter()
            .filter_map(|t| t.sonuclu.as_ref().map(f))
            .sum::<u32>()
    };
    if s.tabakalar.iter().all(|t| t.sonuclu.is_some()) {
        assert_eq!(gosterilen(&|g| g.deney), so.deney);
        assert_eq!(gosterilen(&|g| g.kontrol), so.kontrol);
    } else {
        assert!(gosterilen(&|g| g.deney) <= so.deney);
        assert!(gosterilen(&|g| g.kontrol) <= so.kontrol);
    }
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
    // Koruma kuralları: K5 bayrağı, K1 grup özetleri, K2 histogram.
    let en_kucuk = g.deney.min(g.kontrol);
    assert_eq!(s.kucuk_ornek_uyarisi, en_kucuk < 10);
    match &s.etki {
        Some(e) => {
            assert!(s.tau_yok.is_none());
            assert_eq!(e.gruplar.is_some(), en_kucuk >= 3);
            if let Some(gr) = &e.gruplar {
                assert_eq!(gr.deney.n, g.deney);
                assert_eq!(gr.kontrol.n, g.kontrol);
                assert!(gr.deney.ortalama.is_some() && gr.kontrol.ortalama.is_some());
            }
            assert_eq!(e.histogram.is_some(), en_kucuk >= 10);
            assert!(e.p.p >= s.en_kucuk_p);
            assert_eq!(e.anlamli, e.p.p <= s.alfa);
            assert_eq!(e.duyarli, (e.p.p - s.alfa).abs() < 2.0 * e.mc_se);
            if let Some(Aralik::Sinirli { alt, ust }) = e.aralik {
                assert!(alt <= ust);
                // Aralık ve test tutarlı: 0 aralıkta değil ⇔ p(0) ≤ α.
                assert_eq!(!(alt <= 0.0 && 0.0 <= ust), e.anlamli);
            }
            if let Some(hi) = &e.histogram {
                assert_eq!(hi.tanimsiz, h.tanimsiz);
                assert_eq!(hi.gozlenen, e.tau);
            }
        }
        None => {
            assert!(s.tau_yok.is_some());
            assert!(s.kucuk_ornek_uyarisi);
        }
    }
    // S2: denge yalnızca τ̂ tanımlı, ayrılma var, iki grup ≥ 10 ve dışarıda ≥ 5 kişi iken verilir;
    // ayrılma varken öbür durumlarda neden yazılır.
    let disarida = a.deney + a.kontrol - g.deney - g.kontrol;
    let temel = s.etki.is_some() && disarida > 0;
    let s2 = en_kucuk < KUCUK_ORNEK || disarida < DENGE_AZ_AYRILAN;
    assert_eq!(s.analiz_ornegi_dengesi.is_some(), temel && !s2);
    assert_eq!(
        s.analiz_ornegi_dengesi_yok,
        (temel && s2).then_some(DengeYokNedeni::KucukSayilar)
    );
}

// ---------------------------------------------------------------------------------------------
// Testler
// ---------------------------------------------------------------------------------------------

/// τ = 5 eklenmiş sayı sonucunda p(0) küçüktür ve aralık 5'i içerir; iki fikstürde.
#[test]
#[ignore = "yavaş: CI istatistik işinde --ignored ile koşar"]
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
        let g = e.gruplar.as_ref().and_then(|gr| gr.g);
        println!(
            "{ad}: τ̂ = {}, p = {}, aralık = {:?}, g = {:?}, dusen_cekilis {}",
            e.tau, e.p.p, e.aralik, g, s.dusen_cekilis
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
        assert!(g.is_some_and(|g| g > 0.0), "{ad}: {g:?}");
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
    let gr = e.gruplar.as_ref().unwrap();
    assert!(gr.g.is_none());
    assert!(e.p.p > 0.0 && e.p.p <= 1.0);
    // Oranlar: tabakasız tasarımda grup ortalamaları oranlardır, farkları τ̂.
    let (d, k) = (gr.deney.ortalama.unwrap(), gr.kontrol.ortalama.unwrap());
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
    // Ayrılma var, ama gruplar 10'dan küçük: S2'ye göre denge verilmez, nedeni yazılır.
    assert!(s.ayrilma.genel > 0.0);
    assert!(s.analiz_ornegi_dengesi.is_none());
    assert_eq!(
        s.analiz_ornegi_dengesi_yok,
        Some(DengeYokNedeni::KucukSayilar)
    );
}

/// Tabakalı tasarımda bir tabakada yalnızca iki Deney kişisinin sonucu var: gözlenen atamada tabaka
/// düşer; referans atamalarında iki kişi aynı gruba düştükçe (yaklaşık yarısında) tabaka düşer ve
/// "en az bir tabakası düşen çekiliş sayısı" sayacına girer. Tanımsız atama yoktur.
#[test]
#[ignore = "yavaş: CI istatistik işinde --ignored ile koşar"]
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
    assert!(e05.histogram.is_some());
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
    let h = s.etki.as_ref().unwrap().histogram.as_ref().unwrap();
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

// ---------------------------------------------------------------------------------------------
// Koruma kuralları K1, K2, K3, K5 (proje sahibi, 20 Aralık 2026; plan "Koruma kuralları").
// Denetimler sonucun JSON'u üzerinden yapılır: ekran ve Excel yalnızca bu sonucu okur.
// ---------------------------------------------------------------------------------------------

/// ornek-kucuk'a ayırt edici sonuç değerleri ekler: Deney'de ilk `n_d`, Kontrol'de ilk `n_k` kişinin
/// sonucu var; öbürleri boş. Değerler kişi başına farklı, tam sayı olmayan sayılardır. Dönen: dosya
/// ve sonucu olan her kişinin Y'si.
fn kucuk_ornek(n_d: usize, n_k: usize) -> (Vec<u8>, Vec<f64>) {
    let mut y = Vec::new();
    let (mut d, mut k) = (0usize, 0usize);
    let dosya = sonuc_ekle(&ornek_kucuk(), |i, g| {
        let deger = 40.0 + 1.7 * i as f64 + 0.013 * (i * i) as f64 + 0.000_731;
        let var = match g {
            G::Deney => {
                d += 1;
                d <= n_d
            }
            G::Kontrol => {
                k += 1;
                k <= n_k
            }
            G::Atanmadi => false,
        };
        if var {
            y.push(deger);
        }
        var.then_some(deger)
    });
    assert_eq!(y.len(), n_d + n_k);
    (dosya, y)
}

fn json(s: &AnalizSonucu) -> serde_json::Value {
    serde_json::to_value(s).unwrap()
}

/// JSON'daki bütün sayılar.
fn sayilar(v: &serde_json::Value, cikti: &mut Vec<f64>) {
    match v {
        serde_json::Value::Number(n) => cikti.push(n.as_f64().unwrap()),
        serde_json::Value::Array(a) => a.iter().for_each(|x| sayilar(x, cikti)),
        serde_json::Value::Object(o) => o.values().for_each(|x| sayilar(x, cikti)),
        _ => {}
    }
}

/// `ad` anahtarlı ve `null` olmayan bütün değerler.
fn anahtar_degerleri<'a>(
    v: &'a serde_json::Value,
    ad: &str,
    cikti: &mut Vec<&'a serde_json::Value>,
) {
    match v {
        serde_json::Value::Array(a) => a.iter().for_each(|x| anahtar_degerleri(x, ad, cikti)),
        serde_json::Value::Object(o) => {
            for (k, x) in o {
                if k == ad && !x.is_null() {
                    cikti.push(x);
                }
                anahtar_degerleri(x, ad, cikti);
            }
        }
        _ => {}
    }
}

fn anahtarlar(v: &serde_json::Value) -> Vec<String> {
    let mut a: Vec<String> = v.as_object().unwrap().keys().cloned().collect();
    a.sort();
    a
}

fn sirali(a: &[&str]) -> Vec<String> {
    let mut v: Vec<String> = a.iter().map(|s| s.to_string()).collect();
    v.sort();
    v
}

/// Sonuçtaki hiçbir sayı, tek bir kişinin Y'sine eşit değildir.
fn tek_y_yok(v: &serde_json::Value, y: &[f64]) {
    let mut s = Vec::new();
    sayilar(v, &mut s);
    for yi in y {
        assert!(!s.contains(yi), "{yi} sonuçta geçiyor");
    }
}

/// K1: bir grupta 1 ya da 2 kişi varken iki grubun ortalaması, SS'si ve g'si yoktur; etki ve p
/// vardır. Küçük grubun ortalaması τ̂'dan geri hesaplanamaz (öbür grubun ortalaması da yok).
#[test]
fn k1_kucuk_grup_ozet_yok() {
    for n_d in [1, 2] {
        let (dosya, y) = kucuk_ornek(n_d, 10);
        let s = calistir(&dosya, istek(SonucTuru::Sayi, AnalizAlfa::Bes));
        let v = json(&s);
        let etki = &v["etki"];
        assert!(etki.is_object(), "{n_d}: etki yok");
        assert!(etki["tau"].is_number(), "{n_d}");
        assert!(etki["p"]["p"].is_number(), "{n_d}");
        for ad in ["ortalama", "ss", "g"] {
            let mut bulunan = Vec::new();
            anahtar_degerleri(&v, ad, &mut bulunan);
            assert!(bulunan.is_empty(), "{n_d}: {ad} = {bulunan:?}");
        }
        assert!(etki["gruplar"].is_null(), "{n_d}");
        tek_y_yok(&v, &y);
    }
}

/// K2 ve K5: tabakasız 3/4 kişilik analiz örneği. Histogram yoktur (sınırlar ve sıklıklar dahil);
/// küçük örnek uyarısı açıktır; grup özetleri vardır (iki grup da ≥ 3). Alan kümesi sabittir ve
/// hiçbir sayı tek bir kişinin Y'sine eşit değildir.
#[test]
fn k2_k5_kucuk_ornek() {
    let (dosya, y) = kucuk_ornek(3, 4);
    let s = calistir(&dosya, istek(SonucTuru::Sayi, AnalizAlfa::Bes));
    let v = json(&s);
    assert_eq!(v["kucuk_ornek_uyarisi"], serde_json::Value::Bool(true));
    let etki = &v["etki"];
    assert!(etki["histogram"].is_null());
    for ad in ["sinirlar", "sikliklar", "histogram"] {
        let mut bulunan = Vec::new();
        anahtar_degerleri(&v, ad, &mut bulunan);
        assert!(bulunan.is_empty(), "{ad} = {bulunan:?}");
    }
    assert_eq!(
        anahtarlar(etki),
        sirali(&[
            "tau",
            "p",
            "anlamli",
            "mc_se",
            "duyarli",
            "aralik",
            "gruplar",
            "histogram"
        ])
    );
    assert_eq!(
        anahtarlar(&etki["gruplar"]),
        sirali(&["deney", "kontrol", "g"])
    );
    assert_eq!(etki["gruplar"]["deney"]["n"], 3);
    assert_eq!(etki["gruplar"]["kontrol"]["n"], 4);
    assert_eq!(
        anahtarlar(&v),
        sirali(&[
            "istek",
            "surum",
            "dosya_sha256",
            "parmak_izi",
            "grup_adlari",
            "atama_zamani",
            "analiz_tohumu",
            "b",
            "alfa",
            "sayimlar",
            "fark_turu",
            "etki",
            "tau_yok",
            "en_kucuk_p",
            "her_zaman_uc",
            "farkli_atama",
            "ayrilma",
            "analiz_ornegi_dengesi",
            "analiz_ornegi_dengesi_yok",
            "tabakalar",
            "dusen_cekilis",
            "atanmayan_degerli",
            "kucuk_ornek_uyarisi",
            "kucuk_tabaka_uyarisi",
        ])
    );
    assert_eq!(anahtarlar(&v["grup_adlari"]), sirali(&["deney", "kontrol"]));
    tek_y_yok(&v, &y);
}

/// K3: analiz örneğinde denge yalnızca SMD'leri ve kişi sayılarını taşır (satırın adı ve türü
/// tanım içindir); ortalama, oran, sayı, p, M ve benzeri yok. S2'den sonra tek kişinin ayrıldığı
/// senaryoda denge hiç verilmez (`s2_dort_kisi_disarida`); burada tabakali-600'de 5 kişi ayrılır.
#[test]
#[ignore = "yavaş: CI istatistik işinde --ignored ile koşar"]
fn k3_denge_yalniz_smd_ve_sayi() {
    let dosya = tabakali_bosluklu(|sira, g| sira < 2 || (g == G::Deney && sira == 2));
    let s = calistir(&dosya, istek(SonucTuru::Sayi, AnalizAlfa::Bes));
    let v = json(&s);
    let d = &v["analiz_ornegi_dengesi"];
    assert!(d.is_object(), "denge yok");
    // K3a: kişi sayıları yalnızca grup toplamlarıdır; satırlarda kişi sayısı yoktur.
    assert_eq!(
        anahtarlar(d),
        sirali(&[
            "n_deney",
            "n_kontrol",
            "tabakalama_sutunlari",
            "satirlar",
            "az_kisili_secenek"
        ])
    );
    assert_eq!(
        (d["n_deney"].as_u64(), d["n_kontrol"].as_u64()),
        (Some(97), Some(98))
    );
    // K3e: tabakalama sütunu (İl) dengede yoktur.
    assert_eq!(d["tabakalama_sutunlari"], serde_json::json!(["İl"]));
    let tabaka_mi = |a: &RaporSatiri| a.tur == SatirTuru::Duzey && a.degisken == "İl";
    let satirlar = d["satirlar"].as_array().unwrap();
    assert!(!satirlar.is_empty());
    for r in satirlar {
        assert_eq!(
            anahtarlar(r),
            sirali(&["degisken", "duzey", "tur", "smd_atama", "smd"])
        );
    }
    for ad in [
        "ortalama", "ss", "oran", "sayi", "p", "test", "m", "a", "cekim", "genel",
    ] {
        let mut bulunan = Vec::new();
        anahtar_degerleri(d, ad, &mut bulunan);
        assert!(bulunan.is_empty(), "{ad} = {bulunan:?}");
    }

    // K3a: atama anında gruplardan birinde 10'dan az kişi olan seçenekler gösterilmez ve sayılır.
    // K3e'nin çıkardığı İl satırları sayılmaz; Trabzon (İl, atamada 1/1) K3e ile yoktur.
    let (ham, atama) = ham_ve_atama(&dosya);
    let az: Vec<(&str, &str)> = atama
        .satirlar
        .iter()
        .filter(|a| {
            a.tur == SatirTuru::Duzey
                && !tabaka_mi(a)
                && secenek_sayilari(a).0.min(secenek_sayilari(a).1) < 10
        })
        .map(|a| (a.degisken.as_str(), duzey_tr(&a.duzey).unwrap()))
        .collect();
    println!("atamada az kişili seçenekler (İl dışında): {az:?}");
    let trabzon = atama
        .satirlar
        .iter()
        .find(|a| duzey_tr(&a.duzey) == Some("Trabzon"))
        .expect("Trabzon satırı yok");
    assert_eq!(secenek_sayilari(trabzon), (1, 1));
    assert!(!satirlar.iter().any(|r| r["degisken"] == "İl"));
    assert_eq!(d["az_kisili_secenek"].as_u64(), Some(az.len() as u64));
    for (dg, dz) in &az {
        assert!(
            !satirlar
                .iter()
                .any(|r| r["degisken"] == *dg && r["duzey"] == *dz),
            "{dg} = {dz} gösteriliyor"
        );
    }
    // Gösterilen satırlar: atamanın bütün satırları, az kişili seçenekler ve İl dışında, aynı
    // sırayla.
    let beklenen: Vec<(&str, Option<&str>)> = atama
        .satirlar
        .iter()
        .filter(|a| !tabaka_mi(a))
        .filter(|a| {
            a.tur != SatirTuru::Duzey
                || !az.contains(&(a.degisken.as_str(), duzey_tr(&a.duzey).unwrap()))
        })
        .map(|a| (a.degisken.as_str(), duzey_tr(&a.duzey)))
        .collect();
    let gosterilen: Vec<(&str, Option<&str>)> = satirlar
        .iter()
        .map(|r| (r["degisken"].as_str().unwrap(), r["duzey"].as_str()))
        .collect();
    assert_eq!(gosterilen, beklenen);

    // Görev 8b ek testi (proje sahibi, 20 Aralık 2026), K3a'dan sonra: gösterilen en az kişili
    // seçenek satırında SMD 2 ondalıkla yazılır; ham oranlar (seçeneğin grup ortalamaları) ve ham
    // SMD sonuçta hiçbir yerde geçmez.
    let (h, a) = ham
        .satirlar
        .iter()
        .zip(&atama.satirlar)
        .filter(|(h, a)| {
            h.tur == SatirTuru::Duzey
                && !tabaka_mi(a)
                && !az.contains(&(a.degisken.as_str(), duzey_tr(&a.duzey).unwrap()))
        })
        .min_by_key(|(_, a)| secenek_sayilari(a).0 + secenek_sayilari(a).1)
        .expect("gösterilen seçenek satırı yok");
    println!(
        "gösterilen en az kişili seçenek: {} = {:?}; atamada {:?}; ham SMD {:?}",
        h.degisken,
        h.duzey,
        secenek_sayilari(a),
        h.smd
    );
    let r = satirlar
        .iter()
        .find(|r| r["degisken"] == h.degisken.as_str() && r["duzey"] == duzey_tr(&h.duzey).unwrap())
        .expect("seçenek satırı sonuçta yok");
    let smd = r["smd"].as_f64().expect("SMD yok");
    assert!(en_cok_iki_ondalik(smd), "{smd}");
    let ham_smd = h.smd.expect("ham SMD yok");
    assert_ne!(ham_smd, smd, "SMD yuvarlanmamış");
    let oranlar = match (&h.deney, &h.kontrol) {
        (Ozet::Oran { oran: od, .. }, Ozet::Oran { oran: ok, .. }) => [*od, *ok],
        diger => panic!("{diger:?}"),
    };
    let mut sayilar_d = Vec::new();
    sayilar(d, &mut sayilar_d);
    for x in oranlar.into_iter().flatten().chain([ham_smd]) {
        assert!(!sayilar_d.contains(&x), "ham değer {x} sonuçta geçiyor");
    }
}

/// Seçenek satırında (Deney, Kontrol) kişi sayısı.
fn secenek_sayilari(r: &RaporSatiri) -> (u32, u32) {
    match (&r.deney, &r.kontrol) {
        (Ozet::Oran { sayi: d, .. }, Ozet::Oran { sayi: k, .. }) => (*d, *k),
        diger => panic!("{}: {diger:?}", r.degisken),
    }
}

/// Aynı analiz örneğinin yuvarlanmamış denge raporu ve atamanın kendi denge raporu, açık API'den.
fn ham_ve_atama(dosya: &[u8]) -> (BalanceReport, BalanceReport) {
    let ad = analiz_dosyasi_oku(dosya).unwrap();
    let t = tasarim_kur(&ad).unwrap();
    let y = sonuc_degerleri(&ad, SUTUN, SonucTuru::Sayi).unwrap();
    let o = Ornek::kur(&t, &y);
    let th = tau(&o, &t.gozlenen_deney, Kaynak::Y).expect("tanımlı");
    let ham = analiz_ornegi_dengesi(&t, &analiz_ornegi(&o, &th)).unwrap();
    (ham, t.sonuc.rapor.clone())
}

/// K3a için sentetik girdi: 200 kişi, hepsi atanır (100/100). Bölge tabakadır: "Dokuz" 19 kişi
/// (atamada 9/10 ya da 10/9), "On" 20 kişi (10/10), "Büyük" 161 kişi. X dengelenen bir sayı
/// sütunudur. "Bölge kopyası", Bölge'nin aynısı olan dengelenen bir seçenek sütunudur (tabaka
/// değil): K3e tabakalama sütununu (Bölge) dengeden çıkardığı için K3a kopyada sınanır. Kopya,
/// K3e'nin bilinen sınırının durumudur (program sütunlar arasındaki ilişkiyi denetlemez). Sonuç
/// dosyası döner.
fn k3a_girdisi() -> Vec<u8> {
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    ws.set_name("Sheet1").unwrap();
    for (c, h) in ["Kimlik", "X", "Bölge", "Bölge kopyası"].iter().enumerate() {
        ws.write_string(0, c as u16, *h).unwrap();
    }
    for i in 0..200u32 {
        let r = i + 1;
        let bolge = match i {
            0..19 => "Dokuz",
            19..39 => "On",
            _ => "Büyük",
        };
        ws.write_string(r, 0, format!("K{i:03}")).unwrap();
        ws.write_number(r, 1, f64::from((i * 37) % 101) / 3.0)
            .unwrap();
        ws.write_string(r, 2, bolge).unwrap();
        ws.write_string(r, 3, bolge).unwrap();
    }
    let b = wb.save_to_buffer().unwrap();
    let c = senaryolar::yapilandirma(
        &b,
        "Sheet1",
        &[Id, Numeric, Stratum, Categorical],
        100,
        100,
        senaryolar::TOHUM,
    );
    let mut a = Allocator::new(&b, c).unwrap();
    assert!(a.step(u32::MAX).unwrap().accepted);
    sonuc_yaz(&a.finish().unwrap()).unwrap()
}

/// K3a: 9/10 kişili seçenek gösterilmez (sayılır), 10/10 kişili seçenek gösterilir. "On"
/// seçeneğinden 1 Deney ve 1 Kontrol kişisi ayrılır: analiz örneğinde 9/9 olur, ama ölçüt atama
/// anındaki sayıdır (10/10) ve satır gösterilir. Ayrıca "Büyük"ten 3 kişi ayrılır (dışarıda 5).
#[test]
#[ignore = "yavaş: CI istatistik işinde --ignored ile koşar"]
fn k3a_dokuz_on_gizli_on_on_gorunur() {
    let mut on = (0, 0);
    let mut buyuk = 0;
    let mut r = ChaCha20Rng::seed_from_u64(23);
    let dosya = sonuc_ekle_tabakali(&k3a_girdisi(), |_, g, tabaka| {
        let e = 50.0 + 2.0 * gurultu(&mut r);
        let ayrildi = match (g, tabaka) {
            (G::Atanmadi, _) => return None,
            (G::Deney, "On") if on.0 == 0 => {
                on.0 += 1;
                true
            }
            (G::Kontrol, "On") if on.1 == 0 => {
                on.1 += 1;
                true
            }
            (_, "Büyük") if buyuk < 3 => {
                buyuk += 1;
                true
            }
            _ => false,
        };
        (!ayrildi).then_some(e)
    });
    let s = calistir(&dosya, istek(SonucTuru::Sayi, AnalizAlfa::Bes));
    tutarli(&s);
    assert_eq!(disarida(&s), 5);
    let (_, atama) = ham_ve_atama(&dosya);
    let say = |dz: &str| {
        secenek_sayilari(
            atama
                .satirlar
                .iter()
                .find(|a| duzey_tr(&a.duzey) == Some(dz))
                .unwrap_or_else(|| panic!("{dz} yok")),
        )
    };
    let (dokuz, on_say) = (say("Dokuz"), say("On"));
    println!(
        "atamada Dokuz {dokuz:?}, On {on_say:?}, Büyük {:?}",
        say("Büyük")
    );
    assert_eq!(dokuz.0.min(dokuz.1), 9);
    assert_eq!(dokuz.0.max(dokuz.1), 10);
    assert_eq!(on_say, (10, 10));
    let d = s.analiz_ornegi_dengesi.as_ref().expect("denge yok");
    // K3e: tabakalama sütununun satırları yok; K3a kopyada sınanır.
    assert_eq!(d.tabakalama_sutunlari, ["Bölge"]);
    assert!(d.satirlar.iter().all(|r| r.degisken != "Bölge"));
    let goster = |dz: &str| {
        d.satirlar
            .iter()
            .any(|r| r.degisken == "Bölge kopyası" && r.duzey.as_deref() == Some(dz))
    };
    assert!(!goster("Dokuz"), "9/10 gösteriliyor");
    assert!(goster("On"), "10/10 gösterilmiyor");
    assert!(goster("Büyük"));
    assert_eq!(d.az_kisili_secenek, 1);
    // Sayı sütunu (X) değişmez: satırı gösterilir.
    assert!(
        d.satirlar
            .iter()
            .any(|r| r.degisken == "X" && r.tur == SatirTuru::Sayisal)
    );
}

// ---------------------------------------------------------------------------------------------
// K3b, K3a'nın ekleri (proje sahibi, 20 Aralık 2026): tamamlayıcı gizleme, eksik göstergesi.
// ---------------------------------------------------------------------------------------------

/// K3b senaryosu, bir kez hesaplanır: 200 kişi, hepsi atanır (100/100), tabakasız.
/// - X: eksiksiz sayı sütunu;
/// - Y: 12 kişide eksik (atamada bir grupta en çok 6 eksik → gösterge gizli);
/// - Z: 60 kişide eksik (iki grupta da ≥ 10 → gösterge görünür);
/// - İki: "a" 15 kişi (bir grupta en çok 7), "b" 185 kişi;
/// - Üç: "p" 12, "q" 14, "r" 174 kişi.
///
/// 3 Deney ve 2 Kontrol kişisi ayrılır (dışarıda 5). Dönen: sonuç ve atamanın denge raporu.
fn k3b_senaryosu() -> &'static (AnalizSonucu, BalanceReport) {
    static S: std::sync::OnceLock<(AnalizSonucu, BalanceReport)> = std::sync::OnceLock::new();
    S.get_or_init(|| {
        let mut wb = Workbook::new();
        let ws = wb.add_worksheet();
        ws.set_name("Sheet1").unwrap();
        for (c, h) in ["Kimlik", "X", "Y", "Z", "İki", "Üç"].iter().enumerate() {
            ws.write_string(0, c as u16, *h).unwrap();
        }
        for i in 0..200u32 {
            let r = i + 1;
            ws.write_string(r, 0, format!("K{i:03}")).unwrap();
            ws.write_number(r, 1, f64::from((i * 37) % 101) / 3.0)
                .unwrap();
            // Eksikler kişilere yayılır (i'nin kalanına göre).
            if i % 16 != 5 || i >= 192 {
                ws.write_number(r, 2, f64::from((i * 53) % 97) / 7.0)
                    .unwrap();
            }
            // Z: i % 10 ≥ 7 olan 60 kişide eksik.
            if i % 10 < 7 {
                ws.write_number(r, 3, f64::from((i * 29) % 89) / 5.0)
                    .unwrap();
            }
            let iki = if i % 13 == 4 && i < 195 { "a" } else { "b" };
            let uc = if i % 16 == 3 && i < 192 {
                "p"
            } else if i % 14 == 9 {
                "q"
            } else {
                "r"
            };
            ws.write_string(r, 4, iki).unwrap();
            ws.write_string(r, 5, uc).unwrap();
        }
        let b = wb.save_to_buffer().unwrap();
        let roller = [Id, Numeric, Numeric, Numeric, Categorical, Categorical];
        let c = senaryolar::yapilandirma(&b, "Sheet1", &roller, 100, 100, senaryolar::TOHUM);
        let mut a = Allocator::new(&b, c).unwrap();
        assert!(a.step(u32::MAX).unwrap().accepted);
        let xlsx = sonuc_yaz(&a.finish().unwrap()).unwrap();
        let mut r = ChaCha20Rng::seed_from_u64(24);
        let (mut d, mut k) = (0, 0);
        let dosya = sonuc_ekle(&xlsx, |_, g| {
            let e = 50.0 + 2.0 * gurultu(&mut r);
            let ayrildi = match g {
                G::Atanmadi => return None,
                G::Deney => {
                    d += 1;
                    d <= 3
                }
                G::Kontrol => {
                    k += 1;
                    k <= 2
                }
            };
            (!ayrildi).then_some(e)
        });
        let s = calistir(&dosya, istek(SonucTuru::Sayi, AnalizAlfa::Bes));
        tutarli(&s);
        assert_eq!(disarida(&s), 5);
        let (_, atama) = ham_ve_atama(&dosya);
        for a in &atama.satirlar {
            if a.tur != SatirTuru::Sayisal {
                println!(
                    "atamada {} = {:?}: {:?}",
                    a.degisken,
                    a.duzey,
                    secenek_sayilari(a)
                );
            }
        }
        (s, atama)
    })
}

/// Atamada (Deney, Kontrol) sayıları; `duzey` `None` ise gösterge satırı.
fn atama_sayisi(atama: &BalanceReport, degisken: &str, duzey: Option<&str>) -> (u32, u32) {
    secenek_sayilari(
        atama
            .satirlar
            .iter()
            .find(|a| a.degisken == degisken && duzey_tr(&a.duzey) == duzey)
            .unwrap_or_else(|| panic!("{degisken} = {duzey:?} yok")),
    )
}

fn gosteriliyor(s: &AnalizSonucu, degisken: &str, duzey: Option<&str>) -> bool {
    s.analiz_ornegi_dengesi
        .as_ref()
        .expect("denge yok")
        .satirlar
        .iter()
        .any(|r| r.degisken == degisken && r.duzey.as_deref() == duzey)
}

/// K3b madde 1: iki seçenekli sütunda bir seçenek 10'dan az ("a") → ikisi de gizlenir; özet
/// satırı ikisini de sayar.
#[test]
#[ignore = "yavaş: CI istatistik işinde --ignored ile koşar"]
fn k3b_iki_secenekli_ikisi_de_gizli() {
    let (s, atama) = k3b_senaryosu();
    let (a, b) = (
        atama_sayisi(atama, "İki", Some("a")),
        atama_sayisi(atama, "İki", Some("b")),
    );
    assert!(a.0.min(a.1) < 10, "{a:?}");
    assert!(b.0.min(b.1) >= 10, "{b:?}");
    assert!(!gosteriliyor(s, "İki", Some("a")));
    assert!(
        !gosteriliyor(s, "İki", Some("b")),
        "tamamlayıcı seçenek gösteriliyor"
    );
    // Toplam: İki 2 + Üç 3 + Y göstergesi 1.
    assert_eq!(
        s.analiz_ornegi_dengesi.as_ref().unwrap().az_kisili_secenek,
        6
    );
    // Sayı sütunları gösterilir.
    for x in ["X", "Y", "Z"] {
        assert!(gosteriliyor(s, x, None), "{x}");
    }
}

/// K3b madde 1: üç seçenekli sütunda ikisi 10'dan az ("p", "q") → üçü de gizlenir.
#[test]
#[ignore = "yavaş: CI istatistik işinde --ignored ile koşar"]
fn k3b_uc_secenekli_ucu_de_gizli() {
    let (s, atama) = k3b_senaryosu();
    for (dz, az) in [("p", true), ("q", true), ("r", false)] {
        let n = atama_sayisi(atama, "Üç", Some(dz));
        assert_eq!(n.0.min(n.1) < 10, az, "{dz}: {n:?}");
        assert!(!gosteriliyor(s, "Üç", Some(dz)), "{dz} gösteriliyor");
    }
}

/// K3b madde 2: atamada bir grupta 10'dan az eksik olan göstergenin (Y) satırı gizlenir; iki
/// grupta da ≥ 10 eksik olan (Z) gösterilir.
#[test]
#[ignore = "yavaş: CI istatistik işinde --ignored ile koşar"]
fn k3b_eksik_gostergesi_gizli() {
    let (s, atama) = k3b_senaryosu();
    let y = gosterge_sayisi(atama, "Y");
    let z = gosterge_sayisi(atama, "Z");
    assert!(y.0.min(y.1) < 10, "{y:?}");
    assert!(z.0.min(z.1) >= 10, "{z:?}");
    assert!(!gosterge_gosteriliyor(s, "Y"), "Y göstergesi gösteriliyor");
    assert!(gosterge_gosteriliyor(s, "Z"), "Z göstergesi gösterilmiyor");
    // Sayı satırları (S2 ile korunur) ikisinde de gösterilir: gösterge satırıyla karışmaz.
    for x in ["Y", "Z"] {
        assert!(
            s.analiz_ornegi_dengesi
                .as_ref()
                .unwrap()
                .satirlar
                .iter()
                .any(|r| r.tur == SatirTuru::Sayisal && r.degisken == x),
            "{x} sayı satırı yok"
        );
    }
}

/// Eksik göstergesi satırı yapısıyla tanınır (v0.4.0, biçim 3): `tur = Gosterge`, `gosterge`
/// alanı dolu ve `degisken` ait olduğu sütunun başlığı. "Eksik: <başlık>" görünen addır
/// (`gorunen_ad`), arayüz diline bağlıdır; aramada kullanılmaz.
fn gosterge_sayisi(atama: &BalanceReport, baslik: &str) -> (u32, u32) {
    secenek_sayilari(
        atama
            .satirlar
            .iter()
            .find(|a| a.tur == SatirTuru::Gosterge && a.gosterge.is_some() && a.degisken == baslik)
            .unwrap_or_else(|| panic!("{baslik}: gösterge satırı yok")),
    )
}

/// Analiz sonucunda `baslik` sütununun eksik göstergesi satırı var mı (yapıyla: `tur` ve sütun).
fn gosterge_gosteriliyor(s: &AnalizSonucu, baslik: &str) -> bool {
    s.analiz_ornegi_dengesi
        .as_ref()
        .expect("denge yok")
        .satirlar
        .iter()
        .any(|r| r.tur == SatirTuru::Gosterge && r.degisken == baslik)
}

/// Kararlar madde 1: τ̂ tanımsızken (Deney'in hepsi ayrıldı; gruplar < 10, dışarıda 10) denge de
/// S2 nedeni de yoktur.
#[test]
fn denge_ve_neden_yok_tau_tanimsiz() {
    let mut r = ChaCha20Rng::seed_from_u64(13);
    let dosya = sonuc_ekle(&ornek_kucuk(), |_, g| {
        let e = 50.0 + 2.0 * gurultu(&mut r);
        (g == G::Kontrol).then_some(e)
    });
    let s = calistir(&dosya, istek(SonucTuru::Sayi, AnalizAlfa::Bes));
    assert!(s.etki.is_none());
    assert_eq!(disarida(&s), 20);
    let v = json(&s);
    assert!(v["analiz_ornegi_dengesi"].is_null());
    assert!(v["analiz_ornegi_dengesi_yok"].is_null());
}

/// Kararlar madde 1: ayrılma yokken (ornek-kucuk, herkesin sonucu var; dışarıda 0 < 5) denge de
/// S2 nedeni de yoktur.
#[test]
fn denge_ve_neden_yok_ayrilma_yok() {
    let dosya = sayi_sonucu(&ornek_kucuk(), 0.0, 22);
    let s = calistir(&dosya, istek(SonucTuru::Sayi, AnalizAlfa::Bes));
    assert!(s.etki.is_some());
    assert_eq!(disarida(&s), 0);
    let v = json(&s);
    assert!(v["analiz_ornegi_dengesi"].is_null());
    assert!(v["analiz_ornegi_dengesi_yok"].is_null());
}

/// İki grup da ≥ 10: grup özetleri, g ve histogram vardır; uyarı kapalıdır.
#[test]
fn buyuk_ornek_hepsi_var() {
    let (dosya, _) = kucuk_ornek(10, 10);
    let s = calistir(&dosya, istek(SonucTuru::Sayi, AnalizAlfa::Bes));
    let v = json(&s);
    assert_eq!(v["kucuk_ornek_uyarisi"], serde_json::Value::Bool(false));
    let etki = &v["etki"];
    assert!(etki["gruplar"]["deney"]["ortalama"].is_number());
    assert!(etki["gruplar"]["kontrol"]["ss"].is_number());
    assert!(etki["gruplar"]["g"].is_number());
    assert_eq!(
        etki["histogram"]["sikliklar"].as_array().map(Vec::len),
        Some(40)
    );
    // Ayrılma yok: denge zaten verilmez; S2 nedeni de yazılmaz.
    assert!(v["analiz_ornegi_dengesi"].is_null());
    assert!(v["analiz_ornegi_dengesi_yok"].is_null());
}

// ---------------------------------------------------------------------------------------------
// Koruma kuralı S2: analiz örneğinde denge (proje sahibi, 20 Aralık 2026; Görev 8b).
// ---------------------------------------------------------------------------------------------

/// tabakali-600'e sayı sonucu ekler; `bos(sira, g)` doğruysa hücre boştur (kişi ayrılmıştır).
/// `sira`: kişinin kendi grubundaki sırası (0 tabanlı, dosya sırasıyla).
fn tabakali_bosluklu(mut bos: impl FnMut(usize, G) -> bool) -> Vec<u8> {
    let mut r = ChaCha20Rng::seed_from_u64(21);
    let (mut d, mut k) = (0usize, 0usize);
    sonuc_ekle(&tabakali_600(), |_, g| {
        let e = 50.0 + 2.0 * gurultu(&mut r);
        let sira = match g {
            G::Deney => {
                d += 1;
                d - 1
            }
            G::Kontrol => {
                k += 1;
                k - 1
            }
            G::Atanmadi => return None,
        };
        (!bos(sira, g)).then_some(e)
    })
}

/// Analiz örneğinin dışında kalan atanmış kişi sayısı (ayrılanlar ve düşen tabakalardakiler).
fn disarida(s: &AnalizSonucu) -> u32 {
    let (a, g) = (s.sayimlar.atanan, s.sayimlar.analize_giren);
    a.deney + a.kontrol - g.deney - g.kontrol
}

/// Ondalık gösteriminde en çok 2 ondalık basamak var.
fn en_cok_iki_ondalik(x: f64) -> bool {
    format!("{x}")
        .split_once('.')
        .is_none_or(|(_, ondalik)| ondalik.len() <= 2)
}

/// S2: analiz örneğinde Deney'de 9 kişi (Kontrol ≥ 10, dışarıda ≥ 5): denge yok, nedeni var.
/// Eşikte (10 kişi) denge verilir.
#[test]
#[ignore = "yavaş: CI istatistik işinde --ignored ile koşar"]
fn s2_dokuz_kisilik_grup() {
    for (n, var) in [(9, false), (10, true)] {
        let dosya = tabakali_bosluklu(|sira, g| g == G::Deney && sira >= n);
        let s = calistir(&dosya, istek(SonucTuru::Sayi, AnalizAlfa::Bes));
        tutarli(&s);
        let g = s.sayimlar.analize_giren;
        println!("Deney {n}: analiz örneği {g:?}, dışarıda {}", disarida(&s));
        assert_eq!(g.deney, n as u32);
        assert!(g.kontrol >= 10, "{g:?}");
        assert!(disarida(&s) >= 5);
        assert!(s.etki.is_some());
        assert_eq!(s.analiz_ornegi_dengesi.is_some(), var, "{n}");
        assert_eq!(
            s.analiz_ornegi_dengesi_yok,
            (!var).then_some(DengeYokNedeni::KucukSayilar),
            "{n}"
        );
    }
}

/// S2: iki grup da ≥ 10 iken analiz örneğinin dışında 4 kişi kalıyor (2 Deney, 2 Kontrol
/// ayrıldı; tabaka düşmüyor): denge yok, nedeni var. JSON'da denge `null`dır.
#[test]
#[ignore = "yavaş: CI istatistik işinde --ignored ile koşar"]
fn s2_dort_kisi_disarida() {
    let dosya = tabakali_bosluklu(|sira, _| sira < 2);
    let s = calistir(&dosya, istek(SonucTuru::Sayi, AnalizAlfa::Bes));
    tutarli(&s);
    assert!(s.tabakalar.iter().all(|t| !t.dustu));
    assert_eq!(disarida(&s), 4);
    assert_eq!(
        (
            s.sayimlar.analize_giren.deney,
            s.sayimlar.analize_giren.kontrol
        ),
        (98, 98)
    );
    assert!(s.analiz_ornegi_dengesi.is_none());
    assert_eq!(
        s.analiz_ornegi_dengesi_yok,
        Some(DengeYokNedeni::KucukSayilar)
    );
    let v = json(&s);
    assert!(v["analiz_ornegi_dengesi"].is_null());
    assert_eq!(v["analiz_ornegi_dengesi_yok"], "KucukSayilar");
}

/// S2, eşikte: dışarıda tam 5 kişi (3 Deney, 2 Kontrol), iki grup ≥ 10: denge verilir, neden
/// yok; her SMD'nin ondalık gösteriminde en çok 2 basamak var.
#[test]
#[ignore = "yavaş: CI istatistik işinde --ignored ile koşar"]
fn s2_bes_kisi_disarida_gosterilir() {
    let dosya = tabakali_bosluklu(|sira, g| sira < 2 || (g == G::Deney && sira == 2));
    let s = calistir(&dosya, istek(SonucTuru::Sayi, AnalizAlfa::Bes));
    tutarli(&s);
    assert!(s.tabakalar.iter().all(|t| !t.dustu));
    assert_eq!(disarida(&s), 5);
    assert!(s.analiz_ornegi_dengesi_yok.is_none());
    let d = s.analiz_ornegi_dengesi.as_ref().expect("denge yok");
    assert_eq!((d.n_deney, d.n_kontrol), (97, 98));
    let smd: Vec<f64> = d.satirlar.iter().filter_map(|r| r.smd).collect();
    assert!(!smd.is_empty());
    for x in smd {
        assert!(en_cok_iki_ondalik(x), "{x}");
    }
}

/// S2: sonuçtaki SMD'ler, aynı analiz örneğinin yuvarlanmamış denge raporundaki SMD'lerin 2
/// ondalığa yuvarlanmış hâlidir: fark en çok 0,005'tir ve en az bir SMD değişmiştir (tam değer
/// taşınmaz).
#[test]
#[ignore = "yavaş: CI istatistik işinde --ignored ile koşar"]
fn s2_smd_yuvarlanmis() {
    let dosya = tabakali_bosluklu(|sira, g| sira < 2 || (g == G::Deney && sira == 2));
    let s = calistir(&dosya, istek(SonucTuru::Sayi, AnalizAlfa::Bes));
    let d = s.analiz_ornegi_dengesi.as_ref().expect("denge yok");
    let (ham, _) = ham_ve_atama(&dosya);
    let mut degisen = 0;
    for r in &d.satirlar {
        let h = ham
            .satirlar
            .iter()
            .find(|h| {
                (h.degisken.as_str(), duzey_tr(&h.duzey), h.tur)
                    == (r.degisken.as_str(), r.duzey.as_deref(), r.tur)
            })
            .expect("satır ham raporda yok");
        match (h.smd, r.smd) {
            (Some(h), Some(r)) => {
                assert!((h - r).abs() <= 0.005 + 1e-12, "{h} → {r}");
                assert!(en_cok_iki_ondalik(r), "{r}");
                degisen += usize::from(h.to_bits() != r.to_bits());
            }
            (None, None) => {}
            diger => panic!("{}: {diger:?}", h.degisken),
        }
    }
    println!("{degisen} / {} SMD yuvarlanınca değişti", d.satirlar.len());
    assert!(degisen > 0);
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
    ic_hata(a.bitir(ters));
    // Sayı yanlış: 99 blok.
    let mut a = kur();
    while !a.on_cekim().step(1_000).bitti {}
    ic_hata(a.bitir(bloklar[..99].to_vec()));
    // Bir blokta 99 kayıt.
    let mut eksik = bloklar.clone();
    eksik[7].kayitlar.pop();
    let mut a = kur();
    while !a.on_cekim().step(1_000).bitti {}
    ic_hata(a.bitir(eksik));
    // Ön çekim yapılmadı.
    ic_hata(kur().bitir(bloklar.clone()));
    // Doğru sırayla geçer; blok saf: aynı blok iki kez aynı sonucu verir.
    assert_eq!(kur().blok(5), bloklar[5]);
    let mut a = kur();
    while !a.on_cekim().step(1_000).bitti {}
    assert!(a.bitir(bloklar).is_ok());
}

// ---------------------------------------------------------------------------------------------
// Görev 8'den ertelenen üç test (Görev 11 başlangıcı, proje sahibi, 21 Aralık 2026).
// ---------------------------------------------------------------------------------------------

/// K2, eşiğin hemen altı: analiz örneğinde 9/10 kişi → histogram yok (sınırlar ve sıklıklar
/// dahil), küçük örnek uyarısı açık. Eşikte (10/10) histogram vardır ve uyarı kapalıdır.
#[test]
fn k2_dokuz_kisilik_grupta_histogram_yok() {
    let (dosya, y) = kucuk_ornek(9, 10);
    let s = calistir(&dosya, istek(SonucTuru::Sayi, AnalizAlfa::Bes));
    assert_eq!(s.sayimlar.analize_giren.deney, 9);
    assert_eq!(s.sayimlar.analize_giren.kontrol, 10);
    let v = json(&s);
    assert!(v["etki"].is_object(), "etki yok");
    assert!(v["etki"]["histogram"].is_null());
    for ad in ["sinirlar", "sikliklar", "histogram"] {
        let mut bulunan = Vec::new();
        anahtar_degerleri(&v, ad, &mut bulunan);
        assert!(bulunan.is_empty(), "{ad} = {bulunan:?}");
    }
    assert!(s.kucuk_ornek_uyarisi);
    tek_y_yok(&v, &y);

    let (dosya, _) = kucuk_ornek(10, 10);
    let s = calistir(&dosya, istek(SonucTuru::Sayi, AnalizAlfa::Bes));
    assert!(
        s.etki.as_ref().unwrap().histogram.is_some(),
        "10/10: histogram yok"
    );
    assert!(!s.kucuk_ornek_uyarisi);
}

/// K1, evet/hayır sonuç: bir grupta 1 ya da 2 kişi varken oranlar (ortalama), SS ve g yoktur;
/// oranlar farkı ve p vardır; aralık 0/1 sonuçta zaten yoktur.
#[test]
fn k1_evet_hayir_kucuk_grup() {
    for n_d in [1usize, 2] {
        let (mut d, mut k) = (0usize, 0usize);
        let dosya = sonuc_ekle(&ornek_kucuk(), |i, g| match g {
            G::Deney => {
                d += 1;
                (d <= n_d).then_some(1.0)
            }
            G::Kontrol => {
                k += 1;
                Some(if i % 3 == 0 { 1.0 } else { 0.0 })
            }
            G::Atanmadi => None,
        });
        assert_eq!(k, 10);
        let s = calistir(&dosya, istek(SonucTuru::EvetHayir, AnalizAlfa::Bes));
        assert_eq!(s.fark_turu, FarkTuru::OranFarki);
        assert_eq!(s.sayimlar.analize_giren.deney, n_d as u32);
        let v = json(&s);
        let etki = &v["etki"];
        assert!(etki.is_object(), "{n_d}: etki yok");
        assert!(etki["tau"].is_number(), "{n_d}");
        assert!(etki["p"]["p"].is_number(), "{n_d}");
        assert!(etki["aralik"].is_null(), "{n_d}");
        assert!(etki["gruplar"].is_null(), "{n_d}");
        for ad in ["ortalama", "ss", "g"] {
            let mut bulunan = Vec::new();
            anahtar_degerleri(&v, ad, &mut bulunan);
            assert!(bulunan.is_empty(), "{n_d}: {ad} = {bulunan:?}");
        }
        assert!(s.kucuk_ornek_uyarisi, "{n_d}");
    }
}

/// Görev 11 kararı 1 (b): analiz örneğinde dengede atamadaki SMD, analiz örneğinin SMD'siyle
/// yan yana. İkisi de APA yuvarlamasıyla 2 ondalıklı, −0 yok; K3a/K3b'nin gizlediği satırlar
/// iki sütunda da yok (satır hiç yok).
#[test]
#[ignore = "yavaş: CI istatistik işinde --ignored ile koşar"]
fn k3_atama_smd_yan_yana() {
    let (s, atama) = k3b_senaryosu();
    let d = s.analiz_ornegi_dengesi.as_ref().expect("denge yok");
    let v = json(s);
    let mut atama_smdleri = Vec::new();
    anahtar_degerleri(&v, "smd_atama", &mut atama_smdleri);
    assert!(!atama_smdleri.is_empty(), "smd_atama yok");
    let iki = |x: f64| -> f64 { equiset_core::apa::yuvarla_metin(x, 2).parse().unwrap() };
    for r in &d.satirlar {
        let a = atama
            .satirlar
            .iter()
            .find(|a| {
                (a.degisken.as_str(), duzey_tr(&a.duzey), a.tur)
                    == (r.degisken.as_str(), r.duzey.as_deref(), r.tur)
            })
            .unwrap_or_else(|| panic!("{} atamada yok", r.degisken));
        assert_eq!(r.smd_atama, a.smd.map(iki), "{} {:?}", r.degisken, r.duzey);
        for x in [r.smd, r.smd_atama].into_iter().flatten() {
            assert!(x != 0.0 || x.is_sign_positive(), "−0: {}", r.degisken);
            assert_eq!(x, iki(x), "2 ondalık değil: {x}");
        }
    }
    assert_eq!(
        d.satirlar.len() as u32 + d.az_kisili_secenek,
        atama.satirlar.len() as u32
    );
}

/// Görev 11 kararı 3: listedeki toplam kişi sayısı (bütün satırlar; Görev 32'deki yüzdenin
/// paydası, Parametreler'deki `n_toplam`). ornek-kucuk: 25 satır (20 atanan, 5 atanmadı).
#[test]
fn sayimlar_listedeki_kisi() {
    let dosya = sayi_sonucu(&ornek_kucuk(), 2.0, 17);
    let s = calistir(&dosya, istek(SonucTuru::Sayi, AnalizAlfa::Bes));
    assert_eq!(s.sayimlar.listede, 25);
    assert_eq!(s.sayimlar.atanan.deney + s.sayimlar.atanan.kontrol, 20);
}

/// Görev 11, beş noktadaki kararlar 1 ve 2: grup adları atama dosyasının `group_labels`'ından,
/// atama zamanı Parametreler'deki `olusturma_zamani` hücresinden olduğu gibi (v0.3.0 dosyası).
#[test]
fn grup_adlari_ve_atama_zamani() {
    let dosya = sayi_sonucu(&ornek_kucuk(), 2.0, 17);
    let ad = analiz_dosyasi_oku(&dosya).unwrap();
    let s = calistir(&dosya, istek(SonucTuru::Sayi, AnalizAlfa::Bes));
    let (d, k) = ad.parametreler.config.group_labels.clone();
    assert_eq!(
        (s.grup_adlari.deney.as_str(), s.grup_adlari.kontrol.as_str()),
        (d.as_str(), k.as_str())
    );
    let ham = kitap_oku(&dosya)
        .into_iter()
        .find(|(a, _)| a == "Parametreler")
        .unwrap()
        .1
        .into_iter()
        .find(|r| r.first() == Some(&Data::String("olusturma_zamani".into())))
        .and_then(|r| r.get(2).cloned());
    assert_eq!(ham, Some(Data::String("2023-11-14T22:13:20Z".into())));
    assert_eq!(s.atama_zamani.as_deref(), Some("2023-11-14T22:13:20Z"));
    // Desteklenen en eski sürüm (v0.2.0) dosyasında da satır var.
    let v2 = analiz_dosyasi_oku(&senaryolar::testdata(
        "surumler/v0.2.0-ornek-kucuk-sonuc.xlsx",
    ))
    .unwrap();
    assert_eq!(v2.atama_zamani.as_deref(), Some("2023-11-14T22:13:20Z"));
}

/// Analiz sonucunun bütün alt alanlarının sabit listesi. Tabaka başına bir fark (K4) ya da başka
/// bir alan eklenirse test düşer; ekleme koruma kurallarına göre yeniden değerlendirilmelidir.
/// Senaryo her alt nesneyi doldurur: tabakali-600, 5 kişi ayrılır (analiz örneğinde denge var),
/// histogram ve grup özetleri var.
#[test]
fn alt_alanlar_sabit() {
    let dosya = tabakali_bosluklu(|sira, g| sira < 2 || (g == G::Deney && sira == 2));
    // Alanlar B'ye bağlı değil; debug süresi 10 saniyenin altında kalsın diye B = 200
    // (`Analiz::b_ile`, yalnızca test modu).
    let mut a = Analiz::kur(&dosya, istek(SonucTuru::Sayi, AnalizAlfa::Bes)).unwrap();
    while !a.on_cekim().step(1_000).bitti {}
    let s = a.b_ile(200).unwrap();
    let v = json(&s);
    let grup_sayilari = sirali(&["deney", "kontrol"]);
    assert_eq!(anahtarlar(&v["istek"]), sirali(&["sutun", "tur", "alfa"]));
    assert_eq!(
        anahtarlar(&v["sayimlar"]),
        // `eksik_bilgi` ve `rastgele_secilmedi`: listenin tamamı düzeyinde atanmama nedenlerinin
        // sayıları (tasarım cümlesi; kesin metinlerin koşulları, madde 2). Grup ya da tabaka
        // düzeyinde değildir.
        sirali(&[
            "listede",
            "eksik_bilgi",
            "rastgele_secilmedi",
            "atanan",
            "sonuclu",
            "analize_giren"
        ])
    );
    for a in ["atanan", "sonuclu", "analize_giren"] {
        assert_eq!(anahtarlar(&v["sayimlar"][a]), grup_sayilari, "{a}");
    }
    let etki = &v["etki"];
    assert_eq!(
        anahtarlar(etki),
        sirali(&[
            "tau",
            "p",
            "anlamli",
            "mc_se",
            "duyarli",
            "aralik",
            "gruplar",
            "histogram"
        ])
    );
    let p = sirali(&["arti", "eksi", "p"]);
    assert_eq!(anahtarlar(&etki["p"]), p);
    assert_eq!(anahtarlar(&etki["aralik"]), sirali(&["Sinirli"]));
    assert_eq!(
        anahtarlar(&etki["aralik"]["Sinirli"]),
        sirali(&["alt", "ust"])
    );
    assert_eq!(
        anahtarlar(&etki["gruplar"]),
        sirali(&["deney", "kontrol", "g"])
    );
    for g in ["deney", "kontrol"] {
        assert_eq!(
            anahtarlar(&etki["gruplar"][g]),
            sirali(&["n", "ortalama", "ss"]),
            "{g}"
        );
    }
    assert_eq!(
        anahtarlar(&etki["histogram"]),
        sirali(&["sinirlar", "sikliklar", "gozlenen", "tanimsiz"])
    );
    assert_eq!(
        anahtarlar(&v["her_zaman_uc"]),
        sirali(&["tanimsiz", "ayni_bolunme"])
    );
    // Çalışma ölçümleri (süre, ön çekim) sonuçta yok.
    assert!(v.get("on_cekim").is_none() && v.get("sure_sn").is_none());
    assert_eq!(
        anahtarlar(&v["ayrilma"]),
        sirali(&["genel", "fark", "p", "wwc_temkinli", "wwc_iyimser"])
    );
    assert_eq!(anahtarlar(&v["ayrilma"]["p"]), p);
    let d = &v["analiz_ornegi_dengesi"];
    assert_eq!(
        anahtarlar(d),
        sirali(&[
            "n_deney",
            "n_kontrol",
            "tabakalama_sutunlari",
            "satirlar",
            "az_kisili_secenek"
        ])
    );
    // K3e: yalnızca sütun başlıkları (kişi değeri değil).
    assert_eq!(d["tabakalama_sutunlari"], serde_json::json!(["İl"]));
    let satirlar = d["satirlar"].as_array().unwrap();
    assert!(!satirlar.is_empty());
    for r in satirlar {
        assert_eq!(
            anahtarlar(r),
            sirali(&["degisken", "duzey", "tur", "smd_atama", "smd"]),
            "{r}"
        );
    }
    let tabakalar = v["tabakalar"].as_array().unwrap();
    assert!(tabakalar.len() > 1);
    for t in tabakalar {
        assert_eq!(
            anahtarlar(t),
            sirali(&["etiket", "m_s", "w_s", "atanan", "sonuclu", "dustu"]),
            "{t}"
        );
        assert_eq!(anahtarlar(&t["atanan"]), grup_sayilari);
        // K3d: gizlenen tabakada null.
        if !t["sonuclu"].is_null() {
            assert_eq!(anahtarlar(&t["sonuclu"]), grup_sayilari);
        }
    }
}

/// Çalışma ölçümleri (proje sahibi, 22 Aralık 2026): ön çekim farklı noktalarda durdurulduğunda
/// (1 kabulde ve 100 kabulde; ikincisi kesin denetlenir) `AnalizSonucu`'nun JSON'u bayt bayt aynıdır. "Ön çekim sonucu
/// etkilemez" iddiasının kanıtı. Ön çekimin özeti ise durdurulduğu ana bağlıdır.
#[test]
fn on_cekim_sonucu_etkilemez() {
    let dosya = sayi_sonucu(&ornek_kucuk(), 2.0, 17);
    let ist = istek(SonucTuru::Sayi, AnalizAlfa::Bes);
    let calis = |dur: &dyn Fn(&mut Analiz) -> bool| {
        let mut a = Analiz::kur(&dosya, ist.clone()).unwrap();
        while !dur(&mut a) {}
        let ozet = a.on_cekim_ozeti();
        let bloklar: Vec<BlokSonucu> = (0..100).map(|i| a.blok(i)).collect();
        (
            serde_json::to_string(&a.bitir(bloklar).unwrap()).unwrap(),
            ozet,
        )
    };
    // 1 kabulde durur.
    let (bir, o1) = calis(&|a| {
        a.on_cekim().step(1);
        a.on_cekim().durum().kabul >= 1
    });
    // Sonuna kadar (100 kabul ya da 100 000 deneme).
    let (tam, o2) = calis(&|a| a.on_cekim().step(1_000).bitti);
    assert_eq!(o1.kabul, 1);
    assert_eq!(o2.kabul, 100, "{o2:?}");
    assert_eq!(o2.kabul_orani, o2.kabul as f64 / o2.deneme as f64);
    assert!(o2.farkli_atama >= 1 && u64::from(o2.farkli_atama) <= o2.kabul);
    assert_eq!(bir, tam);
}

// ---------------------------------------------------------------------------------------------
// K3d, küçük tabakalar (proje sahibi, 22 Aralık 2026).
// ---------------------------------------------------------------------------------------------

fn gs(deney: u32, kontrol: u32) -> equiset_core::analiz::GrupSayilari {
    equiset_core::analiz::GrupSayilari { deney, kontrol }
}

/// 9/10 kişili tabaka gizlenir, 10/10 kişili tabaka gösterilir; iki küçük tabaka varsa yalnızca
/// onlar gizlenir (tek sınıf: hiçbiri düşmedi).
#[test]
fn k3d_dokuz_gizli_on_gorunur_iki_kucuk() {
    use equiset_core::analiz::akis::k3d_gizle;
    assert_eq!(
        k3d_gizle(&[gs(9, 10), gs(10, 10), gs(5, 6), gs(50, 50)], &[false; 4]),
        [true, false, true, false]
    );
    assert_eq!(
        k3d_gizle(&[gs(10, 9), gs(10, 10), gs(12, 11)], &[false; 3]),
        [true, true, false],
        "tek küçük: 10/10 tamamlayıcı olarak gizlenir"
    );
}

/// Bir sınıfta tek küçük tabaka varsa, aynı sınıfın kalanları arasında atamadaki en küçük grup
/// sayısı en az olan da gizlenir; eşitlikte tabaka sırasında ilk olan. Sınıfta başka tabaka yoksa
/// yalnızca o.
#[test]
fn k3d_tamamlayici_gizleme() {
    use equiset_core::analiz::akis::k3d_gizle;
    assert_eq!(
        k3d_gizle(
            &[gs(9, 10), gs(30, 30), gs(20, 25), gs(40, 40)],
            &[false; 4]
        ),
        [true, false, true, false]
    );
    assert_eq!(
        k3d_gizle(&[gs(30, 30), gs(20, 20), gs(25, 20), gs(1, 2)], &[false; 4]),
        [false, true, false, true],
        "eşitlikte ilk"
    );
    assert_eq!(
        k3d_gizle(&[gs(30, 30), gs(20, 20), gs(25, 20), gs(1, 2)], &[true; 4]),
        [false, true, false, true],
        "bütün tabakalar düştü: tek sınıf"
    );
    assert_eq!(k3d_gizle(&[gs(3, 4)], &[false]), [true]);
    assert_eq!(k3d_gizle(&[gs(3, 4)], &[true]), [true]);
    assert_eq!(
        k3d_gizle(&[gs(10, 10), gs(30, 30)], &[false, true]),
        [false, false]
    );
}

/// K3d, sınıf içinde tamamlayıcı gizleme (Görev 11 düzeltme turu 3): "düştü" ve "düşmedi" iki ayrı
/// sınıftır.
/// - İki sınıfta da tek gizli tabaka: her sınıfta kendi tamamlayıcısı gizlenir; öbür sınıfın daha
///   küçük tabakası seçilmez.
/// - Güvenlik incelemesinin düzeni (İzmir düşmedi, Bursa düştü): eski kural iki gizli tabakayı
///   yeterli sayıyordu; yeni kuralda düşmeyenlerden İstanbul da gizlenir. Bursa sınıfında tek
///   tabakadır: bir şey yapılmaz.
/// - Tek düşmüş tabaka gizli değilse (≥ 10/10) gizlenmez.
#[test]
fn k3d_sinif_ici() {
    use equiset_core::analiz::akis::k3d_gizle;
    // A 6/6 düşmedi, B 3/4 düştü; C 30/30 ve D 12/12 düşmedi; E 40/40 ve F 20/25 düştü.
    assert_eq!(
        k3d_gizle(
            &[
                gs(6, 6),
                gs(3, 4),
                gs(30, 30),
                gs(12, 12),
                gs(40, 40),
                gs(20, 25)
            ],
            &[false, true, false, false, true, true]
        ),
        [true, true, false, true, false, true],
        "iki sınıfta da tek gizli"
    );
    // Öbür sınıftaki daha küçük tabaka (11/11, düştü) seçilmez.
    assert_eq!(
        k3d_gizle(
            &[gs(5, 5), gs(11, 11), gs(30, 30), gs(20, 20)],
            &[false, true, false, false]
        ),
        [true, false, false, true]
    );
    // İnceleme: Ankara 12/12, İstanbul 10/11, İzmir 6/6, Bursa 2/1 (düştü).
    assert_eq!(
        k3d_gizle(
            &[gs(12, 12), gs(10, 11), gs(6, 6), gs(2, 1)],
            &[false, false, false, true]
        ),
        [false, true, true, true]
    );
    // Tek düşmüş tabaka büyükse gizlenmez; düşmeyen sınıfta iki küçük tabaka varsa yalnızca onlar.
    assert_eq!(
        k3d_gizle(
            &[gs(12, 12), gs(5, 6), gs(6, 6), gs(20, 20)],
            &[false, false, false, true]
        ),
        [false, true, true, false]
    );
}

/// K3d akışta: gizlenen tabakalar `k3d_gizle`'nin (atanan sayıları ve "düştü" ile) verdiğidir;
/// gizlenenlerde `sonuclu` yoktur, gösterilenlerde vardır. Her tabakada `w_s > 0` ve `m_s` atanan
/// sayılarının toplamıdır. (Atanan sayılarının, iki ağırlığın ve durumun Excel'deki yeri
/// `analiz_yaz::k3d_tabakalar_sayfasi`'nda denetlenir.)
#[test]
fn k3d_akista() {
    use equiset_core::analiz::akis::k3d_gizle;
    // tabakali-600, 30/30 (R doğrulamasının "tabakali" tasarımı): küçük tabakalar var. B = 200
    // (`b_ile`, test modu; tabaka satırları B'ye bağlı değil).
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
    let c = senaryolar::yapilandirma(&b, "Sheet1", &roller, 30, 30, senaryolar::TOHUM);
    let mut a = Allocator::new(&b, c).unwrap();
    assert!(a.step(u32::MAX).unwrap().accepted);
    let atama = sonuc_yaz(&a.finish().unwrap()).unwrap();
    let mut r = ChaCha20Rng::seed_from_u64(31);
    let dosya = sonuc_ekle(&atama, |_, g| {
        let e = 50.0 + 2.0 * gurultu(&mut r);
        (g != G::Atanmadi).then_some(e)
    });
    let mut a = Analiz::kur(&dosya, istek(SonucTuru::Sayi, AnalizAlfa::Bes)).unwrap();
    while !a.on_cekim().step(1_000).bitti {}
    let s = a.b_ile(200).unwrap();
    let atanan: Vec<_> = s.tabakalar.iter().map(|t| t.atanan).collect();
    let dustu: Vec<bool> = s.tabakalar.iter().map(|t| t.dustu).collect();
    let beklenen = k3d_gizle(&atanan, &dustu);
    assert!(beklenen.iter().any(|&g| g), "küçük tabaka yok");
    for (t, &g) in s.tabakalar.iter().zip(&beklenen) {
        assert_eq!(t.sonuclu.is_none(), g, "{}", t.etiket);
        assert!(t.w_s > 0.0 && t.m_s == t.atanan.deney + t.atanan.kontrol);
    }
    // K5'in genişlemesi: herkesin sonucu var (üçüncü koşul eksik), uyarı yok.
    assert_eq!(s.sayimlar.sonuclu, s.sayimlar.atanan);
    assert!(!s.kucuk_tabaka_uyarisi && !s.kucuk_ornek_uyarisi);
}

/// K5'in genişlemesi (proje sahibi, 23 Aralık 2026): küçük tabaka uyarısı üç koşulun hepsiyle
/// açıktır (etkin tabakalama; atama anında bir tabakada bir grupta 10'dan az kişi; sonucu olmayan
/// atanan kişi). Koşullardan biri eksikse kapalıdır. Eşik atama anındaki sayılara bakar: 9/10
/// küçük, 10/10 küçük değildir.
#[test]
fn k5_kucuk_tabaka_kosullari() {
    use equiset_core::analiz::akis::kucuk_tabaka_uyarisi;
    let kucuk = [gs(30, 30), gs(9, 10), gs(20, 20)];
    let buyuk = [gs(30, 30), gs(10, 10), gs(20, 20)];
    assert!(kucuk_tabaka_uyarisi(true, &kucuk, true), "üçü birden");
    assert!(
        !kucuk_tabaka_uyarisi(false, &kucuk, true),
        "tabakalama etkin değil"
    );
    assert!(
        !kucuk_tabaka_uyarisi(true, &buyuk, true),
        "küçük tabaka yok"
    );
    assert!(
        !kucuk_tabaka_uyarisi(true, &kucuk, false),
        "herkesin sonucu var"
    );
    assert!(
        kucuk_tabaka_uyarisi(true, &[gs(10, 10), gs(12, 3)], true),
        "Kontrol küçük"
    );
    assert!(!kucuk_tabaka_uyarisi(false, &[gs(5, 5)], false));
}
