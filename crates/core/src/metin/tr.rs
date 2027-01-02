//! Türkçe metinler.

use super::{
    ApaMetinleri, AyrintiMetinleri, DegerMetinleri, ExcelMetinleri, GrupMetinleri, HataMetinleri,
    Metinler, SayfaAdlari,
};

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
        // v0.3.1'deki metinlerle aynıdır (apa/tablo.rs'ten taşındı).
        numara: "Tablo 1",
        baslik: apa::baslik,
        degisken: "Değişken",
        eksik: "Eksik",
        fisher: "Fisher kesin testi",
        permutasyon: "permütasyon",
        not_etiketi: "Not.",
        not_smd: "SMD = standartlaştırılmış ortalama farkı (",
        not_smd_yonu: apa::not_smd_yonu,
        not_testler: " Sürekli değişkenler Welch *t* testiyle, kategorik değişkenler ki-kare testiyle karşılaştırılmıştır.",
        not_fisher: " Beklenen frekansı 5'in altında hücre bulunan 2 × 2 tablolarda Fisher kesin testi kullanılmıştır.",
        not_permutasyon: apa::not_permutasyon,
        not_orantili_yapilamadi: " Orantılı dağıtım yapılamadı.",
        not_atanmayan: apa::not_atanmayan,
        dipnot_tabaka: "Bu değişkenler tabakalama için kullanılmıştır; her tabakada katılımcılar gruplara, grup büyüklükleriyle orantılı olarak dağıtılmıştır (yuvarlama nedeniyle en fazla bir kişilik fark olabilir).",
    },
    sayfa: SayfaAdlari {
        atama: "Atama",
        denge: "Denge raporu",
        parametreler: "Parametreler",
        apa_tr: "APA Tablo",
        apa_en: "APA Table",
        ozet: "Özet",
        ayrilma: "Ayrılma",
        analiz_denge: "Analiz örneğinde denge",
        tabakalar: "Tabakalar",
        dagilim: "Randomizasyon dağılımı",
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
        esik_ulasilamaz: ayrinti::esik_ulasilamaz,
        // Aşağıdakiler v0.3.1'deki metinlerle aynıdır (io/, encode/, sonlu.rs ve iç hata
        // yerlerinden taşındı).
        parametreler_sayfasi_yok: ayrinti::parametreler_sayfasi_yok,
        // K3 (proje sahibi, 27 Aralık 2026).
        parametreler_birden_cok: ayrinti::parametreler_birden_cok,
        dosya_acilamadi: ayrinti::dosya_acilamadi,
        sayfa_okunamadi: ayrinti::sayfa_okunamadi,
        gecersiz_parca_adi: ayrinti::gecersiz_parca_adi,
        parca_metin_degil: ayrinti::parca_metin_degil,
        parca_yinelenmis: ayrinti::parca_yinelenmis,
        parca_yok: "yapılandırma JSON'u parçası yok",
        parca_eksik: ayrinti::parca_eksik,
        bicim_surumu_yok: "bicim_surumu yok ya da sayı değil",
        tohum_serde: ayrinti::tohum_serde,
        // v0.3.1'deki metin (encode/levels.rs'ten taşındı; Görev 9).
        duzey_bekleniyor: "metin ya da {\"ozel\": \"diger\" | \"eksik\" | \"dogru\" | \"yanlis\"}",
        birlestirme: "birleştirme",
        sutun_sayisi_uyusmuyor: ayrinti::sutun_sayisi_uyusmuyor,
        sutun_uyusmuyor: ayrinti::sutun_uyusmuyor,
        sonlu_degil: ayrinti::sonlu_degil,
        sonlu_degil_adli: ayrinti::sonlu_degil_adli,
        sonuc_sonlu_degil: ayrinti::sonuc_sonlu_degil,
        denge_sonlu_degil: ayrinti::denge_sonlu_degil,
        ic_tabaka_kisi_tasti: "tabakalama: kişi sayısı taştı",
        ic_tabaka_grup_buyuklugu: "tabakalama: grup büyüklükleri geçersiz",
        ic_tabaka_anahtar_sayisi: "tabakalama: tabaka anahtarı sayısı kişi sayısıyla uyuşmuyor",
        ic_tabaka_sutunu_eksik: "tabakalama: tabaka sütunu eksik",
        ic_tabaka_degiskeni_yok: "tabakalama: tabaka değişkeni yok",
        ic_tabaka_duzey_dizini: "tabakalama: düzey dizini aralık dışı",
        ic_tabaka_ozgun_degil: "tabakalama: katılınan tabaka özgün değil",
        ic_tabaka_sayisi_tasti: "tabakalama: tabaka sayısı taştı",
        ic_tabaka_dongu: "tabakalama: döngü ilerlemiyor",
        ic_olcut_veri_boyutu: "ölçüt: veri boyutu planla uyuşmuyor",
        ic_olcut_tabaka_maskesi: "ölçüt: tabaka sütunu maskesi K ile uyuşmuyor",
        ic_olcut_yetersiz: "ölçüt: yetersiz katılımcı",
        ic_olcut_plan: "ölçüt: geçersiz tabaka planı",
        ic_denge_grup_sayisi: "denge: grup sayısı kişi sayısı değil",
        ic_denge_sutun_yok: "denge: değişken sütunu yapılandırmada yok",
        ic_kapali_atanmamis: "kapalı: düzeyi atanmamış kişi",
        ic_ozdeger_boyut: "özdeğer ayrışımı: boyut uyuşmuyor",
        ic_ozdeger_sonlu: "özdeğer ayrışımı: sonlu olmayan değer",
        ic_ozdeger_yakinsamadi: "özdeğer ayrışımı yakınsamadı",
        ic_tabaka_degeri_atanmamis: "Tabaka değeri atanmamış kişi",
        ic_kodlama_sutun_tasti: "kodlama: sütun sayısı taştı",
        ic_kodlama_satir_tasti: "kodlama: satır sayısı taştı",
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
    // Kesin (proje sahibi, 27 Aralık 2026; K1).
    hata: HataMetinleri {
        esik_genel: "Bir bilgi yüzünden hiçbir atama istenen dengeye ulaşamaz: o bilgideki bazı kişiler iki gruba yeterince eşit bölünemiyor. Az kişili seçeneği ya da boş hücresi olan bilgileri kapatmayı deneyin.",
        esik_eksik: hata::esik_eksik,
        esik_eksik_secenek: hata::esik_eksik_secenek,
        esik_secenek_hassasiyet: hata::esik_secenek_hassasiyet,
        esik_secenek: hata::esik_secenek,
        // Görev 12b (proje sahibi, 27 Aralık 2026).
        esik_diger: hata::esik_diger,
        azami_cekim_05: "Yeterince dengeli gruplar bulunamadı. Az kişili seçeneği ya da boş hücresi olan bilgileri kapatmayı deneyin.",
    },
    // v0.3.1'deki metinlerle aynıdır (io/sonuc.rs'ten taşındı).
    excel: ExcelMetinleri {
        satir_no: "Satır no",
        grup: "Grup",
        tabaka: "Tabaka",
        neden: "Atanmama nedeni",
        atama_eki: excel::atama_eki,
        anahtar: "Anahtar",
        ayar: "Ayar",
        deger: "Değer",
        degisken: "Değişken",
        duzey: "Düzey",
        deney: "Deney",
        kontrol: "Kontrol",
        smd_isareti: "|SMD| ≥ 0,1",
        p_degeri: "p-değeri",
        eksik_dk: "Eksik (D/K)",
        welch_t: "Welch t",
        ki_kare: "Ki-kare",
        fisher_kesin: "Fisher kesin",
        permutasyon: "Permütasyon (10.000)",
        kisaltma_soneki: " … (kısaltıldı; tam değer yapılandırma JSON'unda)",
        eksik_gostergesi: excel::eksik_gostergesi,
        m: "Dengesizlik ölçütü (M)",
        a: "Eşik (a)",
        r: "Ölçüt sıra sayısı (r)",
        k: "Değişken sütun sayısı (k)",
        p_a: "Kabul olasılığı (nominal, χ² yaklaşımı)",
        cekim: "Çekim sayısı",
        n_t: "Deney grubu büyüklüğü",
        n_c: "Kontrol grubu büyüklüğü",
        bicim_surumu: "Biçim sürümü",
        arac_surumu: "Araç sürümü",
        dil: "Dosyanın dili",
        sayfalar: "Sayfa adları (görev → ad)",
        olusturma_zamani: "Oluşturma zamanı (UTC)",
        girdi_dosyasi: "Girdi dosyası",
        girdi_sayfasi: "Girdi sayfası",
        baslik_satiri: "Başlık satırı",
        girdi_sha256: "Girdi dosyası SHA-256",
        veri_ozeti_toplam: "Veri özeti (toplam) SHA-256",
        tohum: "Başlangıç sayısı",
        k_etkin_denge: "Etkin değişken sütun sayısı (denge)",
        r_denge: "Ölçüt sıra sayısı (denge)",
        sabit_sutunlar: "Sabit sütunlar",
        eksik_ortalama: "Eksik veri: ortalama ve eksik göstergesi",
        eksik_disarida: "Eksik veri: eksik satırlar dışarıda",
        n_toplam: "Toplam satır sayısı",
        n_uygun: "Uygun katılımcı sayısı",
        etiket_deney: "Deney grubu etiketi",
        etiket_kontrol: "Kontrol grubu etiketi",
        tabakalama_istenmedi: "Tabakalama: istenmedi",
        tabakalama_devre_disi: "Tabakalama: istendi, devre dışı kaldı",
        tabakalama_etkin: "Tabakalama: etkin",
        atama_basliklari: "Atama sayfası başlıkları",
        yapilandirma_parcasi: excel::yapilandirma_parcasi,
    },
    grup: GrupMetinleri {
        varsayilan_deney: "Deney",
        varsayilan_kontrol: "Kontrol",
    },
    analiz: super::tr_analiz::ANALIZ,
};

