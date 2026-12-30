//! Şablon eşleştirmesi (sentetik veri).
#![allow(dead_code)]

mod senaryolar;

use equiset_core::Role::{Categorical, Id, Numeric, Stratum, Unused};
use equiset_core::config::birlestirmeleri_dogrula;
use equiset_core::{
    AcceptanceProb, Alfa, AllocationConfig, BulunamayanDuzey, Cell, ColumnSpec, EslesenSutun,
    EslesmeDurumu, KimlikCakismasi, LevelMerge, MissingMethod, OndalikAyirici, OndalikCikarim,
    ParsedRow, ParsedSheet, Role, SABLON_SURUMU, Sablon, SablonEslesmesi, SablonSutunu,
    SheetSchema, Tur, analyze_sheet, kalan_kisi, sablon_eslestir, sablon_oku, suggest,
};
use senaryolar::testdata;

/// Bellekte sayfa kurar; `sutunlar[j][i]` = i. satırın j. hücresi.
fn sema(basliklar: &[&str], sutunlar: Vec<Vec<Cell>>) -> SheetSchema {
    let n = sutunlar.first().map_or(0, Vec::len);
    assert!(sutunlar.iter().all(|s| s.len() == n));
    let rows = (0..n)
        .map(|i| ParsedRow {
            excel_row: i as u32 + 2,
            cells: sutunlar.iter().map(|s| s[i].clone()).collect(),
        })
        .collect();
    suggest(&ParsedSheet {
        headers: basliklar.iter().map(|b| b.to_string()).collect(),
        rows,
        warnings: vec![],
    })
}

fn metinler(v: &[&str]) -> Vec<Cell> {
    v.iter().map(|s| Cell::String(s.to_string())).collect()
}

fn kimlikler(n: usize) -> Vec<Cell> {
    (1..=n).map(|i| Cell::String(format!("K{i}"))).collect()
}

fn yaslar(n: usize) -> Vec<Cell> {
    (0..n).map(|i| Cell::Int(20 + i as i64)).collect()
}

/// `n` satır boyunca verilen düzeyleri döngüyle yineler.
fn dongu(duzeyler: &[&str], n: usize) -> Vec<Cell> {
    (0..n)
        .map(|i| Cell::String(duzeyler[i % duzeyler.len()].to_string()))
        .collect()
}

/// Şablon sütunu ve kimlik olup olmadığı (`sablon` `kimlik_sutunu`'nu bundan kurar).
/// v0.3.0 rol kısaltması: `Id` → arayüzün yazdığı gibi kullanılamaz + kapalı ve kimlik.
fn sutun(baslik: &str, rol: Role) -> (SablonSutunu, bool) {
    let (tur, dengelensin, esit_dagit) = match rol {
        Id | Unused => (Some(Tur::Kullanilamaz), false, false),
        Numeric => (Some(Tur::Sayi), true, false),
        Categorical => (Some(Tur::Secenek), true, false),
        Stratum => (Some(Tur::Secenek), true, true),
    };
    (sutun_tur(baslik, tur, dengelensin, esit_dagit), rol == Id)
}

fn sutun_tur(baslik: &str, tur: Option<Tur>, dengelensin: bool, esit_dagit: bool) -> SablonSutunu {
    SablonSutunu {
        baslik: baslik.into(),
        tur,
        dengelensin,
        esit_dagit,
        birlestirmeler: vec![],
        ondalik_ayirici: OndalikAyirici::Otomatik,
        apa_goster: true,
    }
}

fn sablon(sutunlar: Vec<(SablonSutunu, bool)>) -> Sablon {
    let kimlikler: Vec<String> = sutunlar
        .iter()
        .filter(|(_, k)| *k)
        .map(|(s, _)| s.baslik.clone())
        .collect();
    assert!(kimlikler.len() <= 1);
    Sablon {
        sablon_surumu: SABLON_SURUMU,
        kimlik_sutunu: kimlikler.into_iter().next(),
        sutunlar: sutunlar.into_iter().map(|(s, _)| s).collect(),
        p_a: AcceptanceProb::P01,
        alfa: Alfa::A05,
        eksik: MissingMethod::ExcludeRows,
        grup_etiketleri: ("Deney".into(), "Kontrol".into()),
    }
}

