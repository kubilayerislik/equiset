//! Görev 20a: analiz, eski sürüm bir sonuç dosyasının atamasını dosyanın kendi biçim sürümünün
//! (`bicim_surumu`) kuralıyla yeniden üretir (plan, Task 20, "Sürüme bağlı yeniden üretim" ve
//! "Görev 20 kararları", 20a; proje sahibi, 1 Ocak 2027).
//!
//! Fikstürler v0.3.1'in koduyla (v0.3.1 etiketinden derlenen çekirdek) üretilmiş sabit dosyalardır
//! (`testdata/surumler/README.md`):
//! - `v0.3.1-ozel-duzeyler-sonuc.xlsx`: verisinde "Other", "Missing", "TRUE", "FALSE" geçen
//!   dengelenen ve orantılı dağıtılan sütunlar. v0.3.1'de bunlar düz değerdi; sürüm 3'ün kuralıyla
//!   işaretli düzeye katılırlar ve bölünme değişir.
//! - `v0.3.1-not-assigned-sonuc.xlsx`: Deney grubunun adı "Not assigned". v0.3.1 yalnızca
//!   "Atanmadı"yı yasaklıyordu; sürüm 3 bu adı da yasaklar.
//!
//! - `v0.3.1-ornek-kucuk-sonuc.xlsx` ve `v0.3.1-diger-other-sonuc.xlsx` (Görev 20e).
//!
//! Sonuç sütunlu girdiler sabit dosyalardır (`…-sonuclu.xlsx`; Görev 20e, proje sahibi, 1 Ocak
//! 2027, "20e'ye ek" b): sütun testte yazılmaz. Kural: dosya sırasıyla 50 + 2·gürültü + 1,5·W,
//! atanmayan ilk iki satırın da değeri var (tohumlar 9311, 9321, 9301); `diger-other`'da atananların
//! sonucu 0,1 olasılıkla boş ve etki 0,25 (tohum 9341; p ortalarda, proje sahibi, 2 Ocak 2027).
//! Analiz ürün akışıyla koşar (ön çekim, 100 blok, `bitir`; B = 10 000).
//! Debug'da 10 saniyeyi aşan tam analiz `#[ignore]`'dur ve CI'ın istatistik işinde release'te koşar
//! (altın analiz dosyalarının kuralı, 23 Aralık 2026); iki dosyanın yeniden üretimi (`tasarim_kur`)
//! debug takımında da sınanır.
//!
//! Analizin bütün çıktısı altın dosyalardadır (`testdata/altin-analiz/v031_ozel_duzeyler.json`,
//! `v031_not_assigned.json`; `altin_analiz.rs`; proje sahibi, 1 Ocak 2027, "20a altınları"). Bu
//! dosyadaki sabitler, v050'nin birleştirmeden önceki hâlinin (`1fb9a63`; biçim 2 = v0.3.1 kuralı)
//! aynı girdiyle verdiği değerlerdir ve bit düzeyinde karşılaştırılır: altınlar yenilense de
//! p, güven aralığı, etiketler ve grup adları birleştirmeden önceki sonuca bağlı kalır.

mod analiz_senaryolar;

use analiz_senaryolar::{V031_NOT_ASSIGNED_SONUCLU, V031_OZEL_DUZEYLER_SONUCLU, istek};
use equiset_core::SatirTuru;
use equiset_core::analiz::{Analiz, BlokSonucu, analiz_dosyasi_oku, tasarim_kur};
use equiset_core::tohum::tohum_metni;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const OZEL_DUZEYLER: &[u8] =
    include_bytes!("../../../testdata/surumler/v0.3.1-ozel-duzeyler-sonuc.xlsx");
const NOT_ASSIGNED: &[u8] =
    include_bytes!("../../../testdata/surumler/v0.3.1-not-assigned-sonuc.xlsx");
/// v0.3.1'in yazdığı `v0.3.1-ornek-kucuk-sonuc.xlsx`, sonuç sütunuyla (sabit dosya).
const ORNEK_KUCUK_SONUCLU: &[u8] =
    include_bytes!("../../../testdata/surumler/v0.3.1-ornek-kucuk-sonuclu.xlsx");
