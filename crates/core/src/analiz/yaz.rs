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
//! **Dil** (Görev 20d; proje sahibi, 2 Ocak 2027): dosya indirme anındaki arayüz dilinde yazılır
//! (`Metinler::analiz`, `SayfaAdlari`). Tabaka etiketleri, işaretli seçenekler ve eksik göstergesi
//! satırının adı sonuçta yapıdır; metinleri burada bu dilde kurulur. Analiz JSON'u (Parametreler'deki
//! parçalar) makine içindir ve dilden bağımsızdır (seçenek i).

use rust_xlsxwriter::{DocProperties, ExcelDateTime, Format, Workbook, Worksheet, XlsxError};

use crate::analiz::akis::{
    AnalizSonucu, FarkTuru, GrupAdlari, GrupSayilari, OnCekimOzeti, Sayimlar,
};
use crate::analiz::cikarim::Aralik;
use crate::analiz::hata::AnalizHatasi;
use crate::analiz::sonuc::SonucTuru;
use crate::analiz::wwc::Sinif;
use crate::balance::SatirTuru;
use crate::io::sayfa::SayfaGorevi;
use crate::io::sonuc::{JSON_HUCRE_SINIRI, iso_utc, json_parcala, yazilamadi};
use crate::metin::{AnalizExcelMetinleri, Dil, Metinler};
use crate::tohum::tohum_metni;