fn bul<'a>(e: &'a SablonEslesmesi, baslik: &str) -> &'a EslesenSutun {
    e.sutunlar
        .iter()
        .find(|s| s.baslik == baslik)
        .unwrap_or_else(|| panic!("{baslik} yok"))
}

/// Eşleşen sütunun kodlama rolü (`AllocationConfig::kodlama_rolu` ile aynı türetme).
fn rol(e: &SablonEslesmesi, baslik: &str) -> Role {
    let s = bul(e, baslik);
    if e.kimlik_sutunu == Some(s.index) {
        Id
    } else if !s.dengelensin {
        Unused
    } else if s.esit_dagit {
        Stratum
    } else {
        match s.tur {
            Tur::Sayi => Numeric,
            Tur::Secenek => Categorical,
            Tur::Kullanilamaz => Unused,
        }
    }
}

#[test]
fn uc_grup() {
    let sm = sema(
        &["Kimlik", "Yaş", "Şube"],
        vec![kimlikler(20), yaslar(20), dongu(&["A", "B", "C"], 20)],
    );
    let s = sablon(vec![
        sutun("Kimlik", Id),
        sutun("Yaş", Numeric),
        sutun("Bölüm", Categorical),
    ]);
    let e = sablon_eslestir(&s, &sm);
    assert_eq!(e.sutunlar.len(), 3);
    let dizinler: Vec<u32> = e.sutunlar.iter().map(|s| s.index).collect();
    assert_eq!(dizinler, [0, 1, 2]);
    assert_eq!(bul(&e, "Kimlik").durum, EslesmeDurumu::Eslesen);
    assert_eq!(rol(&e, "Kimlik"), Id);
    assert_eq!(e.kimlik_sutunu, Some(0));
    assert_eq!(bul(&e, "Yaş").durum, EslesmeDurumu::Eslesen);
    assert_eq!(rol(&e, "Yaş"), Numeric);
    let sube = bul(&e, "Şube");
    assert_eq!(sube.durum, EslesmeDurumu::Yeni);
    assert_eq!(sm.columns[2].tur, Tur::Secenek);
    assert!(!sm.columns[2].kimlik_adayi);
    assert_eq!(rol(&e, "Şube"), Categorical);
    assert_eq!(
        (sube.tur, sube.dengelensin, sube.esit_dagit),
        (Tur::Secenek, true, false)
    );
    assert_eq!(sube.ondalik_ayirici, OndalikAyirici::Otomatik);
    assert_eq!(e.dosyada_olmayan, ["Bölüm"]);
    assert!(e.bulunamayan_duzeyler.is_empty());
}

#[test]
fn bosluk_kirpilir() {
    let sm = sema(&["Kimlik", " Yaş "], vec![kimlikler(20), yaslar(20)]);
    let s = sablon(vec![sutun("Kimlik", Id), sutun("Yaş", Numeric)]);
    let e = sablon_eslestir(&s, &sm);
    assert_eq!(e.sutunlar[1].durum, EslesmeDurumu::Eslesen);
    assert_eq!(e.sutunlar[1].baslik, " Yaş ");
    assert!(e.dosyada_olmayan.is_empty());

    // Ters yön: şablon başlığında boşluk.
    let sm = sema(&["Kimlik", "Yaş"], vec![kimlikler(20), yaslar(20)]);
    let s = sablon(vec![sutun("Kimlik", Id), sutun(" Yaş\t", Numeric)]);
    let e = sablon_eslestir(&s, &sm);
    assert_eq!(e.sutunlar[1].durum, EslesmeDurumu::Eslesen);
    assert!(e.dosyada_olmayan.is_empty());
}

#[test]
fn turkce_harf_duyarli() {
    let sm = sema(
        &["Kimlik", "il"],
        vec![kimlikler(20), dongu(&["Ankara", "İzmir"], 20)],
    );
    let s = sablon(vec![sutun("Kimlik", Id), sutun("İl", Categorical)]);
    let e = sablon_eslestir(&s, &sm);
    assert_eq!(bul(&e, "il").durum, EslesmeDurumu::Yeni);
    assert_eq!(e.dosyada_olmayan, ["İl"]);
}

