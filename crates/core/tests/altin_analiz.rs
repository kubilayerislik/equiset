//! Analiz Excel'inin altın dosyaları (Görev 11; proje sahibi, 23 Aralık 2026, "Altın analiz
//! dosyaları"). Sentetik veri; ürün akışı (ön çekim, 100 blok, `bitir`; B = 10 000) ve sabit çalışma
//! ölçümleri.
//!
//! Her senaryo `testdata/altin-analiz/<ad>.json` ile karşılaştırılır:
//! - **anlamsal:** `sonuc` (`AnalizSonucu`'nun JSON'u, tohum metin olarak) ve `sayfalar` (altı
//!   sayfanın hücre dökümü, `tur:deger`; biçim `tests/altin.rs`'teki gibi);
//! - **bayt düzeyi:** `girdi_sha256` (analiz edilen dosyanın baytları) ve `xlsx_sha256` (analiz
//!   Excel'inin baytları).
//!
//! Eski sürümlerin sonuç dosyalarına dayanan senaryoların girdisi sonuç sütunlu sabit dosyadır
//! (`testdata/surumler/`, Görev 20e). "v0.4.0 girdisi" senaryolarının girdi dosyaları testte
//! rust_xlsxwriter ile kurulur; baytları bağımlılık yükseltmesinde değişebilir.
//! Bu yüzden anlamsal dökümde girdinin SHA-256'sı (`dosya_sha256`; Parametreler'in `dosya_sha256`
//! satırı ve analiz JSON'u) `<girdi_sha256>` ile değiştirilir; değerin kendisi bayt düzeyindedir.
//! Analiz JSON'unun parçaları (`analiz_json_<i>`) sayfa dökümünde `<analiz_json>` olarak durur;
//! birleşimleri `sonuc`'tadır.
//!
//! Yenileme kuralı `testdata/altin/README.md`'deki gibidir (bkz. `testdata/altin-analiz/README.md`).
//! Yerelde `EQUISET_ALTIN_GUNCELLE=1` yazar; anlamsal döküm değişmişse ayrıca
//! `EQUISET_ALTIN_ANLAMSAL=1` gerekir. Debug'da 10 saniyeyi aşan senaryolar `#[ignore]`'dur ve
//! CI'ın istatistik işinde release'te koşar (proje sahibi, 23 Aralık 2026).

mod analiz_senaryolar;

use std::io::Cursor;

use analiz_senaryolar::{istek, kitap_oku, kitap_yaz};
use calamine::{Data, Reader, Xlsx, open_workbook_from_rs};
use equiset_core::Dil;
use equiset_core::analiz::{
    Analiz, AnalizIstegi, BlokSonucu, CalismaOlcumleri, OnCekimOzeti, analiz_yaz,
};
use equiset_core::tohum::tohum_metni;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

/// Sabit çalışma ölçümleri (`analiz_yaz` testleriyle aynı): 2026-12-21 12:00:00 UTC.
const OLCUM: CalismaOlcumleri = CalismaOlcumleri {
    zaman_unix_ms: 1_797_854_400_000,
    sure_sn: 1.5,
    on_cekim: OnCekimOzeti {
        deneme: 1_000,
        kabul: 100,
        kabul_orani: 0.1,
        farkli_atama: 97,
    },
};

const GIRDI: &str = "<girdi_sha256>";
const PARCA: &str = "<analiz_json>";

fn sha(b: &[u8]) -> String {
    Sha256::digest(b)
        .iter()
        .map(|x| format!("{x:02x}"))
        .collect()
}

fn hucre(d: &Data) -> String {
    match d {
        Data::Empty => "e:".into(),
        Data::String(s) => format!("s:{s}"),
        Data::Float(f) => format!("f:{f}"),
        Data::Int(i) => format!("i:{i}"),
        Data::Bool(b) => format!("b:{b}"),
        Data::DateTime(t) => format!("d:{}", t.as_f64()),
        Data::DateTimeIso(s) => format!("t:{s}"),
        Data::DurationIso(s) => format!("u:{s}"),
        Data::Error(e) => format!("x:{e:?}"),
    }
}

/// Bütün sayfaların dökümü, sırasıyla. Parametreler'de `dosya_sha256` değeri ve JSON parçaları
/// yer tutucuyla.
fn sayfalar(xlsx: &[u8]) -> Value {
    let mut wb: Xlsx<_> = open_workbook_from_rs(Cursor::new(xlsx.to_vec())).unwrap();
    let mut out = serde_json::Map::new();
    for ad in wb.sheet_names() {
        let r = wb.worksheet_range(&ad).unwrap();
        let satirlar: Vec<Vec<String>> = r
            .rows()
            .map(|s| {
                let mut v: Vec<String> = s.iter().map(hucre).collect();
                if (ad == "Parametreler" || ad == "Parameters") && v.len() > 2 {
                    if v[0] == "s:dosya_sha256" {
                        v[2] = format!("s:{GIRDI}");
                    } else if v[0].starts_with("s:analiz_json_") {
                        v[2] = format!("s:{PARCA}");
                    }
                }
                v
            })
            .collect();
        out.insert(ad, json!(satirlar));
    }
    Value::Object(out)
}

