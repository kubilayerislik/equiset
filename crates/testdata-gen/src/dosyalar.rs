//! 17 test dosyasının tanımları ve yazıcıları.

use std::error::Error;
use std::path::Path;

use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::{Rng, SeedableRng};
use rust_xlsxwriter::{DocProperties, ExcelDateTime, Format, Workbook, Worksheet};

use crate::{ORNEK_ADI, ORNEK_EN_ADI, ORNEK_SATIRLAR_ADI, ORNEK_SATIRLAR_EN_ADI, TOHUM, ornek};

pub(crate) type Sonuc<T = ()> = Result<T, Box<dyn Error>>;
type Yazici = fn(&mut Workbook, &mut ChaCha8Rng, &[&'static str]) -> Sonuc;

pub struct Tanim {
    pub ad: &'static str,
    pub durum: &'static str,
    pub basliklar: Vec<&'static str>,
    yazici: Yazici,
}

const ORNEK: [&str; 6] = ["Kimlik", "Yaş", "Cinsiyet", "Öğrenim düzeyi", "İl", "Şube"];
const CINSIYET: [&str; 2] = ["Kadın", "Erkek"];
const OGRENIM: [&str; 4] = ["Lise", "Önlisans", "Lisans", "Yüksek lisans"];
const IL: [&str; 6] = ["Ankara", "İzmir", "İstanbul", "Bursa", "Konya", "Trabzon"];
const SUBE: [&str; 3] = ["A", "B", "C"];

pub fn tanimlar() -> Vec<Tanim> {
    fn t(
        ad: &'static str,
        durum: &'static str,
        basliklar: Vec<&'static str>,
        yazici: Yazici,
    ) -> Tanim {
        Tanim {
            ad,
            durum,
            basliklar,
            yazici,
        }
    }
    let mut buyuk = vec!["Kimlik", "Ad"];
    buyuk.extend([
        "Yaş",
        "Boy (cm)",
        "Kilo (kg)",
        "Puan 1",
        "Puan 2",
        "Puan 3",
        "Puan 4",
        "Puan 5",
        "Puan 6",
        "Cinsiyet",
        "Öğrenim düzeyi",
        "İl",
        "Şube",
    ]);
    vec![
        t(
            "ornek-kucuk.xlsx",
            "25 satır, temiz; prototipin ve e2e testinin girdisi; Türkçe başlıklar. Sayfa `Katılımcılar`, kimlikler K001–K025.",
            ORNEK.to_vec(),
            ornek_kucuk,
        ),
        t(
            "turkce-basliklar.xlsx",
            "ğ, ı, İ, ş, ç, ö, ü içeren başlıklar; başlıkta boşluk ve noktalama.",
            vec![
                "Kimlik",
                "Yaş (yıl)",
                "Öğrenim düzeyi",
                "İlçe/İl",
                "Çalışma şubesi",
                "Ğ ı İ ş ç ö ü",
            ],
            turkce_basliklar,
        ),
        t(
            "bos-satirlar.xlsx",
            "Verinin arasına serpiştirilmiş (3. ve 8. veri satırından sonra) ve sonda (3 satır) boş satırlar.",
            ORNEK.to_vec(),
            bos_satirlar,
        ),
        t(
            "metin-sayilar.xlsx",
            "Metin olarak saklanmış sayılar (baştaki sıfır, \"12\" gibi). Sabit konum: sayfa 1, satır 2 (ilk veri satırı), sütun 2 (`Kod`) = metin `012`.",
            vec!["Kimlik", "Kod", "Yaş", "Puan"],
            metin_sayilar,
        ),
        t(
            "ondalik-virgul.xlsx",
            "\"3,5\" gibi metin değerler ile gerçek sayılar karışık (`Puan`, `Ağırlık`).",
            vec!["Kimlik", "Puan", "Ağırlık"],
            ondalik_virgul,
        ),
        t(
            "birlesik-hucreler.xlsx",
            "Başlıkta (`Ölçümler`, B1:C1) ve gövdede (`Şube`, 5'er satırlık gruplar) birleştirilmiş hücreler; 2. satır alt başlık.",
            vec!["Kimlik", "Ölçümler", "", "Şube"],
            birlesik_hucreler,
        ),
        t(
            "sabit-ve-bos-sutun.xlsx",
            "Tek değerli sütun (`Sabit değer`), tamamen boş sütun (`Boş sütun`), tek düzeyli kategorik (`Tek düzeyli kategori`).",
            vec![
                "Kimlik",
                "Yaş",
                "Sabit değer",
                "Boş sütun",
                "Tek düzeyli kategori",
            ],
            sabit_ve_bos,
        ),
        t(
            "yinelenen-kimlik.xlsx",
            "Aynı kimlik (`K007`) iki kez (7. ve 14. veri satırı).",
            vec!["Kimlik", "Yaş", "Cinsiyet"],
            yinelenen_kimlik,
        ),
        t(
            "cok-duzeyli.xlsx",
            "40 düzeyli kategorik sütun (`Meslek`), 120 veri satırı.",
            vec!["Kimlik", "Yaş", "Meslek"],
            cok_duzeyli,
        ),
        t(
            "cok-sayfali.xlsx",
            "Birden çok sayfa; ilk sayfa (`Boş`) hiç hücre içermez, ikinci sayfa (`Veri`) 10 veri satırlı.",
            vec![],
            cok_sayfali,
        ),
        t(
            "buyuk-1000.xlsx",
            "1.000 veri satırı × 15 sütun (Faz 1 performans ölçümü için).",
            buyuk,
            buyuk_1000,
        ),
        t(
            "eksik-veri.xlsx",
            "40 veri satırı; belirlenimci eksik değerler (`Yaş` 4, `Gelir` 5, `Cinsiyet` 3; en az birinde eksik olan 11 satır), tarih (`Kayıt tarihi`, gg.aa.yyyy) ve mantıksal (`Gönüllü`) sütunları; `Bölge` ilk iki satırda `Merkez` ve `Ada`.",
            vec![
                "Kimlik",
                "Yaş",
                "Gelir",
                "Cinsiyet",
                "Bölge",
                "Kayıt tarihi",
                "Gönüllü",
            ],
            eksik_veri,
        ),
        t(
            "tabakali-600.xlsx",
            "600 veri satırı; `İl` belirlenimci dağılımlı (Ankara 240, İstanbul 210, İzmir 120, Bursa 24, Trabzon 6); tabakalı denge ve kontenjan testleri için.",
            vec![
                "Kimlik",
                "Yaş",
                "Puan",
                "Gelir",
                "Cinsiyet",
                "Öğrenim düzeyi",
                "İl",
                "Şube",
            ],
            tabakali_600,
        ),
        t(
            ORNEK_ADI,
            ORNEK_DURUM,
            ornek::TR.basliklar.to_vec(),
            ornek::yaz,
        ),
        t(
            "el-denetimi.xlsx",
            EL_DENETIMI_DURUM,
            vec!["Kimlik", "Yaş", "Burs", "Puan", "Dönem", "Meslek"],
            el_denetimi,
        ),
        t(
            "ozel-duzeyler.xlsx",
            OZEL_DUZEYLER_DURUM,
            vec!["Kimlik", "Yaş", "Durum", "Yanıt"],
            ozel_duzeyler,
        ),
        // Tohumu Türkçe örnek dosyanınkidir (`sira`); sona eklenir ki öteki dosyalar değişmesin.
        t(
            ORNEK_EN_ADI,
            ORNEK_EN_DURUM,
            ornek::EN.basliklar.to_vec(),
            ornek::yaz_en,
        ),
    ]
}

const OZEL_DUZEYLER_DURUM: &str = "Verideki işaretli düzey adları (spec §4.3, Görev 5b; `testdata/surumler/v0.3.1-ozel-duzeyler-sonuc.xlsx`'in girdisi): 60 veri satırı, sayfa `Katılımcılar`, `Kimlik` K001–K060, `Yaş` sayısal. `Durum` sıra no mod 12'ye göre: 0 boş, 1 `Eksik`, 2 `Diğer`, 3 `Missing`, 4 `Other`, 5 ` Eksik ` (baş ve sonda boşluk), 6 `eksik`, 7–9 `Evet`, 10–11 `Hayır`; 13. satır `Belki`, 26. satır `Bilmiyorum`. `Yanıt` sıra no mod 10'a göre: 0–2 mantıksal DOĞRU, 3–4 mantıksal YANLIŞ, 5 metin `DOĞRU`, 6 metin `YANLIŞ`, 7 `TRUE`, 8 `FALSE` (metin), 9 boş.";

const EL_DENETIMI_DURUM: &str = "Sürüm öncesi el ile kontrol listesinin (Sonuç satırı ve Bilgiler adımı maddeleri) deneme dosyası: 60 veri satırı, sayfa `Katılımcılar`, `Kimlik` K001–K060. `Burs` yalnızca `Evet` ve boş (24 boş: sıra no mod 5 = 1 ya da 3); `Yaş` sayısal (3 boş: 7., 29., 41. veri satırı; 41. satırda `Burs` da boş); `Puan` 2–10 arası sayılar, 10., 30., 50. satırda `yok`, 20., 40., 60. satırda `-`; `Dönem` herkeste `2026 Güz`; `Meslek` 25 seçenekli (`Meslek 01`–`Meslek 25`).";

const ORNEK_DURUM: &str = "Dosya adımındaki örnek dosya (arayüze gömülü, \"Örnek dosyayı indir\"): 55 uydurma veri satırı; `Kimlik` K001–K055, `Yaş` sayısal (3 boş: 12., 29., 47. veri satırı), `Cinsiyet` (Kadın/Erkek), `Öğrenim` (Lise/Lisans/Yüksek lisans/Doktora; 2 boş: 20., 38. veri satırı), `İl` (5 il). Sayfa `Katılımcılar`.";

const ORNEK_EN_DURUM: &str = "Örnek dosyanın İngilizcesi (arayüze gömülü, İngilizce arayüzde \"Download the sample file\"): `equiset-ornek.xlsx` ile aynı tohum ve aynı veri (kimlikler, sayılar, boş hücreler); sayfa `Participants`, `ID`, `Age`, `Gender` (Female/Male), `Education` (High school/Bachelor's/Master's/Doctorate), `City` (Ankara/Istanbul/Izmir/Bursa/Antalya).";

/// Dosyanın sırası (1 tabanlı) `tanimlar()` içindeki konumudur; tohum `TOHUM ^ sira`.
/// İngilizce örnek dosya Türkçesinin sırasını (tohumunu) kullanır: aynı veri.
pub fn sira(ad: &str) -> u64 {
    let ad = if ad == ORNEK_EN_ADI { ORNEK_ADI } else { ad };
    let i = tanimlar()
        .iter()
        .position(|t| t.ad == ad)
        .expect("tanımlı dosya");
    i as u64 + 1
}

/// Dosyanın baytları (yazım tarihi sabit; aynı tohum, aynı bayt).
pub fn baytlar(t: &Tanim, sira: u64) -> Sonuc<Vec<u8>> {
    let mut wb = Workbook::new();
    let tarih = ExcelDateTime::from_ymd(2026, 1, 1)?.and_hms(0, 0, 0)?;
    wb.set_properties(&DocProperties::new().set_creation_datetime(&tarih));
    let mut rng = ChaCha8Rng::seed_from_u64(TOHUM ^ sira);
    (t.yazici)(&mut wb, &mut rng, &t.basliklar)?;
    Ok(wb.save_to_buffer()?)
}

pub fn yaz(t: &Tanim, sira: u64, yol: &Path) -> Sonuc {
    std::fs::write(yol, baytlar(t, sira)?)?;
    Ok(())
}

/// `ad` örnek dosyalardan biridir (`ORNEK_ADI` ya da `ORNEK_EN_ADI`).
pub fn ornek_dosya(ad: &str) -> Sonuc<Vec<u8>> {
    let tanimlar = tanimlar();
    let t = tanimlar.iter().find(|t| t.ad == ad).expect("örnek tanımlı");
    baytlar(t, sira(ad))
}

pub fn ornek_satirlar_json(dil: &ornek::Dil) -> String {
    let mut rng = ChaCha8Rng::seed_from_u64(TOHUM ^ sira(ORNEK_ADI));
    ornek::satirlar_json(&mut rng, dil)
}

pub fn readme(tanimlar: &[Tanim]) -> String {
    let mut s = String::from(
        "<!-- Otomatik üretilir (`cargo run -p equiset-testdata-gen`); elle düzenlemeyin. -->\n\n# Sentetik test verisi\n\n",
    );
    s.push_str(
        "Bu dosyalar `cargo run -p equiset-testdata-gen` ile üretilir; elle düzenlemeyin.\n\n",
    );
    s.push_str("Veriler sentetiktir; adlar \"Katılımcı 001\" biçimindedir, gerçek katılımcı verisi yoktur.\n\n");
    s.push_str("| Dosya | Sınadığı durum |\n| --- | --- |\n");
    for t in tanimlar {
        s.push_str(&format!("| `{}` | {} |\n", t.ad, t.durum));
    }
    s.push_str(&format!(
        "\nYan dosyalar: `{ORNEK_SATIRLAR_ADI}` ve `{ORNEK_SATIRLAR_EN_ADI}` — `{ORNEK_ADI}` ve `{ORNEK_EN_ADI}` dosyalarının başlıkları ve ilk üç veri satırı; arayüz Dosya adımındaki örnek tabloyu (arayüz diline göre) derlemede buradan okur.\n"
    ));
    s
}

fn sec(rng: &mut ChaCha8Rng, n: usize) -> usize {
    rng.next_u32() as usize % n
}

fn baslik(ws: &mut Worksheet, satir: u32, b: &[&str]) -> Sonuc {
    for (c, h) in b.iter().enumerate() {
        ws.write_string(satir, c as u16, *h)?;
    }
    Ok(())
}

fn kimlik(i: usize) -> String {
    format!("K{i:03}")
}

/// ORNEK biçiminde bir veri satırı (6 sütun).
fn ornek_satir(ws: &mut Worksheet, rng: &mut ChaCha8Rng, r: u32, kim: &str) -> Sonuc {
    ws.write_string(r, 0, kim)?;
    ws.write_number(r, 1, (18 + sec(rng, 48)) as f64)?;
    ws.write_string(r, 2, CINSIYET[sec(rng, 2)])?;
    ws.write_string(r, 3, OGRENIM[sec(rng, 4)])?;
    ws.write_string(r, 4, IL[sec(rng, 6)])?;
    ws.write_string(r, 5, SUBE[sec(rng, 3)])?;
    Ok(())
}

fn ornek_kucuk(wb: &mut Workbook, rng: &mut ChaCha8Rng, b: &[&str]) -> Sonuc {
    let ws = wb.add_worksheet();
    ws.set_name("Katılımcılar")?;
    baslik(ws, 0, b)?;
    for i in 1..=25 {
        ornek_satir(ws, rng, i as u32, &kimlik(i))?;
    }
    Ok(())
}

fn turkce_basliklar(wb: &mut Workbook, rng: &mut ChaCha8Rng, b: &[&str]) -> Sonuc {
    let ws = wb.add_worksheet();
    baslik(ws, 0, b)?;
    for i in 1..=10 {
        let r = i as u32;
        ws.write_string(r, 0, kimlik(i))?;
        ws.write_number(r, 1, (18 + sec(rng, 48)) as f64)?;
        ws.write_string(r, 2, OGRENIM[sec(rng, 4)])?;
        ws.write_string(r, 3, IL[sec(rng, 6)])?;
        ws.write_string(r, 4, SUBE[sec(rng, 3)])?;
        ws.write_number(r, 5, sec(rng, 100) as f64)?;
    }
    Ok(())
}

fn bos_satirlar(wb: &mut Workbook, rng: &mut ChaCha8Rng, b: &[&str]) -> Sonuc {
    let ws = wb.add_worksheet();
    // Boş satırların dosyada gerçekten bulunması için biçimli boş hücre yazılır.
    let bos = Format::new().set_font_size(12);
    baslik(ws, 0, b)?;
    let mut r = 1u32;
    for i in 1..=12 {
        ornek_satir(ws, rng, r, &kimlik(i))?;
        r += 1;
        if i == 3 || i == 8 {
            for c in 0..6 {
                ws.write_blank(r, c, &bos)?;
            }
            r += 1;
        }
    }
    for _ in 0..3 {
        for c in 0..6 {
            ws.write_blank(r, c, &bos)?;
        }
        r += 1;
    }
    Ok(())
}

fn metin_sayilar(wb: &mut Workbook, rng: &mut ChaCha8Rng, b: &[&str]) -> Sonuc {
    let ws = wb.add_worksheet();
    baslik(ws, 0, b)?;
    let kodlar = ["012", "007", "100", "045", "003"];
    for i in 1..=15 {
        let r = i as u32;
        ws.write_string(r, 0, kimlik(i))?;
        ws.write_string(r, 1, kodlar[(i - 1) % kodlar.len()])?; // satır 2: "012"
        ws.write_string(r, 2, (18 + sec(rng, 48)).to_string())?; // "12" gibi metin
        ws.write_number(r, 3, sec(rng, 100) as f64)?;
    }
    Ok(())
}

fn ondalik_virgul(wb: &mut Workbook, rng: &mut ChaCha8Rng, b: &[&str]) -> Sonuc {
    let ws = wb.add_worksheet();
    baslik(ws, 0, b)?;
    for i in 1..=20 {
        let r = i as u32;
        ws.write_string(r, 0, kimlik(i))?;
        for c in 1..=2u16 {
            let onda = sec(rng, 1000) as f64 / 10.0;
            if sec(rng, 2) == 0 {
                ws.write_string(r, c, format!("{onda:.1}").replace('.', ","))?;
            } else {
                ws.write_number(r, c, onda)?;
            }
        }
    }
    Ok(())
}

fn birlesik_hucreler(wb: &mut Workbook, rng: &mut ChaCha8Rng, b: &[&str]) -> Sonuc {
    let ws = wb.add_worksheet();
    let f = Format::new();
    ws.write_string(0, 0, b[0])?;
    ws.merge_range(0, 1, 0, 2, b[1], &f)?;
    ws.write_string(0, 3, b[3])?;
    ws.write_string(1, 1, "Ön test")?;
    ws.write_string(1, 2, "Son test")?;
    for (g, sube) in SUBE.iter().enumerate() {
        let ilk = 2 + g as u32 * 5;
        for k in 0..5usize {
            let r = ilk + k as u32;
            ws.write_string(r, 0, kimlik(g * 5 + k + 1))?;
            ws.write_number(r, 1, sec(rng, 100) as f64)?;
            ws.write_number(r, 2, sec(rng, 100) as f64)?;
        }
        ws.merge_range(ilk, 3, ilk + 4, 3, sube, &f)?;
    }
    Ok(())
}

fn sabit_ve_bos(wb: &mut Workbook, rng: &mut ChaCha8Rng, b: &[&str]) -> Sonuc {
    let ws = wb.add_worksheet();
    baslik(ws, 0, b)?;
    for i in 1..=15 {
        let r = i as u32;
        ws.write_string(r, 0, kimlik(i))?;
        ws.write_number(r, 1, (18 + sec(rng, 48)) as f64)?;
        ws.write_number(r, 2, 5.0)?;
        ws.write_string(r, 4, "Tek")?;
    }
    Ok(())
}

fn yinelenen_kimlik(wb: &mut Workbook, rng: &mut ChaCha8Rng, b: &[&str]) -> Sonuc {
    let ws = wb.add_worksheet();
    baslik(ws, 0, b)?;
    for i in 1..=15 {
        let r = i as u32;
        let kim = if i == 14 { kimlik(7) } else { kimlik(i) };
        ws.write_string(r, 0, kim)?;
        ws.write_number(r, 1, (18 + sec(rng, 48)) as f64)?;
        ws.write_string(r, 2, CINSIYET[sec(rng, 2)])?;
    }
    Ok(())
}

fn cok_duzeyli(wb: &mut Workbook, rng: &mut ChaCha8Rng, b: &[&str]) -> Sonuc {
    let ws = wb.add_worksheet();
    baslik(ws, 0, b)?;
    for i in 1..=120 {
        let r = i as u32;
        ws.write_string(r, 0, kimlik(i))?;
        ws.write_number(r, 1, (18 + sec(rng, 48)) as f64)?;
        ws.write_string(r, 2, format!("Düzey {:02}", (i - 1) % 40 + 1))?;
    }
    Ok(())
}

fn cok_sayfali(wb: &mut Workbook, rng: &mut ChaCha8Rng, _b: &[&str]) -> Sonuc {
    wb.add_worksheet().set_name("Boş")?;
    let ws = wb.add_worksheet();
    ws.set_name("Veri")?;
    baslik(ws, 0, &ORNEK)?;
    for i in 1..=10 {
        ornek_satir(ws, rng, i as u32, &kimlik(i))?;
    }
    Ok(())
}

fn buyuk_1000(wb: &mut Workbook, rng: &mut ChaCha8Rng, b: &[&str]) -> Sonuc {
    let ws = wb.add_worksheet();
    baslik(ws, 0, b)?;
    for i in 1..=1000usize {
        let r = i as u32;
        ws.write_string(r, 0, format!("K{i:04}"))?;
        ws.write_string(r, 1, format!("Katılımcı {i:04}"))?;
        ws.write_number(r, 2, (18 + sec(rng, 48)) as f64)?;
        ws.write_number(r, 3, (150 + sec(rng, 50)) as f64)?;
        ws.write_number(r, 4, (45 + sec(rng, 70)) as f64)?;
        for c in 5..=10u16 {
            ws.write_number(r, c, sec(rng, 10000) as f64 / 100.0)?;
        }
        ws.write_string(r, 11, CINSIYET[sec(rng, 2)])?;
        ws.write_string(r, 12, OGRENIM[sec(rng, 4)])?;
        ws.write_string(r, 13, IL[sec(rng, 6)])?;
        ws.write_string(r, 14, SUBE[sec(rng, 3)])?;
    }
    Ok(())
}

fn eksik_veri(wb: &mut Workbook, rng: &mut ChaCha8Rng, b: &[&str]) -> Sonuc {
    let ws = wb.add_worksheet();
    baslik(ws, 0, b)?;
    let tarih_bicimi = Format::new().set_num_format("dd.mm.yyyy");
    let bolgeler = ["Kuzey", "Güney", "Doğu", "Batı"];
    for i in 1..=40usize {
        let r = i as u32;
        ws.write_string(r, 0, kimlik(i))?;
        let yas = (18 + sec(rng, 48)) as f64;
        if i % 10 != 5 {
            ws.write_number(r, 1, yas)?;
        }
        let gelir = (20_000 + sec(rng, 80_000)) as f64;
        if i % 7 != 0 {
            ws.write_number(r, 2, gelir)?;
        }
        let cins = CINSIYET[sec(rng, 2)];
        if i % 13 != 0 {
            ws.write_string(r, 3, cins)?;
        }
        let bolge = bolgeler[sec(rng, 4)];
        let bolge = match i {
            1 => "Merkez",
            2 => "Ada",
            _ => bolge,
        };
        ws.write_string(r, 4, bolge)?;
        let tarih = ExcelDateTime::from_ymd(2025, 1, 1)?.and_hms(0, 0, 0)?;
        let tarih = ExcelDateTime::from_serial_datetime(tarih.to_excel() + i as f64)?;
        ws.write_datetime_with_format(r, 5, &tarih, &tarih_bicimi)?;
        ws.write_boolean(r, 6, sec(rng, 2) == 0)?;
    }
    Ok(())
}

/// El ile kontrol listesinin deneme dosyası (v0.3.1). Eksik ve sayı olmayan hücrelerin yeri
/// sabittir; yalnız `Yaş` değerleri tohumdan gelir.
fn el_denetimi(wb: &mut Workbook, rng: &mut ChaCha8Rng, b: &[&str]) -> Sonuc {
    let ws = wb.add_worksheet();
    ws.set_name("Katılımcılar")?;
    baslik(ws, 0, b)?;
    for i in 1..=60usize {
        let r = i as u32;
        ws.write_string(r, 0, kimlik(i))?;
        let yas = (18 + sec(rng, 48)) as f64;
        if ![7, 29, 41].contains(&i) {
            ws.write_number(r, 1, yas)?;
        }
        if !matches!(i % 5, 1 | 3) {
            ws.write_string(r, 2, "Evet")?;
        }
        match i % 20 {
            10 => ws.write_string(r, 3, "yok")?,
            0 => ws.write_string(r, 3, "-")?,
            _ => ws.write_number(r, 3, (1 + i % 10) as f64)?,
        };
        ws.write_string(r, 4, "2026 Güz")?;
        ws.write_string(r, 5, format!("Meslek {:02}", (i - 1) % 25 + 1))?;
    }
    Ok(())
}

/// Verideki işaretli düzey adları (Görev 5b). Yerler sabittir; yalnız `Yaş` tohumdan gelir.
fn ozel_duzeyler(wb: &mut Workbook, rng: &mut ChaCha8Rng, b: &[&str]) -> Sonuc {
    let ws = wb.add_worksheet();
    ws.set_name("Katılımcılar")?;
    baslik(ws, 0, b)?;
    for i in 1..=60usize {
        let r = i as u32;
        ws.write_string(r, 0, kimlik(i))?;
        ws.write_number(r, 1, (18 + sec(rng, 48)) as f64)?;
        let durum = match (i, i % 12) {
            (13, _) => Some("Belki"),
            (26, _) => Some("Bilmiyorum"),
            (_, 0) => None,
            (_, 1) => Some("Eksik"),
            (_, 2) => Some("Diğer"),
            (_, 3) => Some("Missing"),
            (_, 4) => Some("Other"),
            (_, 5) => Some(" Eksik "),
            (_, 6) => Some("eksik"),
            (_, 7..=9) => Some("Evet"),
            _ => Some("Hayır"),
        };
        if let Some(d) = durum {
            ws.write_string(r, 2, d)?;
        }
        match i % 10 {
            0..=2 => {
                ws.write_boolean(r, 3, true)?;
            }
            3 | 4 => {
                ws.write_boolean(r, 3, false)?;
            }
            9 => {}
            k => {
                let metin = ["DOĞRU", "YANLIŞ", "TRUE", "FALSE"][k - 5];
                ws.write_string(r, 3, metin)?;
            }
        }
    }
    Ok(())
}

fn tabakali_600(wb: &mut Workbook, rng: &mut ChaCha8Rng, b: &[&str]) -> Sonuc {
    let ws = wb.add_worksheet();
    baslik(ws, 0, b)?;
    for i in 1..=600usize {
        let r = i as u32;
        ws.write_string(r, 0, format!("K{i:03}"))?;
        ws.write_number(r, 1, (18 + sec(rng, 48)) as f64)?;
        ws.write_number(r, 2, sec(rng, 1000) as f64 / 10.0)?;
        ws.write_number(r, 3, (20_000 + sec(rng, 80_000)) as f64)?;
        ws.write_string(r, 4, CINSIYET[sec(rng, 2)])?;
        ws.write_string(r, 5, OGRENIM[sec(rng, 4)])?;
        let bl = (i - 1) % 100;
        let il = match bl {
            0..=39 => "Ankara",
            40..=74 => "İstanbul",
            75..=94 => "İzmir",
            95..=98 => "Bursa",
            _ => "Trabzon",
        };
        ws.write_string(r, 6, il)?;
        ws.write_string(r, 7, SUBE[sec(rng, 3)])?;
    }
    Ok(())
}
