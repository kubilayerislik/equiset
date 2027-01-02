//! Atamanın yeniden üretilmesi ve M denetimi (Görev 2; spec Karar 3 madde 1–2, §4.1 madde 3,
//! §5.4, §5.7).
//!
//! Atama, sonuç dosyasının Atama sayfasından okunan özgün sütunlarla (`Satır no` sırasıyla) ve
//! Parametreler'deki yapılandırmayla ve dosyanın `bicim_surumu`'suyla, atamanın kod yoluyla
//! (`Allocator::sayfadan_surumle`, `step`, `finish`) yeniden üretilir. Ardından tam üç denetim bu sırayla yapılır; ilk fark analizi
//! nedeniyle durdurur (proje sahibi, 20 Aralık 2026):
//! 1. dosyanın Grup sütunu, yeniden üretilen `atama.gruplar` ile satır satır;
//! 2. M, `to_bits` ile (tolerans yok);
//! 3. yeniden üretimin `veri_ozetleri`'si, Parametreler'dekilerle.
//!
//! Sınır: Parametreler özgün hücrelerin kendisini saklamaz. Dengede ve APA tablosunda
//! kullanılmayan bir sütundaki değer değişikliği yakalanmaz; bu değişiklik analizi de etkilemez.
//! Bu görev yalnızca tasarımı kurar; çekiliş yapmaz.

use sha2::{Digest, Sha256};

use crate::analiz::hata::{AnalizHatasi, AtamaAdlari, UretimNedeni};
use crate::analiz::oku::AnalizDosyasi;
use crate::config::AllocationConfig;
use crate::error::Ayrinti;
use crate::error::CoreError;
use crate::io::ParsedSheet;
use crate::kriter::{Grup, Kriter};
use crate::rerand::{AllocationResult, Allocator};
use crate::schema::{Value, interpret};

/// Yeniden üretilmiş ve denetlenmiş tasarım.
#[derive(Debug, Clone)]
pub struct Tasarim {
    /// Yeniden üretimin sonucu (`Allocator::finish`).
    pub sonuc: AllocationResult,
    /// Tabaka başına (plan sırasıyla) atanan kişilerin persons konumları, dosya sırasıyla.
    pub atanan: Vec<Vec<u32>>,
    /// Persons sırasıyla: gözlenen atamada Deney mi.
    pub gozlenen_deney: Vec<bool>,
    /// Sayfa satırı (`AnalizDosyasi::sayfa.rows` dizini) → persons konumu; atamaya uygun
    /// olmayan (eksik veriden dışarıda kalan) satırlarda `None`.
    pub satir_kisi: Vec<Option<u32>>,
    /// Atamanın içerikten hesaplanan parmak izi (spec §5.5): her satır için `Satır no`, grup ve
    /// özgün hücrelerin kanonik JSON'unun SHA-256'sı (küçük harfli onaltılık).
    pub parmak_izi: String,
    /// Atamanın ölçütü (V, eşik, tabaka ağırlıkları); referans çekimleri bunu kullanır.
    pub(crate) kriter: Kriter,
}

/// Grubun Grup sütunundaki etiketi; atanmayanlarınki dosyanın dilinde (`config.dil`; sürüm 1–2
/// dosyalarında Türkçe).
fn grup_etiketi(config: &AllocationConfig, g: Grup) -> &str {
    match g {
        Grup::Deney => &config.group_labels.0,
        Grup::Kontrol => &config.group_labels.1,
        Grup::Atanmadi => config.dil.metinler().deger.atanmadi,
    }
}

/// Parmak izinde hücrenin değeri: `Value` yorumu. `Int` ile `Float` aynı yazılır. Tarih, seri
/// sayısıyla aynı sayı olarak yazılır: Excel'de kaydedilip tarih biçimi düşmüş bir hücre
/// (tarih → seri sayı, Review Focus 1) parmak izini değiştirmez.
fn kanonik(v: Value) -> Value {
    match v {
        Value::Date(s) => Value::Number {
            value: if s == 0.0 { 0.0 } else { s },
            leading_zero: false,
        },
        diger => diger,
    }
}

/// Parmak izi: her satır için `[Satır no, grup, [hücreler]]`, `serde_json::to_vec` ile.
fn parmak_izi(sayfa: &ParsedSheet, gruplar: &[Grup]) -> Result<String, AnalizHatasi> {
    let satirlar: Vec<(u32, Grup, Vec<Value>)> = sayfa
        .rows
        .iter()
        .zip(gruplar)
        .map(|(r, g)| {
            let hucreler = r.cells.iter().map(|c| kanonik(interpret(c))).collect();
            (r.excel_row, *g, hucreler)
        })
        .collect();
    let json = serde_json::to_vec(&satirlar)
        .map_err(|e| AnalizHatasi::ic("parmak_izi", |t| (t.parmak_izi)(&e.to_string())))?;
    Ok(Sha256::digest(&json)
        .iter()
        .map(|x| format!("{x:02x}"))
        .collect())
}