#[test]
fn sayisal_artik_sayisal_degil() {
    let sm = sema(
        &["Kimlik", "Yaş"],
        vec![kimlikler(20), dongu(&["genç", "yaşlı"], 20)],
    );
    assert_eq!(sm.columns[1].tur, Tur::Secenek);
    let s = sablon(vec![sutun("Kimlik", Id), sutun("Yaş", Numeric)]);
    let e = sablon_eslestir(&s, &sm);
    let yas = bul(&e, "Yaş");
    assert_eq!(yas.durum, EslesmeDurumu::GozdenGecir);
    assert_eq!(rol(&e, "Yaş"), Numeric);
    assert_eq!(bul(&e, "Kimlik").durum, EslesmeDurumu::Eslesen);
}

/// Bugünkü kural: şablon `sayi` derken dosya sayı bulmuyorsa (ama sütun kullanılabilir)
/// şablonun ayarları kalır, sütun gözden geçirilir. Dosyanın kimlik önerdiği sütun da öyle.
#[test]
fn eslestirme_sablon_sayi_dosya_sayi_degil_gozden_gecir() {
    let sm = sema(
        &["Kimlik", "Yaş", "Puan"],
        vec![kimlikler(20), dongu(&["genç", "yaşlı"], 20), yaslar(20)],
    );
    let s = sablon(vec![
        sutun("Kimlik", Id),
        sutun("Yaş", Numeric),
        sutun("Puan", Numeric),
    ]);
    let e = sablon_eslestir(&s, &sm);
    let yas = bul(&e, "Yaş");
    assert_eq!(
        (yas.durum, yas.tur, yas.dengelensin, yas.esit_dagit),
        (EslesmeDurumu::GozdenGecir, Tur::Sayi, true, false)
    );
    assert_eq!(bul(&e, "Puan").durum, EslesmeDurumu::Eslesen);

    // Şablonda sayı, dosyada (ilk sütun, hepsi farklı tamsayı) kimlik önerisi: gözden geçir.
    let sm = sema(&["Yaş", "No"], vec![yaslar(20), kimlikler(20)]);
    assert!(sm.columns[0].kimlik_adayi && sm.columns[0].tur == Tur::Sayi);
    let e = sablon_eslestir(&sablon(vec![sutun("Yaş", Numeric)]), &sm);
    assert_eq!(bul(&e, "Yaş").durum, EslesmeDurumu::GozdenGecir);
    assert_eq!(rol(&e, "Yaş"), Numeric);
}

/// Şablonda tür "bilinmiyor" (eski `unused`): tür dosyadan önerilir, sütun kapalı kalır.
#[test]
fn eslestirme_tur_bilinmiyor_dosyadan_onerilir() {
    let sm = sema(
        &["Kimlik", "Yaş", "Şube", "Not"],
        vec![
            kimlikler(20),
            yaslar(20),
            dongu(&["A", "B", "C"], 20),
            vec![Cell::Empty; 20],
        ],
    );
    let s = sablon(vec![
        (sutun_tur("Kimlik", None, false, false), true),
        (sutun_tur("Yaş", None, false, false), false),
        (sutun_tur("Şube", None, false, false), false),
        (sutun_tur("Not", None, false, false), false),
    ]);
    let e = sablon_eslestir(&s, &sm);
    for (baslik, tur) in [
        ("Kimlik", sm.columns[0].tur),
        ("Yaş", Tur::Sayi),
        ("Şube", Tur::Secenek),
        ("Not", Tur::Kullanilamaz),
    ] {
        let c = bul(&e, baslik);
        assert_eq!(
            (c.tur, c.dengelensin, c.esit_dagit, c.durum),
            (tur, false, false, EslesmeDurumu::Eslesen),
            "{baslik}"
        );
    }
    assert_eq!(e.kimlik_sutunu, Some(0));
}

