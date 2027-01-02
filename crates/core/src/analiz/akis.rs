//! Uçtan uca analiz akışı (Görev 8; spec Karar 1–5, §4.2, §5.1–§5.11).
//!
//! **Çağrı sırası.**
//! 1. [`Analiz::kur`]: okuma → yeniden üretim → M denetimi → sonuç değerleri.
//! 2. [`Analiz::on_cekim`]: ön çekim (spec §5.6). Çağıran `step` ile ilerletir; 60 saniyelik
//!    sınırı çağıran uygular. Süre tahmini `sure_tahmini` ile yapılır.
//! 3. [`Analiz::blok`]: i. referans bloğu, 100 kabul edilmiş atama. Saf ve bağımsızdır; herhangi bir
//!    işçide çalışır (Karar 5 madde 4). **Ön koşul:** ön çekimde en az bir kabul olmuştur; blokta
//!    deneme sınırı yoktur, kabul oranı çok küçükse blok çok uzun sürebilir.
//! 4. [`Analiz::bitir`]: bloklar 0..100 sırasıyla birleştirilir; sonuç [`AnalizSonucu`]'dur.
//!
//! **Belirlenimcilik.** Aynı dosya + aynı analiz α'sı + aynı sürüm = bit düzeyinde aynı sonuç
//! (Karar 5 madde 2). İşçi sayısı sonucu değiştirmez: her blok kendi akışıyla çeker ve bloklar
//! indeks sırasıyla birleştirilir.
//!
//! **Koruma ilkesi** (plan, "Koruma kuralları"). Sonuca tek tek kişilerin değerlerinden türeyen bir
//! alan girmez. Sonuç değerlerinden hesaplanan her istatistik grup ya da bütün örnek düzeyindedir.
//! Tabaka satırlarında yalnızca kişi sayıları, ağırlıklar ve "düştü mü" bulunur; tabaka başına
//! fark yoktur (K4).
//! - K1: analiz örneğinde bir grupta 3'ten az kişi varsa iki grubun ortalaması, SS'si ve g'si
//!   verilmez (`Etki::gruplar = None`); etki ve p verilir.
//! - K2: bir grupta [`KUCUK_ORNEK`]'ten (10) az kişi varsa histogram verilmez.
//! - K3: analiz örneğinde dengede yalnızca SMD'ler ve grup toplamları bulunur.
//! - K3a: atama anında bir grupta 10'dan az kişi olan seçenek satırları verilmez, sayılır.
//! - K3b: tamamlayıcı gizleme; eksik bilgi göstergesi satırlarına aynı eşik (atama anı).
//! - K3d: atama anında bir grupta 10'dan az kişi olan tabakaların "Sonucu olan" sayıları
//!   verilmez; sınıf içinde tamamlayıcı gizleme (`k3d_gizle`).
//! - K3e: tabakalama etkinse (`StrataPlan::etkin`) tabakalamada kullanılan sütunların satırları
//!   dengede hiç verilmez; yerine bir cümle. Tabakalama tek tabakaya çöktüyse bu sütunlar öteki
//!   seçenekli bilgiler gibidir (K3a/K3b; proje sahibi, 23 Aralık 2026).
//! - K5: analiz örneğinde bir grupta 10'dan az kişi varsa `kucuk_ornek_uyarisi` açıktır; τ̂
//!   tanımsızken ölçüt sonucu olan kişilerin grup sayılarıdır (S4; kesin metinlerin koşulları,
//!   madde 5, proje sahibi, 23 Aralık 2026). Genişlemesi (proje sahibi,
//!   23 Aralık 2026): etkin tabakalamada bir tabaka küçükse ve sonucu olmayan atanan kişi varsa
//!   `kucuk_tabaka_uyarisi` açıktır (`kucuk_tabaka_uyarisi`).
//! - Gizleme kuralları en iyi çabadır (proje sahibi, 23 Aralık 2026): sayıların kazara okunmasını
//!   ve göz atarken görülmesini engeller, bilerek hesap yapana karşı garanti vermez; gizlenen
//!   sayılar "düştü" işaretinden, ağırlıklardan, toplamlardan ve randomizasyon tanılarından
//!   çıkarılabilir. Asıl koruma dosyanın kişisel veri gibi paylaşılmasıdır (K5).
//! - S2: analiz örneğinde denge, bir grupta [`KUCUK_ORNEK`]'ten (10) az kişi varsa ya da analiz
//!   örneğinin dışında [`DENGE_AZ_AYRILAN`]'dan (5) az atanmış kişi kalıyorsa verilmez
//!   (`analiz_ornegi_dengesi_yok`); verildiğinde SMD'ler 2 ondalığa yuvarlanır (`smd_yuvarla`).

use std::sync::Arc;

use serde::Serialize;

use crate::VERSION;
use crate::analiz::cekim::{KosulluCekici, OnCekim};
use crate::analiz::cikarim::{
    Aralik, PDegerleri, ayrilma_p_degerleri, en_kucuk_p, epsilon, guven_araligi, mc_se, p_degerleri,
};
use crate::analiz::hata::AnalizHatasi;
use crate::analiz::istatistik::{CekimKaydi, Kaynak, Ornek, ayrilma_farki, kaydet_dusen, tau};
use crate::analiz::oku::analiz_dosyasi_oku;
use crate::analiz::ozet::{
    GrupOzeti, analiz_ornegi, analiz_ornegi_dengesi, grup_ozetleri, hedges_g,
};
use crate::analiz::sonuc::{SonucTuru, sonuc_degerleri};
use crate::analiz::tasarim::{Tasarim, tasarim_kur};
use crate::analiz::wwc::{Sinif, wwc_siniflandir};
use crate::analiz::{
    AnalizAlfa, BLOK, BLOK_SAYISI, DENGE_AZ_AYRILAN, HISTOGRAM_SINIF, KUCUK_GRUP, KUCUK_ORNEK,
};
use crate::apa::yuvarla_metin;
use crate::balance::{BalanceReport, Ozet, SatirTuru};
use crate::config::Role;
use crate::encode::Duzey;
use crate::rng::analiz_tohumu;
use crate::strata::TabakaEtiketi;

/// Ayrılma testinin toleransı (proje sahibi, 20 Aralık 2026): ayrılma farkı oranlar farkıdır
/// (|fark| ≤ 1), bu yüzden ölçek çarpanı yoktur.
pub const AYRILMA_EPSILON: f64 = 1e-9;

/// Analiz isteği: sonuç sütunu, türü ve analiz α'sı.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AnalizIstegi {
    pub sutun: String,
    pub tur: SonucTuru,
    pub alfa: AnalizAlfa,
}

/// Bir referans bloğunun sonucu.
#[derive(Debug, Clone, PartialEq)]
pub struct BlokSonucu {
    /// Blok dizini (0..100).
    pub i: u32,
    /// Bloğun deneme (çekim) sayısı, reddedilenler dahil.
    pub deneme: u64,
    /// Kabul edilen 100 atamanın kayıtları, kabul sırasıyla.
    pub kayitlar: Vec<CekimKaydi>,
    /// Bu bloğun kabul edilen atamalarından en az bir tabakası düşenlerin sayısı (bütün
    /// tabakaların düştüğü tanımsız atamalar dahil). Kayıt tabaka bilgisi taşımadığı için ayrı
    /// sayılır (Karar 5 madde 6 düzeltmesi, proje sahibi, 20 Aralık 2026).
    pub dusen_cekilis: u32,
}

/// Kullanıcının grup adları (atama dosyasındaki sırayla).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GrupAdlari {
    pub deney: String,
    pub kontrol: String,
}

/// Gruplara göre kişi sayısı.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct GrupSayilari {
    pub deney: u32,
    pub kontrol: u32,
}

