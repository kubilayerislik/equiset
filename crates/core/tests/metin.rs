//! Metin düzeni (spec §2.1, §2.3): iki dilde aynı yapı, boş metin yok, İngilizcede Türkçe harf yok.

use equiset_core::metin::{Dil, EN, Metinler, TR, alanlar};
use std::path::PathBuf;

/// K6 (proje sahibi, 27 Aralık 2026): varsayılan grup adları çekirdekte ve arayüzde aynı. Arayüzün
/// metin kümesi (web/src/metin/{tr,en}.ts) okunur; testlerdeki harfî çift sabitlerinin yerine bu
/// tek denetim geçer.
#[test]
fn varsayilan_grup_adlari_arayuzle_ayni() {
    for (dosya, m) in [("tr.ts", &TR), ("en.ts", &EN)] {
        let yol = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../web/src/metin")
            .join(dosya);
        let ts = std::fs::read_to_string(yol).unwrap();
        for (alan, ad) in [
            ("varsayilanDeney", m.grup.varsayilan_deney),
            ("varsayilanKontrol", m.grup.varsayilan_kontrol),
        ] {
            assert!(
                ts.contains(&format!("{alan}: '{ad}',")),
                "{dosya}: {alan} = {ad}"
            );
        }
    }
}

/// K7 (proje sahibi, 27 Aralık 2026): yayımla donan İngilizce adlar. Görünen ad tanınan addır;
/// bu adlar sonraki sürümlerde değişmez (sürüm 3 dosyalarının yeniden üretimi ve v0.5.0
/// analizinin okuması bunlara dayanır).
#[test]
fn donmus_adlar_degismedi() {
    let d = &EN.deger;
    assert_eq!(
        [d.eksik, d.diger, d.dogru, d.yanlis],
        ["Missing", "Other", "TRUE", "FALSE"]
    );
    assert_eq!(
        [
            d.atanmadi,
            d.eksik_veri,
            d.secilmedi,
            d.tum_katilimcilar,
            d.az_kisili
        ],
        [
            "Not assigned",
            "Missing data",
            "Left out at random",
            "All participants",
            "Small categories"
        ]
    );
    assert_eq!((d.az_kisili_arti)("X"), "Small categories + X");
    assert_eq!((d.gosterge)("Age"), "Missing: Age");
    let x = &EN.excel;
    assert_eq!(
        [x.satir_no, x.grup, x.tabaka, x.neden],
        ["Row number", "Group", "Stratum", "Reason not assigned"]
    );
    assert_eq!((x.atama_eki)("Group", 1), "Group (assignment)");
    assert_eq!((x.atama_eki)("Group", 2), "Group (assignment 2)");
    // Türkçe ek v0.3.1'dekiyle aynı.
    assert_eq!((TR.excel.atama_eki)("Grup", 1), "Grup (atama)");
    assert_eq!((TR.excel.atama_eki)("Grup", 3), "Grup (atama 3)");
}

const TURKCE_HARFLER: [char; 12] = ['ç', 'ğ', 'ı', 'ö', 'ş', 'ü', 'Ç', 'Ğ', 'İ', 'Ö', 'Ş', 'Ü'];

#[test]
fn iki_dil_bos_degil() {
    for (dil, m) in [("TR", &TR), ("EN", &EN)] {
        let a = alanlar(m);
        assert!(!a.is_empty(), "{dil}: alan yok");
        for (ad, metin) in &a {
            assert!(!metin.trim().is_empty(), "{dil}.{ad} boş");
        }
    }
}

#[test]
fn iki_dilde_ayni_alanlar() {
    let tr: Vec<_> = alanlar(&TR).into_iter().map(|(ad, _)| ad).collect();
    let en: Vec<_> = alanlar(&EN).into_iter().map(|(ad, _)| ad).collect();
    assert_eq!(tr, en);
    let mut tekil = tr.clone();
    tekil.sort_unstable();
    tekil.dedup();
    assert_eq!(tekil.len(), tr.len(), "yinelenen alan adı: {tr:?}");
}

#[test]
fn en_turkce_harf_yok() {
    for (ad, metin) in alanlar(&EN) {
        assert!(
            !metin.chars().any(|c| TURKCE_HARFLER.contains(&c)),
            "EN.{ad} Türkçe harf içeriyor: {metin}"
        );
    }
}

#[test]
fn dil_metinleri_secer() {
    let _: &'static Metinler = Dil::En.metinler();
    assert_eq!(alanlar(Dil::Tr.metinler()), alanlar(&TR));
    assert_eq!(alanlar(Dil::En.metinler()), alanlar(&EN));
    assert_eq!(Dil::default(), Dil::Tr);
}

#[test]
fn dil_serde_bicimi() {
    assert_eq!(serde_json::to_string(&Dil::Tr).unwrap(), "\"tr\"");
    assert_eq!(serde_json::to_string(&Dil::En).unwrap(), "\"en\"");
    assert_eq!(serde_json::from_str::<Dil>("\"tr\"").unwrap(), Dil::Tr);
    assert_eq!(serde_json::from_str::<Dil>("\"en\"").unwrap(), Dil::En);
    assert!(serde_json::from_str::<Dil>("\"TR\"").is_err());
    assert!(serde_json::from_str::<Dil>("\"de\"").is_err());
}

/// APA metinleri taşınırken değişmedi (v0.3.1 kesin metinleri, metin tablosunun "Kararlar" bölümü).
#[test]
fn apa_metinleri_tasinirken_degismedi() {
    let (t, e) = (&TR.apa, &EN.apa);
    assert_eq!(t.karar_baslik, "Karar");
    assert_eq!(e.karar_baslik, "Decision");
    assert_eq!(t.karar_anlamli, "Fark anlamlı");
    assert_eq!(t.karar_anlamsiz, "Fark anlamlı değil");
    assert_eq!(e.karar_anlamli, "Significant");
    assert_eq!(e.karar_anlamsiz, "Not significant");
    assert_eq!(t.sayi_satiri, ", Ort. (SS)");
    assert_eq!(e.sayi_satiri, ", *M* (*SD*)");
    assert_eq!(
        t.not_eksik,
        "Özetler, ilgili bilgisi olan katılımcılarla hesaplanmıştır."
    );
    assert_eq!(
        e.not_eksik,
        "Summaries were computed from participants with available data."
    );
    assert_eq!(
        t.dipnot_kapali,
        "Bu değişkenler dengelemede kullanılmamıştır."
    );
    assert_eq!(
        e.dipnot_kapali,
        "These variables were not used for balancing."
    );
    assert_eq!(
        t.not_p,
        "Gruplar yeniden rastgeleleme ile oluşturulduğu için *p* değerleri betimleyicidir; dengeyi SMD gösterir. Dengelenen değişkenlerde *p* değerleri yükselme eğilimindedir; dengelemede kullanılmayan değişkenlerde ise gerçek bir fark olmasa da testlerin yaklaşık *α* oranında anlamlı çıkması beklenir."
    );
    assert_eq!(
        e.not_p,
        "Because groups were formed by rerandomization, *p* values are descriptive; balance is shown by the SMD. For balanced variables, *p* values tend to be high; for variables not used for balancing, about *α* of the tests are expected to be significant even when there is no true difference."
    );
}
