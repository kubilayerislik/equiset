# Faz 2b-1: çekirdek ve bağlama eklemeleri — uygulama planı

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 2b-2'nin beş ekranlı arayüzünün ihtiyaç duyduğu bütün çekirdek ve WASM yeteneklerini (sonlu değer güvencesi, yapılandırma denetimleri, canlı kişi sayısı, girdi özeti, ayar şablonu okuma/yazma/eşleştirme, kullanıcıya ulaşacak uyarıların düzeltilmesi, "Başlangıç sayısı" terimi) kurmak.

**Architecture:** Hesap ve kurallar `crates/core`'da saf Rust olarak yazılır ve yerel testlerle sınanır; `crates/wasm` yalnızca ince bağlamadır (JSON metni ya da tsify `Ts<T>` döndürür, hata `{ kod, ayrinti }`). Sınırı geçen yeni tiplerin TS karşılıkları ts-rs ile `web/src/tipler/cekirdek/`'e üretilir. Worker protokolü ve ekranlar 2b-2'nin işidir; bu planda web tarafında yalnızca derlemenin kırılmaması için gereken tip uyarlamaları yapılır.

**Tech Stack:** Rust (edition workspace), serde/serde_json, calamine, rust_xlsxwriter 0.105.0, sha2, ts-rs 12.0.1 (`--features ts`), wasm-bindgen 0.2.130, tsify 0.5.8; web: TypeScript 7.0.2, `node --test`.

**Spec:** `docs/superpowers/specs/2026-12-11-faz2-arayuz-design.md` (§6, §9, §9.4, §5.3 sınırları, §5.5 hüküm ve tabaka metinleri için gereken veriler). Faz 1 kuralları için `docs/superpowers/specs/2026-12-10-faz1-cekirdek-design.md`.

## Global Constraints

