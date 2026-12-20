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

mod ortak;

use calamine::{Data, Reader, Xlsx, open_workbook_from_rs};
use equiset_core::Role::{Categorical, Id, Numeric, Stratum, Unused};
use equiset_core::io::sonuc::{
    SAYFA_APA_EN, SAYFA_APA_TR, SAYFA_ATAMA, SAYFA_DENGE, SAYFA_PARAMETRELER, sonuc_yaz,
};
use equiset_core::{
    AcceptanceProb, Alfa, AllocationConfig, AllocationResult, Allocator, ColumnSpec, Grup,
    MissingMethod, Role, Tur, Uyari, Value as Deger, analyze_sheet, interpret, parse_sheet,
};
use ortak::{kimlik, sutunlar};
use rust_xlsxwriter::{DocProperties, ExcelDateTime, Format, Workbook};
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
const A_KAPALI: &str = include_str!("../../../testdata/altin/1c-kapali_bilgiler.json");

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

/// Rol listesiyle kurulan senaryonun yapılandırması (α = 0,05).
fn yapilandirma(s: &Senaryo) -> AllocationConfig {
    let p = parse_sheet(&s.bayt, s.sayfa, 1).unwrap();
    assert_eq!(p.headers.len(), s.roller.len(), "{}", s.ad);
    AllocationConfig {
        input_name: "altin.xlsx".into(),
        sheet: s.sayfa.into(),
        header_row: 1,
        kimlik_sutunu: kimlik(&s.roller),
        columns: sutunlar(&p.headers, &s.roller),
        n_t: s.n_t,
        n_c: s.n_c,
        group_labels: ("Deney".into(), "Kontrol".into()),
        p_a: s.p_a,
        alfa: Alfa::A05,
        missing: s.eksik,
        seed: s.tohum,
        created_at_unix_ms: 1_700_000_000_000,
    }
}

/// Atamayı sonuna kadar koşturur.
fn ata(ad: &str, bayt: &[u8], c: AllocationConfig) -> AllocationResult {
    let mut a = Allocator::new(bayt, c).unwrap();
    assert!(a.step(u32::MAX).unwrap().accepted, "{ad}");
    a.finish().unwrap()
}

/// Sonucun dökümü ve kapalı bilgilerin adları (`kapali_satirlar`, gösterge satırları hariç).
fn uret(ad: &str, bayt: &[u8], c: AllocationConfig) -> (Value, Vec<String>) {
    let sonuc = ata(ad, bayt, c);
    let mut kapali: Vec<String> = Vec::new();
    for s in &sonuc.kapali_satirlar {
        if !s.degisken.starts_with("Eksik: ") && !kapali.contains(&s.degisken) {
            kapali.push(s.degisken.clone());
        }
    }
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
    (
        json!({ "xlsx_sha256": sha(&xlsx), "sayfalar": Value::Object(sayfalar) }),
        kapali,
    )
}

#[cfg(not(target_family = "wasm"))]
fn yol(ad: &str) -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join(format!("../../testdata/altin/1c-{ad}.json"))
}

/// "APA tablosunda göster" geçiş modu (plan Görev 18, proje sahibi kararı 18 Aralık 2026):
/// `apa_goster` alanı her sütunun Parametreler JSON'una girer. Altı altın dosya pilot sonrası
/// metin değişikliğiyle birlikte tek seferde, proje sahibinin onayıyla yenilenir; o commit'te bu
/// sabit kalkar. O zamana kadar Parametreler sayfası ve `xlsx_sha256` karşılaştırılmaz; Atama,
/// Denge raporu, APA Tablo ve APA Table karşılaştırılmaya devam eder.
const APA_GOSTER_GECIS: bool = true;

