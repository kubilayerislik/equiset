//! Analiz modu, Görev 11: analiz Excel'i (`analiz_yaz`).
//!
//! Senaryolar R doğrulamasınınkilerdir (`analiz_senaryolar`); ek olarak τ̂'nın tanımsız olduğu bir
//! senaryo (ornek-kucuk, Kontrol'ün bütün sonuçları boş) ve tabaka farklarının deneme dosyasından
//! alındığı bir düşen tabaka senaryosu vardır. Tümü sentetiktir. Zaman dışarıdan, sabit verilir
//! (Görev 11 kararı 4).
//!
//! Altın analiz dosyaları (`altin_analiz`, `siralanmis_altin`) kesin metinlerden sonra gelir
//! (Görev 11 kararı 2).

mod analiz_senaryolar;

use std::collections::BTreeMap;
use std::sync::OnceLock;

use analiz_senaryolar::{AnalizSen, G, gurultu, istek, kitap_oku, ornek_kucuk, sonuc_ekle};
use calamine::Data;
use equiset_core::analiz::metinler::tr as m;
use equiset_core::analiz::{
    Analiz, AnalizSonucu, Aralik, BlokSonucu, CalismaOlcumleri, OnCekimOzeti, analiz_dosyasi_oku,
    analiz_yaz,
};
use equiset_core::cell::Cell;
use equiset_core::io::sonuc::JSON_HUCRE_SINIRI;
use equiset_core::tohum::tohum_metni;
use rand_chacha::ChaCha20Rng;
use rand_chacha::rand_core::SeedableRng;

/// Testlerin sabit analiz zamanı: 2026-12-21 12:00:00 UTC.
const ZAMAN_MS: i64 = 1_797_854_400_000;

/// Testlerin sabit çalışma ölçümleri (proje sahibi, 22 Aralık 2026: ölçümler sonucun dışında,
/// testlerde sabit).
const OLCUM: CalismaOlcumleri = CalismaOlcumleri {
    zaman_unix_ms: ZAMAN_MS,
    sure_sn: 1.5,
    on_cekim: OnCekimOzeti {
        deneme: 1_000,
        kabul: 100,
        kabul_orani: 0.1,
        farkli_atama: 97,
    },
};

type Kitap = Vec<(String, Vec<Vec<Data>>)>;

struct Durum {
    ad: &'static str,
    girdi: Vec<u8>,
    s: AnalizSonucu,
    xlsx: Vec<u8>,
    kitap: Kitap,
}

/// Excel testleri için referans atama sayısı (`Analiz::b_ile`, yalnızca test modu): sayfa
/// düzenini B değiştirmez; debug takımı 10 saniyenin altında kalsın diye B = 10 000 yerine.
const B_TEST: u32 = 200;
/// Tam ürün akışıyla (B = 10 000) koşan senaryo.
const TAM_AKIS: &str = "tabakasiz";

fn kur(ad: &'static str, girdi: Vec<u8>, istek: equiset_core::analiz::AnalizIstegi) -> Durum {
    let mut a = Analiz::kur(&girdi, istek).unwrap_or_else(|e| panic!("{ad}: {e}"));
    while !a.on_cekim().step(1_000).bitti {}
    // `tabakasiz` ürün akışının tamamından geçer (100 blok + `bitir`, B = 10 000): normal takımda
    // analizi baştan sona, Excel yazımı dahil koşan test budur (beş noktadaki kararlar 4).
    let s = if ad == TAM_AKIS {
        let bloklar: Vec<BlokSonucu> = (0..100).map(|i| a.blok(i)).collect();
        a.bitir(bloklar)
    } else {
        a.b_ile(B_TEST)
    }
    .unwrap_or_else(|e| panic!("{ad}: {e}"));
    let xlsx = analiz_yaz(&s, &OLCUM).unwrap_or_else(|e| panic!("{ad}: {e}"));
    let kitap = kitap_oku(&xlsx);
    Durum {
        ad,
        girdi,
        s,
        xlsx,
        kitap,
    }
}

/// ornek-kucuk; Kontrol'ün bütün sonuçları boş: gözlenen atamada τ̂ tanımsız (bütün tabakalar
/// düştü).
fn tau_tanimsiz() -> Vec<u8> {
    let mut r = ChaCha20Rng::seed_from_u64(9_101);
    sonuc_ekle(&ornek_kucuk(), |_, g, _| {
        let e = 50.0 + 2.0 * gurultu(&mut r);
        (g == G::Deney).then_some(e)
    })
}

/// Kullanıcının grup adları (beş noktadaki kararlar 1): tabakali-600, 30/30, grup adları
/// "Müdahale" ve "Karşılaştırma"; %10 ayrılma.
const GRUP_ADLARI: (&str, &str) = ("Müdahale", "Karşılaştırma");

fn grup_adli() -> Vec<u8> {
    use analiz_senaryolar::senaryolar;
    use equiset_core::Role::{Categorical, Id, Numeric, Stratum, Unused};
    use equiset_core::{Allocator, sonuc_yaz};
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

/// Kişi adı sütununun başlığı (`kimlik_sayi` senaryosu).
const AD_SUTUNU: &str = "Ad Soyad";

/// Sayı türünde kimlikler (900 001…) ve kişi adları: 60 kişi, 30/30, üç tabaka; %10 ayrılma.
fn kimlik_sayi() -> Vec<u8> {
    use analiz_senaryolar::senaryolar;
    use equiset_core::Role::{Id, Numeric, Stratum, Unused};
    use equiset_core::{Allocator, sonuc_yaz};
    let mut wb = rust_xlsxwriter::Workbook::new();
    let ws = wb.add_worksheet();
    ws.set_name("Sheet1").unwrap();
    for (c, h) in ["Kimlik", AD_SUTUNU, "X", "Bölge"].iter().enumerate() {
        ws.write_string(0, c as u16, *h).unwrap();
    }
    for i in 0..60u32 {
        let r = i + 1;
        ws.write_number(r, 0, f64::from(900_001 + i)).unwrap();
        ws.write_string(r, 1, format!("Adı{i:03} Soyadı{i:03}"))
            .unwrap();
        ws.write_number(r, 2, f64::from((i * 37) % 101) / 3.0)
            .unwrap();
        ws.write_string(r, 3, ["Kuzey", "Güney", "Doğu"][(i % 3) as usize])
            .unwrap();
    }
    let b = wb.save_to_buffer().unwrap();
    let c = senaryolar::yapilandirma(
        &b,
        "Sheet1",
        &[Id, Unused, Numeric, Stratum],
        30,
        30,
        senaryolar::TOHUM,
    );
    let mut a = Allocator::new(&b, c).unwrap();
    assert!(a.step(u32::MAX).unwrap().accepted);
    let atama = sonuc_yaz(&a.finish().unwrap()).unwrap();
    let mut r = ChaCha20Rng::seed_from_u64(9_104);
    sonuc_ekle(&atama, |_, g, _| {
        let e = 50.0 + 2.0 * gurultu(&mut r);
        let u = senaryolar::tekduze(&mut r);
        (g != G::Atanmadi && u >= 0.1).then_some(e)
    })
}

/// K3e senaryosu (proje sahibi, 23 Aralık 2026): dengelenen tek bilgi tabakalama sütunudur. 120
/// kişi, "Bölge" üç seçenekli (her biri 40 kişi), 30/30; her grubun ilk üç kişisinin sonucu yok (6
/// kişi ayrılır, analiz örneğinde denge verilir).
fn k3e_yalniz_tabaka() -> Vec<u8> {
    use analiz_senaryolar::senaryolar;
    use equiset_core::Role::{Id, Stratum};
    use equiset_core::{Allocator, sonuc_yaz};
    let mut wb = rust_xlsxwriter::Workbook::new();
    let ws = wb.add_worksheet();
    ws.set_name("Sheet1").unwrap();
    for (c, h) in ["Kimlik", "Bölge"].iter().enumerate() {
        ws.write_string(0, c as u16, *h).unwrap();
    }
    for i in 0..120u32 {
        let r = i + 1;
        ws.write_string(r, 0, format!("B{i:03}")).unwrap();
        ws.write_string(r, 1, ["Kuzey", "Güney", "Doğu"][(i % 3) as usize])
            .unwrap();
    }
    let b = wb.save_to_buffer().unwrap();
    let c = senaryolar::yapilandirma(&b, "Sheet1", &[Id, Stratum], 30, 30, senaryolar::TOHUM);
    let mut a = Allocator::new(&b, c).unwrap();
    assert!(a.step(u32::MAX).unwrap().accepted);
    let atama = sonuc_yaz(&a.finish().unwrap()).unwrap();
    let mut r = ChaCha20Rng::seed_from_u64(9_115);
    let mut sayac: BTreeMap<bool, u32> = BTreeMap::new();
    sonuc_ekle(&atama, |_, g, _| {
        let e = 50.0 + 2.0 * gurultu(&mut r);
        if g == G::Atanmadi {
            return None;
        }
        let i = sayac.entry(g == G::Deney).or_insert(0);
        *i += 1;
        (*i > 3).then_some(e)
    })
}

/// Atama dosyasına sonuç sütunu: her grubun dosya sırasıyla ilk üç kişisinin sonucu yok (6 kişi
/// ayrılır).
fn ilk_uc_ayrilir(atama: &[u8], tohum: u64) -> Vec<u8> {
    let mut r = ChaCha20Rng::seed_from_u64(tohum);
    let mut sayac: BTreeMap<bool, u32> = BTreeMap::new();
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

/// B3 (Görev 11 tur 3–4 gözden geçirmesi): tabakasız ve dengesi verilen senaryo. 120 kişi, "X"
/// sayı, "Bölge" iki seçenekli (60/60; tabaka değil, dengelenen bilgi), 30/30; her grubun ilk üç
/// kişisi ayrılır.
fn tabakasiz_dengeli() -> Vec<u8> {
    use analiz_senaryolar::senaryolar;
    use equiset_core::Role::{Categorical, Id, Numeric};
    use equiset_core::{Allocator, sonuc_yaz};
    let mut wb = rust_xlsxwriter::Workbook::new();
    let ws = wb.add_worksheet();
    ws.set_name("Sheet1").unwrap();
    for (c, h) in ["Kimlik", "X", "Bölge"].iter().enumerate() {
        ws.write_string(0, c as u16, *h).unwrap();
    }
    for i in 0..120u32 {
        let r = i + 1;
        ws.write_string(r, 0, format!("T{i:03}")).unwrap();
        ws.write_number(r, 1, f64::from((i * 37) % 101) / 3.0)
            .unwrap();
        ws.write_string(r, 2, ["Kuzey", "Güney"][(i % 2) as usize])
            .unwrap();
    }
    let b = wb.save_to_buffer().unwrap();
    let c = senaryolar::yapilandirma(
        &b,
        "Sheet1",
        &[Id, Numeric, Categorical],
        30,
        30,
        senaryolar::TOHUM,
    );
    let mut a = Allocator::new(&b, c).unwrap();
    assert!(a.step(u32::MAX).unwrap().accepted);
    ilk_uc_ayrilir(&sonuc_yaz(&a.finish().unwrap()).unwrap(), 9_116)
}

/// B3 ve K3e'nin çökmüş tasarımı (proje sahibi, 23 Aralık 2026): tabakalama istenmiş ama tek
/// tabakaya çökmüştür (`StrataPlan::etkin == false`). 120 kişi, 30/30; iki tabakalama sütunu:
/// "Cinsiyet" iki seçenekli (60/60) ve "Okul" 20 seçenekli (her biri 6 kişi). Bileşimler 3 kişilik
/// olduğu için hepsi küçüktür (3 · 30 < 120) ve tek tabaka kalır. Her grubun ilk üç kişisi ayrılır.
fn cokmus_tabakali() -> Vec<u8> {
    use analiz_senaryolar::senaryolar;
    use equiset_core::Role::{Id, Stratum};
    use equiset_core::{Allocator, sonuc_yaz};
    let mut wb = rust_xlsxwriter::Workbook::new();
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

/// K3d senaryoları (Görev 11 düzeltme turu 3; proje sahibi, 22 Aralık 2026): tabakali-600, 30/30.
/// Tabakalar Ankara 12/12, İstanbul 10/11, İzmir 6/6, "Az kişili seçenekler + Bursa" 2/1 (Görev
/// 11 güvenlik incelemesinin tasarımı). `bos(il, g, i)`: `il` tabakasının `g` grubundaki i. kişinin
/// (dosya sırasıyla, 0 tabanlı) sonucu boş mu; `il` tabaka etiketinin içerdiği il adıdır.
fn tabakali_600_k3d(tohum: u64, bos: fn(&str, G, u32) -> bool) -> Vec<u8> {
    use analiz_senaryolar::senaryolar;
    use equiset_core::Role::{Categorical, Id, Numeric, Stratum, Unused};
    use equiset_core::{Allocator, sonuc_yaz};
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
    let mut r = ChaCha20Rng::seed_from_u64(tohum);
    let mut sayac: BTreeMap<(String, bool), u32> = BTreeMap::new();
    sonuc_ekle(&atama, |_, g, tabaka| {
        let e = 50.0 + 2.0 * gurultu(&mut r);
        if g == G::Atanmadi {
            return None;
        }
        let il = K3D_ILLER
            .iter()
            .find(|il| tabaka.contains(*il))
            .unwrap_or_else(|| panic!("tanınmayan tabaka: {tabaka}"));
        let i = sayac.entry((il.to_string(), g == G::Deney)).or_insert(0);
        let bos_mu = bos(il, g, *i);
        *i += 1;
        (!bos_mu).then_some(e + if g == G::Deney { 1.0 } else { 0.0 })
    })
}

const K3D_ILLER: [&str; 4] = ["Ankara", "İstanbul", "İzmir", "Bursa"];

/// K3d senaryosu: adı, dosyası, gizlenmesi beklenen ve düşmesi beklenen tabakalar (il adlarıyla).
type K3dSen = (
    &'static str,
    fn() -> Vec<u8>,
    &'static [&'static str],
    &'static [&'static str],
);

/// - `k3d_inceleme`: güvenlik incelemesinin senaryosu, olduğu gibi (herkesin sonucu var, yalnızca
///   Bursa'nın Kontrol kişisinin yok; Bursa düşer).
/// - `k3d_tek_dusen`: aynısı, ek olarak İzmir'de bir Deney ve İstanbul'da bir Kontrol kişisinin sonucu
///   yok. "düşmedi" sınıfında tek gizli tabaka (İzmir) kalır; tamamlayıcı İstanbul'dur. "düştü"
///   sınıfında yalnızca Bursa vardır.
/// - `k3d_iki_sinif`: İzmir (Deney'in hepsi) ve Ankara (Kontrol'ün hepsi) düşer; İstanbul'da bir Deney
///   ve bir Kontrol kişisinin sonucu yok. İki sınıfta da tek gizli tabaka kalır (İzmir, Bursa);
///   tamamlayıcılar Ankara ve İstanbul'dur.
/// - `k3d_iki_dusen`: İzmir (Deney'in hepsi, Kontrol'ün üçü) ve Bursa (Kontrol) düşer; ikisi de
///   küçük, tamamlayıcı gerekmez.
const K3D_SENARYOLARI: [K3dSen; 4] = [
    (
        "k3d_inceleme",
        || tabakali_600_k3d(9_111, |il, g, _| il == "Bursa" && g == G::Kontrol),
        &["İstanbul", "İzmir", "Bursa"],
        &["Bursa"],
    ),
    (
        "k3d_tek_dusen",
        || {
            tabakali_600_k3d(9_112, |il, g, i| {
                (il == "Bursa" && g == G::Kontrol)
                    || (il == "İzmir" && g == G::Deney && i == 0)
                    || (il == "İstanbul" && g == G::Kontrol && i == 0)
            })
        },
        &["İstanbul", "İzmir", "Bursa"],
        &["Bursa"],
    ),
    (
        "k3d_iki_sinif",
        || {
            tabakali_600_k3d(9_113, |il, g, i| {
                (il == "İzmir" && g == G::Deney)
                    || (il == "Ankara" && g == G::Kontrol)
                    || (il == "İstanbul" && i == 0)
            })
        },
        &["Ankara", "İstanbul", "İzmir", "Bursa"],
        &["Ankara", "İzmir"],
    ),
    (
        "k3d_iki_dusen",
        || {
            tabakali_600_k3d(9_114, |il, g, i| {
                (il == "İzmir" && (g == G::Deney || i < 3)) || (il == "Bursa" && g == G::Kontrol)
            })
        },
        &["İzmir", "Bursa"],
        &["İzmir", "Bursa"],
    ),
];

/// Bütün senaryolar, bir kez hesaplanır: R senaryoları, τ̂ tanımsız, grup adlı, sayı kimlikli, K3d
/// senaryoları, K3e senaryosu, tabakasız ve dengesi verilen, çökmüş tabakalı ve ayrılmasız K3d
/// senaryosu.
fn durumlar() -> &'static Vec<Durum> {
    static D: OnceLock<Vec<Durum>> = OnceLock::new();
    D.get_or_init(|| {
        let mut senaryolar: Vec<(&'static str, Vec<u8>, _)> = analiz_senaryolar::tumu()
            .into_iter()
            .map(
                |AnalizSen {
                     ad, xlsx, istek, ..
                 }| (ad, xlsx, istek),
            )
            .collect();
        senaryolar.push(("tau_tanimsiz", tau_tanimsiz(), istek()));
        // Senaryolar birbirinden bağımsızdır; debug takımında süre kısalsın diye paralel kurulur.
        std::thread::scope(|k| {
            let mut isler: Vec<_> = senaryolar
                .into_iter()
                .map(|(ad, xlsx, ist)| k.spawn(move || kur(ad, xlsx, ist)))
                .collect();
            isler.push(k.spawn(|| kur("grup_adli", grup_adli(), istek())));
            isler.push(k.spawn(|| kur("kimlik_sayi", kimlik_sayi(), istek())));
            isler.push(k.spawn(|| kur("k3e_yalniz_tabaka", k3e_yalniz_tabaka(), istek())));
            isler.push(k.spawn(|| kur("tabakasiz_dengeli", tabakasiz_dengeli(), istek())));
            isler.push(k.spawn(|| kur("cokmus_tabakali", cokmus_tabakali(), istek())));
            // K5'in genişlemesi: küçük tabakalar var, herkesin sonucu var.
            isler.push(k.spawn(|| {
                kur(
                    "k3d_ayrilmasiz",
                    tabakali_600_k3d(9_118, |_, _, _| false),
                    istek(),
                )
            }));
            for (ad, dosya, _, _) in K3D_SENARYOLARI {
                isler.push(k.spawn(move || kur(ad, dosya(), istek())));
            }
            isler.into_iter().map(|i| i.join().unwrap()).collect()
        })
    })
}

fn durum(ad: &str) -> &'static Durum {
    durumlar()
        .iter()
        .find(|d| d.ad == ad)
        .unwrap_or_else(|| panic!("{ad} yok"))
}

