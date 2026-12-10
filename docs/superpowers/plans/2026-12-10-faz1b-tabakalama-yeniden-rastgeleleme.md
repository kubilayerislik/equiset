# Faz 1b: Tabakalama, yeniden rastgeleleme, R doğrulaması — uygulama planı

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** `EncodedMatrix`'ten başlayıp Karar 2'ye göre tabaka kontenjanlarını, Karar 1'e göre Mahalanobis ölçütünü ve adım adım ilerleyen `Allocator`'ı kurmak; ölçütü ve sayısal işlevleri R ile, atamayı yerel ile wasm32 arasında bit düzeyinde doğrulamak.

**Architecture:** `math` (libm üzerinde özel işlevler) ve `linalg` (yalnızca dört işlem ve karekökle Jacobi özdeğer ayrışımı) saf yardımcılardır. `strata` `StrataPlan`'ı tamsayı aritmetiğiyle üretir; `kriter` ölçeklenmiş V'den beyazlatma matrisini ve eşiği kurar; `rerand::Allocator` okuma → kodlama → tabakalama → ölçüt → kısmi Fisher–Yates çekimlerini `new → step(n) → finish()` biçiminde yürütür. R betikleri `validation/` altında, beklenen değerler özetleriyle depoda; ayrı CI işleri R'ı ve wasm32-wasip1'i koşar.

**Tech Stack:** Rust 2024, libm, rand_chacha 0.10.0, serde; testlerde proptest, statrs (yalnızca çapraz kontrol), sha2, serde_json; R 4.6.1 (base + stats); wasmtime.

**Spec:** `docs/superpowers/specs/2026-12-10-faz1-cekirdek-design.md` (§5.1, §5.5, §5.6, §6.3, §6.4, §6.7, §7 "1b", §9). Ek girdiler: `docs/faz1a-ertelenenler.md` ("1b'de yapılacaklar") ve proje sahibinin 1b kontrol listesi (10 Aralık 2026; bu plan her maddesini bir göreve bağlar, bkz. sondaki "Kontrol listesi eşlemesi").

**Dal:** `main`'den açılan `faz1b`.

## Global Constraints

- `crates/core` WASM'a bağımlı değildir; `scripts/check-core-deps.sh` geçer. Yeni normal bağımlılık yalnızca `libm` (tam sürümle, `[workspace.dependencies]`). `nalgebra` eklenmez (Jacobi çözücü çekirdekte). `statrs`, `sha2`, `serde_json`, `proptest` yalnızca `[dev-dependencies]`.
- `panic` yok: kullanıcı girdisinden gelen her yol `Result<_, CoreError>`; `unwrap`/`expect` yalnızca testlerde.
- Kayan nokta: atamayı ya da sonucu etkileyen her hesapta yalnızca `+ − × ÷ sqrt abs` ve `libm` işlevleri. `f64::ln/exp/powf/...` Clippy ile yasak (`crates/core/clippy.toml`); testler de bu kurala uyar (`--all-targets`). FMA yok.
- Rastgelelik yalnızca `rng::uretec(tohum, Akis)` + `rng::aralikli`. Akış 0 çekim, akış 1 eşitlik bozma, akış 2 permütasyon (1c). `rand`'ın `gen_range`/`shuffle` işlevleri kullanılmaz.
- Paylaştırma (Karar 2) yalnızca tamsayı aritmetiği (`u64`/`u128`).
- Toplama sırası: tabakalar tabaka sırasıyla, kişiler ilgili dizideki sırayla, sütunlar sütun sırasıyla. HashMap yineleme sırasına sonuç bağlanmaz; yerel ayara bağlı sıralama yok.
- Rank eşiği: ölçeklenmiş Ṽ'nin özdeğerlerinden `λ_i < 1e-10 · λ_max` olanlar sıfır. Havuzda sabit sütunlar (s_k = 0) ölçeklenmez, dışarıda kalır.
- Azami çekim 1.000.000.
- Hata ve uyarı kodları kalıcıdır; her yeni kod testteki birebir sabitleme tablosuna eklenir.
- Tolerans (R karşılaştırması): `|x − y| ≤ 1e-9 · max(1, |y|)`; olasılıklarda ayrıca `y < 1e-12` ise `x < 1e-12` yeterli. r birebir eşit. Kötü koşullu senaryoda M için `1e-6`.
- Gerçek katılımcı verisi yok; testler `testdata/` ve kodda kurulan sentetik verilerle. Kullanıcıya görünen metinler Türkçe ("Küçük tabakalar", "Tüm katılımcılar").
- Her görev sonunda: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --locked` geçer.

## Review Focus

1. **Eşit olmayan grup büyüklükleri** (n_T = 30, n_C = 70): kullanıcılar sık ister. Beklenen: her tabakada n_T,s orantılı, toplamlar tam, ölçüt doğru ölçekli. → Görev 3 `esit_olmayan_gruplar_orantili`, Görev 4 `esit_olmayan_gruplar_klasik_formul`.
2. **m = N (herkes atanıyor):** beklenen: hiç "Atanmadı" yok, m_s = N_s. → Görev 3 `herkes_ataniyorsa_ms_ns`, Görev 5 `herkes_ataniyorsa_atanmadi_yok`.
3. **Yalnızca tabaka seçilmiş, denge değişkeni yok ya da hepsi tabaka içinde sabit:** beklenen: r = 0, ilk çekim kabul, `OLCUT_YOK`, hata yok. → Görev 4 `degisken_yoksa_r_sifir`, Görev 5 `r_sifirsa_ilk_cekim_kabul`.
4. **Birleştirmeler sonunda tek tabaka kalması:** beklenen: `TABAKALAMA_KAPALI`, ölçüt klasik biçime iner, atama çalışır. → Görev 3 `tek_tabaka_kalirsa_kapali`, Görev 5 `tabakalama_kapaliyken_atama`.
5. **Çok farklı ölçekli sütunlar** (maaş ≈ 1e5 ile 0/1 kukla): beklenen: kukla rank'tan düşmez, M birimden bağımsız. → Görev 4 `olcek_farki_kuklayi_dusurmez`, `olcek_degismezligi`.

---

### Task 1: Sayısal işlevler (`math`)

**Files:**
- Create: `crates/core/src/math.rs`
- Modify: `crates/core/src/lib.rs` (`pub mod math;`), `Cargo.toml` (`libm` tam sürüm; `statrs` tam sürüm), `crates/core/Cargo.toml` (`libm.workspace = true`; `[dev-dependencies] statrs.workspace = true`), `crates/core/src/rng.rs` (`allow(dead_code)` kaldırılır — ertelenenler 1b maddesi; gerekirse Görev 5'te)

**Interfaces:**
- Produces (hepsi `pub`, `f64` girdi/çıktı, yalnızca `libm` ve dört işlem):
  ```rust
  pub fn ln_gamma(x: f64) -> f64                           // x > 0; libm::lgamma_r (işaret yok sayılır)
  pub fn gamma_p(a: f64, x: f64) -> f64                    // düzenli alt eksik gamma P(a, x)
  pub fn gamma_q(a: f64, x: f64) -> f64                    // 1 − P, ayrı hesaplanır (kuyrukta kesinlik)
  pub fn beta_inc(a: f64, b: f64, x: f64) -> f64           // düzenli eksik beta I_x(a, b)
  pub fn ki_kare_dagilim(x: f64, df: f64) -> f64           // P(χ²(df) ≤ x) = gamma_p(df/2, x/2)
  pub fn ki_kare_ust(x: f64, df: f64) -> f64               // P(χ²(df) > x) = gamma_q(df/2, x/2)
  pub fn ki_kare_yuzdelik(p: f64, df: f64) -> f64          // P(χ²(df) ≤ a) = p; 0 < p < 1, df ≥ 1
  pub fn t_iki_yonlu_p(t: f64, df: f64) -> f64             // 2·P(T(df) > |t|) = beta_inc(df/2, 1/2, df/(df+t²))
  pub fn hipergeometrik_olasilik(k: u64, m: u64, n: u64, kk: u64) -> f64  // R dhyper(k, m, n, kk)
  ```
  Tanım dışı girdide (`NaN`, negatif df, `p ∉ (0,1)`) `f64::NAN` döner; çağıranlar (Görev 4) yalnızca geçerli girdi verir. *(Plan kararı: math saf işlevdir; hata türü çağıranda.)*

Algoritmalar (sonucu belirleyen seçimler):
- `gamma_p`/`gamma_q`: `x < a + 1` ise seri, değilse Lentz yöntemiyle sürekli kesir; göreli adım `< 1e-16` olunca dur, en çok 1.000 yineleme. Ön çarpan `libm::exp(a·libm::log(x) − x − ln_gamma(a))`.
- `beta_inc`: `x < (a+1)/(a+b+2)` ise doğrudan, değilse `1 − I_{1−x}(b, a)`; Lentz sürekli kesri, aynı durdurma ölçütü.
- `ki_kare_yuzdelik`: Wilson–Hilferty başlangıcı, sonra Newton (`f = ki_kare_dagilim(a) − p`, türev χ² yoğunluğu), her adım `[alt, üst]` aralığında tutulur; Newton aralık dışına çıkarsa ikiye bölme. `|Δa| ≤ 1e-15 · a` ya da 200 yinelemede durur. p > 0,5 iken kesinlik için `ki_kare_ust(a) − (1 − p)` kullanılır.
- `hipergeometrik_olasilik`: `exp(ln C(m,k) + ln C(n,kk−k) − ln C(m+n,kk))`, `ln C` `ln_gamma` ile; geçersiz k için 0.

- [ ] **Step 1: Başarısız testleri yaz (`math.rs` içinde)**

```rust
fn yakin(x: f64, y: f64, tol: f64) -> bool { (x - y).abs() <= tol * y.abs().max(1.0) }

