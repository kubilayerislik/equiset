//! Analiz modunun Türkçe metinleri (Görev 20d). Kesin metinler: v050 metin tablosu
//! (`docs/superpowers/specs/2026-12-21-v050-analiz-metinleri.md`); eski `analiz::metinler::tr`
//! sabitleriyle karakter karakter aynıdır. Kalıplar, eski parça birleştirmelerinin verdiği metni
//! verir.

use super::{
    AnalizExcelMetinleri, AnalizHataMetinleri, AnalizIcMetinleri, AnalizMetinleri,
    AnalizOkunamadiMetinleri,
};

/// Türkçe analiz metinleri.
pub(super) const ANALIZ: AnalizMetinleri = AnalizMetinleri {
    excel: AnalizExcelMetinleri {
        kucuk_ornek_uyarisi: "Gruplar küçük olduğu için bu dosyadaki özet değerler bile tek tek kişilerin sonuçlarını ya da kimin sonucunun eksik olduğunu ele verebilir. Bu dosyayı kişisel veri içeren bir dosya gibi saklayın ve paylaşın.",
        kucuk_tabaka_uyarisi: "Bazı tabakalar küçük olduğu için bu dosyadan kimin sonucunun eksik olduğu çıkarılabilir. Bu dosyayı kişisel veri içeren bir dosya gibi saklayın ve paylaşın.",
        histogram_yok: "Gruplar küçük olduğu için randomizasyon dağılımının histogramı gösterilmiyor; histogram tek tek kişilerin sonuçlarını ele verebilirdi.",
        analiz_ornegi_dengesi_yok: "Bu sayfa gösterilmiyor: gruplar küçük ya da sonucu eksik kişi çok az olduğu için tablo, tek tek kişilerin bilgilerini ele verebilirdi.",
        az_kisili_secenek: excel::az_kisili_secenek,
        k3d_tabaka: excel::k3d_tabaka,
        k3d_gizli: "gizli",
        k3e: excel::k3e,
        etiket_listede: "Listedeki kişi",
        etiket_atanan: "Atanan",
        etiket_sonuclu: "Sonucu olan",
        etiket_analize_giren: "Analize giren",
        etiket_sonuc_sutunu: "Sonuç sütunu",
        etiket_sonuc_turu: "Sonuç türü",
        tur_sayi: "Sayı",
        tur_evet_hayir: "Evet/hayır (0/1)",
        etiket_analiz_alfa: "Analiz α'sı",
        etiket_ortalama: "Tabaka ağırlıklı ortalama",
        etiket_oran: "Tabaka ağırlıklı oran",
        etiket_ss: "Standart sapma (ağırlıksız)",
        etiket_g: "Hedges' g",
        neden_kucuk_grup: "Gruplardan birinde analize giren kişi sayısı 3'ten az olduğu için grupların özet değerleri verilmiyor; bu değerler tek tek kişilerin sonuçlarını ele verebilirdi.",
        neden_sdp_sifir: "Her grupta bütün sonuçlar birbirine eşit olduğu için (birleşik standart sapma 0) g hesaplanamıyor.",
        etki: excel::etki,
        oran_farki: excel::oran_farki,
        etiket_p: "p (iki yönlü)",
        etiket_karar: "Karar",
        karar_anlamli: "Anlamlı (p ≤ α)",
        karar_anlamsiz: "Anlamlı değil (p > α)",
        etiket_mc_se: "p'nin Monte Carlo standart hatası",
        mc_duyarli: "p, α'ya Monte Carlo standart hatasının iki katından daha yakın; bu yüzden karar, referans atamaların rastgele seçiminden etkilenebilir. Raporda p'yi standart hatasıyla birlikte verin.",
        aralik: excel::aralik,
        aralik_sinirsiz: "Güven aralığı sınırsız: referans atamalarının α/2'den büyük bir bölümü, etki ne olursa olsun en az gözlenen kadar uç sonuç verdiği için hiçbir etki değeri reddedilemiyor.",
        aralik_ikili_yok: "Evet/hayır sonuçta güven aralığı verilmez: aralığın dayandığı “herkeste aynı etki” varsayımı 0/1 bir sonuçta geçerli olamaz.",
        tau_tanimsiz: "Bütün tabakalar düştü: her tabakada gruplardan birinde sonucu olan kimse yok. Etki ve p hesaplanamıyor; yalnızca ayrılma raporu verilir.",
        tasarim: excel::tasarim,
        iki_katman_a: "Bu tahmin sonucu olan kişileri karşılaştırır; tabakalar atamadaki paylarıyla ağırlıklandırılmıştır.",
        iki_katman_b: "Sonucu eksik kişiler kendi tabakasında ve grubunda sonucu olanlara benziyorsa, tahmin bütün atananlar için de geçerlidir.",
        iki_katman_b_dusen: "Sonucu eksik kişiler kendi tabakasında ve grubunda sonucu olanlara benziyorsa, tahmin düşmeyen tabakalardaki bütün atananlar için de geçerlidir.",
        sifir_hipotezi: "p değeri, “müdahale ne sonucu ne de ayrılmayı etkiledi” birleşik sıfır hipotezini sınar.",
        aralik_varsayimi: "Güven aralığı iki varsayıma dayanır: etki herkeste aynıdır ve müdahale kimin ayrıldığını etkilemez.",
        coklu_karsilastirma: "Aynı dosyadaki birden fazla sonuç sütunu analiz edilirse her biri ayrı bir testtir; bazıları yalnızca şans eseri anlamlı çıkabilir. Analiz edeceğiniz sonuçları önceden belirleyin.",
        atanmayan: excel::atanmayan,
        etiket_genel_ayrilma: "Genel ayrılma",
        ayrilma_farki: excel::ayrilma_farki,
        etiket_ayrilma_p: "Ayrılma farkının p'si (iki yönlü)",
        etiket_wwc_temkinli: "WWC sınıflandırması, temkinli sınır",
        etiket_wwc_iyimser: "WWC sınıflandırması, iyimser sınır",
        wwc_dusuk: "Düşük ayrılma",
        wwc_yuksek: "Yüksek ayrılma",
        etiket_kaynak: "Kaynak",
        wwc_kaynak: "What Works Clearinghouse, Procedures and Standards Handbook, sürüm 5.0 (Aralık 2022 gözden geçirmesi), Tablo C.1, s. 150–151; PDF SHA-256 e603da1684993273e8cc3a4f7ebd76060261ef61107b8db9776c99efcfaf07ea",
        etiket_bilgi: "Bilgi",
        etiket_secenek: "Seçenek",
        etiket_smd_atama: "SMD (atamada)",
        etiket_smd_analiz: "SMD (analiz örneğinde)",
        etiket_n_analiz: "Analize giren",
        etiket_tabaka: "Tabaka",
        etiket_m_s: "Atanan kişi, toplam (m_s)",
        etiket_tasarim_agirligi: "Tasarım ağırlığı",
        etiket_analiz_agirligi: "Analizde kullanılan ağırlık",
        atanan_grup: excel::atanan_grup,
        sonuclu_grup: excel::sonuclu_grup,
        etiket_durum: "Durum",
        dustu: "düştü",
        tire: "—",
        dusen_tabaka: "“düştü” işaretli tabakalarda gruplardan birinde sonucu olan kimse kalmadığı için bu tabakalar analize girmedi. Kalan tabakaların ağırlıkları, toplamları 1 olacak biçimde yeniden ölçeklendi; bu yüzden tahmin düşen tabakaları temsil etmez.",
        etiket_hesap_disi: "Düşen tabakalardaki atanan kişilerin payı",
        dagilim_aciklama: "Etki yokken (τ₀ = 0) referans atamalarında istatistiğin dağılımı; 40 eşit genişlikte sınıf. p, gözlenen τ̂'nın bu dağılımın neresine düştüğüne bakar.",
        etiket_sinif_alt: "Sınıfın alt sınırı",
        etiket_sinif_ust: "Sınıfın üst sınırı",
        etiket_siklik: "Sıklık",
        gozlenen_isareti: "◀ gözlenen τ̂",
        etiket_gozlenen: "Gözlenen τ̂",
        etiket_tanimsiz: "İstatistiği hesaplanamayan referans ataması (histogramda yok)",
        dagilim_tau_yok: "Bütün tabakalar düştüğü için randomizasyon dağılımı gösterilmiyor.",
        etiket_anahtar: "Anahtar",
        etiket_aciklama: "Açıklama",
        etiket_deger: "Değer",
        p_arac_surumu: "Araç sürümü",
        p_atama_zamani: "Atama zamanı (atama dosyasından)",
        p_analiz_zamani: "Analiz zamanı (UTC; her çalıştırmada değişir)",
        p_dosya_sha256: "Analiz edilen dosyanın SHA-256'sı",
        p_parmak_izi: "Atamanın parmak izi (dosya içeriğinden hesaplanır)",
        p_analiz_tohumu: "Analiz tohumu (atamanın tohumundan türetilir)",
        p_b: "Referans atama sayısı (B)",
        p_alfa: "Analiz α'sı",
        p_sonuc_sutunu: "Sonuç sütunu",
        p_sonuc_turu: "Sonuç türü",
        p_on_cekim_deneme: "Ön çekim (süre tahmini için): deneme sayısı (her çalıştırmada değişebilir)",
        p_on_cekim_kabul: "Ön çekim: kabul edilen atama sayısı (her çalıştırmada değişebilir)",
        p_on_cekim_kabul_orani: "Ön çekim: kabul oranı (her çalıştırmada değişebilir)",
        p_on_cekim_farkli: "Ön çekim: birbirinden farklı atama sayısı (her çalıştırmada değişebilir)",
        p_farkli_atama: "B referans ataması içinde birbirinden farklı olanların sayısı",
        p_en_kucuk_p: "Ulaşılabilir en küçük p",
        p_tanimsiz: "İstatistiği hesaplanamayan referans ataması sayısı",
        p_ayni_bolunme: "Gözlenen atamayla aynı bölünmeyi veren referans ataması sayısı",
        p_dusen_cekilis: "En az bir tabakası düşen referans ataması sayısı",
        p_sure: "Analiz süresi (saniye; her çalıştırmada değişir)",
        p_denetim_kapsami: "Denetim kapsamı",
        denetim_kapsami: "Denetlenenler: sütunların sırası ve başlıkları, grup sütunu (satır satır, atama yeniden üretilerek), M değeri (bit düzeyinde) ve kimlik sütunu, dengelenen bilgiler ile APA tablosunda gösterilen bilgilerin veri özetleri (Parametreler'deki kayıtla). Öteki sütunların değerleri denetlenmez; bu değerler analizi etkilemez.",
        json_parcasi: excel::json_parcasi,
    },
    hata: AnalizHataMetinleri {
        surum_desteklenmiyor: "Bu dosya, analizin desteklemediği bir Equiset sürümüyle üretilmiş",
        surum_desteklenen: "Analiz, Equiset v0.2.0 ve sonraki sürümlerin sonuç dosyalarıyla çalışır.",
        sayfa_yok: hata::sayfa_yok,
        parametreler_yok: hata::parametreler_yok,
        satir_no_gecersiz: hata::satir_no_gecersiz,
        satir_no_yinelenen: "bu değer başka bir satırda da var",
        satir_no_tam_sayi_degil: "pozitif tam sayı değil",
        yeniden_uretilemedi: "Dosya, kaydedilen tasarımla uyuşmuyor; atama yeniden üretilemiyor",
        grup_taninmiyor: hata::grup_taninmiyor,
        sutunlar_uyusmuyor: hata::sutunlar_uyusmuyor,
        sutun_beklenen: "beklenen",
        sutun_bulunan: "bulunan",
        sutun_yok: "(sütun yok)",
        sonuc_sutunu_en_saga: hata::sonuc_sutunu_en_saga,
        birlesik_hucre: hata::birlesik_hucre,
        birlesik_hucre_kaldir: "Birleştirmeyi kaldırın; her kişinin değeri kendi satırında olsun.",
        grup_farkli: hata::grup_farkli,
        grup_dosyada: "dosyada",
        grup_uretilen: "yeniden üretimde",
        dosya_degismis: "atamadan sonra değiştirilmiş görünüyor. Analiz için Equiset'in yazdığı sonuç dosyasının değiştirilmemiş bir kopyasını kullanın.",
        satir_silmeyin: "Sonucu olmayan kişinin satırını silmeyin; sonuç hücresini boş bırakın.",
        m_tutmadi: "Atamanın M değeri yeniden üretilemedi; dosya, kaydedilen tasarımla uyuşmuyor",
        veri_ozeti_farkli: "Atama dosyasındaki bir sütunun değerleri atamadan sonra değiştirilmiş",
        satir: "Satır",
        satir_kucuk: "satır",
        deger_bosluk: "(yalnızca boşluk)",
        deger_bos_metin: "(formülden boş metin)",
        deger_tarih: "(tarih)",
        sayi_degil: "Sonuç sütununda sayı olmayan değerler var. Eksik sonuç için hücreyi boş bırakın; NA, - ya da metin olarak yazılmış sayı kabul edilmez.",
        iki_degerli_kod: "Evet/hayır sonucu yalnızca 0 ve 1 olabilir; 1, olayın gerçekleştiğini gösterir. Sütunu 0/1 olarak yeniden kodlayın.",
        ikiden_fazla_secenek: "İkiden fazla seçenekli sonuç desteklenmez.",
        ve_kalan: "Listelenmeyen hücre sayısı",
        on_cekim_kabul_yok: "Analiz yapılamıyor: ön çekimde, atamadaki denge eşiğini karşılayan hiçbir referans ataması bulunamadı",
        deneme: "deneme",
        ic_hata: "İç hata",
    },
    okunamadi: AnalizOkunamadiMetinleri {
        deger_metin_degil: okunamadi::deger_metin_degil,
        satir_yok: okunamadi::satir_yok,
        surum: okunamadi::surum,
        ek_sutunlar: "atama_basliklari, Equiset'in eklediği sütunlarla bitmiyor",
        kimlik: okunamadi::kimlik,
        kimlik_sira: okunamadi::kimlik_sira,
    },
    ic: AnalizIcMetinleri {
        daralt_satir_sayisi: "daralt: analiz örneği ve atama raporlarının satır sayısı farklı",
        daralt_eslesmiyor: ic::daralt_eslesmiyor,
        daralt_sayisal_ozet: "daralt: seçenek ya da gösterge satırında sayısal özet",
        bitir_blok_sayisi: ic::bitir_blok_sayisi,
        bitir_blok_sirasi: ic::bitir_blok_sirasi,
        bitir_kayit_sayisi: ic::bitir_kayit_sayisi,
        bitir_on_cekim_yok: "bitir: ön çekim yapılmadı",
        sure_isci_yok: "süre tahmini: işçi sayısı 0",
        sure_gecersiz: ic::sure_gecersiz,
        ornek_maskesi: "analiz örneği maskesinin uzunluğu kişi sayısı değil",
        aday_degil: ic::aday_degil,
        aday_uzunlugu: "aday sütunu uzunluğu",
        parmak_izi: ic::parmak_izi,
        persons_satiri: ic::persons_satiri,
        grup_sayisi: "grup sayısı satır sayısından farklı",
        wwc_aralik: ic::wwc_aralik,
        tabakalar_m_s: "tabakalar: düşmeyen tabaka var ama m_s toplamı 0",
        dagilim_tutarsiz: "dağılım: sınır ve sıklık sayıları tutarsız",
        alfa_yazilamadi: "parametreler: α yazılamadı",
        analiz_json: ic::analiz_json,
    },
};