fn sayfa<'a>(d: &'a Durum, ad: &str) -> &'a Vec<Vec<Data>> {
    &d.kitap
        .iter()
        .find(|(a, _)| a == ad)
        .unwrap_or_else(|| panic!("{}: {ad} sayfası yok", d.ad))
        .1
}

fn metin(h: &Data) -> Option<&str> {
    match h {
        Data::String(s) => Some(s),
        _ => None,
    }
}

fn hucre(izgara: &[Vec<Data>], r: usize, c: usize) -> &Data {
    izgara.get(r).and_then(|s| s.get(c)).unwrap_or(&Data::Empty)
}

/// A sütunu `etiket` olan ilk satır.
fn satir<'a>(izgara: &'a [Vec<Data>], etiket: &str) -> Option<&'a Vec<Data>> {
    izgara
        .iter()
        .find(|s| s.first().and_then(metin) == Some(etiket))
}

fn sayilar(izgara: &[Vec<Data>]) -> Vec<f64> {
    izgara
        .iter()
        .flatten()
        .filter_map(|h| match h {
            Data::Float(x) => Some(*x),
            Data::Int(x) => Some(*x as f64),
            _ => None,
        })
        .collect()
}

fn metinler(izgara: &[Vec<Data>]) -> Vec<&str> {
    izgara.iter().flatten().filter_map(metin).collect()
}

/// Parametreler: anahtar → değer (C sütunu).
fn parametreler(d: &Durum) -> BTreeMap<String, String> {
    sayfa(d, m::SAYFA_PARAMETRELER)[1..]
        .iter()
        .filter_map(|s| {
            let k = s.first().and_then(metin)?;
            let v = s.get(2).and_then(metin)?;
            Some((k.to_string(), v.to_string()))
        })
        .collect()
}

// ---------------------------------------------------------------------------------------------

/// Sayfa adları ve sırası spec §4.2'deki gibidir; "Analiz örneğinde denge" yalnızca ayrılma varken
/// (τ̂ tanımlıyken) bulunur: denge ya da S2'nin neden cümlesi.
#[test]
fn sayfa_yapisi() {
    for d in durumlar() {
        let adlar: Vec<&str> = d.kitap.iter().map(|(a, _)| a.as_str()).collect();
        let denge = d.s.analiz_ornegi_dengesi.is_some() || d.s.analiz_ornegi_dengesi_yok.is_some();
        let mut beklenen = vec![m::SAYFA_OZET, m::SAYFA_AYRILMA];
        if denge {
            beklenen.push(m::SAYFA_DENGE);
        }
        beklenen.extend([m::SAYFA_TABAKALAR, m::SAYFA_DAGILIM, m::SAYFA_PARAMETRELER]);
        assert_eq!(adlar, beklenen, "{}", d.ad);
    }
    // Ayrılmasız senaryoda denge sayfası yok; ayrılmalıda var.
    assert!(durum("tabakasiz").s.analiz_ornegi_dengesi.is_none());
    // Denge sayfası: bos_tabaka'da SMD'ler, tabakali'de S2'nin neden cümlesi.
    assert!(durum("bos_tabaka").s.analiz_ornegi_dengesi.is_some());
    assert!(durum("tabakali").s.analiz_ornegi_dengesi_yok.is_some());
}

/// Dosyanın hiçbir hücresinde kimlik değerlerinden ya da kişi adlarından biri geçmez: metin
/// hücrelerinde metin olarak, sayı hücrelerinde (sayı türündeki kimlikler) sayı olarak. Kişi adı
/// sütunu `kimlik_sayi` senaryosundadır ("Ad Soyad"). Tabakalar sayfasındaki sayılar yalnızca kişi
/// sayıları ve ağırlıklardır (koruma ilkesi, K4).
#[test]
fn kisi_satiri_yok() {
    let (mut sayi_kimlik, mut ad_sayisi) = (0usize, 0usize);
    for d in durumlar() {
        let ad = analiz_dosyasi_oku(&d.girdi).unwrap();
        let k = ad
            .parametreler
            .config
            .kimlik_sutunu
            .unwrap_or_else(|| panic!("{}: kimlik sütunu yok", d.ad)) as usize;
        let mut kimlikler: Vec<String> = Vec::new();
        let mut sayi_kimlikler: Vec<f64> = Vec::new();
        for r in &ad.sayfa.rows {
            match r.cells.get(k) {
                Some(Cell::String(s)) => kimlikler.push(s.clone()),
                Some(Cell::Int(i)) => {
                    kimlikler.push(i.to_string());
                    sayi_kimlikler.push(*i as f64);
                }
                Some(Cell::Float(x)) => {
                    kimlikler.push(x.to_string());
                    sayi_kimlikler.push(*x);
                }
                _ => {}
            }
        }
        assert!(!kimlikler.is_empty(), "{}", d.ad);
        sayi_kimlik += sayi_kimlikler.len();
        // Kişi adları: "Ad Soyad" başlıklı sütun.
        if let Some(j) = ad.sayfa.headers.iter().position(|h| h == AD_SUTUNU) {
            for r in &ad.sayfa.rows {
                if let Some(Cell::String(s)) = r.cells.get(j) {
                    kimlikler.push(s.clone());
                    ad_sayisi += 1;
                }
            }
        }
        for (sayfa_adi, izgara) in &d.kitap {
            for h in metinler(izgara) {
                for kim in &kimlikler {
                    assert!(
                        !h.contains(kim.as_str()),
                        "{}: {sayfa_adi}'de kimlik ya da ad {kim}: {h}",
                        d.ad
                    );
                }
            }
            for x in sayilar(izgara) {
                assert!(
                    !sayi_kimlikler.contains(&x),
                    "{}: {sayfa_adi}'de sayı kimlik {x}",
                    d.ad
                );
            }
        }
        // Tabakalar: sayılar = kişi sayıları ve iki ağırlık.
        let mut izinli: Vec<f64> = Vec::new();
        let kalan: u64 =
            d.s.tabakalar
                .iter()
                .filter(|t| !t.dustu)
                .map(|t| u64::from(t.m_s))
                .sum();
        for t in &d.s.tabakalar {
            izinli.extend([
                f64::from(t.m_s),
                t.w_s,
                f64::from(t.atanan.deney),
                f64::from(t.atanan.kontrol),
            ]);
            if let Some(so) = t.sonuclu {
                izinli.extend([f64::from(so.deney), f64::from(so.kontrol)]);
            }
            if !t.dustu {
                izinli.push(f64::from(t.m_s) / kalan as f64);
            }
        }
        let atanan: u32 =
            d.s.tabakalar
                .iter()
                .map(|t| t.atanan.deney + t.atanan.kontrol)
                .sum();
        let dusen: u32 =
            d.s.tabakalar
                .iter()
                .filter(|t| t.dustu)
                .map(|t| t.atanan.deney + t.atanan.kontrol)
                .sum();
        izinli.push(f64::from(dusen) / f64::from(atanan));
        for x in sayilar(sayfa(d, m::SAYFA_TABAKALAR)) {
            assert!(izinli.contains(&x), "{}: Tabakalar'da {x}", d.ad);
        }
    }
    // Sayı türündeki kimlikler ve kişi adları gerçekten denetlendi.
    assert!(sayi_kimlik > 0, "sayı türünde kimlik yok");
    assert!(ad_sayisi > 0, "kişi adı yok");
}