/// APA kalıpları.
mod apa {
    pub fn baslik(deney: &str, kontrol: &str) -> String {
        format!("{deney} ve {kontrol} Gruplarının Başlangıç Özellikleri")
    }

    pub fn not_smd_yonu(deney: &str) -> String {
        format!(" SMD > 0: {deney} grubunda daha yüksek.")
    }

    pub fn not_permutasyon(sayi: &str) -> String {
        format!(" Büyük tablolarda *p* değeri {sayi} permütasyonla hesaplanmıştır.")
    }

    pub fn not_atanmayan(sayi: &str) -> String {
        format!(" Gruplara alınmayan {sayi} kişi tabloya dahil değildir.")
    }
}

/// Sonuç dosyası kalıpları.
mod excel {
    pub fn atama_eki(ad: &str, n: u32) -> String {
        if n == 1 {
            format!("{ad} (atama)")
        } else {
            format!("{ad} (atama {n})")
        }
    }

    pub fn eksik_gostergesi(baslik: &str) -> String {
        format!("{baslik} (eksik göstergesi)")
    }

    pub fn yapilandirma_parcasi(sira: usize, sayi: usize) -> String {
        format!(
            "Yapılandırma JSON'u, parça {sira}/{sayi} — parçalar sırayla art arda birleştirilir"
        )
    }
}

