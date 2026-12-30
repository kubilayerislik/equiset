//! R doğrulama girdilerini üretir: `cargo run -p equiset-core --example dogrulama_girdileri`.
//!
//! Her senaryo için `validation/girdiler/` altına dört dosya yazılır:
//! `<ad>-matris.csv` (kodlanmış N×K matris, `{:.17e}`), `<ad>-tabaka.csv` (kişi başına tabaka sırası),
//! `<ad>-atama.csv` (kişi başına T/C/U), `<ad>-ozet.csv` (p_a değerleri, tabaka sütunu maskesi).
//! Atama burada `Allocator` ile sabit tohumdan üretilir ve dosyaya yazılır; R betikleri ve Rust
//! testi bu dosyayı okur, yeniden üretmez.

use std::fmt::Write as _;
use std::path::PathBuf;

use equiset_core::{
    AllocationResult, Ayirici, Dil, Duzey, Grup, Role, Tur, Value, interpret_with, level_key,
};

#[path = "../tests/senaryolar/mod.rs"]
mod senaryolar;

fn yaz(dizin: &std::path::Path, ad: &str, s: &AllocationResult, maske: &[bool], bosluk: bool) {
    let k = s.kodlama.k as usize;
    let n = s.kodlama.persons.len();
    let mut m = String::new();
    let basliklar: Vec<String> = (1..=k).map(|j| format!("s{j}")).collect();
    m.push_str(&basliklar.join(","));
    m.push('\n');
    for i in 0..n {
        let satir: Vec<String> = (0..k)
            .map(|j| format!("{:.17e}", s.kodlama.data[i * k + j]))
            .collect();
        m.push_str(&satir.join(","));
        m.push('\n');
    }
    std::fs::write(dizin.join(format!("{ad}-matris.csv")), m).unwrap();

    let mut tabaka = vec![usize::MAX; n];
    for (si, t) in s.plan.tabakalar.iter().enumerate() {
        for &p in &t.uyeler {
            tabaka[p as usize] = si;
        }
    }
    assert!(tabaka.iter().all(|&t| t != usize::MAX));
    let mut t = String::from("tabaka\n");
    for x in &tabaka {
        writeln!(t, "{x}").unwrap();
    }
    std::fs::write(dizin.join(format!("{ad}-tabaka.csv")), t).unwrap();

    let mut g = String::from("atama\n");
    for x in &s.atama.gruplar {
        g.push(match x {
            Grup::Deney => 'T',
            Grup::Kontrol => 'C',
            Grup::Atanmadi => 'U',
        });
        g.push('\n');
    }
    std::fs::write(dizin.join(format!("{ad}-atama.csv")), g).unwrap();

    let mut o = String::from("anahtar,deger\np_a,0.05\np_a,0.01\np_a,0.001\n");
    for (j, &b) in maske.iter().enumerate() {
        if b {
            writeln!(o, "tabaka_sutunu,{}", j + 1).unwrap();
        }
    }
    writeln!(o, "bosluk_denetimi,{}", u8::from(bosluk)).unwrap();
    std::fs::write(dizin.join(format!("{ad}-ozet.csv")), o).unwrap();
    println!(
        "{ad}: N = {n}, K = {k}, tabaka = {}, r = {}",
        s.plan.tabakalar.len(),
        s.kriter.r
    );
}

/// Kişi başına gözlenen ham değerler: `<ad>-ham.csv`. Başlık: `grup,s:<sayısal>,k:<kategorik>,...`;
/// sayısal `{:.17e}` ya da `NA`, kategorik düzey metni (eksik: `Eksik`).
fn yaz_ham(dizin: &std::path::Path, ad: &str, s: &AllocationResult) {
    let kod = &s.kodlama;
    let mut sutunlar: Vec<(usize, bool, &str)> = kod
        .variables
        .iter()
        .map(|v| {
            let ci = s
                .config
                .columns
                .iter()
                .position(|c| c.index == v.source)
                .unwrap();
            (ci, v.role == Role::Numeric, v.header.as_str())
        })
        .collect();
    // Kapalı bilgiler (kimlik olmayan, sayı/seçenek, dengelenmeyen) dosya sırasıyla sona eklenir.
    for (ci, c) in s.config.columns.iter().enumerate() {
        if c.dengelensin || s.config.kimlik_sutunu == Some(c.index) {
            continue;
        }
        match c.tur {
            Tur::Sayi => sutunlar.push((ci, true, c.header.as_str())),
            Tur::Secenek => sutunlar.push((ci, false, c.header.as_str())),
            Tur::Kullanilamaz => {}
        }
    }
    let guvenli = |x: &str| {
        assert!(
            !x.contains([',', '"', '\n', '\r']),
            "ham.csv: virgül/tırnak/satır sonu içeren metin: {x}"
        );
    };
    let mut o = String::from("grup");
    for (_, sayisal, h) in &sutunlar {
        guvenli(h);
        write!(o, ",{}:{h}", if *sayisal { 's' } else { 'k' }).unwrap();
    }
    o.push('\n');
    for (i, &p) in kod.persons.iter().enumerate() {
        let satir = &s.sayfa.rows[p as usize];
        o.push(match s.atama.gruplar[i] {
            Grup::Deney => 'T',
            Grup::Kontrol => 'C',
            Grup::Atanmadi => 'U',
        });
        for &(ci, sayisal, _) in &sutunlar {
            let c = &satir.cells[ci];
            if sayisal {
                match interpret_with(c, Some(Ayirici::Nokta)) {
                    Value::Number { value, .. } => write!(o, ",{value:.17e}").unwrap(),
                    Value::Date(x) => write!(o, ",{x:.17e}").unwrap(),
                    Value::Missing => o.push_str(",NA"),
                    d => panic!("ham.csv: sayısal sütunda beklenmeyen değer: {d:?}"),
                }
            } else {
                // Düzeyin Türkçe adı (eksik: "Eksik"); R betikleri bu metinleri okur.
                let k = level_key(&interpret_with(c, None))
                    .unwrap_or(Duzey::Eksik)
                    .goster(Dil::Tr)
                    .into_owned();
                guvenli(&k);
                write!(o, ",{k}").unwrap();
            }
        }
        o.push('\n');
    }
    std::fs::write(dizin.join(format!("{ad}-ham.csv")), o).unwrap();
}

fn main() {
    let dizin = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../validation/girdiler");
    std::fs::create_dir_all(&dizin).unwrap();
    for sen in senaryolar::tumu() {
        let s = &sen.sonuc;
        if sen.ad.starts_with("denge_") {
            yaz_ham(&dizin, sen.ad, s);
            let t = s.rapor.satirlar.iter().filter_map(|r| r.test.as_ref());
            println!(
                "{}: kişi = {}, test sayısı = {}",
                sen.ad,
                s.kodlama.persons.len(),
                t.count()
            );
            continue;
        }
        if sen.ad == "tabakali_birlesik" {
            assert!(
                !s.plan.birlesmeler.is_empty(),
                "tabakali_birlesik: birleşme beklenir"
            );
            for m in &s.plan.birlesmeler {
                let kaynak: Vec<String> = m
                    .kaynak_etiketler
                    .iter()
                    .map(|e| e.goster(Dil::Tr))
                    .collect();
                println!("birleşme: {kaynak:?} -> {}", m.hedef_etiket.goster(Dil::Tr));
            }
        }
        yaz(&dizin, sen.ad, s, &sen.maske, sen.bosluk);
        yaz_ham(&dizin, sen.ad, s);
    }
}