fn hata(e: XlsxError) -> AnalizHatasi {
    AnalizHatasi::Cekirdek(yazilamadi(e))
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

/// Analiz Excel'ini yazar; `dil` indirme anındaki arayüz dilidir.
pub fn analiz_yaz(
    s: &AnalizSonucu,
    olcum: &CalismaOlcumleri,
    dil: Dil,
) -> Result<Vec<u8>, AnalizHatasi> {
    let t = dil.metinler();
    let saniye = olcum.zaman_unix_ms.div_euclid(1000);
    let tarih = ExcelDateTime::from_timestamp(saniye).map_err(hata)?;
    let b = Bicimler::new();
    let mut wb = Workbook::new();
    wb.set_properties(&DocProperties::new().set_creation_datetime(&tarih));
    let ad = |g: SayfaGorevi| g.varsayilan_ad(dil);

    let ws = wb.add_worksheet();
    ws.set_name(ad(SayfaGorevi::AnalizOzet)).map_err(hata)?;
    ozet(ws, s, t, &b)?;

    let ws = wb.add_worksheet();
    ws.set_name(ad(SayfaGorevi::AnalizAyrilma)).map_err(hata)?;
    ayrilma(ws, s, t, &b)?;

    if s.analiz_ornegi_dengesi.is_some() || s.analiz_ornegi_dengesi_yok.is_some() {
        let ws = wb.add_worksheet();
        ws.set_name(ad(SayfaGorevi::AnalizDenge)).map_err(hata)?;
        denge(ws, s, t, &b)?;
    }

    let ws = wb.add_worksheet();
    ws.set_name(ad(SayfaGorevi::AnalizTabakalar))
        .map_err(hata)?;
    tabakalar(ws, s, t, &b)?;

    let ws = wb.add_worksheet();
    ws.set_name(ad(SayfaGorevi::AnalizDagilim)).map_err(hata)?;
    dagilim(ws, s, t, &b)?;

    let ws = wb.add_worksheet();
    ws.set_name(ad(SayfaGorevi::Parametreler)).map_err(hata)?;
    parametreler(ws, s, olcum, t)?;

    wb.save_to_buffer().map_err(hata)
}

/// Özet (spec §4.2, §5.8): K5 uyarısı başta; sayımlar; grup özetleri; etki, p, SE, aralık;
/// varsayım ve yorum cümleleri.
fn ozet(
    ws: &mut Worksheet,
    s: &AnalizSonucu,
    t: &Metinler,
    b: &Bicimler,
) -> Result<(), AnalizHatasi> {
    let m = &t.analiz.excel;
    let mut y = Yazici { ws, r: 0 };
    // K5 ve genişlemesi (proje sahibi, 23 Aralık 2026): ikisi de açıksa yalnızca K5'in cümlesi.
    let uyari = if s.kucuk_ornek_uyarisi {
        Some(m.kucuk_ornek_uyarisi)
    } else if s.kucuk_tabaka_uyarisi {
        Some(m.kucuk_tabaka_uyarisi)
    } else {
        None
    };
    if let Some(u) = uyari {
        y.kalin(0, u, b)?;
        y.r += 2;
    }
    let sayi_sonucu = s.istek.tur == SonucTuru::Sayi;
    y.metin(0, m.etiket_sonuc_sutunu)?;
    y.metin(1, &s.istek.sutun)?;
    y.r += 1;
    y.metin(0, m.etiket_sonuc_turu)?;
    y.metin(
        1,
        if sayi_sonucu {
            m.tur_sayi
        } else {
            m.tur_evet_hayir
        },
    )?;
    y.r += 1;
    y.metin(0, m.etiket_analiz_alfa)?;
    y.sayi(1, Some(s.alfa), Some(&b.iki))?;
    y.r += 1;
    // Listedeki kişi sayısı bütün listenin toplamıdır; grup sütunlarının altına değil, üst
    // bölüme yazılır (gözden geçirme Ö2).
    let sy = &s.sayimlar;
    y.metin(0, m.etiket_listede)?;
    y.tam(1, sy.listede)?;
    y.r += 1;
    y.bos();

    y.grup_basligi(&s.grup_adlari, b)?;
    y.gruplar(m.etiket_atanan, sy.atanan)?;
    y.gruplar(m.etiket_sonuclu, sy.sonuclu)?;
    y.gruplar(m.etiket_analize_giren, sy.analize_giren)?;

    if let Some(e) = &s.etki {
        match &e.gruplar {
            Some(g) => {
                let etiket = if sayi_sonucu {
                    m.etiket_ortalama
                } else {
                    m.etiket_oran
                };
                y.metin(0, etiket)?;
                y.sayi(1, g.deney.ortalama, Some(&b.uc))?;
                y.sayi(2, g.kontrol.ortalama, Some(&b.uc))?;
                y.r += 1;
                if sayi_sonucu {
                    y.metin(0, m.etiket_ss)?;
                    y.sayi(1, g.deney.ss, Some(&b.uc))?;
                    y.sayi(2, g.kontrol.ss, Some(&b.uc))?;
                    y.r += 1;
                    match g.g {
                        Some(gv) => {
                            y.metin(0, m.etiket_g)?;
                            y.sayi(1, Some(gv), Some(&b.iki))?;
                            y.r += 1;
                        }
                        None => y.cumle(m.neden_sdp_sifir)?,
                    }
                }
            }
            None => y.cumle(m.neden_kucuk_grup)?,
        }
    }
    y.bos();

    match &s.etki {
        Some(e) => {
            // Farkın yönü etikette, grup adlarıyla (kesin metinler, değişiklik özeti 3).
            let g = &s.grup_adlari;
            let etiket = match s.fark_turu {
                FarkTuru::OrtalamaFarki => (m.etki)(&g.deney, &g.kontrol),
                FarkTuru::OranFarki => (m.oran_farki)(&g.deney, &g.kontrol),
            };
            y.metin(0, &etiket)?;
            y.sayi(1, Some(e.tau), Some(&b.uc))?;
            y.r += 1;
            y.metin(0, m.etiket_p)?;
            y.sayi(1, Some(e.p.p), Some(&b.dort))?;
            y.r += 1;
            y.metin(0, m.etiket_karar)?;
            y.metin(
                1,
                if e.anlamli {
                    m.karar_anlamli
                } else {
                    m.karar_anlamsiz
                },
            )?;
            y.r += 1;
            y.metin(0, m.etiket_mc_se)?;
            y.sayi(1, Some(e.mc_se), Some(&b.dort))?;
            y.r += 1;
            if e.duyarli {
                y.cumle(m.mc_duyarli)?;
            }
            let duzey = ((1.0 - s.alfa) * 100.0).round() as u32;
            y.metin(0, &(m.aralik)(duzey))?;
            match e.aralik {
                Some(Aralik::Sinirli { alt, ust }) => {
                    y.sayi(1, Some(alt), Some(&b.uc))?;
                    y.sayi(2, Some(ust), Some(&b.uc))?;
                }
                Some(Aralik::TumGercek) => y.metin(1, m.aralik_sinirsiz)?,
                None => y.metin(1, m.aralik_ikili_yok)?,
            }
            y.r += 1;
        }
        None => y.cumle(m.tau_tanimsiz)?,
    }
    y.bos();

    // Yorum cümleleri yalnızca tahmin varken; yokken `tau_tanimsiz` tek başına kalır (kesin
    // metinlerin koşulları, madde 1; proje sahibi, 23 Aralık 2026).
    if let Some(e) = &s.etki {
        if let Some(c) = tasarim_cumlesi(sy, m) {
            y.cumle(&c)?;
        }
        y.cumle(m.iki_katman_a)?;
        // Madde 4: bazı tabakalar düştüyse tahminin kapsamı düşmeyen tabakalardır.
        y.cumle(if s.tabakalar.iter().any(|t| t.dustu) {
            m.iki_katman_b_dusen
        } else {
            m.iki_katman_b
        })?;
        y.cumle(m.sifir_hipotezi)?;
        if e.aralik.is_some() {
            y.cumle(m.aralik_varsayimi)?;
        }
        y.cumle(m.coklu_karsilastirma)?;
    }
    if s.atanmayan_degerli > 0 {
        y.cumle(&(m.atanmayan)(s.atanmayan_degerli))?;
    }
    y.ws.set_column_width(0, 48).map_err(hata)?;
    y.ws.set_column_width(1, 16).map_err(hata)?;
    y.ws.set_column_width(2, 16).map_err(hata)?;
    Ok(())
}

/// Tasarım cümlesi (Karar 3 madde 4; kesin metinlerin koşulları, madde 2): tek kalıp, dışarıda
/// kalma nedenleri parantezde; sıfır olan neden yazılmaz. Herkes atandıysa `None`.
fn tasarim_cumlesi(sy: &Sayimlar, m: &AnalizExcelMetinleri) -> Option<String> {
    let atanan = sy.atanan.deney + sy.atanan.kontrol;
    let (e, r) = (sy.eksik_bilgi, sy.rastgele_secilmedi);
    if (e, r) == (0, 0) {
        return None;
    }
    Some((m.tasarim)(sy.listede, atanan, e, r))
}

fn wwc_metni(s: Sinif, m: &AnalizExcelMetinleri) -> &'static str {
    match s {
        Sinif::Dusuk => m.wwc_dusuk,
        Sinif::Yuksek => m.wwc_yuksek,
    }
}

