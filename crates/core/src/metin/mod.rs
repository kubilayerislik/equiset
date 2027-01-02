//! Kullanıcıya dönük metinler, dil başına bir küme (spec §2.1).
//!
//! `Metinler` yapısının iki örneği vardır: `TR` (tr.rs) ve `EN` (en.rs). İki örnek aynı tiptedir;
//! bir dilde bir alan eksikse derleme durur. Yapılar `metin_yapilari!` ile tanımlanır; makro her
//! alanı `alanlar` için de sayar, böylece eksiksizlik testleri (tests/metin.rs) yeni alanları
//! kendiliğinden gezer.
//!
//! Alan türleri:
//! - `metin ad: &'static str;` — sabit metin. APA metinlerinde '*' ile çevrili bölümler italiktir.
//! - `kalip ad: fn(...) -> String => (örnek argümanlar);` — içinde sayı ya da ad geçen metin
//!   (kalıp işlevi; parça birleştirmesi değildir). Testler alanı örnek argümanlarla çağırır.
//! - `grup ad: AltYapi;` — alan grubu (alt yapı).

use serde::{Deserialize, Serialize};

mod en;
mod en_analiz;
mod tr;
mod tr_analiz;

pub use en::EN;
pub use tr::TR;

/// Arayüzün ve dosyanın dili.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "lowercase")]
pub enum Dil {
    #[default]
    Tr,
    En,
}

impl Dil {
    /// Dilin metin kümesi.
    pub fn metinler(self) -> &'static Metinler {
        match self {
            Dil::Tr => &TR,
            Dil::En => &EN,
        }
    }
}