/// Parametreler: anahtarlar sabit ve ASCII; spec §4.2'nin alanları var; JSON parçaları ≤ 30 000
/// UTF-16 birimi ve birleşimi geçerli JSON'dur; JSON'un bütün anahtarları ASCII'dir. Analiz tohumu
/// hücrede ve JSON'da metindir.
#[test]
fn parametreler_ascii() {
    fn anahtarlar_ascii(v: &serde_json::Value) {
        match v {
            serde_json::Value::Object(o) => {
                for (k, x) in o {
                    assert!(k.is_ascii(), "{k}");
                    anahtarlar_ascii(x);
                }
            }
            serde_json::Value::Array(a) => a.iter().for_each(anahtarlar_ascii),
            _ => {}
        }
    }
    for d in durumlar() {
        let izgara = sayfa(d, m::SAYFA_PARAMETRELER);
        assert_eq!(
            izgara[0].iter().filter_map(metin).collect::<Vec<_>>(),
            [m::ETIKET_ANAHTAR, m::ETIKET_ACIKLAMA, m::ETIKET_DEGER]
        );
        let p = parametreler(d);
        for k in p.keys() {
            assert!(k.is_ascii() && !k.contains(' '), "{k}");
        }
        for k in [
            "arac_surumu",
            "atama_zamani",
            "analiz_zamani",
            "dosya_sha256",
            "parmak_izi",
            "analiz_tohumu",
            "b",
            "alfa",
            "sonuc_sutunu",
            "sonuc_turu",
            "on_cekim_kabul_orani",
            "on_cekim_farkli_atama",
            "farkli_atama",
            "en_kucuk_p",
            "tanimsiz_atama",
            "dusen_cekilis",
            "sure_sn",
            "denetim_kapsami",
        ] {
            assert!(p.contains_key(k), "{}: {k} yok", d.ad);
        }
        assert_eq!(p["analiz_tohumu"], tohum_metni(d.s.analiz_tohumu));
        assert_eq!(p["dosya_sha256"], d.s.dosya_sha256);
        assert_eq!(p["b"], d.s.b.to_string());
        assert_eq!(p["analiz_zamani"], "2026-12-21T12:00:00Z");
        let mut parcalar: Vec<(usize, &str)> = p
            .iter()
            .filter_map(|(k, v)| {
                k.strip_prefix("analiz_json_")
                    .map(|i| (i.parse::<usize>().unwrap(), v.as_str()))
            })
            .collect();
        parcalar.sort();
        assert!(!parcalar.is_empty());
        assert!(parcalar.iter().enumerate().all(|(i, (j, _))| i + 1 == *j));
        for (_, v) in &parcalar {
            assert!(v.encode_utf16().count() <= JSON_HUCRE_SINIRI);
        }
        let tam: String = parcalar.iter().map(|(_, v)| *v).collect();
        let j: serde_json::Value = serde_json::from_str(&tam).unwrap();
        anahtarlar_ascii(&j);
        assert_eq!(
            j["analiz_tohumu"],
            serde_json::Value::String(tohum_metni(d.s.analiz_tohumu))
        );
        // Tohum dışında JSON, sonucun JSON'udur.
        let mut s = serde_json::to_value(&d.s).unwrap();
        s["analiz_tohumu"] = j["analiz_tohumu"].clone();
        assert_eq!(j, s, "{}", d.ad);
        // Çalışma ölçümleri yalnızca Parametreler satırlarında; JSON'da yok.
        for k in ["sure_sn", "on_cekim"] {
            assert!(j.get(k).is_none(), "{}: JSON'da {k}", d.ad);
        }
        let o = &OLCUM.on_cekim;
        assert_eq!(p["sure_sn"], "1.5");
        assert_eq!(p["on_cekim_deneme"], o.deneme.to_string());
        assert_eq!(p["on_cekim_kabul"], o.kabul.to_string());
        assert_eq!(p["on_cekim_kabul_orani"], "0.1");
        assert_eq!(p["on_cekim_farkli_atama"], o.farkli_atama.to_string());
    }
}

/// Parametreler'de denetim kapsamı satırı; metni `DENETIM_KAPSAMI`'dir.
#[test]
fn denetim_kapsami() {
    let d = durum("tabakali");
    assert_eq!(parametreler(d)["denetim_kapsami"], m::DENETIM_KAPSAMI);
}

/// K5 ve S4: küçük örnek uyarısı Özet'in ilk hücresidir; τ̂ tanımsızken de. Büyük örnekte yoktur.
#[test]
fn k5_uyari_ozet_basinda() {
    for ad in ["kucuk", "tau_tanimsiz"] {
        let d = durum(ad);
        assert!(d.s.kucuk_ornek_uyarisi, "{ad}");
        assert_eq!(
            metin(hucre(sayfa(d, m::SAYFA_OZET), 0, 0)),
            Some(m::KUCUK_ORNEK_UYARISI),
            "{ad}"
        );
    }
    assert!(durum("tau_tanimsiz").s.etki.is_none());
    let d = durum("tabakali");
    assert!(!d.s.kucuk_ornek_uyarisi);
    assert!(!metinler(sayfa(d, m::SAYFA_OZET)).contains(&m::KUCUK_ORNEK_UYARISI));
}

/// K2 ve Görev 11 kararı 7: histogram yokken Randomizasyon dağılımı sayfası durur; A1'de neden
/// cümlesi vardır ve sayfada sayı yoktur. Histogram varken 40 sınıfın sıklıkları toplamı tanımlı
/// atama sayısıdır.
#[test]
fn dagilim_sayfasi() {
    for (ad, cumle) in [
        ("kucuk", m::HISTOGRAM_YOK),
        ("tau_tanimsiz", m::DAGILIM_TAU_YOK),
    ] {
        let d = durum(ad);
        let izgara = sayfa(d, m::SAYFA_DAGILIM);
        assert_eq!(metin(hucre(izgara, 0, 0)), Some(cumle), "{ad}");
        assert!(sayilar(izgara).is_empty(), "{ad}");
    }
    let d = durum("tabakali");
    let h = d.s.etki.as_ref().unwrap().histogram.as_ref().unwrap();
    let izgara = sayfa(d, m::SAYFA_DAGILIM);
    let baslik = izgara
        .iter()
        .position(|s| s.first().and_then(metin) == Some(m::ETIKET_SINIF_ALT))
        .expect("başlık yok");
    let siniflar = &izgara[baslik + 1..baslik + 41];
    let sikliklar: Vec<f64> = siniflar
        .iter()
        .map(|s| match s[2] {
            Data::Float(x) => x,
            ref h => panic!("{h:?}"),
        })
        .collect();
    assert_eq!(
        sikliklar,
        h.sikliklar
            .iter()
            .map(|&x| f64::from(x))
            .collect::<Vec<_>>()
    );
    for (k, s) in siniflar.iter().enumerate() {
        assert_eq!(s[0], Data::Float(h.sinirlar[k]));
        assert_eq!(s[1], Data::Float(h.sinirlar[k + 1]));
    }
    let isaretli: Vec<usize> = siniflar
        .iter()
        .enumerate()
        .filter(|(_, s)| s.get(3).and_then(metin) == Some(m::GOZLENEN_ISARETI))
        .map(|(k, _)| k)
        .collect();
    assert_eq!(isaretli.len(), 1);
    let k = isaretli[0];
    assert!(h.sinirlar[k] <= h.gozlenen && h.gozlenen <= h.sinirlar[k + 1]);
}

/// τ̂ her yerde `tau.deger`'den (`Etki::tau`) yazılır; ortalamaların farkından hesaplanmaz. Aralık
/// sınırları da sonuçtakilerle aynıdır.
#[test]
fn tau_hucresi() {
    for d in durumlar() {
        let Some(e) = d.s.etki.as_ref() else {
            continue;
        };
        let izgara = sayfa(d, m::SAYFA_OZET);
        // Farkın yönü etikette, grup adlarıyla (kesin metinler, değişiklik özeti 3).
        let ad = if d.s.istek.tur == equiset_core::analiz::SonucTuru::Sayi {
            "Tahmin edilen etki, τ\u{302}"
        } else {
            "Oranlar arasındaki fark, τ\u{302}"
        };
        let g = &d.s.grup_adlari;
        let etiket = format!("{ad} ({} − {})", g.deney, g.kontrol);
        let r = satir(izgara, &etiket).unwrap_or_else(|| panic!("{}: etki satırı yok", d.ad));
        assert_eq!(r[1], Data::Float(e.tau), "{}", d.ad);
        let r = satir(izgara, m::ETIKET_P).unwrap();
        assert_eq!(r[1], Data::Float(e.p.p), "{}", d.ad);
        if let Some(Aralik::Sinirli { alt, ust }) = e.aralik {
            let etiket = format!("{}95 {}", m::ARALIK_ONEK, m::ETIKET_ARALIK);
            let r = satir(izgara, &etiket).unwrap_or_else(|| panic!("{}: aralık yok", d.ad));
            assert_eq!((&r[1], &r[2]), (&Data::Float(alt), &Data::Float(ust)));
        }
    }
    // 0/1 sonuçta aralık yerine gerekçe cümlesi.
    let d = durum("evet_hayir");
    assert!(metinler(sayfa(d, m::SAYFA_OZET)).contains(&m::ARALIK_IKILI_YOK));
    // Bütün gerçek sayılar aralığı sayı gibi yazılmaz.
    let d = durum("kucuk");
    assert_eq!(d.s.etki.as_ref().unwrap().aralik, Some(Aralik::TumGercek));
    assert!(metinler(sayfa(d, m::SAYFA_OZET)).contains(&m::ARALIK_SINIRSIZ));
}

