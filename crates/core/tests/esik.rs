//! Ulaşılamayan eşik denetimi (spec §5, karar 6; plan Görev 6). Sentetik veri ve
//! `testdata/el-denetimi.xlsx` (sentetik deneme dosyası).
//!
//! Sınır: tek bir 0/1 sütunun koyduğu M ≥ d_j,min² / V_jj. Denetim çekilişten önce yapılır;
//! sınır a·(1 + 1e-9)'u aşarsa `ESIK_ULASILAMAZ`.

mod ortak;

use equiset_core::esik::{GostergeTuru, d_min_tabakasiz};
use equiset_core::{
    AcceptanceProb, Alfa, AllocationConfig, Allocator, CoreError, Dil, Duzey, EncodedColumn,
    Kriter, MissingMethod, Role, Tur, Uyari, encode, parse_sheet, tabakalari_kur,
};
use ortak::sutun;
use rust_xlsxwriter::Workbook;
use std::path::PathBuf;

/// Bir hücre: sayı, metin ya da boş.
#[derive(Clone)]
enum H {
    S(f64),
    M(String),
    Bos,
}

/// Başlıklar ve satırlarla tek sayfalık xlsx ("Sheet1").
fn xlsx(basliklar: &[&str], satirlar: &[Vec<H>]) -> Vec<u8> {
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    for (j, b) in basliklar.iter().enumerate() {
        ws.write_string(0, j as u16, *b).unwrap();
    }
    for (i, s) in satirlar.iter().enumerate() {
        for (j, h) in s.iter().enumerate() {
            let (r, c) = (i as u32 + 1, j as u16);
            match h {
                H::S(x) => {
                    ws.write_number(r, c, *x).unwrap();
                }
                H::M(t) => {
                    ws.write_string(r, c, t).unwrap();
                }
                H::Bos => {}
            }
        }
    }
    wb.save_to_buffer().unwrap()
}

fn yapilandirma(
    bayt: &[u8],
    sayfa: &str,
    roller: &[Role],
    n_t: u32,
    n_c: u32,
    p_a: AcceptanceProb,
    eksik: MissingMethod,
) -> AllocationConfig {
    let p = parse_sheet(bayt, sayfa, 1).unwrap();
    assert_eq!(p.headers.len(), roller.len());
    AllocationConfig {
        input_name: "test.xlsx".into(),
        sheet: sayfa.into(),
        header_row: 1,
        kimlik_sutunu: Some(0),
        columns: p
            .headers
            .iter()
            .zip(roller)
            .enumerate()
            .map(|(i, (h, r))| sutun(i as u32, h.clone(), *r))
            .collect(),
        n_t,
        n_c,
        group_labels: ("Deney".into(), "Kontrol".into()),
        p_a,
        alfa: Alfa::A05,
        missing: eksik,
        seed: 20261225,
        created_at_unix_ms: 0,
        dil: Dil::Tr,
    }
}

/// Belirlenimci, birbirinden bağımsız görünen sayı dizileri (doğrusal bağımlılık doğmasın).
fn puan(i: usize, carpan: usize) -> f64 {
    ((i * carpan + 7) % 23) as f64 + 0.25 * ((i * 5) % 7) as f64
}

/// N = 60: Kimlik, Yaş (`bos` satırları boş), Puan. Yaş + eksik göstergesi + Puan: K = 3.
fn yas_puan(bos: &[usize]) -> Vec<u8> {
    let satirlar: Vec<Vec<H>> = (0..60)
        .map(|i| {
            vec![
                H::M(format!("K{i:03}")),
                if bos.contains(&i) {
                    H::Bos
                } else {
                    H::S(20.0 + ((i * 13) % 31) as f64)
                },
                H::S(puan(i, 11)),
            ]
        })
        .collect();
    xlsx(&["Kimlik", "Yaş", "Puan"], &satirlar)
}

const YAS_PUAN: [Role; 3] = [Role::Id, Role::Numeric, Role::Numeric];

fn esik_hatasi(e: CoreError) -> (String, GostergeTuru, f64, f64) {
    assert_eq!(e.kod(), "ESIK_ULASILAMAZ", "{e:?}");
    match e {
        CoreError::EsikUlasilamaz {
            sutun,
            gosterge,
            sinir,
            a,
            ..
        } => (sutun, gosterge, sinir, a),
        diger => panic!("{diger:?}"),
    }
}

