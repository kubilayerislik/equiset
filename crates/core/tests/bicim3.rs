//! Biçim sürümü 3 (spec §4.1–4.4): dil ve sayfa eşlemesi, işaretli düzeyler, yapılı tabaka
//! etiketleri ve gösterge satırları; sürüm 1–2 dosyalarının okunması (sentetik veri).
#![allow(dead_code)]

mod senaryolar;

use std::collections::BTreeMap;

use calamine::{Data, Reader, Xlsx, open_workbook_from_rs};
use equiset_core::Role::{Categorical, Id, Numeric, Unused};
use equiset_core::io::sayfa::{SayfaGorevi, parametreler_sayfasi, sayfa_bul};
use equiset_core::io::sonuc::{BICIM_SURUMU, SAYFA_PARAMETRELER, sonuc_yaz};
use equiset_core::{
    AcceptanceProb, AllocationResult, Allocator, CoreError, Dil, Duzey, GostergeSatiri, LevelMerge,
    MissingMethod, SABLON_SURUMU, SatirTuru, SonucParametreleri, TabakaEtiketi, YASAK_GRUP_ADLARI,
    build_levels, encode_surumle, etiketleri_dogrula, girdi_ozeti, level_key, parametreler_oku,
    parse_sheet, sablon_oku, sablon_yaz,
};
use rust_xlsxwriter::Workbook;
use senaryolar::{atayici, testdata, yapilandirma};
use sha2::{Digest, Sha256};
use std::io::Cursor;

fn kod<T>(r: Result<T, CoreError>) -> &'static str {
    match r {
        Ok(_) => "OK",
        Err(e) => e.kod(),
    }
}

/// `ornek-kucuk` sonucunun baytları (altın senaryosuyla aynı ayarlar).
fn ornek_kucuk_xlsx() -> Vec<u8> {
    let b = testdata("ornek-kucuk.xlsx");
    let roller = [Id, Numeric, Categorical, Unused, Unused, Unused];
    let mut c = yapilandirma(&b, "Katılımcılar", &roller, 10, 10, 1);
    c.p_a = AcceptanceProb::P05;
    c.created_at_unix_ms = 1_700_000_000_000;
    sonuc_yaz(&atayici(&b, c).0).unwrap()
}

/// Yalnızca Parametreler sayfası olan, verilen makine JSON'unu taşıyan sentetik kitap.
fn parametreler_kitabi(deger: &serde_json::Value) -> Vec<u8> {
    let metin = serde_json::to_string(deger).unwrap();
    let karakterler: Vec<char> = metin.chars().collect();
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    ws.set_name(SAYFA_PARAMETRELER).unwrap();
    ws.write_string(0, 0, "bicim_surumu").unwrap();
    for (i, parca) in karakterler.chunks(30_000).enumerate() {
        let satir = i as u32 + 1;
        ws.write_string(satir, 0, format!("yapilandirma_json_{satir}"))
            .unwrap();
        ws.write_string(satir, 2, parca.iter().collect::<String>())
            .unwrap();
    }
    wb.save_to_buffer().unwrap()
}

/// Bir sonuç kitabının makine JSON'u (yapilandirma_json_N parçalarının birleşimi).
fn makine_json(xlsx: &[u8]) -> serde_json::Value {
    let mut kitap: Xlsx<_> = open_workbook_from_rs(Cursor::new(xlsx.to_vec())).unwrap();
    let ad = parametreler_sayfasi(&mut kitap).unwrap();
    let a = kitap.worksheet_range(&ad).unwrap();
    let mut parcalar: Vec<(u32, String)> = a
        .rows()
        .filter_map(|s| {
            let no = s[0]
                .to_string()
                .strip_prefix("yapilandirma_json_")?
                .parse()
                .ok()?;
            Some((no, s[2].to_string()))
        })
        .collect();
    parcalar.sort();
    serde_json::from_str(&parcalar.into_iter().map(|(_, m)| m).collect::<String>()).unwrap()
}

/// Parametreler sayfasında A sütunu `anahtar` olan satırın C hücresi.
fn parametre(xlsx: &[u8], anahtar: &str) -> Option<String> {
    let mut kitap: Xlsx<_> = open_workbook_from_rs(Cursor::new(xlsx.to_vec())).unwrap();
    let ad = parametreler_sayfasi(&mut kitap).unwrap();
    let a = kitap.worksheet_range(&ad).unwrap();
    a.rows()
        .find(|s| matches!(&s[0], Data::String(k) if k == anahtar))
        .map(|s| s[2].to_string())
}

fn varsayilan_sayfalar() -> BTreeMap<SayfaGorevi, String> {
    [
        (SayfaGorevi::Atama, "Atama"),
        (SayfaGorevi::Denge, "Denge raporu"),
        (SayfaGorevi::Parametreler, "Parametreler"),
        (SayfaGorevi::ApaTr, "APA Tablo"),
        (SayfaGorevi::ApaEn, "APA Table"),
    ]
    .into_iter()
    .map(|(g, a)| (g, a.to_string()))
    .collect()
}

