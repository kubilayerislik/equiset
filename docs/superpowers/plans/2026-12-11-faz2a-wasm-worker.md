# Faz 2a: WASM, Worker ve bağlamalar — Uygulama planı

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Çekirdeğin atama yolunu (şema analizi → Allocator `new → step(n) → finish()` → sonuç xlsx'i) Worker içinden, ilerleme ve iptal mesajlarıyla, gerçek tek HTML derlemesinde çalışır hâle getirmek.

**Architecture:** Faz 0'ın el sıkışması (base64 gömülü WASM, ArrayBuffer devri, `initSync({ module })`) korunur; istemci "ready" öncesi komutları kuyruğa alır, başlatma hatasını ayrı mesajla bildirir. `crates/wasm` iki yeni bağlama ekler: `analyzeSheet` ve `Atayici` sınıfı (yapılandırma JSON metni olarak girer, çekirdeğin kendi serde biçimiyle). Worker atamayı süresi ölçülerek ayarlanan dilimlerle (hedef 50–100 ms) yürütür ve her dilimden sonra `MessageChannel` ile olay döngüsüne döner; iptal ayrı bir mesajdır. Sonuç dosyasına çekirdeğin ayrıştırıp kanonik biçimde yeniden yazdığı yapılandırma girer. Sınırı geçen JSON'ların TypeScript tipleri Rust tiplerinden ts-rs ile üretilir. Faz 0'ın `export` yolu kaldırılır; prototip ekranındaki indirme düğmesi, 2b'ye dek geçici bir "Örnek atama" düğmesiyle değişir.

**Tech Stack:** Rust 2024 (`equiset-core`, `equiset-wasm`: wasm-bindgen 0.2.130, tsify 0.5.8, serde-wasm-bindgen 0.6.5, serde_json; ts-rs yalnızca `ts` özelliği arkasında, tip üretimi için), TypeScript 7 + React 19, Vite 8 + vite-plugin-singlefile, Node yerleşik test koşucusu, Playwright 1.65.2.

**Spec:** `docs/faz2-kontrol-listesi.md` (proje sahibinin Faz 2 listesi ve 11 Aralık 2026 kararları — bağlayıcı), `docs/superpowers/specs/2026-12-09-faz0-iskelet-design.md` (el sıkışma, CSP, gömme), `docs/superpowers/specs/2026-12-10-faz1-cekirdek-design.md` (§5 çekirdek API'si, §5.8 sonuç dosyası), `docs/faz1a-ertelenenler.md` (Faz 2 maddeleri). Faz 2'nin ayrı bir tasarım belgesi yoktur; 2b ve 2c'den önce yazılacaktır. 2a'nın kararları bu planın "Plan kararları" bölümündedir.

## Global Constraints

- Hiçbir ağ isteği yapılmaz; CSP `default-src 'none'` ve `connect-src 'none'` korunur (`scripts/check-dist.mjs`).
- Çıktı tek HTML dosyası, `file://` ile açılır; WASM ana sayfada **bir kez** base64 olarak bulunur (`AGFzbQ` sayısı 1), Worker paketinde WASM yoktur.
- Worker `initSync({ module })` ile başlar; WASM baytları `ArrayBuffer` devriyle gönderilir. Devredilen tampon yeniden kullanılmaz: ikinci bir Worker için base64 yeniden çözülür.
- El sıkışma: Worker `hazir` ya da `baslatmaHatasi` gönderir; istemci `hazir` gelene kadar komutları kuyrukta tutar; `baslatmaHatasi` kullanıcıya Türkçe, anlaşılır bir iletiyle gösterilir.
- **Komut kuyruğu (proje sahibinin kararı, 11 Aralık 2026):** kuyruk yalnızca `hazir` öncesi komutlar içindir. Bir atama çalışırken yeni atama komutu kuyruğa alınmaz (istemci `IS_SURUYOR` ile reddeder; arayüz düğmeyi devre dışı bırakır). İptal ayrı bir mesajdır ve adım aralarında işlenir.
- Aynı girdi + aynı yapılandırma (tohum ve `created_at_unix_ms` dahil) + aynı sürüm = bayt düzeyinde aynı sonuç xlsx'i; tarayıcıdaki sonuç, işin kaç dilime bölündüğünden ve iptal/yeniden çalıştırmadan bağımsızdır.
- Çekirdek saati okumaz; `created_at_unix_ms` yapılandırmayla gelir (arayüz `Date.now()` ile doldurur). Üretim koduna test kancası eklenmez (2c'de zaman `page.clock` ile sabitlenecek).
- Tohum sınırdan **metin** olarak geçer (yapılandırma JSON'unda `"seed": "<ondalık>"`, `tohum_coz` kuralı); JS'te `number` olarak tutulmaz.
- `crates/core` WASM'a bağımlı değildir; panik yerine tipli hata; JS'e atılan her hata `{ kod, ayrinti }` biçimindedir ve `kod` çekirdeğin `CoreError::kod()` değeri ya da istemci kodlarından biridir.
- Arayüz metinleri Türkçe; gerçek katılımcı verisi depoya girmez.
- Bağımlılık sürümleri kilitli (`--locked`, `pnpm install --frozen-lockfile`). Tek yeni bağımlılık ts-rs'tir: `=` ile sabitlenir, en az iki haftalık bir sürüm seçilir, `equiset-core`'da isteğe bağlı `ts` özelliği arkasındadır ve WASM derlemesinde kapalı olduğu `scripts/check-core-deps.sh` ile denetlenir. Yeni npm bağımlılığı eklenmez.
- **Kanonik yapılandırma (proje sahibinin kararı, 11 Aralık 2026):** sonuç dosyasına tarayıcının gönderdiği JSON metni değil, çekirdeğin ayrıştırıp `serde_json` ile yeniden yazdığı yapılandırma girer. `AllocationConfig`, `ColumnSpec` ve `LevelMerge` `#[serde(deny_unknown_fields)]` taşır; bilinmeyen alan `GECERSIZ_YAPILANDIRMA` verir.
- **Üretilen tipler (proje sahibinin kararı):** sınırı geçen JSON'ların (yapılandırma, şema analizi, denge raporu, uyarılar, kriter) TypeScript tipleri elle yazılmaz; ts-rs ile Rust tiplerinden `web/src/tipler/cekirdek/` altına üretilir ve depoya girer (`web/src/generated/` git dışı olduğu için ayrı dizin). CI, üretimi yeniden koşup `git diff --exit-code` ile güncelliği denetler.
- **Dilimleme (proje sahibinin kararı):** dilim boyu sabit değildir; ölçülen süreye göre dilim başına 50–100 ms hedeflenir. Worker her dilimden sonra `MessageChannel` ile olay döngüsüne döner. Sonuç dilimlemeden bağımsızdır.

## Review Focus

1. **Hazır olmadan gönderilen komut:** sayfa açılır açılmaz (Worker henüz `hazir` demeden) dosya seçilirse istek kaybolmamalı, `hazir`dan sonra sırayla işlenmeli; başlatma başarısızsa kuyruktaki her istek aynı başlatma hatasıyla reddedilmeli (Görev 1 testleri).
2. **İptal yarışları ve gecikmesi:** iptal, son dilim kabul ettikten hemen sonra ya da hiç iş yokken gelirse istemci takılmamalı; iptal edilen işin sözü `IPTAL_EDILDI` ile reddedilmeli, ardından başlatılan yeni iş baştan ve aynı sonuçla bitmeli. Uzun bir atamada iptal birkaç yüz milisaniye içinde etkili olmalı (Görev 3 birim, Görev 4 uçtan uca testleri).
3. **Devredilmiş tampon:** aynı `ArrayBuffer` iki kez gönderilmeye çalışılırsa `ILETI_GONDERILEMEDI` ile temiz hata; ikinci Worker açılışında base64 yeniden çözülmeli (Görev 1 testleri).
4. **Bozuk yapılandırma JSON'u:** sayı olarak yazılmış tohum, zincirleme birleştirme, "Atanmadı" grup etiketi, bilinmeyen alanlar ve bilinmeyen enum değerleri — panik değil, `GECERSIZ_YAPILANDIRMA` (Görev 2 testleri).
5. **Excel sınırını aşan girdi hücresi:** 32.767 UTF-16 birimini aşan hücre ya da başlık, atama başladıktan sonra değil, çözümlemede `HUCRE_COK_UZUN` ile durmalı (Görev 2 testleri).

## Plan kararları (bu planda verilen; 2b tasarımında değiştirilebilir)

- **Yapılandırma sınırı:** `AllocationConfig` JS'ten **JSON metni** olarak geçer ve çekirdeğin `serde` biçimiyle çözülür. Gerekçe: tohum metin kuralı ve Parametreler'deki makine JSON'u zaten bu biçimi kullanır; aynı JSON hem sonuç dosyasına yazılan hem tarayıcının gönderdiği olur, 2c'nin bayt eşitliği testi yerel tarafta aynı metni okur.
- **Sonuç sınırı:** `finish` `{ xlsx: Uint8Array, rapor: string, uyarilar: string, kriter: string }` döner; üç metin alanı çekirdek tiplerinin (`BalanceReport`, `Vec<Uyari>`, `KriterOzeti`) `serde_json` yazımıdır ve TS'te Görev 2'nin ürettiği tiplerle ayrıştırılır.
- **Tip üreticisi seçimi: ts-rs.** tsify `wasm-bindgen`'e bağlı olduğu için çekirdeğe giremez; schemars + JSON şemasından TS üretimi bir npm aracı gerektirir. ts-rs saf Rust'tır, serde özniteliklerini (`rename`, `rename_all`, `tag`, `with`) okur ve yalnızca `ts` özelliği açıkken derlenir. `u64`/`i64` alanları JSON'da `number` olduğu için `#[ts(type = "number")]` ile işaretlenir; `seed` `#[ts(type = "string")]`.
- **Dilim boyu ölçülen süreden:** ilk dilim 1 çekim; sonraki dilim `n' = clamp(round(n × HEDEF_MS / gecen_ms), max(1, ⌊n/4⌋), 4n)`, `HEDEF_MS = 75`, `n' ≤ 1_000_000`; `gecen_ms` 0 ölçülürse `n' = 4n`. Böylece dilim birkaç adımda 50–100 ms bandına oturur, tek bir yavaş dilim boyu en çok dörtte birine indirir. Saat `performance.now()`'dır ve döngüye parametre olarak verilir (birim testinde sahte saat). Çekirdek saat okumaz; ölçüm yalnızca Worker'dadır ve sonucu etkilemez.
- **Olay döngüsüne dönüş:** `MessageChannel`'ın bir ucuna `postMessage`, öbür ucun `onmessage`'ında sonraki dilim (`setTimeout`'un iç içe çağrılarda 4 ms kıstırmasından kaçınır ve kuyruktaki `iptal` mesajı dilimler arasında işlenir).
- **İlerleme mesajları:** her dilimden sonra bir `ilerleme` mesajı (`cekim`, `enIyiM`, `kabul`).
- **Faz 0 `export` kaldırılır** (core `io/write.rs`, wasm `exportXlsx`, protokoldeki `disaAktar`). Prototip ekranındaki "Yeni Excel'i indir" düğmesi, 2b'ye dek geçici **"Örnek atama"** düğmesine dönüşür: seçili sayfanın önerilen rolleriyle, `n_t = n_c = ⌊N/2⌋`, eksik veri varsayılan yöntem; p_a seçimi (0,05 / 0,01 / 0,001, 0,01 ön seçili) ve tohum metin alanı (`"1"` ön dolu) vardır; `created_at_unix_ms = Date.now()` ile atama yapar, ilerlemeyi gösterir, "İptal" düğmesi sunar ve sonuç xlsx'ini indirir. Bu ekran Safari elle denetiminin de konusudur ve 2b'de tamamen değiştirilecektir.
- **Kontrol noktası:** Görev 1 bittiğinde yürütme durur; proje sahibi Safari'de `file://` ile elle denetim yapar (adımları yürütücü o anda hazırlar). Denetim geçince Görev 2'ye geçilir.

---

### Task 1: El sıkışma, komut kuyruğu ve başlatma hatası (gerçek derlemeyle)

**Files:**
- Modify: `web/src/protocol.ts`, `web/src/worker.ts`, `web/src/wasm-istemci-cekirdek.ts`, `web/src/wasm-client.ts`, `web/src/App.tsx`
- Test: `web/src/wasm-istemci-cekirdek.test.ts`, `web/e2e/baslangic.spec.ts`

**Interfaces:**
- Consumes: Faz 0 `IsciKanali`, `KanalAcici`, `wasmBaytlari()`.
- Produces:
  - `protocol.ts`: `Yanit` birleşimine `{ tur: 'baslatmaHatasi'; kod: string; ayrinti: string }` eklenir; Worker başlatma hatasını artık `hata` (id: null) ile değil bununla gönderir.
  - `WasmIstemcisi.olustur(ac?: KanalAcici | null, zamanAsimiMs?: number): WasmIstemcisi` — hemen döner (Worker açılır, `baslat` gönderilir).
  - `istemci.hazir: Promise<string>` — `hazir`da sürümle çözülür; başlatma hatasında `WasmIstemciHatasi` ile reddedilir.
  - `istemci.durum: 'baslatiliyor' | 'hazir' | 'kapali'`.
  - `istemci.incele(dosya)` vb. her istek: `hazir` öncesi çağrılırsa kuyruğa girer, `hazir`da sırayla gönderilir; başlatma başarısızsa kuyruktaki her istek başlatma hatasının kendisiyle reddedilir.
  - `WasmIstemcisi.baslat(...)` (Faz 0) korunur: `olustur` + `await hazir` sarmalayıcısı.
  - `ISTEMCI_HATA_KODLARI`'na `IS_SURUYOR`, `IPTAL_EDILDI` eklenir (Görev 3 kullanır).
  - `App.tsx`: hazır olma süresini (`performance.now()` farkı, ms, tamsayı) `data-testid="hazir-suresi"` öğesinde "Hazır olma süresi: N ms" olarak gösterir.

- [ ] **Step 1: Birim testlerini yaz** (`wasm-istemci-cekirdek.test.ts`, mevcut `SahteKanal` ile; `kendiligindenHazir = false` kullanarak):
  - `hazir_oncesi_istek_kuyruga_girer`: `olustur` → `incele(b1)`, `incele(b2)` → `gonderilenler` yalnızca `baslat` içerir → `ilet({tur:'hazir', surum:'0.1.0'})` → `gonderilenler.map(m=>m.tur)` `['baslat','incele','incele']`, id sırası 1, 2.
  - `baslatma_hatasi_kuyrugu_reddeder`: kuyrukta iki istek varken `ilet({tur:'baslatmaHatasi', kod:'WASM_BASLATILAMADI', ayrinti:'x'})` → `hazir` ve iki istek de `{kod:'WASM_BASLATILAMADI', ayrinti:'x'}` ile reddedilir; `kanal.kapatildi === true`; `durum === 'kapali'`.
  - `zaman_asimi_kuyrugu_reddeder`: `zamanAsimiMs = 10`, `hazir` yok → kuyruktaki istek `BASLATMA_ZAMAN_ASIMI` ile reddedilir.
  - `hazir_sonrasi_dogrudan_gonderilir`: `hazir`dan sonra `incele` kuyruğa girmeden hemen gönderilir.
  - `ikinci_acilis_yeni_tampon`: açıcı iki kez çağrılınca dönen iki `wasm` tamponu farklı nesnedir (`!==`) ve ilki devredildikten (ör. `structuredClone(t, {transfer:[t]})`) sonra ikincinin `byteLength`'i sıfır değildir.
  - Mevcut Faz 0 testleri (`baslat` sarmalayıcısıyla) değişmeden geçer.
- [ ] **Step 2: Çalıştır, başarısız olduğunu gör.** `pnpm --filter @equiset/web test:unit` → yeni testler FAIL.
- [ ] **Step 3: Uygula.** İstemcide `bekleyenKuyruk: { kur, aktar, coz, reddet }[]`; `hazir`da boşalt; `baslatmaHatasi`/zaman aşımı/Worker hatasında hepsini aynı hatayla reddet. Worker'da `initSync` istisnası → `baslatmaHatasi` (kod `WASM_BASLATILAMADI`, ayrıntı `hataMetni`). `App.tsx` `olustur` kullanır, `hazir` sözünü bekler, süreyi gösterir; başlatma hatası metni `hatalar.ts`'e Türkçe olarak eklenir: `WASM_BASLATILAMADI` → "Hesaplama modülü bu tarayıcıda başlatılamadı. Tarayıcınızı güncelleyip sayfayı yeniden açın."
- [ ] **Step 4: Birim testleri geçer.** `pnpm --filter @equiset/web test:unit` → PASS.
- [ ] **Step 5: e2e.** `baslangic.spec.ts`'e: `hazir-suresi` öğesi `/^Hazır olma süresi: \d+ ms$/` metnini taşır; WASM durumu "WASM: hazır". Gerçek derlemeyle koş: `pnpm build && pnpm --filter @equiset/web exec playwright test --project=chromium --project=webkit` → PASS (Firefox CI'da).
- [ ] **Step 6: Commit.** `feat(web): hazır öncesi komut kuyruğu ve ayrı başlatma hatası mesajı`

**Kontrol noktası:** Bu görevden sonra yürütme durur; Safari elle denetimi yapılır.

---

### Task 2: WASM bağlamaları — şema analizi ve `Atayici`; yapılandırma doğrulamaları

**Files:**
- Modify: `crates/wasm/src/lib.rs`, `crates/wasm/src/types.rs`, `crates/wasm/Cargo.toml` (serde_json normal bağımlılığa), `crates/core/Cargo.toml` (`ts` özelliği, `ts-rs` isteğe bağlı bağımlılık), `crates/core/src/config.rs` (`deny_unknown_fields`), sınırı geçen çekirdek tipleri (`config.rs`, `schema/suggest.rs`, `balance.rs`, `kriter.rs`, `uyari.rs`, `strata.rs` gerektiği kadar: `#[cfg_attr(feature = "ts", derive(ts_rs::TS))]`), `scripts/check-core-deps.sh` (`ts` özelliği WASM'da kapalı), `scripts/ci-yerel.sh` ve `.github/workflows/ci.yml` (tip üretimi + `git diff --exit-code`), `package.json` (`tipler` betiği), `crates/core/src/io/parse.rs`, `crates/core/src/error.rs`, `crates/core/src/rerand.rs` (yapılandırma doğrulaması `Allocator::new` başında) ya da doğrulamanın bulunduğu modül, `crates/core/src/encode/levels.rs`
- Create: `crates/core/tests/ts_tipleri.rs` (`#![cfg(feature = "ts")]`; ts-rs'in `export_all_to` ile `web/src/tipler/cekirdek/`'e yazar), `web/src/tipler/cekirdek/*.ts` (üretilmiş, depoda)
- Test: `crates/wasm/tests/atayici.rs` (yeni, yerel rlib testi), `crates/core/tests/yapilandirma.rs` (yeni), `crates/core/tests/` içindeki ilgili çözümleme testi

**Interfaces:**
- Consumes: `equiset_core::{analyze_sheet, Allocator, AllocationConfig, sonuc_yaz, tohum_coz, CoreError}`.
- Produces (JS adları):
  - `analyzeSheet(bytes: Uint8Array, sheet: string, headerRow: number): string` — `SheetSchema`'nın `serde_json` metni (sütun önerileri, ondalık çıkarımı, uyarılar).
  - `class Atayici { constructor(bytes: Uint8Array, configJson: string); step(maxDraws: number): IlerlemeView; kriter(): string; finish(): SonucView; free(): void }`
  - `IlerlemeView = { cekim: number; enIyiM: number; kabul: boolean }` (tsify).
  - `SonucView = { xlsx: Uint8Array; rapor: string; uyarilar: string; kriter: string }` (tsify; `xlsx` `serde_bytes` ile `Uint8Array`).
  - `finish` çağrıldıktan sonra nesne tüketilmiştir: ikinci `finish`/`step` `{kod:'GECERSIZ_DURUM'}` atar (panik değil).
  - Yeni `CoreError` kodları: `HUCRE_COK_UZUN { satir: u32, sutun: u32, uzunluk: u32 }` (UTF-16 birimi), `GECERSIZ_YAPILANDIRMA` ayrıntı metinleri genişler. Yeni wasm kodu: `GECERSIZ_DURUM`.
  - Sabit: `equiset_core::EXCEL_HUCRE_SINIRI = 32_767`.
  - Üretilen TS tipleri (`web/src/tipler/cekirdek/`): en az `AllocationConfig`, `ColumnSpec`, `LevelMerge`, `Role`, `OndalikAyirici`, `AcceptanceProb`, `MissingMethod`, `SheetSchema`, `ColumnSchema`, `BalanceReport` ve bağımlı tipleri, `Uyari`, `KriterOzeti`. Üretim komutu: `pnpm tipler` = `cargo test -p equiset-core --features ts --test ts_tipleri --locked`.

- [ ] **Step 1: Çekirdek testlerini yaz** (`crates/core/tests/yapilandirma.rs`):
  - `atanmadi_etiketi_reddedilir`: `group_labels = ("Atanmadı", "Kontrol")` ve `("Deney", "Atanmadı")` → `Allocator::new` `Err(CoreError::GecersizYapilandirma{..})`, `kod() == "GECERSIZ_YAPILANDIRMA"`.
  - `ayni_iki_etiket_reddedilir`: `("A", "A")` → aynı hata.
  - `zincirleme_birlestirme_reddedilir`: bir sütunda `merges = [{from:["a"],to:"b"},{from:["b"],to:"c"}]` → aynı hata.
  - `cakisan_birlestirme_reddedilir`: `[{from:["a"],to:"x"},{from:["a"],to:"y"}]` → aynı hata.
  - `sayi_tohum_json_reddedilir`: `"seed": 5` içeren JSON `serde_json::from_str::<AllocationConfig>` → `Err` (mevcut kural; gerileme testi).
  - `bilinmeyen_alan_reddedilir`: geçerli yapılandırma JSON'una üst düzeyde `"fazla": 1` eklenince ve ayrıca bir `columns` öğesine `"fazla": 1` eklenince → `Err`; wasm sınırında kod `GECERSIZ_YAPILANDIRMA`.
  - `bilinmeyen_enum_reddedilir`: `"p_a": "0.02"` → `Err`.
  - `uzun_hucre_cozumlemede_durur`: testte rust_xlsxwriter ile üretilen ve 32.768 UTF-16 birimlik (ör. `"é".repeat(32_768)`) bir hücre içeren sayfa → `parse_sheet` ya da `analyze_sheet` `Err(HucreCokUzun{satir: <Excel satırı>, sutun: <0 tabanlı>, uzunluk: 32768})`. Başlık için aynı test. Tam 32.767 birim → `Ok`. Vekil çiftli karakter (`"😀"` = 2 birim) sayımı test edilir.
- [ ] **Step 2: Wasm testlerini yaz** (`crates/wasm/tests/atayici.rs`, yerelde `cargo test -p equiset-wasm`; `Atayici`'nın Rust tarafı `JsValue` dışı bir iç çekirdek işlevle sınanır — bkz. Step 3):
  - `atayici_cekirdekle_ayni_bayt`: `testdata/ornek-kucuk.xlsx` ve `crates/core/tests/altin.rs`'teki `ornek_kucuk` yapılandırmasının JSON'u → iç `Atayici` ile `step(7)` döngüsü kabul edene dek → `finish().xlsx` == doğrudan `Allocator::new(..).step(u32::MAX); finish(); sonuc_yaz(..)` baytları; ayrıca SHA-256'sı `testdata/altin/1c-ornek_kucuk.json`'daki `xlsx_sha256` ile aynı.
  - `dilim_boyundan_bagimsiz`: `step(1)`, `step(2000)`, `step(u32::MAX)` ile üç koşu → aynı `xlsx`.
  - `kanonik_yapilandirma_yazilir`: aynı yapılandırma (a) kanonik `serde_json::to_string` metni, (b) alan sırası karıştırılmış, girintili, `\u0130` gibi kaçışlı bir metin olarak verilir → iki koşunun `xlsx` baytları aynıdır ve Parametreler'deki birleştirilmiş `yapilandirma_json_*` metninin `config` alanı (a)'nın kanonik yazımına eşittir.
  - `finish_sonrasi_gecersiz_durum`: ikinci `finish` → hata kodu `GECERSIZ_DURUM`.
  - `bozuk_json_gecersiz_yapilandirma`: `"{"` → `GECERSIZ_YAPILANDIRMA`.
  - `analiz_json_gidis_donus`: `analyzeSheet` iç işlevinin metni `serde_json::from_str::<SheetSchema>` ile geri okunur ve `equiset_core::analyze_sheet` sonucuna eşittir (`SheetSchema` `Deserialize` değilse eklenir).
- [ ] **Step 3: Çalıştır, başarısız olduğunu gör.** `cargo test -p equiset-core --test yapilandirma --locked; cargo test -p equiset-wasm --locked` → FAIL.
- [ ] **Step 4: Uygula.** Çekirdek: doğrulamalar `Allocator::new`'in başında (dosya okunmadan önce yapılandırma, okumadan sonra hücre uzunluğu); uzunluk `str::encode_utf16().count()` ile. Wasm: her bağlamanın mantığı `JsValue` içermeyen `pub(crate)`/`#[doc(hidden)] pub` iç işlevlerde (`atayici_yeni(&[u8], &str) -> Result<IcAtayici, WasmHata>` vb.); `#[wasm_bindgen]` sarmalayıcıları yalnızca dönüştürür. `free()` wasm-bindgen'in ürettiği yöntemdir. Yeni hata kodlarının Türkçe metinleri `web/src/hatalar.ts`'e eklenir: `HUCRE_COK_UZUN` → "{satir}. satırdaki bir hücre Excel'in hücre sınırını (32.767 karakter) aşıyor. Hücreyi kısaltıp dosyayı yeniden seçin." (ayrıntıdan satır alınamıyorsa satırsız biçim), `GECERSIZ_DURUM` → "Atama durumu geçersiz; lütfen atamayı yeniden başlatın."
- [ ] **Step 5: Tip üretimi.** `pnpm tipler` → `web/src/tipler/cekirdek/*.ts` oluşur; `tsc --noEmit` geçer. Kontrol: `ts_tipleri.rs`'te bir test, üretilen `AllocationConfig.ts`'te `seed: string` ve `created_at_unix_ms: number` geçtiğini doğrular. `ci-yerel.sh` ve `ci.yml` üretimden sonra `git diff --exit-code -- web/src/tipler/cekirdek` koşar; `check-core-deps.sh` `ts` özelliğinin WASM derlemesinde kapalı olduğunu denetler (test-helpers denetiminin yanına).
- [ ] **Step 6: Testler geçer.** `cargo test --workspace --locked` → PASS; `cargo clippy --workspace --all-targets -- -D warnings` (ayrıca `--features ts` ile), `cargo fmt --check`, `scripts/check-core-deps.sh` → temiz. Altın dosyalar değişmez (yapılandırma zaten struct'tan yazılıyordu; değişirse dur ve bildir).
- [ ] **Step 7: Derleme.** `pnpm build` → geçer; `check-dist` boyut sınırının altında; üretilen `equiset_wasm.d.ts` `Atayici`, `analyzeSheet`, `IlerlemeView`, `SonucView` içerir.
- [ ] **Step 8: Commit.** `feat(wasm): analyzeSheet ve Atayici bağlamaları; kanonik yapılandırma, üretilen TS tipleri, doğrulamalar`

---

### Task 3: Worker'da atama döngüsü, ilerleme ve iptal

**Files:**
- Modify: `web/src/protocol.ts`, `web/src/worker.ts`, `web/src/wasm-istemci-cekirdek.ts`
- Create: `web/src/atama-dongusu.ts` (Worker'dan bağımsız, sınanabilir döngü), `web/src/atama-dongusu.test.ts`
- Test: `web/src/wasm-istemci-cekirdek.test.ts`

**Interfaces:**
- Consumes: Görev 1 istemcisi; Görev 2 `Atayici`, `analyzeSheet`, `IlerlemeView`, `SonucView`.
- Produces:
  - `protocol.ts`:
    - `Istek` += `{ tur: 'analiz'; id: number; dosya: ArrayBuffer; sayfa: string; baslikSatiri: number }`, `{ tur: 'atamaBaslat'; id: number; dosya: ArrayBuffer; yapilandirma: string }`, `{ tur: 'iptal'; id: number }`.
    - `Yanit` += `{ tur: 'ilerleme'; id: number; cekim: number; enIyiM: number; kabul: boolean }`, `{ tur: 'atamaBitti'; id: number; xlsx: Uint8Array; rapor: string; uyarilar: string; kriter: string }`, `{ tur: 'iptalEdildi'; id: number }`.
  - `atama-dongusu.ts`: `export const HEDEF_MS = 75; export function sonrakiDilim(n: number, gecenMs: number): number` (Plan kararlarındaki formül); `export function atamaDongusu(a: AtayiciBenzeri, ilerle: (p: IlerlemeView) => void, iptalMi: () => boolean, ertele: (f: () => void) => void, saat: () => number): Promise<SonucView | 'iptal'>` — her dilimden önce `iptalMi()` bakar, `step(n)` süresini `saat` ile ölçer, `ilerle`, kabulse `finish()`; değilse `n = sonrakiDilim(n, gecen)` ve `ertele` ile sonraki dilim. `export function mesajKanaliErtele(): (f: () => void) => void` — `MessageChannel` tabanlı erteleyici. Hata/iptal/bitişte `free()` bir kez çağrılır. `AtayiciBenzeri = { step(n: number): IlerlemeView; finish(): SonucView; free(): void }`.
  - İstemci: `analiz(dosya, sayfa, baslikSatiri): Promise<string>`; `atamaBaslat(dosya: ArrayBuffer, yapilandirma: string, ilerleme: (p: { cekim: number; enIyiM: number; kabul: boolean }) => void): Promise<{ xlsx: Uint8Array; rapor: string; uyarilar: string; kriter: string }>`; `iptal(): void`; `get atamaSuruyor(): boolean`.
  - Kurallar: atama sürerken ikinci `atamaBaslat` → hemen `IS_SURUYOR` ile reddedilir (Worker'a gitmez). `iptal()` iş yoksa hiçbir şey yapmaz. İptal edilen işin sözü `IPTAL_EDILDI` ile reddedilir; `iptalEdildi` yanıtı gelene dek `atamaSuruyor` true kalır. `hazir` öncesi `atamaBaslat` Görev 1 kuyruğuna girer (kuyruk kuralı yalnızca "hazır öncesi"dir; kuyruktaki ikinci atama da `IS_SURUYOR` alır).
  - Worker: `iptal` mesajı geçerli işin `iptalMi` bayrağını kurar; döngü bir sonraki dilim sınırında durur ve `iptalEdildi` gönderir. `atamaBitti`'de `xlsx.buffer` devredilir.

- [ ] **Step 1: Döngü testlerini yaz** (`atama-dongusu.test.ts`, sahte `AtayiciBenzeri`: k'inci `step`te kabul eden; `ertele = queueMicrotask`):
  - `kabulde_finish_ve_free`: kabul 3. dilimde → `ilerle` 3 kez, `finish` 1, `free` 1, sonuç `finish`in döndürdüğü.
  - `iptal_dilim_sinirinda`: 2. dilimden sonra `iptalMi` true → `'iptal'`, `finish` 0, `free` 1, `step` 2 kez.
  - `step_hatasi_free_ve_red`: `step` `{kod:'AZAMI_CEKIM_ASILDI'}` atar → söz aynı nesneyle reddedilir, `free` 1.
  - `ilk_dilim_bir`: ilk `step` argümanı 1.
  - `sonraki_dilim_formulu` (`sonrakiDilim`): `(1, 0) → 4`; `(1000, 75) → 1000`; `(1000, 7.5) → 4000` (üst sınır 4n); `(1000, 750) → 250` (alt sınır n/4); `(1000, 150) → 500`; `(400_000, 1) → 1_000_000` (mutlak üst sınır); `(1, 1000) → 1`.
  - `dilim_hedefe_oturur`: çekim başına 0,05 ms süren sahte Atayici ve sahte saatle 20 dilim → son dilimlerin süresi 50–100 ms aralığında.
- [ ] **Step 2: İstemci testlerini yaz** (`SahteKanal`):
  - `ilerleme_cagrilir_ve_sonuc_cozulur`: `atamaBaslat` → iki `ilerleme` yanıtı → `ilerleme` geri çağrısı 2 kez → `atamaBitti` → söz `{xlsx, rapor, uyarilar, kriter}` ile çözülür; `atamaSuruyor` false.
  - `ikinci_atama_is_suruyor`: ilk sürerken ikinci → `IS_SURUYOR`, `gonderilenler`de tek `atamaBaslat`.
  - `iptal_mesaji_ve_red`: `iptal()` → `gonderilenler` son öğe `{tur:'iptal', id}`; `iptalEdildi` gelince söz `IPTAL_EDILDI` ile reddedilir; ardından yeni `atamaBaslat` kabul edilir.
  - `is_yokken_iptal_sessiz`: `iptal()` hiçbir mesaj göndermez.
  - `kabul_sonrasi_gelen_iptal`: `iptal()` gönderildikten sonra Worker `atamaBitti` gönderirse söz sonuçla çözülür (iş bitmişti); sonradan gelen `iptalEdildi` yok sayılır.
  - `worker_coker_atama_reddedilir`: atama sürerken `cok('x')` → `WORKER_HATASI`.
- [ ] **Step 3: Çalıştır, başarısız olduğunu gör.** `pnpm --filter @equiset/web test:unit` → FAIL.
- [ ] **Step 4: Uygula.** Worker'da tek geçerli iş (`{ id, iptal: boolean }`); `atamaDongusu(new Atayici(...), ..., mesajKanaliErtele(), () => performance.now())`. `analiz` → `analyzeSheet`. İstemci tarafındaki sonuç metinleri üretilen tiplerle (`BalanceReport`, `Uyari[]`, `KriterOzeti`) ayrıştırılmaz; ham metin olarak döner, ayrıştırma çağırana (2b) kalır — ancak `AtamaSonucu` tipi alanların hangi üretilmiş tipe karşılık geldiğini JSDoc'ta belirtir.
- [ ] **Step 5: Testler geçer.** `pnpm --filter @equiset/web test:unit` → PASS; `pnpm build` → geçer.
- [ ] **Step 6: Commit.** `feat(web): Worker'da dilimli atama döngüsü, ilerleme ve iptal`

---

### Task 4: Faz 0 `export`'unun kaldırılması ve geçici "Örnek atama" ekranı; uçtan uca testler

**Files:**
- Modify: `crates/testdata-gen/src/` (`--iptal-girdisi <yol>` alt komutu ve `T_IPTAL` testi), `web/playwright.config.ts` (`globalSetup`), `crates/core/src/io/write.rs` (`export`, `ExportMeta`, `SHEET_PREVIEW`, `SHEET_PARAMS` ve testleri kaldırılır; `io/mod.rs`, `lib.rs` yeniden dışa aktarımları), `crates/core/tests/testdata.rs` (export testleri), `crates/wasm/src/lib.rs` (`exportXlsx` kaldırılır), `web/src/protocol.ts` (`disaAktar` kaldırılır), `web/src/wasm-istemci-cekirdek.ts` (`disaAktar` kaldırılır), `web/src/App.tsx`, `web/src/indir.ts` (indirme adı `equiset-sonuc-<girdi adı kökü>.xlsx`), `docs/faz1a-ertelenenler.md`, `docs/kilavuz.md` yalnızca prototip ekranından söz ediyorsa
- Create: `web/src/ornek-yapilandirma.ts`, `web/src/ornek-yapilandirma.test.ts`
- Test: `web/e2e/akis.spec.ts`, `web/src/indir.test.ts`

**Interfaces:**
- Consumes: Görev 3 istemcisi (`analiz`, `atamaBaslat`, `iptal`, `atamaSuruyor`), `incele`.
- Produces:
  - `ornekYapilandirma(analizJson: string, girdi: { ad: string; sayfa: string; baslikSatiri: number }, simdiMs: number): string` — `AllocationConfig` JSON metni: önerilen rollerin hepsi, `merges: []`, `ondalik_ayirici: "otomatik"` (analiz sütunu belirsiz bulduysa `"nokta"`), `n_t = n_c = ⌊N/2⌋` (N = analiz JSON'undaki `n_rows`), `group_labels: ["Deney","Kontrol"]`, p_a 0,01, eksik veri varsayılanı, `seed: "1"`, `created_at_unix_ms: simdiMs`. Serde alan adları ve enum yazımları çekirdeğin `AllocationConfig` biçimiyle aynıdır (uygulayıcı çekirdekteki `serde` özniteliklerinden okur).
  - `App.tsx` prototip ekranı: "Yeni Excel'i indir" yerine `data-testid="ornek-atama"` düğmesi ("Örnek atama"); çalışırken düğme devre dışı, `data-testid="ilerleme"` "Çekim: N" metni, `data-testid="iptal"` düğmesi ("İptal"); bitince sonuç indirilir ve `data-testid="atama-durum"` "Atama tamamlandı (N çekim)" ya da iptalde "Atama iptal edildi" gösterir; hata `hatalar.ts` metniyle.

- [ ] **Step 1: Birim testi** (`ornek-yapilandirma.test.ts`): `ornek-kucuk.xlsx`'in analiz JSON'u yerine elle yazılmış küçük bir analiz JSON'u (iki sütun: kimlik + sayısal, `n_rows: 25`) ile → çıktı `JSON.parse` edilir: `seed === "1"` (metin), `n_t === n_c === 12` (N = 25 → 12), `group_labels` `["Deney","Kontrol"]`, `created_at_unix_ms === simdiMs`.
- [ ] **Step 2: e2e'yi güncelle** (`akis.spec.ts`):
  - `küçük dosyada örnek atama sonuç xlsx'ini indirir`: `ornek-kucuk.xlsx` seç → "Örnek atama" → indirme `equiset-sonuc-ornek-kucuk.xlsx` → indirilen dosya aynı sayfada seçilince `sayfa-baslik` öğeleri sırasıyla "Atama", "Denge raporu", "Parametreler" sayfa adlarını içerir.
  - `aynı girdi aynı tohum aynı bayt (aynı sayfada iki koşu)`: `page.clock.setFixedTime(1_700_000_000_000)` ile iki kez örnek atama → iki indirmenin SHA-256'sı aynı. (Yerel çekirdekle bayt eşitliği 2c'dedir.)
  - `uzun atama birkaç yüz ms içinde iptal edilir`: girdi, e2e'nin `globalSetup`'ında `cargo run -q -p equiset-testdata-gen -- --iptal-girdisi <test-results altında yol>` ile üretilen ve depoya girmeyen `iptal-uzun.xlsx`'tir (20.000 kişi × 100 sayısal sütun; testdata-gen'e yeni alt komut). p_a 0,001 ve tohum `T_IPTAL`. `T_IPTAL`, yerel çekirdekte bu girdiyle **en az 3.000 çekim** gerektiren bir tohumdur; değeri ve bu özelliği `crates/testdata-gen` içindeki bir test sabitler (çekim sayısı rastgele değil, tohumla belirlenir; böylece test kararlıdır). Test: "Örnek atama" → `ilerleme` öğesi "Çekim: N" ile N > 0 gösterene dek bekle → "İptal"e bas ve zamanı al → "Atama iptal edildi" en geç 500 ms içinde görünür; düğme çalışırken `toBeDisabled()`; ardından `ornek-kucuk.xlsx` ile yeniden "Örnek atama" → "Atama tamamlandı" ve indirme gelir.
  - Faz 0'ın önizleme xlsx'ini indirip geri okuyan test kaldırılır; bozuk dosya ve Türkçe başlık testleri korunur.
- [ ] **Step 3: Çalıştır, başarısız olduğunu gör.** `pnpm build && pnpm --filter @equiset/web exec playwright test --project=chromium` → yeni testler FAIL.
- [ ] **Step 4: Uygula.** `export` ve bağlıları kaldır; `ornekYapilandirma` ve prototip ekranı. `scripts/check-core-deps.sh` ve `check-dist.mjs` değişmeden geçmeli.
- [ ] **Step 5: Tam yerel CI.** `pnpm ci:yerel` → geçer (yerelde açılamayan Firefox dışında; Firefox CI'da). `cargo test --workspace --locked` → PASS; altın dosyalar değişmez.
- [ ] **Step 6: Belgeler.** `docs/faz1a-ertelenenler.md`: `export` satırı "2a'da kaldırıldı (<commit>)"; ayrılmış etiket, birleştirme ve hücre uzunluğu satırları "2a'da yapıldı (<commit>)". `docs/faz2-kontrol-listesi.md`'de 2a'da kapanan maddelerin yanına "(2a)" notu.
- [ ] **Step 7: Commit.** `feat(web): Faz 0 export kaldırıldı; geçici örnek atama ekranı ve uçtan uca testler`

---

## Kontrol listesiyle eşleme (`docs/faz2-kontrol-listesi.md`)

| Madde | Yer |
| --- | --- |
| WASM bir kez base64, ArrayBuffer devri, `initSync({ module })` | Faz 0'da var; Görev 1 korur, `check-dist` denetler |
| El sıkışma ready/init-error, ready öncesi kuyruk, anlaşılır init-error | Görev 1 |
| Tek kopya devredilmez, ikinci Worker'da yeniden çözme | Görev 1 (`ikinci_acilis_yeni_tampon`) |
| Allocator new → step(n) → finish(); ilerleme ve iptal adım aralarında | Görev 2 (bağlama), Görev 3 (döngü, protokol, `MessageChannel`, ölçülen dilim), Görev 4 (500 ms iptal testi) |
| Kanonik yapılandırma, `deny_unknown_fields` (11 Aralık kararı) | Görev 2 |
| Sonuç JSON tiplerinin Rust'tan üretilmesi ve CI güncellik denetimi (11 Aralık kararı) | Görev 2 |
| Komut kuyruğu kararı (yalnız ready öncesi; iş sürerken yeni atama yok; iptal ayrı mesaj) | Görev 1, Görev 3 |
| Faz 0 `export` kaldırılır | Görev 4 |
| "Atanmadı" etiketi reddedilir | Görev 2 (çekirdek doğrulaması; arayüz iletisi 2b) |
| Aşırı uzun hücreler okuma sırasında | Görev 2 |
| Zincirleme/çakışan birleştirmeler (yapılandırma artık JSON'la geliyor) | Görev 2 |
| Safari `file://` elle denetimi, el sıkışma görevinden hemen sonra | Görev 1 kontrol noktası |
| Arayüzün beş adımı, ondalık ayırıcı seçimi, Türkçe metinlerin tamamı, denge tablosu, Love grafiği, klavye | 2b |
| Boyut ve hazır olma süresinin her derlemede kaydı, seyrek kategorik ölçümü | 2c (süre Görev 1'de ekranda gösterilir) |
| Playwright üç tarayıcı, elle denetim, tarayıcı = yerel bayt eşitliği (`page.clock`) | 2c (aynı sayfada bayt tekrarı Görev 4'te) |
