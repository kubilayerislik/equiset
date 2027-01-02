//! Analiz R doğrulamasının senaryoları (Görev 9): örnek (`analiz_girdileri`) ve
//! `dogrulama_analiz` testi aynı kodu kullanır. Tümü sentetiktir; atama ve sonuç değerleri sabit
//! tohumlardan gelir.
//!
//! Senaryolar (girdi dosyaları `validation/girdiler/analiz_<ad>-{kisi,ozet}.csv`; referans
//! atamaları tasarım başına bir dosyadadır, `analiz_<atama>-atama.csv`):
//! - `tabakasiz`: `ornek-kucuk` (10/10, tabakasız), ayrılma yok, τ = 1,5 eklenmiş sayı sonucu;
//! - `tabakali`: `tabakali-600` (30/30), tabakaya ve gruba göre değişen ayrılma, τ = 1;
//! - `bos_tabaka`: aynı tasarım; ilk tabakanın Kontrol grubu tamamen ayrılmış (gözlenen
//!   atamada tabaka düşer), öbür tabakalarda hafif ayrılma, τ = 1;
//! - `kucuk`: `ornek-kucuk`, yalnızca 2 Deney ve 3 Kontrol kişisinin sonucu var. Her zaman uç
//!   atamaların iki türü de (tanımsız ve gözlenen gibi bölünme) yüzlerce kez oluşur; aralık bütün
//!   gerçek sayılardır; K1, K2 ve K5 açıktır;
//! - `genis_uc` (düzeltme turu 1, a): `tabakali-600` tasarımı; ilk görülen iki tabakada birer Deney
//!   ve birer Kontrol kişisinin sonucu var, öbürlerinde yok. Gözlenen atamada iki tabaka da durur;
//!   referans atamalarında biri düşüp öbürü gözlenen gibi bölünebilir. Genişletilmiş "her zaman uç"
//!   tanımı burada eski tanımdan (gözlenenle aynı bölünme ya da tanımsız) ayrılır;
//! - `evet_hayir` (düzeltme turu 1, b): `tabakali-600` tasarımı, 0/1 sonuç, tabakaya göre değişen
//!   oran, %8 ayrılma.
#![allow(dead_code)]

#[path = "../senaryolar/mod.rs"]
pub mod senaryolar;

use std::io::Cursor;

use calamine::{Data, Reader, Xlsx, open_workbook_from_rs};
use equiset_core::Role::{Categorical, Id, Numeric, Stratum, Unused};
use equiset_core::analiz::{
    Analiz, AnalizAlfa, AnalizIstegi, AnalizSonucu, BlokSonucu, SonucTuru, analiz_dosyasi_oku,
};
use equiset_core::io::sayfa::SayfaGorevi;
use equiset_core::{Allocator, sonuc_yaz};
use rand_chacha::ChaCha20Rng;
use rand_chacha::rand_core::SeedableRng;
use rust_xlsxwriter::{DocProperties, ExcelDateTime, Format, Formula, Workbook};

/// Sonuç sütununun başlığı.
pub const SUTUN: &str = "Son test";

/// Bir analiz senaryosu: sonuç sütunu eklenmiş sonuç dosyası ve istek.
pub struct AnalizSen {
    pub ad: &'static str,
    /// Referans atamalarının dosyasını yazan senaryo (`analiz_<atama>-atama.csv`). Aynı tasarımı
    /// paylaşan senaryoların atamaları aynıdır (çekim yalnızca tasarıma ve tohuma bağlıdır).
    pub atama: &'static str,
    pub xlsx: Vec<u8>,
    pub istek: AnalizIstegi,
}

/// Satırın grubu (Atama sayfasındaki Grup hücresinden).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum G {
    Deney,
    Kontrol,
    Atanmadi,
}

// Girdi dosyaları teste gömülür (`tests/altin.rs` gibi): wasm32-wasip1'de (wasmtime) dosya sistemi
// yoktur; altın analiz dosyaları wasm'da da doğrulanır (proje sahibi, 24 Aralık 2026).