/// K1: grup küçükken ortalama, SS ve g yerine neden cümlesi; etki ve p var.
#[test]
fn k1_neden_cumlesi() {
    let d = durum("kucuk");
    let e = d.s.etki.as_ref().unwrap();
    assert!(e.gruplar.is_none());
    let izgara = sayfa(d, m::SAYFA_OZET);
    assert!(metinler(izgara).contains(&m::NEDEN_KUCUK_GRUP));
    assert!(satir(izgara, m::ETIKET_ORTALAMA).is_none());
    assert!(satir(izgara, m::ETIKET_SS).is_none());
    assert!(satir(izgara, m::ETIKET_G).is_none());
    // Büyük örnekte grup özetleri yazılır; listedeki kişi sayısı da.
    let d = durum("tabakali");
    let izgara = sayfa(d, m::SAYFA_OZET);
    let g = d.s.etki.as_ref().unwrap().gruplar.unwrap();
    let r = satir(izgara, m::ETIKET_ORTALAMA).unwrap();
    assert_eq!(
        (&r[1], &r[2]),
        (
            &Data::Float(g.deney.ortalama.unwrap()),
            &Data::Float(g.kontrol.ortalama.unwrap())
        )
    );
    let r = satir(izgara, m::ETIKET_LISTEDE).unwrap();
    assert_eq!(r[1], Data::Float(f64::from(d.s.sayimlar.listede)));
}

/// Analiz örneğinde denge: iki SMD yan yana (Görev 11 kararı 1); gizlenen satır yok; özet satırı
/// gizlenen satırları sayar. S2'de yalnızca neden cümlesi.
#[test]
fn denge_sayfasi() {
    for d in durumlar() {
        let Some(dg) = d.s.analiz_ornegi_dengesi.as_ref() else {
            if d.s.analiz_ornegi_dengesi_yok.is_some() {
                let izgara = sayfa(d, m::SAYFA_DENGE);
                assert_eq!(
                    metin(hucre(izgara, 0, 0)),
                    Some(m::ANALIZ_ORNEGI_DENGESI_YOK)
                );
                assert!(sayilar(izgara).is_empty());
            }
            continue;
        };
        let izgara = sayfa(d, m::SAYFA_DENGE);
        // K3e: tabakalama sütunu varsa A1'de cümlesi, bir boş satır, sonra tablo; başka satır
        // kalmadıysa tablo başlığı yoktur (bkz. `k3e_yalniz_tabaka_sayfasi`).
        let k3e = !dg.tabakalama_sutunlari.is_empty();
        if k3e && dg.satirlar.is_empty() {
            assert!(!metinler(izgara).contains(&m::ETIKET_BILGI), "{}", d.ad);
            continue;
        }
        let ust = if k3e { 2 } else { 0 };
        assert_eq!(
            izgara[ust].iter().filter_map(metin).collect::<Vec<_>>(),
            [
                m::ETIKET_BILGI,
                m::ETIKET_SECENEK,
                m::ETIKET_SMD_ATAMA,
                m::ETIKET_SMD_ANALIZ
            ],
            "{}",
            d.ad
        );
        for (i, r) in dg.satirlar.iter().enumerate() {
            let s = &izgara[ust + i + 1];
            assert_eq!(metin(&s[0]), Some(r.degisken.as_str()));
            let sayi = |x: Option<f64>| x.map_or(Data::Empty, Data::Float);
            assert_eq!(
                (hucre(izgara, ust + i + 1, 2), hucre(izgara, ust + i + 1, 3)),
                (&sayi(r.smd_atama), &sayi(r.smd)),
                "{} {}",
                d.ad,
                r.degisken
            );
        }
        let ozet = format!(
            "{} {} {}",
            m::AZ_KISILI_SECENEK_ONCE,
            dg.az_kisili_secenek,
            m::AZ_KISILI_SECENEK_SONRA
        );
        assert_eq!(
            metinler(izgara).contains(&ozet.as_str()),
            dg.az_kisili_secenek > 0,
            "{}",
            d.ad
        );
    }
}

/// Görev 8 kararı 1: bir tabakası düşen senaryoda düşen tabakanın analiz ağırlığı "—", durumu
/// "düştü"; tabaka farkları deneme dosyasından alınıp sayfadaki analiz ağırlıklarıyla τ̂ yeniden
/// hesaplanır (göreli 1e-12). Tabaka başına fark sayfada yoktur.
#[test]
fn tabakalar_iki_agirlik() {
    // (tabaka, Deney mi, Y) kayıtları; ilk görülen tabakanın Kontrol'ü tamamen ayrılır.
    let mut kayit: Vec<(String, bool, f64)> = Vec::new();
    let mut r = ChaCha20Rng::seed_from_u64(9_103);
    let mut ilk: Option<String> = None;
    let girdi = sonuc_ekle(&analiz_senaryolar::tabakali_60(), |_, g, tabaka| {
        let e = 50.0 + 2.0 * gurultu(&mut r);
        if g == G::Atanmadi {
            return None;
        }
        let ilk = ilk.get_or_insert_with(|| tabaka.to_string());
        if tabaka == ilk && g == G::Kontrol {
            return None;
        }
        let y = e + if g == G::Deney { 1.0 } else { 0.0 };
        kayit.push((tabaka.to_string(), g == G::Deney, y));
        Some(y)
    });
    let d = kur("dusen", girdi, istek());
    let tau = d.s.etki.as_ref().unwrap().tau;
    let izgara = sayfa(&d, m::SAYFA_TABAKALAR);
    let baslik = &izgara[0];
    let sutun = |ad: &str| {
        baslik
            .iter()
            .position(|h| metin(h) == Some(ad))
            .unwrap_or_else(|| panic!("{ad} yok"))
    };
    let (c_tab, c_w, c_wa, c_dur) = (
        sutun(m::ETIKET_TABAKA),
        sutun(m::ETIKET_TASARIM_AGIRLIGI),
        sutun(m::ETIKET_ANALIZ_AGIRLIGI),
        sutun(m::ETIKET_DURUM),
    );
    let mut yeniden = 0.0;
    let mut dusen = 0;
    for (i, t) in d.s.tabakalar.iter().enumerate() {
        let s = &izgara[i + 1];
        assert_eq!(metin(&s[c_tab]), Some(t.etiket.as_str()));
        assert_eq!(s[c_w], Data::Float(t.w_s));
        if t.dustu {
            dusen += 1;
            assert_eq!(metin(&s[c_wa]), Some(m::TIRE));
            assert_eq!(metin(&s[c_dur]), Some(m::DUSTU));
            continue;
        }
        let Data::Float(w) = s[c_wa] else {
            panic!("ağırlık yok: {:?}", s[c_wa]);
        };
        let ort = |deney: bool| {
            let v: Vec<f64> = kayit
                .iter()
                .filter(|(tb, dn, _)| *tb == t.etiket && *dn == deney)
                .map(|&(_, _, y)| y)
                .collect();
            v.iter().sum::<f64>() / v.len() as f64
        };
        yeniden += w * (ort(true) - ort(false));
    }
    assert_eq!(dusen, 1);
    assert!(
        ((yeniden - tau) / tau).abs() < 1e-12,
        "yeniden {yeniden}, τ̂ {tau}"
    );
    assert!(metinler(izgara).contains(&m::DUSEN_TABAKA));
}

/// Aynı sonuç + aynı zaman = aynı bayt.
#[test]
fn ayni_bayt() {
    let d = durum("tabakali");
    assert_eq!(analiz_yaz(&d.s, &OLCUM).unwrap(), d.xlsx);
}

/// Özet'teki sayımlar ve tasarım cümlesi; atanmayan değerli cümlesi yalnızca gerektiğinde.
#[test]
fn ozet_sayimlar() {
    let d = durum("tabakasiz");
    // Tam ürün akışı (bloklar + `bitir`).
    assert_eq!(d.s.b, 10_000);
    let izgara = sayfa(d, m::SAYFA_OZET);
    let sy = d.s.sayimlar;
    for (etiket, g) in [
        (m::ETIKET_ATANAN, sy.atanan),
        (m::ETIKET_SONUCLU, sy.sonuclu),
        (m::ETIKET_ANALIZE_GIREN, sy.analize_giren),
    ] {
        let r = satir(izgara, etiket).unwrap();
        assert_eq!(
            (&r[1], &r[2]),
            (
                &Data::Float(f64::from(g.deney)),
                &Data::Float(f64::from(g.kontrol))
            ),
            "{etiket}"
        );
    }
    // ornek-kucuk: 25 kişiden 20'si atanır, 5'i rastgele seçimle dışarıda kalır.
    let cumle = "Listedeki 25 kişiden 20 kişi atandı (5 kişi rastgele seçimle dışarıda kaldı). \
                 Etki tahmini listenin tamamı için değil, atananlar içindir.";
    assert!(metinler(izgara).contains(&cumle), "{cumle}");
    assert_eq!((sy.eksik_bilgi, sy.rastgele_secilmedi), (0, 5));
    assert_eq!(d.s.atanmayan_degerli, 0);
    assert!(
        !metinler(izgara)
            .iter()
            .any(|h| h.starts_with(m::ATANMAYAN_ONCE))
    );
}

/// Beş noktadaki kararlar 1: bütün grup başlıkları kullanıcının grup adlarından gelir (Tabakalar'daki
/// "Atanan (…)" ve "Sonucu olan (…)" dahil); "Deney"/"Kontrol" hiçbir yerde yazmaz. Farkın yönü
/// aynıdır: ilk grup eksi ikinci grup.
#[test]
fn grup_basliklari_kullanicinin_adlari() {
    let d = durum("grup_adli");
    let (a, b) = GRUP_ADLARI;
    assert_eq!(
        (
            d.s.grup_adlari.deney.as_str(),
            d.s.grup_adlari.kontrol.as_str()
        ),
        (a, b)
    );
    for (sayfa_adi, izgara) in &d.kitap {
        if sayfa_adi == m::SAYFA_PARAMETRELER {
            continue;
        }
        for h in metinler(izgara) {
            assert!(
                !h.contains("Deney") && !h.contains("Kontrol"),
                "{sayfa_adi}: {h}"
            );
        }
    }
    let ozet = sayfa(d, m::SAYFA_OZET);
    let baslik = ozet
        .iter()
        .find(|s| s.get(1).and_then(metin) == Some(a))
        .expect("Özet'te grup başlığı yok");
    assert_eq!(baslik.get(2).and_then(metin), Some(b));
    let ayr = sayfa(d, m::SAYFA_AYRILMA);
    let fark = format!("{} ({a} − {b})", m::ETIKET_AYRILMA_FARKI);
    let r = satir(ayr, &fark).unwrap_or_else(|| panic!("{fark} yok"));
    assert_eq!(r[1], Data::Float(d.s.ayrilma.fark));
    let tab = &sayfa(d, m::SAYFA_TABAKALAR)[0];
    let basliklar: Vec<&str> = tab.iter().filter_map(metin).collect();
    for beklenen in [
        format!("{} ({a})", m::ETIKET_ATANAN),
        format!("{} ({b})", m::ETIKET_ATANAN),
        format!("{} ({a})", m::ETIKET_SONUCLU),
        format!("{} ({b})", m::ETIKET_SONUCLU),
    ] {
        assert!(basliklar.contains(&beklenen.as_str()), "{beklenen}");
    }
}

/// Beş noktadaki kararlar 2: `atama_zamani` satırı `analiz_zamani`'nın hemen üstündedir; değer atama
/// dosyasının Parametreler'indeki `olusturma_zamani` hücresinin olduğu gibi kopyasıdır.
#[test]
fn atama_zamani_satiri() {
    for d in durumlar() {
        let ham = kitap_oku(&d.girdi)
            .into_iter()
            .find(|(a, _)| a == "Parametreler")
            .unwrap()
            .1
            .into_iter()
            .find(|r| r.first() == Some(&Data::String("olusturma_zamani".into())))
            .and_then(|r| r.get(2).cloned())
            .expect("olusturma_zamani yok");
        let izgara = sayfa(d, m::SAYFA_PARAMETRELER);
        let i = izgara
            .iter()
            .position(|s| s.first().and_then(metin) == Some("analiz_zamani"))
            .unwrap();
        assert_eq!(metin(&izgara[i - 1][0]), Some("atama_zamani"), "{}", d.ad);
        assert_eq!(izgara[i - 1][2], ham, "{}", d.ad);
    }
}

