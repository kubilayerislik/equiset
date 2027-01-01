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
mod tr;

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

    /// Sonuç dosyasının varsayılan sayfa adları, sayfa görevi başına (spec §4.2, §4.3).
    /// Okuyucu bir görevin sayfasını eşlemedeki ad, Türkçe ad, İngilizce ad sırasıyla arar
    /// (`io::sayfa::sayfa_bul`). APA sayfalarının ikisi her dilde dosyada kalır; adları her
    /// dilde aynıdır.
    pub struct SayfaAdlari {
        metin atama: &'static str;
        metin denge: &'static str;
        metin parametreler: &'static str;
        metin apa_tr: &'static str;
        metin apa_en: &'static str;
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
    GrupMetinleri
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