fn yakin(x: f64, y: f64, goreli: f64) -> bool {
    (x - y).abs() <= goreli * x.abs().max(y.abs())
}

/// Tabakasız V_jj (spec §5.2): (1/n₁ + 1/n₂) · k(N − k) / (N(N − 1)).
fn v_jj(n1: u32, n2: u32, n: u32, k: u32) -> f64 {
    let (n1, n2, n, k) = (n1 as f64, n2 as f64, n as f64, k as f64);
    (1.0 / n1 + 1.0 / n2) * k * (n - k) / (n * (n - 1.0))
}

/// Tabakasız sınır d_min² / V_jj.
fn tabakasiz_sinir(n1: u32, n2: u32, n: u32, k: u32) -> f64 {
    let d = d_min_tabakasiz(n1, n2, n, k);
    d * d / v_jj(n1, n2, n, k)
}

fn kaba_kuvvet(n1: u32, n2: u32, n: u32, k: u32) -> f64 {
    let u = n - n1 - n2;
    let mut en_iyi = f64::INFINITY;
    for a in 0..=n1 {
        for b in 0..=n2 {
            // a + b bir T ve C'de; kalan birler atanmayanlarda (en çok u); sıfırlar da yetmeli.
            if a + b > k || k - a - b > u {
                continue;
            }
            let d = (f64::from(a) / f64::from(n1) - f64::from(b) / f64::from(n2)).abs();
            en_iyi = en_iyi.min(d);
        }
    }
    en_iyi
}

#[test]
fn d_min_kaba_kuvvet() {
    let mut sayac = 0u32;
    for n1 in 2..=12u32 {
        for n2 in 2..=12u32 {
            for u in 0..=5u32 {
                let n = n1 + n2 + u;
                for k in 0..=n {
                    let beklenen = kaba_kuvvet(n1, n2, n, k);
                    let d = d_min_tabakasiz(n1, n2, n, k);
                    assert!(
                        d == beklenen || yakin(d, beklenen, 1e-12),
                        "n1={n1} n2={n2} u={u} k={k}: {d} ≠ {beklenen}"
                    );
                    sayac += 1;
                }
            }
        }
    }
    assert!(sayac > 10_000);
    // Bilinen değerler: 30/30, tek boş → 1/30; 3 boş → 1/30; 24 boş → 0.
    assert!(yakin(d_min_tabakasiz(30, 30, 60, 1), 1.0 / 30.0, 1e-15));
    assert!(yakin(d_min_tabakasiz(30, 30, 60, 3), 1.0 / 30.0, 1e-15));
    assert_eq!(d_min_tabakasiz(30, 30, 60, 24), 0.0);
    // Atanmayan varsa tek bir kişi dışarıda kalabilir: 17/17, N = 60, k = 1 → 0.
    assert_eq!(d_min_tabakasiz(17, 17, 60, 1), 0.0);
}

#[test]
fn tek_bos_hucre_reddedilir() {
    let b = yas_puan(&[6]);
    let c = yapilandirma(
        &b,
        "Sheet1",
        &YAS_PUAN,
        30,
        30,
        AcceptanceProb::P001,
        MissingMethod::MeanIndicator,
    );
    let e = Allocator::new(&b, c).err().expect("reddedilmeliydi");
    let (sutun, gosterge, sinir, a) = esik_hatasi(e);
    assert_eq!(sutun, "Yaş");
    assert_eq!(gosterge, GostergeTuru::Eksik);
    // d = 1/30, V_jj = 1/900: sınır 1.
    let beklenen = (1.0 / 900.0) / v_jj(30, 30, 60, 1);
    assert!(yakin(sinir, beklenen, 1e-9), "{sinir} ≠ {beklenen}");
    assert!(yakin(sinir, 1.0, 1e-9), "{sinir}");
    assert!(a < sinir, "a = {a}");
}

