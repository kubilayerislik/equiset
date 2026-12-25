//! 1.000 kişi × 15 sütunluk girdide atama süresi ölçümü:
//! `cargo run --release -p equiset-core --example performans`.
//!
//! Girdi `include_bytes!` ile gömülür; aynı program wasm32-wasip1 altında wasmtime ile de koşar.
//! Saat yalnızca bu ölçüm programında okunur; çekirdek kitaplık saati okumaz.

use std::time::Instant;

use equiset_core::apa::{ApaBicimi, apa_tablosu};
use equiset_core::config::LevelMerge;
use equiset_core::{
    AcceptanceProb, Alfa, AllocationConfig, AllocationResult, Allocator, ColumnSpec, CoreError,
    MissingMethod, Tur, alfa_ile,
};
use rust_xlsxwriter::Workbook;

const GIRDI: &[u8] = include_bytes!("../../../testdata/buyuk-1000.xlsx");

/// Başlık sırası: Kimlik, Ad, Yaş, Boy, Kilo, Puan 1..6, Cinsiyet, Öğrenim düzeyi, İl, Şube.
fn yapilandirma(tabakali: bool, p_a: AcceptanceProb, tohum: u64) -> AllocationConfig {
    // (tür, dengelensin, orantılı dağıt); Kimlik ayrıca `kimlik_sutunu`.
    let kapali = (Tur::Kullanilamaz, false, false);
    let sayi = (Tur::Sayi, true, false);
    let secenek = (Tur::Secenek, true, false);
    let il = if tabakali {
        (Tur::Secenek, true, true)
    } else {
        secenek
    };
    let alanlar = [
        kapali, kapali, sayi, sayi, sayi, sayi, sayi, sayi, sayi, sayi, sayi, secenek, secenek, il,
        secenek,
    ];
    let basliklar = [
        "Kimlik",
        "Ad",
        "Yaş",
        "Boy (cm)",
        "Kilo (kg)",
        "Puan 1",
        "Puan 2",
        "Puan 3",
        "Puan 4",
        "Puan 5",
        "Puan 6",
        "Cinsiyet",
        "Öğrenim düzeyi",
        "İl",
        "Şube",
    ];
    AllocationConfig {
        input_name: "buyuk-1000.xlsx".into(),
        sheet: "Sheet1".into(),
        header_row: 1,
        kimlik_sutunu: Some(0),
        columns: basliklar
            .iter()
            .zip(alanlar)
            .enumerate()
            .map(|(i, (h, (tur, dengelensin, esit_dagit)))| ColumnSpec {
                index: i as u32,
                header: (*h).into(),
                tur,
                dengelensin,
                esit_dagit,
                merges: vec![],
                ondalik_ayirici: Default::default(),
                apa_goster: true,
            })
            .collect(),
        n_t: 300,
        n_c: 300,
        group_labels: ("Deney".into(), "Kontrol".into()),
        p_a,
        alfa: Alfa::A05,
        missing: MissingMethod::MeanIndicator,
        seed: tohum,
        created_at_unix_ms: 0,
        dil: equiset_core::Dil::Tr,
    }
}

#[derive(Clone, Copy)]
struct Kosu {
    yeni: f64,
    cekim_sure: f64,
    cekim: u64,
    bitir: f64,
    yaz: f64,
    toplam: f64,
}

fn saniye(t: Instant) -> f64 {
    t.elapsed().as_secs_f64()
}

fn kos(tabakali: bool, p_a: AcceptanceProb, tohum: u64) -> Kosu {
    kos_girdi(GIRDI, yapilandirma(tabakali, p_a, tohum)).expect("kos")
}