/// v0.3.1'in yazdığı `v0.3.1-diger-other-sonuc.xlsx`, sonuç sütunuyla (sabit dosya).
const DIGER_OTHER_SONUCLU: &[u8] =
    include_bytes!("../../../testdata/surumler/v0.3.1-diger-other-sonuclu.xlsx");
/// Aynı dosya, etki 1,5 (Görev 20e, A: p en küçük değerde).
const DIGER_OTHER_ETKI15: &[u8] =
    include_bytes!("../../../testdata/surumler/v0.3.1-diger-other-sonuclu-etki15.xlsx");
/// v0.4.0'ın yazdığı `tabakali_60` ataması (`v0.4.0-tabakali-60-sonuc.xlsx`).
const TABAKALI_60_V040: &[u8] =
    include_bytes!("../../../testdata/surumler/v0.4.0-tabakali-60-sonuc.xlsx");
/// Aynı atama, evet/hayır sonucu, Deney'e −0,25 oran farkı (Görev 20e, B).
const EVET_HAYIR_NEGATIF: &[u8] =
    include_bytes!("../../../testdata/surumler/v0.4.0-tabakali-60-sonuclu-evet-hayir-negatif.xlsx");

/// Hızlı analiz (B = 200, `b_ile`); sonucun JSON'u.
fn hizli(girdi: &[u8], ist: equiset_core::analiz::AnalizIstegi) -> Value {
    let mut a = Analiz::kur(girdi, ist).unwrap_or_else(|e| panic!("{e}"));
    while !a.on_cekim().step(1_000).bitti {}
    serde_json::to_value(a.b_ile(200).unwrap_or_else(|e| panic!("{e}"))).unwrap()
}

/// Görev 20e, A (proje sahibi, 2 Ocak 2027): güçlü etkide (1,5) p ulaşılabilir en küçük değerdir,
/// 2(1 + A)/(B + 1); güven aralığı tamamen pozitiftir. Hızlı olsun diye B = 200.
#[test]
fn v031_diger_other_etki15_p_tabanda() {
    let s = hizli(DIGER_OTHER_ETKI15, istek());
    let e = &s["etki"];
    assert_eq!(s["b"], json!(200));
    assert_eq!(e["p"]["p"], s["en_kucuk_p"], "p tabanda değil: {}", e["p"]);
    assert_eq!(s["en_kucuk_p"], json!(2.0 / 201.0));
    assert!(e["tau"].as_f64().unwrap() > 0.0);
    let (alt, ust) = (
        e["aralik"]["Sinirli"]["alt"].as_f64().unwrap(),
        e["aralik"]["Sinirli"]["ust"].as_f64().unwrap(),
    );
    assert!(0.0 < alt && alt < ust && ust.is_finite(), "[{alt}, {ust}]");
    assert_eq!(e["anlamli"], json!(true));
}

/// Görev 20e, B (proje sahibi, 2 Ocak 2027): evet/hayır sonuçta negatif oran farkı. τ̂ < 0; iki
/// yönlü p, p₋'den gelir (p₋ < p₊, p = 2 · p₋); ikili sonuçta güven aralığı yoktur. Hızlı olsun
/// diye B = 200.
#[test]
fn v040_evet_hayir_negatif_fark() {
    let d = analiz_dosyasi_oku(EVET_HAYIR_NEGATIF).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        d.parametreler.bicim_surumu, 3,
        "fikstür v0.4.0 biçiminde değil"
    );
    let s = hizli(
        EVET_HAYIR_NEGATIF,
        equiset_core::analiz::AnalizIstegi {
            tur: equiset_core::analiz::SonucTuru::EvetHayir,
            ..istek()
        },
    );
    let e = &s["etki"];
    assert_eq!(s["fark_turu"], json!("OranFarki"));
    assert!(e["tau"].as_f64().unwrap() < 0.0, "τ̂ = {}", e["tau"]);
    let (arti, eksi, p) = (
        e["p"]["arti"].as_f64().unwrap(),
        e["p"]["eksi"].as_f64().unwrap(),
        e["p"]["p"].as_f64().unwrap(),
    );
    assert!(eksi < arti, "{}", e["p"]);
    assert_eq!(p, 2.0 * eksi);
    assert!(e["aralik"].is_null(), "{}", e["aralik"]);
}