#[test]
fn bilinen_degerler() {
    assert!(yakin(ln_gamma(0.5), 0.572_364_942_924_700_1, 1e-14));        // ln √π
    assert!(yakin(ki_kare_dagilim(3.841_458_820_694_124, 1.0), 0.95, 1e-12));
    assert!(yakin(ki_kare_yuzdelik(0.95, 1.0), 3.841_458_820_694_124, 1e-12));
    assert!(yakin(ki_kare_yuzdelik(0.01, 10.0), 2.558_212_160_850_948, 1e-12));
    assert!(yakin(ki_kare_yuzdelik(0.001, 15.0), 3.482_933_773_256_098, 1e-11));
    assert!(yakin(t_iki_yonlu_p(2.0, 10.0), 0.073_388_034_770_027_95, 1e-12));
    assert!(yakin(hipergeometrik_olasilik(1, 5, 5, 3), 0.416_666_666_666_666_7, 1e-14));  // dhyper(1,5,5,3)
}

#[test]
fn yuzdelik_dagilimin_tersi() {
    for df in [1.0, 2.0, 5.0, 13.0, 40.0, 200.0] {
        for p in [1e-6, 0.001, 0.01, 0.05, 0.5, 0.95, 0.999_999] {
            let a = ki_kare_yuzdelik(p, df);
            assert!(yakin(ki_kare_dagilim(a, df), p, 1e-12), "df={df} p={p}");
        }
    }
}

#[test]
fn ust_kuyruk_kesin() {
    let q = ki_kare_ust(200.0, 10.0);
    assert!(q > 0.0 && q < 1e-30);                        // 1 − P yuvarlanıp 0 olmamalı
    assert!(yakin(gamma_p(3.0, 2.0) + gamma_q(3.0, 2.0), 1.0, 1e-15));
}

#[test]
fn statrs_ile_capraz() {
    use statrs::distribution::{ChiSquared, ContinuousCDF, StudentsT};
    for df in [1.0, 3.0, 10.0, 50.0] {
        let c = ChiSquared::new(df).unwrap();
        for x in [0.1, 1.0, 5.0, 20.0, 80.0] { assert!(yakin(ki_kare_dagilim(x, df), c.cdf(x), 1e-10)); }
        let t = StudentsT::new(0.0, 1.0, df).unwrap();
        for v in [0.2, 1.5, 3.0] { assert!(yakin(t_iki_yonlu_p(v, df), 2.0 * (1.0 - t.cdf(v)), 1e-10)); }
    }
}

#[test]
fn tanim_disi_nan() {
    assert!(ki_kare_yuzdelik(0.0, 3.0).is_nan() && ki_kare_yuzdelik(1.0, 3.0).is_nan());
    assert!(ki_kare_dagilim(1.0, -1.0).is_nan());
}
```

- [ ] **Step 2: Çalıştır, düştüğünü gör** — `cargo test -p equiset-core math` → FAIL (tanımsız).
- [ ] **Step 3: İşlevleri yaz.**
- [ ] **Step 4: Testleri ve Clippy'yi geçir** — `cargo test -p equiset-core math && cargo clippy --workspace --all-targets -- -D warnings` → PASS. (R ile 1e-9 karşılaştırması Görev 6'da.)
- [ ] **Step 5: Commit** — `feat(core): libm üzerinde gamma, beta, ki-kare, t ve hipergeometrik işlevler`

---

### Task 2: Jacobi özdeğer ayrışımı (`linalg`)

**Files:**
- Create: `crates/core/src/linalg.rs`
- Modify: `crates/core/src/lib.rs` (`pub mod linalg;`)

**Interfaces:**
- Produces:
  ```rust
  pub struct Ozayrisim { pub degerler: Vec<f64>, pub vektorler: Vec<f64> }  // vektorler: n×n, sütun j = degerler[j]'nin vektörü, satır öncelikli
  pub fn simetrik_ozayrisim(a: &[f64], n: usize) -> Result<Ozayrisim, CoreError>
  ```
  Değerler azalan sıradadır (eşitlikte özgün dizin sırası). `a` simetrik varsayılır; yalnızca üst üçgen okunur.

Algoritma (sonucu belirler):
- Döngüsel Jacobi, satır öncelikli sıra: her taramada `p = 0..n−1`, `q = p+1..n−1`. `|a_pq| ≤ 1e-300` ise atla. Aksi hâlde
  `θ = (a_qq − a_pp) / (2 a_pq)`, `t = sgn(θ) / (|θ| + sqrt(θ² + 1))` (`θ = 0` ise `t = 1`), `c = 1 / sqrt(t² + 1)`, `s = t·c`; satır/sütun ve vektör güncellemesi standart (yalnızca `+ − × ÷ sqrt`).
- Durdurma: tarama sonunda `Σ_{p<q} a_pq² ≤ (1e-15)² · Σ_i a_ii²` ya da `Σ a_ii² = 0`. 100 taramada yakınsamazsa `CoreError::IcHata("özdeğer ayrışımı yakınsamadı")`.
- `n = 0` → boş sonuç.

- [ ] **Step 1: Başarısız testleri yaz (`linalg.rs` içinde)**

```rust
#[test]
fn kosegen_ve_iki_kare() {
    let o = simetrik_ozayrisim(&[3.0, 0.0, 0.0, 1.0], 2).unwrap();
    assert_eq!(o.degerler, vec![3.0, 1.0]);
    let o = simetrik_ozayrisim(&[2.0, 1.0, 1.0, 2.0], 2).unwrap();
    assert!((o.degerler[0] - 3.0).abs() < 1e-15 && (o.degerler[1] - 1.0).abs() < 1e-15);
}

