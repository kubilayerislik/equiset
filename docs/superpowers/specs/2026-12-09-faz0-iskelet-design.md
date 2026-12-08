# Equiset Faz 0: iskelet, file:// prototipi, test verisi ve kılavuz taslağı — tasarım

9 Aralık 2026 · Kaynak plan: `docs/plan.md`

## 1. Amaç ve neden

`docs/plan.md`'deki aracın en büyük teknik riski, tek HTML dosyasının file:// ile açıldığında tarayıcılar arasında farklı davranmasıdır. Faz 0 bu riski atama kodundan önce kapatır. Kanıtlanacak şey şu: tek bir HTML dosyası çift tıklanınca gömülü WASM'ı başlatır, Blob URL'den bir Worker açar, Worker'da Rust ile bir Excel dosyasını okur, yeni bir Excel yazar ve dosyayı indirtir. Bunun etrafına sonraki fazların üstüne kurulacağı iskelet (Cargo ve pnpm workspace'leri, CI), sentetik test verisi ve kullanıcı kılavuzunun ilk taslağı eklenir.

Prototip atılacak bir deneme değildir. Faz 1'in üstüne kurulacağı ince ama gerçek bir iskelettir: `io::read`, `io::write`, `inspect()`, `export()` ve Worker mesaj protokolü burada başlar, Faz 1'de genişletilir.

## 2. Hedefler, hedef dışı olanlar, anti-hedefler

**Hedefler**

1. Cargo workspace (`crates/core`, `crates/wasm`, `crates/testdata-gen`) ve pnpm workspace (`web/`) iskeleti.
2. GitHub Actions CI: Rust testleri, test verisinin belirlenimcilik kontrolü, `wasm-pack build`, web derlemesi, üç tarayıcıda file:// uçtan uca test, derlenmiş HTML'in yapıt olarak eklenmesi.
3. file:// prototipi: Chromium, Firefox ve WebKit'te otomatik; gerçek Safari ve Edge'de elle doğrulanmış.
4. `testdata/` için sentetik xlsx dosyalarını üreten bir Rust betiği.
5. `docs/kilavuz.md`: akademisyenlere yönelik kullanıcı kılavuzu taslağı.

**Hedef dışı (Faz 1–2)**

- Atama algoritması, kodlama, tabakalar, istatistik, analiz modu.
- Sütun türü tahmini (`schema`), metin olarak saklanmış sayıların yorumlanması.
- Gerçek sihirbaz arayüzü; ilerleme mesajları ve iptal.
- xls, xlsb ve ods test dosyaları (okuma kodu calamine sayesinde bunları zaten açabilir, ama test dosyası üretilmez).
- Altın dosya (beklenen çıktı) anlık görüntüleri.

**Anti-hedefler (teknik olarak çalışsa da başarısızlık sayılır)**

- Herhangi bir ağ isteği. Uçtan uca test bunu yakalamalıdır.
- Excel biçimini TypeScript'in bilmesi (JS'te bir xlsx kütüphanesi, ya da TS'te zip/XML ayrıştırma). Testlerde bile.
- WASM'ın HTML'e iki kez gömülmesi.
- Yalnızca bir geliştirme sunucusunda (http://) çalışıp file:// altında çalışmayan bir çözüm.
- Aynı komutla iki kez üretildiğinde bayt bayt farklı çıkan test dosyaları.
- Depoda gerçek katılımcı verisi ya da gerçek kişilere benzeyen adlar.

## 3. Kısıtlar

- Hiçbir ağ isteği yok; çıktı file:// ile açılan tek bir HTML dosyası.
- Excel okuma ve yazma Rust'ta: calamine ve rust_xlsxwriter (`wasm` özelliği).
- `crates/core` saf Rust'tır; `wasm-bindgen`'e ya da `web-sys`'e bağımlı değildir. `crates/wasm` ince bir bağlamadır.
- Arayüz React + TypeScript, derleme Vite + vite-plugin-singlefile.
- Aynı girdi + aynı tohum + aynı sürüm = bit düzeyinde aynı sonuç. Bağımlılıklar kilitlenir: `Cargo.lock` ve `pnpm-lock.yaml` depoya girer; Rust sürümü `rust-toolchain.toml` ile, pnpm sürümü `package.json` içindeki `packageManager` alanıyla, wasm-pack, binaryen (`wasm-opt`) ve Playwright sürümleri CI'da sabitlenir.
- Gerçek katılımcı verisi depoya girmez.
- Arayüz metinleri ve kılavuz Türkçe.
- Hedef HTML boyutu 5 MB'ın altı (plan). CI, HTML 5 MB'ı aşarsa düşer; 3 MB'ı aşarsa uyarı yazar ve bu durumda Faz 1 için sıkıştırılmış gömme (gzip + `DecompressionStream`) ya da calamine/rust_xlsxwriter özelliklerinin kırpılması planlanır. Faz 0'da sıkıştırma yapılmaz. *(Benim kararım.)*
- Belirlenimcilik ilkesi atama sonuçları ve üretilen dosyalar içindir; derlenmiş HTML'in farklı makinelerde bayt bayt aynı çıkması Faz 0'da aranmaz. `.sha256` yalnızca dağıtılan kopyanın bütünlük özetidir. Yine de Node sürümü (`.nvmrc` / `engines`) ve wasm-bindgen CLI sürümü sabitlenir, Rust derlemesinde `--remap-path-prefix` (ya da `trim-paths`) kullanılır; böylece `.wasm` içine geliştiricinin mutlak yolları (kullanıcı adı dahil) girmez. *(Benim kararım.)*

## 4. Yaklaşımlar ve seçimler

### 4.1 WASM'ın Worker'a ulaştırılması

| Yaklaşım | Artısı | Eksisi |
| --- | --- | --- |
| A) WASM, Worker koduna base64 gömülür; Worker `?worker&inline` ile yine base64 olarak HTML'e girer (plandaki ifade) | Worker kendine yeter | WASM iki kez kodlanır (~1,8×); 5 MB hedefi daha Faz 1'de tehlikeye girer |
| **B) WASM ana sayfaya bir kez gömülür; ana sayfa base64'ü çözer ve `ArrayBuffer`'ı devrederek (transfer) Worker'a yollar; Worker `initSync` ile başlar** | Tek kodlama (~1,33×); her tarayıcıda desteklenen temel mekanizmalar | Worker başlangıcı iki adımlı el sıkışma olur |
| C) Ana sayfa `WebAssembly.compile` yapar, `WebAssembly.Module` nesnesini Worker'a yollar | Worker derleme yapmaz | file:// opak kökeni + Blob Worker birleşiminde tarayıcılar arasında farklı davranabilir; kazanç birkaç ms |