/// Yeniden üretimde çekirdeğin verdiği hata: `CoreError::IcHata` iç hatadır (düzeltme turu 1);
/// öbürleri (ör. satır silindiği için tabaka küçüldü, kayıtlı çekim sayısında kabul gelmedi)
/// "dosya ile tasarım uyuşmuyor"dur. Çekirdek hatası yapısıyla saklanır: iletide "dosya
/// değiştirilmiş görünüyor" yazar, çekirdeğin ayrıntısı "Ayrıntı" altındadır (satır 12).
fn cekirdek_hatasi(adlar: &AtamaAdlari, e: CoreError) -> AnalizHatasi {
    match e {
        CoreError::IcHata(ayrinti) => AnalizHatasi::IcHata(ayrinti),
        e => uretilemedi(adlar, UretimNedeni::Cekirdek(e)),
    }
}

fn uretilemedi(adlar: &AtamaAdlari, neden: UretimNedeni) -> AnalizHatasi {
    AnalizHatasi::AnalizYenidenUretilemedi {
        adlar: Box::new(adlar.clone()),
        neden,
        satir_silmeyin: false,
    }
}

/// Atamayı yeniden üretir ve dosyayla karşılaştırır (modül belgesindeki üç denetim).
///
/// Yeniden üretim tutmadığında (`AnalizYenidenUretilemedi`) ve Atama'daki satır sayısı
/// Parametreler'deki `n_toplam`'dan azsa iletinin sonuna "satırı silmeyin" cümlesi eklenir
/// (düzeltme turu 1, seçenek B; yalnızca azsa: kesin metinlerin koşulları, madde 7, proje sahibi,
/// 23 Aralık 2026). Satır sayısı ayrı bir denetim değildir; yalnızca iletiyi seçer.
pub fn tasarim_kur(d: &AnalizDosyasi) -> Result<Tasarim, AnalizHatasi> {
    yeniden_uret(d).map_err(|e| match e {
        AnalizHatasi::AnalizYenidenUretilemedi { adlar, neden, .. }
            if d.n_toplam.is_some_and(|n| d.sayfa.rows.len() < n as usize) =>
        {
            AnalizHatasi::AnalizYenidenUretilemedi {
                adlar,
                neden,
                satir_silmeyin: true,
            }
        }
        e => e,
    })
}

