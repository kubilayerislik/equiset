//! Sonuç xlsx'indeki "APA Tablo" ve "APA Table" sayfaları (sentetik veri).

mod senaryolar;

use calamine::{Data, Reader, Xlsx, open_workbook_from_rs};
use equiset_core::Role::{Categorical, Id, Numeric, Stratum, Unused};
use equiset_core::apa::{ApaBicimi, ApaTablosu, Hucre, apa_tablosu};
use equiset_core::io::sayfa::{SayfaGorevi, parametreler_sayfasi, sayfa_bul};
use equiset_core::io::sonuc::{SAYFA_APA_EN, SAYFA_APA_TR, sonuc_yaz};
use equiset_core::{AllocationResult, Dil};
use senaryolar::{atayici, testdata, yapilandirma};
use std::io::{Cursor, Read};

fn kucuk() -> AllocationResult {
    let b = testdata("ornek-kucuk.xlsx");
    let roller = [Id, Numeric, Categorical, Unused, Unused, Unused];
    atayici(&b, yapilandirma(&b, "Katılımcılar", &roller, 10, 10, 1)).0
}

fn tabakali() -> AllocationResult {
    let b = testdata("tabakali-600.xlsx");
    let roller = [
        Id, Numeric, Numeric, Numeric, Unused, Unused, Stratum, Unused,
    ];
    let mut c = yapilandirma(&b, "Sheet1", &roller, 50, 50, 20_261_211);
    c.p_a = equiset_core::AcceptanceProb::P01;
    atayici(&b, c).0
}

fn eksik(yontem: equiset_core::MissingMethod) -> AllocationResult {
    let b = testdata("eksik-veri.xlsx");
    let roller = [Id, Numeric, Numeric, Categorical, Unused, Unused, Unused];
    let mut c = yapilandirma(&b, "Sheet1", &roller, 8, 8, 7);
    c.p_a = equiset_core::AcceptanceProb::P01;
    c.missing = yontem;
    atayici(&b, c).0
}

/// APA tablosunun sütun sayısı: Değişken, deney, kontrol, Test, Karar, p, SMD.
const S: usize = 7;

fn metin(h: &Hucre) -> String {
    h.iter().map(|p| p.metin.as_str()).collect()
}

/// Sayfanın beklenen düz metin ızgarası: numara, başlık, üst başlık, alt başlık,
/// veri satırları, Not, dipnotlar (Not ve dipnotlar A sütununda, A:G birleşik).
fn izgara(t: &ApaTablosu) -> Vec<[String; S]> {
    let tek = |h: &Hucre| {
        let mut s: [String; S] = Default::default();
        s[0] = metin(h);
        s
    };
    let alti = |h: &[Hucre; S]| -> [String; S] { std::array::from_fn(|i| metin(&h[i])) };
    let mut v = vec![tek(&t.numara), tek(&t.baslik)];
    v.push(alti(&t.ust_baslik));
    v.push(alti(&t.alt_baslik));
    v.extend(t.satirlar.iter().map(|s| alti(&s.hucreler)));
    v.push(tek(&t.not));
    v.extend(t.dipnotlar.iter().map(tek));
    v
}

fn hucre_metni(d: Option<&Data>) -> String {
    match d {
        None | Some(Data::Empty) => String::new(),
        Some(Data::String(s)) => s.clone(),
        Some(d) => panic!("metin olmayan hücre: {d:?}"),
    }
}

fn sayfa_izgarasi(xlsx: &[u8], gorev: SayfaGorevi) -> Vec<[String; S]> {
    let mut wb: Xlsx<_> = open_workbook_from_rs(Cursor::new(xlsx.to_vec())).unwrap();
    let sayfa = sayfa_bul(&wb, gorev, None).unwrap();
    let r = wb.worksheet_range(&sayfa).unwrap();
    assert_eq!(r.start(), Some((0, 0)), "{sayfa}: A1'den başlamalı");
    let (son_satir, son_sutun) = r.end().unwrap();
    assert!(son_sutun <= 6, "{sayfa}: G sütunundan öteye taşma");
    (0..=son_satir)
        .map(|i| std::array::from_fn(|j| hucre_metni(r.get_value((i, j as u32)))))
        .collect()
}

