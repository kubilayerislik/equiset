//! Kapalı (dengelenmeyen) bilgilerin özetleri, okuma sorunları ve veri özetleri (sentetik veri,
//! bellekte kurulan çalışma kitapları).

use equiset_core::apa::{ApaBicimi, apa_tablosu};
use equiset_core::{
    AcceptanceProb, Alfa, AllocationConfig, AllocationResult, Allocator, ColumnSpec, Grup,
    MissingMethod, OndalikAyirici, Ozet, RaporSatiri, SatirTuru, TestTuru, Tur, Uyari,
    analyze_sheet, denge_raporu, parametreler_oku, parse_sheet, sonuc_yaz, veri_ozetleri,
};
use rust_xlsxwriter::Workbook;

/// Hücre: sayı, metin ya da boş.
#[derive(Clone)]
enum H {
    S(f64),
    M(&'static str),
    B,
}

/// Sayfa `S`: ilk sütun `Kimlik` (1..n), ardından verilen sütunlar.
fn dosya(sutunlar: &[(&str, Vec<H>)]) -> Vec<u8> {
    let n = sutunlar[0].1.len();
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet().set_name("S").unwrap();
    ws.write_string(0, 0, "Kimlik").unwrap();
    for i in 0..n {
        ws.write_number(i as u32 + 1, 0, (i + 1) as f64).unwrap();
    }
    for (j, (ad, hucreler)) in sutunlar.iter().enumerate() {
        let c = j as u16 + 1;
        ws.write_string(0, c, *ad).unwrap();
        assert_eq!(hucreler.len(), n);
        for (i, h) in hucreler.iter().enumerate() {
            let r = i as u32 + 1;
            match h {
                H::S(x) => {
                    ws.write_number(r, c, *x).unwrap();
                }
                H::M(t) => {
                    ws.write_string(r, c, *t).unwrap();
                }
                H::B => {}
            }
        }
    }
    wb.save_to_buffer().unwrap()
}

fn sp(index: u32, header: &str, tur: Tur, dengelensin: bool) -> ColumnSpec {
    ColumnSpec {
        index,
        header: header.into(),
        tur,
        dengelensin,
        esit_dagit: false,
        merges: vec![],
        ondalik_ayirici: OndalikAyirici::Otomatik,
        apa_goster: true,
    }
}

/// Kimlik sütunu (`index` 0, kullanılamaz, `kimlik_sutunu`) ve verilen sütun türleri.
fn yapilandirma(
    sutunlar: &[(&str, Tur, bool)],
    n_t: u32,
    n_c: u32,
    missing: MissingMethod,
) -> AllocationConfig {
    let mut columns = vec![sp(0, "Kimlik", Tur::Kullanilamaz, false)];
    for (j, (ad, tur, acik)) in sutunlar.iter().enumerate() {
        columns.push(sp(j as u32 + 1, ad, *tur, *acik));
    }
    AllocationConfig {
        input_name: "t.xlsx".into(),
        sheet: "S".into(),
        header_row: 1,
        kimlik_sutunu: Some(0),
        columns,
        n_t,
        n_c,
        group_labels: ("Deney".into(), "Kontrol".into()),
        p_a: AcceptanceProb::P05,
        alfa: Alfa::A05,
        missing,
        seed: 20_261_217,
        created_at_unix_ms: 0,
        dil: equiset_core::Dil::Tr,
    }
}

fn calistir(bayt: &[u8], c: AllocationConfig) -> AllocationResult {
    let mut a = Allocator::new(bayt, c).expect("atayıcı kurulmalı");
    assert!(a.step(u32::MAX).unwrap().accepted);
    a.finish().expect("atama tamamlanmalı")
}

fn yas(n: usize) -> Vec<H> {
    (0..n)
        .map(|i| H::S(20.0 + ((i * 7919) % 31) as f64))
        .collect()
}

/// Kapalı sayı: `bosluk(i)` doğruysa boş.
fn boy(n: usize, bosluk: impl Fn(usize) -> bool) -> Vec<H> {
    (0..n)
        .map(|i| {
            if bosluk(i) {
                H::B
            } else {
                H::S(150.0 + ((i * 104_729) % 41) as f64 + 0.5)
            }
        })
        .collect()
}

/// Kapalı seçenek: A/B/C döngüsü, `bosluk(i)` doğruysa boş.
fn bolge(n: usize, bosluk: impl Fn(usize) -> bool) -> Vec<H> {
    (0..n)
        .map(|i| {
            if bosluk(i) {
                H::B
            } else {
                H::M(["Kuzey", "Güney", "Doğu"][(i * 13) % 3])
            }
        })
        .collect()
}

fn kapali<'a>(r: &'a AllocationResult, ad: &str) -> Vec<&'a RaporSatiri> {
    r.kapali_satirlar
        .iter()
        .filter(|s| s.degisken == ad)
        .collect()
}

fn kodlar(r: &AllocationResult) -> Vec<&'static str> {
    r.uyarilar.iter().map(Uyari::kod).collect()
}

/// Kişi dizini (`persons` sırası) → grup ve sayfa satırı.
fn gruplu_satirlar(r: &AllocationResult) -> Vec<(Grup, usize)> {
    r.atama
        .gruplar
        .iter()
        .zip(&r.kodlama.persons)
        .map(|(g, p)| (*g, *p as usize))
        .collect()
}

