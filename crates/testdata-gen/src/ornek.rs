//! Dosya adımındaki gömülü örnek dosya (`equiset-ornek.xlsx`, v0.3.0) ve arayüzdeki
//! örnek tablonun kaynağı (`equiset-ornek-satirlar.json`). Uydurma veri; gerçek kişi yok.

use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::Rng;
use rust_xlsxwriter::Workbook;

use crate::dosyalar::Sonuc;

pub const BASLIKLAR: [&str; 5] = ["Kimlik", "Yaş", "Cinsiyet", "Öğrenim", "İl"];
const SATIR: usize = 55;
const CINSIYET: [&str; 2] = ["Kadın", "Erkek"];
const OGRENIM: [&str; 4] = ["Lise", "Lisans", "Yüksek lisans", "Doktora"];
const IL: [&str; 5] = ["Ankara", "İstanbul", "İzmir", "Bursa", "Antalya"];
/// Yaşı boş veri satırları (1 tabanlı; ilk üç satır arayüzde gösterildiği için dolu).
const YAS_BOS: [usize; 3] = [12, 29, 47];
/// Öğrenimi boş veri satırları (1 tabanlı).
const OGRENIM_BOS: [usize; 2] = [20, 38];

struct Satir {
    kimlik: String,
    yas: Option<u32>,
    cinsiyet: &'static str,
    ogrenim: Option<&'static str>,
    il: &'static str,
}

fn sec(rng: &mut ChaCha8Rng, n: usize) -> usize {
    rng.next_u32() as usize % n
}

fn satirlar(rng: &mut ChaCha8Rng) -> Vec<Satir> {
    (1..=SATIR)
        .map(|i| {
            let yas = 18 + sec(rng, 48) as u32;
            let cinsiyet = CINSIYET[sec(rng, 2)];
            let ogrenim = OGRENIM[sec(rng, 4)];
            let il = IL[sec(rng, 5)];
            Satir {
                kimlik: format!("K{i:03}"),
                yas: (!YAS_BOS.contains(&i)).then_some(yas),
                cinsiyet,
                ogrenim: (!OGRENIM_BOS.contains(&i)).then_some(ogrenim),
                il,
            }
        })
        .collect()
}

/// `dosyalar::Tanim` yazıcısı: tek sayfa (`Katılımcılar`), başlık ve 55 veri satırı.
pub fn yaz(wb: &mut Workbook, rng: &mut ChaCha8Rng, b: &[&str]) -> Sonuc {
    let ws = wb.add_worksheet();
    ws.set_name("Katılımcılar")?;
    for (c, h) in b.iter().enumerate() {
        ws.write_string(0, c as u16, *h)?;
    }
    for (i, s) in satirlar(rng).iter().enumerate() {
        let r = i as u32 + 1;
        ws.write_string(r, 0, &s.kimlik)?;
        if let Some(y) = s.yas {
            ws.write_number(r, 1, f64::from(y))?;
        }
        ws.write_string(r, 2, s.cinsiyet)?;
        if let Some(o) = s.ogrenim {
            ws.write_string(r, 3, o)?;
        }
        ws.write_string(r, 4, s.il)?;
    }
    Ok(())
}

/// Başlıklar ve ilk üç veri satırı (metin olarak) JSON'da; arayüz derlemede okur.
pub fn satirlar_json(rng: &mut ChaCha8Rng) -> String {
    let dizi = |h: &[String]| {
        h.iter()
            .map(|t| format!("\"{t}\""))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let basliklar: Vec<String> = BASLIKLAR.iter().map(|t| t.to_string()).collect();
    let ilk: Vec<String> = satirlar(rng)
        .iter()
        .take(3)
        .map(|s| {
            let h = [
                s.kimlik.clone(),
                s.yas.expect("ilk üç satırda Yaş dolu").to_string(),
                s.cinsiyet.to_string(),
                s.ogrenim.expect("ilk üç satırda Öğrenim dolu").to_string(),
                s.il.to_string(),
            ];
            format!("    [{}]", dizi(&h))
        })
        .collect();
    format!(
        "{{\n  \"basliklar\": [{}],\n  \"satirlar\": [\n{}\n  ]\n}}\n",
        dizi(&basliklar),
        ilk.join(",\n")
    )
}