/// Ürün akışıyla analiz; sonucun JSON'u, tohum metin olarak.
fn analiz(girdi: &[u8]) -> Value {
    let mut a = Analiz::kur(girdi, istek()).unwrap_or_else(|e| panic!("{e}"));
    while !a.on_cekim().step(1_000).bitti {}
    let bloklar: Vec<BlokSonucu> = (0..100).map(|i| a.blok(i)).collect();
    let s = a.bitir(bloklar).unwrap_or_else(|e| panic!("{e}"));
    let mut sonuc = serde_json::to_value(&s).unwrap();
    sonuc["analiz_tohumu"] = Value::String(tohum_metni(s.analiz_tohumu));
    sonuc
}

/// `1fb9a63`'ün sonucundan beklenenler.
struct Beklenen {
    p: f64,
    aralik: (f64, f64),
    g: f64,
    tau: f64,
    mc_se: f64,
    en_kucuk_p: f64,
    farkli_atama: u64,
    analiz_tohumu: &'static str,
    parmak_izi: &'static str,
    tabakalar: &'static [&'static str],
    grup_adlari: (&'static str, &'static str),
}

fn bit(v: &Value) -> u64 {
    v.as_f64()
        .unwrap_or_else(|| panic!("sayı değil: {v}"))
        .to_bits()
}

/// `sonuclu`: `fikstur`'ün Atama sayfasına sonuç sütunu eklenmiş sabit dosya.
fn dogrula(fikstur: &[u8], sonuclu: &[u8], b: &Beklenen) {
    let d = analiz_dosyasi_oku(fikstur).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        d.parametreler.bicim_surumu, 2,
        "fikstür v0.3.1 biçiminde değil"
    );
    let ds = analiz_dosyasi_oku(sonuclu).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        ds.parametreler, d.parametreler,
        "sonuç sütunlu dosya başka bir atamanın"
    );

    let s = analiz(sonuclu);
    let e = &s["etki"];
    assert_eq!(bit(&e["p"]["p"]), b.p.to_bits(), "p");
    assert_eq!(
        bit(&e["aralik"]["Sinirli"]["alt"]),
        b.aralik.0.to_bits(),
        "GA alt"
    );
    assert_eq!(
        bit(&e["aralik"]["Sinirli"]["ust"]),
        b.aralik.1.to_bits(),
        "GA üst"
    );
    assert_eq!(bit(&e["gruplar"]["g"]), b.g.to_bits(), "g");
    assert_eq!(bit(&e["tau"]), b.tau.to_bits(), "tau");
    assert_eq!(bit(&e["mc_se"]), b.mc_se.to_bits(), "mc_se");
    assert_eq!(bit(&s["en_kucuk_p"]), b.en_kucuk_p.to_bits(), "en_kucuk_p");
    assert_eq!(s["farkli_atama"], json!(b.farkli_atama), "farkli_atama");
    assert_eq!(s["analiz_tohumu"], json!(b.analiz_tohumu), "analiz_tohumu");
    assert_eq!(s["parmak_izi"], json!(b.parmak_izi), "parmak_izi");
    // Etiket sonuçta yapıdır (Görev 20d); Türkçe metni `1fb9a63`'ün metniyle aynıdır.
    let etiketler: Vec<String> = s["tabakalar"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| {
            serde_json::from_value::<equiset_core::TabakaEtiketi>(t["etiket"].clone())
                .unwrap()
                .goster(equiset_core::Dil::Tr)
        })
        .collect();
    assert_eq!(etiketler, b.tabakalar, "tabaka etiketleri");
    assert_eq!(
        s["grup_adlari"],
        json!({"deney": b.grup_adlari.0, "kontrol": b.grup_adlari.1}),
        "grup adları"
    );
}

/// Yalnızca yeniden üretim (hızlı; debug takımında): tasarım kurulur, M dosyadakiyle bit düzeyinde
/// aynıdır (`tasarim_kur`'un ikinci denetimi).
fn tasarim_kurulur(fikstur: &[u8]) {
    let d = analiz_dosyasi_oku(fikstur).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        d.parametreler.bicim_surumu, 2,
        "fikstür v0.3.1 biçiminde değil"
    );
    let t = tasarim_kur(&d).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(t.sonuc.atama.m.to_bits(), d.parametreler.atama.m.to_bits());
}