fn oran(o: &Ozet) -> (u32, u32) {
    match o {
        Ozet::Oran { n, sayi, .. } => (*n, *sayi),
        _ => panic!("oran bekleniyordu"),
    }
}

fn sayisal(o: &Ozet) -> (u32, Option<f64>, Option<f64>) {
    match o {
        Ozet::Sayisal { n, ortalama, ss } => (*n, *ortalama, *ss),
        _ => panic!("sayısal bekleniyordu"),
    }
}

#[test]
fn kapali_sayi_bosluklu_gosterge_satiri_var() {
    let n = 40;
    let bayt = dosya(&[("Yas", yas(n)), ("Boy", boy(n, |i| i % 7 == 3))]);
    for yontem in [MissingMethod::MeanIndicator, MissingMethod::ExcludeRows] {
        let r = calistir(
            &bayt,
            yapilandirma(
                &[("Yas", Tur::Sayi, true), ("Boy", Tur::Sayi, false)],
                15,
                15,
                yontem,
            ),
        );
        let s = kapali(&r, "Boy");
        assert_eq!(s.len(), 2, "{yontem:?}: {s:?}");
        assert_eq!(s[0].tur, SatirTuru::Sayisal);
        assert_eq!(s[0].degisken, "Boy");
        assert_eq!(s[1].tur, SatirTuru::Gosterge);
        assert_eq!(s[1].degisken, "Boy");
        assert_eq!(s[1].gorunen_ad(equiset_core::Dil::Tr), "Eksik: Boy");
        // Sayılar gruptaki gözlenen değerlerden; eksikler ayrı sayılır.
        let (mut et, mut ec, mut vt) = (0u32, 0u32, Vec::new());
        for (g, p) in gruplu_satirlar(&r) {
            let bos = p % 7 == 3;
            match (g, bos) {
                (Grup::Deney, true) => et += 1,
                (Grup::Kontrol, true) => ec += 1,
                (Grup::Deney, false) => vt.push(150.0 + ((p * 104_729) % 41) as f64 + 0.5),
                _ => {}
            }
        }
        assert_eq!((s[0].eksik_t, s[0].eksik_c), (et, ec));
        let (nt, ort, _) = sayisal(&s[0].deney);
        assert_eq!(nt as usize, vt.len());
        let beklenen = vt.iter().sum::<f64>() / vt.len() as f64;
        assert!((ort.unwrap() - beklenen).abs() < 1e-9);
        assert_eq!(s[0].test.as_ref().unwrap().tur, TestTuru::WelchT);
        // Gösterge: yüzde paydası gruptaki herkes.
        assert_eq!(oran(&s[1].deney), (15, et));
        assert_eq!(oran(&s[1].kontrol), (15, ec));
        assert!(s[1].test.is_some());
        // Kapalı bilgi denge raporuna girmez.
        assert!(r.rapor.satirlar.iter().all(|x| !x.degisken.contains("Boy")));
    }
}

#[test]
fn kapali_sayi_bosluksuz_gosterge_satiri_yok() {
    let n = 40;
    let bayt = dosya(&[("Yas", yas(n)), ("Boy", boy(n, |_| false))]);
    let r = calistir(
        &bayt,
        yapilandirma(
            &[("Yas", Tur::Sayi, true), ("Boy", Tur::Sayi, false)],
            15,
            15,
            MissingMethod::MeanIndicator,
        ),
    );
    let s = kapali(&r, "Boy");
    assert_eq!(s.len(), 1, "{s:?}");
    assert_eq!(s[0].tur, SatirTuru::Sayisal);
    assert_eq!((s[0].eksik_t, s[0].eksik_c), (0, 0));
}

#[test]
fn kapali_secenek_eksik_duzey_en_sonda_ve_teste_dahil() {
    let n = 200;
    let bos = |i: usize| i % 10 == 4;
    let bayt = dosya(&[("Yas", yas(n)), ("Bolge", bolge(n, bos))]);
    for yontem in [MissingMethod::MeanIndicator, MissingMethod::ExcludeRows] {
        let r = calistir(
            &bayt,
            yapilandirma(
                &[("Yas", Tur::Sayi, true), ("Bolge", Tur::Secenek, false)],
                100,
                100,
                yontem,
            ),
        );
        assert!(r.kodlama.excluded.is_empty(), "{yontem:?}");
        let s = kapali(&r, "Bolge");
        assert_eq!(s.len(), 4, "{yontem:?}: {s:?}");
        assert!(s.iter().all(|x| x.tur == SatirTuru::Duzey));
        assert_eq!(s[3].duzey, Some(equiset_core::Duzey::Eksik));
        // Yüzde paydası gruptaki herkes (eksikler dahil); sayılar toplamı grup büyüklüğü.
        let mut tf = Vec::new();
        let mut cf = Vec::new();
        for x in &s {
            let (nt, st) = oran(&x.deney);
            let (nc, sc) = oran(&x.kontrol);
            assert_eq!((nt, nc), (100, 100));
            tf.push(f64::from(st));
            cf.push(f64::from(sc));
        }
        assert_eq!(tf.iter().sum::<f64>(), 100.0);
        assert_eq!(cf.iter().sum::<f64>(), 100.0);
        let beklenen_eksik_t = gruplu_satirlar(&r)
            .iter()
            .filter(|(g, p)| *g == Grup::Deney && bos(*p))
            .count();
        assert_eq!(tf[3] as usize, beklenen_eksik_t);
        // Ki-kare: L = 4 ("Eksik" dahil), df = 3, X² elle.
        let t = s[0].test.as_ref().expect("ilk düzey satırında test");
        assert!(s[1..].iter().all(|x| x.test.is_none()));
        assert_eq!(t.tur, TestTuru::KiKare);
        assert_eq!(t.df, Some(3.0));
        let mut x2 = 0.0;
        for l in 0..4 {
            let toplam = tf[l] + cf[l];
            let (bt, bc) = (toplam / 2.0, toplam / 2.0);
            let (dt, dc) = (tf[l] - bt, cf[l] - bc);
            x2 += dt * dt / bt + dc * dc / bc;
        }
        assert!((t.istatistik.unwrap() - x2).abs() < 1e-9);
    }
}