/// Analiz Excel'i kalıpları.
mod excel {
    pub fn az_kisili_secenek(n: u32) -> String {
        format!("Az kişili seçenekleri korumak için {n} satır gösterilmiyor.")
    }

    pub fn k3d_tabaka(n: u32) -> String {
        format!(
            "Az kişili tabakaları korumak için {n} tabakada sonucu olan kişi sayıları gösterilmiyor."
        )
    }

    pub fn k3e(adlar: &str) -> String {
        format!(
            "Tabakalamada kullanılan bilgiler ({adlar}) bu sayfada yok: analiz her tabakayı kendi içinde karşılaştırıp tabakaları atamadaki paylarıyla ağırlıklandırdığı için bu bilgiler tahminde zaten dengelidir."
        )
    }

    pub fn etki(grup1: &str, grup2: &str) -> String {
        format!("Tahmin edilen etki, τ̂ ({grup1} − {grup2})")
    }

    pub fn oran_farki(grup1: &str, grup2: &str) -> String {
        format!("Oranlar arasındaki fark, τ̂ ({grup1} − {grup2})")
    }

    pub fn aralik(duzey: u32) -> String {
        format!("%{duzey} güven aralığı (alt, üst)")
    }

    pub fn tasarim(n: u32, m: u32, e: u32, r: u32) -> String {
        let nedenler = match (e, r) {
            (e, 0) => format!("{e} kişi eksik bilgi yüzünden"),
            (0, r) => format!("{r} kişi rastgele seçimle"),
            (e, r) => format!("{e} kişi eksik bilgi yüzünden, {r} kişi rastgele seçimle"),
        };
        format!(
            "Listedeki {n} kişiden {m} kişi atandı ({nedenler} dışarıda kaldı). Etki tahmini listenin tamamı için değil, atananlar içindir."
        )
    }

