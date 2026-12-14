//! Sonuç xlsx'indeki "APA Tablo" ve "APA Table" sayfaları (sentetik veri).

mod senaryolar;

use calamine::{Data, Reader, Xlsx, open_workbook_from_rs};
use equiset_core::AllocationResult;
use equiset_core::Role::{Categorical, Id, Numeric, Stratum, Unused};
use equiset_core::apa::{ApaBicimi, ApaTablosu, Hucre, apa_tablosu};
use equiset_core::io::sonuc::{SAYFA_APA_EN, SAYFA_APA_TR, sonuc_yaz};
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

fn metin(h: &Hucre) -> String {
    h.iter().map(|p| p.metin.as_str()).collect()
}

/// Sayfanın beklenen düz metin ızgarası: numara, başlık, üst başlık, alt başlık,
/// veri satırları, Not, dipnotlar (Not ve dipnotlar A sütununda, A:F birleşik).
fn izgara(t: &ApaTablosu) -> Vec<[String; 6]> {
    let tek = |h: &Hucre| {
        let mut s: [String; 6] = Default::default();
        s[0] = metin(h);
        s
    };
    let alti = |h: &[Hucre; 6]| -> [String; 6] { std::array::from_fn(|i| metin(&h[i])) };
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

fn sayfa_izgarasi(xlsx: &[u8], sayfa: &str) -> Vec<[String; 6]> {
    let mut wb: Xlsx<_> = open_workbook_from_rs(Cursor::new(xlsx.to_vec())).unwrap();
    let r = wb.worksheet_range(sayfa).unwrap();
    assert_eq!(r.start(), Some((0, 0)), "{sayfa}: A1'den başlamalı");
    let (son_satir, son_sutun) = r.end().unwrap();
    assert!(son_sutun <= 5, "{sayfa}: F sütunundan öteye taşma");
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
            sayfa_izgarasi(&xlsx, SAYFA_APA_TR),
            izgara(&apa_tablosu(&r, ApaBicimi::TrVirgul))
        );
        assert_eq!(
            sayfa_izgarasi(&xlsx, SAYFA_APA_EN),
            izgara(&apa_tablosu(&r, ApaBicimi::En))
        );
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
        // Not ve her dipnot A:F birleşik tek satır.
        let ilk = 4 + t.satirlar.len() + 1; // Not'un 1 tabanlı satırı
        let mut birlesik: Vec<String> = (0..=t.dipnotlar.len())
            .map(|k| format!("<mergeCell ref=\"A{0}:F{0}\"/>", ilk + k))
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
    // Her satır için A..F hücrelerinin (üst, alt) kenarlığı.
    let n = 4 + t.satirlar.len() + 1 + t.dipnotlar.len();
    for satir in 1..=n {
        let beklenen = (satir == 3, satir == 4 || satir == 4 + t.satirlar.len());
        for sutun in ["A", "B", "C", "D", "E", "F"] {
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
