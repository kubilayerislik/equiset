//! Sonuç xlsx altın dosyaları: yerel = wasm32 bayt eşitliği (sentetik veri).
//!
//! Her senaryo `testdata/altin/1c-<ad>.json` ile karşılaştırılır:
//! `{ "xlsx_sha256": <xlsx baytlarının SHA-256'sı>, "sayfalar": { ... } }`.
//! `sayfalar`: "Atama" için sayfa dökümünün SHA-256'sı, "Denge raporu", "Parametreler",
//! "APA Tablo" ve "APA Table" için satır satır hücre dizgeleri.
//!
//! Hücre dökümü (calamine ile okunur, her hücre `tur:deger`):
//! `e:` boş, `s:<metin>` metin, `f:<sayı>` kayan (Rust en kısa gidiş-dönüş biçimi),
//! `i:<tamsayı>`, `b:true|false`, `d:<seri>` tarih-saat (Excel seri sayısı),
//! `t:<metin>` ISO tarih-saat, `u:<metin>` ISO süre, `x:<hata>` hücre hatası.
//! Satırlar sayfanın kullanılan alanındaki her satırdır (boş hücreler dahil).
//!
//! Yenileme kuralı için `testdata/altin/README.md`. Yerelde `EQUISET_ALTIN_GUNCELLE=1`
//! yazar; anlamsal döküm değişmişse ayrıca `EQUISET_ALTIN_ANLAMSAL=1` gerekir.

use calamine::{Data, Reader, Xlsx, open_workbook_from_rs};
use equiset_core::Role::{Categorical, Id, Numeric, Stratum, Unused};
use equiset_core::io::sonuc::{
    SAYFA_APA_EN, SAYFA_APA_TR, SAYFA_ATAMA, SAYFA_DENGE, SAYFA_PARAMETRELER, sonuc_yaz,
};
use equiset_core::{
    AcceptanceProb, AllocationConfig, Allocator, ColumnSpec, MissingMethod, OndalikAyirici, Role,
    parse_sheet,
};
use rust_xlsxwriter::{DocProperties, ExcelDateTime, Workbook};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use std::io::Cursor;

const TABAKALI: &[u8] = include_bytes!("../../../testdata/tabakali-600.xlsx");
const KUCUK: &[u8] = include_bytes!("../../../testdata/ornek-kucuk.xlsx");
const EKSIK: &[u8] = include_bytes!("../../../testdata/eksik-veri.xlsx");