#[test]
fn surumler_3() {
    assert_eq!(BICIM_SURUMU, 3);
    assert_eq!(SABLON_SURUMU, 3);
}

/// Yayımlanmış hiçbir sürüm 0 yazmadı (v0.1.0–v0.3.0: 1, v0.3.1: 2); 0 ve negatifler reddedilir.
#[test]
fn surum_sifir_reddedilir() {
    for surum in [serde_json::json!(0), serde_json::json!(-1)] {
        let b = parametreler_kitabi(&serde_json::json!({ "bicim_surumu": surum }));
        assert_eq!(
            kod(parametreler_oku(&b)),
            "PARAMETRELER_OKUNAMADI",
            "{surum}"
        );
        assert_eq!(kod(sablon_oku(&b)), "SABLON_OKUNAMADI", "{surum}");
    }
    // Şablon JSON'unda da.
    for surum in [serde_json::json!(0), serde_json::json!(-1)] {
        let mut v: serde_json::Value =
            serde_json::from_slice(&testdata("surumler/v0.3.0-sablon.json")).unwrap();
        v["sablon_surumu"] = surum.clone();
        assert_eq!(
            kod(sablon_oku(&serde_json::to_vec(&v).unwrap())),
            "SABLON_OKUNAMADI",
            "{surum}"
        );
    }
}

/// Yeni dosyada `dil` ve `sayfalar` hem Parametreler satırı hem JSON alanı olarak yazılır.
#[test]
fn dil_ve_sayfalar_yazilir() {
    let b = ornek_kucuk_xlsx();
    let p = parametreler_oku(&b).unwrap();
    assert_eq!(p.bicim_surumu, 3);
    assert_eq!(p.config.dil, Dil::Tr);
    assert_eq!(p.sayfalar, varsayilan_sayfalar());
    assert_eq!(parametre(&b, "bicim_surumu").as_deref(), Some("3"));
    assert_eq!(parametre(&b, "dil").as_deref(), Some("tr"));
    let sayfalar: BTreeMap<SayfaGorevi, String> =
        serde_json::from_str(&parametre(&b, "sayfalar").unwrap()).unwrap();
    assert_eq!(sayfalar, varsayilan_sayfalar());
    let j = makine_json(&b);
    assert_eq!(j["config"]["dil"], "tr");
    assert_eq!(
        j["sayfalar"],
        serde_json::json!({
            "atama": "Atama",
            "denge": "Denge raporu",
            "parametreler": "Parametreler",
            "apa_tr": "APA Tablo",
            "apa_en": "APA Table"
        })
    );
    // Eşlemedeki adlar dosyada bulunur.
    let kitap: Xlsx<_> = open_workbook_from_rs(Cursor::new(b.clone())).unwrap();
    for (g, ad) in &p.sayfalar {
        assert_eq!(&sayfa_bul(&kitap, *g, Some(&p.sayfalar)).unwrap(), ad);
    }
}

/// Dil şablona yazılmaz ve şablondan alınmaz (spec §4.1).
#[test]
fn sablon_dil_tasimaz() {
    let b = ornek_kucuk_xlsx();
    let s = sablon_oku(&b).unwrap();
    assert_eq!(s.sablon_surumu, 3);
    let j = sablon_yaz(&s).unwrap();
    assert!(!j.contains("\"dil\""), "{j}");
    // Dili İngilizce olan bir sonuç dosyasından da aynı şablon çıkar.
    let en = parametreler_kitabi(&{
        let mut v = makine_json(&b);
        v["config"]["dil"] = "en".into();
        v
    });
    assert_eq!(parametreler_oku(&en).unwrap().config.dil, Dil::En);
    assert_eq!(sablon_oku(&en).unwrap(), s);
}

/// `testdata/surumler/` dosyaları (v0.1.0, v0.2.0, v0.3.0: sürüm 1; v0.3.1: sürüm 2) şablon ve
/// Parametreler olarak okunur; eşleme yoktur, dil Türkçedir.
#[test]
fn eski_surumler_okunur() {
    for (ad, surum) in [
        ("surumler/v0.1.0-ornek-kucuk-sonuc.xlsx", 1),
        ("surumler/v0.2.0-ornek-kucuk-sonuc.xlsx", 1),
        ("surumler/v0.3.0-ornek-kucuk-sonuc.xlsx", 1),
        ("surumler/v0.3.1-ornek-kucuk-sonuc.xlsx", 2),
    ] {
        let b = testdata(ad);
        let s = sablon_oku(&b).unwrap_or_else(|e| panic!("{ad}: {e}"));
        assert_eq!(s.sablon_surumu, SABLON_SURUMU, "{ad}");
        let p = parametreler_oku(&b).unwrap_or_else(|e| panic!("{ad}: {e}"));
        assert_eq!(p.bicim_surumu, surum, "{ad}");
        assert_eq!(p.config.dil, Dil::Tr, "{ad}");
        assert!(p.sayfalar.is_empty(), "{ad}");
        assert_eq!(p.plan.tabakalar[0].etiket, TabakaEtiketi::Tum, "{ad}");
        let cinsiyet = p
            .degiskenler
            .iter()
            .find(|v| v.header == "Cinsiyet")
            .unwrap();
        assert_eq!(
            cinsiyet.levels,
            [Duzey::Deger("Kadın".into()), Duzey::Deger("Erkek".into())],
            "{ad}"
        );
    }
}

