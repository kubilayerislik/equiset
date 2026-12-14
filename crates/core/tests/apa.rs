//! APA tablo modeli ve grafik değerleri (sentetik veri).

mod senaryolar;

use equiset_core::Role::{Categorical, Id, Numeric, Stratum, Unused};
use equiset_core::apa::ApaBicimi::{En, TrNokta, TrVirgul};
use equiset_core::apa::{
    ApaBicimi, ApaTablosu, Hucre, Parca, apa_tablosu, grafik_degerleri, p_degeri, sayi, yuzde,
};
use equiset_core::{
    AcceptanceProb, AllocationResult, Grup, MissingMethod, Ozet, Role, SatirTuru, Uyari,
};
use rust_xlsxwriter::Workbook;
use senaryolar::{atayici, testdata, yapilandirma};

const BICIMLER: [ApaBicimi; 3] = [TrVirgul, TrNokta, En];

fn metin(h: &Hucre) -> String {
    h.iter().map(|p| p.metin.as_str()).collect()
}

fn italik_var(h: &Hucre, m: &str) -> bool {
    h.iter().any(|p| p.metin == m && p.italik && !p.ust_simge)
}

fn kucuk_etiketli(etiketler: (&str, &str)) -> AllocationResult {
    let b = testdata("ornek-kucuk.xlsx");
    let roller = [Id, Numeric, Categorical, Unused, Unused, Unused];
    let mut c = yapilandirma(&b, "Katılımcılar", &roller, 10, 10, 1);
    c.group_labels = (etiketler.0.into(), etiketler.1.into());
    atayici(&b, c).0
}

fn kucuk() -> AllocationResult {
    kucuk_etiketli(("Deney", "Kontrol"))
}

fn tabakali() -> AllocationResult {
    let b = testdata("tabakali-600.xlsx");
    let roller = [
        Id, Numeric, Numeric, Numeric, Unused, Unused, Stratum, Unused,
    ];
    let mut c = yapilandirma(&b, "Sheet1", &roller, 50, 50, 20_261_211);
    c.p_a = AcceptanceProb::P01;
    atayici(&b, c).0
}

fn eksik(yontem: MissingMethod) -> AllocationResult {
    let b = testdata("eksik-veri.xlsx");
    let roller = [Id, Numeric, Numeric, Categorical, Unused, Unused, Unused];
    let mut c = yapilandirma(&b, "Sheet1", &roller, 8, 8, 7);
    c.p_a = AcceptanceProb::P01;
    c.missing = yontem;
    atayici(&b, c).0
}

/// Kimlik, Sabit (herkeste 5), Gelir (binlikli), Puan; 24 kişi, 10/10.
fn sabit_girdisi() -> AllocationResult {
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    for (j, b) in ["Kimlik", "Sabit", "Gelir", "Puan"].iter().enumerate() {
        ws.write_string(0, j as u16, *b).unwrap();
    }
    for i in 0..24u32 {
        let r = i + 1;
        ws.write_string(r, 0, format!("K{i:02}")).unwrap();
        ws.write_number(r, 1, 5.0).unwrap();
        ws.write_number(r, 2, 18_000.0 + f64::from((i * 13) % 24) * 37.25)
            .unwrap();
        ws.write_number(r, 3, f64::from((i * 7) % 11) + 0.5)
            .unwrap();
    }
    let b = wb.save_to_buffer().unwrap();
    let c = yapilandirma(&b, "Sheet1", &[Id, Numeric, Numeric, Numeric], 10, 10, 5);
    atayici(&b, c).0
}

/// Seyrek kategorikler: Fisher (Ikili) ve permütasyon (Uclu) testleri, sabit sütun, eksikler.
fn seyrek() -> AllocationResult {
    let b = senaryolar::seyrek_xlsx();
    let roller = [
        Id,
        Numeric,
        Numeric,
        Categorical,
        Categorical,
        Categorical,
        Categorical,
    ];
    atayici(
        &b,
        yapilandirma(&b, "Sheet1", &roller, 16, 16, senaryolar::TOHUM),
    )
    .0
}

fn atanmayan(r: &AllocationResult) -> usize {
    let grupta = r
        .atama
        .gruplar
        .iter()
        .filter(|g| matches!(g, Grup::Deney | Grup::Kontrol))
        .count();
    r.sayfa.rows.len() - grupta
}

