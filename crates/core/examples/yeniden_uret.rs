//! Tarayıcının ürettiği sonuç dosyasını yerel çekirdekle yeniden üretir ve bayt bayt karşılaştırır:
//! `cargo run -q --locked --release -p equiset-core --example yeniden_uret -- <girdi.xlsx> <sonuc.xlsx>
//! [--yapilandirma-yaz <yol>]`.
//!
//! Yapılandırma (ve girdi özeti) sonuç dosyasının Parametreler sayfasından okunur; girdinin
//! SHA-256'sı tutmazsa çıkış 2 (`girdi farklı`). Yeniden üretilen baytlar aynıysa çıkış 0 ve
//! `ayni <sha256>`; değilse çıkış 1 ve `farkli tarayici=<sha> yerel=<sha>` ile ilk farklı bayt.
//! `--yapilandirma-yaz` dosyadaki yapılandırmayı `{ "config": …, "girdi_sha256": … }` JSON'u
//! olarak yazar (karşılaştırmadan önce; girdi farklı olsa da yazılır).

use std::process::ExitCode;

use equiset_core::io::parametreler::{SonucParametreleri, parametreler_oku};
use equiset_core::io::sonuc::sonuc_yaz;
use equiset_core::{Allocator, CoreError, girdi_ozeti};

/// Bir `step` çağrısındaki en çok çekim (sonuca etkisi yok; yalnız döngü adımı).
const ADIM: u32 = 100_000;

#[derive(Debug, Clone, PartialEq)]
enum Karar {
    Ayni {
        sha: String,
    },
    Farkli {
        tarayici: String,
        yerel: String,
        /// İlk farklı baytın konumu (biri ötekinin öneki ise kısa olanın uzunluğu).
        konum: usize,
        tarayici_uzunluk: usize,
        yerel_uzunluk: usize,
    },
    GirdiFarkli {
        dosyadaki: String,
        girdi: String,
    },
}

impl Karar {
    fn cikis_kodu(&self) -> u8 {
        match self {
            Karar::Ayni { .. } => 0,
            Karar::Farkli { .. } => 1,
            Karar::GirdiFarkli { .. } => 2,
        }
    }

    fn metin(&self) -> String {
        match self {
            Karar::Ayni { sha } => format!("ayni {sha}"),
            Karar::Farkli {
                tarayici,
                yerel,
                konum,
                tarayici_uzunluk,
                yerel_uzunluk,
            } => format!(
                "farkli tarayici={tarayici} yerel={yerel} ilk_farkli_bayt={konum} \
                 uzunluk_tarayici={tarayici_uzunluk} uzunluk_yerel={yerel_uzunluk}"
            ),
            Karar::GirdiFarkli { dosyadaki, girdi } => {
                format!("girdi farklı: dosyadaki={dosyadaki} girdi={girdi}")
            }
        }
    }
}

fn karsilastir(tarayici: &[u8], yerel: &[u8]) -> Karar {
    if tarayici == yerel {
        return Karar::Ayni {
            sha: girdi_ozeti(tarayici),
        };
    }
    let konum = tarayici
        .iter()
        .zip(yerel)
        .position(|(a, b)| a != b)
        .unwrap_or(tarayici.len().min(yerel.len()));
    Karar::Farkli {
        tarayici: girdi_ozeti(tarayici),
        yerel: girdi_ozeti(yerel),
        konum,
        tarayici_uzunluk: tarayici.len(),
        yerel_uzunluk: yerel.len(),
    }
}

/// Dosyadaki yapılandırma ve girdi özeti, çekirdeğin `serde_json` yazımıyla.
fn yapilandirma_json(p: &SonucParametreleri) -> Result<String, CoreError> {
    let deger = serde_json::json!({
        "config": serde_json::to_value(&p.config)
            .map_err(|e| CoreError::Yazilamadi(e.to_string()))?,
        "girdi_sha256": p.girdi_sha256,
    });
    serde_json::to_string_pretty(&deger).map_err(|e| CoreError::Yazilamadi(e.to_string()))
}