/// Ayrılma (spec §4.2, §5.2, bölüm 3).
fn ayrilma(
    ws: &mut Worksheet,
    s: &AnalizSonucu,
    t: &Metinler,
    b: &Bicimler,
) -> Result<(), AnalizHatasi> {
    let m = &t.analiz.excel;
    let a = &s.ayrilma;
    let mut y = Yazici { ws, r: 0 };
    y.metin(0, m.etiket_genel_ayrilma)?;
    y.sayi(1, Some(a.genel), Some(&b.yuzde))?;
    y.r += 1;
    // Farkın yönü: ilk grup eksi ikinci grup, adlarla.
    let g = &s.grup_adlari;
    y.metin(0, &(m.ayrilma_farki)(&g.deney, &g.kontrol))?;
    y.sayi(1, Some(a.fark), Some(&b.yuzde))?;
    y.r += 1;
    y.metin(0, m.etiket_ayrilma_p)?;
    y.sayi(1, Some(a.p.p), Some(&b.dort))?;
    y.r += 1;
    y.metin(0, m.etiket_wwc_temkinli)?;
    y.metin(1, wwc_metni(a.wwc_temkinli, m))?;
    y.r += 1;
    y.metin(0, m.etiket_wwc_iyimser)?;
    y.metin(1, wwc_metni(a.wwc_iyimser, m))?;
    y.r += 1;
    y.metin(0, m.etiket_kaynak)?;
    y.metin(1, m.wwc_kaynak)?;
    y.r += 1;
    y.bos();
    y.grup_basligi(g, b)?;
    y.gruplar(m.etiket_atanan, s.sayimlar.atanan)?;
    y.gruplar(m.etiket_sonuclu, s.sayimlar.sonuclu)?;
    y.ws.set_column_width(0, 40).map_err(hata)?;
    Ok(())
}

