//! `analyze_sheet` testleri (sentetik veri).

use equiset_core::{Role, Tur, Uyari, YinelenenDeger, analyze_sheet, inspect};
use std::path::PathBuf;

fn testdata_dizini() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata")
}

fn oku(ad: &str) -> Vec<u8> {
    std::fs::read(testdata_dizini().join(ad)).expect("testdata dosyası okunamadı")
}

fn xlsx_dosyalari() -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(testdata_dizini())
        .expect("testdata dizini yok")
        .map(|e| e.expect("dizin girdisi").path())
        .filter(|p| p.extension().is_some_and(|x| x == "xlsx"))
        .collect();
    v.sort();
    v
}

fn ilk_sayfa(dosya: &PathBuf) -> String {
    let w = inspect(&std::fs::read(dosya).unwrap()).unwrap();
    w.sheets[0].name.clone()
}

fn roller(dosya: &str, sayfa: &str, satir: u32) -> Vec<Role> {
    analyze_sheet(&oku(dosya), sayfa, satir)
        .unwrap()
        .columns
        .iter()
        .map(|c| {
            if c.kimlik_adayi {
                return Id;
            }
            match c.tur {
                Tur::Sayi => Numeric,
                Tur::Secenek => Categorical,
                Tur::Kullanilamaz => Unused,
            }
        })
        .collect()
}
use Role::*;

#[test]
fn oneriler_testdata() {
    assert_eq!(
        roller("ornek-kucuk.xlsx", "Katılımcılar", 1),
        [
            Id,
            Numeric,
            Categorical,
            Categorical,
            Categorical,
            Categorical
        ]
    );
    assert_eq!(
        roller("turkce-basliklar.xlsx", "Sheet1", 1),
        [Id, Numeric, Categorical, Categorical, Categorical, Numeric]
    );
    assert_eq!(
        roller("metin-sayilar.xlsx", "Sheet1", 1),
        [Id, Categorical, Numeric, Numeric]
    );
    assert_eq!(
        roller("ondalik-virgul.xlsx", "Sheet1", 1),
        [Id, Numeric, Numeric]
    );
    assert_eq!(
        roller("sabit-ve-bos-sutun.xlsx", "Sheet1", 1),
        [Id, Numeric, Unused, Unused, Unused]
    );
    assert_eq!(
        roller("yinelenen-kimlik.xlsx", "Sheet1", 1),
        [Id, Numeric, Categorical]
    );
    assert_eq!(
        roller("cok-duzeyli.xlsx", "Sheet1", 1),
        [Id, Numeric, Unused]
    );
    assert_eq!(
        roller("eksik-veri.xlsx", "Sheet1", 1),
        [
            Id,
            Numeric,
            Numeric,
            Categorical,
            Categorical,
            Unused,
            Categorical
        ]
    );
    let b = roller("buyuk-1000.xlsx", "Sheet1", 1);
    assert_eq!(b[..2], [Id, Unused]);
    assert_eq!(b[2..11], [Numeric; 9]);
    assert_eq!(b[11..], [Categorical; 4]);
}

#[test]
fn kimlik_onerisi_testdata_ile_tutarli() {
    for dosya in xlsx_dosyalari() {
        if let Ok(s) = analyze_sheet(&std::fs::read(&dosya).unwrap(), &ilk_sayfa(&dosya), 1) {
            let adaylar: Vec<u32> = s
                .columns
                .iter()
                .filter(|c| c.kimlik_adayi)
                .map(|c| c.index)
                .collect();
            assert_eq!(s.kimlik_onerisi, adaylar.first().copied(), "{dosya:?}");
            assert!(adaylar.len() <= 1, "{dosya:?}");
        }
    }
}