/// Özet akışı (spec §5.8): atanan → sonucu olan → analize giren, gruplara göre.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Sayimlar {
    /// Listedeki toplam kişi sayısı: Atama sayfasının bütün kişi satırları (atanmayanlar ve eksik
    /// veriden dışarıda kalanlar dahil). Sonuç dosyasının Parametreler'indeki `n_toplam` ve Görev
    /// 32'deki yüzdenin paydasıyla aynı tanım (Görev 11 kararı 3).
    pub listede: u32,
    /// Eksik bilgi yüzünden atanmayanlar: yeniden üretilen atamada kodlamaya girmeyen satırlar.
    /// Sütundan okunmaz; "Atanmama nedeni" sütununu yazan kuralla ("Eksik veri") aynı biçimde
    /// yeniden üretilen atamadan sayılır, çünkü o sütunun değerleri denetlenmez (kesin metin
    /// turunun üç açık noktası, madde 1). Tasarım cümlesi için.
    pub eksik_bilgi: u32,
    /// Rastgele seçimle atanmayanlar: yeniden üretilen atamada kodlamada olup `Atanmadi` olan
    /// kişiler (sütunu yazan kuralda "Rastgele seçilmedi"); sütundan okunmaz.
    /// `listede = eksik_bilgi + rastgele_secilmedi + atanan`.
    pub rastgele_secilmedi: u32,
    pub atanan: GrupSayilari,
    pub sonuclu: GrupSayilari,
    /// Sonucu olan ve gözlenen atamada düşmeyen bir tabakada olanlar.
    pub analize_giren: GrupSayilari,
}

/// Farkın etiketi (spec §4.1 madde 5): 0/1 sonuçta "oranlar arasındaki fark".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum FarkTuru {
    OrtalamaFarki,
    OranFarki,
}

/// τ̂'nın verilmeme nedeni.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum TauYokNedeni {
    /// Gözlenen atamada bütün tabakalar düştü (Karar 2, boş tabaka kuralı madde 4).
    TumTabakalarDustu,
}

/// Analiz örneğinde dengenin verilmeme nedeni (koruma kuralı S2). Excel ve ekran onun yerine
/// [`crate::analiz::metinler::tr::ANALIZ_ORNEGI_DENGESI_YOK`] cümlesini yazar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum DengeYokNedeni {
    /// Analiz örneğinde gruplardan birinde [`KUCUK_ORNEK`]'ten (10) az kişi var ya da analiz
    /// örneğinin dışında kalan atanmış kişi sayısı [`DENGE_AZ_AYRILAN`]'dan (5) az. İki durum
    /// aynı cümleyle bildirildiği için tek bir neden vardır.
    KucukSayilar,
}

/// Randomizasyon dağılımının histogramı (spec K12): τ₀ = 0'da tanımlı referans atamalarının
/// D_b(Y) değerleri, 40 eşit genişlikli sınıf.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Histogram {
    /// 41 sınır, artan; ilki değerlerin ve τ̂'nın en küçüğü, sonuncusu en büyüğü. Sınıf k,
    /// [sınır k, sınır k + 1) aralığıdır; son sınıf iki yandan kapalıdır.
    pub sinirlar: Vec<f64>,
    /// 40 sıklık; toplamı tanımlı kayıt sayısıdır (τ̂ sayılmaz).
    pub sikliklar: Vec<u32>,
    /// Gözlenen τ̂ (işaretlenir).
    pub gozlenen: f64,
    /// İstatistiği tanımsız referans ataması sayısı (histogramda yok).
    pub tanimsiz: u32,
}

/// Etki ve *p* (gözlenen istatistik tanımlıyken).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Etki {
    /// τ̂: tabaka ağırlıklı fark (0/1 sonuçta oranlar farkı).
    pub tau: f64,
    /// τ₀ = 0'da p₊, p₋ ve p.
    pub p: PDegerleri,
    /// p(0) ≤ α.
    pub anlamli: bool,
    /// Monte Carlo SE = 2·√(p̃(1 − p̃)/B), p̃ = min(p₊(0), p₋(0)).
    pub mc_se: f64,
    /// |p − α| < 2·SE (Karar 5 madde 3).
    pub duyarli: bool,
    /// Kesin eşit kuyruklu aralık; 0/1 sonuçta `None` (spec §4.1 madde 5).
    pub aralik: Option<Aralik>,
    /// Grup özetleri ve g. K1: analiz örneğinde gruplardan birinde 3'ten az kişi varsa `None`
    /// (iki grubun ortalaması da verilmez; böylece küçük grubun ortalaması τ̂'dan geri
    /// hesaplanamaz).
    pub gruplar: Option<GrupOzetleri>,
    /// Randomizasyon dağılımı. K2: analiz örneğinde gruplardan birinde 10'dan az kişi varsa
    /// `None` (sınırlar ve sıklıklar dahil); yerine [`crate::analiz::metinler::tr::HISTOGRAM_YOK`]
    /// yazılır.
    pub histogram: Option<Histogram>,
}

/// İki grubun analiz örneğindeki özeti ve Hedges' g (yalnızca iki grup da ≥ 3 iken verilir).
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct GrupOzetleri {
    pub deney: GrupOzeti,
    pub kontrol: GrupOzeti,
    /// Hedges' g; 0/1 sonuçta ya da SD_p = 0'da `None`.
    pub g: Option<f64>,
}

/// Analiz örneğinde denge (K3): yalnızca SMD'ler ve grup toplamları. `denge_raporu`'nun ortalama,
/// oran, sayı, test, M, eşik ve çekim alanları taşınmaz. SMD'ler 2 ondalığa yuvarlanmıştır (S2,
/// `smd_yuvarla`).
///
/// K3a/K3b: atama anında (ayrılmadan önce, bütün atanmış gruplarda) gruplardan birinde
/// [`KUCUK_ORNEK`]'ten (10) az kişi olan seçenek satırları (`SatirTuru::Duzey`) ve 10'dan az eksik
/// olan eksik bilgi göstergesi satırları (`SatirTuru::Gosterge`) verilmez. Bir sütunda gizlenen
/// seçenek varken gösterilen tek bir seçenek kalıyorsa o da verilmez (tamamlayıcı gizleme). Gizlenen
/// bütün satırların sayısı `az_kisili_secenek`'tedir. Satırlarda kişi sayısı yoktur; yalnızca grup
/// toplamları vardır. Sayı sütunlarının satırları değişmez (korumaları S2'dir).
///
/// K3e (proje sahibi, 23 Aralık 2026): tabakalama etkinken (`StrataPlan::etkin`) tabakalamada
/// kullanılan sütunların ("Her seçeneği gruplara orantılı dağıt", `esit_dagit` işaretli) satırları
/// hiç verilmez ve `az_kisili_secenek`'te sayılmaz; adları `tabakalama_sutunlari`'ndadır.
/// Tabakalama tek tabakaya çöktüyse `tabakalama_sutunlari` boştur ve bu sütunlara K3a/K3b
/// uygulanır. Analiz her tabakayı kendi içinde karşılaştırıp
/// tabakaları atamadaki paylarıyla ağırlıklandırdığı için bu sütunlar tahminde dengelidir;
/// ağırlıksız SMD'leri yalnızca tahminin düzelttiği ayrılma farkını gösterirdi ve K3d'nin gizlediği
/// tabaka sayılarını ele verebilirdi.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AnalizOrnegiDengesi {
    /// Analiz örneğinde Deney'deki kişi sayısı.
    pub n_deney: u32,
    /// Analiz örneğinde Kontrol'deki kişi sayısı.
    pub n_kontrol: u32,
    /// K3e: tabakalamada kullanılan sütunların adları, atama dosyasındaki sırayla. Excel ve ekran
    /// satırların üstüne [`crate::analiz::metinler::tr::K3E_ONCE`] cümlesini yazar.
    pub tabakalama_sutunlari: Vec<String>,
    /// Denge raporunun sırasıyla, K3a'nın verilmeyen seçenekleri ve K3e'nin tabakalama sütunları
    /// dışındaki satırlar.
    pub satirlar: Vec<DengeSatiri>,
    /// K3a/K3b: verilmeyen satır sayısı (az kişili seçenekler, tamamlayıcı gizlenen seçenekler ve
    /// az eksikli göstergeler). Excel ve ekran "Az kişili seçenekleri korumak için N satır
    /// gösterilmiyor." yazar ([`crate::analiz::metinler::tr::AZ_KISILI_SECENEK_ONCE`]).
    pub az_kisili_secenek: u32,
}

