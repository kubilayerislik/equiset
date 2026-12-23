//! Analiz Excel'i (Görev 11; spec §4.2). Yalnızca [`AnalizSonucu`]'nu okur; kişi düzeyinde satır
//! yoktur.
//!
//! **Koruma kuralları** (plan, "Koruma kuralları"): tek tek kişilerin değerlerinden türeyen alan
//! yazılmaz; tabaka başına fark yoktur (K4); analiz örneğinde dengede yalnızca SMD'ler ve grup
//! toplamları vardır, etkin tabakalamada tabakalama sütunları yoktur (K3, K3a/K3b, K3e); küçük
//! örnek uyarısı ya da küçük tabaka uyarısı Özet'in başındadır (K5 ve genişlemesi, S4); histogram
//! yoksa yerinde bir cümle durur (K2; τ̂ tanımsızken Görev 11 kararı 7). Gizleme kuralları en iyi
//! çabadır (proje sahibi, 23 Aralık 2026): kazara okumayı engeller, bilerek hesap yapana karşı
//! garanti vermez.
//!
//! **Çalışma ölçümleri** (Görev 11 kararı 4; proje sahibi, 22 Aralık 2026): analiz zamanı, süre ve
//! ön çekimin özeti (deneme, kabul, kabul oranı, farklı atama) [`CalismaOlcumleri`] olarak dışarıdan
//! verilir. [`AnalizSonucu`]'nda bunlar yoktur; yalnızca Parametreler'e yazılır, analiz JSON'una
//! girmez. Aynı sonuç ve aynı ölçümler bayt bayt aynı dosyayı verir; aynı dosyanın iki analizi
//! yalnızca bu satırlarda (ve dosyanın oluşturma tarihinde) ayrışabilir.
//!
//! **Metinler** `metinler::tr`'dendir (Görev 11 kararı 8; İngilizce v0.4.0'da).

use rust_xlsxwriter::{DocProperties, ExcelDateTime, Format, Workbook, Worksheet, XlsxError};

use crate::analiz::akis::{
    AnalizSonucu, FarkTuru, GrupAdlari, GrupSayilari, OnCekimOzeti, Sayimlar,
};
use crate::analiz::cikarim::Aralik;
use crate::analiz::hata::AnalizHatasi;
use crate::analiz::metinler::tr as m;
use crate::analiz::sonuc::SonucTuru;
use crate::analiz::wwc::{Sinif, WWC_KAYNAK};
use crate::io::sonuc::{JSON_HUCRE_SINIRI, iso_utc, json_parcala, yazilamadi};
use crate::tohum::tohum_metni;

fn hata(e: XlsxError) -> AnalizHatasi {
    AnalizHatasi::Cekirdek(yazilamadi(e))
}

fn ic(ayrinti: impl Into<String>) -> AnalizHatasi {
    AnalizHatasi::IcHata(ayrinti.into())
}

/// Hücre biçimleri (yalnızca gösterim; hücredeki sayı tam değerdir).
struct Bicimler {
    kalin: Format,
    uc: Format,
    dort: Format,
    iki: Format,
    yuzde: Format,
}

impl Bicimler {
    fn new() -> Self {
        Bicimler {
            kalin: Format::new().set_bold(),
            uc: Format::new().set_num_format("0.000"),
            dort: Format::new().set_num_format("0.0000"),
            iki: Format::new().set_num_format("0.00"),
            yuzde: Format::new().set_num_format("0.0%"),
        }
    }
}

/// Satır satır yazan küçük yardımcı.
struct Yazici<'a> {
    ws: &'a mut Worksheet,
    r: u32,
}