    pub fn atanmayan(n: u32) -> String {
        format!(
            "Atanmamış {n} kişinin sonuç hücresi dolu; bu değerler analize katılmadı. Beklenmiyorsa veri girişini kontrol edin."
        )
    }

    pub fn ayrilma_farki(grup1: &str, grup2: &str) -> String {
        format!("Ayrılma farkı ({grup1} − {grup2})")
    }

    pub fn atanan_grup(grup: &str) -> String {
        format!("Atanan ({grup})")
    }

    pub fn sonuclu_grup(grup: &str) -> String {
        format!("Sonucu olan ({grup})")
    }

    pub fn json_parcasi(i: usize, n: usize) -> String {
        format!("Analiz JSON'u, parça {i}/{n} — parçalar sırayla art arda birleştirilir")
    }
}

/// Analiz iletisi kalıpları.
mod hata {
    pub fn sayfa_yok(sayfa: &str) -> String {
        format!(
            "Bu dosyada “{sayfa}” sayfası bulunamadı. Analiz için Equiset'in yazdığı sonuç dosyasının değiştirilmemiş bir kopyasını kullanın: sonuç sütununu o kopyanın “{sayfa}” sayfasına ekleyin ve dosyayı yeniden seçin."
        )
    }

    pub fn parametreler_yok(adlar: &str) -> String {
        format!(
            "Bu dosyada Equiset'in Parametreler sayfası ({adlar}) bulunamadı. Analiz için Equiset'in yazdığı sonuç dosyasının değiştirilmemiş bir kopyasını kullanın: sonuç sütununu o kopyaya ekleyin ve dosyayı yeniden seçin."
        )
    }

