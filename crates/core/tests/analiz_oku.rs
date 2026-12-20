//! Analiz modu, Görev 1: sonuç dosyasını okuma ve sonuç sütunu (sentetik veri).
//!
//! Fikstürler `testdata/surumler/`'deki v0.1.0, v0.2.0 ve v0.3.0 `ornek_kucuk` sonuç dosyalarıdır
//! (25 satır; 10 deney, 10 kontrol, 5 atanmadı; kimlik sütunu "Kimlik"). Sonuç sütunu test içinde
//! Atama sayfasına eklenir; diğer sayfalar değerleriyle aynen kopyalanır.

use calamine::{Data, Reader, Xlsx, open_workbook_from_rs};
use equiset_core::analiz::{
    AnalizAlfa, AnalizDosyasi, AnalizHatasi, B, BLOK, BLOK_SAYISI, HISTOGRAM_SINIF, KUCUK_GRUP,
    ON_CEKIM_DENEME, ON_CEKIM_KABUL, SatirNoNedeni, SonucTuru, analiz_dosyasi_oku, onerilen_tur,
    sonuc_degerleri,
};
use equiset_core::{Cell, Grup};
use rust_xlsxwriter::Workbook;
use sha2::{Digest, Sha256};
use std::io::Cursor;
use std::path::PathBuf;

const V010: &str = "v0.1.0-ornek-kucuk-sonuc.xlsx";
const V020: &str = "v0.2.0-ornek-kucuk-sonuc.xlsx";
const V030: &str = "v0.3.0-ornek-kucuk-sonuc.xlsx";
/// `Satır no` sütunu: altı özgün sütundan sonra (0 tabanlı 6).
const SATIR_NO: usize = 6;
/// `Grup` sütunu (0 tabanlı 7).
const GRUP: usize = 7;

fn fikstur(ad: &str) -> Vec<u8> {
    let yol = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/surumler")
        .join(ad);
    std::fs::read(&yol).unwrap_or_else(|e| panic!("{}: {e}", yol.display()))
}

/// Çalışma kitabının bütün sayfaları, sırasıyla; ızgara (0, 0)'dan başlar.
fn kitap_oku(xlsx: &[u8]) -> Vec<(String, Vec<Vec<Data>>)> {
    let mut kitap: Xlsx<_> = open_workbook_from_rs(Cursor::new(xlsx)).unwrap();
    let mut sayfalar = Vec::new();
    for ad in kitap.sheet_names() {
        let aralik = kitap.worksheet_range(&ad).unwrap();
        let mut izgara: Vec<Vec<Data>> = Vec::new();
        if let Some((r0, c0)) = aralik.start() {
            for (r, c, d) in aralik.used_cells() {
                let (r, c) = (r0 as usize + r, c0 as usize + c);
                if izgara.len() <= r {
                    izgara.resize(r + 1, Vec::new());
                }
                if izgara[r].len() <= c {
                    izgara[r].resize(c + 1, Data::Empty);
                }
                izgara[r][c] = d.clone();
            }
        }
        sayfalar.push((ad, izgara));
    }
    sayfalar
}

/// Sayfaları değerleriyle yazar (biçimler kopyalanmaz).
fn kitap_yaz(sayfalar: &[(String, Vec<Vec<Data>>)]) -> Vec<u8> {
    let mut wb = Workbook::new();
    for (ad, izgara) in sayfalar {
        let ws = wb.add_worksheet();
        ws.set_name(ad).unwrap();
        for (r, satir) in izgara.iter().enumerate() {
            for (c, d) in satir.iter().enumerate() {
                let (r, c) = (r as u32, c as u16);
                match d {
                    Data::Empty | Data::Error(_) => {}
                    Data::String(s) => {
                        ws.write_string(r, c, s).unwrap();
                    }
                    Data::Float(f) => {
                        ws.write_number(r, c, *f).unwrap();
                    }
                    Data::Int(i) => {
                        ws.write_number(r, c, *i as f64).unwrap();
                    }
                    Data::Bool(b) => {
                        ws.write_boolean(r, c, *b).unwrap();
                    }
                    Data::DateTime(t) => {
                        ws.write_number(r, c, t.as_f64()).unwrap();
                    }
                    Data::DateTimeIso(s) | Data::DurationIso(s) => {
                        ws.write_string(r, c, s).unwrap();
                    }
                }
            }
        }
    }
    wb.save_to_buffer().unwrap()
}