/// Ürün akışıyla analiz; altın kaydı.
fn uret(girdi: &[u8], ist: AnalizIstegi, dil: Dil) -> Value {
    let mut a = Analiz::kur(girdi, ist).unwrap_or_else(|e| panic!("{e}"));
    while !a.on_cekim().step(1_000).bitti {}
    let bloklar: Vec<BlokSonucu> = (0..100).map(|i| a.blok(i)).collect();
    let s = a.bitir(bloklar).unwrap_or_else(|e| panic!("{e}"));
    let xlsx = analiz_yaz(&s, &OLCUM, dil).unwrap();
    let mut sonuc = serde_json::to_value(&s).unwrap();
    sonuc["analiz_tohumu"] = Value::String(tohum_metni(s.analiz_tohumu));
    assert_eq!(sonuc["dosya_sha256"], Value::String(sha(girdi)));
    sonuc["dosya_sha256"] = Value::String(GIRDI.into());
    json!({
        "girdi_sha256": sha(girdi),
        "xlsx_sha256": sha(&xlsx),
        "sonuc": sonuc,
        "sayfalar": sayfalar(&xlsx),
    })
}

#[cfg(not(target_family = "wasm"))]
fn yol(ad: &str) -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/altin-analiz")
        .join(format!("{ad}.json"))
}

fn anlamsal(v: &Value) -> (Value, Value) {
    (v["sonuc"].clone(), v["sayfalar"].clone())
}

fn dogrula(ad: &str, girdi: &[u8], ist: AnalizIstegi, dil: Dil, gomulu: &str) {
    let yeni = uret(girdi, ist, dil);
    #[cfg(not(target_family = "wasm"))]
    if std::env::var("EQUISET_ALTIN_GUNCELLE").as_deref() == Ok("1") {
        let eski: Value = std::fs::read_to_string(yol(ad))
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or(Value::Null);
        if eski.get("sayfalar").is_some()
            && anlamsal(&eski) != anlamsal(&yeni)
            && std::env::var("EQUISET_ALTIN_ANLAMSAL").as_deref() != Ok("1")
        {
            panic!(
                "{ad}: anlamsal altın değişti; güncelleme reddedildi. Bilinçli değişiklikse \
                 EQUISET_ALTIN_ANLAMSAL=1 de verin (testdata/altin-analiz/README.md)."
            );
        }
        let mut t = serde_json::to_string_pretty(&yeni).unwrap();
        t.push('\n');
        std::fs::write(yol(ad), t).unwrap();
        return;
    }
    let beklenen: Value = serde_json::from_str(gomulu).unwrap_or(Value::Null);
    assert!(
        beklenen.get("sayfalar").is_some(),
        "{ad}: altın dosya boş; EQUISET_ALTIN_GUNCELLE=1 ile üretin"
    );
    assert_eq!(
        beklenen["sonuc"], yeni["sonuc"],
        "{ad}: analiz sonucu altından farklı"
    );
    let (b, y) = (&beklenen["sayfalar"], &yeni["sayfalar"]);
    assert_eq!(
        b.as_object().map(|o| o.keys().cloned().collect::<Vec<_>>()),
        y.as_object().map(|o| o.keys().cloned().collect::<Vec<_>>()),
        "{ad}: sayfa adları ya da sırası altından farklı"
    );
    for (sayfa, bs) in b.as_object().unwrap() {
        assert_eq!(bs, &y[sayfa], "{ad}: '{sayfa}' sayfası altından farklı");
    }
    assert_eq!(
        beklenen["girdi_sha256"], yeni["girdi_sha256"],
        "{ad}: girdi baytları değişti (anlamsal altın aynı). Yalnızca rust_xlsxwriter/zip gibi bir \
         bağımlılık yükseltmesinde bilinçli olarak yenilenir (testdata/altin/README.md)"
    );
    assert_eq!(
        beklenen["xlsx_sha256"], yeni["xlsx_sha256"],
        "{ad}: analiz xlsx baytları değişti (anlamsal altın aynı). Yalnızca rust_xlsxwriter/zip \
         gibi bir bağımlılık yükseltmesinde bilinçli olarak yenilenir (testdata/altin/README.md)"
    );
}

// ---------------------------------------------------------------------------------------------
// Senaryolar.