/// Kapalı bilgilerin permütasyon akışı geçiş modu (plan Görev 19, proje sahibi kararı 18 Aralık
/// 2026): her kapalı bilgi artık kendi akışından çeker (spec §7.2), bu yüzden kapalı satırların
/// *p* değerleri (ve onlara bağlı Karar) değişebilir. Altın dosyalar pilot sonrası yenilemede,
/// proje sahibinin onayıyla tek seferde yenilenir; o commit'te bu sabit kalkar. O zamana kadar
/// APA Tablo ve APA Table'da yalnızca kapalı bilgilerin değişken satırlarındaki "p" ve "Karar"
/// hücreleri karşılaştırılmaz; geri kalan her hücre (kapalı satırların öteki hücreleri dahil),
/// Atama ve Denge raporu birebir karşılaştırılır. Atlanan ve farklı olan hücreler yazdırılır.
const KAPALI_AKIS_GECIS: bool = true;

/// Geçişte atlanacak hücre konumları: kapalı bilgilerin değişken satırlarında (ilk hücre
/// `<ad>`, `<ad>a`, `<ad>, …` ya da `<ad>a, …`) "p" ve "Karar"/"Decision" sütunları.
fn kapali_p_hucreleri(dokum: &Value, kapali: &[String]) -> Vec<(usize, usize)> {
    let satirlar = dokum.as_array().cloned().unwrap_or_default();
    let metin = |v: &Value| v.as_str().unwrap_or("").to_string();
    let Some(baslik) = satirlar.iter().find_map(|r| {
        let r = r.as_array()?;
        r.iter().any(|h| metin(h) == "s:p").then_some(r.clone())
    }) else {
        return Vec::new();
    };
    let sutunlar: Vec<usize> = baslik
        .iter()
        .enumerate()
        .filter(|(_, h)| {
            let h = metin(h);
            h == "s:p" || h.starts_with("s:Karar") || h.starts_with("s:Decision")
        })
        .map(|(j, _)| j)
        .collect();
    let mut konumlar = Vec::new();
    for (i, r) in satirlar.iter().enumerate() {
        let ilk = r.get(0).map(metin).unwrap_or_default();
        let Some(ilk) = ilk.strip_prefix("s:") else {
            continue;
        };
        let kapali_mi = kapali.iter().any(|ad| {
            [ad.clone(), format!("{ad}a")]
                .iter()
                .any(|on| ilk == on || ilk.starts_with(&format!("{on}, ")))
        });
        if kapali_mi {
            konumlar.extend(sutunlar.iter().map(|&j| (i, j)));
        }
    }
    konumlar
}

fn dogrula(s: &Senaryo, gomulu: &str) {
    dogrula_yapilandirma(s.ad, &s.bayt, yapilandirma(s), gomulu);
}