/// Hata ve yönlendirme iletisi kalıpları (K1).
mod hata {
    pub fn esik_eksik(sutun: &str) -> String {
        format!(
            "“{sutun}” bilgisi boş olan kişiler iki gruba yeterince eşit bölünemediği için hiçbir atama istenen dengeye ulaşamaz. Boş hücreleri doldurun, «Bilgisi eksik kişiler» için «Gruplara alma»yı seçin ya da bu bilgiyi kapatın."
        )
    }

    pub fn esik_eksik_secenek(sutun: &str) -> String {
        format!(
            "“{sutun}” bilgisi boş olan kişiler (“Eksik” seçeneği) iki gruba yeterince eşit bölünemediği için hiçbir atama istenen dengeye ulaşamaz. Boş hücreleri doldurun, «Bilgisi eksik kişiler» için «Gruplara alma»yı seçin ya da bu bilgiyi kapatın."
        )
    }

    pub fn esik_secenek_hassasiyet(sutun: &str, secenek: &str) -> String {
        format!(
            "“{sutun}” bilgisinin “{secenek}” seçeneğindeki kişiler iki gruba yeterince eşit bölünemediği için hiçbir atama istenen dengeye ulaşamaz. Bu bilgi için «Her seçeneği gruplara orantılı dağıt»ı işaretleyin, denge hassasiyetini “0,05” yapın ya da bu bilgiyi kapatın."
        )
    }