// Girdiler (Görev 20e; proje sahibi, 1 Ocak 2027, "20e'ye ek"): eski sürümlerin sonuç dosyalarına
// dayanan yedi senaryonun girdisi sonuç sütunlu sabit dosyadır (`testdata/surumler/`; testte
// yazılmaz). Altı "v0.4.0 girdisi" senaryosunun (`tabakali`, `bos_tabaka`, `evet_hayir`,
// `grup_adli`, `cokmus_tabakali`, `tasarim_eksik_rastgele`) girdisi testte bugünkü yazıcıyla kurulur.
//
// v030_ornek_kucuk ve v020_ornek_kucuk: ornek-kucuk sonuç dosyasına (25 satır; 10/10, 5 atanmadı)
// sonuç sütunu; dosya sırasıyla 50 + 2·gürültü + 1,5·W (tohum 9301). Atanmayan ilk iki satırın da
// değeri var (`ATANMAYAN_…`; altın analiz dosyaları kararı, madde 1). v031_* aynı kural, tohum 9311
// ve 9321.

fn v030() -> Vec<u8> {
    analiz_senaryolar::ORNEK_KUCUK_V030_SONUCLU.to_vec()
}

fn tumu_senaryo(ad: &str) -> (Vec<u8>, AnalizIstegi) {
    let s = analiz_senaryolar::tumu()
        .into_iter()
        .find(|s| s.ad == ad)
        .unwrap_or_else(|| panic!("{ad} yok"));
    (s.xlsx, s.istek)
}