impl Yazici<'_> {
    fn metin(&mut self, c: u16, s: &str) -> Result<(), AnalizHatasi> {
        if !s.is_empty() {
            self.ws.write_string(self.r, c, s).map_err(hata)?;
        }
        Ok(())
    }

    fn kalin(&mut self, c: u16, s: &str, b: &Bicimler) -> Result<(), AnalizHatasi> {
        self.ws
            .write_string_with_format(self.r, c, s, &b.kalin)
            .map_err(hata)?;
        Ok(())
    }

    fn sayi(&mut self, c: u16, x: Option<f64>, f: Option<&Format>) -> Result<(), AnalizHatasi> {
        if let Some(x) = x {
            match f {
                Some(f) => self.ws.write_number_with_format(self.r, c, x, f),
                None => self.ws.write_number(self.r, c, x),
            }
            .map_err(hata)?;
        }
        Ok(())
    }

    fn tam(&mut self, c: u16, x: u32) -> Result<(), AnalizHatasi> {
        self.sayi(c, Some(f64::from(x)), None)
    }

    /// Tek hücrelik satır (cümle) ve bir sonraki satır.
    fn cumle(&mut self, s: &str) -> Result<(), AnalizHatasi> {
        self.metin(0, s)?;
        self.r += 1;
        Ok(())
    }

    /// Etiket ve iki grubun sayısı.
    fn gruplar(&mut self, etiket: &str, g: GrupSayilari) -> Result<(), AnalizHatasi> {
        self.metin(0, etiket)?;
        self.tam(1, g.deney)?;
        self.tam(2, g.kontrol)?;
        self.r += 1;
        Ok(())
    }

    /// Grup sütunlarının başlığı: kullanıcının grup adları (beş noktadaki kararlar 1).
    fn grup_basligi(&mut self, g: &GrupAdlari, b: &Bicimler) -> Result<(), AnalizHatasi> {
        self.kalin(1, &g.deney, b)?;
        self.kalin(2, &g.kontrol, b)?;
        self.r += 1;
        Ok(())
    }

    fn bos(&mut self) {
        self.r += 1;
    }
}

/// Çalışma ölçümleri (proje sahibi, 22 Aralık 2026): analizin saati, süresi ve ön çekimin özeti.
/// Sonucun dışındadır; yalnızca Parametreler'e yazılır. Arayüzde gerçek değerler, testlerde sabit
/// değerler verilir.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CalismaOlcumleri {
    /// Analiz zamanı (Unix, ms): dosyanın oluşturma tarihi ve Parametreler'deki `analiz_zamani`.
    pub zaman_unix_ms: i64,
    /// Çağıranın ölçtüğü süre (saniye).
    pub sure_sn: f64,
    /// [`crate::analiz::Analiz::on_cekim_ozeti`].
    pub on_cekim: OnCekimOzeti,
}

/// Analiz Excel'ini yazar.
pub fn analiz_yaz(s: &AnalizSonucu, olcum: &CalismaOlcumleri) -> Result<Vec<u8>, AnalizHatasi> {
    let saniye = olcum.zaman_unix_ms.div_euclid(1000);
    let tarih = ExcelDateTime::from_timestamp(saniye).map_err(hata)?;
    let b = Bicimler::new();
    let mut wb = Workbook::new();
    wb.set_properties(&DocProperties::new().set_creation_datetime(&tarih));

    let ws = wb.add_worksheet();
    ws.set_name(m::SAYFA_OZET).map_err(hata)?;
    ozet(ws, s, &b)?;

    let ws = wb.add_worksheet();
    ws.set_name(m::SAYFA_AYRILMA).map_err(hata)?;
    ayrilma(ws, s, &b)?;

    if s.analiz_ornegi_dengesi.is_some() || s.analiz_ornegi_dengesi_yok.is_some() {
        let ws = wb.add_worksheet();
        ws.set_name(m::SAYFA_DENGE).map_err(hata)?;
        denge(ws, s, &b)?;
    }

    let ws = wb.add_worksheet();
    ws.set_name(m::SAYFA_TABAKALAR).map_err(hata)?;
    tabakalar(ws, s, &b)?;

    let ws = wb.add_worksheet();
    ws.set_name(m::SAYFA_DAGILIM).map_err(hata)?;
    dagilim(ws, s, &b)?;

    let ws = wb.add_worksheet();
    ws.set_name(m::SAYFA_PARAMETRELER).map_err(hata)?;
    parametreler(ws, s, olcum)?;

    wb.save_to_buffer().map_err(hata)
}

