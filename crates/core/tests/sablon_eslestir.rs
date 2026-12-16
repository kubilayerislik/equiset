//! Şablon eşleştirmesi (sentetik veri).
#![allow(dead_code)]

mod senaryolar;

use equiset_core::Role::{Categorical, Id, Numeric, Unused};
use equiset_core::config::birlestirmeleri_dogrula;
use equiset_core::{
    AcceptanceProb, BulunamayanDuzey, Cell, ColumnSpec, EslesmeDurumu, KimlikCakismasi, LevelMerge,
    MissingMethod, OndalikAyirici, OndalikCikarim, ParsedRow, ParsedSheet, Role, SABLON_SURUMU,
    Sablon, SablonEslesmesi, SablonSutunu, SheetSchema, Tur, analyze_sheet, kalan_kisi,
    sablon_eslestir, sablon_oku, suggest,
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

fn sutun(baslik: &str, rol: Role) -> SablonSutunu {
    SablonSutunu {
        baslik: baslik.into(),
        rol,
        birlestirmeler: vec![],
        ondalik_ayirici: OndalikAyirici::Otomatik,
    }
}

fn sablon(sutunlar: Vec<SablonSutunu>) -> Sablon {
    Sablon {
        sablon_surumu: SABLON_SURUMU,
        sutunlar,
        p_a: AcceptanceProb::P01,
        eksik: MissingMethod::ExcludeRows,
        grup_etiketleri: ("Deney".into(), "Kontrol".into()),
    }
}

fn bul<'a>(e: &'a SablonEslesmesi, baslik: &str) -> &'a equiset_core::EslesenSutun {
    e.sutunlar
        .iter()
        .find(|s| s.baslik == baslik)
        .unwrap_or_else(|| panic!("{baslik} yok"))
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
    assert_eq!(bul(&e, "Kimlik").rol, Id);
    assert_eq!(bul(&e, "Yaş").durum, EslesmeDurumu::Eslesen);
    assert_eq!(bul(&e, "Yaş").rol, Numeric);
    let sube = bul(&e, "Şube");
    assert_eq!(sube.durum, EslesmeDurumu::Yeni);
    assert_eq!(sm.columns[2].tur, Tur::Secenek);
    assert!(!sm.columns[2].kimlik_adayi);
    assert_eq!(sube.rol, Categorical);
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
    assert_eq!(yas.rol, Numeric);
    assert_eq!(bul(&e, "Kimlik").durum, EslesmeDurumu::Eslesen);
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
    assert_eq!(d.rol, Categorical);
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
        SablonSutunu {
            baslik: "Öğrenim düzeyi".into(),
            rol: Categorical,
            birlestirmeler: vec![
                LevelMerge {
                    from: from.iter().map(|s| s.to_string()).collect(),
                    to: "Lisansüstü".into(),
                },
                LevelMerge {
                    from: vec!["Lise".into(), "Ortaokul".into()],
                    to: "Okul".into(),
                },
            ],
            ondalik_ayirici: OndalikAyirici::Otomatik,
        },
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
    yas.birlestirmeler = vec![LevelMerge {
        from: vec!["99".into(), "98".into()],
        to: "Yaşlı".into(),
    }];
    let s = sablon(vec![sutun("Kimlik", Id), yas.clone()]);
    let e = sablon_eslestir(&s, &sm);
    assert_eq!(bul(&e, "Yaş").birlestirmeler, yas.birlestirmeler);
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
    kesin.ondalik_ayirici = OndalikAyirici::Nokta;
    let mut bel = sutun("Belirsiz", Numeric);
    bel.ondalik_ayirici = OndalikAyirici::Nokta;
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
    let e = sablon_eslestir(&s, &sm);
    assert_eq!(e.p_a, s.p_a);
    assert_eq!(e.eksik, s.eksik);
    assert_eq!(e.grup_etiketleri, s.grup_etiketleri);
}

#[test]
#[ignore = "v0.3.1 Görev 2/4: sürüm 1 (role alanlı) sonuç dosyası çevirisi gelene kadar okunamaz"]
fn v010_sonucu_eslesir() {
    let s = sablon_oku(&testdata("surumler/v0.1.0-ornek-kucuk-sonuc.xlsx")).unwrap();
    let sm = analyze_sheet(&testdata("ornek-kucuk.xlsx"), "Katılımcılar", 1).unwrap();
    let e = sablon_eslestir(&s, &sm);
    assert_eq!(e.sutunlar.len(), sm.headers.len());
    for c in &e.sutunlar {
        assert_eq!(c.durum, EslesmeDurumu::Eslesen, "{}", c.baslik);
    }
    let roller: Vec<Role> = e.sutunlar.iter().map(|c| c.rol).collect();
    assert_eq!(roller, [Id, Numeric, Categorical, Unused, Unused, Unused]);
    assert!(e.dosyada_olmayan.is_empty());
    assert!(e.bulunamayan_duzeyler.is_empty());
}

#[test]
fn durum_serde_snake_case() {
    assert_eq!(
        serde_json::to_string(&EslesmeDurumu::GozdenGecir).unwrap(),
        "\"gozden_gecir\""
    );
}

/// Eşleştirme sonucundan sütunlar; en çok bir kimlik olmalı (`senaryolar::kimlik` denetler).
fn spec_ler(e: &SablonEslesmesi) -> Vec<ColumnSpec> {
    let roller: Vec<Role> = e.sutunlar.iter().map(|c| c.rol).collect();
    senaryolar::kimlik(&roller);
    e.sutunlar
        .iter()
        .map(|c| ColumnSpec {
            merges: c.birlestirmeler.clone(),
            ondalik_ayirici: c.ondalik_ayirici,
            ..senaryolar::sutun(c.index, c.baslik.clone(), c.rol)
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
    assert_eq!(yeni.rol, Unused);
    assert_eq!(e.sutunlar.iter().filter(|c| c.rol == Id).count(), 1);
    assert_eq!(bul(&e, "Kimlik").rol, Id);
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
    assert_eq!(yeni.rol, Id);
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
    assert_eq!(bul(&e, "Sıra no").rol, Id);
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
}