fn zip_dosyasi(xlsx: &[u8], ad: &str) -> String {
    let mut z = zip::ZipArchive::new(Cursor::new(xlsx.to_vec())).unwrap();
    let mut f = z.by_name(ad).unwrap_or_else(|_| panic!("zip'te yok: {ad}"));
    let mut s = String::new();
    f.read_to_string(&mut s).unwrap();
    s
}

/// `xl/workbook.xml` ve ilişkilerinden sayfa adının XML dosyasını bulur.
fn sayfa_xml_yolu(xlsx: &[u8], sayfa: &str) -> String {
    let wb = zip_dosyasi(xlsx, "xl/workbook.xml");
    let anahtar = format!("<sheet name=\"{sayfa}\"");
    let bas = wb
        .find(&anahtar)
        .unwrap_or_else(|| panic!("sayfa yok: {sayfa}"));
    let oge = &wb[bas..bas + wb[bas..].find("/>").unwrap()];
    let rid_bas = oge.find("r:id=\"").unwrap() + 6;
    let rid = &oge[rid_bas..rid_bas + oge[rid_bas..].find('"').unwrap()];
    let rels = zip_dosyasi(xlsx, "xl/_rels/workbook.xml.rels");
    let anahtar = format!("Id=\"{rid}\"");
    let bas = rels.find(&anahtar).unwrap();
    let oge = &rels[bas..bas + rels[bas..].find("/>").unwrap()];
    let h_bas = oge.find("Target=\"").unwrap() + 8;
    format!(
        "xl/{}",
        &oge[h_bas..h_bas + oge[h_bas..].find('"').unwrap()]
    )
}

/// `xl/sharedStrings.xml` içindeki zengin metin parçaları: (rPr, metin).
fn zengin_parcalar(xlsx: &[u8]) -> Vec<(String, String)> {
    let ss = zip_dosyasi(xlsx, "xl/sharedStrings.xml");
    let mut v = Vec::new();
    for r in ss.split("<r>").skip(1) {
        let r = &r[..r.find("</r>").unwrap()];
        let rpr = r
            .find("<rPr>")
            .map(|b| r[b..r.find("</rPr>").unwrap()].to_string())
            .unwrap_or_default();
        let t_bas = r.find("<t").unwrap();
        let t_bas = t_bas + r[t_bas..].find('>').unwrap() + 1;
        let t = r[t_bas..r.find("</t>").unwrap()].to_string();
        v.push((rpr, t));
    }
    v
}

#[test]
fn sayfa_sirasi() {
    let xlsx = sonuc_yaz(&kucuk()).unwrap();
    let wb: Xlsx<_> = open_workbook_from_rs(Cursor::new(xlsx)).unwrap();
    assert_eq!(
        wb.sheet_names(),
        [
            "Atama",
            "Denge raporu",
            "Parametreler",
            "APA Tablo",
            "APA Table"
        ]
    );
    assert_eq!(SAYFA_APA_TR, "APA Tablo");
    assert_eq!(SAYFA_APA_EN, "APA Table");
}

#[test]
fn hucreler_modelle_ayni() {
    for r in [kucuk(), tabakali()] {
        let xlsx = sonuc_yaz(&r).unwrap();
        assert_eq!(
            sayfa_izgarasi(&xlsx, SayfaGorevi::ApaTr),
            izgara(&apa_tablosu(&r, ApaBicimi::TrVirgul))
        );
        assert_eq!(
            sayfa_izgarasi(&xlsx, SayfaGorevi::ApaEn),
            izgara(&apa_tablosu(&r, ApaBicimi::En))
        );
    }
}