#[test]
fn v031_ozel_duzeyler_tasarimi_kurulur() {
    tasarim_kurulur(OZEL_DUZEYLER);
}

#[test]
fn v031_not_assigned_tasarimi_kurulur() {
    tasarim_kurulur(NOT_ASSIGNED);
}

/// Sonuç sütunlu sabit girdiler (Görev 20e) donmuştur; SHA-256'ları `testdata/surumler/README.md`'de.
/// Altın analiz dosyalarına giren yedisinin değeri, altının `girdi_sha256`'sıyla aynıdır (bu
/// dosyalar eskiden testte aynı baytlarla yazılıyordu).
#[test]
fn sonuclu_fiksturler_donmus() {
    use analiz_senaryolar as s;
    for (ad, bayt, beklenen) in [
        (
            "v0.2.0-ornek-kucuk-sonuclu",
            s::ORNEK_KUCUK_V020_SONUCLU,
            "ffb465fa7cc806d6586891c54d52686778da6c2e00dedd20fe212de40eaa753c",
        ),
        (
            "v0.3.0-ornek-kucuk-sonuclu",
            s::ORNEK_KUCUK_V030_SONUCLU,
            "f1c7b8c6cf243c63c6d03727d206a6bc1e2ae521aca15c4a13a9f1dc2283a147",
        ),
        (
            "v0.3.0-ornek-kucuk-sonuclu-kucuk",
            s::ORNEK_KUCUK_V030_KUCUK,
            "3145b3b825ec11b39cd88788fedb6d15cbfec2779a7348c1651363b0e27b89a6",
        ),
        (
            "v0.3.0-ornek-kucuk-sonuclu-tau-tanimsiz",
            s::ORNEK_KUCUK_V030_TAU_TANIMSIZ,
            "b64372287202c2c82c98bf5932b2e3d73fa898e787e722a6e4bf01d684d48d83",
        ),
        (
            "v0.3.0-ornek-kucuk-sonuclu-sdp-sifir",
            s::ORNEK_KUCUK_V030_SDP_SIFIR,
            "622e5d4cabc5370acb86f6d9e0ebf3af27044a892ab303b14afcb562d24151e3",
        ),
        (
            "v0.3.1-ozel-duzeyler-sonuclu",
            V031_OZEL_DUZEYLER_SONUCLU,
            "f712f65bccf7040cac1b53d6317a3a8d6a69f04b2d1350b1d2d84a99b0189b7c",
        ),
        (
            "v0.3.1-not-assigned-sonuclu",
            V031_NOT_ASSIGNED_SONUCLU,
            "8bd6b0816252292904194e04430570a2fda9d39ed39183a4c3d0620211980040",
        ),
        (
            "v0.3.1-ornek-kucuk-sonuclu",
            ORNEK_KUCUK_SONUCLU,
            "77fa02be06c5b4207549d1219ba7e057a608cde7a7759fcd4e7a9682995db5ed",
        ),
        (
            "v0.3.1-diger-other-sonuclu",
            DIGER_OTHER_SONUCLU,
            "1520092f04872d7bfb5332004741bd0eed9db89f9713e5ff45960662508b771a",
        ),
        (
            "v0.3.1-diger-other-sonuclu-etki15",
            DIGER_OTHER_ETKI15,
            "1891906bd44e858b8745c9da077c51cad1cb5791a8239143d8ac1b5618359db9",
        ),
        (
            "v0.4.0-tabakali-60-sonuc",
            TABAKALI_60_V040,
            "de37a23d9daef09dcaecc298241cdce33dfd0df9495967e523a39b9b07dbf24c",
        ),
        (
            "v0.4.0-tabakali-60-sonuclu-evet-hayir-negatif",
            EVET_HAYIR_NEGATIF,
            "4c320191a7f8fdb7058984aa75f504b8f2524a1bf9b6490f80f90844eaa376f0",
        ),
        (
            "v0.4.0-gosterge-sonuclu",
            include_bytes!("../../../testdata/surumler/v0.4.0-gosterge-sonuclu.xlsx"),
            "37a95bd638c15f249c3f4505760dbba6c2b38fe307aab8fa51fe7ad43b16fb10",
        ),
        (
            "v0.4.0-en-gosterge-sonuclu",
            include_bytes!("../../../testdata/surumler/v0.4.0-en-gosterge-sonuclu.xlsx"),
            "8ae74927b068c864ab873aa81708724baf854a6d93fa1762cd35c3359710f05a",
        ),
        (
            "v0.4.0-en-tabakali-60-sonuclu-evet-hayir",
            include_bytes!(
                "../../../testdata/surumler/v0.4.0-en-tabakali-60-sonuclu-evet-hayir.xlsx"
            ),
            "913fcfafa2ee9efff16f62a66f5010e7360d2892d2bc3587befc1f733a48add1",
        ),
    ] {
        let ozet: String = Sha256::digest(bayt)
            .iter()
            .map(|x| format!("{x:02x}"))
            .collect();
        assert_eq!(ozet, beklenen, "{ad}");
    }
}

