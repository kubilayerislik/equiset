# Equiset Faz 0 Uygulama Planı

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Equiset'in iskeletini kurmak ve tek HTML dosyasının file:// altında gömülü WASM + Blob Worker ile Excel okuyup yazdığını üç tarayıcıda kanıtlamak; sentetik test verisi ve kılavuz taslağını hazırlamak.

**Architecture:** `crates/core` (saf Rust: calamine ile okuma, rust_xlsxwriter ile yazma) → `crates/wasm` (wasm-bindgen + tsify ince bağlama) → `web/` (Vite + React; WASM ana sayfaya bir kez base64 gömülür, baytlar `ArrayBuffer` devriyle Blob Worker'a geçer, Worker `initSync` ile başlar). vite-plugin-singlefile tek HTML üretir; Playwright file:// ile üç tarayıcıda dener.

**Tech Stack:** Rust (sabit toolchain), calamine, rust_xlsxwriter, rand_chacha, thiserror, serde, wasm-bindgen, tsify, serde-wasm-bindgen, wasm-pack, binaryen; Node (sabit), pnpm (corepack), Vite, React, TypeScript, vite-plugin-singlefile, Playwright; GitHub Actions.

**Spec:** `docs/superpowers/specs/2026-12-09-faz0-iskelet-design.md` — her görevde birlikte okunur; bu plan oradaki kararları tekrarlamaz, uygular.

## Global Constraints

- Hiçbir ağ isteği yok; çıktı file:// ile açılan tek HTML: `web/dist/equiset-v0.0.1.html` + `equiset-v0.0.1.html.sha256`.
- Excel biçimini yalnızca Rust bilir; TypeScript'te (testler dahil) xlsx/zip/XML kütüphanesi ya da ayrıştırması yok.
- `crates/core`'un bağımlılık ağacında `wasm-bindgen` yok (ana makine ve `wasm32-unknown-unknown` hedefinde).
- WASM ikilisi HTML'de tam bir kez bulunur (base64 `AGFzbQ` tam bir kez geçer) ve yalnızca ana sayfa paketindedir.
- Paket adları: `equiset-core`, `equiset-wasm`, `equiset-testdata-gen`; npm: kök `equiset`, arayüz `@equiset/web`. Dizinler `crates/core`, `crates/wasm`, `crates/testdata-gen`, `web/`.
- Sürüm tek kaynaktan: `crates/core/Cargo.toml` → `0.0.1`.
- Kilitli sürümler: `rust-toolchain.toml`, `Cargo.lock`, `pnpm-lock.yaml`, `.nvmrc`, `package.json#packageManager`, `tools.env` (wasm-pack, binaryen). Bağımlılıklar uygulama günündeki en son kararlı sürümle eklenir, sonra kilitlenir; JS bağımlılıkları tam sürümle (`^` olmadan).
- `.wasm` içinde geliştiricinin mutlak yolu (`$HOME`) geçmez.
- Arayüz metinleri ve kılavuz Türkçe. Hata kodları: `OKUNAMADI`, `BOS_DOSYA`, `YAZILAMADI`.
- HTML > 5 MB → CI düşer; > 3 MB → uyarı.
- Gerçek katılımcı verisi ve gerçek kişi adı yok; adlar "Katılımcı 001" biçiminde.
- `panic` yerine tipli hata (thiserror).

## Review Focus

1. **Sıfır baytlık dosya** seçilirse panik değil `BOS_DOSYA` hatası görünür → Görev 3 ve Görev 7'de test.
2. **Excel olmayan dosya** (düz metin) seçilirse `OKUNAMADI` görünür, Worker çökmez ve sonraki dosya çalışır → Görev 3 ve Görev 7'de test.
3. **İlk sayfası boş çok sayfalı dosya** çökme olmadan her sayfayı (boşu `0 satır × 0 sütun`) gösterir; dışa aktarma da çalışır → Görev 3, Görev 4 ve Görev 7'de test.
4. **Türkçe karakterli ve boşluklu dosya adı** (`Öğrenci listesi ş.xlsx`) indirme adında bozulmadan korunur → Görev 7'de test.
5. **Art arda ikinci dosya** (hatadan sonra geçerli dosya ya da farklı bir dosya) eski tabloyu ve eski hatayı temizler → Görev 7'de test.

---

## Dosya haritası

```text
rust-toolchain.toml  Cargo.toml  .gitignore  .nvmrc  tools.env  README.md
package.json  pnpm-workspace.yaml
crates/core/{Cargo.toml, src/lib.rs, src/error.rs, src/cell.rs, src/io/mod.rs, src/io/read.rs, src/io/write.rs, tests/testdata.rs}
crates/testdata-gen/{Cargo.toml, src/lib.rs, src/main.rs, src/dosyalar.rs, tests/belirlenimci.rs}
crates/wasm/{Cargo.toml, src/lib.rs, src/types.rs}
scripts/{build-wasm.sh, embed-wasm.mjs, check-dist.mjs, check-core-deps.sh, ci-yerel.sh}
web/{package.json, tsconfig.json, vite.config.ts, index.html, playwright.config.ts}
web/src/{main.tsx, App.tsx, protocol.ts, worker.ts, wasm-client.ts, hatalar.ts, indir.ts, modul-deneyi.ts}
web/src/generated/   (gitignore: wasm-pkg/, wasm-base64.ts)
web/e2e/{yardimci.ts, baslangic.spec.ts, akis.spec.ts}
testdata/*.xlsx  testdata/README.md
.github/workflows/ci.yml
docs/kilavuz.md  docs/faz0-kontrol.md
```

---

### Task 1 (Görev 1): Depo ve araç iskeleti

**Files:**
- Create: `rust-toolchain.toml`, `Cargo.toml`, `.gitignore`, `.nvmrc`, `tools.env`, `package.json`, `pnpm-workspace.yaml`, `README.md`, `crates/core/Cargo.toml`, `crates/core/src/lib.rs`
- Ayrıca depoya eklenir: `CLAUDE.md`, `docs/plan.md` (şu an izlenmiyor)

**Interfaces:**
- Produces: `equiset_core::VERSION: &str` (= `env!("CARGO_PKG_VERSION")`); workspace `[workspace.dependencies]` tablosu (sonraki görevler buradan çeker); `tools.env` anahtarları `WASM_PACK_VERSION`, `BINARYEN_VERSION`.

- [ ] **Step 1: Yerel araçları kur ve sürümleri sabitle.** `corepack enable`; `cargo install wasm-pack --locked --version <en son>`; binaryen'in en son `version_NNN` sürümü (macOS: GitHub sürüm arşivi ya da `brew install binaryen`, sürüm eşleşmeli). Seçilen sürümleri `tools.env`'e (`WASM_PACK_VERSION=…`, `BINARYEN_VERSION=…`), Node'u `.nvmrc`'ye, pnpm'i kök `package.json`'da `"packageManager": "pnpm@<sürüm>"` olarak yaz. `rust-toolchain.toml`: `channel = "<rustc --version'daki sürüm>"`, `targets = ["wasm32-unknown-unknown"]`, `components = ["rustfmt", "clippy"]`.

- [ ] **Step 2: Workspace dosyaları.** Kök `Cargo.toml`: `members = ["crates/*"]`, `resolver = "3"` (toolchain destekliyorsa, yoksa "2"), `[workspace.package] edition`, `[profile.release] opt-level = "z", lto = true, codegen-units = 1, panic = "abort"`. `crates/core/Cargo.toml`: `name = "equiset-core"`, `version = "0.0.1"`. `pnpm-workspace.yaml`: `packages: ["web"]`. `.gitignore`: `target/`, `node_modules/`, `.DS_Store`, `web/dist/`, `web/src/generated/`, `web/test-results/`, `web/playwright-report/`.

- [ ] **Step 3: `crates/core/src/lib.rs` içinde `VERSION` ve testi.**

```rust
#[test]
fn surum_cargo_ile_ayni() { assert_eq!(VERSION, "0.0.1"); }
```

- [ ] **Step 4: Doğrula.** `cargo test --workspace` → PASS; `cargo fmt --check` ve `cargo clippy --workspace -- -D warnings` temiz.

- [ ] **Step 5: `README.md`** (Türkçe, geliştirici kurulumu): gereken araçlar ve `tools.env`/`.nvmrc` kaynaklı sürümler, `pnpm install`, sonraki görevlerde eklenecek komutların listesi (`pnpm build`, `pnpm test:e2e`, `pnpm ci:yerel`, `cargo run -p equiset-testdata-gen`).

- [ ] **Step 6: Commit.**

```bash
git add rust-toolchain.toml Cargo.toml Cargo.lock .gitignore .nvmrc tools.env package.json pnpm-workspace.yaml README.md crates/core CLAUDE.md docs/plan.md
git commit -m "chore: Cargo ve pnpm workspace iskeleti"
```

---

### Task 2 (Görev 2): Sentetik test verisi üreteci

**Files:**
- Create: `crates/testdata-gen/Cargo.toml` (`publish = false`), `src/lib.rs`, `src/dosyalar.rs`, `src/main.rs`, `tests/belirlenimci.rs`
- Create (üretilmiş, depoya girer): `testdata/*.xlsx`, `testdata/README.md`

**Interfaces:**
- Produces: `equiset_testdata_gen::uret(hedef: &Path) -> Result<Vec<PathBuf>, Box<dyn Error>>` (üretilen dosyaları ad sırasıyla döner, README'yi de yazar); `pub const TOHUM: u64 = 0x4551_5549_5345_54;` Sonraki görevler `testdata/ornek-kucuk.xlsx`'e güvenir.

Bağımlılıklar: rust_xlsxwriter, rand_chacha (`default-features = false`), rand (yalnızca gerekirse, `default-features = false`).

- [ ] **Step 1: Başarısız testi yaz** (`tests/belirlenimci.rs`):

```rust
#[test]
fn iki_uretim_bayt_bayt_ayni() {
    let (a, b) = (tempdir(), tempdir());
    let fa = uret(a.path()).unwrap();
    let fb = uret(b.path()).unwrap();
    assert_eq!(fa.len(), 11);
    for (x, y) in fa.iter().zip(&fb) {
        assert_eq!(std::fs::read(x).unwrap(), std::fs::read(y).unwrap(), "{x:?}");
    }
    assert_eq!(std::fs::read(a.path().join("README.md")).unwrap(),
               std::fs::read(b.path().join("README.md")).unwrap());
}
```

(`tempfile` dev-bağımlılığı.)

- [ ] **Step 2: Çalıştır, düştüğünü gör.** `cargo test -p equiset-testdata-gen` → FAIL (`uret` yok).

- [ ] **Step 3: `uret`'i ve 11 dosyayı yaz.** Dosya listesi ve sınadığı durumlar spec §5.7 tablosundaki gibidir. Bağlayıcı ayrıntılar:
  - Her dosyada `DocProperties::set_creation_datetime` sabit `2026-01-01T00:00:00`.
  - Rastgele değerler tek bir `ChaCha8Rng::seed_from_u64(TOHUM)` akışından değil, dosya başına `seed_from_u64(TOHUM ^ dosya_sirasi)` ile üretilir (bir dosyanın değişmesi diğerlerini kaydırmasın).
  - `ornek-kucuk.xlsx`: tek sayfa `Katılımcılar`, başlıklar tam olarak `Kimlik, Yaş, Cinsiyet, Öğrenim düzeyi, İl, Şube`, 25 veri satırı (toplam 26 satır × 6 sütun). Kimlik `K001`…`K025`.
  - `cok-sayfali.xlsx`: ilk sayfa `Boş` hiç hücre içermez, ikinci sayfa `Veri` ornek-kucuk biçiminde 10 satır.
  - Ad gerektiren sütunlar `Katılımcı 001` biçiminde.
  - README: başlık, "Bu dosyalar `cargo run -p equiset-testdata-gen` ile üretilir; elle düzenlemeyin." notu, dosya → sınadığı durum tablosu.

- [ ] **Step 4: `main.rs`:** `uret(<workspace kökü>/testdata)`; kök `env!("CARGO_MANIFEST_DIR")/../..`.

- [ ] **Step 5: Testi ve üretimi çalıştır.** `cargo test -p equiset-testdata-gen` → PASS. `cargo run -p equiset-testdata-gen && cargo run -p equiset-testdata-gen && git status --porcelain testdata/` → ikinci çalıştırmadan sonra yalnızca ilk eklemeler görünür, değişiklik yok.

- [ ] **Step 6: Commit.** `git add crates/testdata-gen testdata Cargo.lock && git commit -m "feat: sentetik xlsx test verisi üreteci"`

---

### Task 3 (Görev 3): core — okuma (`inspect`) ve hata tipi

**Files:**
- Create: `crates/core/src/error.rs`, `src/cell.rs`, `src/io/mod.rs`, `src/io/read.rs`, `tests/testdata.rs`
- Modify: `crates/core/src/lib.rs`, `crates/core/Cargo.toml`

**Interfaces:**
- Consumes: `testdata/*.xlsx` (Görev 2).
- Produces:

```rust
#[derive(Debug, thiserror::Error)]
pub enum CoreError { Okunamadi(String), BosDosya, Yazilamadi(String) }
impl CoreError { pub fn kod(&self) -> &'static str }   // "OKUNAMADI" | "BOS_DOSYA" | "YAZILAMADI"

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "tur", content = "deger")]
pub enum Cell { Empty, String(String), Float(f64), Int(i64), Bool(bool),
                DateTime(f64), DateTimeIso(String), DurationIso(String), Error(String) }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SheetInfo { pub name: String, pub rows: u32, pub cols: u32, pub preview: Vec<Vec<Cell>> }
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WorkbookInfo { pub sheets: Vec<SheetInfo> }

pub fn inspect(bytes: &[u8]) -> Result<WorkbookInfo, CoreError>   // equiset_core::io::inspect, kökten de yeniden dışa açılır
pub const PREVIEW_ROWS: usize = 20;
```

`rows`/`cols`: sayfanın kullanılan aralığının yüksekliği/genişliği (başlık satırı dahil); boş sayfada 0/0 ve `preview` boş. `preview`: aralığın ilk `PREVIEW_ROWS` satırı.

- [ ] **Step 1: Başarısız testleri yaz** (`tests/testdata.rs`, testdata yolunu `CARGO_MANIFEST_DIR/../../testdata` ile bul):

```rust
#[test] fn ornek_kucuk_basliklar() {
    let w = inspect(&oku("ornek-kucuk.xlsx")).unwrap();
    let s = &w.sheets[0];
    assert_eq!(s.name, "Katılımcılar");
    assert_eq!((s.rows, s.cols), (26, 6));
    assert_eq!(s.preview.len(), 20);
    let b: Vec<_> = s.preview[0].iter().map(|c| match c { Cell::String(t) => t.as_str(), _ => panic!() }).collect();
    assert_eq!(b, ["Kimlik", "Yaş", "Cinsiyet", "Öğrenim düzeyi", "İl", "Şube"]);
}
#[test] fn tum_testdata_okunur() { for f in xlsx_dosyalari() { inspect(&std::fs::read(&f).unwrap()).unwrap(); } }
#[test] fn ilk_sayfa_bos() {
    let w = inspect(&oku("cok-sayfali.xlsx")).unwrap();
    assert_eq!(w.sheets.len(), 2);
    assert_eq!((w.sheets[0].rows, w.sheets[0].cols, w.sheets[0].preview.len()), (0, 0, 0));
}
#[test] fn bos_bayt_bos_dosya() { assert_eq!(inspect(&[]).unwrap_err().kod(), "BOS_DOSYA"); }
#[test] fn metin_okunamadi() { assert_eq!(inspect("bu bir excel dosyası değil".as_bytes()).unwrap_err().kod(), "OKUNAMADI"); }
#[test] fn metin_sayi_ham_kalir() { /* metin-sayilar.xlsx: "012" hücresi Cell::String("012") olarak gelir */ }
```

- [ ] **Step 2: Çalıştır, düştüğünü gör.** `cargo test -p equiset-core` → FAIL (derleme hatası).

- [ ] **Step 3: Uygula.** `Cursor::new(bytes)` + `calamine::open_workbook_auto_from_rs`; her sayfa `worksheet_range`. Boş girdi calamine'e verilmeden `BosDosya` döner. calamine `Data` → `Cell` eşlemesi spec §5.2'deki gibi; `CellErrorType` → `Display` metni. Hiçbir yolda `unwrap`/`panic` yok.

- [ ] **Step 4: Testleri çalıştır.** `cargo test -p equiset-core` → PASS.

- [ ] **Step 5: Commit.** `git commit -m "feat(core): xlsx okuma ve tipli hatalar"`

---

### Task 4 (Görev 4): core — yazma (`export`)

**Files:**
- Create: `crates/core/src/io/write.rs`
- Modify: `crates/core/src/io/mod.rs`, `crates/core/src/lib.rs`, `tests/testdata.rs`

**Interfaces:**
- Consumes: `WorkbookInfo`, `Cell`, `CoreError`, `inspect`, `VERSION`.
- Produces:

```rust
pub struct ExportMeta { pub input_name: String, pub created_at_unix_ms: i64 }
pub fn export(info: &WorkbookInfo, meta: &ExportMeta) -> Result<Vec<u8>, CoreError>
pub const SHEET_PREVIEW: &str = "Önizleme";
pub const SHEET_PARAMS: &str = "Parametreler";
```

Çıktı: `Önizleme` = `info.sheets[0].preview` hücre türleri korunarak (sayfa yoksa boş); `Parametreler` = başlık `Ayar | Değer`, satırlar `Araç sürümü | VERSION`, `Girdi dosyası | input_name`, `Sayfa sayısı | sheets.len()` (sayı olarak). Oluşturulma tarihi `created_at_unix_ms`'den (UTC).

- [ ] **Step 1: Başarısız testleri yaz:**

```rust
#[test] fn gidis_donus() {
    let w = inspect(&oku("ornek-kucuk.xlsx")).unwrap();
    let out = inspect(&export(&w, &meta()).unwrap()).unwrap();
    assert_eq!(out.sheets.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["Önizleme", "Parametreler"]);
    assert_eq!(out.sheets[0].preview, w.sheets[0].preview);
    assert_eq!(out.sheets[1].preview[1][1], Cell::String("0.0.1".into()));
}
#[test] fn ayni_girdi_ayni_bayt() { let w = …; assert_eq!(export(&w, &meta()).unwrap(), export(&w, &meta()).unwrap()); }
#[test] fn ilk_sayfa_bos_disa_aktarilir() { /* cok-sayfali.xlsx → Önizleme boş, Parametreler'de Sayfa sayısı 2 */ }
```

`meta()` = `ExportMeta { input_name: "ornek-kucuk.xlsx".into(), created_at_unix_ms: 1_767_225_600_000 }`. Not: `Float` hücreler gidiş-dönüşte `Float` kalır; `Int` ise rust_xlsxwriter ile sayı olarak yazılır ve calamine'den `Float` dönebilir. Bu durumda karşılaştırma, `Int(n)` ↔ `Float(n as f64)` eşdeğerliğini kabul eden bir yardımcıyla yapılır ve bu davranış testte yorumla belgelenir.

- [ ] **Step 2: Çalıştır, düştüğünü gör.** `cargo test -p equiset-core` → FAIL.

- [ ] **Step 3: Uygula** (rust_xlsxwriter `Workbook::save_to_buffer`; hatalar → `Yazilamadi`).

- [ ] **Step 4: Testleri çalıştır.** → PASS. `cargo clippy --workspace -- -D warnings` temiz.

- [ ] **Step 5: Commit.** `git commit -m "feat(core): iki sayfalı xlsx dışa aktarma"`

---

### Task 5 (Görev 5): WASM bağlaması ve derleme betiği

**Files:**
- Create: `crates/wasm/Cargo.toml`, `crates/wasm/src/lib.rs`, `crates/wasm/src/types.rs`, `scripts/build-wasm.sh`, `scripts/embed-wasm.mjs`, `scripts/check-core-deps.sh`
- Modify: kök `package.json` (betik `wasm`)

**Interfaces:**
- Consumes: `equiset_core::{inspect, export, ExportMeta, WorkbookInfo, SheetInfo, Cell, CoreError, VERSION}`.
- Produces (JS'e, `web/src/generated/wasm-pkg/equiset_wasm.js`):
  - `initSync({ module: BufferSource })`
  - `inspect(bytes: Uint8Array): InspectResult` — `InspectResult` = `WorkbookInfo` ile aynı şekilde tsify tipi
  - `export_xlsx(bytes: Uint8Array, file_name: string, created_at_ms: number): Uint8Array` (JS'te `export` ayrılmış söz olduğu için Rust adı `export_xlsx`, `#[wasm_bindgen(js_name = exportXlsx)]`)
  - `version(): string`
  - Hata: atılan değer `{ kod: string, ayrinti: string }` (tsify tipi `WasmHata`)
- Produces: `web/src/generated/wasm-base64.ts` → `export const WASM_BASE64: string`

`Cargo.toml`: `name = "equiset-wasm"`, `crate-type = ["cdylib", "rlib"]`, rust_xlsxwriter `features = ["wasm"]` burada; `[package.metadata.wasm-pack.profile.release] wasm-opt = false`.

- [ ] **Step 1: `types.rs`:** `InspectResult`, `SheetView`, `CellView`, `WasmHata` aynalı tipleri, `#[derive(Tsify, Serialize, Deserialize)] #[tsify(into_wasm_abi, from_wasm_abi)]`, `From<equiset_core::…>` dönüşümleri; `CellView` aynı `tag="tur", content="deger"` biçimi. core'a tsify eklenmez.

- [ ] **Step 2: `lib.rs`:** üç işlev; hata yolu `Err(serde_wasm_bindgen::to_value(&WasmHata { kod: e.kod().into(), ayrinti: e.to_string() })?)`.

- [ ] **Step 3: `scripts/build-wasm.sh`** (bash, `set -euo pipefail`), sırayla:
  1. `RUSTFLAGS="--remap-path-prefix=$HOME=~ --remap-path-prefix=$(pwd)=."` ile `wasm-pack build crates/wasm --target web --release --out-dir ../../web/src/generated/wasm-pkg --no-pack`.
  2. `wasm-opt --version` çıktısı `tools.env`'deki `BINARYEN_VERSION` ile eşleşmezse hata.
  3. `wasm-opt -Oz -o <aynı dosya> <dosya>`.
  4. Yapıştırıcıda varsayılan modül yolunu kaldır: `equiset_wasm.js` içindeki `new URL('equiset_wasm_bg.wasm', import.meta.url)` ifadesi `undefined` ile değiştirilir; ifade bulunamazsa betik **hata verir** (wasm-bindgen sürümü değişti demektir).
  5. `grep -aq "$HOME" equiset_wasm_bg.wasm` eşleşirse hata ("wasm içinde mutlak yol var").
  6. `node scripts/embed-wasm.mjs` → `wasm-base64.ts` yazar; `.wasm` boyutunu yazdırır.

- [ ] **Step 4: `scripts/check-core-deps.sh`:** `cargo tree -p equiset-core -i wasm-bindgen --edges normal` komutunu hem varsayılan hedefte hem `--target wasm32-unknown-unknown` ile çalıştır. wasm-bindgen ağaçta yoksa cargo sıfırdan farklı kodla "did not match any packages" der: bu **geçer**. Komut başarıyla bir ağaç yazdırırsa (wasm-bindgen bulundu) betik çıkış 1 verir ve ağacı gösterir.

- [ ] **Step 5: Doğrula.**
  - `bash scripts/check-core-deps.sh` → çıkış 0.
  - `pnpm wasm` → çıkış 0; `web/src/generated/wasm-pkg/equiset_wasm.js` içinde `import.meta.url` geçmez (`grep -c import.meta.url` → 0); `wasm-base64.ts` `AGFzbQ` ile başlayan bir dize içerir.
  - `cargo build -p equiset-wasm --target wasm32-unknown-unknown` uyarısız.

- [ ] **Step 6: Commit.** `git commit -m "feat(wasm): wasm-bindgen bağlaması ve derleme betiği"`

---

### Task 6 (Görev 6): Web iskeleti — tek HTML, gömülü WASM, Worker el sıkışması

**Files:**
- Create: `web/package.json` (`@equiset/web`), `web/tsconfig.json`, `web/vite.config.ts`, `web/index.html`, `web/playwright.config.ts`, `web/src/main.tsx`, `web/src/App.tsx`, `web/src/protocol.ts`, `web/src/worker.ts`, `web/src/wasm-client.ts`, `web/src/modul-deneyi.ts`, `scripts/check-dist.mjs`, `web/e2e/yardimci.ts`, `web/e2e/baslangic.spec.ts`
- Modify: kök `package.json` (betikler `build`, `test:e2e`)

**Interfaces:**
- Consumes: `WASM_BASE64`, `initSync`, `version` (Görev 5).
- Produces:

```ts
// protocol.ts
export type Istek =
  | { tur: 'baslat'; wasm: ArrayBuffer }
  | { tur: 'incele'; id: number; dosya: ArrayBuffer }
  | { tur: 'disaAktar'; id: number; dosya: ArrayBuffer; dosyaAdi: string; olusturma: number };
export type Yanit =
  | { tur: 'hazir'; surum: string }
  | { tur: 'sonuc'; id: number; veri: InspectResult | Uint8Array }
  | { tur: 'hata'; id: number | null; kod: string; ayrinti: string }
  | { tur: 'cspIhlali'; yonerge: string; engellenen: string };
// wasm-client.ts
export class WasmIstemcisi {
  static baslat(): Promise<WasmIstemcisi>           // Worker'ı açar, WASM baytlarını transfer eder, 'hazir'ı bekler
  readonly surum: string
  incele(dosya: ArrayBuffer): Promise<InspectResult>
  disaAktar(dosya: ArrayBuffer, dosyaAdi: string, olusturma: number): Promise<Uint8Array>
}
// modul-deneyi.ts
export function modulAktarimiDene(): Promise<{ destekleniyor: true } | { destekleniyor: false; hata: string }>
```

`data-testid`: `wasm-durum` (metin `WASM: hazır` / `WASM: hata (<kod>)`), `surum`, `modul-deneyi` (`Modül aktarımı (deney): destekleniyor` / `… : desteklenmiyor (<hata>)`).

- [ ] **Step 1: Başarısız e2e testini yaz** (`web/e2e/baslangic.spec.ts`, `yardimci.ts`):

`yardimci.ts` bir `test` fikstürü dışa açar: `context.route('**/*')` → URL `file:`, `blob:`, `data:` ile başlamıyorsa `istekler` listesine ekle ve `abort()`; `context.routeWebSocket('**/*')` → listeye ekle ve kapat; `addInitScript` ile `window.__cspIhlalleri = []` ve `securitypolicyviolation` dinleyicisi (`{yonerge: e.violatedDirective, engellenen: e.blockedURI}` ekler); `pageerror` → `hatalar` listesi. Test sonunda (`afterEach` içinde): `expect(istekler).toEqual([])`, `expect(await page.evaluate(() => window.__cspIhlalleri)).toEqual([])`, `expect(hatalar).toEqual([])`. `htmlYolu` = `file://` + `web/dist/equiset-v0.0.1.html` mutlak yolu.

```ts
test('WASM gömülü baytlardan Worker içinde başlar', async ({ page }) => {
  await page.goto(htmlYolu);
  await expect(page.getByTestId('wasm-durum')).toHaveText('WASM: hazır');
  await expect(page.getByTestId('surum')).toHaveText('sürüm 0.0.1');
});
test('modül aktarımı deneyi bir sonuç bildirir', async ({ page }, info) => {
  await page.goto(htmlYolu);
  const t = page.getByTestId('modul-deneyi');
  await expect(t).toHaveText(/Modül aktarımı \(deney\): (destekleniyor|desteklenmiyor)/);
  info.annotations.push({ type: 'modul-deneyi', description: await t.innerText() });
});
```

`playwright.config.ts`: projeler `chromium`, `firefox`, `webkit`; `webServer` yok; `workers: 1`; `trace: 'retain-on-failure'`; `use.acceptDownloads: true`.

- [ ] **Step 2: Düştüğünü gör.** `pnpm --filter @equiset/web exec playwright install chromium firefox webkit` (kurulum bir kez), sonra `pnpm test:e2e` → FAIL (HTML yok).

- [ ] **Step 3: Vite yapılandırması.** `vite.config.ts`: React eklentisi, `viteSingleFile()`, `define: { __EQUISET_SURUM__: JSON.stringify(<crates/core/Cargo.toml [package] version, regex ile okunur>) }`, `worker.format: 'es'`. `index.html` başlığı `Equiset — Faz 0 prototipi`, `<html lang="tr">`, CSP meta etiketi:

```
default-src 'none'; script-src 'unsafe-inline' 'wasm-unsafe-eval'; worker-src blob:; style-src 'unsafe-inline'; img-src data: blob:; connect-src 'none'; base-uri 'none'; form-action 'none'
```

Bir tarayıcı bu politikayla çalışmazsa en dar gevşetme yapılır ve gerekçesi `docs/faz0-kontrol.md`'nin "CSP bulguları" bölümüne yazılır (Görev 10'daki dosya; o zamana kadar commit mesajında not edilir).

- [ ] **Step 4: Worker ve istemci.** `worker.ts`: `baslat` gelince `initSync({ module: new Uint8Array(m.wasm) })`, `hazir` gönder; `incele`/`disaAktar` için wasm işlevlerini çağır, atılan `{kod, ayrinti}`'yi `hata` yanıtına çevir (beklenmeyen istisna → `kod: 'BILINMEYEN'`); `self` üzerinde `securitypolicyviolation` → `cspIhlali`. `wasm-client.ts`: `import Isci from './worker?worker&inline'`; `WASM_BASE64` → `Uint8Array` (`atob`), `postMessage({tur:'baslat', wasm: b.buffer}, [b.buffer])`; `id` sayacıyla bekleyen istekleri eşle; `disaAktar` sonucundaki `Uint8Array`'in `buffer`'ı transfer edilir; `cspIhlali` → `window.__cspIhlalleri?.push(...)`. `modul-deneyi.ts`: `WebAssembly.compile(baytlar)` → ayrı geçici inline Worker'a `WebAssembly.Module` gönder, Worker `WebAssembly.instantiate(modul, …)` dener ve sonucu bildirir; 5 sn zaman aşımı → `desteklenmiyor (zaman aşımı)`; Worker sonra kapatılır. Hiçbir başarısızlığı uygulamayı etkilemez.

- [ ] **Step 5: `App.tsx` (yalnız başlangıç kısmı):** başlık, `surum`, `wasm-durum`, `modul-deneyi`.

- [ ] **Step 6: `scripts/check-dist.mjs`.** `web/dist/index.html` → `web/dist/equiset-v<sürüm>.html` olarak yeniden adlandır; `.sha256` yaz (`<özet>  equiset-v<sürüm>.html`); boyutu yazdır; > 5 MB → çıkış 1; > 3 MB → `::warning::` satırı; `AGFzbQ` sayısı ≠ 1 → çıkış 1. Kök `package.json`: `"build": "pnpm wasm && pnpm --filter @equiset/web build && node scripts/check-dist.mjs"`, `"test:e2e": "pnpm --filter @equiset/web exec playwright test"`.

- [ ] **Step 7: Doğrula.** `pnpm build` → çıkış 0, boyut ve `AGFzbQ: 1` yazdırılır. `pnpm --filter @equiset/web exec tsc --noEmit` temiz. `pnpm test:e2e` → üç tarayıcıda PASS. Ayrıca `web/dist` içindeki HTML'i Finder'dan çift tıklayıp Chrome ya da Safari'de "WASM: hazır" görüldüğünü kontrol et.

- [ ] **Step 8: Commit.** `git commit -m "feat(web): tek HTML, gömülü WASM ve Blob Worker el sıkışması"`

---

### Task 7 (Görev 7): Prototip akışı — dosya oku, tablo göster, Excel indir

**Files:**
- Create: `web/src/hatalar.ts`, `web/src/indir.ts`, `web/e2e/akis.spec.ts`
- Modify: `web/src/App.tsx`

**Interfaces:**
- Consumes: `WasmIstemcisi` (Görev 6), `InspectResult`/`CellView` tipleri (Görev 5), `testdata/*.xlsx`.
- Produces:

```ts
// hatalar.ts
export const HATA_MESAJLARI: Record<string, string> = {
  OKUNAMADI: 'Dosya okunamadı',
  BOS_DOSYA: 'Dosya boş',
  YAZILAMADI: 'Excel dosyası yazılamadı',
  BILINMEYEN: 'Beklenmeyen bir hata oluştu',
};
export function hataMetni(kod: string, ayrinti: string): string   // "Dosya okunamadı (OKUNAMADI): <ayrinti>"
// indir.ts
export function indirmeAdi(girdiAdi: string): string               // "equiset-onizleme-" + uzantısız ad + ".xlsx"
export function indir(baytlar: Uint8Array, ad: string): void       // Blob + createObjectURL + geçici <a download>, sonra revokeObjectURL
```

`data-testid`: `dosya-girdi` (`<input type="file" accept=".xlsx,.xls,.xlsb,.ods">`), `sayfa-baslik` (her sayfa için `Sayfa: <ad> (<rows> satır × <cols> sütun)`), `tablo` (önizleme tablosu, ilk satır `<th>`), `indir-dugmesi` (metin `Yeni Excel'i indir`), `hata-alani`. Hücre türü simgeyle de gösterilir (renk tek başına anlam taşımaz); simge seçimi serbest.

Yeni dosya seçildiğinde önceki tablo, sayfa başlıkları ve hata temizlenir; `input` değeri sıfırlanır ki aynı dosya yeniden seçilebilsin.

- [ ] **Step 1: Başarısız e2e testlerini yaz** (`akis.spec.ts`, Görev 6'nın fikstürüyle — ağ/CSP/sayfa hatası kontrolü her testte otomatik):

```ts
test('küçük dosya okunur, indirilir ve indirilen geri okunur', async ({ page }, info) => {
  await page.goto(htmlYolu);
  await expect(page.getByTestId('wasm-durum')).toHaveText('WASM: hazır');
  await page.getByTestId('dosya-girdi').setInputFiles(testdata('ornek-kucuk.xlsx'));
  await expect(page.getByTestId('sayfa-baslik')).toHaveText(['Sayfa: Katılımcılar (26 satır × 6 sütun)']);
  await expect(page.getByTestId('tablo').locator('th')).toHaveText(['Kimlik','Yaş','Cinsiyet','Öğrenim düzeyi','İl','Şube']);
  const [dl] = await Promise.all([page.waitForEvent('download'), page.getByTestId('indir-dugmesi').click()]);
  expect(dl.suggestedFilename()).toBe('equiset-onizleme-ornek-kucuk.xlsx');
  const yol = info.outputPath('indirilen.xlsx'); await dl.saveAs(yol);
  await page.getByTestId('dosya-girdi').setInputFiles(yol);
  await expect(page.getByTestId('sayfa-baslik')).toHaveText([/^Sayfa: Önizleme \(20 satır × 6 sütun\)$/, /^Sayfa: Parametreler /]);
  await expect(page.getByTestId('tablo').locator('th')).toHaveText(['Kimlik','Yaş','Cinsiyet','Öğrenim düzeyi','İl','Şube']);
});
test('Excel olmayan dosya OKUNAMADI, ardından geçerli dosya çalışır', async ({ page }) => {
  // setInputFiles({ name: 'not.xlsx', mimeType: 'application/octet-stream', buffer: Buffer.from('bu bir excel dosyası değil') })
  // hata-alani /OKUNAMADI/ içerir; sonra ornek-kucuk.xlsx → hata-alani gizli/boş, tablo görünür
});
test('sıfır baytlık dosya BOS_DOSYA', async ({ page }) => { /* buffer: Buffer.alloc(0) → /BOS_DOSYA/ */ });
test('ilk sayfası boş dosya iki sayfayı gösterir ve dışa aktarılır', async ({ page }) => {
  // cok-sayfali.xlsx → sayfa-baslik ['Sayfa: Boş (0 satır × 0 sütun)', /^Sayfa: Veri /]; indir-dugmesi download olayı üretir
});
test('Türkçe ve boşluklu dosya adı indirme adında korunur', async ({ page }) => {
  // ornek-kucuk.xlsx baytları name: 'Öğrenci listesi ş.xlsx' ile → suggestedFilename 'equiset-onizleme-Öğrenci listesi ş.xlsx'
});
test('ikinci dosya ilk dosyanın tablosunu değiştirir', async ({ page }) => {
  // ornek-kucuk.xlsx sonra turkce-basliklar.xlsx → th'ler ikinci dosyanın başlıkları; tek bir tablo var
});
```

`turkce-basliklar.xlsx`'in başlıklarını testte sabit liste olarak yaz (Görev 2'de seçilenler).

- [ ] **Step 2: Düştüğünü gör.** `pnpm build && pnpm test:e2e` → `akis.spec.ts` FAIL, `baslangic.spec.ts` PASS.

- [ ] **Step 3: `hatalar.ts`, `indir.ts`, `App.tsx` akışını uygula.** Dosya `File.arrayBuffer()` ile okunur. `incele` için ve `disaAktar` için ayrı kopyalar gönderilir (transfer edilen tampon ana sayfada boşalır). `olusturma` = `Date.now()`.

- [ ] **Step 4: Testleri çalıştır.** `pnpm build && pnpm test:e2e` → üç tarayıcıda tüm testler PASS.

- [ ] **Step 5: Commit.** `git commit -m "feat(web): dosya oku, önizle ve Excel indir"`

---

### Task 8 (Görev 8): CI iş akışı ve yerel CI betiği

**Files:**
- Create: `.github/workflows/ci.yml`, `scripts/ci-yerel.sh`
- Modify: kök `package.json` (`"ci:yerel": "bash scripts/ci-yerel.sh"`), `README.md`

**Interfaces:**
- Consumes: tüm önceki betikler.

- [ ] **Step 1: `scripts/ci-yerel.sh`.** CI ile aynı sırayı çalıştırır, ilk hatada durur:
  1. `cargo fmt --check`
  2. `cargo clippy --workspace --all-targets -- -D warnings`
  3. `cargo test --workspace --locked`
  4. `bash scripts/check-core-deps.sh`
  5. `cargo run -p equiset-testdata-gen --locked` ve `test -z "$(git status --porcelain testdata/)"`
  6. `pnpm install --frozen-lockfile`
  7. `pnpm build`
  8. `pnpm --filter @equiset/web exec tsc --noEmit`
  9. `pnpm test:e2e`

- [ ] **Step 2: Yerelde çalıştır.** `pnpm ci:yerel` → çıkış 0.

- [ ] **Step 3: `ci.yml`.**
  - Tetikleyiciler: `push`, `pull_request`. Ortam: `ubuntu-latest` yerine sabit `ubuntu-24.04`.
  - Adımlar:
    1. `actions/checkout`, ardından `tools.env`'yi `$GITHUB_ENV`'e oku.
    2. Rust toolchain'i `rust-toolchain.toml`'dan kur.
    3. `cargo install wasm-pack --locked --version $WASM_PACK_VERSION`.
    4. binaryen `$BINARYEN_VERSION` sürüm arşivini indir ve PATH'e ekle.
    5. `actions/setup-node`'u `.nvmrc` ile kur; `corepack enable`.
    6. Playwright tarayıcılarını `--with-deps` ile kur.
    7. Ardından Step 1'deki 1–9 adımlarını sırayla çalıştır (tercihen doğrudan `pnpm ci:yerel`).
  - Yapıtlar: `web/dist/equiset-v*.html` ve `.sha256` (`retention-days: 14`), başarısızlıkta `web/test-results` (`retention-days: 14`).
  - Önbellek (cargo, pnpm, Playwright) serbest. Eylem sürümleri en son ana sürüme sabitlenir.

- [ ] **Step 4: Sözdizimini doğrula.** `actionlint` kuruluysa temiz çıkmalı; değilse gerçek doğrulama Görev 9'daki ilk çalıştırmadır.

- [ ] **Step 5: README'yi güncelle** (CI, `pnpm ci:yerel`, yapıtlar).

- [ ] **Step 6: Commit.** `git commit -m "ci: GitHub Actions ve yerel CI betiği"`

---

### Task 9 (Görev 9): GitHub deposu ve ilk yeşil CI

**Files:** yok (dış eylem).

- [ ] **Step 1: Görünürlüğü sor.** Kullanıcıya "Equiset GitHub deposu açık (public) mı gizli (private) mi olsun?" diye sor; yanıt gelmeden devam etme.

- [ ] **Step 2: Oluştur ve gönder.** `gh auth status` başarılı olmalı; ardından `gh repo create equiset --<public|private> --source . --remote origin --push`.

- [ ] **Step 3: CI'ı izle.** `gh run watch --exit-status` → başarı. Düşerse `gh run view --log-failed` ile nedeni bul, düzelt, commit edip gönder; yeşil olana kadar tekrarla. Yapıtın (`equiset-v0.0.1.html`) yüklendiğini `gh run view` ile doğrula.

---

### Task 10 (Görev 10): Elle kontrol listesi

**Files:**
- Create: `docs/faz0-kontrol.md`

- [ ] **Step 1: Dosyayı yaz.** İçerik:
  - Amaç: bir paragraf.
  - Dosyanın nereden alınacağı: CI yapıtı ve `.sha256` ile doğrulama komutları. Windows için `certutil -hashfile equiset-v0.0.1.html SHA256`, macOS için `shasum -a 256`.
  - Her satırda denenecek adımlar. Spec §5.9'daki sırayla: aç → WASM hazır → `ornek-kucuk.xlsx` seç → tablo → indir → indirileni geri yükle → bozuk dosya hatası; sonuç dosyasının Excel'de açılması.
  - Spec §5.9'daki zorunlu satır tablosu ve isteğe bağlı satırlar. Sütunlar: Tarayıcı, Sürüm, İşletim sistemi, Açılış yolu, Tarih, Deneyen, Sonuç (geçti/kaldı), Modül deneyi, CSP, Notlar; sonuç hücreleri boş.
  - "CSP bulguları" ve "Modül aktarımı deneyi bulguları" bölümleri. Görev 6'da bir gevşetme yapıldıysa buraya işlenir. Playwright sonuçları da üç tarayıcı için buraya yazılır (CI çalıştırma bağlantısıyla).
  - "Geçici çözümler" bölümü (başarısız satır olursa kılavuza taşınacak talimat).

- [ ] **Step 2: Commit.** `git commit -m "docs: Faz 0 elle kontrol listesi"`

- [ ] **Step 3: Kullanıcıya devret.** Zorunlu satırların gerçek makinelerde doldurulmasını kullanıcıdan iste: Windows Edge'de yerel dosya, e-posta eki ve ağ paylaşımı; Windows Chrome; macOS Safari. macOS Safari satırı, bu makinede kullanıcı onayıyla birlikte doldurulabilir.

---

### Task 11 (Görev 11): Kullanıcı kılavuzu taslağı

**Files:**
- Create: `docs/kilavuz.md`

**Interfaces:**
- Consumes: `docs/plan.md` (Yöntem, Varsayılan ayarlar, Deney sonrası analiz, Riskler ve kararlar bölümleri) — sayılar ve kararlar oradan birebir alınır.

- [ ] **Step 1: Bölüm 1–8'i yaz.** Yapı ve kapsam spec §5.8'deki gibi.
  - Bölüm 2–5 tam metin, 6–7 iskelet ("Faz 1'de doldurulacak").
  - Okur akademisyendir. Formüller LaTeX değil düz metin ya da Unicode ile yazılır (M, χ²(K), p_a); dosya Markdown olarak okunabilmelidir.
  - Planla birebir uyması gereken sayılar:
    - p_a 0,05 / 0,01 / 0,001 ve 0,01 ön seçili
    - ortalama 20 / 100 / 1.000 çekim
    - azami çekim 1.000.000
    - SMD uyarı eşiği 0,1
    - nadir düzey eşiği %5
    - B = 2.000
  - Planda olmayan her yöntemsel öneri `> **Öneri — gözden geçirilecek:** …` bloğunda ve bir kaynakla yazılır.

- [ ] **Step 2: Planla tutarlılığı denetle.** Yukarıdaki her sayı için `grep -n` ile kılavuzda geçtiğini ve planla aynı olduğunu doğrula. "grup-atama" geçmez (`grep -c grup-atama docs/kilavuz.md` → 0).

- [ ] **Step 3: Commit.** `git commit -m "docs: kullanıcı kılavuzu taslağı"`

- [ ] **Step 4: Kullanıcıya devret.** "Öneri — gözden geçirilecek" bloklarının listesini kullanıcıya ver ve gözden geçirmesini iste. Bu, Faz 0 kapısının 4. maddesidir.

---

## Faz 0 kapısı (spec §6) — son kontrol

- [ ] GitHub Actions'taki son `main` çalıştırması yeşil (Görev 9).
- [ ] `docs/faz0-kontrol.md`'deki zorunlu satırlar dolu ya da her başarısız satır için kılavuzda geçici çözüm var (Görev 10).
- [ ] HTML boyutu raporlandı ve 5 MB'ın altında; 3 MB'ın üstündeyse Faz 1 için boyut notu `docs/faz0-kontrol.md`'ye yazıldı.
- [ ] Kılavuzun 2–5. bölümleri tam metin ve öneri blokları kullanıcı tarafından gözden geçirildi (Görev 11).
- [ ] Modül aktarımı deneyi ve CSP bulguları kontrol listesine yazıldı.