fn kos_girdi(girdi: &[u8], c: AllocationConfig) -> Result<Kosu, CoreError> {
    let bas = Instant::now();
    let t = Instant::now();
    let mut a = Allocator::new(girdi, c)?;
    let yeni = saniye(t);
    let t = Instant::now();
    let ilerleme = a.step(u32::MAX).expect("step");
    let cekim_sure = saniye(t);
    assert!(ilerleme.accepted, "kabul edilmedi");
    let t = Instant::now();
    let s = a.finish().expect("finish");
    let bitir = saniye(t);
    let t = Instant::now();
    let bayt = std::hint::black_box(equiset_core::io::sonuc::sonuc_yaz(&s).expect("sonuc_yaz"));
    let yaz = saniye(t);
    assert!(!bayt.is_empty());
    Ok(Kosu {
        yeni,
        cekim_sure,
        cekim: ilerleme.draws,
        bitir,
        yaz,
        toplam: saniye(bas),
    })
}

const SEYREK_KISI: u32 = 1000;
const SEYREK_DUZEY: u32 = 40;
/// Sık düzey sayısı; kalan 35 düzeyin her biri 1–3 kişidedir.
const SEYREK_SIK: u32 = 5;
const SEYREK_SAYISAL: u32 = 8;
const SEYREK_KATEGORIK: u32 = 5;