/// Sonuç sütunlu on altı sabit dosyanın (20e'nin on biri, 20b'nin ikisi, 20d'nin üçü) her birinde okunan Parametreler, kaynak sonuç dosyasınınkiyle
/// aynıdır (Görev 20e kararı 2; proje sahibi, 2 Ocak 2027): sütun eklenirken atama ve yapılandırma
/// değişmedi.
#[test]
fn sonuclu_fiksturlerin_parametreleri_kaynakla_ayni() {
    use analiz_senaryolar as s;
    let v031_ornek_kucuk: &[u8] =
        include_bytes!("../../../testdata/surumler/v0.3.1-ornek-kucuk-sonuc.xlsx");
    let v031_diger_other: &[u8] =
        include_bytes!("../../../testdata/surumler/v0.3.1-diger-other-sonuc.xlsx");
    for (ad, sonuclu, kaynak) in [
        (
            "v0.2.0-ornek-kucuk-sonuclu",
            s::ORNEK_KUCUK_V020_SONUCLU,
            s::ORNEK_KUCUK_V020,
        ),
        (
            "v0.3.0-ornek-kucuk-sonuclu",
            s::ORNEK_KUCUK_V030_SONUCLU,
            s::ORNEK_KUCUK_V030,
        ),
        (
            "v0.3.0-ornek-kucuk-sonuclu-kucuk",
            s::ORNEK_KUCUK_V030_KUCUK,
            s::ORNEK_KUCUK_V030,
        ),
        (
            "v0.3.0-ornek-kucuk-sonuclu-tau-tanimsiz",
            s::ORNEK_KUCUK_V030_TAU_TANIMSIZ,
            s::ORNEK_KUCUK_V030,
        ),
        (
            "v0.3.0-ornek-kucuk-sonuclu-sdp-sifir",
            s::ORNEK_KUCUK_V030_SDP_SIFIR,
            s::ORNEK_KUCUK_V030,
        ),
        (
            "v0.3.1-ozel-duzeyler-sonuclu",
            V031_OZEL_DUZEYLER_SONUCLU,
            OZEL_DUZEYLER,
        ),
        (
            "v0.3.1-not-assigned-sonuclu",
            V031_NOT_ASSIGNED_SONUCLU,
            NOT_ASSIGNED,
        ),
        (
            "v0.3.1-ornek-kucuk-sonuclu",
            ORNEK_KUCUK_SONUCLU,
            v031_ornek_kucuk,
        ),
        (
            "v0.3.1-diger-other-sonuclu",
            DIGER_OTHER_SONUCLU,
            v031_diger_other,
        ),
        (
            "v0.3.1-diger-other-sonuclu-etki15",
            DIGER_OTHER_ETKI15,
            v031_diger_other,
        ),
        (
            "v0.4.0-tabakali-60-sonuclu-evet-hayir-negatif",
            EVET_HAYIR_NEGATIF,
            TABAKALI_60_V040,
        ),
        // Görev 20b'nin iki kopyası da (aynı kural).
        (
            "v0.4.0-tr-grup-group-sonuclu",
            include_bytes!("../../../testdata/surumler/v0.4.0-tr-grup-group-sonuclu.xlsx"),
            include_bytes!("../../../testdata/surumler/v0.4.0-tr-grup-group-sonuc.xlsx"),
        ),
        (
            "v0.4.0-en-grup-group-sonuclu",
            include_bytes!("../../../testdata/surumler/v0.4.0-en-grup-group-sonuclu.xlsx"),
            include_bytes!("../../../testdata/surumler/v0.4.0-en-grup-group-sonuc.xlsx"),
        ),
        // Görev 20d'nin gösterge senaryosu (Türkçe ve İngilizce ikiz).
        (
            "v0.4.0-gosterge-sonuclu",
            include_bytes!("../../../testdata/surumler/v0.4.0-gosterge-sonuclu.xlsx"),
            include_bytes!("../../../testdata/surumler/v0.4.0-gosterge-sonuc.xlsx"),
        ),
        (
            "v0.4.0-en-gosterge-sonuclu",
            include_bytes!("../../../testdata/surumler/v0.4.0-en-gosterge-sonuclu.xlsx"),
            include_bytes!("../../../testdata/surumler/v0.4.0-en-gosterge-sonuc.xlsx"),
        ),
        (
            "v0.4.0-en-tabakali-60-sonuclu-evet-hayir",
            include_bytes!(
                "../../../testdata/surumler/v0.4.0-en-tabakali-60-sonuclu-evet-hayir.xlsx"
            ),
            include_bytes!("../../../testdata/surumler/v0.4.0-en-tabakali-60-sonuc.xlsx"),
        ),
    ] {
        let a = analiz_dosyasi_oku(sonuclu).unwrap_or_else(|e| panic!("{ad}: {e}"));
        let b = analiz_dosyasi_oku(kaynak).unwrap_or_else(|e| panic!("{ad} kaynağı: {e}"));
        assert_eq!(a.parametreler, b.parametreler, "{ad}");
    }
}