/// Sürüm 2 dosyasında metin olarak yazılmış `Diğer`/`Eksik`/`DOĞRU`/`YANLIŞ` ve tabaka etiketleri
/// işaretli düzeye ve yapıya çevrilir; sürüm 3'te düz metin veridir.
#[test]
fn eski_metinler_isaretli_duzeye_cevrilir() {
    let mut v = makine_json(&testdata("surumler/v0.3.1-ornek-kucuk-sonuc.xlsx"));
    assert_eq!(v["bicim_surumu"], 2);
    v["config"]["columns"][2]["merges"] =
        serde_json::json!([{ "from": ["DOĞRU", "YANLIŞ", "Eksik"], "to": "Diğer" }]);
    let cinsiyet = v["degiskenler"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|d| d["header"] == "Cinsiyet")
        .unwrap();
    cinsiyet["levels"] = serde_json::json!(["Kadın", "Diğer", "Eksik", "DOĞRU", "YANLIŞ"]);
    v["plan"]["tabakalar"][0]["etiket"] = "Az kişili seçenekler + Kadın × Eksik".into();
    v["plan"]["birlesmeler"] = serde_json::json!([{
        "kaynak": [[1]],
        "hedef": 0,
        "kaynak_etiketler": ["DOĞRU", "Ankara × YANLIŞ"],
        "hedef_etiket": "Az kişili seçenekler"
    }]);
    v["uyarilar"] = serde_json::json!([
        { "kod": "TABAKA_BIRLESTIRILDI", "ozgun": ["Ankara", "Diğer"], "hedef": "Tüm katılımcılar" },
        { "kod": "NADIR_DUZEY", "sutun": "Cinsiyet", "duzeyler": ["DOĞRU", "x"] }
    ]);
    let eski = v.clone();
    let b = parametreler_kitabi(&v);

    let p = parametreler_oku(&b).unwrap();
    let deger = |s: &str| Duzey::Deger(s.into());
    assert_eq!(
        p.config.columns[2].merges,
        [LevelMerge {
            from: vec![Duzey::Dogru, Duzey::Yanlis, Duzey::Eksik],
            to: Duzey::Diger,
        }]
    );
    let c = p
        .degiskenler
        .iter()
        .find(|d| d.header == "Cinsiyet")
        .unwrap();
    assert_eq!(
        c.levels,
        [
            deger("Kadın"),
            Duzey::Diger,
            Duzey::Eksik,
            Duzey::Dogru,
            Duzey::Yanlis
        ]
    );
    assert_eq!(
        p.plan.tabakalar[0].etiket,
        TabakaEtiketi::KucukArti(vec![deger("Kadın"), Duzey::Eksik])
    );
    let bir = &p.plan.birlesmeler[0];
    assert_eq!(
        bir.kaynak_etiketler,
        [
            TabakaEtiketi::Degerler(vec![Duzey::Dogru]),
            TabakaEtiketi::Degerler(vec![deger("Ankara"), Duzey::Yanlis]),
        ]
    );
    assert_eq!(bir.hedef_etiket, TabakaEtiketi::Kucuk);
    assert_eq!(
        serde_json::to_value(&p.uyarilar).unwrap(),
        serde_json::json!([
            {
                "kod": "TABAKA_BIRLESTIRILDI",
                "ozgun": [{ "degerler": ["Ankara"] }, { "degerler": [{ "ozel": "diger" }] }],
                "hedef": "tum"
            },
            { "kod": "NADIR_DUZEY", "sutun": "Cinsiyet", "duzeyler": [{ "ozel": "dogru" }, "x"] }
        ])
    );
    let s = sablon_oku(&b).unwrap();
    assert_eq!(s.sutunlar[2].birlestirmeler, p.config.columns[2].merges);

    // Sürüm 3: aynı metinler veridir, çevrilmez.
    let mut yeni = eski;
    yeni["bicim_surumu"] = 3.into();
    yeni["plan"] = makine_json(&ornek_kucuk_xlsx())["plan"].clone();
    yeni["uyarilar"] = serde_json::json!([]);
    let p3 = parametreler_oku(&parametreler_kitabi(&yeni)).unwrap();
    assert_eq!(
        p3.config.columns[2].merges,
        [LevelMerge {
            from: vec![deger("DOĞRU"), deger("YANLIŞ"), deger("Eksik")],
            to: deger("Diğer"),
        }]
    );
    let c3 = p3
        .degiskenler
        .iter()
        .find(|d| d.header == "Cinsiyet")
        .unwrap();
    assert!(c3.levels.iter().all(|d| matches!(d, Duzey::Deger(_))));
}