fn satir_bul<'a>(t: &'a ApaTablosu, ad: &str) -> (usize, &'a [Hucre; 6]) {
    t.satirlar
        .iter()
        .enumerate()
        .find(|(_, s)| metin(&s.hucreler[0]) == ad)
        .map(|(i, s)| (i, &s.hucreler))
        .unwrap_or_else(|| panic!("satır yok: {ad}"))
}

/// Tablonun bütün hücre metinleri.
fn butun_metinler(t: &ApaTablosu) -> Vec<String> {
    let mut v = vec![metin(&t.numara), metin(&t.baslik), metin(&t.not)];
    v.extend(t.ust_baslik.iter().map(metin));
    v.extend(t.alt_baslik.iter().map(metin));
    v.extend(t.dipnotlar.iter().map(metin));
    for s in &t.satirlar {
        v.extend(s.hucreler.iter().map(metin));
    }
    v
}

#[test]
fn ornek_kucuk_tr_virgul() {
    let r = kucuk();
    let t = apa_tablosu(&r, TrVirgul);
    let rap = &r.rapor.satirlar;
    let say = |tur: SatirTuru| rap.iter().filter(|s| s.tur == tur).count();
    let mut kategorik: Vec<&str> = rap
        .iter()
        .filter(|s| s.tur == SatirTuru::Duzey)
        .map(|s| s.degisken.as_str())
        .collect();
    kategorik.dedup();
    assert!(!kategorik.is_empty());
    assert_eq!(
        t.satirlar.len(),
        say(SatirTuru::Sayisal)
            + say(SatirTuru::Gosterge)
            + say(SatirTuru::Duzey)
            + kategorik.len()
    );

    assert_eq!(metin(&t.numara), "Tablo 1");
    assert_eq!(
        metin(&t.baslik),
        "Deney ve Kontrol Gruplarının Başlangıç Özellikleri"
    );
    assert!(t.baslik.iter().all(|p| p.italik));
    let ust: Vec<String> = t.ust_baslik.iter().map(metin).collect();
    assert_eq!(ust, ["", "Deney", "Kontrol", "", "", ""]);
    let alt: Vec<String> = t.alt_baslik.iter().map(metin).collect();
    let n_t = r.rapor.genel.n_t;
    let n_c = r.rapor.genel.n_c;
    assert_eq!(
        alt,
        [
            "Değişken".to_string(),
            format!("(n = {n_t})"),
            format!("(n = {n_c})"),
            "Test".into(),
            "p".into(),
            "SMD".into()
        ]
    );
    assert!(italik_var(&t.alt_baslik[1], "n") && italik_var(&t.alt_baslik[2], "n"));
    assert!(italik_var(&t.alt_baslik[4], "p"));

    // İlk sayısal satır.
    let s = rap.iter().find(|s| s.tur == SatirTuru::Sayisal).unwrap();
    let (_, h) = satir_bul(&t, &format!("{}, M (SD)", s.degisken));
    assert!(italik_var(&h[0], "M") && italik_var(&h[0], "SD"));
    for (ozet, hucre) in [(&s.deney, &h[1]), (&s.kontrol, &h[2])] {
        let Ozet::Sayisal { ortalama, ss, .. } = ozet else {
            panic!("sayısal özet değil")
        };
        assert_eq!(
            metin(hucre),
            format!(
                "{} ({})",
                sayi(*ortalama, 2, TrVirgul),
                sayi(*ss, 2, TrVirgul)
            )
        );
    }
    let test = s.test.as_ref().unwrap();
    assert!(italik_var(&h[3], "t"));
    assert_eq!(
        metin(&h[3]),
        format!(
            "t({}) = {}",
            sayi(test.df, 2, TrVirgul),
            sayi(test.istatistik, 2, TrVirgul)
        )
    );
    assert_eq!(metin(&h[4]), p_degeri(test.p, TrVirgul));
    assert_eq!(metin(&h[5]), sayi(s.smd, 2, TrVirgul));

    // Kategorik değişken: değişken satırı ve girintili seçenekler.
    let ad = kategorik[0];
    let (i, h) = satir_bul(&t, ad);
    assert!(!t.satirlar[i].girinti);
    assert!(h[1].is_empty() && h[2].is_empty() && h[5].is_empty());
    assert!(!h[3].is_empty() && !h[4].is_empty());
    let secenekler: Vec<_> = rap
        .iter()
        .filter(|s| s.tur == SatirTuru::Duzey && s.degisken == ad)
        .collect();
    let ilk = secenekler[0].test.as_ref().unwrap();
    assert_eq!(metin(&h[4]), p_degeri(ilk.p, TrVirgul));
    for (j, sec) in secenekler.iter().enumerate() {
        let satir = &t.satirlar[i + 1 + j];
        assert!(satir.girinti);
        let h = &satir.hucreler;
        assert_eq!(
            metin(&h[0]),
            format!("{}, n (%)", sec.duzey.as_deref().unwrap())
        );
        assert!(italik_var(&h[0], "n"));
        let Ozet::Oran { sayi: k, oran, .. } = &sec.deney else {
            panic!("oran değil")
        };
        assert_eq!(
            metin(&h[1]),
            format!(
                "{} ({})",
                sayi(Some(f64::from(*k)), 0, TrVirgul),
                yuzde(*oran, TrVirgul)
            )
        );
        assert!(h[3].is_empty() && h[4].is_empty());
        assert_eq!(metin(&h[5]), sayi(sec.smd, 2, TrVirgul));
    }

    // Not.
    assert_eq!(t.not[0].metin, "Not.");
    assert!(t.not[0].italik);
    let not = metin(&t.not);
    assert!(
        not.starts_with("Not. SMD = standartlaştırılmış ortalama farkı (Deney \u{2212} Kontrol). SMD > 0: Deney grubunda daha yüksek. Sürekli değişkenler Welch t testiyle, kategorik değişkenler ki-kare testiyle karşılaştırılmıştır."),
        "{not}"
    );
    assert!(italik_var(&t.not, "t") && italik_var(&t.not, "p"));
    assert!(not.contains(
        " Gruplar yeniden rastgeleleme ile oluşturulduğundan p değerleri betimleyicidir; denge için SMD'ye bakılmalıdır."
    ));
    let k = atanmayan(&r);
    assert_eq!(
        not.contains(&format!(
            "Gruplara alınmayan {k} kişi tabloya dahil değildir."
        )),
        k > 0
    );
    assert!(t.dipnotlar.is_empty());

    let en = metin(&apa_tablosu(&r, En).not);
    assert!(
        en.starts_with("Note. SMD = standardized mean difference (Deney \u{2212} Kontrol). SMD > 0 indicates higher values in the Deney group. Continuous variables were compared with Welch's t test and categorical variables with the chi-square test."),
        "{en}"
    );
}