/// Özet (spec §4.2, §5.8): K5 uyarısı başta; sayımlar; grup özetleri; etki, p, SE, aralık;
/// varsayım ve yorum cümleleri.
fn ozet(ws: &mut Worksheet, s: &AnalizSonucu, b: &Bicimler) -> Result<(), AnalizHatasi> {
    let mut y = Yazici { ws, r: 0 };
    // K5 ve genişlemesi (proje sahibi, 23 Aralık 2026): ikisi de açıksa yalnızca K5'in cümlesi.
    let uyari = if s.kucuk_ornek_uyarisi {
        Some(m::KUCUK_ORNEK_UYARISI)
    } else if s.kucuk_tabaka_uyarisi {
        Some(m::KUCUK_TABAKA_UYARISI)
    } else {
        None
    };
    if let Some(u) = uyari {
        y.kalin(0, u, b)?;
        y.r += 2;
    }
    let sayi_sonucu = s.istek.tur == SonucTuru::Sayi;
    y.metin(0, m::ETIKET_SONUC_SUTUNU)?;
    y.metin(1, &s.istek.sutun)?;
    y.r += 1;
    y.metin(0, m::ETIKET_SONUC_TURU)?;
    y.metin(
        1,
        if sayi_sonucu {
            m::TUR_SAYI
        } else {
            m::TUR_EVET_HAYIR
        },
    )?;
    y.r += 1;
    y.metin(0, m::ETIKET_ANALIZ_ALFA)?;
    y.sayi(1, Some(s.alfa), Some(&b.iki))?;
    y.r += 1;
    // Listedeki kişi sayısı bütün listenin toplamıdır; grup sütunlarının altına değil, üst
    // bölüme yazılır (gözden geçirme Ö2).
    let sy = &s.sayimlar;
    y.metin(0, m::ETIKET_LISTEDE)?;
    y.tam(1, sy.listede)?;
    y.r += 1;
    y.bos();

    y.grup_basligi(&s.grup_adlari, b)?;
    y.gruplar(m::ETIKET_ATANAN, sy.atanan)?;
    y.gruplar(m::ETIKET_SONUCLU, sy.sonuclu)?;
    y.gruplar(m::ETIKET_ANALIZE_GIREN, sy.analize_giren)?;

    if let Some(e) = &s.etki {
        match &e.gruplar {
            Some(g) => {
                let etiket = if sayi_sonucu {
                    m::ETIKET_ORTALAMA
                } else {
                    m::ETIKET_ORAN
                };
                y.metin(0, etiket)?;
                y.sayi(1, g.deney.ortalama, Some(&b.uc))?;
                y.sayi(2, g.kontrol.ortalama, Some(&b.uc))?;
                y.r += 1;
                if sayi_sonucu {
                    y.metin(0, m::ETIKET_SS)?;
                    y.sayi(1, g.deney.ss, Some(&b.uc))?;
                    y.sayi(2, g.kontrol.ss, Some(&b.uc))?;
                    y.r += 1;
                    match g.g {
                        Some(gv) => {
                            y.metin(0, m::ETIKET_G)?;
                            y.sayi(1, Some(gv), Some(&b.iki))?;
                            y.r += 1;
                        }
                        None => y.cumle(m::NEDEN_SDP_SIFIR)?,
                    }
                }
            }
            None => y.cumle(m::NEDEN_KUCUK_GRUP)?,
        }
    }
    y.bos();

    match &s.etki {
        Some(e) => {
            let etiket = match s.fark_turu {
                FarkTuru::OrtalamaFarki => m::ETIKET_ETKI,
                FarkTuru::OranFarki => m::ETIKET_ORAN_FARKI,
            };
            // Farkın yönü etikette, grup adlarıyla (kesin metinler, değişiklik özeti 3).
            let g = &s.grup_adlari;
            y.metin(0, &format!("{etiket} ({} − {})", g.deney, g.kontrol))?;
            y.sayi(1, Some(e.tau), Some(&b.uc))?;
            y.r += 1;
            y.metin(0, m::ETIKET_P)?;
            y.sayi(1, Some(e.p.p), Some(&b.dort))?;
            y.r += 1;
            y.metin(0, m::ETIKET_KARAR)?;
            y.metin(
                1,
                if e.anlamli {
                    m::KARAR_ANLAMLI
                } else {
                    m::KARAR_ANLAMSIZ
                },
            )?;
            y.r += 1;
            y.metin(0, m::ETIKET_MC_SE)?;
            y.sayi(1, Some(e.mc_se), Some(&b.dort))?;
            y.r += 1;
            if e.duyarli {
                y.cumle(m::MC_DUYARLI)?;
            }
            let duzey = ((1.0 - s.alfa) * 100.0).round() as u32;
            y.metin(
                0,
                &format!("{}{duzey} {}", m::ARALIK_ONEK, m::ETIKET_ARALIK),
            )?;
            match e.aralik {
                Some(Aralik::Sinirli { alt, ust }) => {
                    y.sayi(1, Some(alt), Some(&b.uc))?;
                    y.sayi(2, Some(ust), Some(&b.uc))?;
                }
                Some(Aralik::TumGercek) => y.metin(1, m::ARALIK_SINIRSIZ)?,
                None => y.metin(1, m::ARALIK_IKILI_YOK)?,
            }
            y.r += 1;
        }
        None => y.cumle(m::TAU_TANIMSIZ)?,
    }
    y.bos();

    // Yorum cümleleri yalnızca tahmin varken; yokken `TAU_TANIMSIZ` tek başına kalır (kesin
    // metinlerin koşulları, madde 1; proje sahibi, 23 Aralık 2026).
    if let Some(e) = &s.etki {
        if let Some(c) = tasarim_cumlesi(sy) {
            y.cumle(&c)?;
        }
        y.cumle(m::IKI_KATMAN_A)?;
        // Madde 4: bazı tabakalar düştüyse tahminin kapsamı düşmeyen tabakalardır.
        y.cumle(if s.tabakalar.iter().any(|t| t.dustu) {
            m::IKI_KATMAN_B_DUSEN
        } else {
            m::IKI_KATMAN_B
        })?;
        y.cumle(m::SIFIR_HIPOTEZI)?;
        if e.aralik.is_some() {
            y.cumle(m::ARALIK_VARSAYIMI)?;
        }
        y.cumle(m::COKLU_KARSILASTIRMA)?;
    }
    if s.atanmayan_degerli > 0 {
        y.cumle(&format!(
            "{} {} {}",
            m::ATANMAYAN_ONCE,
            s.atanmayan_degerli,
            m::ATANMAYAN_SONRA
        ))?;
    }
    y.ws.set_column_width(0, 48).map_err(hata)?;
    y.ws.set_column_width(1, 16).map_err(hata)?;
    y.ws.set_column_width(2, 16).map_err(hata)?;
    Ok(())
}

