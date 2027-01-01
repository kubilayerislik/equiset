//! Türkçe ve İngilizce sonuç dosyaları birbirinin şablonu olarak okunur (spec §11 kapısı; plan
//! Görev 13): TR→TR, TR→EN, EN→TR, EN→EN. Bir dildeki sonuç dosyası şablon olarak okunur, öteki (ya da
//! aynı) dilin arayüzünde aynı dosyaya uygulanır, atanır ve yeni dosya yeniden şablon olarak okunur.
//! Ayarlar aynıdır; yalnızca varsayılan grup adları arayüzün diline uyar (spec §12/4). Şablon
//! dosyanın dilini taşımaz (spec §4.1).

mod altin_senaryolari;

use altin_senaryolari::{KAPALI, KAPALI_SAYFA, ata, dilde, kapali_yapilandirma};
use equiset_core::io::sonuc::sonuc_yaz;
use equiset_core::{
    AllocationConfig, ColumnSpec, Dil, EslesmeDurumu, Sablon, analyze_sheet, dile_uyan_etiketler,
    sablon_eslestir, sablon_oku,
};

/// Kapalı bilgiler senaryosu; Şehir açık ve nadir seçenekleri "Diğer"e birleştirilmiş (şablonda
/// işaretli düzey: `{"ozel": "diger"}`).
fn kapali_birlestirmeli() -> (&'static [u8], &'static str, AllocationConfig) {
    let mut c = kapali_yapilandirma(KAPALI);
    let sema = analyze_sheet(KAPALI, KAPALI_SAYFA, 1).unwrap();
    let sehir = sema.columns.iter().find(|s| s.header == "Şehir").unwrap();
    let birlestirme = sehir
        .rare_merge
        .clone()
        .expect("Şehir'de nadir seçenek önerisi");
    let s = c.columns.iter_mut().find(|s| s.header == "Şehir").unwrap();
    s.dengelensin = true;
    s.merges = vec![birlestirme];
    (KAPALI, KAPALI_SAYFA, c)
}

/// Kapalı bilgiler senaryosu, özel grup adlarıyla (adlar iki dilde olduğu gibi kalır). Senaryonun
/// yapılandırması arayüzün yolundan kurulur (türler dosyanın önerisinden): şablon eşleştirmesi
/// kapalı sütunların türünü de dosyanın önerisiyle çözer.
fn kapali_ozel_adli() -> (&'static [u8], &'static str, AllocationConfig) {
    let mut c = kapali_yapilandirma(KAPALI);
    c.group_labels = ("Uygulama".into(), "Karşılaştırma".into());
    (KAPALI, KAPALI_SAYFA, c)
}

/// Şablonun dosyaya `dil` arayüzünde uygulanması: arayüzün eşleştirmeden kurduğu yapılandırma.
/// Grup büyüklükleri, tohum ve girdi bilgileri şablonda yoktur; `temel`den alınır.
fn uygula(
    sablon: &Sablon,
    bayt: &[u8],
    sayfa: &str,
    temel: &AllocationConfig,
    dil: Dil,
) -> AllocationConfig {
    let sema = analyze_sheet(bayt, sayfa, 1).unwrap();
    let e = sablon_eslestir(sablon, &sema);
    assert!(e.dosyada_olmayan.is_empty(), "{:?}", e.dosyada_olmayan);
    assert!(
        e.bulunamayan_duzeyler.is_empty(),
        "{:?}",
        e.bulunamayan_duzeyler
    );
    assert!(e.kimlik_cakismasi.is_none());
    assert!(
        e.sutunlar.iter().all(|s| s.durum == EslesmeDurumu::Eslesen),
        "{:?}",
        e.sutunlar
    );
    AllocationConfig {
        kimlik_sutunu: e.kimlik_sutunu,
        columns: e
            .sutunlar
            .iter()
            .map(|s| ColumnSpec {
                index: s.index,
                header: s.baslik.clone(),
                tur: s.tur,
                dengelensin: s.dengelensin,
                esit_dagit: s.esit_dagit,
                merges: s.birlestirmeler.clone(),
                ondalik_ayirici: s.ondalik_ayirici,
                apa_goster: s.apa_goster,
            })
            .collect(),
        group_labels: dile_uyan_etiketler(&e.grup_etiketleri, dil),
        p_a: e.p_a,
        alfa: e.alfa,
        missing: e.eksik,
        dil,
        ..temel.clone()
    }
}