#[test]
fn tabakali_600_etkin() {
    let r = tabakali();
    assert!(r.plan.etkin);
    assert!(!r.uyarilar.contains(&Uyari::TabakalamaKapali));
    let tabaka = r
        .config
        .columns
        .iter()
        .find(|c| c.role == Role::Stratum)
        .unwrap()
        .header
        .clone();
    for (b, dipnot) in [
        (
            TrVirgul,
            " Bu değişkenin her seçeneği gruplara birebir eşit dağıtılmıştır.",
        ),
        (
            En,
            " Each category of this variable was distributed equally between the groups.",
        ),
    ] {
        let t = apa_tablosu(&r, b);
        let (_, h) = satir_bul(&t, &format!("{tabaka}a"));
        assert_eq!(
            h[0],
            vec![
                Parca {
                    metin: tabaka.clone(),
                    italik: false,
                    ust_simge: false
                },
                Parca {
                    metin: "a".into(),
                    italik: false,
                    ust_simge: true
                }
            ]
        );
        assert_eq!(t.dipnotlar.len(), 1);
        assert!(t.dipnotlar[0][0].ust_simge && t.dipnotlar[0][0].metin == "a");
        assert_eq!(metin(&t.dipnotlar[0]), format!("a{dipnot}"));
        let not = metin(&t.not);
        assert!(!not.contains("Birebir eşit dağıtım yapılamadı."));
        assert!(!not.contains("Exact equal allocation"));
    }

    // Çökme: dipnot yok, Not'ta tek cümle.
    let r = senaryolar::cokme();
    assert!(r.uyarilar.contains(&Uyari::TabakalamaKapali));
    for (b, cumle) in [
        (TrVirgul, " Birebir eşit dağıtım yapılamadı."),
        (En, " Exact equal allocation was not possible."),
    ] {
        let t = apa_tablosu(&r, b);
        assert!(t.dipnotlar.is_empty());
        assert!(
            t.satirlar
                .iter()
                .all(|s| s.hucreler.iter().flatten().all(|p| !p.ust_simge))
        );
        assert!(metin(&t.not).contains(cumle), "{}", metin(&t.not));
    }
}

