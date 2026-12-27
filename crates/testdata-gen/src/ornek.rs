//! Dosya adımındaki gömülü örnek dosya (`equiset-ornek.xlsx`, v0.3.0; İngilizcesi
//! `equiset-sample.xlsx`, v0.4.0) ve arayüzdeki örnek tabloların kaynağı (`*-satirlar.json`).
//! Uydurma veri; gerçek kişi yok.
//!
//! İki dosya aynı tohumdan aynı veriyi taşır: yalnız sayfa adı, başlıklar ve seçenek adları
//! değişir; kimlikler, sayılar ve boş hücreler aynıdır.

use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::Rng;
use rust_xlsxwriter::Workbook;

use crate::dosyalar::Sonuc;

/// Örnek dosyanın dile bağlı metinleri. Seçeneklerin sırası iki dilde aynıdır: çekilen
/// sıra numarası iki dosyada aynı seçeneği verir.
pub struct Dil {
    sayfa: &'static str,
    pub basliklar: [&'static str; 5],
    cinsiyet: [&'static str; 2],
    ogrenim: [&'static str; 4],
    il: [&'static str; 5],
}

pub const TR: Dil = Dil {
    sayfa: "Katılımcılar",
    basliklar: ["Kimlik", "Yaş", "Cinsiyet", "Öğrenim", "İl"],
    cinsiyet: ["Kadın", "Erkek"],
    ogrenim: ["Lise", "Lisans", "Yüksek lisans", "Doktora"],
    il: ["Ankara", "İstanbul", "İzmir", "Bursa", "Antalya"],
};

pub const EN: Dil = Dil {
    sayfa: "Participants",
    basliklar: ["ID", "Age", "Gender", "Education", "City"],
    cinsiyet: ["Female", "Male"],
    ogrenim: ["High school", "Bachelor's", "Master's", "Doctorate"],
    il: ["Ankara", "Istanbul", "Izmir", "Bursa", "Antalya"],
};

const SATIR: usize = 55;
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

fn satirlar(rng: &mut ChaCha8Rng, dil: &Dil) -> Vec<Satir> {
    (1..=SATIR)
        .map(|i| {
            let yas = 18 + sec(rng, 48) as u32;
            let cinsiyet = dil.cinsiyet[sec(rng, 2)];
            let ogrenim = dil.ogrenim[sec(rng, 4)];
            let il = dil.il[sec(rng, 5)];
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

/// `dosyalar::Tanim` yazıcısı (Türkçe dosya).
pub fn yaz(wb: &mut Workbook, rng: &mut ChaCha8Rng, b: &[&str]) -> Sonuc {
    yaz_dilde(wb, rng, b, &TR)
}

/// `dosyalar::Tanim` yazıcısı (İngilizce dosya).
pub fn yaz_en(wb: &mut Workbook, rng: &mut ChaCha8Rng, b: &[&str]) -> Sonuc {
    yaz_dilde(wb, rng, b, &EN)
}

/// Tek sayfa, başlık ve 55 veri satırı.
fn yaz_dilde(wb: &mut Workbook, rng: &mut ChaCha8Rng, b: &[&str], dil: &Dil) -> Sonuc {
    let ws = wb.add_worksheet();
    ws.set_name(dil.sayfa)?;
    for (c, h) in b.iter().enumerate() {
        ws.write_string(0, c as u16, *h)?;
    }
    for (i, s) in satirlar(rng, dil).iter().enumerate() {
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
/// Metinlerde JSON kaçışı gerektiren karakter (`"`, `\`) yoktur.
pub fn satirlar_json(rng: &mut ChaCha8Rng, dil: &Dil) -> String {
    let dizi = |h: &[String]| {
        h.iter()
            .map(|t| format!("\"{t}\""))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let basliklar: Vec<String> = dil.basliklar.iter().map(|t| t.to_string()).collect();
    let ilk: Vec<String> = satirlar(rng, dil)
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
