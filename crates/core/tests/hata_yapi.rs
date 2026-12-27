//! Yapılı hata (spec §6; plan Görev 4): her kodun arayüze giden alanları ve iki dilde
//! kurulan ayrıntısı. Türkçe ayrıntı v0.3.1'deki metinle aynıdır.

use equiset_core::config::{birlestirmeleri_dogrula, etiketleri_dogrula};
use equiset_core::error::Ayrinti;
use equiset_core::{
    CoreError, Dil, Duzey, GostergeTuru, HATA_KODLARI, HataAlanlari, LevelMerge, sablon_oku,
    tohum_coz,
};

const TURKCE_HARFLER: [char; 12] = ['ç', 'ğ', 'ı', 'ö', 'ş', 'ü', 'Ç', 'Ğ', 'İ', 'Ö', 'Ş', 'Ü'];

fn bos() -> HataAlanlari {
    HataAlanlari::default()
}

fn s(m: &str) -> String {
    m.to_string()
}

/// Her varyant için bir örnek ve beklenen alanlar (error.rs'teki örnek listesiyle aynı sıra).
/// Veriler ASCII'dir: İngilizce ayrıntıda Türkçe harf yalnızca metinden gelebilir.
fn ornekler() -> Vec<(CoreError, HataAlanlari)> {
    let v = vec![
        (CoreError::Okunamadi(s("x")), bos()),
        (CoreError::BosDosya, bos()),
        (CoreError::Yazilamadi(s("x")), bos()),
        (
            CoreError::SayfaYok {
                sayfa: s("Veri2"),
                denenen: vec![],
            },
            HataAlanlari {
                sayfa: Some(s("Veri2")),
                ..bos()
            },
        ),
        (
            CoreError::BaslikSatiriGecersiz {
                satir: 5,
                son_satir: 3,
            },
            HataAlanlari {
                satir: Some(5),
                ..bos()
            },
        ),
        (
            CoreError::SutunYapilandirmasiUyumsuz {
                ayrinti: Ayrinti::ham("x"),
            },
            bos(),
        ),
        (
            CoreError::BirdenFazlaKimlik {
                sutunlar: vec![s("No"), s("Kimlik")],
            },
            HataAlanlari {
                ornekler: vec![s("No"), s("Kimlik")],
                ..bos()
            },
        ),
        (
            CoreError::GrupBuyukluguAsimi {
                n_t: 30,
                n_c: 25,
                n: 50,
            },
            HataAlanlari {
                n_t: Some(30),
                n_c: Some(25),
                n: Some(50),
                ..bos()
            },
        ),
        (
            CoreError::GrupCokKucuk { n_t: 1, n_c: 5 },
            HataAlanlari {
                n_t: Some(1),
                n_c: Some(5),
                ..bos()
            },
        ),
        (
            CoreError::AzamiCekimAsildi {
                cekim: 10,
                r: 2,
                k: 3,
                n: 40,
            },
            HataAlanlari {
                n: Some(40),
                ..bos()
            },
        ),
        (CoreError::KabulYok, bos()),
        (CoreError::GecersizYapilandirma(Ayrinti::ham("x")), bos()),
        (
            CoreError::OndalikAyiriciCeliski {
                sutun: s("Maas; Ek"),
                nokta: vec![s("12.5"), s("1.25")],
                virgul: vec![s("3,5")],
            },
            // Görev 4 gözden geçirmesi M2: nokta ve virgül örnekleri ayrı alanlarda.
            HataAlanlari {
                sutun: Some(s("Maas; Ek")),
                nokta: vec![s("12.5"), s("1.25")],
                virgul: vec![s("3,5")],
                ..bos()
            },
        ),
        (
            CoreError::OndalikAyiriciBelirsiz {
                sutun: s("Maas"),
                ornekler: vec![s("12.500"), s("9.800")],
            },
            HataAlanlari {
                sutun: Some(s("Maas")),
                ornekler: vec![s("12.500"), s("9.800")],
                ..bos()
            },
        ),
        (
            CoreError::DegiskenSayisiCokFazla { k: 201, sinir: 200 },
            bos(),
        ),
        (
            CoreError::MatrisCokBuyuk { n: 50_001, k: 200 },
            HataAlanlari {
                n: Some(50_001),
                ..bos()
            },
        ),
        (
            CoreError::HucreCokUzun {
                satir: 3,
                sutun: 1,
                uzunluk: 32_768,
            },
            HataAlanlari {
                satir: Some(3),
                sutun: Some(s("B")),
                ..bos()
            },
        ),
        (
            CoreError::BicimSurumuYeni {
                surum: 4,
                desteklenen: 3,
            },
            bos(),
        ),
        (CoreError::ParametrelerOkunamadi(Ayrinti::ham("x")), bos()),
        (
            CoreError::ParametrelerBirdenCok {
                sayfalar: vec![s("Veri"), s("Ayarlar")],
            },
            // K3 (proje sahibi, 27 Aralık 2026): ayrı `sayfalar` alanı; `denenen` yalnızca
            // `SAYFA_YOK`'ta.
            HataAlanlari {
                sayfalar: vec![s("Veri"), s("Ayarlar")],
                ..bos()
            },
        ),
        (
            CoreError::SablonSurumuYeni {
                surum: 4,
                desteklenen: 3,
            },
            bos(),
        ),
        (CoreError::SablonOkunamadi(Ayrinti::ham("x")), bos()),
        (
            CoreError::EsikUlasilamaz {
                sutun: s("Yas"),
                gosterge: GostergeTuru::Eksik,
                sinir: 0.345,
                a: 0.024,
                p05_yeter: false,
                diger_sutunlar: vec![s("Burs")],
            },
            HataAlanlari {
                sutun: Some(s("Yas")),
                gosterge: Some(GostergeTuru::Eksik),
                sinir: Some(0.345),
                a: Some(0.024),
                p05_yeter: Some(false),
                diger_sutunlar: vec![s("Burs")],
                ..bos()
            },
        ),
        (CoreError::IcHata(Ayrinti::ham("x")), bos()),
    ];
    let kodlar: Vec<&str> = v.iter().map(|(e, _)| e.kod()).collect();
    assert_eq!(kodlar, HATA_KODLARI, "her kodun bir örneği olmalı");
    v
}