/// Sınır a'nın hemen altında (0,345 < 0,352): denetim reddetmez, atama yapılır; görülen her M
/// sınırın üstündedir (sınırın doğruluğu).
#[test]
fn esigin_hemen_altinda_atanir() {
    let b = yas_puan(&[6, 28, 40]);
    let c = yapilandirma(
        &b,
        "Sheet1",
        &YAS_PUAN,
        30,
        30,
        AcceptanceProb::P05,
        MissingMethod::MeanIndicator,
    );
    let mut al = Allocator::new(&b, c).expect("reddedilmemeliydi");
    let a = al.kriter().a.unwrap();
    let sinir = tabakasiz_sinir(30, 30, 60, 3);
    assert_eq!(al.kriter().r, 3);
    assert!(sinir < a && sinir > 0.95 * a, "sınır {sinir}, a {a}");
    let mut kabul = false;
    for _ in 0..200 {
        let p = al.step(5_000).unwrap();
        assert!(
            p.best_m.unwrap() >= sinir * (1.0 - 1e-9),
            "M {:?} < {sinir}",
            p.best_m
        );
        if p.accepted {
            kabul = true;
            break;
        }
    }
    assert!(kabul, "kabul gelmedi");
    let s = al.finish().unwrap();
    assert!(s.atama.m <= a && s.atama.m >= sinir * (1.0 - 1e-9));
}

/// Yakın doğrusal iki sütun: sıfır olmayan bir yön atılır (RANK_DUSUK); denetim uygulanmaz.
/// Aynı veri yakın sütun olmadan reddedilir (denetimin bu veride çalıştığının kanıtı).
#[test]
fn ozdeger_atilirsa_denetim_yok() {
    let satirlar = |ikiz: bool| -> Vec<Vec<H>> {
        (0..60)
            .map(|i| {
                let p = puan(i, 11);
                let mut s = vec![
                    H::M(format!("K{i:03}")),
                    if i == 6 {
                        H::Bos
                    } else {
                        H::S(20.0 + ((i * 13) % 31) as f64)
                    },
                    H::S(p),
                ];
                if ikiz {
                    // Puan'ın neredeyse aynısı: fark Puan'ın ölçeğinde ~1e-9.
                    s.push(H::S(p + 1e-9 * ((i * 7) % 5) as f64));
                }
                s
            })
            .collect()
    };
    let b = xlsx(&["Kimlik", "Yaş", "Puan"], &satirlar(false));
    let c = yapilandirma(
        &b,
        "Sheet1",
        &YAS_PUAN,
        30,
        30,
        AcceptanceProb::P001,
        MissingMethod::MeanIndicator,
    );
    let e = Allocator::new(&b, c)
        .err()
        .expect("ikizsiz veri reddedilmeliydi");
    assert_eq!(esik_hatasi(e).0, "Yaş");

    let b = xlsx(&["Kimlik", "Yaş", "Puan", "Puan2"], &satirlar(true));
    let roller = [Role::Id, Role::Numeric, Role::Numeric, Role::Numeric];
    let c = yapilandirma(
        &b,
        "Sheet1",
        &roller,
        30,
        30,
        AcceptanceProb::P001,
        MissingMethod::MeanIndicator,
    );
    let al = Allocator::new(&b, c).expect("denetim uygulanmamalıydı");
    assert_eq!((al.kriter().k, al.kriter().r), (4, 3));
    assert!(
        al.uyarilar()
            .iter()
            .any(|u| matches!(u, Uyari::RankDusuk { .. })),
        "{:?}",
        al.uyarilar()
    );
}

/// N = 60: Kimlik, Bölüm (A: ilk 30, B: son 30; orantılı dağıtılır), Yaş (`bos` boş), Puan.
fn bolumlu(bos: &[usize]) -> Vec<u8> {
    let satirlar: Vec<Vec<H>> = (0..60)
        .map(|i| {
            vec![
                H::M(format!("K{i:03}")),
                H::M(if i < 30 { "A" } else { "B" }.into()),
                if bos.contains(&i) {
                    H::Bos
                } else {
                    H::S(20.0 + ((i * 13) % 31) as f64)
                },
                H::S(puan(i, 11)),
            ]
        })
        .collect();
    xlsx(&["Kimlik", "Bölüm", "Yaş", "Puan"], &satirlar)
}

const BOLUMLU: [Role; 4] = [Role::Id, Role::Stratum, Role::Numeric, Role::Numeric];

