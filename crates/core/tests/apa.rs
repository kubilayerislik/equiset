//! APA tablo modeli ve grafik değerleri (sentetik veri).

mod senaryolar;

use calamine::{Data, Reader, Xlsx, open_workbook_from_rs};
use equiset_core::Role::{Categorical, Id, Numeric, Stratum, Unused};
use equiset_core::apa::ApaBicimi::{En, TrNokta, TrVirgul};
use equiset_core::apa::{
    ApaBicimi, ApaTablosu, Hucre, Parca, apa_tablosu, grafik_degerleri, p_degeri, p_degeri_alfa,
    sayi, yuzde,
};
use equiset_core::io::sayfa::{SayfaGorevi, sayfa_bul};
use equiset_core::io::sonuc::{GRUP_ATANMADI, sonuc_yaz};
use equiset_core::metin::{EN, TR};
use equiset_core::{
    AcceptanceProb, Alfa, AllocationResult, Dil, Duzey, Grup, LevelMerge, MissingMethod, Ozet,
    Role, SatirTuru, TestTuru, Uyari, alfa_ile,
};
use rust_xlsxwriter::Workbook;
use senaryolar::{KapaliSecenek, atayici, kapali_senaryo, testdata, yapilandirma};
use std::io::Cursor;

const BICIMLER: [ApaBicimi; 3] = [TrVirgul, TrNokta, En];

// APA metinleri (crate::metin).
const KARAR_ANLAMLI_TR: &str = TR.apa.karar_anlamli;
const KARAR_ANLAMSIZ_TR: &str = TR.apa.karar_anlamsiz;
const KARAR_ANLAMLI_EN: &str = EN.apa.karar_anlamli;
const KARAR_ANLAMSIZ_EN: &str = EN.apa.karar_anlamsiz;
const NOT_EKSIK_TR: &str = TR.apa.not_eksik;
const NOT_EKSIK_EN: &str = EN.apa.not_eksik;
const DIPNOT_KAPALI_TR: &str = TR.apa.dipnot_kapali;
const DIPNOT_KAPALI_EN: &str = EN.apa.dipnot_kapali;
const NOT_P_TR: &str = TR.apa.not_p;
const NOT_P_EN: &str = EN.apa.not_p;

/// Sütun dizinleri (tasarım §6.2): Değişken, deney, kontrol, Test, Karar, p, SMD.
const TEST: usize = 3;
const KARAR: usize = 4;
const P: usize = 5;
const SMD: usize = 6;

fn metin(h: &Hucre) -> String {
    h.iter().map(|p| p.metin.as_str()).collect()
}

/// Sayı satırının adının eki, işaretsiz (§10/2): Türkçe tablolarda "Ort. (SS)", İngilizcede
/// "M (SD)".
fn sayi_eki(b: ApaBicimi) -> &'static str {
    if b == En { ", M (SD)" } else { ", Ort. (SS)" }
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