fn dogrula_yapilandirma(ad: &str, bayt: &[u8], c: AllocationConfig, gomulu: &str) {
    let (yeni, kapali) = uret(ad, bayt, c);
    #[cfg(not(target_family = "wasm"))]
    if std::env::var("EQUISET_ALTIN_GUNCELLE").as_deref() == Ok("1") {
        let eski: Value = std::fs::read_to_string(yol(ad))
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
                ad
            );
        }
        let mut t = serde_json::to_string_pretty(&yeni).unwrap();
        t.push('\n');
        std::fs::write(yol(ad), t).unwrap();
        return;
    }
    let beklenen: Value = serde_json::from_str(gomulu).unwrap();
    assert!(
        beklenen.get("sayfalar").is_some(),
        "{}: altın dosya boş; EQUISET_ALTIN_GUNCELLE=1 ile üretin",
        ad
    );
    for sayfa in [
        SAYFA_ATAMA,
        SAYFA_DENGE,
        SAYFA_PARAMETRELER,
        SAYFA_APA_TR,
        SAYFA_APA_EN,
    ] {
        if APA_GOSTER_GECIS && sayfa == SAYFA_PARAMETRELER {
            continue;
        }
        let mut yeni_sayfa = yeni["sayfalar"][sayfa].clone();
        let mut beklenen_sayfa = beklenen["sayfalar"][sayfa].clone();
        if KAPALI_AKIS_GECIS && (sayfa == SAYFA_APA_TR || sayfa == SAYFA_APA_EN) {
            let konumlar = kapali_p_hucreleri(&yeni_sayfa, &kapali);
            assert_eq!(
                konumlar,
                kapali_p_hucreleri(&beklenen_sayfa, &kapali),
                "{ad}: '{sayfa}' kapalı satırların yeri altından farklı (bu bir hatadır)"
            );
            for (i, j) in konumlar {
                let (y, b) = (&mut yeni_sayfa[i][j], &mut beklenen_sayfa[i][j]);
                if y != b {
                    eprintln!(
                        "{ad}: '{sayfa}' [{i}][{j}] ({}): {b} → {y} (kapalı akış geçişi)",
                        beklenen["sayfalar"][sayfa][i][0]
                    );
                }
                *y = Value::Null;
                *b = Value::Null;
            }
        }
        assert_eq!(
            yeni_sayfa, beklenen_sayfa,
            "{}: '{}' sayfasının anlamsal dökümü altından farklı (bu bir hatadır)",
            ad, sayfa
        );
    }
    if APA_GOSTER_GECIS {
        return;
    }
    assert_eq!(
        yeni["xlsx_sha256"], beklenen["xlsx_sha256"],
        "{}: sayfa dökümleri aynı ama xlsx baytları farklı. Altın xlsx baytları yalnızca \
         bağımlılık yükseltmesinde (rust_xlsxwriter/zip) yenilenir; commit mesajında \
         'altın xlsx baytları yenilendi: <bağımlılık> <eski> → <yeni>' diye belirtin \
         (testdata/altin/README.md). Başka bir nedenle bayt değiştiyse bu bir hatadır.",
        ad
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

// ---------------------------------------------------------------------------------------------
// Altıncı senaryo (Görev 16): kapalı bilgiler ve α = 0,01. Dengelenen yalnızca Yaş ve Cinsiyet;
// Ön test (eksik değerli sayı), Şehir (nadir seçenekli, birleştirmesiz), Burs (tek değer + boş) ve
// Kaygı puanı (gruba bağlı kurulmuş, p < α) kapalı; Kayıt tarihi kullanılamaz. Eksik veri yöntemi
// "dışarıda bırak": kapalı sütundaki boş hücre kimseyi atamadan çıkarmamalı.

const KAPALI: &[u8] = include_bytes!("../../../testdata/altin/kapali-girdi.xlsx");
/// Donmuş girdinin SHA-256'sı (bkz. `cokme-girdi.xlsx` ile aynı kural).
const KAPALI_SHA256: &str = "52ef59eede065b266ac4d1d9093f45f888587ce38e14ddd35d5f28d325cd5ab5";
const KAPALI_SAYFA: &str = "Katılımcılar";
const KAPALI_N: u32 = 40;
const KAPALI_TOHUM: u64 = 20_261_218;
const KAPALI_KAYGI: &str = "Kaygı puanı";

/// Nadir seçenekler: Van, Kars, Muş birer kişi (40 kişide %5'in altı; öneri "Diğer"e birleştirir,
/// kapalı sütunda birleştirme yapılmaz).
fn kapali_sehir(i: u32) -> &'static str {
    match i {
        7 => "Van",
        21 => "Kars",
        33 => "Muş",
        _ if i % 8 == 3 => "Konya",
        _ if i.is_multiple_of(2) => "Ankara",
        _ => "İzmir",
    }
}

/// Kaygı puanı: Deney'de 70–78, Kontrol'de 55–63 (atamadan sonra gruba bağlı kurulur).
fn kapali_kaygi(i: u32, g: Grup) -> f64 {
    let ek = f64::from(i * 5 % 9);
    match g {
        Grup::Deney => 70.0 + ek,
        Grup::Kontrol => 55.0 + ek,
        Grup::Atanmadi => 62.0,
    }
}

