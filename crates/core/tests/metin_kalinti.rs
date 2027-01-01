//! Kalıntı testi (spec §2.3): `crates/core/src` altında metin modülünün (`metin/`) dışında Türkçe
//! harf içeren dize sabiti kalmaz. Yorumlar (belge yorumları dahil) ve test kodu
//! (`#[cfg(test)]`, `#[cfg(feature = "test-helpers")]` öğeleri) sayılmaz.
//!
//! Dosya, Rust kaynağını küçük bir sözcük çözümleyiciyle okur (yorum, dize, ham dize, bayt dizesi,
//! karakter sabiti, yaşam süresi); yeni bağımlılık eklemez.

use std::fs;
use std::path::{Path, PathBuf};

/// İzin listesi: (dosya, `src/`'ye göre; dize sabitlerinin tam metinleri; neden). Kullanıcıya
/// hiç gösterilmeyen ya da dile bağlanamayan sabitler buradadır. Liste kısa kalır: uzun bir
/// liste metinlerin taşınmadığını gösterir.
const IZINLI: &[(&str, &[&str], &str)] = &[
    (
        "error.rs",
        &[
            "dosya okunamadı: {0}",
            "dosya boş",
            "dosya yazılamadı: {0}",
            "sayfa bulunamadı: {sayfa}",
            "başlık satırı geçersiz: {satir} (son satır {son_satir})",
            "sütun yapılandırması sayfayla uyumsuz: {ayrinti}",
            "birden fazla kimlik sütunu: {}",
            "grup büyüklükleri katılımcı sayısını aşıyor: {n_t} + {n_c} > {n}",
            "grup çok küçük: {n_t} / {n_c}",
            "azami çekim sayısı aşıldı: {cekim} (r = {r}, K = {k}, N = {n})",
            "geçersiz yapılandırma: {0}",
            "sütunda çelişkili ondalık ayırıcı: {sutun}",
            "sütunda ondalık ayırıcı belirsiz: {sutun}",
            "değişken sayısı çok fazla: {k} (sınır {sinir})",
            "veri matrisi çok büyük: {n} × {k}",
            "hücre çok uzun: satır {satir}, sütun {sutun}, uzunluk {uzunluk}",
            "sonuç dosyasının biçim sürümü yeni: {surum} (desteklenen {desteklenen})",
            "parametreler okunamadı: {0}",
            "birden çok parametreler sayfası: {}",
            "şablon sürümü yeni: {surum} (desteklenen {desteklenen})",
            "şablon okunamadı: {0}",
            "eşik ulaşılamaz: {sutun} (sınır {sinir}, a {a})",
            "iç hata: {0}",
        ],
        "CoreError'ın thiserror Display'i yalnız Debug/günlük içindir; arayüz ayrinti_dilde alır, serde yolu gomulu_tohum",
    ),
    (
        "encode/levels.rs",
        &["düzeyin JSON adı yok"],
        "erişilemez serde iletisi: her işaretli düzeyin JSON adı vardır (ozel_adi)",
    ),
    (
        "io/parse.rs",
        &["Sütun {harf}"],
        "boş başlığa verilen ad verinin kimliğidir (şablon eşleştirmesi, atama başlıkları); dile bağlanamaz",
    ),
    (
        "schema/suggest.rs",
        &["İ"],
        "kimlik benzeri başlık tanımada Türkçe büyük İ'nin küçültülmesi; metin değil",
    ),
];

/// Mandallı geçici istisna (proje sahibi, 1 Ocak 2027; Görev 20, seçenek B): v0.5.0 analiz
/// modunun metinleri henüz metin sistemine taşınmadı. `src/analiz/` altındaki kalıntılar en çok
/// `ANALIZ_MANDALI.1` tanedir (birleştirme günündeki sayı); sayı artarsa ya da bu yolun dışında
/// yeni bir dize çıkarsa test düşer. Görev 20d bu istisnayı tamamen kaldırır (d'nin gözden
/// geçirmesi bunu denetler).
const ANALIZ_MANDALI: (&str, usize, &str) = (
    "analiz/",
    156,
    "Görev 20d'ye kadar: analiz metinleri metin sistemine taşınınca kaldırılır",
);