/// Boş hücre yalnızca bir tabakada: d_j,min = w_s × tabakanın minimumu (spec §5.2), tam.
#[test]
fn tabakali_tek_tabaka() {
    let b = bolumlu(&[6]);
    let c = yapilandirma(
        &b,
        "Sheet1",
        &BOLUMLU,
        30,
        30,
        AcceptanceProb::P001,
        MissingMethod::MeanIndicator,
    );
    let e = Allocator::new(&b, c).err().expect("reddedilmeliydi");
    let (sutun, gosterge, sinir, _) = esik_hatasi(e);
    assert_eq!((sutun.as_str(), gosterge), ("Yaş", GostergeTuru::Eksik));
    // Tabaka A: 15/15, 30 kişi, 1 boş; w = 1/2. d = (1/2)(1/15), V_jj = (1/4)(2/15)(1/30).
    let d = 0.5 * d_min_tabakasiz(15, 15, 30, 1);
    let beklenen = d * d / (0.25 * v_jj(15, 15, 30, 1));
    assert!(yakin(sinir, beklenen, 1e-9), "{sinir} ≠ {beklenen}");
    assert!(yakin(sinir, 1.0, 1e-9), "{sinir}");
}

/// Boş hücreler iki tabakada: iki tabakanın farkları birbirini götürebilir; denetim uygulanmaz.
#[test]
fn tabakali_iki_tabaka_uygulanmaz() {
    let b = bolumlu(&[6, 40]);
    let c = yapilandirma(
        &b,
        "Sheet1",
        &BOLUMLU,
        30,
        30,
        AcceptanceProb::P001,
        MissingMethod::MeanIndicator,
    );
    Allocator::new(&b, c).expect("denetim uygulanmamalıydı");
}

/// «Gruplara al»da boş hücreli iki seçenekli sütun: "Eksik" seçeneğinin göstergesi sınırı aşar.
///
/// Gruplar 29/31: 30/30'da tek sayıda kişisi olan "Hayır" (29) da d ≥ 1/30 koyardı ve önce o
/// raporlanırdı; 29/31'de "Hayır"ın sınırı çok küçüktür, yalnızca "Eksik" (k = 1) aşar:
/// d_min = 1/31, V_jj = 1/899, sınır 899/961.
#[test]
fn secenek_eksik_gostergesi() {
    let satirlar: Vec<Vec<H>> = (0..60)
        .map(|i| {
            vec![
                H::M(format!("K{i:03}")),
                if i == 9 {
                    H::Bos
                } else {
                    H::M(if i % 2 == 0 { "Evet" } else { "Hayır" }.into())
                },
                H::S(puan(i, 11)),
            ]
        })
        .collect();
    let b = xlsx(&["Kimlik", "Durum", "Puan"], &satirlar);
    let roller = [Role::Id, Role::Categorical, Role::Numeric];
    let c = yapilandirma(
        &b,
        "Sheet1",
        &roller,
        29,
        31,
        AcceptanceProb::P001,
        MissingMethod::MeanIndicator,
    );
    let e = Allocator::new(&b, c).err().expect("reddedilmeliydi");
    let (sutun, gosterge, sinir, _) = esik_hatasi(e);
    assert_eq!(sutun, "Durum");
    assert_eq!(gosterge, GostergeTuru::Secenek(Duzey::Eksik));
    let beklenen = tabakasiz_sinir(29, 31, 60, 1);
    assert!(yakin(sinir, beklenen, 1e-9), "{sinir} ≠ {beklenen}");
    assert!(yakin(sinir, 899.0 / 961.0, 1e-9), "{sinir}");
}

/// Hata yapısı: alanlar ve iki dilde ayrıntı.
#[test]
fn hata_alanlari_ve_ayrinti() {
    let b = yas_puan(&[6]);
    let c = yapilandirma(
        &b,
        "Sheet1",
        &YAS_PUAN,
        30,
        30,
        AcceptanceProb::P001,
        MissingMethod::MeanIndicator,
    );
    let e = Allocator::new(&b, c).err().unwrap();
    let al = e.alanlar();
    assert_eq!(al.sutun.as_deref(), Some("Yaş"));
    assert_eq!(al.gosterge, Some(GostergeTuru::Eksik));
    assert!(yakin(al.sinir.unwrap(), 1.0, 1e-9));
    assert!(al.a.unwrap() > 0.0 && al.a.unwrap() < 0.1);
    assert!(e.ayrinti_dilde(Dil::Tr).contains("Yaş"));
    assert!(e.ayrinti_dilde(Dil::En).contains("Yaş"));
    let j = serde_json::to_value(&al).unwrap();
    assert_eq!(j["gosterge"], serde_json::json!("eksik"));
    let s = CoreError::EsikUlasilamaz {
        sutun: "Durum".into(),
        gosterge: GostergeTuru::Secenek(Duzey::Eksik),
        sinir: 1.0,
        a: 0.5,
        p05_yeter: false,
        diger_sutunlar: vec!["Bölüm".into()],
    }
    .alanlar();
    assert_eq!(
        serde_json::to_value(&s).unwrap()["diger_sutunlar"],
        serde_json::json!(["Bölüm"])
    );
    assert_eq!(
        serde_json::to_value(&s).unwrap()["gosterge"],
        serde_json::json!({"secenek": {"ozel": "eksik"}})
    );
}