#[test]
fn uyarilar_testdata() {
    let s = analyze_sheet(&oku("sabit-ve-bos-sutun.xlsx"), "Sheet1", 1).unwrap();
    assert!(s.warnings.contains(&Uyari::SabitSutun {
        sutun: "Sabit değer".into()
    }));
    assert!(s.warnings.contains(&Uyari::BosSutun {
        sutun: "Boş sütun".into()
    }));
    assert!(s.warnings.contains(&Uyari::SabitSutun {
        sutun: "Tek düzeyli kategori".into()
    }));

    let s = analyze_sheet(&oku("yinelenen-kimlik.xlsx"), "Sheet1", 1).unwrap();
    assert!(s.warnings.contains(&Uyari::YinelenenKimlik {
        sutun: "Kimlik".into(),
        degerler: vec![YinelenenDeger {
            deger: "K007".into(),
            satirlar: vec![8, 15]
        }],
    }));

    let s = analyze_sheet(&oku("cok-duzeyli.xlsx"), "Sheet1", 1).unwrap();
    assert!(s.warnings.contains(&Uyari::CokDuzeyli {
        sutun: "Meslek".into(),
        duzey_sayisi: 40
    }));
    let s = analyze_sheet(&oku("buyuk-1000.xlsx"), "Sheet1", 1).unwrap();
    assert!(
        !s.warnings
            .iter()
            .any(|u| matches!(u, Uyari::CokDuzeyli { .. }))
    );
}

#[test]
fn eksik_ve_nadir_duzey_bilgisi() {
    let s = analyze_sheet(&oku("eksik-veri.xlsx"), "Sheet1", 1).unwrap();
    let c = |ad: &str| s.columns.iter().find(|c| c.header == ad).unwrap();
    assert_eq!(
        (c("Yaş").missing, c("Gelir").missing, c("Cinsiyet").missing),
        (4, 5, 3)
    );
    let bolge = c("Bölge");
    assert_eq!(
        bolge.rare_merge.as_ref().unwrap().to,
        equiset_core::Duzey::Diger
    );
    let mut from = bolge.rare_merge.as_ref().unwrap().from.clone();
    from.sort();
    assert_eq!(from, ["Ada", "Merkez"]);
    assert!(
        s.warnings
            .iter()
            .any(|u| matches!(u, Uyari::NadirDuzey { sutun, .. } if sutun == "Bölge"))
    );
}

#[test]
fn buyuk_harf_turkce_kimlik_basliklari() {
    use equiset_core::{Cell, ParsedRow, ParsedSheet, suggest};
    for (baslik, id_olmali) in [
        ("KİMLİK", true),
        ("SİCİL", true),
        ("TC KİMLİK NO", true),
        ("ID", true),
        ("YAŞ", false),
    ] {
        let p = ParsedSheet {
            headers: vec!["Yaş".into(), baslik.into()],
            rows: (0..4u32)
                .map(|i| ParsedRow {
                    excel_row: i + 2,
                    cells: vec![
                        Cell::Float(20.5 + f64::from(i % 2)),
                        Cell::String(format!("K{i}")),
                    ],
                })
                .collect(),
            warnings: vec![],
        };
        let s = suggest(&p);
        assert_eq!(s.columns[1].kimlik_adayi, id_olmali, "{baslik}");
        assert_eq!(s.kimlik_onerisi == Some(1), id_olmali, "{baslik}");
    }
}

mod ondalik {
    use equiset_core::{Ayirici, Cell, OndalikCikarim, ParsedRow, ParsedSheet, Tur, suggest};

    fn s(t: &str) -> Cell {
        Cell::String(t.into())
    }

    fn sayfa(hucreler: Vec<Cell>) -> ParsedSheet {
        ParsedSheet {
            headers: vec!["Maaş".into()],
            rows: hucreler
                .into_iter()
                .enumerate()
                .map(|(i, c)| ParsedRow {
                    excel_row: i as u32 + 2,
                    cells: vec![c],
                })
                .collect(),
            warnings: vec![],
        }
    }

    #[test]
    fn maas_senaryosu() {
        let p = sayfa(vec![
            Cell::Float(12500.0),
            s("12.500"),
            s("15.750,50"),
            s("9.800"),
            Cell::Empty,
        ]);
        let sch = suggest(&p);
        assert_eq!(
            sch.columns[0].ondalik,
            OndalikCikarim::Kesin(Ayirici::Virgul)
        );
        assert_eq!(sch.columns[0].tur, Tur::Sayi);
        // Sayı olmayan bir hücre ("bilinmiyor") varsa sütun sayısal önerilmez (kural 3).
        let p = sayfa(vec![
            Cell::Float(12500.0),
            s("12.500"),
            s("15.750,50"),
            s("9.800"),
            Cell::Empty,
            s("bilinmiyor"),
        ]);
        let sch = suggest(&p);
        assert_eq!(
            sch.columns[0].ondalik,
            OndalikCikarim::Kesin(Ayirici::Virgul)
        );
        assert_ne!(sch.columns[0].tur, Tur::Sayi);
    }