fn yeniden_uret(d: &AnalizDosyasi) -> Result<Tasarim, AnalizHatasi> {
    let p = &d.parametreler;
    let cekirdek = |e| cekirdek_hatasi(&d.adlar, e);

    // Yeniden üretim: atamanın kod yolu, kayıtlı çekim sayısı kadar; dosyanın kendi biçim
    // sürümünün kuralıyla (Görev 20a). Bugünkü `BICIM_SURUMU` eski dosyalarda verideki
    // "Other"/"Missing"/"TRUE"/"FALSE"yi işaretli düzeye katar ve "Not assigned"ı yasaklar.
    let mut a = Allocator::sayfadan_surumle(
        d.sayfa.clone(),
        p.config.clone(),
        p.girdi_sha256.clone(),
        p.bicim_surumu,
    )
    .map_err(cekirdek)?;
    a.step(u32::try_from(p.atama.cekim).unwrap_or(u32::MAX))
        .map_err(cekirdek)?;
    let kriter = a.kriter_ic().clone();
    let sonuc = a.finish().map_err(cekirdek)?;

    let n_satir = d.sayfa.rows.len();
    let mut satir_kisi: Vec<Option<u32>> = vec![None; n_satir];
    for (k, &s) in sonuc.kodlama.persons.iter().enumerate() {
        let k = u32::try_from(k).map_err(|e| AnalizHatasi::IcHata(Ayrinti::ham(e)))?;
        *satir_kisi
            .get_mut(s as usize)
            .ok_or_else(|| AnalizHatasi::ic("persons_satiri", |t| (t.persons_satiri)(s)))? =
            Some(k);
    }
    if d.gruplar.len() != n_satir {
        return Err(AnalizHatasi::ic("grup_sayisi", |t| {
            t.grup_sayisi.to_string()
        }));
    }

    // 1. Grup sütunu, satır satır.
    for ((r, &dosyada), kisi) in d.sayfa.rows.iter().zip(&d.gruplar).zip(&satir_kisi) {
        let uretilen = kisi.map_or(Grup::Atanmadi, |k| sonuc.atama.gruplar[k as usize]);
        if uretilen != dosyada {
            return Err(uretilemedi(
                &d.adlar,
                UretimNedeni::GrupFarkli {
                    satir: r.excel_row,
                    dosyada: grup_etiketi(&p.config, dosyada).to_string(),
                    uretilen: grup_etiketi(&p.config, uretilen).to_string(),
                },
            ));
        }
    }

    // 2. M, bit düzeyinde (spec §5.7).
    if sonuc.atama.m.to_bits() != p.atama.m.to_bits() {
        return Err(AnalizHatasi::AnalizMTutmadi {
            dosyada: p.atama.m,
            uretilen: sonuc.atama.m,
        });
    }

    // 3. Veri özetleri, Parametreler'dekilerle.
    if sonuc.veri_ozetleri != p.veri_ozetleri {
        let (u, f) = (&sonuc.veri_ozetleri.sutunlar, &p.veri_ozetleri.sutunlar);
        let ilk = (0..u.len().max(f.len())).find(|&i| u.get(i) != f.get(i));
        let sutun = ilk
            .and_then(|i| f.get(i).or(u.get(i)))
            .map(|s| s.baslik.clone());
        return Err(uretilemedi(&d.adlar, UretimNedeni::VeriOzeti { sutun }));
    }

    let gruplar = &sonuc.atama.gruplar;
    let atanan = sonuc
        .plan
        .tabakalar
        .iter()
        .map(|t| {
            t.uyeler
                .iter()
                .copied()
                .filter(|&u| gruplar[u as usize] != Grup::Atanmadi)
                .collect()
        })
        .collect();
    let gozlenen_deney = gruplar.iter().map(|&g| g == Grup::Deney).collect();
    let parmak_izi = parmak_izi(&d.sayfa, &d.gruplar)?;

    Ok(Tasarim {
        sonuc,
        atanan,
        gozlenen_deney,
        satir_kisi,
        parmak_izi,
        kriter,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Cell, ParsedRow};

    fn iz(hucreler: Vec<Cell>) -> String {
        let sayfa = ParsedSheet {
            headers: (0..hucreler.len()).map(|i| format!("S{i}")).collect(),
            rows: vec![ParsedRow {
                excel_row: 2,
                cells: hucreler,
            }],
            warnings: Vec::new(),
        };
        parmak_izi(&sayfa, &[Grup::Deney]).unwrap()
    }

    /// Düzeltme turu 1: yeniden üretimde çekirdeğin iç hatası iç hatadır; öbür çekirdek hataları
    /// "dosya ile tasarım uyuşmuyor"dur.
    #[test]
    fn cekirdek_hatasi_eslemesi() {
        let adlar = AtamaAdlari {
            sayfa: "Atama".into(),
            satir_no: "Satır no".into(),
            grup: "Grup".into(),
            tabaka: "Tabaka".into(),
            neden: "Atanmama nedeni".into(),
        };
        match cekirdek_hatasi(&adlar, CoreError::IcHata(Ayrinti::ham("bozuk"))) {
            AnalizHatasi::IcHata(s) => assert_eq!(s, Ayrinti::ham("bozuk")),
            diger => panic!("{diger:?}"),
        }
        match cekirdek_hatasi(&adlar, CoreError::KabulYok) {
            AnalizHatasi::AnalizYenidenUretilemedi {
                neden: UretimNedeni::Cekirdek(CoreError::KabulYok),
                satir_silmeyin: false,
                ..
            } => {}
            diger => panic!("{diger:?}"),
        }
    }

    /// Review Focus 1: `Int` → `Float`, tarih → seri sayı, hata → boş parmak izini değiştirmez;
    /// değer değişikliği değiştirir.
    #[test]
    fn parmak_izi_excel_donusumlerinde_ayni() {
        let a = iz(vec![
            Cell::Int(5),
            Cell::DateTime(45_000.0),
            Cell::Error("#N/A".into()),
            Cell::String(" metin ".into()),
        ]);
        let b = iz(vec![
            Cell::Float(5.0),
            Cell::Float(45_000.0),
            Cell::Empty,
            Cell::String("metin".into()),
        ]);
        assert_eq!(a, b);
        let c = iz(vec![
            Cell::Float(5.5),
            Cell::Float(45_000.0),
            Cell::Empty,
            Cell::String("metin".into()),
        ]);
        assert_ne!(a, c);
    }
}