/// Ö2 (Görev 11 gözden geçirmesi): "Listedeki kişi" grup sütunlarının altında değildir. Özet'in
/// üst bölümünde, analiz α'sının hemen altındadır; grup başlığı satırı ondan sonra, bir boş
/// satırla gelir. (K5 uyarısı yokken satırlar 0'dan başlar.)
#[test]
fn listede_konumu() {
    let d = durum("tabakasiz");
    assert!(!d.s.kucuk_ornek_uyarisi);
    let izgara = sayfa(d, m::SAYFA_OZET);
    let a = |r: usize| metin(hucre(izgara, r, 0));
    assert_eq!(a(0), Some(m::ETIKET_SONUC_SUTUNU));
    assert_eq!(a(1), Some(m::ETIKET_SONUC_TURU));
    assert_eq!(a(2), Some(m::ETIKET_ANALIZ_ALFA));
    assert_eq!(a(3), Some(m::ETIKET_LISTEDE));
    assert_eq!(
        *hucre(izgara, 3, 1),
        Data::Float(f64::from(d.s.sayimlar.listede))
    );
    assert_eq!(*hucre(izgara, 3, 2), Data::Empty);
    assert!(
        izgara
            .get(4)
            .is_none_or(|s| s.iter().all(|h| *h == Data::Empty))
    );
    let g = &d.s.grup_adlari;
    assert_eq!(metin(hucre(izgara, 5, 1)), Some(g.deney.as_str()));
    assert_eq!(metin(hucre(izgara, 5, 2)), Some(g.kontrol.as_str()));
    assert_eq!(a(6), Some(m::ETIKET_ATANAN));
}

/// Atama dosyasının Parametreler'ini değiştirir: `olusturma_zamani` satırının C hücresi `yeni`
/// olur; `None` ise satır bütünüyle boşaltılır (satır yok).
fn olusturma_zamani_degistir(xlsx: &[u8], yeni: Option<Data>) -> Vec<u8> {
    let mut sayfalar = kitap_oku(xlsx);
    let izgara = &mut sayfalar
        .iter_mut()
        .find(|(a, _)| a == "Parametreler")
        .unwrap()
        .1;
    let satir = izgara
        .iter_mut()
        .find(|s| s.first() == Some(&Data::String("olusturma_zamani".into())))
        .expect("olusturma_zamani yok");
    match yeni {
        Some(d) => satir[2] = d,
        None => satir.iter_mut().for_each(|h| *h = Data::Empty),
    }
    analiz_senaryolar::kitap_yaz(&sayfalar)
}

/// m2: `olusturma_zamani` satırı yoksa `atama_zamani` "-" olur; metin olmayan hücre kendi
/// gösterimiyle (sayı) olduğu gibi alınır.
#[test]
fn atama_zamani_yok_ve_metin_olmayan() {
    let girdi = &durum("tabakasiz").girdi;
    let yok = olusturma_zamani_degistir(girdi, None);
    assert_eq!(analiz_dosyasi_oku(&yok).unwrap().atama_zamani, None);
    let d = kur("zaman_yok", yok, istek());
    assert_eq!(d.s.atama_zamani, None);
    assert_eq!(parametreler(&d)["atama_zamani"], "-");

    let sayi = olusturma_zamani_degistir(girdi, Some(Data::Float(45_000.25)));
    let d = kur("zaman_sayi", sayi, istek());
    assert_eq!(d.s.atama_zamani.as_deref(), Some("45000.25"));
    assert_eq!(parametreler(&d)["atama_zamani"], "45000.25");
}

/// m3: SD_p = 0 (bütün sonuçlar eşit) → g yerine `NEDEN_SDP_SIFIR`; grup özetleri yine yazılır.
#[test]
fn sdp_sifir_cumlesi() {
    let girdi = sonuc_ekle(&ornek_kucuk(), |_, g, _| (g != G::Atanmadi).then_some(5.0));
    let d = kur("sabit", girdi, istek());
    let g = d.s.etki.as_ref().unwrap().gruplar.expect("grup özeti yok");
    assert_eq!(g.g, None);
    let izgara = sayfa(&d, m::SAYFA_OZET);
    assert!(metinler(izgara).contains(&m::NEDEN_SDP_SIFIR));
    assert!(satir(izgara, m::ETIKET_G).is_none());
    assert!(satir(izgara, m::ETIKET_ORTALAMA).is_some());
    // Normal örnekte g yazılır, cümle yoktur.
    let izgara = sayfa(durum("tabakasiz"), m::SAYFA_OZET);
    assert!(satir(izgara, m::ETIKET_G).is_some());
    assert!(!metinler(izgara).contains(&m::NEDEN_SDP_SIFIR));
}

fn ozet_metinleri(s: &AnalizSonucu) -> Vec<String> {
    let x = analiz_yaz(s, &OLCUM).unwrap();
    let k = kitap_oku(&x);
    let izgara = &k.iter().find(|(a, _)| a == m::SAYFA_OZET).unwrap().1;
    metinler(izgara).into_iter().map(str::to_string).collect()
}

/// m3: koşullu cümleler, sonucun ilgili alanı değiştirilerek (yazıcının dalları): Monte Carlo
/// duyarlılığı, atanmayan kişilerin sonuç değeri ve aralığın varsayımı (yalnızca aralık
/// verildiğinde; 0/1 sonuçta yok, bütün gerçek sayılar aralığında var).
#[test]
fn kosullu_cumleler() {
    let d = durum("tabakasiz");
    let e = d.s.etki.as_ref().unwrap();
    assert!(!e.duyarli && d.s.atanmayan_degerli == 0);
    let once = ozet_metinleri(&d.s);
    assert!(!once.iter().any(|h| h == m::MC_DUYARLI));
    assert!(!once.iter().any(|h| h.starts_with(m::ATANMAYAN_ONCE)));

    let mut s = d.s.clone();
    s.etki.as_mut().unwrap().duyarli = true;
    s.atanmayan_degerli = 3;
    let sonra = ozet_metinleri(&s);
    assert!(sonra.iter().any(|h| h == m::MC_DUYARLI));
    let atanmayan = format!("{} 3 {}", m::ATANMAYAN_ONCE, m::ATANMAYAN_SONRA);
    assert!(sonra.contains(&atanmayan), "{atanmayan}");

    // ARALIK_VARSAYIMI: sınırlı aralık ve bütün gerçek sayılar → var; 0/1 sonuç (aralık yok) → yok.
    for (ad, var) in [("tabakasiz", true), ("kucuk", true), ("evet_hayir", false)] {
        let m_ = metinler(sayfa(durum(ad), m::SAYFA_OZET));
        assert_eq!(m_.contains(&m::ARALIK_VARSAYIMI), var, "{ad}");
    }
}

/// m3: en az bir senaryoda analiz örneğinde dengede gizlenen satır vardır ve özet satırı yazılır.
#[test]
fn denge_ozet_satiri_var() {
    let d = durumlar()
        .iter()
        .find(|d| {
            d.s.analiz_ornegi_dengesi
                .as_ref()
                .is_some_and(|g| g.az_kisili_secenek > 0)
        })
        .expect("az_kisili_secenek > 0 olan senaryo yok");
    let n =
        d.s.analiz_ornegi_dengesi
            .as_ref()
            .unwrap()
            .az_kisili_secenek;
    let ozet = format!(
        "{} {n} {}",
        m::AZ_KISILI_SECENEK_ONCE,
        m::AZ_KISILI_SECENEK_SONRA
    );
    assert!(metinler(sayfa(d, m::SAYFA_DENGE)).contains(&ozet.as_str()));
}

/// K3d (proje sahibi, 22 Aralık 2026): Tabakalar'da gizlenen tabakanın "Sonucu olan" hücrelerinde
/// "gizli" yazar (`K3D_GIZLI`; düzeltme turu 3); atanan sayıları, iki ağırlık ve durum yerinde
/// durur. Tablonun altında özet cümlesi gizlenen tabaka sayısıyla yazılır; gizlenen yoksa cümle
/// yoktur. Senaryolarda hem gizli hem düşmüş tabaka vardır (K3d senaryoları).
#[test]
fn k3d_tabakalar_sayfasi() {
    let mut gizli_goruldu = false;
    let mut gizli_dusmus_goruldu = false;
    for d in durumlar() {
        let izgara = sayfa(d, m::SAYFA_TABAKALAR);
        let n_gizli = d.s.tabakalar.iter().filter(|t| t.sonuclu.is_none()).count();
        for (i, t) in d.s.tabakalar.iter().enumerate() {
            let s = &izgara[i + 1];
            let h = |c: usize| s.get(c).cloned().unwrap_or(Data::Empty);
            assert_eq!(h(1), Data::Float(f64::from(t.m_s)), "{}", d.ad);
            assert_eq!(h(2), Data::Float(t.w_s), "{}", d.ad);
            assert_ne!(h(3), Data::Empty, "{}: analiz ağırlığı yok", d.ad);
            assert_eq!(h(4), Data::Float(f64::from(t.atanan.deney)));
            assert_eq!(h(5), Data::Float(f64::from(t.atanan.kontrol)));
            assert_eq!(metin(&h(8)) == Some(m::DUSTU), t.dustu, "{}: durum", d.ad);
            match t.sonuclu {
                Some(so) => {
                    assert_eq!(h(6), Data::Float(f64::from(so.deney)));
                    assert_eq!(h(7), Data::Float(f64::from(so.kontrol)));
                }
                None => {
                    gizli_goruldu = true;
                    let g = Data::String(m::K3D_GIZLI.into());
                    assert_eq!((h(6), h(7)), (g.clone(), g), "{}", d.ad);
                    if t.dustu {
                        gizli_dusmus_goruldu = true;
                        assert_eq!(metin(&h(3)), Some(m::TIRE), "{}", d.ad);
                    }
                }
            }
        }
        let cumle = format!("{} {n_gizli} {}", m::K3D_TABAKA_ONCE, m::K3D_TABAKA_SONRA);
        assert_eq!(
            metinler(izgara).contains(&cumle.as_str()),
            n_gizli > 0,
            "{}",
            d.ad
        );
    }
    assert!(gizli_goruldu, "hiçbir senaryoda gizlenen tabaka yok");
    assert!(
        gizli_dusmus_goruldu,
        "hiçbir senaryoda hem gizli hem düşmüş tabaka yok"
    );
}

/// Parametreler'deki analiz JSON'u (parçalar birleştirilmiş).
fn analiz_json(d: &Durum) -> serde_json::Value {
    let p = parametreler(d);
    let mut parcalar: Vec<(usize, &str)> = p
        .iter()
        .filter_map(|(k, v)| {
            k.strip_prefix("analiz_json_")
                .map(|i| (i.parse::<usize>().unwrap(), v.as_str()))
        })
        .collect();
    parcalar.sort();
    let tam: String = parcalar.iter().map(|(_, v)| *v).collect();
    serde_json::from_str(&tam).unwrap()
}