#[test]
fn yeniden_kurma_ve_diklik() {
    // sabit tohumla rastgele 12×12 PSD matris (B·Bᵀ), değerleri `rng::aralikli` ile kur
    // V·diag(λ)·Vᵀ ile a arasındaki en büyük fark ≤ 1e-12·max|a|; VᵀV ≈ I (≤ 1e-13)
}

#[test]
fn rank_eksik_matris() {
    // 6×6 PSD, rank 4 (iki sütun diğerlerinin bileşimi): 1e-10·λ_max eşiğinin altında tam 2 değer
}

#[test]
fn belirlenimci() {
    // aynı girdi iki kez → degerler ve vektorler `to_bits` ile aynı
}

#[test]
fn bos_matris() { assert!(simetrik_ozayrisim(&[], 0).unwrap().degerler.is_empty()); }
```

Yorumlu üç test eksiksiz yazılır (açıklama, iddianın kendisidir).

- [ ] **Step 2: Çalıştır, düştüğünü gör** — `cargo test -p equiset-core linalg` → FAIL.
- [ ] **Step 3: `simetrik_ozayrisim`'i yaz.**
- [ ] **Step 4: Geçir** — `cargo test -p equiset-core linalg` → PASS.
- [ ] **Step 5: Commit** — `feat(core): yalnızca dört işlem ve karekökle Jacobi özdeğer ayrışımı`

---

### Task 3: Tabaka kontenjanları ve `StrataPlan` (Karar 2)

**Files:**
- Create: `crates/core/src/strata.rs`
- Modify: `crates/core/src/lib.rs` (dışa aktarım)
- Test: `crates/core/tests/strata.rs`

**Interfaces:**
- Consumes: `EncodedMatrix { persons, strata_columns, strata_keys, variables, .. }` (1a), `rng::{uretec, aralikli, Akis::EsitlikBozma}`, `Uyari::{TabakaBirlestirildi, TabakalamaKapali}`, `CoreError`.
- Produces (`Debug, Clone, PartialEq, Serialize, Deserialize`):
  ```rust
  pub struct StrataPlan {
      pub tabakalar: Vec<Tabaka>,           // iç sıra = vektör sırası
      pub birlesmeler: Vec<Birlesme>,
      pub etkin: bool,                      // false: tabaka sütunu yok ya da tek tabaka kaldı
  }
  pub struct Tabaka {
      pub etiket: String,                   // "Kadın × Ankara", "Küçük tabakalar", "Küçük tabakalar + Bursa", "Tüm katılımcılar"
      pub ozgun: Vec<Vec<u32>>,             // içerdiği özgün düzey bileşimleri (strata_keys biçiminde), özgün sırayla
      pub uyeler: Vec<usize>,               // EncodedMatrix.persons içindeki konumlar (0..N), dosya sırasıyla
      pub n_s: u32, pub m_s: u32, pub n_t: u32, pub n_c: u32,
  }
  pub struct Birlesme { pub kaynak: Vec<String>, pub hedef: String }   // özgün tabaka etiketleri → hedef etiket
  pub fn tabakalari_kur(m: &EncodedMatrix, n_t: u32, n_c: u32, tohum: u64) -> Result<(StrataPlan, Vec<Uyari>), CoreError>
  ```
  `n_t ≥ 2`, `n_c ≥ 2`, `n_t + n_c ≤ N` 1a'nın `encode`'unda doğrulanmıştır; burada yeniden denetlenip ihlalde `IcHata` döner.

Kurallar (tasarım §5.5; plan kararları işaretli):
- Özgün tabakalar: `strata_keys` demetleri; sıra demetlerin sözlük sırası. Etiket: her tabaka sütununun düzey metni `variables` içinden, `" × "` ile. Tabaka sütunu yoksa tek tabaka `"Tüm katılımcılar"`, `etkin = false`, uyarı yok.
- Eşitlik önceliği: akış 1'den bir kez, özgün tabaka sayısı L uzunluğunda Fisher–Yates permütasyonu (`i = L−1..1`, `j = aralikli(i+1)`); `oncelik[s]` = s'nin permütasyondaki konumu, küçük olan önce. Birleşik tabakanın önceliği üyelerinin en küçük öncelik değeri. *(tasarımın "en yüksek önceliği" ifadesi: en önce gelen)*
- Küçüklük `N_s · min(n_T, n_C) < N` (u128). Döngü: küçükleri `"Küçük tabakalar"`'da birleştir → o da küçükse en küçük N_s'li normal tabakayla (eşitlikte öncelik) birleşip `"Küçük tabakalar + <etiket>"` → normal + birleşik tabaka sayısı 1 ise `etkin = false` ve `TabakalamaKapali` → Aşama 1 (`m = N` ise `m_s = N_s`; değilse en büyük kalan: taban `m·N_s / N`, kalan `m·N_s mod N`, artan kişiler kalanı büyük olana, eşitlikte öncelik) → Aşama 2 (`n_T,s` aynı yöntemle `n_T·m_s / m` üzerinden; `n_C,s = m_s − n_T,s`) → bir tabakada `n_T,s = 0` ya da `n_C,s = 0` ise o tabakanın **özgün tabakaları** küçük işaretlenir, döngü baştan.
- Birleşik tabakanın yeri: "Küçük tabakalar" en sona; "Küçük tabakalar + X", X'in yerine. *(Plan kararı)*
- Her birleştirme bir `Birlesme` ve bir `TabakaBirlestirildi` uyarısı (birleştirme sırasıyla).

- [ ] **Step 1: Başarısız testleri yaz (`tests/strata.rs`)**

Yardımcı: `fn plan(dosya, roller, n_t, n_c, tohum) -> (StrataPlan, Vec<Uyari>)` (parse → encode → tabakalari_kur) ve kodda kurulan küçük `EncodedMatrix`'ler için `fn matris(anahtarlar: &[&[u32]], duzeyler: &[&[&str]]) -> EncodedMatrix`.

```rust
#[test]
fn tabakali_600_il_dagilimi_ve_birlesme() {
    // tabakali-600: İl tabaka; n_t = n_c = 50 (m = 100 < N = 600)
    let (p, u) = plan("tabakali-600.xlsx", il_tabaka_rolleri(), 50, 50, 7);
    let n: Vec<(String, u32)> = p.tabakalar.iter().map(|t| (t.etiket.clone(), t.n_s)).collect();
    // Trabzon (6·50 < 600) küçük; "Küçük tabakalar" (6) yine küçük → en küçük normal (Bursa, 24) ile birleşir
    assert_eq!(n, [("Ankara".into(), 240), ("İstanbul".into(), 210), ("İzmir".into(), 120), ("Küçük tabakalar + Bursa".into(), 30)]);
    assert!(p.etkin);
    assert_eq!(p.tabakalar.iter().map(|t| t.n_t).sum::<u32>(), 50);
    assert!(u.iter().any(|x| matches!(x, Uyari::TabakaBirlestirildi { .. })));
}

