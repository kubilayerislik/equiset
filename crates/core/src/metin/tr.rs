//! Türkçe metinler.

use super::{ApaMetinleri, AyrintiMetinleri, DegerMetinleri, HataMetinleri, Metinler, SayfaAdlari};

/// Türkçe metin kümesi.
pub const TR: Metinler = Metinler {
    apa: ApaMetinleri {
        karar_baslik: "Karar",
        karar_anlamli: "Fark anlamlı",
        karar_anlamsiz: "Fark anlamlı değil",
        sayi_satiri: ", Ort. (SS)",
        not_eksik: "Özetler, ilgili bilgisi olan katılımcılarla hesaplanmıştır.",
        dipnot_kapali: "Bu değişkenler dengelemede kullanılmamıştır.",
        not_p: "Gruplar yeniden rastgeleleme ile oluşturulduğu için *p* değerleri betimleyicidir; dengeyi SMD gösterir. Dengelenen değişkenlerde *p* değerleri yükselme eğilimindedir; dengelemede kullanılmayan değişkenlerde ise gerçek bir fark olmasa da testlerin yaklaşık *α* oranında anlamlı çıkması beklenir.",
    },
    sayfa: SayfaAdlari {
        atama: "Atama",
        denge: "Denge raporu",
        parametreler: "Parametreler",
        apa_tr: "APA Tablo",
        apa_en: "APA Table",
    },
    // Ayrıntılar v0.3.1'deki metinlerle aynıdır (taşındı; değişmedi).
    ayrinti: AyrintiMetinleri {
        sayfa: ayrinti::sayfa,
        baslik_satiri: ayrinti::baslik_satiri,
        sutunlar: ayrinti::sutunlar,
        surum: ayrinti::surum,
        azami_cekim: ayrinti::azami_cekim,
        ondalik_celiski: ayrinti::ondalik_celiski,
        ondalik_belirsiz: ayrinti::ondalik_belirsiz,
        degisken_sayisi: ayrinti::degisken_sayisi,
        matris: ayrinti::matris,
        hucre: ayrinti::hucre,
        olusturma_zamani: "Oluşturulma zamanı geçerli aralıkta değil (1900–9999)",
        kimlik_listede_yok: ayrinti::kimlik_listede_yok,
        kimlik_dengelenemez: ayrinti::kimlik_dengelenemez,
        kimlik_orantili_dagitilamaz: ayrinti::kimlik_orantili_dagitilamaz,
        orantili_secenekli_olmali: ayrinti::orantili_secenekli_olmali,
        orantili_dengelenmeli: ayrinti::orantili_dengelenmeli,
        kullanilamaz_dengelenemez: ayrinti::kullanilamaz_dengelenemez,
        turu_bilinmeyen_dengelenemez: ayrinti::turu_bilinmeyen_dengelenemez,
        etiket_bos: "Grup etiketi boş olamaz",
        etiketler_ayni: "Grup etiketleri aynı olamaz",
        etiket_cok_uzun: ayrinti::etiket_cok_uzun,
        etiket_ayrilmis: ayrinti::etiket_ayrilmis,
        duzey_cok_birlestirmede: ayrinti::duzey_cok_birlestirmede,
        zincirleme_birlestirme: ayrinti::zincirleme_birlestirme,
        duzey_veride_yok: ayrinti::duzey_veride_yok,
        tohum_gecersiz: ayrinti::tohum_gecersiz,
        baslik_yinelenmis: ayrinti::baslik_yinelenmis,
        birden_fazla_kimlik: ayrinti::birden_fazla_kimlik,
        sablonda_birden_fazla_kimlik: ayrinti::sablonda_birden_fazla_kimlik,
        config_yok: "config yok",
        sablon_surumu_yok: "sablon_surumu yok ya da sayı değil",
        gecersiz_sablon_surumu: ayrinti::gecersiz_sablon_surumu,
        gecersiz_bicim_surumu: ayrinti::gecersiz_bicim_surumu,
        gecersiz_durum: "atama tamamlandı; yeni atama için yeni bir Atayici oluşturun",
        // Taslak (Görev 6; kesin metin Görev 12).
        esik_ulasilamaz: ayrinti::esik_ulasilamaz,
    },
    // v0.3.1'deki değerlerle aynıdır (sonuc.rs, strata.rs, levels.rs, balance.rs'ten taşındı).
    deger: DegerMetinleri {
        atanmadi: "Atanmadı",
        eksik_veri: "Eksik veri",
        secilmedi: "Rastgele seçilmedi",
        tum_katilimcilar: "Tüm katılımcılar",
        az_kisili: "Az kişili seçenekler",
        az_kisili_arti: deger::az_kisili_arti,
        diger: "Diğer",
        eksik: "Eksik",
        dogru: "DOĞRU",
        yanlis: "YANLIŞ",
        gosterge: deger::gosterge,
    },
    // Taslak (Görev 6; kesin metinleri proje sahibi verir, plan Görev 12).
    hata: HataMetinleri {
        esik_ulasilamaz: hata::esik_ulasilamaz,
    },
};

/// Hata ve yönlendirme iletisi kalıpları. Taslak.
mod hata {
    pub fn esik_ulasilamaz(sutun: &str) -> String {
        format!(
            "“{sutun}” bilgisi yüzünden hiçbir atama istenen dengeye ulaşamaz: bu bilgide çok az kişide bulunan bir değer (örneğin boş hücreler) iki gruba eşit bölünemiyor. Boş hücreleri doldurun, «Bilgisi eksik kişiler» için «Gruplara alma»yı seçin ya da bu bilgiyi kapatın."
        )
    }
}

/// Ayrıntıdaki ondalık sayı: dört basamak, ondalık virgül.
fn ondalik(x: f64) -> String {
    format!("{x:.4}").replace('.', ",")
}

