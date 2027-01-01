//! Sonuç dosyasını analiz için okuma: sürüm denetimi, Atama sayfası, `Satır no` kuralı ve grup
//! etiketleri.
//!
//! `Satır no` kuralı (plan, 19 Aralık 2026): `Satır no`, girdi dosyasındaki Excel satır
//! numarasıdır. Değerler birbirinden farklı pozitif tam sayılardır; değilse analiz durur. Dosya
//! `Satır no`'ya göre artan sırada dizilir. Eksik ya da fazla satır burada değil, yeniden
//! üretimde yakalanır.

use std::collections::BTreeMap;
use std::io::Cursor;

use calamine::{Data, Reader, Xlsx, open_workbook_from_rs};
use sha2::{Digest, Sha256};

use crate::analiz::hata::{AnalizHatasi, SatirNoNedeni};
use crate::analiz::metinler::tr as m;
use crate::error::Ayrinti;
use crate::io::sayfa::{SayfaGorevi, parametreler_sayfasi, sayfa_bul};
use crate::metin::{Dil, TANINAN};
use crate::{Cell, CoreError, Grup, ParsedRow, ParsedSheet, SonucParametreleri};
use crate::{parametreler_oku, parse_sheet, sutun_harfi};

/// Analiz edilebilen en eski araç sürümü (spec §5.4).
const EN_ESKI_SURUM: (u64, u64, u64) = (0, 2, 0);
/// Parametreler'deki araç sürümü satırının anahtarı.
const ANAHTAR_ARAC_SURUMU: &str = "arac_surumu";
/// Parametreler'deki toplam satır (kişi) sayısı satırının anahtarı.
const ANAHTAR_N_TOPLAM: &str = "n_toplam";
/// Parametreler'deki atama zamanı satırının anahtarı (sonuç dosyası, `olusturma_zamani`).
const ANAHTAR_OLUSTURMA_ZAMANI: &str = "olusturma_zamani";

/// Analiz için okunmuş sonuç dosyası.
#[derive(Debug, Clone, PartialEq)]
pub struct AnalizDosyasi {
    pub parametreler: SonucParametreleri,
    /// Analize verilen dosyanın SHA-256'sı (küçük harfli onaltılık).
    pub dosya_sha256: String,
    /// Özgün sütunlar (`atama_basliklari` sırasıyla, dört ek sütun hariç); satırlar `Satır no`'ya
    /// göre sıralı, `excel_row = Satır no`. Uyarı listesi boştur.
    pub sayfa: ParsedSheet,
    /// Sayfa satırı sırasıyla, Grup sütununun etiketinden.
    pub gruplar: Vec<Grup>,
    /// Dört ek sütundan sonraki başlıklar (sonuç sütunu adayları).
    pub adaylar: Vec<String>,
    /// `aday_hucreleri[j][i]`: `adaylar[j]` sütununun sayfa satırı `i`'deki hücresi. Excel hata
    /// hücreleri `Cell::Error` olarak korunur.
    pub aday_hucreleri: Vec<Vec<Cell>>,
    /// Sayfa satırı sırasıyla: kimlik sütunu varsa ve hücre doluysa onun metni, değilse
    /// "Satır N" (`Satır no`). Yalnızca listeleme içindir; eşleştirme `Satır no` ile yapılır.
    pub kimlikler: Vec<String>,
    /// Parametreler'deki `n_toplam` satırı (C sütunu): atamada girdi sayfasının kişi satırı
    /// sayısı. Yalnızca yeniden üretim tutmadığında iletiyi seçer (satır silmeyin); ayrı bir
    /// denetim değildir. Satır yoksa ya da tam sayı değilse `None`.
    pub n_toplam: Option<u32>,
    /// Parametreler'deki `olusturma_zamani` satırının değeri (C sütunu), olduğu gibi: atamanın
    /// zamanı (Görev 11, beş noktadaki kararlar 2). v0.1.0'dan beri her sonuç dosyasında vardır;
    /// satır yoksa `None`. Metin olmayan hücre (Excel'in çevirdiği) kendi gösterimiyle alınır.
    pub atama_zamani: Option<String>,
}

fn parametre_hatasi(ayrinti: impl Into<String>) -> AnalizHatasi {
    AnalizHatasi::Cekirdek(CoreError::ParametrelerOkunamadi(Ayrinti::ham(
        ayrinti.into(),
    )))
}