/// Girdi çalışma kitabı; `kaygi` yoksa "Kaygı puanı" sütunu yazılmaz.
fn kapali_girdisi(kaygi: Option<&[f64]>) -> Vec<u8> {
    let mut wb = Workbook::new();
    let zaman = ExcelDateTime::from_ymd(2026, 12, 18)
        .unwrap()
        .and_hms(9, 0, 0)
        .unwrap();
    wb.set_properties(&DocProperties::new().set_creation_datetime(&zaman));
    let tarih_bicimi = Format::new().set_num_format("dd.mm.yyyy");
    let ws = wb.add_worksheet();
    ws.set_name(KAPALI_SAYFA).unwrap();
    let mut basliklar = vec![
        "Kimlik",
        "Yaş",
        "Cinsiyet",
        "Ön test",
        "Şehir",
        "Burs",
        "Kayıt tarihi",
    ];
    if kaygi.is_some() {
        basliklar.push(KAPALI_KAYGI);
    }
    for (c, b) in basliklar.iter().enumerate() {
        ws.write_string(0, c as u16, *b).unwrap();
    }
    let ilk_gun = ExcelDateTime::from_ymd(2026, 9, 1)
        .unwrap()
        .and_hms(0, 0, 0)
        .unwrap()
        .to_excel();
    for i in 0..KAPALI_N {
        let r = i + 1;
        ws.write_string(r, 0, format!("K{:02}", i + 1)).unwrap();
        ws.write_number(r, 1, f64::from(18 + i * 7 % 13)).unwrap();
        ws.write_string(r, 2, if i * 3 % 5 < 2 { "Erkek" } else { "Kadın" })
            .unwrap();
        if i % 9 != 4 {
            ws.write_number(r, 3, 40.0 + f64::from(i * 11 % 23) * 1.5)
                .unwrap();
        }
        ws.write_string(r, 4, kapali_sehir(i)).unwrap();
        if i % 5 == 2 {
            ws.write_string(r, 5, "Var").unwrap();
        }
        let gun = ExcelDateTime::from_serial_datetime(ilk_gun + f64::from(i)).unwrap();
        ws.write_datetime_with_format(r, 6, &gun, &tarih_bicimi)
            .unwrap();
        if let Some(s) = kaygi {
            ws.write_number(r, 7, s[i as usize]).unwrap();
        }
    }
    wb.save_to_buffer().unwrap()
}

/// Yapılandırma, arayüzün izlediği yoldan: türler ve kimlik dosyanın önerisinden
/// (`analyze_sheet`), birleştirme yok; yalnızca Yaş ve Cinsiyet dengelenir. α = 0,01.
fn kapali_yapilandirma(bayt: &[u8]) -> AllocationConfig {
    let sema = analyze_sheet(bayt, KAPALI_SAYFA, 1).unwrap();
    let columns = sema
        .columns
        .iter()
        .map(|c| ColumnSpec {
            index: c.index,
            header: c.header.clone(),
            tur: c.tur,
            dengelensin: matches!(c.header.as_str(), "Yaş" | "Cinsiyet"),
            esit_dagit: false,
            merges: vec![],
            ondalik_ayirici: Default::default(),
            apa_goster: true,
        })
        .collect();
    AllocationConfig {
        input_name: "altin.xlsx".into(),
        sheet: KAPALI_SAYFA.into(),
        header_row: 1,
        kimlik_sutunu: sema.kimlik_onerisi,
        columns,
        n_t: 20,
        n_c: 20,
        group_labels: ("Deney".into(), "Kontrol".into()),
        p_a: AcceptanceProb::P05,
        alfa: Alfa::A01,
        missing: MissingMethod::ExcludeRows,
        seed: KAPALI_TOHUM,
        created_at_unix_ms: 1_700_000_000_000,
    }
}

/// Satır sırasıyla gruplar (`kodlama.persons` → satır).
fn satir_gruplari(r: &AllocationResult) -> Vec<Grup> {
    let mut g = vec![Grup::Atanmadi; r.sayfa.rows.len()];
    for (k, &s) in r.kodlama.persons.iter().enumerate() {
        g[s as usize] = r.atama.gruplar[k];
    }
    g
}