    #[test]
    fn yalniz_belirsiz_maaslar() {
        // Kimlik sütunu önde: ilk sütun kuralı Maaş'ı kimlik yapmasın.
        let mut p = sayfa(vec![
            s("12.500"),
            s("9.800"),
            Cell::Float(11000.0),
            Cell::Float(10000.0),
        ]);
        p.headers.insert(0, "Kimlik".into());
        for (i, r) in p.rows.iter_mut().enumerate() {
            r.cells.insert(0, s(&format!("P{i}")));
        }
        let sch = suggest(&p);
        assert!(sch.columns[0].kimlik_adayi);
        assert_eq!(sch.kimlik_onerisi, Some(0));
        assert_eq!(
            sch.columns[1].ondalik,
            OndalikCikarim::Belirsiz {
                ornekler: vec!["12.500".into(), "9.800".into()]
            }
        );
        assert_eq!(sch.columns[1].tur, Tur::Sayi);
    }

    #[test]
    fn celiski_ve_gereksiz_hata_vermez() {
        let p = sayfa(vec![s("12.5"), s("3,5"), s("1"), s("2")]);
        let sch = suggest(&p);
        assert!(matches!(
            sch.columns[0].ondalik,
            OndalikCikarim::Celiski { .. }
        ));
        let p = sayfa(vec![s("1"), s("2"), s("3"), s("4")]);
        assert_eq!(suggest(&p).columns[0].ondalik, OndalikCikarim::Gereksiz);
    }

    #[test]
    fn kategorik_belirsiz_duzeyler_ham_metin_kalir() {
        use equiset_core::{
            AcceptanceProb, Alfa, AllocationConfig, ColumnSpec, MissingMethod, Tur, encode,
        };
        let mut h = Vec::new();
        for i in 0..30 {
            h.push(s(if i % 2 == 0 { "1.100" } else { "2.200" }));
            h.push(s(if i % 3 == 0 { "1.100" } else { "2.200" }));
        }
        h.push(s("3.300"));
        h.push(s("4.400"));
        h.push(s("yok"));
        let mut p = sayfa(h);
        p.headers = vec!["Kod".into()];
        let sch = suggest(&p);
        let c = &sch.columns[0];
        assert!(matches!(c.ondalik, OndalikCikarim::Belirsiz { .. }));
        assert_eq!(c.tur, Tur::Secenek);
        let adlar: Vec<String> = c
            .levels
            .iter()
            .map(|(k, _)| k.goster(equiset_core::Dil::Tr).into_owned())
            .collect();
        assert!(
            adlar.contains(&"1.100".to_string()) && adlar.contains(&"3.300".to_string()),
            "{adlar:?}"
        );
        let m = c.rare_merge.clone().expect("nadir düzey önerisi");
        assert_eq!(m.from, ["3.300", "4.400", "yok"]);
        // Önerilen birleştirme encode'da hata vermez.
        let cfg = AllocationConfig {
            input_name: "t.xlsx".into(),
            sheet: "S".into(),
            header_row: 1,
            kimlik_sutunu: None,
            columns: vec![ColumnSpec {
                index: 0,
                header: "Kod".into(),
                tur: Tur::Secenek,
                dengelensin: true,
                esit_dagit: false,
                merges: vec![m],
                ondalik_ayirici: Default::default(),
                apa_goster: true,
            }],
            n_t: 2,
            n_c: 2,
            group_labels: ("Deney".into(), "Kontrol".into()),
            p_a: AcceptanceProb::P05,
            alfa: Alfa::A05,
            missing: MissingMethod::MeanIndicator,
            seed: 1,
            created_at_unix_ms: 0,
            dil: equiset_core::Dil::Tr,
        };
        let (mat, _) = encode(&p, &cfg).expect("önerilen birleştirme geçerli");
        assert!(mat.variables[0].levels.contains(&"1.100".into()));
    }
}

mod kimlik_yinelenen {
    use equiset_core::{Cell, ParsedRow, ParsedSheet, Uyari, suggest};