/// `testdata/surumler/v0.3.0-ornek-kucuk-sonuc.xlsx`.
pub const ORNEK_KUCUK_V030: &[u8] =
    include_bytes!("../../../../testdata/surumler/v0.3.0-ornek-kucuk-sonuc.xlsx");
/// `testdata/surumler/v0.2.0-ornek-kucuk-sonuc.xlsx`.
pub const ORNEK_KUCUK_V020: &[u8] =
    include_bytes!("../../../../testdata/surumler/v0.2.0-ornek-kucuk-sonuc.xlsx");
/// Sonuç sütunlu sabit girdiler (Görev 20e; proje sahibi, 1 Ocak 2027, "20e'ye ek" b): sütun
/// testte yazılmaz; altın analiz dosyaları yazıcıdaki değişikliklerden bağımsızdır. Nasıl
/// üretildikleri `testdata/surumler/README.md`'de.
pub const ORNEK_KUCUK_V030_SONUCLU: &[u8] =
    include_bytes!("../../../../testdata/surumler/v0.3.0-ornek-kucuk-sonuclu.xlsx");
pub const ORNEK_KUCUK_V020_SONUCLU: &[u8] =
    include_bytes!("../../../../testdata/surumler/v0.2.0-ornek-kucuk-sonuclu.xlsx");
pub const ORNEK_KUCUK_V030_KUCUK: &[u8] =
    include_bytes!("../../../../testdata/surumler/v0.3.0-ornek-kucuk-sonuclu-kucuk.xlsx");
pub const ORNEK_KUCUK_V030_TAU_TANIMSIZ: &[u8] =
    include_bytes!("../../../../testdata/surumler/v0.3.0-ornek-kucuk-sonuclu-tau-tanimsiz.xlsx");
pub const ORNEK_KUCUK_V030_SDP_SIFIR: &[u8] =
    include_bytes!("../../../../testdata/surumler/v0.3.0-ornek-kucuk-sonuclu-sdp-sifir.xlsx");
pub const V031_OZEL_DUZEYLER_SONUCLU: &[u8] =
    include_bytes!("../../../../testdata/surumler/v0.3.1-ozel-duzeyler-sonuclu.xlsx");
pub const V031_NOT_ASSIGNED_SONUCLU: &[u8] =
    include_bytes!("../../../../testdata/surumler/v0.3.1-not-assigned-sonuclu.xlsx");
pub const V031_DIGER_OTHER_SONUCLU: &[u8] =
    include_bytes!("../../../../testdata/surumler/v0.3.1-diger-other-sonuclu.xlsx");
/// `testdata/tabakali-600.xlsx`.
pub const TABAKALI_600: &[u8] = include_bytes!("../../../../testdata/tabakali-600.xlsx");

pub fn ornek_kucuk() -> Vec<u8> {
    ORNEK_KUCUK_V030.to_vec()
}

/// `tabakali-600`, R doğrulamasındaki "tabakali" senaryosunun rolleriyle ve 30/30 ile atanır.
/// Atama belirlenimci olduğu için test ikili dosyası başına bir kez yapılır (debug süresi).
pub fn tabakali_60() -> Vec<u8> {
    static D: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
    D.get_or_init(tabakali_60_ata).clone()
}

fn tabakali_60_ata() -> Vec<u8> {
    let b = TABAKALI_600.to_vec();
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
    sonuc_yaz(&a.finish().unwrap()).unwrap()
}