const A_KUCUK: &str = include_str!("../../../testdata/altin/1c-ornek_kucuk.json");
const A_ORT: &str = include_str!("../../../testdata/altin/1c-eksik_veri_ortalama.json");
const A_DIS: &str = include_str!("../../../testdata/altin/1c-eksik_veri_disarida.json");
const A_TAB: &str = include_str!("../../../testdata/altin/1c-tabakali_600.json");
const A_COKME: &str = include_str!("../../../testdata/altin/1c-cokme.json");

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn sha(b: &[u8]) -> String {
    hex(&Sha256::digest(b))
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

fn dokum(xlsx: &[u8], sayfa: &str) -> Vec<Vec<String>> {
    let mut wb: Xlsx<_> = open_workbook_from_rs(Cursor::new(xlsx.to_vec())).unwrap();
    let r = wb.worksheet_range(sayfa).unwrap();
    r.rows().map(|s| s.iter().map(hucre).collect()).collect()
}

const COKME: &[u8] = include_bytes!("../../../testdata/altin/cokme-girdi.xlsx");
/// Donmuş girdinin SHA-256'sı; sapma bağımlılık değil girdi sapmasıdır.
const COKME_SHA256: &str = "fc10ca4b6b170257574327cc15bd002ae9f5f291eec96c481189e4e3d4fb3f8c";

/// A(29)/B(1) girdisini kurar (B küçük, tabaka çöker). Yalnızca `cokme-girdi.xlsx`'i
/// bir kez üretmek içindir; bağımlılık yükseltmesinde yeniden üretilmez
/// (testdata/altin/README.md).
#[cfg(not(target_family = "wasm"))]
fn cokme_girdisi() -> Vec<u8> {
    let mut wb = Workbook::new();
    // Oluşturma zamanı sabitlenmezse girdi baytları (ve girdi_sha256) her çalıştırmada değişir.
    let zaman = ExcelDateTime::from_ymd(2023, 11, 14)
        .unwrap()
        .and_hms(22, 13, 20)
        .unwrap();
    wb.set_properties(&DocProperties::new().set_creation_datetime(&zaman));
    let ws = wb.add_worksheet();
    ws.set_name("Sheet1").unwrap();
    for (c, b) in ["Kimlik", "Skor", "Grup"].iter().enumerate() {
        ws.write_string(0, c as u16, *b).unwrap();
    }
    for i in 0..30u32 {
        let r = i + 1;
        ws.write_string(r, 0, format!("K{i}")).unwrap();
        let skor = if i < 29 {
            f64::from(i * 7 % 11) * 1.5 + 1.0
        } else {
            7.0
        };
        ws.write_number(r, 1, skor).unwrap();
        ws.write_string(r, 2, if i < 29 { "A" } else { "B" })
            .unwrap();
    }
    wb.save_to_buffer().unwrap()
}

struct Senaryo {
    ad: &'static str,
    bayt: Vec<u8>,
    sayfa: &'static str,
    roller: Vec<Role>,
    n_t: u32,
    n_c: u32,
    p_a: AcceptanceProb,
    eksik: MissingMethod,
    tohum: u64,
}

fn uret(s: &Senaryo) -> Value {
    let p = parse_sheet(&s.bayt, s.sayfa, 1).unwrap();
    assert_eq!(p.headers.len(), s.roller.len(), "{}", s.ad);
    let c = AllocationConfig {
        input_name: "altin.xlsx".into(),
        sheet: s.sayfa.into(),
        header_row: 1,
        columns: p
            .headers
            .iter()
            .zip(&s.roller)
            .enumerate()
            .map(|(i, (h, r))| ColumnSpec {
                index: i as u32,
                header: h.clone(),
                role: *r,
                merges: vec![],
                ondalik_ayirici: OndalikAyirici::Otomatik,
            })
            .collect(),
        n_t: s.n_t,
        n_c: s.n_c,
        group_labels: ("Deney".into(), "Kontrol".into()),
        p_a: s.p_a,
        missing: s.eksik,
        seed: s.tohum,
        created_at_unix_ms: 1_700_000_000_000,
    };
    let mut a = Allocator::new(&s.bayt, c).unwrap();
    assert!(a.step(u32::MAX).unwrap().accepted, "{}", s.ad);
    let sonuc = a.finish().unwrap();
    let xlsx = sonuc_yaz(&sonuc).unwrap();
    let atama = dokum(&xlsx, SAYFA_ATAMA);
    let mut sayfalar = Map::new();
    sayfalar.insert(
        SAYFA_ATAMA.into(),
        json!(sha(serde_json::to_string(&atama).unwrap().as_bytes())),
    );
    sayfalar.insert(SAYFA_DENGE.into(), json!(dokum(&xlsx, SAYFA_DENGE)));
    sayfalar.insert(
        SAYFA_PARAMETRELER.into(),
        json!(dokum(&xlsx, SAYFA_PARAMETRELER)),
    );
    sayfalar.insert(SAYFA_APA_TR.into(), json!(dokum(&xlsx, SAYFA_APA_TR)));
    sayfalar.insert(SAYFA_APA_EN.into(), json!(dokum(&xlsx, SAYFA_APA_EN)));
    json!({ "xlsx_sha256": sha(&xlsx), "sayfalar": Value::Object(sayfalar) })
}

#[cfg(not(target_family = "wasm"))]
fn yol(ad: &str) -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join(format!("../../testdata/altin/1c-{ad}.json"))
}

/// v0.3.1 geçiş modu (plan `docs/superpowers/plans/2026-12-16-v031-tur-dengelensin-alfa.md`):
/// sürüm (0.3.1-dev), Parametreler biçimi ve APA sayfaları değişirken altın dosyalar tek seferde,
/// proje sahibinin onayıyla Görev 11'de yenilenir. O zamana kadar yalnızca Atama ve Denge raporu
/// dökümleri denetlenir (atama değişmemeli); Görev 11'de `false` yapılır.
const V031_GECIS: bool = true;

