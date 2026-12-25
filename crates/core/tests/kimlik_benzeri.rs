//! Kimlik benzeri sütunlar ve "APA tablosunda göster" (`apa_goster`) alanının saklanması
//! (spec §13, Görev 18; sentetik veri, sahte numaralar). Kimlik benzeri: bütün dolu hücreler
//! ondalıksız, hepsi farklı ve her biri en az 9 basamaklı (baştaki sıfır dahil).

use equiset_core::{
    AcceptanceProb, Alfa, AllocationConfig, Cell, ColumnSpec, EslesmeDurumu, MissingMethod,
    OndalikAyirici, ParsedRow, ParsedSheet, Sablon, SablonEslesmesi, SheetSchema, Tur,
    sablon_eslestir, sablon_oku, sablon_yaz, suggest,
};

const N: usize = 20;

/// Bellekte sayfa kurar; ilk sütun "Kimlik" (K1…K20), sonra verilen sütunlar.
fn sema(sutunlar: &[(&str, Vec<Cell>)]) -> SheetSchema {
    let mut basliklar = vec!["Kimlik".to_string()];
    basliklar.extend(sutunlar.iter().map(|(b, _)| b.to_string()));
    let rows = (0..N)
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

fn benzer_mi(s: &SheetSchema, baslik: &str) -> bool {
    s.columns
        .iter()
        .find(|c| c.header == baslik)
        .unwrap_or_else(|| panic!("{baslik} yok"))
        .kimlik_benzeri
}

/// Sahte TC kimlik numaraları (11 basamak; Excel sayısı gibi `Float`).
fn tc() -> Vec<Cell> {
    (0..N)
        .map(|i| Cell::Float(10_000_000_000.0 + (i as f64) * 7_919.0))
        .collect()
}

/// Sahte cep telefonları, baştaki sıfırla metin: "0532…" (11 basamak).
fn telefon_sifirli() -> Vec<Cell> {
    (0..N)
        .map(|i| Cell::String(format!("0532{:07}", 1_000_000 + i * 37)))
        .collect()
}

/// Sahte cep telefonları, sıfırsız sayı: "532…" (10 basamak).
fn telefon_sayi() -> Vec<Cell> {
    (0..N)
        .map(|i| Cell::Int(5_320_000_000 + i as i64 * 53))
        .collect()
}

/// Sahte 10 haneli öğrenci numaraları.
fn ogrenci_no() -> Vec<Cell> {
    (0..N)
        .map(|i| Cell::Int(2_021_100_000 + i as i64))
        .collect()
}

fn gelir() -> Vec<Cell> {
    (0..N)
        .map(|i| Cell::Int(100_000 + i as i64 * 1_013))
        .collect()
}

#[test]
fn kimlik_benzeri_sutunlar() {
    let s = sema(&[
        ("TC", tc()),
        ("Cep", telefon_sifirli()),
        ("Telefon", telefon_sayi()),
        ("Öğrenci numarası", ogrenci_no()),
    ]);
    for b in ["TC", "Cep", "Telefon", "Öğrenci numarası"] {
        assert!(benzer_mi(&s, b), "{b}");
    }
    // "Kimlik" (K1…) metin: 9 basamak kuralı dışı; ama her değeri farklı seçenek olduğu için
    // Görev 20 kuralıyla kimlik benzeri (kimlik olmaktan çıkarılırsa tabloya girmez).
    assert!(benzer_mi(&s, "Kimlik"));
}

#[test]
fn gercek_olcumler_kimlik_benzeri_degil() {
    let tepki: Vec<Cell> = (0..N)
        .map(|i| Cell::Float(0.512 + i as f64 * 0.01))
        .collect();
    let on_test: Vec<Cell> = (0..N).map(|i| Cell::Int((i % 9) as i64)).collect();
    let s = sema(&[
        ("Gelir", gelir()),
        ("Tepki süresi", tepki),
        ("Ön test", on_test),
    ]);
    for b in ["Gelir", "Tepki süresi", "Ön test"] {
        assert!(!benzer_mi(&s, b), "{b}");
    }
}

#[test]
fn tek_hucre_kurali_bozar() {
    let mut tekrar = tc();
    tekrar[5] = tekrar[4].clone();
    let mut kisa = tc();
    kisa[7] = Cell::Int(12_345_678);
    let mut ondalikli = tc();
    ondalikli[3] = Cell::Float(12_345_678_901.5);
    let mut kisa_metin = telefon_sifirli();
    kisa_metin[2] = Cell::String("05321234".into());
    let s = sema(&[
        ("Tekrar", tekrar),
        ("Kısa", kisa),
        ("Ondalıklı", ondalikli),
        ("Kısa metin", kisa_metin),
    ]);
    for b in ["Tekrar", "Kısa", "Ondalıklı"] {
        assert!(!benzer_mi(&s, b), "{b}");
    }
    // "Kısa metin": 9 basamak kuralını bozar ama metin sütunudur, 20 değerin hepsi farklı bir
    // seçenektir; Görev 20 kuralıyla yine kimlik benzeri.
    assert!(benzer_mi(&s, "Kısa metin"));
}

#[test]
fn bos_hucreler_ve_sifirli_dokuz_basamak() {
    let mut bosluklu = tc();
    bosluklu[0] = Cell::Empty;
    bosluklu[9] = Cell::Empty;
    // Baştaki sıfır basamak sayılır: "012345678" 9 basamak.
    let dokuz: Vec<Cell> = (0..N)
        .map(|i| Cell::String(format!("0{:08}", 12_345_600 + i)))
        .collect();
    let bos = vec![Cell::Empty; N];
    let s = sema(&[("Boşluklu", bosluklu), ("Dokuz", dokuz), ("Boş", bos)]);
    assert!(benzer_mi(&s, "Boşluklu"));
    assert!(benzer_mi(&s, "Dokuz"));
    assert!(!benzer_mi(&s, "Boş"));
}

fn spec(index: u32, header: &str, tur: Tur, dengelensin: bool, apa_goster: bool) -> ColumnSpec {
    ColumnSpec {
        index,
        header: header.into(),
        tur,
        dengelensin,
        esit_dagit: false,
        merges: vec![],
        ondalik_ayirici: OndalikAyirici::Otomatik,
        apa_goster,
    }
}

fn yapilandirma(columns: Vec<ColumnSpec>) -> AllocationConfig {
    AllocationConfig {
        input_name: "x.xlsx".into(),
        sheet: "S".into(),
        header_row: 1,
        kimlik_sutunu: Some(0),
        columns,
        n_t: 10,
        n_c: 10,
        group_labels: ("Deney".into(), "Kontrol".into()),
        p_a: AcceptanceProb::P01,
        alfa: Alfa::A05,
        missing: MissingMethod::MeanIndicator,
        seed: 1,
        created_at_unix_ms: 0,
        dil: equiset_core::Dil::Tr,
    }
}

fn bul(e: &SablonEslesmesi, b: &str) -> (Tur, bool, bool, EslesmeDurumu) {
    let x = e
        .sutunlar
        .iter()
        .find(|x| x.baslik == b)
        .unwrap_or_else(|| panic!("{b} yok"));
    (x.tur, x.dengelensin, x.apa_goster, x.durum)
}

/// Şablon gidiş-dönüşü seçimi iki yönde korur: kural kapalı önerse de kullanıcının gösterdiği
/// kimlik benzeri sütun (TC) gösterilir; kullanıcının gizlediği sıradan sütun (Gelir) gizli
/// kalır. `tur` korunur (§4.2 değişmez). Şablonda olmayan yeni sütun kuralın önerisini alır.
#[test]
fn sablon_gidis_donusu_secimi_korur() {
    let s = sema(&[
        ("TC", tc()),
        ("Telefon", telefon_sayi()),
        ("Gelir", gelir()),
        ("Yaş", (0..N).map(|i| Cell::Int(20 + i as i64)).collect()),
        ("Cep", telefon_sifirli()),
        ("Okul no", ogrenci_no()),
    ]);
    let c = yapilandirma(vec![
        spec(0, "Kimlik", Tur::Secenek, false, true),
        spec(1, "TC", Tur::Sayi, false, true),
        spec(2, "Telefon", Tur::Sayi, false, false),
        spec(3, "Gelir", Tur::Sayi, false, false),
        spec(4, "Yaş", Tur::Sayi, true, true),
    ]);
    c.dogrula().unwrap();
    let sablon = Sablon::yapilandirmadan(&c, Alfa::A05);
    let metin = sablon_yaz(&sablon).unwrap();
    assert!(metin.contains("\"apa_goster\": false"), "{metin}");
    let okunan = sablon_oku(metin.as_bytes()).unwrap();
    assert_eq!(okunan, sablon);
    let e = sablon_eslestir(&okunan, &s);
    use EslesmeDurumu::{Eslesen, Yeni};
    assert_eq!(bul(&e, "TC"), (Tur::Sayi, false, true, Eslesen));
    assert_eq!(bul(&e, "Telefon"), (Tur::Sayi, false, false, Eslesen));
    assert_eq!(bul(&e, "Gelir"), (Tur::Sayi, false, false, Eslesen));
    assert_eq!(bul(&e, "Yaş"), (Tur::Sayi, true, true, Eslesen));
    // Yeni sütunlar: kimlik benzeri → kapalı başlar ve gizli önerilir (proje sahibi kararı,
    // 18 Aralık 2026). "Cep" ≤ 20 satırda seçenek önerilir.
    let cep = bul(&e, "Cep");
    assert_eq!((cep.1, cep.2, cep.3), (false, false, Yeni));
    assert_eq!(bul(&e, "Okul no"), (Tur::Sayi, false, false, Yeni));
    assert!(bul(&e, "Kimlik").2);
}

/// Kayıtlı şablon kendi seçimiyle açılır: açık (dengelenen) kaydedilmiş kimlik benzeri sütun açık
/// gelir; kural yalnızca şablonda olmayan sütunda uygulanır.
#[test]
fn acik_kaydedilen_kimlik_benzeri_sutun_acik_gelir() {
    let s = sema(&[("TC", tc()), ("Telefon", telefon_sayi())]);
    let c = yapilandirma(vec![
        spec(0, "Kimlik", Tur::Secenek, false, true),
        spec(1, "TC", Tur::Sayi, true, true),
    ]);
    c.dogrula().unwrap();
    let metin = sablon_yaz(&Sablon::yapilandirmadan(&c, Alfa::A05)).unwrap();
    let e = sablon_eslestir(&sablon_oku(metin.as_bytes()).unwrap(), &s);
    assert_eq!(
        bul(&e, "TC"),
        (Tur::Sayi, true, true, EslesmeDurumu::Eslesen)
    );
    assert_eq!(
        bul(&e, "Telefon"),
        (Tur::Sayi, false, false, EslesmeDurumu::Yeni)
    );
}

/// Alanı olmayan sürüm 2 yapılandırma/şablon JSON'u (v0.3.1 öncesi geliştirme dosyaları):
/// `apa_goster` varsayılanı `true`.
#[test]
fn alan_yoksa_varsayilan_goster() {
    let j = r#"{"index":2,"header":"Telefon","tur":"sayi","dengelensin":false,
        "esit_dagit":false,"merges":[],"ondalik_ayirici":"otomatik"}"#;
    let c: ColumnSpec = serde_json::from_str(j).unwrap();
    assert!(c.apa_goster);
    let s = r#"{"sablon_surumu":2,"kimlik_sutunu":"Kimlik","sutunlar":[
        {"baslik":"Kimlik","tur":"secenek","dengelensin":false,"esit_dagit":false,
         "birlestirmeler":[],"ondalik_ayirici":"otomatik"},
        {"baslik":"Telefon","tur":"sayi","dengelensin":false,"esit_dagit":false,
         "birlestirmeler":[],"ondalik_ayirici":"otomatik"}],
        "p_a":"0.05","alfa":"0.05","eksik":"mean_indicator","grup_etiketleri":["Deney","Kontrol"]}"#;
    let sablon = sablon_oku(s.as_bytes()).unwrap();
    assert!(sablon.sutunlar.iter().all(|c| c.apa_goster));
    let e = sablon_eslestir(&sablon, &sema(&[("Telefon", telefon_sayi())]));
    assert_eq!(
        bul(&e, "Telefon"),
        (Tur::Sayi, false, true, EslesmeDurumu::Eslesen)
    );
}