#[test]
fn kapali_bilgiler() {
    dogrula_yapilandirma(
        "kapali_bilgiler",
        KAPALI,
        kapali_yapilandirma(KAPALI),
        A_KAPALI,
    );
}

/// Senaryonun kurgusu: önerilen türler, eksik sayıları, nadir seçenek önerisi, α.
#[test]
fn kapali_bilgiler_kurgusu() {
    let sema = analyze_sheet(KAPALI, KAPALI_SAYFA, 1).unwrap();
    let ozet: Vec<(&str, Tur, u32)> = sema
        .columns
        .iter()
        .map(|c| (c.header.as_str(), c.tur, c.missing))
        .collect();
    assert_eq!(
        ozet,
        vec![
            ("Kimlik", Tur::Kullanilamaz, 0),
            ("Yaş", Tur::Sayi, 0),
            ("Cinsiyet", Tur::Secenek, 0),
            ("Ön test", Tur::Sayi, 4),
            ("Şehir", Tur::Secenek, 0),
            ("Burs", Tur::Secenek, 32),
            ("Kayıt tarihi", Tur::Kullanilamaz, 0),
            (KAPALI_KAYGI, Tur::Sayi, 0),
        ]
    );
    assert_eq!(sema.kimlik_onerisi, Some(0));
    // Tek değer + boş (Burs): tür `secenek`, "herkeste aynı" uyarısı yok (Görev 17). Şehir'in
    // nadir seçenek önerisi uyarısı.
    assert_eq!(
        sema.warnings,
        vec![Uyari::NadirDuzey {
            sutun: "Şehir".into(),
            duzeyler: vec!["Van".into(), "Kars".into(), "Muş".into()],
        }]
    );
    let sehir = &sema.columns[4];
    assert_eq!(
        sehir.rare_merge.as_ref().map(|m| m.from.clone()),
        Some(vec![
            "Van".to_string(),
            "Kars".to_string(),
            "Muş".to_string()
        ]),
        "Şehir'de nadir seçenek önerisi olmalı (kapalıyken uygulanmaz)"
    );
    let c = kapali_yapilandirma(KAPALI);
    assert_eq!(c.alfa, Alfa::A01);
    assert!(c.columns.iter().all(|s| s.merges.is_empty()));
    let acik: Vec<&str> = c
        .columns
        .iter()
        .filter(|s| s.dengelensin)
        .map(|s| s.header.as_str())
        .collect();
    assert_eq!(acik, ["Yaş", "Cinsiyet"]);
}