#[test]
fn n_dort_ornekleri() {
    // A(2), B(2), n_t = n_c = 2: küçük yok, m = N, her tabakada 1+1
    // A(3), B(1), n_t = n_c = 2: B küçük → Küçük tabakalar (1) küçük → A ile birleşir → tek tabaka, etkin=false, TabakalamaKapali
}

#[test]
fn herkes_ataniyorsa_ms_ns() { /* m = N iken her s için m_s == n_s */ }

#[test]
fn esit_olmayan_gruplar_orantili() { /* n_t = 30, n_c = 70 tabakali-600'de: her s için |n_T,s − 30·m_s/100| < 1 */ }

#[test]
fn tek_tabaka_kalirsa_kapali() { /* yukarıdaki A(3),B(1) */ }

#[test]
fn eksik_tabaka_degeri_ayri_tabaka() {
    // MeanIndicator, tabaka sütununda eksikler: "Eksik" bileşimi kendi tabakası (yeterince büyükse) ya da birleşir; uyeler doğru
}

#[test]
fn tabaka_sutunu_yoksa_tek_tabaka() { /* etiket "Tüm katılımcılar", etkin=false, uyarı yok */ }

#[test]
fn esitlik_tohuma_bagli_ve_belirlenimci() {
    // eşit N_s'li 3 tabaka, kalan 1 kişi: aynı tohum → aynı tabaka alır; farklı tohumlarda (1..20) en az iki farklı tabaka alır
}

