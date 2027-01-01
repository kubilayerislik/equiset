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
//! Sonuç sütunu Atama sayfasına test içinde eklenir (`altin_analiz.rs`'teki `ornek_kucuk_sonuclu`
//! ile aynı kural, ayrı tohum). Analiz ürün akışıyla koşar (ön çekim, 100 blok, `bitir`;
//! B = 10 000; `altin_analiz.rs` `uret`). Debug'da 10 saniyeyi aşan tam analiz `#[ignore]`'dur
//! ve CI'ın istatistik işinde release'te koşar (altın analiz dosyalarının kuralı, 23 Aralık 2026);
//! iki dosyanın yeniden üretimi (`tasarim_kur`) debug takımında da sınanır.
//!
//! Beklenen değerler, v050'nin birleştirmeden önceki hâlinin (`1fb9a63`; biçim 2 = v0.3.1 kuralı)
//! aynı girdiyle verdiği analiz sonucudur. Sonuç bu değerlerle bit düzeyinde aynıdır; yalnızca
//! araç sürümü (`sonuc.surum`, analiz Excel'inin Parametreler sayfasındaki `arac_surumu` hücresi)
//! dışarıda tutulur: `1fb9a63` 0.3.1-dev, bugünkü çekirdek 0.4.0 yazar. Analiz JSON'unun
//! parçaları sayfa dökümünde yer tutucudur (`altin_analiz.rs`); birleşimleri `sonuc`'tadır.

mod analiz_senaryolar;

use std::io::Cursor;

use analiz_senaryolar::{G, gurultu, istek, sonuc_ekle};
use calamine::{Data, Reader, Xlsx, open_workbook_from_rs};
use equiset_core::analiz::{
    Analiz, BlokSonucu, CalismaOlcumleri, OnCekimOzeti, analiz_dosyasi_oku, analiz_yaz, tasarim_kur,
};
use equiset_core::tohum::tohum_metni;
use rand_chacha::ChaCha20Rng;
use rand_chacha::rand_core::SeedableRng;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const OZEL_DUZEYLER: &[u8] =
    include_bytes!("../../../testdata/surumler/v0.3.1-ozel-duzeyler-sonuc.xlsx");
const NOT_ASSIGNED: &[u8] =
    include_bytes!("../../../testdata/surumler/v0.3.1-not-assigned-sonuc.xlsx");

/// Sabit çalışma ölçümleri (`altin_analiz.rs` ile aynı): 2026-12-21 12:00:00 UTC.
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

/// Analiz Excel'inin bütün sayfaları (`altin_analiz.rs` `sayfalar`); ayrıca Parametreler'deki
/// `arac_surumu` değeri yer tutucuyla.
fn sayfalar(xlsx: &[u8]) -> Value {
    let mut wb: Xlsx<_> = open_workbook_from_rs(Cursor::new(xlsx.to_vec())).unwrap();
    let mut out = serde_json::Map::new();
    for ad in wb.sheet_names() {
        let r = wb.worksheet_range(&ad).unwrap();
        let satirlar: Vec<Vec<String>> = r
            .rows()
            .map(|s| {
                let mut v: Vec<String> = s.iter().map(hucre).collect();
                if ad == "Parametreler" && v.len() > 2 {
                    if v[0] == "s:dosya_sha256" {
                        v[2] = "s:<girdi_sha256>".into();
                    } else if v[0].starts_with("s:analiz_json_") {
                        v[2] = "s:<analiz_json>".into();
                    } else if v[0] == "s:arac_surumu" {
                        v[2] = "s:<arac_surumu>".into();
                    }
                }
                v
            })
            .collect();
        out.insert(ad, json!(satirlar));
    }
    Value::Object(out)
}

/// Sonuç sütunu: dosya sırasıyla 50 + 2·gürültü + 1,5·W; atanmayan ilk iki satırın da değeri var.
fn sonuclu(atama: &[u8], tohum: u64) -> Vec<u8> {
    let mut r = ChaCha20Rng::seed_from_u64(tohum);
    let mut atanmayan = 0u32;
    sonuc_ekle(atama, |_, g, _| {
        let e = 50.0 + 2.0 * gurultu(&mut r);
        match g {
            G::Deney => Some(e + 1.5),
            G::Kontrol => Some(e),
            G::Atanmadi => {
                atanmayan += 1;
                (atanmayan <= 2).then_some(e)
            }
        }
    })
}