    pub fn satir_no_gecersiz(atama: &str, satir_no: &str) -> String {
        format!(
            "{atama} sayfasındaki “{satir_no}” sütunu değiştirilmiş. Bu sütun her kişinin özgün dosyadaki Excel satır numarasını tutar; her değer birbirinden farklı bir pozitif tam sayı olmalıdır."
        )
    }

    pub fn grup_taninmiyor(grup: &str) -> String {
        format!("{grup} sütununda tanınmayan bir grup adı var")
    }

    pub fn sutunlar_uyusmuyor(atama: &str) -> String {
        format!("{atama} sayfasının sütunları Equiset'in yazdığı sırada değil")
    }

    pub fn sonuc_sutunu_en_saga(satir_no: &str, grup: &str, tabaka: &str, neden: &str) -> String {
        format!(
            "Sonuç sütununu en sağa, Equiset'in eklediği dört sütundan ({satir_no}, {grup}, {tabaka}, {neden}) sonra ekleyin; özgün sütunların yerini ve adını değiştirmeyin."
        )
    }

    pub fn birlesik_hucre(atama: &str) -> String {
        format!("{atama} sayfasında birleştirilmiş hücre var")
    }

    pub fn grup_farkli(grup: &str) -> String {
        format!("{grup} sütunu, yeniden üretilen atamayla aynı değil")
    }
}

