# Faz 1a: Ortak tipler, okuma, şema, kodlama — uygulama planı

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** `crates/core`'a Faz 1'in ortak tiplerini, belirlenimcilik altyapısını, sayfa ayrıştırmayı, sütun türü önerisini ve değişken kodlamasını eklemek; çıktı, 1b'nin tabakalama ve yeniden rastgelelemesine doğrudan girdi olan `EncodedMatrix`'tir.

**Architecture:** Akış `bytes → parse_sheet → ParsedSheet → (analyze_sheet → SheetSchema) → encode(config) → EncodedMatrix`. Her adım saf işlevdir; hata `CoreError`, uyarı `Uyari` olarak döner. Rastgelelik, ChaCha20 anahtarı ve akışları açıkça kurulan tek bir modülden gelir; çekirdekte platforma bağlı kayan nokta yöntemleri Clippy ile yasaktır.

**Tech Stack:** Rust 2024, calamine 0.40.0, rand_chacha 0.10.0, serde, thiserror; testlerde proptest ve serde_json.

**Spec:** `docs/superpowers/specs/2026-12-10-faz1-cekirdek-design.md` (bu plan §5.1, §5.2, §5.3, §5.4, §5.9 ve §6.1'i uygular; §7 "1a").

**Dal:** `faz1-tasarim` üzerinden açılan `faz1a`.

**Kapsam notu:** Tasarımın 1a listesindeki "`math` modülünün iskeleti", 1a'da onu kullanan kod olmadığı için 1b'ye bırakıldı.

## Global Constraints

- `crates/core` WASM'a bağımlı değildir; `scripts/check-core-deps.sh` geçmelidir.
- `panic` yok: kullanıcı girdisinden gelen her yol `Result<_, CoreError>` döner; `unwrap`/`expect` yalnızca testlerde.
- Her hata ve uyarının kalıcı bir kodu vardır (`kod()`), BÜYÜK_HARF_ALT_ÇİZGİ biçiminde ve serde etiketiyle aynı.
- Paralellik yok; toplamalar belgelenmiş sabit sırada (kişiler dosya sırasıyla, sütunlar sütun sırasıyla).
- Çekirdekte `f64`/`f32` için `ln, log, log2, log10, ln_1p, exp, exp2, exp_m1, powf, powi, hypot, sin, cos, tan, asin, acos, atan, atan2, sinh, cosh, tanh, cbrt, mul_add` kullanılmaz (Clippy `disallowed-methods`). `+ − × ÷ sqrt`, `str::parse::<f64>` ve `{}` biçimlendirmesi serbesttir.
- Rastgelelik yalnızca `ChaCha20Rng`; anahtar = tohumun küçük-endian 8 baytı + 24 sıfır bayt; akışlar 0 (çekim), 1 (eşitlik bozma), 2 (permütasyon). `rand`'ın `gen_range`/`shuffle` işlevleri kullanılmaz.
- Bağımlılık sürümleri `[workspace.dependencies]`'te tam sürümle yazılır, `Cargo.lock` işlenir.
- Gerçek katılımcı verisi yok; testler `testdata/` ve kodda kurulan sentetik verilerle.
- Kullanıcıya görünen metinler (sütun adları, düzey adları, uyarı ayrıntıları) Türkçe: "Sütun X", "Diğer", "Eksik", "DOĞRU", "YANLIŞ".
- Mevcut 11 testdata dosyasının baytları değişmez (Faz 0 e2e testi `ornek-kucuk.xlsx`'e bağlı).
- Her görev sonunda: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --locked` geçer.

## Review Focus

1. **Sayısal sütunda sayı olmayan metin** ("bilinmiyor", "-"): kullanıcı veri girişinde böyle yazar. Beklenen: hücre eksik sayılır, `SAYI_OLMAYAN_DEGER` uyarısı sütunu ve Excel satır numaralarını verir; atama durmaz. → Görev 8, `sayi_olmayan_metin_eksik_ve_uyari`.
2. **Yanlış başlık satırı** (veri bitiminden sonraki satır, 0, boş sayfa): beklenen tipli hata `BASLIK_SATIRI_GECERSIZ`, panik yok. → Görev 4, `baslik_satiri_gecersiz`.
3. **Eski dosyaya göre yazılmış yapılandırma** (sütun eklenmiş/adı değişmiş): beklenen `SUTUN_YAPILANDIRMASI_UYUMSUZ`, sessizce yanlış sütunu kullanmamak. → Görev 8, `yapilandirma_uyumsuz`.
4. **Boşluk ve sayı biçimi farkları** ("Kadın " / "Kadın", `3` / `3.0` / metin "3"): beklenen tek düzey. → Görev 6, `bosluk_ve_sayi_bicimi_tek_duzey`.
5. **Yalnızca boşluk içeren hücreler/satırlar** ("   "): beklenen eksik hücre; tamamı böyle olan satır boş satır sayılır ve atlanır. → Görev 4, `yalnizca_bosluklu_satir_bos_sayilir`.

---

### Task 1: Belirlenimcilik altyapısı (Clippy yasakları + üreteç)

**Files:**
- Create: `crates/core/clippy.toml`
- Create: `crates/core/src/rng.rs`
- Modify: `crates/core/src/lib.rs` (modül bildirimi)
- Modify: `crates/core/Cargo.toml` (`rand_chacha.workspace = true`)

**Interfaces:**
- Produces:
  - `pub(crate) enum Akis { Cekim, EsitlikBozma, Permutasyon }` — akış numaraları 0, 1, 2.
  - `pub(crate) fn uretec(tohum: u64, akis: Akis) -> rand_chacha::ChaCha20Rng`
  - `pub(crate) fn aralikli(rng: &mut ChaCha20Rng, n: u64) -> u64` — `0..n`, `n ≥ 1` (n = 0 için `debug_assert!`; çağıranlar n ≥ 1 garanti eder).

- [ ] **Step 1: `crates/core/clippy.toml` yaz**

Global Constraints'teki her yöntem için hem `f64::` hem `f32::` girdisi, `reason = "platforma bağlı sonuç; libm kullanın (tasarım §5.1-3)"`.

- [ ] **Step 2: Yasağın çalıştığını doğrula**

`crates/core/src/lib.rs`'e geçici olarak `pub fn _deneme() -> f64 { 2.0f64.ln() }` ekle.
Run: `cargo clippy -p equiset-core -- -D warnings`
Expected: `use of a disallowed method `f64::ln`` hatası. Satırı geri sil, komut yeniden geçer.

- [ ] **Step 3: Başarısız testleri yaz (`rng.rs` içinde `#[cfg(test)] mod tests`)**

```rust
#[test]
fn ayni_tohum_ayni_dizi() {
    let mut a = uretec(42, Akis::Cekim);
    let mut b = uretec(42, Akis::Cekim);
    for _ in 0..100 { assert_eq!(a.next_u64(), b.next_u64()); }
}

#[test]
fn akislar_birbirinden_farkli() {
    let a = uretec(42, Akis::Cekim).next_u64();
    let b = uretec(42, Akis::EsitlikBozma).next_u64();
    let c = uretec(42, Akis::Permutasyon).next_u64();
    assert!(a != b && b != c && a != c);
}

#[test]
fn anahtar_kurulumu_sabit() {
    // İlk çalıştırmada üretilen değerler buraya yazılır ve sabitlenir.
    // Bu test, rand_chacha ya da anahtar kurulumu değişirse düşmelidir.
    let mut r = uretec(0x0123_4567_89AB_CDEF, Akis::Cekim);
    assert_eq!([r.next_u64(), r.next_u64(), r.next_u64()], [/* SABİTLE */]);
}

#[test]
fn aralikli_sabit_dizi() {
    let mut r = uretec(7, Akis::Cekim);
    let v: Vec<u64> = (0..8).map(|_| aralikli(&mut r, 10)).collect();
    assert_eq!(v, vec![/* SABİTLE */]);
}

#[test]
fn aralikli_sinirda_ve_tekduze() {
    let mut r = uretec(1, Akis::Cekim);
    assert_eq!(aralikli(&mut r, 1), 0);
    let mut sayac = [0u32; 6];
    for _ in 0..60_000 { sayac[aralikli(&mut r, 6) as usize] += 1; }
    for s in sayac { assert!((9_600..=10_400).contains(&s), "{sayac:?}"); }
}
```

`SABİTLE` yerleri: önce boş bırakılıp test çalıştırılır, hata iletisindeki gerçek değerler yazılır. Değerlerin `aralikli` için `0..10` aralığında olduğu gözle denetlenir.

- [ ] **Step 4: Testi çalıştır, derleme hatasıyla düştüğünü gör**

Run: `cargo test -p equiset-core rng`
Expected: FAIL (`uretec` tanımlı değil).

- [ ] **Step 5: `uretec` ve `aralikli`'yi yaz**

```rust
pub(crate) fn uretec(tohum: u64, akis: Akis) -> ChaCha20Rng {
    let mut anahtar = [0u8; 32];
    anahtar[..8].copy_from_slice(&tohum.to_le_bytes());
    let mut r = ChaCha20Rng::from_seed(anahtar);
    r.set_stream(akis as u64);
    r
}

/// Lemire (2019), "Fast random integer generation in an interval"; reddetmeli, yansız.
pub(crate) fn aralikli(rng: &mut ChaCha20Rng, n: u64) -> u64 {
    let mut m = u128::from(rng.next_u64()) * u128::from(n);
    let mut alt = m as u64;
    if alt < n {
        let esik = n.wrapping_neg() % n;
        while alt < esik {
            m = u128::from(rng.next_u64()) * u128::from(n);
            alt = m as u64;
        }
    }
    (m >> 64) as u64
}
```

`Akis` `#[repr(u64)]` ile 0, 1, 2 değerlerini taşır.

- [ ] **Step 6: Sabitleri yaz ve testleri geçir**

Run: `cargo test -p equiset-core rng`
Expected: 5 test PASS.

- [ ] **Step 7: Commit**

```bash
git add crates/core/clippy.toml crates/core/src/rng.rs crates/core/src/lib.rs crates/core/Cargo.toml Cargo.lock
git commit -m "feat(core): ChaCha20 üreteci, akışlar, yansız aralıklı tamsayı; platforma bağlı float yöntemleri yasak"
```

---

### Task 2: Ortak tipler (yapılandırma, hatalar, uyarılar)

**Files:**
- Create: `crates/core/src/config.rs`
- Create: `crates/core/src/uyari.rs`
- Modify: `crates/core/src/error.rs`
- Modify: `crates/core/src/lib.rs` (modüller ve yeniden dışa aktarımlar)
- Modify: `crates/wasm/src/types.rs` (yalnızca `ayrinti()` imza değişikliğine uyum)
- Modify: `Cargo.toml` (workspace'e `serde_json = "1.0.157"`), `crates/core/Cargo.toml` (`[dev-dependencies] serde_json`)

**Interfaces:**
- Produces (`config.rs`, hepsi `Debug, Clone, PartialEq, Serialize, Deserialize`):
  ```rust
  pub struct AllocationConfig {
      pub input_name: String, pub sheet: String, pub header_row: u32,
      pub columns: Vec<ColumnSpec>, pub n_t: u32, pub n_c: u32,
      pub group_labels: (String, String), pub p_a: AcceptanceProb,
      pub missing: MissingMethod, pub seed: u64, pub created_at_unix_ms: i64,
  }
  pub struct ColumnSpec { pub index: u32, pub header: String, pub role: Role, pub merges: Vec<LevelMerge> }
  pub enum Role { Id, Numeric, Categorical, Stratum, Unused }          // serde: snake_case
  pub struct LevelMerge { pub from: Vec<String>, pub to: String }
  pub enum AcceptanceProb { P05, P01, P001 }                           // serde: "0.05", "0.01", "0.001"
  impl AcceptanceProb { pub fn value(self) -> f64 }                    // 0.05, 0.01, 0.001
  pub enum MissingMethod { MeanIndicator, ExcludeRows }                // serde: snake_case; Default = MeanIndicator
  pub const VARSAYILAN_ETIKETLER: (&str, &str) = ("Deney", "Kontrol");
  ```
  `ColumnSpec::index` = `ParsedSheet::headers` içindeki 0 tabanlı sıra (Excel sütunu değil).
- Produces (`error.rs`): mevcut `Okunamadi(String)`, `BosDosya`, `Yazilamadi(String)` korunur; eklenenler ve kodları:
  ```rust
  SayfaYok { sayfa: String }                                   // SAYFA_YOK
  BaslikSatiriGecersiz { satir: u32, son_satir: u32 }           // BASLIK_SATIRI_GECERSIZ
  SutunYapilandirmasiUyumsuz { ayrinti: String }                // SUTUN_YAPILANDIRMASI_UYUMSUZ
  BirdenFazlaKimlik { sutunlar: Vec<String> }                   // BIRDEN_FAZLA_KIMLIK
  GrupBuyukluguAsimi { n_t: u32, n_c: u32, n: u32 }             // GRUP_BUYUKLUGU_ASIMI
  GrupCokKucuk { n_t: u32, n_c: u32 }                           // GRUP_COK_KUCUK
  AzamiCekimAsildi { cekim: u64 }                               // AZAMI_CEKIM_ASILDI (1b ayrıntı ekleyebilir)
  KabulYok                                                      // KABUL_YOK
  GecersizYapilandirma(String)                                  // GECERSIZ_YAPILANDIRMA
  IcHata(String)                                                // IC_HATA
  ```
  `pub fn ayrinti(&self) -> String` (eskiden `&str`): yapılandırılmış varyantlarda alanların kısa Türkçe dökümü (ör. `"sayfa: Veri2"`), `BosDosya`/`KabulYok` için boş.
- Produces (`uyari.rs`): `#[serde(tag = "kod", rename_all = "SCREAMING_SNAKE_CASE")] pub enum Uyari` ve `pub fn kod(&self) -> &'static str`:
  ```rust
  YinelenenKimlik { sutun: String, degerler: Vec<YinelenenDeger> }   // YinelenenDeger { deger: String, satirlar: Vec<u32> }
  SabitSutun { sutun: String }
  BosSutun { sutun: String }
  CokDuzeyli { sutun: String, duzey_sayisi: u32 }
  NadirDuzey { sutun: String, duzeyler: Vec<String> }
  BirlesikHucre { bolge_sayisi: u32 }
  HataliHucre { sutun: String, satirlar: Vec<u32> }
  BosSatir { sayi: u32 }
  YinelenenBaslik { baslik: String, yeni_ad: String }
  SayiOlmayanDeger { sutun: String, satirlar: Vec<u32> }
  EksikNedeniyleDisarida { sayi: u32 }
  TabakaBirlestirildi { ozgun: Vec<String>, hedef: String }          // 1b kullanır
  TabakalamaKapali                                                    // 1b kullanır
  OlcutYok                                                            // 1b kullanır
  ```
  Bütün `satirlar` alanları Excel satır numarasıdır (1 tabanlı).

- [ ] **Step 1: Başarısız testleri yaz**

`config.rs` testleri:
```rust
#[test]
fn p_a_serde_metin() {
    assert_eq!(serde_json::to_string(&AcceptanceProb::P01).unwrap(), "\"0.01\"");
    assert_eq!(serde_json::from_str::<AcceptanceProb>("\"0.001\"").unwrap(), AcceptanceProb::P001);
    assert_eq!(AcceptanceProb::P05.value(), 0.05);
}

#[test]
fn yapilandirma_gidis_donus() {
    let c = AllocationConfig { /* her alan dolu, iki ColumnSpec, biri merges'li, seed = u64::MAX */ };
    let j = serde_json::to_string(&c).unwrap();
    assert_eq!(serde_json::from_str::<AllocationConfig>(&j).unwrap(), c);
    assert!(j.contains("\"mean_indicator\"") && j.contains("\"categorical\""));
}

#[test]
fn eksik_yontemi_varsayilan() { assert_eq!(MissingMethod::default(), MissingMethod::MeanIndicator); }
```
`uyari.rs` ve `error.rs` testleri:
```rust
#[test]
fn uyari_kod_serde_etiketiyle_ayni() {
    for u in ornek_uyarilar() {          // her varyanttan bir örnek
        let v = serde_json::to_value(&u).unwrap();
        assert_eq!(v["kod"], u.kod());
    }
}

#[test]
fn hata_kodlari_benzersiz_ve_buyuk_harf() {
    let kodlar: Vec<&str> = ornek_hatalar().iter().map(|e| e.kod()).collect();   // her varyanttan bir örnek
    let mut tekil = kodlar.clone(); tekil.sort(); tekil.dedup();
    assert_eq!(tekil.len(), kodlar.len());
    assert!(kodlar.iter().all(|k| k.chars().all(|c| c.is_ascii_uppercase() || c == '_')));
}

#[test]
fn ayrinti_yapilandirilmis() {
    assert_eq!(CoreError::SayfaYok { sayfa: "Veri2".into() }.ayrinti(), "sayfa: Veri2");
    assert_eq!(CoreError::BosDosya.ayrinti(), "");
}
```

- [ ] **Step 2: Testleri çalıştır, düştüğünü gör**

Run: `cargo test -p equiset-core config uyari error`
Expected: FAIL (tipler tanımlı değil).

- [ ] **Step 3: Tipleri yaz; `crates/wasm/src/types.rs`'teki `ayrinti: e.ayrinti().into()` derlenmeye devam etmeli**

`ornek_hatalar()`/`ornek_uyarilar()` test yardımcıları, yeni bir varyant eklenince `match` ile derleme hatası verecek biçimde yazılır (her varyanttan bir örnek döndüren, varyantı adıyla eşleyen yardımcı `match`).

- [ ] **Step 4: Testleri geçir**

Run: `cargo test --workspace --locked`
Expected: PASS (wasm crate'inin `hata_donusumu_kod_ve_ayrinti` testi dahil).

- [ ] **Step 5: Commit**

```bash
git add Cargo.toml Cargo.lock crates/core crates/wasm/src/types.rs
git commit -m "feat(core): AllocationConfig, hata kodları ve uyarı tipi"
```

---

### Task 3: testdata-gen eklemeleri (`eksik-veri.xlsx`, `tabakali-600.xlsx`)

**Files:**
- Modify: `crates/testdata-gen/src/dosyalar.rs` (iki tanım listenin **sonuna** eklenir; mevcut dosyaların tohumu `TOHUM ^ sıra` olduğu için sıra korunmalı)
- Modify: `crates/testdata-gen/src/lib.rs` (belge yorumu "11" → "13")
- Modify: `crates/core/tests/testdata.rs:412` (`assert_eq!(dosyalar.len(), 13)`)
- Create (üretilir): `testdata/eksik-veri.xlsx`, `testdata/tabakali-600.xlsx`; `testdata/README.md` yeniden üretilir

**Interfaces:**
- Produces (1a ve 1b testleri bu sabitlere dayanır):
  - `eksik-veri.xlsx`, sayfa `Sheet1`, başlık satırı 1, 40 veri satırı (i = 1..40, Excel satırı i+1). Başlıklar: `["Kimlik", "Yaş", "Gelir", "Cinsiyet", "Bölge", "Kayıt tarihi", "Gönüllü"]`.
    - Kimlik `K001`…`K040`.
    - Yaş: `18 + sec(48)` sayı; **i % 10 == 5 ise boş** (i = 5, 15, 25, 35 → 4 eksik).
    - Gelir: `20_000 + sec(80_000)` sayı; **i % 7 == 0 ise boş** (7, 14, 21, 28, 35 → 5 eksik).
    - Cinsiyet: `CINSIYET[sec(2)]`; **i % 13 == 0 ise boş** (13, 26, 39 → 3 eksik).
    - Bölge: i = 1 → `"Merkez"`, i = 2 → `"Ada"`, diğerleri `["Kuzey", "Güney", "Doğu", "Batı"][sec(4)]`.
    - Kayıt tarihi: `write_datetime_with_format`, 2025-01-01 + i gün, biçim `"dd.mm.yyyy"`.
    - Gönüllü: `write_boolean(sec(2) == 0)`.
    - Bir değişkende eksik olan satırlar: {5, 7, 13, 14, 15, 21, 25, 26, 28, 35, 39} → 11 satır.
  - `tabakali-600.xlsx`, sayfa `Sheet1`, 600 veri satırı. Başlıklar: `["Kimlik", "Yaş", "Puan", "Gelir", "Cinsiyet", "Öğrenim düzeyi", "İl", "Şube"]`.
    - Kimlik `K001`…`K600`; Yaş `18 + sec(48)`; Puan `sec(1000) / 10`; Gelir `20_000 + sec(80_000)`; Cinsiyet, Öğrenim düzeyi, Şube mevcut sabit dizilerden `sec` ile.
    - İl, `b = (i − 1) % 100` ile **belirlenimci**: b < 40 Ankara, < 75 İstanbul, < 95 İzmir, < 99 Bursa, aksi Trabzon → 240 / 210 / 120 / 24 / 6.

- [ ] **Step 1: Başarısız testi yaz (`crates/testdata-gen/tests/` altında yeni `yeni_dosyalar.rs`)**

```rust
#[test]
fn yeni_dosyalar_tanimli_ve_sirasi_sonda() {
    let b = equiset_testdata_gen::beklenen_basliklar();
    assert_eq!(b.len(), 13);
    assert_eq!(b[11].0, "eksik-veri.xlsx");
    assert_eq!(b[12].0, "tabakali-600.xlsx");
}
```

- [ ] **Step 2: Testi çalıştır, düştüğünü gör**

Run: `cargo test -p equiset-testdata-gen yeni_dosyalar`
Expected: FAIL (`left: 11`).

- [ ] **Step 3: İki yazıcıyı ve tanımı ekle, dosyaları üret**

Run: `cargo run -p equiset-testdata-gen --locked && git status --short testdata`
Expected: yalnızca `eksik-veri.xlsx`, `tabakali-600.xlsx` (yeni) ve `README.md` (değişti). Mevcut 11 xlsx **değişmemiş** olmalı; değiştiyse sıra bozulmuştur.

- [ ] **Step 4: Core testine içerik denetimi ekle (`crates/core/tests/testdata.rs`)**

```rust
#[test]
fn eksik_veri_ham_hucreler() {
    let w = inspect(&oku("eksik-veri.xlsx")).unwrap();
    let s = &w.sheets[0];
    assert_eq!((s.rows, s.cols), (41, 7));
    assert_eq!(s.preview[5][1], Cell::Empty);                    // i = 5, Yaş boş
    assert!(matches!(s.preview[1][5], Cell::DateTime(_)));      // tarih
    assert!(matches!(s.preview[1][6], Cell::Bool(_)));          // mantıksal
    assert_eq!(s.preview[1][4], Cell::String("Merkez".into()));
}
```

- [ ] **Step 5: Testleri geçir**

Run: `cargo test --workspace --locked`
Expected: PASS (`tum_testdata_okunur` 13 dosyayla, `belirlenimci` testi dahil).

- [ ] **Step 6: Commit**

```bash
git add crates/testdata-gen crates/core/tests/testdata.rs testdata/eksik-veri.xlsx testdata/tabakali-600.xlsx testdata/README.md
git commit -m "test(testdata): eksik veri ve tabakalı 600 kişilik sentetik dosyalar"
```

---

### Task 4: Sayfa ayrıştırma (`parse_sheet`)

**Files:**
- Create: `crates/core/src/io/parse.rs`
- Modify: `crates/core/src/io/mod.rs`, `crates/core/src/lib.rs` (dışa aktarım)
- Test: `crates/core/tests/parse.rs`

**Interfaces:**
- Consumes: `Cell` (Faz 0), `CoreError`, `Uyari` (Task 2).
- Produces:
  ```rust
  pub struct ParsedSheet { pub headers: Vec<String>, pub rows: Vec<ParsedRow>, pub warnings: Vec<Uyari> }
  pub struct ParsedRow { pub excel_row: u32, pub cells: Vec<Cell> }   // cells.len() == headers.len()
  pub fn parse_sheet(bytes: &[u8], sheet: &str, header_row: u32) -> Result<ParsedSheet, CoreError>
  pub fn sutun_harfi(sutun0: u32) -> String                           // 0 → "A", 25 → "Z", 26 → "AA"
  ```
  `ParsedSheet`, `ParsedRow` `Debug, Clone, PartialEq, Serialize, Deserialize`.

Kurallar (tasarım §5.3):
- Sayfa adı yoksa `SayfaYok`. Aralık boşsa ya da `header_row` aralığın ilk satırından önce/son satırından sonraysa (ya da 0 ise) `BaslikSatiriGecersiz { satir, son_satir }` (`son_satir` = aralığın son Excel satırı, boş sayfada 0).
- Sütunlar aralığın sütunlarıdır; Excel sütun harfi = `range.start().1 + i`.
- **Birleştirilmiş hücreler:** `Sheets::Xlsx` için `load_merged_regions()` + `merged_regions_by_sheet(sheet)`; `Sheets::Xls` için `worksheet_merge_cells(sheet)`. Kullanımdan kalkmış (`#[deprecated]`) yöntemler çağrılmaz (Clippy `-D warnings`). Her bölgenin sol üst değeri bölgedeki bütün hücrelere kopyalanır (başlık satırı dahil). Başlık satırının altında kalan en az bir hücreyi kapsayan bölge sayısı > 0 ise `BirlesikHucre { bolge_sayisi }`. xlsb/ods'te birleştirme bilgisi okunmaz.
- Başlık adı: hücrenin metni kırpılmış; boşsa `"Sütun {harf}"`. Aynı ad ikinci kez geçerse `"{ad} (2)"`, üçüncüde `"(3)"`…; her yeniden adlandırma için `YinelenenBaslik`.
- Bir hücre şu durumlarda boş sayılır: `Empty`, ya da kırpıldığında boş kalan `String`. Bütün hücreleri boş olan veri satırları atlanır; atlanan sayı > 0 ise `BosSatir { sayi }`.
- `Cell::Error` hücreleri `Cell::Empty`'ye çevrilir; sütun başına bir `HataliHucre { sutun, satirlar }`.
- `cells` ham kalır (metin kırpılmaz; yorumlama `schema`'nın işi). Yalnızca birleştirme kopyası ve hata → boş dönüşümü uygulanır.

- [ ] **Step 1: Başarısız testleri yaz (`crates/core/tests/parse.rs`)**

```rust
#[test]
fn ornek_kucuk_ayristirilir() {
    let p = parse_sheet(&oku("ornek-kucuk.xlsx"), "Katılımcılar", 1).unwrap();
    assert_eq!(p.headers, ["Kimlik", "Yaş", "Cinsiyet", "Öğrenim düzeyi", "İl", "Şube"]);
    assert_eq!(p.rows.len(), 25);
    assert_eq!(p.rows[0].excel_row, 2);
    assert_eq!(p.rows[0].cells[0], Cell::String("K001".into()));
    assert!(p.warnings.is_empty());
}

#[test]
fn bos_satirlar_atlanir() {
    let p = parse_sheet(&oku("bos-satirlar.xlsx"), "Sheet1", 1).unwrap();
    let satirlar: Vec<u32> = p.rows.iter().map(|r| r.excel_row).collect();
    assert_eq!(satirlar, [2, 3, 4, 6, 7, 8, 9, 10, 12, 13, 14, 15]);
    assert!(p.warnings.contains(&Uyari::BosSatir { sayi: 2 }));
}

#[test]
fn birlesik_hucreler_kopyalanir() {
    let p = parse_sheet(&oku("birlesik-hucreler.xlsx"), "Sheet1", 2).unwrap();
    assert_eq!(p.headers, ["Sütun A", "Ön test", "Son test", "Sütun D"]);
    assert_eq!(p.rows.len(), 15);
    let sube: Vec<&Cell> = p.rows.iter().map(|r| &r.cells[3]).collect();
    assert!(sube[..5].iter().all(|c| **c == Cell::String("A".into())));
    assert!(sube[10..].iter().all(|c| **c == Cell::String("C".into())));
    assert!(p.warnings.contains(&Uyari::BirlesikHucre { bolge_sayisi: 3 }));
}

#[test]
fn baslikta_birlesik_bolge_yinelenen_ad_olur() {
    let p = parse_sheet(&oku("birlesik-hucreler.xlsx"), "Sheet1", 1).unwrap();
    assert_eq!(p.headers, ["Kimlik", "Ölçümler", "Ölçümler (2)", "Şube"]);
    assert!(p.warnings.iter().any(|u| matches!(u, Uyari::YinelenenBaslik { yeni_ad, .. } if yeni_ad == "Ölçümler (2)")));
}

#[test]
fn sayfa_yok() {
    assert_eq!(parse_sheet(&oku("cok-sayfali.xlsx"), "Yok", 1).unwrap_err().kod(), "SAYFA_YOK");
}

#[test]
fn baslik_satiri_gecersiz() {
    for (dosya, sayfa, satir) in [("cok-sayfali.xlsx", "Boş", 1), ("ornek-kucuk.xlsx", "Katılımcılar", 0), ("ornek-kucuk.xlsx", "Katılımcılar", 27)] {
        assert_eq!(parse_sheet(&oku(dosya), sayfa, satir).unwrap_err().kod(), "BASLIK_SATIRI_GECERSIZ", "{dosya} {satir}");
    }
}

#[test]
fn son_satir_baslik_olunca_veri_yok() {
    let p = parse_sheet(&oku("ornek-kucuk.xlsx"), "Katılımcılar", 26).unwrap();
    assert!(p.rows.is_empty());
}

#[test]
fn sutun_harfleri() {
    assert_eq!([sutun_harfi(0), sutun_harfi(25), sutun_harfi(26), sutun_harfi(701), sutun_harfi(702)], ["A", "Z", "AA", "ZZ", "AAA"]);
}
```

`yalnizca_bosluklu_satir_bos_sayilir` ve `hata_hucresi_bos_ve_uyari` için, testte rust_xlsxwriter ile geçici bir xlsx baytı kurulur (`Workbook::save_to_buffer`): 3 veri satırı; ortadaki satırın bütün hücreleri `"   "`; bir hücre `write_formula("=1/0")` ile hata (calamine önbellek değeri yoksa boş okuyabilir; bu durumda hata testi `Cell::Error` içeren bir `ParsedSheet` iç yardımcısını doğrudan sınar: dönüşüm `fn hucre_temizle(Cell) -> (Cell, bool)` olarak ayrı yazılır ve birim testle sınanır).

```rust
#[test]
fn yalnizca_bosluklu_satir_bos_sayilir() {
    let p = parse_sheet(&bosluklu_xlsx(), "Sheet1", 1).unwrap();
    assert_eq!(p.rows.len(), 2);
    assert!(p.warnings.contains(&Uyari::BosSatir { sayi: 1 }));
}
```

- [ ] **Step 2: Testleri çalıştır, düştüğünü gör**

Run: `cargo test -p equiset-core --test parse`
Expected: FAIL (`parse_sheet` tanımlı değil).

- [ ] **Step 3: `parse_sheet`'i yaz**

calamine kitabı `open_workbook_auto_from_rs(Cursor::new(bytes))` ile açılır (Faz 0'daki `inspect` gibi); `Sheets` varyantına göre birleştirme bilgisi alınır, sonra `worksheet_range(sheet)`.

- [ ] **Step 4: Testleri geçir**

Run: `cargo test -p equiset-core --test parse && cargo clippy --workspace --all-targets -- -D warnings`
Expected: PASS, uyarı yok.

- [ ] **Step 5: Commit**

```bash
git add crates/core/src/io crates/core/src/lib.rs crates/core/tests/parse.rs
git commit -m "feat(core): parse_sheet: başlık satırı, boş satırlar, birleştirilmiş ve hatalı hücreler"
```

---

### Task 5: Değer yorumlama (`schema::value`)

**Files:**
- Create: `crates/core/src/schema/mod.rs`, `crates/core/src/schema/value.rs`
- Modify: `crates/core/src/lib.rs`

**Interfaces:**
- Produces:
  ```rust
  pub enum Value { Missing, Number { value: f64, leading_zero: bool }, Text(String), Bool(bool), Date(f64) }
  pub fn interpret(c: &Cell) -> Value
  pub fn iso_to_serial(s: &str) -> Option<f64>   // "YYYY-MM-DD" ya da "YYYY-MM-DDTHH:MM:SS[.fff]"
  ```
  `Value::Text` kırpılmış metni taşır.

Kurallar (tasarım §5.3 "Değer yorumlama"):
- `Empty` → `Missing`; `Error` → `Missing`.
- `Float(f)`, `Int(i)` → `Number { value, leading_zero: false }` (`Int(3)` ve `Float(3.0)` aynı değeri verir).
- `String(s)`: `t = s.trim()`; `t` boşsa `Missing`. `t` `^[+-]?\d+([.,]\d+)?$` kalıbına uyuyorsa (regex crate kullanılmaz; elle tarama) virgül noktaya çevrilip `parse::<f64>`; `leading_zero` = işaret atıldıktan sonra tamsayı kısmı birden uzun ve `'0'` ile başlıyor. Uymuyorsa `Text(t)`.
- `Bool(b)` → `Bool(b)`.
- `DateTime(f)` → `Date(f)`; `DateTimeIso(s)` → `iso_to_serial` başarılıysa `Date`, değilse `Text`.
- `DurationIso(s)` → `Text(s.trim())`.
- `iso_to_serial`: seri = 1899-12-30'dan gün sayısı + günün kesri (saat/86400). Takvim dönüşümü tamsayıyla (Howard Hinnant'ın `days_from_civil` algoritması); kayan nokta yalnızca son bölmede.

- [ ] **Step 1: Başarısız testleri yaz (`value.rs` içinde)**

```rust
#[test]
fn yorumlama_tablosu() {
    use Value::*;
    let n = |v| Number { value: v, leading_zero: false };
    let durumlar = [
        (Cell::Empty, Missing),
        (Cell::String("   ".into()), Missing),
        (Cell::Error("#DIV/0!".into()), Missing),
        (Cell::Int(3), n(3.0)),
        (Cell::Float(3.0), n(3.0)),
        (Cell::String(" 12 ".into()), n(12.0)),
        (Cell::String("3,5".into()), n(3.5)),
        (Cell::String("-0.25".into()), n(-0.25)),
        (Cell::String("012".into()), Number { value: 12.0, leading_zero: true }),
        (Cell::String("0".into()), n(0.0)),
        (Cell::String("0,5".into()), n(0.5)),
        (Cell::String("1.234,5".into()), Text("1.234,5".into())),
        (Cell::String("1e3".into()), Text("1e3".into())),
        (Cell::String(" Kadın ".into()), Text("Kadın".into())),
        (Cell::Bool(true), Bool(true)),
        (Cell::DateTime(45658.0), Date(45658.0)),
        (Cell::DateTimeIso("2025-01-01".into()), Date(45658.0)),
        (Cell::DateTimeIso("2025-01-01T12:00:00".into()), Date(45658.5)),
        (Cell::DateTimeIso("bozuk".into()), Text("bozuk".into())),
    ];
    for (c, beklenen) in durumlar { assert_eq!(interpret(&c), beklenen, "{c:?}"); }
}

#[test]
fn iso_seri_sinirlar() {
    assert_eq!(iso_to_serial("1900-03-01"), Some(61.0));
    assert_eq!(iso_to_serial("2024-02-29"), Some(45351.0));
    assert_eq!(iso_to_serial("2024-02-30"), None);
}
```

- [ ] **Step 2: Testleri çalıştır, düştüğünü gör**

Run: `cargo test -p equiset-core schema::value`
Expected: FAIL.

- [ ] **Step 3: `interpret` ve `iso_to_serial`'ı yaz**

- [ ] **Step 4: Testleri geçir**

Run: `cargo test -p equiset-core schema::value`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/core/src/schema crates/core/src/lib.rs
git commit -m "feat(core): hücre değeri yorumlama (ondalık virgül, baştaki sıfır, tarih)"
```

---

### Task 6: Kategorik düzeyler (`encode::levels`)

**Files:**
- Create: `crates/core/src/encode/mod.rs`, `crates/core/src/encode/levels.rs`
- Modify: `crates/core/src/lib.rs`

**Interfaces:**
- Consumes: `Value`, `interpret` (Task 5); `LevelMerge` (Task 2).
- Produces:
  ```rust
  pub const DUZEY_DIGER: &str = "Diğer";
  pub const DUZEY_EKSIK: &str = "Eksik";
  pub fn level_key(v: &Value) -> Option<String>
  pub struct LevelTable { pub order: Vec<String>, pub counts: Vec<u32>, pub assignment: Vec<Option<u32>> }
  pub fn build_levels(keys: &[Option<String>], merges: &[LevelMerge], missing_as_level: bool) -> Result<LevelTable, CoreError>
  pub fn rare_suggestion(table: &LevelTable, n_rows: u32) -> Option<LevelMerge>
  ```
  - `level_key`: `Missing` → `None`; `Text(t)` → `t`; `Number{value,..}` → `format!("{value}")` (`3.0` → `"3"`); `Bool` → `"DOĞRU"`/`"YANLIŞ"`; `Date(s)` → `format!("{s}")`.
  - `build_levels`: önce `merges` uygulanır (`from` içindeki her anahtar `to` olur; `from`'daki bir düzey veride yoksa `GecersizYapilandirma`). `missing_as_level` doğruysa `None` → `"Eksik"` düzeyi (verideki `"Eksik"` metniyle aynı düzeydir); yanlışsa `assignment[i] = None` kalır. **Sıra:** sıklığa göre azalan, eşitlikte ilk görülme sırası; `"Diğer"` ve `"Eksik"` her zaman en sonda, bu sırayla. `order[0]` referans düzeydir. `counts[j]` = `order[j]` sıklığı; `assignment[i]` = kişinin `order` dizini.
  - `rare_suggestion`: payı `count / n_rows < 0.05` olan (tamsayıyla: `20 * count < n_rows`) düzeyler en az iki taneyse **ve** en az bir düzey nadir değilse `Some(LevelMerge { from: nadirler (order sırasıyla), to: "Diğer" })`; `"Eksik"` hiçbir zaman nadir sayılmaz ve birleştirilmez.

- [ ] **Step 1: Başarısız testleri yaz (`levels.rs` içinde)**

```rust
fn k(v: &[Option<&str>]) -> Vec<Option<String>> { v.iter().map(|x| x.map(String::from)).collect() }

#[test]
fn siklik_sirasi_ve_esitlikte_ilk_gorulme() {
    let t = build_levels(&k(&[Some("B"), Some("A"), Some("A"), Some("C"), Some("B")]), &[], false).unwrap();
    assert_eq!(t.order, ["B", "A", "C"]);          // B ve A ikişer; B önce görüldü
    assert_eq!(t.counts, [2, 2, 1]);
    assert_eq!(t.assignment, [Some(0), Some(1), Some(1), Some(2), Some(0)]);
}

#[test]
fn diger_ve_eksik_sonda() {
    let m = [LevelMerge { from: vec!["C".into(), "D".into()], to: "Diğer".into() }];
    let t = build_levels(&k(&[Some("C"), Some("D"), None, Some("A"), Some("C"), None, None]), &m, true).unwrap();
    assert_eq!(t.order, ["A", "Diğer", "Eksik"]);
}

#[test]
fn eksik_duzey_degilse_atama_yok() {
    let t = build_levels(&k(&[Some("A"), None]), &[], false).unwrap();
    assert_eq!(t.assignment, [Some(0), None]);
}

#[test]
fn olmayan_duzey_birlestirmesi_hata() {
    let m = [LevelMerge { from: vec!["Z".into()], to: "Diğer".into() }];
    assert_eq!(build_levels(&k(&[Some("A")]), &m, false).unwrap_err().kod(), "GECERSIZ_YAPILANDIRMA");
}

#[test]
fn bosluk_ve_sayi_bicimi_tek_duzey() {
    let anahtarlar: Vec<Option<String>> = [Cell::String("Kadın ".into()), Cell::String("Kadın".into()), Cell::Int(3), Cell::Float(3.0), Cell::String("3".into())]
        .iter().map(|c| level_key(&interpret(c))).collect();
    assert_eq!(build_levels(&anahtarlar, &[], false).unwrap().order.len(), 2);
}

#[test]
fn nadir_duzey_onerisi() {
    // 40 kişi: A 20, B 16, C 2, D 1, E 1 → C, D, E nadir (20·sayı < 40)
    let mut v = vec![Some("A"); 20]; v.extend(vec![Some("B"); 16]); v.extend([Some("C"), Some("C"), Some("D"), Some("E")]);
    let t = build_levels(&k(&v), &[], false).unwrap();
    assert_eq!(rare_suggestion(&t, 40), Some(LevelMerge { from: vec!["C".into(), "D".into(), "E".into()], to: "Diğer".into() }));
}

#[test]
fn tek_nadir_ya_da_hepsi_nadirse_oneri_yok() {
    let mut v = vec![Some("A"); 39]; v.push(Some("B"));
    assert_eq!(rare_suggestion(&build_levels(&k(&v), &[], false).unwrap(), 40), None);
    let hepsi: Vec<Option<String>> = (0..40).map(|i| Some(format!("D{i}"))).collect();
    assert_eq!(rare_suggestion(&build_levels(&hepsi, &[], false).unwrap(), 40), None);
}
```

- [ ] **Step 2: Testleri çalıştır, düştüğünü gör**

Run: `cargo test -p equiset-core encode::levels`
Expected: FAIL.

- [ ] **Step 3: `level_key`, `build_levels`, `rare_suggestion`'ı yaz**

İlk görülme sırası için `Vec<(String, u32 sayaç, usize ilk_dizin)>` + `HashMap<String, usize>` yeterli; sıralama `sort_by` ile (sıklık azalan, ilk dizin artan), ardından `"Diğer"`, `"Eksik"` sona alınır. `HashMap` yineleme sırasına hiçbir sonuç bağlanmaz.

- [ ] **Step 4: Testleri geçir**

Run: `cargo test -p equiset-core encode::levels`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/core/src/encode crates/core/src/lib.rs
git commit -m "feat(core): kategorik düzey sırası, birleştirmeler ve nadir düzey önerisi"
```

---

### Task 7: Sütun türü önerisi (`analyze_sheet`)

**Files:**
- Create: `crates/core/src/schema/suggest.rs`
- Modify: `crates/core/src/schema/mod.rs`, `crates/core/src/lib.rs`
- Test: `crates/core/tests/schema.rs`

**Interfaces:**
- Consumes: `parse_sheet`, `ParsedSheet` (Task 4); `interpret`, `Value` (Task 5); `level_key`, `build_levels`, `rare_suggestion` (Task 6); `Role`, `Uyari` (Task 2).
- Produces:
  ```rust
  pub struct SheetSchema { pub headers: Vec<String>, pub n_rows: u32, pub columns: Vec<ColumnSchema>, pub warnings: Vec<Uyari> }
  pub struct ColumnSchema {
      pub index: u32, pub header: String, pub suggested: Role,
      pub missing: u32, pub distinct: u32,
      pub levels: Vec<(String, u32)>,          // build_levels sırasıyla (eksik düzey değil); sayısal önerilen sütunda boş
      pub rare_merge: Option<LevelMerge>,
  }
  pub fn analyze_sheet(bytes: &[u8], sheet: &str, header_row: u32) -> Result<SheetSchema, CoreError>
  pub fn suggest(sheet: &ParsedSheet) -> SheetSchema          // analyze_sheet = parse_sheet + suggest; testler doğrudan suggest'i de kullanır
  ```
  `SheetSchema::warnings` = `ParsedSheet::warnings` + bu adımın uyarıları (sütun sırasıyla).

Öneri kuralları (tasarım §5.3; sırayla ilk uyan). `n` = sütundaki boş olmayan değer sayısı, `d` = farklı `level_key` sayısı:
1. `n == 0` → `Unused` + `BosSutun`. `d == 1` → `Unused` + `SabitSutun`.
2. Kimlik: değerler `Text` ya da tamsayı değerli `Number` **ve** (başlık küçük harfe çevrilip `"kimlik"`, `"id"`, `"no"`, `"numara"`, `"sicil"`'den birini sözcük olarak içeriyor **ya da** ilk sütun ve `d == n`). Kimlik en fazla bir sütuna önerilir (ilk uyan). Kimlik sütununda `d < n` ise `YinelenenKimlik` (yinelenen her değer ve Excel satırları). *(Plan kararı: başlığı kimlik olan sütun yinelenen değer içerse de kimlik önerilir; aksi hâlde tasarımın "yinelenen kimlik uyarı verir" kuralı hiçbir zaman tetiklenmezdi.)*
3. Bütün değerler `Number`, hiçbirinde `leading_zero` yok, `d > min(10, n / 2)` → `Numeric`. *(Plan kararı: tasarımdaki "> 10" eşiği küçük dosyalarda 10 kişilik yaş sütununu kategorik yapıyordu; `min(10, n/2)` 100 kişide 1–5 Likert'i hâlâ kategorik bırakır.)*
4. Herhangi bir değer `Date` → `Unused`.
5. `d ≤ 20` → `Categorical`. `d > 20` ve `Text` içeriyor → `Unused`; ek olarak `d < n` ise `CokDuzeyli { duzey_sayisi: d }` (tamamı farklı ad sütunu uyarı üretmez).
6. Kalan (bütün değerleri sayı ama baştaki sıfırlı) → `d ≤ 20` ise zaten 5'te yakalanır; aksi → `Unused`.

`rare_merge`: `Categorical` önerilen sütunlarda `rare_suggestion(table, sheet.rows.len())`; `Some` ise ek olarak `NadirDuzey`.

- [ ] **Step 1: Başarısız testleri yaz (`crates/core/tests/schema.rs`)**

```rust
fn roller(dosya: &str, sayfa: &str, satir: u32) -> Vec<Role> {
    analyze_sheet(&oku(dosya), sayfa, satir).unwrap().columns.iter().map(|c| c.suggested).collect()
}
use Role::*;

#[test]
fn oneriler_testdata() {
    assert_eq!(roller("ornek-kucuk.xlsx", "Katılımcılar", 1), [Id, Numeric, Categorical, Categorical, Categorical, Categorical]);
    assert_eq!(roller("turkce-basliklar.xlsx", "Sheet1", 1), [Id, Numeric, Categorical, Categorical, Categorical, Numeric]);
    assert_eq!(roller("metin-sayilar.xlsx", "Sheet1", 1), [Id, Categorical, Numeric, Numeric]);
    assert_eq!(roller("ondalik-virgul.xlsx", "Sheet1", 1), [Id, Numeric, Numeric]);
    assert_eq!(roller("sabit-ve-bos-sutun.xlsx", "Sheet1", 1), [Id, Numeric, Unused, Unused, Unused]);
    assert_eq!(roller("yinelenen-kimlik.xlsx", "Sheet1", 1), [Id, Numeric, Categorical]);
    assert_eq!(roller("cok-duzeyli.xlsx", "Sheet1", 1), [Id, Numeric, Unused]);
    assert_eq!(roller("eksik-veri.xlsx", "Sheet1", 1), [Id, Numeric, Numeric, Categorical, Categorical, Unused, Categorical]);
    let b = roller("buyuk-1000.xlsx", "Sheet1", 1);
    assert_eq!(b[..2], [Id, Unused]);
    assert_eq!(b[2..11], [Numeric; 9]);
    assert_eq!(b[11..], [Categorical; 4]);
}

#[test]
fn tabaka_hic_onerilmez() {
    for dosya in xlsx_dosyalari() {          // testdata.rs'teki yardımcının kopyası; ilk sayfa, satır 1; boş sayfalar atlanır
        if let Ok(s) = analyze_sheet(&std::fs::read(&dosya).unwrap(), &ilk_sayfa(&dosya), 1) {
            assert!(s.columns.iter().all(|c| c.suggested != Stratum), "{dosya:?}");
        }
    }
}

#[test]
fn uyarilar_testdata() {
    let s = analyze_sheet(&oku("sabit-ve-bos-sutun.xlsx"), "Sheet1", 1).unwrap();
    assert!(s.warnings.contains(&Uyari::SabitSutun { sutun: "Sabit değer".into() }));
    assert!(s.warnings.contains(&Uyari::BosSutun { sutun: "Boş sütun".into() }));
    assert!(s.warnings.contains(&Uyari::SabitSutun { sutun: "Tek düzeyli kategori".into() }));

    let s = analyze_sheet(&oku("yinelenen-kimlik.xlsx"), "Sheet1", 1).unwrap();
    assert!(s.warnings.contains(&Uyari::YinelenenKimlik {
        sutun: "Kimlik".into(),
        degerler: vec![YinelenenDeger { deger: "K007".into(), satirlar: vec![8, 15] }],
    }));

    let s = analyze_sheet(&oku("cok-duzeyli.xlsx"), "Sheet1", 1).unwrap();
    assert!(s.warnings.contains(&Uyari::CokDuzeyli { sutun: "Meslek".into(), duzey_sayisi: 40 }));
    let s = analyze_sheet(&oku("buyuk-1000.xlsx"), "Sheet1", 1).unwrap();
    assert!(!s.warnings.iter().any(|u| matches!(u, Uyari::CokDuzeyli { .. })));
}

#[test]
fn eksik_ve_nadir_duzey_bilgisi() {
    let s = analyze_sheet(&oku("eksik-veri.xlsx"), "Sheet1", 1).unwrap();
    let c = |ad: &str| s.columns.iter().find(|c| c.header == ad).unwrap();
    assert_eq!((c("Yaş").missing, c("Gelir").missing, c("Cinsiyet").missing), (4, 5, 3));
    let bolge = c("Bölge");
    assert_eq!(bolge.rare_merge.as_ref().unwrap().to, "Diğer");
    let mut from = bolge.rare_merge.as_ref().unwrap().from.clone(); from.sort();
    assert_eq!(from, ["Ada", "Merkez"]);
    assert!(s.warnings.iter().any(|u| matches!(u, Uyari::NadirDuzey { sutun, .. } if sutun == "Bölge")));
}
```

- [ ] **Step 2: Testleri çalıştır, düştüğünü gör**

Run: `cargo test -p equiset-core --test schema`
Expected: FAIL.

- [ ] **Step 3: `suggest` ve `analyze_sheet`'i yaz**

- [ ] **Step 4: Testleri geçir**

Run: `cargo test -p equiset-core --test schema`
Expected: PASS. Bir öneri testi beklenenden farklı çıkarsa kuralı değil önce veriyi denetle (`metin-sayilar` Yaş: 15 değerde 12 farklı → 12 > min(10, 7) → `Numeric`).

- [ ] **Step 5: Commit**

```bash
git add crates/core/src/schema crates/core/src/lib.rs crates/core/tests/schema.rs
git commit -m "feat(core): analyze_sheet: sütun türü önerisi ve şema uyarıları"
```

---

### Task 8: Değişken matrisi (`encode`)

**Files:**
- Create: `crates/core/src/encode/matrix.rs`
- Modify: `crates/core/src/encode/mod.rs`, `crates/core/src/lib.rs`
- Test: `crates/core/tests/encode.rs`

**Interfaces:**
- Consumes: `ParsedSheet` (Task 4); `interpret` (Task 5); `level_key`, `build_levels`, `LevelTable`, `DUZEY_EKSIK` (Task 6); `AllocationConfig`, `ColumnSpec`, `Role`, `MissingMethod` (Task 2).
- Produces (1b bunları kullanır):
  ```rust
  pub struct EncodedMatrix {
      pub persons: Vec<usize>,              // uygun kişiler: ParsedSheet::rows dizinleri, dosya sırasıyla
      pub excluded: Vec<usize>,             // ExcludeRows ile çıkanlar (ParsedSheet::rows dizinleri)
      pub k: usize,
      pub data: Vec<f64>,                   // persons.len() × k, satır öncelikli
      pub columns: Vec<EncodedColumn>,
      pub variables: Vec<VariableEncoding>, // denge değişkenleri (Numeric, Categorical, Stratum), girdi sırasıyla
      pub strata_columns: Vec<u32>,         // Stratum rolündeki ColumnSpec::index'ler, girdi sırasıyla
      pub strata_keys: Vec<Vec<u32>>,       // kişi başına (persons sırasıyla) her tabaka sütununun düzey dizini
  }
  pub enum EncodedColumn { Numeric { source: u32 }, MissingIndicator { source: u32 }, Dummy { source: u32, level: String } }
  pub struct VariableEncoding {
      pub source: u32, pub header: String, pub role: Role,
      pub levels: Vec<String>,              // kategorik/tabaka: build_levels sırası, levels[0] referans; sayısalda boş
      pub imputed_mean: Option<f64>,        // MeanIndicator ve sütunda eksik varsa
      pub missing: u32,                     // uygun havuzdaki eksik hücre sayısı (çıkarmadan önce)
  }
  pub fn encode(sheet: &ParsedSheet, config: &AllocationConfig) -> Result<(EncodedMatrix, Vec<Uyari>), CoreError>
  ```
  Tüm tipler `Debug, Clone, PartialEq, Serialize, Deserialize`.

Kurallar (tasarım §5.4):
- **Doğrulama, bu sırayla:** `config.columns.len() == sheet.headers.len()` ve her `i` için `columns[i].index == i` ve `columns[i].header == sheet.headers[i]`; değilse `SutunYapilandirmasiUyumsuz` (ilk uyuşmazlığı ayrıntıda adıyla). `Id` rolü birden fazlaysa `BirdenFazlaKimlik`. Etiketlerden biri boşsa ya da ikisi aynıysa `GecersizYapilandirma`.
- **Sayısal sütunda** `interpret` sonucu `Number` değilse (`Text`, `Bool`, `Date`): `Missing` sayılır, sütun başına bir `SayiOlmayanDeger { sutun, satirlar }`. *(Plan kararı: tasarımda yok; veri girişindeki "bilinmiyor" gibi değerlerin atamayı durdurmaması için.)* Tarih hücresi sayısal sütunda `Date(seri)` → seri sayı olarak kabul edilir (tasarım §5.3).
- **Eksik:** `ExcludeRows` → denge değişkenlerinden (Numeric, Categorical, Stratum) birinde eksik olan kişi `excluded`'a; > 0 ise `EksikNedeniyleDisarida { sayi }`. `MeanIndicator` → kimse çıkmaz; sayısal sütunda ortalama = gözlenen değerlerin dosya sırasıyla toplamı / sayısı, eksik hücreye yazılır; eksik varsa sütunun hemen ardına `MissingIndicator` (eksik = 1.0). Hiç gözlenen değer yoksa ortalama 0.0 alınır (sütun sabit kalır, 1b'de sözde ters dışarıda bırakır; NaN üretilmez). *(Plan kararı)* Kategorik/tabakada `missing_as_level = true`.
- **N** = `persons.len()`. `n_t < 2 || n_c < 2` → `GrupCokKucuk`; `n_t + n_c > N` → `GrupBuyukluguAsimi { n }`. (Bu sırayla.)
- **Kategorik ve tabaka:** düzey tablosu uygun kişiler üzerinden `build_levels(keys, &spec.merges, missing_as_level)`; `order[1..]` için birer `Dummy` (1.0/0.0). Tabaka sütunu ayrıca `strata_keys`'e `assignment` dizinini yazar.
- **Sütun sırası:** girdi sütun sırasıyla; sayısal → `Numeric` (+ varsa `MissingIndicator`); kategorik/tabaka → kuklalar `order` sırasıyla. `Id` ve `Unused` matrise girmez.

- [ ] **Step 1: Başarısız testleri yaz (`crates/core/tests/encode.rs`)**

Yardımcı: `fn yapilandirma(p: &ParsedSheet, roller: &[Role], missing: MissingMethod, n_t: u32, n_c: u32) -> AllocationConfig` (diğer alanlar sabit; `merges` boş).

```rust
#[test]
fn ornek_kucuk_kodlama() {
    let p = parse_sheet(&oku("ornek-kucuk.xlsx"), "Katılımcılar", 1).unwrap();
    let c = yapilandirma(&p, &[Id, Numeric, Categorical, Categorical, Categorical, Stratum], MeanIndicator, 10, 10);
    let (m, uyarilar) = encode(&p, &c).unwrap();
    assert_eq!(m.persons.len(), 25);
    assert_eq!(m.k, 1 + 1 + 3 + 5 + 2);                 // Yaş + Cinsiyet(2−1) + Öğrenim(4−1) + İl(6−1) + Şube(3−1)
    assert!(matches!(m.columns[0], EncodedColumn::Numeric { source: 1 }));
    assert_eq!(m.data[0], 0.0 + yas_k001());            // yas_k001(): p.rows[0].cells[1]'den okunan sayı
    assert_eq!(m.strata_columns, [5]);
    assert_eq!(m.strata_keys.len(), 25);
    assert!(uyarilar.is_empty());
}

#[test]
fn kukla_satir_toplami_birden_kucuk_esit() {
    // her kategorik değişkenin kuklalarının kişi başına toplamı 0 (referans) ya da 1
}

#[test]
fn ortalama_ve_gosterge() {
    let p = parse_sheet(&oku("eksik-veri.xlsx"), "Sheet1", 1).unwrap();
    let c = yapilandirma(&p, &[Id, Numeric, Numeric, Categorical, Categorical, Unused, Unused], MeanIndicator, 10, 10);
    let (m, _) = encode(&p, &c).unwrap();
    assert_eq!(m.persons.len(), 40);
    let yas = &m.variables[0];
    assert_eq!(yas.missing, 4);
    let ort = yas.imputed_mean.unwrap();
    assert_eq!(ort, gozlenen_yas_toplami(&p) / 36.0);  // dosya sırasıyla toplanmış
    assert!(matches!(m.columns[1], EncodedColumn::MissingIndicator { source: 1 }));
    assert_eq!(m.data[4 * m.k], ort);                   // i = 5 → persons[4]
    assert_eq!(m.data[4 * m.k + 1], 1.0);
    let cins = m.variables.iter().find(|v| v.header == "Cinsiyet").unwrap();
    assert_eq!(cins.levels.last().unwrap(), "Eksik");
}

#[test]
fn eksik_satirlari_disarida_birak() {
    let p = parse_sheet(&oku("eksik-veri.xlsx"), "Sheet1", 1).unwrap();
    let c = yapilandirma(&p, &[Id, Numeric, Numeric, Categorical, Categorical, Unused, Unused], ExcludeRows, 10, 10);
    let (m, uyarilar) = encode(&p, &c).unwrap();
    let cikan: Vec<u32> = m.excluded.iter().map(|&i| p.rows[i].excel_row - 1).collect();
    assert_eq!(cikan, [5, 7, 13, 14, 15, 21, 25, 26, 28, 35, 39]);
    assert_eq!(m.persons.len(), 29);
    assert!(m.columns.iter().all(|c| !matches!(c, EncodedColumn::MissingIndicator { .. })));
    assert!(uyarilar.contains(&Uyari::EksikNedeniyleDisarida { sayi: 11 }));
}

#[test]
fn grup_buyuklugu_denetimi() {
    let p = parse_sheet(&oku("eksik-veri.xlsx"), "Sheet1", 1).unwrap();
    let r = [Id, Numeric, Numeric, Categorical, Categorical, Unused, Unused];
    let e = encode(&p, &yapilandirma(&p, &r, ExcludeRows, 15, 15)).unwrap_err();
    assert!(matches!(e, CoreError::GrupBuyukluguAsimi { n: 29, .. }));
    assert_eq!(encode(&p, &yapilandirma(&p, &r, MeanIndicator, 1, 10)).unwrap_err().kod(), "GRUP_COK_KUCUK");
}

#[test]
fn yapilandirma_uyumsuz() {
    let p = parse_sheet(&oku("ornek-kucuk.xlsx"), "Katılımcılar", 1).unwrap();
    let mut c = yapilandirma(&p, &[Id, Numeric, Categorical, Categorical, Categorical, Categorical], MeanIndicator, 5, 5);
    c.columns[2].header = "Cinsiyet (eski)".into();
    assert_eq!(encode(&p, &c).unwrap_err().kod(), "SUTUN_YAPILANDIRMASI_UYUMSUZ");
    c.columns.pop();
    assert_eq!(encode(&p, &c).unwrap_err().kod(), "SUTUN_YAPILANDIRMASI_UYUMSUZ");
}

#[test]
fn birden_fazla_kimlik() {
    let p = parse_sheet(&oku("ornek-kucuk.xlsx"), "Katılımcılar", 1).unwrap();
    let c = yapilandirma(&p, &[Id, Id, Categorical, Categorical, Categorical, Categorical], MeanIndicator, 5, 5);
    assert_eq!(encode(&p, &c).unwrap_err().kod(), "BIRDEN_FAZLA_KIMLIK");
}

#[test]
fn sayi_olmayan_metin_eksik_ve_uyari() {
    // ornek-kucuk'ta Cinsiyet sütunu (metin) Numeric olarak işaretlenir:
    let p = parse_sheet(&oku("ornek-kucuk.xlsx"), "Katılımcılar", 1).unwrap();
    let c = yapilandirma(&p, &[Id, Numeric, Numeric, Categorical, Categorical, Categorical], MeanIndicator, 5, 5);
    let (m, uyarilar) = encode(&p, &c).unwrap();
    assert!(uyarilar.iter().any(|u| matches!(u, Uyari::SayiOlmayanDeger { sutun, satirlar } if sutun == "Cinsiyet" && satirlar.len() == 25)));
    assert_eq!(m.variables[1].missing, 25);
    assert_eq!(m.variables[1].imputed_mean, Some(0.0));    // hiç gözlenen değer yok
    assert!(m.data.iter().all(|x| x.is_finite()));
}

#[test]
fn birlestirme_uygulanir() {
    let p = parse_sheet(&oku("eksik-veri.xlsx"), "Sheet1", 1).unwrap();
    let mut c = yapilandirma(&p, &[Id, Unused, Unused, Unused, Categorical, Unused, Unused], MeanIndicator, 10, 10);
    c.columns[4].merges = vec![LevelMerge { from: vec!["Merkez".into(), "Ada".into()], to: "Diğer".into() }];
    let (m, _) = encode(&p, &c).unwrap();
    assert_eq!(m.variables[0].levels.last().unwrap(), "Diğer");
    assert_eq!(m.k, 4);                                 // 4 yön + Diğer = 5 düzey → 4 kukla
}
```

- [ ] **Step 2: Testleri çalıştır, düştüğünü gör**

Run: `cargo test -p equiset-core --test encode`
Expected: FAIL.

- [ ] **Step 3: `encode`'u yaz**

- [ ] **Step 4: Testleri geçir**

Run: `cargo test -p equiset-core --test encode`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/core/src/encode crates/core/src/lib.rs crates/core/tests/encode.rs
git commit -m "feat(core): encode: kukla değişkenler, iki eksik veri yöntemi, tabaka anahtarları"
```

---

### Task 9: Biçimler arası eşdeğerlik, özellik testleri, kapanış

**Files:**
- Test: `crates/core/tests/bicimler.rs`
- Test: `crates/core/tests/encode_ozellik.rs`
- Modify: `Cargo.toml` (`proptest` tam sürümle workspace'e), `crates/core/Cargo.toml` (`[dev-dependencies] proptest`)
- Modify: `docs/superpowers/specs/2026-12-10-faz1-cekirdek-design.md` (§5.3 rol önerisi kural 2 ve 3'e, §5.4'e plan kararlarını işleyen birer cümle)

**Interfaces:**
- Consumes: `parse_sheet`, `interpret`, `analyze_sheet`, `encode` ve tipleri (Task 4–8).

- [ ] **Step 1: Biçim testini yaz (`bicimler.rs`)**

```rust
/// Dört kaynak dosya × üç biçim: başlıklar aynı, satır sayısı aynı, her hücrenin
/// interpret() sonucu xlsx aslıyla aynı; şema önerileri ve encode çıktısı aynı.
#[test]
fn bicimler_xlsx_ile_esdeger() {
    for (ad, sayfa) in [("ornek-kucuk", "Katılımcılar"), ("turkce-basliklar", "Sheet1"), ("metin-sayilar", "Sheet1"), ("ondalik-virgul", "Sheet1")] {
        let asil = parse_sheet(&oku(&format!("{ad}.xlsx")), sayfa, 1).unwrap();
        for uz in ["xls", "xlsb", "ods"] {
            let b = std::fs::read(testdata_dizini().join("bicimler").join(format!("{ad}.{uz}"))).unwrap();
            let p = parse_sheet(&b, sayfa, 1).unwrap();
            assert_eq!(p.headers, asil.headers, "{ad}.{uz}");
            assert_eq!(p.rows.len(), asil.rows.len(), "{ad}.{uz}");
            for (x, y) in p.rows.iter().zip(&asil.rows) {
                let xi: Vec<Value> = x.cells.iter().map(interpret).collect();
                let yi: Vec<Value> = y.cells.iter().map(interpret).collect();
                assert_eq!(xi, yi, "{ad}.{uz} satır {}", y.excel_row);
            }
            let ra: Vec<Role> = suggest(&asil).columns.iter().map(|c| c.suggested).collect();
            let rb: Vec<Role> = suggest(&p).columns.iter().map(|c| c.suggested).collect();
            assert_eq!(rb, ra, "{ad}.{uz}");
        }
    }
}
```

Bir biçimde sayfa adı farklı çıkarsa (ör. ods "Sheet1"), test sayfa adını o dosyanın `inspect` çıktısından alacak biçimde düzeltilir; içerik karşılaştırması gevşetilmez. Hücre türü farkı (`metin-sayilar` "012" metni bir biçimde sayıya dönmüşse) **test hatasıdır** ve proje sahibine bildirilir: o biçimin dosyası yeniden üretilmelidir, test değil.

- [ ] **Step 2: Çalıştır**

Run: `cargo test -p equiset-core --test bicimler`
Expected: PASS.

- [ ] **Step 3: Özellik testlerini yaz (`encode_ozellik.rs`)**

proptest stratejisi: 2–60 satırlı, 1–4 sayısal (her hücre %10 olasılıkla eksik, değerler −1e6..1e6) ve 1–3 kategorik sütunlu (her biri 1–6 düzey, %10 eksik) bir `ParsedSheet`, kodda kurulur (`Cell::Float`/`Cell::String`/`Cell::Empty`).

```rust
proptest! {
    #[test]
    fn kodlama_degismezleri(s in sayfa_stratejisi(), yontem in prop_oneof![Just(MeanIndicator), Just(ExcludeRows)]) {
        let c = yapilandirma_2_2(&s, yontem);          // n_t = n_c = 2
        match encode(&s, &c) {
            Err(e) => prop_assert!(matches!(e.kod(), "GRUP_BUYUKLUGU_ASIMI")),
            Ok((m, _)) => {
                prop_assert_eq!(m.data.len(), m.persons.len() * m.k);
                prop_assert_eq!(m.persons.len() + m.excluded.len(), s.rows.len());
                prop_assert!(m.persons.windows(2).all(|w| w[0] < w[1]));      // dosya sırası
                prop_assert!(m.data.iter().all(|x| x.is_finite()));
                // her kategorik değişkenin kuklalarının kişi başına toplamı 0 ya da 1
                // ExcludeRows'ta MissingIndicator sütunu yok
                // aynı girdi iki kez → bit düzeyinde aynı data (to_bits ile)
            }
        }
    }
}
```

Yorum satırlarındaki üç değişmez de `prop_assert!` olarak yazılır.

- [ ] **Step 4: Çalıştır**

Run: `cargo test -p equiset-core --test encode_ozellik`
Expected: PASS.

- [ ] **Step 5: Tasarım belgesini güncelle**

§5.3 rol önerisi kural 2'ye "başlığı kimlik sözcüğü içeren sütun yinelenen değer içerse de kimlik önerilir", kural 3'e "`d > min(10, n/2)`", kural 5'e "`CokDuzeyli` yalnızca d < n ise", §5.4'e "sayısal sütunda sayı olmayan değer eksik sayılır, `SAYI_OLMAYAN_DEGER` uyarısı" ve nadir düzey önerisinin "hepsi nadirse önerilmez" koşulu; §5.9 uyarı listesine `SAYI_OLMAYAN_DEGER`. Her biri "(1a planında karara bağlandı)" notuyla.

- [ ] **Step 6: Tam yerel CI**

Run: `pnpm ci:yerel`
Expected: 10 adımın hepsi geçer (fmt, clippy, test, testdata yeniden üretimi ve fark yok, `check-core-deps.sh`, wasm derlemesi, e2e).

- [ ] **Step 7: Commit**

```bash
git add Cargo.toml Cargo.lock crates/core docs/superpowers/specs/2026-12-10-faz1-cekirdek-design.md
git commit -m "test(core): biçimler arası eşdeğerlik ve kodlama özellik testleri; tasarıma 1a kararları"
```