/// Bir sayfanın ızgarasını (başlık satırı dahil) değiştirir; diğer sayfalar aynen kopyalanır.
fn sayfa_degistir(xlsx: &[u8], sayfa: &str, f: impl FnOnce(&mut Vec<Vec<Data>>)) -> Vec<u8> {
    let mut sayfalar = kitap_oku(xlsx);
    let (_, izgara) = sayfalar
        .iter_mut()
        .find(|(ad, _)| ad == sayfa)
        .unwrap_or_else(|| panic!("{sayfa} yok"));
    f(izgara);
    kitap_yaz(&sayfalar)
}

fn atama_degistir(xlsx: &[u8], f: impl FnOnce(&mut Vec<Vec<Data>>)) -> Vec<u8> {
    sayfa_degistir(xlsx, "Atama", f)
}

fn veri(c: &Cell) -> Data {
    match c {
        Cell::Empty => Data::Empty,
        Cell::String(s) => Data::String(s.clone()),
        Cell::Float(f) => Data::Float(*f),
        Cell::Int(i) => Data::Int(*i),
        Cell::Bool(b) => Data::Bool(*b),
        diger => panic!("testte kullanılmıyor: {diger:?}"),
    }
}

/// Atama sayfasının en sağına bir sütun ekler; `degerler[i]`, i. veri satırının (dosya
/// sırasıyla) hücresidir.
fn sutun_ekle(xlsx: &[u8], baslik: &str, degerler: &[Cell]) -> Vec<u8> {
    atama_degistir(xlsx, |izgara| {
        assert_eq!(izgara.len() - 1, degerler.len(), "satır sayısı");
        let genislik = izgara.iter().map(Vec::len).max().unwrap();
        for satir in izgara.iter_mut() {
            satir.resize(genislik, Data::Empty);
        }
        izgara[0].push(Data::String(baslik.to_string()));
        for (satir, d) in izgara[1..].iter_mut().zip(degerler) {
            satir.push(veri(d));
        }
    })
}

/// Parametreler'deki bir anahtarın (A sütunu) değeri (C sütunu).
fn parametre(xlsx: &[u8], anahtar: &str) -> String {
    let sayfalar = kitap_oku(xlsx);
    let (_, izgara) = sayfalar
        .iter()
        .find(|(ad, _)| ad == "Parametreler")
        .unwrap();
    izgara
        .iter()
        .find(|s| matches!(s.first(), Some(Data::String(a)) if a == anahtar))
        .map(|s| s[2].to_string())
        .unwrap_or_else(|| panic!("{anahtar} yok"))
}

fn parametre_degistir(xlsx: &[u8], anahtar: &str, deger: &str) -> Vec<u8> {
    sayfa_degistir(xlsx, "Parametreler", |izgara| {
        let satir = izgara
            .iter_mut()
            .find(|s| matches!(s.first(), Some(Data::String(a)) if a == anahtar))
            .unwrap();
        satir[2] = Data::String(deger.to_string());
    })
}

/// Dosya sırasıyla Grup etiketleri (veri satırları).
fn grup_etiketleri(xlsx: &[u8]) -> Vec<String> {
    let sayfalar = kitap_oku(xlsx);
    sayfalar[0].1[1..]
        .iter()
        .map(|s| s[GRUP].to_string())
        .collect()
}

fn sayilar(n: usize) -> Vec<Cell> {
    (0..n).map(|i| Cell::Float(10.0 + i as f64 * 0.5)).collect()
}