    fn sayfa(kimlikler: &[&str]) -> ParsedSheet {
        ParsedSheet {
            headers: vec!["Kimlik".into()],
            rows: kimlikler
                .iter()
                .enumerate()
                .map(|(i, k)| ParsedRow {
                    excel_row: i as u32 + 2,
                    cells: vec![Cell::String((*k).into())],
                })
                .collect(),
            warnings: vec![],
        }
    }

    fn yinelenen(s: &equiset_core::SheetSchema) -> Vec<&Uyari> {
        s.warnings
            .iter()
            .filter(|u| matches!(u, Uyari::YinelenenKimlik { .. }))
            .collect()
    }

    #[test]
    fn kimlikte_012_ve_12_farkli() {
        let s = suggest(&sayfa(&["012", "12", "K1", "K2"]));
        assert!(s.columns[0].kimlik_adayi);
        assert!(yinelenen(&s).is_empty(), "{:?}", s.warnings);
    }

    #[test]
    fn kimlikte_bosluk_kirpilir() {
        let s = suggest(&sayfa(&["K1", " K1 ", "K2"]));
        assert!(s.columns[0].kimlik_adayi);
        let y = yinelenen(&s);
        assert_eq!(y.len(), 1, "{:?}", s.warnings);
        match y[0] {
            Uyari::YinelenenKimlik { degerler, .. } => {
                assert_eq!(degerler.len(), 1);
                assert_eq!(degerler[0].deger, "K1");
                assert_eq!(degerler[0].satirlar, [2, 3]);
            }
            _ => unreachable!(),
        }
    }
}

mod tur_onerisi {
    use equiset_core::{Cell, ParsedRow, ParsedSheet, SheetSchema, Tur, Uyari, suggest};

    /// Başlıklar ve sütun sütun hücrelerden sayfa.
    fn sayfa(sutunlar: Vec<(&str, Vec<Cell>)>) -> ParsedSheet {
        let n = sutunlar[0].1.len();
        ParsedSheet {
            headers: sutunlar.iter().map(|(h, _)| (*h).into()).collect(),
            rows: (0..n)
                .map(|i| ParsedRow {
                    excel_row: i as u32 + 2,
                    cells: sutunlar.iter().map(|(_, c)| c[i].clone()).collect(),
                })
                .collect(),
            warnings: vec![],
        }
    }

    fn metin(t: &str) -> Cell {
        Cell::String(t.into())
    }

    fn sutun(s: &SheetSchema, ad: &str) -> equiset_core::ColumnSchema {
        s.columns.iter().find(|c| c.header == ad).unwrap().clone()
    }

    fn degisken(n: usize) -> Vec<Cell> {
        (0..n)
            .map(|i| metin(if i % 2 == 0 { "a" } else { "b" }))
            .collect()
    }

    #[test]
    fn bos_sutun_kullanilamaz() {
        let s = suggest(&sayfa(vec![
            ("Grup", degisken(6)),
            ("Boş", vec![Cell::Empty; 6]),
        ]));
        assert_eq!(sutun(&s, "Boş").tur, Tur::Kullanilamaz);
        assert!(s.warnings.contains(&Uyari::BosSutun {
            sutun: "Boş".into()
        }));
    }

    #[test]
    fn sabit_sutun_kullanilamaz() {
        let s = suggest(&sayfa(vec![
            ("Grup", degisken(6)),
            ("Sabit", vec![metin("x"); 6]),
        ]));
        assert_eq!(sutun(&s, "Sabit").tur, Tur::Kullanilamaz);
        assert!(s.warnings.contains(&Uyari::SabitSutun {
            sutun: "Sabit".into()
        }));
    }

    #[test]
    fn tek_dolu_ve_bos_secenek() {
        // Tek dolu değer + boş hücreler herkeste aynı sayılmaz: seçenek önerilir ("Eksik" ayrı
        // seçenek olur, kapalıyken APA tablosuna girer). "Herkeste aynı" (`SabitSutun`) uyarısı
        // yalnızca boş hücresiz tek değerli sütunda verilir (Görev 17).
        let mut tek = vec![metin("Evet"); 6];
        tek[1] = Cell::Empty;
        tek[4] = Cell::Empty;
        let mut tek_sayi = vec![Cell::Float(7.0); 6];
        tek_sayi[2] = Cell::Empty;
        let s = suggest(&sayfa(vec![
            ("Grup", degisken(6)),
            ("Gönüllü", tek),
            ("Puan", tek_sayi),
            ("Sabit", vec![metin("x"); 6]),
        ]));
        assert_eq!(sutun(&s, "Gönüllü").tur, Tur::Secenek);
        assert_eq!(sutun(&s, "Puan").tur, Tur::Secenek);
        assert_eq!(sutun(&s, "Sabit").tur, Tur::Kullanilamaz);
        for ad in ["Gönüllü", "Puan"] {
            assert!(
                !s.warnings.contains(&Uyari::SabitSutun { sutun: ad.into() }),
                "{ad}: tek değer + boş herkeste aynı sayılmaz"
            );
        }
        assert!(s.warnings.contains(&Uyari::SabitSutun {
            sutun: "Sabit".into()
        }));
    }