#[test]
fn disarida_birakmada_kapali_bosluk_kisiyi_cikarmaz() {
    let n = 40;
    let mut y = yas(n);
    y[5] = H::B;
    y[17] = H::B;
    let bayt = dosya(&[("Yas", y), ("Boy", boy(n, |i| i % 4 == 1))]);
    let kapali_ile = calistir(
        &bayt,
        yapilandirma(
            &[("Yas", Tur::Sayi, true), ("Boy", Tur::Sayi, false)],
            15,
            15,
            MissingMethod::ExcludeRows,
        ),
    );
    let kullanilamaz = calistir(
        &bayt,
        yapilandirma(
            &[("Yas", Tur::Sayi, true), ("Boy", Tur::Kullanilamaz, false)],
            15,
            15,
            MissingMethod::ExcludeRows,
        ),
    );
    assert_eq!(kapali_ile.kodlama.excluded, vec![5, 17]);
    assert_eq!(kapali_ile.kodlama.excluded, kullanilamaz.kodlama.excluded);
    assert!(
        kapali_ile
            .uyarilar
            .contains(&Uyari::EksikNedeniyleDisarida { sayi: 2 })
    );
    // Kapalı sütunda eksik kalır; gösterge satırı vardır.
    assert_eq!(kapali(&kapali_ile, "Boy").len(), 2);
}

#[test]
fn kapali_bilgi_atamayi_degistirmez() {
    let n = 60;
    let bayt = dosya(&[
        ("Bolge", bolge(n, |i| i % 9 == 2)),
        ("Yas", yas(n)),
        ("Boy", boy(n, |i| i % 6 == 0)),
    ]);
    for yontem in [MissingMethod::MeanIndicator, MissingMethod::ExcludeRows] {
        let a = calistir(
            &bayt,
            yapilandirma(
                &[
                    ("Bolge", Tur::Secenek, false),
                    ("Yas", Tur::Sayi, true),
                    ("Boy", Tur::Sayi, false),
                ],
                20,
                20,
                yontem,
            ),
        );
        let b = calistir(
            &bayt,
            yapilandirma(
                &[
                    ("Bolge", Tur::Kullanilamaz, false),
                    ("Yas", Tur::Sayi, true),
                    ("Boy", Tur::Kullanilamaz, false),
                ],
                20,
                20,
                yontem,
            ),
        );
        assert_eq!(a.atama.gruplar, b.atama.gruplar);
        assert_eq!(a.atama.cekim, b.atama.cekim);
        assert_eq!(a.atama.m.to_bits(), b.atama.m.to_bits());
        assert_eq!(a.kriter.a.map(f64::to_bits), b.kriter.a.map(f64::to_bits));
        assert_eq!(a.rapor, b.rapor);
        assert_eq!(a.kapali_satirlar.len(), 4 + 2);
        assert!(b.kapali_satirlar.is_empty());
    }
}

/// Seyrek altı düzey (20 kişide 6/4/4/3/2/1): 10 + 10 kişide beklenen sayılar < 5, test
/// permütasyona düşer. Herkes atanır.
fn seyrek(kayma: usize) -> Vec<H> {
    const D: [&str; 20] = [
        "A", "B", "C", "D", "E", "A", "B", "C", "D", "A", "B", "C", "A", "D", "E", "A", "B", "C",
        "A", "F",
    ];
    (0..20).map(|i| H::M(D[(i + kayma) % 20])).collect()
}