#[test]
fn her_kodun_alanlari() {
    for (e, beklenen) in ornekler() {
        assert_eq!(e.alanlar(), beklenen, "{}", e.kod());
    }
}

#[test]
fn alanlar_json_bicimi() {
    let j = serde_json::to_value(
        CoreError::HucreCokUzun {
            satir: 3,
            sutun: 1,
            uzunluk: 32_768,
        }
        .alanlar(),
    )
    .unwrap();
    assert_eq!(
        j,
        serde_json::json!({
            "satir": 3,
            "sutun": "B",
            "ornekler": [],
            "n_t": null,
            "n_c": null,
            "n": null,
            "sayfa": null,
            "denenen": [],
            "sayfalar": [],
            "ayrinti_anahtari": null,
            "gosterge": null,
            "sinir": null,
            "a": null,
            "p05_yeter": null,
            "diger_sutunlar": [],
            "nokta": [],
            "virgul": [],
        })
    );
}

/// Görev 7b gözden geçirmesi M2: gömülü tohum işareti yalnızca tohum iletisinin biçiminde
/// (iletinin başında) çözülür; elle yazılmış işaretli bir metin "tohum geçersiz" olmaz.
#[test]
fn ham_isaret_yalniz_tohum_iletisinde() {
    let elle = "unknown variant `\u{1}x\u{2}`, expected one of `diger`, `eksik`";
    let a = Ayrinti::ham(elle);
    assert_eq!(a.tr, elle);
    assert_eq!(a.en, elle);
}

/// Görev 7b gözden geçirmesi M3: `Duzey`'in serde "expecting" metni metin kümesinden gelir;
/// Türkçesi v0.3.1'deki metin, İngilizcesinde Türkçe metin kalmaz.
#[test]
fn duzey_beklenen_metni_iki_dilde() {
    let e = serde_json::from_str::<Duzey>("5").unwrap_err();
    let a = Ayrinti::ham(&e);
    assert!(
        a.tr.contains(
            "expected metin ya da {\"ozel\": \"diger\" | \"eksik\" | \"dogru\" | \"yanlis\"}"
        ),
        "{}",
        a.tr
    );
    assert!(!a.en.contains("metin ya da"), "{}", a.en);
    assert!(
        a.en.contains(
            "expected a string or {\"ozel\": \"diger\" | \"eksik\" | \"dogru\" | \"yanlis\"}"
        ),
        "{}",
        a.en
    );
}

/// `PARAMETRELER_BIRDEN_COK` (proje sahibi, 25 Aralık 2026; spec §4.2): ayrıntı sayfaların
/// adlarını iki dilde söyler.
#[test]
fn parametreler_birden_cok_ayrintisi() {
    let e = CoreError::ParametrelerBirdenCok {
        sayfalar: vec![s("Veri"), s("Ayarlar")],
    };
    assert_eq!(e.kod(), "PARAMETRELER_BIRDEN_COK");
    assert_eq!(
        e.ayrinti_dilde(Dil::Tr),
        "birden çok Equiset ayar sayfası: \"Veri\", \"Ayarlar\""
    );
    assert_eq!(
        e.ayrinti_dilde(Dil::En),
        "more than one Equiset settings sheet: \"Veri\", \"Ayarlar\""
    );
}