/// Analiz örneğinde dengenin bir satırı. `degisken`, `duzey` ve `tur` satırın adıdır (sütun başlığı
/// ve seçenek); kişi değeri değildir. Satır başına kişi sayısı yoktur (K3a).
///
/// Ad yapı olarak tutulur (Görev 20d, proje sahibi 2 Ocak 2027): işaretli seçenekler
/// (`Duzey::Diger`, `Eksik`, `Dogru`, `Yanlis`) ve eksik göstergesi satırı
/// (`SatirTuru::Gosterge`, adı "Eksik: {degisken}") görünen adlarını ekranda ve Excel yazıcısında
/// arayüzün dilinde alır.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DengeSatiri {
    pub degisken: String,
    pub duzey: Option<Duzey>,
    pub tur: SatirTuru,
    /// Atamadaki SMD (atamanın kendi denge raporundan; Görev 11 kararı 1 (b)). `smd` ile aynı
    /// yuvarlama (2 ondalık, −0 yok); satır gizliyse iki SMD de yoktur.
    pub smd_atama: Option<f64>,
    /// Analiz örneğindeki SMD.
    pub smd: Option<f64>,
}

/// SMD'yi 2 ondalığa yuvarlar (koruma kuralı S2).
///
/// **Kural** (Görev 8b kararları madde 2–3): APA tablolarının yuvarlama işlevi
/// [`crate::apa::yuvarla_metin`] kullanılır; ayrı bir uygulama yoktur. Kural, ondalık
/// gösterim üzerinden yarım değerde sıfırdan uzağa yuvarlamadır:
/// - "Ondalık gösterim", f64'ün Rust `Display` ile yazılan en kısa, geri okunduğunda aynı f64'ü
///   veren gösterimidir (ör. 1.005; 0.1 + 0.2 için 0.30000000000000004).
/// - Bu gösterimin 3. ondalık basamağı 5 ya da büyükse mutlak değer yukarı (sıfırdan uzağa),
///   değilse aşağı kesilir (1.005 → 1.01, −0.125 → −0.13).
/// - Sıfıra yuvarlanan negatif sayı eksisiz yazılır; böylece −0 değil +0 saklanır (−0.004 → +0).
///
/// 2 ondalıklı metin `str::parse` ile okunur. Ayrıştırma doğru yuvarladığı için saklanan değer o
/// 2 ondalıklı sayıya en yakın f64'tür. `(x * 100).round() / 100` kullanılmaz: çarpım ikili
/// yuvarlama getirir ve yarımın yönünü değiştirebilir (0.285 · 100 = 28.499999999999996). Bütün
/// adımlar metin üzerindedir; sonuç platformdan bağımsızdır. NaN ve sonsuz olduğu gibi döner
/// (denge raporunda SMD ya sonludur ya da `None`; APA işlevi bunlar için boş metin verir).
fn smd_yuvarla(x: f64) -> f64 {
    if !x.is_finite() {
        return x;
    }
    let metin = yuvarla_metin(x, 2);
    metin
        .parse()
        .unwrap_or_else(|_| unreachable!("yuvarla_metin sonlu sayı için sayı metni verir: {metin}"))
}

impl AnalizOrnegiDengesi {
    /// `r`: analiz örneğinin denge raporu; `atama`: atamanın kendi denge raporu (atama anı). İki
    /// rapor aynı atama sonucundan, yalnızca grupları değiştirilerek kurulduğu için satırları aynı
    /// sıradadır; değilse `IcHata`. `tabakalama_sutunlari`: K3e'nin sütunları, dosya sırasıyla.
    fn daralt(
        r: &BalanceReport,
        atama: &BalanceReport,
        tabakalama_sutunlari: Vec<String>,
    ) -> Result<AnalizOrnegiDengesi, AnalizHatasi> {
        if r.satirlar.len() != atama.satirlar.len() {
            return Err(AnalizHatasi::ic("daralt_satir_sayisi", |t| {
                t.daralt_satir_sayisi.to_string()
            }));
        }
        // 1. Eşik (K3a, K3b madde 2): seçenek ve eksik göstergesi satırları, ATAMA ANINDAKİ
        //    sayılarla (`atama`) gruplardan birinde 10'dan azsa gizlenir. Analiz örneğinin
        //    sayılarına bilerek bakılmaz (K3b madde 3): (i) ölçümde 10 kişilik bir seçenekte tek
        //    bir ayrılmanın SMD kayması yuvarlama gürültüsünün içinde kalıyor; (ii) analiz
        //    örneğine bakan bir eşik, satırın gizlenip gizlenmemesi üzerinden kimin ayrıldığını
        //    gösterirdi.
        let mut gizli = Vec::with_capacity(r.satirlar.len());
        for (s, a) in r.satirlar.iter().zip(&atama.satirlar) {
            if (&s.degisken, &s.duzey, s.tur) != (&a.degisken, &a.duzey, a.tur) {
                return Err(AnalizHatasi::ic("daralt_eslesmiyor", |t| {
                    (t.daralt_eslesmiyor)(&s.degisken, &a.degisken)
                }));
            }
            let g = match a.tur {
                SatirTuru::Sayisal => false,
                SatirTuru::Duzey | SatirTuru::Gosterge => {
                    let sayi = |o: &Ozet| match o {
                        Ozet::Oran { sayi, .. } => Ok(*sayi),
                        Ozet::Sayisal { .. } => Err(AnalizHatasi::ic("daralt_sayisal_ozet", |t| {
                            t.daralt_sayisal_ozet.to_string()
                        })),
                    };
                    sayi(&a.deney)?.min(sayi(&a.kontrol)?) < KUCUK_ORNEK
                }
            };
            gizli.push(g);
        }
        // 2. Tamamlayıcı gizleme (K3b madde 1): bir sütunun seçeneklerinden biri gizliyse ve
        //    gösterilen tek bir seçenek kalıyorsa o da gizlenir (iki seçenekli sütunda ikisi
        //    birden). Kalan tek satırın SMD'si, gizlenenlerin toplamını ele verirdi.
        for (i, a) in atama.satirlar.iter().enumerate() {
            if a.tur != SatirTuru::Duzey {
                continue;
            }
            let ayni: Vec<usize> = (0..atama.satirlar.len())
                .filter(|&j| {
                    atama.satirlar[j].tur == SatirTuru::Duzey
                        && atama.satirlar[j].degisken == a.degisken
                })
                .collect();
            let gosterilen = ayni.iter().filter(|&&j| !gizli[j]).count();
            if !gizli[i] && gosterilen == 1 && ayni.len() > 1 {
                gizli[i] = true;
            }
        }
        // 3. K3e: tabakalama sütunlarının satırları hiç verilmez ve özet satırında sayılmaz (ayrı
        //    cümlesi vardır). Tabakalama sütunu seçeneklidir; satırları yalnızca `Duzey`'dir.
        //    Başlıklar dosyada birbirinden farklıdır (yinelenen başlık yeniden adlandırılır).
        let mut satirlar = Vec::with_capacity(r.satirlar.len());
        let mut az_kisili_secenek = 0u32;
        for ((s, a), &g) in r.satirlar.iter().zip(&atama.satirlar).zip(&gizli) {
            if a.tur == SatirTuru::Duzey && tabakalama_sutunlari.contains(&a.degisken) {
                continue;
            }
            if g {
                az_kisili_secenek += 1;
                continue;
            }
            satirlar.push(DengeSatiri {
                degisken: s.degisken.clone(),
                duzey: s.duzey.clone(),
                tur: s.tur,
                smd_atama: a.smd.map(smd_yuvarla),
                smd: s.smd.map(smd_yuvarla),
            });
        }
        Ok(AnalizOrnegiDengesi {
            n_deney: r.genel.n_t,
            n_kontrol: r.genel.n_c,
            tabakalama_sutunlari,
            satirlar,
            az_kisili_secenek,
        })
    }
}