/// Şablondaki `kullanilamaz` eski dosyanın özelliğidir: tür yeni dosyadan önerilir.
#[test]
fn eslestirme_kullanilamaz_sablon_dosyadan_yeniden_onerilir() {
    let sm = sema(
        &["Kimlik", "Yaş", "Şube"],
        vec![kimlikler(20), yaslar(20), dongu(&["A", "B", "C"], 20)],
    );
    let s = sablon(vec![
        sutun("Kimlik", Id),
        sutun("Yaş", Unused),
        sutun("Şube", Unused),
    ]);
    assert_eq!(s.sutunlar[1].tur, Some(Tur::Kullanilamaz));
    let e = sablon_eslestir(&s, &sm);
    let yas = bul(&e, "Yaş");
    assert_eq!(
        (yas.tur, yas.dengelensin, yas.durum),
        (Tur::Sayi, false, EslesmeDurumu::Eslesen)
    );
    let sube = bul(&e, "Şube");
    assert_eq!(
        (sube.tur, sube.dengelensin, sube.durum),
        (Tur::Secenek, false, EslesmeDurumu::Eslesen)
    );
}

/// Şablonda `secenek`/`sayi` + açık (orantılı dağıt dahil), dosya `kullanilamaz` öneriyor
/// (sütun boş ya da sabit): sütun kullanılamaz ve kapalı olur, gözden geçirilir.
#[test]
fn eslestirme_sablon_secenek_dosya_kullanilamaz() {
    let sm = sema(
        &["Kimlik", "Şube", "Yaş", "Okul"],
        vec![
            kimlikler(20),
            vec![Cell::Empty; 20],
            dongu(&["30"], 20),
            dongu(&["A"], 20),
        ],
    );
    for c in &sm.columns[1..] {
        assert_eq!(c.tur, Tur::Kullanilamaz, "önkoşul {}", c.header);
    }
    let s = sablon(vec![
        sutun("Kimlik", Id),
        sutun("Şube", Categorical),
        sutun("Yaş", Numeric),
        sutun("Okul", Stratum),
    ]);
    let e = sablon_eslestir(&s, &sm);
    for baslik in ["Şube", "Yaş", "Okul"] {
        let c = bul(&e, baslik);
        assert_eq!(c.tur, Tur::Kullanilamaz, "{baslik}");
        assert!(!c.dengelensin, "{baslik}");
        assert!(!c.esit_dagit, "{baslik}");
        assert_eq!(c.durum, EslesmeDurumu::GozdenGecir, "{baslik}");
    }
    // Doğrulama kuralı bozulmaz.
    yapilandirma(&e).dogrula().unwrap();
}

/// Tek dolu değer + boş hücreler (sabit sayılmaz): önerisi seçenek. Şablonda kapalı seçenek
/// kapalı seçenek kalır (APA tablosuna girer); şablonda yoksa yeni sütun kapalı başlar.
#[test]
fn tek_dolu_ve_bos_sutun_secenek_kalir() {
    let mut gonullu = dongu(&["Evet"], 20);
    for i in (0..20).step_by(4) {
        gonullu[i] = Cell::Empty;
    }
    let sm = sema(
        &["Kimlik", "Yaş", "Gönüllü", "Katıldı"],
        vec![kimlikler(20), yaslar(20), gonullu.clone(), gonullu],
    );
    assert_eq!(sm.columns[2].tur, Tur::Secenek);
    let s = sablon(vec![
        sutun("Kimlik", Id),
        sutun("Yaş", Numeric),
        (
            sutun_tur("Gönüllü", Some(Tur::Secenek), false, false),
            false,
        ),
    ]);
    let e = sablon_eslestir(&s, &sm);
    let c = bul(&e, "Gönüllü");
    assert_eq!(
        (c.tur, c.dengelensin, c.esit_dagit, c.durum),
        (Tur::Secenek, false, false, EslesmeDurumu::Eslesen)
    );
    let yeni = bul(&e, "Katıldı");
    assert_eq!(
        (yeni.tur, yeni.dengelensin, yeni.durum),
        (Tur::Secenek, false, EslesmeDurumu::Yeni)
    );
    yapilandirma(&e).dogrula().unwrap();
}