/// K1 (proje sahibi, 27 Aralık 2026): iletinin beş satırı (R0, R1, R2, R3a, R3b) iki dilde
/// çekirdekte ve arayüzde aynı. Arayüzün metin kümesi (web/src/metin/{tr,en}.ts) okunur: R0
/// `hata.metinler.ESIK_ULASILAMAZ` dizesidir, öteki satırlar `${sutun}` / `${secenek}` yer
/// tutuculu şablon dizeleridir.
#[test]
fn arayuz_metinleri_cekirdekle_ayni() {
    use equiset_core::metin::{EN, Metinler, TR};
    for (dosya, m) in [("tr.ts", &TR), ("en.ts", &EN)] {
        let m: &Metinler = m;
        let yol = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../web/src/metin")
            .join(dosya);
        let ts = std::fs::read_to_string(yol).unwrap();
        let h = &m.hata;
        let genel = h.esik_genel;
        assert!(
            ts.contains(&format!("'{genel}'")) || ts.contains(&format!("\"{genel}\"")),
            "{dosya} R0: {genel}"
        );
        for (satir, kalip) in [
            ("R1", (h.esik_eksik)("${sutun}")),
            ("R2", (h.esik_eksik_secenek)("${sutun}")),
            ("R3a", (h.esik_secenek_hassasiyet)("${sutun}", "${secenek}")),
            ("R3b", (h.esik_secenek)("${sutun}", "${secenek}")),
        ] {
            assert!(
                ts.contains(&format!("`{kalip}`")),
                "{dosya} {satir}: {kalip}"
            );
        }
        // Görev 12b (proje sahibi, 27 Aralık 2026): öteki engelleyenlerin listesi cümlesi
        // (`hata.esikDiger`) ve hassasiyet zaten 0,05 iken `AZAMI_CEKIM_ASILDI`'nın biçimi
        // (`hata.azamiCekim05`).
        let diger = (h.esik_diger)("${liste}");
        assert!(ts.contains(&format!("`{diger}`")), "{dosya} liste: {diger}");
        let azami = h.azami_cekim_05;
        assert!(
            ts.contains(&format!("'{azami}'")) || ts.contains(&format!("\"{azami}\"")),
            "{dosya} AZAMI 0,05: {azami}"
        );
    }
}

/// N = 60 (30/30): Kimlik, Durum ("Evet" `evet` kişide, kalanı "Hayır"), Puan.
fn durum_puan(evet: usize) -> Vec<u8> {
    let satirlar: Vec<Vec<H>> = (0..60)
        .map(|i| {
            vec![
                H::M(format!("K{i:03}")),
                H::M(
                    if (i * 7) % 60 < evet {
                        "Evet"
                    } else {
                        "Hayır"
                    }
                    .into(),
                ),
                H::S(puan(i, 11)),
            ]
        })
        .collect();
    xlsx(&["Kimlik", "Durum", "Puan"], &satirlar)
}

fn durum_yapilandirmasi(b: &[u8], p_a: AcceptanceProb) -> AllocationConfig {
    let roller = [Role::Id, Role::Categorical, Role::Numeric];
    yapilandirma(
        b,
        "Sheet1",
        &roller,
        30,
        30,
        p_a,
        MissingMethod::MeanIndicator,
    )
}