- Çekirdek saf Rust; WASM bağlamaları yalnızca `crates/wasm`'da. Ağ isteği yok.
- Aynı girdi + aynı tohum + aynı sürüm = bit düzeyinde aynı sonuç. Yeni kod saat okumaz, rastgelelik eklemez, paralellik eklemez.
- Panic yerine tipli hata (`CoreError`); her hata kodu Türkçe metne eşlenebilir.
- Testler yalnızca sentetik veriyle (`testdata/` ya da bellekte kurulan sayfalar). Gerçek katılımcı verisi depoya girmez.
- Sınırı geçen her tip ts-rs ile üretilir; elle TS tipi yazılmaz. 64 bitlik alanlar `#[ts(type = ...)]` ile açıkça işaretlenir (bkz. `crates/core/tests/ts_tipleri.rs` `bigint_yok`). Üretim: `pnpm tipler`; CI `git diff --exit-code` ile denetler.
- Yapılandırma ve şablon tiplerinde `#[serde(deny_unknown_fields)]`.
- Altın dosyalar değişirse (bayt ya da anlamsal) bilinçli yenilenir (`EQUISET_ALTIN_GUNCELLE=1`, anlamsal değişiklikte ayrıca `EQUISET_ALTIN_ANLAMSAL=1`) ve commit mesajında hangi altının neden değiştiği yazılır.
- Bağımlılık eklenmez (sha2, serde_json, calamine zaten var).
- Yeni hata kodları: `SABLON_SURUMU_YENI`, `SABLON_OKUNAMADI`, `PARAMETRELER_OKUNAMADI`, `BICIM_SURUMU_YENI`. Yeni uyarı kodları: `HATALI_BASLIK`, `SONLU_OLMAYAN_ISTATISTIK` (iç uyarı).
- **Sonlu değer kuralı (proje sahibi):** atama için kritik değerler (M, a, kriter özeti, atama, yazılan sonuç dosyası) sonlu değilse `IC_HATA`. Betimleyici istatistikler (SMD, t, df, p, ortalama, SS, oran) beklenmedik NaN/±∞ ise `None` ("—") olur ve Uyarılar'a `SONLU_OLMAYAN_ISTATISTIK` girer; **hata ayıklama derlemesinde (`debug_assertions`: testler ve CI'ın varsayılan koşusu) aynı durum `IC_HATA` verir**; sürüm derlemesindeki testler de bu uyarının hiçbir senaryoda oluşmadığını denetler.
- **Parametreler okuyucusu ortaktır:** sonuç xlsx'inin Parametreler sayfasındaki makine JSON'unu okuyan tek işlev (`parametreler_oku`) hem şablon içe aktarmada hem Faz 4'te kullanılır.
- **"Başlangıç sayısı" yalnızca Türkçe "Ayar" etiketidir:** ASCII anahtarlar (`tohum`) ve JSON alan adları (`seed`) değişmez. Altın yenilemede anlamsal fark yalnızca bu etiket hücrelerinde olmalı; başka bir fark çıkarsa iş durur ve proje sahibine bildirilir.
- `SABLON_SURUMU = 1`.
- `created_at_unix_ms` geçerli aralığı (rust_xlsxwriter `ExcelDateTime::from_timestamp` saniye aralığı `[-2_209_075_200, 253_402_300_800)` ile aynı): `[-2_209_075_200_000, 253_402_300_800_000)` ms.
- Parametreler sayfasında `tohum` satırının Türkçe adı: **"Başlangıç sayısı"** (anahtar `tohum` ve makine JSON'u değişmez).
- Kılavuzda ilk geçiş: **"Başlangıç sayısı (tohum, İngilizcede seed)"**; geri kalanında "tohum" → "başlangıç sayısı".
- Grup başına en az 2 kişi (`GRUP_COK_KUCUK`); değişmez.

## Review Focus

1. **Elle düzenlenmiş ya da BOM'lu şablon JSON'u** (UTF-8 BOM, CRLF, fazladan alan, eksik alan, yinelenen başlık): panic değil, `SABLON_OKUNAMADI`; BOM ve CRLF kabul edilir. → Görev 3 testleri.
2. **Equiset olmayan ya da parçaları eksik bir xlsx'in şablon olarak seçilmesi** (Parametreler sayfası yok; `yapilandirma_json_2` eksik; JSON bozuk; daha yeni `bicim_surumu`): sırasıyla `SABLON_OKUNAMADI` / `SABLON_SURUMU_YENI`. → Görev 3 testleri.
3. **Şablon başlıklarında boşluk ve Türkçe büyük/küçük harf farkı** (`" Yaş "` ↔ `"Yaş"` eşleşir; `"İl"` ↔ `"il"` eşleşmez): kırpılmış birebir karşılaştırma. → Görev 4 testleri.
4. **Ondalık ayırıcısı hâlâ belirsiz bir sütun açıkken canlı sayım**: yanlış bir sayı değil, `encode`'un vereceği hatanın aynısı (`ONDALIK_AYIRICI_BELIRSIZ`). → Görev 2 testleri.
5. **Şablondaki birleştirmenin yeni dosyada olmayan düzeyleri**: bulunamayanlar listelenir, bulunanlar uygulanır, `from`'u boşalan birleştirme düşer; birleştirme doğrulaması (`birlestirmeleri_dogrula`) sonuçta yine geçer. → Görev 4 testleri.

---

## Dosya yapısı

- Create `crates/core/src/sonlu.rs` — sonlu olmayan `f64`'ü yakalayan serde denetçisi.
- Create `crates/core/src/kalan.rs` — canlı kişi sayısı.
- Create `crates/core/src/sablon/mod.rs`, `sablon/oku.rs`, `sablon/eslestir.rs` — şablon tipi, okuma/yazma, eşleştirme.
- Modify `crates/core/src/encode/matrix.rs` — ham sütunların ve kişi ayrımının ortak yardımcıya çıkarılması.
- Modify `crates/core/src/rerand.rs`, `config.rs`, `error.rs`, `uyari.rs`, `io/parse.rs`, `io/sonuc.rs`, `schema/suggest.rs`, `lib.rs`.
- Modify `crates/wasm/src/lib.rs`, `ic.rs`, `types.rs`; test `crates/wasm/tests/baglama.rs`.
- Modify `crates/core/tests/ts_tipleri.rs`; üretilen `web/src/tipler/cekirdek/*`.
- Modify `web/src/protocol.ts`, `worker.ts`, `wasm-istemci-cekirdek.ts` ve testleri (yalnızca `enIyiM: number | null`).
- Modify `docs/kilavuz.md`, `docs/faz1a-ertelenenler.md`, `docs/faz1-performans.md`.

---

### Görev 1: Sonlu değer kuralı, `best_m` ve yapılandırma aralığı

**Files:**
- Create: `crates/core/src/sonlu.rs`
- Modify: `crates/core/src/lib.rs`, `crates/core/src/uyari.rs`, `crates/core/src/balance.rs` (rapor sonrası temizlik), `crates/core/src/rerand.rs:25-30,183,205` (`Progress`, `finish`), `crates/core/src/config.rs` (`dogrula`), `crates/core/src/io/sonuc.rs` (`sonuc_yaz` başı), `crates/wasm/src/types.rs` (`IlerlemeView`), `crates/wasm/src/ic.rs` (`json`)
- Modify: `web/src/protocol.ts:15`, `web/src/wasm-istemci-cekirdek.ts:44`, `web/src/worker.ts:36`, ilgili `*.test.ts`
- Test: `crates/core/tests/sonlu.rs`; `config.rs`, `balance.rs`, `rerand.rs` birim testleri

**Interfaces:**
- Produces: `pub fn sonlu_denetle<T: serde::Serialize + ?Sized>(t: &T) -> Result<(), String>` (`equiset_core::sonlu_denetle`) — bütün bileşikleri dolaşan, çıktı üretmeyen bir `serde::Serializer`; sonlu olmayan ilk `f64/f32`'de yolu (`"satirlar[3].smd"`) içeren `Err`.
- Produces: `Uyari::SonluOlmayanIstatistik { degisken: String, alan: String }` → kod `SONLU_OLMAYAN_ISTATISTIK`; `alan` ∈ `"smd"`, `"p"`, `"istatistik"`, `"df"`, `"ortalama"`, `"ss"`, `"oran"`.
- Produces (`balance.rs`): `pub(crate) fn betimleyicileri_temizle(rapor: &mut BalanceReport, uyarilar: &mut Vec<Uyari>) -> Result<(), CoreError>` = `temizle_ic(rapor, uyarilar, cfg!(debug_assertions))`; `fn temizle_ic(.., kati: bool)`: `RaporSatiri.smd`, `Ozet` alanları ve `TestSonucu` alanlarında sonlu olmayan `Some(x)` → `kati` ise `Err(CoreError::IcHata(yol))`, değilse `None` + satır ve alan başına bir `SonluOlmayanIstatistik` uyarısı.
- Produces: `Allocator::finish` sırası: `denge_raporu` → `betimleyicileri_temizle` → kritik denetim (`sonlu_denetle` ile `kriter`, `atama`, `rapor.genel`); hata → `IcHata`. `sonuc_yaz` başında `sonlu_denetle(result)` → `IcHata` (yazılan dosya kritiktir).
- Produces: `Progress.best_m: Option<f64>` — çekim yapılmadıysa `None`; `IlerlemeView.en_iyi_m: Option<f64>` (TS `enIyiM: number | null`).
- Produces: `pub const CREATED_AT_ARALIGI: std::ops::Range<i64> = -2_209_075_200_000..253_402_300_800_000;` (`config.rs`).
- `crates/wasm/src/ic.rs::json`: serileştirmeden önce `sonlu_denetle`; hata → `IC_HATA` (son savunma hattı).

- [ ] **Step 1: Failing tests yaz**

`crates/core/tests/sonlu.rs`:
```rust
#[test] fn nan_yakalanir()      // struct { a: f64 } a = NAN → Err, metin "a" içerir
#[test] fn sonsuz_yakalanir()   // Vec<Option<f64>> [Some(1.0), Some(INFINITY)] → Err, metin "[1]" içerir
#[test] fn none_gecer()         // None ve sonlu değerler → Ok
#[test] fn ic_ice_enum_ve_map() // enum varyantı içinde ve BTreeMap değerinde NAN → Err
#[test] fn senaryolar_sonlu()   // testdata/altin senaryolarının (crates/core/tests/senaryolar/mod.rs) her biri:
                                // Allocator::new → step döngüsü → finish; r.rapor, r.kriter, r.atama, r.uyarilar,
                                // analyze_sheet şeması ve her Progress için sonlu_denetle == Ok;
                                // r.uyarilar'da SONLU_OLMAYAN_ISTATISTIK yok (sürüm derlemesinde de koşar)
```
`balance.rs` birim testleri:
```rust
#[test] fn kati_modda_ic_hata()     // smd = Some(NAN) olan rapor, temizle_ic(.., true) → Err, kod "IC_HATA"
#[test] fn gevsek_modda_none_uyari() // temizle_ic(.., false): smd → None, p = Some(INFINITY) → None,
                                     // uyarılar [SonluOlmayanIstatistik{degisken, alan:"smd"}, {.., alan:"p"}]; sonlu değerler değişmez
```
`config.rs`: `created_at_alt_sinir_gecerli` (`-2_209_075_200_000` → Ok), `created_at_ust_sinir_disarida` (`253_402_300_800_000` → `GECERSIZ_YAPILANDIRMA`), `created_at_cok_kucuk` (`-2_209_075_200_001` → Err).
`rerand.rs`: `cekimsiz_best_m_yok` (`step(0)` → `best_m == None`).

- [ ] **Step 2: Çalıştır, kırıldığını gör** — `cargo test -p equiset-core --locked` → yeni testler derlenmez/FAIL.

- [ ] **Step 3: Uygula** (`dogrula`: `!CREATED_AT_ARALIGI.contains(&self.created_at_unix_ms)` → `GecersizYapilandirma("Oluşturulma zamanı geçerli aralıkta değil (1900–9999)")`; web'de `enIyiM: number | null`).

- [ ] **Step 4: Çalıştır, geçtiğini gör** — `cargo test -p equiset-core -p equiset-wasm --locked` PASS; `cargo test -p equiset-core --release --locked --test sonlu` PASS; `pnpm tipler`; `pnpm test:unit` PASS; `pnpm --filter @equiset/web exec tsc --noEmit` hatasız. Altınlar değişmemeli.

- [ ] **Step 5: Commit** — `feat(core): sonlu değer kuralı (kritik → IC_HATA, betimleyici → "—" + uyarı), best_m Option, created_at aralığı`

---

### Görev 2: Ortak ham sütun yardımcısı ve canlı kişi sayısı

**Files:**
- Modify: `crates/core/src/encode/matrix.rs:125-235`
- Create: `crates/core/src/kalan.rs`
- Modify: `crates/core/src/lib.rs`, `crates/core/tests/istatistik.rs` (yalnızca `#[ignore]` ölçüm), `docs/faz1-performans.md`
- Test: `crates/core/tests/kalan.rs`

**Interfaces:**
- Produces (`encode` içinde, crate içi): `pub(crate) fn ham_sutunlar(sheet: &ParsedSheet, columns: &[ColumnSpec]) -> Result<HamSutunlar, CoreError>` — `encode`'un bugünkü 4. adımı ve "Ham sütunlar" bloğu (ondalık ayırıcı denetimi, `interpret_with`, `SAYI_OLMAYAN_DEGER` uyarıları) aynen; `HamSutunlar { raws: Vec<RawColumn>, denge: Vec<usize>, uyarilar: Vec<Uyari> }`. `pub(crate) fn kisileri_ayir(raws: &[RawColumn], n_rows: usize, missing: MissingMethod) -> (Vec<usize>, Vec<usize>)` (kişiler, dışarıdakiler). `encode` bu ikisini çağırır; davranışı bayt düzeyinde değişmez.
- Produces: `#[derive(Serialize, Deserialize, ts)] pub struct KalanKisi { pub kalan: u32, pub eksik_nedeniyle: u32 }` ve `pub fn kalan_kisi(sheet: &ParsedSheet, columns: &[ColumnSpec], missing: MissingMethod) -> Result<KalanKisi, CoreError>`.
  - Yalnızca rolü `Numeric | Categorical | Stratum` olan sütunlar sayılır (arayüzde "kapalı" bilgi = `Unused`).
  - `MeanIndicator`'da `kalan = n_rows`, `eksik_nedeniyle = 0`.
  - Sütun sayısı/başlık uyuşmazlığı ve `BirdenFazlaKimlik` denetimleri `encode` ile aynı sırada ve aynı hatayla.

- [ ] **Step 1: Failing tests yaz** (`crates/core/tests/kalan.rs`)
```rust
#[test] fn ortalama_yonteminde_herkes()      // eksik-veri senaryosu, MeanIndicator → kalan == n_rows, eksik_nedeniyle == 0
#[test] fn disarida_encode_ile_ayni()        // testdata/altin senaryolarının her biri ExcludeRows ile:
                                              // kalan_kisi(..).kalan == encode(..).0 kişi sayısı ve eksik_nedeniyle == EKSIK_NEDENIYLE_DISARIDA.sayi (yoksa 0)
#[test] fn kapali_sutun_sayilmaz()           // eksiği olan tek sütun Unused yapılınca kalan == n_rows
#[test] fn rol_yorumu_degistirir()           // "bilinmiyor" içeren sütun: Numeric → o satır eksik; Categorical → eksik değil
#[test] fn belirsiz_ayirici_hatasi()         // Review Focus 4: belirsiz "12.500" sütunu Otomatik + Numeric → Err(OndalikAyiriciBelirsiz), kod "ONDALIK_AYIRICI_BELIRSIZ"
#[test] fn secilen_ayirici_ile_sayar()       // aynı sütun Nokta seçilince Ok
```
Ayrıca mevcut `encode` ve altın testleri değişmeden geçmeli (yeniden düzenlemenin kanıtı).

- [ ] **Step 2: Çalıştır, kırıldığını gör** — `cargo test -p equiset-core --locked --test kalan` FAIL.

- [ ] **Step 3: Uygula** — önce `encode`'dan yardımcıları çıkar, `cargo test -p equiset-core --locked` ile altınların aynı kaldığını gör; sonra `kalan_kisi`'yi yardımcılarla yaz.

- [ ] **Step 4: Ölçüm** — `crates/core/tests/istatistik.rs`'e `#[ignore] fn kalan_kisi_suresi()`: bellekte 20.000 × 100 sayısal `ParsedSheet` (her sütunda ~%1 eksik), `ExcludeRows`, 100 sütun açık; süreyi yazdır, `assert!(sure < Duration::from_millis(250))` (CI makinesi payı; hedef ≤ 50 ms). Ölçülen değeri `docs/faz1-performans.md`'ye "kalan_kisi" satırı olarak ekle. Çalıştır: `cargo test -p equiset-core --release --test istatistik --locked -- --ignored kalan_kisi_suresi`.

- [ ] **Step 5: Çalıştır** — `cargo test -p equiset-core --locked` PASS.

- [ ] **Step 6: Commit** — `feat(core): kalan_kisi — encode ile aynı kuralla canlı kişi sayısı`

---

### Görev 3: Ortak Parametreler okuyucusu ve ayar şablonu

**Files:**
- Create: `crates/core/src/io/parametreler.rs` (ortak Parametreler okuyucusu), `crates/core/src/sablon/mod.rs`, `crates/core/src/sablon/oku.rs`
- Create: `testdata/surumler/v0.1.0-ornek-kucuk-sonuc.xlsx` ve `testdata/surumler/README.md`
- Modify: `crates/core/src/error.rs`, `crates/core/src/lib.rs`, `crates/core/src/io/mod.rs`, `crates/core/src/io/sonuc.rs` (`YapilandirmaJson` alan adları ve sırası değişmez; gerekirse türlere `Deserialize` eklenir)
- Test: `crates/core/tests/parametreler.rs`, `crates/core/tests/sablon.rs`

**Interfaces:**
- Produces (ortak okuyucu, `io/parametreler.rs`; Faz 4 de kullanır):
```rust
/// Parametreler sayfasındaki makine JSON'u; `sonuc.rs` `YapilandirmaJson`'un sahipli aynası (aynı alan adları ve sırası).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct SonucParametreleri {
    pub bicim_surumu: u32,
    pub config: AllocationConfig,
    pub kriter: KriterOzeti,
    pub atama: Allocation,
    pub plan: StrataPlan,
    pub girdi_sha256: String,
    pub veri_ozetleri: VeriOzetleri,
    pub atama_sutunlari: AtamaSutunlari,
    pub atama_basliklari: Vec<String>,
    pub degiskenler: Vec<VariableEncoding>,
    pub uyarilar: Vec<Uyari>,
}
pub fn parametreler_oku(xlsx: &[u8]) -> Result<SonucParametreleri, CoreError>
```
  - `Parametreler` sayfasında A sütunu `yapilandirma_json_1`, `_2`, … olan satırların C sütunu sırayla, arasına bir şey eklenmeden birleştirilir (`json_parcala`'nın tersi); numaralar 1'den kesintisiz olmalı.
  - Sürüm önce `serde_json::Value` ile okunur: `bicim_surumu > BICIM_SURUMU` → `CoreError::BicimSurumuYeni { surum, desteklenen }` (kod `BICIM_SURUMU_YENI`). Dosya açılamıyor / sayfa yok / parça yok / kesintili / JSON bozuk → `CoreError::ParametrelerOkunamadi(String)` (kod `PARAMETRELER_OKUNAMADI`).
  - `Deserialize` taşımayan türlere (`Allocation`, `AtamaSutunlari` vb.) türetme eklenir; serileştirme biçimi değişmez (altınlar aynı kalmalı).
- Produces (şablon):
```rust
pub const SABLON_SURUMU: u32 = 1;
#[serde(deny_unknown_fields)] pub struct Sablon {
    pub sablon_surumu: u32,
    pub sutunlar: Vec<SablonSutunu>,
    pub p_a: AcceptanceProb,
    pub eksik: MissingMethod,
    pub grup_etiketleri: (String, String),
}
#[serde(deny_unknown_fields)] pub struct SablonSutunu {
    pub baslik: String,
    pub rol: Role,
    pub birlestirmeler: Vec<LevelMerge>,
    pub ondalik_ayirici: OndalikAyirici,
}
impl Sablon { pub fn yapilandirmadan(c: &AllocationConfig) -> Sablon }
pub fn sablon_oku(bytes: &[u8]) -> Result<Sablon, CoreError>
pub fn sablon_yaz(s: &Sablon) -> Result<String, CoreError>
```
- `CoreError::SablonSurumuYeni { surum: u32, desteklenen: u32 }` → kod `SABLON_SURUMU_YENI`; `CoreError::SablonOkunamadi(String)` → kod `SABLON_OKUNAMADI`.
- `yapilandirmadan`: bütün sütunlar (Unused dahil) dosya sırasıyla, `baslik = header`; tohum, zaman, `n_t`/`n_c`, `input_name`, `sheet`, `header_row`, `index` alınmaz.
- `sablon_oku`:
  - Baytlar `PK\x03\x04` ile başlıyorsa xlsx: `parametreler_oku` çağrılır ve `Sablon::yapilandirmadan(&p.config)` döner. Hata eşlemesi: `BicimSurumuYeni` → `SablonSurumuYeni { surum, desteklenen }`; `ParametrelerOkunamadi(m)` → `SablonOkunamadi(m)`.
  - Değilse UTF-8 JSON (baştaki BOM atılır): önce `serde_json::Value` olarak `sablon_surumu` okunur; `> SABLON_SURUMU` → `SablonSurumuYeni`; sonra katı (`deny_unknown_fields`) çözüm; hata → `SablonOkunamadi(serde iletisi)`.
  - Doğrulama: kırpılmış başlıklar benzersiz; her sütunun birleştirmeleri `birlestirmeleri_dogrula`'dan geçer; grup etiketleri `AllocationConfig::dogrula`'nın etiket kurallarından geçer (aynı iletiler). Hata → `SablonOkunamadi`.
- `sablon_yaz`: `serde_json::to_string_pretty`, sonda `\n`.

- [ ] **Step 0: v0.1.0 fikstürü** — `git worktree add <scratchpad>/v010 v0.1.0`; o ağaçta `ornek_kucuk` senaryosunun (`crates/core/tests/senaryolar/mod.rs`) yapılandırmasıyla sonuç xlsx'ini dosyaya yazan geçici bir test çalıştır, baytları `testdata/surumler/v0.1.0-ornek-kucuk-sonuc.xlsx` olarak kopyala, worktree'yi kaldır. Dosyanın SHA-256'sı `git show v0.1.0:testdata/altin/1c-ornek_kucuk.json` içindeki `xlsx_sha256` ile **aynı olmalı** (`9419eb0e4e939e3c7b29256b408e2dc2d5ab59f8befd5acd54b45cc8d3f426ff`); değilse dur ve BLOCKED bildir. `testdata/surumler/README.md`: kaynak sürüm, üretim yolu, bu eşitlik, verinin sentetik olduğu.

- [ ] **Step 1a: Failing tests yaz** (`crates/core/tests/parametreler.rs`)
```rust
#[test] fn sonuc_gidis_donus()   // her altın senaryo: parametreler_oku(sonuc_yaz(r)) → config, kriter, atama, plan, girdi_sha256, veri_ozetleri r ile aynı
#[test] fn v010_dosyasi_okunur() // testdata/surumler/v0.1.0-ornek-kucuk-sonuc.xlsx → Ok, bicim_surumu == 1, config senaryodakiyle aynı
#[test] fn cok_parcali()         // makine JSON'u > 30.000 UTF-16 birim olan bir sonuç (çok sütunlu sentetik sayfa) → Ok
#[test] fn sayfa_yok()           // testdata/ornek-kucuk.xlsx → kod "PARAMETRELER_OKUNAMADI"
#[test] fn eksik_parca()         // yapilandirma_json_1 ve _3 olan, _2 olmayan sentetik kitap (rust_xlsxwriter) → "PARAMETRELER_OKUNAMADI"
#[test] fn yeni_bicim_surumu()   // bicim_surumu 2 olan sentetik kitap → BicimSurumuYeni { surum: 2, desteklenen: 1 }
```

- [ ] **Step 1b: Failing tests yaz** (`crates/core/tests/sablon.rs`)

```rust
#[test] fn json_gidis_donus()            // sablon_oku(sablon_yaz(s).as_bytes()) == s
#[test] fn bom_ve_crlf_kabul()           // "\u{FEFF}" + CRLF'li JSON → Ok (Review Focus 1)
#[test] fn bilinmeyen_alan_reddedilir()  // "fazla": 1 → kod "SABLON_OKUNAMADI"
#[test] fn eksik_alan_reddedilir()       // p_a yok → "SABLON_OKUNAMADI"
#[test] fn yinelenen_baslik_reddedilir() // "Yaş" ve " Yaş " → "SABLON_OKUNAMADI"
#[test] fn yeni_surum_reddedilir()       // sablon_surumu: 2 → SablonSurumuYeni { surum: 2, desteklenen: 1 }
#[test] fn bozuk_json()                  // "{" → "SABLON_OKUNAMADI"
#[test] fn atanmadi_etiketi_reddedilir() // grup_etiketleri ("Atanmadı","Kontrol") → "SABLON_OKUNAMADI"
#[test] fn v010_sonucu_sablon_olur()     // proje sahibinin istediği test: testdata/surumler/v0.1.0-ornek-kucuk-sonuc.xlsx → sablon_oku Ok
                                          // ve Sablon::yapilandirmadan(&senaryo config) ile eşit (eşleşme Görev 4'te)
#[test] fn sonuc_xlsx_ten_okunur()       // testdata/altin senaryosu sonuc_yaz çıktısı → Sablon::yapilandirmadan(&config) ile eşit;
                                          // tohum/zaman/n_t/n_c sablon_yaz çıktısında geçmez ("seed", "created_at", "n_t" alt dizgileri yok)
#[test] fn parametreler_yok()            // testdata/ornek-kucuk.xlsx → "SABLON_OKUNAMADI" (Review Focus 2; eşleme kanıtı)
#[test] fn yeni_bicim_surumu()           // bicim_surumu: 2 içeren sentetik kitap → "SABLON_SURUMU_YENI"
```

- [ ] **Step 2: Çalıştır, kırıldığını gör** — `cargo test -p equiset-core --locked --test parametreler --test sablon` FAIL.

- [ ] **Step 3: Uygula** (`CoreError::ayrinti` yeni varyantlar için: `"sürüm: {surum}, desteklenen: {desteklenen}"` ve iletinin kendisi).

- [ ] **Step 4: Çalıştır, geçtiğini gör** — `cargo test -p equiset-core --locked` PASS.

- [ ] **Step 5: Commit** — `feat(core): ortak Parametreler okuyucusu ve ayar şablonu (JSON ve sonuç xlsx; v0.1.0 fikstürü)`

---

### Görev 4: Şablon eşleştirmesi

**Files:**
- Create: `crates/core/src/sablon/eslestir.rs`
- Modify: `crates/core/src/sablon/mod.rs`, `crates/core/src/lib.rs`
- Test: `crates/core/tests/sablon_eslestir.rs`

**Interfaces:**
- Consumes: `Sablon` (Görev 3), `SheetSchema`/`ColumnSchema`/`OndalikCikarim` (mevcut).
- Produces:
```rust
pub enum EslesmeDurumu { Eslesen, GozdenGecir, Yeni }          // serde snake_case
pub struct EslesenSutun {
    pub index: u32, pub baslik: String, pub durum: EslesmeDurumu,
    pub rol: Role, pub birlestirmeler: Vec<LevelMerge>, pub ondalik_ayirici: OndalikAyirici,
}
pub struct BulunamayanDuzey { pub sutun: String, pub duzeyler: Vec<String> }
pub struct SablonEslesmesi {
    pub sutunlar: Vec<EslesenSutun>,              // dosyanın sütun sırasıyla, her dosya sütunu bir kez
    pub dosyada_olmayan: Vec<String>,             // şablon sırasıyla
    pub bulunamayan_duzeyler: Vec<BulunamayanDuzey>,
    pub p_a: AcceptanceProb, pub eksik: MissingMethod, pub grup_etiketleri: (String, String),
}
pub fn sablon_eslestir(s: &Sablon, sema: &SheetSchema) -> SablonEslesmesi
```
Kurallar (spec §6.3):
- Eşleşme: `sablon.baslik.trim() == sema.headers[i].trim()`, birebir (harf dönüşümü yok).
- Eşleşen sütun: rol, birleştirmeler, ayırıcı şablondan → `Eslesen`; ama şablon rolü `Numeric` ve `ColumnSchema.suggested != Numeric` ise `GozdenGecir` (rol yine şablondan).
- Yeni sütun (şablonda yok): `rol = suggested`, `birlestirmeler = rare_merge` varsa `[rare_merge]` yoksa boş, `ondalik_ayirici = Otomatik`, `durum = Yeni`.
- Birleştirmeler: `ColumnSchema.levels` boş değilse her `from` düzeyi düzey adlarında aranır; bulunamayanlar `bulunamayan_duzeyler`'e (sütun başına bir kayıt, şablon sırasıyla), bulunanlar korunur; `from`'u boşalan birleştirme düşer. `levels` boşsa (sayısal önerilen sütun) birleştirmeler olduğu gibi kalır, rapor edilmez.
- Ondalık ayırıcı: şablondaki tercih yalnızca `ColumnSchema.ondalik` `Belirsiz` ise uygulanır; diğer durumlarda `Otomatik`.
- p_a, eksik, grup etiketleri şablondan kopyalanır.

- [ ] **Step 1: Failing tests yaz**
```rust
#[test] fn uc_grup()                     // şablon: Kimlik, Yaş, Bölüm; dosya: Kimlik, Yaş, Şube → Kimlik/Yaş Eslesen, Şube Yeni, dosyada_olmayan == ["Bölüm"]
#[test] fn bosluk_kirpilir()             // " Yaş " ↔ "Yaş" eşleşir (Review Focus 3)
#[test] fn turkce_harf_duyarli()         // "İl" ↔ "il" eşleşmez: "il" Yeni, "İl" dosyada_olmayan
#[test] fn sayisal_artik_sayisal_degil() // şablonda Yaş Numeric, dosyada önerisi Categorical → GozdenGecir, rol Numeric
#[test] fn yeni_sutun_oneriyle()         // rare_merge olan yeni kategorik → birlestirmeler == [rare_merge], durum Yeni
#[test] fn bulunamayan_duzey()           // birleştirme from ["Doktora","Yüksek lisans"], dosyada yalnız "Yüksek lisans" → bulunamayan [{sutun:"Öğrenim düzeyi", duzeyler:["Doktora"]}], birleştirme from == ["Yüksek lisans"] (Review Focus 5)
#[test] fn bosalan_birlestirme_duser()   // from'daki düzeylerin hiçbiri yok → birleştirme listede yok; birlestirmeleri_dogrula sonucu Ok
#[test] fn ayirici_yalniz_belirsizde()   // şablon Nokta; dosyada Kesin(Virgul) → Otomatik; dosyada Belirsiz → Nokta
#[test] fn ayarlar_kopyalanir()          // p_a, eksik, grup_etiketleri şablondakiyle aynı
#[test] fn v010_sonucu_eslesir()         // sablon_oku(v0.1.0-ornek-kucuk-sonuc.xlsx) + analyze_sheet(testdata/ornek-kucuk.xlsx) → bütün sütunlar Eslesen, dosyada_olmayan boş
```
Testler `SheetSchema`'yı `analyze_sheet` ile `testdata/` dosyalarından ya da bellekte kurulan `ParsedSheet` + `suggest` ile üretir.

- [ ] **Step 2: Çalıştır, kırıldığını gör** — `cargo test -p equiset-core --locked --test sablon_eslestir` FAIL.
- [ ] **Step 3: Uygula.**
- [ ] **Step 4: Çalıştır, geçtiğini gör** — `cargo test -p equiset-core --locked` PASS.
- [ ] **Step 5: Commit** — `feat(core): şablon eşleştirmesi (kırpılmış birebir başlık, gözden geçir, bulunamayan düzeyler)`

---

### Görev 5: Kullanıcıya ulaşacak uyarıların düzeltilmesi (spec §9.4)

**Files:**
- Modify: `crates/core/src/io/parse.rs`, `crates/core/src/uyari.rs`, `crates/core/src/encode/matrix.rs:130-145`, `crates/core/src/schema/suggest.rs`
- Modify: `docs/faz1a-ertelenenler.md` (tablo satırlarına "2b-1'de yapıldı (commit)")
- Test: `crates/core/tests/parse.rs`, `crates/core/tests/encode.rs`, `crates/core/tests/schema.rs`

**Interfaces:**
- Produces: `Uyari::HataliBaslik { sutun: u32, yeni_ad: String }` → kod `HATALI_BASLIK`; `sutun` 1 tabanlı sütun numarası, `yeni_ad` verilen "Sütun X" adı.

Değişiklikler (her biri kendi testiyle):
1. `HATALI_HUCRE`: yalnızca tutulan (boş satır olarak atlanmayan) satırlar listelenir. Test `hatali_hucre_atlanan_satiri_saymaz`: tek hücresi `#N/A` olan, aksi tamamen boş satır → satır atlanır ve uyarıda yok.
2. Başlık satırında hata hücresi → "Sütun X" adı korunur ve `HATALI_BASLIK { sutun, yeni_ad }` uyarısı eklenir. Test `baslikta_hata_hucresi_uyarir`.
3. `BIRLESIK_HUCRE.bolge_sayisi`: yalnızca okunan aralıkla (başlık satırı ve altı, kullanılan sütunlar) kesişen bölgeler sayılır. Test `birlesik_hucre_aralik_disi_sayilmaz` (aralık dışında bir birleştirme + içinde bir birleştirme → 1).
4. `SUTUN_YAPILANDIRMASI_UYUMSUZ` ayrıntısı: `"{konum}. sütun: yapılandırmada \"{beklenen}\", dosyada \"{bulunan}\""` (konum 1 tabanlı); sayı uyuşmazlığında bugünkü ileti kalır. Test `uyumsuz_sutun_ayrintisi_bir_tabanli`.
5. Yinelenen kimlik: `level_key` yerine kırpılmış ham metin. Test `kimlikte_012_ve_12_farkli` (yinelenen yok) ve `kimlikte_bosluk_kirpilir` (`"K1"` ve `" K1 "` yinelenen).

- [ ] **Step 1: Beş failing testi yaz.**
- [ ] **Step 2: Çalıştır** — `cargo test -p equiset-core --locked` → yeni testler FAIL.
- [ ] **Step 3: Uygula.**
- [ ] **Step 4: Çalıştır** — `cargo test -p equiset-core --locked`. Altın testi kırılırsa: farkın yalnızca bu beş maddeden geldiğini doğrula, `EQUISET_ALTIN_GUNCELLE=1 EQUISET_ALTIN_ANLAMSAL=1 cargo test -p equiset-core --locked --test altin` ile yenile, `git diff testdata/altin` ile incele.
- [ ] **Step 5: `pnpm tipler`** (`Uyari` TS tipi `HATALI_BASLIK`'i içermeli).
- [ ] **Step 6: Commit** — `fix(core): kullanıcıya ulaşacak uyarılar (HATALI_HUCRE, HATALI_BASLIK, BIRLESIK_HUCRE, uyumsuz sütun ayrıntısı, yinelenen kimlik)`; altın değiştiyse gövdede hangisinin ve neden.

---

### Görev 6: "Başlangıç sayısı" terimi ve kılavuz

**Files:**
- Modify: `crates/core/src/io/sonuc.rs:475`, `docs/kilavuz.md`, `testdata/altin/*`
- Test: `crates/core/tests/sonuc.rs`

- [ ] **Step 1: Failing test** — `crates/core/tests/sonuc.rs` `tohum_satiri_baslangic_sayisi`: bir sonuç xlsx'inin Parametreler sayfasında A sütunu `tohum` olan satırın B sütunu `"Başlangıç sayısı"`, C sütunu `tohum_metni(seed)`.
- [ ] **Step 2: Çalıştır** — FAIL.
- [ ] **Step 3: Uygula** — yalnızca Türkçe "Ayar" etiketi: `satir(ws, "tohum", "Başlangıç sayısı", …)`. ASCII anahtar `tohum`, JSON alanı `seed` ve diğer bütün hücreler değişmez. Altınları yenile: `EQUISET_ALTIN_GUNCELLE=1 EQUISET_ALTIN_ANLAMSAL=1 cargo test -p equiset-core --locked --test altin`.
- [ ] **Step 3b: Farkı doğrula (kapı)** — `git diff -U0 testdata/altin | grep '^[-+] '` çıktısında yalnızca iki tür satır olmalı: `"s:Tohum"` → `"s:Başlangıç sayısı"` ve `"xlsx_sha256"`. Başka herhangi bir satır değiştiyse **commit etme; BLOCKED olarak bildir** (controller proje sahibine iletir).
- [ ] **Step 4: Kılavuz**
  - İlk geçiş (`docs/kilavuz.md` §1 "Aynı girdi, aynı sonuç"): "Başlangıç sayısı (tohum, İngilizcede seed)".
  - Geri kalan bütün "tohum/Tohum" geçişleri "başlangıç sayısı/Başlangıç sayısı" olur (§2.9 başlığı "Başlangıç sayısı ve yeniden üretilebilirlik"). Kaynak koddaki adlar (`tohum_coz`, `seed`) kılavuzda geçiyorsa kod biçiminde kalır.
  - §7'ye ISO tarih biçimleri: çekirdeğin kabul ettiği metin tarih biçimleri (`schema` içindeki `iso_to_serial`'in kabul ettikleri) örneklerle; kabul edilmeyenlerin metin sayıldığı.
  - `grep -n -i "tohum" docs/kilavuz.md` yalnızca ilk açıklamadaki "(tohum, …)" ve kod adlarını göstermeli.
- [ ] **Step 5: Çalıştır** — `cargo test -p equiset-core -p equiset-wasm --locked` PASS (wasm `kanonik_yapilandirma_yazilir` etkilenmemeli; etkilenirse yalnızca etiket satırı için güncelle).
- [ ] **Step 6: Commit** — `feat: Parametreler ve kılavuzda "Başlangıç sayısı" terimi` + gövdede: "Altın dosyalar bilinçli yenilendi: Parametreler'deki tohum satırının Türkçe adı değişti (anlamsal döküm ve xlsx_sha256)."

---

### Görev 7: WASM bağlamaları ve üretilen tipler

**Files:**
- Modify: `crates/wasm/src/lib.rs`, `crates/wasm/src/ic.rs`, `crates/wasm/src/types.rs`
- Modify: `crates/core/tests/ts_tipleri.rs`, `crates/core/src/error.rs` (kod listesi)
- Create: `crates/wasm/tests/baglama.rs`
- Regenerate: `web/src/tipler/cekirdek/*`, `web/src/generated/wasm-pkg/*` (`pnpm wasm`)

**Interfaces:**
- Consumes: Görev 1–4'ün `sonlu_denetle`, `KalanKisi`/`kalan_kisi`, `Sablon`/`sablon_oku`/`sablon_yaz`/`Sablon::yapilandirmadan`, `SablonEslesmesi`/`sablon_eslestir`; mevcut `parse_sheet`, `suggest`, `girdi_ozeti`.
- Produces (JS adları):
  - `class SayfaAnalizi { constructor(bytes: Uint8Array, sheet: string, headerRow: number); sema(): string; kalanKisi(istekJson: string): string; sablonEslestir(sablonJson: string): string; free(): void }`
    - Kurulurken `parse_sheet` bir kez çalışır, `ParsedSheet` ve `suggest` sonucu bellekte tutulur.
    - `sema()` → `SheetSchema` JSON'u (bugünkü `analyzeSheet` ile aynı metin).
    - `kalanKisi(istekJson)`: `KalanKisiIstegi { columns: Vec<ColumnSpec>, missing: MissingMethod }` (core'da, `deny_unknown_fields`, ts-rs) → `KalanKisi` JSON'u.
    - `sablonEslestir(sablonJson)` → `SablonEslesmesi` JSON'u (sakladığı şema ile).
  - `girdiOzeti(bytes: Uint8Array): string` — `girdi_ozeti` (64 küçük harf onaltılık).
  - `sablonOku(bytes: Uint8Array): string` → `Sablon` JSON'u; `sablonYaz(sablonJson: string): string`; `sablonYapilandirmadan(configJson: string): string` → `Sablon` JSON'u.
  - `analyzeSheet` ve `Atayici` değişmez (2a Worker'ı kullanıyor).
  - Bütün JSON çıktıları `ic::json` üzerinden (sonlu denetimi dahil).
- Produces (core): `pub const HATA_KODLARI: &[&str]` — `CoreError::kod()`'un bütün değerleri ve WASM'a özgü `GECERSIZ_DURUM` hariç; `kod()` ile tutarlılığı birim testle denetlenir (her varyant için örnek değer kurulup kodu listede aranır).
- Produces (TS, üretilen): `KalanKisi`, `KalanKisiIstegi`, `Sablon`, `SablonSutunu`, `SablonEslesmesi`, `EslesenSutun`, `EslesmeDurumu`, `BulunamayanDuzey` ve `HataKodu.ts` (`export type HataKodu = "OKUNAMADI" | … | "GECERSIZ_DURUM";` — `ts_tipleri.rs` `HATA_KODLARI`'ndan elle kurulan dizgiyle yazar; `GECERSIZ_DURUM` sona eklenir).

- [ ] **Step 1: Failing tests yaz** (`crates/wasm/tests/baglama.rs`, yerel hedefte `ic` üzerinden — mevcut `atayici.rs` deseniyle)
```rust
#[test] fn sema_analyze_sheet_ile_ayni()     // SayfaAnalizi(ornek-kucuk).sema() == analiz_json(..)
#[test] fn kalan_kisi_json()                 // eksik-veri dosyası, ExcludeRows → {"kalan":N,"eksik_nedeniyle":K} ve N, encode kişi sayısıyla aynı
#[test] fn kalan_kisi_bilinmeyen_alan()      // istekte fazladan alan → kod "GECERSIZ_YAPILANDIRMA"
#[test] fn girdi_ozeti_parametrelerle_ayni() // girdiOzeti(bytes) == sonuç xlsx'indeki girdi_sha256
#[test] fn sablon_xlsx_gidis()               // Atayici sonucu xlsx → sablonOku → sablonEslestir aynı dosyanın şemasıyla: bütün sütunlar Eslesen
#[test] fn sablon_hata_kodlari()             // bozuk JSON → kod "SABLON_OKUNAMADI"; sablon_surumu 2 → "SABLON_SURUMU_YENI"
```
`crates/core/tests/ts_tipleri.rs`: yeni tiplerin dosya adları `tipler_uretilir` listesine; `hata_kodu_birligi` testi `HataKodu.ts`'in her kodu içerdiğini denetler.

- [ ] **Step 2: Çalıştır, kırıldığını gör** — `cargo test -p equiset-wasm --locked --test baglama` FAIL.
- [ ] **Step 3: Uygula** (sınıf tsify değil `#[wasm_bindgen]` yapı; metotlar `ic`'teki saf Rust işlevlerini çağırır).
- [ ] **Step 4: Tipleri ve paketi üret** — `pnpm tipler` ve `pnpm wasm`; `git diff --stat web/src/tipler web/src/generated` yeni dosyaları göstermeli.
- [ ] **Step 5: Hepsini çalıştır**
  - `cargo test --workspace --locked` PASS
  - `cargo clippy --workspace --all-targets --locked -- -D warnings` temiz
  - `pnpm test:unit` PASS; `pnpm --filter @equiset/web exec tsc --noEmit` hatasız
  - `pnpm build` başarılı; `pnpm test:e2e --project chromium --project webkit` PASS (2a e2e'leri bozulmamalı)
- [ ] **Step 6: `docs/faz1a-ertelenenler.md`** — "2b'ye devredilenler" tablosunda NaN/`null` ve `created_at` satırlarına "2b-1'de yapıldı (commit)" ekle.
- [ ] **Step 7: Commit** — `feat(wasm): SayfaAnalizi, girdiOzeti, şablon bağlamaları; HataKodu tipi`