/// K3d: gizlenen "Sonucu olan" sayıları dosyaya yazılmaz (Görev 11 düzeltme turu 3). Test kuralın
/// kendisini sınar; sayıların dosyadaki öbür bilgilerden çıkarılamayacağını iddia etmez (gizleme
/// kuralları en iyi çabadır; proje sahibi, 23 Aralık 2026). Küçük tam sayılar dosyada başka
/// anlamlarla da geçtiği için (atanan sayıları, toplamlar) denetim yapısaldır: tabaka düzeyinde
/// grup sayısı taşıyabilecek her yer taranır.
/// - Tabakalar: gizlenen satırda "Sonucu olan" hücrelerinde "gizli" yazar; satırdaki sayılar
///   yalnızca m_s, tasarım ağırlığı, (düşmediyse) analiz ağırlığı ve iki atanan sayısıdır.
/// - Parametreler'deki analiz JSON'u: gizlenen tabakanın `sonuclu`'su `null`'dur; `{deney,
///   kontrol}` biçimli her nesne bilinen yerlerdedir (Özet sayımları, tabakaların `atanan`'ı ve
///   gösterilen tabakaların `sonuclu`'su). Başka bir yerde tabaka düzeyinde grup sayısı yoktur.
/// - Öbür sayfalar: gizlenen tabakanın adının geçtiği her satır, analiz örneğinde dengenin o
///   seçeneğe ait satırıdır ve yalnızca iki SMD taşır.
#[test]
fn k3d_gizli_sayilar_dosyada_yok() {
    fn nesneler(v: &serde_json::Value, yol: String, cikti: &mut Vec<String>) {
        match v {
            serde_json::Value::Object(o) => {
                let mut k: Vec<&str> = o.keys().map(String::as_str).collect();
                k.sort();
                if k == ["deney", "kontrol"] && o.values().all(serde_json::Value::is_number) {
                    cikti.push(yol.clone());
                }
                for (a, x) in o {
                    nesneler(x, format!("{yol}/{a}"), cikti);
                }
            }
            serde_json::Value::Array(a) => {
                for (i, x) in a.iter().enumerate() {
                    nesneler(x, format!("{yol}/{i}"), cikti);
                }
            }
            _ => {}
        }
    }
    let mut gizli_goruldu = 0;
    for d in durumlar() {
        let gizli: Vec<usize> = (0..d.s.tabakalar.len())
            .filter(|&i| d.s.tabakalar[i].sonuclu.is_none())
            .collect();
        gizli_goruldu += gizli.len();
        // Tabakalar.
        let izgara = sayfa(d, m::SAYFA_TABAKALAR);
        for &i in &gizli {
            let t = &d.s.tabakalar[i];
            let s = &izgara[i + 1];
            assert_eq!(metin(&s[0]), Some(t.etiket.as_str()));
            let g = Data::String(m::K3D_GIZLI.into());
            assert_eq!((&s[6], &s[7]), (&g, &g), "{}: {}", d.ad, t.etiket);
            let mut beklenen = vec![f64::from(t.m_s), t.w_s];
            if !t.dustu {
                let Data::Float(w) = s[3] else {
                    panic!("{}: {}: analiz ağırlığı", d.ad, t.etiket)
                };
                beklenen.push(w);
            }
            beklenen.extend([f64::from(t.atanan.deney), f64::from(t.atanan.kontrol)]);
            assert_eq!(
                sayilar(std::slice::from_ref(s)),
                beklenen,
                "{}: {}",
                d.ad,
                t.etiket
            );
        }
        // Analiz JSON'u.
        let j = analiz_json(d);
        let mut yollar = Vec::new();
        nesneler(&j, String::new(), &mut yollar);
        let mut izinli: Vec<String> = ["atanan", "sonuclu", "analize_giren"]
            .iter()
            .map(|a| format!("/sayimlar/{a}"))
            .collect();
        for (i, t) in d.s.tabakalar.iter().enumerate() {
            izinli.push(format!("/tabakalar/{i}/atanan"));
            if t.sonuclu.is_some() {
                izinli.push(format!("/tabakalar/{i}/sonuclu"));
            }
        }
        for y in &yollar {
            assert!(izinli.contains(y), "{}: JSON'da {y}", d.ad);
        }
        for &i in &gizli {
            assert!(j["tabakalar"][i]["sonuclu"].is_null(), "{}: {i}", d.ad);
        }
        // Öbür sayfalar.
        for (ad, izgara) in &d.kitap {
            if ad == m::SAYFA_TABAKALAR {
                continue;
            }
            for s in izgara {
                // Analiz JSON'u yukarıda denetlendi.
                if ad == m::SAYFA_PARAMETRELER
                    && s.first()
                        .and_then(metin)
                        .is_some_and(|k| k.starts_with("analiz_json_"))
                {
                    continue;
                }
                for &i in &gizli {
                    let etiket = d.s.tabakalar[i].etiket.as_str();
                    if !s.iter().filter_map(metin).any(|h| h.contains(etiket)) {
                        continue;
                    }
                    assert_eq!(ad, m::SAYFA_DENGE, "{}: {ad}: {s:?}", d.ad);
                    let r =
                        d.s.analiz_ornegi_dengesi
                            .as_ref()
                            .and_then(|a| {
                                a.satirlar
                                    .iter()
                                    .find(|r| r.duzey.as_deref() == metin(&s[1]))
                            })
                            .unwrap_or_else(|| panic!("{}: {s:?}", d.ad));
                    assert_eq!(
                        sayilar(std::slice::from_ref(s)),
                        [r.smd_atama, r.smd]
                            .iter()
                            .flatten()
                            .copied()
                            .collect::<Vec<f64>>(),
                        "{}: {s:?}",
                        d.ad
                    );
                }
            }
        }
    }
    assert!(gizli_goruldu > 0);
}

/// Tabaka satırının il adı (`K3D_ILLER`).
fn il_adi(etiket: &str) -> &'static str {
    K3D_ILLER
        .iter()
        .find(|il| etiket.contains(*il))
        .unwrap_or_else(|| panic!("tanınmayan tabaka: {etiket}"))
}

/// K3d, sınıf içinde tamamlayıcı gizleme (Görev 11 düzeltme turu 3): "düştü" ve "düşmedi" ayrı
/// sınıflardır; bir sınıfta tek gizli tabaka kalırsa aynı sınıftan bir tabaka daha gizlenir. Gizlenen
/// ve düşen tabakalar senaryodaki beklentiyle aynıdır (iki sınıfta da tek gizli tabaka:
/// `k3d_iki_sinif`).
#[test]
fn k3d_sinif_ici_tamamlayici() {
    for (ad, _, gizli, dusen) in K3D_SENARYOLARI {
        let d = durum(ad);
        let iller = |f: fn(&equiset_core::analiz::akis::TabakaSatiri) -> bool| {
            let mut v: Vec<&str> =
                d.s.tabakalar
                    .iter()
                    .filter(|t| f(t))
                    .map(|t| il_adi(&t.etiket))
                    .collect();
            v.sort();
            v
        };
        let sirali = |a: &[&'static str]| {
            let mut v = a.to_vec();
            v.sort();
            v
        };
        assert_eq!(iller(|t| t.dustu), sirali(dusen), "{ad}: düşen");
        assert_eq!(iller(|t| t.sonuclu.is_none()), sirali(gizli), "{ad}: gizli");
    }
}

/// K3e: tabakalama etkinse (`StrataPlan::etkin`; proje sahibi, 23 Aralık 2026) atama dosyasında
/// "Her seçeneği gruplara orantılı dağıt" işaretli sütunların adları, dosya sırasıyla; değilse boş.
fn tabakalama_adlari(d: &Durum) -> Vec<String> {
    let ad = analiz_dosyasi_oku(&d.girdi).unwrap();
    if !equiset_core::analiz::tasarim_kur(&ad)
        .unwrap()
        .sonuc
        .plan
        .etkin
    {
        return Vec::new();
    }
    let mut c: Vec<_> = ad
        .parametreler
        .config
        .columns
        .iter()
        .filter(|c| c.esit_dagit)
        .collect();
    c.sort_by_key(|c| c.index);
    c.into_iter().map(|c| c.header.clone()).collect()
}

/// K3e cümlesi, yer tutucu metinden: adlar ", " ile birleşir.
fn k3e_cumlesi(adlar: &[String]) -> String {
    format!("{} ({}) {}", m::K3E_ONCE, adlar.join(", "), m::K3E_SONRA)
}

/// K3e (proje sahibi, 23 Aralık 2026): tabakalama sütunlarının satırları ne "Analiz örneğinde
/// denge" sayfasında ne de Parametreler'deki analiz JSON'unda yer alır; sayfanın A1'inde K3e
/// cümlesi vardır (tabakalama sütunu yoksa cümle yoktur). K3e'nin çıkardığı satırlar K3a özet
/// satırında sayılmaz: sayım yalnızca öbür sütunların gizlenen satırlarıdır. Ön koşul: bu
/// senaryolarda atamanın denge raporunda tabakalama sütunlarının satırları vardır.
#[test]
fn k3e_tabakalama_satirlari_yok() {
    let (mut tabakali, mut tabakasiz) = (0, 0);
    for d in durumlar() {
        let Some(dg) = d.s.analiz_ornegi_dengesi.as_ref() else {
            continue;
        };
        let adlar = tabakalama_adlari(d);
        let izgara = sayfa(d, m::SAYFA_DENGE);
        let a1 = metin(hucre(izgara, 0, 0));
        if adlar.is_empty() {
            tabakasiz += 1;
            assert!(dg.tabakalama_sutunlari.is_empty(), "{}", d.ad);
            assert!(
                !metinler(izgara).iter().any(|h| h.starts_with(m::K3E_ONCE)),
                "{}",
                d.ad
            );
            continue;
        }
        tabakali += 1;
        // Ön koşul: atamanın raporunda bu sütunların satırları var.
        let t = equiset_core::analiz::tasarim_kur(&analiz_dosyasi_oku(&d.girdi).unwrap()).unwrap();
        let atamada: Vec<_> = t
            .sonuc
            .rapor
            .satirlar
            .iter()
            .filter(|r| adlar.contains(&r.degisken))
            .collect();
        assert!(
            !atamada.is_empty(),
            "{}: atamada tabakalama satırı yok",
            d.ad
        );
        // Sonuçta ve sayfada yok.
        assert!(
            dg.satirlar.iter().all(|r| !adlar.contains(&r.degisken)),
            "{}",
            d.ad
        );
        for s in &izgara[1..] {
            let a = s.first().and_then(metin);
            assert!(
                !a.is_some_and(|a| adlar.iter().any(|ad| ad == a)),
                "{}: {s:?}",
                d.ad
            );
        }
        // Analiz JSON'unda yok.
        let j = analiz_json(d);
        for r in j["analiz_ornegi_dengesi"]["satirlar"].as_array().unwrap() {
            let dg_ad = r["degisken"].as_str().unwrap();
            assert!(!adlar.iter().any(|a| a == dg_ad), "{}: JSON'da {r}", d.ad);
        }
        // K3a özet satırı yalnızca öbür sütunların gizlenen satırlarını sayar.
        let obur_gizli = t
            .sonuc
            .rapor
            .satirlar
            .iter()
            .filter(|r| !(r.tur == equiset_core::SatirTuru::Duzey && adlar.contains(&r.degisken)))
            .count()
            - dg.satirlar.len();
        assert_eq!(dg.az_kisili_secenek as usize, obur_gizli, "{}", d.ad);
        // Cümle A1'de; adlar sonuçta da dosya sırasıyla.
        assert_eq!(a1, Some(k3e_cumlesi(&adlar).as_str()), "{}", d.ad);
        assert_eq!(dg.tabakalama_sutunlari, adlar, "{}", d.ad);
    }
    // Tabakasız dal (B3): `tabakasiz_dengeli` ve çökmüş tasarım (`cokmus_tabakali`). Sayfa düzeni
    // `denge_sayfasi`'nda, çökmüş tasarımın satırları `k3e_cokmus_tasarim`'da denetlenir.
    assert!(tabakali > 0 && tabakasiz >= 2, "{tabakali} / {tabakasiz}");
}