/// Her zaman uç referans atamaları (spec §5.1 madde 1); A = `tanimsiz + ayni_bolunme`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct HerZamanUc {
    /// İstatistiği tanımsız atamalar (bütün tabakalar düştü).
    pub tanimsiz: u32,
    /// Tanımlı ve düşmeyen tabakalarda sonucu olan herkesi gözlenen grubunda bırakan atamalar.
    pub ayni_bolunme: u32,
}

/// Ön çekimin özeti.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct OnCekimOzeti {
    pub deneme: u64,
    pub kabul: u64,
    /// kabul / deneme.
    pub kabul_orani: f64,
    /// Kabul edilen ön çekim atamaları arasında farklı atama sayısı (64 bitlik özetlerden).
    pub farkli_atama: u32,
}

/// Ayrılma raporu (spec Karar 1 madde 2–3, §4.1 madde 2, §5.2).
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Ayrilma {
    /// Genel ayrılma: sonucu olmayan atanan / atanan (0–1).
    pub genel: f64,
    /// İşaretli fark: Deney'in ayrılma oranı − Kontrol'ün (−1…1).
    pub fark: f64,
    /// Ayrılma testi (ε = 1e-9; iki yönlü p, Karar 4 tanımı).
    pub p: PDegerleri,
    /// WWC sınıfı, temkinli sınırla (|fark| ile).
    pub wwc_temkinli: Sinif,
    /// WWC sınıfı, iyimser sınırla (|fark| ile).
    pub wwc_iyimser: Sinif,
}

/// Tabakalar sayfasının bir satırı (koruma ilkesi: yalnızca sayılar, ağırlık, düştü mü).
/// Etiket yapı olarak tutulur; metni ekranda ve Excel yazıcısında arayüzün dilinde kurulur
/// (Görev 20d).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TabakaSatiri {
    pub etiket: TabakaEtiketi,
    /// Tabakada atanan kişi sayısı.
    pub m_s: u32,
    /// Tasarım ağırlığı m_s / Σ m_s (yeniden ölçeklenmemiş).
    pub w_s: f64,
    pub atanan: GrupSayilari,
    /// Sonucu olan kişi sayıları. K3d (proje sahibi, 22 Aralık 2026): atama anında gruplardan
    /// birinde [`KUCUK_ORNEK`]'ten (10) az kişi olan tabakada `None`; bir sınıfta ("düştü" ya da
    /// "düşmedi") tek gizli tabaka kalırsa tamamlayıcı olarak aynı sınıftan bir tabaka daha (bkz.
    /// [`k3d_gizle`]).
    pub sonuclu: Option<GrupSayilari>,
    /// Gözlenen atamada düştü mü (boş tabaka kuralı).
    pub dustu: bool,
}

/// K3d: hangi tabakaların "Sonucu olan" sayıları gizlenir. `atanan`: tabaka sırasıyla atama
/// anındaki grup sayıları; `dustu`: aynı sırayla, tabaka gözlenen atamada düştü mü.
/// - Gruplardan birinde [`KUCUK_ORNEK`]'ten az kişi olan tabakalar gizlenir (eşik atama anındaki
///   sayılara bakar; gerekçe K3b madde 3).
/// - Tamamlayıcı gizleme, sınıf içinde (proje sahibi, 22 Aralık 2026; güvenlik incelemesi, seçenek
///   a): "düştü" ve "düşmedi" iki ayrı sınıftır. Özet'teki "Analize giren" toplamı düşmeyenlerin,
///   "Sonucu olan" − "Analize giren" düşenlerin toplamıdır; bu yüzden bir sınıfta tek bir gizli
///   tabaka kalırsa aynı sınıftan, atamadaki en küçük grup sayısı en az olan tabaka da gizlenir;
///   eşitlikte tabaka sırasında ilk olan. Sınıfta başka tabaka yoksa bir şey yapılmaz.
/// - Kural en iyi çabadır (proje sahibi, 23 Aralık 2026; gizleme kurallarının genel sınırı):
///   gizlenen sayılar "düştü" işaretinden ve Özet toplamlarından çoğu zaman çıkarılabilir.
pub fn k3d_gizle(atanan: &[GrupSayilari], dustu: &[bool]) -> Vec<bool> {
    debug_assert_eq!(atanan.len(), dustu.len());
    let kucuk = |g: &GrupSayilari| g.deney.min(g.kontrol);
    let mut gizli: Vec<bool> = atanan.iter().map(|g| kucuk(g) < KUCUK_ORNEK).collect();
    for sinif in [false, true] {
        let uye = |i: usize| dustu[i] == sinif;
        if (0..atanan.len()).filter(|&i| uye(i) && gizli[i]).count() == 1
            && let Some(i) = (0..atanan.len())
                .filter(|&i| uye(i) && !gizli[i])
                .min_by_key(|&i| kucuk(&atanan[i]))
        {
            gizli[i] = true;
        }
    }
    gizli
}

/// K5'in genişlemesi (proje sahibi, 23 Aralık 2026): küçük tabaka uyarısı üç koşulun hepsi
/// sağlanınca açıktır:
/// - `etkin`: tabakalama gerçekten kullanılmıştır (`StrataPlan::etkin`);
/// - `atanan`: atama anında bir tabakada gruplardan birinde [`KUCUK_ORNEK`]'ten (10) az kişi vardır;
/// - `sonucu_olmayan_var`: en az bir atanan kişinin sonucu yoktur.
pub fn kucuk_tabaka_uyarisi(
    etkin: bool,
    atanan: &[GrupSayilari],
    sonucu_olmayan_var: bool,
) -> bool {
    etkin && sonucu_olmayan_var && atanan.iter().any(|g| g.deney.min(g.kontrol) < KUCUK_ORNEK)
}