/// Analiz örneğinde denge (Karar 1 madde 4; Görev 11 kararı 1): iki SMD yan yana; S2'de yalnızca
/// neden cümlesi. K3e: tabakalama sütunu varsa satırların üstünde cümlesi; gösterilecek başka
/// satır kalmadıysa tablo başlığı yazılmaz (sayfada cümle ve grup toplamları kalır). Eksik
/// göstergesi satırının adı "Eksik: {sütun}" / "Missing: {sütun}"dur (K7; Görev 20d, seçenek ii).
fn denge(
    ws: &mut Worksheet,
    s: &AnalizSonucu,
    t: &Metinler,
    b: &Bicimler,
) -> Result<(), AnalizHatasi> {
    let m = &t.analiz.excel;
    let mut y = Yazici { ws, r: 0 };
    let Some(d) = &s.analiz_ornegi_dengesi else {
        return y.cumle(m.analiz_ornegi_dengesi_yok);
    };
    let k3e = !d.tabakalama_sutunlari.is_empty();
    if k3e {
        y.cumle(&(m.k3e)(&d.tabakalama_sutunlari.join(", ")))?;
    }
    if !d.satirlar.is_empty() || !k3e {
        if k3e {
            y.bos();
        }
        y.kalin(0, m.etiket_bilgi, b)?;
        y.kalin(1, m.etiket_secenek, b)?;
        y.kalin(2, m.etiket_smd_atama, b)?;
        y.kalin(3, m.etiket_smd_analiz, b)?;
        y.r += 1;
    }
    for r in &d.satirlar {
        let bilgi = match r.tur {
            SatirTuru::Gosterge => (t.deger.gosterge)(&r.degisken),
            _ => r.degisken.clone(),
        };
        y.metin(0, &bilgi)?;
        if let Some(dz) = &r.duzey {
            y.metin(1, &dz.metinle(t))?;
        }
        y.sayi(2, r.smd_atama, Some(&b.iki))?;
        y.sayi(3, r.smd, Some(&b.iki))?;
        y.r += 1;
    }
    if d.az_kisili_secenek > 0 {
        y.cumle(&(m.az_kisili_secenek)(d.az_kisili_secenek))?;
    }
    y.bos();
    y.grup_basligi(&s.grup_adlari, b)?;
    y.gruplar(
        m.etiket_n_analiz,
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
fn tabakalar(
    ws: &mut Worksheet,
    s: &AnalizSonucu,
    t: &Metinler,
    b: &Bicimler,
) -> Result<(), AnalizHatasi> {
    let m = &t.analiz.excel;
    let mut y = Yazici { ws, r: 0 };
    let g = &s.grup_adlari;
    let basliklar = [
        m.etiket_tabaka.to_string(),
        m.etiket_m_s.to_string(),
        m.etiket_tasarim_agirligi.to_string(),
        m.etiket_analiz_agirligi.to_string(),
        (m.atanan_grup)(&g.deney),
        (m.atanan_grup)(&g.kontrol),
        (m.sonuclu_grup)(&g.deney),
        (m.sonuclu_grup)(&g.kontrol),
        m.etiket_durum.to_string(),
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
    for tb in &s.tabakalar {
        y.metin(0, &tb.etiket.metinle(t))?;
        y.tam(1, tb.m_s)?;
        y.sayi(2, Some(tb.w_s), Some(&b.dort))?;
        if tb.dustu {
            y.metin(3, m.tire)?;
        } else {
            if kalan == 0 {
                return Err(AnalizHatasi::ic("tabakalar_m_s", |t| {
                    t.tabakalar_m_s.to_string()
                }));
            }
            y.sayi(3, Some(f64::from(tb.m_s) / kalan as f64), Some(&b.dort))?;
        }
        y.tam(4, tb.atanan.deney)?;
        y.tam(5, tb.atanan.kontrol)?;
        // K3d: gizlenen tabakanın "Sonucu olan" hücrelerinde "gizli" yazar (boş bırakılmaz).
        match tb.sonuclu {
            Some(so) => {
                y.tam(6, so.deney)?;
                y.tam(7, so.kontrol)?;
            }
            None => {
                y.metin(6, m.k3d_gizli)?;
                y.metin(7, m.k3d_gizli)?;
            }
        }
        if tb.dustu {
            y.metin(8, m.dustu)?;
        }
        y.r += 1;
    }
    let gizli = s.tabakalar.iter().filter(|t| t.sonuclu.is_none()).count();
    if gizli > 0 {
        y.cumle(&(m.k3d_tabaka)(gizli as u32))?;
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
            y.cumle(m.dusen_tabaka)?;
        }
        y.metin(0, m.etiket_hesap_disi)?;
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
fn dagilim(
    ws: &mut Worksheet,
    s: &AnalizSonucu,
    t: &Metinler,
    b: &Bicimler,
) -> Result<(), AnalizHatasi> {
    let m = &t.analiz.excel;
    let mut y = Yazici { ws, r: 0 };
    let Some(e) = &s.etki else {
        return y.cumle(m.dagilim_tau_yok);
    };
    let Some(h) = &e.histogram else {
        return y.cumle(m.histogram_yok);
    };
    if h.sinirlar.len() != h.sikliklar.len() + 1 {
        return Err(AnalizHatasi::ic("dagilim_tutarsiz", |t| {
            t.dagilim_tutarsiz.to_string()
        }));
    }
    y.cumle(m.dagilim_aciklama)?;
    y.bos();
    y.kalin(0, m.etiket_sinif_alt, b)?;
    y.kalin(1, m.etiket_sinif_ust, b)?;
    y.kalin(2, m.etiket_siklik, b)?;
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
            y.metin(3, m.gozlenen_isareti)?;
        }
        y.r += 1;
    }
    y.bos();
    y.metin(0, m.etiket_gozlenen)?;
    y.sayi(1, Some(h.gozlenen), Some(&b.uc))?;
    y.r += 1;
    y.metin(0, m.etiket_tanimsiz)?;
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
/// analiz JSON'u sonucun kendisidir ve onları içermez. Anahtarlar ve değerler makine içindir
/// (iki dilde aynı); açıklamalar dosyanın dilindedir.
fn parametreler(
    ws: &mut Worksheet,
    s: &AnalizSonucu,
    olcum: &CalismaOlcumleri,
    t: &Metinler,
) -> Result<(), AnalizHatasi> {
    let m = &t.analiz.excel;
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
    satir(&mut y, m.etiket_anahtar, m.etiket_aciklama, m.etiket_deger)?;
    let tur = match s.istek.tur {
        SonucTuru::Sayi => "Sayi",
        SonucTuru::EvetHayir => "EvetHayir",
    };
    let alfa = serde_json::to_value(s.istek.alfa)
        .ok()
        .and_then(|v| v.as_str().map(str::to_string))
        .ok_or_else(|| AnalizHatasi::ic("alfa_yazilamadi", |t| t.alfa_yazilamadi.to_string()))?;
    let o = &olcum.on_cekim;
    let satirlar: [(&str, &str, String); 21] = [
        ("arac_surumu", m.p_arac_surumu, s.surum.clone()),
        // Atama dosyasındaki değer, olduğu gibi (beş noktadaki kararlar 2); yoksa "-".
        (
            "atama_zamani",
            m.p_atama_zamani,
            s.atama_zamani.clone().unwrap_or_default(),
        ),
        ("analiz_zamani", m.p_analiz_zamani, iso_utc(saniye)),
        ("dosya_sha256", m.p_dosya_sha256, s.dosya_sha256.clone()),
        ("parmak_izi", m.p_parmak_izi, s.parmak_izi.clone()),
        (
            "analiz_tohumu",
            m.p_analiz_tohumu,
            tohum_metni(s.analiz_tohumu),
        ),
        ("b", m.p_b, s.b.to_string()),
        ("alfa", m.p_alfa, alfa),
        ("sonuc_sutunu", m.p_sonuc_sutunu, s.istek.sutun.clone()),
        ("sonuc_turu", m.p_sonuc_turu, tur.to_string()),
        ("on_cekim_deneme", m.p_on_cekim_deneme, o.deneme.to_string()),
        ("on_cekim_kabul", m.p_on_cekim_kabul, o.kabul.to_string()),
        (
            "on_cekim_kabul_orani",
            m.p_on_cekim_kabul_orani,
            f(o.kabul_orani),
        ),
        (
            "on_cekim_farkli_atama",
            m.p_on_cekim_farkli,
            o.farkli_atama.to_string(),
        ),
        ("farkli_atama", m.p_farkli_atama, s.farkli_atama.to_string()),
        ("en_kucuk_p", m.p_en_kucuk_p, f(s.en_kucuk_p)),
        (
            "tanimsiz_atama",
            m.p_tanimsiz,
            s.her_zaman_uc.tanimsiz.to_string(),
        ),
        (
            "ayni_bolunme",
            m.p_ayni_bolunme,
            s.her_zaman_uc.ayni_bolunme.to_string(),
        ),
        (
            "dusen_cekilis",
            m.p_dusen_cekilis,
            s.dusen_cekilis.to_string(),
        ),
        ("sure_sn", m.p_sure, f(olcum.sure_sn)),
        (
            "denetim_kapsami",
            m.p_denetim_kapsami,
            m.denetim_kapsami.to_string(),
        ),
    ];
    for (a, b, d) in &satirlar {
        satir(&mut y, a, b, d)?;
    }

    // Analiz JSON'u: sonucun JSON'u, tohum metin olarak; dilden bağımsız (etiketler yapı).
    y.bos();
    let json_hatasi =
        |e: serde_json::Error| AnalizHatasi::ic("analiz_json", |t| (t.analiz_json)(&e.to_string()));
    let mut j = serde_json::to_value(s).map_err(json_hatasi)?;
    j["analiz_tohumu"] = serde_json::Value::String(tohum_metni(s.analiz_tohumu));
    let tam = serde_json::to_string(&j).map_err(json_hatasi)?;
    let parcalar = json_parcala(&tam, JSON_HUCRE_SINIRI);
    for (i, p) in parcalar.iter().enumerate() {
        satir(
            &mut y,
            &format!("analiz_json_{}", i + 1),
            &(m.json_parcasi)(i + 1, parcalar.len()),
            p,
        )?;
    }
    y.ws.set_column_width(0, 24).map_err(hata)?;
    y.ws.set_column_width(1, 44).map_err(hata)?;
    Ok(())
}