/// Tasarım cümlesi (Karar 3 madde 4; kesin metinlerin koşulları, madde 2): tek kalıp, dışarıda
/// kalma nedenleri parantezde; sıfır olan neden yazılmaz. Herkes atandıysa `None`.
fn tasarim_cumlesi(sy: &Sayimlar) -> Option<String> {
    let atanan = sy.atanan.deney + sy.atanan.kontrol;
    let (e, r) = (sy.eksik_bilgi, sy.rastgele_secilmedi);
    let nedenler = match (e, r) {
        (0, 0) => return None,
        (e, 0) => format!("{e} {}", m::TASARIM_EKSIK),
        (0, r) => format!("{r} {}", m::TASARIM_RASTGELE),
        (e, r) => format!("{e} {}, {r} {}", m::TASARIM_EKSIK, m::TASARIM_RASTGELE),
    };
    Some(format!(
        "{} {} {} {atanan} {} ({nedenler} {}). {}",
        m::TASARIM_ONCE,
        sy.listede,
        m::TASARIM_ORTA,
        m::TASARIM_ATANDI,
        m::TASARIM_DISARIDA,
        m::TASARIM_SONRA
    ))
}

fn wwc_metni(s: Sinif) -> &'static str {
    match s {
        Sinif::Dusuk => m::WWC_DUSUK,
        Sinif::Yuksek => m::WWC_YUKSEK,
    }
}