    pub fn esik_secenek(sutun: &str, secenek: &str) -> String {
        format!(
            "“{sutun}” bilgisinin “{secenek}” seçeneğindeki kişiler iki gruba yeterince eşit bölünemediği için hiçbir atama istenen dengeye ulaşamaz. Bu bilgi için «Her seçeneği gruplara orantılı dağıt»ı işaretleyin ya da bu bilgiyi kapatın."
        )
    }

    pub fn esik_diger(liste: &str) -> String {
        format!("Aynı sorun şu bilgilerde de var: {liste}.")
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
            "kodlanmış değişken sayısı: {k}, sınır: {sinir}; çok seçenekli sütunlarda az kişili seçenekleri birleştirin"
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

    pub fn parametreler_sayfasi_yok(adlar: &str, anahtar: &str, onek: &str) -> String {
        format!(
            "Equiset ayar sayfası bulunamadı: hiçbir sayfanın A sütununda hem {anahtar} hem {onek}… satırı yok (varsayılan adlar: {adlar})"
        )
    }

    pub fn parametreler_birden_cok(adlar: &str) -> String {
        format!("birden çok Equiset ayar sayfası: {adlar}")
    }

    pub fn dosya_acilamadi(e: &str) -> String {
        format!("dosya açılamadı: {e}")
    }

    pub fn sayfa_okunamadi(ad: &str, e: &str) -> String {
        format!("\"{ad}\" sayfası okunamadı: {e}")
    }

    pub fn gecersiz_parca_adi(a: &str) -> String {
        format!("geçersiz parça adı: {a}")
    }

    pub fn parca_metin_degil(a: &str) -> String {
        format!("{a} parçası metin değil")
    }

    pub fn parca_yinelenmis(a: &str) -> String {
        format!("{a} parçası yinelenmiş")
    }

    pub fn parca_eksik(ad: &str) -> String {
        format!("{ad} parçası eksik (kesintili numara)")
    }

    /// `CoreError::GecersizYapilandirma`'nın v0.3.1'deki `Display` biçimi.
    pub fn tohum_serde(s: &str) -> String {
        format!("geçersiz yapılandırma: tohum geçersiz: {s}")
    }

    pub fn sutun_sayisi_uyusmuyor(yapilandirma: usize, sayfa: usize) -> String {
        format!("sütun sayısı uyuşmuyor: yapılandırmada {yapilandirma}, sayfada {sayfa}")
    }

    pub fn sutun_uyusmuyor(sira: usize, yapilandirma: &str, dosya: &str) -> String {
        format!("{sira}. sütun: yapılandırmada \"{yapilandirma}\", dosyada \"{dosya}\"")
    }

    pub fn sonlu_degil(x: f64, yol: &str) -> String {
        let yer = if yol.is_empty() { "(kök)" } else { yol };
        format!("sonlu olmayan sayı ({x}) yolu: {yer}")
    }

    pub fn sonlu_degil_adli(ad: &str, ileti: &str) -> String {
        format!("{ad}: {ileti}")
    }

    pub fn sonuc_sonlu_degil(ileti: &str) -> String {
        format!("sonuç: {ileti}")
    }

    pub fn denge_sonlu_degil(satir: usize, yol: &str) -> String {
        format!("denge: sonlu olmayan değer: satirlar[{satir}].{yol}")
    }

    pub fn esik_ulasilamaz(sutun: &str, secenek: Option<&str>, sinir: f64, a: f64) -> String {
        let (sinir, a) = (super::ondalik(sinir), super::ondalik(a));
        match secenek {
            Some(s) => format!("sütun: {sutun}; seçenek: {s}; sınır: {sinir}; a: {a}"),
            None => format!("sütun: {sutun}; eksik göstergesi; sınır: {sinir}; a: {a}"),
        }
    }
}