/// Sabit tohumlu SplitMix64 (deterministik; ek bağımlılık yok).
fn karistir(durum: &mut u64) -> u64 {
    *durum = durum.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *durum;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Her kategorik sütun için düzey etiketi dizisi: 5 sık düzey kalanı paylaşır, 35 seyrek düzeyin
/// her biri 1–3 kişidedir; sıra sabit tohumla karıştırılır.
fn seyrek_sutun(durum: &mut u64) -> Vec<u32> {
    let mut v: Vec<u32> = Vec::with_capacity(SEYREK_KISI as usize);
    for d in SEYREK_SIK..SEYREK_DUZEY {
        let n = 1 + (karistir(durum) % 3) as u32;
        v.extend(std::iter::repeat_n(d, n as usize));
    }
    let mut i = 0;
    while v.len() < SEYREK_KISI as usize {
        v.push(i % SEYREK_SIK);
        i += 1;
    }
    for i in (1..v.len()).rev() {
        v.swap(i, (karistir(durum) % (i as u64 + 1)) as usize);
    }
    v
}

/// 1.000 satır: Kimlik, Ad, 8 sayısal, 5 seyrek kategorik (15 sütun), bellekte üretilir.
fn seyrek_girdi() -> Vec<u8> {
    let mut durum = 20_261_212u64;
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    ws.write(0, 0, "Kimlik").unwrap();
    ws.write(0, 1, "Ad").unwrap();
    for j in 0..SEYREK_SAYISAL {
        ws.write(0, (2 + j) as u16, format!("Sayı {}", j + 1))
            .unwrap();
    }
    for j in 0..SEYREK_KATEGORIK {
        ws.write(
            0,
            (2 + SEYREK_SAYISAL + j) as u16,
            format!("Kategori {}", j + 1),
        )
        .unwrap();
    }
    let sutunlar: Vec<Vec<u32>> = (0..SEYREK_KATEGORIK)
        .map(|_| seyrek_sutun(&mut durum))
        .collect();
    for i in 0..SEYREK_KISI {
        let r = i + 1;
        ws.write(r, 0, format!("K{i:04}")).unwrap();
        ws.write(r, 1, format!("Kişi {i}")).unwrap();
        for j in 0..SEYREK_SAYISAL {
            let u = (karistir(&mut durum) >> 11) as f64 / (1u64 << 53) as f64;
            ws.write(r, (2 + j) as u16, (u * 1000.0).round() / 10.0)
                .unwrap();
        }
        for (j, s) in sutunlar.iter().enumerate() {
            ws.write(
                r,
                (2 + SEYREK_SAYISAL as usize + j) as u16,
                format!("D{:02}", s[i as usize]),
            )
            .unwrap();
        }
    }
    wb.save_to_buffer().unwrap()
}

/// Seyrek senaryo: `diger` açıksa 35 seyrek düzey her sütunda "Diğer"e birleştirilir.
fn seyrek_yapilandirma(diger: bool, p_a: AcceptanceProb, tohum: u64) -> AllocationConfig {
    let mut columns = Vec::new();
    let mut ekle = |header: String, tur: Tur, merges: Vec<LevelMerge>| {
        columns.push(ColumnSpec {
            index: columns.len() as u32,
            header,
            tur,
            dengelensin: tur != Tur::Kullanilamaz,
            esit_dagit: false,
            merges,
            ondalik_ayirici: Default::default(),
            apa_goster: true,
        });
    };
    ekle("Kimlik".into(), Tur::Kullanilamaz, vec![]);
    ekle("Ad".into(), Tur::Kullanilamaz, vec![]);
    for j in 0..SEYREK_SAYISAL {
        ekle(format!("Sayı {}", j + 1), Tur::Sayi, vec![]);
    }
    for j in 0..SEYREK_KATEGORIK {
        let merges = if diger {
            vec![LevelMerge {
                from: (SEYREK_SIK..SEYREK_DUZEY)
                    .map(|d| equiset_core::Duzey::Deger(format!("D{d:02}")))
                    .collect(),
                to: equiset_core::Duzey::Diger,
            }]
        } else {
            vec![]
        };
        ekle(format!("Kategori {}", j + 1), Tur::Secenek, merges);
    }
    AllocationConfig {
        input_name: "seyrek-1000.xlsx".into(),
        sheet: "Sheet1".into(),
        header_row: 1,
        kimlik_sutunu: Some(0),
        columns,
        n_t: 300,
        n_c: 300,
        group_labels: ("Deney".into(), "Kontrol".into()),
        p_a,
        alfa: Alfa::A05,
        missing: MissingMethod::MeanIndicator,
        seed: tohum,
        created_at_unix_ms: 0,
        dil: equiset_core::Dil::Tr,
    }
}

/// Bir α için bitiş işi (WASM `finish`teki gibi): sonuç dosyası ve üç APA biçimi.
fn alfa_bitisi(r: &AllocationResult) -> usize {
    let bayt = std::hint::black_box(equiset_core::io::sonuc::sonuc_yaz(r).expect("sonuc_yaz"));
    for b in [ApaBicimi::TrVirgul, ApaBicimi::TrNokta, ApaBicimi::En] {
        std::hint::black_box(apa_tablosu(r, b));
    }
    bayt.len()
}

/// Tasarım §6.1: tek dosyalı bitiş (yapılandırmanın α'sı) ile üç α'lı bitiş
/// (`alfa_ile` + sonuç dosyası + APA, her α için). Döner: (bir_s, uc_s).
fn uc_alfa_bitisi(tohum: u64) -> (f64, f64) {
    let mut a = Allocator::new(GIRDI, yapilandirma(false, AcceptanceProb::P05, tohum)).unwrap();
    assert!(a.step(u32::MAX).unwrap().accepted);
    let r = a.finish().unwrap();
    let t = Instant::now();
    assert!(alfa_bitisi(&r) > 0);
    let bir = saniye(t);
    let t = Instant::now();
    for alfa in Alfa::HEPSI {
        assert!(alfa_bitisi(&alfa_ile(&r, alfa)) > 0);
    }
    (bir, saniye(t))
}

/// Sıralayarak medyan ve en büyük değer.
fn medyan_en_kotu(mut v: Vec<f64>) -> (f64, f64) {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = v.len();
    let med = if n % 2 == 1 {
        v[n / 2]
    } else {
        (v[n / 2 - 1] + v[n / 2]) / 2.0
    };
    (med, v[n - 1])
}

fn main() {
    let yapilar = [("tabakasiz", false), ("il_tabakali", true)];
    let pler = [
        ("0.05", AcceptanceProb::P05),
        ("0.01", AcceptanceProb::P01),
        ("0.001", AcceptanceProb::P001),
    ];
    println!("# her koşu: yapi,p_a,tohum,new_s,cekim_s,cekim_sayisi,finish_s,sonuc_yaz_s,toplam_s");
    let mut ozet = Vec::new();
    for (yad, tab) in yapilar {
        for (pad, p) in pler {
            let mut k = Vec::new();
            for tohum in 1..=5u64 {
                let r = kos(tab, p, tohum);
                println!(
                    "{yad},{pad},{tohum},{:.4},{:.4},{},{:.4},{:.4},{:.4}",
                    r.yeni, r.cekim_sure, r.cekim, r.bitir, r.yaz, r.toplam
                );
                k.push(r);
            }
            ozet.push((yad, pad, k));
        }
    }
    // Seyrek kategorik: 5 değişken × 40 düzey (çoğu 1–3 kişide); "Diğer" kapalı / açık.
    let seyrek = seyrek_girdi();
    for (yad, diger) in [("seyrek_diger_kapali", false), ("seyrek_diger_acik", true)] {
        let duzey = if diger { SEYREK_SIK + 1 } else { SEYREK_DUZEY };
        let kdeg = SEYREK_KATEGORIK * (duzey - 1) + SEYREK_SAYISAL;
        for (pad, p) in [("0.05", AcceptanceProb::P05), ("0.01", AcceptanceProb::P01)] {
            let mut k = Vec::new();
            for tohum in 1..=5u64 {
                match kos_girdi(&seyrek, seyrek_yapilandirma(diger, p, tohum)) {
                    Ok(r) => {
                        println!(
                            "{yad},{pad},{tohum},{:.4},{:.4},{},{:.4},{:.4},{:.4}",
                            r.yeni, r.cekim_sure, r.cekim, r.bitir, r.yaz, r.toplam
                        );
                        k.push(r);
                    }
                    Err(e @ CoreError::DegiskenSayisiCokFazla { .. }) => {
                        println!("{yad},{pad},{tohum},sınır aşıldı (K = {kdeg}; {e:?})");
                        break;
                    }
                    Err(e) => panic!("beklenmeyen hata: {e:?}"),
                }
            }
            if k.len() == 5 {
                ozet.push((yad, pad, k));
            }
        }
    }
    // Üç α'lı bitiş (tasarım §6.1): 1.000 kişi × 15 değişken, tabakasız, p_a = 0,05.
    println!("# uc_alfa_bitisi: tohum,bir_alfa_s,uc_alfa_s,oran");
    let (mut bir_v, mut uc_v) = (Vec::new(), Vec::new());
    for tohum in 1..=5u64 {
        let (bir, uc) = uc_alfa_bitisi(tohum);
        println!("uc_alfa_bitisi,{tohum},{bir:.4},{uc:.4},{:.2}", uc / bir);
        bir_v.push(bir);
        uc_v.push(uc);
    }
    let (bm, bw) = medyan_en_kotu(bir_v);
    let (um, uw) = medyan_en_kotu(uc_v);
    println!(
        "uc_alfa_bitisi,ozet,bir_alfa_s medyan {bm:.4} en_kotu {bw:.4},uc_alfa_s medyan {um:.4} en_kotu {uw:.4}"
    );
    println!("# özet: yapi,p_a,alan,medyan,en_kotu");
    for (yad, pad, k) in &ozet {
        let alanlar: [(&str, Vec<f64>); 6] = [
            ("new_s", k.iter().map(|r| r.yeni).collect()),
            ("cekim_s", k.iter().map(|r| r.cekim_sure).collect()),
            ("cekim_sayisi", k.iter().map(|r| r.cekim as f64).collect()),
            ("finish_s", k.iter().map(|r| r.bitir).collect()),
            ("sonuc_yaz_s", k.iter().map(|r| r.yaz).collect()),
            ("toplam_s", k.iter().map(|r| r.toplam).collect()),
        ];
        for (ad, v) in alanlar {
            let (m, w) = medyan_en_kotu(v);
            println!("{yad},{pad},{ad},{m:.4},{w:.4}");
        }
    }
}