    #[test]
    fn tarih_sutunu_kullanilamaz() {
        let tarihler: Vec<Cell> = (0..6)
            .map(|i| Cell::DateTime(45000.0 + f64::from(i)))
            .collect();
        let s = suggest(&sayfa(vec![("Grup", degisken(6)), ("Tarih", tarihler)]));
        assert_eq!(sutun(&s, "Tarih").tur, Tur::Kullanilamaz);
    }

    #[test]
    fn yirmiden_fazla_metin_kullanilamaz() {
        // 30 satır, 25 farklı değer (d < n): çok düzeyli uyarısı da çıkar.
        let degerler: Vec<Cell> = (0..30).map(|i| metin(&format!("M{}", i % 25))).collect();
        let s = suggest(&sayfa(vec![
            ("Grup", {
                let mut g = degisken(30);
                g[0] = metin("a");
                g
            }),
            ("Meslek", degerler),
        ]));
        assert_eq!(sutun(&s, "Meslek").tur, Tur::Kullanilamaz);
        assert!(s.warnings.contains(&Uyari::CokDuzeyli {
            sutun: "Meslek".into(),
            duzey_sayisi: 25
        }));
    }

    #[test]
    fn yirmi_duzey_secenek() {
        let degerler: Vec<Cell> = (0..40).map(|i| metin(&format!("M{}", i % 20))).collect();
        let s = suggest(&sayfa(vec![("Grup", degisken(40)), ("Meslek", degerler)]));
        assert_eq!(sutun(&s, "Meslek").tur, Tur::Secenek);
    }

    #[test]
    fn kimlik_onerisi_ayri_alanda() {
        let kimlik: Vec<Cell> = (0..12).map(|i| metin(&format!("K{i}"))).collect();
        let s = suggest(&sayfa(vec![("Kimlik", kimlik), ("Grup", degisken(12))]));
        assert_eq!(s.kimlik_onerisi, Some(0));
        assert!(s.columns[0].kimlik_adayi);
        assert!(!s.columns[1].kimlik_adayi);
        // 12 farklı metin (d <= 20): kimlik olmasaydı seçenek olurdu.
        assert_eq!(s.columns[0].tur, Tur::Secenek);
        assert_eq!(s.columns[1].tur, Tur::Secenek);
    }

    #[test]
    fn kimlik_adayinin_turu_kimliksiz_kurallardan() {
        // 30 farklı kimlik: 20'den fazla değer, kimlik olmasa kullanılamaz olurdu.
        let kimlik: Vec<Cell> = (0..30).map(|i| metin(&format!("K{i}"))).collect();
        let s = suggest(&sayfa(vec![("Kimlik", kimlik), ("Grup", degisken(30))]));
        assert_eq!(s.kimlik_onerisi, Some(0));
        assert_eq!(s.columns[0].tur, Tur::Kullanilamaz);
        // Sayısal kimlik: kimlik olmasa sayı olurdu.
        let sayi: Vec<Cell> = (0..30).map(|i| Cell::Float(f64::from(i) + 1.0)).collect();
        let s = suggest(&sayfa(vec![("No", sayi), ("Grup", degisken(30))]));
        assert_eq!(s.kimlik_onerisi, Some(0));
        assert_eq!(s.columns[0].tur, Tur::Sayi);
    }

    #[test]
    fn kimlik_yoksa_oneri_yok() {
        let s = suggest(&sayfa(vec![
            ("Grup", degisken(6)),
            ("Sabit", vec![metin("x"); 6]),
        ]));
        assert_eq!(s.kimlik_onerisi, None);
        assert!(s.columns.iter().all(|c| !c.kimlik_adayi));
    }
}