proptest! {
    #[test]
    fn paylastirma_garantileri(boyutlar in prop::collection::vec(1u32..40, 1..8), n_t in 2u32..30, n_c in 2u32..30, tohum: u64) {
        // N = Σ boyutlar; n_t + n_c ≤ N değilse atla (prop_assume!)
        // Σ n_t = n_t, Σ n_c = n_c; her s: n_t + n_c = m_s ≤ n_s; etkin ise n_t ≥ 1 ve n_c ≥ 1;
        // m_s, m·n_s/N'den 1'den az sapar; n_t,s, n_t·m_s/m'den 1'den az sapar; uyeler birlikte 0..N'yi tam bir kez kapsar
    }
}
```

Yorumlu testler eksiksiz yazılır; beklenen değerler yorumda verilmiştir.

- [ ] **Step 2: Çalıştır, düştüğünü gör** — `cargo test -p equiset-core --test strata` → FAIL.
- [ ] **Step 3: `tabakalari_kur`'u yaz.**
- [ ] **Step 4: Geçir** — `cargo test -p equiset-core --test strata` → PASS.
- [ ] **Step 5: Commit** — `feat(core): Karar 2 tabaka kontenjanları ve StrataPlan`

---

### Task 4: Denge ölçütü (`kriter`, Karar 1)

**Files:**
- Create: `crates/core/src/kriter.rs`
- Modify: `crates/core/src/uyari.rs` (yeni kod), `crates/core/src/error.rs` (yeni kod), `crates/core/src/lib.rs`
- Test: `crates/core/tests/kriter.rs`

**Interfaces:**
- Consumes: `linalg::simetrik_ozayrisim`, `math::ki_kare_yuzdelik`, `StrataPlan`, `EncodedMatrix` (`data`, `k`, `columns`).
- Produces:
  ```rust
  pub enum Grup { Deney, Kontrol, Atanmadi }                     // serde: "deney" | "kontrol" | "atanmadi"
  pub struct Kriter { /* özel alanlar: w, W (r×K), tabaka başına n_t/n_c */ }
  pub struct KriterOzeti {                                        // Debug, Clone, PartialEq, Serialize, Deserialize
      pub k: u32,                 // EncodedMatrix.k
      pub k_etkin: u32,           // en az bir tabakada kodlanmış değerleri bit düzeyinde eşit olmayan sütun sayısı
      pub r: u32,
      pub sabit_sutunlar: Vec<u32>,   // havuzda sabit (s_k = 0) sütunların EncodedMatrix.columns dizinleri
      pub a: Option<f64>,         // r = 0 ise None
      pub p_a: f64,
  }
  impl Kriter {
      pub fn kur(veri: &[f64], k: usize, plan: &StrataPlan, p_a: f64) -> Result<(Kriter, KriterOzeti, Vec<Uyari>), CoreError>;
      pub fn m(&self, gruplar: &[Grup]) -> f64;     // gruplar: persons sırasıyla; d tabaka sırası + üye sırasıyla toplanır
  }
  ```
- Yeni kodlar: `Uyari::RankDusuk { k_etkin: u32, r: u32 }` → `RANK_DUSUK` (r < k_etkin: değişkenler birbirini belirliyor). `CoreError::DegiskenSayisiCokFazla { k: u32, sinir: u32 }` → `DEGISKEN_SAYISI_COK_FAZLA` (kodlanmış sütun sayısı K > 200; Jacobi maliyeti K³, çekim maliyeti K ile büyür; Türkçe ileti çok düzeyli kategorik sütunlarda nadir düzeyleri birleştirmeyi önerir) *(proje sahibinin kararı, 10 Aralık 2026)*. `CoreError::MatrisCokBuyuk { n: u32, k: u32 }` → `MATRIS_COK_BUYUK` (N·K > 10.000.000; ertelenenler 1b maddesi). Üçü de kod sabitleme tablolarına ve `ornek_*` yardımcılarına eklenir. Sabitler: `pub const AZAMI_DEGISKEN: u32 = 200;`, `pub const AZAMI_HUCRE: u64 = 10_000_000;`.

Hesap (tasarım §5.6; sıra bağlayıcı):
1. K sınırı → `DegiskenSayisiCokFazla`; ardından N·K sınırı → `MatrisCokBuyuk`.
2. s_k: havuz standart sapması (bölen N−1, iki geçiş: önce ortalama sonra kareler toplamı). `s_k = 0` → `sabit_sutunlar`, D_kk = 0.
3. Her tabaka için S_s (bölen N_s−1; N_s = 1 ise 0), tabaka içi ortalamayla iki geçiş. `k_etkin` = en az bir tabakada üyelerinin kodlanmış değerleri **bit düzeyinde** (`to_bits`) eşit olmayan sütun sayısı; varyansın sıfırdan büyük olmasına bakılmaz, çünkü tabaka içinde hep 0,1 olan bir sütunun ortalaması son basamakta sapıp 1e-34 gibi bir varyans üretebilir ve sahte `RANK_DUSUK`'a yol açar *(proje sahibinin kararı, 10 Aralık 2026)*. Havuzda sabit sütunlar `k_etkin`'e sayılmaz.
4. `V = Σ_s w_s² (1/n_t,s + 1/n_c,s) S_s`, `w_s = m_s/m`; `Ṽ = D V D`.
5. `simetrik_ozayrisim(Ṽ)`; `λ_i < 1e-10·λ_max` (ya da λ_max = 0) sıfır; r = kalan sayı. `W = diag(1/sqrt λ_i) · U_rᵀ · D` (r × K).
6. r = 0 → `a = None`, `OlcutYok` uyarısı. r > 0 → `a = Some(ki_kare_yuzdelik(p_a, r))` (p_a = 1 için Görev 5'teki test yolu `a`'yı kullanmaz). `r < k_etkin` → `RankDusuk`.
7. `m(gruplar)`: her tabakada T ve C toplamları → x̄ → `d = Σ w_s (x̄_T − x̄_C)` → `z = W d` → `M = Σ z_i²`.

- [ ] **Step 1: Başarısız testleri yaz (`tests/kriter.rs`)**

Yardımcı: kodda N×K matris + `StrataPlan` kuran `fn senaryo(...)`, ve doğrudan formülle (2×2 elle ters) beklenen M'yi veren `fn klasik_m(...)`.

```rust
#[test]
fn tabakasiz_klasik_formule_iner() {
    // tek tabaka, K = 2, tam ranklı: M == (x̄T−x̄C)ᵀ[(1/nT+1/nC)S]⁻¹(x̄T−x̄C) (≤ 1e-12 göreli), r == 2
}
#[test]
fn esit_olmayan_gruplar_klasik_formul() { /* nT = 3, nC = 7 ile aynı karşılaştırma */ }
#[test]
fn olcek_degismezligi() { /* bir sütun 1e6 ile çarpılınca M (≤1e-10 göreli) ve r aynı */ }
#[test]
fn olcek_farki_kuklayi_dusurmez() {
    // maaş sütunu (varyans ≈ 1e10) + 0/1 kukla (varyans 0.25): r == 2 (ölçeklenmemiş V'de kukla yönü 2.5e-11 oranla düşerdi)
}
#[test]
fn sabit_sutun_disarida_ve_raporlanir() { /* sabit sütun sabit_sutunlar'da, r = K − 1, uyarı RANK_DUSUK yok (k_etkin de düşer) */ }
#[test]
fn yinelenen_sutun_rank_dusuk() { /* bir sütunun kopyası: r = k_etkin − 1 ve RankDusuk { k_etkin, r } */ }
#[test]
fn tabaka_kuklalari_uyari_uretmez() { /* tabaka içinde sabit kuklalar: k_etkin onları saymaz, RANK_DUSUK yok */ }
#[test]
fn tabaka_icinde_sabit_ondalik_sahte_uyari_uretmez() {
    // iki tabaka; bir sayısal sütun 1. tabakada hep 0.1, 2. tabakada hep 0.7 (tabaka içinde sabit, havuzda değil);
    // diğer sütunlar tabaka içinde değişken: k_etkin bu sütunu saymaz, RANK_DUSUK uyarısı yok, r == k_etkin
}
#[test]
fn degisken_sayisi_siniri() {
    // K = 201 (boş veri, plan N = 10): DEGISKEN_SAYISI_COK_FAZLA { k: 201, sinir: 200 }; K = 200 bu hatayı vermez;
    // ayrinti() Türkçe ve "birleştir" sözcüğünü içerir
}
#[test]
fn degisken_yoksa_r_sifir() { /* k = 0 ya da hepsi tabaka içinde sabit: r = 0, a = None, OlcutYok, m(...) == 0.0 */ }
#[test]
fn esik_p_a_yuzdeligi() { /* a == ki_kare_yuzdelik(0.01, r) bit düzeyinde */ }
#[test]
fn matris_sinirini_asarsa_hata() { /* k büyük, veri doldurulmadan: N·K = 10_000_001 → MATRIS_COK_BUYUK (veri vektörü kurmadan sınamak için sınır denetimi Kriter::kur'un ilk işi; test yalnızca boyutlarla tetikler) */ }
```

Yorumlu testler eksiksiz yazılır. `MATRIS_COK_BUYUK` denetimi büyük bellek ayırmadan sınanabilsin diye `kur`, `veri.len()` yerine `plan`daki N ile `k`'yi kullanır ve `veri.len() != N·k` durumunu `IcHata` sayar *(Plan kararı)*; test N·k > 10M olan bir planla boş `veri` verir ve `MATRIS_COK_BUYUK`'un `IcHata`'dan önce döndüğünü doğrular.

- [ ] **Step 2: Çalıştır, düştüğünü gör** — `cargo test -p equiset-core --test kriter` → FAIL.
- [ ] **Step 3: `Kriter::kur`, `Kriter::m` ve yeni kodları yaz.**
- [ ] **Step 4: Geçir** — `cargo test --workspace --locked` → PASS (kod sabitleme tabloları dahil).
- [ ] **Step 5: Commit** — `feat(core): ölçeklenmiş V ile Mahalanobis ölçütü, RANK_DUSUK, K ve N·K sınırları`

---

### Task 5: `Allocator` (yeniden rastgeleleme)

**Files:**
- Create: `crates/core/src/rerand.rs`
- Modify: `crates/core/src/error.rs` (`AzamiCekimAsildi`'e alan), `crates/core/src/lib.rs`, `crates/core/src/rng.rs` (`allow(dead_code)` kaldır)
- Test: `crates/core/tests/rerand.rs`

**Interfaces:**
- Consumes: `parse_sheet`, `encode`, `tabakalari_kur`, `Kriter`, `KriterOzeti`, `Grup`, `rng`.
- Produces:
  ```rust
  pub const AZAMI_CEKIM: u64 = 1_000_000;
  pub struct Progress { pub draws: u64, pub best_m: f64, pub accepted: bool }       // Serialize
  pub struct Allocation { pub gruplar: Vec<Grup>, pub cekim: u64, pub m: f64 }       // gruplar persons sırasıyla
  pub struct AllocationResult {                                                       // Serialize, Deserialize
      pub config: AllocationConfig, pub kodlama: EncodedMatrix, pub plan: StrataPlan,
      pub kriter: KriterOzeti, pub atama: Allocation, pub uyarilar: Vec<Uyari>,
  }
  impl Allocator {
      pub fn new(bytes: &[u8], config: AllocationConfig) -> Result<Allocator, CoreError>;
      pub fn step(&mut self, max_draws: u32) -> Result<Progress, CoreError>;
      pub fn finish(self) -> Result<AllocationResult, CoreError>;
      pub fn uyarilar(&self) -> &[Uyari];
      #[cfg(feature = "test-helpers")] pub fn cekim_m(&mut self) -> f64;           // bir çekim yapar, M'yi döner, kabul denetlemez (istatistik testleri)
      #[cfg(feature = "test-helpers")] pub fn esik_ile(self, a: Option<f64>) -> Self;  // yalnızca testler: eşiği değiştirir
  }
  ```
  **Test yardımcıları derlemenin dışında** *(proje sahibinin kararı, 10 Aralık 2026)*: `crates/core/Cargo.toml`'a `[features] test-helpers = []` ve kendi kendine geliştirme bağımlılığı `equiset-core = { path = ".", features = ["test-helpers"] }` (`[dev-dependencies]`); böylece `cargo test` bu özellikle koşar, normal ve WASM derlemelerinde özellik kapalıdır (Cargo resolver 3, geliştirme bağımlılığı özelliklerini normal derlemeye taşımaz). `scripts/check-core-deps.sh`'e bir denetim eklenir: `cargo tree -p equiset-wasm --target wasm32-unknown-unknown -e features -i equiset-core` çıktısında `test-helpers` geçerse betik düşer. Bu betik CI'da zaten koşuyor.
  `CoreError::AzamiCekimAsildi { cekim: u64, r: u32, k: u32, n: u32 }` (kod aynı). 1c `AllocationResult`'a rapor ve girdi özetini ekleyecek.

Kurallar (tasarım §5.6):
- `new`: `parse_sheet(config.sheet, config.header_row)` → `encode` → `tabakalari_kur(n_t, n_c, seed)` → `Kriter::kur(p_a)`; uyarılar bu sırayla birleşir. Her tabakanın üye dizisi `Tabaka::uyeler` kopyası; çekim üreteci `uretec(seed, Akis::Cekim)`.
- Çekim: tabaka sırasıyla kısmi ileri Fisher–Yates (`i = 0..m_s−1`, `j = i + aralikli(N_s − i)`, takas); dizi bir önceki çekimin sırasından devam eder. İlk `n_t,s` konum Deney, sonraki `n_c,s` Kontrol, kalanlar Atanmadı. d toplamları **konum sırasıyla**.
- Kabul: `a = None` (r = 0) ise ilk çekim kabul; aksi hâlde `M ≤ a`. `best_m` en küçük M (r = 0'da 0.0).
- `step(n)`: kabul gelmişse çekim yapmadan `accepted = true` döner. Toplam çekim `AZAMI_CEKIM`'i aşacaksa ilk aşan çekimden önce `AzamiCekimAsildi`.
- `finish`: kabul yoksa `KabulYok`.

- [ ] **Step 1: Başarısız testleri yaz (`tests/rerand.rs`)**

```rust
#[test]
fn ayni_tohum_ayni_atama_farkli_tohum_farkli() { /* tabakali-600, n_t = n_c = 100, P01: tohum 42 iki kez aynı gruplar/cekim/m (to_bits); tohum 43 farklı gruplar */ }