**Seçilen: B.** C, prototipte yan deney olarak denenir; sonucu kontrol listesine yazılır ama başarısızlığı kapıyı düşürmez. Plandaki "WASM base64 olarak bir TypeScript modülüne gömülür" ifadesi geçerli kalır; değişen, o modülün Worker'da değil ana sayfada olmasıdır.

### 4.2 Test verisi üretimi

| Yaklaşım | Artısı | Eksisi |
| --- | --- | --- |
| **A) Yalnızca xlsx, Rust ile (`crates/testdata-gen`)** | Ek araç yok; belirlenimci; tek dil | xls/ods Faz 1'e kalır |
| B) xlsx Rust ile, xls/ods LibreOffice ile dönüştürülür | Kapsam tam | CI'da LibreOffice; dönüştürme çıktısı belirlenimci olmayabilir |
| C) Python + openpyxl | Tanıdık | İkinci dil ve kilit dosyası; xls/ods sorununu da çözmez |

**Seçilen: A.**

### 4.3 Faz 0 kapısı

| Yaklaşım | Artısı | Eksisi |
| --- | --- | --- |
| A) Yalnızca Playwright (Chromium, Firefox, WebKit) yeşil | Ucuz | WebKit ≠ Safari |
| **B) Playwright yeşil + gerçek Safari ve Edge'de elle kontrol listesi** | Gerçek tarayıcıda kanıt, düşük maliyet | Elle adım |
| C) Ayrıca CI'da macOS koşucusunda WebKit | Safari'ye daha yakın | Yavaş, pahalı |

**Seçilen: B.** Kullanıcıların çoğu Windows'ta olduğu için elle liste Windows Edge'in gerçek dağıtım yollarını (e-posta eki, ağ paylaşımı) da kapsar (5.9).

## 5. Tasarım

### 5.1 Depo düzeni