fn dogrula(s: &Senaryo, gomulu: &str) {
    let yeni = uret(s);
    #[cfg(not(target_family = "wasm"))]
    if std::env::var("EQUISET_ALTIN_GUNCELLE").as_deref() == Ok("1") {
        let eski: Value = std::fs::read_to_string(yol(s.ad))
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or(Value::Null);
        let yeni_dosya = eski.get("sayfalar").is_none();
        if !yeni_dosya
            && eski["sayfalar"] != yeni["sayfalar"]
            && std::env::var("EQUISET_ALTIN_ANLAMSAL").as_deref() != Ok("1")
        {
            panic!(
                "{}: anlamsal altın (sayfa dökümleri) değişti; bu bir hatadır ve güncelleme \
                 reddedildi. Bilinçli değişiklikse EQUISET_ALTIN_ANLAMSAL=1 de verin \
                 (testdata/altin/README.md).",
                s.ad
            );
        }
        let mut t = serde_json::to_string_pretty(&yeni).unwrap();
        t.push('\n');
        std::fs::write(yol(s.ad), t).unwrap();
        return;
    }
    let beklenen: Value = serde_json::from_str(gomulu).unwrap();
    assert!(
        beklenen.get("sayfalar").is_some(),
        "{}: altın dosya boş; EQUISET_ALTIN_GUNCELLE=1 ile üretin",
        s.ad
    );
    let sayfalar: &[&str] = if V031_GECIS {
        &[SAYFA_ATAMA, SAYFA_DENGE]
    } else {
        &[
            SAYFA_ATAMA,
            SAYFA_DENGE,
            SAYFA_PARAMETRELER,
            SAYFA_APA_TR,
            SAYFA_APA_EN,
        ]
    };
    for &sayfa in sayfalar {
        assert_eq!(
            yeni["sayfalar"][sayfa], beklenen["sayfalar"][sayfa],
            "{}: '{}' sayfasının anlamsal dökümü altından farklı (bu bir hatadır)",
            s.ad, sayfa
        );
    }
    if V031_GECIS {
        return;
    }
    assert_eq!(
        yeni["xlsx_sha256"], beklenen["xlsx_sha256"],
        "{}: sayfa dökümleri aynı ama xlsx baytları farklı. Altın xlsx baytları yalnızca \
         bağımlılık yükseltmesinde (rust_xlsxwriter/zip) yenilenir; commit mesajında \
         'altın xlsx baytları yenilendi: <bağımlılık> <eski> → <yeni>' diye belirtin \
         (testdata/altin/README.md). Başka bir nedenle bayt değiştiyse bu bir hatadır.",
        s.ad
    );
}

#[test]
fn ornek_kucuk() {
    dogrula(
        &Senaryo {
            ad: "ornek_kucuk",
            bayt: KUCUK.to_vec(),
            sayfa: "Katılımcılar",
            roller: vec![Id, Numeric, Categorical, Unused, Unused, Unused],
            n_t: 10,
            n_c: 10,
            p_a: AcceptanceProb::P05,
            eksik: MissingMethod::MeanIndicator,
            tohum: 1,
        },
        A_KUCUK,
    );
}

fn eksik_senaryo(ad: &'static str, eksik: MissingMethod) -> Senaryo {
    Senaryo {
        ad,
        bayt: EKSIK.to_vec(),
        sayfa: "Sheet1",
        roller: vec![Id, Numeric, Numeric, Categorical, Unused, Unused, Unused],
        n_t: 8,
        n_c: 8,
        p_a: AcceptanceProb::P01,
        eksik,
        tohum: 7,
    }
}

#[test]
fn eksik_veri_ortalama() {
    dogrula(
        &eksik_senaryo("eksik_veri_ortalama", MissingMethod::MeanIndicator),
        A_ORT,
    );
}

#[test]
fn eksik_veri_disarida() {
    dogrula(
        &eksik_senaryo("eksik_veri_disarida", MissingMethod::ExcludeRows),
        A_DIS,
    );
}

#[test]
fn tabakali_600() {
    dogrula(
        &Senaryo {
            ad: "tabakali_600",
            bayt: TABAKALI.to_vec(),
            sayfa: "Sheet1",
            roller: vec![
                Id, Numeric, Numeric, Numeric, Unused, Unused, Stratum, Unused,
            ],
            n_t: 50,
            n_c: 50,
            p_a: AcceptanceProb::P01,
            eksik: MissingMethod::MeanIndicator,
            tohum: 20_261_211,
        },
        A_TAB,
    );
}

#[test]
fn cokme() {
    dogrula(
        &Senaryo {
            ad: "cokme",
            bayt: COKME.to_vec(),
            sayfa: "Sheet1",
            roller: vec![Id, Numeric, Stratum],
            n_t: 5,
            n_c: 5,
            p_a: AcceptanceProb::P05,
            eksik: MissingMethod::MeanIndicator,
            tohum: 3,
        },
        A_COKME,
    );
}

#[test]
fn cokme_girdisi_donmus() {
    assert_eq!(
        sha(COKME),
        COKME_SHA256,
        "cokme-girdi.xlsx değişti: girdi sapması. Dosya donmuştur, bağımlılık yükseltmesinde \
         yeniden üretilmez (testdata/altin/README.md)."
    );
}

/// Donmuş girdiyi yazar: `cargo test -p equiset-core --test altin -- --ignored cokme_girdisi_uret`.
#[cfg(not(target_family = "wasm"))]
#[test]
#[ignore = "yalnızca donmuş girdiyi bir kez üretmek için"]
fn cokme_girdisi_uret() {
    let yol = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/altin/cokme-girdi.xlsx");
    std::fs::write(yol, cokme_girdisi()).unwrap();
}