#[test]
fn eksik_veri_disarida() {
    let r = eksik(MissingMethod::ExcludeRows);
    let k = atanmayan(&r);
    assert!(k > 0);
    let tr = metin(&apa_tablosu(&r, TrVirgul).not);
    assert!(
        tr.ends_with(&format!(
            " Gruplara alınmayan {k} kişi tabloya dahil değildir."
        )),
        "{tr}"
    );
    let en = metin(&apa_tablosu(&r, En).not);
    assert!(
        en.ends_with(&format!(
            " {k} unassigned participants are not included in the table."
        )),
        "{en}"
    );
    let t = apa_tablosu(&r, TrVirgul);
    assert!(
        t.satirlar
            .iter()
            .all(|s| !metin(&s.hucreler[0]).starts_with("Eksik, "))
    );
}

#[test]
fn eksik_veri_ortalama() {
    let r = eksik(MissingMethod::MeanIndicator);
    let rap = &r.rapor.satirlar;
    let gostergeli: Vec<&str> = rap
        .iter()
        .filter(|s| s.tur == SatirTuru::Gosterge)
        .map(|s| s.degisken.strip_prefix("Eksik: ").unwrap())
        .collect();
    assert!(!gostergeli.is_empty());
    for (b, etiket) in [(TrVirgul, "Eksik, n (%)"), (En, "Missing, n (%)")] {
        let t = apa_tablosu(&r, b);
        // Kategorik değişkenin "Eksik" seçeneği de "Eksik, n (%)" yazılır; gösterge satırı
        // ise sayısal satırın hemen altındadır.
        let eksik_satirlari = t
            .satirlar
            .windows(2)
            .filter(|w| {
                metin(&w[0].hucreler[0]).ends_with(", M (SD)") && metin(&w[1].hucreler[0]) == etiket
            })
            .count();
        assert_eq!(eksik_satirlari, gostergeli.len());
        for s in rap.iter().filter(|s| s.tur == SatirTuru::Sayisal) {
            let (i, _) = satir_bul(&t, &format!("{}, M (SD)", s.degisken));
            let sonraki = t.satirlar.get(i + 1).map(|x| metin(&x.hucreler[0]));
            let var = gostergeli.contains(&s.degisken.as_str());
            assert_eq!(sonraki.as_deref() == Some(etiket), var, "{}", s.degisken);
            if var {
                let g = rap
                    .iter()
                    .find(|x| x.degisken == format!("Eksik: {}", s.degisken))
                    .unwrap();
                let satir = &t.satirlar[i + 1];
                assert!(satir.girinti);
                assert!(satir.hucreler[3].is_empty() && satir.hucreler[4].is_empty());
                assert_eq!(metin(&satir.hucreler[5]), sayi(g.smd, 2, b));
                let Ozet::Oran { sayi: k, oran, .. } = &g.kontrol else {
                    panic!()
                };
                assert_eq!(
                    metin(&satir.hucreler[2]),
                    format!("{} ({})", sayi(Some(f64::from(*k)), 0, b), yuzde(*oran, b))
                );
            }
        }
    }
}