#[test]
fn dengelenen_p_degerleri_kapali_eklenince_ayni() {
    // Kapalı seyrek sütun, dengelenen seyrek sütundan önce: dosya sırasıyla çekseydi dengelenenin
    // p'si değişirdi.
    // Çok sayıda dengelenen sayı: seyrek sütunun dengesi en iyi hâlinde kalmaz (p < 1).
    const SAYILAR: [&str; 8] = ["S1", "S2", "S3", "S4", "S5", "S6", "S7", "S8"];
    const CARPAN: [usize; 8] = [7, 11, 13, 17, 19, 23, 29, 31];
    let mut sutunlar = vec![("KapaliSeyrek", seyrek(1)), ("Seyrek", seyrek(0))];
    for (ad, c) in SAYILAR.iter().zip(CARPAN) {
        sutunlar.push((
            *ad,
            (0..20).map(|i| H::S(((i * i * c) % 37) as f64)).collect(),
        ));
    }
    let bayt = dosya(&sutunlar);
    let kur = |kapali_tur: Tur| {
        let mut turler = vec![
            ("KapaliSeyrek", kapali_tur, false),
            ("Seyrek", Tur::Secenek, true),
        ];
        turler.extend(SAYILAR.iter().map(|ad| (*ad, Tur::Sayi, true)));
        calistir(
            &bayt,
            yapilandirma(&turler, 10, 10, MissingMethod::MeanIndicator),
        )
    };
    let once = kur(Tur::Kullanilamaz);
    let sonra = kur(Tur::Secenek);
    assert_eq!(once.atama.gruplar, sonra.atama.gruplar);
    assert_eq!(once.rapor.satirlar, sonra.rapor.satirlar);
    let bitler = |r: &AllocationResult| -> Vec<Option<u64>> {
        r.rapor
            .satirlar
            .iter()
            .map(|s| s.test.as_ref().and_then(|t| t.p).map(f64::to_bits))
            .collect()
    };
    assert_eq!(bitler(&once), bitler(&sonra));
    let dengelenen = sonra
        .rapor
        .satirlar
        .iter()
        .find(|s| s.degisken == "Seyrek")
        .unwrap();
    let t = dengelenen.test.as_ref().unwrap();
    assert_eq!(t.tur, TestTuru::Permutasyon);
    // p = 1 her akışta aynı olurdu; testin akış sırasına duyarlı olması için p < 1.
    assert!(t.p.unwrap() < 1.0, "{t:?}");
    let k = kapali(&sonra, "KapaliSeyrek");
    assert_eq!(k.len(), 6);
    assert_eq!(k[0].test.as_ref().unwrap().tur, TestTuru::Permutasyon);
    // Herkese açık `denge_raporu` aynı (yalnızca dengelenen) satırları verir.
    assert_eq!(denge_raporu(&sonra).unwrap().satirlar, sonra.rapor.satirlar);
}

