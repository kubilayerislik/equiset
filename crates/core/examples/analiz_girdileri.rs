//! Analiz R doğrulamasının girdilerini üretir (Görev 9):
//! `cargo run -p equiset-core --example analiz_girdileri`.
//!
//! Senaryolar `tests/analiz_senaryolar` içinde kurulur; `dogrulama_analiz` testi aynı kodu
//! kullanır. `validation/girdiler/` altına yazılanlar:
//! - `analiz_<ad>-kisi.csv` (senaryo başına): atanan her kişi, persons sırasıyla: `tabaka` (plan
//!   dizini, 0'dan), `grup` (gözlenen, `T`/`C`), `y` (`{:.17e}`; sonucu yoksa `NA`);
//! - `analiz_<atama>-atama.csv` (tasarım başına; düzeltme turu 1, d): B = 10.000 kabul edilmiş
//!   referans ataması, blok 0..100 ve blok içinde kabul sırasıyla; satır başına `deney` sütununda
//!   kişi başına bir karakter (`1` Deney, `0` Kontrol), `-kisi.csv`'deki sırayla. Aynı tasarımı
//!   paylaşan senaryoların atamaları burada yeniden çekilir ve dosyadakiyle bayt bayt aynı olduğu
//!   denetlenir;
//! - `analiz_<ad>-ozet.csv` (senaryo başına): `tabaka_sayisi`, `alfa`, `b`, `tur` (`sayi` ya da
//!   `evet_hayir`), `atama` (atama dosyasının senaryo adı).
//!
//! Atamalar çekirdeğin kendi çekicisiyle (`KosulluCekici::blok`, analiz tohumu) çekilir; bu,
//! `Analiz::blok`'un yaptığının aynısıdır. R betiği yalnızca bu dosyaları okur.

#[cfg(not(feature = "test-helpers"))]
compile_error!("analiz_girdileri yalnızca `test-helpers` özelliğiyle derlenir");

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::PathBuf;

use equiset_core::analiz::{
    B, BLOK, BLOK_SAYISI, KosulluCekici, SonucTuru, analiz_dosyasi_oku, analiz_tohumu,
    sonuc_degerleri, tasarim_kur,
};

#[path = "../tests/analiz_senaryolar/mod.rs"]
mod analiz_senaryolar;

fn main() {
    let dizin = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../validation/girdiler");
    std::fs::create_dir_all(&dizin).unwrap();
    // Atama dosyası adı → içerik (aynı tasarımı paylaşanlar için karşılaştırma).
    let mut atamalar: BTreeMap<&'static str, String> = BTreeMap::new();
    for sen in analiz_senaryolar::tumu() {
        let d = analiz_dosyasi_oku(&sen.xlsx).unwrap();
        let t = tasarim_kur(&d).unwrap();
        let s = sonuc_degerleri(&d, &sen.istek.sutun, sen.istek.tur).unwrap();

        // Persons konumuna göre Y.
        let mut kisi_y: Vec<Option<f64>> = vec![None; t.gozlenen_deney.len()];
        for (kisi, y) in t.satir_kisi.iter().zip(&s.y) {
            if let (Some(k), Some(y)) = (kisi, y) {
                kisi_y[*k as usize] = Some(*y);
            }
        }
        // Atananlar, persons sırasıyla, tabakalarıyla.
        let mut atananlar: Vec<(u32, usize)> = t
            .atanan
            .iter()
            .enumerate()
            .flat_map(|(si, uyeler)| uyeler.iter().map(move |&p| (p, si)))
            .collect();
        atananlar.sort_unstable();

        let mut k = String::from("tabaka,grup,y\n");
        for &(p, si) in &atananlar {
            let g = if t.gozlenen_deney[p as usize] {
                'T'
            } else {
                'C'
            };
            match kisi_y[p as usize] {
                Some(y) => writeln!(k, "{si},{g},{y:.17e}").unwrap(),
                None => writeln!(k, "{si},{g},NA").unwrap(),
            }
        }
        std::fs::write(dizin.join(format!("analiz_{}-kisi.csv", sen.ad)), k).unwrap();

        let tohum = analiz_tohumu(t.sonuc.config.seed);
        let mut a = String::from("deney\n");
        let mut deneme = 0u64;
        for i in 0..BLOK_SAYISI {
            let mut c = KosulluCekici::blok(&t, tohum, i);
            let mut kabul = 0;
            while kabul < BLOK {
                deneme += 1;
                if c.dene() {
                    kabul += 1;
                    let deney = c.deney_mi();
                    for &(p, _) in &atananlar {
                        a.push(if deney[p as usize] { '1' } else { '0' });
                    }
                    a.push('\n');
                }
            }
        }
        match atamalar.get(sen.atama) {
            Some(onceki) => assert!(
                *onceki == a,
                "{}: atamalar {} senaryosununkilerle aynı değil",
                sen.ad,
                sen.atama
            ),
            None => {
                assert_eq!(
                    sen.ad, sen.atama,
                    "{}: atama dosyasının sahibi önce gelmeli",
                    sen.ad
                );
                std::fs::write(dizin.join(format!("analiz_{}-atama.csv", sen.ad)), &a).unwrap();
                atamalar.insert(sen.atama, a);
            }
        }

        let tur = match sen.istek.tur {
            SonucTuru::Sayi => "sayi",
            SonucTuru::EvetHayir => "evet_hayir",
        };
        let o = format!(
            "anahtar,deger\ntabaka_sayisi,{}\nalfa,{}\nb,{B}\ntur,{tur}\natama,{}\n",
            t.atanan.len(),
            sen.istek.alfa.value(),
            sen.atama
        );
        std::fs::write(dizin.join(format!("analiz_{}-ozet.csv", sen.ad)), o).unwrap();
        println!(
            "analiz_{}: atanan = {}, sonucu olan = {}, tabaka = {}, deneme = {deneme}, atama = {}",
            sen.ad,
            atananlar.len(),
            atananlar
                .iter()
                .filter(|&&(p, _)| kisi_y[p as usize].is_some())
                .count(),
            t.atanan.len(),
            sen.atama
        );
    }
}
