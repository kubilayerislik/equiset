//! Analiz modu, Görev 7: grup özeti, Hedges' g ve analiz örneğinde denge (spec §4.2, §5.8, Ö10,
//! K6; sentetik veri).
//!
//! Tasarımlar `analiz_istatistik.rs`'teki gibi test içinde kurulur: sentetik girdi atanır, sonuç
//! dosyası yazılır ve `tasarim_kur` ile yeniden üretilir. Sonuç değerleri her tabakada gözlenen
//! gruba göre, persons sırasıyla verilir.

mod ortak;

use equiset_core::Role::{Id, Numeric, Stratum, Unused};
use equiset_core::analiz::{
    GrupOzeti, Kaynak, Ornek, SonucDegerleri, Tasarim, analiz_dosyasi_oku, analiz_ornegi,
    analiz_ornegi_dengesi, grup_ozetleri, hedges_g, tasarim_kur, tau,
};
use equiset_core::{
    AcceptanceProb, Alfa, AllocationConfig, Allocator, Dil, MissingMethod, Ozet, Role, SatirTuru,
    sonuc_yaz,
};
use ortak::{kimlik, sutunlar};
use rust_xlsxwriter::Workbook;

/// `etiketler[i]`: i. kişinin tabakası (`None`: tabakasız). `dengeli` ise X (i. kişide i'nin
/// karekökünün 3 katı, sentetik) dengelenen bir sayı sütunudur; değilse kullanılmaz ve ilk
/// çekim kabul edilir.
fn tasarim(etiketler: &[Option<&str>], n_t: u32, n_c: u32, dengeli: bool) -> Tasarim {
    let tabakali = etiketler.iter().any(|e| e.is_some());
    let mut basliklar = vec!["Kimlik", "X"];
    let mut roller: Vec<Role> = vec![Id, if dengeli { Numeric } else { Unused }];
    if tabakali {
        basliklar.push("Tabaka");
        roller.push(Stratum);
    }
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    ws.set_name("Veri").unwrap();
    for (c, h) in basliklar.iter().enumerate() {
        ws.write_string(0, c as u16, *h).unwrap();
    }
    for (i, e) in etiketler.iter().enumerate() {
        let r = i as u32 + 1;
        ws.write_string(r, 0, format!("K{:03}", i + 1)).unwrap();
        ws.write_number(r, 1, 3.0 * (i as f64).sqrt()).unwrap();
        if let Some(e) = e {
            ws.write_string(r, 2, *e).unwrap();
        }
    }
    let girdi = wb.save_to_buffer().unwrap();
    let adlar: Vec<String> = basliklar.iter().map(|s| s.to_string()).collect();
    let config = AllocationConfig {
        input_name: "ozet.xlsx".into(),
        sheet: "Veri".into(),
        header_row: 1,
        kimlik_sutunu: kimlik(&roller),
        columns: sutunlar(&adlar, &roller),
        n_t,
        n_c,
        group_labels: ("Deney".into(), "Kontrol".into()),
        p_a: AcceptanceProb::P05,
        alfa: Alfa::A05,
        missing: MissingMethod::ExcludeRows,
        seed: 20_261_220,
        created_at_unix_ms: 0,
        dil: Dil::Tr,
    };
    let mut a = Allocator::new(&girdi, config).unwrap();
    assert!(a.step(u32::MAX).unwrap().accepted);
    let xlsx = sonuc_yaz(&a.finish().unwrap()).unwrap();
    let d = analiz_dosyasi_oku(&xlsx).unwrap_or_else(|e| panic!("{e}"));
    tasarim_kur(&d).unwrap_or_else(|e| panic!("{e}"))
}

/// Etiketi verilen tabakanın plan dizini.
fn tabaka(t: &Tasarim, etiket: &str) -> usize {
    t.sonuc
        .plan
        .tabakalar
        .iter()
        .position(|tb| tb.etiket.goster(Dil::Tr) == etiket)
        .unwrap_or_else(|| panic!("tabaka yok: {etiket}"))
}

/// Bir tabakanın atananları persons sırasıyla, gözlenen atamaya göre (Deney, Kontrol).
fn gruplar(t: &Tasarim, s: usize) -> (Vec<u32>, Vec<u32>) {
    let mut uyeler = t.atanan[s].clone();
    uyeler.sort_unstable();
    uyeler
        .into_iter()
        .partition(|&p| t.gozlenen_deney[p as usize])
}