/// Görev 13b (proje sahibi, 27 Aralık 2026): varsayılan çiftte her APA sayfası kendi dilinin
/// çiftini kullanır, dosyanın dilinden bağımsız; özel adlar iki sayfada da olduğu gibi kalır.
#[test]
fn apa_sayfalarinda_varsayilan_cift_sayfanin_dilinde() {
    let b = testdata("ornek-kucuk.xlsx");
    let roller = [Id, Numeric, Categorical, Unused, Unused, Unused];
    let dosya = |dil: Dil, etiketler: (&str, &str)| {
        let mut c = yapilandirma(&b, "Katılımcılar", &roller, 10, 10, 1);
        c.dil = dil;
        c.group_labels = (etiketler.0.into(), etiketler.1.into());
        sonuc_yaz(&atayici(&b, c).0).unwrap()
    };
    let tr_baslik = |d: &str, k: &str| format!("{d} ve {k} Gruplarının Başlangıç Özellikleri");
    let en_baslik =
        |d: &str, k: &str| format!("Baseline Characteristics of the {d} and {k} Groups");
    let denetle = |xlsx: &[u8], gorev: SayfaGorevi, baslik: String, d: &str, k: &str| {
        let iz = sayfa_izgarasi(xlsx, gorev);
        assert_eq!(iz[1][0], baslik, "{gorev:?}: başlık");
        assert_eq!(
            (iz[2][1].as_str(), iz[2][2].as_str()),
            (d, k),
            "{gorev:?}: grup sütunları"
        );
    };
    for (dil, etiketler) in [
        (Dil::Tr, ("Deney", "Kontrol")),
        (Dil::En, ("Treatment", "Control")),
        // Varsayılan çift dosyanın dilinden bağımsız tanınır.
        (Dil::Tr, ("Treatment", "Control")),
        (Dil::En, ("Deney", "Kontrol")),
    ] {
        let x = dosya(dil, etiketler);
        denetle(
            &x,
            SayfaGorevi::ApaTr,
            tr_baslik("Deney", "Kontrol"),
            "Deney",
            "Kontrol",
        );
        denetle(
            &x,
            SayfaGorevi::ApaEn,
            en_baslik("Treatment", "Control"),
            "Treatment",
            "Control",
        );
    }
    // Özel adlar (ve iki dilin karışık çifti) iki sayfada da olduğu gibi.
    for (d, k) in [("Müdahale", "Bekleme"), ("Treatment", "Kontrol")] {
        for dil in [Dil::Tr, Dil::En] {
            let x = dosya(dil, (d, k));
            denetle(&x, SayfaGorevi::ApaTr, tr_baslik(d, k), d, k);
            denetle(&x, SayfaGorevi::ApaEn, en_baslik(d, k), d, k);
        }
    }
}

#[test]
fn italik_ust_simge_ve_kenarlik() {
    let r = tabakali();
    let t = apa_tablosu(&r, ApaBicimi::TrVirgul);
    assert!(!t.dipnotlar.is_empty(), "senaryoda tabaka dipnotu beklenir");
    let xlsx = sonuc_yaz(&r).unwrap();
    assert_eq!(
        sayfa_xml_yolu(&xlsx, SAYFA_APA_TR),
        "xl/worksheets/sheet4.xml"
    );
    assert_eq!(
        sayfa_xml_yolu(&xlsx, SAYFA_APA_EN),
        "xl/worksheets/sheet5.xml"
    );

    // Zengin metin parçaları: M, SD, n ve p italik ve Times New Roman 12.
    let parcalar = zengin_parcalar(&xlsx);
    for m in ["M", "SD", "n", "p"] {
        assert!(
            parcalar
                .iter()
                .any(|(rpr, t)| t == m && rpr.contains("<i/>")),
            "italik parça yok: {m}"
        );
    }
    assert!(
        parcalar
            .iter()
            .all(|(rpr, _)| rpr.contains("<rFont val=\"Times New Roman\"/>")
                && rpr.contains("<sz val=\"12\"/>")),
        "Times New Roman 12 olmayan parça"
    );
    assert!(
        parcalar
            .iter()
            .any(|(rpr, t)| t == "a" && rpr.contains("<vertAlign val=\"superscript\"/>")),
        "dipnot işareti üst simge değil"
    );
    assert!(
        parcalar
            .iter()
            .filter(|(_, t)| t == "M" || t == "p")
            .all(|(rpr, _)| !rpr.contains("vertAlign")),
        "italik simge üst simge olmamalı"
    );

    // Kenarlıklar: yalnız üst ve alt; sol/sağ/çapraz yok.
    let stiller = zip_dosyasi(&xlsx, "xl/styles.xml");
    for yok in ["<left style", "<right style", "<diagonal style"] {
        assert!(!stiller.contains(yok), "styles.xml'de {yok}");
    }
    assert!(stiller.contains("<top style=\"thin\">"));
    assert!(stiller.contains("<bottom style=\"thin\">"));

    for (sayfa, t) in [
        (SAYFA_APA_TR, t.clone()),
        (SAYFA_APA_EN, apa_tablosu(&r, ApaBicimi::En)),
    ] {
        let xml = zip_dosyasi(&xlsx, &sayfa_xml_yolu(&xlsx, sayfa));
        // Bütün değerler metin hücresi.
        assert_eq!(
            xml.matches("<v>").count(),
            xml.matches(" t=\"s\"").count(),
            "{sayfa}: metin olmayan hücre"
        );
        // Not ve her dipnot A:G birleşik tek satır.
        let ilk = 4 + t.satirlar.len() + 1; // Not'un 1 tabanlı satırı
        let mut birlesik: Vec<String> = (0..=t.dipnotlar.len())
            .map(|k| format!("<mergeCell ref=\"A{0}:G{0}\"/>", ilk + k))
            .collect();
        birlesik.sort();
        let mut bulunan: Vec<String> = xml
            .split("<mergeCell ")
            .skip(1)
            .map(|s| format!("<mergeCell {}", &s[..s.find("/>").unwrap() + 2]))
            .collect();
        bulunan.sort();
        assert_eq!(bulunan, birlesik, "{sayfa}: birleşik hücreler");
    }
}