/// Mandal: `kalan` (izin listesi dışındaki kalıntılar) içinden `onek` altındakileri ayırır.
/// Sayıları `tavan`'ı aşarsa `Err`; aşmazsa yolun dışında kalanları döner.
fn mandal_uygula(
    kalan: Vec<(String, usize, String)>,
    onek: &str,
    tavan: usize,
) -> Result<Vec<(String, usize, String)>, String> {
    let (ic, dis): (Vec<_>, Vec<_>) = kalan.into_iter().partition(|(d, _, _)| d.starts_with(onek));
    if ic.len() > tavan {
        let liste: Vec<String> = ic
            .iter()
            .map(|(d, s, m)| format!("src/{d}:{s}: {m}"))
            .collect();
        return Err(format!(
            "src/{onek} altında {} Türkçe dize sabiti var, mandalın tavanı {tavan} (Görev 20d'ye \
             kadar yeni analiz metni metin/'e yazılır):\n{}",
            ic.len(),
            liste.join("\n")
        ));
    }
    Ok(dis)
}

const TURKCE_HARFLER: [char; 12] = ['ç', 'ğ', 'ı', 'ö', 'ş', 'ü', 'Ç', 'Ğ', 'İ', 'Ö', 'Ş', 'Ü'];

/// Bir dize ya da karakter sabiti: bayt konumu, satırı ve metni (tırnaklar dahil, kaynaktaki gibi).
struct Sabit {
    konum: usize,
    satir: usize,
    metin: String,
}

/// Kaynağı çözümler: dize ve karakter sabitleri ile, yorumlar ve sabitler boşlukla örtülmüş kod
/// (satırlar korunur; test öğelerini bulmak için).
fn cozumle(kaynak: &str) -> (Vec<Sabit>, Vec<char>) {
    let c: Vec<char> = kaynak.chars().collect();
    let mut kod = c.clone();
    let mut sabitler = Vec::new();
    let mut satir = 1;
    let mut i = 0;
    // Örtme: satır sonları dışında her karakteri boşluk yapar.
    let ort = |kod: &mut Vec<char>, a: usize, b: usize| {
        for k in kod.iter_mut().take(b).skip(a) {
            if *k != '\n' {
                *k = ' ';
            }
        }
    };
    let satir_say = |a: usize, b: usize| c[a..b].iter().filter(|&&x| x == '\n').count();
    while i < c.len() {
        let ch = c[i];
        let sonraki = c.get(i + 1).copied();
        if ch == '\n' {
            satir += 1;
            i += 1;
        } else if ch == '/' && sonraki == Some('/') {
            let bas = i;
            while i < c.len() && c[i] != '\n' {
                i += 1;
            }
            ort(&mut kod, bas, i);
        } else if ch == '/' && sonraki == Some('*') {
            let bas = i;
            let mut derinlik = 0;
            while i < c.len() {
                if c[i] == '/' && c.get(i + 1) == Some(&'*') {
                    derinlik += 1;
                    i += 2;
                } else if c[i] == '*' && c.get(i + 1) == Some(&'/') {
                    derinlik -= 1;
                    i += 2;
                    if derinlik == 0 {
                        break;
                    }
                } else {
                    i += 1;
                }
            }
            satir += satir_say(bas, i);
            ort(&mut kod, bas, i);
        } else if let Some(son) = ham_dize(&c, i) {
            sabitler.push(Sabit {
                konum: i,
                satir,
                metin: c[i..son].iter().collect(),
            });
            satir += satir_say(i, son);
            ort(&mut kod, i, son);
            i = son;
        } else if ch == '"' || (ch == 'b' && sonraki == Some('"') && !kimlik_ici(&c, i)) {
            let bas = i;
            i += if ch == 'b' { 2 } else { 1 };
            while i < c.len() && c[i] != '"' {
                i += if c[i] == '\\' { 2 } else { 1 };
            }
            i += 1;
            sabitler.push(Sabit {
                konum: bas,
                satir,
                metin: c[bas..i].iter().collect(),
            });
            satir += satir_say(bas, i);
            ort(&mut kod, bas, i);
        } else if ch == '\'' {
            // Karakter sabiti mi, yaşam süresi mi?
            let son = if sonraki == Some('\\') {
                let mut j = i + 2;
                while j < c.len() && c[j] != '\'' {
                    j += 1;
                }
                Some(j + 1)
            } else if c.get(i + 2) == Some(&'\'') {
                Some(i + 3)
            } else {
                None
            };
            match son {
                Some(son) => {
                    sabitler.push(Sabit {
                        konum: i,
                        satir,
                        metin: c[i..son].iter().collect(),
                    });
                    ort(&mut kod, i, son);
                    i = son;
                }
                None => i += 1,
            }
        } else {
            i += 1;
        }
    }
    (sabitler, kod)
}

/// `i` bir kimliğin içinde mi (önceki karakter harf, rakam ya da `_`)?
fn kimlik_ici(c: &[char], i: usize) -> bool {
    i > 0 && (c[i - 1].is_alphanumeric() || c[i - 1] == '_')
}