/// Şablon JSON'u: sürüm 1–2'de metin çevrilir, sürüm 3'te düz metin veridir.
#[test]
fn sablon_json_eski_metinler() {
    let mut s = sablon_oku(&ornek_kucuk_xlsx()).unwrap();
    s.sutunlar[2].birlestirmeler = vec![LevelMerge {
        from: vec![Duzey::Deger("Kadın".into()), Duzey::Dogru],
        to: Duzey::Diger,
    }];
    let yeni = sablon_yaz(&s).unwrap();
    assert!(yeni.contains("\"ozel\": \"diger\""), "{yeni}");
    assert_eq!(sablon_oku(yeni.as_bytes()).unwrap(), s);

    let mut v: serde_json::Value = serde_json::from_str(&yeni).unwrap();
    v["sablon_surumu"] = 2.into();
    v["sutunlar"][2]["birlestirmeler"] =
        serde_json::json!([{ "from": ["Kadın", "DOĞRU"], "to": "Diğer" }]);
    let eski = sablon_oku(&serde_json::to_vec(&v).unwrap()).unwrap();
    assert_eq!(
        eski.sutunlar[2].birlestirmeler,
        s.sutunlar[2].birlestirmeler
    );

    v["sablon_surumu"] = 3.into();
    let duz = sablon_oku(&serde_json::to_vec(&v).unwrap()).unwrap();
    assert_eq!(
        duz.sutunlar[2].birlestirmeler,
        [LevelMerge {
            from: vec![Duzey::Deger("Kadın".into()), Duzey::Deger("DOĞRU".into())],
            to: Duzey::Deger("Diğer".into()),
        }]
    );
}

/// Verideki gerçek "Eksik" değeri eksik düzeyine katılır (spec §4.3, Görev 5b; v0.3.1'in
/// davranışı): boş hücrelerle tek düzey, tek rapor satırı. Görev 5'te `gercek_eksik_degeri_cakismaz`
/// idi (iki ayrı düzey); proje sahibinin 25 Aralık kararıyla değişti.
#[test]
fn gercek_eksik_degeri_eksik_duzeyine_katilir() {
    use equiset_core::interpret;
    let hucreler = [
        equiset_core::Cell::String("Eksik".into()),
        equiset_core::Cell::Empty,
        equiset_core::Cell::String("A".into()),
        equiset_core::Cell::String("Eksik".into()),
        equiset_core::Cell::Bool(true),
        equiset_core::Cell::String("DOĞRU".into()),
    ];
    let anahtarlar: Vec<Option<Duzey>> =
        hucreler.iter().map(|c| level_key(&interpret(c))).collect();
    assert_eq!(anahtarlar[0], Some(Duzey::Eksik));
    assert_eq!(anahtarlar[1], None);
    assert_eq!(anahtarlar[4], Some(Duzey::Dogru));
    assert_eq!(anahtarlar[5], Some(Duzey::Dogru));
    let t = build_levels(&anahtarlar, &[], true).unwrap();
    assert_eq!(
        t.order,
        [Duzey::Dogru, Duzey::Deger("A".into()), Duzey::Eksik]
    );
    assert_eq!(t.counts, [2, 1, 3]);
    // Eksik düzey değilse (satırları dışarıda bırakma) boş hücre atanmaz; metin "Eksik" yine
    // eksik düzeyidir (v0.3.1'de de "Eksik" adlı düzeydi).
    let t = build_levels(&anahtarlar, &[], false).unwrap();
    assert_eq!(t.assignment[1], None);
    assert_eq!(t.order.last(), Some(&Duzey::Eksik));
    assert_eq!(t.counts.last(), Some(&2));

    // Uçtan uca: seçenekli sütunda tek eksik düzeyi, tek rapor satırı.
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    ws.set_name("Veri").unwrap();
    for (c, b) in ["No", "Puan", "Durum"].iter().enumerate() {
        ws.write_string(0, c as u16, *b).unwrap();
    }
    for i in 0..40u32 {
        let r = i + 1;
        ws.write_string(r, 0, format!("K{i}")).unwrap();
        ws.write_number(r, 1, f64::from(i % 7)).unwrap();
        match i % 4 {
            0 => {}
            1 => {
                ws.write_string(r, 2, "Eksik").unwrap();
            }
            _ => {
                ws.write_string(r, 2, if i % 4 == 2 { "A" } else { "B" })
                    .unwrap();
            }
        }
    }
    let bayt = wb.save_to_buffer().unwrap();
    let mut c = yapilandirma(&bayt, "Veri", &[Id, Numeric, Categorical], 10, 10, 3);
    c.missing = MissingMethod::MeanIndicator;
    let (r, _) = atayici(&bayt, c);
    let durum = r
        .kodlama
        .variables
        .iter()
        .find(|v| v.header == "Durum")
        .unwrap();
    assert_eq!(
        durum.levels,
        [
            Duzey::Deger("A".into()),
            Duzey::Deger("B".into()),
            Duzey::Eksik
        ]
    );
    let satirlar: Vec<_> = r
        .rapor
        .satirlar
        .iter()
        .filter(|s| s.degisken == "Durum")
        .map(|s| s.duzey.clone())
        .collect();
    assert!(!satirlar.contains(&Some(Duzey::Deger("Eksik".into()))));
    assert_eq!(
        satirlar
            .iter()
            .filter(|s| **s == Some(Duzey::Eksik))
            .count(),
        1
    );
}