#[test]
fn en_bicimi() {
    let r = tabakali();
    let en = apa_tablosu(&r, En);
    assert_eq!(metin(&en.numara), "Table 1");
    assert_eq!(metin(&en.alt_baslik[0]), "Variable");
    assert_eq!(
        metin(&en.baslik),
        "Baseline Characteristics of the Deney and Kontrol Groups"
    );
    let mut p_sayisi = 0;
    for s in &en.satirlar {
        let p = metin(&s.hucreler[4]);
        if !p.is_empty() {
            p_sayisi += 1;
            assert!(
                p == "—" || p.starts_with('.') || p == "< .001" || p == "> .99",
                "{p}"
            );
        }
    }
    assert!(p_sayisi > 0);

    // Binlik ayırıcı: Gelir ≈ 18.000+.
    let r = sabit_girdisi();
    let gelir = r
        .rapor
        .satirlar
        .iter()
        .find(|s| s.degisken == "Gelir")
        .unwrap();
    let Ozet::Sayisal {
        ortalama: Some(m), ..
    } = gelir.deney
    else {
        panic!()
    };
    let beklenen = |b| sayi(Some(m), 2, b);
    assert!(beklenen(En).contains(',') && beklenen(En).contains('.'));
    for b in BICIMLER {
        let t = apa_tablosu(&r, b);
        let (_, h) = satir_bul(&t, "Gelir, M (SD)");
        assert!(metin(&h[1]).starts_with(&format!("{} (", beklenen(b))));
    }
    assert!(beklenen(TrVirgul).starts_with("18.") || beklenen(TrVirgul).starts_with("19."));
    assert!(beklenen(En).starts_with("18,") || beklenen(En).starts_with("19,"));

    // Türkçe noktalı: Türkçe metin, noktalı sayılar.
    let r = tabakali();
    let tn = apa_tablosu(&r, TrNokta);
    assert_eq!(metin(&tn.numara), "Tablo 1");
    assert_eq!(metin(&tn.alt_baslik[0]), "Değişken");
    let s = r
        .rapor
        .satirlar
        .iter()
        .find(|s| s.tur == SatirTuru::Sayisal)
        .unwrap();
    let (_, h) = satir_bul(&tn, &format!("{}, M (SD)", s.degisken));
    assert_eq!(metin(&h[5]), sayi(s.smd, 2, TrNokta));
    assert!(metin(&h[1]).contains('.'));
    assert!(metin(&tn.not).starts_with("Not. "));
}

#[test]
fn fisher_ve_permutasyon() {
    let r = seyrek();
    let tr = apa_tablosu(&r, TrVirgul);
    let en = apa_tablosu(&r, En);
    let testler: Vec<String> = tr.satirlar.iter().map(|s| metin(&s.hucreler[3])).collect();
    assert!(
        testler.iter().any(|x| x == "Fisher kesin testi"),
        "{testler:?}"
    );
    assert!(
        testler
            .iter()
            .any(|x| x.starts_with("χ²(") && x.ends_with("), permütasyon")),
        "{testler:?}"
    );
    let en_testler: Vec<String> = en.satirlar.iter().map(|s| metin(&s.hucreler[3])).collect();
    assert!(en_testler.iter().any(|x| x == "Fisher's exact test"));
    assert!(en_testler.iter().any(|x| x.ends_with("), permutation")));
    let not = metin(&tr.not);
    assert!(not.contains(
        " Beklenen frekansı 5'in altında hücre bulunan 2 × 2 tablolarda Fisher kesin testi kullanılmıştır."
    ));
    assert!(not.contains(" Büyük tablolarda p değeri 10.000 permütasyonla hesaplanmıştır."));
    let not = metin(&en.not);
    assert!(not.contains(
        " Fisher's exact test was used for 2 × 2 tables with expected cell frequencies below 5."
    ));
    assert!(not.contains(" For larger tables, p values were computed with 10,000 permutations."));
    // Ki-kare yoksa (ornek-kucuk) Fisher/permütasyon cümlesi yok ya da varsa testle uyumlu.
    for r in [kucuk(), tabakali()] {
        let t = apa_tablosu(&r, TrVirgul);
        let fisher = t
            .satirlar
            .iter()
            .any(|s| metin(&s.hucreler[3]) == "Fisher kesin testi");
        assert_eq!(
            metin(&t.not).contains("Fisher kesin testi kullanılmıştır"),
            fisher
        );
    }
}