/// Değer kalıpları.
mod deger {
    pub fn az_kisili_arti(etiket: &str) -> String {
        format!("Az kişili seçenekler + {etiket}")
    }

    pub fn gosterge(baslik: &str) -> String {
        format!("Eksik: {baslik}")
    }
}

/// Ayrıntı kalıpları.
mod ayrinti {
    pub fn sayfa(s: &str) -> String {
        format!("sayfa: {s}")
    }

    pub fn baslik_satiri(satir: u32, son_satir: u32) -> String {
        format!("satır: {satir}, son satır: {son_satir}")
    }

    pub fn sutunlar(adlar: &str) -> String {
        format!("sütunlar: {adlar}")
    }

    pub fn surum(surum: u32, desteklenen: u32) -> String {
        format!("sürüm: {surum}, desteklenen: {desteklenen}")
    }

    pub fn azami_cekim(cekim: u64, r: u32, k: u32, n: u32) -> String {
        format!("çekim: {cekim}, r: {r}, K: {k}, N: {n}")
    }

    pub fn ondalik_celiski(sutun: &str, nokta: &str, virgul: &str) -> String {
        format!("sütun: {sutun}; nokta örnekleri: {nokta}; virgül örnekleri: {virgul}")
    }

    pub fn ondalik_belirsiz(sutun: &str, ornekler: &str) -> String {
        format!("sütun: {sutun}; örnekler: {ornekler}")
    }

    pub fn degisken_sayisi(k: u32, sinir: u32) -> String {
        format!(
            "kodlanmış değişken sayısı: {k}, sınır: {sinir}; çok düzeyli kategorik sütunlarda nadir düzeyleri birleştirin"
        )
    }

    pub fn matris(n: u32, k: u32) -> String {
        format!("katılımcı: {n}, değişken: {k}; hücre sayısı en çok 10.000.000 olabilir")
    }

    pub fn hucre(satir: u32, sutun: &str, uzunluk: u32) -> String {
        format!("satır: {satir}, sütun: {sutun}, uzunluk: {uzunluk}")
    }

    pub fn kimlik_listede_yok(k: &str) -> String {
        format!("Kişileri tanıtan sütun ({k}) sütun listesinde yok")
    }

    pub fn kimlik_dengelenemez(sutun: &str) -> String {
        format!("{sutun}: kişileri tanıtan sütun dengelenemez")
    }

    pub fn kimlik_orantili_dagitilamaz(sutun: &str) -> String {
        format!("{sutun}: kişileri tanıtan sütun orantılı dağıtılamaz")
    }

    pub fn orantili_secenekli_olmali(sutun: &str) -> String {
        format!("{sutun}: orantılı dağıtılan bilgi seçenekli olmalı")
    }

    pub fn orantili_dengelenmeli(sutun: &str) -> String {
        format!("{sutun}: orantılı dağıtılan bilgi dengelenmeli")
    }

    pub fn kullanilamaz_dengelenemez(sutun: &str) -> String {
        format!("{sutun}: kullanılamaz bilgi dengelenemez")
    }

    pub fn turu_bilinmeyen_dengelenemez(sutun: &str) -> String {
        format!("{sutun}: türü bilinmeyen ya da kullanılamaz bilgi dengelenemez")
    }

    pub fn etiket_cok_uzun(deney: bool, birim: usize, sinir: usize) -> String {
        let ad = if deney { "Deney" } else { "Kontrol" };
        format!("{ad} grubu etiketi çok uzun ({birim} karakter); en çok {sinir} karakter olabilir")
    }

    pub fn etiket_ayrilmis(deger: &str) -> String {
        format!("Grup etiketi \"{deger}\" olamaz (atanmayan katılımcılar için ayrılmıştır)")
    }

    pub fn duzey_cok_birlestirmede(sutun: &str, duzey: &str, onceki: &str, hedef: &str) -> String {
        format!("{sutun}: \"{duzey}\" düzeyi birden fazla birleştirmede ({onceki}, {hedef})")
    }

    pub fn zincirleme_birlestirme(sutun: &str, duzey: &str) -> String {
        format!("{sutun}: zincirleme birleştirme; \"{duzey}\" hem hedef hem kaynak")
    }

    pub fn duzey_veride_yok(duzey: &str) -> String {
        format!("Birleştirilecek düzey veride yok: {duzey}")
    }

    pub fn tohum_gecersiz(s: &str) -> String {
        format!("tohum geçersiz: {s}")
    }

    pub fn baslik_yinelenmis(baslik: &str) -> String {
        format!("başlık yinelenmiş: {baslik}")
    }

    pub fn birden_fazla_kimlik(adlar: &str) -> String {
        format!("birden fazla kimlik sütunu: {adlar}")
    }

    pub fn sablonda_birden_fazla_kimlik(adlar: &str) -> String {
        format!("Şablonda birden fazla kimlik sütunu var: {adlar}")
    }

    pub fn gecersiz_sablon_surumu(surum: u64) -> String {
        format!("geçersiz sablon_surumu: {surum}")
    }

    pub fn gecersiz_bicim_surumu(surum: i64) -> String {
        format!("geçersiz bicim_surumu: {surum}")
    }

    pub fn esik_ulasilamaz(sutun: &str, secenek: Option<&str>, sinir: f64, a: f64) -> String {
        let (sinir, a) = (super::ondalik(sinir), super::ondalik(a));
        match secenek {
            Some(s) => format!("sütun: {sutun}; seçenek: {s}; sınır: {sinir}; a: {a}"),
            None => format!("sütun: {sutun}; eksik göstergesi; sınır: {sinir}; a: {a}"),
        }
    }
}