/// Ayrılma (spec §4.2, §5.2, bölüm 3).
fn ayrilma(ws: &mut Worksheet, s: &AnalizSonucu, b: &Bicimler) -> Result<(), AnalizHatasi> {
    let a = &s.ayrilma;
    let mut y = Yazici { ws, r: 0 };
    y.metin(0, m::ETIKET_GENEL_AYRILMA)?;
    y.sayi(1, Some(a.genel), Some(&b.yuzde))?;
    y.r += 1;
    // Farkın yönü: ilk grup eksi ikinci grup, adlarla.
    let g = &s.grup_adlari;
    y.metin(
        0,
        &format!("{} ({} − {})", m::ETIKET_AYRILMA_FARKI, g.deney, g.kontrol),
    )?;
    y.sayi(1, Some(a.fark), Some(&b.yuzde))?;
    y.r += 1;
    y.metin(0, m::ETIKET_AYRILMA_P)?;
    y.sayi(1, Some(a.p.p), Some(&b.dort))?;
    y.r += 1;
    y.metin(0, m::ETIKET_WWC_TEMKINLI)?;
    y.metin(1, wwc_metni(a.wwc_temkinli))?;
    y.r += 1;
    y.metin(0, m::ETIKET_WWC_IYIMSER)?;
    y.metin(1, wwc_metni(a.wwc_iyimser))?;
    y.r += 1;
    y.metin(0, m::ETIKET_KAYNAK)?;
    y.metin(1, WWC_KAYNAK)?;
    y.r += 1;
    y.bos();
    y.grup_basligi(g, b)?;
    y.gruplar(m::ETIKET_ATANAN, s.sayimlar.atanan)?;
    y.gruplar(m::ETIKET_SONUCLU, s.sayimlar.sonuclu)?;
    y.ws.set_column_width(0, 40).map_err(hata)?;
    Ok(())
}

/// Analiz örneğinde denge (Karar 1 madde 4; Görev 11 kararı 1): iki SMD yan yana; S2'de yalnızca
/// neden cümlesi. K3e: tabakalama sütunu varsa satırların üstünde cümlesi; gösterilecek başka
/// satır kalmadıysa tablo başlığı yazılmaz (sayfada cümle ve grup toplamları kalır).
fn denge(ws: &mut Worksheet, s: &AnalizSonucu, b: &Bicimler) -> Result<(), AnalizHatasi> {
    let mut y = Yazici { ws, r: 0 };
    let Some(d) = &s.analiz_ornegi_dengesi else {
        return y.cumle(m::ANALIZ_ORNEGI_DENGESI_YOK);
    };
    let k3e = !d.tabakalama_sutunlari.is_empty();
    if k3e {
        y.cumle(&format!(
            "{} ({}) {}",
            m::K3E_ONCE,
            d.tabakalama_sutunlari.join(", "),
            m::K3E_SONRA
        ))?;
    }
    if !d.satirlar.is_empty() || !k3e {
        if k3e {
            y.bos();
        }
        y.kalin(0, m::ETIKET_BILGI, b)?;
        y.kalin(1, m::ETIKET_SECENEK, b)?;
        y.kalin(2, m::ETIKET_SMD_ATAMA, b)?;
        y.kalin(3, m::ETIKET_SMD_ANALIZ, b)?;
        y.r += 1;
    }
    for r in &d.satirlar {
        y.metin(0, &r.degisken)?;
        y.metin(1, r.duzey.as_deref().unwrap_or(""))?;
        y.sayi(2, r.smd_atama, Some(&b.iki))?;
        y.sayi(3, r.smd, Some(&b.iki))?;
        y.r += 1;
    }
    if d.az_kisili_secenek > 0 {
        y.cumle(&format!(
            "{} {} {}",
            m::AZ_KISILI_SECENEK_ONCE,
            d.az_kisili_secenek,
            m::AZ_KISILI_SECENEK_SONRA
        ))?;
    }
    y.bos();
    y.grup_basligi(&s.grup_adlari, b)?;
    y.gruplar(
        m::ETIKET_N_ANALIZ,
        GrupSayilari {
            deney: d.n_deney,
            kontrol: d.n_kontrol,
        },
    )?;
    y.ws.set_column_width(0, 32).map_err(hata)?;
    y.ws.set_column_width(1, 20).map_err(hata)?;
    Ok(())
}