/// Görev 20e: v0.3.1'in yazdığı `ornek-kucuk` sonucu (sürüm 2), v0.3.0'ınkiyle (sürüm 1) aynı
/// yapılandırma ve atama. Aynı sonuç sütunu kuralıyla (tohum 9301; sabit dosya) analizi,
/// `v030_ornek_kucuk` altınının analiz sonucuyla dosyanın SHA-256'sı dışında aynıdır.
#[test]
fn v031_ornek_kucuk_v030_ile_ayni_analiz_edilir() {
    let d = analiz_dosyasi_oku(ORNEK_KUCUK_SONUCLU).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        d.parametreler.bicim_surumu, 2,
        "fikstür v0.3.1 biçiminde değil"
    );
    let mut s = analiz(ORNEK_KUCUK_SONUCLU);
    let altin: Value = serde_json::from_str(include_str!(
        "../../../testdata/altin-analiz/v030_ornek_kucuk.json"
    ))
    .unwrap();
    s["dosya_sha256"] = altin["sonuc"]["dosya_sha256"].clone();
    assert_eq!(s, altin["sonuc"]);
}

/// Görev 20e (a) (proje sahibi, 1 Ocak 2027): ayrılmalı analizde denge tablosunda "Other" satırı
/// görünür. v0.3.1'in yazdığı dosya (sürüm 2): `Durum`'da düz metin "Other" (40 kişi) ve
/// "Belki"/"Bilmiyorum"un birleştirildiği "Diğer" (40 kişi); 60/60 atandı. Atama anında her
/// seçenekte her grupta 10'dan çok kişi var (K3a gizlemez); atananların sonucu 0,1 olasılıkla boş.
/// Sürüm 2'de "Other" verideki düz değerdir: "Diğer"e katılmaz, "Diğer" diye yazılmaz (Görev 20a,
/// Minor 8). Denge B'ye bağlı değildir; hızlı olsun diye B = 200 (`b_ile`).
#[test]
fn v031_diger_other_denge_satiri_gorunur() {
    let d = analiz_dosyasi_oku(DIGER_OTHER_SONUCLU).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        d.parametreler.bicim_surumu, 2,
        "fikstür v0.3.1 biçiminde değil"
    );
    let mut a = Analiz::kur(DIGER_OTHER_SONUCLU, istek()).unwrap_or_else(|e| panic!("{e}"));
    while !a.on_cekim().step(1_000).bitti {}
    let s = a.b_ile(200).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(s.analiz_ornegi_dengesi_yok, None, "denge verilmedi");
    let denge = s.analiz_ornegi_dengesi.expect("denge yok");
    assert_eq!(denge.az_kisili_secenek, 0, "K3a satır gizledi");
    assert!(
        denge.n_deney + denge.n_kontrol + 5 <= 120,
        "ayrılma 5'ten az: {} + {}",
        denge.n_deney,
        denge.n_kontrol
    );
    // Seçenekler yapıdır (Görev 20d): düz metin "Other" bir değerdir, birleştirilmiş "Diğer"
    // işaretli düzeydir; Türkçe adları "Other" ve "Diğer".
    let durum: Vec<(Option<equiset_core::Duzey>, SatirTuru)> = denge
        .satirlar
        .iter()
        .filter(|r| r.degisken == "Durum")
        .map(|r| (r.duzey.clone(), r.tur))
        .collect();
    let deger = |s: &str| Some(equiset_core::Duzey::Deger(s.into()));
    assert_eq!(
        durum,
        [
            (deger("Evet"), SatirTuru::Duzey),
            (deger("Hayır"), SatirTuru::Duzey),
            (deger("Other"), SatirTuru::Duzey),
            (Some(equiset_core::Duzey::Diger), SatirTuru::Duzey),
        ],
        "Durum satırları"
    );
    let adlar: Vec<String> = durum
        .iter()
        .map(|(d, _)| {
            d.as_ref()
                .unwrap()
                .goster(equiset_core::Dil::Tr)
                .into_owned()
        })
        .collect();
    assert_eq!(adlar, ["Evet", "Hayır", "Other", "Diğer"]);
    for r in denge.satirlar.iter().filter(|r| r.degisken == "Durum") {
        assert!(
            r.smd.is_some() && r.smd_atama.is_some(),
            "{:?}: SMD yok",
            r.duzey
        );
    }
}