/// Hücrenin listelemede ve iletilerde kullanılan metni.
pub(crate) fn hucre_metni(c: &Cell) -> String {
    match c {
        Cell::Empty => String::new(),
        Cell::String(s) | Cell::DateTimeIso(s) | Cell::DurationIso(s) | Cell::Error(s) => s.clone(),
        Cell::Float(f) | Cell::DateTime(f) => f.to_string(),
        Cell::Int(i) => i.to_string(),
        Cell::Bool(true) => m::MANTIKSAL_DOGRU.to_string(),
        Cell::Bool(false) => m::MANTIKSAL_YANLIS.to_string(),
    }
}

/// Parametreler sayfası yok: “Parametreler” sayfası yok.
fn sayfa_yok() -> AnalizHatasi {
    parametre_hatasi(format!(
        "\u{201c}{}\u{201d} {}",
        SayfaGorevi::Parametreler.varsayilan_ad(Dil::Tr),
        m::OKUNAMADI_SAYFA_YOK
    ))
}

/// `"0.3.1-dev"` gibi bir sürüm metninin sayısal kısmı; ön sürüm ve derleme ekleri atılır.
fn surum_coz(s: &str) -> Option<(u64, u64, u64)> {
    let sayisal = s.trim().split(['-', '+']).next()?;
    let mut parcalar = sayisal.split('.');
    let mut sayi = || -> Option<u64> { parcalar.next()?.parse().ok() };
    let surum = (sayi()?, sayi()?, sayi()?);
    parcalar.next().is_none().then_some(surum)
}

fn kitap_ac(xlsx: &[u8]) -> Result<Xlsx<Cursor<&[u8]>>, AnalizHatasi> {
    open_workbook_from_rs(Cursor::new(xlsx)).map_err(|e: calamine::XlsxError| {
        AnalizHatasi::Cekirdek(CoreError::Okunamadi(e.to_string()))
    })
}

/// Parametreler sayfasının aralığı. Sayfa adıyla değil içeriğiyle bulunur
/// (`parametreler_sayfasi`, spec §4.2; İngilizce dosyada adı "Parameters"). Bulunamazsa ileti
/// Görev 20b'den önceki gibi “Parametreler” sayfası yok der; birden çok aday sayfa çekirdeğin
/// hatasıyla reddedilir.
fn parametreler_araligi(xlsx: &[u8]) -> Result<calamine::Range<Data>, AnalizHatasi> {
    let mut kitap = kitap_ac(xlsx)?;
    let ad = match parametreler_sayfasi(&mut kitap) {
        Ok(ad) => ad,
        Err(e @ CoreError::ParametrelerBirdenCok { .. }) => return Err(AnalizHatasi::Cekirdek(e)),
        Err(_) => return Err(sayfa_yok()),
    };
    kitap.worksheet_range(&ad).map_err(|_| sayfa_yok())
}

/// Atama sayfasının dosyadaki adı: Parametreler'deki `sayfalar` eşlemesindeki ad → Türkçe ad →
/// İngilizce ad (`sayfa_bul`, spec §4.2). Hiçbiri yoksa Türkçe ad döner: okuma Görev 20b'den
/// önceki gibi o adla yapılır ve aynı hatayı verir (`SAYFA_YOK`'un sınıfı ayrı bir karar; plan,
/// Task 20).
fn atama_adi(xlsx: &[u8], p: &SonucParametreleri) -> Result<String, AnalizHatasi> {
    Ok(
        sayfa_bul(&kitap_ac(xlsx)?, SayfaGorevi::Atama, Some(&p.sayfalar))
            .unwrap_or_else(|_| SayfaGorevi::Atama.varsayilan_ad(Dil::Tr).to_string()),
    )
}

/// Atama sayfasının ham aralığı. `parse_sheet` hata hücrelerini boşalttığı için aday sütunların
/// hata hücreleri buradan geri alınır (spec §4.1 madde 8: eksik sayılan tek şey boş hücredir).
fn atama_ham(xlsx: &[u8], atama: &str) -> Result<calamine::Range<Data>, AnalizHatasi> {
    kitap_ac(xlsx)?
        .worksheet_range(atama)
        .map_err(|e| AnalizHatasi::Cekirdek(CoreError::Okunamadi(e.to_string())))
}

/// Atama sayfasındaki ilk birleştirilmiş hücre bölgesinin yeri ("F12:F13"; satır, sonra sütun
/// sırasıyla ilk bölge); yoksa `None`.
fn birlesik_bolge(xlsx: &[u8], atama: &str) -> Result<Option<String>, AnalizHatasi> {
    let bolgeler = kitap_ac(xlsx)?
        .merge_cells_by_sheet_name(atama)
        .map_err(|e| AnalizHatasi::Cekirdek(CoreError::Okunamadi(e.to_string())))?;
    Ok(bolgeler.iter().min_by_key(|b| (b.start, b.end)).map(|b| {
        format!(
            "{}{}:{}{}",
            sutun_harfi(b.start.1),
            u64::from(b.start.0) + 1,
            sutun_harfi(b.end.1),
            u64::from(b.end.0) + 1
        )
    }))
}