/// Metin yapılarını tanımlar ve her yapıya alanlarını sayan `alanlari_topla`'yı ekler.
macro_rules! metin_yapilari {
    ($(
        $(#[$ym:meta])*
        pub struct $ad:ident {
            $(
                $(#[$am:meta])*
                $tur:ident $alan:ident : $ty:ty $(=> ($($ornek:expr),* $(,)?))? ;
            )*
        }
    )*) => {
        $(
            $(#[$ym])*
            pub struct $ad {
                $( $(#[$am])* pub $alan: $ty, )*
            }

            impl $ad {
                fn alanlari_topla(m: &Self, v: &mut Vec<(&'static str, String)>) {
                    $( metin_yapilari!(@alan $tur m, v, $ad, $alan [$($($ornek),*)?]); )*
                }
            }
        )*
    };
    (@alan metin $m:ident, $v:ident, $ad:ident, $alan:ident []) => {
        $v.push((concat!(stringify!($ad), ".", stringify!($alan)), $m.$alan.to_string()));
    };
    (@alan kalip $m:ident, $v:ident, $ad:ident, $alan:ident [$($ornek:expr),*]) => {
        $v.push((concat!(stringify!($ad), ".", stringify!($alan)), ($m.$alan)($($ornek),*)));
    };
    (@alan grup $m:ident, $v:ident, $ad:ident, $alan:ident []) => {
        AlanSayici::topla(&$m.$alan, $v);
    };
}

/// Alt yapıları `grup` alanı olarak gezmek için.
trait AlanSayici {
    fn topla(&self, v: &mut Vec<(&'static str, String)>);
}

macro_rules! alan_sayici {
    ($($ad:ident),*) => {
        $(impl AlanSayici for $ad {
            fn topla(&self, v: &mut Vec<(&'static str, String)>) {
                $ad::alanlari_topla(self, v);
            }
        })*
    };
}

metin_yapilari! {
    /// Bir dilin bütün metinleri.
    pub struct Metinler {
        /// APA tablosunun metinleri.
        grup apa: ApaMetinleri;
        /// Sonuç dosyasının varsayılan sayfa adları (spec §4.2).
        grup sayfa: SayfaAdlari;
        /// Hata ayrıntıları (spec §6): arayüzün "Ayrıntı" bölmesinde gösterilen metin.
        grup ayrinti: AyrintiMetinleri;
        /// Dosyaya yazılan ve makinenin geri tanıdığı değerlerin görünen adları (spec §4.3).
        grup deger: DegerMetinleri;
        /// Hata ve yönlendirme iletileri (spec §5.3, §7).
        grup hata: HataMetinleri;
        /// Sonuç dosyasının sayfalarındaki görünen metinler.
        grup excel: ExcelMetinleri;
        /// Varsayılan grup adları (`config::VARSAYILAN_ETIKETLER_TR`, `_EN`; spec §12/4).
        grup grup: GrupMetinleri;
        /// v0.5.0 analiz modunun metinleri (Görev 20d; metin tablosu
        /// `docs/superpowers/specs/2026-12-21-v050-analiz-metinleri.md`).
        grup analiz: AnalizMetinleri;
    }

    /// Analiz modunun metinleri (Görev 20d). Kesin metinler proje sahibinindir (23 Aralık 2026,
    /// `e582381`; yeni ve değişen metinler 2 Ocak 2027). Analiz Excel'i ve ekrandaki sonuç
    /// indirme anındaki arayüz dilindedir; iletilerdeki sayfa ve sütun adları dosyadaki adlardır.
    pub struct AnalizMetinleri {
        /// Analiz Excel'inin etiketleri ve cümleleri (sayfa adları `SayfaAdlari`'nda).
        grup excel: AnalizExcelMetinleri;
        /// Analizi durduran iletiler.
        grup hata: AnalizHataMetinleri;
        /// Parametreler okunamadı ayrıntıları (`CoreError::ParametrelerOkunamadi`'ya eklenir).
        grup okunamadi: AnalizOkunamadiMetinleri;
        /// Analizin iç hata ayrıntıları (`AnalizHatasi::IcHata`; yalnızca "Ayrıntı" altında).
        grup ic: AnalizIcMetinleri;
    }

    /// Analiz Excel'inin metinleri (spec §4.2, §4.3). `{grup1}`, `{grup2}` kullanıcının grup
    /// adlarıdır; fark her zaman {grup1} − {grup2}.
    pub struct AnalizExcelMetinleri {
        // Koruma kuralları.
        /// K5 ve S4: küçük örnek uyarısı (Özet A1, kalın).
        metin kucuk_ornek_uyarisi: &'static str;
        /// K5'in genişlemesi: küçük tabaka uyarısı.
        metin kucuk_tabaka_uyarisi: &'static str;
        /// K2: histogram verilmediğinde.
        metin histogram_yok: &'static str;
        /// S2: analiz örneğinde denge verilmediğinde.
        metin analiz_ornegi_dengesi_yok: &'static str;
        /// K3a/K3b: gizlenen satır sayısı.
        kalip az_kisili_secenek: fn(u32) -> String => (3);
        /// K3d: gizlenen tabaka sayısı.
        kalip k3d_tabaka: fn(u32) -> String => (2);
        /// K3d: gizlenen "Sonucu olan" hücresi.
        metin k3d_gizli: &'static str;
        /// K3e: tabakalama sütunlarının adları (", " ile birleşik, dosya sırasıyla).
        kalip k3e: fn(&str) -> String => ("A, B");
        // Ortak etiketler.
        metin etiket_listede: &'static str;
        metin etiket_atanan: &'static str;
        metin etiket_sonuclu: &'static str;
        metin etiket_analize_giren: &'static str;
        // Özet.
        metin etiket_sonuc_sutunu: &'static str;
        metin etiket_sonuc_turu: &'static str;
        metin tur_sayi: &'static str;
        metin tur_evet_hayir: &'static str;
        metin etiket_analiz_alfa: &'static str;
        metin etiket_ortalama: &'static str;
        metin etiket_oran: &'static str;
        metin etiket_ss: &'static str;
        metin etiket_g: &'static str;
        metin neden_kucuk_grup: &'static str;
        metin neden_sdp_sifir: &'static str;
        /// Sayı sonucunun etkisi, yönüyle (grup1, grup2).
        kalip etki: fn(&str, &str) -> String => ("D", "K");
        /// 0/1 sonucun oran farkı, yönüyle (grup1, grup2).
        kalip oran_farki: fn(&str, &str) -> String => ("D", "K");
        metin etiket_p: &'static str;
        metin etiket_karar: &'static str;
        metin karar_anlamli: &'static str;
        metin karar_anlamsiz: &'static str;
        metin etiket_mc_se: &'static str;
        metin mc_duyarli: &'static str;
        /// Güven aralığının etiketi: düzey (1 − α) · 100.
        kalip aralik: fn(u32) -> String => (95);
        metin aralik_sinirsiz: &'static str;
        metin aralik_ikili_yok: &'static str;
        metin tau_tanimsiz: &'static str;
        /// Tasarım cümlesi: listedeki kişi N, atanan m, eksik bilgi yüzünden e, rastgele seçimle
        /// r dışarıda kalan. Sıfır olan neden yazılmaz; ikisi de sıfırsa çağrılmaz.
        kalip tasarim: fn(u32, u32, u32, u32) -> String => (40, 30, 4, 6);
        metin iki_katman_a: &'static str;
        metin iki_katman_b: &'static str;
        metin iki_katman_b_dusen: &'static str;
        metin sifir_hipotezi: &'static str;
        metin aralik_varsayimi: &'static str;
        metin coklu_karsilastirma: &'static str;
        /// Sonuç hücresi dolu atanmamış kişi sayısı.
        kalip atanmayan: fn(u32) -> String => (2);
        // Ayrılma.
        metin etiket_genel_ayrilma: &'static str;
        /// Ayrılma farkı, yönüyle (grup1, grup2).
        kalip ayrilma_farki: fn(&str, &str) -> String => ("D", "K");
        metin etiket_ayrilma_p: &'static str;
        metin etiket_wwc_temkinli: &'static str;
        metin etiket_wwc_iyimser: &'static str;
        metin wwc_dusuk: &'static str;
        metin wwc_yuksek: &'static str;
        metin etiket_kaynak: &'static str;
        /// WWC el kitabının künyesi (`analiz::wwc`).
        metin wwc_kaynak: &'static str;
        // Analiz örneğinde denge.
        metin etiket_bilgi: &'static str;
        metin etiket_secenek: &'static str;
        metin etiket_smd_atama: &'static str;
        metin etiket_smd_analiz: &'static str;
        metin etiket_n_analiz: &'static str;
        // Tabakalar.
        metin etiket_tabaka: &'static str;
        metin etiket_m_s: &'static str;
        metin etiket_tasarim_agirligi: &'static str;
        metin etiket_analiz_agirligi: &'static str;
        /// "Atanan" sütunu, grubun adıyla.
        kalip atanan_grup: fn(&str) -> String => ("D");
        /// "Sonucu olan" sütunu, grubun adıyla.
        kalip sonuclu_grup: fn(&str) -> String => ("D");
        metin etiket_durum: &'static str;
        metin dustu: &'static str;
        metin tire: &'static str;
        metin dusen_tabaka: &'static str;
        metin etiket_hesap_disi: &'static str;
        // Randomizasyon dağılımı.
        metin dagilim_aciklama: &'static str;
        metin etiket_sinif_alt: &'static str;
        metin etiket_sinif_ust: &'static str;
        metin etiket_siklik: &'static str;
        metin gozlenen_isareti: &'static str;
        metin etiket_gozlenen: &'static str;
        metin etiket_tanimsiz: &'static str;
        metin dagilim_tau_yok: &'static str;
        // Parametreler (Anahtar, Açıklama, Değer).
        metin etiket_anahtar: &'static str;
        metin etiket_aciklama: &'static str;
        metin etiket_deger: &'static str;
        metin p_arac_surumu: &'static str;
        metin p_atama_zamani: &'static str;
        metin p_analiz_zamani: &'static str;
        metin p_dosya_sha256: &'static str;
        metin p_parmak_izi: &'static str;
        metin p_analiz_tohumu: &'static str;
        metin p_b: &'static str;
        metin p_alfa: &'static str;
        metin p_sonuc_sutunu: &'static str;
        metin p_sonuc_turu: &'static str;
        metin p_on_cekim_deneme: &'static str;
        metin p_on_cekim_kabul: &'static str;
        metin p_on_cekim_kabul_orani: &'static str;
        metin p_on_cekim_farkli: &'static str;
        metin p_farkli_atama: &'static str;
        metin p_en_kucuk_p: &'static str;
        metin p_tanimsiz: &'static str;
        metin p_ayni_bolunme: &'static str;
        metin p_dusen_cekilis: &'static str;
        metin p_sure: &'static str;
        metin p_denetim_kapsami: &'static str;
        metin denetim_kapsami: &'static str;
        /// Analiz JSON'u parçasının açıklaması: parça sırası ve parça sayısı.
        kalip json_parcasi: fn(usize, usize) -> String => (1, 2);
    }

    /// Analizi durduran iletiler (spec §4.1 madde 3, 5, 8; §5.4, §5.6, §5.7). `{atama}`,
    /// `{satir_no}`, `{grup}`, `{tabaka}`, `{neden}`: dosyadaki sayfa ve sütun adları (Görev 20d, S2).
    pub struct AnalizHataMetinleri {
        metin surum_desteklenmiyor: &'static str;
        metin surum_desteklenen: &'static str;
        /// Atama sayfası yok (yönlendirme): sayfanın dosyadaki adı.
        kalip sayfa_yok: fn(&str) -> String => ("S");
        /// Parametreler sayfası yok (yönlendirme): iki dildeki ad, arayüzün dilindeki önce.
        kalip parametreler_yok: fn(&str) -> String => ("“P” / “Q”");
        /// `Satır no` sütunu bozulmuş: Atama sayfasının ve sütunun adı.
        kalip satir_no_gecersiz: fn(&str, &str) -> String => ("A", "R");
        metin satir_no_yinelenen: &'static str;
        metin satir_no_tam_sayi_degil: &'static str;
        metin yeniden_uretilemedi: &'static str;
        /// Neden: Grup sütununda tanınmayan ad (sütunun adı).
        kalip grup_taninmiyor: fn(&str) -> String => ("G");
        /// Neden: sütun düzeni (Atama sayfasının adı).
        kalip sutunlar_uyusmuyor: fn(&str) -> String => ("A");
        metin sutun_beklenen: &'static str;
        metin sutun_bulunan: &'static str;
        metin sutun_yok: &'static str;
        /// Sütun düzeni nedeninin sonu: eklenen dört sütunun adları.
        kalip sonuc_sutunu_en_saga: fn(&str, &str, &str, &str) -> String => ("R", "G", "S", "N");
        /// Birleştirilmiş hücre (Atama sayfasının adı).
        kalip birlesik_hucre: fn(&str) -> String => ("A");
        metin birlesik_hucre_kaldir: &'static str;
        /// Neden: Grup sütunu yeniden üretimden farklı (sütunun adı).
        kalip grup_farkli: fn(&str) -> String => ("G");
        metin grup_dosyada: &'static str;
        metin grup_uretilen: &'static str;
        /// Neden: yeniden üretimde çekirdek hatası (satır 12; yönlendirme).
        metin dosya_degismis: &'static str;
        metin satir_silmeyin: &'static str;
        metin m_tutmadi: &'static str;
        metin veri_ozeti_farkli: &'static str;
        metin satir: &'static str;
        metin satir_kucuk: &'static str;
        metin deger_bosluk: &'static str;
        metin deger_bos_metin: &'static str;
        metin deger_tarih: &'static str;
        metin sayi_degil: &'static str;
        metin iki_degerli_kod: &'static str;
        metin ikiden_fazla_secenek: &'static str;
        metin ve_kalan: &'static str;
        metin on_cekim_kabul_yok: &'static str;
        metin deneme: &'static str;
        metin ic_hata: &'static str;
    }

    /// Parametreler okunamadı ayrıntıları (`analiz::oku`).
    pub struct AnalizOkunamadiMetinleri {
        /// Satırın değeri metin değil: anahtar.
        kalip deger_metin_degil: fn(&str) -> String => ("k");
        /// Satır yok: anahtar.
        kalip satir_yok: fn(&str) -> String => ("k");
        /// Sürüm metni okunamadı: anahtar, sürüm.
        kalip surum: fn(&str, &str) -> String => ("k", "x");
        /// `atama_basliklari` ek sütunlarla bitmiyor.
        metin ek_sutunlar: &'static str;
        /// Kimlik sütunu özgün sütunlarda yok: sütunun adı.
        kalip kimlik: fn(&str) -> String => ("No");
        /// Aynısı, ad hiçbir yerde yoksa: 1'den sayılan sıra.
        kalip kimlik_sira: fn(u64) -> String => (3);
    }

    /// Analizin iç hata ayrıntıları (Görev 20d, f1–f20): yalnızca yazılım hatasında, "Ayrıntı"
    /// altında görünür.
    pub struct AnalizIcMetinleri {
        metin daralt_satir_sayisi: &'static str;
        kalip daralt_eslesmiyor: fn(&str, &str) -> String => ("A", "B");
        metin daralt_sayisal_ozet: &'static str;
        kalip bitir_blok_sayisi: fn(usize, u32) -> String => (99, 100);
        kalip bitir_blok_sirasi: fn(usize, u32) -> String => (3, 4);
        kalip bitir_kayit_sayisi: fn(usize, usize, u32) -> String => (3, 99, 100);
        metin bitir_on_cekim_yok: &'static str;
        metin sure_isci_yok: &'static str;
        kalip sure_gecersiz: fn(f64) -> String => (-1.0);
        metin ornek_maskesi: &'static str;
        kalip aday_degil: fn(&str) -> String => ("S");
        metin aday_uzunlugu: &'static str;
        kalip parmak_izi: fn(&str) -> String => ("e");
        kalip persons_satiri: fn(u32) -> String => (5);
        metin grup_sayisi: &'static str;
        /// WWC girdisi aralık dışı: genel ayrılma mı (değilse ayrılma farkı) ve değer.
        kalip wwc_aralik: fn(bool, f64) -> String => (true, 101.0);
        metin tabakalar_m_s: &'static str;
        metin dagilim_tutarsiz: &'static str;
        metin alfa_yazilamadi: &'static str;
        kalip analiz_json: fn(&str) -> String => ("e");
    }

    /// Varsayılan grup adları (spec §4.3, §12/4). Bir dilin çiftine birebir eşit adlar varsayılan
    /// sayılır ve arayüzün diline uyar; öteki adlar olduğu gibi kalır. Kesin (proje sahibi,
    /// 27 Aralık 2026; K6). Arayüzün çiftiyle `tests/metin.rs` bağlar.
    pub struct GrupMetinleri {
        metin varsayilan_deney: &'static str;
        metin varsayilan_kontrol: &'static str;
    }

    /// Hata ve yönlendirme iletilerinin kendisi (kodun yanındaki teknik ayrıntı değil;
    /// o `AyrintiMetinleri`'ndedir). Arayüzün metinleriyle aynıdır (`tests/esik.rs`).
    ///
    /// `ESIK_ULASILAMAZ` (yönlendirme; spec §5.3; K1, proje sahibi 27 Aralık 2026): ileti
    /// göstergenin türüne göre seçilir. R0 sütun adı yokken; R1 eksik göstergesi; R2 "Eksik"
    /// seçeneğinin göstergesi; R3 başka bir seçeneğin göstergesi: 0,05'teki eşik yetiyorsa
    /// (`HataAlanlari::p05_yeter`) hassasiyet önerili R3a, yoksa R3b.
    ///
    /// Görev 12b (proje sahibi, 27 Aralık 2026): engelleyen başka bilgiler de varsa iletinin
    /// sonuna liste cümlesi (`esik_diger`) eklenir; `p05_yeter` engelleyen bütün bilgiler için
    /// doğru olmalıdır. `AZAMI_CEKIM_ASILDI`'nın hassasiyet zaten 0,05 iken biçimi
    /// `azami_cekim_05`'tir (öteki hassasiyetlerde arayüzün genel metni).
    pub struct HataMetinleri {
        /// R0: sütun adı yok.
        metin esik_genel: &'static str;
        /// R1: sayı sütununun eksik göstergesi (sütun).
        kalip esik_eksik: fn(&str) -> String => ("A");
        /// R2: seçenekli sütunun "Eksik" seçeneği (sütun).
        kalip esik_eksik_secenek: fn(&str) -> String => ("A");
        /// R3a: başka bir seçenek, 0,05 önerili (sütun, seçeneğin görünen adı).
        kalip esik_secenek_hassasiyet: fn(&str, &str) -> String => ("A", "B");
        /// R3b: başka bir seçenek, 0,05 önerisiz (sütun, seçeneğin görünen adı).
        kalip esik_secenek: fn(&str, &str) -> String => ("A", "B");
        /// R0–R3'ün sonuna eklenen cümle: engelleyen öteki bilgiler (kurulmuş liste; Görev 12b).
        kalip esik_diger: fn(&str) -> String => ("“B”, “C”");
        /// `AZAMI_CEKIM_ASILDI`, hassasiyet zaten 0,05 iken (Görev 12b).
        metin azami_cekim_05: &'static str;
    }

    /// Makinenin okuduğu dile bağlı değerlerin görünen adları (spec §4.3, karar 7). Dosyada
    /// dosyanın dilindeki ad yazılır; çekirdek bunları yapı olarak taşır (`Duzey`,
    /// `TabakaEtiketi`, `GostergeSatiri`) ve metni yazarken kurar. Metinler kesin (proje sahibi,
    /// 27 Aralık 2026); İngilizce adlar yayımla donar (K7).
    pub struct DegerMetinleri {
        /// Atama sayfasındaki Grup hücresi: gruplara alınmayan kişi. Her iki dildeki biçimi de
        /// grup adı olarak yasaktır (`config::YASAK_GRUP_ADLARI`).
        metin atanmadi: &'static str;
        /// Atanmama nedeni: bilgisi eksik.
        metin eksik_veri: &'static str;
        /// Atanmama nedeni: rastgele seçilmedi.
        metin secilmedi: &'static str;
        /// Tek tabaka (`TabakaEtiketi::Tum`).
        metin tum_katilimcilar: &'static str;
        /// Az kişili seçeneklerin birleşik tabakası (`TabakaEtiketi::Kucuk`).
        metin az_kisili: &'static str;
        /// Az kişili seçeneklerin katıldığı tabaka (`TabakaEtiketi::KucukArti`): katılınan
        /// tabakanın etiketi.
        kalip az_kisili_arti: fn(&str) -> String => ("A");
        /// Birleştirilmiş nadir seçenekler (`Duzey::Diger`).
        metin diger: &'static str;
        /// Eksik değerlerin seçeneği (`Duzey::Eksik`).
        metin eksik: &'static str;
        /// Mantıksal doğru hücre (`Duzey::Dogru`).
        metin dogru: &'static str;
        /// Mantıksal yanlış hücre (`Duzey::Yanlis`).
        metin yanlis: &'static str;
        /// Eksik göstergesinin satır adı (`GostergeSatiri`): sütunun başlığı.
        kalip gosterge: fn(&str) -> String => ("A");
    }

    /// Çekirdek hatalarının ayrıntı metinleri (spec §6; `CoreError::ayrinti_dilde`). Arayüz
    /// iletinin kendisini kendi metinleriyle kurar; buradaki metin, kodun yanında gösterilen
    /// teknik ayrıntıdır. Yapılandırma ve şablon doğrulamasının ayrıntıları `error::Ayrinti`
    /// ile kurulur; alanın adı arayüze `HataAlanlari::ayrinti_anahtari` olarak gider.
    /// Metinler kesin (proje sahibi, 27 Aralık 2026).
    pub struct AyrintiMetinleri {
        /// `SAYFA_YOK`: sayfanın adı.
        kalip sayfa: fn(&str) -> String => ("S");
        /// `BASLIK_SATIRI_GECERSIZ`: seçilen satır ve sayfanın son satırı.
        kalip baslik_satiri: fn(u32, u32) -> String => (5, 3);
        /// `BIRDEN_FAZLA_KIMLIK`: virgülle ayrılmış sütun adları.
        kalip sutunlar: fn(&str) -> String => ("A, B");
        /// `BICIM_SURUMU_YENI`, `SABLON_SURUMU_YENI`: dosyanın sürümü ve desteklenen sürüm.
        kalip surum: fn(u32, u32) -> String => (4, 3);
        /// `AZAMI_CEKIM_ASILDI`: çekim sayısı, r, K, N.
        kalip azami_cekim: fn(u64, u32, u32, u32) -> String => (10, 2, 3, 40);
        /// `ONDALIK_AYIRICI_CELISKI`: sütun, nokta örnekleri, virgül örnekleri.
        kalip ondalik_celiski: fn(&str, &str, &str) -> String => ("S", "1.5", "2,5");
        /// `ONDALIK_AYIRICI_BELIRSIZ`: sütun ve örnekler.
        kalip ondalik_belirsiz: fn(&str, &str) -> String => ("S", "1.500");
        /// `DEGISKEN_SAYISI_COK_FAZLA`: kodlanmış değişken sayısı ve sınır.
        kalip degisken_sayisi: fn(u32, u32) -> String => (201, 200);
        /// `MATRIS_COK_BUYUK`: katılımcı ve değişken sayısı.
        kalip matris: fn(u32, u32) -> String => (50_001, 200);
        /// `HUCRE_COK_UZUN`: Excel satırı, sütun harfi, UTF-16 uzunluğu.
        kalip hucre: fn(u32, &str, u32) -> String => (3, "B", 32_768);
        /// Oluşturulma zamanı aralık dışında.
        metin olusturma_zamani: &'static str;
        /// Kimlik sütunu (dizini ya da başlığı) sütun listesinde yok.
        kalip kimlik_listede_yok: fn(&str) -> String => ("No");
        /// Kimlik sütunu dengelensin işaretli (sütun başlığı).
        kalip kimlik_dengelenemez: fn(&str) -> String => ("No");
        /// Kimlik sütunu orantılı dağıtılsın işaretli.
        kalip kimlik_orantili_dagitilamaz: fn(&str) -> String => ("No");
        /// Orantılı dağıtılan sütun seçenekli değil.
        kalip orantili_secenekli_olmali: fn(&str) -> String => ("S");
        /// Orantılı dağıtılan sütun dengelenmiyor.
        kalip orantili_dengelenmeli: fn(&str) -> String => ("S");
        /// Kullanılamaz sütun dengelensin işaretli.
        kalip kullanilamaz_dengelenemez: fn(&str) -> String => ("S");
        /// Şablonda türü bilinmeyen ya da kullanılamaz sütun dengelensin işaretli.
        kalip turu_bilinmeyen_dengelenemez: fn(&str) -> String => ("S");
        /// Grup etiketi boş.
        metin etiket_bos: &'static str;
        /// İki grup etiketi aynı.
        metin etiketler_ayni: &'static str;
        /// Grup etiketi çok uzun: deney grubu mu (değilse kontrol), uzunluk, sınır.
        kalip etiket_cok_uzun: fn(bool, usize, usize) -> String => (true, 256, 255);
        /// Grup etiketi atanmayanlara ayrılmış değer (değer argümandır).
        kalip etiket_ayrilmis: fn(&str) -> String => ("X");
        /// Bir düzey birden fazla birleştirmede: sütun, düzey, önceki hedef, yeni hedef.
        kalip duzey_cok_birlestirmede: fn(&str, &str, &str, &str) -> String => ("S", "a", "b", "c");
        /// Zincirleme birleştirme: sütun ve hem hedef hem kaynak olan düzey.
        kalip zincirleme_birlestirme: fn(&str, &str) -> String => ("S", "b");
        /// Birleştirilecek düzey veride yok.
        kalip duzey_veride_yok: fn(&str) -> String => ("a");
        /// Tohum metni geçersiz.
        kalip tohum_gecersiz: fn(&str) -> String => ("12a");
        /// Şablonda yinelenen başlık.
        kalip baslik_yinelenmis: fn(&str) -> String => ("S");
        /// Sürüm 1 sonuç dosyasında birden fazla kimlik sütunu (virgülle ayrılmış adlar).
        kalip birden_fazla_kimlik: fn(&str) -> String => ("A, B");
        /// Sürüm 1 şablonunda birden fazla kimlik sütunu (virgülle ayrılmış adlar).
        kalip sablonda_birden_fazla_kimlik: fn(&str) -> String => ("A, B");
        /// Sonuç dosyasının makine JSON'unda `config` yok.
        metin config_yok: &'static str;
        /// Şablon JSON'unda `sablon_surumu` yok ya da sayı değil.
        metin sablon_surumu_yok: &'static str;
        /// Şablon JSON'unda desteklenmeyen `sablon_surumu`.
        kalip gecersiz_sablon_surumu: fn(u64) -> String => (0);
        /// Sonuç dosyasının makine JSON'unda 0 ya da negatif `bicim_surumu`.
        kalip gecersiz_bicim_surumu: fn(i64) -> String => (0);
        /// WASM atayıcısı `finish`ten sonra kullanıldı (`GECERSIZ_DURUM`).
        metin gecersiz_durum: &'static str;
        /// `ESIK_ULASILAMAZ`: sütun, seçenek (seçenek göstergesiyse görünen adı; eksik
        /// göstergesinde yok), sınır d_j,min² / V_jj ve eşik a.
        kalip esik_ulasilamaz: fn(&str, Option<&str>, f64, f64) -> String => ("A", Some("B"), 1.0, 0.5);
        /// Sonuç dosyasında Parametreler sayfası bulunamadı: iki dildeki varsayılan adlar
        /// (tırnaklı, " / " ile ayrılmış), aranan iki işaret: `bicim_surumu` anahtarı ve
        /// `yapilandirma_json_` öneki (K4).
        kalip parametreler_sayfasi_yok: fn(&str, &str, &str) -> String => ("\"P\"", "k", "o_");
        /// `PARAMETRELER_BIRDEN_COK`: ölçütü sağlayan sayfaların adları (tırnaklı, virgülle
        /// ayrılmış; K3).
        kalip parametreler_birden_cok: fn(&str) -> String => ("\"A\", \"B\"");
        /// Sonuç dosyası açılamadı (alttaki kütüphanenin iletisi).
        kalip dosya_acilamadi: fn(&str) -> String => ("e");
        /// Parametreler sayfası okunamadı: sayfa adı ve alttaki kütüphanenin iletisi.
        kalip sayfa_okunamadi: fn(&str, &str) -> String => ("P", "e");
        /// Yapılandırma JSON'u parçasının adı geçersiz.
        kalip gecersiz_parca_adi: fn(&str) -> String => ("yapilandirma_json_x");
        /// Yapılandırma JSON'u parçası metin değil.
        kalip parca_metin_degil: fn(&str) -> String => ("yapilandirma_json_1");
        /// Yapılandırma JSON'u parçası yinelenmiş.
        kalip parca_yinelenmis: fn(&str) -> String => ("yapilandirma_json_1");
        /// Hiç yapılandırma JSON'u parçası yok.
        metin parca_yok: &'static str;
        /// Numarası atlanmış parça (önekle birlikte adı).
        kalip parca_eksik: fn(&str) -> String => ("yapilandirma_json_2");
        /// Sonuç dosyasının makine JSON'unda `bicim_surumu` yok ya da sayı değil.
        metin bicim_surumu_yok: &'static str;
        /// Seçilmiş tohum JSON'da geçersiz (serde iletisinin içinde; `tohum::seed_serde`).
        kalip tohum_serde: fn(&str) -> String => ("12a");
        /// `Duzey`'in serde "expecting" metni (`encode::levels`). serde iletisi tek metinlidir:
        /// Türkçesi iletiye yazılır, `Ayrinti::ham` İngilizce ayrıntıda bunu İngilizcesiyle
        /// değiştirir (Görev 7b gözden geçirmesi M3).
        metin duzey_bekleniyor: &'static str;
        /// Düzey tablosu kurulurken birleştirmelerin denetiminde sütun adının yerine geçen ad
        /// (`encode::build_levels`).
        metin birlestirme: &'static str;
        /// `SUTUN_YAPILANDIRMASI_UYUMSUZ`: yapılandırmadaki ve sayfadaki sütun sayısı.
        kalip sutun_sayisi_uyusmuyor: fn(usize, usize) -> String => (3, 4);
        /// `SUTUN_YAPILANDIRMASI_UYUMSUZ`: sütun sırası (1 tabanlı), yapılandırmadaki ve dosyadaki
        /// başlık.
        kalip sutun_uyusmuyor: fn(usize, &str, &str) -> String => (3, "A", "B");
        /// Sonlu olmayan sayı (`sonlu::sonlu_denetle`): sayı ve değerdeki yolu (boşsa kök).
        kalip sonlu_degil: fn(f64, &str) -> String => (f64::NAN, "a[1]");
        /// Sonlu değer denetiminin iletisi (`sonlu_degil` ya da serileştirme iletisi), denetlenen
        /// değerin adıyla (`kriter`, `atama`, `rapor.genel`).
        kalip sonlu_degil_adli: fn(&str, &str) -> String => ("kriter", "e");
        /// Sonuç dosyası yazılırken sonlu değer denetiminin iletisi.
        kalip sonuc_sonlu_degil: fn(&str) -> String => ("e");
        /// Denge raporunda sonlu olmayan değer: satır ve alanın yolu.
        kalip denge_sonlu_degil: fn(usize, &str) -> String => (3, "smd");
        // İç hatalar (`IC_HATA`): kullanıcı yalnızca bir yazılım hatasında görür.
        metin ic_tabaka_kisi_tasti: &'static str;
        metin ic_tabaka_grup_buyuklugu: &'static str;
        metin ic_tabaka_anahtar_sayisi: &'static str;
        metin ic_tabaka_sutunu_eksik: &'static str;
        metin ic_tabaka_degiskeni_yok: &'static str;
        metin ic_tabaka_duzey_dizini: &'static str;
        metin ic_tabaka_ozgun_degil: &'static str;
        metin ic_tabaka_sayisi_tasti: &'static str;
        metin ic_tabaka_dongu: &'static str;
        metin ic_olcut_veri_boyutu: &'static str;
        metin ic_olcut_tabaka_maskesi: &'static str;
        metin ic_olcut_yetersiz: &'static str;
        metin ic_olcut_plan: &'static str;
        metin ic_denge_grup_sayisi: &'static str;
        metin ic_denge_sutun_yok: &'static str;
        metin ic_kapali_atanmamis: &'static str;
        metin ic_ozdeger_boyut: &'static str;
        metin ic_ozdeger_sonlu: &'static str;
        metin ic_ozdeger_yakinsamadi: &'static str;
        metin ic_tabaka_degeri_atanmamis: &'static str;
        metin ic_kodlama_sutun_tasti: &'static str;
        metin ic_kodlama_satir_tasti: &'static str;
    }

    /// Sonuç dosyasının sayfalarındaki görünen metinler: sütun başlıkları, Ayar sütunu ve
    /// test adları (spec §4.4: A sütunundaki anahtarlar makine içindir, burada değildir).
    /// Dosya kendi dilinin metinleriyle yazılır (`config.dil`; `io::sonuc`). Metinler kesin
    /// (proje sahibi, 27 Aralık 2026).
    pub struct ExcelMetinleri {
        /// Atama sayfasına eklenen sütunların adları (makine de okur; `io::sonuc::SUTUN_*`).
        metin satir_no: &'static str;
        metin grup: &'static str;
        metin tabaka: &'static str;
        metin neden: &'static str;
        /// Eklenen Atama sütununun adı girdi başlığıyla çakışırsa: ad ve çakışma sırası (1 için
        /// sırasız ek; `io::sonuc::atama_sutunlari`). Yayımla donar (K7).
        kalip atama_eki: fn(&str, u32) -> String => ("Grup", 2);
        /// Denge raporu ve Parametreler sayfalarının üç sütununun başlığı.
        metin anahtar: &'static str;
        metin ayar: &'static str;
        metin deger: &'static str;
        /// Denge raporu tablosunun sütun başlıkları ("SMD" ve "Test" her dilde aynıdır).
        metin degisken: &'static str;
        metin duzey: &'static str;
        metin deney: &'static str;
        metin kontrol: &'static str;
        metin smd_isareti: &'static str;
        metin p_degeri: &'static str;
        metin eksik_dk: &'static str;
        /// Denge raporunun test adları.
        metin welch_t: &'static str;
        metin ki_kare: &'static str;
        metin fisher_kesin: &'static str;
        metin permutasyon: &'static str;
        /// Uzun hücreye eklenen kısaltma notu (baştaki boşluk dahil).
        metin kisaltma_soneki: &'static str;
        /// Sabit sütunlar listesinde eksik göstergesinin adı: sütun başlığı.
        kalip eksik_gostergesi: fn(&str) -> String => ("A");
        // Ayar sütunu (Denge raporu ve Parametreler).
        metin m: &'static str;
        metin a: &'static str;
        metin r: &'static str;
        metin k: &'static str;
        metin p_a: &'static str;
        metin cekim: &'static str;
        metin n_t: &'static str;
        metin n_c: &'static str;
        metin bicim_surumu: &'static str;
        metin arac_surumu: &'static str;
        metin dil: &'static str;
        metin sayfalar: &'static str;
        metin olusturma_zamani: &'static str;
        metin girdi_dosyasi: &'static str;
        metin girdi_sayfasi: &'static str;
        metin baslik_satiri: &'static str;
        metin girdi_sha256: &'static str;
        metin veri_ozeti_toplam: &'static str;
        metin tohum: &'static str;
        metin k_etkin_denge: &'static str;
        metin r_denge: &'static str;
        metin sabit_sutunlar: &'static str;
        metin eksik_ortalama: &'static str;
        metin eksik_disarida: &'static str;
        metin n_toplam: &'static str;
        metin n_uygun: &'static str;
        metin etiket_deney: &'static str;
        metin etiket_kontrol: &'static str;
        metin tabakalama_istenmedi: &'static str;
        metin tabakalama_devre_disi: &'static str;
        metin tabakalama_etkin: &'static str;
        metin atama_basliklari: &'static str;
        /// Yapılandırma JSON'u parçasının açıklaması: parça sırası ve parça sayısı.
        kalip yapilandirma_parcasi: fn(usize, usize) -> String => (1, 2);
    }

    /// Sonuç dosyasının ve analiz dosyasının varsayılan sayfa adları, sayfa görevi başına
    /// (`io::sayfa::SayfaGorevi`; spec §4.2, §4.3; analiz sayfaları Görev 20d). Sonuç dosyası
    /// yalnızca kendi beş görevini (Atama, Denge raporu, Parametreler, iki APA sayfası) yazar;
    /// analiz dosyası `ozet` … `dagilim` ve `parametreler`'i. Okuyucu bir görevin sayfasını
    /// eşlemedeki ad, Türkçe ad, İngilizce ad sırasıyla arar (`io::sayfa::sayfa_bul`). APA
    /// sayfalarının ikisi her dilde dosyada kalır; adları her dilde aynıdır.
    pub struct SayfaAdlari {
        metin atama: &'static str;
        metin denge: &'static str;
        metin parametreler: &'static str;
        metin apa_tr: &'static str;
        metin apa_en: &'static str;
        /// Analiz Excel'inin sayfaları (v0.5.0, Görev 20d); Parametreler sayfası `parametreler`.
        metin ozet: &'static str;
        metin ayrilma: &'static str;
        metin analiz_denge: &'static str;
        metin tabakalar: &'static str;
        metin dagilim: &'static str;
    }

    /// APA tablosunun pilot sonrası kesinleşen metinleri (v0.3.1 tasarım §10). Kesin metinler
    /// `docs/superpowers/specs/2026-12-20-v031-metin-tablosu.md`'nin "Kararlar" bölümündedir
    /// (proje sahibi, 20 Aralık 2026). '*' ile çevrili bölümler italik yazılır.
    pub struct ApaMetinleri {
        /// Karar sütununun başlığı; ardından " (*α* = .05)" gelir (§10/1).
        metin karar_baslik: &'static str;
        /// Ham *p* < α (§10/1).
        metin karar_anlamli: &'static str;
        /// Ham *p* ≥ α (§10/1).
        metin karar_anlamsiz: &'static str;
        /// Sayı satırının adının eki (§10/2): Türkçe "Ort. (SS)", İngilizce "*M* (*SD*)".
        metin sayi_satiri: &'static str;
        /// Tabloda herhangi bir bilgide eksik varsa Not'a eklenen cümle (§7.3, §10/5).
        metin not_eksik: &'static str;
        /// Dengelemede kullanılmayan (kapalı) bilgilerin dipnotu (§7.4, §10/6).
        metin dipnot_kapali: &'static str;
        /// Birleşik Not cümlesi (§7.5, §10/4): *p* değerlerinin betimleyici olduğu, dengeyi SMD'nin
        /// gösterdiği ve Karar sütununun nasıl okunacağı. Not'ta test cümlelerinden sonra gelir.
        metin not_p: &'static str;
        /// Tablonun numarası.
        metin numara: &'static str;
        /// Tablonun başlığı (italik): deney ve kontrol grubunun adı.
        kalip baslik: fn(&str, &str) -> String => ("D", "K");
        /// İlk sütunun başlığı.
        metin degisken: &'static str;
        /// Eksik göstergesi satırının adı; ardından ", *n* (%)" gelir.
        metin eksik: &'static str;
        /// Test hücresi: Fisher kesin testi.
        metin fisher: &'static str;
        /// Test hücresi: permütasyonlu ki-karenin eki.
        metin permutasyon: &'static str;
        /// Not'un etiketi (italik).
        metin not_etiketi: &'static str;
        /// SMD tanımı; ardından "<deney> − <kontrol>)." gelir.
        metin not_smd: &'static str;
        /// SMD'nin yönü: deney grubunun adı (kullanıcı metni; '*' yorumlanmaz).
        kalip not_smd_yonu: fn(&str) -> String => ("D");
        /// Testlerin cümlesi ('*' italik).
        metin not_testler: &'static str;
        /// Fisher kesin testi kullanıldıysa ('*' italik).
        metin not_fisher: &'static str;
        /// Permütasyonla hesaplanan *p*: biçimlenmiş permütasyon sayısı ('*' italik).
        kalip not_permutasyon: fn(&str) -> String => ("10.000");
        /// Tabakalama çöktüyse.
        metin not_orantili_yapilamadi: &'static str;
        /// Gruplara alınmayan kişi sayısı, biçimlenmiş ('*' italik).
        kalip not_atanmayan: fn(&str) -> String => ("3");
        /// Tabakalamada kullanılan değişkenlerin dipnotu.
        metin dipnot_tabaka: &'static str;
    }
}

alan_sayici!(
    Metinler,
    ApaMetinleri,
    SayfaAdlari,
    AyrintiMetinleri,
    DegerMetinleri,
    HataMetinleri,
    ExcelMetinleri,
    GrupMetinleri,
    AnalizMetinleri,
    AnalizExcelMetinleri,
    AnalizHataMetinleri,
    AnalizOkunamadiMetinleri,
    AnalizIcMetinleri
);

/// Bir metnin iki dildeki biçimi (`TANINAN` satırı).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IkiDilde {
    pub tr: &'static str,
    pub en: &'static str,
}

/// Verideki metnin katıldığı işaretli düzeylerin adları (spec §4.3, Görev 5b).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IsaretliDuzeyAdlari {
    pub diger: IkiDilde,
    pub eksik: IkiDilde,
    pub dogru: IkiDilde,
    pub yanlis: IkiDilde,
}

/// Okuyucunun geri tanıdığı metinler, iki dilde (spec §4.3, `metin::TANINAN`). Her metin `TR` ve
/// `EN` kümelerinden alınır; burada yeni metin yazılmaz. Verideki işaretli düzey adları (Görev 5b)
/// ve atanmayanların Grup hücresi (Görev 20b) vardır; öteki satırlar okuyucuları geldikçe eklenir.
/// Sayfa adlarını `io::sayfa::SayfaGorevi::varsayilan_ad`, Atama sayfasının ek sütun adlarını
/// Parametreler'deki `atama_sutunlari` verir.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Taninan {
    /// Veride bu adlarla birebir yazılmış metin ilgili işaretli düzeye katılır
    /// (`encode::level_key_surumle`): `bicim_surumu` 1–2'de yalnızca Türkçe ad, 3'te iki dil.
    pub isaretli_duzey: IsaretliDuzeyAdlari,
    /// Atama sayfasında atanmayanların Grup hücresi (analiz okuyucusu, Görev 20b):
    /// `bicim_surumu` 1–2'de yalnızca Türkçe ad, 3'te iki dil.
    pub atanmadi: IkiDilde,
}

/// Okuyucunun geri tanıdığı metinlerin tablosu (spec §4.3).
pub const TANINAN: Taninan = Taninan {
    isaretli_duzey: IsaretliDuzeyAdlari {
        diger: IkiDilde {
            tr: TR.deger.diger,
            en: EN.deger.diger,
        },
        eksik: IkiDilde {
            tr: TR.deger.eksik,
            en: EN.deger.eksik,
        },
        dogru: IkiDilde {
            tr: TR.deger.dogru,
            en: EN.deger.dogru,
        },
        yanlis: IkiDilde {
            tr: TR.deger.yanlis,
            en: EN.deger.yanlis,
        },
    },
    atanmadi: IkiDilde {
        tr: TR.deger.atanmadi,
        en: EN.deger.atanmadi,
    },
};

/// Bir metin kümesinin bütün alanları, tanım sırasıyla: (`Yapı.alan`, metin). Kalıp işlevleri
/// örnek argümanlarıyla çağrılır. Eksiksizlik testleri içindir.
pub fn alanlar(m: &Metinler) -> Vec<(&'static str, String)> {
    let mut v = Vec::new();
    Metinler::alanlari_topla(m, &mut v);
    v
}

#[cfg(test)]
mod tests {
    // Kalıp ve grup alanlarının sayılması; gerçek metin uydurmamak için deneme yapısıyla.
    use super::AlanSayici;

    metin_yapilari! {
        pub struct Deneme {
            metin duz: &'static str;
            kalip iki: fn(&str, u32) -> String => ("a", 2);
            grup alt: AltDeneme;
        }

        pub struct AltDeneme {
            kalip sifir: fn() -> String => ();
        }
    }

    alan_sayici!(AltDeneme);

    fn iki(a: &str, n: u32) -> String {
        format!("{a}{n}")
    }

    fn sifir() -> String {
        "0".into()
    }

    #[test]
    fn makro_butun_alan_turlerini_sayar() {
        let d = Deneme {
            duz: "x",
            iki,
            alt: AltDeneme { sifir },
        };
        let mut v = Vec::new();
        Deneme::alanlari_topla(&d, &mut v);
        assert_eq!(
            v,
            vec![
                ("Deneme.duz", "x".to_string()),
                ("Deneme.iki", "a2".to_string()),
                ("AltDeneme.sifir", "0".to_string()),
            ]
        );
    }
}