/// Review Focus 2: v0.3.0 sonuç xlsx'i şablon olarak okunur; fikstürde `unused` olan
/// "Öğrenim düzeyi" yeni dosyada tarih: `kullanilamaz`, kapalı, hatasız.
#[test]
fn v030_xlsx_unused_tarih_kullanilamaz_onerilir() {
    let s = sablon_oku(&testdata("surumler/v0.3.0-ornek-kucuk-sonuc.xlsx")).unwrap();
    let ogrenim = s
        .sutunlar
        .iter()
        .find(|c| c.baslik == "Öğrenim düzeyi")
        .unwrap();
    assert_eq!((ogrenim.tur, ogrenim.dengelensin), (None, false));

    let bayt = tarihli_kitap();
    let sm = analyze_sheet(&bayt, "Katılımcılar", 1).unwrap();
    assert_eq!(sm.headers[3], "Öğrenim düzeyi");
    let e = sablon_eslestir(&s, &sm);
    let o = bul(&e, "Öğrenim düzeyi");
    assert_eq!(
        (o.tur, o.dengelensin, o.esit_dagit, o.durum),
        (Tur::Kullanilamaz, false, false, EslesmeDurumu::Eslesen)
    );
    assert_eq!(rol(&e, "Yaş"), Numeric);
    assert_eq!(rol(&e, "Cinsiyet"), Categorical);
    assert_eq!(e.kimlik_sutunu, Some(0));
    assert_eq!(e.alfa, Alfa::A05);
    assert!(e.dosyada_olmayan.is_empty());
    yapilandirma(&e).dogrula().unwrap();
}

/// `ornek-kucuk.xlsx` başlıklarıyla, "Öğrenim düzeyi" sütunu tarih olan sentetik kitap.
fn tarihli_kitap() -> Vec<u8> {
    use rust_xlsxwriter::{ExcelDateTime, Format, Workbook};
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    ws.set_name("Katılımcılar").unwrap();
    let tarih = Format::new().set_num_format("yyyy-mm-dd");
    for (j, b) in ["Kimlik", "Yaş", "Cinsiyet", "Öğrenim düzeyi", "İl", "Şube"]
        .iter()
        .enumerate()
    {
        ws.write_string(0, j as u16, *b).unwrap();
    }
    for i in 1..=20u32 {
        ws.write_string(i, 0, format!("K{i}")).unwrap();
        ws.write_number(i, 1, f64::from(20 + i)).unwrap();
        ws.write_string(i, 2, ["Kadın", "Erkek"][i as usize % 2])
            .unwrap();
        let d = ExcelDateTime::from_ymd(2026, 1, (i % 28 + 1) as u8).unwrap();
        ws.write_datetime_with_format(i, 3, &d, &tarih).unwrap();
        ws.write_string(i, 4, ["Ankara", "İzmir"][i as usize % 2])
            .unwrap();
        ws.write_string(i, 5, ["A", "B", "C"][i as usize % 3])
            .unwrap();
    }
    wb.save_to_buffer().unwrap()
}

/// Eşleşmeden kurulan yapılandırma (arayüzün kuracağı gibi).
fn yapilandirma(e: &SablonEslesmesi) -> AllocationConfig {
    AllocationConfig {
        input_name: "x.xlsx".into(),
        sheet: "S".into(),
        header_row: 1,
        kimlik_sutunu: e.kimlik_sutunu,
        columns: spec_ler(e),
        n_t: 2,
        n_c: 2,
        group_labels: e.grup_etiketleri.clone(),
        p_a: e.p_a,
        alfa: e.alfa,
        missing: e.eksik,
        seed: 1,
        created_at_unix_ms: 0,
        dil: equiset_core::Dil::Tr,
    }
}

#[test]
fn yeni_sutun_oneriyle() {
    let mut durum = dongu(&["A", "B"], 38);
    durum.extend(metinler(&["C", "D"]));
    let sm = sema(&["Kimlik", "Durum"], vec![kimlikler(40), durum]);
    let oneri = sm.columns[1]
        .rare_merge
        .clone()
        .expect("nadir öneri beklenir");
    let s = sablon(vec![sutun("Kimlik", Id)]);
    let e = sablon_eslestir(&s, &sm);
    let d = bul(&e, "Durum");
    assert_eq!(d.durum, EslesmeDurumu::Yeni);
    assert_eq!(rol(&e, "Durum"), Categorical);
    assert_eq!(d.birlestirmeler, vec![oneri]);

    // Önerisi olmayan yeni sütunda birleştirme yok.
    let sm = sema(
        &["Kimlik", "Durum"],
        vec![kimlikler(40), dongu(&["A", "B"], 40)],
    );
    let e = sablon_eslestir(&s, &sm);
    assert!(bul(&e, "Durum").birlestirmeler.is_empty());
}