/// Sayfa XML'indeki `<col min=".." max=".." width="..">` öğelerinden A..G genişlikleri.
fn sutun_genislikleri(xlsx: &[u8], sayfa: &str) -> [f64; S] {
    let xml = zip_dosyasi(xlsx, &sayfa_xml_yolu(xlsx, sayfa));
    let oznitelik = |oge: &str, ad: &str| -> String {
        let a = format!(" {ad}=\"");
        let b = oge.find(&a).unwrap_or_else(|| panic!("{ad} yok: {oge}")) + a.len();
        oge[b..b + oge[b..].find('"').unwrap()].to_string()
    };
    let mut g = [f64::NAN; S];
    for oge in xml.split("<col ").skip(1) {
        let oge = format!(" {}", &oge[..oge.find("/>").unwrap()]);
        let min: usize = oznitelik(&oge, "min").parse().unwrap();
        let max: usize = oznitelik(&oge, "max").parse().unwrap();
        let w: f64 = oznitelik(&oge, "width").parse().unwrap();
        for s in min..=max {
            if (1..=S).contains(&s) {
                g[s - 1] = w;
            }
        }
    }
    assert!(
        g.iter().all(|w| w.is_finite()),
        "{sayfa}: eksik <col>: {g:?}"
    );
    g
}

/// Başlık ve gövde satırlarında (Not/dipnot hariç) her sütunun en uzun hücresi (karakter).
fn en_uzun_hucreler(t: &ApaTablosu) -> [usize; S] {
    let mut m = [0usize; S];
    let satirlar = [&t.ust_baslik, &t.alt_baslik]
        .into_iter()
        .chain(t.satirlar.iter().map(|s| &s.hucreler));
    for h in satirlar {
        for (j, c) in h.iter().enumerate() {
            m[j] = m[j].max(metin(c).chars().count());
        }
    }
    m
}

fn genislik_yeterli(r: &AllocationResult, ad: &str) -> [[f64; S]; 2] {
    let xlsx = sonuc_yaz(r).unwrap();
    let mut sonuc = [[0.0; S]; 2];
    for (k, (sayfa, b)) in [
        (SAYFA_APA_TR, ApaBicimi::TrVirgul),
        (SAYFA_APA_EN, ApaBicimi::En),
    ]
    .into_iter()
    .enumerate()
    {
        let g = sutun_genislikleri(&xlsx, sayfa);
        let m = en_uzun_hucreler(&apa_tablosu(r, b));
        for j in 0..S {
            assert!(
                g[j] >= m[j] as f64 * 1.2,
                "{ad} {sayfa} sütun {j}: genişlik {} < {} karakter × 1,2",
                g[j],
                m[j]
            );
            assert!(g[j] <= 61.0, "{ad} {sayfa} sütun {j}: üst sınır aşıldı");
        }
        sonuc[k] = g;
    }
    sonuc
}