/// Analizin sonucu. Excel ve ekran yalnızca bunu okur.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AnalizSonucu {
    pub istek: AnalizIstegi,
    /// Analizi yapan araç sürümü.
    pub surum: String,
    pub dosya_sha256: String,
    pub parmak_izi: String,
    /// Kullanıcının grup adları, atama dosyasının `group_labels`'ından (Görev 11, beş noktadaki
    /// kararlar 1). Farkın yönü değişmez: `deney` (ilk grup) eksi `kontrol` (ikinci grup).
    pub grup_adlari: GrupAdlari,
    /// Atamanın zamanı: atama dosyasının Parametreler'indeki `olusturma_zamani` değeri, olduğu
    /// gibi (beş noktadaki kararlar 2). Dosyanın içeriğidir; analizin zamanı burada değildir
    /// (Görev 11 kararı 4).
    pub atama_zamani: Option<String>,
    pub analiz_tohumu: u64,
    /// Referans atama sayısı.
    pub b: u32,
    /// Analiz α'sının sayısal değeri.
    pub alfa: f64,
    pub sayimlar: Sayimlar,
    pub fark_turu: FarkTuru,
    /// Gözlenen istatistik tanımlıyken etki ve *p*; değilse `None` ve `tau_yok` nedeni.
    pub etki: Option<Etki>,
    pub tau_yok: Option<TauYokNedeni>,
    /// Ulaşılabilir en küçük p: min(1, 2(1 + A)/(B + 1)).
    pub en_kucuk_p: f64,
    pub her_zaman_uc: HerZamanUc,
    /// B referans ataması arasında farklı atama sayısı (64 bitlik özetlerden).
    pub farkli_atama: u32,
    // Süre ve ön çekimin özeti sonuçta yoktur: "çalışma ölçümleri"dir, yalnızca Parametreler'e
    // yazılır (`yaz::CalismaOlcumleri`; proje sahibi, 22 Aralık 2026). Ön çekim sonucu
    // değiştirmez; süre ve 60 saniyelik sınır makineye bağlıdır.
    pub ayrilma: Ayrilma,
    /// Analiz örneğinde denge (Karar 1 madde 4): ayrılma varsa ve τ̂ tanımlıysa. K3: yalnızca
    /// SMD'ler ve kişi sayıları; SMD'ler 2 ondalığa yuvarlanmıştır (S2). S2: gruplardan birinde
    /// 10'dan az kişi varsa ya da analiz örneğinin dışında 5'ten az atanmış kişi kalıyorsa `None`
    /// ve neden `analiz_ornegi_dengesi_yok`'tadır.
    pub analiz_ornegi_dengesi: Option<AnalizOrnegiDengesi>,
    /// S2 yüzünden denge verilmediyse neden; Excel ve ekran onun yerine
    /// [`crate::analiz::metinler::tr::ANALIZ_ORNEGI_DENGESI_YOK`] yazar. Ayrılma yokken ya da τ̂
    /// tanımsızken denge zaten yoktur; o zaman bu da `None`'dır.
    pub analiz_ornegi_dengesi_yok: Option<DengeYokNedeni>,
    /// Plan sırasıyla.
    pub tabakalar: Vec<TabakaSatiri>,
    /// En az bir tabakası düşen referans ataması sayısı (proje sahibi, 20 Aralık 2026).
    pub dusen_cekilis: u32,
    /// `Atanmadı` satırlarındaki dolu sonuç hücresi sayısı (spec §4.1 madde 9).
    pub atanmayan_degerli: u32,
    /// K5: analiz örneğinde gruplardan birinde 10'dan az kişi var; τ̂ tanımsızken sonucu olan
    /// kişilerden (düşen tabakalardakiler dahil) gruplardan birinde 10'dan az kişi var (S4; kesin
    /// metinlerin koşulları, madde 5). Metin: [`crate::analiz::metinler::tr::KUCUK_ORNEK_UYARISI`].
    pub kucuk_ornek_uyarisi: bool,
    /// K5'in genişlemesi (proje sahibi, 23 Aralık 2026): tabakalama gerçekten kullanılmış
    /// (`StrataPlan::etkin`), atama anında bir tabakada gruplardan birinde [`KUCUK_ORNEK`]'ten (10)
    /// az kişi var ve en az bir atanan kişinin sonucu yok (bkz. [`kucuk_tabaka_uyarisi`]). Metin:
    /// [`crate::analiz::metinler::tr::KUCUK_TABAKA_UYARISI`]; `kucuk_ornek_uyarisi` da açıksa
    /// yalnızca K5'in cümlesi yazılır.
    pub kucuk_tabaka_uyarisi: bool,
}

/// Kurulmuş analiz: tasarım, analiz örneği ve ön çekim.
pub struct Analiz {
    istek: AnalizIstegi,
    atama_zamani: Option<String>,
    dosya_sha256: String,
    tasarim: Arc<Tasarim>,
    ornek: Ornek,
    analiz_tohumu: u64,
    atanmayan_degerli: u32,
    on_cekim: OnCekim<'static>,
}