/// "Atanmadı" ve İngilizce karşılığı her iki dilde grup adı olarak yasaktır.
#[test]
fn atanmadi_iki_dilde_yasak() {
    assert_eq!(YASAK_GRUP_ADLARI, ["Atanmadı", "Not assigned"]);
    for ad in YASAK_GRUP_ADLARI {
        for cift in [
            (ad.to_string(), "Kontrol".to_string()),
            ("Deney".into(), ad.into()),
        ] {
            let e = etiketleri_dogrula(&cift).unwrap_err();
            assert_eq!(e.kod(), "GECERSIZ_YAPILANDIRMA", "{cift:?}");
            for dil in [Dil::Tr, Dil::En] {
                assert!(
                    e.ayrinti_dilde(dil).contains(ad),
                    "{dil:?}: {}",
                    e.ayrinti_dilde(dil)
                );
            }
        }
        // Şablon okuyucusu reddetmez: adı Gruplar adımı gösterir (proje sahibi, 28 Aralık 2026).
        let mut v: serde_json::Value =
            serde_json::from_str(&sablon_yaz(&sablon_oku(&ornek_kucuk_xlsx()).unwrap()).unwrap())
                .unwrap();
        v["grup_etiketleri"][1] = ad.into();
        let s = sablon_oku(&serde_json::to_vec(&v).unwrap()).unwrap();
        assert_eq!(s.grup_etiketleri.1, ad);
    }
}

/// `Duzey`'in JSON biçimi: düz metin ya da `{"ozel": …}`; görünen ad dile göre.
#[test]
fn duzey_json_ve_gosterim() {
    let tablo = [
        (Duzey::Deger("x".into()), serde_json::json!("x"), "x", "x"),
        (
            Duzey::Diger,
            serde_json::json!({"ozel": "diger"}),
            "Diğer",
            "Other",
        ),
        (
            Duzey::Eksik,
            serde_json::json!({"ozel": "eksik"}),
            "Eksik",
            "Missing",
        ),
        (
            Duzey::Dogru,
            serde_json::json!({"ozel": "dogru"}),
            "DOĞRU",
            "TRUE",
        ),
        (
            Duzey::Yanlis,
            serde_json::json!({"ozel": "yanlis"}),
            "YANLIŞ",
            "FALSE",
        ),
    ];
    for (d, j, tr, en) in tablo {
        assert_eq!(serde_json::to_value(&d).unwrap(), j);
        assert_eq!(serde_json::from_value::<Duzey>(j).unwrap(), d);
        assert_eq!(d.goster(Dil::Tr), tr);
        assert_eq!(d.goster(Dil::En), en);
    }
    for kotu in [
        serde_json::json!({"ozel": "baska"}),
        serde_json::json!({"ozel": "diger", "fazla": 1}),
        serde_json::json!({}),
        serde_json::json!(3),
    ] {
        assert!(
            serde_json::from_value::<Duzey>(kotu.clone()).is_err(),
            "{kotu}"
        );
    }
}

/// Tabaka etiketleri yapı taşır; metni dil kurar.
#[test]
fn tabaka_etiketi_gosterimi() {
    let d = |s: &str| Duzey::Deger(s.into());
    let tablo = [
        (TabakaEtiketi::Tum, "Tüm katılımcılar", "All participants"),
        (
            TabakaEtiketi::Kucuk,
            "Az kişili seçenekler",
            "Small categories",
        ),
        (
            TabakaEtiketi::KucukArti(vec![d("İzmir"), Duzey::Eksik]),
            "Az kişili seçenekler + İzmir × Eksik",
            "Small categories + İzmir × Missing",
        ),
        (
            TabakaEtiketi::Degerler(vec![d("A"), Duzey::Dogru]),
            "A × DOĞRU",
            "A × TRUE",
        ),
    ];
    for (e, tr, en) in tablo {
        assert_eq!(e.goster(Dil::Tr), tr);
        assert_eq!(e.goster(Dil::En), en);
        let j = serde_json::to_value(&e).unwrap();
        assert_eq!(serde_json::from_value::<TabakaEtiketi>(j).unwrap(), e);
    }
    assert_eq!(serde_json::to_value(TabakaEtiketi::Tum).unwrap(), "tum");
}

/// Eksik göstergesinin rapor satırı yapı taşır: başlık ve sütun; "Eksik: …" metni yazarken kurulur.
#[test]
fn gosterge_satiri_yapisi() {
    let b = testdata("eksik-veri.xlsx");
    let roller = [Id, Numeric, Numeric, Categorical, Unused, Unused, Unused];
    let mut c = yapilandirma(&b, "Sheet1", &roller, 8, 8, 7);
    c.p_a = AcceptanceProb::P01;
    c.missing = MissingMethod::MeanIndicator;
    let (r, _) = atayici(&b, c);
    let g: Vec<_> = r
        .rapor
        .satirlar
        .iter()
        .filter(|s| s.tur == SatirTuru::Gosterge)
        .collect();
    assert!(!g.is_empty());
    for s in g {
        assert!(!s.degisken.starts_with("Eksik"), "{}", s.degisken);
        let sutun = r
            .sayfa
            .headers
            .iter()
            .position(|h| *h == s.degisken)
            .unwrap();
        assert_eq!(
            s.gosterge,
            Some(GostergeSatiri {
                sutun: sutun as u32
            })
        );
    }
    assert!(
        r.rapor
            .satirlar
            .iter()
            .filter(|s| s.tur != SatirTuru::Gosterge)
            .all(|s| s.gosterge.is_none())
    );
}