/// K3e yalnızca etkin tabakalamada (proje sahibi, 23 Aralık 2026). `cokmus_tabakali`'da tabakalama
/// istenmiş ama tek tabakaya çökmüştür: K3e cümlesi yoktur, `tabakalama_sutunlari` boştur ve iki
/// tabakalama sütunu öteki seçenekli bilgiler gibidir. Satırlarına K3a/K3b uygulanır: atama anında
/// bir grupta 10'dan az kişi olan seçenekler gizlenir ve özet satırında sayılır; tamamlayıcı
/// gizleme sütun içindedir; kalanlar gösterilir. Gösterilen satırlar Parametreler'deki analiz
/// JSON'unda da vardır.
#[test]
fn k3e_cokmus_tasarim() {
    let d = durum("cokmus_tabakali");
    let t = equiset_core::analiz::tasarim_kur(&analiz_dosyasi_oku(&d.girdi).unwrap()).unwrap();
    let plan = &t.sonuc.plan;
    assert!(plan.istendi && !plan.etkin, "tasarım çökmemiş");
    assert_eq!(plan.tabakalar.len(), 1);
    let dg = d.s.analiz_ornegi_dengesi.as_ref().expect("denge yok");
    assert!(dg.tabakalama_sutunlari.is_empty());
    let izgara = sayfa(d, m::SAYFA_DENGE);
    assert!(
        !metinler(izgara).iter().any(|h| h.starts_with(m::K3E_ONCE)),
        "K3e cümlesi var"
    );
    assert_eq!(metin(hucre(izgara, 0, 0)), Some(m::ETIKET_BILGI));
    // K3a/K3b, atamanın kendi raporundaki sayılarla.
    let sayi = |o: &equiset_core::Ozet| match o {
        equiset_core::Ozet::Oran { sayi, .. } => *sayi,
        o => panic!("{o:?}"),
    };
    let mut gizli = 0;
    let j = analiz_json(d);
    let json_satirlari = j["analiz_ornegi_dengesi"]["satirlar"].as_array().unwrap();
    for sutun in ["Cinsiyet", "Okul"] {
        let atamada: Vec<_> = t
            .sonuc
            .rapor
            .satirlar
            .iter()
            .filter(|r| r.degisken == sutun && r.tur == equiset_core::SatirTuru::Duzey)
            .collect();
        assert!(atamada.len() > 1, "{sutun}");
        let kucuk: Vec<bool> = atamada
            .iter()
            .map(|r| sayi(&r.deney).min(sayi(&r.kontrol)) < 10)
            .collect();
        let buyuk = kucuk.iter().filter(|&&k| !k).count();
        // Tamamlayıcı gizleme: gizli varken tek gösterilen kalırsa o da gizlenir.
        let tamamlayici = buyuk == 1 && buyuk < kucuk.len();
        for (r, &k) in atamada.iter().zip(&kucuk) {
            let gosterilmeli = !k && !tamamlayici;
            let sonucta = dg
                .satirlar
                .iter()
                .any(|s| s.degisken == sutun && s.duzey == r.duzey);
            let sayfada = izgara.iter().any(|s| {
                s.first().and_then(metin) == Some(sutun)
                    && s.get(1).and_then(metin) == r.duzey.as_deref()
            });
            let jsonda = json_satirlari
                .iter()
                .any(|s| s["degisken"] == sutun && s["duzey"].as_str() == r.duzey.as_deref());
            assert_eq!(
                (sonucta, sayfada, jsonda),
                (gosterilmeli, gosterilmeli, gosterilmeli),
                "{sutun} / {:?}",
                r.duzey
            );
            gizli += usize::from(!gosterilmeli);
        }
    }
    // İki seçenekli Cinsiyet (60/60) gösterilir; 20 seçenekli Okul'un seçenekleri (6 kişi) gizlidir.
    assert!(dg.satirlar.iter().any(|s| s.degisken == "Cinsiyet"));
    assert!(!dg.satirlar.iter().any(|s| s.degisken == "Okul"));
    // Özet satırı bu satırları sayar (sütunların başka gizli satırı yoktur).
    assert_eq!(dg.az_kisili_secenek as usize, gizli);
    let ozet = format!(
        "{} {gizli} {}",
        m::AZ_KISILI_SECENEK_ONCE,
        m::AZ_KISILI_SECENEK_SONRA
    );
    assert!(metinler(izgara).contains(&ozet.as_str()));
}

/// B3: tabakasız ve dengesi verilen senaryo (`tabakasiz_dengeli`). Tabakalama sütunu yoktur: K3e
/// cümlesi yoktur ve tablo başlığı A1'dedir; dengelenen "Bölge" ve "X" satırları K3a'ya göre
/// gösterilir. Tabakalar sayfasında tek tabaka ("Tüm katılımcılar") vardır.
#[test]
fn tabakasiz_denge_sayfasi() {
    let d = durum("tabakasiz_dengeli");
    let t = equiset_core::analiz::tasarim_kur(&analiz_dosyasi_oku(&d.girdi).unwrap()).unwrap();
    assert!(!t.sonuc.plan.istendi && !t.sonuc.plan.etkin);
    let dg = d.s.analiz_ornegi_dengesi.as_ref().expect("denge yok");
    assert!(dg.tabakalama_sutunlari.is_empty());
    let izgara = sayfa(d, m::SAYFA_DENGE);
    assert_eq!(
        izgara[0].iter().filter_map(metin).collect::<Vec<_>>(),
        [
            m::ETIKET_BILGI,
            m::ETIKET_SECENEK,
            m::ETIKET_SMD_ATAMA,
            m::ETIKET_SMD_ANALIZ
        ]
    );
    assert!(!metinler(izgara).iter().any(|h| h.starts_with(m::K3E_ONCE)));
    assert!(dg.satirlar.iter().any(|s| s.degisken == "X"));
    assert!(dg.satirlar.iter().any(|s| s.degisken == "Bölge"));
    assert_eq!(d.s.tabakalar.len(), 1);
    assert!(!d.s.kucuk_tabaka_uyarisi);
}

/// K5'in genişlemesi (proje sahibi, 23 Aralık 2026): Özet'in A1'inde küçük tabaka uyarısı, üç
/// koşulun hepsi sağlanınca (etkin tabakalama, atama anında küçük tabaka, sonucu olmayan atanan
/// kişi); K5'in kendi koşulu da sağlanıyorsa yalnızca K5'in cümlesi.
/// - Üçü birden: `k3d_tek_dusen` (ve öbür tabakali-600 senaryoları).
/// - Etkin tabakalama yok: `cokmus_tabakali`, `tabakasiz_dengeli`. Bu senaryolarda
///   tek tabaka küçük de değildir; bu koşulun tek başına eksikliği
///   `analiz_akis::k5_kucuk_tabaka_kosullari`'nda ve aşağıda sonucun alanıyla sınanır.
/// - Küçük tabaka yok: `k3e_yalniz_tabaka`, `kimlik_sayi` (tabakalar 10/10).
/// - Herkesin sonucu var: `k3d_ayrilmasiz` (İzmir 6/6, Bursa 2/1).
/// - K5 ile birlikte: `genis_uc` (tabakali-600, çok az sonuç): yalnızca K5'in cümlesi.
#[test]
fn k5_kucuk_tabaka_uyarisi() {
    let a1 = |d: &Durum| metin(hucre(sayfa(d, m::SAYFA_OZET), 0, 0)).map(str::to_string);
    let tabaka_cumlesi_yok = |d: &Durum| {
        assert!(
            !metinler(sayfa(d, m::SAYFA_OZET)).contains(&m::KUCUK_TABAKA_UYARISI),
            "{}",
            d.ad
        );
    };
    // Üçü birden.
    let d = durum("k3d_tek_dusen");
    assert!(d.s.kucuk_tabaka_uyarisi && !d.s.kucuk_ornek_uyarisi);
    assert_eq!(a1(d).as_deref(), Some(m::KUCUK_TABAKA_UYARISI));
    assert!(!metinler(sayfa(d, m::SAYFA_OZET)).contains(&m::KUCUK_ORNEK_UYARISI));
    // Koşullardan biri eksik.
    for (ad, etkin, kucuk_tabaka, eksik) in [
        ("cokmus_tabakali", false, false, true),
        ("tabakasiz_dengeli", false, false, true),
        ("k3e_yalniz_tabaka", true, false, true),
        ("kimlik_sayi", true, false, true),
        ("k3d_ayrilmasiz", true, true, false),
    ] {
        let d = durum(ad);
        let t = equiset_core::analiz::tasarim_kur(&analiz_dosyasi_oku(&d.girdi).unwrap()).unwrap();
        let sy = d.s.sayimlar;
        let kucuk =
            d.s.tabakalar
                .iter()
                .any(|t| t.atanan.deney.min(t.atanan.kontrol) < 10);
        assert_eq!(
            (
                t.sonuc.plan.etkin,
                kucuk,
                sy.sonuclu.deney + sy.sonuclu.kontrol < sy.atanan.deney + sy.atanan.kontrol
            ),
            (etkin, kucuk_tabaka, eksik),
            "{ad}: ön koşul"
        );
        assert!(
            !d.s.kucuk_tabaka_uyarisi && !d.s.kucuk_ornek_uyarisi,
            "{ad}"
        );
        tabaka_cumlesi_yok(d);
        assert_ne!(a1(d).as_deref(), Some(m::KUCUK_ORNEK_UYARISI), "{ad}");
    }
    // K5 ile birlikte: yalnızca K5'in cümlesi.
    let d = durum("genis_uc");
    assert!(d.s.kucuk_tabaka_uyarisi && d.s.kucuk_ornek_uyarisi);
    assert_eq!(a1(d).as_deref(), Some(m::KUCUK_ORNEK_UYARISI));
    tabaka_cumlesi_yok(d);
    // Yazıcının dalları, sonucun alanlarıyla: tabaka uyarısı kapalıysa cümle yok; ikisi de açıksa
    // yalnızca K5.
    let mut s = durum("k3d_tek_dusen").s.clone();
    s.kucuk_tabaka_uyarisi = false;
    assert!(
        !ozet_metinleri(&s)
            .iter()
            .any(|h| h == m::KUCUK_TABAKA_UYARISI)
    );
    s.kucuk_tabaka_uyarisi = true;
    s.kucuk_ornek_uyarisi = true;
    let o = ozet_metinleri(&s);
    assert_eq!(o.first().map(String::as_str), Some(m::KUCUK_ORNEK_UYARISI));
    assert!(!o.iter().any(|h| h == m::KUCUK_TABAKA_UYARISI));
}

/// K3e: dengelenen bütün bilgiler tabakalama sütunuysa sayfada yalnızca K3e cümlesi ve grup
/// toplamları kalır (tablo başlığı ve özet satırı yok).
#[test]
fn k3e_yalniz_tabaka_sayfasi() {
    let d = durum("k3e_yalniz_tabaka");
    let dg = d.s.analiz_ornegi_dengesi.as_ref().expect("denge yok");
    assert!(dg.satirlar.is_empty(), "{:?}", dg.satirlar);
    assert_eq!(dg.az_kisili_secenek, 0);
    let izgara = sayfa(d, m::SAYFA_DENGE);
    let cumle = k3e_cumlesi(&["Bölge".to_string()]);
    let g = &d.s.grup_adlari;
    assert_eq!(
        metinler(izgara),
        [
            cumle.as_str(),
            g.deney.as_str(),
            g.kontrol.as_str(),
            m::ETIKET_N_ANALIZ
        ]
    );
    assert_eq!(
        sayilar(izgara),
        [f64::from(dg.n_deney), f64::from(dg.n_kontrol)]
    );
}

// ---------------------------------------------------------------------------------------------
// Kesin metinlerin koşulları (proje sahibi, 23 Aralık 2026; plan, Spec düzeltme listesi, "Kesin
// metinlerin koşulları ve ek metinler"). Beklenen metinler burada elle yazılıdır.

/// Madde 1: tahmin yokken (bütün tabakalar düştü) Özet'te `TASARIM`, `IKI_KATMAN_A`,
/// `IKI_KATMAN_B` (ve düşen tabakalı biçimi), `SIFIR_HIPOTEZI` ve `COKLU_KARSILASTIRMA` yazılmaz;
/// `TAU_TANIMSIZ` tek başına kalır. tau_tanimsiz'de atanmayan kişi vardır (tasarım cümlesinin öbür
/// koşulu sağlanır).
#[test]
fn tahmin_yokken_ozet_cumleleri_yok() {
    let d = durum("tau_tanimsiz");
    assert!(d.s.etki.is_none());
    let sy = d.s.sayimlar;
    assert!(sy.atanan.deney + sy.atanan.kontrol < sy.listede);
    let o = metinler(sayfa(d, m::SAYFA_OZET));
    assert!(o.contains(&m::TAU_TANIMSIZ));
    for c in [
        m::IKI_KATMAN_A,
        m::IKI_KATMAN_B,
        m::SIFIR_HIPOTEZI,
        m::COKLU_KARSILASTIRMA,
    ] {
        assert!(!o.contains(&c), "{c}");
    }
    assert!(!o.iter().any(|h| h.contains(" kişiden ")), "{o:?}");
    assert!(
        !o.iter().any(|h| h.starts_with("Sonucu eksik kişiler")),
        "{o:?}"
    );
    // Tahmin varken yazılırlar.
    let o = metinler(sayfa(durum("tabakali"), m::SAYFA_OZET));
    for c in [m::IKI_KATMAN_A, m::SIFIR_HIPOTEZI, m::COKLU_KARSILASTIRMA] {
        assert!(o.contains(&c), "{c}");
    }
}