/// K1, R3a (proje sahibi, 27 Aralık 2026): sınır pₐ = 0,01'deki eşiğin üstünde, 0,05'tekinin
/// altında. 0,05'te bu gösterge atamayı imkânsız kılmaz; `p05_yeter` doğrudur.
#[test]
fn r3a_sinir_iki_esik_arasinda() {
    let b = durum_puan(29);
    let e = Allocator::new(&b, durum_yapilandirmasi(&b, AcceptanceProb::P01))
        .err()
        .expect("0,01'de reddedilmeliydi");
    let al = e.alanlar();
    assert!(
        matches!(al.gosterge, Some(GostergeTuru::Secenek(_))),
        "{al:?}"
    );
    assert!(al.sinir.unwrap() > al.a.unwrap());
    assert_eq!(al.p05_yeter, Some(true), "{al:?}");
    // Aynı veri 0,05'te denetimden geçer.
    assert!(Allocator::new(&b, durum_yapilandirmasi(&b, AcceptanceProb::P05)).is_ok());
}

/// K1, R3b: sınır 0,05'teki eşiğin de üstünde; `p05_yeter` yanlıştır ve 0,05'te de reddedilir.
#[test]
fn r3b_sinir_iki_esigin_de_ustunde() {
    let b = durum_puan(9);
    let e = Allocator::new(&b, durum_yapilandirmasi(&b, AcceptanceProb::P01))
        .err()
        .expect("0,01'de reddedilmeliydi");
    let al = e.alanlar();
    assert!(
        matches!(al.gosterge, Some(GostergeTuru::Secenek(_))),
        "{al:?}"
    );
    assert_eq!(al.p05_yeter, Some(false), "{al:?}");
    let e05 = Allocator::new(&b, durum_yapilandirmasi(&b, AcceptanceProb::P05))
        .err()
        .expect("0,05'te de reddedilmeliydi");
    assert_eq!(e05.kod(), "ESIK_ULASILAMAZ");
    assert_eq!(e05.alanlar().p05_yeter, Some(false));
}

/// N = 60 (30/30): Kimlik, A ("Evet" `a_evet` kişide), B ("Evet" `b_evet` kişide; A'dan
/// bağımsız bir sırayla), Puan. İki seçenekli her sütunun tek göstergesi; K = 3.
fn iki_secenekli(a_evet: usize, b_evet: usize) -> Vec<u8> {
    let evet = |kosul: bool| H::M(if kosul { "Evet" } else { "Hayır" }.into());
    let satirlar: Vec<Vec<H>> = (0..60)
        .map(|i| {
            vec![
                H::M(format!("K{i:03}")),
                evet((i * 7) % 60 < a_evet),
                evet((i * 11 + 13) % 60 < b_evet),
                H::S(puan(i, 11)),
            ]
        })
        .collect();
    xlsx(&["Kimlik", "A", "B", "Puan"], &satirlar)
}

fn iki_secenekli_yapilandirma(b: &[u8], p_a: AcceptanceProb) -> AllocationConfig {
    let roller = [
        Role::Id,
        Role::Categorical,
        Role::Categorical,
        Role::Numeric,
    ];
    yapilandirma(
        b,
        "Sheet1",
        &roller,
        30,
        30,
        p_a,
        MissingMethod::MeanIndicator,
    )
}

/// Görev 12b (proje sahibi, 27 Aralık 2026): denetim ilk engelleyen bilgide durmaz. İki bilgi
/// de 0,001'deki eşiği aşar (A: k = 9, sınır ≈ 0,129; B: k = 29, sınır ≈ 0,066; r = 3'te a ≈
/// 0,024). İleti ilk engelleyeni (sütun sırasıyla A) adıyla söyler; B öteki engelleyenler
/// listesindedir. İkisinin sınırı da 0,05'teki eşiğin (≈ 0,352) altında: `p05_yeter` doğru.
#[test]
fn iki_engelleyen_bilgi_listelenir() {
    let b = iki_secenekli(9, 29);
    let e = Allocator::new(&b, iki_secenekli_yapilandirma(&b, AcceptanceProb::P001))
        .err()
        .expect("0,001'de reddedilmeliydi");
    assert_eq!(e.kod(), "ESIK_ULASILAMAZ", "{e:?}");
    let al = e.alanlar();
    assert_eq!(al.sutun.as_deref(), Some("A"), "{al:?}");
    assert!(
        matches!(al.gosterge, Some(GostergeTuru::Secenek(_))),
        "{al:?}"
    );
    assert_eq!(al.diger_sutunlar, vec!["B".to_string()], "{al:?}");
    assert_eq!(al.p05_yeter, Some(true), "{al:?}");
    // 0,05'te ikisi de denetimden geçer.
    assert!(Allocator::new(&b, iki_secenekli_yapilandirma(&b, AcceptanceProb::P05)).is_ok());
}

