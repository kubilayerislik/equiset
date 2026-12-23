//! Her değeri farklı seçenek sütunları kimlik benzeridir (spec §13 ek karar, Görev 20).
//! Sentetik veri: açıkça sahte ad, e-posta ve telefon.

use equiset_core::{Cell, ParsedRow, ParsedSheet, SheetSchema, Tur, suggest};

/// Bellekte `n` satırlık sayfa kurar; ilk sütun "Kimlik" (K1…), sonra verilen sütunlar.
fn sema(n: usize, sutunlar: &[(&str, Vec<Cell>)]) -> SheetSchema {
    let mut basliklar = vec!["Kimlik".to_string()];
    basliklar.extend(sutunlar.iter().map(|(b, _)| b.to_string()));
    let rows = (0..n)
        .map(|i| {
            let mut cells = vec![Cell::String(format!("K{}", i + 1))];
            cells.extend(sutunlar.iter().map(|(_, s)| s[i].clone()));
            ParsedRow {
                excel_row: i as u32 + 2,
                cells,
            }
        })
        .collect();
    suggest(&ParsedSheet {
        headers: basliklar,
        rows,
        warnings: vec![],
    })
}

fn sutun<'a>(s: &'a SheetSchema, b: &str) -> &'a equiset_core::ColumnSchema {
    s.columns
        .iter()
        .find(|c| c.header == b)
        .unwrap_or_else(|| panic!("{b} yok"))
}

fn ad_soyad(n: usize) -> Vec<Cell> {
    (0..n)
        .map(|i| Cell::String(format!("Sahte Kişi{i} Deneme{i}")))
        .collect()
}
fn eposta(n: usize) -> Vec<Cell> {
    (0..n)
        .map(|i| Cell::String(format!("sahte{i}@ornek.invalid")))
        .collect()
}
fn telefon_arti(n: usize) -> Vec<Cell> {
    (0..n)
        .map(|i| Cell::String(format!("+90 555 000 {:02} {:02}", i / 10, i % 10 + 10)))
        .collect()
}
fn cinsiyet(n: usize) -> Vec<Cell> {
    (0..n)
        .map(|i| Cell::String(["Kadın", "Erkek", "Diğer"][i % 3].to_string()))
        .collect()
}
fn on_test(n: usize) -> Vec<Cell> {
    (0..n).map(|i| Cell::Int((i % 9) as i64)).collect()
}

fn uc_sutun(n: usize) -> SheetSchema {
    sema(
        n,
        &[
            ("Ad soyad", ad_soyad(n)),
            ("E-posta", eposta(n)),
            ("Telefon", telefon_arti(n)),
            ("Cinsiyet", cinsiyet(n)),
            ("Ön test", on_test(n)),
        ],
    )
}

#[test]
fn on_bes_kisilik_listede_ad_eposta_telefon_kimlik_benzeri() {
    let s = uc_sutun(15);
    for b in ["Ad soyad", "E-posta", "Telefon"] {
        let c = sutun(&s, b);
        assert_eq!(c.tur, Tur::Secenek, "{b}");
        assert!(c.kimlik_benzeri, "{b}");
        assert!(!c.kimlik_adayi, "{b}");
    }
}

#[test]
fn yirmiden_cok_satirda_da_tabloya_girmez() {
    let s = uc_sutun(25);
    for b in ["Ad soyad", "E-posta", "Telefon"] {
        let c = sutun(&s, b);
        // 25 farklı değer (> 20): kesin sonuç kullanılamaz; kural yalnızca seçenek önerisine
        // uygulandığı için kimlik benzeri işareti yoktur. Türü kullanılamaz olan sütun APA
        // tablosuna girmez (tabloya yalnızca sayı ve seçenek girer).
        assert_eq!(c.tur, Tur::Kullanilamaz, "{b}");
        assert!(!c.kimlik_benzeri, "{b}");
        assert!(!matches!(c.tur, Tur::Sayi | Tur::Secenek), "{b}");
    }
}

#[test]
fn cinsiyet_ve_on_test_etkilenmez() {
    let s = uc_sutun(15);
    let c = sutun(&s, "Cinsiyet");
    assert_eq!(c.tur, Tur::Secenek);
    assert!(!c.kimlik_benzeri);
    let o = sutun(&s, "Ön test");
    assert!(!o.kimlik_benzeri);
}

#[test]
fn bos_hucreler_sayilmaz_ama_hepsi_farkli_olmali() {
    let mut ad = ad_soyad(15);
    ad[2] = Cell::Empty;
    ad[9] = Cell::String("   ".into());
    let mut tekrar = ad_soyad(15);
    tekrar[7] = tekrar[3].clone();
    let s = sema(15, &[("Ad", ad), ("Tekrar", tekrar)]);
    assert!(sutun(&s, "Ad").kimlik_benzeri);
    assert!(!sutun(&s, "Tekrar").kimlik_benzeri);
}

#[test]
fn tek_dolu_hucre_ve_tek_deger_arti_bos_degismez() {
    let mut tek = vec![Cell::Empty; 15];
    tek[4] = Cell::String("Sahte Tek".into());
    // Görev 17: tek değer + boş hücreler seçenektir, kimlik benzeri değil.
    let mut sabit = vec![Cell::Empty; 15];
    for i in [0, 3, 5, 8] {
        sabit[i] = Cell::String("Evet".into());
    }
    let s = sema(15, &[("Tek", tek), ("Gönüllü", sabit)]);
    for b in ["Tek", "Gönüllü"] {
        let c = sutun(&s, b);
        assert_eq!(c.tur, Tur::Secenek, "{b}");
        assert!(!c.kimlik_benzeri, "{b}");
    }
}

/// Proje sahibi kararı (18 Aralık 2026): her seçeneği tek kişide olan sütun gerçek bir özellik olsa
/// da (3 kişi, 3 şube) gizli başlar; tabloda n = 1'lik satırlar anlamsız olur ve kişiyi tanınır kılar.
#[test]
fn uc_kisi_uc_sube_gizli_baslar() {
    let sube = vec![
        Cell::String("Ankara".into()),
        Cell::String("İzmir".into()),
        Cell::String("Bursa".into()),
    ];
    let s = sema(3, &[("Şube", sube)]);
    let c = sutun(&s, "Şube");
    assert_eq!(c.tur, Tur::Secenek);
    assert!(c.kimlik_benzeri);
}

#[test]
fn kimlik_adayi_sutun_da_isaretlenir() {
    // İlk sütun K1…K15 kimlik önerilir; kimlik olmaktan çıkarılırsa tabloya girmemeli.
    let s = sema(15, &[("Ad", ad_soyad(15))]);
    let k = sutun(&s, "Kimlik");
    assert!(k.kimlik_adayi);
    assert!(k.kimlik_benzeri);
}
