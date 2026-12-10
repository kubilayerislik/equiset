# Faz 1c: Denge raporu, sonuç Excel'i, Parametreler — uygulama planı

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Kabul edilen atamadan denge raporunu hesaplamak ve üç sayfalı (Atama, Denge raporu, Parametreler) sonuç xlsx'ini bayt düzeyinde belirlenimci biçimde yazmak; Faz 1 çıkış kapısını kapatmak.

**Architecture:** `balance` modülü `AllocationResult`'tan `BalanceReport` üretir (gözlenen değerler, Welch t, ki-kare, Fisher, Permutasyon akışıyla permütasyon). `io::sonuc` üç sayfayı rust_xlsxwriter ile yazar; bütün kritik değerler metin hücresidir, makine için alanlar sabit ASCII anahtarlıdır. Altın dosyalar ve wasm32-wasip1 testi çıktı xlsx'inin baytlarını sabitler; R betikleri denge istatistiklerini doğrular.

**Tech Stack:** Rust 2024, rust_xlsxwriter 0.105.0, calamine 0.40.0, sha2, serde_json, libm; R 4.6.1 (base + stats); wasmtime.

**Spec:** `docs/superpowers/specs/2026-12-10-faz1-cekirdek-design.md` (§5.7, §5.8, §6.5, §6.6, §8). Ek girdiler: `docs/faz1a-ertelenenler.md` ("1c'de yapılacaklar", "1c'de (Atama sayfası gidiş-dönüşü)") ve proje sahibinin 1c kontrol listesi (10 Aralık 2026; sondaki eşleme tablosu her maddeyi bir göreve bağlar).

**Dal:** `main`'den açılan `faz1c`.

## Global Constraints