fn ogrenim_sablonu(from: &[&str]) -> Sablon {
    sablon(vec![
        sutun("Kimlik", Id),
        (
            SablonSutunu {
                birlestirmeler: vec![
                    LevelMerge {
                        from: from.iter().map(|s| (*s).into()).collect(),
                        to: "Lisansüstü".into(),
                    },
                    LevelMerge {
                        from: vec!["Lise".into(), "Ortaokul".into()],
                        to: "Okul".into(),
                    },
                ],
                ..sutun("Öğrenim düzeyi", Categorical).0
            },
            false,
        ),
    ])
}

#[test]
fn bulunamayan_duzey() {
    let sm = sema(
        &["Kimlik", "Öğrenim düzeyi"],
        vec![
            kimlikler(20),
            dongu(&["Lisans", "Yüksek lisans", "Lise", "Ortaokul"], 20),
        ],
    );
    let s = ogrenim_sablonu(&["Doktora", "Yüksek lisans"]);
    let e = sablon_eslestir(&s, &sm);
    assert_eq!(
        e.bulunamayan_duzeyler,
        vec![BulunamayanDuzey {
            sutun: "Öğrenim düzeyi".into(),
            duzeyler: vec!["Doktora".into()],
        }]
    );
    let o = bul(&e, "Öğrenim düzeyi");
    assert_eq!(o.durum, EslesmeDurumu::Eslesen);
    assert_eq!(o.birlestirmeler.len(), 2);
    assert_eq!(o.birlestirmeler[0].from, ["Yüksek lisans"]);
    assert_eq!(o.birlestirmeler[0].to, "Lisansüstü");
    assert_eq!(o.birlestirmeler[1].from, ["Lise", "Ortaokul"]);
}

#[test]
fn bosalan_birlestirme_duser() {
    let sm = sema(
        &["Kimlik", "Öğrenim düzeyi"],
        vec![
            kimlikler(20),
            dongu(&["Lisans", "Ön lisans", "Lise", "Ortaokul"], 20),
        ],
    );
    let s = ogrenim_sablonu(&["Doktora", "Yüksek lisans"]);
    let e = sablon_eslestir(&s, &sm);
    let o = bul(&e, "Öğrenim düzeyi");
    assert_eq!(o.birlestirmeler.len(), 1);
    assert_eq!(o.birlestirmeler[0].to, "Okul");
    assert!(birlestirmeleri_dogrula(&o.baslik, &o.birlestirmeler).is_ok());
    assert_eq!(
        e.bulunamayan_duzeyler,
        vec![BulunamayanDuzey {
            sutun: "Öğrenim düzeyi".into(),
            duzeyler: vec!["Doktora".into(), "Yüksek lisans".into()],
        }]
    );
}

#[test]
fn sayisal_sutunda_birlestirme_korunur() {
    // `levels` boş (sayısal öneri): birleştirmeler olduğu gibi kalır, rapor edilmez.
    let sm = sema(&["Kimlik", "Yaş"], vec![kimlikler(20), yaslar(20)]);
    assert!(sm.columns[1].levels.is_empty());
    let mut yas = sutun("Yaş", Categorical);
    yas.0.birlestirmeler = vec![LevelMerge {
        from: vec!["99".into(), "98".into()],
        to: "Yaşlı".into(),
    }];
    let s = sablon(vec![sutun("Kimlik", Id), yas.clone()]);
    let e = sablon_eslestir(&s, &sm);
    assert_eq!(bul(&e, "Yaş").birlestirmeler, yas.0.birlestirmeler);
    assert!(e.bulunamayan_duzeyler.is_empty());
}