/// Bir tabakanın sonuçları: (plan dizini, Deney değerleri, Kontrol değerleri).
type TabakaSonucu<'a> = (usize, &'a [Option<f64>], &'a [Option<f64>]);

/// Tabaka başına sonuçlar, tabakanın o gruptaki kişilerine persons sırasıyla; sayfa satırı
/// sırasıyla döner.
fn sonuclar(t: &Tasarim, tabakalar: &[TabakaSonucu]) -> SonucDegerleri {
    let mut kisi_y: Vec<Option<f64>> = vec![None; t.gozlenen_deney.len()];
    for &(s, yt, yc) in tabakalar {
        let (d, k) = gruplar(t, s);
        assert_eq!(d.len(), yt.len(), "tabaka {s}: Deney sayısı");
        assert_eq!(k.len(), yc.len(), "tabaka {s}: Kontrol sayısı");
        for (p, y) in d.iter().zip(yt).chain(k.iter().zip(yc)) {
            kisi_y[*p as usize] = *y;
        }
    }
    let y = t
        .satir_kisi
        .iter()
        .map(|k| k.and_then(|k| kisi_y[k as usize]))
        .collect();
    SonucDegerleri {
        y,
        atanmayan_degerli: 0,
    }
}

const fn s(v: f64) -> Option<f64> {
    Some(v)
}

/// İki tabaka; A'da 6 kişi (3/3), B'de 8 kişi (4/4); iki grupta da bir kişinin sonucu yok.
/// Tabaka ağırlıklı ortalamaların farkı τ̂'dır (Σ_s w_s ȳ_T,s − Σ_s w_s ȳ_C,s = τ̂).
#[test]
fn ortalama_farki_tau() {
    let mut e = vec![Some("A"); 6];
    e.extend([Some("B"); 8]);
    let t = tasarim(&e, 7, 7, false);
    let (a, b) = (tabaka(&t, "A"), tabaka(&t, "B"));
    let y = sonuclar(
        &t,
        &[
            (a, &[s(10.3), s(11.7), s(9.1)], &[s(8.2), s(7.9), None]),
            (
                b,
                &[s(3.3), s(4.1), None, s(5.0)],
                &[s(2.2), s(2.9), s(3.1), s(1.4)],
            ),
        ],
    );
    let o = Ornek::kur(&t, &y);
    let deney = t.gozlenen_deney.clone();
    let r = tau(&o, &deney, Kaynak::Y).expect("tanımlı");
    assert!(r.dusen.is_empty());
    let (d, k) = grup_ozetleri(&o, &deney, &r);
    assert_eq!((d.n, k.n), (6, 6));
    // El hesabı: A (m = 6) ȳ_T = 31.1/3, ȳ_C = 16.1/2; B (m = 8) ȳ_T = 12.4/3, ȳ_C = 9.6/4.
    let beklenen_t = (6.0 * (31.1 / 3.0) + 8.0 * (12.4 / 3.0)) / 14.0;
    let beklenen_c = (6.0 * (16.1 / 2.0) + 8.0 * (9.6 / 4.0)) / 14.0;
    let (ot, oc) = (d.ortalama.unwrap(), k.ortalama.unwrap());
    assert!((ot - beklenen_t).abs() <= 1e-12 * beklenen_t.abs(), "{ot}");
    assert!((oc - beklenen_c).abs() <= 1e-12 * beklenen_c.abs(), "{oc}");
    let fark = ot - oc;
    assert!(
        (fark - r.deger).abs() <= 1e-12 * r.deger.abs(),
        "{fark} != {}",
        r.deger
    );
}

/// WWC E.1–E.4: n_i = 10, n_c = 12, SD_i = 2, SD_c = 3, b = 1.5.
/// df = 20; ω = 1 − 3/79 = 76/79; SD_p = √((9·4 + 11·9)/20) = √6.75 = 1.5·√3;
/// g = (76/79) · 1.5 / (1.5·√3) = 76 / (79·√3) = 0.5554255754229311.
#[test]
fn hedges_bilinen() {
    let d = GrupOzeti {
        n: 10,
        ortalama: Some(0.0),
        ss: Some(2.0),
    };
    let k = GrupOzeti {
        n: 12,
        ortalama: Some(0.0),
        ss: Some(3.0),
    };
    let g = hedges_g(1.5, &d, &k).expect("tanımlı");
    assert!((g - 0.555_425_575_422_931_1).abs() < 1e-15, "{g}");
    // İşaret b'nin işaretidir.
    let g_eksi = hedges_g(-1.5, &d, &k).expect("tanımlı");
    assert_eq!(g_eksi, -g);
}