/// Parametreler sayfasındaki `arac_surumu` satırının değeri (C sütunu).
fn arac_surumu_oku(xlsx: &[u8]) -> Result<String, AnalizHatasi> {
    let aralik = parametreler_araligi(xlsx)?;
    for satir in aralik.rows() {
        if matches!(satir.first(), Some(Data::String(a)) if a == ANAHTAR_ARAC_SURUMU) {
            return match satir.get(2) {
                Some(Data::String(s)) => Ok(s.clone()),
                _ => Err(parametre_hatasi(format!(
                    "{ANAHTAR_ARAC_SURUMU} {}",
                    m::OKUNAMADI_DEGER_METIN_DEGIL
                ))),
            };
        }
    }
    Err(parametre_hatasi(format!(
        "{ANAHTAR_ARAC_SURUMU} {}",
        m::OKUNAMADI_SATIR_YOK
    )))
}

/// Parametreler sayfasındaki `olusturma_zamani` satırının değeri (C sütunu), olduğu gibi; satır
/// ya da değer yoksa `None`.
fn atama_zamani_oku(xlsx: &[u8]) -> Result<Option<String>, AnalizHatasi> {
    let aralik = parametreler_araligi(xlsx)?;
    Ok(aralik
        .rows()
        .find(|s| matches!(s.first(), Some(Data::String(a)) if a == ANAHTAR_OLUSTURMA_ZAMANI))
        .and_then(|s| match s.get(2) {
            None | Some(Data::Empty) => None,
            Some(Data::String(v)) => Some(v.clone()),
            Some(d) => Some(d.to_string()),
        }))
}

/// Parametreler sayfasındaki `n_toplam` satırının değeri (C sütunu, metin olarak yazılır); satır
/// yoksa ya da değer tam sayı değilse `None`.
fn n_toplam_oku(xlsx: &[u8]) -> Result<Option<u32>, AnalizHatasi> {
    let aralik = parametreler_araligi(xlsx)?;
    Ok(aralik
        .rows()
        .find(|s| matches!(s.first(), Some(Data::String(a)) if a == ANAHTAR_N_TOPLAM))
        .and_then(|s| match s.get(2) {
            Some(Data::String(v)) => v.trim().parse().ok(),
            _ => None,
        }))
}

/// `Satır no` hücresinin değeri: pozitif tam sayı (`u32`'ye sığan).
fn satir_no_degeri(c: &Cell) -> Option<u32> {
    let x = match c {
        Cell::Float(f) => *f,
        Cell::Int(i) => return u32::try_from(*i).ok().filter(|&n| n > 0),
        _ => return None,
    };
    (x.is_finite() && x.fract() == 0.0 && x >= 1.0 && x <= f64::from(u32::MAX)).then_some(x as u32)
}