/// Madde 3: `DUSEN_TABAKA` yalnızca bazı tabakalar düştüğünde yazılır; hepsi düştüğünde yazılmaz.
#[test]
fn dusen_tabaka_yalniz_bazi_tabakalar_dustugunde() {
    let d = durum("tau_tanimsiz");
    assert!(d.s.tabakalar.iter().all(|t| t.dustu));
    assert!(!metinler(sayfa(d, m::SAYFA_TABAKALAR)).contains(&m::DUSEN_TABAKA));
    let d = durum("bos_tabaka");
    assert!(d.s.tabakalar.iter().any(|t| t.dustu));
    assert!(!d.s.tabakalar.iter().all(|t| t.dustu));
    assert!(metinler(sayfa(d, m::SAYFA_TABAKALAR)).contains(&m::DUSEN_TABAKA));
}

/// Madde 4: bazı tabakalar düştüyse `IKI_KATMAN_B` yerine `IKI_KATMAN_B_DUSEN`; hiçbiri düşmediyse
/// `IKI_KATMAN_B`.
#[test]
fn iki_katman_b_dusen_tabakada() {
    const DUSEN: &str = "Sonucu eksik kişiler kendi tabakasında ve grubunda sonucu olanlara \
                         benziyorsa, tahmin düşmeyen tabakalardaki bütün atananlar için de geçerlidir.";
    const DUSMEYEN: &str = "Sonucu eksik kişiler kendi tabakasında ve grubunda sonucu olanlara \
                            benziyorsa, tahmin bütün atananlar için de geçerlidir.";
    let d = durum("bos_tabaka");
    assert!(d.s.etki.is_some() && d.s.tabakalar.iter().any(|t| t.dustu));
    let o = metinler(sayfa(d, m::SAYFA_OZET));
    assert!(o.contains(&DUSEN), "{o:?}");
    assert!(!o.contains(&DUSMEYEN), "{o:?}");
    let d = durum("tabakali");
    assert!(d.s.tabakalar.iter().all(|t| !t.dustu));
    let o = metinler(sayfa(d, m::SAYFA_OZET));
    assert!(o.contains(&DUSMEYEN), "{o:?}");
    assert!(!o.contains(&DUSEN), "{o:?}");
}

/// Madde 5'in senaryosu: tabakali-600 (30/30; Ankara 12/12, İstanbul 10/11, İzmir 6/6, "Az kişili
/// seçenekler + Bursa" 2/1). Ankara ve İzmir'de Kontrol'ün, İstanbul ve Bursa'da Deney'in bütün
/// sonuçları boş: her tabaka düşer (tahmin yok), ama sonucu olan kişiler Deney'de 18, Kontrol'de 12.
fn tau_tanimsiz_buyuk() -> Vec<u8> {
    let mut r = ChaCha20Rng::seed_from_u64(9_119);
    sonuc_ekle(&analiz_senaryolar::tabakali_60(), |_, g, tabaka| {
        let e = 50.0 + 2.0 * gurultu(&mut r);
        let bos = match g {
            G::Atanmadi => true,
            G::Kontrol => tabaka.contains("Ankara") || tabaka.contains("İzmir"),
            G::Deney => tabaka.contains("İstanbul") || tabaka.contains("Bursa"),
        };
        (!bos).then_some(e)
    })
}

/// Madde 5: tahmin yokken K5'in ölçütü sonucu olan kişilerin grup sayılarıdır (düşen tabakalardakiler
/// dahil). İki grupta da 10 ya da daha çok sonuçlu kişi varsa uyarı kapalıdır; tau_tanimsiz'de
/// (Kontrol'ün bütün sonuçları boş) açıktır (S4).
#[test]
fn k5_tahmin_yokken_sonuclu_sayilar() {
    let d = kur("tau_tanimsiz_buyuk", tau_tanimsiz_buyuk(), istek());
    assert!(d.s.etki.is_none());
    let so = d.s.sayimlar.sonuclu;
    assert_eq!((so.deney, so.kontrol), (18, 12));
    assert!(!d.s.kucuk_ornek_uyarisi);
    // Küçük tabaka uyarısının üç koşulu sağlanır (etkin tabakalama, İzmir 6/6, sonucu eksik kişi).
    assert!(d.s.kucuk_tabaka_uyarisi);
    let a1 = metin(hucre(sayfa(&d, m::SAYFA_OZET), 0, 0));
    assert_eq!(a1, Some(m::KUCUK_TABAKA_UYARISI));
    let d = durum("tau_tanimsiz");
    assert!(d.s.sayimlar.sonuclu.kontrol < 10);
    assert!(d.s.kucuk_ornek_uyarisi);
}

/// Tur 5 notu M1: küçük tabaka uyarısının `StrataPlan.etkin` koşulu tek başına. Tabakalama
/// istenmiş ama tek tabakaya çökmüştür (40 kişi, "Cinsiyet" 2 ve "Okul" 20 seçenekli; bileşimler
/// birer kişilik); atamada gruplar 8/8 (< 10) ve her grubun ilk kişisinin sonucu yok. Öbür iki koşul
/// sağlandığı halde bayrak kapalıdır.
#[test]
fn k5_kucuk_tabaka_etkin_kosulu() {
    use analiz_senaryolar::senaryolar;
    use equiset_core::Role::{Id, Stratum};
    use equiset_core::{Allocator, sonuc_yaz};
    let mut wb = rust_xlsxwriter::Workbook::new();
    let ws = wb.add_worksheet();
    ws.set_name("Sheet1").unwrap();
    for (c, h) in ["Kimlik", "Cinsiyet", "Okul"].iter().enumerate() {
        ws.write_string(0, c as u16, *h).unwrap();
    }
    for i in 0..40u32 {
        let r = i + 1;
        ws.write_string(r, 0, format!("E{i:03}")).unwrap();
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
        8,
        8,
        senaryolar::TOHUM,
    );
    let mut a = Allocator::new(&b, c).unwrap();
    assert!(a.step(u32::MAX).unwrap().accepted);
    let girdi = ilk_uc_ayrilir(&sonuc_yaz(&a.finish().unwrap()).unwrap(), 9_124);
    let t = equiset_core::analiz::tasarim_kur(&analiz_dosyasi_oku(&girdi).unwrap()).unwrap();
    assert!(!t.sonuc.plan.etkin, "tabakalama çökmedi");
    let d = kur("k5_cokmus_kucuk", girdi, istek());
    let sy = d.s.sayimlar;
    assert!(
        d.s.tabakalar
            .iter()
            .any(|t| t.atanan.deney.min(t.atanan.kontrol) < 10)
    );
    assert!(sy.sonuclu.deney + sy.sonuclu.kontrol < sy.atanan.deney + sy.atanan.kontrol);
    assert!(!d.s.kucuk_tabaka_uyarisi);
}

/// Madde 2'nin senaryoları: 40 kişi ("Kimlik", "X"); ilk `eksik` kişinin X'i boştur ve eksik satırlar
/// dışarıda bırakılır (`ExcludeRows`); n_T/n_C atanır. Her atananın sonucu vardır.
fn tasarim_dosyasi(eksik: u32, n_t: u32, n_c: u32, tohum: u64) -> Vec<u8> {
    use analiz_senaryolar::senaryolar;
    use equiset_core::Role::{Id, Numeric};
    use equiset_core::{Allocator, MissingMethod, sonuc_yaz};
    let mut wb = rust_xlsxwriter::Workbook::new();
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
    c.missing = MissingMethod::ExcludeRows;
    let mut a = Allocator::new(&b, c).unwrap();
    assert!(a.step(u32::MAX).unwrap().accepted);
    let atama = sonuc_yaz(&a.finish().unwrap()).unwrap();
    let mut r = ChaCha20Rng::seed_from_u64(tohum);
    sonuc_ekle(&atama, |_, g, _| {
        let e = 50.0 + 2.0 * gurultu(&mut r);
        (g != G::Atanmadi).then_some(e)
    })
}

/// Atama sayfasının "Atanmama nedeni" sütunundaki (eksik bilgi, rastgele seçim) sayıları.
fn atanmama_nedenleri(xlsx: &[u8]) -> (u32, u32) {
    let k = kitap_oku(xlsx);
    let izgara = &k.iter().find(|(a, _)| a == "Atama").unwrap().1;
    let j = izgara[0]
        .iter()
        .position(|h| metin(h) == Some("Atanmama nedeni"))
        .expect("Atanmama nedeni sütunu yok");
    let (mut e, mut r) = (0, 0);
    for s in &izgara[1..] {
        match s.get(j).and_then(metin) {
            Some("Eksik veri") => e += 1,
            Some("Rastgele seçilmedi") => r += 1,
            None | Some("") => {}
            Some(x) => panic!("beklenmeyen neden: {x}"),
        }
    }
    (e, r)
}

/// Madde 2: `TASARIM` tek kalıptır, nedenler parantezde; sıfır olan neden yazılmaz, herkes
/// atandıysa cümle yoktur. Sayılar atama dosyasının "Atanmama nedeni" sütunundakilerle aynıdır.
#[test]
fn tasarim_cumlesi() {
    const SONRA: &str = "Etki tahmini listenin tamamı için değil, atananlar içindir.";
    /// Ad, eksik X'li kişi, grup başına atanan, beklenen (eksik bilgi, rastgele seçim), cümle.
    type TasarimSen = (&'static str, u32, u32, (u32, u32), Option<String>);
    let senaryolar: [TasarimSen; 4] = [
        ("herkes_atandi", 0, 20, (0, 0), None),
        (
            "yalniz_eksik",
            4,
            18,
            (4, 0),
            Some(format!(
                "Listedeki 40 kişiden 36 kişi atandı (4 kişi eksik bilgi yüzünden dışarıda kaldı). {SONRA}"
            )),
        ),
        (
            "yalniz_rastgele",
            0,
            15,
            (0, 10),
            Some(format!(
                "Listedeki 40 kişiden 30 kişi atandı (10 kişi rastgele seçimle dışarıda kaldı). {SONRA}"
            )),
        ),
        (
            "ikisi_birden",
            4,
            15,
            (4, 6),
            Some(format!(
                "Listedeki 40 kişiden 30 kişi atandı (4 kişi eksik bilgi yüzünden, 6 kişi rastgele \
                 seçimle dışarıda kaldı). {SONRA}"
            )),
        ),
    ];
    for (i, (ad, eksik, n, nedenler, beklenen)) in senaryolar.into_iter().enumerate() {
        let girdi = tasarim_dosyasi(eksik, n, n, 9_120 + i as u64);
        assert_eq!(atanmama_nedenleri(&girdi), nedenler, "{ad}");
        let d = kur(ad, girdi, istek());
        assert!(d.s.etki.is_some(), "{ad}");
        let o = metinler(sayfa(&d, m::SAYFA_OZET));
        let tasarim: Vec<&&str> = o.iter().filter(|h| h.contains(" kişiden ")).collect();
        match beklenen {
            None => assert!(tasarim.is_empty(), "{ad}: {tasarim:?}"),
            Some(b) => assert_eq!(tasarim, [&b.as_str()], "{ad}"),
        }
    }
}

/// Altın analiz dosyaları kararı, madde 3 (proje sahibi, 23 Aralık 2026): kimlik sütununun adı hiçbir
/// yerde yoksa ileti 1'den sayılan sıra numarasını yazar. Bugünkü biçimdeki (sürüm 2) bir sonuç
/// dosyasında `kimlik_sutunu` sütun tanımı olmayan bir dizine (7) çevrilir.
#[test]
fn kimlik_sutunu_adi_yoksa_sira_numarasi() {
    let girdi = tasarim_dosyasi(0, 20, 20, 9_125);
    let mut sayfalar = kitap_oku(&girdi);
    let izgara = &mut sayfalar
        .iter_mut()
        .find(|(a, _)| a == "Parametreler")
        .unwrap()
        .1;
    let mut degisti = false;
    for satir in izgara.iter_mut() {
        if let Some(Data::String(a)) = satir.first()
            && a.starts_with("yapilandirma_json_")
            && let Data::String(j) = &satir[2]
            && j.contains("\"kimlik_sutunu\":0")
        {
            satir[2] = Data::String(j.replacen("\"kimlik_sutunu\":0", "\"kimlik_sutunu\":7", 1));
            degisti = true;
        }
    }
    assert!(degisti, "kimlik_sutunu bulunamadı");
    let x = analiz_senaryolar::kitap_yaz(&sayfalar);
    let ileti = analiz_dosyasi_oku(&x).unwrap_err().to_string();
    assert!(ileti.contains("kimlik sütunu (8. sütun) yok"), "{ileti}");
}