/// Analize girenlerde Deney'de 2 kişi: Deney'in ortalaması ve standart sapması, g verilmez;
/// etki yine hesaplanır (τ = (5 + 6)/2 − (1 + 2 + 3 + 4)/4 = 5.5 − 2.5 = 3).
#[test]
fn kucuk_grup() {
    let t = tasarim(&[None; 8], 4, 4, false);
    let y = sonuclar(
        &t,
        &[(
            0,
            &[s(5.0), None, s(6.0), None],
            &[s(1.0), s(2.0), s(3.0), s(4.0)],
        )],
    );
    let o = Ornek::kur(&t, &y);
    let deney = t.gozlenen_deney.clone();
    let r = tau(&o, &deney, Kaynak::Y).expect("etki hesaplanır");
    assert_eq!(r.deger, 3.0);
    let (d, k) = grup_ozetleri(&o, &deney, &r);
    assert_eq!(
        d,
        GrupOzeti {
            n: 2,
            ortalama: None,
            ss: None
        }
    );
    assert_eq!(k.n, 4);
    assert_eq!(k.ortalama, Some(2.5));
    assert!(k.ss.is_some());
    assert_eq!(hedges_g(r.deger, &d, &k), None);
    // Kontrol küçük olduğunda da (sıra fark etmez).
    assert_eq!(hedges_g(r.deger, &k, &d), None);
}

/// Review Focus 4: bütün Y eşitse standart sapmalar tam 0, SD_p = 0 ve g verilmez (K6). Ölçek
/// 0,1 (ikili kesirde tam değil) ve 10¹² mertebesi.
#[test]
fn sabit_sonuc() {
    let t = tasarim(&[None; 8], 4, 4, false);
    let deney = t.gozlenen_deney.clone();
    for v in [0.1, 1.234_567_890_123e12] {
        let y = sonuclar(&t, &[(0, &[s(v); 4], &[s(v); 4])]);
        let o = Ornek::kur(&t, &y);
        let r = tau(&o, &deney, Kaynak::Y).expect("tanımlı");
        let (d, k) = grup_ozetleri(&o, &deney, &r);
        assert_eq!((d.ss, k.ss), (Some(0.0), Some(0.0)), "v = {v}");
        assert_eq!(hedges_g(r.deger, &d, &k), None, "v = {v}");
    }
    // Doğrudan: SD_p = 0 ise b sıfırdan farklı olsa da g yok.
    let sifir = GrupOzeti {
        n: 5,
        ortalama: Some(1.0),
        ss: Some(0.0),
    };
    assert_eq!(hedges_g(0.5, &sifir, &sifir), None);
}

/// A: 8 kişi (4/4); B: 4 kişi (2/2), B'de Deney'in hiç sonucu yok, tabaka düşer. B'de sonucu
/// olan Kontrol kişileri n'ye, ortalamaya ve analiz örneğine girmez.
#[test]
fn dusen_tabaka_disarida() {
    let mut e = vec![Some("A"); 8];
    e.extend([Some("B"); 4]);
    let t = tasarim(&e, 6, 6, false);
    let (a, b) = (tabaka(&t, "A"), tabaka(&t, "B"));
    let y = sonuclar(
        &t,
        &[
            (
                a,
                &[s(5.0), s(6.0), s(7.0), s(8.0)],
                &[s(1.0), s(2.0), s(3.0), s(4.0)],
            ),
            (b, &[None, None], &[s(100.0), s(200.0)]),
        ],
    );
    let o = Ornek::kur(&t, &y);
    let deney = t.gozlenen_deney.clone();
    let r = tau(&o, &deney, Kaynak::Y).expect("tanımlı");
    assert_eq!(r.dusen, vec![b as u32]);
    let (d, k) = grup_ozetleri(&o, &deney, &r);
    assert_eq!((d.n, k.n), (4, 4));
    assert_eq!(d.ortalama, Some(6.5));
    assert_eq!(k.ortalama, Some(2.5));
    // ss: {1, 2, 3, 4} → √(5/3).
    assert_eq!(k.ss, Some((5.0f64 / 3.0).sqrt()));

    let maske = analiz_ornegi(&o, &r);
    assert_eq!(maske.len(), t.gozlenen_deney.len());
    let (bd, bk) = gruplar(&t, b);
    for p in bd.iter().chain(&bk) {
        assert!(!maske[*p as usize], "B'deki kişi {p} analiz örneğinde");
    }
    let (ad, ak) = gruplar(&t, a);
    for p in ad.iter().chain(&ak) {
        assert!(maske[*p as usize], "A'daki kişi {p} analiz örneğinde değil");
    }
    assert_eq!(maske.iter().filter(|&&x| x).count(), 8);
}