/// Girdi özetini denetler; tutarsa atamayı yeniden çalıştırıp sonuç dosyasını yazar ve karşılaştırır.
fn yeniden_uret(girdi: &[u8], tarayici: &[u8], p: &SonucParametreleri) -> Result<Karar, CoreError> {
    let ozet = girdi_ozeti(girdi);
    if ozet != p.girdi_sha256 {
        return Ok(Karar::GirdiFarkli {
            dosyadaki: p.girdi_sha256.clone(),
            girdi: ozet,
        });
    }
    // Dosyanın sürümünün düzey kuralıyla (spec §4.3); eski sürüm dosyalarında baytlar biçim
    // farkı yüzünden yine de ayrışır, atama aynı kalır.
    let mut a = Allocator::surumle(girdi, p.config.clone(), p.bicim_surumu)?;
    while !a.step(ADIM)?.accepted {}
    let yerel = sonuc_yaz(&a.finish()?)?;
    Ok(karsilastir(tarayici, &yerel))
}

struct Argumanlar {
    girdi: String,
    sonuc: String,
    yapilandirma_yaz: Option<String>,
}

fn argumanlar(mut a: impl Iterator<Item = String>) -> Result<Argumanlar, String> {
    let mut konumsal = Vec::new();
    let mut yapilandirma_yaz = None;
    while let Some(x) = a.next() {
        if x == "--yapilandirma-yaz" {
            yapilandirma_yaz = Some(a.next().ok_or("--yapilandirma-yaz bir yol ister")?);
        } else {
            konumsal.push(x);
        }
    }
    let [girdi, sonuc]: [String; 2] = konumsal.try_into().map_err(
        |_| "kullanım: yeniden_uret <girdi.xlsx> <sonuc.xlsx> [--yapilandirma-yaz <yol>]",
    )?;
    Ok(Argumanlar {
        girdi,
        sonuc,
        yapilandirma_yaz,
    })
}

fn calistir() -> Result<Karar, String> {
    let a = argumanlar(std::env::args().skip(1))?;
    let oku = |yol: &str| std::fs::read(yol).map_err(|e| format!("{yol} okunamadı: {e}"));
    let girdi = oku(&a.girdi)?;
    let tarayici = oku(&a.sonuc)?;
    let p = parametreler_oku(&tarayici).map_err(|e| e.to_string())?;
    if let Some(yol) = &a.yapilandirma_yaz {
        let j = yapilandirma_json(&p).map_err(|e| e.to_string())?;
        std::fs::write(yol, j).map_err(|e| format!("{yol} yazılamadı: {e}"))?;
    }
    yeniden_uret(&girdi, &tarayici, &p).map_err(|e| e.to_string())
}