#[test]
fn ayirici_yalniz_belirsizde() {
    let virgullu = metinler(&[
        "1,5", "2,25", "3,75", "4,5", "5,5", "6,25", "7,5", "8,5", "9,5", "10,5", "11,5", "12,5",
    ]);
    let belirsiz = metinler(&[
        "1.234", "2.345", "3.456", "4.567", "5.678", "6.789", "7.891", "8.912", "9.123", "1.111",
        "2.222", "3.333",
    ]);
    let sm = sema(
        &["Kimlik", "Kesin", "Belirsiz"],
        vec![kimlikler(12), virgullu, belirsiz],
    );
    assert!(matches!(sm.columns[1].ondalik, OndalikCikarim::Kesin(_)));
    assert!(matches!(
        sm.columns[2].ondalik,
        OndalikCikarim::Belirsiz { .. }
    ));
    let mut kesin = sutun("Kesin", Numeric);
    kesin.0.ondalik_ayirici = OndalikAyirici::Nokta;
    let mut bel = sutun("Belirsiz", Numeric);
    bel.0.ondalik_ayirici = OndalikAyirici::Nokta;
    let s = sablon(vec![sutun("Kimlik", Id), kesin, bel]);
    let e = sablon_eslestir(&s, &sm);
    assert_eq!(bul(&e, "Kesin").ondalik_ayirici, OndalikAyirici::Otomatik);
    assert_eq!(bul(&e, "Belirsiz").ondalik_ayirici, OndalikAyirici::Nokta);
}

#[test]
fn ayarlar_kopyalanir() {
    let sm = sema(&["Kimlik"], vec![kimlikler(20)]);
    let mut s = sablon(vec![sutun("Kimlik", Id)]);
    s.p_a = AcceptanceProb::P001;
    s.eksik = MissingMethod::ExcludeRows;
    s.grup_etiketleri = ("Müdahale".into(), "Bekleme".into());
    s.alfa = Alfa::A001;
    let e = sablon_eslestir(&s, &sm);
    assert_eq!(e.p_a, s.p_a);
    assert_eq!(e.alfa, s.alfa);
    assert_eq!(e.eksik, s.eksik);
    assert_eq!(e.grup_etiketleri, s.grup_etiketleri);
}

/// v0.1.0–v0.3.0 sonuç dosyaları ve v0.2.0/v0.3.0 şablon JSON'ları aynı dosyayla aynı eşleşmeyi
/// verir: v0.3.0'daki rollerin karşılığı; `unused`'ların türü dosyadan önerilir.
#[test]
fn v010_sonucu_eslesir() {
    let sm = analyze_sheet(&testdata("ornek-kucuk.xlsx"), "Katılımcılar", 1).unwrap();
    for ad in [
        "surumler/v0.1.0-ornek-kucuk-sonuc.xlsx",
        "surumler/v0.2.0-ornek-kucuk-sonuc.xlsx",
        "surumler/v0.3.0-ornek-kucuk-sonuc.xlsx",
        "surumler/v0.2.0-sablon.json",
        "surumler/v0.3.0-sablon.json",
    ] {
        let s = sablon_oku(&testdata(ad)).unwrap();
        let e = sablon_eslestir(&s, &sm);
        assert_eq!(e.sutunlar.len(), sm.headers.len(), "{ad}");
        for c in &e.sutunlar {
            assert_eq!(c.durum, EslesmeDurumu::Eslesen, "{ad}: {}", c.baslik);
        }
        let roller: Vec<Role> = sm.headers.iter().map(|h| rol(&e, h)).collect();
        assert_eq!(
            roller,
            [Id, Numeric, Categorical, Unused, Unused, Unused],
            "{ad}"
        );
        let turler: Vec<Tur> = e.sutunlar.iter().skip(3).map(|c| c.tur).collect();
        let oneriler: Vec<Tur> = sm.columns.iter().skip(3).map(|c| c.tur).collect();
        assert_eq!(turler, oneriler, "{ad}");
        assert!(e.dosyada_olmayan.is_empty(), "{ad}");
        assert!(e.bulunamayan_duzeyler.is_empty(), "{ad}");
        assert_eq!(e.alfa, Alfa::A05, "{ad}");
        yapilandirma(&e).dogrula().unwrap();
    }
}

#[test]
fn durum_serde_snake_case() {
    assert_eq!(
        serde_json::to_string(&EslesmeDurumu::GozdenGecir).unwrap(),
        "\"gozden_gecir\""
    );
}

/// Eşleştirme sonucundan sütunlar (alanlar olduğu gibi).
fn spec_ler(e: &SablonEslesmesi) -> Vec<ColumnSpec> {
    e.sutunlar
        .iter()
        .map(|c| ColumnSpec {
            index: c.index,
            header: c.baslik.clone(),
            tur: c.tur,
            dengelensin: c.dengelensin,
            esit_dagit: c.esit_dagit,
            merges: c.birlestirmeler.clone(),
            ondalik_ayirici: c.ondalik_ayirici,
            apa_goster: c.apa_goster,
        })
        .collect()
}