fn bozuk_not(n: usize, ozel: &[(usize, &'static str)]) -> Vec<H> {
    let mut v: Vec<H> = (0..n).map(|i| H::S(1.0 + (i % 5) as f64)).collect();
    for (i, t) in ozel {
        v[*i] = H::M(t);
    }
    v
}

#[test]
fn kapali_sutunda_bozuk_hucreler_atamayi_durdurmaz() {
    let n = 30;
    let karisik = [(2, "abc"), (5, "12.500"), (8, "1.234,5"), (11, "3.5")];
    let bayt = dosya(&[("Yas", yas(n)), ("Not", bozuk_not(n, &karisik))]);
    let c = yapilandirma(
        &[("Yas", Tur::Sayi, true), ("Not", Tur::Sayi, false)],
        10,
        10,
        MissingMethod::MeanIndicator,
    );
    let r = calistir(&bayt, c);
    let k = kodlar(&r);
    assert!(
        k.contains(&"SAYI_OLMAYAN_DEGER") || k.contains(&"KAPALI_SUTUN_ATLANDI"),
        "{k:?}"
    );
    // Çelişkili ayırıcı: sütun atlanır, kapalı satırlarda yoktur.
    assert!(r.uyarilar.contains(&Uyari::KapaliSutunAtlandi {
        sutun: "Not".into()
    }));
    assert!(kapali(&r, "Not").is_empty());

    // Belirsiz ayırıcı da atlanır.
    let bayt = dosya(&[
        ("Yas", yas(n)),
        ("Not", bozuk_not(n, &[(2, "abc"), (5, "12.500")])),
    ]);
    let r = calistir(
        &bayt,
        yapilandirma(
            &[("Yas", Tur::Sayi, true), ("Not", Tur::Sayi, false)],
            10,
            10,
            MissingMethod::MeanIndicator,
        ),
    );
    assert!(r.uyarilar.contains(&Uyari::KapaliSutunAtlandi {
        sutun: "Not".into()
    }));
    assert!(kapali(&r, "Not").is_empty());

    // Ayırıcı sorunu yoksa sayı olmayan hücre eksik sayılır ve uyarılır.
    let bayt = dosya(&[("Yas", yas(n)), ("Not", bozuk_not(n, &[(2, "abc")]))]);
    let r = calistir(
        &bayt,
        yapilandirma(
            &[("Yas", Tur::Sayi, true), ("Not", Tur::Sayi, false)],
            10,
            10,
            MissingMethod::MeanIndicator,
        ),
    );
    assert!(r.uyarilar.contains(&Uyari::SayiOlmayanDeger {
        sutun: "Not".into(),
        satirlar: vec![4]
    }));
    let s = kapali(&r, "Not");
    assert_eq!(
        s.len(),
        2,
        "eksik sayılan hücre gösterge satırı açar: {s:?}"
    );
}

#[test]
fn kapali_belirsiz_ondalik_secilince_tabloya_girer() {
    let n = 30;
    let bayt = dosya(&[("Yas", yas(n)), ("Not", bozuk_not(n, &[(5, "12.500")]))]);
    let mut c = yapilandirma(
        &[("Yas", Tur::Sayi, true), ("Not", Tur::Sayi, false)],
        10,
        10,
        MissingMethod::MeanIndicator,
    );
    c.columns[2].ondalik_ayirici = OndalikAyirici::Virgul;
    let r = calistir(&bayt, c);
    assert!(!kodlar(&r).contains(&"KAPALI_SUTUN_ATLANDI"));
    let s = kapali(&r, "Not");
    assert_eq!(s.len(), 1, "{s:?}");
    assert_eq!(s[0].tur, SatirTuru::Sayisal);
    assert!(r.veri_ozetleri.sutunlar.iter().any(|o| o.baslik == "Not"));

    // Çelişkide seçilen ayırıcıya uymayan hücre sayı olmayan değer sayılır.
    let karisik = [(5, "12.500"), (8, "1.234,5"), (11, "3.5")];
    let bayt = dosya(&[("Yas", yas(n)), ("Not", bozuk_not(n, &karisik))]);
    let mut c = yapilandirma(
        &[("Yas", Tur::Sayi, true), ("Not", Tur::Sayi, false)],
        10,
        10,
        MissingMethod::MeanIndicator,
    );
    c.columns[2].ondalik_ayirici = OndalikAyirici::Virgul;
    let r = calistir(&bayt, c);
    assert!(!kodlar(&r).contains(&"KAPALI_SUTUN_ATLANDI"));
    assert!(r.uyarilar.contains(&Uyari::SayiOlmayanDeger {
        sutun: "Not".into(),
        satirlar: vec![13]
    }));
    assert_eq!(kapali(&r, "Not").len(), 2);
}

#[test]
fn kapali_secenek_tek_dolu_duzey_ve_bosluk_tabloda() {
    let n = 30;
    let bosluklar: [fn(usize) -> bool; 2] = [|i| i % 3 == 0, |i| i != 7];
    for bos in bosluklar {
        let cevap: Vec<H> = (0..n)
            .map(|i| if bos(i) { H::B } else { H::M("Evet") })
            .collect();
        let bayt = dosya(&[("Yas", yas(n)), ("Cevap", cevap)]);
        let r = calistir(
            &bayt,
            // Herkes atanır: iki düzey de atananlarda var, test tanımlı.
            yapilandirma(
                &[("Yas", Tur::Sayi, true), ("Cevap", Tur::Secenek, false)],
                15,
                15,
                MissingMethod::MeanIndicator,
            ),
        );
        let s = kapali(&r, "Cevap");
        assert_eq!(s.len(), 2, "{s:?}");
        assert_eq!(s[0].duzey, Some("Evet".into()));
        assert_eq!(s[1].duzey, Some(equiset_core::Duzey::Eksik));
        let p = s[0].test.as_ref().and_then(|t| t.p).expect("test tanımlı");
        assert!((0.0..=1.0).contains(&p));
    }
}

#[test]
fn kapali_secenek_atananlarda_tek_duzey_p_tanimsiz() {
    // Tek "Evet" 8. satırda; o satırda dengelenen Yas boş, `ExcludeRows` onu dışarıda bırakır.
    // Atananların hepsi "Eksik" düzeyinde: test tanımsız (None, tabloda "—"), panik yok.
    let n = 30;
    let mut y = yas(n);
    y[7] = H::B;
    let cevap: Vec<H> = (0..n)
        .map(|i| if i == 7 { H::M("Evet") } else { H::B })
        .collect();
    let bayt = dosya(&[("Yas", y), ("Cevap", cevap)]);
    let r = calistir(
        &bayt,
        yapilandirma(
            &[("Yas", Tur::Sayi, true), ("Cevap", Tur::Secenek, false)],
            14,
            15,
            MissingMethod::ExcludeRows,
        ),
    );
    assert_eq!(r.kodlama.excluded, vec![7]);
    let s = kapali(&r, "Cevap");
    assert_eq!(s.len(), 1, "{s:?}");
    assert_eq!(s[0].duzey, Some(equiset_core::Duzey::Eksik));
    assert_eq!(oran(&s[0].deney), (14, 14));
    assert_eq!(oran(&s[0].kontrol), (15, 15));
    assert!(s[0].test.is_none(), "{:?}", s[0].test);
}

#[test]
fn tamami_bos_sutun_kullanilamaz_tabloda_yok() {
    let n = 30;
    let bayt = dosya(&[("Yas", yas(n)), ("Bos", vec![H::B; n])]);
    let sema = analyze_sheet(&bayt, "S", 1).unwrap();
    let bos = sema.columns.iter().find(|c| c.header == "Bos").unwrap();
    assert_eq!(bos.tur, Tur::Kullanilamaz);
    let r = calistir(
        &bayt,
        yapilandirma(
            &[("Yas", Tur::Sayi, true), ("Bos", bos.tur, false)],
            10,
            10,
            MissingMethod::MeanIndicator,
        ),
    );
    assert!(kapali(&r, "Bos").is_empty());
    assert!(r.kapali_satirlar.is_empty());
}

#[test]
fn veri_ozetleri_kapali_sutunlari_kapsar() {
    let n = 30;
    let bayt = dosya(&[
        ("Bolge", bolge(n, |i| i % 5 == 0)),
        ("Yas", yas(n)),
        ("Tarih", (0..n).map(|i| H::S(45_000.0 + i as f64)).collect()),
        ("Boy", boy(n, |_| false)),
        ("Atlanan", bozuk_not(n, &[(5, "12.500")])),
    ]);
    let c = yapilandirma(
        &[
            ("Bolge", Tur::Secenek, false),
            ("Yas", Tur::Sayi, true),
            ("Tarih", Tur::Kullanilamaz, false),
            ("Boy", Tur::Sayi, false),
            ("Atlanan", Tur::Sayi, false),
        ],
        10,
        10,
        MissingMethod::MeanIndicator,
    );
    let sayfa = parse_sheet(&bayt, "S", 1).unwrap();
    let dogrudan = veri_ozetleri(&sayfa, &c).expect("kapalı belirsiz sütun hata vermemeli");
    let r = calistir(&bayt, c);
    assert_eq!(r.veri_ozetleri, dogrudan);
    let basliklar: Vec<&str> = r
        .veri_ozetleri
        .sutunlar
        .iter()
        .map(|o| o.baslik.as_str())
        .collect();
    // Kimlik + APA'ya giren her sütun (dosya sırasıyla); kullanılamaz ve atlanan kapalı sütun yok.
    assert_eq!(basliklar, ["Kimlik", "Bolge", "Yas", "Boy"]);
    // Kapalı satırlar da dosya sırasıyla.
    let sira: Vec<&str> = r
        .kapali_satirlar
        .iter()
        .map(|s| s.degisken.as_str())
        .collect();
    assert_eq!(sira, ["Bolge", "Bolge", "Bolge", "Bolge", "Boy"]);
}

#[test]
fn kullanilamaz_ve_kimlik_kapali_satirlara_girmez() {
    let n = 30;
    let bayt = dosya(&[("Yas", yas(n)), ("Not", boy(n, |_| false))]);
    let mut c = yapilandirma(
        &[("Yas", Tur::Sayi, true), ("Not", Tur::Kullanilamaz, false)],
        10,
        10,
        MissingMethod::MeanIndicator,
    );
    // Kimlik sayısal ve kapalı olsa da girmez.
    c.columns[0].tur = Tur::Sayi;
    let r = calistir(&bayt, c);
    assert!(r.kapali_satirlar.is_empty(), "{:?}", r.kapali_satirlar);
    let basliklar: Vec<&str> = r
        .veri_ozetleri
        .sutunlar
        .iter()
        .map(|o| o.baslik.as_str())
        .collect();
    assert_eq!(basliklar, ["Kimlik", "Yas"]);
}

/// `sonlu-olmayan-hucre.xlsx` (sayfa `S`: Kimlik, Yaş, Not; `Not` 4. satırda hatalı hücre).
#[test]
fn kapali_sutunun_okuma_uyarisi_tam_yazilir() {
    let bayt = std::fs::read(
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../testdata/ozel/sonlu-olmayan-hucre.xlsx"),
    )
    .unwrap();
    let sayfa = parse_sheet(&bayt, "S", 1).unwrap();
    assert_eq!(sayfa.headers, ["Kimlik", "Yaş", "Not"]);
    let kur = |tur: Tur| {
        let mut c = yapilandirma(
            &[("Yaş", Tur::Sayi, true), ("Not", tur, false)],
            5,
            5,
            MissingMethod::MeanIndicator,
        );
        c.columns[2].ondalik_ayirici = OndalikAyirici::Nokta;
        calistir(&bayt, c)
    };
    let r = kur(Tur::Secenek);
    assert!(
        r.uyarilar.contains(&Uyari::HataliHucre {
            sutun: "Not".into(),
            satirlar: vec![4]
        }),
        "{:?}",
        r.uyarilar
    );
    assert!(!kodlar(&r).contains(&"KULLANILMAYAN_SUTUN_UYARILARI"));
    let r = kur(Tur::Kullanilamaz);
    assert!(r.uyarilar.contains(&Uyari::KullanilmayanSutunUyarilari {
        uyari_sayisi: 1,
        sutun_sayisi: 1
    }));
    // "APA tablosunda göster" kapalı: kullanılmayan sayılır, uyarı özetlenir (Görev 18).
    let mut c = yapilandirma(
        &[("Yaş", Tur::Sayi, true), ("Not", Tur::Secenek, false)],
        5,
        5,
        MissingMethod::MeanIndicator,
    );
    c.columns[2].ondalik_ayirici = OndalikAyirici::Nokta;
    c.columns[2].apa_goster = false;
    let r = calistir(&bayt, c);
    assert!(r.uyarilar.contains(&Uyari::KullanilmayanSutunUyarilari {
        uyari_sayisi: 1,
        sutun_sayisi: 1
    }));
}

fn degiskenler(r: &AllocationResult) -> Vec<String> {
    apa_tablosu(r, ApaBicimi::TrVirgul)
        .satirlar
        .iter()
        .map(|s| s.hucreler[0].iter().map(|p| p.metin.as_str()).collect())
        .collect()
}

/// "APA tablosunda göster" kapalı (`apa_goster = false`) kapalı sütun APA tablosuna, veri
/// özetlerine ve okuma uyarılarına girmez; atama değişmez. Açık sütunda ve kimlikte alan yok
/// sayılır. Seçim Parametreler'de saklanır (Görev 18, spec §13).
#[test]
fn apa_goster_kapali_sutunu_disarida_birakir() {
    let n = 30;
    let bayt = dosya(&[
        ("Yas", yas(n)),
        ("Bolge", bolge(n, |i| i % 5 == 0)),
        ("Not", bozuk_not(n, &[(2, "abc")])),
        ("Boy", boy(n, |_| false)),
    ]);
    let kur = |gizle: bool| {
        let mut c = yapilandirma(
            &[
                ("Yas", Tur::Sayi, true),
                ("Bolge", Tur::Secenek, false),
                ("Not", Tur::Sayi, false),
                ("Boy", Tur::Sayi, false),
            ],
            10,
            10,
            MissingMethod::MeanIndicator,
        );
        if gizle {
            c.columns[2].apa_goster = false;
            c.columns[3].apa_goster = false;
            // Açık sütunda ve kimlikte yok sayılır.
            c.columns[1].apa_goster = false;
            c.columns[0].apa_goster = false;
        }
        c
    };
    let gosterilen = calistir(&bayt, kur(false));
    let gizli = calistir(&bayt, kur(true));

    // Atama ve denge raporu aynı.
    assert_eq!(gizli.atama.gruplar, gosterilen.atama.gruplar);
    assert_eq!(gizli.kodlama.persons, gosterilen.kodlama.persons);
    assert_eq!(gizli.rapor, gosterilen.rapor);

    let t = degiskenler(&gizli);
    assert!(t.iter().any(|d| d.starts_with("Yas")), "{t:?}");
    assert!(t.iter().any(|d| d.starts_with("Boy")), "{t:?}");
    assert!(!t.iter().any(|d| d.contains("Bolge")), "{t:?}");
    assert!(!t.iter().any(|d| d.contains("Not")), "{t:?}");
    let t0 = degiskenler(&gosterilen);
    assert!(t0.iter().any(|d| d.starts_with("Bolge")), "{t0:?}");
    assert!(t0.iter().any(|d| d.starts_with("Not")), "{t0:?}");

    let basliklar: Vec<&str> = gizli
        .veri_ozetleri
        .sutunlar
        .iter()
        .map(|o| o.baslik.as_str())
        .collect();
    assert_eq!(basliklar, ["Kimlik", "Yas", "Boy"]);
    assert!(kapali(&gizli, "Bolge").is_empty());
    assert!(kapali(&gizli, "Not").is_empty());
    // Gizli sütunun sayı olmayan hücresi uyarılmaz.
    assert!(
        !kodlar(&gizli).contains(&"SAYI_OLMAYAN_DEGER"),
        "{:?}",
        gizli.uyarilar
    );
    assert!(kodlar(&gosterilen).contains(&"SAYI_OLMAYAN_DEGER"));

    // Parametreler seçimi saklar.
    let p = parametreler_oku(&sonuc_yaz(&gizli).unwrap()).unwrap();
    assert_eq!(p.config, gizli.config);
    let goster: Vec<bool> = p.config.columns.iter().map(|c| c.apa_goster).collect();
    // Kimlik, Yas (açık), Bolge, Not gizli; Boy gösterilir.
    assert_eq!(goster, [false, false, false, false, true]);
}

/// Görev 19: "+90 5xx xxx xx xx" biçimindeki telefon sütunu metin olarak okunur ve APA tablosuna
/// girmez; iki boyutta (20'den fazla satır ve 20 ya da daha az satır). Yapılandırma arayüzün
/// varsayılanlarıyla kurulur (`web/src/model/durum.ts`: kimlik benzeri sütun kapalı başlar,
/// `apaGoster = !kimlik_benzeri`).
#[test]
fn arti_doksan_telefon_iki_boyutta_tabloya_girmez() {
    for n in [25usize, 15] {
        let telefon: Vec<H> = (0..n)
            .map(|i| {
                let t = format!("+90 555 000 {:02} {:02}", i / 10, i % 10 + 10);
                H::M(Box::leak(t.into_boxed_str()))
            })
            .collect();
        let bayt = dosya(&[("Yas", yas(n)), ("Telefon", telefon)]);
        let sema = analyze_sheet(&bayt, "S", 1).unwrap();
        let tel = sema.columns.iter().find(|c| c.header == "Telefon").unwrap();
        // Metin olarak okunur: sayı önerilmez.
        assert_ne!(tel.tur, Tur::Sayi, "n = {n}");
        if n > 20 {
            assert_eq!(tel.tur, Tur::Kullanilamaz, "n = {n}");
        } else {
            // Küçük listede seçenek önerilir; kimlik benzeri olduğu için tabloya alınmaz.
            assert_eq!(tel.tur, Tur::Secenek, "n = {n}");
            assert!(tel.kimlik_benzeri, "n = {n}");
        }
        let columns: Vec<ColumnSpec> = sema
            .columns
            .iter()
            .map(|c| ColumnSpec {
                index: c.index,
                header: c.header.clone(),
                tur: c.tur,
                dengelensin: c.tur != Tur::Kullanilamaz
                    && !c.kimlik_adayi
                    && !c.kimlik_benzeri
                    && c.distinct > 1,
                esit_dagit: false,
                merges: vec![],
                ondalik_ayirici: OndalikAyirici::Otomatik,
                apa_goster: !c.kimlik_benzeri,
            })
            .collect();
        let mut c = yapilandirma(&[], 5, 5, MissingMethod::MeanIndicator);
        c.kimlik_sutunu = sema.kimlik_onerisi;
        c.columns = columns;
        let tel_spec = c.columns.iter().find(|s| s.header == "Telefon").unwrap();
        assert!(!tel_spec.dengelensin, "n = {n}");
        let r = calistir(&bayt, c);
        let t = degiskenler(&r);
        assert!(t.iter().any(|d| d.starts_with("Yas")), "n = {n}: {t:?}");
        assert!(!t.iter().any(|d| d.contains("Telefon")), "n = {n}: {t:?}");
        assert!(kapali(&r, "Telefon").is_empty(), "n = {n}");
        assert!(
            !r.rapor.satirlar.iter().any(|s| s.degisken == "Telefon"),
            "n = {n}"
        );
    }
}

/// Görev 19 (proje sahibi kararı, 18 Aralık 2026): her kapalı bilginin permütasyon akışı tohumdan ve
/// sütunun özgün numarasından türetilir. Kapalı bir sütunu gizlemek ya da göstermek başka hiçbir
/// satırın *p* değerini değiştirmez. İki permütasyonlu kapalı seçenek sütunu (seyrek) ve
/// permütasyonsuz kapalı sütunlar (Welch t'li sayı, Fisher'lı iki seçenek) vardır.
#[test]
fn kapali_sutun_gizlenince_baska_satirin_p_degeri_degismez() {
    const SAYILAR: [&str; 6] = ["S1", "S2", "S3", "S4", "S5", "S6"];
    const CARPAN: [usize; 6] = [7, 11, 13, 17, 19, 23];
    let ikili: Vec<H> = (0..20)
        .map(|i| H::M(if (i * 7) % 5 < 2 { "Evet" } else { "Hayır" }))
        .collect();
    let mut sutunlar = vec![
        ("Seyrek1", seyrek(1)),
        ("Boy", boy(20, |i| i % 7 == 3)),
        ("Ikili", ikili),
        ("Seyrek2", seyrek(3)),
    ];
    for (ad, c) in SAYILAR.iter().zip(CARPAN) {
        sutunlar.push((
            *ad,
            (0..20).map(|i| H::S(((i * i * c) % 37) as f64)).collect(),
        ));
    }
    let bayt = dosya(&sutunlar);
    // `gizli`: `apa_goster = false` yapılacak kapalı sütunların adları.
    let kur = |gizli: &[&str]| {
        let mut turler = vec![
            ("Seyrek1", Tur::Secenek, false),
            ("Boy", Tur::Sayi, false),
            ("Ikili", Tur::Secenek, false),
            ("Seyrek2", Tur::Secenek, false),
        ];
        turler.extend(SAYILAR.iter().map(|ad| (*ad, Tur::Sayi, true)));
        let mut c = yapilandirma(&turler, 10, 10, MissingMethod::MeanIndicator);
        for s in &mut c.columns {
            if gizli.contains(&s.header.as_str()) {
                s.apa_goster = false;
            }
        }
        calistir(&bayt, c)
    };
    // Satır adı (değişken + düzey) → p bitleri.
    let p_bitleri = |r: &AllocationResult| -> Vec<(String, Option<u64>)> {
        r.kapali_satirlar
            .iter()
            .filter_map(|s| {
                let t = s.test.as_ref()?;
                Some((
                    format!("{}/{:?}", s.degisken, s.duzey),
                    t.p.map(f64::to_bits),
                ))
            })
            .collect()
    };
    let hepsi = kur(&[]);
    let tum = p_bitleri(&hepsi);
    let test_turu = |ad: &str| kapali(&hepsi, ad)[0].test.as_ref().unwrap().clone();
    for ad in ["Seyrek1", "Seyrek2"] {
        let t = test_turu(ad);
        assert_eq!(t.tur, TestTuru::Permutasyon, "{ad}");
        // p = 1 her akışta aynı olurdu; testin akışa duyarlı olması için p < 1.
        assert!(t.p.unwrap() < 1.0, "{ad}: {t:?}");
    }
    assert_ne!(test_turu("Boy").tur, TestTuru::Permutasyon);
    assert_ne!(test_turu("Ikili").tur, TestTuru::Permutasyon);

    for gizle in [
        &["Seyrek1"][..],
        &["Seyrek2"],
        &["Boy"],
        &["Ikili"],
        &["Seyrek1", "Boy"],
        &["Boy", "Ikili"],
    ] {
        let r = kur(gizle);
        assert_eq!(r.atama.gruplar, hepsi.atama.gruplar, "{gizle:?}");
        assert_eq!(r.rapor, hepsi.rapor, "{gizle:?}");
        let beklenen: Vec<_> = tum
            .iter()
            .filter(|(ad, _)| {
                !gizle.iter().any(|g| {
                    ad.starts_with(&format!("{g}/")) || ad.starts_with(&format!("Eksik: {g}/"))
                })
            })
            .cloned()
            .collect();
        assert_eq!(p_bitleri(&r), beklenen, "gizlenen: {gizle:?}");
    }
}