/// Görev 12b: A 0,05'te çözülür (k = 29, sınır ≈ 0,066 < 0,352), B çözülmez (k = 1, sınır 1).
/// İleti A'yı söyler (R3) ama "0,05" önerisi yalnızca bütün engeller 0,05'te kalkıyorsa yazılır:
/// `p05_yeter` yanlış (R3b).
#[test]
fn biri_05te_cozulur_obur_cozulmez_r3b() {
    let b = iki_secenekli(29, 1);
    let e = Allocator::new(&b, iki_secenekli_yapilandirma(&b, AcceptanceProb::P001))
        .err()
        .expect("0,001'de reddedilmeliydi");
    let al = e.alanlar();
    assert_eq!(al.sutun.as_deref(), Some("A"), "{al:?}");
    assert!(
        matches!(al.gosterge, Some(GostergeTuru::Secenek(_))),
        "{al:?}"
    );
    assert_eq!(al.diger_sutunlar, vec!["B".to_string()], "{al:?}");
    assert_eq!(al.p05_yeter, Some(false), "{al:?}");
    // 0,05'te yalnızca B kalır.
    let e05 = Allocator::new(&b, iki_secenekli_yapilandirma(&b, AcceptanceProb::P05))
        .err()
        .expect("0,05'te B yüzünden reddedilmeliydi");
    let al05 = e05.alanlar();
    assert_eq!(al05.sutun.as_deref(), Some("B"), "{al05:?}");
    assert!(al05.diger_sutunlar.is_empty(), "{al05:?}");
    assert_eq!(al05.p05_yeter, Some(false), "{al05:?}");
}

/// Görev 12b: tek bir engelleyen bilgide öteki engelleyenler listesi boştur; aynı bilginin
/// birden çok seçeneği engellese de bilgi listede kendini yinelemez. Durum: üç tek kişilik
/// seçenek (W, X, Y) ve kalanı Z; hangisi başvuru seçeneği olursa olsun en az iki tek kişilik
/// seçeneğin göstergesi sınırı (1) aşar.
#[test]
fn ayni_bilginin_seceneklerinde_liste_bos() {
    let satirlar: Vec<Vec<H>> = (0..60)
        .map(|i| {
            let d = match i {
                5 => "W",
                23 => "X",
                41 => "Y",
                _ => "Z",
            };
            vec![H::M(format!("K{i:03}")), H::M(d.into()), H::S(puan(i, 11))]
        })
        .collect();
    let b = xlsx(&["Kimlik", "Durum", "Puan"], &satirlar);
    let e = Allocator::new(&b, durum_yapilandirmasi(&b, AcceptanceProb::P01))
        .err()
        .expect("reddedilmeliydi");
    let al = e.alanlar();
    assert_eq!(al.sutun.as_deref(), Some("Durum"), "{al:?}");
    assert!(al.diger_sutunlar.is_empty(), "{al:?}");
    assert_eq!(al.p05_yeter, Some(false), "{al:?}");
}

fn oku(ad: &str) -> Vec<u8> {
    let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata");
    std::fs::read(d.join(ad)).expect("testdata dosyası okunamadı")
}

/// el-denetimi: Kimlik, Yaş, Burs, Puan, Dönem, Meslek.
fn el_denetimi(yas: Tur, puan_acik: bool, p_a: AcceptanceProb) -> (Vec<u8>, AllocationConfig) {
    let b = oku("el-denetimi.xlsx");
    let p = parse_sheet(&b, "Katılımcılar", 1).unwrap();
    assert_eq!(
        p.headers,
        ["Kimlik", "Yaş", "Burs", "Puan", "Dönem", "Meslek"]
    );
    let mut sutunlar: Vec<_> = p
        .headers
        .iter()
        .enumerate()
        .map(|(i, h)| sutun(i as u32, h.clone(), Role::Unused))
        .collect();
    sutunlar[1] = sutun(1, "Yaş", Role::Numeric);
    sutunlar[1].tur = yas;
    sutunlar[2] = sutun(2, "Burs", Role::Categorical);
    sutunlar[3] = sutun(3, "Puan", Role::Categorical);
    sutunlar[3].dengelensin = puan_acik;
    let c = AllocationConfig {
        input_name: "el-denetimi.xlsx".into(),
        sheet: "Katılımcılar".into(),
        header_row: 1,
        kimlik_sutunu: Some(0),
        columns: sutunlar,
        n_t: 30,
        n_c: 30,
        group_labels: ("Deney".into(), "Kontrol".into()),
        p_a,
        alfa: Alfa::A05,
        missing: MissingMethod::MeanIndicator,
        seed: 20261223,
        created_at_unix_ms: 0,
        dil: Dil::Tr,
    };
    (b, c)
}