#[test]
fn kimlik_cakismasi_geri_cekilir() {
    // Şablonda "Kimlik" = Id; dosyada ayrıca benzersiz bir "Sıra no" (öneri: Id) var.
    let sm = sema(
        &["Sıra no", "Kimlik", "Yaş"],
        vec![
            (1..=20).map(|i| Cell::Int(i as i64)).collect(),
            kimlikler(20),
            yaslar(20),
        ],
    );
    assert!(
        sm.columns[0].kimlik_adayi,
        "önkoşul: Sıra no için öneri kimlik"
    );
    let s = sablon(vec![sutun("Kimlik", Id), sutun("Yaş", Numeric)]);
    let e = sablon_eslestir(&s, &sm);
    let yeni = bul(&e, "Sıra no");
    assert_eq!(yeni.durum, EslesmeDurumu::GozdenGecir);
    assert_eq!(rol(&e, "Sıra no"), Unused);
    assert!(!yeni.dengelensin);
    // Geri çekilen öneride kimlik şablonunkidir.
    assert_eq!(e.kimlik_sutunu, Some(1));
    assert_eq!(rol(&e, "Kimlik"), Id);
    assert_eq!(
        e.kimlik_cakismasi,
        Some(KimlikCakismasi {
            sablondaki: "Kimlik".into(),
            yeni: "Sıra no".into(),
            geri_cekildi: true
        })
    );
    kalan_denetle(&sm, &e);
}

#[test]
fn kimlik_cakismasi_sablon_kimligi_dosyada_yok() {
    let sm = sema(&["Sıra no", "Yaş"], vec![kimlikler(20), yaslar(20)]);
    assert!(sm.columns[0].kimlik_adayi);
    let s = sablon(vec![sutun("Kimlik", Id), sutun("Yaş", Numeric)]);
    let e = sablon_eslestir(&s, &sm);
    let yeni = bul(&e, "Sıra no");
    assert_eq!(yeni.durum, EslesmeDurumu::GozdenGecir);
    assert_eq!(rol(&e, "Sıra no"), Id);
    assert_eq!(e.kimlik_sutunu, Some(0));
    assert_eq!(
        e.kimlik_cakismasi,
        Some(KimlikCakismasi {
            sablondaki: "Kimlik".into(),
            yeni: "Sıra no".into(),
            geri_cekildi: false
        })
    );
    assert_eq!(e.dosyada_olmayan, ["Kimlik"]);
    kalan_denetle(&sm, &e);
}

#[test]
fn kimlik_cakismasi_yoksa_kayit_yok() {
    let sm = sema(&["Sıra no", "Yaş"], vec![kimlikler(20), yaslar(20)]);
    let s = sablon(vec![sutun("Yaş", Numeric)]);
    let e = sablon_eslestir(&s, &sm);
    assert!(sm.columns[0].kimlik_adayi);
    assert_eq!(rol(&e, "Sıra no"), Id);
    assert_eq!(e.kimlik_sutunu, Some(0));
    assert_eq!(bul(&e, "Sıra no").durum, EslesmeDurumu::Yeni);
    assert_eq!(e.kimlik_cakismasi, None);
}

/// Eşleştirme sonucunda en çok bir kimlik olur ve kurulan ColumnSpec'lerle `kalan_kisi` çalışır.
fn kalan_denetle(sm: &SheetSchema, e: &SablonEslesmesi) {
    let n = 20;
    let sayfa = ParsedSheet {
        headers: sm.headers.clone(),
        rows: (0..n)
            .map(|i| ParsedRow {
                excel_row: i as u32 + 2,
                cells: sm
                    .headers
                    .iter()
                    .map(|h| match h.as_str() {
                        "Yaş" => Cell::Int(20 + i as i64),
                        "Sıra no" => Cell::Int(i as i64 + 1),
                        _ => Cell::String(format!("K{}", i + 1)),
                    })
                    .collect(),
            })
            .collect(),
        warnings: vec![],
    };
    let k = kalan_kisi(&sayfa, &spec_ler(e), MissingMethod::MeanIndicator).unwrap();
    assert_eq!(k.kalan, n as u32);
    yapilandirma(e).dogrula().unwrap();
}