#[test]
fn sutun_genisligi_icerige_yeter() {
    genislik_yeterli(&tabakali(), "tabakali-600");
    genislik_yeterli(
        &eksik(equiset_core::MissingMethod::ExcludeRows),
        "eksik-veri/disarida",
    );
    genislik_yeterli(
        &eksik(equiset_core::MissingMethod::MeanIndicator),
        "eksik-veri/ortalama",
    );
}

#[test]
fn uzun_grup_adi_sutunu_genisletir() {
    let b = testdata("ornek-kucuk.xlsx");
    let roller = [Id, Numeric, Categorical, Unused, Unused, Unused];
    let mut c = yapilandirma(&b, "Katılımcılar", &roller, 10, 10, 1);
    c.group_labels = (
        "İleri Düzey Müdahale Grubu".into(),
        "Bekleme Listesi ığüşöç".into(),
    );
    let r = atayici(&b, c).0;
    for g in genislik_yeterli(&r, "uzun grup adı") {
        // 26 ve 22 karakter: varsayılan 18'in üstüne çıkmalı.
        assert!(g[1] >= 26.0 * 1.2, "B: {}", g[1]);
        assert!(g[2] >= 22.0 * 1.2, "C: {}", g[2]);
    }
}

/// Çizgiler: üst başlığın üstü, alt başlığın altı, son veri satırının altı. Satır
/// stilleri styles.xml'den çözülür.
#[test]
fn uc_yatay_cizgi() {
    let r = kucuk();
    let t = apa_tablosu(&r, ApaBicimi::TrVirgul);
    let xlsx = sonuc_yaz(&r).unwrap();
    let stiller = zip_dosyasi(&xlsx, "xl/styles.xml");
    let kenarliklar: Vec<(bool, bool)> = {
        let b = &stiller[stiller.find("<borders").unwrap()..stiller.find("</borders>").unwrap()];
        b.split("<border>")
            .skip(1)
            .map(|s| (s.contains("<top style"), s.contains("<bottom style")))
            .collect()
    };
    let xf: Vec<usize> = {
        let b = &stiller[stiller.find("<cellXfs").unwrap()..stiller.find("</cellXfs>").unwrap()];
        b.split("<xf ")
            .skip(1)
            .map(|s| {
                let i = s.find("borderId=\"").unwrap() + 10;
                s[i..i + s[i..].find('"').unwrap()].parse().unwrap()
            })
            .collect()
    };
    let xml = zip_dosyasi(&xlsx, &sayfa_xml_yolu(&xlsx, SAYFA_APA_TR));
    // Her satır için A..G hücrelerinin (üst, alt) kenarlığı.
    let n = 4 + t.satirlar.len() + 1 + t.dipnotlar.len();
    for satir in 1..=n {
        let beklenen = (satir == 3, satir == 4 || satir == 4 + t.satirlar.len());
        for sutun in ["A", "B", "C", "D", "E", "F", "G"] {
            let anahtar = format!("<c r=\"{sutun}{satir}\"");
            let stil = xml.find(&anahtar).map(|b| {
                let c = &xml[b..b + xml[b..].find('>').unwrap()];
                c.find(" s=\"").map_or(0, |i| {
                    c[i + 4..i + 4 + c[i + 4..].find('"').unwrap()]
                        .parse::<usize>()
                        .unwrap()
                })
            });
            let gercek = stil.map_or((false, false), |s| kenarliklar[xf[s]]);
            assert_eq!(gercek, beklenen, "{sutun}{satir}: (üst, alt) kenarlık");
        }
    }
}

// ---- v0.3.1 (Görev 6): Karar sütunu ve α ----

fn kapali() -> AllocationResult {
    senaryolar::kapali_senaryo(senaryolar::KapaliSecenek {
        tabaka: true,
        bos_boy: true,
        ..Default::default()
    })
}