/// Sürüm 3 dosyasının Excel'de açılıp kaydedilmiş kopyası (sentetik `ornek-kucuk` sonucu) şablon
/// ve Parametreler olarak okunur; sayfa eşlemesi ve işaretli düzeyler korunur.
#[test]
fn excel_kaydedilmis_okunur() {
    let kopya = testdata("surumler/bicim3-excel-kaydedilmis-ornek-kucuk-sonuc.xlsx");
    // Excel'e verilen dosya, dondurulmuş: bugünkü çekirdeğin çıktısıyla (sürüm dizgesiyle
    // değişir) karşılaştırılmaz.
    let ozgun = testdata("surumler/bicim3-ornek-kucuk-sonuc.xlsx");
    let ozet: String = Sha256::digest(&ozgun)
        .iter()
        .map(|x| format!("{x:02x}"))
        .collect();
    assert_eq!(
        ozet,
        "18b092e0381dec1dbea9a1255cde49f7ffe87356ad2088d54ac9b8de5466d552"
    );
    assert_eq!(sablon_oku(&kopya).unwrap(), sablon_oku(&ozgun).unwrap());
    let p = parametreler_oku(&kopya).unwrap();
    let o = parametreler_oku(&ozgun).unwrap();
    assert_eq!(p.bicim_surumu, 3);
    assert_eq!(p.sayfalar, o.sayfalar);
    assert_eq!(p.config, o.config);
    assert_eq!(p.degiskenler, o.degiskenler);
    assert_eq!(p.plan, o.plan);
    let mut kitap: Xlsx<_> = open_workbook_from_rs(Cursor::new(kopya.clone())).unwrap();
    let mut ozgun_kitap: Xlsx<_> = open_workbook_from_rs(Cursor::new(ozgun)).unwrap();
    assert_eq!(p.sayfalar.len(), 5);
    assert_eq!(kitap.sheet_names(), ozgun_kitap.sheet_names());
    for (g, ad) in &p.sayfalar {
        assert_eq!(&sayfa_bul(&kitap, *g, Some(&p.sayfalar)).unwrap(), ad);
        assert_eq!(
            kitap.worksheet_range(ad).unwrap(),
            ozgun_kitap.worksheet_range(ad).unwrap(),
            "{ad}"
        );
    }
}

/// `testdata/surumler`'deki dondurulmuş sonuç dosyaları ve girdileri (sentetik).
const ESKI_SONUCLAR: [(&str, &str); 15] = [
    ("surumler/bicim3-ornek-kucuk-sonuc.xlsx", "ornek-kucuk.xlsx"),
    (
        "surumler/bicim3-excel-kaydedilmis-ornek-kucuk-sonuc.xlsx",
        "ornek-kucuk.xlsx",
    ),
    ("surumler/v0.1.0-ornek-kucuk-sonuc.xlsx", "ornek-kucuk.xlsx"),
    ("surumler/v0.2.0-ornek-kucuk-sonuc.xlsx", "ornek-kucuk.xlsx"),
    ("surumler/v0.3.0-ornek-kucuk-sonuc.xlsx", "ornek-kucuk.xlsx"),
    ("surumler/v0.3.1-ornek-kucuk-sonuc.xlsx", "ornek-kucuk.xlsx"),
    (
        "surumler/v0.3.1-not-assigned-sonuc.xlsx",
        "ornek-kucuk.xlsx",
    ),
    (
        "surumler/v0.3.1-ozel-duzeyler-sonuc.xlsx",
        "ozel-duzeyler.xlsx",
    ),
    (
        "surumler/v0.3.1-diger-other-sonuc.xlsx",
        "surumler/v0.3.1-diger-other-girdi.xlsx",
    ),
    (
        "surumler/v0.4.0-tr-grup-group-sonuc.xlsx",
        "surumler/v0.4.0-grup-group-girdi.xlsx",
    ),
    (
        "surumler/v0.4.0-en-grup-group-sonuc.xlsx",
        "surumler/v0.4.0-grup-group-girdi.xlsx",
    ),
    (
        "surumler/v0.4.0-tabakali-60-sonuc.xlsx",
        "tabakali-600.xlsx",
    ),
    // Görev 20d: gösterge senaryosu (Türkçe ve İngilizce ikiz).
    (
        "surumler/v0.4.0-gosterge-sonuc.xlsx",
        "surumler/v0.4.0-gosterge-girdi.xlsx",
    ),
    (
        "surumler/v0.4.0-en-gosterge-sonuc.xlsx",
        "surumler/v0.4.0-en-gosterge-girdi.xlsx",
    ),
    // Görev 20d: `tabakali_60`'ın İngilizce ikizi (evet_hayir_en).
    (
        "surumler/v0.4.0-en-tabakali-60-sonuc.xlsx",
        "surumler/v0.4.0-en-tabakali-60-girdi.xlsx",
    ),
];