#[test]
fn tabaka_sayilari_tam() { /* sonuçta her tabakada Deney = n_t,s, Kontrol = n_c,s; toplam Atanmadı = N − m */ }

#[test]
fn herkes_ataniyorsa_atanmadi_yok() { /* n_t + n_c = N */ }

#[test]
fn r_sifirsa_ilk_cekim_kabul() { /* yalnızca Kimlik + tabaka sütunu: step(1) → accepted, draws == 1, uyarılarda OlcutYok */ }

#[test]
fn tabakalama_kapaliyken_atama() { /* tek tabaka kalan senaryo: atama tamamlanır, TabakalamaKapali uyarısı */ }

#[test]
fn eksik_tabaka_degeri_atanir() { /* MeanIndicator, tabaka sütununda eksik olan kişiler "Eksik" tabakasında atanır (ertelenenler 1b) */ }

#[test]
fn kabulden_sonra_step_cekim_yapmaz() { /* kabul sonrası step(10): draws değişmez */ }

#[test]
fn kabul_yoksa_finish_hata() { /* esik_ile(Some(-1.0)), step(5) → finish → KABUL_YOK */ }

#[test]
fn azami_cekim_asilinca_hata() {
    // esik_ile(Some(-1.0)); step(u32::MAX)'i tekrarla → AZAMI_CEKIM_ASILDI { cekim: 1_000_000, r, k, n } ; draws 1_000_000'u aşmaz
    // (release'de hızlı; debug'da küçük bir dosyayla: ornek-kucuk)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]
    #[test]
    fn sonuc_adim_bolunmesinden_bagimsiz(bolmeler in prop::collection::vec(1u32..50, 1..20)) {
        // ornek-kucuk, P05, sabit tohum: tek step(u32::MAX) ile verilen bölmelerle (döngüsel tekrar) aynı gruplar, cekim, m (to_bits)
    }
}
```

Ek test (`tests/rerand.rs` dışında, betikte): `bash scripts/check-core-deps.sh` → "test-helpers WASM derlemesinde kapalı" satırı; geçici olarak `crates/wasm/Cargo.toml`'da `equiset-core`'a `features = ["test-helpers"]` eklenince betik düşer (doğrulandıktan sonra geri alınır).

- [ ] **Step 2: Çalıştır, düştüğünü gör** — `cargo test -p equiset-core --test rerand` → FAIL.
- [ ] **Step 3: `Allocator`'ı, `test-helpers` özelliğini ve betik denetimini yaz.**
- [ ] **Step 4: Geçir** — `cargo test --workspace --locked` → PASS.
- [ ] **Step 5: Commit** — `feat(core): Allocator: kısmi Fisher–Yates, kabul döngüsü, adım adım ilerleme`

---

### Task 6: R doğrulama altyapısı

**Files:**
- Create: `crates/core/examples/dogrulama_girdileri.rs` (R girdilerini yazar)
- Create: `validation/README.md`, `validation/ortak.R`, `validation/kriter.R`, `validation/matematik.R`, `validation/karsilastir.R`
- Create (üretilir, işlenir): `validation/girdiler/*.csv`, `validation/beklenen/kriter.json`, `validation/beklenen/matematik.json`
- Create: `crates/core/tests/dogrulama.rs`
- Create: `.github/workflows/dogrulama.yml`
- Modify: `Cargo.toml` / `crates/core/Cargo.toml` (`sha2`, `serde_json` dev)

**Interfaces:**
- Consumes: `Kriter::kur`, `Kriter::m`, `Grup`, `StrataPlan`/`Tabaka` (girdi CSV'lerinden kurulur), `math::*`.

Tasarım:
- **Girdiler** (`cargo run -p equiset-core --example dogrulama_girdileri` → `validation/girdiler/`): her senaryo için `<ad>-matris.csv` (başlık: sütun adları; N satır, `{:.17e}`), `<ad>-tabaka.csv` (kişi başına tabaka sırası, 0'dan), `<ad>-atama.csv` (kişi başına `T`/`C`/`U`), `<ad>-ozet.csv` (`p_a` değerleri). Atama, örnekte `Allocator` ile sabit tohumdan üretilir ve dosyaya yazılır; R ve Rust testi bu dosyayı okur (yeniden üretmez).
  - `tabakasiz`: `buyuk-1000.xlsx` Yaş, Boy, Kilo, Puan 1–3 sayısal; Cinsiyet, Öğrenim kategorik; tabaka yok; n_t = n_c = 300.
  - `tabakali`: `tabakali-600.xlsx` Yaş, Puan, Gelir sayısal; Cinsiyet, Öğrenim kategorik; İl tabaka; n_t = n_c = 100.
  - `kotu_kosullu`: kodda kurulan 200 kişi, 4 sütun; 4. sütun = 1.+2. sütun + 1e-7 ölçekli gürültü (`rng` ile); tek tabaka.
- **R betikleri** (yalnızca base + stats; `tools::sha256sum`):
  - `ortak.R`: CSV okuma, düz JSON yazma (`{"r_surumu": "...", "ozetler": {"dosya": "sha256", ...}, "degerler": {"anahtar": sayı, ...}}`, sayılar `sprintf("%.17g")`), sözde ters ve ölçekleme (tasarım §5.6 ile aynı: havuz s_k, sabit sütun dışarıda, Ṽ, `svd`, `1e-10` eşiği).
  - `kriter.R`: her senaryo için `r`, `M`, `k_etkin`, her `p_a` için `a = qchisq(p_a, r)`; `tabakasiz`'da ayrıca `mahalanobis()` ile M; 1e-9 senaryolarında boşluk koşulu (sıfır sayılmayan en küçük özdeğer oranı ≥ `1e-7`, sıfır sayılanlar ≤ `1e-13` ya da yapısal sıfır) denetlenip `bosluk_tamam` olarak yazılır.
  - `matematik.R`: ızgara: `pchisq`, `pchisq(lower.tail=FALSE)`, `qchisq`, `pt` (iki yönlü), `pbeta`, `pgamma`, `lgamma`, `dhyper`; df ∈ {1, 2, 5, 13, 40, 200}, x ve p değerleri Görev 1 testleriyle aynı küme ve kuyruklar (`p = 1e-10`, `x = 300`).
  - `karsilastir.R`: depodaki JSON ile yeni üretilen JSON'u karşılaştırır: özetler birebir, değerler göreli `1e-12` (R sürümleri arası son basamak farkına izin); fark varsa çıkış kodu 1.
  - `README.md`: yeniden üretme adımları (örnek → R betikleri) ve "girdi ya da betik değişince JSON'u yeniden üretin" kuralı.
- **Rust testi** (`tests/dogrulama.rs`, R gerektirmez): JSON'daki her `ozetler` girdisinin SHA-256'sını (`sha2`) diskteki dosyayla karşılaştırır (betikler dahil); tutmazsa ileti: `"validation/ altındaki beklenen değerler eski: README.md'deki adımlarla yeniden üretin"`. Ardından CSV'lerden `StrataPlan` + `Kriter` kurar, atama dosyasından `Grup` vektörü okur, `r` birebir, `M`, `k_etkin`, `a`'yı Global Constraints toleransıyla, `kotu_kosullu`'da M'yi `1e-6` ile; `bosluk_tamam` olmayan 1e-9 senaryosu testi düşürür. `matematik.json`'daki her değer `math` işlevleriyle aynı toleransla karşılaştırılır.
- **CI** (`.github/workflows/dogrulama.yml`): tetikleyiciler `push`/`pull_request` (`paths: ['validation/**', 'testdata/**', 'crates/core/src/math.rs', 'crates/core/src/kriter.rs', 'crates/core/src/linalg.rs']`), `push: tags: ['v*']`, `workflow_dispatch`. `r-lib/actions/setup-r@v2` ile `r-version: '4.6.1'`; örneği çalıştırıp girdiler değişmedi mi (`git diff --exit-code validation/girdiler`), R betiklerini geçici dizine yazdırıp `karsilastir.R`, sonra `cargo test -p equiset-core --test dogrulama`. Ana CI'a R eklenmez (`dogrulama.rs` ana CI'da da koşar).

- [ ] **Step 1: Rust testini yaz (önce düşer: dosyalar yok)** — `cargo test -p equiset-core --test dogrulama` → FAIL.
- [ ] **Step 2: Örneği yaz, girdileri üret** — `cargo run -p equiset-core --example dogrulama_girdileri && git status --short validation/girdiler` → üç senaryonun CSV'leri.
- [ ] **Step 3: R betiklerini yaz ve çalıştır** — `Rscript validation/kriter.R && Rscript validation/matematik.R` → iki JSON; `bosluk_tamam` 1e-9 senaryolarında `true`. Değilse senaryoyu değiştir (testi gevşetme).
- [ ] **Step 4: Rust testini geçir** — `cargo test -p equiset-core --test dogrulama` → PASS. Bir değer 1e-9'u aşarsa önce `math`/`kriter`'deki algoritmayı düzelt; toleransı değiştirme. Düzeltilemeyen fark raporda ayrıntıyla (değer, R, fark) bildirilir.
- [ ] **Step 5: Özet denetimini doğrula** — `validation/kriter.R`'a geçici bir boşluk ekle → test "beklenen değerler eski" iletisiyle düşer; geri al.
- [ ] **Step 6: Karşılaştırıcıyı yerelde doğrula** — `Rscript validation/karsilastir.R` → çıkış 0.
- [ ] **Step 7: Commit** — `test(dogrulama): R ile ölçüt ve sayısal işlev doğrulaması, özet denetimi, ayrı CI işi`

---

### Task 7: İstatistiksel testler ve yerel = wasm32

**Files:**
- Create: `crates/core/tests/istatistik.rs`, `crates/core/tests/tekrar_uretim.rs`, `testdata/altin/1b-tekrar.json`
- Modify: `.github/workflows/ci.yml` (iki yeni adım/iş), `tools.env` (`WASMTIME_VERSION`, `WASMTIME_SHA256`), `scripts/ci-yerel.sh` (istatistik `--ignored` adımı, wasm adımı isteğe bağlı: `wasmtime` yoksa atlanır ve bunu yazar)

**Interfaces:**
- Consumes: `Allocator::{new, step, finish, cekim_m}`, `KriterOzeti`, `math::ki_kare_dagilim`, `math::ki_kare_yuzdelik`.

Tasarım:
- **χ² uyumu** (`istatistik.rs`): tabakasız (`buyuk-1000`, Görev 6'daki `tabakasiz` rolleri) ve tabakalı (`tabakali-600`, `tabakali` rolleri), sabit tohum; 2.000 kez `cekim_m()`; KS istatistiği `D = max |F_n − ki_kare_dagilim(M, r)|`; geçme ölçütü `D < 1.628 / sqrt(2000)` (α = 0,01 asimptotik kritik değer; exp gerektirmez).
- **Kabul oranı**: aynı iki senaryo, her p_a için `cekim_m()` ile en az 200 kez `M ≤ a` gelene kadar çekim; `|oran − p_a| ≤ 0.2·p_a`. p_a = 0,05 ve 0,01 normal test; p_a = 0,001 `#[ignore]` ve CI'da ayrı adım: `cargo test -p equiset-core --release --test istatistik -- --ignored`.
- **Tekrar üretim altını** (`tekrar_uretim.rs`): girdiler `include_bytes!` ile (wasm'da dosya sistemi gerekmez); iki senaryo (`tabakali-600` P01 tohum 20261211; `ornek-kucuk` P05 tohum 1). Her biri için kabul edilene kadar çekim; kaydedilen: grupların `"D"/"K"/"A"` dizisi, `cekim`, `m.to_bits()` ve `a.to_bits()` (onaltılık), `r`. Beklenen `testdata/altin/1b-tekrar.json` (`include_str!`). `EQUISET_ALTIN_GUNCELLE=1` iken (yalnızca yerel, wasm dışı) dosyayı yeniden yazar.
- **wasm32-wasip1 CI işi** (`ci.yml`'e yeni iş `wasm-esitlik`): `rustup target add wasm32-wasip1`; wasmtime `tools.env`'deki sürüm ve SHA-256 ile indirilir (binaryen adımıyla aynı düzen, `sha256sum -c`); `CARGO_TARGET_WASM32_WASIP1_RUNNER=wasmtime` ile `cargo test -p equiset-core --target wasm32-wasip1 --test tekrar_uretim`. Aynı test ana işte yerel olarak koşar; ikisi aynı altın dosyayla karşılaştırıldığı için yerel = wasm32 bit düzeyinde sınanmış olur.

- [ ] **Step 1: İstatistik testlerini yaz ve çalıştır** — `cargo test -p equiset-core --release --test istatistik -- --include-ignored` → PASS. Düşerse senaryo ya da kod incelenir; eşikler (D kritik değeri, ±%20, 200 kabul) değiştirilmez.
- [ ] **Step 2: Tekrar üretim testini yaz, altını üret** — `EQUISET_ALTIN_GUNCELLE=1 cargo test -p equiset-core --test tekrar_uretim` → dosya yazılır; ardından ortam değişkeni olmadan PASS.
- [ ] **Step 3: wasm'da yerel çalıştır** — wasmtime kuruluysa `CARGO_TARGET_WASM32_WASIP1_RUNNER=wasmtime cargo test -p equiset-core --target wasm32-wasip1 --test tekrar_uretim` → PASS. Kurulu değilse raporda belirt (CI doğrular). calamine ya da başka bir bağımlılık wasm32-wasip1'de derlenmiyorsa BLOCKED bildir.
- [ ] **Step 4: CI tanımlarını ekle**; `tools.env` sürüm ve özetini, indirilen arşivden `shasum -a 256` ile hesapla ve raporla.
- [ ] **Step 5: Commit** — `test(core): χ² uyumu, kabul oranı, yerel = wasm32 tekrar üretim; CI işleri`

---

### Task 8: Kapanış: belgeler ve tam yerel CI

**Files:**
- Modify: `docs/superpowers/specs/2026-12-10-faz1-cekirdek-design.md`, `docs/faz1a-ertelenenler.md`, `README.md` (doğrulama bölümü bağlantısı)

- [ ] **Step 1: Tasarım belgesi** — her biri "(1b planında karara bağlandı)" notuyla: §5.1-6 nalgebra yerine Jacobi (Görev 2'nin algoritması, durdurma ölçütü); §5.6 `k_etkin`, `sabit_sutunlar`, `RANK_DUSUK` (r < k_etkin, bit eşitliğiyle `k_etkin`), `DEGISKEN_SAYISI_COK_FAZLA` (K ≤ 200), `MATRIS_COK_BUYUK` (10 milyon hücre); §5.5 eşitlik önceliğinin tanımı (permütasyon konumu, birleşik tabakaya en önce gelen öncelik), birleşik tabakanın yeri, `"Tüm katılımcılar"`; §5.6 API: `AllocationResult` 1b alanları, `test-helpers` özelliği ve CI denetimi; §5.9'a üç yeni kod; §6.4 düz JSON biçimi ve `karsilastir.R` toleransı (R sürümleri arası 1e-12); §6.3 KS ölçütünün kritik değer biçimi.
- [ ] **Step 2: Ertelenenler** — "1b'de yapılacaklar" tablosundaki yapılan maddeler (eksik tabaka, `allow(dead_code)`, İl dağılımı, K×N sınırı, r < K uyarısı) "1b'de yapıldı (commit)" notuyla işaretlenir.
- [ ] **Step 3: Tam yerel CI** — `pnpm ci:yerel` → yerel Firefox dışındaki bütün adımlar geçer (Firefox'un yerel ortam sorunu bilinmektedir).
- [ ] **Step 4: Commit** — `docs: Faz 1b kararları tasarıma işlendi, ertelenenler güncellendi`

---

## Kontrol listesi eşlemesi (proje sahibi, 10 Aralık 2026)

| Madde | Görev |
| --- | --- |
| Karar 1: tabakalı d ve V, M = dᵀV⁺d, ölçeklenmiş V'de eşik, sabit sütunlar dışarıda, K/r/dışarıda kalanlar sonuçta, r < K uyarısı (bit eşitliğiyle `k_etkin`) | 4 (`KriterOzeti`, `RankDusuk`) |
| K ≤ 200 sınırı, ayrı hata kodu, birleştirme önerisi | 4 (`DegiskenSayisiCokFazla`) |
| Test yardımcıları `test-helpers` özelliğinin arkasında; WASM derlemesinde kapalı olduğu CI'da denetlenir | 5 |
| Jacobi özdeğer çözücüsü (dört işlem + karekök) | 2 |
| Karar 2, `EsitlikBozma` akışı, `StrataPlan` | 3 |
| libm üzerinde lgamma, eksik gamma/beta, χ² yüzdeliği (ikiye bölmeyle korunan Newton), t ve ki-kare dağılımı, hipergeometrik; statrs yalnızca dev | 1 |
| Tolerans: göreli 1e-9; p < 1e-12'de ikisi de 1e-12 altında yeterli | Global Constraints, 6 |
| Allocator new → step → finish; iptal = nesneyi bırakmak; yeniden çalıştırma aynı sonuç; bölmeden bağımsızlık özellik testi | 5 |
| R betikleri (base + stats), JSON'da betik ve girdi SHA-256'ları ve R sürümü, Rust testi özetleri denetler | 6 |
| Ayrı CI işi: validation/ ya da testdata/ değişince, sürüm etiketinde, elle | 6 |
| p_a = 1'de χ²(r) uyumu; kabul oranı ±%20, en az 200 kabul, tabakalı ve tabakasız | 7 |
| Taşma ve küçük tabaka senaryoları, N = 4 örneği; ertelenenler 1b maddeleri | 3, 4, 5, 8 |
| wasm32-wasip1 + wasmtime CI; atama, a ve M'nin f64 bitleri yerelle aynı | 7 |
| `StrataPlan` 1c'den önce bir kez gözden geçirilir | Uygulama bitince proje sahibine özet sunulur (plan dışı kapı) |