/// "Other", "Missing", "TRUE", "FALSE" verideki düz değerler olarak kalır: atama aynı üretilir,
/// tabaka etiketleri "TRUE"/"FALSE" kalır ("DOĞRU"/"YANLIŞ" ile birleşmez).
#[test]
#[ignore = "yavaş (debug'da 10 saniyeden uzun): CI istatistik işinde --ignored ile koşar"]
fn v031_ozel_duzeyler_dosyanin_surumuyle_analiz_edilir() {
    dogrula(
        OZEL_DUZEYLER,
        V031_OZEL_DUZEYLER_SONUCLU,
        &Beklenen {
            p: 0.11178882111788821,
            aralik: (-0.23522952329518637, 2.1052667139779397),
            g: 0.5239008449315652,
            tau: 0.9562084356208395,
            mc_se: 0.00459435416254395,
            en_kucuk_p: 0.00019998000199980003,
            farkli_atama: 10_000,
            analiz_tohumu: "1526495466365951832",
            parmak_izi: "3e2a6b69b04438de15d575de1548b49d5372fd2c5f6d4104feb053e22b147b20",
            tabakalar: &["DOĞRU", "YANLIŞ", "TRUE", "FALSE", "Eksik"],
            grup_adlari: ("Deney", "Kontrol"),
        },
    );
}

/// v0.3.1'in kabul ettiği "Not assigned" grup adı sürüm 2 dosyasında reddedilmez.
#[test]
fn v031_not_assigned_dosyanin_surumuyle_analiz_edilir() {
    dogrula(
        NOT_ASSIGNED,
        V031_NOT_ASSIGNED_SONUCLU,
        &Beklenen {
            p: 0.037196280371962806,
            aralik: (0.1197163772808139, 3.5060300690705963),
            g: 0.932327826720842,
            tau: 1.8399791108380725,
            mc_se: 0.0027020177177512353,
            en_kucuk_p: 0.0005999400059994001,
            farkli_atama: 7_500,
            analiz_tohumu: "17443390952395400492",
            parmak_izi: "0ef228c48790f8a6d4fbf6ffa888ae1188e5e6e3e66d78e8162b7b3ce12c66ec",
            tabakalar: &["Tüm katılımcılar"],
            grup_adlari: ("Not assigned", "Kontrol"),
        },
    );
}