/// Şablonun grup adları `dil`e uydurulmuş hâli (varsayılan çift dile uyar, özel adlar kalır).
fn adlari_uydur(s: &Sablon, dil: Dil) -> Sablon {
    Sablon {
        grup_etiketleri: dile_uyan_etiketler(&s.grup_etiketleri, dil),
        ..s.clone()
    }
}

/// X dilindeki sonuç dosyası → şablon → Y dilinin arayüzünde uygulama → Y dilindeki sonuç dosyası
/// → şablon.
fn yon(senaryo: (&'static [u8], &'static str, AllocationConfig), x: Dil, y: Dil) {
    let (bayt, sayfa, temel) = senaryo;
    let c_x = dilde(&temel, x);
    let r_x = ata("x", bayt, c_x.clone());
    let xlsx_x = sonuc_yaz(&r_x).unwrap();
    let s_x = sablon_oku(&xlsx_x).unwrap_or_else(|e| panic!("{x:?} dosyası şablon olmadı: {e}"));
    assert_eq!(s_x, Sablon::yapilandirmadan(&c_x, c_x.alfa), "{x:?}");

    // Uygulanan ayarlar X'in ayarlarıdır; yalnızca dil ve varsayılan grup adları Y'ye uyar.
    let c_y = uygula(&s_x, bayt, sayfa, &temel, y);
    assert_eq!(c_y, dilde(&c_x, y), "{x:?}→{y:?}");

    let r_y = ata("y", bayt, c_y);
    assert_eq!(r_x.atama, r_y.atama, "{x:?}→{y:?}: atama dilden bağımsız");
    let xlsx_y = sonuc_yaz(&r_y).unwrap();
    let s_y = sablon_oku(&xlsx_y).unwrap_or_else(|e| panic!("{y:?} dosyası şablon olmadı: {e}"));
    assert_eq!(s_y, adlari_uydur(&s_x, y), "{x:?}→{y:?}");
    // Geri yön: Y'nin şablonu X'in arayüzünde X'in ayarlarını verir.
    assert_eq!(uygula(&s_y, bayt, sayfa, &temel, x), c_x, "{y:?}→{x:?}");
}

const YONLER: [(Dil, Dil); 4] = [
    (Dil::Tr, Dil::Tr),
    (Dil::Tr, Dil::En),
    (Dil::En, Dil::Tr),
    (Dil::En, Dil::En),
];

#[test]
fn dort_yon_birlestirmeli_varsayilan_adli() {
    for (x, y) in YONLER {
        yon(kapali_birlestirmeli(), x, y);
    }
}

#[test]
fn dort_yon_ozel_adli() {
    for (x, y) in YONLER {
        let (bayt, sayfa, c) = kapali_ozel_adli();
        let ozel = c.group_labels.clone();
        yon((bayt, sayfa, c.clone()), x, y);
        // Özel adlar iki dilin dosyasında ve şablonunda olduğu gibi kalır.
        let xlsx = sonuc_yaz(&ata("ozel", bayt, dilde(&c, y))).unwrap();
        assert_eq!(sablon_oku(&xlsx).unwrap().grup_etiketleri, ozel, "{y:?}");
    }
}

/// Şablondaki işaretli düzey (Diğer) dosyanın dilinden bağımsızdır: iki dilin dosyasından okunan
/// şablonun birleştirmesi aynıdır, düzey adı metin olarak değil yapı olarak taşınır.
#[test]
fn isaretli_duzey_iki_dilin_sablonunda_ayni() {
    let (bayt, _, c) = kapali_birlestirmeli();
    let sablon =
        |dil: Dil| sablon_oku(&sonuc_yaz(&ata("k", bayt, dilde(&c, dil))).unwrap()).unwrap();
    let (tr, en) = (sablon(Dil::Tr), sablon(Dil::En));
    let birlestirme = |s: &Sablon| {
        s.sutunlar
            .iter()
            .find(|x| x.baslik == "Şehir")
            .unwrap()
            .birlestirmeler
            .clone()
    };
    assert_eq!(birlestirme(&tr), birlestirme(&en));
    assert_eq!(birlestirme(&tr)[0].to, equiset_core::Duzey::Diger);
    assert_eq!(adlari_uydur(&tr, Dil::En), en);
}
