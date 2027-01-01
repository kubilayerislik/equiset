//! Ulaşılamayan eşik ön denetimi (`esik::esik_denetle`, v0.4.0) analizin yeniden üretim yolunda
//! (Görev 20, proje sahibi 1 Ocak 2027): M'si kabul eşiği a'ya çok yakın kabul edilmiş bir
//! atamanın sonuç dosyası analizde yeniden üretilirken denetim tetiklenmez.
//!
//! Tasarım (sentetik): N = 122, tabakasız, 59 deney / 62 kontrol / 1 atanmayan, tek bilgi
//! "Durum" (43 kişide "Evet"): tek 0/1 gösterge, K = r = 1. Her atamada M = d² / V_jj; en küçük
//! M sınırdır (d_min² / V_jj). pₐ = 0,01'de sınır a'nın 4,7·10⁻⁶ göreli altındadır (N ≤ 240
//! taramasında a'ya en yakın sınır). Bu tasarımda kabul edilen her atamanın M'si sınıra eşittir,
//! yani a'nın 4,7·10⁻⁶ göreli altında.

mod ortak;

use equiset_core::analiz::{analiz_dosyasi_oku, tasarim_kur};
use equiset_core::esik::d_min_tabakasiz;
use equiset_core::{
    AcceptanceProb, Alfa, AllocationConfig, Allocator, Dil, MissingMethod, Role, sonuc_yaz,
};
use ortak::{kimlik, sutunlar};
use rust_xlsxwriter::Workbook;

const N: u32 = 122;
const N_T: u32 = 59;
const N_C: u32 = 62;
const EVET: u32 = 43;

fn girdi() -> Vec<u8> {
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    ws.set_name("Veri").unwrap();
    ws.write_string(0, 0, "Kimlik").unwrap();
    ws.write_string(0, 1, "Durum").unwrap();
    let mut evet = 0;
    for i in 0..N {
        let r = i + 1;
        ws.write_string(r, 0, format!("K{:03}", i + 1)).unwrap();
        // 7 ile 122 aralarında asal: tam 43 kişi "Evet".
        let e = (i * 7) % N < EVET;
        evet += u32::from(e);
        ws.write_string(r, 1, if e { "Evet" } else { "Hayır" })
            .unwrap();
    }
    assert_eq!(evet, EVET);
    wb.save_to_buffer().unwrap()
}

fn yapilandirma(p_a: AcceptanceProb) -> AllocationConfig {
    let roller = [Role::Id, Role::Categorical];
    let adlar: Vec<String> = ["Kimlik", "Durum"].iter().map(|s| s.to_string()).collect();
    AllocationConfig {
        input_name: "esik.xlsx".into(),
        sheet: "Veri".into(),
        header_row: 1,
        kimlik_sutunu: kimlik(&roller),
        columns: sutunlar(&adlar, &roller),
        n_t: N_T,
        n_c: N_C,
        group_labels: ("Deney".into(), "Kontrol".into()),
        p_a,
        alfa: Alfa::A05,
        missing: MissingMethod::ExcludeRows,
        seed: 20_270_101,
        created_at_unix_ms: 0,
        dil: Dil::Tr,
    }
}

/// Tabakasız sınır d_min² / V_jj; V_jj = (1/n₁ + 1/n₂) · k(N − k) / (N(N − 1)) (spec §5.2).
fn sinir() -> f64 {
    let (n1, n2, n, k) = (
        f64::from(N_T),
        f64::from(N_C),
        f64::from(N),
        f64::from(EVET),
    );
    let v = (1.0 / n1 + 1.0 / n2) * k * (n - k) / (n * (n - 1.0));
    let d = d_min_tabakasiz(N_T, N_C, N, EVET);
    d * d / v
}

#[test]
fn esige_cok_yakin_kabul_analizde_yeniden_uretilir() {
    let b = girdi();
    let s = sinir();

    // Denetim bu veride etkindir: pₐ = 0,001'de (a daha küçük) aynı sınırla reddeder.
    let e = Allocator::new(&b, yapilandirma(AcceptanceProb::P001))
        .err()
        .expect("pₐ = 0,001'de reddedilmeliydi");
    assert_eq!(e.kod(), "ESIK_ULASILAMAZ", "{e:?}");
    let reddedilen = e.alanlar().sinir.unwrap();
    assert!(
        (reddedilen - s).abs() <= 1e-12 * s,
        "denetimin sınırı {reddedilen}, beklenen {s}"
    );

    // pₐ = 0,01: sınır a'nın hemen altında; denetim reddetmez, atama kabul edilir.
    let mut al = Allocator::new(&b, yapilandirma(AcceptanceProb::P01)).expect("reddedilmemeliydi");
    let a = al.kriter().a.unwrap();
    assert_eq!(al.kriter().r, 1);
    let bosluk = 1.0 - s / a;
    assert!(bosluk > 0.0 && bosluk < 1e-5, "1 − sınır/a = {bosluk}");
    assert!(al.step(u32::MAX).unwrap().accepted);
    let sonuc = al.finish().unwrap();
    let m = sonuc.atama.m;
    println!(
        "a = {a:e}, sınır = {s:e}, M = {m:e}, 1 − M/a = {:e}, çekim = {}",
        1.0 - m / a,
        sonuc.atama.cekim
    );
    assert!(m <= a, "M {m} > a {a}");
    assert!((m - s).abs() <= 1e-9 * s, "M {m} ≠ sınır {s}");

    // Analizin yeniden üretimi (`tasarim_kur` → `Allocator::sayfadan_surumle` → `esik_denetle`):
    // denetim tetiklenmez; aynı çekimde aynı M bit düzeyinde.
    let xlsx = sonuc_yaz(&sonuc).unwrap();
    let d = analiz_dosyasi_oku(&xlsx).unwrap_or_else(|e| panic!("{e}"));
    let t = tasarim_kur(&d).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(t.sonuc.atama.cekim, sonuc.atama.cekim);
    assert_eq!(t.sonuc.atama.m.to_bits(), m.to_bits());
    assert_eq!(t.sonuc.atama.gruplar, sonuc.atama.gruplar);
}