/// Dosyadaki yapılandırmayla atamayı bugünkü çekirdekte, dosyanın `bicim_surumu`'nun kuralıyla
/// yeniden üretir.
fn yeniden_uret(girdi: &[u8], p: &SonucParametreleri) -> AllocationResult {
    let mut a = Allocator::surumle(girdi, p.config.clone(), p.bicim_surumu).unwrap();
    while !a.step(100_000).unwrap().accepted {}
    a.finish().unwrap()
}

/// Atama bit düzeyinde aynı: gruplar, kabul edilen çekim ve M'nin bitleri.
fn atama_ayni(ad: &str, r: &AllocationResult, p: &SonucParametreleri) {
    assert_eq!(r.atama.gruplar, p.atama.gruplar, "{ad}");
    assert_eq!(r.atama.cekim, p.atama.cekim, "{ad}");
    assert_eq!(r.atama.m.to_bits(), p.atama.m.to_bits(), "{ad}");
}

/// Genel ilke (spec §4.3): atamayı etkileyen hiçbir değişiklik eski sürüm dosyalarının yeniden
/// üretimini değiştiremez. `testdata/surumler/`'deki her sonuç dosyasının yapılandırması bugünkü
/// çekirdekte aynı atamayı verir.
#[test]
fn eski_surum_atamalari_ayni_uretilir() {
    for (ad, girdi_adi) in ESKI_SONUCLAR {
        let girdi = testdata(girdi_adi);
        let p = parametreler_oku(&testdata(ad)).unwrap_or_else(|e| panic!("{ad}: {e}"));
        assert_eq!(p.girdi_sha256, girdi_ozeti(&girdi), "{ad}");
        let r = yeniden_uret(&girdi, &p);
        atama_ayni(ad, &r, &p);
        assert_eq!(r.plan, p.plan, "{ad}");
        assert_eq!(r.kodlama.variables, p.degiskenler, "{ad}");
    }
}

/// v0.3.1 ve öncesi yalnızca "Atanmadı" grup adını reddediyordu: grubunun adı "Not assigned"
/// olan sürüm 1–2 dosyasının ataması yeniden üretilir. "Atanmadı" her sürümde, "Not assigned"
/// sürüm 3'te reddedilir. Dosyalar sentetiktir (fikstürün JSON'unda grup adı değiştirilir).
#[test]
fn eski_surum_not_assigned_grubu_ayni_uretilir() {
    let girdi = testdata("ornek-kucuk.xlsx");
    for (ad, surum) in [
        ("surumler/v0.3.0-ornek-kucuk-sonuc.xlsx", 1),
        ("surumler/v0.3.1-ornek-kucuk-sonuc.xlsx", 2),
    ] {
        let mut v = makine_json(&testdata(ad));
        v["config"]["group_labels"] = serde_json::json!(["Not assigned", "Kontrol"]);
        let p = parametreler_oku(&parametreler_kitabi(&v)).unwrap();
        assert_eq!(p.bicim_surumu, surum, "{ad}");
        assert_eq!(p.config.group_labels.0, "Not assigned", "{ad}");
        let r = yeniden_uret(&girdi, &p);
        atama_ayni(ad, &r, &p);

        let red = |etiket: &str, surum: u32| {
            let mut c = p.config.clone();
            c.group_labels.0 = etiket.into();
            kod(Allocator::surumle(&girdi, c, surum))
        };
        assert_eq!(red("Atanmadı", surum), "GECERSIZ_YAPILANDIRMA", "{ad}");
        assert_eq!(red("Not assigned", 3), "GECERSIZ_YAPILANDIRMA", "{ad}");
    }
}

/// v0.3.1 dosyası (sürüm 2): dengelenen seçenekli sütunda gerçek "Eksik" ve "Diğer" değerleri,
/// boş hücreler; tabaka sütununda metin "DOĞRU"/"YANLIŞ". Veride işaretli düzeyin adıyla birebir
/// (kırpıldıktan sonra, büyük/küçük harfe duyarlı) aynı yazılmış metin o düzeye katılır; v0.4.0
/// atamayı bit düzeyinde aynı üretir.
#[test]
fn v031_ozel_duzeyler_ayni_uretilir() {
    let ad = "surumler/v0.3.1-ozel-duzeyler-sonuc.xlsx";
    let girdi = testdata("ozel-duzeyler.xlsx");
    let p = parametreler_oku(&testdata(ad)).unwrap();
    assert_eq!(p.bicim_surumu, 2);
    let d = |s: &str| Duzey::Deger(s.into());
    let durum = p.degiskenler.iter().find(|v| v.header == "Durum").unwrap();
    // "Eksik", " Eksik " ve boş hücreler tek düzey; "eksik" ayrı; "Diğer" birleştirme hedefine
    // katılır; İngilizce adlar sürüm 2'de değerdir.
    assert_eq!(
        durum.levels,
        [
            d("Evet"),
            d("Hayır"),
            d("Missing"),
            d("Other"),
            d("eksik"),
            Duzey::Diger,
            Duzey::Eksik
        ]
    );
    let yanit = p.degiskenler.iter().find(|v| v.header == "Yanıt").unwrap();
    assert_eq!(
        yanit.levels,
        [
            Duzey::Dogru,
            Duzey::Yanlis,
            d("TRUE"),
            d("FALSE"),
            Duzey::Eksik
        ]
    );
    let r = yeniden_uret(&girdi, &p);
    atama_ayni(ad, &r, &p);
    assert_eq!(r.plan, p.plan);
    assert_eq!(r.kodlama.variables, p.degiskenler);
}