/// `i`'de `r"…"`, `r#"…"#`, `br"…"` biçiminde bir ham dize başlıyorsa bittiği konum.
fn ham_dize(c: &[char], i: usize) -> Option<usize> {
    if kimlik_ici(c, i) {
        return None;
    }
    let mut j = i;
    if c.get(j) == Some(&'b') {
        j += 1;
    }
    if c.get(j) != Some(&'r') {
        return None;
    }
    j += 1;
    let mut diyez = 0;
    while c.get(j) == Some(&'#') {
        diyez += 1;
        j += 1;
    }
    if c.get(j) != Some(&'"') {
        return None;
    }
    j += 1;
    while j < c.len() {
        if c[j] == '"' && (1..=diyez).all(|k| c.get(j + k) == Some(&'#')) {
            return Some(j + 1 + diyez);
        }
        j += 1;
    }
    Some(c.len())
}

/// Test öğelerinin (`#[cfg(test)]`, `#[cfg(feature = "test-helpers")]`) kaynaktaki aralıkları.
/// Konumlar karakter sırasıdır (`cozumle` gibi).
fn test_araliklari(kod_s: &[char], kaynak: &str) -> Vec<(usize, usize)> {
    // Örtülmüş kodda dize sabitleri boşluktur; `test-helpers` özelliğini kaynaktan tanırız.
    let kaynak_c: Vec<char> = kaynak.chars().collect();
    let mut araliklar = Vec::new();
    let mut i = 0;
    while i + 6 < kod_s.len() {
        if kod_s[i] == '#' && kod_s[i + 1] == '[' {
            let mut j = i + 2;
            while j < kod_s.len() && kod_s[j] != ']' {
                j += 1;
            }
            let oznitelik: String = kaynak_c[i..=j.min(kaynak_c.len() - 1)].iter().collect();
            let duz: String = oznitelik.chars().filter(|c| !c.is_whitespace()).collect();
            if duz == "#[cfg(test)]" || duz == "#[cfg(feature=\"test-helpers\")]" {
                // Öğenin sonu: ilk `;` ya da ilk `{` ile eşleşen `}`.
                let mut k = j + 1;
                while k < kod_s.len() && kod_s[k] != '{' && kod_s[k] != ';' {
                    k += 1;
                }
                if k < kod_s.len() && kod_s[k] == '{' {
                    let mut derinlik = 0;
                    while k < kod_s.len() {
                        match kod_s[k] {
                            '{' => derinlik += 1,
                            '}' => {
                                derinlik -= 1;
                                if derinlik == 0 {
                                    break;
                                }
                            }
                            _ => {}
                        }
                        k += 1;
                    }
                }
                araliklar.push((i, k));
                i = k;
                continue;
            }
            i = j;
        }
        i += 1;
    }
    araliklar
}

fn rs_dosyalari(dizin: &Path, v: &mut Vec<PathBuf>) {
    let mut girdiler: Vec<_> = fs::read_dir(dizin)
        .unwrap()
        .map(|g| g.unwrap().path())
        .collect();
    girdiler.sort();
    for yol in girdiler {
        if yol.is_dir() {
            rs_dosyalari(&yol, v);
        } else if yol.extension().is_some_and(|e| e == "rs") {
            v.push(yol);
        }
    }
}

/// `src/` altında (metin/ hariç) Türkçe harf içeren, test dışı dize sabitleri: (dosya, satır, metin).
fn kalintilar() -> Vec<(String, usize, String)> {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut dosyalar = Vec::new();
    rs_dosyalari(&src, &mut dosyalar);
    let mut bulunan = Vec::new();
    for yol in dosyalar {
        let goreli = yol
            .strip_prefix(&src)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        if goreli.starts_with("metin/") {
            continue;
        }
        let kaynak = fs::read_to_string(&yol).unwrap();
        let (sabitler, kod) = cozumle(&kaynak);
        let araliklar = test_araliklari(&kod, &kaynak);
        for s in sabitler {
            if araliklar.iter().any(|&(a, b)| s.konum >= a && s.konum <= b) {
                continue;
            }
            if s.metin.chars().any(|c| TURKCE_HARFLER.contains(&c)) {
                bulunan.push((goreli.clone(), s.satir, s.metin));
            }
        }
    }
    bulunan
}

/// Sabitin kaynaktaki metninden tırnaklar (ve `r#`, `b` önekleri) atılmış hali.
fn ic_metin(m: &str) -> &str {
    let m = m.trim_start_matches(['b', 'r', '#']);
    let m = m.trim_end_matches('#');
    m.strip_prefix(['"', '\''])
        .and_then(|m| m.strip_suffix(['"', '\'']))
        .unwrap_or(m)
}