/// Tabakalar (spec §4.2; Görev 8 kararı 1): yalnızca kişi sayıları, iki ağırlık ve "düştü".
fn tabakalar(ws: &mut Worksheet, s: &AnalizSonucu, b: &Bicimler) -> Result<(), AnalizHatasi> {
    let mut y = Yazici { ws, r: 0 };
    let ad = |a: &str, g: &str| format!("{a} ({g})");
    let basliklar = [
        m::ETIKET_TABAKA.to_string(),
        m::ETIKET_M_S.to_string(),
        m::ETIKET_TASARIM_AGIRLIGI.to_string(),
        m::ETIKET_ANALIZ_AGIRLIGI.to_string(),
        ad(m::ETIKET_ATANAN, &s.grup_adlari.deney),
        ad(m::ETIKET_ATANAN, &s.grup_adlari.kontrol),
        ad(m::ETIKET_SONUCLU, &s.grup_adlari.deney),
        ad(m::ETIKET_SONUCLU, &s.grup_adlari.kontrol),
        m::ETIKET_DURUM.to_string(),
    ];
    for (c, h) in basliklar.iter().enumerate() {
        y.kalin(c as u16, h, b)?;
    }
    y.r += 1;
    let kalan: u64 = s
        .tabakalar
        .iter()
        .filter(|t| !t.dustu)
        .map(|t| u64::from(t.m_s))
        .sum();
    for t in &s.tabakalar {
        y.metin(0, &t.etiket)?;
        y.tam(1, t.m_s)?;
        y.sayi(2, Some(t.w_s), Some(&b.dort))?;
        if t.dustu {
            y.metin(3, m::TIRE)?;
        } else {
            if kalan == 0 {
                return Err(ic("tabakalar: düşmeyen tabaka var ama m_s toplamı 0"));
            }
            y.sayi(3, Some(f64::from(t.m_s) / kalan as f64), Some(&b.dort))?;
        }
        y.tam(4, t.atanan.deney)?;
        y.tam(5, t.atanan.kontrol)?;
        // K3d: gizlenen tabakanın "Sonucu olan" hücrelerinde "gizli" yazar (boş bırakılmaz).
        match t.sonuclu {
            Some(so) => {
                y.tam(6, so.deney)?;
                y.tam(7, so.kontrol)?;
            }
            None => {
                y.metin(6, m::K3D_GIZLI)?;
                y.metin(7, m::K3D_GIZLI)?;
            }
        }
        if t.dustu {
            y.metin(8, m::DUSTU)?;
        }
        y.r += 1;
    }
    let gizli = s.tabakalar.iter().filter(|t| t.sonuclu.is_none()).count();
    if gizli > 0 {
        y.cumle(&format!(
            "{} {gizli} {}",
            m::K3D_TABAKA_ONCE,
            m::K3D_TABAKA_SONRA
        ))?;
    }
    if s.tabakalar.iter().any(|t| t.dustu) {
        let say = |t: &&crate::analiz::akis::TabakaSatiri| t.atanan.deney + t.atanan.kontrol;
        let tum: u32 = s.tabakalar.iter().map(|t| say(&t)).sum();
        let dusen: u32 = s
            .tabakalar
            .iter()
            .filter(|t| t.dustu)
            .map(|t| say(&t))
            .sum();
        y.bos();
        // Yalnızca bazı tabakalar düştüyse; hepsi düştüyse kalan tabaka ve tahmin yoktur (kesin
        // metinlerin koşulları, madde 3).
        if !s.tabakalar.iter().all(|t| t.dustu) {
            y.cumle(m::DUSEN_TABAKA)?;
        }
        y.metin(0, m::ETIKET_HESAP_DISI)?;
        if tum > 0 {
            y.sayi(1, Some(f64::from(dusen) / f64::from(tum)), Some(&b.yuzde))?;
        }
        y.r += 1;
    }
    y.ws.set_column_width(0, 28).map_err(hata)?;
    Ok(())
}

