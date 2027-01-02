//! Analiz modu, Görev 2: atamanın yeniden üretilmesi ve M denetimi (sentetik veri).
//!
//! Fikstürler `testdata/surumler/`'deki v0.2.0 ve v0.3.0 `ornek_kucuk` sonuç dosyalarıdır (25
//! satır; 10 deney, 10 kontrol, 5 atanmadı). Bir test, tarih sütunlu girdiyi test içinde atayıp
//! sonuç dosyasını kendisi yazar. Sonuç sütunu Atama sayfasına test içinde eklenir; diğer sayfalar
//! değerleriyle aynen kopyalanır.
//!
//! Karşılaştırma tam üç denetimdir, bu sırayla (proje sahibi, 20 Aralık 2026): Grup sütunu satır
//! satır, M bit düzeyinde, veri özetleri Parametreler'le. Dengede kullanılmayan sütunlardaki değer
//! değişikliği denetlenmez (belgelenmiş sınır).

mod ortak;

use calamine::{CellErrorType, Data, Reader, Xlsx, open_workbook_from_rs};
use equiset_core::Role::{Categorical, Id, Numeric, Unused};
use equiset_core::analiz::{AnalizDosyasi, AnalizHatasi, Tasarim, analiz_dosyasi_oku, tasarim_kur};

/// Türkçe ileti metinleri (Görev 20d: `Metinler::analiz`). Sütun ve sayfa adları bu dosyalarda
/// "Atama" ve "Grup"tur.
mod metinler {
    use equiset_core::metin::{AnalizHataMetinleri, TR};

    const H: AnalizHataMetinleri = TR.analiz.hata;
    pub const SATIR_SILMEYIN: &str = H.satir_silmeyin;
    pub const SATIR: &str = H.satir;
    pub const YENIDEN_URETILEMEDI: &str = H.yeniden_uretilemedi;
    pub const M_TUTMADI: &str = H.m_tutmadi;
    pub const VERI_OZETI_FARKLI: &str = H.veri_ozeti_farkli;
    pub fn grup_farkli() -> String {
        (H.grup_farkli)("Grup")
    }
    pub fn sutunlar_uyusmuyor() -> String {
        (H.sutunlar_uyusmuyor)("Atama")
    }
    pub fn birlesik_hucre() -> String {
        (H.birlesik_hucre)("Atama")
    }
}
use equiset_core::{
    AcceptanceProb, Alfa, AllocationConfig, Allocator, Cell, Dil, Grup, MissingMethod, sonuc_yaz,
};
use ortak::{kimlik, sutunlar};
use rust_xlsxwriter::{Format, Formula, Workbook};
use std::io::Cursor;
use std::path::PathBuf;

const V020: &str = "v0.2.0-ornek-kucuk-sonuc.xlsx";
const V030: &str = "v0.3.0-ornek-kucuk-sonuc.xlsx";
/// `Yaş` sütunu (0 tabanlı 1): `ornek_kucuk`'ta dengelenen bir sayı.
const YAS: usize = 1;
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

/// Birleştirilecek bölge: sayfa adı ve 0 tabanlı (ilk satır, ilk sütun, son satır, son sütun).
type Bolge<'a> = (&'a str, u32, u16, u32, u16);