fn oku(xlsx: &[u8]) -> AnalizDosyasi {
    analiz_dosyasi_oku(xlsx).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn sabitler() {
    assert_eq!((B, BLOK, BLOK_SAYISI), (10_000, 100, 100));
    assert_eq!((ON_CEKIM_KABUL, ON_CEKIM_DENEME), (100, 100_000));
    assert_eq!((HISTOGRAM_SINIF, KUCUK_GRUP), (40, 3));
    assert_eq!(AnalizAlfa::Bes.value(), 0.05);
    assert_eq!(AnalizAlfa::Bir.value(), 0.01);
    assert_eq!(AnalizAlfa::default(), AnalizAlfa::Bes);
    assert_eq!(serde_json::to_string(&AnalizAlfa::Bes).unwrap(), "\"0.05\"");
    assert_eq!(serde_json::to_string(&AnalizAlfa::Bir).unwrap(), "\"0.01\"");
    assert_eq!(
        serde_json::from_str::<AnalizAlfa>("\"0.01\"").unwrap(),
        AnalizAlfa::Bir
    );
    assert!(serde_json::from_str::<AnalizAlfa>("\"0.001\"").is_err());
}

fn surum_okunur(ad: &str) {
    let ham = fikstur(ad);
    let b = sutun_ekle(&ham, "Kaygı", &sayilar(25));
    let d = oku(&b);
    assert_eq!(d.adaylar, ["Kaygı"], "{ad}");
    assert_eq!(d.aday_hucreleri.len(), 1, "{ad}");
    let n: usize = parametre(&b, "n_toplam").parse().unwrap();
    assert_eq!(d.sayfa.rows.len(), n, "{ad}");
    assert_eq!(d.aday_hucreleri[0].len(), n, "{ad}");
    assert_eq!(d.gruplar.len(), n, "{ad}");
    assert_eq!(d.kimlikler.len(), n, "{ad}");
    // Özgün sütunlar: dört ek sütun yok.
    assert_eq!(
        d.sayfa.headers,
        ["Kimlik", "Yaş", "Cinsiyet", "Öğrenim düzeyi", "İl", "Şube"],
        "{ad}"
    );
    assert!(d.sayfa.rows.iter().all(|r| r.cells.len() == 6), "{ad}");
    // `excel_row = Satır no`; başlık 1. satırda olduğundan 2..=26.
    let satirlar: Vec<u32> = d.sayfa.rows.iter().map(|r| r.excel_row).collect();
    assert_eq!(satirlar, (2..=26).collect::<Vec<u32>>(), "{ad}");
    // Gruplar Grup sütunundan; Parametreler'deki atamayla aynı (kimse eksik veriden düşmedi).
    assert_eq!(d.gruplar, d.parametreler.atama.gruplar, "{ad}");
    assert_eq!(d.gruplar.iter().filter(|g| **g == Grup::Deney).count(), 10);
    assert_eq!(
        d.gruplar.iter().filter(|g| **g == Grup::Kontrol).count(),
        10
    );
    // Kimlik sütunu var: metni.
    assert_eq!(d.kimlikler[0], "K001", "{ad}");
    assert_eq!(d.kimlikler[24], "K025", "{ad}");
    // Dosyanın SHA-256'sı (küçük harfli onaltılık).
    let ozet: String = Sha256::digest(&b)
        .iter()
        .map(|x| format!("{x:02x}"))
        .collect();
    assert_eq!(d.dosya_sha256, ozet, "{ad}");
}

#[test]
fn v030_okunur() {
    surum_okunur(V030);
}

#[test]
fn v020_okunur() {
    surum_okunur(V020);
}

#[test]
fn v010_desteklenmiyor() {
    let b = sutun_ekle(&fikstur(V010), "Kaygı", &sayilar(25));
    let e = analiz_dosyasi_oku(&b).unwrap_err();
    assert!(
        matches!(&e, AnalizHatasi::AnalizSurumDesteklenmiyor { surum } if surum == "0.1.0"),
        "{e:?}"
    );
}

/// `arac_surumu`'nun ön sürüm eki sayısal kısma göre karşılaştırılır; 0.2.0'dan küçük her sürüm
/// desteklenmez.
#[test]
fn surum_karsilastirma() {
    let b = sutun_ekle(&fikstur(V030), "Kaygı", &sayilar(25));
    for s in ["0.3.1-dev", "0.2.0", "0.2.0-dev", "1.0.0", "0.10.0"] {
        let x = parametre_degistir(&b, "arac_surumu", s);
        analiz_dosyasi_oku(&x).unwrap_or_else(|e| panic!("{s}: {e}"));
    }
    for s in ["0.1.9", "0.1.0-dev", "0.0.1"] {
        let x = parametre_degistir(&b, "arac_surumu", s);
        let e = analiz_dosyasi_oku(&x).unwrap_err();
        assert!(
            matches!(&e, AnalizHatasi::AnalizSurumDesteklenmiyor { surum } if surum == s),
            "{s}: {e:?}"
        );
    }
}

/// Review Focus 2: Atama sayfası başka bir sütuna göre sıralanıp kaydedilmiş; `Satır no` ile
/// özgün sıra geri kurulur.
#[test]
fn siralanmis_dosya_ayni() {
    let degerler: Vec<Cell> = (0..25)
        .map(|i| {
            if i % 7 == 3 {
                Cell::Empty
            } else {
                Cell::Float(i as f64 * 1.25)
            }
        })
        .collect();
    let sirali = sutun_ekle(&fikstur(V030), "Kaygı", &degerler);
    let ters = atama_degistir(&sirali, |izgara| izgara[1..].reverse());
    assert_ne!(grup_etiketleri(&sirali), grup_etiketleri(&ters));
    let a = oku(&sirali);
    let b = oku(&ters);
    assert_eq!(a.sayfa, b.sayfa);
    assert_eq!(a.gruplar, b.gruplar);
    assert_eq!(a.aday_hucreleri, b.aday_hucreleri);
    assert_eq!(a.adaylar, b.adaylar);
    assert_eq!(a.kimlikler, b.kimlikler);
    assert_eq!(a.parametreler, b.parametreler);
    let ya = sonuc_degerleri(&a, "Kaygı", SonucTuru::Sayi).unwrap();
    let yb = sonuc_degerleri(&b, "Kaygı", SonucTuru::Sayi).unwrap();
    assert_eq!(ya.y, yb.y);
}

#[test]
fn satir_no_bozuk() {
    let b = sutun_ekle(&fikstur(V030), "Kaygı", &sayilar(25));
    let durumlar: [(&str, Data, SatirNoNedeni); 4] = [
        // 3. veri satırına (Excel 4. satır) 1. satırın değeri: yinelenen.
        ("yinelenen", Data::Float(2.0), SatirNoNedeni::Yinelenen),
        (
            "sifir",
            Data::Float(0.0),
            SatirNoNedeni::PozitifTamSayiDegil,
        ),
        (
            "kesirli",
            Data::Float(4.5),
            SatirNoNedeni::PozitifTamSayiDegil,
        ),
        (
            "metin",
            Data::String("dört".into()),
            SatirNoNedeni::PozitifTamSayiDegil,
        ),
    ];
    for (ad, deger, neden) in durumlar {
        let x = atama_degistir(&b, |izgara| izgara[3][SATIR_NO] = deger.clone());
        let e = analiz_dosyasi_oku(&x).unwrap_err();
        match &e {
            AnalizHatasi::AnalizSatirNo {
                satir,
                neden: n,
                deger: d,
            } => {
                assert_eq!(*satir, 4, "{ad}");
                assert_eq!(*n, neden, "{ad}");
                assert_eq!(d, &deger.to_string(), "{ad}");
            }
            diger => panic!("{ad}: {diger:?}"),
        }
    }
    // Boş `Satır no` da pozitif tam sayı değildir.
    let x = atama_degistir(&b, |izgara| izgara[5][SATIR_NO] = Data::Empty);
    assert!(matches!(
        analiz_dosyasi_oku(&x).unwrap_err(),
        AnalizHatasi::AnalizSatirNo {
            satir: 6,
            neden: SatirNoNedeni::PozitifTamSayiDegil,
            ..
        }
    ));
}

/// Silinmiş satır bu görevde durmaz (Görev 2'de yeniden üretimde yakalanır).
#[test]
fn silinmis_satir_okunur() {
    let b = sutun_ekle(&fikstur(V030), "Kaygı", &sayilar(25));
    let x = atama_degistir(&b, |izgara| {
        izgara.remove(4);
    });
    let d = oku(&x);
    assert_eq!(d.sayfa.rows.len(), 24);
    assert!(!d.sayfa.rows.iter().any(|r| r.excel_row == 5));
}

#[test]
fn bos_sayilmaz() {
    let ham = fikstur(V030);
    let etiketler = grup_etiketleri(&ham);
    // İlk deney satırı (K001) boş: `None`.
    let mut degerler = sayilar(25);
    degerler[0] = Cell::Empty;
    let d = oku(&sutun_ekle(&ham, "Kaygı", &degerler));
    assert_eq!(etiketler[0], "Deney");
    let s = sonuc_degerleri(&d, "Kaygı", SonucTuru::Sayi).unwrap();
    assert_eq!(s.y.len(), 25);
    assert_eq!(s.y[0], None);
    assert_eq!(s.y[1], Some(10.5));

    // "NA", "-" ve metin olarak yazılmış "12": sayı değil; kimlik ve değerle listelenir.
    let atananlar: Vec<usize> = (0..25).filter(|&i| etiketler[i] != "Atanmadı").collect();
    let mut degerler = sayilar(25);
    for (k, m) in [(0, "NA"), (1, "-"), (2, "12")] {
        degerler[atananlar[k]] = Cell::String(m.into());
    }
    let d = oku(&sutun_ekle(&ham, "Kaygı", &degerler));
    let e = sonuc_degerleri(&d, "Kaygı", SonucTuru::Sayi).unwrap_err();
    let beklenen: Vec<(String, String)> = [(0, "NA"), (1, "-"), (2, "12")]
        .iter()
        .map(|&(k, m)| (format!("K{:03}", atananlar[k] + 1), m.to_string()))
        .collect();
    match &e {
        AnalizHatasi::AnalizSayiDegil { hucreler, kalan } => {
            assert_eq!(hucreler, &beklenen);
            assert_eq!(*kalan, 0);
        }
        diger => panic!("{diger:?}"),
    }
}

/// En çok 20 hücre listelenir; kalanların yalnızca sayısı verilir. Atanan 25 kişi için Atama
/// sayfasına beş deney satırı eklenir (Görev 1'de sayılar denetlenmez).
#[test]
fn sayi_degil_en_cok_yirmi() {
    let x = atama_degistir(&fikstur(V030), |izgara| {
        let ornek = izgara[1].clone();
        for k in 0..5u32 {
            let mut s = ornek.clone();
            s[0] = Data::String(format!("E{k}"));
            s[SATIR_NO] = Data::Float(f64::from(100 + k));
            izgara.push(s);
        }
    });
    let d = oku(&sutun_ekle(
        &x,
        "Kaygı",
        &vec![Cell::String("yok".into()); 30],
    ));
    let e = sonuc_degerleri(&d, "Kaygı", SonucTuru::Sayi).unwrap_err();
    match &e {
        AnalizHatasi::AnalizSayiDegil { hucreler, kalan } => {
            assert_eq!(hucreler.len(), 20);
            assert_eq!(*kalan, 5);
            assert_eq!(hucreler[0], ("K001".to_string(), "yok".to_string()));
        }
        diger => panic!("{diger:?}"),
    }
}

/// Kimlik sütunu yoksa listede kimlik yerine `Satır no` yazılır.
#[test]
fn kimliksiz_satir_no() {
    let b = sutun_ekle(&fikstur(V030), "Kaygı", &sayilar(25));
    let d = oku(&kimliksiz(&b));
    assert_eq!(d.parametreler.config.kimlik_sutunu, None);
    assert_eq!(d.kimlikler[0], "2");
    assert_eq!(d.kimlikler[24], "26");
}

/// Parametreler JSON'unda (sürüm 1) kimlik sütununun rolünü `unused` yapar.
fn kimliksiz(xlsx: &[u8]) -> Vec<u8> {
    sayfa_degistir(xlsx, "Parametreler", |izgara| {
        for satir in izgara.iter_mut() {
            if let Some(Data::String(a)) = satir.first()
                && a.starts_with("yapilandirma_json_")
                && let Data::String(m) = &satir[2]
            {
                satir[2] = Data::String(m.replacen("\"role\":\"id\"", "\"role\":\"unused\"", 1));
            }
        }
    })
}

#[test]
fn evet_hayir() {
    let ham = fikstur(V030);
    let etiketler = grup_etiketleri(&ham);
    let atanan_ilk = etiketler.iter().position(|e| e != "Atanmadı").unwrap();

    // Yalnızca 0 ve 1: Evet/hayır önerilir.
    let sifir_bir: Vec<Cell> = (0..25)
        .map(|i| {
            if i % 3 == 0 {
                Cell::Empty
            } else {
                Cell::Float((i % 2) as f64)
            }
        })
        .collect();
    let d = oku(&sutun_ekle(&ham, "Olay", &sifir_bir));
    assert_eq!(onerilen_tur(&d.aday_hucreleri[0]), SonucTuru::EvetHayir);
    let s = sonuc_degerleri(&d, "Olay", SonucTuru::EvetHayir).unwrap();
    assert!(s.y.iter().flatten().all(|&v| v == 0.0 || v == 1.0));
    // Tür kullanıcının seçimidir: 0/1 sütunu sayı olarak da okunur.
    sonuc_degerleri(&d, "Olay", SonucTuru::Sayi).unwrap();

    // Başka sayılar: Sayı önerilir.
    assert_eq!(onerilen_tur(&sayilar(25)), SonucTuru::Sayi);
    assert_eq!(onerilen_tur(&[Cell::Empty, Cell::Empty]), SonucTuru::Sayi);
    assert_eq!(
        onerilen_tur(&[Cell::Float(0.0), Cell::String("1".into())]),
        SonucTuru::Sayi
    );

    // Evet/hayır seçiliyken 2: iki değerli kod.
    let mut bir_iki = sifir_bir.clone();
    bir_iki[atanan_ilk] = Cell::Float(2.0);
    let d = oku(&sutun_ekle(&ham, "Olay", &bir_iki));
    assert_eq!(onerilen_tur(&d.aday_hucreleri[0]), SonucTuru::Sayi);
    let e = sonuc_degerleri(&d, "Olay", SonucTuru::EvetHayir).unwrap_err();
    match &e {
        AnalizHatasi::AnalizIkiDegerliKod { hucreler, kalan } => {
            assert_eq!(hucreler, &[(etiketler_kimlik(atanan_ilk), "2".to_string())]);
            assert_eq!(*kalan, 0);
        }
        diger => panic!("{diger:?}"),
    }

    // "Evet"/"Hayır" metni, Sayı seçiliyken: sayı değil.
    let metin: Vec<Cell> = (0..25)
        .map(|i| Cell::String(if i % 2 == 0 { "Evet" } else { "Hayır" }.into()))
        .collect();
    let d = oku(&sutun_ekle(&ham, "Olay", &metin));
    assert!(matches!(
        sonuc_degerleri(&d, "Olay", SonucTuru::Sayi).unwrap_err(),
        AnalizHatasi::AnalizSayiDegil { .. }
    ));
}

fn etiketler_kimlik(i: usize) -> String {
    format!("K{:03}", i + 1)
}

/// `Atanmadı` satırlarındaki dolu sonuçlar sayılır, `y`'ye girmez; sayı olmasalar da analiz
/// durmaz (spec §4.1 madde 9).
#[test]
fn atanmayan_degerli() {
    let ham = fikstur(V030);
    let etiketler = grup_etiketleri(&ham);
    let atanmayan: Vec<usize> = (0..25).filter(|&i| etiketler[i] == "Atanmadı").collect();
    assert_eq!(atanmayan.len(), 5);
    let mut degerler = sayilar(25);
    degerler[atanmayan[0]] = Cell::String("NA".into());
    degerler[atanmayan[1]] = Cell::Empty;
    let d = oku(&sutun_ekle(&ham, "Kaygı", &degerler));
    let s = sonuc_degerleri(&d, "Kaygı", SonucTuru::Sayi).unwrap();
    assert_eq!(s.atanmayan_degerli, 4);
    assert_eq!(s.y.len(), 25);
    for (i, y) in s.y.iter().enumerate() {
        if atanmayan.contains(&i) {
            assert_eq!(*y, None, "{i}");
        } else {
            assert_eq!(*y, Some(10.0 + i as f64 * 0.5), "{i}");
        }
    }
}

/// Review Focus 5: birden fazla eklenmiş sütun; hepsi aday olur, kullanıcı birini seçer.
#[test]
fn birden_fazla_aday() {
    let b = sutun_ekle(&fikstur(V030), "Ön test", &sayilar(25));
    let b = sutun_ekle(&b, "Son test", &sayilar(25));
    let d = oku(&b);
    assert_eq!(d.adaylar, ["Ön test", "Son test"]);
    assert_eq!(d.aday_hucreleri.len(), 2);
    sonuc_degerleri(&d, "Son test", SonucTuru::Sayi).unwrap();
    // Aday olmayan sütun adı çağıranın hatasıdır.
    assert!(matches!(
        sonuc_degerleri(&d, "Yaş", SonucTuru::Sayi).unwrap_err(),
        AnalizHatasi::IcHata(_)
    ));
}

/// Review Focus 5: özgün sütunların arasına eklenmiş sütun aday olmaz; Atama sayfasının sütunları
/// aracın yazdığı sırada olmadığından dosya ile tasarım uyuşmaz.
#[test]
fn ozgun_sutunlar_arasina_eklenmis() {
    let x = atama_degistir(&fikstur(V030), |izgara| {
        izgara[0].insert(3, Data::String("Kaygı".into()));
        for satir in &mut izgara[1..] {
            satir.insert(3, Data::Float(1.0));
        }
    });
    let e = analiz_dosyasi_oku(&x).unwrap_err();
    assert!(
        matches!(&e, AnalizHatasi::AnalizYenidenUretilemedi { neden } if neden.contains("Öğrenim düzeyi")),
        "{e:?}"
    );
}

/// Tanınmayan grup etiketi yeniden üretilemez.
#[test]
fn taninmayan_grup_etiketi() {
    let b = sutun_ekle(&fikstur(V030), "Kaygı", &sayilar(25));
    let x = atama_degistir(&b, |izgara| izgara[2][GRUP] = Data::String("Deneme".into()));
    assert!(matches!(
        analiz_dosyasi_oku(&x).unwrap_err(),
        AnalizHatasi::AnalizYenidenUretilemedi { .. }
    ));
}

#[test]
fn hata_iletileri_turkce() {
    let b = sutun_ekle(&fikstur(V010), "Kaygı", &sayilar(25));
    let ileti = analiz_dosyasi_oku(&b).unwrap_err().to_string();
    assert!(ileti.contains("0.1.0"), "{ileti}");
    assert!(ileti.contains("desteklenmiyor"), "{ileti}");
}