#[test]
fn apa_excel_yedi_sutun_iki_sayfa() {
    let r = kapali();
    for alfa in equiset_core::Alfa::HEPSI {
        let r = equiset_core::alfa_ile(&r, alfa);
        let xlsx = sonuc_yaz(&r).unwrap();
        for (sayfa, b, baslik) in [
            (SayfaGorevi::ApaTr, ApaBicimi::TrVirgul, "Karar (α = "),
            (SayfaGorevi::ApaEn, ApaBicimi::En, "Decision (α = "),
        ] {
            let t = apa_tablosu(&r, b);
            let izg = sayfa_izgarasi(&xlsx, sayfa);
            assert_eq!(izg, izgara(&t), "{sayfa:?}");
            // Alt başlık (4. satır): Değişken, deney, kontrol, Test, Karar, p, SMD.
            assert!(izg[3][4].starts_with(baslik), "{sayfa:?}: {:?}", izg[3]);
            assert_eq!(izg[3][5], "p");
            assert_eq!(izg[3][6], "SMD");
            // Kapalı bilgilerin satırlarında Karar dolu.
            let boy = izg.iter().find(|s| s[0].starts_with("Boyb, ")).unwrap();
            assert!(!boy[4].is_empty() && !boy[5].is_empty());
        }
        // α italik parça.
        assert!(
            zengin_parcalar(&xlsx)
                .iter()
                .any(|(rpr, t)| t == "α" && rpr.contains("<i/>")),
            "α italik değil"
        );
    }
}

/// Sayfanın tam dökümü (hücre türüyle).
fn dokum(xlsx: &[u8], gorev: SayfaGorevi) -> Vec<Vec<String>> {
    let mut wb: Xlsx<_> = open_workbook_from_rs(Cursor::new(xlsx.to_vec())).unwrap();
    let sayfa = sayfa_bul(&wb, gorev, None).unwrap();
    let r = wb.worksheet_range(&sayfa).unwrap();
    r.rows()
        .map(|s| s.iter().map(|h| format!("{h:?}")).collect())
        .collect()
}

/// Parametreler: JSON dışındaki satırlar ve birleştirilmiş JSON.
fn parametreler(xlsx: &[u8]) -> (Vec<Vec<String>>, serde_json::Value) {
    let mut json = String::new();
    let mut diger = Vec::new();
    let mut wb: Xlsx<_> = open_workbook_from_rs(Cursor::new(xlsx.to_vec())).unwrap();
    let ad = parametreler_sayfasi(&mut wb).unwrap();
    let r = wb.worksheet_range(&ad).unwrap();
    for s in r.rows() {
        if s[0].to_string().starts_with("yapilandirma_json_") {
            json.push_str(&s[2].to_string());
        } else {
            diger.push(s.iter().map(|h| format!("{h:?}")).collect());
        }
    }
    (diger, serde_json::from_str(&json).unwrap())
}

#[test]
fn alfa_atamayi_ve_denge_sayfasini_degistirmez() {
    let r = kapali();
    let dosyalar: Vec<Vec<u8>> = equiset_core::Alfa::HEPSI
        .iter()
        .map(|&a| sonuc_yaz(&equiset_core::alfa_ile(&r, a)).unwrap())
        .collect();
    let (diger0, mut json0) = parametreler(&dosyalar[0]);
    assert_eq!(json0["config"]["alfa"], "0.05");
    json0["config"]["alfa"] = serde_json::Value::Null;
    for (x, beklenen) in dosyalar.iter().zip(["0.05", "0.01", "0.001"]) {
        for sayfa in [SayfaGorevi::Atama, SayfaGorevi::Denge] {
            assert_eq!(dokum(x, sayfa), dokum(&dosyalar[0], sayfa), "{sayfa:?}");
        }
        let (diger, mut json) = parametreler(x);
        assert_eq!(diger, diger0);
        assert_eq!(json["config"]["alfa"], beklenen);
        json["config"]["alfa"] = serde_json::Value::Null;
        assert_eq!(json, json0);
    }
    // APA sayfaları α'ya göre değişir.
    assert_ne!(
        dokum(&dosyalar[0], SayfaGorevi::ApaTr),
        dokum(&dosyalar[1], SayfaGorevi::ApaTr)
    );
}