/// Ölçütün ön koşulu (`Kriter::esik_denetlenebilir`), `Allocator`'ın kurduğu gibi kurularak.
fn denetlenebilir(b: &[u8], c: &AllocationConfig) -> bool {
    let p = parse_sheet(b, &c.sheet, c.header_row).unwrap();
    let (mut m, _) = encode(&p, c).unwrap();
    let (plan, _) = tabakalari_kur(&m, c.n_t, c.n_c, c.seed).unwrap();
    let veri = std::mem::take(&mut m.data);
    let maske: Vec<bool> = m
        .columns
        .iter()
        .map(|s| {
            let kaynak = match s {
                EncodedColumn::Numeric { source }
                | EncodedColumn::MissingIndicator { source }
                | EncodedColumn::Dummy { source, .. } => *source,
            };
            m.variables
                .iter()
                .any(|v| v.source == kaynak && v.role == Role::Stratum)
        })
        .collect();
    let (k, _, _) = Kriter::kur(veri, m.k as usize, &plan, c.p_a.value(), &maske).unwrap();
    k.esik_denetlenebilir()
}

/// v0.3.1 elle denetimi 4(c): Burs ve Yaş açık, Puan kapalı, «Gruplara al», 30/30. Yaş'ın 3 boş
/// hücresi M ≥ 0,345 koyar. p_a = 0,001'de a bunun altında: reddedilir. 0,05'te a üstünde:
/// reddedilmez (v0.3.1'de kabul oranı yaklaşık %1).
#[test]
fn el_denetimi_4c() {
    let sinir = tabakasiz_sinir(30, 30, 60, 3);
    let (b, c) = el_denetimi(Tur::Sayi, false, AcceptanceProb::P001);
    let e = Allocator::new(&b, c)
        .err()
        .expect("p_a = 0,001'de reddedilmeliydi");
    let (sutun, gosterge, s, a) = esik_hatasi(e);
    println!("el-denetimi 4(c), p_a = 0,001: sütun {sutun}, sınır {s}, a {a}");
    assert_eq!((sutun.as_str(), gosterge), ("Yaş", GostergeTuru::Eksik));
    assert!(yakin(s, sinir, 1e-9), "{s} ≠ {sinir}");

    let (b, c) = el_denetimi(Tur::Sayi, false, AcceptanceProb::P05);
    let al = Allocator::new(&b, c).expect("p_a = 0,05'te reddedilmemeliydi");
    let a = al.kriter().a.unwrap();
    println!(
        "el-denetimi 4(c), p_a = 0,05: sınır {sinir}, a {a}, r {}",
        al.kriter().r
    );
    assert!(sinir < a);
}

/// v0.3.1 elle denetimi B2: "türü değiştir" ile seçeneğe çevrilen Yaş (34 seçenek) açıkken kabul
/// 52.552 çekişte geldi (p_a = 0,01): kabul edilebilen bu ayar reddedilmez.
#[test]
fn el_denetimi_b2_reddedilmez() {
    let (b, c) = el_denetimi(Tur::Secenek, true, AcceptanceProb::P01);
    println!(
        "el-denetimi B2: denetim uygulanabilir mi: {}",
        denetlenebilir(&b, &c)
    );
    let al = Allocator::new(&b, c).expect("B2 ayarı reddedilmemeli");
    // Tek kişilik bir seçeneğin göstergesi: d = 1/30, V_jj = 1/900 → sınır 1 (en büyük sınır).
    let sinir = tabakasiz_sinir(30, 30, 60, 1);
    let a = al.kriter().a.unwrap();
    println!(
        "el-denetimi B2, p_a = 0,01: en büyük sınır {sinir}, a {a}, r {}, K {}",
        al.kriter().r,
        al.kriter().k
    );
    assert!(sinir < a);
}