```text
equiset/
  Cargo.toml              workspace (members: crates/*), ortak [workspace.dependencies]
  Cargo.lock
  rust-toolchain.toml     Rust sürümü + wasm32-unknown-unknown hedefi
  package.json            kök; packageManager: pnpm@<sabit sürüm>; betikler
  pnpm-workspace.yaml     packages: [web]
  pnpm-lock.yaml
  crates/
    core/                 saf Rust kütüphanesi
    wasm/                 wasm-bindgen bağlamaları (cdylib)
    testdata-gen/         sentetik xlsx üreten ikili (publish = false)
  web/                    Vite + React + TS
    e2e/                  Playwright testleri
  testdata/               üretilmiş xlsx dosyaları + README.md
  docs/
    plan.md
    kilavuz.md
    faz0-kontrol.md
    superpowers/specs/…
  .github/workflows/ci.yml
  README.md               geliştirici kurulumu (Rust, wasm-pack, binaryen, corepack/pnpm, Playwright)
```

**Ad:** projenin ve ürünün adı **Equiset**'tir (proje sahibinin kararı; `docs/plan.md`'deki "grup-atama" adının yerine geçer). Dosya ve paket adları buna uyar:

| Öğe | Ad |
| --- | --- |
| Çıktı HTML | `equiset-v<sürüm>.html` (+ `equiset-v<sürüm>.html.sha256`) |
| Rust paketleri | `equiset-core` (`crates/core`), `equiset-wasm` (`crates/wasm`), `equiset-testdata-gen` (`crates/testdata-gen`) |
| WASM çıktısı | `equiset_wasm_bg.wasm` (wasm-bindgen'in paket adından türettiği ad) |
| npm paketleri | kök `equiset`, arayüz `@equiset/web` |
| Prototip indirme dosyası | `equiset-onizleme-<girdi adı>.xlsx` |

Dizin adları (`crates/core`, `crates/wasm`, `web/`) `CLAUDE.md`'deki gibi kalır. Faz 0 sürümü `0.0.1`. Tek sürüm kaynağı `crates/core/Cargo.toml`'daki sürümdür; web derlemesi bunu okur (nasıl okuyacağı derleyiciye bırakılmıştır). *(Benim kararım.)*

### 5.2 `crates/core`

Bağımlılıklar: calamine, rust_xlsxwriter (`wasm` özelliği açık değil; özelliği `crates/wasm` açar), serde (türev), thiserror.

**Modüller (Faz 0 kapsamı):**

- `io::read` — `fn inspect(bytes: &[u8]) -> Result<WorkbookInfo, CoreError>`. Baytları `Cursor` ile calamine'e verir (`open_workbook_auto_from_rs`), biçimi kendisi tanır. Dönen değer:
  - `sheets: Vec<SheetInfo>`; her sayfa için ad, satır ve sütun sayısı, ilk 20 satır.
  - Hücreler Faz 0'da ayrıştırılmadan, ham türüyle taşınır: `Cell = Empty | String(String) | Float(f64) | Int(i64) | Bool(bool) | DateTime(f64) | DateTimeIso(String) | DurationIso(String) | Error(String)`. calamine'in `Data` türünün her varyantı birine eşlenir; `CellErrorType` metne (`#DIV/0!` gibi) çevrilir. Metin olarak saklanmış sayıların yorumlanması `schema`'nın işidir (Faz 1); Faz 0 yalnızca türü olduğu gibi gösterir.
  - Başlık satırı seçimi Faz 0'da yoktur; ilk satır başlık kabul edilir.
- `io::write` — `fn export(info: &WorkbookInfo, meta: &ExportMeta) -> Result<Vec<u8>, CoreError>`. İki sayfalı bir xlsx yazar:
  - "Önizleme": okunan ilk sayfanın ilk 20 satırı, hücre türleri korunarak.
  - "Parametreler": araç sürümü, girdi dosyasının adı ve okunan sayfa sayısı. (SHA-256 Faz 1'de `params` ile gelir.)
  - Belge özelliklerindeki oluşturulma tarihi `ExportMeta`'dan gelir ve sabitlenebilir; böylece aynı girdi ve aynı meta her zaman aynı baytları verir. Bu, Faz 0'da bir Rust testiyle doğrulanır.
- `error` — `CoreError` (thiserror). Her varyantın kalıcı bir kodu vardır (`OKUNAMADI`, `BOS_DOSYA`, `YAZILAMADI` gibi); Türkçe mesaj eşlemesi arayüzde yapılır.

Tüm tipler `serde::Serialize`/`Deserialize` türetir. tsify türetmesi `core`'a konmaz (core WASM'dan bağımsız kalsın diye); `crates/wasm`, sınır tiplerini kendi içinde tanımlar ya da sarar. Sarma yöntemi derleyiciye bırakılmıştır, tek koşul: core'un bağımlılık ağacında `wasm-bindgen` olmamalıdır. CI bunu hem ana makine hedefinde hem `--target wasm32-unknown-unknown` ile `cargo tree -p equiset-core -i wasm-bindgen --edges normal` komutuyla kontrol eder; ikisi de boş çıkmalıdır.

**İstisna (Görev 3):** `--target wasm32-unknown-unknown` için komut boş çıkmaz; iki zincir vardır: `calamine → zip 9.9 → getrandom 0.4 (wasm_js) → wasm-bindgen` ve `calamine → cfb 0.17 → web-time 1 → js-sys → wasm-bindgen`. `zip`, wasm32 hedefinde `getrandom`'ı `wasm_js` özelliğiyle koşulsuz ister (`[target.'cfg(target_arch = "wasm32")'.dependencies]`); `cfb` ise `web-time`'ı koşulsuz bağımlılık olarak alır. İkisi de özellik seçimiyle kapatılamaz; kapatmanın tek yolu xls (cfb) ya da xlsx (zip) okumayı bırakmak ya da bağımlılıkları yamalamak olurdu, ikisi de kabul edilmez. `core`'un kendi kodu wasm-bindgen ya da JS API'lerini hiçbir yerde çağırmaz; bağımlılık yalnızca wasm32 derlemesinde, üçüncü taraf kütüphanelerin içindedir. Görev 4'te eklenen `rust_xlsxwriter → zip → getrandom → wasm-bindgen` yolu da aynı `zip` zincirinin ikinci ebeveynidir ve yeni bir uç zincir oluşturmaz. Ana makine hedefinde komut boş çıkar. CI'daki wasm32 denetimi bu iki zinciri bilinen istisna olarak kabul eder ve izin verilen kökler yalnızca `calamine` ile `rust_xlsxwriter`'dır; `core`'un doğrudan `wasm-bindgen` bağımlılığı olmadığı ve yeni zincir çıkmadığı doğrulanır. Bir bağımlılık bunu dolaylı olarak çekerse önce özellikleri kapatılır (örneğin `rand_chacha` varsayılan özellikler olmadan, `getrandom` olmadan; tohum her zaman dışarıdan verilir). Kaçınılmazsa istisna bu belgeye gerekçesiyle yazılır. *(Benim kararım.)*

**Testler:** her `testdata/*.xlsx` hatasız okunur ve ilk satırı beklenen başlıklarla eşleşir; `export` → `inspect` gidiş-dönüşü içeriği korur; aynı girdiyle iki `export` bayt bayt aynıdır; bozuk bayt dizisi `OKUNAMADI` döner, panik olmaz.

### 5.3 `crates/wasm`

`crate-type = ["cdylib", "rlib"]`; bağımlılıklar: equiset-core, wasm-bindgen, serde-wasm-bindgen, tsify (`js` özelliği). rust_xlsxwriter'ın `wasm` özelliği burada açılır.

Dışa açılanlar (planın WASM arayüzü tablosundaki adlarla):

- `inspect(bytes: &[u8]) -> Result<InspectResult, JsValue>`
- `export(bytes: &[u8], file_name: String, created_at_ms: f64) -> Result<Vec<u8>, JsValue>` — girdiyi yeniden okur ve dışa aktarır. (Faz 1'de imza `AllocationResult` alacak şekilde değişir; Faz 0'da girdi baytları yeterlidir.)
- `version() -> String`

Hatalar JS'e `serde-wasm-bindgen` ile serileştirilmiş `{ kod, ayrinti }` nesnesi olarak geçer (`JsError` yalnızca mesaj taşıdığı için kullanılmaz).

Derleme: `wasm-pack build crates/wasm --target web --release`, ardından sabit sürümlü `wasm-opt -Oz`. wasm-pack'in kendi wasm-opt adımı `[package.metadata.wasm-pack.profile.release] wasm-opt = false` ile kapatılır; aksi hâlde wasm-pack sabitlenmemiş bir binaryen indirir. Derleyici, wasm-pack'in bu yapılandırmayla kendi araç indirmesi yapmadığından emin olamazsa wasm-pack yerine `cargo build` + sabit sürümlü `wasm-bindgen` CLI kullanabilir.

### 5.4 `web/`

**Gömme ve başlangıç (yaklaşım B):**

1. Derleme sırasında `.wasm` ikilisi base64 olarak tek bir TS modülüne gömülür. Ne biçimde üretileceği (küçük bir betik, ya da Vite'ın `?inline` desteği) derleyiciye bırakılmıştır; koşul, ikilinin çıktıda tek kez ve yalnızca ana sayfa paketinde bulunmasıdır.
   - **Tuzak:** `--target web` yapıştırıcı kodu varsayılan başlatma yolunda `new URL('…_bg.wasm', import.meta.url)` içerir. Vite bu kalıbı görüp `.wasm`'ı Worker paketine de gömer. Bu yol kaldırılmalıdır: wasm-bindgen'in `--omit-default-module-path` seçeneği (wasm-pack bunu sunmuyorsa wasm-bindgen CLI doğrudan çağrılır) ya da yapıştırıcının derleme sonrası düzeltilmesi.
   - CI, derlenmiş HTML'de WASM sihirli baytlarının base64 karşılığının (`AGFzbQ`) tam bir kez geçtiğini kontrol eder.
2. Ana sayfa base64'ü `Uint8Array`'e çözer.
3. Worker `import Worker from './worker?worker&inline'` ile açılır; Vite onu Blob URL'den başlatır. Worker paketi WASM ikilisini içermez.
4. Ana sayfa `{ tur: 'baslat', wasm: ArrayBuffer }` mesajını `transfer` listesiyle gönderir. Worker `initSync({ module: bytes })` çağırır ve `{ tur: 'hazir', surum }` döner.
5. Yan deney (C): ana sayfa ayrıca `WebAssembly.compile` ile bir modül derleyip ikinci, geçici bir Worker'a `WebAssembly.Module` olarak yollar; sonucu ("destekleniyor" / hata adı) ekranda ve konsolda gösterir. Başarısızlığı uygulamayı etkilemez.

**Mesaj protokolü** (`web/src/protocol.ts`, ayrılmış birleşim tipi):

- Ana sayfa → Worker: `baslat`, `incele { id, dosya: ArrayBuffer }`, `disaAktar { id, dosya: ArrayBuffer, dosyaAdi, olusturma }`
- Worker → ana sayfa: `hazir`, `sonuc { id, veri }`, `hata { id, kod, ayrinti }`

Her istek bir `id` taşır; Faz 1'de `ilerleme` ve `iptal` aynı birleşime eklenir. Alan adları derleyiciye bırakılmıştır; yapı (ayrılmış birleşim, istek kimliği, transfer edilen `ArrayBuffer`) bağlayıcıdır. Mesajdaki veri tipleri tsify'ın ürettiği TS tiplerinden gelir; elle yazılmaz.

**Ekran (Türkçe, tek sayfa):**

```text
Equiset — Faz 0 prototipi            sürüm 0.0.1
WASM: hazır ✓   Modül aktarımı (deney): destekleniyor ✓

[ Excel dosyası seç ]  ornek-kucuk.xlsx

Sayfa: Katılımcılar (25 satır × 6 sütun)
┌────────────┬──────┬──────────┬───────────┐
│ Kimlik     │ Yaş  │ Cinsiyet │ Öğrenim … │   ← ilk 20 satır, hücre türü
│ (metin)    │(sayı)│ (metin)  │           │     simgeyle de gösterilir
└────────────┴──────┴──────────┴───────────┘

[ Yeni Excel'i indir ]   → equiset-onizleme-ornek-kucuk.xlsx
Hata durumunda: "Dosya okunamadı (OKUNAMADI): …"
```

Testlerin güvenebileceği sabit `data-testid` öznitelikleri konur (WASM durumu, tablo başlıkları, indirme düğmesi, hata alanı).

**İndirme:** `Blob` + `URL.createObjectURL` + geçici `<a download>`; tıklamadan sonra URL bırakılır.

**İçerik Güvenlik Politikası (CSP):** HTML'e `<meta http-equiv="Content-Security-Policy">` konur. En azından `connect-src 'none'` ve `default-src 'none'` içerir; çalışmak için gereken en dar izinler (`script-src 'unsafe-inline' 'wasm-unsafe-eval'`, `worker-src blob:`, `style-src 'unsafe-inline'`, `img-src data: blob:` gibi) prototipte deneyerek belirlenir ve üç tarayıcıda da geçmelidir. Amaç, "ağ isteği yok" kuralını tarayıcının kendisine de uygulatmak ve CSP'nin file:// altındaki farklarını Faz 0'da görmek. *(Benim kararım.)* Bir tarayıcıda CSP ile çalıştırılamıyorsa bu bulgu kontrol listesine yazılır ve CSP'nin hangi yönergesinin gevşetildiği belgelenir.

**Bilinen davranış:** Vite'ın inline Worker'ı Blob URL ile açılamazsa sessizce `data:` URL'ye düşer; `worker-src blob:` altında bu da engellenir. Yani bir Blob Worker hatası CSP hatası gibi görünebilir; kontrol listesi okunurken bu akılda tutulur.

**Derleme çıktısı:** `web/dist/equiset-v0.0.1.html` ve yanında `.sha256`. CI dosya boyutunu yazdırır.

### 5.5 Uçtan uca test (Playwright)

- Projeler: `chromium`, `firefox`, `webkit`. Sunucu yok; `page.goto('file://' + mutlakYol)`.
- **Ağ yasağı, üç katman:**
  1. `context.route('**/*', …)` ve `context.routeWebSocket` ile `file:`, `blob:` ve `data:` dışındaki her istek kaydedilir ve engellenir.
  2. CSP (`connect-src 'none'`) tarayıcı düzeyinde engeller. CSP'nin engellediği istekler yönlendiriciye ulaşmadığı için ihlaller ayrıca sayılır: `addInitScript` ile sayfaya, Worker'ın başına da uygulama kodunda, `securitypolicyviolation` olay dinleyicisi eklenir ve ihlaller `window`'da bir diziye toplanır. Konsol metni eşleştirilmez, çünkü biçimi tarayıcıya göre değişir.
  3. Sayfa hataları (`pageerror`) toplanır.
  Test sonunda üç liste de boş olmalıdır. Worker'dan çıkan isteklerin yakalanması Chromium dışında tutarsız olabileceği için asıl güvence CSP'dir; yönlendirici ek katmandır.
- **Akış:**
  1. "WASM: hazır" görünür.
  2. `setInputFiles` ile `testdata/` içindeki küçük dosya yüklenir; başlıklar (Türkçe karakterler dahil) ve satır sayısı beklenenle aynıdır.
  3. İndirme düğmesi tıklanır, `waitForEvent('download')` ile dosya diske kaydedilir.
  4. **Gidiş-dönüş doğrulaması:** indirilen dosya aynı sayfaya tekrar yüklenir; sayfa "Önizleme" ve "Parametreler" sayfalarını ve beklenen başlıkları göstermelidir. Böylece indirilen baytlar da Rust ile doğrulanmış olur ve test kodu xlsx biçimini bilmek zorunda kalmaz.
  5. Bozuk bir dosya yüklenince hata alanı `OKUNAMADI` kodunu gösterir.
- Yan deney (C) sonucu test çıktısına not olarak yazılır, başarısızlık sayılmaz.

### 5.6 CI (`.github/workflows/ci.yml`)

Her push ve pull request'te, Ubuntu koşucusunda:

1. **rust:** `cargo fmt --check`, `cargo clippy --workspace -- -D warnings`, `cargo test --workspace --locked`, core'da `wasm-bindgen` olmadığının kontrolü.
2. **testdata:** `cargo run -p equiset-testdata-gen --locked` → `git status --porcelain testdata/` boş olmalıdır (değişen ve yeni eklenen dosyaları birlikte yakalar).
3. **wasm:** sabit sürümlü araçlarla derleme (5.3); `.wasm` boyutu yazdırılır.
4. **web:** `pnpm install --frozen-lockfile`, tip kontrolü, `pnpm build`.
5. **e2e:** sabit Playwright sürümü ve tarayıcıları; üç proje. Başarısızlıkta iz (trace) yapıt olarak eklenir.
6. **yapıt:** `equiset-v0.0.1.html` ve `.sha256` yüklenir; HTML boyutu ve tek gömme kontrolü (5.4) burada yapılır.

Önbellek ve iş bölümü (tek iş mi, bağımlı işler mi) derleyiciye bırakılmıştır. Yerelde de aynı adımları çalıştıran kök betikler (`pnpm ci:yerel` gibi) bulunur.

**GitHub deposu Faz 0'da açılır** (proje sahibinin kararı). Depo oluşturma planın bir adımıdır; görünürlüğü (açık/gizli) oluşturma anında proje sahibine sorulur. Gizli depo varsayılırsa Actions dakikaları sınırlıdır; e2e işi bu yüzden tek koşucuda üç tarayıcıyı sırayla çalıştırır ve yapıtlar kısa süre (örneğin 14 gün) saklanır. *(Benim kararım.)* Kapıdaki "CI yeşil" şartı GitHub Actions'taki çalıştırma ile değerlendirilir.

### 5.7 `crates/testdata-gen`

`cargo run -p equiset-testdata-gen` komutu `testdata/` içine yaklaşık 10 xlsx dosyası yazar ve `testdata/README.md`'yi (dosya → sınadığı durum tablosu) üretir ya da günceller.

- Veri sabit bir tohumla (`rand_chacha`, sürümü kilitli) üretilir. Adlar "Katılımcı 001" biçimindedir; gerçek kişi adı yoktur.
- Belge özelliklerindeki oluşturulma tarihi sabitlenir; iki çalıştırma bayt bayt aynı dosyayı verir.
- Dosyalar depoya işlenir; CI yeniden üretip karşılaştırır.

Önerilen dosyalar (adlar ve kesin içerik derleyiciye bırakılmıştır, kapsam bağlayıcıdır):

| Dosya | Sınadığı durum |
| --- | --- |
| `ornek-kucuk.xlsx` | 25 satır, temiz; prototipin ve e2e testinin girdisi; Türkçe başlıklar (Yaş, Öğrenim düzeyi, İl, Şube…) |
| `turkce-basliklar.xlsx` | ğ, ı, İ, ş, ç, ö, ü; başlıkta boşluk ve noktalama |
| `bos-satirlar.xlsx` | araya serpiştirilmiş ve sonda boş satırlar |
| `metin-sayilar.xlsx` | metin olarak saklanmış sayılar (baştaki sıfır, "12" gibi) |
| `ondalik-virgul.xlsx` | "3,5" gibi metin değerler ve gerçek sayılar karışık |
| `birlesik-hucreler.xlsx` | başlıkta ve gövdede birleştirilmiş hücreler |
| `sabit-ve-bos-sutun.xlsx` | tek değerli sütun, tamamen boş sütun, tek düzeyli kategorik |
| `yinelenen-kimlik.xlsx` | aynı kimlik iki kez |
| `cok-duzeyli.xlsx` | 40 düzeyli kategorik |
| `cok-sayfali.xlsx` | birden çok sayfa; ilki boş |
| `buyuk-1000.xlsx` | 1.000 satır × 15 sütun (Faz 1 performans ölçümü için hazır dursun) |

### 5.8 `docs/kilavuz.md`

Okur: aracı kullanacak akademisyenler. Yöntem dili rahatça kullanılabilir, ama her kavram kılavuzun içinde, kaynağıyla birlikte açıklanır. Kavram açıklamaları ayrı bir dosyada değil, bu dosyadadır.

Taslak bölümleri:

1. **Araç ne yapar, ne yapmaz.** İki gruplu atama, verinin bilgisayardan çıkmaması, v1'in kapsamı.
2. **Temel kavramlar.** Rastgele atama; yeniden rastgeleleme (Morgan ve Rubin, 2012); Mahalanobis uzaklığı ve neden ortalama farklarını tek sayıda topladığı; M'nin yaklaşık χ²(K) dağılımı ve eşik a; kabul olasılığı p_a; tabakalama ve orantılı paylaştırma; SMD ve 0,1 eşiği; p-değerinin denge raporundaki ikincil rolü; tohum ve yeniden üretilebilirlik; randomizasyon testi (kısa, analiz modu için ileri bağlantı).
3. **p_a seçimi.** 0,05 / 0,01 / 0,001; ortalama çekim sayıları (20 / 100 / 1.000); denge ile hesap süresi arasındaki ödünleşim; analizde değiştirilemeyeceği; varsayılanın neden 0,01 olduğu.
4. **Eksik veri yöntemleri.** Ortalama + eksik göstergesi (varsayılan) ve eksik satırları dışarıda bırakma; her birinin örneklem ve genellenebilirlik açısından sonucu; ne zaman hangisinin seçileceğine dair öneri; seçimin Parametreler sayfasına yazılması.
5. **"Her çalışma için bir kez çalıştır" kuralı.** Beğenilmeyen atamanın yeni tohumla tekrarlanmasının neden seçim yanlılığı doğurduğu; ayarların çalıştırmadan önce sabitlenmesi (ön kayıt önerisi); tohumun ve çalıştırma zamanının Parametreler sayfasında kaydı; hata yapıldığında ne yapılacağı ve nasıl raporlanacağı.
6. **Sonuç dosyası ve Parametreler sayfası.** Üç sayfanın içeriği; yeniden üretim için hangi sürümün gerektiği; SHA-256 ile doğrulama.
7. **Kullanım adımları.** Sihirbaz adımlarının başlıkları; ayrıntısı "Faz 1'de doldurulacak" notuyla boş bırakılır.
8. **Kaynaklar.** Morgan ve Rubin (2012); Li, Ding ve Rubin (2018); gerekiyorsa eksik veri için bir kaynak.

Bölüm 2–5 Faz 0'da tam metin olarak yazılır; 6–7 iskelet olarak kalır. Planla çelişen bir ifade yazılmaz. Planda olmayan yöntemsel öneriler (eksik veri yönteminin ne zaman seçileceği, hata sonrası ne yapılacağı, varsayılanın neden 0,01 olduğu) yazılır ama kaynağıyla birlikte ve `> **Öneri — gözden geçirilecek**` notuyla işaretlenir; bu notları proje sahibi onaylar. Onaylanmamış not kalsa bile bölüm "tam metin" sayılır, ama kapı için notların gözden geçirilmiş olması gerekir. *(Benim kararım.)*

### 5.9 `docs/faz0-kontrol.md`

Elle test listesi. Her satır: tarayıcı, sürüm, işletim sistemi, açılış yolu, tarih, deneyen kişi, adımlar (aç → WASM hazır → dosya seç → tablo → indir → indirileni geri yükle → bozuk dosya hatası), yan deney (C) sonucu, CSP sonucu, notlar.

Kullanıcıların çoğu Windows, azı macOS kullanır (proje sahibinin bilgisi). Zorunlu satırlar:

| Tarayıcı | İşletim sistemi | Açılış yolu |
| --- | --- | --- |
| Edge | Windows | yerel dosya (çift tıklama) |
| Edge | Windows | e-posta ekinden kaydedilmiş dosya ("internetten indirildi" işaretli, Mark-of-the-Web) |
| Edge | Windows | ağ paylaşımı (`\\sunucu\paylasim\…`, `file://sunucu/…`) |
| Chrome | Windows | yerel dosya |
| Safari | macOS | yerel dosya |

Firefox (Windows) ve Edge/Chrome (macOS) isteğe bağlıdır. Windows'ta "İndirilenler" klasörüne indirilen sonuç dosyasının Excel'de açıldığı (Korumalı Görünüm uyarısı beklenir) de not edilir. Ağ paylaşımı ya da internet işareti bir tarayıcıda çalışmazsa bu kapıyı düşürür; çözüm ya da kullanıcıya verilecek talimat (örneğin "dosyayı önce masaüstüne kopyalayın") kılavuza yazılmadan Faz 1'e geçilmez. CI'a Windows koşucusu eklenmez (bu açılış yolları CI'da taklit edilemez). *(Satır listesi benim kararım.)*

## 6. Faz 0 kapısı (bitti tanımı)

1. CI'daki tüm işler yeşil: Rust testleri, test verisi belirlenimcilik kontrolü, WASM ve web derlemesi, üç tarayıcıda e2e (ağ isteği sıfır, CSP ihlali sıfır).
2. `docs/faz0-kontrol.md`'deki zorunlu satırlar (Windows Edge üç açılış yolu, Windows Chrome, macOS Safari) "geçti" olarak dolu, ya da başarısız satır için kılavuza geçici çözüm yazılmış.
3. HTML boyutu raporlanmış; 5 MB'ın altında (3 MB üstü ise Faz 1 için boyut planı yazılmış).
4. `docs/kilavuz.md` bölüm 2–5 tam metin ve "Öneri — gözden geçirilecek" notları proje sahibince gözden geçirilmiş.
5. Yan deney (C) ve CSP bulguları kontrol listesine yazılmış.

## 7. Derleyiciye bırakılanlar

- Kesin bağımlılık sürümleri (uygulama günündeki en son kararlı sürümler seçilir, sonra kilitlenir).
- Mesaj protokolündeki alan adları ve React bileşen yapısı (5.4'teki yapı bağlayıcıdır).
- base64 gömme modülünün nasıl üretileceği (tek koşul: tek gömme, yalnızca ana sayfa paketinde).
- Sınır tiplerinin `crates/wasm`'da nasıl sarılacağı (koşul: core'da wasm-bindgen yok).
- CI'daki iş bölümü ve önbellekleme.
- Test dosyalarının kesin adları ve içerikleri (5.7'deki kapsam bağlayıcıdır).
- Yerel geliştirme için betik adları.