fn satir_bul<'a>(t: &'a ApaTablosu, ad: &str) -> (usize, &'a [Hucre; 7]) {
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
    assert_eq!(ust, ["", "Deney", "Kontrol", "", "", "", ""]);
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
            "Karar (α = ,05)".into(),
            "p".into(),
            "SMD".into()
        ]
    );
    assert!(italik_var(&t.alt_baslik[1], "n") && italik_var(&t.alt_baslik[2], "n"));
    assert!(italik_var(&t.alt_baslik[P], "p"));

    // İlk sayısal satır.
    let s = rap.iter().find(|s| s.tur == SatirTuru::Sayisal).unwrap();
    let (_, h) = satir_bul(&t, &format!("{}, Ort. (SS)", s.degisken));
    assert!(h[0].iter().all(|p| !p.italik), "Ort. (SS) italik değil");
    let ten = apa_tablosu(&r, En);
    let (_, hen) = satir_bul(&ten, &format!("{}, M (SD)", s.degisken));
    assert!(italik_var(&hen[0], "M") && italik_var(&hen[0], "SD"));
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
    assert_eq!(metin(&h[P]), p_degeri_alfa(test.p, Alfa::A05, TrVirgul));
    assert_eq!(metin(&h[SMD]), sayi(s.smd, 3, TrVirgul));

    // Kategorik değişken: değişken satırı ve girintili seçenekler.
    let ad = kategorik[0];
    let (i, h) = satir_bul(&t, ad);
    assert!(!t.satirlar[i].girinti);
    assert!(h[1].is_empty() && h[2].is_empty() && h[SMD].is_empty());
    assert!(!h[TEST].is_empty() && !h[KARAR].is_empty() && !h[P].is_empty());
    let secenekler: Vec<_> = rap
        .iter()
        .filter(|s| s.tur == SatirTuru::Duzey && s.degisken == ad)
        .collect();
    let ilk = secenekler[0].test.as_ref().unwrap();
    assert_eq!(metin(&h[P]), p_degeri_alfa(ilk.p, Alfa::A05, TrVirgul));
    // Ki-kare hücresi: tam metin, italik N, italik olmayan χ².
    assert_eq!(ilk.tur, TestTuru::KiKare);
    let n_toplam = r.rapor.genel.n_t + r.rapor.genel.n_c;
    for b in BICIMLER {
        let tb = apa_tablosu(&r, b);
        let (_, hb) = satir_bul(&tb, ad);
        assert_eq!(
            metin(&hb[3]),
            format!(
                "χ²({}, N = {n_toplam}) = {}",
                sayi(ilk.df, 0, b),
                sayi(ilk.istatistik, 2, b)
            )
        );
        assert!(italik_var(&hb[3], "N"));
        assert!(
            hb[3]
                .iter()
                .filter(|p| p.metin.contains("χ²"))
                .all(|p| !p.italik)
        );
    }
    for (j, sec) in secenekler.iter().enumerate() {
        let satir = &t.satirlar[i + 1 + j];
        assert!(satir.girinti);
        let h = &satir.hucreler;
        assert_eq!(
            metin(&h[0]),
            format!("{}, n (%)", sec.duzey.as_ref().unwrap().goster(Dil::Tr))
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
        assert!(h[TEST].is_empty() && h[KARAR].is_empty() && h[P].is_empty());
        assert_eq!(metin(&h[SMD]), sayi(sec.smd, 3, TrVirgul));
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
        " Gruplar yeniden rastgeleleme ile oluşturulduğu için p değerleri betimleyicidir; dengeyi SMD gösterir. Dengelenen değişkenlerde p değerleri yükselme eğilimindedir; dengelemede kullanılmayan değişkenlerde ise gerçek bir fark olmasa da testlerin yaklaşık α oranında anlamlı çıkması beklenir."
    ));
    assert!(!not.contains("CONSORT"));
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
        en.starts_with("Note. SMD = standardized mean difference (Treatment \u{2212} Control). SMD > 0 indicates higher values in the Treatment group. Continuous variables were compared with Welch's t test and categorical variables with the chi-square test."),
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
        .find(|c| r.config.kodlama_rolu(c) == Role::Stratum)
        .unwrap()
        .header
        .clone();
    for (b, dipnot) in [
        (
            TrVirgul,
            " Bu değişkenler tabakalama için kullanılmıştır; her tabakada katılımcılar gruplara, grup büyüklükleriyle orantılı olarak dağıtılmıştır (yuvarlama nedeniyle en fazla bir kişilik fark olabilir).",
        ),
        (
            En,
            " These variables were used for stratification; within each stratum, participants were allocated in proportion to group sizes (allowing a difference of at most one participant due to rounding).",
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
        assert!(!not.contains("Orantılı dağıtım yapılamadı."));
        assert!(!not.contains("Stratified allocation"));
    }

    // Çökme: dipnot yok, Not'ta tek cümle.
    let r = senaryolar::cokme();
    assert!(r.uyarilar.contains(&Uyari::TabakalamaKapali));
    for (b, cumle) in [
        (TrVirgul, " Orantılı dağıtım yapılamadı."),
        (En, " Stratified allocation was not possible."),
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
    // eksik-veri.xlsx 40 kişi, 8 + 8 gruplarda: 24 kişi Atama sayfasında "Atanmadı".
    let k = 24;
    let xlsx = sonuc_yaz(&r).unwrap();
    let mut wb: Xlsx<_> = open_workbook_from_rs(Cursor::new(xlsx)).unwrap();
    let ad = sayfa_bul(&wb, SayfaGorevi::Atama, None).unwrap();
    let atama = wb.worksheet_range(&ad).unwrap();
    let atanmadi = atama
        .rows()
        .filter(|s| {
            s.iter()
                .any(|h| matches!(h, Data::String(x) if x == GRUP_ATANMADI))
        })
        .count();
    assert_eq!(atanmadi, k);
    let tr = metin(&apa_tablosu(&r, TrVirgul).not);
    assert!(
        tr.ends_with(&format!(
            " Gruplara alınmayan {k} kişi tabloya dahil değildir."
        )),
        "{tr}"
    );
    let en_not = apa_tablosu(&r, En).not;
    let en = metin(&en_not);
    assert!(
        en.ends_with(&format!(
            " Participants not assigned to a group (n = {k}) are not included in the table."
        )),
        "{en}"
    );
    // Cümledeki n italik; sayı ve çevresi düz.
    let son = &en_not[en_not.len() - 3..];
    assert!(
        son[0]
            .metin
            .ends_with(" Participants not assigned to a group (")
    );
    assert!(!son[0].italik);
    assert_eq!(son[1].metin, "n");
    assert!(son[1].italik);
    assert_eq!(
        son[2].metin,
        format!(" = {k}) are not included in the table.")
    );
    assert!(!son[2].italik);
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
        .map(|s| s.degisken.as_str())
        .collect();
    assert!(!gostergeli.is_empty());
    for (b, etiket) in [(TrVirgul, "Eksik, n (%)"), (En, "Missing, n (%)")] {
        let t = apa_tablosu(&r, b);
        // Gösterge satırı sayısal satırın hemen altındadır (kategorik değişkenin eksik
        // seçeneği de aynı adı taşır ama seçenekler arasındadır).
        let eksik_satirlari = t
            .satirlar
            .windows(2)
            .filter(|w| {
                metin(&w[0].hucreler[0]).ends_with(sayi_eki(b))
                    && metin(&w[1].hucreler[0]) == etiket
            })
            .count();
        assert_eq!(eksik_satirlari, gostergeli.len());
        // Kategorik değişkenin çekirdekte üretilen "Eksik" düzeyi: İngilizcede "Missing".
        let kategorik_eksik = rap
            .iter()
            .filter(|s| s.tur == SatirTuru::Duzey && s.duzey == Some(Duzey::Eksik))
            .count();
        assert!(kategorik_eksik > 0);
        let adlar: Vec<String> = t.satirlar.iter().map(|s| metin(&s.hucreler[0])).collect();
        assert_eq!(
            adlar.iter().filter(|a| *a == etiket).count(),
            gostergeli.len() + kategorik_eksik
        );
        if b == En {
            assert!(adlar.iter().all(|a| !a.contains("Eksik")), "{adlar:?}");
        }
        for s in rap.iter().filter(|s| s.tur == SatirTuru::Sayisal) {
            let (i, _) = satir_bul(&t, &format!("{}{}", s.degisken, sayi_eki(b)));
            let sonraki = t.satirlar.get(i + 1).map(|x| metin(&x.hucreler[0]));
            let var = gostergeli.contains(&s.degisken.as_str());
            assert_eq!(sonraki.as_deref() == Some(etiket), var, "{}", s.degisken);
            if var {
                let g = rap
                    .iter()
                    .find(|x| x.tur == SatirTuru::Gosterge && x.degisken == s.degisken)
                    .unwrap();
                let satir = &t.satirlar[i + 1];
                assert!(satir.girinti);
                assert!(
                    satir.hucreler[TEST].is_empty()
                        && satir.hucreler[KARAR].is_empty()
                        && satir.hucreler[P].is_empty()
                );
                assert_eq!(metin(&satir.hucreler[SMD]), sayi(g.smd, 3, b));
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
        "Baseline Characteristics of the Treatment and Control Groups"
    );
    let mut p_sayisi = 0;
    for s in &en.satirlar {
        let p = metin(&s.hucreler[P]);
        if !p.is_empty() {
            p_sayisi += 1;
            // Proje sahibinin kararı (14 Aralık 2026): her zaman üç ondalık.
            assert!(
                p == "—" || (p.starts_with('.') && p.len() == 4) || p == "< .001" || p == "1.000",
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
        let (_, h) = satir_bul(&t, &format!("Gelir{}", sayi_eki(b)));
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
    let (_, h) = satir_bul(&tn, &format!("{}, Ort. (SS)", s.degisken));
    assert_eq!(metin(&h[SMD]), sayi(s.smd, 3, TrNokta));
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
    // Permütasyon hücresi: tam metin, df tam sayı.
    let perm = r
        .rapor
        .satirlar
        .iter()
        .find(|s| {
            s.test
                .as_ref()
                .is_some_and(|t| t.tur == TestTuru::Permutasyon)
        })
        .unwrap();
    let df = perm.test.as_ref().unwrap().df;
    for (b, t, ek) in [(TrVirgul, &tr, "permütasyon"), (En, &en, "permutation")] {
        let (_, h) = satir_bul(t, &perm.degisken);
        assert_eq!(metin(&h[3]), format!("χ²({}), {ek}", sayi(df, 0, b)));
        assert!(h[3].iter().all(|p| !p.italik));
    }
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

/// Çekirdeğin ürettiği düzey adları ("Diğer", "Eksik") İngilizce tabloda çevrilir.
#[test]
fn en_cekirdek_duzey_adlari() {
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
    let mut c = yapilandirma(&b, "Sheet1", &roller, 16, 16, senaryolar::TOHUM);
    // Dortlu: r ve z "Diğer"e birleşir. Kayip: boş hücreler "Eksik" düzeyi.
    c.columns[6].merges = vec![LevelMerge {
        from: vec!["r".into(), "z".into()],
        to: Duzey::Diger,
    }];
    let r = atayici(&b, c).0;
    let duzeyler: Vec<&Duzey> = r
        .rapor
        .satirlar
        .iter()
        .filter_map(|s| s.duzey.as_ref())
        .collect();
    assert!(duzeyler.contains(&&Duzey::Diger) && duzeyler.contains(&&Duzey::Eksik));
    let adlar = |b| -> Vec<String> {
        apa_tablosu(&r, b)
            .satirlar
            .iter()
            .map(|s| metin(&s.hucreler[0]))
            .collect()
    };
    let en = adlar(En);
    assert!(en.contains(&"Other, n (%)".to_string()), "{en:?}");
    assert!(en.contains(&"Missing, n (%)".to_string()), "{en:?}");
    assert!(
        en.iter()
            .all(|a| !a.contains("Diğer") && !a.contains("Eksik")),
        "{en:?}"
    );
    for b in [TrVirgul, TrNokta] {
        let tr = adlar(b);
        assert!(tr.contains(&"Diğer, n (%)".to_string()), "{tr:?}");
        assert!(tr.contains(&"Eksik, n (%)".to_string()), "{tr:?}");
        assert!(
            tr.iter()
                .all(|a| !a.contains("Other") && !a.contains("Missing"))
        );
    }
}

#[test]
fn tanimsiz_degerler_tire() {
    let r = sabit_girdisi();
    for b in BICIMLER {
        let t = apa_tablosu(&r, b);
        let (_, h) = satir_bul(&t, &format!("Sabit{}", sayi_eki(b)));
        assert_eq!(
            metin(&h[1]),
            format!("{} ({})", sayi(Some(5.0), 2, b), sayi(Some(0.0), 2, b))
        );
        assert_eq!(metin(&h[3]), "—");
        assert_eq!(metin(&h[KARAR]), "—");
        assert_eq!(metin(&h[P]), "—");
        assert_eq!(metin(&h[SMD]), "—");
    }
    let i = r
        .rapor
        .satirlar
        .iter()
        .position(|s| s.degisken == "Sabit")
        .unwrap();
    let g = grafik_degerleri(&r, TrVirgul);
    assert_eq!(g[i].fark, "—");
    assert_eq!(g[i].deney, "5,00");
    assert_eq!(g[i].p, "—");
    assert_eq!(g[i].deney_ozet, "5,00 (0,00)");
    // Görev 15a: İngilizce ekranda İngilizce APA biçimi.
    let g = grafik_degerleri(&r, En);
    assert_eq!(g[i].fark, "—");
    assert_eq!(g[i].deney, "5.00");
    assert_eq!(g[i].p, "—");
    assert_eq!(g[i].deney_ozet, "5.00 (0.00)");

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
            // Değer düşen hücre boş değildir: sayısal satırlarda 1..=6, seçeneklerde 1, 2, 6;
            // seçenek değişkeninin satırında Test, Karar, p.
            for s in &t.satirlar {
                let ad = metin(&s.hucreler[0]);
                let dolu: &[usize] = if ad.ends_with(sayi_eki(b)) {
                    &[1, 2, 3, 4, 5, 6]
                } else if s.girinti {
                    &[1, 2, 6]
                } else {
                    &[3, 4, 5]
                };
                for &j in dolu {
                    assert!(!s.hucreler[j].is_empty(), "{ad} hücre {j}");
                }
            }
        }
        for g in [TrVirgul, En]
            .into_iter()
            .flat_map(|b| grafik_degerleri(r, b))
        {
            metinler.extend([
                g.fark,
                g.kontrol,
                g.deney,
                g.p,
                g.deney_ozet,
                g.kontrol_ozet,
            ]);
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

/// Görev 13b (proje sahibi, 27 Aralık 2026): grup adları bir dilin varsayılan çiftiyse her
/// tablo kendi dilinin çiftini kullanır (Türkçe tablolar Deney/Kontrol, İngilizce tablo
/// Treatment/Control); başlık, grup sütunları ve Not birlikte. Özel adlar ve karışık çiftler
/// olduğu gibi kalır (`uzun_turkce_etiketler`).
#[test]
fn varsayilan_cift_tablonun_dilinde() {
    let beklenen = |b: ApaBicimi| {
        if b == En {
            ("Treatment", "Control")
        } else {
            ("Deney", "Kontrol")
        }
    };
    for etiketler in [("Deney", "Kontrol"), ("Treatment", "Control")] {
        let r = kucuk_etiketli(etiketler);
        for b in BICIMLER {
            let (d, k) = beklenen(b);
            let t = apa_tablosu(&r, b);
            let baslik = if b == En {
                format!("Baseline Characteristics of the {d} and {k} Groups")
            } else {
                format!("{d} ve {k} Gruplarının Başlangıç Özellikleri")
            };
            assert_eq!(metin(&t.baslik), baslik, "{etiketler:?} {b:?}");
            assert_eq!(metin(&t.ust_baslik[1]), d, "{etiketler:?} {b:?}");
            assert_eq!(metin(&t.ust_baslik[2]), k, "{etiketler:?} {b:?}");
            let not = metin(&t.not);
            assert!(not.contains(&format!("({d} \u{2212} {k})")), "{not}");
            let (yanlis_d, _) = beklenen(if b == En { TrVirgul } else { En });
            assert!(!not.contains(yanlis_d), "{b:?}: {not}");
        }
    }
    let r = kucuk_etiketli(("Treatment", "Kontrol"));
    for b in BICIMLER {
        let t = apa_tablosu(&r, b);
        assert_eq!(metin(&t.ust_baslik[1]), "Treatment", "{b:?}");
        assert_eq!(metin(&t.ust_baslik[2]), "Kontrol", "{b:?}");
    }
}

/// Görev 15a (proje sahibi, 27 Aralık 2026): ekran değerleri arayüzün dilinde. Türkçe ekran
/// `TrVirgul` ("%33,3", "0,250", ",457"); İngilizce ekran `En` ("33.3%", "0.250", ".457").
#[test]
fn grafik_degerleri_iki_bicimde() {
    let r = kucuk();
    let tr = grafik_degerleri(&r, TrVirgul);
    let en = grafik_degerleri(&r, En);
    let oran_tr = |t: &str| t.starts_with('%') && t[1..].contains(',') && !t.contains('.');
    let oran_en = |t: &str| t.ends_with('%') && t.contains('.') && !t.contains(',');
    let (mut oran, mut sayisal, mut p) = (0, 0, 0);
    for ((s, t), e) in r.rapor.satirlar.iter().zip(&tr).zip(&en) {
        // Fark (SMD): sıfırla başlar, üç ondalık.
        if s.smd.is_some() {
            assert_eq!(e.fark, t.fark.replace(',', "."), "{}", t.fark);
            assert!(
                e.fark.trim_start_matches('−').starts_with("0.") || e.fark.starts_with("1."),
                "{}",
                e.fark
            );
        }
        // p: başında sıfırsız.
        if t.p != "—" {
            assert!(t.p.contains(','), "{}", t.p);
            assert!(
                !e.p.starts_with('0') && e.p.contains('.') && !e.p.contains(','),
                "{}",
                e.p
            );
            assert_eq!(e.p, t.p.replace(',', "."));
            p += 1;
        }
        match &s.deney {
            Ozet::Oran { oran: Some(_), .. } => {
                assert!(oran_tr(&t.deney), "{}", t.deney);
                assert!(oran_en(&e.deney), "{}", e.deney);
                assert_eq!(e.deney, format!("{}%", t.deney[1..].replace(',', ".")));
                assert_eq!(e.deney_ozet, e.deney);
                oran += 1;
            }
            Ozet::Sayisal {
                ortalama: Some(_), ..
            } => {
                // Ortalama ve "ortalama (SS)".
                assert!(t.deney_ozet.contains(',') && t.deney_ozet.contains(" ("));
                assert_eq!(e.deney, t.deney.replace(',', "."));
                assert_eq!(e.deney_ozet, t.deney_ozet.replace(',', "."));
                assert!(!e.deney_ozet.contains(','), "{}", e.deney_ozet);
                sayisal += 1;
            }
            _ => {}
        }
    }
    assert!(oran > 0 && sayisal > 0 && p > 0, "{oran} {sayisal} {p}");
}

#[test]
fn grafik_degerleri_sira() {
    for r in [
        kucuk(),
        eksik(MissingMethod::MeanIndicator),
        sabit_girdisi(),
    ] {
        for b in [TrVirgul, En] {
            grafik_degerleri_bicimde(&r, b);
        }
        let g = grafik_degerleri(&r, TrVirgul);
        // APA tablosunun TrVirgul p ve SMD hücreleri ayrıntılı tablonunkilerle aynı metin (p,
        // Karar ile çelişmediği sürece; çelişirse yalnızca APA'da uzar, bkz. p_degeri_alfa).
        let t = apa_tablosu(&r, TrVirgul);
        let apa_p: Vec<String> = t
            .satirlar
            .iter()
            .map(|s| metin(&s.hucreler[P]))
            .filter(|p| !p.is_empty())
            .collect();
        for p in &apa_p {
            assert!(g.iter().any(|d| &d.p == p), "{p}");
        }
        let apa_smd: Vec<String> = t
            .satirlar
            .iter()
            .map(|s| metin(&s.hucreler[SMD]))
            .filter(|x| !x.is_empty())
            .collect();
        let grafik_smd: Vec<String> = g.iter().map(|d| d.fark.clone()).collect();
        assert_eq!(apa_smd, grafik_smd);
    }
}

/// `b` biçimindeki ekran değerleri satır satır çekirdeğin biçim işlevleriyle aynı; SMD'ler aynı
/// biçimdeki APA tablosununkilerle aynı metin.
fn grafik_degerleri_bicimde(r: &AllocationResult, b: ApaBicimi) {
    let yuzdeli = |oran: Option<f64>| match b {
        En => format!("{}%", yuzde(oran, b)),
        _ => format!("%{}", yuzde(oran, b)),
    };
    let g = grafik_degerleri(r, b);
    assert_eq!(g.len(), r.rapor.satirlar.len());
    for (s, d) in r.rapor.satirlar.iter().zip(&g) {
        // SMD üç ondalık (proje sahibinin kararı, 14 Aralık 2026).
        assert_eq!(d.fark, sayi(s.smd, 3, b));
        // Ayrıntılı tablonun p'si: APA tablosuyla aynı metin; testsiz satırda "—".
        assert_eq!(d.p, p_degeri(s.test.as_ref().and_then(|t| t.p), b));
        for (ozet, deger, ayrinti) in [
            (&s.deney, &d.deney, &d.deney_ozet),
            (&s.kontrol, &d.kontrol, &d.kontrol_ozet),
        ] {
            match ozet {
                Ozet::Oran { oran, .. } => {
                    if oran.is_some() {
                        assert_eq!(*deger, yuzdeli(*oran), "{b:?}");
                    } else {
                        assert_eq!(deger, "—");
                    }
                    assert_eq!(ayrinti, deger);
                }
                Ozet::Sayisal { ortalama, ss, .. } => {
                    assert_eq!(*deger, sayi(*ortalama, 2, b));
                    let beklenen = if ortalama.is_some() {
                        format!("{} ({})", sayi(*ortalama, 2, b), sayi(*ss, 2, b))
                    } else {
                        "—".to_string()
                    };
                    assert_eq!(*ayrinti, beklenen);
                }
            }
        }
    }
    let t = apa_tablosu(r, b);
    let apa_smd: Vec<String> = t
        .satirlar
        .iter()
        .map(|s| metin(&s.hucreler[SMD]))
        .filter(|x| !x.is_empty())
        .collect();
    let grafik_smd: Vec<String> = g.iter().map(|d| d.fark.clone()).collect();
    assert_eq!(apa_smd, grafik_smd, "{b:?}");
}

// ---- v0.3.1 (Görev 6): Karar sütunu, kapalı bilgiler, eksik ve dengeleme notları ----

/// '*' işaretleri olmadan (Not metni düz birleşim olarak).
fn isaretsiz(s: &str) -> String {
    s.replace('*', "")
}

/// Raporda `ad` değişkeninin testli satırının ham p'sini değiştirir (yalnızca tablo çizimi).
fn p_ile(r: &AllocationResult, ad: &str, p: Option<f64>) -> AllocationResult {
    let mut r = r.clone();
    let s = r
        .rapor
        .satirlar
        .iter_mut()
        .find(|s| s.degisken == ad && s.test.is_some())
        .unwrap_or_else(|| panic!("testli satır yok: {ad}"));
    s.test.as_mut().unwrap().p = p;
    r
}

fn karar_metinleri(b: ApaBicimi) -> (&'static str, &'static str) {
    if b == En {
        (KARAR_ANLAMLI_EN, KARAR_ANLAMSIZ_EN)
    } else {
        (KARAR_ANLAMLI_TR, KARAR_ANLAMSIZ_TR)
    }
}

/// Noktalı biçimdeki beklenen metni biçime çevirir (yalnızca ondalık ayırıcı).
fn bicimle(nokta: &str, b: ApaBicimi) -> String {
    if b == TrVirgul {
        nokta.replace('.', ",")
    } else {
        nokta.to_string()
    }
}

#[test]
fn karar_basligi_uc_bicimde() {
    let r = kucuk();
    assert_eq!(r.config.alfa, Alfa::A05);
    for (b, beklenen) in [
        (TrVirgul, "Karar (α = ,05)"),
        (TrNokta, "Karar (α = .05)"),
        (En, "Decision (α = .05)"),
    ] {
        let t = apa_tablosu(&r, b);
        let alt: Vec<String> = t.alt_baslik.iter().map(metin).collect();
        assert_eq!(alt[KARAR], beklenen);
        assert_eq!(alt[TEST], "Test");
        assert_eq!(alt[P], "p");
        assert_eq!(alt[SMD], "SMD");
        assert!(italik_var(&t.alt_baslik[KARAR], "α"));
        assert!(
            t.alt_baslik[KARAR]
                .iter()
                .all(|p| p.italik == (p.metin == "α") && !p.ust_simge)
        );
        assert!(t.ust_baslik[KARAR].is_empty());
        assert_eq!(t.ust_baslik.len(), 7);
        assert!(t.satirlar.iter().all(|s| s.hucreler.len() == 7));
    }
    for (alfa, tr, tn, en) in [
        (
            Alfa::A01,
            "Karar (α = ,01)",
            "Karar (α = .01)",
            "Decision (α = .01)",
        ),
        (
            Alfa::A001,
            "Karar (α = ,001)",
            "Karar (α = .001)",
            "Decision (α = .001)",
        ),
    ] {
        let r2 = alfa_ile(&r, alfa);
        assert_eq!(r2.config.alfa, alfa);
        assert_eq!(metin(&apa_tablosu(&r2, TrVirgul).alt_baslik[KARAR]), tr);
        assert_eq!(metin(&apa_tablosu(&r2, TrNokta).alt_baslik[KARAR]), tn);
        assert_eq!(metin(&apa_tablosu(&r2, En).alt_baslik[KARAR]), en);
    }
}

#[test]
fn karar_ham_p_ile_karsilastirilir() {
    let r = kucuk();
    let sayisal = r
        .rapor
        .satirlar
        .iter()
        .find(|s| s.tur == SatirTuru::Sayisal)
        .unwrap()
        .degisken
        .clone();
    let kategorik = r
        .rapor
        .satirlar
        .iter()
        .find(|s| s.tur == SatirTuru::Duzey)
        .unwrap()
        .degisken
        .clone();
    for (ad, sayi_mi) in [(sayisal.clone(), true), (kategorik.clone(), false)] {
        for (p, anlamli, p_metni) in [(0.0504, false, ".050"), (0.0496, true, ".0496")] {
            let r2 = p_ile(&r, &ad, Some(p));
            for b in BICIMLER {
                let t = apa_tablosu(&r2, b);
                let etiket = if sayi_mi {
                    format!("{ad}{}", sayi_eki(b))
                } else {
                    ad.clone()
                };
                let (_, h) = satir_bul(&t, &etiket);
                let (evet, hayir) = karar_metinleri(b);
                assert_eq!(
                    metin(&h[KARAR]),
                    if anlamli { evet } else { hayir },
                    "{ad} p = {p}"
                );
                assert_eq!(metin(&h[P]), bicimle(p_metni, b), "{ad} p = {p}");
            }
        }
    }
}

/// Noktalı p metninin sayı değeri (".0496", "1.000").
fn deger(n: &str) -> f64 {
    if n.starts_with('.') {
        format!("0{n}").parse().unwrap()
    } else {
        n.parse().unwrap()
    }
}

#[test]
fn p_metni_karar_ile_tutarli() {
    for (p, alfa, nokta) in [
        (0.04996, Alfa::A05, ".04996"),
        (0.0496, Alfa::A05, ".0496"),
        (0.0504, Alfa::A05, ".050"),
        (0.05, Alfa::A05, ".050"),
        (0.0096, Alfa::A01, ".0096"),
        (0.00096, Alfa::A001, "< .001"),
        (0.0499999, Alfa::A05, "< .05"),
        (0.0099999, Alfa::A01, "< .01"),
        (0.0009999, Alfa::A001, "< .001"),
        (0.7349, Alfa::A05, ".735"),
        (0.9996, Alfa::A01, "1.000"),
    ] {
        for b in BICIMLER {
            assert_eq!(
                p_degeri_alfa(Some(p), alfa, b),
                bicimle(nokta, b),
                "p = {p}, α = {}",
                alfa.value()
            );
        }
    }
    for alfa in Alfa::HEPSI {
        assert_eq!(p_degeri_alfa(None, alfa, En), "—");
        assert_eq!(p_degeri_alfa(Some(f64::NAN), alfa, TrVirgul), "—");
    }

    // Genel kural: ızgarada p metninin sayı değeri ile Karar (ham p < α) hiç çelişmez; "< x"
    // biçiminde ham p < x ≤ α'dır. En çok 6 ondalık.
    let mut noktalar: Vec<f64> = (0..=6000).map(|i| f64::from(i) * 1e-5).collect();
    for a in Alfa::HEPSI {
        noktalar.extend([
            a.value() - 1e-7,
            a.value() - 1e-9,
            a.value(),
            a.value() + 1e-9,
        ]);
    }
    for alfa in Alfa::HEPSI {
        let a = alfa.value();
        for &p in &noktalar {
            let anlamli = p < a;
            for b in BICIMLER {
                let s = p_degeri_alfa(Some(p), alfa, b);
                let n = s.replace(',', ".");
                if let Some(sinir) = n.strip_prefix("< ") {
                    let v = deger(sinir);
                    assert!(p < v && v <= a, "p = {p}, α = {a}: {s}");
                    assert!(anlamli);
                } else {
                    assert_eq!(deger(&n) < a, anlamli, "p = {p}, α = {a}: {s}");
                    let ondalik = n.split_once('.').map_or(0, |(_, k)| k.len());
                    assert!((3..=6).contains(&ondalik), "p = {p}: {s}");
                }
                // Bugünkü üç ondalıklı yazım Karar ile çelişmiyorsa olduğu gibi kalır.
                let bugun = p_degeri(Some(p), b);
                let bugun_n = bugun.replace(',', ".");
                let celismez = match bugun_n.strip_prefix("< ") {
                    Some(sinir) => deger(sinir) <= a,
                    None => (deger(&bugun_n) < a) == anlamli,
                };
                if celismez {
                    assert_eq!(s, bugun, "p = {p}, α = {a}");
                }
            }
        }
    }
}

#[test]
fn karar_p_tanimsiz_tire() {
    let r = sabit_girdisi();
    for b in BICIMLER {
        let t = apa_tablosu(&r, b);
        let (_, h) = satir_bul(&t, &format!("Sabit{}", sayi_eki(b)));
        assert_eq!(metin(&h[TEST]), "—");
        assert_eq!(metin(&h[KARAR]), "—");
        assert_eq!(metin(&h[P]), "—");
    }
    let r = kucuk();
    let kategorik = r
        .rapor
        .satirlar
        .iter()
        .find(|s| s.tur == SatirTuru::Duzey)
        .unwrap()
        .degisken
        .clone();
    let r2 = p_ile(&r, &kategorik, None);
    for b in BICIMLER {
        let t = apa_tablosu(&r2, b);
        let (_, h) = satir_bul(&t, &kategorik);
        assert_eq!(metin(&h[KARAR]), "—");
        assert_eq!(metin(&h[P]), "—");
    }
}

#[test]
fn karar_duzey_ve_gosterge_satirlarinda_bos() {
    for r in [
        eksik(MissingMethod::MeanIndicator),
        kapali_senaryo(KapaliSecenek {
            bos_boy: true,
            bos_bolge: true,
            ..Default::default()
        }),
    ] {
        for b in BICIMLER {
            let t = apa_tablosu(&r, b);
            let (evet, hayir) = karar_metinleri(b);
            assert!(t.satirlar.iter().any(|s| s.girinti));
            for s in &t.satirlar {
                let ad = metin(&s.hucreler[0]);
                let k = metin(&s.hucreler[KARAR]);
                if s.girinti {
                    assert!(k.is_empty(), "{ad}: {k}");
                    assert!(s.hucreler[P].is_empty() && s.hucreler[TEST].is_empty());
                } else {
                    assert!(k == evet || k == hayir || k == "—", "{ad}: {k}");
                }
            }
        }
    }
}

/// Satırın "Değişken" hücresi; üst simgeli parçalar köşeli parantezle.
fn ad_isaretli(h: &Hucre) -> String {
    h.iter()
        .map(|p| {
            if p.ust_simge {
                format!("[{}]", p.metin)
            } else {
                p.metin.clone()
            }
        })
        .collect()
}

fn ana_satirlar(t: &ApaTablosu) -> Vec<String> {
    t.satirlar
        .iter()
        .filter(|s| !s.girinti)
        .map(|s| ad_isaretli(&s.hucreler[0]))
        .collect()
}

#[test]
fn kapali_bilgi_dosya_sirasinda_ve_dipnotlu() {
    let r = kapali_senaryo(KapaliSecenek {
        tabaka: true,
        bos_boy: true,
        ..Default::default()
    });
    assert!(r.plan.etkin, "tabaka etkin olmalı");
    assert!(!r.kapali_satirlar.is_empty());
    for (b, tabaka_dipnotu, kapali_dipnotu) in [
        (TrVirgul, "Bu değişkenler tabakalama için", DIPNOT_KAPALI_TR),
        (TrNokta, "Bu değişkenler tabakalama için", DIPNOT_KAPALI_TR),
        (
            En,
            "These variables were used for stratification",
            DIPNOT_KAPALI_EN,
        ),
    ] {
        let t = apa_tablosu(&r, b);
        assert_eq!(
            ana_satirlar(&t),
            [
                "Il[a]",
                format!("Boy[b]{}", sayi_eki(b)).as_str(),
                format!("Yas{}", sayi_eki(b)).as_str(),
                "Bolge[b]",
                "Cinsiyet"
            ]
        );
        // Kapalı sayının eksik satırı ve kapalı seçeneğin seçenekleri yerlerinde.
        let (i, h) = satir_bul(&t, &format!("Boyb{}", sayi_eki(b)));
        assert!(t.satirlar[i + 1].girinti);
        assert!(metin(&t.satirlar[i + 1].hucreler[0]).ends_with(", n (%)"));
        let boy = r
            .kapali_satirlar
            .iter()
            .find(|s| s.degisken == "Boy")
            .unwrap();
        assert_eq!(metin(&h[1]), metin(&ozet(&boy.deney, b)));
        assert_eq!(metin(&h[SMD]), sayi(boy.smd, 3, b));
        assert_eq!(
            metin(&h[P]),
            p_degeri_alfa(boy.test.as_ref().and_then(|t| t.p), Alfa::A05, b)
        );
        assert!(!h[KARAR].is_empty());
        let (j, _) = satir_bul(&t, "Bolgeb");
        let duzeyler: Vec<String> = t.satirlar[j + 1..j + 4]
            .iter()
            .map(|s| metin(&s.hucreler[0]))
            .collect();
        let beklenen: Vec<String> = r
            .kapali_satirlar
            .iter()
            .filter(|s| s.degisken == "Bolge")
            .map(|s| format!("{}, n (%)", s.duzey.as_ref().unwrap().goster(b.dil())))
            .collect();
        assert_eq!(duzeyler, beklenen);

        // Dipnotlar ilk görünüş sırasıyla: tabaka "a", kapalı "b".
        assert_eq!(t.dipnotlar.len(), 2);
        assert!(t.dipnotlar[0][0].ust_simge && t.dipnotlar[0][0].metin == "a");
        assert!(metin(&t.dipnotlar[0]).starts_with(&format!("a {tabaka_dipnotu}")));
        assert!(t.dipnotlar[1][0].ust_simge && t.dipnotlar[1][0].metin == "b");
        assert_eq!(metin(&t.dipnotlar[1]), format!("b {kapali_dipnotu}"));

        // Not: test cümlelerinin ardından birleşik Not cümlesi.
        let not = metin(&t.not);
        let (testler, p_cumlesi) = if b == En {
            ("chi-square test.", isaretsiz(NOT_P_EN))
        } else {
            ("karşılaştırılmıştır.", isaretsiz(NOT_P_TR))
        };
        let i = not.find(&format!(" {p_cumlesi}")).expect(&not);
        assert!(not.find(testler).unwrap() < i, "{not}");
        assert!(italik_var(&t.not, "α"));
    }
    // Dengelenen satırların kendi aralarındaki sırası raporla aynı.
    let t = apa_tablosu(&r, TrVirgul);
    let mut dengelenen: Vec<&str> = r
        .rapor
        .satirlar
        .iter()
        .map(|s| s.degisken.as_str())
        .collect();
    dengelenen.dedup();
    assert_eq!(dengelenen, ["Il", "Yas", "Cinsiyet"]);
    // Kapalı satırlar Denge raporuna girmez.
    assert!(
        r.rapor
            .satirlar
            .iter()
            .all(|s| !["Boy", "Bolge", "Eksik: Boy"].contains(&s.degisken.as_str()))
    );
    assert_eq!(
        t.satirlar.len(),
        r.rapor.satirlar.len() + r.kapali_satirlar.len() + 3 // seçenek değişkenlerinin başlık satırları: Il, Bolge, Cinsiyet
    );
}

/// Grup hücresi (`ozet_hucresi` ile aynı kural).
fn ozet(o: &Ozet, b: ApaBicimi) -> Hucre {
    let m = match o {
        Ozet::Sayisal { ortalama, ss, .. } => {
            format!("{} ({})", sayi(*ortalama, 2, b), sayi(*ss, 2, b))
        }
        Ozet::Oran { sayi: k, oran, .. } => {
            format!("{} ({})", sayi(Some(f64::from(*k)), 0, b), yuzde(*oran, b))
        }
    };
    vec![Parca {
        metin: m,
        italik: false,
        ust_simge: false,
    }]
}

#[test]
fn tabaka_yokken_kapali_dipnot_a() {
    let r = kapali_senaryo(KapaliSecenek::default());
    for (b, dipnot) in [(TrVirgul, DIPNOT_KAPALI_TR), (En, DIPNOT_KAPALI_EN)] {
        let t = apa_tablosu(&r, b);
        assert_eq!(
            ana_satirlar(&t),
            [
                "Il",
                format!("Boy[a]{}", sayi_eki(b)).as_str(),
                format!("Yas{}", sayi_eki(b)).as_str(),
                "Bolge[a]",
                "Cinsiyet"
            ]
        );
        assert_eq!(t.dipnotlar.len(), 1);
        assert_eq!(metin(&t.dipnotlar[0]), format!("a {dipnot}"));
        assert!(t.dipnotlar[0][0].ust_simge);
    }
    // Kapalı bilgi yoksa kapalı dipnotu da yok (ornek-kucuk: dipnotsuz).
    assert!(apa_tablosu(&kucuk(), TrVirgul).dipnotlar.is_empty());
}

/// Dipnot harfleri tablodaki ilk geçiş sırasıyla verilir (spec §7.4, proje sahibi 18 Aralık 2026):
/// "a" orantılı dağıtıma bağlı değildir. Kapalı bilgi orantılı dağıtılandan önce geliyorsa "a"
/// kapalınındır; tersi sırada "a" orantılı dağıtılanındır.
#[test]
fn dipnot_harfleri_tablodaki_ilk_gecis_sirasiyla() {
    // Kapalı bilgi (Boy) orantılı dağıtılandan (Cinsiyet) önce.
    let kapali_once = kapali_senaryo(KapaliSecenek {
        tabaka_cinsiyet: true,
        ..Default::default()
    });
    // Orantılı dağıtılan (Il) kapalı bilgiden (Boy) önce.
    let tabaka_once = kapali_senaryo(KapaliSecenek {
        tabaka: true,
        ..Default::default()
    });
    for r in [&kapali_once, &tabaka_once] {
        assert!(r.plan.etkin, "tabaka etkin olmalı");
    }
    for (b, tabaka_dipnotu, kapali_dipnotu) in [
        (TrVirgul, "Bu değişkenler tabakalama için", DIPNOT_KAPALI_TR),
        (TrNokta, "Bu değişkenler tabakalama için", DIPNOT_KAPALI_TR),
        (
            En,
            "These variables were used for stratification",
            DIPNOT_KAPALI_EN,
        ),
    ] {
        let t = apa_tablosu(&kapali_once, b);
        assert_eq!(
            ana_satirlar(&t),
            [
                "Il",
                format!("Boy[a]{}", sayi_eki(b)).as_str(),
                format!("Yas{}", sayi_eki(b)).as_str(),
                "Bolge[a]",
                "Cinsiyet[b]"
            ]
        );
        assert_eq!(t.dipnotlar.len(), 2);
        assert_eq!(metin(&t.dipnotlar[0]), format!("a {kapali_dipnotu}"));
        assert!(metin(&t.dipnotlar[1]).starts_with(&format!("b {tabaka_dipnotu}")));

        let t = apa_tablosu(&tabaka_once, b);
        assert_eq!(
            ana_satirlar(&t),
            [
                "Il[a]",
                format!("Boy[b]{}", sayi_eki(b)).as_str(),
                format!("Yas{}", sayi_eki(b)).as_str(),
                "Bolge[b]",
                "Cinsiyet"
            ]
        );
        assert_eq!(t.dipnotlar.len(), 2);
        assert!(metin(&t.dipnotlar[0]).starts_with(&format!("a {tabaka_dipnotu}")));
        assert_eq!(metin(&t.dipnotlar[1]), format!("b {kapali_dipnotu}"));
        for d in &t.dipnotlar {
            assert!(d[0].ust_simge);
        }
    }
}

#[test]
fn eksik_varsa_not_cumlesi_var_yoksa_yok() {
    let var_mi = |r: &AllocationResult| -> bool {
        let tr = metin(&apa_tablosu(r, TrVirgul).not).contains(NOT_EKSIK_TR);
        let tn = metin(&apa_tablosu(r, TrNokta).not).contains(NOT_EKSIK_TR);
        let en = metin(&apa_tablosu(r, En).not).contains(NOT_EKSIK_EN);
        assert_eq!(tr, en);
        assert_eq!(tr, tn);
        tr
    };
    for missing in [MissingMethod::MeanIndicator, MissingMethod::ExcludeRows] {
        let s = KapaliSecenek {
            missing,
            ..Default::default()
        };
        assert!(!var_mi(&kapali_senaryo(s)), "eksiksiz: cümle olmamalı");
        // Kapalı sayıda eksik: "Eksik, n (%)" satırı ve cümle (iki yöntemde de).
        assert!(var_mi(&kapali_senaryo(KapaliSecenek {
            bos_boy: true,
            ..s
        })));
        // Kapalı seçenekte eksik: "Eksik" seçeneği ve cümle.
        let r = kapali_senaryo(KapaliSecenek {
            bos_bolge: true,
            ..s
        });
        assert!(
            r.kapali_satirlar
                .iter()
                .any(|x| x.duzey == Some(Duzey::Eksik))
        );
        assert!(var_mi(&r));
    }
    // Dengelenen bilgide eksik (ortalama + gösterge) ve kategorik "Eksik" düzeyi.
    assert!(var_mi(&eksik(MissingMethod::MeanIndicator)));
    // Dışarıda bırakılan eksikler: tabloda eksik yok.
    assert!(!var_mi(&eksik(MissingMethod::ExcludeRows)));
    // Cümle Karar cümlesinden sonra.
    let r = kapali_senaryo(KapaliSecenek {
        bos_boy: true,
        ..Default::default()
    });
    let not = metin(&apa_tablosu(&r, TrVirgul).not);
    let k = not.find(&isaretsiz(NOT_P_TR)).unwrap();
    assert!(not.find(NOT_EKSIK_TR).unwrap() > k, "{not}");
}

/// Review Focus 5: kimlik sütunu sayısal ve kapalı olsa da tabloya girmez.
#[test]
fn kimlik_sutunu_tabloya_girmez() {
    let r = kapali_senaryo(KapaliSecenek {
        kimlik_sayi: true,
        ..Default::default()
    });
    assert_eq!(r.config.columns[0].tur, equiset_core::Tur::Sayi);
    assert!(!r.config.columns[0].dengelensin);
    assert!(
        r.kapali_satirlar
            .iter()
            .all(|s| !s.degisken.contains("Kimlik"))
    );
    for b in BICIMLER {
        let t = apa_tablosu(&r, b);
        assert!(
            t.satirlar
                .iter()
                .all(|s| !metin(&s.hucreler[0]).contains("Kimlik")),
            "kimlik tabloda"
        );
        assert_eq!(
            ana_satirlar(&t),
            [
                "Il",
                format!("Boy[a]{}", sayi_eki(b)).as_str(),
                format!("Yas{}", sayi_eki(b)).as_str(),
                "Bolge[a]",
                "Cinsiyet"
            ]
        );
    }
}

#[test]
fn kullanilamaz_tabloya_girmez() {
    let r = kapali_senaryo(KapaliSecenek::default());
    for b in BICIMLER {
        let t = apa_tablosu(&r, b);
        for s in &t.satirlar {
            let ad = metin(&s.hucreler[0]);
            assert!(!ad.starts_with("Not") && !ad.starts_with("Puan"), "{ad}");
        }
    }
}