- `crates/core` WASM'a bağımlı değildir; `scripts/check-core-deps.sh` geçer. `sha2` ve `serde_json` normal bağımlılığa taşınır (tam sürüm, mevcut pinler korunur).
- Çekirdek saati okumaz: çalışma kitabının oluşturulma zamanı ve "oluşturma zamanı" satırı `AllocationConfig.created_at_unix_ms`'ten.
- Aynı `AllocationResult` → aynı xlsx baytları; yerel ve wasm32-wasip1 aynı baytları üretir.
- Kayan nokta: yalnızca `+ − × ÷ sqrt abs` ve `libm`/`math` işlevleri (Clippy yasakları geçerli). Toplama sırası: kişiler dosya sırasıyla, değişkenler sütun sırasıyla, düzeyler düzey sırasıyla.
- Rastgelelik yalnızca `rng::uretec(seed, Akis::Permutasyon)` (akış 2) — permütasyon p-değerleri. `Akis::Permutasyon` üzerindeki `allow(dead_code)` kaldırılır.
- M raporda ve Parametreler'de **yeniden hesaplanmaz**, `AllocationResult.atama.m` kullanılır.
- Kritik değerler metin hücresidir: tohum (`tohum_metni`), a, M ve özetler. a ve M 17 anlamlı basamak: `format!("{:.16e}", x)`.
- Kullanıcı verisindeki metin hücreleri her zaman metin hücresi olarak yazılır (`write_string`); `=` ile başlayan metin formüle dönüşmez.
- p_a her gösterildiği yerde "nominal" notuyla (χ² yaklaşımı).
- Tolerans (R karşılaştırması, proje sahibinin kuralı): olasılıklar saf göreli 1e-9, R değeri < 1e-12 ise Rust < 1e-12 yeter; istatistikler (SMD, t, ki-kare istatistiği) `|Δ| ≤ 1e-9·max(|y|, 1e-6)`; serbestlik derecesi saf göreli 1e-9. *(Plan kararı: istatistiklerde 1e-6 tabanı, SMD sıfıra çok yakın olabildiği için; proje sahibine gösterilecek.)*
- Hata/uyarı kodları kalıcı; yeni kod eklenirse sabitleme tablolarına girer.
- Kullanıcıya görünen metinler Türkçe; makine anahtarları ASCII `snake_case`.
- Gerçek katılımcı verisi yok. Her görev sonunda: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --locked`.

## Review Focus

1. **`=` ile başlayan metin hücresi** ("=1+1", "=HYPERLINK(...)"): beklenen metin hücresi olarak kalır, okununca aynı metin. → Görev 4 `esittir_ile_baslayan_metin_metin_kalir`.
2. **Yinelenen/boş başlıklar** ("Yaş", "Yaş (2)", "Sütun C"): beklenen gidiş-dönüşte aynı adlar, aynı yapılandırma uyar. → Görev 4 `yinelenen_ve_bos_basliklar_gidis_donus`.
3. **Yalnızca Atanmadı'da görülen kategorik düzey**: beklenen o düzey test tablosundan çıkar; geriye < 2 düzey kalırsa p yok ("—"), oranlar 0. → Görev 2 `atanmamislarda_kalan_duzey_testten_cikar`.
4. **Bir grupta tamamen eksik sayısal değişken**: beklenen ortalama/SS/SMD/p yok, eksik sayıları doğru. → Görev 2 `bir_grupta_tum_degerler_eksik`.
5. **Parametreler JSON'u 32.767 karakteri aşınca**: beklenen sıradaki hücrelere bölünür, birleşince aynı JSON. → Görev 5 `uzun_json_hucrelere_bolunur`.

---

### Task 1: `AllocationResult` genişletmesi ve veri özetleri

**Files:**
- Create: `crates/core/src/ozet.rs`
- Modify: `crates/core/src/rerand.rs`, `crates/core/src/lib.rs`, `Cargo.toml`, `crates/core/Cargo.toml` (`sha2`, `serde_json` → `[dependencies]`), `scripts/check-core-deps.sh` (izin listesi gerekirse)
- Test: `crates/core/tests/ozet.rs`

**Interfaces:**
- Produces:
  ```rust
  pub struct VeriOzetleri { pub sutunlar: Vec<SutunOzeti>, pub toplam: String }  // Debug, Clone, PartialEq, Serialize, Deserialize
  pub struct SutunOzeti { pub index: u32, pub baslik: String, pub sha256: String }  // hex küçük harf
  pub fn girdi_ozeti(bytes: &[u8]) -> String                                    // SHA-256, hex küçük harf
  pub fn veri_ozetleri(sayfa: &ParsedSheet, config: &AllocationConfig) -> Result<VeriOzetleri, CoreError>
  ```
  `AllocationResult`'a eklenen alanlar: `sayfa: ParsedSheet`, `girdi_sha256: String`, `veri_ozetleri: VeriOzetleri`. (Görev 2'de `rapor: BalanceReport` eklenir.)

Kurallı özet (bağlayıcı; Faz 4 aynı kuralı uygular):
- Kullanılan sütunlar: rolü `Unused` olmayanlar, sütun sırasıyla.
- Her sütun için her kişi satırı (`ParsedSheet.rows` sırası = Excel satır sırası) bir satır üretir; değer, encode'un o sütun için kullandığı ayırıcıyla (`Kesin(a)` → `a`, aksi `None`; sayısalda `Otomatik` belirsizse encode zaten hata verir) `interpret_with` sonucu:
  `Missing` → `M`; `Number{value, leading_zero}` → `N:<value.to_bits() 16 hex>:<0|1>`; `Text(t)` → `T:` + t (UTF-8); `Bool(b)` → `B:0|1`; `Date(s)` → `D:<s.to_bits() 16 hex>`.
  Satırlar `\n` (0x0A) ile birleştirilir (sonda `\n` yok); SHA-256'sı sütun özeti.
- Toplam: sütun özetlerinin hex metinlerinin sütun sırasıyla `\n` ile birleşiminin SHA-256'sı.
- Encode'un ayırıcı çözümü `pub(crate) fn sutun_ayiricisi(...)` olarak `encode` içinden paylaşılır (kod tekrarı yok).

- [ ] **Step 1: Başarısız testleri yaz (`tests/ozet.rs`)**

```rust
#[test]
fn girdi_ozeti_bilinen() {
    assert_eq!(girdi_ozeti(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
}
#[test]
fn veri_ozeti_kurallı_metin() {
    // kodda kurulan 2 satırlık sayfa: sayısal [Float(1.5), Empty], kategorik ["a", "012"]:
    // sayısal sütun özeti == sha256("N:3ff8000000000000:0\nM")
    // kategorik sütun özeti == sha256("T:a\nN:4028000000000000:1")   ("012" ayırıcısız → Number{12.0, leading_zero: true})
    // toplam == sha256(hex1 + "\n" + hex2)
}
#[test]
fn ozet_degismez_ve_sutun_sirasina_duyarli() { /* aynı girdi iki kez aynı; iki sütun yer değişince toplam değişir */ }
#[test]
fn kullanilmayan_sutun_ozete_girmez() {}
#[test]
fn allocation_result_alanlari() {
    // ornek-kucuk P05 tohum 1: finish() sonucunda girdi_sha256 == girdi_ozeti(bytes), sayfa.rows.len() == 25, veri_ozetleri.sutunlar.len() == kullanılan sütun sayısı
}
```

Yorumlu testler eksiksiz yazılır; beklenen özetler `sha2` ile testte hesaplanan kurallı metinlerden gelir.

- [ ] **Step 2: Çalıştır, düştüğünü gör.** `cargo test -p equiset-core --test ozet` → FAIL.
- [ ] **Step 3: `ozet.rs`'yi, `AllocationResult` alanlarını ve bağımlılık taşımasını yaz.** `Allocator::new` girdi özetini ve ayrıştırılmış sayfayı saklar; `finish` alanları doldurur.
- [ ] **Step 4: Geçir.** `cargo test --workspace --locked && bash scripts/check-core-deps.sh` → PASS.
- [ ] **Step 5: Commit** — `feat(core): girdi ve veri özetleri, AllocationResult genişletmesi`

---

### Task 2: Denge raporu (`balance`)

**Files:**
- Create: `crates/core/src/balance.rs`
- Modify: `crates/core/src/rerand.rs` (`finish` raporu hesaplar), `crates/core/src/rng.rs` (`Permutasyon` üzerindeki `allow(dead_code)` kaldırılır), `crates/core/src/lib.rs`
- Test: `crates/core/tests/balance.rs`

**Interfaces:**
- Consumes: `AllocationResult` alanları (`sayfa`, `kodlama`, `atama.gruplar`, `config`, `plan`, `kriter`, `atama.m`), `math::{t_iki_yonlu_p, ki_kare_ust, hipergeometrik_olasilik}`, `rng`.
- Produces (`Debug, Clone, PartialEq, Serialize, Deserialize`):
  ```rust
  pub const PERMUTASYON_SAYISI: u32 = 10_000;
  pub const SMD_ESIGI: f64 = 0.1;
  pub struct BalanceReport { pub genel: GenelSatir, pub satirlar: Vec<RaporSatiri> }
  pub struct GenelSatir { pub m: f64, pub a: Option<f64>, pub r: u32, pub k: u32, pub p_a: f64, pub cekim: u64, pub n_t: u32, pub n_c: u32 }
  pub struct RaporSatiri {
      pub degisken: String,              // başlık; gösterge için "Eksik: <başlık>"
      pub duzey: Option<String>,         // sayısalda None
      pub tur: SatirTuru,                // Sayisal | Gosterge | Duzey
      pub deney: Ozet, pub kontrol: Ozet,
      pub smd: Option<f64>, pub smd_isareti: bool,            // |smd| ≥ 0.1
      pub test: Option<TestSonucu>,      // değişken başına bir test; düzey satırlarında yalnızca değişkenin İLK düzey satırında
      pub eksik_t: u32, pub eksik_c: u32,
  }
  pub enum Ozet { Sayisal { n: u32, ortalama: Option<f64>, ss: Option<f64> }, Oran { n: u32, sayi: u32, oran: Option<f64> } }
  pub struct TestSonucu { pub tur: TestTuru, pub istatistik: Option<f64>, pub df: Option<f64>, pub p: Option<f64>, pub permutasyon: Option<u32> }
  pub enum TestTuru { WelchT, KiKare, FisherKesin, Permutasyon }
  pub fn denge_raporu(result: &AllocationResult) -> Result<BalanceReport, CoreError>   // finish içinde çağrılır; AllocationResult.rapor alanı
  ```

Kurallar (tasarım §5.7; plan kararları işaretli):
- Yalnızca Deney ve Kontrol kişileri. Sayısal: değerler `ParsedSheet` hücrelerinden, encode ile aynı ayırıcıyla, **gözlenen** (eksik olmayan) değerler; ortalama dosya sırasıyla toplam/n; SS bölen n−1 (iki geçiş); n < 2 ise SS `None`. SMD = (ort_T − ort_C)/√((s_T²+s_C²)/2); payda 0 ya da tanımsız → `None`. Welch: t = (ort_T−ort_C)/√(s_T²/n_T + s_C²/n_C), df Welch–Satterthwaite, p = `t_iki_yonlu_p(t, df)`; tanımsızsa `None`. İki grupta da varyans sıfırsa (s_T = s_C = 0) t ve p `None` ("—") *(proje sahibinin kararı, 10 Aralık 2026)*.
- Gösterge (yalnızca `MissingIndicator` sütunu olan sayısal değişken): "Eksik: <başlık>" ikili; oranlar ve SMD aşağıdaki ikili formülle; test 2×2 kuralıyla.
- Kategorik/tabaka: düzeyler `VariableEncoding.levels` sırasıyla (L'nin tamamı); kişinin düzeyi kukla sütunlardan (hepsi 0 → referans). Düzey SMD = (p_T − p_C)/√((p_T(1−p_T) + p_C(1−p_C))/2); payda 0 → `None`. Test tablosu: T∪C'de toplamı 0 olan düzeyler çıkarılır *(plan kararı)*; kalan < 2 düzey → test `None`. Beklenen frekanslar `satır_toplamı·sütun_toplamı/n`; hepsi ≥ 5 → Pearson X² (Yates yok), df = L'−1, p = `ki_kare_ust`. Bir beklenen < 5 ise: L' = 2 → Fisher kesin (iki yönlü: hipergeometrik olasılığı ≤ p_gözlenen·(1 + 1e-7) olan tabloların olasılıklarının toplamı, `min(1, ·)`); L' > 2 → permütasyon: T∪C kişilerinin grup etiketleri akış 2 ile Fisher–Yates karıştırılır (kenar toplamları sabit), X²_b hesaplanır, p = (1 + b)/(1 + B), b = #{X²_b ≥ X²_gözlenen·(1 − 64·ε)}, B = `PERMUTASYON_SAYISI` — hiçbir zaman 0 değildir *(tanım ve eşitlik payı R'ın `chisq.test(simulate.p.value=TRUE)` kuralıyla aynı; proje sahibinin kararı, 10 Aralık 2026)*. Permütasyon üreteci rapor başına bir kez kurulur; değişkenler sütun sırasıyla aynı akıştan çeker.
- Genel satır: `m = result.atama.m`, `a`, `r`, `k`, `p_a` `KriterOzeti`'nden; `cekim`, `n_t`, `n_c`.

- [ ] **Step 1: Başarısız testleri yaz (`tests/balance.rs`)**

```rust
#[test]
fn sayisal_satir_elle_hesap() { /* kodda kurulan 3+3 kişilik veri: ortalama, ss, smd, t, df, p elle/statrs ile (≤1e-12 göreli) */ }
#[test]
fn gozlenen_degerler_kullanilir_doldurma_degil() { /* eksik-veri MeanIndicator: Yaş n'leri gözlenen sayılar; eksik_t+eksik_c == atanan kişilerdeki eksik sayısı */ }
#[test]
fn eksik_gostergesi_satiri() { /* "Eksik: Yaş" satırı tur Gosterge, oranlar doğru */ }
#[test]
fn kategorik_ki_kare_ve_duzey_smd() { /* büyük beklenen frekanslar: TestTuru::KiKare, df = L−1 */ }
#[test]
fn iki_kare_seyrek_fisher() { /* 2×2, bir beklenen < 5: FisherKesin; p R fisher.test değeriyle (sabit, Rscript'ten alınmış 17 basamak) ≤ 1e-9 */ }
#[test]
fn buyuk_seyrek_tablo_permutasyon_belirlenimci() { /* L' = 3, beklenen < 5: Permutasyon, permutasyon == Some(10_000); aynı tohum aynı p; 0 < p ≤ 1 */ }
#[test]
fn atanmamislarda_kalan_duzey_testten_cikar() {}
#[test]
fn bir_grupta_tum_degerler_eksik() { /* ortalama/ss/smd/p None; eksik sayıları doğru */ }
#[test]
fn iki_grupta_sifir_varyans_p_yok() { /* her iki grupta sabit değer: test.p == None, istatistik == None */ }
#[test]
fn permutasyon_p_hic_sifir_olmaz() { /* aşırı uç tablo: p == 1/(1+10_000) alt sınırında ya da üstünde, > 0 */ }
#[test]
fn genel_satir_atama_m_kullanir() { /* rapor.genel.m.to_bits() == result.atama.m.to_bits() */ }
#[test]
fn smd_isareti_esik() { /* |smd| = 0.1 → true; 0.0999 → false */ }
```

- [ ] **Step 2: Çalıştır, düştüğünü gör.**
- [ ] **Step 3: `balance.rs`'yi yaz; `finish` raporu `AllocationResult.rapor`'a koyar.**
- [ ] **Step 4: Geçir.** `cargo test --workspace --locked` → PASS (1b altını `tekrar_uretim` değişmez: atama aynı).
- [ ] **Step 5: Commit** — `feat(core): denge raporu: SMD, Welch t, ki-kare, Fisher, permütasyon`

---

### Task 3: Denge istatistiklerinin R doğrulaması

**Files:**
- Modify: `crates/core/examples/dogrulama_girdileri.rs`, `validation/ortak.R` (gerekirse), `validation/README.md`, `validation/karsilastir.R` (yeni JSON'u da kapsar), `.github/workflows/dogrulama.yml` (yeni betik)
- Create: `validation/denge.R`, `validation/girdiler/<ad>-ham.csv` (üretilir), `validation/beklenen/denge.json` (üretilir), `crates/core/tests/dogrulama_denge.rs`

**Interfaces:**
- Consumes: `BalanceReport` (Görev 2), mevcut senaryoların atama CSV'leri.

Tasarım:
- Örnek program her senaryo için `<ad>-ham.csv` yazar: kişi başına (persons sırası) kullanılan her denge değişkeninin **gözlenen** değeri (sayısal: `{:.17e}` ya da `NA`; kategorik: düzey metni, eksikse `Eksik`) ve grup (`T/C/U`). Ek senaryo `denge_seyrek`: kodda kurulan 40 kişi; bir 2-düzeyli seyrek kategorik (Fisher yolu), bir 3-düzeyli seyrek kategorik (permütasyon yolu), bir sayısal, bir tamamen-tek-grupta-eksik sayısal.
- `denge.R` (base + stats): her değişken/düzey için SMD (aynı formüller), `t.test(var.equal=FALSE)` t/df/p, `chisq.test(correct=FALSE)` X²/df/p, 2×2 seyrekte `fisher.test` p; permütasyon yolunda referans olarak `chisq.test(simulate.p.value=TRUE, B=1e6)` p'si (`set.seed(1)`). JSON biçimi mevcut düz biçim; özetler betik + girdiler.
- Rust testi: özet denetimi (mevcut kalıp), Global Constraints toleranslarıyla SMD, t, df, p, X²; Fisher p 1e-9 göreli; permütasyon p'si için `|p_rust − p_R| ≤ 4·sqrt(p_R(1−p_R)/10_000) + 1e-4` *(Monte Carlo payı; plan kararı)*; test türü seçimi (KiKare/Fisher/Permutasyon) birebir.
- `karsilastir.R` yeni JSON'u da karşılaştırır (mevcut anahtar başına tolerans kuralı; permütasyon referansı R-içi `set.seed` ile belirlenimci olduğundan 1e-12).

- [ ] **Step 1: Rust testini yaz (dosyalar yokken düşer).**
- [ ] **Step 2: Örneği genişlet, girdileri üret; mevcut senaryo CSV'leri değişmemeli** (`git diff --exit-code validation/girdiler -- ':!*-ham.csv'`).
- [ ] **Step 3: `denge.R`'ı yaz, JSON'u üret.**
- [ ] **Step 4: Rust testini geçir; bir değer toleransı aşarsa Rust algoritması düzeltilir, tolerans değiştirilmez.**
- [ ] **Step 5: `Rscript validation/karsilastir.R` → 0; iş akışına `denge.R` adımı eklenir.**
- [ ] **Step 6: Commit** — `test(dogrulama): denge istatistikleri R ile`

---

### Task 4: Atama sayfası ve gidiş-dönüş

**Files:**
- Create: `crates/core/src/io/sonuc.rs` (bu görevde yalnızca Atama sayfası yazıcısı ve ortak yardımcılar)
- Modify: `crates/core/src/io/mod.rs`, `crates/core/src/schema/value.rs` (`DateTimeIso` geri dönüşünde `.trim()` — ertelenenler 1c)
- Test: `crates/core/tests/sonuc_atama.rs`

**Interfaces:**
- Produces:
  ```rust
  pub const SAYFA_ATAMA: &str = "Atama";
  pub const SUTUN_SATIR_NO: &str = "Satır no";
  pub const SUTUN_GRUP: &str = "Grup";
  pub const SUTUN_TABAKA: &str = "Tabaka";
  pub const SUTUN_NEDEN: &str = "Atanmama nedeni";
  pub const NEDEN_EKSIK: &str = "Eksik veri";
  pub const NEDEN_SECILMEDI: &str = "Rastgele seçilmedi";
  pub const GRUP_ATANMADI: &str = "Atanmadı";
  pub(crate) fn atama_sayfasi_yaz(ws: &mut Worksheet, result: &AllocationResult) -> Result<(), CoreError>
  ```

Kurallar:
- 1. satır: `ParsedSheet.headers` (yeniden adlandırılmış adlarla) + `Satır no`, `Grup`, `Tabaka`, `Atanmama nedeni` — **sona** eklenir (özgün sütun dizinleri değişmesin).
- **Ad çakışması** *(proje sahibinin kararı, 10 Aralık 2026)*: eklenen sütunun adı girdideki bir başlıkla (ya da önceki bir ek sütunla) aynıysa `"<ad> (atama)"`, o da doluysa `"<ad> (atama 2)"`, `"(atama 3)"`… Gerçek adlar `AtamaSutunlari { satir_no, grup, tabaka, neden }` olarak hesaplanır, `AllocationResult`'a girmez ama `sonuc_yaz` Parametreler'deki `atama_sutun_*` anahtarlarına ve JSON'daki `atama_sutunlari` alanına yazar. `pub(crate) fn atama_sutunlari(headers: &[String]) -> AtamaSutunlari`.
- Satırlar: `ParsedSheet.rows` sırası (boş satırlar zaten yok). Hücreler: `String` → `write_string` (her zaman metin; `=` dahil); `Float`/`Int` → sayı; `Bool` → mantıksal; `DateTime(s)` ve çözülebilen `DateTimeIso` → seri sayı + tarih biçimi `yyyy-mm-dd hh:mm:ss`; çözülemeyen `DateTimeIso`, `DurationIso` → metin; `Error`/`Empty` → yazılmaz.
- `Satır no` = `excel_row` (sayı). `Grup` = `group_labels.0`/`.1` ya da `Atanmadı`. `Tabaka` = kişinin tabakasının etiketi (uygun kişiler); dışarıda kalanlarda boş. `Atanmama nedeni`: dışarıda kalan → `Eksik veri`; uygun ama atanmamış → `Rastgele seçilmedi`; atanmış → boş.
- **Gidiş-dönüş sözü:** yazılan Atama sayfası `parse_sheet(·, "Atama", 1)` ile okunup aynı `columns` + dört ek sütun `Unused` ile kodlanınca `data`, `columns`, `variables`, `strata_keys`, `persons.len()`, `excluded.len()` özgünle aynı (`to_bits`), `tabakalari_kur` aynı `StrataPlan`'ı verir; `Satır no` sütunu özgün `person_rows`/`excluded_rows` ile eşleşir. Ayrıştırılmış değerler (`interpret_with`) her kullanılan hücrede aynı (zorunlu); ham `Cell` türü korunması hedef (tarih → `DateTime`, metin sayı → metin).

- [ ] **Step 1: Başarısız testleri yaz (`tests/sonuc_atama.rs`)** — yardımcı: Atama sayfasını tek başına içeren çalışma kitabı baytı (`atama_sayfasi_yaz` + `Workbook::save_to_buffer`; test için `pub(crate)` yerine `#[cfg(feature = "test-helpers")] pub` sarmalayıcı).

```rust
#[test]
fn gidis_donus_testdata() {
    // ornek-kucuk, eksik-veri (MeanIndicator ve ExcludeRows), tabakali-600 (İl tabaka), ondalik-virgul, metin-sayilar, birlesik-hucreler (başlık 2):
    // yukarıdaki gidiş-dönüş sözünün her parçası
}
#[test]
fn esittir_ile_baslayan_metin_metin_kalir() { /* kodda kurulan sayfa: "=1+1", "=HYPERLINK(\"x\")", "+5", "-3" metinleri → okununca Cell::String aynı metin */ }
#[test]
fn tarih_hucreleri_tarih_kalir() { /* eksik-veri Kayıt tarihi → okununca Cell::DateTime aynı seri */ }
#[test]
fn hata_hucresi_eksik_kalir() { /* Error hücresi boş yazılır; okununca Empty */ }
#[test]
fn yinelenen_ve_bos_basliklar_gidis_donus() { /* "Yaş","Yaş (2)","Sütun C" */ }
#[test]
fn grup_tabaka_neden_sutunlari() { /* etiketler, "Atanmadı", "Eksik veri", "Rastgele seçilmedi", Satır no değerleri */ }
#[test]
fn ek_sutun_ad_cakismasi_sonek_alir() { /* girdide "Grup" ve "Satır no" başlıkları: ek sütunlar "Grup (atama)", "Satır no (atama)"; girdide "Grup (atama)" da varsa "Grup (atama 2)"; gidiş-dönüş yine geçer */ }
```

- [ ] **Step 2: Çalıştır, düştüğünü gör.**
- [ ] **Step 3: `atama_sayfasi_yaz`'ı ve `DateTimeIso` kırpmasını yaz.**
- [ ] **Step 4: Geçir.**
- [ ] **Step 5: Commit** — `feat(core): Atama sayfası; ham türlerle gidiş-dönüş`

---

### Task 5: Denge raporu ve Parametreler sayfaları, `sonuc_yaz`

**Files:**
- Modify: `crates/core/src/io/sonuc.rs`, `crates/core/src/lib.rs`
- Test: `crates/core/tests/sonuc.rs`

**Interfaces:**
- Consumes: Görev 1–4.
- Produces:
  ```rust
  pub const SAYFA_DENGE: &str = "Denge raporu";
  pub const SAYFA_PARAMETRELER: &str = "Parametreler";
  pub const BICIM_SURUMU: u32 = 1;
  pub const JSON_HUCRE_SINIRI: usize = 30_000;     // UTF-16 birimi; Excel sınırı 32.767 UTF-16 birimidir (proje sahibinin kararı)
  pub fn sonuc_yaz(result: &AllocationResult) -> Result<Vec<u8>, CoreError>   // üç sayfa: Atama, Denge raporu, Parametreler
  pub fn sayi_metni(x: f64) -> String                                         // format!("{:.16e}", x)
  ```
  Faz 0'ın `export`'u davranış olarak değişmez; belge yorumuna "yalnızca prototip; Faz 2'de kaldırılacak" notu eklenir ve ertelenenlere Faz 2 maddesi olarak yazılır (iki yazma yolu kalıcı olmaz).

**Denge raporu sayfası:** üstte genel bölüm (Anahtar | Ayar | Değer, metin): `m`, `a` (r = 0 → "—"), `r`, `k`, `p_a` + "nominal (χ² yaklaşımı)" notu, `cekim`, `n_t`, `n_c`. Altında tablo: Değişken | Düzey | Deney | Kontrol | SMD | |SMD| ≥ 0,1 | p-değeri | Test | Eksik (D/K). Deney/Kontrol sayısalda "ort (ss)" metni, oranda yüzde metni; SMD ve p sayı hücresi (gösterim için; makine değerleri JSON'da); "—" tanımsızda; işaret sütununda "✓" ya da boş; Test: "Welch t" / "Ki-kare" / "Fisher kesin" / "Permütasyon (10.000)". Biçim ayrıntıları uygulayıcıya.

**Parametreler sayfası:** üç sütun `Anahtar` (ASCII, sabit) | `Ayar` (Türkçe) | `Değer` (**her zaman metin**). Satırlar bu sırayla, anahtarlar bağlayıcı:
`bicim_surumu` (1), `arac_surumu`, `olusturma_zamani` (UTC ISO 8601, `created_at_unix_ms`'ten), `girdi_dosyasi`, `girdi_sayfasi`, `baslik_satiri`, `girdi_sha256`, `veri_ozeti_toplam`, her kullanılan sütun için `veri_ozeti_<index>` (Ayar: başlık), `tohum` (`tohum_metni`), `p_a` (Değer `0.01`; Ayar "Kabul olasılığı (nominal, χ² yaklaşımı)"), `a` (`sayi_metni`; r = 0 → `-`), `m` (`sayi_metni(atama.m)`), `k`, `r`, `k_etkin_denge`, `r_denge`, `sabit_sutunlar` (başlıklar `; ` ile), `eksik_veri_yontemi` (`mean_indicator` / `exclude_rows`; Ayar Türkçe açıklama), `n_t`, `n_c`, `n_toplam`, `n_uygun`, `grup_etiketi_deney`, `grup_etiketi_kontrol`, `cekim`, `tabakalama_durumu` (`istenmedi` / `istendi_devre_disi` / `etkin`; Ayar ve görünen açıklama "Tabakalama: istenmedi" / "Tabakalama: istendi, devre dışı kaldı" / "Tabakalama: etkin"), `atama_sutun_satir_no` ("Satır no"), `atama_sutun_grup`, `atama_sutun_tabaka`, `atama_sutun_neden`, `atama_basliklari` (JSON dizisi metni).
Ardından alt tablolar (her biri başlık satırıyla, ASCII sütun anahtarlarıyla): **Değişkenler** (`index | baslik | rol | ondalik_ayirici | duzeyler | referans | doldurma_ortalamasi | birlestirmeler`), **Tabakalar** (`sira | etiket | n_s | m_s | n_t | n_c | ozgun`), **Birleştirmeler** (`kaynak | hedef | kaynak_etiketler | hedef_etiket`), **Uyarılar** (`kod | ayrinti`, ayrıntı `serde_json` metni).
En sonda `yapilandirma_json_1`, `_2`, … satırları: tam JSON (`AllocationConfig` + `BalanceReport`'suz sonuç özeti: `bicim_surumu`, `kriter`, `atama` (gruplar dahil), `plan`, `girdi_sha256`, `veri_ozetleri`, `atama_sutunlari`), en çok `JSON_HUCRE_SINIRI` **UTF-16 birimlik** parçalara (karakter sınırında, vekil çiftler bölünmeden) bölünür; birleştirme kuralı: anahtar sırasıyla Değer'ler art arda.

Çalışma kitabı `DocProperties::set_creation_datetime` = `created_at_unix_ms`.

- [ ] **Step 1: Başarısız testleri yaz (`tests/sonuc.rs`)** — okuma calamine ile (bütün satırlar).

```rust
#[test]
fn uc_sayfa_sirasiyla() { /* ["Atama", "Denge raporu", "Parametreler"] */ }
#[test]
fn ayni_sonuc_ayni_bayt() {}
#[test]
fn parametreler_anahtarlari_sabit_ve_ascii() { /* A sütunundaki anahtar kümesi beklenen listeyle (sıra dahil, veri_ozeti_<i> genişletilmiş) aynı; hepsi ASCII; Değer hücrelerinin hepsi Cell::String */ }
#[test]
fn kritik_degerler_metin_ve_kayipsiz() { /* tohum u64::MAX → tohum_coz ile aynı; a ve m metni f64'e çözülünce to_bits aynı */ }
#[test]
fn p_a_nominal_notu() { /* Parametreler ve Denge raporu sayfasında "nominal" geçer */ }
#[test]
fn tabakalama_durumu_uc_hal() { /* tabaka yok → istenmedi; çöken (A(3),B(1)) → istendi_devre_disi; tabakali-600 → etkin */ }
#[test]
fn yapilandirma_json_birlesince_gecerli() { /* parçalar birleşince serde_json ile ayrıştırılır; config ve atama.m orijinalle aynı */ }
#[test]
fn uzun_json_hucrelere_bolunur() { /* parçalama işlevi birim testi: Türkçe karakterler ve emoji (🙂, 2 UTF-16 birimi) içeren 70.000 birimlik metin → her parça encode_utf16().count() ≤ 30.000, hiçbir parça vekil çiftin ortasında bitmez, birleşim aynı */ }
#[test]
fn denge_sayfasi_satirlari_rapora_uyar() { /* satır sayısı ve değişken adları BalanceReport ile; m hücresi metni sayi_metni(atama.m) */ }
```

- [ ] **Step 2: Çalıştır, düştüğünü gör.**
- [ ] **Step 3: Sayfa yazıcılarını ve `sonuc_yaz`'ı yaz.**
- [ ] **Step 4: Geçir.**
- [ ] **Step 5: Commit** — `feat(core): Denge raporu ve Parametreler sayfaları, sonuc_yaz`

---

### Task 6: Altın dosyalar ve yerel = wasm32 bayt eşitliği

**Files:**
- Create: `crates/core/tests/altin.rs`, `testdata/altin/1c-*.json` (üretilir)
- Modify: `.github/workflows/ci.yml` (`wasm-esitlik` işi `--test altin`'i de koşar), `scripts/ci-yerel.sh`

Tasarım:
- Senaryolar (girdiler `include_bytes!`): `ornek_kucuk` (P05, tohum 1, tabaka yok), `eksik_veri_ortalama` (MeanIndicator, P01, tohum 7), `eksik_veri_disarida` (ExcludeRows, P01, tohum 7), `tabakali_600` (İl tabaka, n 50/50 — birleşmeli, P01, tohum 20261211), `cokme` (kodda kurulan A(29)/B(1) çöken tabaka, P05, tohum 3).
- Her senaryo için `testdata/altin/1c-<ad>.json`: `{ "xlsx_sha256": …, "sayfalar": { "Atama": "<sayfa dökümünün sha256'sı>", "Denge raporu": [[hücre metinleri]], "Parametreler": [[hücre metinleri]] } }`. Sayfa dökümü: calamine ile okunan her hücre `tur:deger` biçiminde, satır satır. Test önce anlamsal dökümleri, sonra `xlsx_sha256`'yı karşılaştırır (fark hangi sayfada, görülsün).
- `EQUISET_ALTIN_GUNCELLE=1` yalnızca yerelde yazar (`cfg(not(target_family = "wasm"))`).
- **Yenileme kuralı** *(proje sahibinin kararı, 10 Aralık 2026)*: anlamsal altınlar (sayfa dökümleri) hiçbir bağımlılık yükseltmesinde değişmez; değişirse hata vardır. Bayt düzeyindeki `xlsx_sha256` yalnızca rust_xlsxwriter/zip gibi bağımlılık yükseltmesinde, anlamsal altınlar aynı kalırken bilinçli olarak yenilenir ve commit mesajında "altın xlsx baytları yenilendi: <bağımlılık> <eski> → <yeni>" diye belirtilir. Test, anlamsal fark yokken yalnızca bayt farkı varsa bu kuralı hatırlatan bir iletiyle düşer. Kural `testdata/README.md` (altın bölümü), tasarım §6.5 ve kılavuz geliştirici notunda yazılır. Güncelleme kipi anlamsal farkı reddeder: anlamsal dökümler değişmişse `EQUISET_ALTIN_GUNCELLE=1` yalnızca `EQUISET_ALTIN_ANLAMSAL=1` de verilmişse yazar.
- wasm: `wasm-esitlik` işi `cargo test -p equiset-core --target wasm32-wasip1 --test tekrar_uretim --test altin`; aynı altın dosya → yerel = wasm32 bayt eşitliği. calamine okuma wasm'da da çalışır (1b'de doğrulandı).

- [ ] **Step 1: Testi yaz, altınları üret** — `EQUISET_ALTIN_GUNCELLE=1 cargo test -p equiset-core --test altin`, sonra değişkensiz PASS.
- [ ] **Step 2: wasm'da çalıştır** (wasmtime yoksa geçici indir; `tools.env` sürümü) — PASS.
- [ ] **Step 3: CI ve ci-yerel adımlarını güncelle.**
- [ ] **Step 4: Commit** — `test(core): sonuç xlsx altın dosyaları; yerel = wasm32 bayt eşitliği`

---

### Task 7: Performans ölçümü

**Files:**
- Create: `crates/core/examples/performans.rs`, `docs/faz1-performans.md`

Tasarım *(plan kararı: criterion yerine `std::time::Instant` kullanan örnek program — aynı ölçüm hem yerelde hem wasmtime altında koşabilsin; criterion wasm32-wasip1'de pratik değil)*:
- `buyuk-1000.xlsx`, 15 değişken (Yaş, Boy, Kilo, Puan 1–6 sayısal; Cinsiyet, Öğrenim, İl, Şube kategorik; tabaka yok ve İl tabakalı iki yapılandırma), her p_a (0,05 / 0,01 / 0,001), tohumlar 1..=5. Her koşu için: `Allocator::new` süresi, kabul edilene kadar çekim süresi ve çekim sayısı, `finish` (rapor dahil) ve `sonuc_yaz` süresi. Çıktı: medyan ve en kötü değer, CSV benzeri satırlar.
- `docs/faz1-performans.md`: makine bilgisi (CPU, işletim sistemi, Rust sürümü, wasmtime sürümü), `--release` yerel ve `wasm32-wasip1 --release` + wasmtime sonuçları tablosu, planın "birkaç saniye" beklentisiyle karşılaştırma. Eşik kapısı yok.

- [ ] **Step 1: Örneği yaz; yerelde `cargo run --release -p equiset-core --example performans` çalıştır.**
- [ ] **Step 2: wasm'da çalıştır** (`cargo build --release --target wasm32-wasip1 --example performans` + `wasmtime --dir=<testdata>` ya da `include_bytes!`).
- [ ] **Step 3: `docs/faz1-performans.md`'yi yaz.**
- [ ] **Step 4: Commit** — `perf(core): 1.000 kişi × 15 değişken atama süresi, yerel ve wasmtime`

---

### Task 8: Belgeler, kılavuz ve Faz 1 kapısı

**Files:**
- Modify: `docs/kilavuz.md` (§6.1–6.3), `docs/superpowers/specs/2026-12-10-faz1-cekirdek-design.md`, `docs/faz1a-ertelenenler.md`, `README.md`

- [ ] **Step 1: Kılavuz §6.1–6.3** — Atama sayfası sütunları (Satır no, Grup, Tabaka, Atanmama nedeni ve anlamları), Denge raporu (SMD birincil, p ikincil, testlerin seçimi, permütasyon sayısı, "p > 0,05 eşitliğin kanıtı değildir"; ayrıca *(proje sahibinin kararı)*: "Yeniden rastgeleleme dengeli atamaları seçtiği için denge raporundaki p-değerleri büyük çıkma eğilimindedir ve tabakalamayı hesaba katmaz; denge için SMD'ye bakın, p-değerleri betimleyicidir."), Parametreler (anahtarlar, metin hücreleri ve nedeni, "Excel'de açıp kaydetmeyin; özgün kopyayı saklayın", tabakalama durumu, p_a nominal). Türkçe, kullanıcıya yönelik.
- [ ] **Step 2: Tasarım belgesi** — "(1c planında karara bağlandı)" notlarıyla: §5.7 testten çıkarılan sıfır düzeyler, permütasyon eşitlik payı, akış 2 kullanımı; §5.8 sütun sırası (ek sütunlar sonda), Parametreler anahtar listesi ve üç sütun, metin değerler, `sayi_metni`, JSON parçalama (32.000), veri özetinin kurallı biçimi; §6.4 denge toleransları ve permütasyon payı; §6.5 altın biçimi; §6.6 performans ölçüm yöntemi; §8 kapı maddelerinin durumu.
- [ ] **Step 3: Ertelenenler** — 1c maddeleri "1c'de yapıldı (commit)" ile işaretlenir; kalanlar Faz 2'ye.
- [ ] **Step 4: Faz 1 kapı belgesi** — `docs/faz1-kapi.md`: tasarım §8'in yedi maddesinin her biri için durum (geçti/kaldı), kanıt (test adı, dosya, CI işi, ölçüm) ve ilgili commit; ayrıca proje sahibinin 1a/1b/1c kontrol listelerindeki maddelerin özeti. Kapının açık kalan maddesi varsa açıkça yazılır.
- [ ] **Step 5: Tam yerel CI** — `pnpm ci:yerel` (yerel Firefox ve wasmtime yokluğu bilinen durumlar).
- [ ] **Step 6: Commit** — `docs: Faz 1c kararları, kılavuz 6.1–6.3, Faz 1 kapısı`

---

## Kontrol listesi eşlemesi (proje sahibi, 10 Aralık 2026)

| Madde | Görev |
| --- | --- |
| Atama: bütün sütunlar özgün sırasıyla + Satır no, Grup, Tabaka, Atanmama nedeni | 4 |
| Gidiş-dönüş (ayrıştırılmış değerler zorunlu, ham tür hedef), tarih biçimi, formüller değer, hatalar eksik, "=" metin testi | 4 |
| Denge: ortalama/SS ya da oran, SMD (|SMD| ≥ 0,1), Welch t, ki-kare, 2×2 Fisher, büyük tabloda Permutasyon akışıyla sabit ve kayıtlı sayıda permütasyon | 2, 5 |
| Genel satır: M `atama.m`'den, a, r | 2, 5 |
| Parametreler: sürüm, oluşturma zamanı (config), girdi adı/sayfa/başlık satırı/SHA-256 | 1, 5 |
| Tohum, a, M metin; a, M 17 basamak; p_a nominal | 5 |
| K, r, k_etkin_denge, r_denge, sabit sütunlar | 5 |
| Değişkenler ve kodlamaları (roller, düzeyler, referans, ortalamalar, Diğer birleştirmeleri, ondalık ayırıcı) | 5 |
| Eksik veri yöntemi, n_T, n_C, grup etiketleri, çekim sayısı | 5 |
| Tabakalama durumu (istenmedi / istendi, devre dışı / etkin), StrataPlan ve birleştirme kaydı | 5 |
| Kullanılan sütunların ayrıştırılmış değerlerinden sütun başına ve toplam SHA-256 | 1, 5 |
| Uyarı listesi | 5 |
| Faz 4 alanları sabit ASCII anahtarlı (başlık adları ve Satır no adı dahil) | 5 |
| Çekirdek saat okumaz; oluşturulma zamanı config'ten | 5 |
| Altın xlsx: anlamsal ve bayt eşitliği | 6 |
| Yerel = WASM bayt eşitliği | 6 |
| Performans: 1.000 × 15, her p_a, yerel ve wasmtime | 7 |
| Ertelenenler 1c maddeleri (atama.m, p_a nominal, tabakalama durumu, oluşturulma zamanı, DateTimeIso kırpma; -0.0 1b'de yapıldı) | 1–5, 8 |
| Faz 1 çıkış kapısı (§8: SMD/Welch/ki-kare R ile; altın; performans) | 3, 6, 7, 8 |
| Ekler (proje sahibi, 10 Aralık 2026): permütasyon p = (1+b)/(1+B); iki grupta sıfır varyansta p "—"; ek sütun ad çakışmasında sonek; JSON UTF-16 ile 30.000'lik parçalar; altın yenileme kuralı; kılavuzda p-değeri notu; Faz 0 `export` "yalnızca prototip"; Faz 1 kapı belgesi | 2, 4, 5, 6, 8 |