/// Aynı veri ve yapılandırma: sürüm 3'te İngilizce adlar ("Missing", "Other", "TRUE", "FALSE")
/// da ilgili işaretli düzeye katılır; sürüm 2'de katılmaz (değerdir). Kural arayüzün diline
/// bağlı değildir.
#[test]
fn surum3_ingilizce_adlar_katilir() {
    let girdi = testdata("ozel-duzeyler.xlsx");
    let p = parametreler_oku(&testdata("surumler/v0.3.1-ozel-duzeyler-sonuc.xlsx")).unwrap();
    let sayfa = parse_sheet(&girdi, &p.config.sheet, p.config.header_row).unwrap();
    let d = |s: &str| Duzey::Deger(s.into());
    let duzeyler = |surum: u32, dil: Dil| {
        let mut c = p.config.clone();
        c.dil = dil;
        let (m, _) = encode_surumle(&sayfa, &c, surum).unwrap();
        let bul = |b: &str| {
            let v = m.variables.iter().find(|v| v.header == b).unwrap();
            v.levels.clone()
        };
        (bul("Durum"), bul("Yanıt"))
    };
    for dil in [Dil::Tr, Dil::En] {
        let (durum, yanit) = duzeyler(2, dil);
        assert_eq!(
            durum,
            [
                d("Evet"),
                d("Hayır"),
                d("Missing"),
                d("Other"),
                d("eksik"),
                Duzey::Diger,
                Duzey::Eksik
            ],
            "{dil:?}"
        );
        assert_eq!(
            yanit,
            [
                Duzey::Dogru,
                Duzey::Yanlis,
                d("TRUE"),
                d("FALSE"),
                Duzey::Eksik
            ],
            "{dil:?}"
        );
        let (durum, yanit) = duzeyler(3, dil);
        assert_eq!(
            durum,
            [
                d("Evet"),
                d("Hayır"),
                d("eksik"),
                Duzey::Diger,
                Duzey::Eksik
            ],
            "{dil:?}"
        );
        assert_eq!(
            yanit,
            [Duzey::Dogru, Duzey::Yanlis, Duzey::Eksik],
            "{dil:?}"
        );
    }
    // Sayılar (sürüm 3): Eksik = 5 boş + 4 "Eksik" + 5 " Eksik " + 5 "Missing"; Diğer = 4
    // "Diğer" + 5 "Other" + "Belki" + "Bilmiyorum".
    let (m, _) = encode_surumle(&sayfa, &p.config, 3).unwrap();
    let durum = m.variables.iter().find(|v| v.header == "Durum").unwrap();
    let k = durum.source as usize;
    let anahtarlar: Vec<Option<Duzey>> = sayfa
        .rows
        .iter()
        .map(|r| equiset_core::level_key(&equiset_core::interpret(&r.cells[k])))
        .collect();
    let t = build_levels(&anahtarlar, &p.config.columns[k].merges, true).unwrap();
    assert_eq!(t.order, durum.levels);
    assert_eq!(t.counts, [15, 10, 5, 11, 19]);
}

/// `metin::TANINAN`'ın işaretli düzey satırları: yazılan her ad iki dilde de geri okunur
/// (sürüm 3); sürüm 1–2'de yalnızca Türkçe ad.
#[test]
fn isaretli_duzey_adlari_geri_okunur() {
    use equiset_core::{Value, level_key_surumle};
    for duzey in [Duzey::Diger, Duzey::Eksik, Duzey::Dogru, Duzey::Yanlis] {
        for dil in [Dil::Tr, Dil::En] {
            let metin = Value::Text(duzey.goster(dil).into_owned());
            assert_eq!(level_key_surumle(&metin, 3), Some(duzey.clone()), "{dil:?}");
            assert_eq!(level_key(&metin), Some(duzey.clone()), "{dil:?}");
            let eski = if dil == Dil::Tr {
                duzey.clone()
            } else {
                Duzey::Deger(duzey.goster(dil).into_owned())
            };
            for surum in [1, 2] {
                assert_eq!(
                    level_key_surumle(&metin, surum),
                    Some(eski.clone()),
                    "{dil:?}"
                );
            }
        }
    }
}