fn main() -> ExitCode {
    match calistir() {
        Ok(k) => {
            println!("{}", k.metin());
            ExitCode::from(k.cikis_kodu())
        }
        Err(e) => {
            eprintln!("hata: {e}");
            ExitCode::from(3)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use equiset_core::Tur::{Kullanilamaz, Sayi, Secenek};
    use equiset_core::{
        AcceptanceProb, Alfa, AllocationConfig, ColumnSpec, MissingMethod, parse_sheet,
    };

    const KUCUK: &[u8] = include_bytes!("../../../testdata/ornek-kucuk.xlsx");
    const EKSIK: &[u8] = include_bytes!("../../../testdata/eksik-veri.xlsx");

    /// ornek-kucuk.xlsx için sabit tohumlu yapılandırma (sentetik veri).
    fn yapilandirma() -> AllocationConfig {
        let p = parse_sheet(KUCUK, "Katılımcılar", 1).unwrap();
        // Kimlik (kimlik_sutunu), Yaş, Cinsiyet, Öğrenim düzeyi; İl ve Şube kapalı.
        let alanlar = [
            (Kullanilamaz, false),
            (Sayi, true),
            (Secenek, true),
            (Secenek, true),
            (Kullanilamaz, false),
            (Kullanilamaz, false),
        ];
        assert_eq!(p.headers.len(), alanlar.len());
        AllocationConfig {
            input_name: "ornek-kucuk.xlsx".into(),
            sheet: "Katılımcılar".into(),
            header_row: 1,
            kimlik_sutunu: Some(0),
            columns: p
                .headers
                .iter()
                .zip(alanlar)
                .enumerate()
                .map(|(i, (h, (tur, dengelensin)))| ColumnSpec {
                    index: i as u32,
                    header: h.clone(),
                    tur,
                    dengelensin,
                    esit_dagit: false,
                    merges: vec![],
                    ondalik_ayirici: Default::default(),
                    apa_goster: true,
                })
                .collect(),
            n_t: 12,
            n_c: 13,
            group_labels: ("Deney".into(), "Kontrol".into()),
            p_a: AcceptanceProb::P05,
            alfa: Alfa::A05,
            missing: MissingMethod::MeanIndicator,
            seed: 42,
            created_at_unix_ms: 1_700_000_000_000,
            dil: equiset_core::Dil::Tr,
        }
    }

    fn sonuc_dosyasi() -> Vec<u8> {
        let mut a = Allocator::new(KUCUK, yapilandirma()).unwrap();
        while !a.step(ADIM).unwrap().accepted {}
        sonuc_yaz(&a.finish().unwrap()).unwrap()
    }

    #[test]
    fn kendi_ciktisi_ayni() {
        let s = sonuc_dosyasi();
        let p = parametreler_oku(&s).unwrap();
        let k = yeniden_uret(KUCUK, &s, &p).unwrap();
        assert_eq!(
            k,
            Karar::Ayni {
                sha: girdi_ozeti(&s)
            }
        );
        assert_eq!(k.cikis_kodu(), 0);
        assert_eq!(k.metin(), format!("ayni {}", girdi_ozeti(&s)));
    }

    #[test]
    fn bir_bayt_bozulunca_farkli() {
        let s = sonuc_dosyasi();
        // İlk zip yerel başlığındaki değişiklik saati (bayt 10): dosya okunabilir kalır.
        let mut bozuk = s.clone();
        bozuk[10] ^= 0x01;
        let p = parametreler_oku(&bozuk).unwrap();
        let k = yeniden_uret(KUCUK, &bozuk, &p).unwrap();
        assert_eq!(k.cikis_kodu(), 1);
        let Karar::Farkli {
            tarayici,
            yerel,
            konum,
            ..
        } = &k
        else {
            panic!("farkli beklenirdi: {k:?}");
        };
        assert_eq!(*konum, 10);
        assert_eq!(tarayici, &girdi_ozeti(&bozuk));
        assert_eq!(yerel, &girdi_ozeti(&s));
        assert!(k.metin().starts_with(&format!(
            "farkli tarayici={} yerel={} ilk_farkli_bayt=10",
            girdi_ozeti(&bozuk),
            girdi_ozeti(&s)
        )));
    }

    #[test]
    fn baska_girdi_cikis_2() {
        let s = sonuc_dosyasi();
        let p = parametreler_oku(&s).unwrap();
        let k = yeniden_uret(EKSIK, &s, &p).unwrap();
        assert_eq!(
            k,
            Karar::GirdiFarkli {
                dosyadaki: girdi_ozeti(KUCUK),
                girdi: girdi_ozeti(EKSIK),
            }
        );
        assert_eq!(k.cikis_kodu(), 2);
        assert!(k.metin().starts_with("girdi farklı"));
    }

    #[test]
    fn uzunluk_farki_kisa_olanin_sonunda() {
        let k = karsilastir(b"abc", b"abcd");
        assert!(matches!(k, Karar::Farkli { konum: 3, .. }));
    }

    #[test]
    fn yapilandirma_dokumu_config_ve_ozet() {
        let s = sonuc_dosyasi();
        let p = parametreler_oku(&s).unwrap();
        let j: serde_json::Value = serde_json::from_str(&yapilandirma_json(&p).unwrap()).unwrap();
        assert_eq!(j["girdi_sha256"], girdi_ozeti(KUCUK));
        let c: AllocationConfig = serde_json::from_value(j["config"].clone()).unwrap();
        assert_eq!(c, yapilandirma());
        assert_eq!(j["config"]["seed"], "42");
        assert_eq!(j.as_object().unwrap().len(), 2);
    }

    #[test]
    fn argumanlar_okunur() {
        let a = argumanlar(
            ["g.xlsx", "--yapilandirma-yaz", "y.json", "s.xlsx"]
                .map(String::from)
                .into_iter(),
        )
        .unwrap();
        assert_eq!(
            (
                a.girdi.as_str(),
                a.sonuc.as_str(),
                a.yapilandirma_yaz.as_deref()
            ),
            ("g.xlsx", "s.xlsx", Some("y.json"))
        );
        assert!(argumanlar(["g.xlsx"].map(String::from).into_iter()).is_err());
        assert!(
            argumanlar(
                ["g", "s", "--yapilandirma-yaz"]
                    .map(String::from)
                    .into_iter()
            )
            .is_err()
        );
    }
}