/// `ESIK_ULASILAMAZ` (spec §5.3): sütun, gösterge, sınır ve a yapı olarak; ayrıntı iki dilde.
#[test]
fn esik_ulasilamaz_ayrintisi() {
    let e = CoreError::EsikUlasilamaz {
        sutun: s("Yas"),
        gosterge: GostergeTuru::Eksik,
        sinir: 0.344632768,
        a: 0.0242986,
        p05_yeter: false,
        diger_sutunlar: vec![],
    };
    assert_eq!(
        e.ayrinti_dilde(Dil::Tr),
        "sütun: Yas; eksik göstergesi; sınır: 0,3446; a: 0,0243"
    );
    assert_eq!(
        e.ayrinti_dilde(Dil::En),
        "column: Yas; missing indicator; bound: 0.3446; a: 0.0243"
    );
    let e = CoreError::EsikUlasilamaz {
        sutun: s("Durum"),
        gosterge: GostergeTuru::Secenek(Duzey::Eksik),
        sinir: 1.0,
        a: 0.0020010,
        p05_yeter: false,
        diger_sutunlar: vec![],
    };
    assert_eq!(
        e.ayrinti_dilde(Dil::Tr),
        "sütun: Durum; seçenek: Eksik; sınır: 1,0000; a: 0,0020"
    );
    // K1 (proje sahibi, 27 Aralık 2026): EN'de "option" yerine "category".
    assert_eq!(
        e.ayrinti_dilde(Dil::En),
        "column: Durum; category: Missing; bound: 1.0000; a: 0.0020"
    );
    let j = serde_json::to_value(e.alanlar()).unwrap();
    assert_eq!(j["sutun"], serde_json::json!("Durum"));
    assert_eq!(
        j["gosterge"],
        serde_json::json!({"secenek": {"ozel": "eksik"}})
    );
    assert_eq!(j["sinir"], serde_json::json!(1.0));
}

/// Türkçe ayrıntı `ayrinti()` ile aynıdır; İngilizce ayrıntıda (ASCII veriyle) Türkçe harf yok.
#[test]
fn ayrinti_iki_dilde() {
    for (e, _) in ornekler() {
        assert_eq!(e.ayrinti_dilde(Dil::Tr), e.ayrinti(), "{}", e.kod());
        let en = e.ayrinti_dilde(Dil::En);
        assert!(
            !en.chars().any(|c| TURKCE_HARFLER.contains(&c)),
            "{}: {en}",
            e.kod()
        );
    }
    let e = CoreError::OndalikAyiriciBelirsiz {
        sutun: s("Maas"),
        ornekler: vec![s("12.500"), s("9.800")],
    };
    assert_eq!(
        e.ayrinti_dilde(Dil::Tr),
        "sütun: Maas; örnekler: 12.500, 9.800"
    );
    assert_eq!(
        e.ayrinti_dilde(Dil::En),
        "column: Maas; examples: 12.500, 9.800"
    );
    let e = CoreError::HucreCokUzun {
        satir: 3,
        sutun: 1,
        uzunluk: 32_768,
    };
    assert_eq!(e.ayrinti_dilde(Dil::En), "row: 3, column: B, length: 32768");
    // Alttaki kütüphanenin iletisi iki dilde aynı kalır.
    let e = CoreError::SablonOkunamadi(Ayrinti::ham("missing field `x`"));
    assert_eq!(e.ayrinti_dilde(Dil::Tr), "missing field `x`");
    assert_eq!(e.ayrinti_dilde(Dil::En), "missing field `x`");
}

/// Doğrulama ayrıntısı metin kümesinden gelir: alan adı `ayrinti_anahtari`'dır, Türkçesi
/// v0.3.1'deki metinle aynıdır.
fn metinden(e: &CoreError, kod: &str, anahtar: &str, tr: &str, en: &str) {
    assert_eq!(e.kod(), kod, "{e:?}");
    assert_eq!(
        e.alanlar().ayrinti_anahtari.as_deref(),
        Some(anahtar),
        "{e:?}"
    );
    assert_eq!(e.ayrinti(), tr);
    assert_eq!(e.ayrinti_dilde(Dil::Tr), tr);
    assert_eq!(e.ayrinti_dilde(Dil::En), en);
}