/// Ürün akışıyla analiz: (`sonuc` araç sürümü çıkarılmış, sayfa dökümü).
fn analiz(girdi: &[u8]) -> (Value, Value) {
    let mut a = Analiz::kur(girdi, istek()).unwrap_or_else(|e| panic!("{e}"));
    while !a.on_cekim().step(1_000).bitti {}
    let bloklar: Vec<BlokSonucu> = (0..100).map(|i| a.blok(i)).collect();
    let s = a.bitir(bloklar).unwrap_or_else(|e| panic!("{e}"));
    let xlsx = analiz_yaz(&s, &OLCUM).unwrap();
    let mut sonuc = serde_json::to_value(&s).unwrap();
    sonuc["analiz_tohumu"] = Value::String(tohum_metni(s.analiz_tohumu));
    assert_eq!(sonuc["dosya_sha256"], Value::String(sha(girdi)));
    sonuc["dosya_sha256"] = Value::String("<girdi_sha256>".into());
    sonuc.as_object_mut().unwrap().remove("surum");
    (sonuc, sayfalar(&xlsx))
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
    /// `sonuc`'un (araç sürümü çıkarılmış) `serde_json::to_vec`'inin SHA-256'sı.
    sonuc_sha256: &'static str,
    /// Sayfa dökümünün `serde_json::to_vec`'inin SHA-256'sı.
    sayfalar_sha256: &'static str,
}

fn bit(v: &Value) -> u64 {
    v.as_f64()
        .unwrap_or_else(|| panic!("sayı değil: {v}"))
        .to_bits()
}

fn dogrula(fikstur: &[u8], tohum: u64, b: &Beklenen) {
    let d = analiz_dosyasi_oku(fikstur).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        d.parametreler.bicim_surumu, 2,
        "fikstür v0.3.1 biçiminde değil"
    );

    let (s, sayfa) = analiz(&sonuclu(fikstur, tohum));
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
    let etiketler: Vec<&str> = s["tabakalar"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["etiket"].as_str().unwrap())
        .collect();
    assert_eq!(etiketler, b.tabakalar, "tabaka etiketleri");
    assert_eq!(
        s["grup_adlari"],
        json!({"deney": b.grup_adlari.0, "kontrol": b.grup_adlari.1}),
        "grup adları"
    );
    assert_eq!(
        sha(&serde_json::to_vec(&s).unwrap()),
        b.sonuc_sha256,
        "analiz sonucunun öbür alanları 1fb9a63'ünkinden farklı"
    );
    assert_eq!(
        sha(&serde_json::to_vec(&sayfa).unwrap()),
        b.sayfalar_sha256,
        "analiz Excel'inin hücreleri 1fb9a63'ünkinden farklı"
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

/// "Other", "Missing", "TRUE", "FALSE" verideki düz değerler olarak kalır: atama aynı üretilir,
/// tabaka etiketleri "TRUE"/"FALSE" kalır ("DOĞRU"/"YANLIŞ" ile birleşmez).
#[test]
#[ignore = "yavaş (debug'da 10 saniyeden uzun): CI istatistik işinde --ignored ile koşar"]
fn v031_ozel_duzeyler_dosyanin_surumuyle_analiz_edilir() {
    dogrula(
        OZEL_DUZEYLER,
        9_311,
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
            sonuc_sha256: "ba260afd6235c4f01b5916106a5c348fe5800f82463cb8d0ca44098b668bf5be",
            sayfalar_sha256: "46f124e394c9b1981fcff3597725f09774e28de677946486b84ea585517dc86a",
        },
    );
}

/// v0.3.1'in kabul ettiği "Not assigned" grup adı sürüm 2 dosyasında reddedilmez.
#[test]
fn v031_not_assigned_dosyanin_surumuyle_analiz_edilir() {
    dogrula(
        NOT_ASSIGNED,
        9_321,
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
            sonuc_sha256: "c3b8b078a810c1efbc4825eb2621a7cd64993ed83963df0dc30e5762ee6431d8",
            sayfalar_sha256: "70350039325bb035f1b79178ffc40d41e1ca9c93478f2bce2e7fd32c535c9a3a",
        },
    );
}
