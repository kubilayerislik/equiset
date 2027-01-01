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

mod altin_senaryolari;

use altin_senaryolari::{
    AltinSenaryo, COKME, KAPALI, KAPALI_SAYFA, ata, dilde, kapali_yapilandirma,
};
use calamine::{Data, Reader, Xlsx, open_workbook_from_rs};
use equiset_core::io::sayfa::{SayfaGorevi, parametreler_sayfasi, sayfa_bul};
use equiset_core::io::sonuc::sonuc_yaz;
use equiset_core::{
    Alfa, AllocationConfig, AllocationResult, Dil, Grup, Tur, Uyari, Value as Deger, analyze_sheet,
    interpret, parametreler_oku,
};
use rust_xlsxwriter::{DocProperties, ExcelDateTime, Format, Workbook};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use std::io::Cursor;

/// Altın dökümdeki sayfalar, sırasıyla; anahtar dosyanın dilindeki varsayılan sayfa adıdır.
const GOREVLER: [SayfaGorevi; 5] = [
    SayfaGorevi::Atama,
    SayfaGorevi::Denge,
    SayfaGorevi::Parametreler,
    SayfaGorevi::ApaTr,
    SayfaGorevi::ApaEn,
];

const A_KUCUK: &str = include_str!("../../../testdata/altin/1c-ornek_kucuk.json");
const A_ORT: &str = include_str!("../../../testdata/altin/1c-eksik_veri_ortalama.json");
const A_DIS: &str = include_str!("../../../testdata/altin/1c-eksik_veri_disarida.json");
const A_TAB: &str = include_str!("../../../testdata/altin/1c-tabakali_600.json");
const A_COKME: &str = include_str!("../../../testdata/altin/1c-cokme.json");
const A_KAPALI: &str = include_str!("../../../testdata/altin/1c-kapali_bilgiler.json");

// İngilizce altınlar (plan Görev 13): aynı senaryolar İngilizce arayüzde (`config.dil` İngilizce,
// varsayılan grup adları "Treatment"/"Control"). Sayfa anahtarları İngilizce sayfa adlarıdır.
const EN_KUCUK: &str = include_str!("../../../testdata/altin/en-ornek_kucuk.json");
const EN_ORT: &str = include_str!("../../../testdata/altin/en-eksik_veri_ortalama.json");
const EN_DIS: &str = include_str!("../../../testdata/altin/en-eksik_veri_disarida.json");
const EN_TAB: &str = include_str!("../../../testdata/altin/en-tabakali_600.json");
const EN_COKME: &str = include_str!("../../../testdata/altin/en-cokme.json");
const EN_KAPALI: &str = include_str!("../../../testdata/altin/en-kapali_bilgiler.json");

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

/// Görevin sayfasının dökümü; sayfa ürünün bulma işleviyle bulunur (spec §4.2).
fn dokum(xlsx: &[u8], gorev: SayfaGorevi) -> Vec<Vec<String>> {
    let mut wb: Xlsx<_> = open_workbook_from_rs(Cursor::new(xlsx.to_vec())).unwrap();
    let ad = sayfa_bul(&wb, gorev, None).unwrap();
    let r = wb.worksheet_range(&ad).unwrap();
    r.rows().map(|s| s.iter().map(hucre).collect()).collect()
}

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

/// Sonuç dosyasının altın dökümü. Sayfa anahtarları dosyanın dilindeki varsayılan sayfa adlarıdır
/// (Türkçe altınlarda "Atama", "Denge raporu", …; İngilizcelerde "Assignment", "Balance report", …).
fn uret(ad: &str, bayt: &[u8], c: AllocationConfig) -> Value {
    let dil = c.dil;
    let sonuc = ata(ad, bayt, c);
    let xlsx = sonuc_yaz(&sonuc).unwrap();
    // Görev 9: birden çok uyan Parametreler sayfası reddi altın dosyaları etkilemez;
    // varsayılan adlı sayfa bulunur ve makine JSON'u okunur.
    let mut wb: Xlsx<_> = open_workbook_from_rs(Cursor::new(xlsx.clone())).unwrap();
    assert_eq!(
        parametreler_sayfasi(&mut wb).unwrap(),
        SayfaGorevi::Parametreler.varsayilan_ad(dil),
        "{ad}"
    );
    assert_eq!(parametreler_oku(&xlsx).unwrap().config.dil, dil, "{ad}");
    let mut sayfalar = Map::new();
    for g in GOREVLER {
        let d = dokum(&xlsx, g);
        let deger = if g == SayfaGorevi::Atama {
            json!(sha(serde_json::to_string(&d).unwrap().as_bytes()))
        } else {
            json!(d)
        };
        sayfalar.insert(g.varsayilan_ad(dil).into(), deger);
    }
    json!({ "xlsx_sha256": sha(&xlsx), "sayfalar": Value::Object(sayfalar) })
}