/// Ayrılma yokken (herkesin sonucu var, tabaka düşmüyor) analiz örneğinin dengesi atamanın
/// dengesiyle aynıdır.
#[test]
fn denge_analiz_ornegi() {
    let mut e = vec![Some("A"); 8];
    e.extend([Some("B"); 8]);
    let t = tasarim(&e, 8, 8, true);
    let (a, b) = (tabaka(&t, "A"), tabaka(&t, "B"));
    let y = sonuclar(
        &t,
        &[
            (a, &[s(1.0), s(2.0), s(3.0), s(4.0)], &[s(5.0); 4]),
            (b, &[s(6.0), s(7.0), s(8.0), s(9.0)], &[s(0.5); 4]),
        ],
    );
    let o = Ornek::kur(&t, &y);
    let r = tau(&o, &t.gozlenen_deney, Kaynak::Y).expect("tanımlı");
    let maske = analiz_ornegi(&o, &r);
    assert_eq!(maske.iter().filter(|&&x| x).count(), 16);
    let rapor = analiz_ornegi_dengesi(&t, &maske).unwrap_or_else(|e| panic!("{e}"));
    let atama = &t.sonuc.rapor;
    assert_eq!(rapor.satirlar.len(), atama.satirlar.len());
    assert!(!rapor.satirlar.is_empty());
    for (x, z) in rapor.satirlar.iter().zip(&atama.satirlar) {
        assert_eq!(x.degisken, z.degisken);
        assert_eq!(x.duzey, z.duzey);
        assert_eq!(
            x.smd.map(f64::to_bits),
            z.smd.map(f64::to_bits),
            "{}",
            x.degisken
        );
    }
    assert_eq!((rapor.genel.n_t, rapor.genel.n_c), (8, 8));
}

/// Ö10: B tabakası düştüğünde B'de sonucu olan Kontrol kişileri analiz örneğinin dengesine
/// girmez: X'in n'leri yalnızca A'dakilerdir, tabaka satırında B düzeyinin sayısı iki grupta
/// da 0'dır.
#[test]
fn denge_dusen_tabaka_disarida() {
    let mut e = vec![Some("A"); 8];
    e.extend([Some("B"); 4]);
    let t = tasarim(&e, 6, 6, true);
    let (a, b) = (tabaka(&t, "A"), tabaka(&t, "B"));
    let y = sonuclar(
        &t,
        &[
            (
                a,
                &[s(5.0), s(6.0), s(7.0), s(8.0)],
                &[s(1.0), s(2.0), s(3.0), s(4.0)],
            ),
            (b, &[None, None], &[s(100.0), s(200.0)]),
        ],
    );
    let o = Ornek::kur(&t, &y);
    let r = tau(&o, &t.gozlenen_deney, Kaynak::Y).expect("tanımlı");
    assert_eq!(r.dusen, vec![b as u32]);
    let maske = analiz_ornegi(&o, &r);
    let rapor = analiz_ornegi_dengesi(&t, &maske).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!((rapor.genel.n_t, rapor.genel.n_c), (4, 4));
    let x = rapor
        .satirlar
        .iter()
        .find(|s| s.degisken == "X" && s.tur == SatirTuru::Sayisal)
        .expect("X satırı");
    for g in [&x.deney, &x.kontrol] {
        assert!(matches!(g, Ozet::Sayisal { n: 4, .. }), "{g:?}");
    }
    let tb = rapor
        .satirlar
        .iter()
        .find(|s| s.degisken == "Tabaka" && s.duzey.as_ref().is_some_and(|d| *d == "B"))
        .expect("Tabaka = B satırı");
    for g in [&tb.deney, &tb.kontrol] {
        assert!(matches!(g, Ozet::Oran { sayi: 0, .. }), "{g:?}");
    }
    // Atamanın kendi dengesi değişmez.
    assert_eq!((t.sonuc.rapor.genel.n_t, t.sonuc.rapor.genel.n_c), (6, 6));
}