/// Çalışma kitabının bütün sayfaları, sırasıyla; ızgara (0, 0)'dan başlar.
pub fn kitap_oku(xlsx: &[u8]) -> Vec<(String, Vec<Vec<Data>>)> {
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

/// Test girdilerinin sabit oluşturma zamanı (`tests/altin.rs`'teki `cokme-girdi.xlsx` ile aynı).
pub fn sabit_zaman() -> ExcelDateTime {
    ExcelDateTime::from_ymd(2023, 11, 14)
        .unwrap()
        .and_hms(22, 13, 20)
        .unwrap()
}

/// Sayfaları değerleriyle yazar (biçimler kopyalanmaz; tarih hücresi tarih biçimli sayıdır).
/// Oluşturma zamanı sabittir (2023-11-14 22:13:20); böylece aynı sayfalar aynı baytları verir
/// (altın analiz dosyalarının `girdi_sha256`'sı).
pub fn kitap_yaz(sayfalar: &[(String, Vec<Vec<Data>>)]) -> Vec<u8> {
    let mut wb = Workbook::new();
    wb.set_properties(&DocProperties::new().set_creation_datetime(&sabit_zaman()));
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

/// Atama sayfasının en sağına `SUTUN` başlıklı sonuç sütunu ekler. `deger(i, g, tabaka)`: dosyadaki
/// i. kişi satırının (0 tabanlı) değeri; `tabaka` satırın Tabaka hücresinin metnidir; `None` boş
/// hücredir.
pub fn sonuc_ekle(xlsx: &[u8], deger: impl FnMut(usize, G, &str) -> Option<f64>) -> Vec<u8> {
    sonuc_ekle_adli(xlsx, SUTUN, deger)
}

/// `sonuc_ekle`, sonuç sütununun başlığı `baslik` olarak.
pub fn sonuc_ekle_adli(
    xlsx: &[u8],
    baslik: &str,
    mut deger: impl FnMut(usize, G, &str) -> Option<f64>,
) -> Vec<u8> {
    let p = analiz_dosyasi_oku(xlsx).unwrap().parametreler;
    let (deney, kontrol) = p.config.group_labels.clone();
    let grup_basligi = p.atama_sutunlari.grup.clone();
    let tabaka_basligi = p.atama_sutunlari.tabaka.clone();
    // Atama sayfasının adı: sürüm 3'te `sayfalar` eşlemesinden (İngilizce dosyada "Assignment").
    let atama = p
        .sayfalar
        .get(&SayfaGorevi::Atama)
        .map_or("Atama", String::as_str);
    let mut sayfalar = kitap_oku(xlsx);
    let izgara = &mut sayfalar
        .iter_mut()
        .find(|(ad, _)| ad == atama)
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
    izgara[0].push(Data::String(baslik.into()));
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
pub fn gurultu(r: &mut ChaCha20Rng) -> f64 {
    (0..12).map(|_| senaryolar::tekduze(r)).sum::<f64>() - 6.0
}

pub fn istek() -> AnalizIstegi {
    AnalizIstegi {
        sutun: SUTUN.into(),
        tur: SonucTuru::Sayi,
        alfa: AnalizAlfa::Bes,
    }
}

/// Tabakasız, ayrılmasız: 50 + 2·gürültü + 1,5·W.
fn tabakasiz() -> Vec<u8> {
    let mut r = ChaCha20Rng::seed_from_u64(9_001);
    sonuc_ekle(&ornek_kucuk(), |_, g, _| {
        let e = 50.0 + 2.0 * gurultu(&mut r);
        match g {
            G::Deney => Some(e + 1.5),
            G::Kontrol => Some(e),
            G::Atanmadi => None,
        }
    })
}

/// Tabakalı, tabakaya ve gruba göre değişen ayrılma: tabakalar ilk görülme sırasıyla numaralanır;
/// k. tabakada Deney kişisinin sonucu (0,05 + 0,04·k), Kontrol kişisininki (0,10 + 0,02·k)
/// olasılıkla boştur (k 0'dan). Sonuç: 50 + 2·gürültü + k + W.
fn tabakali() -> Vec<u8> {
    let mut r = ChaCha20Rng::seed_from_u64(9_002);
    let mut tabakalar: Vec<String> = Vec::new();
    sonuc_ekle(&tabakali_60(), |_, g, tabaka| {
        let e = 50.0 + 2.0 * gurultu(&mut r);
        let u = senaryolar::tekduze(&mut r);
        if g == G::Atanmadi {
            return None;
        }
        let k = match tabakalar.iter().position(|t| t == tabaka) {
            Some(k) => k,
            None => {
                tabakalar.push(tabaka.to_string());
                tabakalar.len() - 1
            }
        } as f64;
        let (eksik, etki) = match g {
            G::Deney => (0.05 + 0.04 * k, 1.0),
            _ => (0.10 + 0.02 * k, 0.0),
        };
        (u >= eksik).then_some(e + k + etki)
    })
}

/// Boş tabakalı: ilk görülen tabakanın Kontrol grubunun hepsi ayrılmış, Deney grubundan yalnızca
/// ilk iki kişinin sonucu var. Gözlenen atamada tabaka düşer; referans atamalarında iki kişi aynı
/// gruba düştükçe düşer, ayrı gruplara düştükçe kalır (kısmi düşme). Öbür kişilerin sonucu
/// 0,1 olasılıkla boş. Sonuç: 50 + 2·gürültü + W.
fn bos_tabaka() -> Vec<u8> {
    let mut r = ChaCha20Rng::seed_from_u64(9_003);
    let mut ilk: Option<String> = None;
    let mut ilk_deney = 0u32;
    sonuc_ekle(&tabakali_60(), |_, g, tabaka| {
        let e = 50.0 + 2.0 * gurultu(&mut r);
        let u = senaryolar::tekduze(&mut r);
        if g == G::Atanmadi {
            return None;
        }
        let ilk = ilk.get_or_insert_with(|| tabaka.to_string());
        if tabaka == ilk {
            if g == G::Kontrol {
                return None;
            }
            ilk_deney += 1;
            return (ilk_deney <= 2).then_some(e + 1.0);
        }
        let etki = if g == G::Deney { 1.0 } else { 0.0 };
        (u >= 0.1).then_some(e + etki)
    })
}

/// Küçük: yalnızca ilk 2 Deney ve ilk 3 Kontrol kişisinin sonucu var (kişi başına farklı,
/// tam sayı olmayan değerler). Sabit dosya (Görev 20e): `ornek_kucuk()`'a `sonuc_ekle` ile,
/// `ChaCha20Rng::seed_from_u64(9_004)`, 50 + 2·gürültü (Deney'e + 1) yazıldı
/// (`testdata/surumler/README.md`).
fn kucuk() -> Vec<u8> {
    ORNEK_KUCUK_V030_KUCUK.to_vec()
}

/// Genişletilmiş "her zaman uç" (düzeltme turu 1, a): ilk görülen iki tabakada yalnızca ilk Deney
/// ve ilk Kontrol kişisinin sonucu var (kişi başına farklı, tam sayı olmayan değerler); öbür
/// tabakalarda kimsenin sonucu yok (her atamada düşerler).
fn genis_uc() -> Vec<u8> {
    let mut r = ChaCha20Rng::seed_from_u64(9_005);
    let mut secilen: Vec<(String, bool, bool)> = Vec::new();
    sonuc_ekle(&tabakali_60(), |_, g, tabaka| {
        let e = 50.0 + 2.0 * gurultu(&mut r);
        if g == G::Atanmadi {
            return None;
        }
        let i = match secilen.iter().position(|(t, _, _)| t == tabaka) {
            Some(i) => i,
            None if secilen.len() < 2 => {
                secilen.push((tabaka.to_string(), false, false));
                secilen.len() - 1
            }
            None => return None,
        };
        let (_, d, k) = &mut secilen[i];
        let alan = if g == G::Deney { d } else { k };
        if *alan {
            return None;
        }
        *alan = true;
        Some(e + if g == G::Deney { 1.0 } else { 0.0 })
    })
}

/// Evet/hayır (düzeltme turu 1, b): k. tabakada (ilk görülme sırasıyla, 0'dan) Kontrol için
/// P(1) = 0,3 + 0,1·k, Deney için 0,25 fazlası; her kişinin sonucu 0,08 olasılıkla boş.
fn evet_hayir() -> Vec<u8> {
    evet_hayir_sonucu(&tabakali_60(), SUTUN)
}

/// `evet_hayir`'in sonuç sütunu kuralı, verilen atama dosyasına ve başlıkla (İngilizce ikiz
/// `evet_hayir_en`'in sabit girdisi de bu kuralla yazıldı; `testdata/surumler/README.md`).
pub fn evet_hayir_sonucu(atama: &[u8], baslik: &str) -> Vec<u8> {
    let mut r = ChaCha20Rng::seed_from_u64(9_006);
    let mut tabakalar: Vec<String> = Vec::new();
    sonuc_ekle_adli(atama, baslik, |_, g, tabaka| {
        let u = senaryolar::tekduze(&mut r);
        let v = senaryolar::tekduze(&mut r);
        if g == G::Atanmadi {
            return None;
        }
        let k = match tabakalar.iter().position(|t| t == tabaka) {
            Some(k) => k,
            None => {
                tabakalar.push(tabaka.to_string());
                tabakalar.len() - 1
            }
        } as f64;
        let olasilik = 0.3 + 0.1 * k + if g == G::Deney { 0.25 } else { 0.0 };
        (v >= 0.08).then_some(f64::from(u8::from(u < olasilik)))
    })
}

/// Bütün senaryolar, sabit sırayla.
pub fn tumu() -> Vec<AnalizSen> {
    let evet_hayir_istegi = AnalizIstegi {
        tur: SonucTuru::EvetHayir,
        ..istek()
    };
    vec![
        AnalizSen {
            ad: "tabakasiz",
            atama: "tabakasiz",
            xlsx: tabakasiz(),
            istek: istek(),
        },
        AnalizSen {
            ad: "tabakali",
            atama: "tabakali",
            xlsx: tabakali(),
            istek: istek(),
        },
        AnalizSen {
            ad: "bos_tabaka",
            atama: "tabakali",
            xlsx: bos_tabaka(),
            istek: istek(),
        },
        AnalizSen {
            ad: "kucuk",
            atama: "tabakasiz",
            xlsx: kucuk(),
            istek: istek(),
        },
        AnalizSen {
            ad: "genis_uc",
            atama: "tabakali",
            xlsx: genis_uc(),
            istek: istek(),
        },
        AnalizSen {
            ad: "evet_hayir",
            atama: "tabakali",
            xlsx: evet_hayir(),
            istek: evet_hayir_istegi,
        },
    ]
}

// ---------------------------------------------------------------------------------------------
// Analiz Excel'i testlerinin ve altın analiz dosyalarının ortak kurucuları (`analiz_yaz.rs`,
// `altin_analiz.rs`; proje sahibi, 24 Aralık 2026). Kendi çalışma kitabını kuranların oluşturma
// zamanı sabittir; böylece girdi baytları her koşuda aynıdır.

/// Çalışma kitabının oluşturma zamanını [`sabit_zaman`] yapar.
pub fn sabit_zamanli(wb: &mut Workbook) {
    wb.set_properties(&DocProperties::new().set_creation_datetime(&sabit_zaman()));
}

/// ornek-kucuk; Kontrol'ün bütün sonuçları boş: gözlenen atamada τ̂ tanımsız (bütün tabakalar
/// düştü). Sabit dosya (Görev 20e): `ornek_kucuk()`'a `sonuc_ekle` ile,
/// `ChaCha20Rng::seed_from_u64(9_101)`, yalnızca Deney'e 50 + 2·gürültü yazıldı
/// (`testdata/surumler/README.md`).
pub fn tau_tanimsiz() -> Vec<u8> {
    ORNEK_KUCUK_V030_TAU_TANIMSIZ.to_vec()
}

/// `grup_adli` senaryosunun grup adları (beş noktadaki kararlar 1).
pub const GRUP_ADLARI: (&str, &str) = ("Müdahale", "Karşılaştırma");

/// Kullanıcının grup adları: tabakali-600, 30/30, grup adları [`GRUP_ADLARI`]; %10 ayrılma.
pub fn grup_adli() -> Vec<u8> {
    let b = TABAKALI_600.to_vec();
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
    let mut c = senaryolar::yapilandirma(&b, "Sheet1", &roller, 30, 30, senaryolar::TOHUM);
    c.group_labels = (GRUP_ADLARI.0.into(), GRUP_ADLARI.1.into());
    let mut a = Allocator::new(&b, c).unwrap();
    assert!(a.step(u32::MAX).unwrap().accepted);
    let atama = sonuc_yaz(&a.finish().unwrap()).unwrap();
    let mut r = ChaCha20Rng::seed_from_u64(9_102);
    sonuc_ekle(&atama, |_, g, _| {
        let e = 50.0 + 2.0 * gurultu(&mut r);
        let u = senaryolar::tekduze(&mut r);
        (g != G::Atanmadi && u >= 0.1).then_some(e)
    })
}

/// Atama dosyasına sonuç sütunu: her grubun dosya sırasıyla ilk üç kişisinin sonucu yok (6 kişi
/// ayrılır).
pub fn ilk_uc_ayrilir(atama: &[u8], tohum: u64) -> Vec<u8> {
    let mut r = ChaCha20Rng::seed_from_u64(tohum);
    let mut sayac: std::collections::BTreeMap<bool, u32> = std::collections::BTreeMap::new();
    sonuc_ekle(atama, |_, g, _| {
        let e = 50.0 + 2.0 * gurultu(&mut r);
        if g == G::Atanmadi {
            return None;
        }
        let i = sayac.entry(g == G::Deney).or_insert(0);
        *i += 1;
        (*i > 3).then_some(e + if g == G::Deney { 1.0 } else { 0.0 })
    })
}

/// B3 ve K3e'nin çökmüş tasarımı (proje sahibi, 23 Aralık 2026): tabakalama istenmiş ama tek
/// tabakaya çökmüştür (`StrataPlan::etkin == false`). 120 kişi, 30/30; iki tabakalama sütunu:
/// "Cinsiyet" iki seçenekli (60/60) ve "Okul" 20 seçenekli (her biri 6 kişi). Bileşimler 3 kişilik
/// olduğu için hepsi küçüktür (3 · 30 < 120) ve tek tabaka kalır. Her grubun ilk üç kişisi ayrılır.
pub fn cokmus_tabakali() -> Vec<u8> {
    let mut wb = Workbook::new();
    sabit_zamanli(&mut wb);
    let ws = wb.add_worksheet();
    ws.set_name("Sheet1").unwrap();
    for (c, h) in ["Kimlik", "Cinsiyet", "Okul"].iter().enumerate() {
        ws.write_string(0, c as u16, *h).unwrap();
    }
    for i in 0..120u32 {
        let r = i + 1;
        ws.write_string(r, 0, format!("C{i:03}")).unwrap();
        ws.write_string(r, 1, ["Kadın", "Erkek"][(i % 2) as usize])
            .unwrap();
        ws.write_string(r, 2, format!("Okul {:02}", (i / 2) % 20 + 1))
            .unwrap();
    }
    let b = wb.save_to_buffer().unwrap();
    let c = senaryolar::yapilandirma(
        &b,
        "Sheet1",
        &[Id, Stratum, Stratum],
        30,
        30,
        senaryolar::TOHUM,
    );
    let mut a = Allocator::new(&b, c).unwrap();
    assert!(a.step(u32::MAX).unwrap().accepted);
    ilk_uc_ayrilir(&sonuc_yaz(&a.finish().unwrap()).unwrap(), 9_117)
}

/// Tasarım cümlesinin senaryoları (kesin metinlerin koşulları, madde 2): 40 kişi ("Kimlik", "X");
/// ilk `eksik` kişinin X'i boştur ve eksik satırlar dışarıda bırakılır (`ExcludeRows`); n_T/n_C
/// atanır. Her atananın sonucu vardır.
pub fn tasarim_dosyasi(eksik: u32, n_t: u32, n_c: u32, tohum: u64) -> Vec<u8> {
    let mut wb = Workbook::new();
    sabit_zamanli(&mut wb);
    let ws = wb.add_worksheet();
    ws.set_name("Sheet1").unwrap();
    for (c, h) in ["Kimlik", "X"].iter().enumerate() {
        ws.write_string(0, c as u16, *h).unwrap();
    }
    for i in 0..40u32 {
        let r = i + 1;
        ws.write_string(r, 0, format!("D{i:03}")).unwrap();
        if i >= eksik {
            ws.write_number(r, 1, f64::from((i * 37) % 101) / 3.0)
                .unwrap();
        }
    }
    let b = wb.save_to_buffer().unwrap();
    let mut c = senaryolar::yapilandirma(&b, "Sheet1", &[Id, Numeric], n_t, n_c, senaryolar::TOHUM);
    c.missing = equiset_core::MissingMethod::ExcludeRows;
    let mut a = Allocator::new(&b, c).unwrap();
    assert!(a.step(u32::MAX).unwrap().accepted);
    let atama = sonuc_yaz(&a.finish().unwrap()).unwrap();
    let mut r = ChaCha20Rng::seed_from_u64(tohum);
    sonuc_ekle(&atama, |_, g, _| {
        let e = 50.0 + 2.0 * gurultu(&mut r);
        (g != G::Atanmadi).then_some(e)
    })
}

/// Gösterge satırı senaryosu (Görev 20d; `v040_gosterge` altın önerisi): 80 kişi; "Yaş" sayı
/// sütununun 30 hücresi boş (eksik = ortalama + gösterge), "Cinsiyet" iki seçenekli; tabakalama
/// yok, 40/40. Sonuç 50 + 2·gürültü + 0,5·Deney; atananların yaklaşık %15'inin sonucu boş (tohum
/// 9361). Atamada iki grupta da en az 10 eksik ve 10 dolu "Yaş" (K3b gizlemez); ayrılma 5'ten çok
/// (S2 gizlemez). `dil` İngilizceyse girdi ve sonuç dosyası İngilizcedir ("ID", "Age", "Gender":
/// "Female"/"Male", "Post test"; Treatment/Control, `config.dil` En).
///
/// Altınlar (`v040_gosterge`, `v040_gosterge_en`) aynı senaryonun sabit dosyalarını kullanır:
/// girdi `gosterge_girdi`, atama v0.4.0 etiketinin çekirdeğiyle `gosterge_yapilandirma`'dan, sonuç
/// sütunu `gosterge_sonuc_ekle` ile (`testdata/surumler/README.md`). Bu işlev üçünü birleştirir.
pub fn gosterge_dosyasi(dil: equiset_core::Dil) -> Vec<u8> {
    let b = gosterge_girdi(dil);
    let mut a = Allocator::new(&b, gosterge_yapilandirma(&b, dil)).unwrap();
    assert!(a.step(u32::MAX).unwrap().accepted);
    let atama = sonuc_yaz(&a.finish().unwrap()).unwrap();
    gosterge_sonuc_ekle(&atama, dil)
}

/// Gösterge senaryosunun sonuç sütununun başlığı.
pub fn gosterge_sutunu(dil: equiset_core::Dil) -> &'static str {
    if dil == equiset_core::Dil::En {
        "Post test"
    } else {
        SUTUN
    }
}

/// Gösterge senaryosunun girdisinin yazılışı; `r` tohum 9361 akışı (girdiden sonra sonuç için
/// sürer).
fn gosterge_girdi_yaz(dil: equiset_core::Dil, r: &mut ChaCha20Rng) -> Vec<u8> {
    let en = dil == equiset_core::Dil::En;
    let (kimlik, yas, cinsiyet) = if en {
        ("ID", "Age", "Gender")
    } else {
        ("Kimlik", "Yaş", "Cinsiyet")
    };
    let secenek = if en {
        ["Female", "Male"]
    } else {
        ["Kadın", "Erkek"]
    };
    let mut wb = Workbook::new();
    sabit_zamanli(&mut wb);
    let ws = wb.add_worksheet();
    ws.set_name("Sheet1").unwrap();
    for (c, h) in [kimlik, yas, cinsiyet].iter().enumerate() {
        ws.write_string(0, c as u16, *h).unwrap();
    }
    for i in 0..80u32 {
        let satir = i + 1;
        ws.write_string(satir, 0, format!("P{i:03}")).unwrap();
        if !matches!(i % 8, 0 | 3 | 5) {
            let y = 20.0 + (senaryolar::tekduze(r) * 40.0).floor();
            ws.write_number(satir, 1, y).unwrap();
        }
        let s = usize::from(senaryolar::tekduze(r) < 0.5);
        ws.write_string(satir, 2, secenek[s]).unwrap();
    }
    wb.save_to_buffer().unwrap()
}

/// Gösterge senaryosunun girdisi (katılımcı dosyası, "Sheet1").
pub fn gosterge_girdi(dil: equiset_core::Dil) -> Vec<u8> {
    gosterge_girdi_yaz(dil, &mut ChaCha20Rng::seed_from_u64(9_361))
}

/// Gösterge senaryosunun atama yapılandırması: Kimlik kimlik, Yaş sayı, Cinsiyet seçenek; 40/40,
/// tohum `senaryolar::TOHUM`, eksik = ortalama + gösterge; İngilizcede `dil` En ve Treatment/Control.
pub fn gosterge_yapilandirma(
    girdi: &[u8],
    dil: equiset_core::Dil,
) -> equiset_core::AllocationConfig {
    let mut c = senaryolar::yapilandirma(
        girdi,
        "Sheet1",
        &[Id, Numeric, Categorical],
        40,
        40,
        senaryolar::TOHUM,
    );
    c.dil = dil;
    if dil == equiset_core::Dil::En {
        c.group_labels = ("Treatment".into(), "Control".into());
    }
    c
}

/// Gösterge senaryosunun sonuç sütunu, atama dosyasına: tohum 9361 akışı girdinin yazılışından
/// sonra sürer.
pub fn gosterge_sonuc_ekle(atama: &[u8], dil: equiset_core::Dil) -> Vec<u8> {
    let mut r = ChaCha20Rng::seed_from_u64(9_361);
    gosterge_girdi_yaz(dil, &mut r);
    sonuc_ekle_adli(atama, gosterge_sutunu(dil), |_, g, _| {
        let e = 50.0 + 2.0 * gurultu(&mut r);
        let ayrildi = senaryolar::tekduze(&mut r) < 0.15;
        match g {
            G::Atanmadi => None,
            _ if ayrildi => None,
            G::Deney => Some(e + 0.5),
            G::Kontrol => Some(e),
        }
    })
}

/// SD_p = 0 senaryosu (K6): ornek-kucuk, her atananın sonucu 5. Sabit dosya (Görev 20e):
/// `ornek_kucuk()`'a `sonuc_ekle` ile yazıldı (`testdata/surumler/README.md`).
pub fn sdp_sifir() -> Vec<u8> {
    ORNEK_KUCUK_V030_SDP_SIFIR.to_vec()
}

/// Bütün akış, tek işçide: ön çekim bitene kadar, bloklar 0..100 sırasıyla, `bitir`.
pub fn calistir(xlsx: &[u8], istek: AnalizIstegi) -> AnalizSonucu {
    let mut a = Analiz::kur(xlsx, istek).unwrap_or_else(|e| panic!("{e}"));
    while !a.on_cekim().step(1_000).bitti {}
    let bloklar: Vec<BlokSonucu> = (0..100).map(|i| a.blok(i)).collect();
    a.bitir(bloklar).unwrap_or_else(|e| panic!("{e}"))
}