/// Kapalı bilgiler atamayı değiştirmez: (1) "Kaygı puanı" sütunu hiç olmayan dosya ve (2) aynı dosyada
/// bütün kapalı bilgiler `kullanilamaz` yapıldığında Atama sayfası ve denge raporu aynıdır.
/// Kapalı sütunlardaki boş hücreler ("dışarıda bırak" yönteminde) kimseyi atamadan çıkarmaz.
/// Donmuş dosyadaki "Kaygı puanı" değerleri bu atamanın gruplarından kurulmuştur.
#[test]
fn kapali_bilgiler_atamayi_degistirmez() {
    let tam = ata("kapali_bilgiler", KAPALI, kapali_yapilandirma(KAPALI));
    assert_eq!(tam.kodlama.persons.len() as u32, KAPALI_N);
    assert!(tam.atama.gruplar.iter().all(|g| *g != Grup::Atanmadi));
    let tam_xlsx = sonuc_yaz(&tam).unwrap();
    let tam_atama = dokum(&tam_xlsx, SAYFA_ATAMA);
    let tam_denge = dokum(&tam_xlsx, SAYFA_DENGE);

    // Donmuş dosyanın "Kaygı puanı" bu atamanın gruplarına bağlı.
    let gruplar = satir_gruplari(&tam);
    let st = tam
        .sayfa
        .headers
        .iter()
        .position(|h| h == KAPALI_KAYGI)
        .unwrap();
    for (i, satir) in tam.sayfa.rows.iter().enumerate() {
        let Deger::Number { value, .. } = interpret(&satir.cells[st]) else {
            panic!("Kaygı puanı sayı olmalı (satır {i})");
        };
        assert_eq!(value, kapali_kaygi(i as u32, gruplar[i]), "satır {i}");
    }

    // (1) "Kaygı puanı" sütunu olmayan dosya.
    let sutunsuz_bayt = kapali_girdisi(None);
    let sutunsuz = ata(
        "kapali_bilgiler",
        &sutunsuz_bayt,
        kapali_yapilandirma(&sutunsuz_bayt),
    );
    assert_eq!(tam.kodlama.persons, sutunsuz.kodlama.persons);
    assert_eq!(tam.atama.gruplar, sutunsuz.atama.gruplar);
    assert_eq!(tam.atama.cekim, sutunsuz.atama.cekim);
    assert_eq!(tam.atama.m.to_bits(), sutunsuz.atama.m.to_bits());
    let sutunsuz_xlsx = sonuc_yaz(&sutunsuz).unwrap();
    let tam_atama_st_siz: Vec<Vec<String>> = tam_atama
        .iter()
        .map(|s| {
            let mut s = s.clone();
            s.remove(st);
            s
        })
        .collect();
    assert_eq!(tam_atama_st_siz, dokum(&sutunsuz_xlsx, SAYFA_ATAMA));
    assert_eq!(tam_denge, dokum(&sutunsuz_xlsx, SAYFA_DENGE));

    // (2) Aynı dosya, bütün kapalı bilgiler kullanılamaz: Atama sayfası bayt dökümüyle aynı.
    let mut c = kapali_yapilandirma(KAPALI);
    for s in &mut c.columns {
        if !s.dengelensin {
            s.tur = Tur::Kullanilamaz;
        }
    }
    let kapalisiz = ata("kapali_bilgiler", KAPALI, c);
    assert!(kapalisiz.kapali_satirlar.is_empty());
    assert!(!tam.kapali_satirlar.is_empty());
    assert_eq!(tam.atama, kapalisiz.atama);
    assert_eq!(tam.atama.m.to_bits(), kapalisiz.atama.m.to_bits());
    let kapalisiz_xlsx = sonuc_yaz(&kapalisiz).unwrap();
    assert_eq!(
        sha(serde_json::to_string(&tam_atama).unwrap().as_bytes()),
        sha(serde_json::to_string(&dokum(&kapalisiz_xlsx, SAYFA_ATAMA))
            .unwrap()
            .as_bytes())
    );
    assert_eq!(tam_denge, dokum(&kapalisiz_xlsx, SAYFA_DENGE));
}

#[test]
fn kapali_girdisi_donmus() {
    assert_eq!(
        sha(KAPALI),
        KAPALI_SHA256,
        "kapali-girdi.xlsx değişti: girdi sapması. Dosya donmuştur, bağımlılık yükseltmesinde \
         yeniden üretilmez (testdata/altin/README.md)."
    );
}

/// Donmuş girdiyi yazar: önce "Kaygı puanı" olmayan dosyayla atanır, sonra "Kaygı puanı" gruplara bağlı
/// kurulur (kapalı bilgi atamayı etkilemez; `kapali_bilgiler_atamayi_degistirmez`).
/// `cargo test -p equiset-core --test altin -- --ignored kapali_girdisi_uret`.
#[cfg(not(target_family = "wasm"))]
#[test]
#[ignore = "yalnızca donmuş girdiyi bir kez üretmek için"]
fn kapali_girdisi_uret() {
    let sutunsuz_bayt = kapali_girdisi(None);
    let r = ata(
        "kapali_bilgiler",
        &sutunsuz_bayt,
        kapali_yapilandirma(&sutunsuz_bayt),
    );
    let son: Vec<f64> = satir_gruplari(&r)
        .into_iter()
        .enumerate()
        .map(|(i, g)| kapali_kaygi(i as u32, g))
        .collect();
    let yol = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/altin/kapali-girdi.xlsx");
    std::fs::write(yol, kapali_girdisi(Some(&son))).unwrap();
}