/// Sonuç dosyasını analiz için okur. Denetim sırası: sürüm (`arac_surumu`), Parametreler,
/// Atama sayfasının sütunları, `Satır no`, grup etiketleri.
pub fn analiz_dosyasi_oku(xlsx: &[u8]) -> Result<AnalizDosyasi, AnalizHatasi> {
    let surum = arac_surumu_oku(xlsx)?;
    let sayisal = surum_coz(&surum).ok_or_else(|| {
        parametre_hatasi(format!(
            "{ANAHTAR_ARAC_SURUMU} {}: {surum}",
            m::OKUNAMADI_SURUM
        ))
    })?;
    if sayisal < EN_ESKI_SURUM {
        return Err(AnalizHatasi::AnalizSurumDesteklenmiyor { surum });
    }

    let parametreler = parametreler_oku(xlsx)?;
    // Birleştirilmiş bölgede yalnızca ilk hücrenin değeri saklıdır; öbür satırların değeri
    // sessizce yanlış okunurdu (`parse_sheet` ilk hücrenin değerini bölgeye kopyalar). Aracın
    // yazdığı Atama sayfasında birleştirilmiş hücre yoktur (proje sahibi, 20 Aralık 2026).
    let atama = atama_adi(xlsx, &parametreler)?;
    if let Some(bolge) = birlesik_bolge(xlsx, &atama)? {
        return Err(AnalizHatasi::AnalizBirlesikHucre { bolge });
    }
    let ham = parse_sheet(xlsx, &atama, 1)?;

    // Sütunlar: özgün sütunlar, ardından dört ek sütun (`atama_basliklari`); sonra adaylar.
    let ek = &parametreler.atama_sutunlari;
    let basliklar = &parametreler.atama_basliklari;
    let ek_adlar = [&ek.satir_no, &ek.grup, &ek.tabaka, &ek.neden];
    let n = basliklar
        .len()
        .checked_sub(ek_adlar.len())
        .filter(|&n| basliklar[n..].iter().eq(ek_adlar))
        .ok_or_else(|| {
            parametre_hatasi(format!("atama_basliklari, {}", m::OKUNAMADI_EK_SUTUNLAR))
        })?;
    // Katı düzen (proje sahibi, 20 Aralık 2026): ileti beklenen ve bulunan ilk farklı sütunu
    // adıyla yazar.
    if let Some((beklenen, bulunan)) = basliklar
        .iter()
        .enumerate()
        .map(|(i, b)| (b, ham.headers.get(i)))
        .find(|(b, h)| *h != Some(*b))
    {
        return Err(AnalizHatasi::AnalizYenidenUretilemedi {
            neden: format!(
                "{}: {} \u{201c}{beklenen}\u{201d}, {} \u{201c}{}\u{201d}. {}",
                m::SUTUNLAR_UYUSMUYOR,
                m::SUTUN_BEKLENEN,
                m::SUTUN_BULUNAN,
                bulunan.map_or(m::SUTUN_YOK, String::as_str),
                m::SONUC_SUTUNU_EN_SAGA
            ),
        });
    }
    let (i_satir_no, i_grup) = (n, n + 1);

    // Aday sütunlardaki hata hücreleri (`parse_sheet` boşaltır) ham aralıktan geri alınır.
    let ham_aralik = atama_ham(xlsx, &atama)?;
    let ilk_sutun = ham_aralik.start().map_or(0, |(_, c)| c);
    let mut satirlar_ham = ham.rows;
    for satir in &mut satirlar_ham {
        for (j, c) in satir.cells.iter_mut().enumerate().skip(basliklar.len()) {
            if *c != Cell::Empty {
                continue;
            }
            let konum = (
                satir.excel_row.saturating_sub(1),
                ilk_sutun.saturating_add(j as u32),
            );
            if let Some(Data::Error(e)) = ham_aralik.get_value(konum) {
                *c = Cell::Error(e.to_string());
            }
        }
    }

    // `Satır no`: birbirinden farklı pozitif tam sayılar.
    let mut gorulen: BTreeMap<u32, u32> = BTreeMap::new();
    let mut satirlar: Vec<(u32, ParsedRow)> = Vec::with_capacity(satirlar_ham.len());
    for satir in satirlar_ham {
        let c = &satir.cells[i_satir_no];
        let hata = |neden| AnalizHatasi::AnalizSatirNo {
            satir: satir.excel_row,
            deger: hucre_metni(c),
            neden,
        };
        let no = satir_no_degeri(c).ok_or_else(|| hata(SatirNoNedeni::PozitifTamSayiDegil))?;
        if gorulen.insert(no, satir.excel_row).is_some() {
            return Err(hata(SatirNoNedeni::Yinelenen));
        }
        satirlar.push((no, satir));
    }
    satirlar.sort_by_key(|(no, _)| *no);

    // Grup etiketleri. Atanmayanların hücresi `bicim_surumu` 3'te iki dilde de tanınır ("Atanmadı",
    // "Not assigned"; Görev 20b); 1–2'de yalnızca Türkçe ad (v0.3.1 "Not assigned"ı grup adı
    // olarak kabul ediyordu). Grup adları önce denenir.
    let (deney, kontrol) = &parametreler.config.group_labels;
    let a = &TANINAN.atanmadi;
    let atanmadi = |s: &str| s == a.tr || (parametreler.bicim_surumu >= 3 && s == a.en);
    let mut gruplar = Vec::with_capacity(satirlar.len());
    for (_, satir) in &satirlar {
        let g = match &satir.cells[i_grup] {
            Cell::String(s) if s == deney => Grup::Deney,
            Cell::String(s) if s == kontrol => Grup::Kontrol,
            Cell::String(s) if atanmadi(s) => Grup::Atanmadi,
            diger => {
                return Err(AnalizHatasi::AnalizYenidenUretilemedi {
                    neden: format!(
                        "{}: {} {}, \u{201c}{}\u{201d}",
                        m::GRUP_TANINMIYOR,
                        m::SATIR_KUCUK,
                        satir.excel_row,
                        hucre_metni(diger)
                    ),
                });
            }
        };
        gruplar.push(g);
    }

    // Kimlikler.
    let kimlik = match parametreler.config.kimlik_sutunu {
        Some(k) => Some(usize::try_from(k).ok().filter(|&k| k < n).ok_or_else(|| {
            // Sütunun adı gösterilir (kesin metinlerin koşulları, madde 7): yapılandırmadaki sütun
            // tanımından. Ad hiçbir yerde yoksa 1'den sayılan sıra numarası (altın analiz dosyaları
            // kararı, madde 3; proje sahibi, 23 Aralık 2026).
            let ayrinti = match parametreler.config.columns.iter().find(|c| c.index == k) {
                Some(c) => format!(
                    "{} \u{201c}{}\u{201d} {}",
                    m::OKUNAMADI_KIMLIK_ONCE,
                    c.header,
                    m::OKUNAMADI_KIMLIK_SONRA
                ),
                None => format!(
                    "{} ({}{}) {}",
                    m::OKUNAMADI_KIMLIK_ONCE,
                    u64::from(k) + 1,
                    m::OKUNAMADI_KIMLIK_SIRA,
                    m::OKUNAMADI_KIMLIK_SONRA
                ),
            };
            parametre_hatasi(ayrinti)
        })?),
        None => None,
    };
    let kimlikler = satirlar
        .iter()
        .map(|(no, s)| match kimlik.map(|k| &s.cells[k]) {
            Some(c) if *c != Cell::Empty => hucre_metni(c),
            // Kimlik sütunu yok ya da hücre boş: "Satır N" (proje sahibi, 20 Aralık 2026).
            _ => format!("{} {no}", m::SATIR),
        })
        .collect();

    let adaylar = ham.headers[basliklar.len()..].to_vec();
    let aday_hucreleri = (basliklar.len()..ham.headers.len())
        .map(|j| satirlar.iter().map(|(_, s)| s.cells[j].clone()).collect())
        .collect();

    let rows = satirlar
        .into_iter()
        .map(|(no, mut s)| {
            s.cells.truncate(n);
            ParsedRow {
                excel_row: no,
                cells: s.cells,
            }
        })
        .collect();
    let sayfa = ParsedSheet {
        headers: basliklar[..n].to_vec(),
        rows,
        warnings: Vec::new(),
    };

    let dosya_sha256 = Sha256::digest(xlsx)
        .iter()
        .map(|x| format!("{x:02x}"))
        .collect();

    Ok(AnalizDosyasi {
        parametreler,
        dosya_sha256,
        sayfa,
        gruplar,
        adaylar,
        aday_hucreleri,
        kimlikler,
        n_toplam: n_toplam_oku(xlsx)?,
        atama_zamani: atama_zamani_oku(xlsx)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn surum_metni_cozulur() {
        assert_eq!(surum_coz("0.3.1-dev"), Some((0, 3, 1)));
        assert_eq!(surum_coz("0.2.0"), Some((0, 2, 0)));
        assert_eq!(surum_coz("1.10.2+abc"), Some((1, 10, 2)));
        assert_eq!(surum_coz("0.2"), None);
        assert_eq!(surum_coz("0.2.0.1"), None);
        assert_eq!(surum_coz("v0.2.0"), None);
        assert_eq!(surum_coz(""), None);
    }

    #[test]
    fn surum_karsilastirma_sayisal() {
        assert!(surum_coz("0.1.9").unwrap() < EN_ESKI_SURUM);
        assert!(surum_coz("0.2.0-dev").unwrap() >= EN_ESKI_SURUM);
        assert!(surum_coz("0.10.0").unwrap() > surum_coz("0.9.0").unwrap());
    }

    #[test]
    fn satir_no_degerleri() {
        assert_eq!(satir_no_degeri(&Cell::Float(2.0)), Some(2));
        assert_eq!(satir_no_degeri(&Cell::Int(7)), Some(7));
        assert_eq!(satir_no_degeri(&Cell::Float(0.0)), None);
        assert_eq!(satir_no_degeri(&Cell::Float(-3.0)), None);
        assert_eq!(satir_no_degeri(&Cell::Float(2.5)), None);
        assert_eq!(satir_no_degeri(&Cell::Int(0)), None);
        assert_eq!(satir_no_degeri(&Cell::String("2".into())), None);
        assert_eq!(satir_no_degeri(&Cell::Empty), None);
        assert_eq!(satir_no_degeri(&Cell::Float(1e12)), None);
    }
}