/// Parametreler okunamadı ayrıntısı kalıpları.
mod okunamadi {
    pub fn deger_metin_degil(anahtar: &str) -> String {
        format!("{anahtar} değeri metin değil")
    }

    pub fn satir_yok(anahtar: &str) -> String {
        format!("{anahtar} satırı yok")
    }

    pub fn surum(anahtar: &str, surum: &str) -> String {
        format!("{anahtar} okunamadı: {surum}")
    }

    pub fn kimlik(sutun: &str) -> String {
        format!("kimlik sütunu “{sutun}” yok")
    }

    pub fn kimlik_sira(n: u64) -> String {
        format!("kimlik sütunu ({n}. sütun) yok")
    }
}

/// İç hata kalıpları.
mod ic {
    pub fn daralt_eslesmiyor(a: &str, b: &str) -> String {
        format!("daralt: satırlar eşleşmiyor ({a} / {b})")
    }

    pub fn bitir_blok_sayisi(n: usize, beklenen: u32) -> String {
        format!("bitir: {n} blok geldi, {beklenen} beklenirdi")
    }

    pub fn bitir_blok_sirasi(i: usize, blok: u32) -> String {
        format!("bitir: {i}. sırada blok {blok} var")
    }

    pub fn bitir_kayit_sayisi(i: usize, n: usize, beklenen: u32) -> String {
        format!("bitir: blok {i}'de {n} kayıt var, {beklenen} beklenirdi")
    }

    pub fn sure_gecersiz(gecen_sn: f64) -> String {
        format!("süre tahmini: geçen süre geçersiz ({gecen_sn})")
    }

    pub fn aday_degil(sutun: &str) -> String {
        format!("aday olmayan sütun: {sutun}")
    }

    pub fn parmak_izi(e: &str) -> String {
        format!("parmak izi: {e}")
    }

    pub fn persons_satiri(s: u32) -> String {
        format!("persons satırı {s} yok")
    }

    pub fn wwc_aralik(genel: bool, v: f64) -> String {
        let ad = if genel { "genel" } else { "fark" };
        format!("wwc: {ad} değeri 0–100 aralığında değil: {v}")
    }

    pub fn analiz_json(e: &str) -> String {
        format!("analiz JSON'u: {e}")
    }
}