/// Randomizasyon dağılımı (spec K12): 40 sınıf; histogram yoksa A1'de neden cümlesi (K2 ya da τ̂
/// tanımsız; Görev 11 kararı 7).
fn dagilim(ws: &mut Worksheet, s: &AnalizSonucu, b: &Bicimler) -> Result<(), AnalizHatasi> {
    let mut y = Yazici { ws, r: 0 };
    let Some(e) = &s.etki else {
        return y.cumle(m::DAGILIM_TAU_YOK);
    };
    let Some(h) = &e.histogram else {
        return y.cumle(m::HISTOGRAM_YOK);
    };
    if h.sinirlar.len() != h.sikliklar.len() + 1 {
        return Err(ic("dağılım: sınır ve sıklık sayıları tutarsız"));
    }
    y.cumle(m::DAGILIM_ACIKLAMA)?;
    y.bos();
    y.kalin(0, m::ETIKET_SINIF_ALT, b)?;
    y.kalin(1, m::ETIKET_SINIF_UST, b)?;
    y.kalin(2, m::ETIKET_SIKLIK, b)?;
    y.r += 1;
    // Gözlenen τ̂'nın sınıfı, çekirdekteki kuralla: kendisinden küçük ya da ona eşit iç
    // sınırların sayısı.
    let n = h.sikliklar.len();
    let gozlenen_sinif = h.sinirlar[1..n].partition_point(|&x| x <= h.gozlenen);
    for (k, &f) in h.sikliklar.iter().enumerate() {
        y.sayi(0, Some(h.sinirlar[k]), Some(&b.uc))?;
        y.sayi(1, Some(h.sinirlar[k + 1]), Some(&b.uc))?;
        y.tam(2, f)?;
        if k == gozlenen_sinif {
            y.metin(3, m::GOZLENEN_ISARETI)?;
        }
        y.r += 1;
    }
    y.bos();
    y.metin(0, m::ETIKET_GOZLENEN)?;
    y.sayi(1, Some(h.gozlenen), Some(&b.uc))?;
    y.r += 1;
    y.metin(0, m::ETIKET_TANIMSIZ)?;
    y.tam(1, h.tanimsiz)?;
    y.r += 1;
    y.ws.set_column_width(0, 20).map_err(hata)?;
    y.ws.set_column_width(1, 20).map_err(hata)?;
    Ok(())
}

/// Sayıların makine metni: Rust `Display` (en kısa, geri okunduğunda aynı f64).
fn f(x: f64) -> String {
    x.to_string()
}