/// `altin!(ad, (girdi, istek))`: `testdata/altin-analiz/<ad>.json` ile karşılaştıran test; analiz
/// Excel'i Türkçe arayüzde yazılır. `altin!(ad, (girdi, istek), dil)`: verilen arayüz dilinde.
macro_rules! altin {
    ($(#[$m:meta])* $ad:ident, $girdi_istek:expr) => {
        altin!($(#[$m])* $ad, $girdi_istek, Dil::Tr);
    };
    ($(#[$m:meta])* $ad:ident, $girdi_istek:expr, $dil:expr) => {
        #[test]
        $(#[$m])*
        fn $ad() {
            let (girdi, ist): (Vec<u8>, AnalizIstegi) = $girdi_istek;
            dogrula(
                stringify!($ad),
                &girdi,
                ist,
                $dil,
                include_str!(concat!("../../../testdata/altin-analiz/", stringify!($ad), ".json")),
            );
        }
    };
}

altin!(v030_ornek_kucuk, (v030(), istek()));
altin!(
    v020_ornek_kucuk,
    (
        analiz_senaryolar::ORNEK_KUCUK_V020_SONUCLU.to_vec(),
        istek()
    )
);
// Kurucular ortak senaryo modülündedir; `analiz_yaz.rs` aynılarını kullanır (proje sahibi, 24 Aralık
// 2026).
altin!(tau_tanimsiz, (analiz_senaryolar::tau_tanimsiz(), istek()));
altin!(sdp_sifir, (analiz_senaryolar::sdp_sifir(), istek()));
altin!(
    tasarim_eksik_rastgele,
    (
        analiz_senaryolar::tasarim_dosyasi(4, 15, 15, 9_123),
        istek()
    )
);
altin!(kucuk, tumu_senaryo("kucuk"));
altin!(tabakali, tumu_senaryo("tabakali"));
altin!(
    #[ignore = "yavaş (debug'da 10 saniyeden uzun): CI istatistik işinde --ignored ile koşar"]
    bos_tabaka,
    tumu_senaryo("bos_tabaka")
);
altin!(evet_hayir, tumu_senaryo("evet_hayir"));
altin!(grup_adli, (analiz_senaryolar::grup_adli(), istek()));
altin!(
    #[ignore = "yavaş (debug'da 10 saniyeden uzun): CI istatistik işinde --ignored ile koşar"]
    cokmus_tabakali,
    (analiz_senaryolar::cokmus_tabakali(), istek())
);
// Görev 20a (proje sahibi, 1 Ocak 2027, "20a altınları"): v0.3.1'in koduyla üretilmiş sabit sonuç
// dosyaları (`testdata/surumler/README.md`), dosyanın kendi biçim sürümüyle yeniden üretilir.
// Anlamsal değerler v050'nin birleştirmeden önceki hâlinin (`1fb9a63`) çıktısıyla aynıdır; yalnızca
// araç sürümü farklıdır.
altin!(
    #[ignore = "yavaş (debug'da 10 saniyeden uzun): CI istatistik işinde --ignored ile koşar"]
    v031_ozel_duzeyler,
    (
        analiz_senaryolar::V031_OZEL_DUZEYLER_SONUCLU.to_vec(),
        istek()
    )
);
altin!(
    v031_not_assigned,
    (
        analiz_senaryolar::V031_NOT_ASSIGNED_SONUCLU.to_vec(),
        istek()
    )
);
// Görev 20e (a) (proje sahibi, 1–2 Ocak 2027): v0.3.1'in yazdığı dosya, ayrılmalı; analiz örneğinde
// denge sayfasında düz metin "Other" ve birleştirilmiş "Diğer" ayrı satırlar. Etki 0,25 (p ortalarda).
altin!(
    #[ignore = "yavaş (debug'da 10 saniyeden uzun): CI istatistik işinde --ignored ile koşar"]
    v031_diger_other,
    (
        analiz_senaryolar::V031_DIGER_OTHER_SONUCLU.to_vec(),
        istek()
    )
);
// Görev 20e, A ve B (proje sahibi, 2 Ocak 2027): p en küçük değerde (aynı dosya, etki 1,5) ve
// evet/hayır sonuçta negatif oran farkı (v0.4.0'ın yazdığı `tabakali_60` ataması, Deney'e −0,25).
altin!(
    #[ignore = "yavaş (debug'da 10 saniyeden uzun): CI istatistik işinde --ignored ile koşar"]
    v031_diger_other_etki15,
    (
        include_bytes!("../../../testdata/surumler/v0.3.1-diger-other-sonuclu-etki15.xlsx")
            .to_vec(),
        istek()
    )
);
altin!(
    v040_evet_hayir_negatif,
    (
        include_bytes!(
            "../../../testdata/surumler/v0.4.0-tabakali-60-sonuclu-evet-hayir-negatif.xlsx"
        )
        .to_vec(),
        equiset_core::analiz::AnalizIstegi {
            tur: equiset_core::analiz::SonucTuru::EvetHayir,
            ..istek()
        }
    )
);

// Görev 20d (proje sahibi, 2 Ocak 2027): eksik göstergesi satırı ("Eksik: Yaş" / "Missing: Age";
// K7) ve İngilizce ikizi, İngilizce analiz çıktısını sabitleyen ilk altın. Girdiler v0.4.0
// etiketinin yazdığı atama dosyalarıdır (`testdata/surumler/README.md`); iki ikizin sayı alanları
// bit düzeyinde aynıdır, yalnızca adlar farklıdır.
altin!(
    v040_gosterge,
    (
        include_bytes!("../../../testdata/surumler/v0.4.0-gosterge-sonuclu.xlsx").to_vec(),
        istek()
    )
);
altin!(
    v040_gosterge_en,
    (
        include_bytes!("../../../testdata/surumler/v0.4.0-en-gosterge-sonuclu.xlsx").to_vec(),
        AnalizIstegi {
            sutun: "Post test".into(),
            ..istek()
        }
    ),
    Dil::En
);

// Görev 20d (proje sahibi, 2 Ocak 2027): `evet_hayir`'in İngilizce ikizi. Girdi `tabakali-600`'ün
// İngilizcesinin v0.4.0 etiketinin çekirdeğiyle yazılan ataması ve aynı evet/hayır kuralı
// (`testdata/surumler/README.md`); sayı alanları `evet_hayir` ile bit düzeyinde aynıdır.
altin!(
    evet_hayir_en,
    (
        include_bytes!("../../../testdata/surumler/v0.4.0-en-tabakali-60-sonuclu-evet-hayir.xlsx")
            .to_vec(),
        AnalizIstegi {
            sutun: "Post test".into(),
            tur: equiset_core::analiz::SonucTuru::EvetHayir,
            ..istek()
        }
    ),
    Dil::En
);

/// Review Focus 2: Atama sayfası başka bir sütuna göre (Kimlik, azalan) sıralanmış kopya,
/// v030_ornek_kucuk'un anlamsal altın değerlerini verir (ayrı dosya yok).
#[test]
fn siralanmis_atama() {
    // Yenilemede v030_ornek_kucuk'un gömülü altını eski olabilir; karşılaştırma denetim koşusundadır.
    #[cfg(not(target_family = "wasm"))]
    if std::env::var("EQUISET_ALTIN_GUNCELLE").as_deref() == Ok("1") {
        return;
    }
    let mut kitap = kitap_oku(&v030());
    let izgara = &mut kitap.iter_mut().find(|(a, _)| a == "Atama").unwrap().1;
    let baslik = izgara.remove(0);
    izgara.sort_by(|a, b| hucre(&b[0]).cmp(&hucre(&a[0])));
    izgara.insert(0, baslik);
    let siralanmis = kitap_yaz(&kitap);
    let yeni = uret(&siralanmis, istek(), Dil::Tr);
    let beklenen: Value = serde_json::from_str(include_str!(
        "../../../testdata/altin-analiz/v030_ornek_kucuk.json"
    ))
    .unwrap_or(Value::Null);
    assert!(
        beklenen.get("sayfalar").is_some(),
        "v030_ornek_kucuk altın dosyası boş"
    );
    assert_eq!(anlamsal(&beklenen), anlamsal(&yeni));
}