/// Altın dosyanın adı (uzantısız): Türkçe `1c-<ad>`, İngilizce `en-<ad>`.
fn dosya_adi(ad: &str, dil: Dil) -> String {
    match dil {
        Dil::Tr => format!("1c-{ad}"),
        Dil::En => format!("en-{ad}"),
    }
}

#[cfg(not(target_family = "wasm"))]
fn yol(dosya: &str) -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join(format!("../../testdata/altin/{dosya}.json"))
}

/// Senaryoyu verilen arayüz dilinde koşturup altınla karşılaştırır (İngilizcede grup adları
/// varsayılan çiftse İngilizce çifte döner; `altin_senaryolari::dilde`).
fn dogrula(s: AltinSenaryo, dil: Dil, gomulu: &str) {
    dogrula_yapilandirma(s.ad, s.bayt, dilde(&s.config, dil), gomulu);
}

fn dogrula_yapilandirma(ad: &str, bayt: &[u8], c: AllocationConfig, gomulu: &str) {
    let dil = c.dil;
    let dosya = dosya_adi(ad, dil);
    let ad = dosya.as_str();
    let yeni = uret(ad, bayt, c);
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
    for sayfa in GOREVLER.map(|g| g.varsayilan_ad(dil)) {
        assert_eq!(
            yeni["sayfalar"][sayfa], beklenen["sayfalar"][sayfa],
            "{}: '{}' sayfasının anlamsal dökümü altından farklı (bu bir hatadır)",
            ad, sayfa
        );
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
    dogrula(altin_senaryolari::ornek_kucuk(), Dil::Tr, A_KUCUK);
}

#[test]
fn eksik_veri_ortalama() {
    dogrula(altin_senaryolari::eksik_veri_ortalama(), Dil::Tr, A_ORT);
}

#[test]
fn eksik_veri_disarida() {
    dogrula(altin_senaryolari::eksik_veri_disarida(), Dil::Tr, A_DIS);
}

#[test]
fn tabakali_600() {
    dogrula(altin_senaryolari::tabakali_600(), Dil::Tr, A_TAB);
}

#[test]
fn cokme() {
    dogrula(altin_senaryolari::cokme(), Dil::Tr, A_COKME);
}

#[test]
fn en_ornek_kucuk() {
    dogrula(altin_senaryolari::ornek_kucuk(), Dil::En, EN_KUCUK);
}

#[test]
fn en_eksik_veri_ortalama() {
    dogrula(altin_senaryolari::eksik_veri_ortalama(), Dil::En, EN_ORT);
}

#[test]
fn en_eksik_veri_disarida() {
    dogrula(altin_senaryolari::eksik_veri_disarida(), Dil::En, EN_DIS);
}

#[test]
fn en_tabakali_600() {
    dogrula(altin_senaryolari::tabakali_600(), Dil::En, EN_TAB);
}

#[test]
fn en_cokme() {
    dogrula(altin_senaryolari::cokme(), Dil::En, EN_COKME);
}

#[test]
fn en_kapali_bilgiler() {
    dogrula(altin_senaryolari::kapali_bilgiler(), Dil::En, EN_KAPALI);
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

// Girdi (`KAPALI`, `KAPALI_SAYFA`) ve yapılandırma (`kapali_yapilandirma`): `altin_senaryolari`.
/// Donmuş girdinin SHA-256'sı (bkz. `cokme-girdi.xlsx` ile aynı kural).
const KAPALI_SHA256: &str = "52ef59eede065b266ac4d1d9093f45f888587ce38e14ddd35d5f28d325cd5ab5";
const KAPALI_N: u32 = 40;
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
    dogrula(altin_senaryolari::kapali_bilgiler(), Dil::Tr, A_KAPALI);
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
        Some(vec!["Van".into(), "Kars".into(), "Muş".into()]),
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
    let tam_atama = dokum(&tam_xlsx, SayfaGorevi::Atama);
    let tam_denge = dokum(&tam_xlsx, SayfaGorevi::Denge);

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
    assert_eq!(tam_atama_st_siz, dokum(&sutunsuz_xlsx, SayfaGorevi::Atama));
    assert_eq!(tam_denge, dokum(&sutunsuz_xlsx, SayfaGorevi::Denge));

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
        sha(
            serde_json::to_string(&dokum(&kapalisiz_xlsx, SayfaGorevi::Atama))
                .unwrap()
                .as_bytes()
        )
    );
    assert_eq!(tam_denge, dokum(&kapalisiz_xlsx, SayfaGorevi::Denge));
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