/// Parametreler (spec §4.2; Görev 11 kararı 5): sonuç dosyasındaki düzen (Anahtar, Açıklama,
/// Değer), ardından analiz JSON'unun parçaları. Analiz tohumu her yerde metindir.
/// Çalışma ölçümleri (`analiz_zamani`, `on_cekim_*`, `sure_sn`) yalnızca buradaki satırlardadır;
/// analiz JSON'u sonucun kendisidir ve onları içermez.
fn parametreler(
    ws: &mut Worksheet,
    s: &AnalizSonucu,
    olcum: &CalismaOlcumleri,
) -> Result<(), AnalizHatasi> {
    let saniye = olcum.zaman_unix_ms.div_euclid(1000);
    let mut y = Yazici { ws, r: 0 };
    let satir = |y: &mut Yazici, a: &str, b: &str, d: &str| -> Result<(), AnalizHatasi> {
        y.metin(0, a)?;
        y.metin(1, b)?;
        // Boş metin hücresi yazılamadığından `-` yazılır (sonuç dosyasıyla aynı).
        y.metin(2, if d.is_empty() { "-" } else { d })?;
        y.r += 1;
        Ok(())
    };
    satir(
        &mut y,
        m::ETIKET_ANAHTAR,
        m::ETIKET_ACIKLAMA,
        m::ETIKET_DEGER,
    )?;
    let tur = match s.istek.tur {
        SonucTuru::Sayi => "Sayi",
        SonucTuru::EvetHayir => "EvetHayir",
    };
    let alfa = serde_json::to_value(s.istek.alfa)
        .ok()
        .and_then(|v| v.as_str().map(str::to_string))
        .ok_or_else(|| ic("parametreler: α yazılamadı"))?;
    let o = &olcum.on_cekim;
    let satirlar: [(&str, &str, String); 21] = [
        ("arac_surumu", m::P_ARAC_SURUMU, s.surum.clone()),
        // Atama dosyasındaki değer, olduğu gibi (beş noktadaki kararlar 2); yoksa "-".
        (
            "atama_zamani",
            m::P_ATAMA_ZAMANI,
            s.atama_zamani.clone().unwrap_or_default(),
        ),
        ("analiz_zamani", m::P_ANALIZ_ZAMANI, iso_utc(saniye)),
        ("dosya_sha256", m::P_DOSYA_SHA256, s.dosya_sha256.clone()),
        ("parmak_izi", m::P_PARMAK_IZI, s.parmak_izi.clone()),
        (
            "analiz_tohumu",
            m::P_ANALIZ_TOHUMU,
            tohum_metni(s.analiz_tohumu),
        ),
        ("b", m::P_B, s.b.to_string()),
        ("alfa", m::P_ALFA, alfa),
        ("sonuc_sutunu", m::P_SONUC_SUTUNU, s.istek.sutun.clone()),
        ("sonuc_turu", m::P_SONUC_TURU, tur.to_string()),
        (
            "on_cekim_deneme",
            m::P_ON_CEKIM_DENEME,
            o.deneme.to_string(),
        ),
        ("on_cekim_kabul", m::P_ON_CEKIM_KABUL, o.kabul.to_string()),
        (
            "on_cekim_kabul_orani",
            m::P_ON_CEKIM_KABUL_ORANI,
            f(o.kabul_orani),
        ),
        (
            "on_cekim_farkli_atama",
            m::P_ON_CEKIM_FARKLI,
            o.farkli_atama.to_string(),
        ),
        (
            "farkli_atama",
            m::P_FARKLI_ATAMA,
            s.farkli_atama.to_string(),
        ),
        ("en_kucuk_p", m::P_EN_KUCUK_P, f(s.en_kucuk_p)),
        (
            "tanimsiz_atama",
            m::P_TANIMSIZ,
            s.her_zaman_uc.tanimsiz.to_string(),
        ),
        (
            "ayni_bolunme",
            m::P_AYNI_BOLUNME,
            s.her_zaman_uc.ayni_bolunme.to_string(),
        ),
        (
            "dusen_cekilis",
            m::P_DUSEN_CEKILIS,
            s.dusen_cekilis.to_string(),
        ),
        ("sure_sn", m::P_SURE, f(olcum.sure_sn)),
        (
            "denetim_kapsami",
            m::P_DENETIM_KAPSAMI,
            m::DENETIM_KAPSAMI.to_string(),
        ),
    ];
    for (a, b, d) in &satirlar {
        satir(&mut y, a, b, d)?;
    }

    // Analiz JSON'u: sonucun JSON'u, tohum metin olarak.
    y.bos();
    let mut j = serde_json::to_value(s).map_err(|e| ic(format!("analiz JSON'u: {e}")))?;
    j["analiz_tohumu"] = serde_json::Value::String(tohum_metni(s.analiz_tohumu));
    let tam = serde_json::to_string(&j).map_err(|e| ic(format!("analiz JSON'u: {e}")))?;
    let parcalar = json_parcala(&tam, JSON_HUCRE_SINIRI);
    for (i, p) in parcalar.iter().enumerate() {
        satir(
            &mut y,
            &format!("analiz_json_{}", i + 1),
            &format!(
                "{} {}/{} {}",
                m::P_JSON,
                i + 1,
                parcalar.len(),
                m::P_JSON_SONRA
            ),
            p,
        )?;
    }
    y.ws.set_column_width(0, 24).map_err(hata)?;
    y.ws.set_column_width(1, 44).map_err(hata)?;
    Ok(())
}