#[test]
fn metin_modulu_disinda_turkce_dize_yok() {
    let kalan: Vec<_> = kalintilar()
        .into_iter()
        .filter(|(dosya, _, metin)| {
            !IZINLI
                .iter()
                .any(|(d, m, _)| d == dosya && m.contains(&ic_metin(metin)))
        })
        .collect();
    let (onek, tavan, neden) = ANALIZ_MANDALI;
    assert!(!neden.trim().is_empty(), "ANALIZ_MANDALI: neden yazılmamış");
    let kalan = mandal_uygula(kalan, onek, tavan).unwrap_or_else(|e| panic!("{e}"));
    let liste: Vec<String> = kalan
        .iter()
        .map(|(d, s, m)| format!("src/{d}:{s}: {m}"))
        .collect();
    assert!(
        kalan.is_empty(),
        "metin modülü dışında {} Türkçe dize sabiti var (metin/'e taşıyın ya da nedeniyle \
         IZINLI'ye yazın):\n{}",
        kalan.len(),
        liste.join("\n")
    );
}

/// Mandalın kendisi: tavanda geçer, tavanın bir fazlasında düşer; yolun dışındaki dize her zaman
/// kalır (sayıdan bağımsız).
#[test]
fn analiz_mandali_tavani_asinca_duser() {
    let kalinti = |d: &str, i: usize| (d.to_string(), i, format!("\"ç{i}\""));
    let tavanda: Vec<_> = (0..156).map(|i| kalinti("analiz/metinler.rs", i)).collect();
    assert_eq!(mandal_uygula(tavanda.clone(), "analiz/", 156), Ok(vec![]));
    let mut fazla = tavanda.clone();
    fazla.push(kalinti("analiz/akis.rs", 156));
    assert!(
        mandal_uygula(fazla, "analiz/", 156).is_err(),
        "157 kalıntı tavanı (156) aşar; mandal düşmeliydi"
    );
    let mut disarida = tavanda;
    disarida.push(kalinti("rerand.rs", 1));
    assert_eq!(
        mandal_uygula(disarida, "analiz/", 156),
        Ok(vec![kalinti("rerand.rs", 1)])
    );
}

/// Mandalın tavanı bugünkü sayıdır: `src/analiz/` altındaki kalıntılar tavanı aşmaz.
#[test]
fn analiz_mandali_bugunku_sayida() {
    let (onek, tavan, _) = ANALIZ_MANDALI;
    let sayi = kalintilar()
        .iter()
        .filter(|(d, _, _)| d.starts_with(onek))
        .count();
    println!("src/{onek} altında {sayi} kalıntı, tavan {tavan}");
    assert!(
        sayi <= tavan,
        "src/{onek} altında {sayi} kalıntı, tavan {tavan}"
    );
}

#[test]
fn izin_listesinde_olu_girdi_yok() {
    let bulunan = kalintilar();
    for (d, metinler, neden) in IZINLI {
        assert!(!neden.trim().is_empty(), "{d}: neden yazılmamış");
        for m in *metinler {
            assert!(
                bulunan
                    .iter()
                    .any(|(bd, _, bm)| bd == d && ic_metin(bm) == *m),
                "IZINLI'deki girdi artık kaynakta yok: src/{d}: {m}"
            );
        }
    }
}

#[test]
fn cozumleyici_yorumlari_ve_test_kodunu_atlar() {
    let kaynak = r####"
// "yorumdaki ç"
/* "blok ç" /* iç ç */ */
fn f<'a>(x: &'a str) -> char { let _ = "kod ş"; let _ = r#"ham "ğ""#; 'ı' }
#[cfg(test)]
mod tests { fn g() { let _ = "test ü"; } }
fn h() { let _ = b"x"; let _ = "son ö"; }
"####;
    let (sabitler, kod) = cozumle(kaynak);
    let araliklar = test_araliklari(&kod, kaynak);
    let kalan: Vec<String> = sabitler
        .into_iter()
        .filter(|s| !araliklar.iter().any(|&(a, b)| s.konum >= a && s.konum <= b))
        .map(|s| format!("{}:{}", s.satir, s.metin))
        .collect();
    assert_eq!(
        kalan,
        vec![
            "4:\"kod ş\"",
            "4:r#\"ham \"ğ\"\"#",
            "4:'ı'",
            "7:b\"x\"",
            "7:\"son ö\""
        ]
    );
}