#[test]
fn yapilandirma_ayrintilari_metin_kumesinden() {
    let e = etiketleri_dogrula(&(s(" "), s("Kontrol"))).unwrap_err();
    metinden(
        &e,
        "GECERSIZ_YAPILANDIRMA",
        "etiket_bos",
        "Grup etiketi boş olamaz",
        "Group label cannot be empty",
    );
    let e = etiketleri_dogrula(&(s("A"), s("A"))).unwrap_err();
    metinden(
        &e,
        "GECERSIZ_YAPILANDIRMA",
        "etiketler_ayni",
        "Grup etiketleri aynı olamaz",
        "Group labels cannot be the same",
    );
    let e = etiketleri_dogrula(&(s("A"), "x".repeat(256))).unwrap_err();
    metinden(
        &e,
        "GECERSIZ_YAPILANDIRMA",
        "etiket_cok_uzun",
        "Kontrol grubu etiketi çok uzun (256 karakter); en çok 255 karakter olabilir",
        "Control group label is too long (256 characters); it can be at most 255 characters",
    );
    let zincir = [
        LevelMerge {
            from: vec!["a".into()],
            to: "b".into(),
        },
        LevelMerge {
            from: vec!["b".into()],
            to: "c".into(),
        },
    ];
    let e = birlestirmeleri_dogrula("Okul", &zincir).unwrap_err();
    metinden(
        &e,
        "GECERSIZ_YAPILANDIRMA",
        "zincirleme_birlestirme",
        "Okul: zincirleme birleştirme; \"b\" hem hedef hem kaynak",
        "Okul: chained merge; \"b\" is both a target and a source",
    );
    let e = tohum_coz("12a").unwrap_err();
    metinden(
        &e,
        "GECERSIZ_YAPILANDIRMA",
        "tohum_gecersiz",
        "tohum geçersiz: 12a",
        "invalid seed: 12a",
    );
}

fn v030_sablonu() -> serde_json::Value {
    let yol = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/surumler/v0.3.0-sablon.json"
    );
    serde_json::from_slice(&std::fs::read(yol).unwrap()).unwrap()
}

#[test]
fn sablon_ayrintilari_metin_kumesinden() {
    // Sürüm 1 şablonunda iki kimlik (io/eski.rs).
    let mut v = v030_sablonu();
    v["sutunlar"][1]["rol"] = "id".into();
    let e = sablon_oku(&serde_json::to_vec(&v).unwrap()).unwrap_err();
    metinden(
        &e,
        "SABLON_OKUNAMADI",
        "sablonda_birden_fazla_kimlik",
        "Şablonda birden fazla kimlik sütunu var: Kimlik, Yaş",
        "The template has more than one ID column: Kimlik, Yaş",
    );
    // Yinelenen başlık (sablon/oku.rs).
    let mut v = v030_sablonu();
    v["sutunlar"][2]["baslik"] = "Yaş".into();
    let e = sablon_oku(&serde_json::to_vec(&v).unwrap()).unwrap_err();
    metinden(
        &e,
        "SABLON_OKUNAMADI",
        "baslik_yinelenmis",
        "başlık yinelenmiş: Yaş",
        "duplicate header: Yaş",
    );
    // Yapılandırma kuralından gelen ayrıntı şablon hatasına çevrilirken anahtarını korur.
    let mut v = v030_sablonu();
    v["grup_etiketleri"] = serde_json::json!(["Deney", "Deney"]);
    let e = sablon_oku(&serde_json::to_vec(&v).unwrap()).unwrap_err();
    metinden(
        &e,
        "SABLON_OKUNAMADI",
        "etiketler_ayni",
        "Grup etiketleri aynı olamaz",
        "Group labels cannot be the same",
    );
    // Sürüm alanı yok.
    let e = sablon_oku(b"{}").unwrap_err();
    metinden(
        &e,
        "SABLON_OKUNAMADI",
        "sablon_surumu_yok",
        "sablon_surumu yok ya da sayı değil",
        "sablon_surumu is missing or not a number",
    );
}

/// Düzey tablosu kurulurken birleştirme denetiminde sütun adı yerine geçen ad her dilin
/// metnidir (Görev 7b; Görev 4 gözden geçirmesi M4).
#[test]
fn duzey_tablosu_birlestirme_adi_iki_dilde() {
    let zincir = [
        LevelMerge {
            from: vec!["a".into()],
            to: "b".into(),
        },
        LevelMerge {
            from: vec!["b".into()],
            to: "c".into(),
        },
    ];
    let anahtarlar: Vec<Option<Duzey>> =
        ["a", "b", "c"].iter().map(|s| Some((*s).into())).collect();
    let e = equiset_core::build_levels(&anahtarlar, &zincir, false).unwrap_err();
    metinden(
        &e,
        "GECERSIZ_YAPILANDIRMA",
        "zincirleme_birlestirme",
        "birleştirme: zincirleme birleştirme; \"b\" hem hedef hem kaynak",
        "merge: chained merge; \"b\" is both a target and a source",
    );
}