/// Sayfaları değerleriyle yazar (biçimler kopyalanmaz; tarih hücresi tarih biçimli sayıdır,
/// hata hücresi hata sonuçlu formüldür). `bolgeler` birleştirilir; sol üst hücrenin değeri korunur.
fn kitap_yaz(sayfalar: &[(String, Vec<Vec<Data>>)], bolgeler: &[Bolge]) -> Vec<u8> {
    let mut wb = Workbook::new();
    let tarih = Format::new().set_num_format("yyyy-mm-dd");
    for (ad, izgara) in sayfalar {
        let ws = wb.add_worksheet();
        ws.set_name(ad).unwrap();
        for &(_, r0, c0, r1, c1) in bolgeler.iter().filter(|b| b.0 == ad) {
            ws.merge_range(r0, c0, r1, c1, "", &Format::new()).unwrap();
        }
        for (r, satir) in izgara.iter().enumerate() {
            for (c, d) in satir.iter().enumerate() {
                let (r, c) = (r as u32, c as u16);
                match d {
                    Data::Empty => {}
                    Data::Error(e) => {
                        ws.write_formula(r, c, Formula::new("=NA()").set_result(e.to_string()))
                            .unwrap();
                    }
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
                        ws.write_number_with_format(r, c, t.as_f64(), &tarih)
                            .unwrap();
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

fn atama_degistir(xlsx: &[u8], f: impl FnOnce(&mut Vec<Vec<Data>>)) -> Vec<u8> {
    let mut sayfalar = kitap_oku(xlsx);
    f(&mut sayfalar
        .iter_mut()
        .find(|(ad, _)| ad == "Atama")
        .expect("Atama yok")
        .1);
    kitap_yaz(&sayfalar, &[])
}

/// Atama sayfasının en sağına sayı değerli bir sonuç sütunu ekler (dosya sırasıyla).
fn sonuc_ekle(xlsx: &[u8]) -> Vec<u8> {
    atama_degistir(xlsx, |izgara| {
        let genislik = izgara.iter().map(Vec::len).max().unwrap();
        for satir in izgara.iter_mut() {
            satir.resize(genislik, Data::Empty);
        }
        izgara[0].push(Data::String("Kaygı".into()));
        for (i, satir) in izgara[1..].iter_mut().enumerate() {
            satir.push(Data::Float(10.0 + i as f64 * 0.5));
        }
    })
}

fn oku(xlsx: &[u8]) -> AnalizDosyasi {
    analiz_dosyasi_oku(xlsx).unwrap_or_else(|e| panic!("{e}"))
}

fn kur(xlsx: &[u8]) -> Tasarim {
    tasarim_kur(&oku(xlsx)).unwrap_or_else(|e| panic!("{e}"))
}

/// Yeniden üretim iletisinin nedeni (Türkçe iletinin ": "den sonrası).
fn yeniden_uretilemedi(e: &AnalizHatasi) -> String {
    match e {
        AnalizHatasi::AnalizYenidenUretilemedi { .. } => {
            let ileti = e.to_string();
            ileti
                .strip_prefix(&format!("{}: ", metinler::YENIDEN_URETILEMEDI))
                .unwrap_or_else(|| panic!("{ileti}"))
                .to_string()
        }
        diger => panic!("AnalizYenidenUretilemedi beklenirdi: {diger:?}"),
    }
}

/// Tasarımın dosyayla tutarlı olduğunu denetler.
fn tutarli(d: &AnalizDosyasi, t: &Tasarim, ad: &str) {
    let p = &d.parametreler;
    // Grup sütunu, satır satır.
    assert_eq!(t.satir_kisi.len(), d.sayfa.rows.len(), "{ad}");
    let uretilen: Vec<Grup> = t
        .satir_kisi
        .iter()
        .map(|k| k.map_or(Grup::Atanmadi, |k| t.sonuc.atama.gruplar[k as usize]))
        .collect();
    assert_eq!(uretilen, d.gruplar, "{ad}: Grup sütunu");
    // M bitleri ve çekim sırası Parametreler'dekiyle aynı.
    assert_eq!(t.sonuc.atama.m.to_bits(), p.atama.m.to_bits(), "{ad}: M");
    assert_eq!(t.sonuc.atama.cekim, p.atama.cekim, "{ad}: çekim");
    assert_eq!(
        t.sonuc.atama.gruplar, p.atama.gruplar,
        "{ad}: persons sırası"
    );
    assert_eq!(
        t.sonuc.veri_ozetleri, p.veri_ozetleri,
        "{ad}: veri özetleri"
    );
    // Gözlenen deney: persons sırasıyla.
    let n = t.sonuc.kodlama.persons.len();
    assert_eq!(t.gozlenen_deney.len(), n, "{ad}");
    for (k, g) in t.sonuc.atama.gruplar.iter().enumerate() {
        assert_eq!(t.gozlenen_deney[k], *g == Grup::Deney, "{ad}: kişi {k}");
    }
    // Atananlar: tabaka başına, dosya sırasıyla; tabakanın üyelerinden Deney ya da Kontrol olanlar.
    assert_eq!(t.atanan.len(), t.sonuc.plan.tabakalar.len(), "{ad}");
    for (a, tab) in t.atanan.iter().zip(&t.sonuc.plan.tabakalar) {
        assert!(a.windows(2).all(|w| w[0] < w[1]), "{ad}: dosya sırası");
        assert_eq!(a.len() as u32, tab.n_t + tab.n_c, "{ad}");
        assert!(a.iter().all(|u| tab.uyeler.contains(u)), "{ad}");
        let deney = a.iter().filter(|&&u| t.gozlenen_deney[u as usize]).count();
        assert_eq!(deney as u32, tab.n_t, "{ad}");
    }
    // Parmak izi: SHA-256, küçük harfli onaltılık.
    assert_eq!(t.parmak_izi.len(), 64, "{ad}");
    assert!(
        t.parmak_izi
            .chars()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()),
        "{ad}"
    );
}

fn surum_yeniden_uretilir(ad: &str) {
    let b = sonuc_ekle(&fikstur(ad));
    let d = oku(&b);
    assert_eq!(d.n_toplam, Some(25), "{ad}: n_toplam");
    let t = tasarim_kur(&d).unwrap_or_else(|e| panic!("{ad}: {e}"));
    tutarli(&d, &t, ad);
}

#[test]
fn v030_yeniden_uretilir() {
    surum_yeniden_uretilir(V030);
}

#[test]
fn v020_yeniden_uretilir() {
    surum_yeniden_uretilir(V020);
}

/// Parmak izi aynı dosyada aynıdır, sonuç sütunundan bağımsızdır.
#[test]
fn parmak_izi_kararli() {
    let ham = fikstur(V030);
    let a = kur(&sonuc_ekle(&ham));
    let b = kur(&ham);
    assert_eq!(a.parmak_izi, b.parmak_izi);
}

/// `Satır no` kuralı: Atama'dan bir kişi satırı silinmiş. Satır no değerleri yine farklı pozitif
/// tam sayılardır (okuma geçer); yeniden üretim durur.
#[test]
fn satir_silinmis() {
    let b = sonuc_ekle(&fikstur(V030));
    for satir in [1usize, 5, 25] {
        let x = atama_degistir(&b, |izgara| {
            izgara.remove(satir);
        });
        let d = oku(&x);
        assert_eq!(d.sayfa.rows.len(), 24);
        assert_eq!(d.n_toplam, Some(25));
        let e = tasarim_kur(&d).unwrap_err();
        // Satır sayısı Parametreler'dekinden farklı: ileti satır silmemeyi söyler (düzeltme turu
        // 1, seçenek B).
        assert!(
            yeniden_uretilemedi(&e).contains(metinler::SATIR_SILMEYIN),
            "{e}"
        );
        assert!(e.to_string().contains(metinler::SATIR_SILMEYIN), "{e}");
    }
}

/// `Satır no` kuralı: Atama'ya yeni bir satır eklenmiş (yeni `Satır no`, "Atanmadı"). Satır sayısı
/// Parametreler'deki kişi sayısından fazla olduğu için ileti satır silmemeyi söylemez (kesin
/// metinlerin koşulları, madde 7; proje sahibi, 23 Aralık 2026).
#[test]
fn satir_eklenmis() {
    let b = sonuc_ekle(&fikstur(V030));
    let x = atama_degistir(&b, |izgara| {
        let mut yeni = izgara[5].clone();
        yeni[0] = Data::String("K026".into());
        yeni[6] = Data::Float(27.0);
        yeni[GRUP] = Data::String("Atanmadı".into());
        izgara.push(yeni);
    });
    let d = oku(&x);
    assert_eq!(d.sayfa.rows.len(), 26);
    assert_eq!(d.n_toplam, Some(25));
    let e = tasarim_kur(&d).unwrap_err();
    assert!(
        !yeniden_uretilemedi(&e).contains(metinler::SATIR_SILMEYIN),
        "{e}"
    );
}

/// Grup sütununda bir deney ve bir kontrol kişisinin yeri değişmiş: ilk denetim tutmaz; neden ilk
/// farklı satırın `Satır no`'sunu yazar.
#[test]
fn grup_degistirilmis() {
    let b = sonuc_ekle(&fikstur(V030));
    let sayfa = &kitap_oku(&b)[0].1;
    let ilk = |etiket: &str| {
        (1..sayfa.len())
            .find(|&i| sayfa[i][GRUP] == Data::String(etiket.into()))
            .unwrap()
    };
    let (i, j) = (ilk("Deney"), ilk("Kontrol"));
    let x = atama_degistir(&b, |izgara| {
        let gi = izgara[i][GRUP].clone();
        izgara[i][GRUP] = izgara[j][GRUP].clone();
        izgara[j][GRUP] = gi;
    });
    let e = tasarim_kur(&oku(&x)).unwrap_err();
    let neden = yeniden_uretilemedi(&e);
    assert!(neden.contains(&metinler::grup_farkli()), "{neden}");
    // Satır no = Excel satırı = ızgara dizini + 1.
    let ilk_fark = i.min(j) + 1;
    assert!(
        neden.contains(&format!("{} {ilk_fark}", metinler::SATIR)),
        "{neden}"
    );
    assert!(e.to_string().contains(metinler::YENIDEN_URETILEMEDI), "{e}");
    // Satır sayısı aynı: satır iletisi yok.
    assert!(!neden.contains(metinler::SATIR_SILMEYIN), "{neden}");
}

/// Dengelenen bir sayının değeri değişmiş. V ve eşik değiştiği için bu dosyada yeniden üretilen
/// atama farklıdır: ilk denetim (Grup sütunu) tutmaz ve `AnalizYenidenUretilemedi` döner.
#[test]
fn ozgun_hucre_degistirilmis() {
    let b = sonuc_ekle(&fikstur(V030));
    let x = atama_degistir(&b, |izgara| {
        let Data::Float(y) = izgara[3][YAS] else {
            panic!("Yaş sayı değil: {:?}", izgara[3][YAS]);
        };
        izgara[3][YAS] = Data::Float(y + 17.0);
    });
    let e = tasarim_kur(&oku(&x)).unwrap_err();
    let neden = yeniden_uretilemedi(&e);
    assert!(neden.contains(&metinler::grup_farkli()), "{neden}");
}

/// Review Focus 5: özgün sütunların arasına sütun eklenmiş; analiz durur.
#[test]
fn araya_sutun_eklenmis() {
    let x = atama_degistir(&sonuc_ekle(&fikstur(V030)), |izgara| {
        izgara[0].insert(3, Data::String("Kaygı 2".into()));
        for satir in &mut izgara[1..] {
            satir.insert(3, Data::Float(1.0));
        }
    });
    let e = analiz_dosyasi_oku(&x).unwrap_err();
    let neden = yeniden_uretilemedi(&e);
    assert!(neden.contains(&metinler::sutunlar_uyusmuyor()), "{neden}");
}

/// Birleştirilmiş hücre (proje sahibi, 20 Aralık 2026): sonuç sütununda iki hücre birleştirilmiş;
/// analiz durur, ileti bölgenin yerini yazar ve birleştirmeyi kaldırmayı ister.
#[test]
fn birlestirilmis_hucre_durur() {
    let b = sonuc_ekle(&fikstur(V030));
    // Sonuç sütunu K (0 tabanlı 10); K12:K13 = 0 tabanlı satır 11–12.
    let x = kitap_yaz(&kitap_oku(&b), &[("Atama", 11, 10, 12, 10)]);
    let e = analiz_dosyasi_oku(&x).unwrap_err();
    assert!(
        matches!(&e, AnalizHatasi::AnalizBirlesikHucre { bolge, sayfa } if bolge == "K12:K13" && sayfa == "Atama"),
        "{e:?}"
    );
    let ileti = e.to_string();
    assert!(ileti.contains("K12:K13"), "{ileti}");
    assert!(ileti.contains(&metinler::birlesik_hucre()), "{ileti}");
    // Birleştirmesiz aynı dosya okunur.
    oku(&kitap_yaz(&kitap_oku(&b), &[]));
}

/// M denetimi (ikinci denetim) Grup sütunu tuttuğunda çalışır: Parametreler'deki M değiştirilmiş.
#[test]
fn m_tutmadi() {
    let b = sonuc_ekle(&fikstur(V030));
    let mut d = oku(&b);
    let m = d.parametreler.atama.m;
    d.parametreler.atama.m = f64::from_bits(m.to_bits() + 1);
    let e = tasarim_kur(&d).unwrap_err();
    match &e {
        AnalizHatasi::AnalizMTutmadi { dosyada, uretilen } => {
            assert_eq!(dosyada.to_bits(), m.to_bits() + 1);
            assert_eq!(uretilen.to_bits(), m.to_bits());
        }
        diger => panic!("{diger:?}"),
    }
    assert!(e.to_string().contains(metinler::M_TUTMADI), "{e}");
}

/// Veri özetleri denetimi (üçüncü denetim): Parametreler'deki bir sütun özeti değiştirilmiş.
#[test]
fn veri_ozeti_tutmadi() {
    let b = sonuc_ekle(&fikstur(V030));
    let mut d = oku(&b);
    let s = &mut d.parametreler.veri_ozetleri.sutunlar[0];
    s.sha256 = "0".repeat(64);
    let baslik = s.baslik.clone();
    let e = tasarim_kur(&d).unwrap_err();
    let neden = yeniden_uretilemedi(&e);
    assert!(neden.contains(metinler::VERI_OZETI_FARKLI), "{neden}");
    assert!(neden.contains(&baslik), "{neden}");
}

/// Dengede kullanılmayan bir sütundaki değişiklik denetlenmez (belgelenmiş sınır); parmak izi
/// değişir.
#[test]
fn kullanilmayan_sutun_denetlenmez() {
    let b = sonuc_ekle(&fikstur(V030));
    let once = kur(&b);
    let d = oku(&b);
    let kullanilan: Vec<u32> = d
        .parametreler
        .veri_ozetleri
        .sutunlar
        .iter()
        .map(|s| s.index)
        .collect();
    let bos = (0..d.sayfa.headers.len() as u32)
        .find(|i| !kullanilan.contains(i))
        .expect("kullanılmayan sütun yok") as usize;
    let x = atama_degistir(&b, |izgara| {
        izgara[2][bos] = Data::String("değişti".into());
    });
    let sonra = kur(&x);
    assert_eq!(sonra.sonuc.atama, once.sonuc.atama);
    assert_ne!(sonra.parmak_izi, once.parmak_izi);
}

// --- Excel'de açılıp kaydedilmiş dosya (Review Focus 1) ---

/// Tarih sütunlu sentetik girdi: Kimlik, Yaş (sayı, dengelenir), Cinsiyet (seçenek, dengelenir),
/// Kayıt tarihi (tarih, kullanılmaz), Puan (sayı, dengelenir), Not (tam sayı, kullanılmaz). 30 kişi.
fn tarihli_sonuc() -> Vec<u8> {
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    ws.set_name("Veri").unwrap();
    let tarih = Format::new().set_num_format("dd.mm.yyyy");
    let basliklar = ["Kimlik", "Yaş", "Cinsiyet", "Kayıt tarihi", "Puan", "Not"];
    for (c, h) in basliklar.iter().enumerate() {
        ws.write_string(0, c as u16, *h).unwrap();
    }
    for i in 0..30u32 {
        let r = i + 1;
        ws.write_string(r, 0, format!("K{:03}", i + 1)).unwrap();
        ws.write_number(r, 1, f64::from(20 + (i * 7) % 23)).unwrap();
        ws.write_string(r, 2, if i % 3 == 0 { "Kadın" } else { "Erkek" })
            .unwrap();
        ws.write_number_with_format(r, 3, 45_000.0 + f64::from(i * 11 % 40), &tarih)
            .unwrap();
        ws.write_number(r, 4, f64::from((i * 13) % 17) * 0.75 + 1.5)
            .unwrap();
        ws.write_number(r, 5, f64::from(i % 5)).unwrap();
    }
    let girdi = wb.save_to_buffer().unwrap();
    let roller = [Id, Numeric, Categorical, Unused, Numeric, Unused];
    let adlar: Vec<String> = basliklar.iter().map(|s| s.to_string()).collect();
    let config = AllocationConfig {
        input_name: "tarihli.xlsx".into(),
        sheet: "Veri".into(),
        header_row: 1,
        kimlik_sutunu: kimlik(&roller),
        columns: sutunlar(&adlar, &roller),
        n_t: 12,
        n_c: 12,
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
    sonuc_yaz(&a.finish().unwrap()).unwrap()
}

/// Dosya düzeyindeki dönüşümler, bütün sayfalarda: `Int` → `Float`, tarih → seri sayı (tarih
/// biçimsiz sayı), hata hücresi → boş. Her dönüşümün değiştirdiği hücre sayısını da döner:
/// `(int, tarih, hata)`.
fn excelde_kaydet(xlsx: &[u8]) -> (Vec<u8>, [usize; 3]) {
    let mut sayfalar = kitap_oku(xlsx);
    let mut sayi = [0usize; 3];
    for (_, izgara) in &mut sayfalar {
        for d in izgara.iter_mut().flatten() {
            *d = match &*d {
                Data::Int(i) => {
                    sayi[0] += 1;
                    Data::Float(*i as f64)
                }
                Data::DateTime(t) => {
                    sayi[1] += 1;
                    Data::Float(t.as_f64())
                }
                Data::Error(_) => {
                    sayi[2] += 1;
                    Data::Empty
                }
                diger => diger.clone(),
            };
        }
    }
    (kitap_yaz(&sayfalar, &[]), sayi)
}

/// `Not` sütunu (0 tabanlı 5) ve hata hücresinin satırı (ızgara dizini).
const NOT: usize = 5;
const HATA_SATIRI: usize = 3;

/// Review Focus 1 (düzeltme turu 1: üç dönüşüm de gerçekten sınanır).
///
/// - Hata → boş: sonuç dosyasında dengelenmeyen `Not` sütununun bir hücresi `#N/A` yapılır; dosya
///   düzeyindeki dönüşüm onu boşaltır.
/// - Tarih → seri sayı: dengelenmeyen `Kayıt tarihi` sütununun 30 hücresi tarih biçimsiz sayı olur.
/// - `Int` → `Float`: calamine xlsx hücrelerini hiçbir zaman `Data::Int` okumaz (sayılar `Float`
///   gelir), bu yüzden bu dönüşüm dosya düzeyinde bir hücreyi değiştiremez. Özgün tarafta tam
///   sayı değerli `Float` hücreler `Cell::Int` yapılır (başka bir okuyucunun vereceği tür);
///   kaydedilmiş taraf `Float` okur. Dönüşüm böylece analiz yolunun tamamından geçer.
///
/// M bitleri, gruplar ve parmak izi değişmez.
#[test]
fn excelde_kaydedilmis() {
    let b = atama_degistir(&sonuc_ekle(&tarihli_sonuc()), |izgara| {
        assert_eq!(izgara[0][NOT], Data::String("Not".into()));
        izgara[HATA_SATIRI][NOT] = Data::Error(CellErrorType::NA);
    });
    let mut d = oku(&b);
    // Tarih sütunu tarih, hata hücresi hata olarak okunur.
    assert!(
        d.sayfa
            .rows
            .iter()
            .all(|r| matches!(r.cells[3], Cell::DateTime(_)))
    );
    // `Int` → `Float` için özgün taraf: tam sayı değerli sayılar `Cell::Int`.
    let mut int_sayisi = 0usize;
    for c in d.sayfa.rows.iter_mut().flat_map(|r| r.cells.iter_mut()) {
        if let Cell::Float(f) = *c
            && f.fract() == 0.0
        {
            *c = Cell::Int(f as i64);
            int_sayisi += 1;
        }
    }
    assert!(int_sayisi >= 30, "Int hücresi yok: {int_sayisi}");
    let once = tasarim_kur(&d).unwrap_or_else(|e| panic!("{e}"));
    tutarli(&d, &once, "özgün");

    let (x, [int_dosya, tarih, hata]) = excelde_kaydet(&b);
    assert_eq!(int_dosya, 0, "calamine xlsx'te Int okumaz");
    assert!(tarih >= 30, "tarih hücresi dönüşmedi: {tarih}");
    assert!(hata >= 1, "hata hücresi dönüşmedi: {hata}");
    let d2 = oku(&x);
    assert!(
        d2.sayfa
            .rows
            .iter()
            .all(|r| matches!(r.cells[3], Cell::Float(_)))
    );
    assert_eq!(d2.sayfa.rows[HATA_SATIRI - 1].cells[NOT], Cell::Empty);
    assert!(
        d2.sayfa
            .rows
            .iter()
            .flat_map(|r| &r.cells)
            .all(|c| !matches!(c, Cell::Int(_)))
    );
    let sonra = tasarim_kur(&d2).unwrap_or_else(|e| panic!("{e}"));
    tutarli(&d2, &sonra, "kaydedilmiş");
    assert_eq!(sonra.sonuc.atama.m.to_bits(), once.sonuc.atama.m.to_bits());
    assert_eq!(sonra.sonuc.atama.gruplar, once.sonuc.atama.gruplar);
    assert_eq!(sonra.parmak_izi, once.parmak_izi);
}