#[test]
fn tanimsiz_degerler_tire() {
    let r = sabit_girdisi();
    for b in BICIMLER {
        let t = apa_tablosu(&r, b);
        let (_, h) = satir_bul(&t, "Sabit, M (SD)");
        assert_eq!(
            metin(&h[1]),
            format!("{} ({})", sayi(Some(5.0), 2, b), sayi(Some(0.0), 2, b))
        );
        assert_eq!(metin(&h[3]), "—");
        assert_eq!(metin(&h[4]), "—");
        assert_eq!(metin(&h[5]), "—");
    }
    let g = grafik_degerleri(&r);
    let i = r
        .rapor
        .satirlar
        .iter()
        .position(|s| s.degisken == "Sabit")
        .unwrap();
    assert_eq!(g[i].fark, "—");
    assert_eq!(g[i].deney, "5,00");

    let hepsi = [
        kucuk(),
        tabakali(),
        eksik(MissingMethod::MeanIndicator),
        eksik(MissingMethod::ExcludeRows),
        senaryolar::cokme(),
        sabit_girdisi(),
        seyrek(),
    ];
    for r in &hepsi {
        let mut metinler = Vec::new();
        for b in BICIMLER {
            let t = apa_tablosu(r, b);
            metinler.extend(butun_metinler(&t));
            // Değer düşen hücre boş değildir: sayısal satırlarda 1..=5, seçeneklerde 1, 2, 5.
            for s in &t.satirlar {
                let ad = metin(&s.hucreler[0]);
                let dolu: &[usize] = if ad.ends_with(", M (SD)") {
                    &[1, 2, 3, 4, 5]
                } else if s.girinti {
                    &[1, 2, 5]
                } else {
                    &[3, 4]
                };
                for &j in dolu {
                    assert!(!s.hucreler[j].is_empty(), "{ad} hücre {j}");
                }
            }
        }
        for g in grafik_degerleri(r) {
            metinler.extend([g.fark, g.kontrol, g.deney]);
        }
        // Rust f64 yazımı "NaN", "inf", "-inf"; JS "Infinity".
        for m in &metinler {
            assert!(
                !m.contains("NaN") && !m.contains("inf") && !m.contains("Infinity"),
                "{m}"
            );
        }
    }
}

#[test]
fn uzun_turkce_etiketler() {
    let (d, k) = ("İleri Düzey Müdahale Grubu", "ığüşöç Bekleme");
    let r = kucuk_etiketli((d, k));
    let tr = apa_tablosu(&r, TrVirgul);
    assert_eq!(
        metin(&tr.baslik),
        format!("{d} ve {k} Gruplarının Başlangıç Özellikleri")
    );
    let en = apa_tablosu(&r, En);
    assert_eq!(
        metin(&en.baslik),
        format!("Baseline Characteristics of the {d} and {k} Groups")
    );
    for t in [&tr, &en] {
        assert_eq!(metin(&t.ust_baslik[1]), d);
        assert_eq!(metin(&t.ust_baslik[2]), k);
        assert!(metin(&t.not).contains(&format!("({d} \u{2212} {k})")));
    }
    assert!(metin(&tr.not).contains(&format!(" SMD > 0: {d} grubunda daha yüksek.")));
    assert!(metin(&en.not).contains(&format!(
        " SMD > 0 indicates higher values in the {d} group."
    )));
}

#[test]
fn grafik_degerleri_sira() {
    for r in [
        kucuk(),
        eksik(MissingMethod::MeanIndicator),
        sabit_girdisi(),
    ] {
        let g = grafik_degerleri(&r);
        assert_eq!(g.len(), r.rapor.satirlar.len());
        for (s, d) in r.rapor.satirlar.iter().zip(&g) {
            assert_eq!(d.fark, sayi(s.smd, 2, TrVirgul));
            for (ozet, deger) in [(&s.deney, &d.deney), (&s.kontrol, &d.kontrol)] {
                match ozet {
                    Ozet::Oran { oran, .. } => {
                        if oran.is_some() {
                            assert!(deger.starts_with('%'), "{deger}");
                            assert_eq!(*deger, format!("%{}", yuzde(*oran, TrVirgul)));
                        } else {
                            assert_eq!(deger, "—");
                        }
                    }
                    Ozet::Sayisal { ortalama, .. } => {
                        assert_eq!(*deger, sayi(*ortalama, 2, TrVirgul));
                    }
                }
            }
        }
    }
}