fn sayi(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// Farklı 64 bitlik özet sayısı.
fn farkli(ozetler: impl Iterator<Item = u64>) -> u32 {
    let mut v: Vec<u64> = ozetler.collect();
    v.sort_unstable();
    v.dedup();
    sayi(v.len())
}

/// Histogram (spec K12): 40 eşit genişlikli sınıf, değerlerin ve gözlenen değerin en küçüğünden en
/// büyüğüne. Sınır k = en küçük + k · (en büyük − en küçük) / 40; son sınır tam en büyüktür. Bir
/// değer, kendisinden küçük ya da ona eşit iç sınırların sayısı kadarıncı sınıfa düşer; böylece
/// sınıflar yazılan sınırlarla tutarlıdır ([sınır k, sınır k + 1), son sınıf kapalı).
fn histogram(degerler: &[f64], gozlenen: f64, tanimsiz: u32) -> Histogram {
    let (en_kucuk, en_buyuk) = degerler
        .iter()
        .fold((gozlenen, gozlenen), |(a, b), &x| (a.min(x), b.max(x)));
    let genislik = (en_buyuk - en_kucuk) / HISTOGRAM_SINIF as f64;
    let mut sinirlar: Vec<f64> = (0..HISTOGRAM_SINIF)
        .map(|k| en_kucuk + genislik * k as f64)
        .collect();
    sinirlar.push(en_buyuk);
    let mut sikliklar = vec![0u32; HISTOGRAM_SINIF];
    let ic_sinirlar = &sinirlar[1..HISTOGRAM_SINIF];
    for &x in degerler {
        sikliklar[ic_sinirlar.partition_point(|&s| s <= x)] += 1;
    }
    Histogram {
        sinirlar,
        sikliklar,
        gozlenen,
        tanimsiz,
    }
}

/// WWC sınıfı (temkinli, iyimser), gruplara göre eksik ve atanan sayılarından (düzeltme turu 1).
///
/// İki yüzde de tam sayı pay ve paydadan tek bölmeyle hesaplanır:
/// - genel = 100 · (e_T + e_C) / (n_T + n_C);
/// - |fark| = 100 · |e_T · n_C − e_C · n_T| / (n_T · n_C).
///
/// Pay ve payda 2⁵³'ten küçük tam sayılar olduğu için kayan noktada tamdır; IEEE bölmesi doğru
/// yuvarlandığından gerçek değer tam sayı (ya da tam gösterilebilen) bir yüzdeyse sonuç tam o
/// sayıdır. Önce oranı bölüp 100 ile çarpmak bunu güvence etmez (100 · 0,14 = 14.000000000000002)
/// ve tablonun komşu satırını seçtirir.
fn ayrilma_wwc(
    eksik_t: u32,
    atanan_t: u32,
    eksik_c: u32,
    atanan_c: u32,
) -> Result<(Sinif, Sinif), AnalizHatasi> {
    let (e_t, n_t, e_c, n_c) = (
        u64::from(eksik_t),
        u64::from(atanan_t),
        u64::from(eksik_c),
        u64::from(atanan_c),
    );
    let genel = (100 * (e_t + e_c)) as f64 / (n_t + n_c) as f64;
    let fark = (100 * (e_t * n_c).abs_diff(e_c * n_t)) as f64 / (n_t * n_c) as f64;
    wwc_siniflandir(genel, fark)
}

impl Analiz {
    /// Okuma → yeniden üretim → M denetimi → sonuç değerleri (spec §4.1 madde 3).
    pub fn kur(xlsx: &[u8], istek: AnalizIstegi) -> Result<Analiz, AnalizHatasi> {
        let d = analiz_dosyasi_oku(xlsx)?;
        let tasarim = tasarim_kur(&d)?;
        let degerler = sonuc_degerleri(&d, &istek.sutun, istek.tur)?;
        let ornek = Ornek::kur(&tasarim, &degerler);
        let analiz_tohumu = analiz_tohumu(tasarim.sonuc.config.seed);
        let tasarim = Arc::new(tasarim);
        let on_cekim = OnCekim::paylasilan(Arc::clone(&tasarim), analiz_tohumu);
        Ok(Analiz {
            istek,
            atama_zamani: d.atama_zamani,
            dosya_sha256: d.dosya_sha256,
            tasarim,
            ornek,
            analiz_tohumu,
            atanmayan_degerli: degerler.atanmayan_degerli,
            on_cekim,
        })
    }

    /// Ön çekim (kendi akışı; kabulleri B'ye sayılmaz). Çağıran `step` ile ilerletir.
    pub fn on_cekim(&mut self) -> &mut OnCekim<'static> {
        &mut self.on_cekim
    }

    /// i. referans bloğu: blok akışıyla (`(1 << 32) | i`) 100 kabul edilmiş atama. Saf: aynı i
    /// her zaman aynı sonucu verir; sonucu ön çekime bağlı değildir.
    ///
    /// **Ön koşul:** ön çekimde en az bir kabul olmuş olmalıdır (`on_cekim().durum().kabul > 0`).
    /// Blok 100 kabul gelene kadar çeker ve deneme sınırı yoktur. Kabul oranı çok küçükse, ön
    /// çekimin bunu bildirmesi (spec §5.6) beklenmeden çağrılan blok çok uzun sürebilir.
    pub fn blok(&self, i: u32) -> BlokSonucu {
        let mut c = KosulluCekici::blok(&self.tasarim, self.analiz_tohumu, i);
        let mut kayitlar = Vec::with_capacity(BLOK as usize);
        let (mut deneme, mut dusen_cekilis) = (0u64, 0u32);
        while kayitlar.len() < BLOK as usize {
            deneme += 1;
            if c.dene() {
                let (kayit, dusen) = kaydet_dusen(&self.ornek, c.deney_mi());
                dusen_cekilis += u32::from(dusen);
                kayitlar.push(kayit);
            }
        }
        BlokSonucu {
            i,
            deneme,
            kayitlar,
            dusen_cekilis,
        }
    }

    /// Blokları 0..100 sırasıyla birleştirir ve sonucu hesaplar.
    ///
    /// `IcHata`: blok sayısı 100 değilse, i. blok i değilse, bir blokta 100 kayıt yoksa, ön çekim
    /// yapılmadıysa. Ön çekimde kabul yoksa `AnalizOnCekimKabulYok` (spec §5.6). Süre ve ön
    /// çekimin özeti sonuçta yoktur (çalışma ölçümleri; [`Analiz::on_cekim_ozeti`]).
    pub fn bitir(self, bloklar: Vec<BlokSonucu>) -> Result<AnalizSonucu, AnalizHatasi> {
        if bloklar.len() != BLOK_SAYISI as usize {
            return Err(AnalizHatasi::ic("bitir_blok_sayisi", |t| {
                (t.bitir_blok_sayisi)(bloklar.len(), BLOK_SAYISI)
            }));
        }
        for (i, b) in bloklar.iter().enumerate() {
            if b.i as usize != i {
                return Err(AnalizHatasi::ic("bitir_blok_sirasi", |t| {
                    (t.bitir_blok_sirasi)(i, b.i)
                }));
            }
            if b.kayitlar.len() != BLOK as usize {
                return Err(AnalizHatasi::ic("bitir_kayit_sayisi", |t| {
                    (t.bitir_kayit_sayisi)(i, b.kayitlar.len(), BLOK)
                }));
            }
        }
        let dusen_cekilis = bloklar.iter().map(|b| b.dusen_cekilis).sum();
        let kayitlar: Vec<CekimKaydi> = bloklar.into_iter().flat_map(|b| b.kayitlar).collect();
        self.sonuclandir(kayitlar, dusen_cekilis)
    }

    /// Ön çekimin özeti (çalışma ölçümü; proje sahibi, 22 Aralık 2026): sonuca girmez, yalnızca
    /// Parametreler'e yazılır. Ön çekim durdurulduğu ana bağlıdır; sonuç ona bağlı değildir.
    pub fn on_cekim_ozeti(&self) -> OnCekimOzeti {
        let on = self.on_cekim.durum();
        OnCekimOzeti {
            deneme: on.deneme,
            kabul: on.kabul,
            kabul_orani: on.kabul as f64 / on.deneme.max(1) as f64,
            farkli_atama: farkli(self.on_cekim.ozetler().iter().copied()),
        }
    }

    /// Yalnızca testler (plan, Görev 10 Step 2): B = `b` referans atamasıyla sonuç. Kayıtlar ürün
    /// akışının kayıtlarıdır (bloklar 0, 1, … sırasıyla, her blok kendi akışıyla), ilk `b` tanesi
    /// alınır; `b = 10 000`'de sonuç `blok` 0..100 + `bitir`'inkiyle aynıdır.
    /// Hesap `bitir`'le aynı işlevden (`sonuclandir`) geçer. Ön koşul `blok`'unkiyle aynıdır.
    #[cfg(feature = "test-helpers")]
    pub fn b_ile(self, b: u32) -> Result<AnalizSonucu, AnalizHatasi> {
        let mut kayitlar = Vec::with_capacity(b as usize);
        let mut dusen_cekilis = 0u32;
        let mut i = 0u32;
        while kayitlar.len() < b as usize {
            let mut c = KosulluCekici::blok(&self.tasarim, self.analiz_tohumu, i);
            let mut j = 0;
            while j < BLOK && kayitlar.len() < b as usize {
                if c.dene() {
                    let (kayit, dusen) = kaydet_dusen(&self.ornek, c.deney_mi());
                    dusen_cekilis += u32::from(dusen);
                    kayitlar.push(kayit);
                    j += 1;
                }
            }
            i += 1;
        }
        self.sonuclandir(kayitlar, dusen_cekilis)
    }

    /// Birleştirilmiş kayıtlardan sonuç (`bitir` ve test modundaki `b_ile` için ortak). B =
    /// `kayitlar.len()`.
    fn sonuclandir(
        self,
        kayitlar: Vec<CekimKaydi>,
        dusen_cekilis: u32,
    ) -> Result<AnalizSonucu, AnalizHatasi> {
        let on = self.on_cekim.durum();
        if on.deneme == 0 {
            return Err(AnalizHatasi::ic("bitir_on_cekim_yok", |t| {
                t.bitir_on_cekim_yok.to_string()
            }));
        }
        if on.kabul == 0 {
            return Err(AnalizHatasi::AnalizOnCekimKabulYok { deneme: on.deneme });
        }

        let b = sayi(kayitlar.len());
        let alfa = self.istek.alfa.value();
        let t = &*self.tasarim;
        let o = &self.ornek;
        let gozlenen = &t.gozlenen_deney;

        // Her zaman uç kayıtlar ve en küçük ulaşılabilir p.
        let tanimsiz = sayi(kayitlar.iter().filter(|k| k.d_y.is_none()).count());
        let ayni_bolunme = sayi(
            kayitlar
                .iter()
                .filter(|k| k.d_y.is_some() && k.her_zaman_uc)
                .count(),
        );
        let her_zaman_uc = HerZamanUc {
            tanimsiz,
            ayni_bolunme,
        };

        // Gözlenen istatistik ve analiz örneği.
        let tau_hat = tau(o, gozlenen, Kaynak::Y);
        let maske = tau_hat
            .as_ref()
            .map_or_else(|| vec![false; gozlenen.len()], |th| analiz_ornegi(o, th));

        // Sayımlar.
        let grup_say = |kisiler: &mut dyn Iterator<Item = u32>| {
            let mut g = GrupSayilari {
                deney: 0,
                kontrol: 0,
            };
            for p in kisiler {
                if gozlenen[p as usize] {
                    g.deney += 1;
                } else {
                    g.kontrol += 1;
                }
            }
            g
        };
        let atanan = grup_say(&mut t.atanan.iter().flatten().copied());
        let sonuclu = grup_say(&mut o.sonuclu.iter().flatten().map(|&(p, _)| p));
        let analize_giren = grup_say(
            &mut o
                .sonuclu
                .iter()
                .flatten()
                .map(|&(p, _)| p)
                .filter(|&p| maske[p as usize]),
        );
        // "Atanmama nedeni" sütununu sonuç dosyasını yazan kodla aynı kural: kodlamaya girmeyen
        // satır "Eksik veri", kodlamada olup atanmayan kişi "Rastgele seçilmedi"
        // (`io::sonuc`'un `NEDEN_EKSIK` / `NEDEN_SECILMEDI`'si; v0.2.0'dan beri yalnızca bu ikisi).
        let rastgele_secilmedi = sayi(
            t.sonuc
                .atama
                .gruplar
                .iter()
                .filter(|g| **g == crate::Grup::Atanmadi)
                .count(),
        );
        let eksik_bilgi = sayi(
            t.sonuc
                .sayfa
                .rows
                .len()
                .saturating_sub(t.sonuc.kodlama.persons.len()),
        );
        let sayimlar = Sayimlar {
            listede: sayi(t.sonuc.sayfa.rows.len()),
            eksik_bilgi,
            rastgele_secilmedi,
            atanan,
            sonuclu,
            analize_giren,
        };

        // Ayrılma (spec §5.2; ε = 1e-9, proje sahibi, 20 Aralık 2026).
        let atanan_top = f64::from(atanan.deney + atanan.kontrol);
        let genel = (atanan_top - f64::from(sonuclu.deney + sonuclu.kontrol)) / atanan_top;
        let fark = ayrilma_farki(o, gozlenen);
        let (wwc_temkinli, wwc_iyimser) = ayrilma_wwc(
            atanan.deney - sonuclu.deney,
            atanan.deney,
            atanan.kontrol - sonuclu.kontrol,
            atanan.kontrol,
        )?;
        let ayrilma = Ayrilma {
            genel,
            fark,
            p: ayrilma_p_degerleri(&kayitlar, fark, AYRILMA_EPSILON),
            wwc_temkinli,
            wwc_iyimser,
        };

        // Koruma kuralları için analiz örneğindeki en küçük grup (τ̂ tanımsızken 0).
        let en_kucuk_grup = analize_giren.deney.min(analize_giren.kontrol);
        // K5 ve S4: tahmin varken ölçüt analiz örneğidir; yokken (analiz örneği boş) sonucu olan
        // kişilerin grup sayıları, düşen tabakalardakiler dahil (kesin metinlerin koşulları,
        // madde 5; proje sahibi, 23 Aralık 2026).
        let k5_olcutu = if tau_hat.is_some() {
            en_kucuk_grup
        } else {
            sonuclu.deney.min(sonuclu.kontrol)
        };
        let kucuk_ornek_uyarisi = k5_olcutu < KUCUK_ORNEK;

        // Etki ve p.
        let (etki, tau_yok) = match &tau_hat {
            Some(th) => {
                let y_analiz: Vec<f64> = o
                    .sonuclu
                    .iter()
                    .flatten()
                    .filter(|&&(p, _)| maske[p as usize])
                    .map(|&(_, y)| y)
                    .collect();
                let eps = epsilon(&y_analiz);
                let p = p_degerleri(&kayitlar, th.deger, 0.0, eps);
                let se = mc_se(&p, b);
                let sayi_sonucu = self.istek.tur == SonucTuru::Sayi;
                let aralik = sayi_sonucu.then(|| guven_araligi(&kayitlar, th.deger, eps, alfa));
                // K1: bir grupta 3'ten az kişi varsa iki grubun özeti ve g verilmez.
                let gruplar = (en_kucuk_grup >= KUCUK_GRUP).then(|| {
                    let (deney, kontrol) = grup_ozetleri(o, gozlenen, th);
                    let g = if sayi_sonucu {
                        hedges_g(th.deger, &deney, &kontrol)
                    } else {
                        None
                    };
                    GrupOzetleri { deney, kontrol, g }
                });
                // K2: bir grupta 10'dan az kişi varsa histogram verilmez.
                let histogram = (!kucuk_ornek_uyarisi).then(|| {
                    let d_b: Vec<f64> = kayitlar.iter().filter_map(|k| k.d_y).collect();
                    histogram(&d_b, th.deger, tanimsiz)
                });
                let etki = Etki {
                    tau: th.deger,
                    p,
                    anlamli: p.p <= alfa,
                    mc_se: se,
                    duyarli: (p.p - alfa).abs() < 2.0 * se,
                    aralik,
                    gruplar,
                    histogram,
                };
                (Some(etki), None)
            }
            None => (None, Some(TauYokNedeni::TumTabakalarDustu)),
        };

        // Analiz örneğinde denge: ayrılma varsa (analize girmeyen atanan var) ve τ̂ tanımlıysa.
        // S2: bu durumda da gruplardan birinde 10'dan az kişi varsa ya da dışarıda kalan atanmış
        // kişi (ayrılanlar ve düşen tabakalardakiler) 5'ten azsa verilmez; nedeni yazılır.
        let disarida =
            (atanan.deney + atanan.kontrol) - (analize_giren.deney + analize_giren.kontrol);
        let (analiz_ornegi_dengesi, analiz_ornegi_dengesi_yok) =
            if tau_hat.is_none() || disarida == 0 {
                (None, None)
            } else if en_kucuk_grup < KUCUK_ORNEK || disarida < DENGE_AZ_AYRILAN {
                (None, Some(DengeYokNedeni::KucukSayilar))
            } else {
                let rapor = analiz_ornegi_dengesi(t, &maske)?;
                // K3e: "Her seçeneği gruplara orantılı dağıt" işaretli sütunlar, dosya sırasıyla;
                // yalnızca tabakalama etkinken (proje sahibi, 23 Aralık 2026). Tek tabakaya
                // çökmüş tasarımda bu sütunlar öteki seçenekli bilgiler gibidir (K3a/K3b).
                let cfg = &t.sonuc.config;
                let etkin = t.sonuc.plan.etkin;
                let mut sutunlar: Vec<_> = cfg
                    .columns
                    .iter()
                    .filter(|c| etkin && cfg.kodlama_rolu(c) == Role::Stratum)
                    .collect();
                sutunlar.sort_by_key(|c| c.index);
                let tabakalama = sutunlar.into_iter().map(|c| c.header.clone()).collect();
                (
                    Some(AnalizOrnegiDengesi::daralt(
                        &rapor,
                        &t.sonuc.rapor,
                        tabakalama,
                    )?),
                    None,
                )
            };

        // Tabakalar (koruma ilkesi: yalnızca sayılar, ağırlık, düştü mü).
        let m_top: u64 = o.m_s.iter().map(|&m| u64::from(m)).sum();
        // K3d: atama anındaki sayılarla küçük tabakaların "Sonucu olan" sayıları gizlenir.
        let tabaka_atanan: Vec<GrupSayilari> = t
            .atanan
            .iter()
            .map(|kisiler| grup_say(&mut kisiler.iter().copied()))
            .collect();
        let dustu: Vec<bool> = (0..tabaka_atanan.len())
            .map(|s| {
                tau_hat
                    .as_ref()
                    .is_none_or(|th| th.dusen.binary_search(&sayi(s)).is_ok())
            })
            .collect();
        let k3d = k3d_gizle(&tabaka_atanan, &dustu);
        let kucuk_tabaka_uyarisi = kucuk_tabaka_uyarisi(
            t.sonuc.plan.etkin,
            &tabaka_atanan,
            sonuclu.deney + sonuclu.kontrol < atanan.deney + atanan.kontrol,
        );
        let tabakalar = t
            .sonuc
            .plan
            .tabakalar
            .iter()
            .enumerate()
            .map(|(s, tb)| TabakaSatiri {
                etiket: tb.etiket.clone(),
                m_s: o.m_s[s],
                w_s: f64::from(o.m_s[s]) / m_top as f64,
                atanan: tabaka_atanan[s],
                sonuclu: (!k3d[s]).then(|| grup_say(&mut o.sonuclu[s].iter().map(|&(p, _)| p))),
                dustu: dustu[s],
            })
            .collect();

        let farkli_atama = farkli(kayitlar.iter().map(|k| k.ozet));
        let fark_turu = match self.istek.tur {
            SonucTuru::Sayi => FarkTuru::OrtalamaFarki,
            SonucTuru::EvetHayir => FarkTuru::OranFarki,
        };
        Ok(AnalizSonucu {
            istek: self.istek,
            surum: VERSION.to_string(),
            dosya_sha256: self.dosya_sha256,
            parmak_izi: t.parmak_izi.clone(),
            grup_adlari: GrupAdlari {
                deney: t.sonuc.config.group_labels.0.clone(),
                kontrol: t.sonuc.config.group_labels.1.clone(),
            },
            atama_zamani: self.atama_zamani,
            analiz_tohumu: self.analiz_tohumu,
            b,
            alfa,
            sayimlar,
            fark_turu,
            etki,
            tau_yok,
            en_kucuk_p: en_kucuk_p(tanimsiz + ayni_bolunme, b),
            her_zaman_uc,
            farkli_atama,
            ayrilma,
            analiz_ornegi_dengesi,
            analiz_ornegi_dengesi_yok,
            tabakalar,
            dusen_cekilis,
            atanmayan_degerli: self.atanmayan_degerli,
            kucuk_ornek_uyarisi,
            kucuk_tabaka_uyarisi,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Sinif::{Dusuk, Yuksek};

    /// Tam yüzdeli ayrılmada WWC sınıfı tablonun tam satırından alınır (düzeltme turu 1).
    /// 100/100, eksik 17 ve 11: genel %14, fark 6,0 puan; satır 14'ün temkinli sınırı 6,0 → düşük.
    /// Eski hesap (100 · k/n) 14.000000000000002 verip satır 15'in 5,9'unu kullanıyordu.
    #[test]
    fn wwc_tam_yuzde_temkinli_sinir() {
        assert_eq!(ayrilma_wwc(17, 100, 11, 100).unwrap(), (Dusuk, Dusuk));
        assert_eq!(ayrilma_wwc(11, 100, 17, 100).unwrap(), (Dusuk, Dusuk));
    }

    /// İkinci sınır durumu, iyimser sınırda: 80/80, eksik 43 ve 45: genel %55, fark 2,5 puan;
    /// satır 55'in iyimser sınırı 2,6 → düşük (temkinli 0,3 → yüksek). Eski hesap
    /// 55.00000000000001 verip satır 56'nın 2,3'ünü kullanıyordu.
    #[test]
    fn wwc_tam_yuzde_iyimser_sinir() {
        assert_eq!(ayrilma_wwc(43, 80, 45, 80).unwrap(), (Yuksek, Dusuk));
        assert_eq!(ayrilma_wwc(45, 80, 43, 80).unwrap(), (Yuksek, Dusuk));
    }

    /// S2 yuvarlaması: ondalık gösterimde 3. basamak 5 ya da büyükse sıfırdan uzağa; sonuç 2
    /// ondalıklı sayıya en yakın f64'tür (bit düzeyinde, ondalık metnin ayrıştırılmasıyla aynı).
    #[test]
    fn smd_yuvarla_kurali() {
        let durumlar: [(f64, &str); 18] = [
            (0.0, "0"),
            (0.1234, "0.12"),
            (0.1250, "0.13"),  // tam yarım (ikili gösterimde de tam): sıfırdan uzağa
            (-0.125, "-0.13"), // eksi yarım: sıfırdan uzağa
            (0.375, "0.38"),   // tam yarım
            (0.124_999_9, "0.12"),
            (1.005, "1.01"), // ondalık gösterimi 1.005: yarım sayılır (x · 100 = 100.49999999999999 değil)
            (0.285, "0.29"), // x · 100 = 28.499999999999996 olurdu
            (-1.005, "-1.01"),
            (0.995, "1"), // taşma
            (-9.996, "-10"),
            (0.004_999, "0"),
            (-0.004, "0"), // sıfıra yuvarlanan negatif +0 olur (Görev 8b kararları madde 3)
            (1.0, "1"),
            (2.5, "2.5"),
            (0.1 + 0.2, "0.3"), // 0.30000000000000004
            (123.456_7, "123.46"),
            (1e-20, "0"),
        ];
        for (x, beklenen) in durumlar {
            let y = smd_yuvarla(x);
            let b: f64 = beklenen.parse().unwrap();
            assert_eq!(y.to_bits(), b.to_bits(), "{x} → {y}, beklenen {beklenen}");
        }
        assert!(smd_yuvarla(f64::NAN).is_nan());
        assert_eq!(smd_yuvarla(f64::INFINITY), f64::INFINITY);
        // Görev 8b kararları: 1,005 → 1,01; −0,125 → −0,13; −0,004 → +0 (işaret biti sıfır).
        assert_eq!(smd_yuvarla(1.005), 1.01);
        assert_eq!(smd_yuvarla(-0.125), -0.13);
        for x in [-0.004, -0.0, -1e-9, -0.004_999_9] {
            let y = smd_yuvarla(x);
            assert_eq!(y, 0.0, "{x}");
            assert!(!y.is_sign_negative(), "{x} → −0");
        }
    }

    /// Sınıflar [sınır k, sınır k + 1); son sınıf kapalı; uçlar ve iç sınırlar doğru sınıfa düşer.
    #[test]
    fn histogram_siniflari() {
        // 0 … 40: genişlik 1; 0 → sınıf 0, 1 → sınıf 1 (sınırda), 39.5 → 39, 40 → 39 (kapalı uç).
        let h = histogram(&[0.0, 1.0, 39.5, 40.0, 0.5], 20.0, 3);
        assert_eq!(h.sinirlar.len(), 41);
        assert_eq!(h.sinirlar[0], 0.0);
        assert_eq!(h.sinirlar[1], 1.0);
        assert_eq!(h.sinirlar[40], 40.0);
        assert_eq!(h.sikliklar[0], 2);
        assert_eq!(h.sikliklar[1], 1);
        assert_eq!(h.sikliklar[39], 2);
        assert_eq!(h.sikliklar.iter().sum::<u32>(), 5);
        assert_eq!((h.gozlenen, h.tanimsiz), (20.0, 3));
        // Gözlenen değer aralığı genişletir: değerler 0 … 1, gözlenen −1.
        let h = histogram(&[0.0, 1.0], -1.0, 0);
        assert_eq!((h.sinirlar[0], h.sinirlar[40]), (-1.0, 1.0));
        assert_eq!(h.sikliklar.iter().sum::<u32>(), 2);
        assert_eq!(h.sikliklar[20], 1);
        assert_eq!(h.sikliklar[39], 1);
    }

    /// Bütün değerler ve gözlenen değer eşit (ör. sabit sonuç): sınırların hepsi aynı değerdir;
    /// değerler kapalı son sınıfa düşer.
    #[test]
    fn histogram_tek_deger() {
        let h = histogram(&[0.0, 0.0, 0.0], 0.0, 0);
        assert!(h.sinirlar.iter().all(|&s| s == 0.0));
        assert_eq!(h.sikliklar[39], 3);
        assert_eq!(h.sikliklar.iter().sum::<u32>(), 3);
        // Tanımlı kayıt yok: sıklıklar 0.
        let h = histogram(&[], 2.5, 7);
        assert!(h.sikliklar.iter().all(|&s| s == 0));
        assert_eq!(h.tanimsiz, 7);
    }
}