/// Sürüm 1 şablonunda kapalı (`unused`) kimlik benzeri sütun: tür dosyadan önerilir, "göster";
/// kural eski dosyadan gelen sütunu kendiliğinden gizlemez.
#[test]
fn surum1_sablonu_kimlik_benzeri_sutunu_gizlemez() {
    let s = sema(&[("Telefon", telefon_sayi())]);
    let v1 = r#"{"sablon_surumu":1,"sutunlar":[
        {"baslik":"Kimlik","rol":"id","birlestirmeler":[],"ondalik_ayirici":"otomatik"},
        {"baslik":"Telefon","rol":"unused","birlestirmeler":[],"ondalik_ayirici":"otomatik"}],
        "p_a":"0.05","eksik":"mean_indicator","grup_etiketleri":["Deney","Kontrol"]}"#;
    let e = sablon_eslestir(&sablon_oku(v1.as_bytes()).unwrap(), &s);
    assert_eq!(
        bul(&e, "Telefon"),
        (Tur::Sayi, false, true, EslesmeDurumu::Eslesen)
    );
}

/// v0.3.0 sonuç dosyası şablon olarak: bütün sütunlarda "göster".
#[test]
fn v030_sonucu_goster() {
    let bayt = std::fs::read(
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../testdata/surumler/v0.3.0-ornek-kucuk-sonuc.xlsx"),
    )
    .unwrap();
    let s = sablon_oku(&bayt).unwrap();
    assert!(!s.sutunlar.is_empty());
    assert!(s.sutunlar.iter().all(|c| c.apa_goster));
}
