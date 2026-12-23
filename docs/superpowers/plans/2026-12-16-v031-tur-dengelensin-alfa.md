# v0.3.1 birinci katman: tür/dengelensin ayrımı, α ve Karar, bütün değişkenler APA tablosunda — uygulama planı

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Sütunun türü ile dengelenip dengelenmeyeceği ayrı tutulur. APA tablosuna α'ya göre Karar sütunu
eklenir ve tabloya kapalı bilgiler de girer. Atama v0.3.0 ile bit düzeyinde aynı kalır.

**Architecture:**
- Çekirdekte `Role` alanı yapılandırmadan kalkar. Yerine şunlar gelir:
  - `kimlik_sutunu` (üst düzeyde) ve `alfa`.
  - Sütun başına `tur`, `dengelensin`, `esit_dagit`.
- Kodlama bugünkü `Role` mantığını bu alanlardan türeterek çalışır.
- Eski (sürüm 1) dosyalar tek bir rol çeviri fonksiyonundan geçer.
- Kapalı bilgilerin özetleri ayrı bir listede hesaplanır. Bu liste yalnızca APA tablosuna girer.
- Worker üç α için üç sonuç dosyası üretir. Sonuç ekranı seçili α'nınkini gösterir ve indirir.

**Tech Stack:**
- Rust: `crates/core`, `crates/wasm`, serde, ts-rs/tsify.
- Arayüz: TypeScript/React (`web/`), Vitest, Playwright.
- Doğrulama: R (`validation/`).

**Spec:** `docs/superpowers/specs/2026-12-16-v031-tur-dengelensin-alfa-design.md`. Bu planla birlikte okunur;
§ atıfları bu belgeye aittir.

## Global Constraints

- Rust çekirdeği saf Rust; WASM bağlamaları `crates/wasm` içinde. Hiçbir ağ isteği yapılmaz. Arayüz metinleri Türkçe.
- Aynı girdi + aynı tohum + aynı sürüm (+ aynı α) = bit düzeyinde aynı sonuç dosyası.
- Gerçek katılımcı verisi depoya girmez; testler sentetik veriyle yapılır.
- **Atama değişmez.** Aynı girdi, ayarlar ve başlangıç sayısıyla Atama sayfası, *M*, *a* ve dengelenen
  bilgilerin denge raporu satırları v0.3.0 ile aynıdır. Dengelenen bilgilerin *p* değerleri de buna dahil.
- `BICIM_SURUMU` 1 → 2, `SABLON_SURUMU` 1 → 2. İkisi aynı dalda artar.
- Serileştirilen adlar:
  - Sütun alanları: `tur` (`"sayi" | "secenek" | "kullanilamaz"`), `dengelensin`, `esit_dagit`.
  - Üst düzey: `kimlik_sutunu`, `alfa` (`"0.05" | "0.01" | "0.001"`).
  - Şablonda `kimlik_sutunu` başlık metnidir; `tur` `null` olabilir ("bilinmiyor").
- Doğrulama kuralları:
  - `esit_dagit` ⇒ `tur = secenek` ve `dengelensin`.
  - `tur = kullanilamaz` ⇒ `dengelensin` kapalı.
  - Kimlik sütununda `dengelensin` ve `esit_dagit` kapalı.
  - `kimlik_sutunu` `columns[]` içinde bir `index` olmalı.
- APA tablosuna giren sütun: kimlik olmayan ve `tur ∈ {sayi, secenek}` olan her sütun, `dengelensin` ne olursa olsun.
- Pilot sonrası kesinleşecek metinler (§10) tek bir yerde sabit olarak durur:
  - Rust tarafı: `crates/core/src/apa/metinler.rs`.
  - Arayüz tarafı: `web/src/metinler-v031.ts`.
  - Yer tutucu metinler spec §10'daki taslaklardır.
- Altın dosyalar yalnızca Görev 11'de, tek seferde ve proje sahibinin onayıyla yenilenir. O göreve kadar
  "geçiş modu" açık kalır. Bu mod Görev 1'den önceki sürüm commit'inde eklendi:
  - `crates/core/tests/altin.rs`'de `const V031_GECIS: bool = true`. Altın test yalnızca "Atama" ve
    "Denge raporu" dökümlerini karşılaştırır; atama hiçbir görevde değişmemeli.
  - `crates/wasm/tests/atayici.rs`'de aynı sabit. Altın `xlsx_sha256` karşılaştırması atlanır, doğrudan
    çekirdek çıktısıyla bayt eşitliği sürer.
- **Dalda test boşluğu olmaz.** Her görevin sonunda iki şey geçer:
  - `cargo test --workspace --locked --no-fail-fast` (altın test geçiş modunda).
  - `pnpm --filter @equiset/web exec tsc --noEmit` ve `pnpm test:unit`.

  Çekirdek tipini değiştiren görev (1, 3, 4, 8) ts tiplerini `pnpm tipler` ile yeniden üretir. Arayüzde de
  derlemeyi ve bugünkü davranışı sürdürecek en küçük uyarlamayı yapar; yeni arayüz davranışı Görev 9–10'da
  gelir. Tek HTML derlemesi `pnpm build` ile yapılır (check-dist dahil). e2e komutu:
  `pnpm --filter @equiset/web exec playwright test <dosya> --project=chromium --project=webkit`.
  Aşağıda `pnpm -C web …` yazan yerlerde bu komutlar kullanılır.
- Komutlar `set -o pipefail` ile çalışır ve çıkış kodu açıkça yazdırılır.
- Dosyalar düzenleme aracıyla değiştirilir; `sed` ve Python ile dosya yeniden yazılmaz.
- Uygulayıcı alt ajan başlatmaz. Yerelde Firefox koşturulmaz.
- **Paralel çalışma kuralı** (proje sahibi, 20 Aralık 2026; karar verildi; v031 main'e birleşirken CLAUDE.md'ye
  de eklenir). İki uygulayıcı aynı anda çalışabilir, şu koşullarla:
  - **Ayrı worktree ve ayrı dal.** Her uygulayıcı kendi worktree'sinde ve kendi dalında çalışır. Worktree, işin
    dayandığı daldan açılır (`worktree.baseRef = "head"` ya da `git worktree add … origin/v031`); main'den açılmaz.
  - **Ayrık dosyalar.** İki uygulayıcı birden şunlara dokunamaz: altın dosyalar, kılavuz kaynağı, arayüz metin
    dosyaları ya da aynı modül. Başlamadan önce iki görevin dosya listesi karşılaştırılır ve proje sahibine
    gösterilir.
  - **Ayrı CI ve gözden geçirme.** Her dalın kendi CI'ı ve kendi bağımsız gözden geçirmesi vardır. Kırmızı CI
    kuralı her dal için ayrı geçerlidir.
  - **Onay soruları tek mesajda.** Onay gerektiren sorular tek mesajda toplanır; her sorunun hangi dala ait
    olduğu yazılır.
- **Kanca ve Claude ayarları onaysız commit edilmez** (proje sahibi, 20 Aralık 2026; karar verildi; v031
  birleşirken CLAUDE.md'ye de eklenir). `.claude/**` ve `scripts/kanca/**` altındaki her değişiklik, main'e
  birleştirme gibi, proje sahibinin açık onayı olmadan commit edilmez. Gerekçe: kancalar onaysız ve hemen kabuk
  komutu çalıştırır. Onay isteği tek mesajda, farkı ve testleri göstererek yapılır.
  - **Ek** (proje sahibi, 20 Aralık 2026): kural yalnızca commit'i değil, canlı kancanın okuduğu çalışma
    klasöründeki değişikliği de kapsar. Bu dosyalar her zaman ayrı bir klasörde ve dalda geliştirilir (ör.
    `gorev28`, v031'den). Betik testlerde doğrudan çağrılarak sınanır, canlı kanca üzerinden denenmez. Onaydan sonra
    dal v031'e birleştirilir; kanca o anda güncellenir.
- **İstenmemiş kural yok** (proje sahibi, 19 Aralık 2026): görevde istenmemiş bir kural ya da davranış
  uygulanmadan önce durulur ve proje sahibine sorulur; önce yapılıp sonra bildirilmez.
- Uygulayıcı her commit'ten sonra `v031` dalını push eder (proje sahibi, 17 Aralık 2026): iş bilgisayardan
  bağımsız korunur, CI her parçayı erkenden çalıştırır. Yalnızca `origin v031`; `--force`, main, etiket ve Release
  kapsam dışıdır. Görev 11'in onay kapısı değişmez: altın dosya farkı onaydan önce commit ya da push edilmez.
- **CI kırmızıysa sonraki parçaya geçilmez** (proje sahibi, 17 Aralık 2026); önce nedeni bulunur ve düzeltilir.
  - Yerelde geçip CI'da düşen test, iki ortam arasında bir fark demektir (Linux, Firefox, temiz kurulum). Fark
    bulunup adıyla yazılır; test atlanmaz, gevşetilmez, körlemesine yeniden çalıştırılmaz.
  - Düzeltme ayrı bir commit'tir; mesajında hangi commit'in CI'ını düzelttiği yazar.
  - ~~Her parça ayrı push edilir. Sonraki parça yerelde hazırlanabilir, ama öncekinin CI'ı yeşil olmadan commit
    edilmez.~~ **Değişti (proje sahibi, 20 Aralık 2026; karar verildi).** Kural artık şöyle uygulanır:
    - Uygulayıcı her commit'ten önce yereldeki tam test takımını çalıştırır (değişmedi).
    - Her commit'ten sonra push edilir. CI beklenmeden sonraki commit'e geçilebilir.
    - Herhangi bir CI koşusu kırmızı biterse yeni kod push'u durur; önce o düzeltilir.
    - **Hangi commit'e bakılır** (proje sahibi, 20 Aralık 2026): aşağıdaki "son commit", CI'ın koştuğu son
      commit'tir. Yalnızca `docs/superpowers/**` değiştiren commit'lerde CI koşmaz (Görev 26).
    - Görev "tamamlandı" sayılmak için iki koşul gerekir: son commit'in CI'ı yeşil olmalı ve görevin hiçbir
      commit'inde çözülmemiş kırmızı koşu kalmamalı. Gözden geçirme ondan sonra başlar.
    - Şu işlerden önce CI'ın yeşil okunması aynen geçerlidir: altın dosya yenilemesi, main'e birleştirme, etiket
      ve Release.
  - "CI yeşil" kararı bekleme komutunun çıkış koduna değil, koşu bittikten sonra
    `gh run view <id> --json status,conclusion` ile okunan sonuca dayanır: `completed` ve `success`.
  - **İstisna (proje sahibi, 19 Aralık 2026; karar verildi; 20 Aralık 2026'da gereksizleşti):** 20 Aralık kuralı
    CI'ı beklemeyi her commit için kaldırdığından bu istisnaya artık gerek yok. Metin kayıt için durur. Yalnızca
    plan, spec ya da karar kaydı değiştiren
    commit'ler, önceki commit'in CI'ı sürerken de push edilebilir. Koşullar:
    - Push, koşmakta olan bir CI'ı iptal etmez. Denetim (19 Aralık 2026): `.github/workflows/ci.yml` ve
      `dogrulama.yml`'de `concurrency` ayarı yok; GitHub bu durumda önceki koşuyu iptal etmez (`0e19db1`'in koşusu
      `c6cf968` push'undan sonra da sürdü). Bir iş akışına `concurrency` / `cancel-in-progress` eklenirse (ör.
      Görev 21) istisna o iş akışı için geçersiz olur ve yeniden onaya gelir.
    - Önceki commit'in CI sonucu yine ayrıca okunur; kırmızıysa iş durur.
    - Kod, test, altın dosya ya da kılavuz kaynağı (`docs/kullanim-kilavuzu.md`, `web/kilavuz/`) değiştiren
      commit'ler için bekleme kuralı aynen geçerlidir.
    - v031 main'e birleşirken bu istisna CLAUDE.md'ye de eklenir (aşağıda "Sonraki belge PR'ına kalanlar").
- **Sürüm** Görev 1'den önce, ayrı bir commit'te `0.3.1-dev` yapıldı: üç crate, `web/package.json`,
  `lib.rs` sürüm testi. Derleme çıktısı `equiset-v0.3.1-dev.html` olur; Parametreler'in `arac_surumu`
  alanına `0.3.1-dev` yazılır. Yayımlanırken `0.3.1` olur. Kılavuz araçlarındaki `0.3.0`
  (`web/kilavuz/`, yayımlanan dosyayı anlatır) değişmez.

## Review Focus

1. v0.3.0'da sorunsuz çalışan bir dosya v0.3.1'de de çalışmalı, çünkü kapalı bir sütundaki bozuk hücre
   ya da belirsiz ondalık atamayı durdurmamalı. Kapalı sütunda "abc", "12.500" ve "1.234,5 / 3.5" karışımı
   olan dosyayla atama tamamlanmalı. Test Görev 5'te.
2. v0.3.0 sonuç xlsx'i şablon olarak içe aktarılırken `unused` bir tarih sütunu dosyadan yeniden
   önerilmeli: `kullanilamaz`, kapalı, hatasız. Test Görev 4'te.
3. Kapalı bir seçenek sütununda yalnızca tek dolu seçenek ve boş hücreler varsa sütun sabit sayılmaz.
   Tabloya girer ("Eksik" ayrı seçenek olur); *p* tanımsızsa "—" yazılır ve panik olmaz. Tamamen boş sütun
   ise `kullanilamaz` olur ve tabloda yer almaz (§7.1). Testler Görev 5'te.
4. Excel α = 0,05 ile indirildikten sonra α 0,01 yapılırsa, o α'nın dosyası indirilmediği için ayrılma
   uyarısı yeniden çıkmalı. Test Görev 10'da.
5. Kimlik sütunu sayısal ve kapalı olsa da APA tablosuna girmemeli. Test Görev 6'da.

---

### Task 1: Çekirdek yapılandırma modeli (tür, dengelensin, eşit dağıt, kimlik, α)

**Files:**
- Modify:
  - Yapılandırma ve kodlama: `crates/core/src/config.rs`, `crates/core/src/encode/matrix.rs`.
  - Raporlar: `crates/core/src/balance.rs`, `crates/core/src/apa/tablo.rs` (`tabaka_durumu`).
  - Diğer kullanıcılar: `crates/core/src/ozet.rs`, `crates/core/src/rerand.rs`, `crates/core/src/strata.rs`.
  - Dışa açılım ve sürüm: `crates/core/src/lib.rs`, `crates/core/src/io/sonuc.rs` (`BICIM_SURUMU = 2`).
  - Örnekler: `crates/core/examples/{dogrulama_girdileri,performans,yeniden_uret}.rs`.
  - Testler: `crates/core/tests/` altında `ColumnSpec`/`AllocationConfig` kuran bütün dosyalar
    (`senaryolar/mod.rs` dahil) ve `crates/wasm/tests/`.
- Test: `crates/core/tests/yapilandirma.rs` (doğrulama kuralları).

**Interfaces:**
- Produces:
  - `pub enum Tur { Sayi, Secenek, Kullanilamaz }`, serde `snake_case`.
  - `pub enum Alfa { A05, A01, A001 }`, serde adları `"0.05"`, `"0.01"`, `"0.001"`;
    `impl Alfa { pub fn value(self) -> f64; pub const HEPSI: [Alfa; 3] }`. `Default` = `A05`.
  - `ColumnSpec { index, header, tur: Tur, dengelensin: bool, esit_dagit: bool, merges, ondalik_ayirici }`.
    `role` kalkar.
  - `AllocationConfig`'e `kimlik_sutunu: Option<u32>` ve `alfa: Alfa` eklenir.
  - `impl AllocationConfig { pub fn kodlama_rolu(&self, c: &ColumnSpec) -> Role }`. Eşleme:
    - kimlik → `Id`;
    - `!dengelensin` → `Unused`;
    - `esit_dagit` → `Stratum`;
    - `Sayi` → `Numeric`;
    - `Secenek` → `Categorical`.
  - `Role` çekirdekte iç tip olarak kalır. `VariableEncoding.role` ve kodlama onu kullanır.
  - `pub const BICIM_SURUMU: u32 = 2`.
- Consumes: yok.

- [ ] **Step 1: Doğrulama testlerini yaz** (`tests/yapilandirma.rs`).
  - Testler:
    - `esit_dagit_sayi_turunde_reddedilir`
    - `esit_dagit_kapali_bilgide_reddedilir`
    - `kullanilamaz_dengelenemez`
    - `kimlik_dengelenemez`
    - `kimlik_esit_dagitilamaz`
    - `kimlik_listede_olmali` (`kimlik_sutunu = Some(99)`)
    - `bilinmeyen_alan_reddedilir_role` (eski `role` alanı `deny_unknown_fields` ile reddedilir)
    - `alfa_varsayilan_005` (`Alfa::default() == Alfa::A05`)
  - Doğrulama ihlallerinin hepsi `CoreError::GecersizYapilandirma` döner.
- [ ] **Step 2: (Kaldırıldı.)** Atama ve Denge raporu sabitlemesini altın testin geçiş modu yapıyor (Global
  Constraints). `tests/altin.rs`'nin senaryo kurucuları yeni modele çevrilir; geçiş modu açık kalır.
- [ ] **Step 3: Testlerin düştüğünü gör.** `cargo test -p equiset-core --test yapilandirma` derlenmez ya da
  FAIL verir.
- [ ] **Step 4: Modeli uygula.** Bütün `role` okumalarını `kodlama_rolu` ile değiştir.
  - Bugünkü süzgeçlerin anlamı korunur. `ozet.rs` ve `rerand.rs` `okuma_uyarilari` bu görevde "kimlik ya da
    dengelenen" sütunlara bakar; kural Görev 5'te değişir.
  - `examples/` ve testlerdeki yapılandırma kurucuları güncellenir:
    - `role: Id` → `kimlik_sutunu`;
    - `Stratum` → `secenek` + `dengelensin` + `esit_dagit`;
    - `Unused` → `kullanilamaz` + kapalı.
- [ ] **Step 5: (Kaldırıldı; geçiş modu sürüm commit'inde eklendi.)**
- [ ] **Step 6: Testleri çalıştır.** `cargo test --workspace --locked --no-fail-fast` → hepsi geçer;
  `altin` (geçiş modunda) ve `tekrar_uretim` dahil.
  - Ts tipleri yeniden üretilir.
  - `web/src/model/yapilandirma.ts` en küçük uyarlamayla yeni alanları yazar:
    - `acik` → `dengelensin`;
    - `rol` → `tur`;
    - `tabaka` → `esit_dagit`;
    - `kimlik` → `kimlik_sutunu`;
    - `alfa: "0.05"`.
  - `pnpm -C web typecheck`, `pnpm -C web test` → PASS.
- [ ] **Step 7: Commit.** `feat(core): tür/dengelensin/eşit dağıt ve kimlik_sutunu, alfa; bicim_surumu 2`

### Task 2: Sürüm 1 sonuç dosyalarını okuma ve fikstürler

**Files:**
- Create: `crates/core/src/io/eski.rs`.
- Modify:
  - `crates/core/src/io/parametreler.rs`, `crates/core/src/io/mod.rs`.
  - `testdata/surumler/README.md`.
- Create (fikstür): `testdata/surumler/v0.2.0-ornek-kucuk-sonuc.xlsx`, `testdata/surumler/v0.3.0-ornek-kucuk-sonuc.xlsx`.
- Test: `crates/core/tests/parametreler.rs`.

**Interfaces:**
- Produces:
  - `pub(crate) enum RolV1 { Id, Numeric, Categorical, Stratum, Unused }`.
  - `pub(crate) struct EskiRol { pub tur: Option<Tur>, pub dengelensin: bool, pub esit_dagit: bool, pub kimlik: bool }`.
  - `pub(crate) fn rol_cevir(r: RolV1) -> EskiRol`. Bu, spec §5'teki **tek** çeviri fonksiyonudur.
    `Unused` → `tur: None`. `Id` → `tur: None, kimlik: true`.
  - `pub(crate) fn v1_yapilandirma(deger: serde_json::Value) -> Result<AllocationConfig, CoreError>`:
    - `rol_cevir`'i kullanır;
    - `tur: None` → `Tur::Kullanilamaz`;
    - `alfa` → `Alfa::A05`;
    - birden fazla `id` → `ParametrelerOkunamadi`.
  - `parametreler_oku`, `bicim_surumu == 1` ise `config`'i `v1_yapilandirma` ile çevirir. Sonra
    `SonucParametreleri`'yi kurar.
- Consumes: Task 1 tipleri.

- [ ] **Step 1: Fikstürleri üret.** v0.2.0 ve v0.3.0 etiketlerinde geçici `git worktree` aç. v0.1.0
  fikstürünün README'deki yöntemiyle `ornek_kucuk` senaryosunun `sonuc_yaz` çıktısını dosyaya yaz.
  - Etikete hiçbir şey işlenmez. Worktree'ler kaldırılır.
  - README'ye her biri için kaynak sürüm, üretim yöntemi ve SHA-256 yazılır. SHA-256 değeri, o etiketteki
    `testdata/altin/1c-ornek_kucuk.json` `xlsx_sha256` ile aynı olmalı. Farklıysa dur ve bildir.
- [ ] **Step 2: Testleri yaz** (`tests/parametreler.rs`).
  - `v010_v020_v030_fikstur_okunur`: Üç fikstür için `kimlik_sutunu == Some(0)` ve `alfa == Alfa::A05`.
    - Rolü `numeric` olan sütun → `Sayi` + açık.
    - `categorical` → `Secenek` + açık.
    - `unused` → `Kullanilamaz` + kapalı.
  - `rol_cevir_tablosu`: Spec §5 tablosunun beş satırı birebir.
  - `v1_iki_kimlik_reddedilir`: Elle kurulmuş JSON'la.
- [ ] **Step 3: Testlerin düştüğünü gör.** `cargo test -p equiset-core --test parametreler` → FAIL.
- [ ] **Step 4: Uygula.** `io/eski.rs`'de sürüm 1 için eski `ColumnSpec` biçiminin serde yapısı kurulur
  (`role` alanlı, `deny_unknown_fields`).
- [ ] **Step 5: Testleri çalıştır.** `cargo test -p equiset-core --test parametreler` → PASS.
- [ ] **Step 6: Commit.** `feat(core): sürüm 1 sonuç dosyalarının okunması, v0.2.0/v0.3.0 fikstürleri`

### Task 3: Tür önerisi (`ColumnSchema`)

**Files:**
- Modify: `crates/core/src/schema/suggest.rs`.
- Test: `crates/core/tests/schema.rs`.

**Interfaces:**
- Produces:
  - `ColumnSchema`'da `suggested: Role` kalkar. Yerine iki alan gelir:
    - `tur: Tur`. `kullanilamaz` dört durumda önerilir: n = 0, d = 1, tarih, 20'den fazla farklı değer.
    - `kimlik_adayi: bool`.
  - `SheetSchema.kimlik_onerisi: Option<u32>`: bugün `Role::Id` önerilen sütun.
  - Kimlik önerilen sütunun `tur`'u, kimlik olmasaydı alacağı türdür. Yani kimlik dalından sonraki kurallar
    uygulanır.
  - Uyarılar (`SabitSutun`, `BosSutun`, `CokDuzeyli`, `YinelenenKimlik`) bugünkü gibi üretilir.
- Consumes: `Tur` (Task 1).

- [ ] **Step 1: Testleri güncelle ve ekle.**
  - `bos_sutun_kullanilamaz`
  - `sabit_sutun_kullanilamaz`
  - `tarih_sutunu_kullanilamaz`
  - `yirmiden_fazla_metin_kullanilamaz`
  - `kimlik_onerisi_ayri_alanda` (`kimlik_onerisi == Some(0)`, `columns[0].tur` beklenen tür)
  - Mevcut `suggested` testleri `tur`'a çevrilir.
- [ ] **Step 2: Testlerin düştüğünü gör.** `cargo test -p equiset-core --test schema` → FAIL.
- [ ] **Step 3: Uygula.** Ts tipleri yeniden üretilir (`web/src/tipler/cekirdek/`). Arayüzdeki
  `suggested` okumaları en küçük uyarlamayla yeni alanlara çevrilir:
  - kimlik → `kimlik_onerisi`;
  - `unused` → `tur === "kullanilamaz"`.

  Davranış değişmez.
- [ ] **Step 4: Testleri çalıştır.** `cargo test --workspace --locked` → `altin` dışında PASS.
  `pnpm -C web typecheck` ve `pnpm -C web test` → PASS.
- [ ] **Step 5: Commit.** `feat(core): tür önerisi (sayi/secenek/kullanilamaz) ve kimlik önerisi ayrı`

### Task 4: Şablon sürüm 2, eski şablonlar ve eşleştirme kuralları

**Files:**
- Modify: `crates/core/src/sablon/{mod,oku,eslestir}.rs`.
- Create (fikstür): `testdata/surumler/v0.2.0-sablon.json`, `testdata/surumler/v0.3.0-sablon.json`.
  Üretim yöntemi Görev 2'dekiyle aynı (etiketteki `sablon_yaz`). README'ye eklenir.
- Test: `crates/core/tests/sablon.rs`, `crates/core/tests/sablon_eslestir.rs`.

**Interfaces:**
- Produces:
  - `SABLON_SURUMU = 2`.
  - `Sablon { sablon_surumu, kimlik_sutunu: Option<String>, sutunlar, p_a, alfa: Alfa, eksik, grup_etiketleri }`.
  - `SablonSutunu { baslik, tur: Option<Tur>, dengelensin, esit_dagit, birlestirmeler, ondalik_ayirici }`.
  - `Sablon::yapilandirmadan(c: &AllocationConfig, alfa: Alfa) -> Sablon`. `alfa` parametresi, Sonuç
    ekranında seçili α içindir (spec §4.2).
  - `EslesenSutun { index, baslik, durum, tur: Tur, dengelensin, esit_dagit, birlestirmeler, ondalik_ayirici }`.
  - `SablonEslesmesi`'ne `kimlik_sutunu: Option<u32>` ve `alfa: Alfa` eklenir.
  - `KimlikCakismasi.geri_cekildi` anlamı aynı. Geri çekilen öneride `kimlik_sutunu` şablonunki olur.
  - `sablon_oku` sürüm 1'de JSON ve xlsx için `io::eski::rol_cevir` kullanır; `tur: None` korunur.
    xlsx yolu `parametreler_oku`'ya değil, sürüm 1 yapılandırmasını doğrudan şablona çeviren
    `pub(crate) fn v1_sablon(deger) -> Result<Sablon, CoreError>`'a gider.
- Consumes: `rol_cevir`, `RolV1` (Task 2); `ColumnSchema.tur`, `kimlik_onerisi` (Task 3).

- [ ] **Step 1: Testleri yaz.**
  - `v020_v030_sablon_json_okunur` ve `v030_sonuc_xlsx_sablon_olarak_okunur`. `unused` sütunun `tur == None`
    olduğu ve kimlik başlığının `kimlik_sutunu`'na geçtiği sınanır.
  - `eslestirme_tur_bilinmiyor_dosyadan_onerilir`.
  - `eslestirme_kullanilamaz_sablon_dosyadan_yeniden_onerilir`.
  - `eslestirme_sablon_secenek_dosya_kullanilamaz`. Sonuç: `tur == Kullanilamaz`, `dengelensin == false`,
    `esit_dagit == false`, `durum == GozdenGecir`.
  - `eslestirme_sablon_sayi_dosya_sayi_degil_gozden_gecir` (bugünkü kural).
  - **Review Focus 2:** `v030_xlsx_unused_tarih_kullanilamaz_onerilir`. Fikstürün `unused` sütun başlığını
    taşıyan, o sütunu tarih olan sentetik bir dosya `testdata-gen` ile bellekte üretilir. Sonuç:
    `Kullanilamaz`, kapalı.
  - `yeni_sablon_alfa_yazilir_ve_okunur`.
  - `sablon_surumu_3_reddedilir` (`SABLON_SURUMU_YENI`).
- [ ] **Step 2: Testlerin düştüğünü gör.** `cargo test -p equiset-core --test sablon --test sablon_eslestir`
  → FAIL.
- [ ] **Step 3: Uygula.**
- [ ] **Step 4: Testleri çalıştır.** Aynı komut → PASS. Sonra `cargo test --workspace --locked` → `altin`
  dışında PASS.
- [ ] **Step 5: Commit.** `feat(core): şablon sürüm 2; eski şablonlar ve tür anlaşmazlığı kuralları`

### Task 5: Kapalı bilgilerin özetleri, okuma sorunları, veri özetleri

**Files:**
- Modify:
  - `crates/core/src/balance.rs`, `crates/core/src/rerand.rs`.
  - `crates/core/src/ozet.rs`, `crates/core/src/uyari.rs`.
  - `crates/core/src/encode/matrix.rs`: `ham_sutunlar`'ın kapalı sütun için yeniden kullanımı.
  - `crates/core/src/error.rs`: yalnızca kod listesi gerekiyorsa.
- Test: `crates/core/tests/kapali.rs` (yeni), `crates/core/tests/balance.rs`, `crates/core/tests/ozet.rs`.

**Interfaces:**
- Produces:
  - `AllocationResult.kapali_satirlar: Vec<RaporSatiri>`.
    - Kapsam: APA'ya girip dengelenmeyen sütunların satırları.
    - Satır biçimi `denge_raporu` ile aynı: sayıda `Sayisal` + koşullu `Gosterge`, seçenekte `Duzey`'ler.
    - Sıra: sütunların dosya sırası.
  - `pub(crate) fn kapali_raporu(r: &AllocationResult, rng: &mut <Akis::Permutasyon üreteci>) ->
    Result<(Vec<RaporSatiri>, Vec<Uyari>), CoreError>`. Bu fonksiyon `denge_raporu`'nun kullandığı üreteç
    akışının **devamıyla** çağrılır. Bunun için `denge_raporu` üreteci döndürecek ya da alacak şekilde
    bölünür (iç API; uygulayıcının seçimi).
  - Kapalı satırlar `betimleyicileri_temizle`'den geçer.
  - Yeni uyarı: `Uyari::KapaliSutunAtlandi { sutun: String }`, kod `"KAPALI_SUTUN_ATLANDI"`. Ondalık
    ayırıcı belirsiz ya da çelişkili olup `ondalik_ayirici` seçilmemiş kapalı `sayi` sütunu için üretilir.
    Sütun `kapali_satirlar`'a girmez.
  - Kapalı `sayi` sütununda sayı olmayan hücreler eksik sayılır ve `SAYI_OLMAYAN_DEGER` uyarısı üretilir.
  - Kapalı `secenek` sütununun seçenekleri `build_levels(keys, &spec.merges, true)` ile kurulur. Eksik,
    "Eksik" seçeneği olur; iki eksik yönteminde de.
  - "Kullanılan sütun" = kimlik + APA'ya giren her sütun. Bu kural `veri_ozetleri` ile `okuma_uyarilari`'nın
    `KullanilmayanSutunUyarilari` ayrımına uygulanır.
- Consumes: `AllocationConfig::kodlama_rolu`, `Tur` (Task 1).

- [ ] **Step 1: Testleri yaz** (`tests/kapali.rs`). Sentetik veri `testdata-gen` ile bellekte üretilir.
  - `kapali_sayi_bosluklu_gosterge_satiri_var` ve `kapali_sayi_bosluksuz_gosterge_satiri_yok`.
  - `kapali_secenek_eksik_duzey_en_sonda_ve_teste_dahil`. Ki-kare L, "Eksik" dahil sayılır. Yüzde paydası
    gruptaki herkestir.
  - `disarida_birakmada_kapali_bosluk_kisiyi_cikarmaz`. `ExcludeRows` ile atanmayan sayısı, kapalı
    sütundaki boşluktan etkilenmez.
  - `kapali_bilgi_atamayi_degistirmez`. Aynı dosyada bir sütun kapalı ya da yapılandırmadan tamamen
    `kullanilamaz` iken grup dizisi, *M* ve *a* bit düzeyinde aynıdır.
  - `dengelenen_p_degerleri_kapali_eklenince_ayni`. `rapor.satirlar`, kapalı sütun eklenmeden önceki hâliyle
    eşittir (`PartialEq`, f64 bitleri). Bir kapalı sütunun permütasyonlu teste düştüğü bir senaryo da dahil.
  - **Review Focus 1:** `kapali_sutunda_bozuk_hucreler_atamayi_durdurmaz`. Kapalı sayı sütununda "abc",
    "12.500", karışık ondalıklar var. Atama tamamlanır. Uyarılar `SAYI_OLMAYAN_DEGER` ya da
    `KAPALI_SUTUN_ATLANDI` içerir.
  - `kapali_belirsiz_ondalik_secilince_tabloya_girer`. `ondalik_ayirici = Virgul` verilince `KAPALI_SUTUN_ATLANDI`
    yoktur ve satır vardır.
  - **Review Focus 3:**
    - `kapali_secenek_tek_dolu_duzey_ve_bosluk_tabloda`. Satırlar vardır ("Eksik" dahil); *p* tanımsızsa
      `None` olur ve panik olmaz.
    - `tamami_bos_sutun_kullanilamaz_tabloda_yok`. Şemada `tur == Kullanilamaz`, `kapali_satirlar` içinde yok.
  - `veri_ozetleri_kapali_sutunlari_kapsar`.
  - `kullanilamaz_ve_kimlik_kapali_satirlara_girmez`.
- [ ] **Step 2: Testlerin düştüğünü gör.** `cargo test -p equiset-core --test kapali` → FAIL.
- [ ] **Step 3: Uygula.**
- [ ] **Step 4: Testleri çalıştır.** `cargo test --workspace --locked` → `altin` dışında PASS. `atama_sabit` dahil.
- [ ] **Step 5: Commit.** `feat(core): kapalı bilgilerin özetleri ve testleri; kapalı sütunda okuma sorunları`

### Task 6: APA tablosu — Karar sütunu, kapalı bilgiler, Not ve dipnotlar, Excel sayfaları

**Files:**
- Create: `crates/core/src/apa/metinler.rs`.
- Modify:
  - `crates/core/src/apa/{mod,tablo}.rs`.
  - `crates/core/src/io/sonuc.rs`: APA sayfa yazımı 7 sütun.
  - `crates/core/src/rerand.rs`: `alfa_ile`.
- Test: `crates/core/tests/apa.rs`, `crates/core/tests/apa_excel.rs`.

**Interfaces:**
- Produces:
  - `ApaSatiri.hucreler: [Hucre; 7]`, `ust_baslik`/`alt_baslik: [Hucre; 7]`. Sütun sırası: Değişken, deney,
    kontrol, Test, **Karar**, *p*, SMD.
  - `apa_tablosu(r, bicim)` α'yı `r.config.alfa`'dan alır.
  - Karar başlığı:
    - Metin: `KARAR_BASLIK_TR = "Karar"`, `KARAR_BASLIK_EN = "Decision"`, ardından " (" + italik "α" +
      " = " + α + ")".
    - α yazımı: `TrVirgul` ",05"/",01"/",001"; `TrNokta` ve `En` ".05"/".01"/".001".
  - Karar hücresi: `p < α` → `KARAR_ANLAMLI_{TR,EN}`; `p ≥ α` → `KARAR_ANLAMSIZ_{TR,EN}`. Karşılaştırma ham
    *p* ile yapılır. *p* `None` ise `"—"`. Testi olmayan satırlarda boş.
  - **Karar ile *p* metninin tutarlılığı (proje sahibi kararı).** Ham *p* < α iken üç ondalıklı *p* metni
    α'nın metnine eşit görünüyorsa, o satırın *p*'si dört ondalıkla yazılır. Örnek: α = .05, *p* = 0,0496 →
    ".050" yerine ".0496".
    - Dört ondalık da α'ya eşit görünüyorsa (*p* = 0,04996 → ".0500"), metin α'dan küçük görünene kadar
      ondalık artırılır; en çok 6 ondalık.
    - **Son çare (proje sahibi):** Altı ondalıkta da metin α'ya eşit görünüyorsa *p*, APA'nın eşitsizlik
      biçimiyle yazılır. Ham *p* < α ise `TrVirgul` "< ,05", `TrNokta` ve `En` "< .05" (α'nın metni,
      seçili α'ya göre). Ör. *p* = 0,0499999 → "< .05".
    - Ters yön: ham *p* ≥ α iken yuvarlanmış *p*'nin α'dan küçük görünmesi. α'lar üç ondalıkta tam
      yazıldığı ve yarım değer sıfırdan uzağa yuvarlandığı için bu üç ondalıkta oluşmaz; ham *p* ≥ α'nın
      metni α'ya eşit ya da büyüktür, bu da "≥" ile tutarlıdır. Aynı kural yine de genel yazılır: metin,
      ham *p*'nin α'ya göre tarafıyla çelişiyorsa ondalık artırılır.
    - "< .001" kuralı bu durumlarda da korunur (α = .001'de *p* < .001 zaten "< .001" yazılır).
    - Kural yalnızca APA tablosundaki *p* hücresini etkiler; Denge raporu sayfası değişmez.
  - `metinler.rs` sabitlerinin değerleri spec §10'daki taslaklardır:
    - `KARAR_ANLAMLI_TR = "Fark anlamlı"`, `KARAR_ANLAMSIZ_TR = "Fark anlamlı değil"`,
      `KARAR_ANLAMLI_EN = "Significant"`, `KARAR_ANLAMSIZ_EN = "Not significant"`.
    - `NOT_EKSIK_TR = "Özetler, ilgili bilgisi olan katılımcılarla hesaplanmıştır."`,
      `NOT_EKSIK_EN = "Summaries were computed from participants with available data."`.
    - `DIPNOT_KAPALI_TR = "Bu değişkenler dengelemede kullanılmamıştır."`,
      `DIPNOT_KAPALI_EN = "These variables were not used for balancing."`.
    - `NOT_KARAR_TR`/`NOT_KARAR_EN`: spec §7.5'teki içerik şartını karşılayan geçici bir cümle. Bugünkü
      *p*/SMD cümlesinin hemen ardına eklenir.
  - Satırlar: `r.rapor.satirlar` ile `r.kapali_satirlar` birleşir ve sütunların `config.columns` içindeki
    sırasına (başlık eşlemesiyle) göre dizilir. Dengelenen satırların kendi aralarındaki sıra korunur.
  - Dipnot harfleri ilk görünüş sırasıyla atanır: ilk görünen dipnot "a", sonraki "b". Tabaka dipnotu
    yoksa kapalı dipnot "a" olur.
  - Eksik Not cümlesi, tabloda herhangi bir satırda eksik varsa eklenir. "Eksik" düzeyi ya da `Gosterge`
    satırı bunu gösterir.
  - `pub fn alfa_ile(r: &AllocationResult, alfa: Alfa) -> AllocationResult`: `config.alfa` değiştirilmiş kopya.
- Consumes: `kapali_satirlar` (Task 5), `Alfa` (Task 1).

- [ ] **Step 1: Testleri yaz.**
  - `karar_basligi_uc_bicimde` ("Karar (α = ,05)", "Karar (α = .05)", "Decision (α = .05)"; α italik).
  - `karar_ham_p_ile_karsilastirilir`. α = .05 için:
    - *p* = 0,0504 → "Fark anlamlı değil", *p* metni ".050" (eşitlik "≥" ile tutarlı).
    - *p* = 0,0496 → "Fark anlamlı", *p* metni ".0496" (Türkçe virgüllüde ",0496").
  - `p_metni_karar_ile_tutarli`:
    - *p* = 0,04996 → ".04996".
    - *p* = 0,0096, α = .01 → ".0096".
    - α = .001, *p* = 0,00096 → "< .001".
    - *p* = 0,0499999, α = .05 → "< .05" (Türkçe virgüllüde "< ,05"); α = .01'de *p* = 0,0099999 → "< .01".
    - Ters yön için genel kural: üç α ve *p* ızgarası (0 … 0,06, 1e-5 adımlı; ayrıca her α için α − 1e-7
      ve α − 1e-9 noktaları) üzerinde *p* metninin sayı değeri ile Karar hiçbir satırda çelişmez. Metin
      "< α" biçimindeyse ham *p* < α olmalıdır.
  - `karar_p_tanimsiz_tire` ve `karar_duzey_ve_gosterge_satirlarinda_bos`.
  - `kapali_bilgi_dosya_sirasinda_ve_dipnotlu`.
  - `tabaka_yokken_kapali_dipnot_a`.
  - `eksik_varsa_not_cumlesi_var_yoksa_yok`.
  - **Review Focus 5:** `kimlik_sutunu_tabloya_girmez` (kimlik sayısal + kapalı).
  - `kullanilamaz_tabloya_girmez`.
  - `apa_excel_yedi_sutun_iki_sayfa` (`apa_excel.rs`: "APA Tablo" ve "APA Table" sayfalarında Karar sütunu).
  - `alfa_atamayi_ve_denge_sayfasini_degistirmez`. Üç α ile `sonuc_yaz` çıktısında:
    - Atama ve Denge raporu sayfa dökümleri aynıdır.
    - Parametreler JSON'unda yalnızca `alfa` farklıdır.
- [ ] **Step 2: Testlerin düştüğünü gör.** `cargo test -p equiset-core --test apa --test apa_excel` → FAIL.
- [ ] **Step 3: Uygula.**
- [ ] **Step 4: Testleri çalıştır.** `cargo test --workspace --locked` → `altin` dışında PASS.
- [ ] **Step 5: Commit.** `feat(core): APA tablosunda Karar sütunu, kapalı bilgiler, eksik ve dengeleme notları`

### Task 7: R doğrulaması — kapalı bilgiler

**Files:**
- Modify:
  - `crates/core/examples/dogrulama_girdileri.rs`, `validation/denge.R`.
  - `validation/girdiler/*`, `validation/beklenen/denge.json`: yeniden üretilir.
  - `validation/README.md`.
- Test: `crates/core/tests/istatistik.rs` (ya da bugün `denge.json`'u okuyan test).

**Interfaces:**
- Consumes: `kapali_satirlar` (Task 5).
- Produces: `denge_kapali` senaryosu.
  - Bir kapalı sayı sütunu ve bir kapalı seçenek sütunu; ikisinde de boş hücre.
  - Eksik yöntemi `ExcludeRows`. Bu yöntem, dengelenen sütunlarda eksik bırakmazken kapalılarda bırakır.

- [ ] **Step 1: Senaryoyu ekle.** `dogrulama_girdileri` CSV'leri yazar, `denge.R` senaryo listesine
  `"denge_kapali"` eklenir. R tarafı kapalı sütunları dengelenenlerle aynı formüllerle ve yalnızca temel
  `stats` ile hesaplar.
- [ ] **Step 2: Beklenenleri üret.** `Rscript validation/denge.R` (R yerelde yoksa dur ve bildir; CI'daki R
  işinin çıktısı kullanılamaz, çünkü beklenen dosya depoda olmalı).
- [ ] **Step 3: Rust testini çalıştır.** `cargo test -p equiset-core --test istatistik` → PASS (1e-9 göreli
  tolerans; bugünkü kural).
- [ ] **Step 4: Commit.** `test(validation): kapalı bilgilerin özetleri ve testleri R ile doğrulanır`

### Task 8: WASM bağlaması — üç α

**Files:**
- Modify: `crates/wasm/src/{ic,types}.rs`, `crates/wasm/tests/{baglama,atayici}.rs`, `web/src/protocol.ts`, `web/src/worker.ts`,
  `web/src/wasm-istemci-cekirdek.ts`, ilgili `*.test.ts`.

**Interfaces:**
- Produces:
  - `SonucView { rapor, uyarilar, kriter, grafik, sonuclar: Vec<SonucAlfaView> }`.
  - `SonucAlfaView { alfa: String, xlsx: Uint8Array, apa: String }`. Sıra `Alfa::HEPSI`: 0.05, 0.01, 0.001.
  - Her öğe `alfa_ile(&r, alfa)` ile `sonuc_yaz` ve üç APA biçimini üretir.
  - `rapor` JSON'u yalnızca dengelenen satırları taşır (grafik ve ayrıntılı tablo için, bugünkü gibi).
  - `sablon_yaz` bağlaması `alfa` parametresi alır.
  - Worker mesajında üç xlsx `ArrayBuffer` aktarılır (transfer listesi).
- Consumes: `alfa_ile`, `Alfa::HEPSI` (Tasks 1, 6).

- [ ] **Step 1: Testleri güncelle.** `finish_uc_alfa_doner`: üç xlsx ayrı; Atama sayfası dökümleri aynı. Ayrıca
  bitiş süresini `examples/performans.rs`'ye ekle: 1.000 kişi × 15 değişken, bir ve üç `sonuc_yaz`.
  Ölçüm ledger'a yazılır. Üç dosyalı bitiş, tek dosyalı bitişin üç katını ve 1 saniyeyi aşarsa dur ve
  bildir (spec §6.1'deki alternatif).
- [ ] **Step 2: Testlerin düştüğünü gör.** `cargo test -p equiset-wasm` → FAIL.
- [ ] **Step 3: Uygula.**
- [ ] **Step 4: Testleri çalıştır.** `cargo test --workspace --locked` → `altin` dışında PASS.
- [ ] **Step 5: Commit.** `feat(wasm): sonuç üç α için üretilir`

### Task 9: Arayüz modeli ve Bilgiler ekranı

**Files:**
- Modify:
  - Model: `web/src/model/{durum,yapilandirma,sonuc,sayi-olmayan}.ts` ve `*.test.ts`.
  - Ekranlar: `web/src/ekranlar/{Bilgiler,Dosya}.tsx`.
- Create: `web/src/metinler-v031.ts`.
- Test: `web/src/model/durum.test.ts`, `web/src/model/yapilandirma.test.ts`, `web/e2e/bilgiler.spec.ts`.

**Interfaces:**
- Produces:
  - `BilgiAyari` alanları:
    - `{ index, baslik, acik, tur: Tur, onerilenTur: Tur, tabaka, ayirici, digerBirlestir, digerKullanici: boolean, durum, onaylandi }`.
    - `rol` kalkar.
    - `digerKullanici`: kullanıcı "Diğer" kontrolüne dokunduysa ya da birleştirme şablondan geldiyse `true`.
  - `yapilandirmaKur` yeni alanları yazar:
    - `tur`: açıksa `b.tur`; kapalıysa `onerilenTur === "kullanilamaz"` ise `"kullanilamaz"`, değilse `b.tur`.
    - `dengelensin: b.acik && index !== kimlik`.
    - `esit_dagit: b.acik && b.tabaka && tur === "secenek"`.
    - `kimlik_sutunu: d.kimlik`.
    - `alfa`: Görev 10'daki seçili α. Atamada bu değer `"0.05"` olur; xlsx'ler α başına üretilir.
    - `merges`:
      - açık seçenekte bugünkü kural;
      - kapalı seçenekte yalnızca `digerKullanici && digerBirlestir` ise;
      - diğer durumlarda `[]`.
  - Kilit kuralları:
    - Boş (`missing === n_rows`) ve sabit (`distinct === 1`) sütunlar kilitlidir. Bugünkü `sabitMi` boş
      sütunları da kapsayacak biçimde genişler.
    - `onerilenTur === "kullanilamaz"` olan diğer sütunlar açılınca `tur = "secenek"` olur.
  - Çok seçenekli bilgi satırı: `onerilenTur === "kullanilamaz"` olan ve kilitli olmayan bir sütun açıkken
    altına `COK_SECENEK_BILGISI(sutun, n)` metni gelir. Bu metin `metinler-v031.ts` içindedir ve spec §10/9
    taslağıdır.
    - n = birleştirmelerden sonra kalan seçenek sayısı.
    - Aynı sütunun `COK_DUZEYLI` uyarısı açıkken gösterilmez.
  - Kapalı sayı sütununda ondalık belirsizliği ya da çelişkisi varsa açık sütundaki denetim gösterilir
    (`AyiriciSorusu` / çelişki kutusu + ayırıcı seçimi). Devam kilitlenmez.
  - Şablon eşleşmesi `tur`, `dengelensin`, `esit_dagit`, `kimlik_sutunu` ve birleştirmelerden durumu kurar.
- Consumes: ts tipleri (Tasks 1, 3, 4).

- [ ] **Step 1: Birim testlerini yaz** (Vitest).
  - `kapali_bilgi_turunu_korur` (sayı → kapat → aç → sayı).
  - `kullanilamaz_onerilen_acilinca_secenek_kapatilinca_kullanilamaz`.
  - `bos_ve_sabit_sutun_kilitli`.
  - `kapali_secenek_varsayilan_birlestirme_yok`.
  - `kapali_secenek_kullanici_secimi_korunur`.
  - `sablondan_gelen_birlestirme_kapali_sutunda_korunur`.
  - `kimlik_dengelenmez_esit_dagitilmaz`.
  - `yapilandirma_dogrulama_kurallarina_uyar`. Durumun her birleşimi için `AllocationConfig::dogrula` kuralları
    TS tarafında yeniden üretilmez; bunun yerine `wasm-baglama.test.ts` ile çekirdek doğrulamasından geçirilir.
- [ ] **Step 2: e2e testlerini yaz** (`bilgiler.spec.ts`).
  - Tarih sütunu açılınca bilgi satırı görünür, kapatılınca kaybolur.
  - Kapalı sayı sütununda ondalık sorusu cevaplanabilir ve Devam etkin kalır.
- [ ] **Step 3: Testlerin düştüğünü gör.** `pnpm -C web test` ve `pnpm -C web exec playwright test bilgiler --project=chromium` → FAIL.
- [ ] **Step 4: Uygula.**
- [ ] **Step 5: Testleri çalıştır.** `pnpm -C web test`, `pnpm -C web typecheck` ve
  `pnpm -C web exec playwright test --project=chromium --project=webkit` → PASS. Komut adları
  `web/package.json`'dakilerdir; farklıysa oradakiler kullanılır.
- [ ] **Step 6: Commit.** `feat(web): tür/dengelensin modeli, kullanılamaz sütunlar, kapalı sütun denetimleri`

### Task 10: Sonuç ekranı — α seçimi, indirme, şablon

**Files:**
- Modify:
  - Ekranlar: `web/src/ekranlar/{Sonuc,Gruplar}.tsx`, `web/src/ui/ApaTablosu.tsx`.
  - Model: `web/src/model/durum.ts`.
- Test: `web/e2e/{apa,sonuc,bayt-esitligi,akis}.spec.ts`, `web/src/model/durum.test.ts`.

**Interfaces:**
- Produces:
  - `Durum.sonuc` alanları:
    - `alfa: Alfa`. Varsayılan `"0.05"`; şablon içe aktarıldıysa şablonun `alfa`'sı.
    - `indirilenler: Alfa[]`. `indirildi: boolean` bunun yerine geçer.
  - Ayrılma uyarısı: seçili α `indirilenler` içinde değilse çıkar.
  - Sonuç ekranında APA tablosunun üstünde `Bolumlu` ile "0,05 · 0,01 · 0,001" seçimi. Etiket
    `metinler-v031.ts`'te `ALFA_ETIKETI = "Anlamlılık düzeyi (α)"`; yer tutucudur.
  - Ekrandaki tablo, "Tabloyu kopyala" ve indirme seçili α'nın `SonucAlfaView`'unu kullanır.
  - α değişimi "aynı dosya, farklı başlangıç sayısı" uyarısını tetiklemez ve grupları yeniden oluşturmaz.
  - Şablon kaydı: Sonuç `d.sonuc.alfa`'yı, Gruplar son seçilen ya da şablondan gelen α'yı (`d.sonAlfa`) yazar.
- Consumes: `SonucAlfaView` (Task 8), `metinler-v031.ts` (Task 9).

- [ ] **Step 1: Testleri yaz.**
  - Birim: `alfa_degisince_indirme_uyarisi_yeniden_cikar` (**Review Focus 4**) ve `alfa_varsayilan_sablondan`.
  - e2e:
    - `apa.spec.ts`: α 0,01 seçilince Karar başlığı "(α = ,01)" olur. Atama tablosu ve denge grafiği değişmez.
    - `sonuc.spec.ts`: α değişince tekrar uyarısı çıkmaz.
    - `bayt-esitligi.spec.ts`: Mevcut senaryolardan biri α = 0,01 ile de koşar. Yerel çekirdek tarafı
      `alfa_ile` ile üretilir.
- [ ] **Step 2: Testlerin düştüğünü gör.** Chromium ile → FAIL.
- [ ] **Step 3: Uygula.**
- [ ] **Step 4: Testleri çalıştır.** Bütün web birim testleri ve e2e (Chromium + WebKit) → PASS.
- [ ] **Step 5: Belgeleri güncelle.**
  - `docs/v040-istekler.md` §3'e "v0.3.1 tasarımına taşındı (spec §10/8)" notu.
  - `docs/v031-istekler.md` başına "Tasarım: docs/superpowers/specs/2026-12-16-v031-tur-dengelensin-alfa-design.md" satırı.
  - `docs/kilavuz.md`'deki rol anlatımı yeni alanlara göre (tür / dengelensin / eşit dağıt / kimlik).
- [ ] **Step 6: Commit.** `feat(web): Sonuç ekranında α seçimi; α başına indirme ve ayrılma uyarısı`

### Task 11: Altın dosyaların yenilenmesi (proje sahibi onay kapısı)

**Files:**
- Modify:
  - `crates/core/tests/altin.rs` ve `crates/wasm/tests/atayici.rs`: `V031_GECIS = false`; sabit ve
    dalları kaldırılır.
  - `testdata/altin/1c-*.json`, `testdata/altin/README.md` (gerekirse).

- [ ] **Step 1: Farkı üret, commit etme.**
  `EQUISET_ALTIN_GUNCELLE=1 EQUISET_ALTIN_ANLAMSAL=1 cargo test -p equiset-core --test altin`. Ardından
  `git diff --stat testdata/altin`.
- [ ] **Step 2: Farkı denetle.**
  - Her senaryoda `sayfalar["Atama"]` ve `sayfalar["Denge raporu"]` değişmemiş olmalı.
  - Değişebilecek olanlar yalnızca şunlar:
    - `sayfalar["Parametreler"]`, `sayfalar["APA Tablo"]`, `sayfalar["APA Table"]`, `xlsx_sha256`.
  - Parametreler'deki fark yalnızca şu alanlarda olmalı:
    - `bicim_surumu`;
    - sütun alanları (`tur`, `dengelensin`, `esit_dagit`), `kimlik_sutunu`, `alfa`;
    - `veri_ozeti_*` ve toplam özet;
    - kapalı sütunların okuma uyarıları.
  - Başka bir fark varsa dur ve bildir.
- [ ] **Step 3: DUR.** Farkın özetini (senaryo başına değişen sayfalar ve Parametreler alanları) proje
  sahibine sun. Onay gelmeden commit etme.
- [ ] **Step 4: Onaydan sonra testleri çalıştır.** `cargo test --workspace --locked` → hepsi PASS (`altin` dahil).
  CI'da `wasm-esitlik` ve R işleri de geçmeli.
- [ ] **Step 5: Commit.** `test(altin): v0.3.1 biçimi için bilinçli yenileme (proje sahibi onayı)`. Mesajda
  hangi sayfaların neden değiştiği yazılır.

### Task 12: Üçüncü taraf lisansları (spec §12; Görev 11'den önce yapılır)

**Files:**
- Create: bildirim üreticisi ve testleri (`web/` derleme betiklerinin yanında), elle eklenen bildirimler listesi.
- Modify: HTML derlemesi, arayüzde "Lisanslar" bağlantısı ve görünümü, CI yapıtı, `docs/surum-yayimlama.md`.

- [ ] **Step 1: Başarısız testler.** Lisans dosyası olmayan paket, izinli listede olmayan lisans ve
  kullanılmayan elle kayıt üretimi paketin adıyla durdurur; iki üretim bayt bayt aynıdır; geliştirme paketleri
  (ör. `axe-core`, `nalgebra`) metinde yoktur; `react`, `calamine` ve `tailwindcss` vardır. Aynı metinli iki
  paket tek grupta, kendi telif satırlarıyla yer alır; bir sözcüğü farklı metin ayrı grup olur. İçinde
  `</script>`, `<link href="https://…">` ve `<style>` geçen bir lisans metni sayfada aynen görünür ve
  `check-dist` denetiminden geçer.
- [ ] **Step 2: Üretici.** Kapsam ve içerik spec §12'deki gibi; ağ isteği yok.
- [ ] **Step 3: Arayüz.** "Lisanslar" bağlantısı her ekrandan açılır, klavyeyle kullanılır ve kapanınca odak
  bağlantıya döner; kullanıcının seçimleri kaybolmaz. e2e: file:// altında açılır, içindeki metin ayrı dosyayla
  aynıdır, pencerede `a[href]` yoktur (adresler düz metin), ağ isteği yoktur, axe denetimi geçer.
- [ ] **Step 4: CI ve yayım.** Dosya `equiset-yapit`'a girer; eksik bildirimde `pnpm ci:yerel` durur (bir paketin
  bildirimi geçici olarak çıkarılıp gösterilir). Yayım listesine ekleme ve SHA-256 denetimi adımı yazılır.
- [ ] **Step 5: Boyut.** `scripts/check-dist.mjs` değiştirilmeden geçer. HTML'in önceki ve sonraki boyutu,
  artış ve bütçeye göre durum (uyarı 4 MiB, sınır 5 MiB) rapora yazılır. Commit.

### Task 13: "Sayfa düzeni kararlı değil" iletisi (spec §9; kılavuz yeniden üretilmeden önce)

Ön koşul: PR #12 main'e birleşmiş ve main `v031` dalına alınmış olmalı; kılavuz dizgisinin kodu oradan gelir.

**Files:**
- Modify: `web/kilavuz/typst-derle.ts` ve testleri; gerekirse `web/kilavuz/pdf.ts`.

- [ ] **Step 1: Yinelenebilir örnek.** PR #12'nin gözden geçirmesinde gerçek kılavuzun bir bölümünün başına 2 ya da
  16 satır eklenince yerleşim kararlı olmadı. Böyle bir durumu küçük, sentetik bir belgeyle yeniden üret.
- [ ] **Step 2: Başarısız testler.** Kararsız belgede hata iletisi doğru bölümü ya da sayfayı, yapılacak işi ve
  Typst'in özgün uyarısını içerir; kararsızlık başka bir bölüme taşınınca iletideki yer de değişir. Kararlı belge
  iletisiz derlenir.
- [ ] **Step 3: Yeri bul, iletiyi yaz.** Yer ölçümle bulunur; yöntem uygulayıcıya bırakılır. Kararlı belgenin
  üretim süresi ve PDF'i değişmez (aynı SHA-256).
- [ ] **Step 4: Gerçek kılavuzla dene** (geçici kopyada satır ekleyerek), iletinin önerdiği düzeltmeyi uygula ve
  üretimin geçtiğini göster. Commit.

### Task 14: Kılavuzun v0.3.1 için yeniden üretilmesi (spec §9; Görev 13'ten sonra)

Ön koşul: kılavuz metni için pilot sonrası kesinleşecek maddeler (spec §10) karara bağlanmış olmalı; ilk dört
madde bunu beklemeden yapılabilir.

Proje sahibinin düzeltme listesi (17 Aralık 2026):

- [ ] **Kontrol listesi kutusu.** 13.–14. sayfalarda arka arkaya iki ÖNEMLİ kutusu duruyor. Kontrol listesi
  ayrı bir kutu türü olur: başlığı "KONTROL LİSTESİ", maddeleri işaretlenebilir kutucuklu (☐); yazdırınca da
  işaretlenebilir. Maddelerin metni değişmez. Test: kutu türü, başlık ve her maddede bir kutucuk.
- [ ] **İşaret sırası (kural, proje sahibi).** Her görselin işaretleri metinde ilk geçtikleri sırayla artar (①, ②,
  ③…). Bugün uymayan iki görsel var; işaretlerin numarası görselde ve metinde birlikte değişir, cümlelerin sırası
  ve metni değişmez:
  - 6.4, `sonuc-grafik`: bugün ①③②⑤④ → 2 ile 3'ün ve 4 ile 5'in yeri değişir.
  - 3. bölüm, `dosya-yuklendi`: bugün ①③②④ → 2 ile 3'ün yeri değişir.
  Test bütün görselleri denetler: görseldeki işaret kümesi (üreticinin listesi) ile görselin açıklamasında ilk
  geçen işaretlerin sırası 1, 2, 3… olmalı; eksik, fazla ya da sırasız işaret görselin adıyla hata verir.
  `varyant-tur-sonra`'nın (4.2) işareti görselden önceki cümlede geçer; test bu durumu da tanır. Test önce
  bugünkü kılavuzda iki görselle düşer.
- [ ] **SSS başlığı.** "Sık sorulan sorular / ve sorun giderme" biçiminde dengeli kırılır ("…ve sorun / giderme"
  değil). İçindekiler, kısım sayfası ve üst bilgi tek satır kalır.
- [ ] **Listeden sonraki paragraf.** Listeden sonra gelen paragrafın üstünde paragraf aralığı olur (4. bölüm,
  "Bu adımda en çok karıştırılan…"). Kural bütün kılavuza uygulanır.
- [ ] **Dosya adı cümlesi.** 7. bölümdeki ad örneğine eklenir: "APA tablosu için 0,05 dışında bir anlamlılık düzeyi
  seçtiyseniz adın sonuna bu da eklenir, örneğin `-alfa-0.01`." Bu bir öneridir; kesin metin proje sahibinin
  onayına sunulur.
- [ ] **Kararsız yerleşimin kökü (Görev 13'ün gözden geçirmesi).** `web/kilavuz/sablon/kilavuz.typ`'deki `kart-boyu`,
  ölçülen konum kartın üst boşluğunun altındayken de 1.2em ekliyor; bu, görselin satır içi ile kayan arasında gidip
  geldiği 13 puntoluk bir pencere bırakıyor. PDF zaten değişeceği için burada düzeltilir. Görev 13'ün `KARARSIZ = 91`
  örneği o zaman kararlı hâle gelir; testler başka bir kararsız örnekle (ör. gözden geçirenin `#context` salınımı ya da
  sabitlenmiş bir karar) yenilenir, iletinin yeri doğru gösterdiği yine sınanır.
- [ ] **Dipnot harfleri (proje sahibi, 18 Aralık 2026).** Kılavuz bugün "a"yı eşit dağıtımla tanımlıyor
  (`docs/kullanim-kilavuzu.md`, 6. bölüm, ③). Metin şöyle olur: harfler tablodaki sıraya göre verilir; eşit
  dağıtılan ve dengelemede kullanılmayan bilgiler kendi dipnotlarıyla işaretlenir (spec §7.4).
- [ ] **Ertelenen dizgi maddeleri** ("Sonraki belge PR'ına kalanlar" bölümündeki üç kılavuz dizgisi maddesi):
  burada, testleriyle yapılır.
- [ ] **"APA tablosunda göster" kutusu (Görev 18).** Bilgiler bölümü kutuyu, kimlik benzeri sütunlarda neden
  kapalı önerildiğini ve kullanıcının değiştirebileceğini anlatır.
- [ ] **Pilottan etkilenmeyen içerik cümleleri (proje sahibi, 19 Aralık 2026).** Yalnızca kaynak metin
  (`docs/kullanim-kilavuzu.md`) değişir; PDF şimdi yeniden üretilmez.
  - Dosya adındaki α eki cümlesi (yukarıdaki "Dosya adı cümlesi" maddesi).
  - Dipnot harflerinin tabloda ilk geçiş sırasıyla verildiği cümlesi (yukarıdaki "Dipnot harfleri" maddesi).
  - Kimlik benzeri sütunların kapalı başlaması ve "APA tablosunda göster" kutusunun kapalı önerilmesi, nedeniyle
    birlikte (Görev 18 ve 20).
- **Pilottan sonraya kalanlar:** APA kutusunun metni, Karar sütununun dili, Ort./SS ya da *M*/*SD* seçimi ve
  kılavuz PDF'inin yeniden üretilmesi (tek sefer).
- **Pilottan bağımsız kısım yapıldı:** commit'ler `56bdc51..91a7382`, gözden geçirme onaylı.
- **Gözden geçirme sonrası kararlar (proje sahibi, 19 Aralık 2026; karar verildi):**
  - [ ] **4.1 düzeltmesi (şimdi).** `docs/kullanim-kilavuzu.md` 4.1'deki "kapalı bilgi APA tablosuna girmez"
    cümlesi v0.3.1 davranışını anlatır: kapalı bilgi dengelenmez, ama "APA tablosunda göster" açıksa tabloda yer
    alır. 4.4 ve 6.5 ile tutarlı olur.
  - [ ] **Dosya adı cümlesinin kesin metni (şimdi):** "APA tablosu için 0,05 dışında bir anlamlılık düzeyi
    seçtiyseniz dosya adının sonuna bu düzey de eklenir; örneğin 0,01 için -alfa-0.01." (Yukarıdaki önerilen
    metnin yerine geçer.)
  - [ ] **Başlık satırı bağlaçla bitmez (şimdi, kural genişler).** Bölüm başlığında satır sonunda kalamayacak
    sözcükler: "ve", "ile", "veya" ve "ya da"nın "ya"sı. Test her biri için. **v0.4.0 notu:** İngilizce
    kılavuzda karşılıkları "and", "or", "with".
  - **Bölünmez boşluk yedeği kalır (proje sahibi, 19 Aralık 2026; karar verildi).** Başlık iki dengeli satıra
    bölünemediğinde bağlaç sonraki sözcüğe bölünmez boşlukla bağlanır (`0e19db1`).
  - [ ] **Test ikiye ayrılır (Görev 21'den sonra; gevşetilmiş denetim geri alınır):**
    - Dengeli bölünebilen bir başlık: "tam iki satır" denetimi geri gelir.
    - Dengeli bölünemeyen bir başlık için ayrı test: satır sayısı serbest; hiçbir satır "ve", "ile", "veya" ya da
      "ya" ile bitmez.
  - **Kılavuz 4.1–4.4–6.5 tutarlılığı:** proje sahibi okudu, tutarlı (19 Aralık 2026). Düzeltme turunun gözden
    geçirmesinde açık kalan bu ⚠️ maddesi kapandı.
  - **"Son iki paragraf aynı sayfada" kuralı kalır.**
  - **4. bölümün kısa son sayfası şimdi düzeltilmez;** pilot sonrası metinler bölümü yeniden akıtacak.
  - **İstenmemiş kural yasağı:** bundan sonra istenmemiş bir kural ya da davranış uygulanmadan önce proje
    sahibine sorulur (Global Constraints'e de yazıldı).
- [ ] **Sonra:** kılavuz v0.3.1 dosyasından yeniden üretilir; bütün sayfalar denetlenir (bölüm içinde üçte birden
  büyük boşluk yok, başlık + giriş + görsel aynı sayfada), iki derlemenin SHA-256'sı aynı. Son derlemenin kontrol
  listesine ek (proje sahibi, 19 Aralık 2026): **hiçbir bölüm kısa bir son sayfayla bitmez;** gerekirse önce metin
  kısaltılır, yazı boyutu ve boşluklar küçültülmez. Son derleme raporu "son iki paragraf aynı sayfada" kuralının
  kısa bir son sayfaya yol açıp açmadığını da söyler.

### Task 15: Excel dosya adında α (spec §6.1; Görev 12'den hemen sonra, Görev 11'den önce)

**Files:**
- Modify: `web/src/model/dosya-adi.ts` ve testi, adı gösteren ya da kullanan ekranlar, `docs/kilavuz.md`.
- Test: `web/src/model/dosya-adi.test.ts`, `web/e2e/sonuc.spec.ts`.

**Interfaces:**
- Produces: `sonucDosyaAdi(girdiAdi, createdAtMs, alfa)`. Adı yalnızca bu işlev üretir; ekrandaki ad da onu kullanır.

- [ ] **Step 1: Başarısız testler.**
  - Birim: 0,05'te ad bugünküyle aynı; 0,01 → `-alfa-0.01.xlsx`, 0,001 → `-alfa-0.001.xlsx`; kısaltılan ya da
    temizlenen adlarda da ek korunur.
  - e2e: üç α'da inen dosyanın adı; 0,01'den 0,05'e dönünce ek yok; ekli adla inen dosya ayar kaynağı olarak
    yüklenir ve α'sı gelir.
- [ ] **Step 2: Uygula.** Şablonun (JSON) adı değişmez. Kullanım kılavuzu burada değişmez (Görev 14).
- [ ] **Step 3: `docs/kilavuz.md`'ye kuralı yaz.**
- [ ] **Step 4: Testler (Chromium + WebKit) ve commit.**

### Task 16: Altıncı altın senaryo — kapalı bilgiler ve α = 0,01 (proje sahibi isteği, 18 Aralık 2026; Görev 11'den sonra)

Gerekçe (proje sahibi): Beş 1c senaryosunun hiçbirinde kapalı bilgi yok; v0.3.1'in yeni yolu altın dosyalarda
sabitlenmemiş. Ayrı bir commit'te altıncı senaryo eklenir.

**Files:**
- Modify: `crates/core/tests/altin.rs` (yeni senaryo), `testdata/altin/README.md` (senaryo listesi).
- Create: `testdata/altin/1c-<senaryo>.json` (testle üretilir, elle yazılmaz).
- Test: dosya adı için `web/src/model/dosya-adi.test.ts` ya da yanında bir birim testi.

- [ ] **Step 1: Senaryo.** Sentetik veri, sabit tohum. İçerdikleri:
  - kapalı (`dengelensin = false`), eksik değerli bir `sayi` sütunu;
  - nadir seçenekli, kapalı bir `secenek` sütunu (birleştirme yok);
  - "tek değer + boş" bir sütun;
  - tablodan dışlanan bir tarih sütunu (`kullanilamaz`);
  - `alfa = "0.01"`;
  - *p* < α çıkacak biçimde kurulmuş kapalı bir bilgi: APA tablosunda "Fark anlamlı" hücresi görünür. Kapalı
    bilgi atamayı etkilemediği için değerleri atamadan sonra gruba bağlı kurulabilir; bunun atamayı
    değiştirmediği testle gösterilir.
- [ ] **Step 2: Dosya adı.** Senaryonun girdi adı ve α'sıyla `sonucDosyaAdi` adı `-alfa-0.01.xlsx` ile
  biter (Görev 15'in işlevi).
- [ ] **Step 3: Altını üret, DUR.** Yeni altın dosyanın içeriği (sayfalar, Karar hücreleri, dipnotlar,
  Parametreler) proje sahibine gösterilir. Onay gelmeden commit etme.
- [ ] **Step 4: Onaydan sonra** `cargo test --workspace --locked` ve birim testleri; commit ve push; CI
  `conclusion` ile okunur.

Proje sahibinin onayı ve ekleri (18 Aralık 2026):
- "Son test" sütununun adı **"Kaygı puanı"** olur; değerler aynı kalır. Gerekçe: son test bir sonuç ölçümüdür,
  başlangıç tablosunda örnek olarak durmamalı. Altın yeniden üretilir; commit, `543da1f` ve `44cba8b`'nin
  CI'ı yeşil olmadan yapılmaz.
- **Dipnot harfleri birim testi (yeni altın gerekmez):** eşit dağıtılan bir bilgi ile kapalı bilgilerin birlikte
  olduğu bir tabloda harfler tablodaki ilk geçiş sırasıyla verilir (spec §7.4). Örneğin kapalı bilgi eşit
  dağıtılandan önce geliyorsa "a" kapalınındır.

### Task 17: Tek değer + boş sütunda "herkeste aynı" uyarısı (proje sahibi onayı, 18 Aralık 2026)

Görev 16'da bulundu (koddan okunarak). d = 1 olup boş hücre de içeren sütun spec §7.1'e göre sabit sayılmaz.
Çekirdek yine de `SabitSutun` uyarısını veriyor (`schema/suggest.rs`, `d == 1` dalı). Bilgiler ekranı da satırın
altında "“…” sütununda herkeste aynı değer var; bu sütun dengelemeye bir şey katmaz." yazıyor.

- [ ] **Step 1: Başarısız testler.**
  - Çekirdek: d = 1 + boş hücreli sütunda `SabitSutun` yok; boş hücresiz d = 1 sütunda var.
  - e2e (Chromium + WebKit): bu sütunda uyarı metni görünmez, anahtar açılabilir. Önce tarayıcıda hatanın
    görüldüğü gösterilir.
- [ ] **Step 2: Düzelt.** Ayrı bir commit. `kodlama rolü` ve öteki davranışlar değişmez; altın dosyalar
  değişmemeli (değişirse dur).
- [ ] **Step 3:** testler, commit, push; CI `conclusion` ile okunur.

### Task 18: "APA tablosunda göster" kutusu ve kimlik benzeri sütunlar (spec §13; proje sahibi kararı A, 18 Aralık 2026)

Görev 17'den sonra, Görev 14'ten önce (kılavuz kutuyu anlatır).

**Kararlar (spec §13):** kutu yalnızca kapalı satırlarda; açık bilgiler her zaman, kimlik sütunu hiçbir zaman
tabloda değil. Kimlik benzeri = bütün dolu hücreler ondalıksız, hepsi farklı, her biri ≥ 9 basamak (baştaki sıfır
dahil). Neden satırı yer tutucusu `web/src/metinler-v031.ts`'te. Şablon ve Parametreler seçimi saklar; eski
dosyalarda varsayılan "göster". Kullanıcının seçimi iki yönde öneriyi geçersiz kılar.

**Saklama biçimi (18 Aralık 2026, düzeltildi).** İlk biçim (gizlenen sütunu `tur = kullanilamaz` yazmak)
denendi ve tutmadı: spec §4.2'ye göre sürüm 2 şablonundaki `kullanilamaz` yeni dosyadan yeniden önerilir
(`sablon/eslestir.rs` `tur_coz`), bu yüzden kullanıcının "gizle" seçimi şablon gidiş-dönüşünde kayboluyor.
Proje sahibinin §13'teki kuralı uygulanır: **yeni alan.**
- Sütun başına `apa_goster: bool` (yapılandırma ve şablon sürüm 2), serde varsayılanı `true`. Eski dosyalarda
  (alan yok) `true`. `BICIM_SURUMU` ve şablon sürümü değişmez; sürüm 2 henüz yayımlanmadı.
- Anlamı: yalnızca kapalı (`dengelensin = false`), kimlik olmayan, `tur ∈ {sayi, secenek}` sütunda etkilidir.
  `false` ise sütun APA tablosuna, veri özetlerine ve okuma uyarılarına girmez (§7.1'deki "kullanılan sütun"
  tanımından çıkar). Açık sütunda ve kimlikte yok sayılır; arayüz bunlarda `true` yazar.
- Kimlik benzeri işareti `ColumnSchema`'da durur (`kimlik_benzeri`, `schema/suggest.rs`).
- **Altın geçiş modu:** alan her sütunun Parametreler JSON'unu değiştirdiği için altı altın dosya şimdi
  yenilenmez. `crates/core/tests/altin.rs` ve `crates/wasm/tests/atayici.rs`'e geçiş sabiti geri gelir
  (ör. `APA_GOSTER_GECIS = true`). Bu modda Parametreler sayfası ve `xlsx_sha256` karşılaştırılmaz; Atama,
  Denge raporu, APA Tablo ve APA Table karşılaştırılmaya devam eder. Doğrudan çekirdek = wasm bayt eşitliği
  sürer. Altı dosya pilot sonrası metin değişikliğiyle birlikte tek seferde, proje sahibinin onayıyla
  yenilenir; geçiş sabiti o commit'te kalkar.

**Ek karar (proje sahibi, 18 Aralık 2026; spec §13): kimlik benzeri sütunlar Bilgiler'de kapalı başlar.**
- Satırda nedeni yazar (yer tutucu `web/src/metinler-v031.ts`, §10/10; tabloya alınmama açıklamasıyla aynı
  metin olabilir).
- Kullanıcı açarsa sütun dengelenir; açık satırda kutu yoktur. Kapatırsa kutu yine kimlik benzeri önerisiyle
  (kapalı) gelir, kullanıcı değiştirmediyse.
- Kayıtlı şablon ve sonuç dosyası kendi seçimiyle açılır (açık kaydedilmiş kimlik benzeri sütun açık gelir);
  bunu bir test gösterir.
- **Önce tara, sonra değiştir:** altı altın senaryoda (ve `1b-tekrar`) varsayılanlarla kurulan bir yapılandırma
  ve kimlik benzeri bir sütun var mı bakılır. Atama ya da denge raporu değişecekse **dur ve proje sahibine
  bildir**; değişmeyecekse taramanın sonucu rapora yazılır.

- [ ] **Step 1: Başarısız testler.**
  - Başlangıç durumu: kimlik benzeri sütun kapalı başlar ve neden satırı görünür; şablondan ya da sonuç
    dosyasından açık gelen kimlik benzeri sütun açık kalır.
  - Çekirdek öneri: TC kimlik (11 basamak), telefon ("0532…" ve "532…"), 10 haneli öğrenci numarası →
    kimlik benzeri. 6 haneli gelir, ondalıklı tepki süresi, 0–8 ön test → değil. Tekrar eden bir değer, tek bir
    8 basamaklı değer ve tek bir ondalıklı değer kuralı bozar.
  - Model (birim): kimlik benzeri kapalı sütunda kutu kapalı başlar ve yapılandırmada `apa_goster = false` yazılır (`tur` korunur);
    kullanıcı açarsa öneri geçersiz kalır (iki yön). Açık sütunda kutu yoktur ve yapılandırma etkilenmez. Şablon
    gidiş-dönüşü seçimi korur. Sürüm 1 şablonu ve v0.3.0 sonucu kimlik benzeri sütunu "göster" açar.
  - e2e (Chromium + WebKit): kapalı satırda kutu ve neden satırı; kutu açılınca neden satırı kalkar; açık
    satırda kutu yok; axe geçer.
- [ ] **Step 2: Uygula.** Çekirdek işareti, `pnpm tipler`, arayüz modeli ve Bilgiler satırı.
- [ ] **Step 3: Belgeler.** `docs/kilavuz.md` §7.1'deki tabloya giren sütunlar kuralı. Kullanım kılavuzu
  Görev 14'te.
- [ ] **Step 4:** testler (cargo, tsc, birim, e2e), commit, push; CI `conclusion` ile okunur.

### Task 20: Her değeri farklı seçenek sütunları kimlik benzeri (spec §13, ek karar 18 Aralık 2026; Görev 14'ten önce)

Gerekçe: 20 ya da daha az satırlı listelerde ad soyad, e-posta ve "+90 …" telefonu `secenek` öneriliyor ve kapalıyken
bile APA tablosuna giriyor; katılımcı adları yayımlanacak tabloda görünür.

- **Kural:** `secenek` türünde, dolu hücrelerinin hepsi farklı olan sütun kimlik benzeridir. Böyle bir sütun kapalı
  başlar, "APA tablosunda göster" kapalı önerilir ve satırda nedeni yazar. Bu Görev 18'deki davranışın aynısıdır;
  aynı işaret (`kimlik_benzeri`) ve aynı neden metni kullanılır.
- `sayi` sütunları bu kurala girmez; onlarda 9 basamak kuralı sürer. Kullanıcının seçimi öneriyi iki yönde de
  geçersiz kılar.
- Kayıtlı şablon ve sonuç dosyası kendi seçimiyle açılır (Görev 18 ile aynı).

- [ ] **Step 1: Başarısız testler** (çekirdek; birim ve e2e Görev 18'deki gibi).
  - 15 kişilik listede ad soyad, e-posta ve "+90 5xx xxx xx xx" telefonu kimlik benzeridir: kapalı başlar, kutu
    kapalıdır, neden satırı görünür.
  - Aynı sütunlar 20'den fazla satırlı listede de tabloya girmez (`kullanilamaz` ya da kimlik benzeri).
  - 15 kişilik listede 3 seçenekli cinsiyet ve 0–8 ön test etkilenmez.
  - Kenar durumlar: tek dolu hücreli sütun, bir değeri iki kişide olan sütun (kimlik benzeri değil), Görev 17'deki
    "tek değer + boş" sütun (değişmez).
- [ ] **Step 2: Uygula.** `schema/suggest.rs`'teki `kimlik_benzeri` işaretini `secenek` önerisi alan sütunlar için
  genişlet. Altın dosyalar değişmemeli (senaryolar açık rolle kurulu); değişirse dur.
- [ ] **Step 3:** `docs/kilavuz.md` kuralı; testler (cargo, tsc, birim, e2e), commit, push; CI `conclusion` ile okunur.

### Task 21: CI araç indirmelerini önbelleğe alma (düşük öncelik; proje sahibi isteği, 19 Aralık 2026)

v0.3.1'i bekletmez; uygun bir arada yapılır.

Gerekçe: 18 Aralık 2026'da GitHub runner'ı github.com'a bağlanamadığı için `456d7f0`'ın CI'ı iki kez düştü. İlk
denemede binaryen ve wasmtime indirmesinde `curl: (7) Failed to connect`, ikincisinde Typst indirmesinde
`curl: (28) SSL connection timeout` alındı. Aynı saatlerde `eb15128`'in checkout adımı da aynı nedenle düştü.

**Files:** `.github/workflows/ci.yml` (binaryen ve Typst `ci` işinde, wasmtime `wasm-esitlik` işinde).

- [ ] **Step 1: Önbellek.**
  - binaryen, wasmtime ve Typst arşivleri `actions/cache` ile önbelleğe alınır.
  - Anahtar, araç sürümü ile `tools.env`'deki SHA-256'dan oluşur: `BINARYEN_VERSION` + `BINARYEN_SHA256`,
    `WASMTIME_VERSION` + `WASMTIME_SHA256`, `TYPST_VERSION` + `TYPST_SHA256`.
  - Önbellekten gelen arşivin SHA-256'sı da her çalışmada `sha256sum -c` ile doğrulanır; bu denetim yalnızca
    indirmede yapılmaz. Tutmazsa iş durur.
- [ ] **Step 2: Yeniden deneme.** Bu indirmelerdeki `curl` çağrılarına `--retry 3 --retry-all-errors
  --connect-timeout 30` eklenir. Böylece Typst adımındaki 5 dakikalık bekleme de kısalır.
- [ ] **Step 3: Davranış değişmez.** Derlenen HTML'in SHA-256'sı önbelleksiz çalışmada (ilk koşu) ve önbellekli
  çalışmada (ikinci koşu) aynıdır. İki koşunun bağlantıları ve SHA'ları rapora yazılır.
- [ ] **Step 4:** commit, push; CI `conclusion` ile okunur.

### Task 19: Kapalı bilgilerde sütun başına permütasyon akışı (proje sahibi kararı, 18 Aralık 2026)

Zamanlama: pilot sonrası altın yenilemesiyle birlikte. Kapalı bilgisi olan altın dosyaların APA sayfaları değişir;
yenileme proje sahibinin onayıyla tek seferde yapılır.

Gerekçe (Görev 18'in gözden geçirmesi): bugün bütün kapalı bilgiler permütasyon testi için aynı akıştan sırayla
çekiyor (`crates/core/src/balance.rs`). Bu yüzden permütasyonlu kapalı bir sütunu gizlemek, tabloda ondan sonra
gelen kapalı bilgilerin *p* değerlerini değiştiriyor.

- [ ] **Step 1: Başarısız testler.**
  - Kapalı bir sütunu gizlemek ya da göstermek başka hiçbir satırın *p* değerini değiştirmez. Testte
    permütasyonlu iki kapalı seçenek sütunu ve permütasyonsuz kapalı sütunlar olur.
  - Dengelenen bilgilerin *p* değerleri v0.3.0 ile bit düzeyinde aynı kalır. Mevcut altın dosyaların Denge
    raporu ve dengelenen satırları değişmez.
  - "+90 5xx xxx xx xx" biçimindeki telefon sütunu metin olarak okunur ve APA tablosuna girmez. Test iki boyutta
    yapılır: 20'den fazla satır ve 20 ya da daha az satır. Bugünkü kurala göre küçük listede sütun `secenek`
    önerilebilir ve tabloya girebilir; öyleyse dur ve bildir.
- [ ] **Step 2: Uygula.**
  - Kapalı her bilginin permütasyon akışı tohumdan ve sütunun dosyadaki özgün sütun numarasından (`index`)
    belirlenimci olarak türetilir. Tablodaki sıraya bağlanmaz.
  - Dengelenen bilgilerin akışı (`Akis::Permutasyon`) ve çekim sırası değişmez.
  - Türetme yöntemi (ör. mevcut akış türetme düzenine sütun numarasını eklemek) spec §7.2'ye yazılır.
- [ ] **Step 3:** testler, R doğrulaması (kapalı bilgilerin *p*'si R tarafında da aynı akışla mı hesaplanıyor
  bakılır), commit, push; CI `conclusion` ile okunur. Altın dosyalar bu commit'te yenilenmez; pilot sonrası
  yenilemede proje sahibinin onayıyla yenilenir. O zamana kadar değişen altınlar geçiş modunda bekler; geçiş
  APA sayfalarını yalnızca kapalı satırlar için atlayacak kadar dar tutulur.

## Pilot sonrası (proje sahibi, 19 Aralık 2026; karar verildi)

Pilot kapandı; kayıt `docs/pilot-kaydi.md`'de. Pilotlar v0.3.0 ile yapıldı, yeni hata bildirilmedi. v0.5.0
(`v050` dalı) v0.3.1 yayımlandıktan sonra başlar. **Değişti (proje sahibi, 20 Aralık 2026):** v050'nin (a) çekirdek
ve (b) doğrulama görevleri, paralel çalışma kuralıyla v031'in pilot sonrası işleriyle paralel başlar.

- [ ] **Görev 22: §10 metin tablosu (onay kapısı).** Tek bir tabloda, her madde için:
  - yeri (ekran ya da dosya);
  - v0.3.0 metni;
  - bugünkü v0.3.1 metni;
  - önerilen kesin metin.

  Tablonun en üstünde pilottaki üç yer durur:
  - a) 2. adımdaki anahtar;
  - b) "Tür değiştir" düğmesi;
  - c) "Her grubu birebir eşit dağıt".

  Her biri için ekrandaki metnin, kılavuza bakmadan, ilgili soruyu yanıtlayıp yanıtlamadığı gösterilir:
  - a) "Bu açık/kapalı olursa ne olur?"
  - b) "Bu düğme neyi değiştirir?"
  - c) "Bu kutu işaretlenirse ne olur?"

  Yanıtlamıyorsa en çok bir iki cümlelik bir ekran içi açıklama önerilir. Kaynak kullanım kılavuzunun 4.1, 4.2 ve
  4.3 metinleridir. Katılımcıların bildireceği yeni maddeler tabloya eklenir. **Onaydan önce hiçbir metin
  uygulanmaz.**
- [ ] **Görev 23: Denge grafiği seçenekleri (onay kapısı).**
  - 2–3 seçenek önerilir; her biri için örnek dosyayla bir ekran görüntüsü hazırlanır.
  - Önce v0.3.0 tasarım belgesindeki (`2026-12-14-v030-apa-denge-grafigi-design.md`) kararlar okunur; zaten
    yapılanlar yeniden önerilmez.
  - Her seçeneğin hangi metinleri değiştirdiği yazılır.
  - Katılımcıların yanıtı gelince seçenekler buna göre daraltılır.
  - Grafik değişikliği v0.3.1'e girer. Kılavuz görselleri yalnızca bir kez üretilir.
  - **Yapıldı (20 Aralık 2026):** seçenekler `docs/superpowers/specs/2026-12-20-grafik-secenekleri/`'de.
- **Görev 22 ve 23 onaylandı (proje sahibi, 20 Aralık 2026; karar verildi).**
  - Kesin metinler `docs/superpowers/specs/2026-12-20-v031-metin-tablosu.md`'nin "Kararlar" bölümündedir.
  - Grafikte seçenek C kabul edildi.
- [ ] **Görev 24: Metinlerin uygulanması.** Metin tablosundaki "Kararlar"ın hepsi uygulanır:
  - arayüz (a, b, c, 7d-1, 7d-2, 9b, 10, bölüm 3'teki yerler, bölüm 4'teki 1. gözlem);
  - çekirdek APA metinleri (Ort. (SS), Not cümlesi, "orantılı dağıtım yapılamadı" ve EN karşılıkları);
  - metni harfi harfine sabitleyen testler (`metin-tablosu-olgular.md` bölüm 3'teki liste).

  Kurallar:
  - Kullanım kılavuzunun kaynak metni aynı görevde güncellenir; PDF yeniden üretilmez (sıradaki 5. adım).
  - a'da 900 pikselin altında "dengelenir / dengelenmez" yazısı gizlenir. e2e iki genişlikte denetler.
  - Bölüm 4'teki 1. gözlem: kapalı ve kullanılamaz sütunda tür yazısı "kullanılamaz" olur. Önce düşen bir test
    yazılır.
  - **Çekirdek APA metinleri: seçenek A (proje sahibi, 20 Aralık 2026; karar verildi).** Görev 24 yalnızca
    arayüz metinlerini ve kılavuzun kaynak metnini kapsar. Çekirdek APA metinleri Görev 24b'dedir; geçiş modu
    genişletilmez, hiçbir test gevşetilmez.
- **Görev 24, arayüz kısmı yapıldı:** `a790886..bbfe110`, gözden geçirme onaylı. Kararlar (proje sahibi, 20 Aralık
  2026; karar verildi):
  - **Kılavuz kaynak yaması:** `docs/superpowers/plans/bekleyen/kilavuz-metin-gorev24.patch` olarak depoda durur;
    kılavuzun kaynağına şimdi uygulanmaz. Sıranın 5. adımında, görsellerin yeniden üretilmesiyle ve Görev 25'in
    kılavuz değişiklikleriyle birlikte yeniden uygulanır.
  - **Bekleyen yamaya 5. adımda eklenecek değişiklikler** (proje sahibi, 20 Aralık 2026). Kaynak: Görev 25
    raporu, "Kılavuz §6.4'ün ihtiyacı".
    - **6.4 girişi:** önce başlık cümlesi ve özet listesi görünür; grafik "Ayrıntılı grafik" açılınca görünür.
    - **Görseller:** iki görsel olur, kapalı durum (özet) ve açık durum (grafik); işaretler yeniden numaralanır.
      Özet için yeni seçiciler: `grafik-ozeti`, `ozet-satiri`, `ozet-yakin`, `ayrintili-grafik`. Mevcut grafik
      seçicileri bölüm açıldıktan sonra görünür.
    - **Özet cümlesinin okunuşu:** eksik göstergesi kalıbı, "Grafikteki diğer N satırda …", "ve N satır daha
      (ayrıntılı grafikte)" ve orantılı bilgiler için eklenen gri satır.
    - **④ yön maddesi** (20 Aralık 2026'da düzeltildi, Görev 27): yön v0.3.0'daki gibi kalır (deney solda,
      etiketler işaretsiz). Kılavuza yalnızca bir şey eklenir: grafiğin yanındaki Fark sütunu işaretsizdir
      (mutlak değer); işaretli SMD APA tablosundadır.
    - **▲ açıklama satırı** anılır: "▲ küçük fark (|fark| ≥ 0,1)".
    - **Grup başlığı:** "Orantılı dağıtılan bilgiler" (büyük harfli görünümü "ORANTILI DAĞITILAN BİLGİLER").
    - **6.3'teki Yaş satırı:** "bunu grafikteki Yaş satırında görürsünüz" cümlesi özet listesini de anar.
  - [ ] **`TABAKALAMA_KAPALI` son cümlesi** metin tablosundaki kesin metne çevrilir (`web/src/hatalar.ts:179`
    ve onu sabitleyen testler). Görev 25'ten sonra yapılır.
  - Kilitli satırlarda "dengelenmez" yazısı kalır.
  - [ ] **"türü değiştir" bağlantısı** (proje sahibi, 20 Aralık 2026; karar verildi): yalnızca türü "kullanılamaz"
    olan satırlarda gizlenir. Kapalı ama kullanılabilir satırlarda kalır, çünkü tür APA tablosundaki gösterimi
    (ortalama mı, oranlar mı) belirler. İki durum birer testle gösterilir. Görev 25'ten sonra yapılır.
  - [ ] **"eşit dağıt" taraması** (proje sahibi, 20 Aralık 2026; karar verildi).
    - `docs/kilavuz.md:313` "orantılı dağıtılıp" olur.
    - Depoda (arayüz, çekirdek, docs, kılavuz kaynağı, testler) "eşit dağıt", "birebir eşit" ve "eşit dağıtım"
      geçen her yer taranır ve iki sınıfa ayrılır:
      - (a) orantılı dağıtımı anlatan yerler: değişir;
      - (b) gerçekten eşitliği anlatan yerler (eşit büyüklükte gruplar gibi): kalır.
    - Liste proje sahibine getirilir.
    - Çekirdek ve altın dosyaya dokunan yerler Görev 24b'ye, kılavuz kaynağındakiler bekleyen yamaya girer.
    - **Yapıldı ve onaylandı (proje sahibi, 20 Aralık 2026; karar verildi):** liste
      `docs/superpowers/specs/2026-12-20-esit-dagit-taramasi.md`'dedir (`de6e948`). (b) sınıfındaki 15 yer ve
      tarihli kayıt belgeleri değişmez. Sıra:
      1. [ ] **Görev 24c, Görev 25'ten sonra tek commit:** arayüzdeki 10 yer, `docs/kilavuz.md:313`, "türü
         değiştir" gizlemesi ve tabakalama uyarısının son cümlesi. Görev 25'ten eklenenler (proje sahibi, 20
         Aralık 2026; karar verildi):
         - **Orantılı dağıtılan bilgilerin ▲ satırları özete girmez.** Bu satırlar ayrıntılı grafikte kendi
           başlıkları altında görünmeye devam eder.
           - Bu bilgilerde ▲ varsa özetin sonuna tek bir gri satır eklenir (yer tutucu): "Orantılı dağıtılan
             bilgilerde tam bölünemeyen kişilerden kalan küçük farklar var; ayrıntılı grafikte."
           - Test: başlık "bütün bilgilerde çok yakın" derken özette ▲ satırı çıkmaz.
           - [ ] **Görev 24c düzeltmesi** (proje sahibi, 20 Aralık 2026; karar verildi). Gri satır, özet listesi
             boşken de gösterilir. Metin değişir; doluyken de boşken de aynı metin kullanılır: "Orantılı dağıtılan
             bilgilerde, kişiler tam bölünemediği için kaçınılmaz küçük farklar kaldı; ayrıntılı grafikte
             görebilirsiniz." Test: liste boş, başlık "bütün bilgilerde çok yakın", altında yalnızca bu satır
             var. Görev 24c'nin gözden geçirmesinden çıkacak düzeltmelerle aynı turda yapılır.
         - ~~`docs/kilavuz.md:350` güncellenir: eksen yönü eksi solda, artı sağda; etiketler işaretli.~~ Görev
           27'ye taşındı (eksen kararı değişti, 20 Aralık 2026).
         - Özet listesine `role="list"` eklenir (WebKit/VoiceOver; Görev 25'in gözden geçirmesi).
         - Değer sütunlarının sırası (Fark, Deney, Kontrol) değişmez.
      2. Çekirdekteki 33 yer Görev 24b'ye girer. `1c-cokme`'deki iki hücre, yenileme raporunda "onaylı metin
         değişikliği" sınıfında görünür.
      3. Kılavuz kaynağı bekleyen yamayla değişir. Görsellerin metin dosyası ve görsel üreticisinin etiketi 5.
         adımda değişir.
    - **Üç test verisinin adı** (`web/kilavuz/typst.test.ts:455, 468, 473`): yalnızca altın dosya adlarına ya da
      yollarına yansımıyorsa değiştirilir; yansıyorsa olduğu gibi kalır. Görev 24c'de denetlenir.
- [ ] **Görev 24b: Çekirdek APA metinleri ve altın yenilemesi, tek commit** (Görev 19'dan sonra).
  - **Altın yenileme ve kanca** (proje sahibi, 20 Aralık 2026; karar verildi). Altın dosyalar projenin kendi aracının
    ürettiği çıktılardır.
    - Araç dosyaları kendi içinde yazıyorsa (cargo/pnpm yenileme modu) bu, kanca kuralının kapsamında değildir.
    - Yenileme komut satırında `>` ya da `tee` ile yazıyorsa üreticiye bir çıktı yolu seçeneği eklenir (ör.
      `--cikti testdata/altin/…`). Bu değişiklik, commit'ten önce sahibe gösterilen farka girer.
    - Kancayı atlatmak için başka bir yol (geçici dosya + `cp`, satır içi node) kullanılmaz.
  - Kapsam: "Ort. (SS)" (yalnızca Türkçe tablo), Not cümlesi (TR ve EN), "orantılı dağıtım yapılamadı" ve EN
    " Stratified allocation was not possible.", dipnot metinleri.
  - **Akış (proje sahibi, 20 Aralık 2026; karar verildi, 2. yol; açık soru kapandı).** "Ayrı commit" isteği geri
    alındı; iki değişikliği birbirinden ayıran şey, sınıflandırılmış fark raporudur.
    1. Görev 19 tamamlanmış ve CI'ı yeşil.
    2. Çekirdek APA metinleri yerelde değiştirilir; push edilmez.
    3. Altın test yerelde çalıştırılır. Fark, aşağıdaki iki sınıfa ayrılarak proje sahibine getirilir. Raporda
       Atama ve Denge raporunun değişmediği de yer alır.
    4. Onaydan sonra metinler ve yenilenen altın dosyalar tek commit olur. Commit mesajında iki sınıf ve her
       sınıfın hücre sayısı yazılır. Ardından push edilir; CI yeşil olmalıdır.
- [ ] **Altın yenilemesinin onay isteği (proje sahibi, 20 Aralık 2026; karar verildi).**
  - Altın farkı, değişen her hücre sınıflandırılarak getirilir. Her hücre şu iki sınıftan birine girmelidir:
    1. Metin tablosundaki onaylı bir metin değişikliği: "Ort. (SS)", Not cümlesi, "orantılı dağıtım", dipnot.
    2. Görev 19'dan gelen, kapalı bir satırdaki *p* değeri.
  - Hiçbir sınıfa girmeyen tek bir hücre bile varsa yenileme yapılmaz; durulur ve proje sahibine gösterilir.
  - Atama ve Denge raporu sayfalarının değişmediği ayrıca doğrulanır.
- [ ] **Görev 25: Denge grafiği, seçenek C** (karar verildi, 20 Aralık 2026).
  - **Özet önce:** grafiğin yerinde, yalnızca küçük farkı olan satırlar düz cümlelerle listelenir. Örnek: "İl ·
    İstanbul: Kontrol grubunda daha fazla (Deney %22,2 · Kontrol %29,6)".
    - Ardından: "Grafikteki diğer N satırda iki grup birbirine çok yakın."
    - Eksik göstergesi satırları 7d-1 kalıbıyla yazılır: "“Yaş” bilgisi boş olanlar: …".
    - En çok 10 satır gösterilir; kalanlar için "ve N satır daha (ayrıntılı grafikte)" yazılır.
    - Satır sırası grafikteki sırayla aynıdır (20 Aralık 2026'da düzeltildi: grafik ve tablo farklı sıralıdır;
      tablonun dosya sırası farklı kalır).
  - **Ayrıntılı grafik:** bugünkü grafik "Ayrıntılı grafik" başlığı altında katlı durur.
    - **Eksen yönü düzeltilir; v0.3.0 tasarımındaki aynalama kararı kalkar.**
      - Eksi solda, artı sağda; etiketler işaretlidir (−0,2 … 0,2).
      - Sol altta "Kontrol grubunda daha fazla", sağ altta "Deney grubunda daha fazla" yazar (kullanıcının grup
        etiketleriyle).
      - Fark sütunundaki işaret ile noktanın yönü her satırda uyuşur. Bunu bir test denetler.
    - Katlı grafikte ▲ için tek satırlık açıklama: "▲ küçük fark (|fark| ≥ 0,1)".
  - Başlık cümlesi, erişilebilirlik (`aria-describedby`) ve "Aynı bilgiler aşağıdaki tabloda" bağlantısı kalır.
  - Katılımcıların yanıtı gelirse ince ayar yapılır; ana yön değişmez.
  - Kullanım kılavuzunun 6.4 bölümü ve görselleri buna göre yeniden yazılır. Görseller sıranın 5. adımında, tek
    seferde üretilir.
  - Deneme kodu (`scratchpad/grafik-deneme`) yalnızca fikir kaynağıdır; kod yeniden yazılır.
- **Onaylardan sonra sıra:**
  1. metinler ve grafik;
  2. Görev 19;
  3. altın dosyaların tek seferde yenilenmesi (onayla);
  4. geçiş modunun kaldırılması: **Görev 24b ile kapandı** (proje sahibi, 20 Aralık 2026). `APA_GOSTER_GECIS` ve
     `KAPALI_AKIS_GECIS`, altın yenilemesiyle aynı commit'te kaldırıldı;
  5. kılavuzun yeniden üretilmesi (kısa son sayfa denetimi dahil);
  6. son inceleme ve yayım (her adım onayla).

### Task 27: Aynalı eksen geri gelir, Fark sütunu işaretsiz (proje sahibi kararı, 20 Aralık 2026; Görev 24c'den sonra)

Gerekçe (proje sahibi): grafiğin iki yanı, yanındaki Deney | Kontrol sütunlarıyla aynı yönde olsun. Görev 25'in
eksen düzeltmesi bu görevle geri alınır.

- [ ] **Eksen:**
  - deney solda, kontrol sağda;
  - eksen etiketleri işaretsiz (0,2 · 0,1 · 0 · 0,1 · 0,2);
  - sol altta "{deney} grubunda daha fazla", sağ altta "{kontrol} grubunda daha fazla", kullanıcının grup
    etiketleriyle.
- [ ] **Fark sütunu:** grafiğin yanındaki Fark sütunu mutlak değerle yazılır (İstanbul "0,170"). APA tablosundaki
  işaretli SMD değişmez. Ayrıntılı tablodaki SMD de değişmez; ayrıntılı tablo değişirse bu bir sapmadır ve
  durulup sorulur.
- [ ] **Ekran okuyucu metni** (proje sahibi, 20 Aralık 2026; karar verildi).
  - Her satırın erişilebilir metni, işaretsiz Fark'ı ve yönü sözle verir; dili özet listesiyle aynıdır:
    - "İstanbul: fark 0,170; Kontrol grubunda daha fazla."
    - Fark 0 ise: "Lisans: fark 0,000; iki grupta aynı."
  - Grup adları kullanıcının etiketlerinden gelir.
  - ▲ olan satırlarda başa "küçük fark" eklenir.
  - Metinler yer tutucudur ve `metinler-v031.ts`'te durur.
  - Test: üç durum (deneyde fazla, kontrolde fazla, eşit).
- [ ] **Görev 27 düzeltmesi: ekran okuyucu metni** (proje sahibi, 20 Aralık 2026; karar verildi; Görev 27'nin
  gözden geçirme bulgularıyla aynı turda).
  - Değerler de okunur, özet listesiyle aynı sırada. Grup adları kullanıcının etiketlerinden gelir. Örnek: "İl,
    İstanbul: küçük fark; fark 0,170; Kontrol grubunda daha fazla (Deney %22,2, Kontrol %29,6)."
  - Fark tanımsızsa ("—") yön söylenmez. Değer varsa okunur; yoksa "—" yerine "değer yok" okunur. Örnek: "Yaş:
    fark hesaplanamadı (Deney 44,08, Kontrol değer yok)." Sahibin örneğinde "Kontrol —" yazıyordu; "değer yok"
    kuralına göre okunur biçimi budur.
  - Testler dört durumu kapsar: deneyde fazla, kontrolde fazla, eşit, tanımsız.
- [ ] **Yön testi uyarlanır:**
  - Her satırda nokta, değeri büyük olan grubun yanında durur.
  - Fark sütunundaki sayı, noktanın merkeze uzaklığıyla tutarlıdır.
  - Test önce bugünkü (aynasız) grafikte düşer.
- **Değişmeyenler:** Görev 25'in öteki parçaları (özet listesi, ▲ açıklaması, eksik göstergesi satırları, sıra
  kuralı) ve Görev 24c'deki değişiklikler.
- [ ] **Belgeler:**
  - `docs/kilavuz.md:350` bu düzene göre yazılır.
  - v0.3.0 tasarım belgesindeki not zaten düzeltildi.
  - Kullanım kılavuzu 6.4'ün "④ yön maddesi tersine döner" notu kalkar: yön v0.3.0'daki gibidir, yalnızca Fark
    sütunu işaretsizdir. Bu, bekleyen yamaya 5. adımda eklenecekler listesinde düzeltilir.

### Task 28: Kabukla dosya yazmayı engelleyen kanca (proje sahibi kararı, 20 Aralık 2026; Görev 27 kapandıktan sonra)

Gerekçe: "dosyalar yalnızca düzenleme aracıyla değiştirilir" kuralının ihlali üç kez görüldü (Görev 14, Görev 20,
v050 Görev 6). Yürütme: küçük bir görev, kendi gözden geçirmesiyle.

**Files:** `.claude/settings.json` (depoda), `scripts/kanca/kabuk-yazma.mjs`, `scripts/kanca/kabuk-yazma.test.mjs`.

- [ ] **Kanca.** PreToolUse kancası, matcher `Bash`. Komut metni betiğe verilir. Betik reddederken çıkış kodu
  2'yle çıkar ve şu iletiyi yazar: "Depo içindeki `<yol>` dosyasına kabukla yazılamaz (proje kuralı: dosyalar
  yalnızca düzenleme aracıyla değiştirilir). Edit ya da Write aracını kullanın. Geçici dosyalar için scratchpad
  klasörünü ya da /tmp'yi kullanabilirsiniz."
- [ ] **Reddedilenler:**
  - Hedefi depo içinde olan şu yazmalar:
    - `sed -i` / `sed --in-place`, `perl -i`;
    - `tee` (`-a` dahil);
    - `>` ve `>>` yönlendirmeleri;
    - bir dosyaya yönlendirilen heredoc.
  - `cp`, `mv`, `install`, `rsync`: hedef depo içindeyse ve uzantı metin türündeyse reddedilir. Metin türleri:
    `.rs .ts .tsx .js .mjs .md .json .typ .R .yml .yaml .toml .css .html .txt .csv`. İkili uzantılar
    (`.png .jpg .pdf .xlsx .ttf .otf .woff2` vb.) serbesttir. `git mv` serbesttir.
  - `node -e`, `python -c`, `python3 -c`: komut metninde `writeFileSync`, `appendFileSync`, `createWriteStream`,
    `write_text`, `write_bytes` ya da yazma kipiyle `open(` varsa reddedilir.
- [ ] **Serbest olanlar:**
  - depo dışındaki yollar: `/tmp`, `/private/tmp`, scratchpad, `$RUNNER_TEMP`;
  - `/dev/null`, `2>&1`, `>&2`;
  - `git check-ignore` ile yoksayılan yollar;
  - yönlendirilmeyen heredoc (`git commit -m "$(cat <<'EOF' …)"`);
  - `sed -n` ve öteki okumalar;
  - derleme komutları (`pnpm`, `cargo`, `rustfmt`).

  Tırnaklı dizgiler ve heredoc gövdeleri taramadan önce atılır.
- [ ] **Çökmede engellemez.** Betik beklenmedik bir hatayla çökerse 2 dışında bir çıkış koduyla çıkar. Komut
  engellenmez, uyarı görünür. Bunun da testi olur.
- [ ] **Testler** (`pnpm test:unit` içinde): reddedilmesi gereken komutlar, izinli komutlar, tırnak içindeki `>`.
  Kaçak denemeleri de sınanır:
  - /tmp'de yazıp `cp` ile depoya koymak;
  - satır içi `writeFileSync`.
- [x] **Etkinleşme** (20 Aralık 2026'da düzeltildi, proje sahibi). Kanca depodaki `.claude/settings.json`'a girer.
  Ayar dosyasındaki kanca değişiklikleri, Claude Code'un dosya izleyicisiyle kendiliğinden alınır; `/hooks` menüsü
  yalnızca gösterir, onay adımı değildir. Kanca `f978f73` commit'iyle bu oturumda etkin oldu.
- **Bilinen sınır:** kanca bir betiğin kendi içinde yaptığı yazmaları göremez. Bir korkuluktur, kum havuzu değildir.
- **Yapıldı:** `f978f73`. Gözden geçirme "düzeltme gerekli" dedi.
- [ ] **Düzeltme turu 1** (proje sahibi kararları, 20 Aralık 2026; karar verildi).
  - **Satır içi `node -e` / `python -c` yazmaları:** hedef doğrudan yazılmış bir yolsa ve depo dışındaysa (`/tmp`,
    scratchpad) izin verilir. Hedef bir değişken ya da hesaplanmış bir ifadeyse reddedilir. Ret iletisi satır içi
    kod için doğru yeri söyler; "Depo içindeki /tmp/…" yazmaz.
  - **Uzantı karşılaştırması** büyük/küçük harfe duyarsızdır (`.MD`, `.r`).
  - **"Depo içi"nin tanımı:** `git worktree list`'teki bütün çalışma klasörleridir (`../equiset-v050` dahil). Her
    hedefin deposu kendi klasöründen bulunur. Test, geçici bir çalışma klasörüyle yapılır.
  - **Onay kuralı:** Bu tur `scripts/kanca/**` ve `.claude/**` dosyalarına dokunduğu için commit'ten önce proje
    sahibinin açık onayı alınır (Global Constraints).
  - **Durum:** Tur, `gorev28` dalında (`../equiset-g28`) yapıldı ve commit edilmedi. Yeniden gözden geçirme onayladı.
  - [ ] **Ek kararlar** (proje sahibi, 20 Aralık 2026; karar verildi; aynı turda, `gorev28`'de):
    - **`.git/**` altına kabukla yazma reddedilir.** Bugün `rev-parse` `.git` içinde başarısız olduğu için bu
      yazmalar geçiyor.
    - **Git'in yoksaydığı yollar serbest kalır.** Ancak `.claude/**` (`settings.local.json` dahil) ve `.git/**`,
      yoksayılsalar da reddedilir.
    - **Satır içi yazma listesi** yaygın türevlerle genişler:
      - node: `fs.writeFile`, `fs.promises.writeFile`, `fs.copyFileSync`, `fs.renameSync`, `fs.cpSync`;
      - python: `shutil.copy*`, `shutil.move`, `os.rename`, `os.replace`, `Path.write_text`,
        `Path.write_bytes`.

      Hedef kuralı aynıdır: doğrudan yazılmış ve depo dışındaysa serbesttir.
    - **Testler:** her yeni madde için en az bir ret ve bir izin testi.
    - **Yalnızca adı geçen yazma çağrısı** reddedilmeye devam eder.
    - **`.claude/**`'ye kopyalama:** `cp`, `mv`, `install` ve `rsync` için uzantı süzgeci uygulanmaz; ikili ya da
      uzantısız dosya da reddedilir (yeniden gözden geçirmenin bulgusu, kararın uygulanması).
    - **Ek yazma çağrıları eklenmez** (proje sahibi, 20 Aralık 2026; karar verildi). Bunlar node'un asenkron
      türevleri, `openSync`, `Path.rename`/`replace` ve `os.link`/`symlink`. Gerekçe: kanca kazara ihlalleri
      durdurmak içindir; gözlenen ihlal biçimleri kapsanıyor. Yeni bir biçimde ihlal görülürse eklenir.
  - **Sonra:**
    1. kısa bir yeniden gözden geçirme;
    2. son fark, testler ve komutlarla tek bir onay isteği;
    3. onaydan sonra `gorev28`'de commit, push ve CI;
    4. CI yeşilse v031'e birleştirme.

### Task 31: Kılavuzun yeniden üretilmesi, sıranın 5. adımı (proje sahibi kararı, 20 Aralık 2026; karar verildi)

**İki aşama.**
- **A. Kaynak ve doğrulama.**
  - Bekleyen bütün kılavuz değişiklikleri uygulanır (aşağıdaki liste).
  - Görsel üreticisi v0.3.1 ekranlarına uyarlanır.
  - Deneme görselleri ve deneme PDF'iyle sayfa denetimi yapılır:
    - bölüm içinde üçte birden büyük boşluk yok;
    - başlık, giriş ve görsel aynı sayfada;
    - hiçbir bölüm kısa bir son sayfayla bitmiyor;
    - "son iki paragraf" kuralının kısa sayfaya yol açıp açmadığı raporlanır.
  - Gerekirse önce metin kısaltılır; yazı boyutu ve boşluklar küçültülmez.
- **B. Yayım adayında, tek sefer.**
  - Sürüm 0.3.1'e çekilir (ayrı commit; onayla).
  - O commit'in CI yapıtındaki HTML (`equiset-yapit`) görsellerin kaynağıdır. Yerel derleme kullanılmaz; yerel ve CI
    SHA'ları farklıdır.
  - `YAYIMLANAN_SHA256` bu yapıtın SHA'sı olur, `KILAVUZ_SURUMU` ise `0.3.1`.
  - Görseller, `metinler.json` ve PDF bu dosyadan bir kez üretilip commit edilir.

**A aşamasında CI'ın yeşil kalması** (proje sahibi, 20 Aralık 2026; karar verildi).
- A, `kilavuz-a` dalında ve ayrı bir klasörde yürür.
- Görseller ve `metinler.json`, v031'in bir CI yapıtından üretilir. `YAYIMLANAN_SHA256` o yapıtın SHA'sıdır.
- Yerel derleme kullanılmaz; `metinler.json` HTML'in SHA'sını taşıdığı için yerel ve CI çıktıları birebir aynı
  olamaz.
- Kesin üretim yalnızca B'dedir.
- Sıra: önce Görev 31a v031'e girer; A, o commit'in CI yapıtıyla başlar.

- [ ] **Görev 31a: Tek değerli ve boş hücreli sütun iletisi** (proje sahibi, 20 Aralık 2026; karar verildi).
  - Bilgiler adımında satırın altında yazar (yer tutucu): "“Burs” sütununda tek bir değer (“Evet”) ve boş
    hücreler var. Boş hücreler eksik sayılır. Boşlar “Hayır” anlamına geliyorsa dosyada “Hayır” diye açıkça yazın."
    Sütun adı ve değer, dosyadakilerdir.
  - Testler:
    - tek değer + boş → ileti var;
    - iki değer + boş → ileti yok;
    - tek değer, boş yok → "herkeste aynı" kilidi (Görev 17'nin davranışı değişmez).
  - Kılavuz 4.4 ileti için bir cümle alır; bu cümle A aşamasında yazılır.
  - **Denetim ve rapor (değişiklik yok).** Eksik veri yöntemi "bilgisi eksik kişileri gruplara alma" iken böyle bir
    sütun açıksa, boş hücreli herkes dışarıda kalır. Sonuç ekranı ya da bir uyarı, dışarıda kalan kişi sayısını
    açıkça söylüyor mu? Söylemiyorsa proje sahibine getirilir; şimdi değiştirilmez.

**Etiket kuralı.** CI'daki "Kılavuz sürümünün etiketi" adımı ve `yontemKilavuzu`:
- etiket varsa alınır;
- etiket yoksa ve `KILAVUZ_SURUMU`, `web/package.json` sürümünün `-dev`'siz hâline eşitse, yöntem kılavuzu
  çalışma ağacından okunur ve bir uyarı satırı yazılır;
- öteki durumlarda adım düşer.

Üç durum testle sınanır. Adım devre dışı bırakılmaz.

**Baskı tarihi.** `BASKI_TARIHI` yayım günüdür. Yayım kayarsa yalnızca `BASKI_TARIHI` ile typst testindeki
tarihler değişir ve PDF yeniden derlenir. Görseller, `metinler.json` ve HTML SHA'sı değişmez; PDF'in iki
derlemede aynı SHA'yı verdiği yeniden doğrulanır.

**B'de SHA zinciri.**
1. Sürüm commit'i, 2. kılavuz commit'i, 3. main birleştirmesi, 4. etiket.
2. HTML'in SHA'sı her adımda okunur ve aynı olmalıdır.
3. Farklıysa durulur ve proje sahibine bildirilir.

Bu denetim `docs/surum-yayimlama.md`'ye de yazıldı.

**Bekleyen kılavuz değişiklikleri, tek liste:**
1. Görev 24'ün bekleyen yaması (`docs/superpowers/plans/bekleyen/kilavuz-metin-gorev24.patch`).
2. Görev 24'ün 7d-1, 7d-2, 9b ve 10 metinleri (metin tablosu, Kararlar). Yamanın kapsayıp kapsamadığı denetlenir.
3. Görev 24c:
   - tabakalama uyarısının son cümlesi;
   - gri satır metni;
   - "kullanılamaz" yazısı;
   - "türü değiştir"in yalnızca kullanılamaz satırda gizlenmesi.
4. Görev 25'in 6.4 listesi ("Bekleyen yamaya 5. adımda eklenecek değişiklikler").
5. Görev 27:
   - ④ yönü v0.3.0'daki gibi kalır;
   - Fark sütunu işaretsizdir;
   - ekran okuyucu metni.
6. Görev 24b:
   - "Ort. (SS)";
   - CONSORT'suz Not cümlesi;
   - "Orantılı dağıtım yapılamadı".
7. Görev 14'ün pilot sonrası kalanlarından APA kutusunun metni. Karar sütununun dili ("Fark anlamlı / anlamlı
   değil") ve "Ort. (SS)" zaten karara bağlandı (metin tablosu, Kararlar); APA kutusunun metni bu kararlara göre
   yazılır (proje sahibi, 20 Aralık 2026).
8. Görev 18 ve 20: kimlik benzeri sütunların neden cümlesi (madde 10'un yeni metni).
9. "Eşit dağıt" taramasının kılavuz satırları, görsellerin metin dosyası ve `gorseller.gorsel.ts:620`'deki eski
   etiket.
10. Kısa son sayfa kuralı ve "son iki paragraf" kuralının raporu.
11. Kılavuzun ilk iki satırı (sürüm), `KILAVUZ_SURUMU`, `YAYIMLANAN_SHA256` ve `kilavuz.test.ts`'teki SHA
    (`docs/surum-yayimlama.md`).
12. Kılavuzdaki `{{…}}` ekran alıntılarının yeni `metinler.json`'la tutarlılığı.
13. **Tek değerli ve boş hücreli sütun** (`docs/v031-istekler.md` §5.2). Soru kapandı (proje sahibi, 20 Aralık
    2026): boş hücre eksik sayılmaya devam eder. Gerekçe: pilotta geri bildirim yok; "boş = hayır" tahmini veri
    uydurmak olur. Kılavuz 4.4 bunu bir cümleyle anlatır. Ekrandaki metin ayrıca sahibe sunuldu.

### Task 32: Eksik veri yüzünden dışarıda kalanlar satırı (proje sahibi kararı, 20 Aralık 2026; ilke olarak; kılavuzun B aşamasından önce)

- **İlke.** Sonuç ekranında, eksik bilgi yüzünden gruplara alınmayan kişi varsa ayrı bir satır gösterilir. Yer
  tutucu metin: "Eksik bilgi yüzünden 42 kişi (listenin %35'i) gruplara alınmadı: Burs 40, Yaş 3. Bir kişi birden
  fazla bilgide eksik olabilir."
- **Sıralama ve sınır.** Sütunlar eksik sayısına göre azalan sırada yazılır. En çok 5 sütun yazılır; kalanlar için
  "ve N bilgi daha" eklenir.
- [ ] **Önce rapor (uygulamadan).** Şunlar ekran görüntüsüyle proje sahibine getirilir:
  - kullanıcının bugün Sonuç ekranında ve Excel'de (Parametreler, APA Not'u) bu durumda tam olarak ne gördüğü;
  - satırın nereye konacağı (Sonuç kartı mı, uyarı listesi mi) ve hangi dosyalara dokunacağı;
  - çekirdeğe ya da altın dosyalara dokunması gerekip gerekmediği. Gerekiyorsa durulur.
- Kılavuzun A aşamasına 6.2 için not düşüldü: satır onaylanınca kılavuzda anlatılır.
- [x] Önce rapor: `docs/superpowers/specs/2026-12-20-gorev32-rapor/` (`353d8c4`).
- **Kararlar** (proje sahibi, 20 Aralık 2026):
  - **Yer.** Satır, Sonuç kartında "gruba alınmayan N" satırının hemen altında, onun dökümü olarak durur.
  - **Yüzdenin paydası.** Listedeki bütün satır sayısıdır (Parametreler'deki `n_toplam`).
  - **Rastgele dışarıda kalanlar.** Döküm cümlesi: "Öteki N kişi, grup sayıları listeden az olduğu için rastgele
    seçimle dışarıda kaldı."
    - "rastgele seçilmedi" ifadesi kullanılmaz, çünkü ters anlaşılabilir.
    - Cümle yalnızca iki neden birlikte varsa gösterilir: eksik veri yüzünden dışarıda kalan kişi var ve rastgele
      dışarıda kalan kişi var.
  - **Veri yolu: W** (proje sahibi, 20 Aralık 2026).
    - Sütun başına eksik sayıları çekirdekten WASM sonucuna bir alan olarak eklenir (`crates/wasm`).
    - Bir test, ekrandaki toplamın ve sütun başına sayıların çekirdeğin gerçekten dışarıda bıraktıklarıyla aynı
      olduğunu gösterir. Bir kişinin birden fazla sütunda eksik olduğu durum da teste dahildir.
    - Yer, yüzde paydası ve rastgele dışarıda kalanlar kararları geçerlidir.
  - **Uygulayıcının sorusu üzerine kararlar** (proje sahibi, 20 Aralık 2026):
    - **Dosya listesine eklenenler:** `web/src/protocol.ts`, `web/src/wasm-istemci-cekirdek.ts` ve
      `web/src/wasm-istemci-cekirdek.test.ts`. Gerekçe: Worker iletisi, sonuçtan yalnızca belirli alanları
      kopyalıyor.
    - **Alan.** Sütun adı ve sayıdan oluşan bir liste. Yalnızca "gruplara alma" yönteminde dolar ve yalnızca eksiği
      olan sütunları içerir.
    - **Görünüm:**
      1. Sıfıra yuvarlanan yüzde "%1'den az" diye yazılır.
      2. Herkes dışarıda değilken 100'e yuvarlanan yüzde "%99'dan fazla" diye yazılır.
      3. Rastgele dışarıda kalanlar cümlesi aynı satırın sonuna gelir.
      4. Sütun adı, dosyadaki başlık metnidir.
      5. Noktalama: "…: A 5, B 4, C 1 ve 2 bilgi daha."
      6. "Bir kişi birden fazla bilgide eksik olabilir." cümlesi yalnızca sütun sayılarının toplamı dışarıda kalan
         kişi sayısından büyükse görünür.
    - **Testler:**
      - %1'den az;
      - %99'dan fazla;
      - tek sütun;
      - altıdan fazla sütun (taşma);
      - çakışan eksikler (ek cümle var);
      - çakışmasız eksikler (ek cümle yok).
  - **Görev 32 düzeltme kararları** (proje sahibi, 20 Aralık 2026):
    1. **Uç yüzdeler doğal biçimde yazılır:** "(listenin %1'inden azı)" ve "(listenin %99'undan fazlası)".
       - Bu iki uç biçim önceki "%1'den az" ve "%99'dan fazla" kararının yerini alır.
       - Test: 1'den 99'a kadar her tam yüzdenin iyelik eki (%43'ü, %40'ı, %50'si, %70'i, %10'u, %6'sı …) ve iki uç
         biçim, beklenen metinle karşılaştırılır.
       - Beklenen ekler testte elle yazılmış bir tablodan gelir; eki üreten işlevden türetilmez.
    2. **`web/src/model/durum.test.ts` dosya listesine eklenir.** Yeni alan zorunlu olur.

### Task 33: Şube satırında anahtarın kayması (proje sahibi kararı, 20 Aralık 2026; kılavuzun B aşamasından önce)

- **Sorun.** Bilgiler adımında, herkeste aynı değeri olan bir sütunun satırında açma/kapama anahtarı sağda
  durmuyor, kendi satırına düşüyor. Kılavuz görseli: `varyant-sabit.png`, 1280 px.
- **Sıra.** Önce testi yaz, sonra yalnızca CSS'i düzelt.
- **Pencere genişlikleri.** 900 pikselin hemen altında, hemen üstünde ve 1280 pikselde denenir.
- **Başlangıç.** Hatanın ne zaman başladığı bulunur ve raporlanır: Görev 31a mı, öncesi mi.
- **Sayı olmayan değer uyarısına ek** (proje sahibi, 20 Aralık 2026). CSS düzeltmesiyle karışmasın diye **ayrı bir
  commit** olur.
  - Eksik veri yöntemi "gruplara alma" iken `SAYI_OLMAYAN_DEGER` cümlesinin sonuna şu eklenir: "Bilgisi eksik
    kişiler gruplara alınmayacağı için bu kişiler de dışarıda kalacak."
  - Öteki yöntemde metin aynı kalır.
  - Uyarı her zaman o anki yöntem ayarına göre kurulur; yöntem değişince güncellenir.
  - Testler: iki yöntem; yöntem değiştirildikten sonra Bilgiler adımına dönüş.
- **Görev 33 kararları** (proje sahibi, 20 Aralık 2026):
  1. **Kilitli satırın açıklaması kısaltılır:** "Herkeste aynı; dengelemeye katılamaz." (metin tablosu, Kararlar).
     - Bu, `gorev33` dalında küçük bir commit olur.
     - Üç genişlik testi yeniden koşar ve dar satırda metnin tek satırda kaldığı denetlenir.
     - Kılavuzun 4.4 alıntısı A düzeltmelerinde güncellenir.
  2. **Sonuç ekranı.** Sayı olmayan değer metnine "gruplara alma" eki konmaz; Görev 32'nin dökümü bu kişileri zaten
     sayıyor.
  3. **Ardından** `gorev33` v031'e `--no-ff` ile birleştirilir. CI yeşil okununca dal ve klasör temizlenir.
  - **Ölçüm** (uygulayıcı, 20 Aralık 2026). Kısa metin yalnızca CSS ile 901 pikselde tek satıra sığmaz: tek satır
    için yaklaşık 251 piksel gerekiyor, kalan yer yaklaşık 201 piksel. 1280 pikselde de bugünkü CSS'le 3 satıra
    kırılır.
  - **Karar yinelendi** (proje sahibi, 20 Aralık 2026). Açıklama yerinde kalır ve kısalır (b). Sütun adının altına
    taşınmaz (c), çünkü o zaman anahtardan uzaklaşır.
  - **Ek CSS değişikliği** (proje sahibi, 20 Aralık 2026). Görev 33 içinde, şimdi yapılır.
    - 900 piksel ve üstünde kilitli satırın açıklaması daha geniş bir alan alır.
    - 1280 pikselde açıklama tek satırda kalır; 901 pikselde en çok 2 satır kabul edilir.
    - Anahtarın yeri değişmez.
    - Test: 899 ve 1280 pikselde tek satır, 901 pikselde en çok 2 satır, üç genişlikte de anahtarın konumu.
      Ölçülen satır sayıları test çıktısına yazılır.
    - Kılavuz testleri düşerse kılavuza dokunulmaz; durulur ve bildirilir. Kılavuz B aşamasında güncellenir.
  - **Ölçüm** (uygulayıcı, 20 Aralık 2026). Ek CSS ile de hedefler tutmadı: 1280 pikselde 2 satır (en çok 250 piksel
    kalıyor, 251 gerekiyor), 901 pikselde 3 satır.
  - **Son karar** (proje sahibi, 20 Aralık 2026). Bu karar ek CSS kararının ve ara metnin yerini alır.
    - Açıklama "Herkeste aynı değer." olur.
    - Ek CSS değişikliği yapılmaz; ilk commit'teki yerleşim düzeltmesi yeterlidir.
    - Testler:
      - 899, 901 ve 1280 pikselde açıklama tek satırdır;
      - üç genişlikte de anahtarın konumu denetlenir;
      - ölçülen satır sayıları test çıktısına yazılır.
    - Metin tablosunun Kararlar bölümü güncellendi.
    - Ardından `gorev33` v031'e birleştirilir ve temizlik yapılır.
  - **Ölçüm ve düzeltme** (proje sahibi, 20 Aralık 2026). "Herkeste aynı değer." 899 ve 1280 pikselde 1 satır, 901
    pikselde 2 satır çıktı. Ad bloğu en az 79,1, açıklama 132,5 piksel istiyor; kalan yer yaklaşık 201 piksel.
    - **Karar: seçenek 1.** Test 899 ve 1280 pikselde tek satırı, 901 pikselde en çok 2 satırı ve üç genişlikte de
      anahtarın konumunu denetler.
    - **Ardından sırayla:**
      1. commit, push ve CI;
      2. CI yeşilse `gorev33` v031'e `--no-ff` ile birleştirilir;
      3. birleştirmenin CI'ı yeşil okununca dal ve klasör temizlenir.

### Task 31 A aşaması kararları (proje sahibi, 20 Aralık 2026; `kilavuz-a`, B'den önce)

1. **5. bölümün kısa son sayfası.** Adımlar sırayla uygulanır:
   1. Tekrar kısaltmaları yapılır. Grup adı kuralları ana metinden çıkmaz: tek cümleye iner ve "(ayrıntı: SSS)"
      diye bağlanır.
   2. Yetmezse ölçülür ve raporlanır: bölümdeki görsellerden biri, içindeki en küçük yazı 6 puntonun altına
      düşmeden küçültülebiliyor mu?
   3. Yine yetmezse kontrol listesi ve ÖNEMLİ kutusu için önerilen metinler, eski ve yeni hâliyle proje sahibine
      gelir. Sahibi seçer. Hiçbiri uygun değilse kısa sayfa bilinen sorun olarak yazılır.
2. **Küçük yazılı iki görsel.** `bilgiler-liste` ve `sablon-bandi` `KIRILMA_IZINLERI`'ne eklenir ve dar
   pencereden yeniden alınır. En küçük yazının baskıda en az 6 punto olduğu ölçülüp raporlanır; değilse proje
   sahibine dönülür.
3. **`COK_DUZEYLI` için SSS maddesi.** SSS'ye kısa bir madde eklenir; metni önce proje sahibine gelir. Özü: her
   seçenek ayrı bir denge koşulu sayılır; koşul arttıkça her bilgi daha gevşek dengelenir; az kişili seçenekleri
   birleştirmek bunu önler.
   - **Onaylı metin** (proje sahibi, 20 Aralık 2026). 9. bölüm, "Bilgiler" alt başlığına aynen girer:
     "**{{… farklı seçenek var}} uyarısı çıkıyor.** Program bir bilgiyi dengelerken her seçeneği ayrı bir denge
     koşulu sayar; 23 seçenekli bir sütun yirmiden fazla ayrı koşul demektir. Koşul sayısı arttıkça program her
     birini daha az sıkı tutabilir ve her bilgi, bu sütun da dahil, daha gevşek dengelenir. Az kişili seçenekleri
     dosyanızda birleştirin (örneğin “Diğer” altında) ya da bu bilgiyi kapalı bırakın."
5. **Sıra (proje sahibi, 20 Aralık 2026).** Görev 32 → Görev 33 → A düzeltmeleri → B aşaması.
7. **A düzeltme turu 1'in sonucu** (`a43fe65`, kilavuz-a). Üç nokta açık kaldı: 5. bölümün kısa sayfası, 6 puntonun
   altındaki görseller ve yeni "…" kuralı.
   - **Kararlar** (proje sahibi, 20 Aralık 2026):
     1. **5. bölüm: Seçenek A ve Gelişmiş ayarlar görselinin %74'e küçültülmesi.** A, kontrol listesinin
        kısaltılmasıdır. Görselde en küçük yazı en az 6 punto kalmalıdır; ölçülüp raporlanır. Koşullar:
        - "Kişi sayısı tekse [[Eşit böl]] bir kişiyi hiçbir gruba almaz" bilgisi kontrol listesinde kalır.
        - "her grupta en az 2 kişi" ifadesi yalnızca programın gerçek bir kuralıysa kalır; kodda nerede olduğu
          raporlanır. Değilse çıkarılır.
        - Sonuç dizilmiş PDF'te doğrulanır. 5. bölüm kısa bir son sayfayla bitmemeli. Başka hiçbir bölümde yeni kısa
          sayfa ya da üçte birden büyük boşluk oluşmamalı. Oluşursa durulur ve sayfa görüntüleriyle proje sahibine
          getirilir.
        - Kontrol listesinin eski ve yeni hâli metin tablosunun Kararlar bölümüne yazılır. Kesin metin bu turda
          çıkar ve tur bitince yazılır.
     2. **6 punto: seçenek (a).** Kılavuz aracının yerleşim denetimi, içinde denetim öğesi olmayan blok metni (span
        dahil) paragraf sayar. Arayüz değişmez. İki görsel yaklaşık 1100 pikselden yeniden alınır. En küçük yazının
        en az 6 punto olduğu ölçülür; "Yeni" rozeti de buna dahildir.
     3. **"…" kuralı onaylandı.** "…" yalnızca alıntının başında ya da sonunda olabilir. Kalan kısım en az 12
        karakter olmalıdır; değilse denetim düşer. Testler:
        - geçerli bir kısaltma;
        - ortada "…" (düşer);
        - çok kısa kalan kısım (düşer).
8. **A düzeltme turu 2'nin sonucu** (`8961da3`). 5. bölüm düzeldi. 6 punto sorunu sürdü: yaklaşık 1100 pikselde komşu
   öğe yardım satırının yanından üstüne geçiyor. "Yeni" rozeti ise 6 punto için yaklaşık 1040 piksel istiyor.
   - **Kararlar** (proje sahibi, 21 Aralık 2026):
     1. `bilgiler-liste` ve `sablon-bandi` için kırılma izni, komşu öğenin yanından üstüne ya da altına geçmesini de
        kapsar. Bu yalnızca bu iki görsel için geçerlidir; öteki görsellerde denetim aynen kalır.
     2. `sablon-bandi` yaklaşık 1040 pikselden alınır. "Yeni" rozeti dahil en küçük yazının en az 6 punto olduğu
        ölçülür ve raporlanır. İstisna yoktur.
   - **Ölçüm** (1040 px): iki görselde de yazı 5,82 punto, rozet 4,99 punto; yeterli değil.
     - Sol sütuna kırpma (e): `bilgiler-liste` 7,34 punto; `sablon-bandi` 7,04 punto, rozet 6,03 punto. Ama bandın
       cümlesi ortadan kesiliyor.
     - Rozetin büyütülmesi (c): 1005 pikselde `sablon-bandi` yerleşim denetiminde düşüyor.
   - **Kararlar** (proje sahibi, 21 Aralık 2026):
     1. **`bilgiler-liste`: (e).** Görsel sol sütuna kırpılır ve ④ Öğrenim'e taşınır. 4. bölümdeki ⑤ maddesinin
        sayaç cümlesi numarasız düz metne çevrilir. Eski ve yeni hâli proje sahibine getirilir.
     2. **`sablon-bandi`.** Bant görselden çıkarılmaz. Önce şu seçenek ölçülür:
        - **(f) İki ayrı görsel:**
          - (i) yalnızca bant, yazısının kapladığı genişliğe kırpılmış;
          - (ii) sol sütundaki satır, rozet ve Onayla ile birlikte.
        - Her görselde en küçük yazı ve rozet ölçülür, yerleşim denetimi koşturulur.
        - (f) 6 puntoyu sağlarsa uygulanır: ① banda, ② ve ③ satıra bağlanır.
        - Sağlamazsa ölçümlerle proje sahibine getirilir. O durumda bu tek görsel için istisnaya proje sahibi karar
          verir.
   - **Sonuç: (e) ve (f) tuttu.** Ölçümler:
     - `bilgiler-liste`: 7,64 punto;
     - `sablon-bandi` (yalnızca bant): 6,59 punto;
     - `sablon-satiri`: 7,64 punto, rozet 6,55 punto.
   - **Kararlar** (proje sahibi, 21 Aralık 2026):
     1. **⑤ maddesi.** Numara kalkar ve "(listenin sağ üstünde)" eklenir.
     2. **4.4.** Art arda iki görsel konur. Alt yazıları: "Adım 2: Önceki ayarlar uygulandı bandı" ve "Adım 2: Yeni
        bilginin satırı".
     3. **Test kuralı.** Art arda gelen görseller tek bir grup sayılır.
   - **Commit raporu** 5. bölüm kararının iki koşulunun sonucunu yazar:
     - (a) "Kişi sayısı tekse …" bilgisi kontrol listesinde kaldı mı;
     - (b) "her grupta en az 2 kişi" programın gerçek bir kuralı mı. Kuralsa kodda nerede olduğu yazılır, değilse
       metinden çıkarıldığı belirtilir.
   - **Ardından** tek commit ve push yapılır; CI yeşil okununca bildirilir.
6. **SSS, sayı olmayan değerler** (proje sahibi, 20 Aralık 2026; B aşamasında yapılır). 9. bölümdeki "Sayı olmayan
   değerlerin boş sayılacağını söylüyor." maddesinin sonuna şu eklenir: "«Bilgisi eksik kişiler» için
   [[Gruplara alma]] seçiliyse bu kişiler gruplara alınmaz ve Sonuç ekranındaki eksik bilgi dökümünde o sütunun
   sayısına katılır."
   - Görev 32, `gorev32` dalında ve `../equiset-g32` çalışma klasöründe yapılır.
   - Görev 32 ile v050 Görev 9 paralel yürür; ikisinin dosya listeleri ayrıktır.
4. **Madde 7'nin yorumu.** Uygulayıcının yorumu doğru: 6.5, Sonuç ekranındaki APA bölümü.

### v031'in kalan sırası (proje sahibi, 21 Aralık 2026)

Görev 29 → kılavuzun B aşaması → son gözden geçirme ve yayım.

**Kararlar** (proje sahibi, 21 Aralık 2026):
1. **Baskı tarihi.** `BASKI_TARIHI` 23 Aralık 2026'dır. Tarih kayarsa yalnızca `BASKI_TARIHI` ve PDF yeniden üretilir.
2. **Sütun düzeyinde "fark hesaplanamadı" (ertelendi).** Mevcut davranış korunur; v0.3.1'de arayüz değişikliği yok.
   - Bugün atananlar arasında tek değerli kalan sütun "Herkeste aynı" diye gösterilir ve grafikten çıkar.
   - Gerekirse v0.4.0'da yeniden ele alınır.
3. **Kılavuzun B aşaması** plandaki sırayla başlar.
   - HTML'in SHA'sı her adımda okunur; farklıysa durulur.
   - main birleştirmesi, etiket ve Release her biri ayrı onayla yapılır.
4. **El ile kontrol listesi.** Son gözden geçirmeden önce v0.3.1 için el ile kontrol listesi proje sahibine getirilir.
   Kapsamı:
   - Windows'ta Edge;
   - Excel'de aç-kaydet;
   - Sonuç satırı;
   - denge grafiği;
   - kılavuz PDF'i;
   - önceki listelerden kalan maddeler.

   Listeyi yayımdan önce proje sahibi uygular.
5. **Sürüm commit'inde altın yenilemesi** (proje sahibi, 21 Aralık 2026; onay: Evet).
   - Altı altın dosyada yalnızca şu iki satır değişebilir: Parametreler'deki `arac_surumu` (`0.3.1-dev` → `0.3.1`) ve
     `xlsx_sha256`.
   - Sıra:
     1. `8aecc23`'ün CI'ı `completed`/`success` okunur;
     2. altın dosyalar yenilenir;
     3. fark denetlenir: Atama, Denge raporu ve APA sayfaları aynı kalmalı, başka hiçbir hücre değişmemeli;
     4. tam takım koşturulur;
     5. commit ve push yapılır.
   - Başka bir fark çıkarsa durulur ve proje sahibine getirilir.
   - CI yapıtındaki HTML'in ve lisans dosyasının SHA-256'sı, zincirin başlangıcı olarak kayda yazılır.

### Task 29: e2e testlerinde sabit tohum (proje sahibi kararı, 20 Aralık 2026; Görev 28'den sonra)

Gerekçe: Görev 27'nin `b64f8c1` koşusu düştü. 10 seçenekli Love testi sabit bir tohumla koşmuyor; bu yüzden bir
satırın ▲ alıp almadığı koşudan koşuya değişiyordu.

- [ ] **Tarama.** Sonucu atamaya bağlı olan bütün e2e testleri taranır. Tohumsuz olup sonucu atamaya bağlı
  olanlar listelenir.
- [ ] **Sabitleme.** Bu testlerin her biri sabit bir tohumla çalışır.
- [ ] **10 seçenekli test.** Tohum sabitlenince bugünkü test, ▲ olan satırı ve ▲ olmayan satırı ayrı ayrı ve kesin
  olarak denetler. Gevşek filtre kalkar.
- Bu görev hiçbir testi atlamaz ya da gevşetmez; liste rapora yazılır.
- [ ] **"Fark tanımsız" e2e durumu** (proje sahibi, 20 Aralık 2026). Görev 27'de kurulamamıştı. Önerilen yol:
  - Gruplar listeden küçüktür (m < N).
  - Bir sütunun değeri yalnızca, sabit tohumla "Atanmadı" kalan bir iki kişide farklıdır.
  - Sütun listenin tamamında değişken olduğu için kilitlenmez. Atananlarda standart sapma sıfır olduğu için fark
    tanımsız çıkar.
  - Test, ekran okuyucu metnini doğrular: "fark hesaplanamadı", yön yok.
  - Kurulamazsa nedeni rapora yazılır.

### Task 30: Kanca güvenlik bulguları (düşük öncelik; proje sahibi kararı, 20 Aralık 2026)

**Gerekçe:** Kanca bir kum havuzu değildir; kazara ihlalleri durdurmak içindir. Aşağıdaki yollar ancak bilerek
kurulursa işler. Bu yüzden Görev 28'in birleştirmesi onaylanan sürümle sürdü. Bulgular ayrı, küçük bir turda
kapatılır.

**Onay kuralı:** ayrı klasör ve dal; betik testlerde doğrudan çağrılır; commit'ten önce proje sahibinin onayı
(Global Constraints).

**Bulgular** (otomatik güvenlik incelemesi, `gorev28` commit'i `34ebc70`, metinleri aynen):
1. [MEDIUM] Parser differential / guard bypass. Satır içi koddaki düz hedef, `/^\s*(['"`])([^'"`]*)\1\s*$/`
   kalıbıyla alınıyor; kaçış dizileri çözülmüyor. Öneri: "Only accept a literal target when it contains no
   backslash (and no other escape or concatenation syntax). Otherwise set `yol = null` so the existing 'computed
   target' rejection applies." Ek not: aynı komutta önce kurulan hedefler (ör. /tmp altında `ln -s`) komut
   çalışmadan denetlenemez.
2. [MEDIUM] Guard bypass (nested repository / submodule). Hedefin kökü `rev-parse --show-toplevel` ile
   bulunuyor; arada iç içe bir `.git` varsa kök çalışma klasörlerinden biri olmuyor ve yol depo dışı sayılıyor.
   Öneri: "First check whether the path is lexically/physically inside any root in `kokler` … Treat it as inside
   the repo whenever it is under a worktree root, even if a nested .git is in between … Use rev-parse only to pick
   which worktree the path belongs to, never to clear a path as outside."
3. [MEDIUM] Parser differential (string-literal escapes in inline code). 1. bulgunun öteki kalıplardaki (`Path(…)`,
   ikinci argüman) benzeri. Öneri: "Treat any literal path that contains a backslash (or any escape sequence) as
   computed (yol = null, deny)."

**Push sonrası ikinci inceleme** (v031 birleştirmesi `057a367`): bulgu 2 yinelendi. Yeni bulgu:
4. [MEDIUM] Fail-open on error. `check-ignore` 0 ya da 1 dışında bir durum döndürürse (hata ya da zaman aşımı) yol
   yoksayılmış sayılıyor. Bu, Görev 28'de onaylanan "çökme ve zaman aşımı engellemez" ilkesinin bilinçli sonucudur.
   İncelemenin önerisi: yalnızca 0 "yoksayılmış" sayılsın; öteki durumlar ya engellesin ya da yolu yoksayılmış
   saymasın.
   - **Karar** (proje sahibi, 20 Aralık 2026; karar verildi): `check-ignore` yalnızca 0 döndürürse yol
     "yoksayılmış" sayılır. Hata, zaman aşımı ya da başka bir durumda yol yoksayılmamış sayılır ve depo içi
     kuralları uygulanır.
   - Betiğin beklenmedik çöküşünde komutu engellememe ilkesi aynen kalır. Bu ikisi ayrı durumlardır.
   - [ ] Test: `check-ignore` hata verdiğinde metin dosyasına yönlendirme reddedilir.

**Gerçek bir ihlalden çıkan bulgu (20 Aralık 2026; v050 Görev 9):**
5. [YÜKSEK, kazara oluştu] Kabuk değişkeniyle verilen hedef denetlenmiyor.
   - Görev 9'un uygulayıcısı şu komutu çalıştırdı:
     `cd …/equiset-v050 && f=crates/core/tests/analiz_senaryolar/mod.rs && perl -0pi -e '…' $f`
   - Kanca hiçbir ileti vermedi ve dosya kabukla değişti.
   - Betik doğrudan çağrılarak denendi (20 Aralık 2026). Değişken hedefli şu biçimlerin hepsi geçiyor (çıkış 0):
     - `f=…; perl -pi -e … $f`;
     - `f=…; sed -i '' … $f`;
     - `f=docs/a.md; echo x > $f`.
   - `perl -0pi` biçimi ise değişkensiz kullanıldığında engelleniyor (çıkış 2). Açık birleşik bayrakta değil,
     değişkenle verilen hedefte.
   - Bu yol bilerek kurulmadan da, düzenli komut yazarken ortaya çıkıyor. Bu yüzden öteki bulgulardan farklıdır.
   - [ ] Test: yukarıdaki dört biçim reddedilir. Aynı komutta düz bir atamayla kurulan değişken çözülür; çözülemeyen
     değişkenli hedef "hesaplanmış hedef" sayılır ve reddedilir.

**Karar: Görev 30 öne alınır** (proje sahibi, 20 Aralık 2026).
- İlk boşalan uygulayıcı yerinde, ayrı klasör (`../equiset-g30`) ve dalda (`gorev30`) yapılır.
- **Kapsam, hepsi bir arada:**
  - **Bulgu 5, değişkenli hedef:**
    - aynı komuttaki düz atamalar çözülür;
    - kancanın kendi ortamındaki değişkenler çözülür (`$TMPDIR`, `$HOME`, `$RUNNER_TEMP` vb.);
    - döngü değişkeni, `$(…)` ve çözülemeyen öteki biçimler reddedilir.
  - **Testler:**
    - reddedilenler: `f=… && perl -0pi … $f`, `sed -i … $f`, `echo x > $f` ve `for f in …; do sed -i … $f; done`;
    - serbest olan: `echo x > $TMPDIR/a`.
  - **Daha önce kararlaştırılanlar:**
    - ters eğik çizgili yol "hesaplanmış hedef" sayılır;
    - iç içe `.git` depo içi sayılır;
    - `check-ignore` yalnızca 0 döndürürse yol "yoksayılmış" sayılır.
- **Commit'ten önce** fark, testler ve örnek komutlar proje sahibine gelir.
- **Kararlar** (proje sahibi, 20 Aralık 2026):
  1. **Dört sıkı seçim kalır:**
     - `export`/`source` sonrasında değişken çözülmez;
     - hedefte `$(…)` reddedilir;
     - `$$` reddedilir;
     - tek tırnak içindeki `$` değişken gibi çözülür.

     `$(…)` için `/tmp` gevşetmesi yapılmaz.
  2. **Ret iletisi doğrudan yazılmış bir örnek içerir:** "… Yolu doğrudan yazın (örneğin /tmp/equiset-log.txt) ya
     da Edit veya Write aracını kullanın." Metin yer tutucudur.
  3. **Koşullu onay.** İki koşul aranır:
     - bağımsız güvenlik gözden geçirmesi kritik ya da önemli bulgu getirmez;
     - yanlış ret ölçümünde sık kullanılan geliştirici komutlarından (cargo, pnpm, git, gh, rustup, node betikleri)
       hiçbiri reddedilmez.

     İkisi de sağlanırsa şunlar onaylıdır:
     - `gorev30`'da commit ve push;
     - CI `completed`/`success` okununca v031'e `--no-ff` birleştirme ve push;
     - birleştirmeden sonra canlı kancanın üç komutla gösterilmesi:
       - `f=docs/a.md; echo x > $f` reddedilir;
       - `echo x > $TMPDIR/a` serbesttir;
       - `cat docs/kullanim-kilavuzu.md` serbesttir;
     - raporlar kayıt alanına kopyalandıktan sonra dalın (yerel ve GitHub) ve `../equiset-g30` klasörünün
       kaldırılması.

     Gözden geçirme önemli bir bulgu ya da yanlış ret getirirse commit edilmez; proje sahibine getirilir.
- **Güvenlik gözden geçirmesinin sonucu** (20 Aralık 2026): koşullar sağlanmadı, commit edilmedi. Bulgular:
  - `$_` ile `mkdir -p docs/new && cd $_ && echo x > a.md` geçiyor;
  - iki gerileme var;
  - koşullu atama yapılmış sayılıyor;
  - `t=$(mktemp); git diff > "$t"` reddediliyor.
- **Düzeltme kararları** (proje sahibi, 20 Aralık 2026):
  - **(a) Düzeltme turu, commit'siz:**
    - `$_`, `OLDPWD` ve `cd -` bilinmez sayılır.
    - İki gerileme giderilir: dizi atamasında ve `${…}` içinde tırnak ve kaçış izlenir.
    - Koşullu atama ya da `cd` (`&&`, `||`, `if`/`else` dalı, boru hattı) değişkeni ve çalışma klasörünü bilinmez
      yapar.
    - `case` dallarındaki ve `function` gövdelerindeki komutlar denetlenir.
    - Başarısız olabilecek bir `cd` başarılı varsayılmaz.
    - Tek tırnak içindeki `'$X'` değişken olarak çözülmez.
  - **(b) `mktemp` istisnası.** `$(mktemp)` ve `$(mktemp -d)`, argümansız ya da yalnızca `-d` ile kullanıldığında
    geçici klasör sayılır.
    - İstisna şu durumlarda uygulanmaz:
      - şablon verildiğinde;
      - `-p` ya da `--tmpdir` verildiğinde;
      - aynı komutta `TMPDIR` yeniden atanmışsa.
    - Testler:
      - `t=$(mktemp); git diff > "$t"` serbesttir;
      - `export TMPDIR=docs; t=$(mktemp); echo x > "$t"` reddedilir.
  - **(c) Görev 34** açılır (aşağıda).
  - **Sonrası.** Düzeltme turundan sonra güvenlik gözden geçirmesi yeniden yapılır. Koşullu onay aynı koşullarla
    geçerlidir:
    - kritik ya da önemli bulgu olmamalı;
    - sık kullanılan geliştirici komutlarından hiçbiri reddedilmemeli; `mktemp` kalıbı da buna dahildir.

    Bu koşullarla commit, CI, v031'e birleştirme, üç komutla canlı gösterim ve temizlik onaylıdır. Koşullar
    sağlanmazsa proje sahibine getirilir.

- **Uygulayıcının iki yorumu üzerine kararlar** (proje sahibi, 20 Aralık 2026):
  1. **`cd`'nin geçerli olduğu yer.** `cd` yalnızca kendi `&&` zincirinde geçerlidir. Ardından `|| exit` geliyorsa
     komutun sonuna kadar geçerlidir. Bu yorum onaylandı, bir düzeltmeyle:
     - `|| return`, yalnızca bir `function` gövdesinin içindeyse `|| exit` gibi sayılır.
     - En üst düzeyde `return` çalışmayı durdurmaz; orada `cd`'den sonraki göreli hedef reddedilir.
     - Test: en üst düzeyde `cd docs || return; echo x > a.md` reddedilir. Aynı komut bir `function` gövdesi
       içindeyse kurala göre değerlendirilir.
  2. **`&&`'den sonraki atama.** Atama zincir bitene kadar kesin, sonra bilinmezdir. Onaylandı; kabuğun gerçek
     davranışıyla aynıdır.
  - Bu düzeltme güvenlik gözden geçirmesine dahil edilir. Koşullu onay aynı koşullarla geçerlidir.
- **İkinci güvenlik gözden geçirmesinin sonucu** (20 Aralık 2026): koşullar sağlanmadı, commit edilmedi. 7 önemli
  bulgu çıktı, hepsi modelin kenarlarında:
  1. `&&`/`||`'den sonra gelen `{ }` grubu koşullu sayılmıyor;
  2. fonksiyon ve döngü gövdeleri tanımlandıkları andaki durumla denetleniyor;
  3. `! cd` ve `|| exit | cat` biçimleri;
  4. tırnak içindeki bir anahtar sözcük bloğu erken kapatıyor;
  5. `$(…)` içindeki bir `case` deseni ayracı erken kapatıyor;
  6. `cd` yalnızca dar biçimleriyle izleniyor;
  7. zsh yönlendirmeleri tanınmıyor.

  Makinedeki kabuk zsh 5.9'dur; kanca ise bash'e göre yazılmıştır.
- **Karar: yaklaşım tersine çevrilir** (proje sahibi, 20 Aralık 2026).
  - **(A) Kanca yalnızca açıkça tanıdığı biçimlerde durum izler; geri kalan her şey bilinmez sayılır.**
    - **cd.** Tercih edilen sade biçimde `cd` hiç izlenmez.
      - Komutta `cd`, `pushd`, `popd`, `builtin cd` ya da `eval` varsa göreli ve değişkenli yazma hedefleri
        reddedilir.
      - `cd`'siz komutlarda göreli hedefler, eskisi gibi oturumun çalışma klasörüne göre çözülür.
    - **Değişkenler.** Yalnızca şunlar çözülür:
      - en üst düzeyde koşulsuz düz atama;
      - kancanın kendi ortamındaki değişkenler;
      - `$(mktemp)` istisnası.

      Şunlar değişkenleri bilinmez yapar: `{ }` grubu, `!`, `function`, döngü gövdesi, `$(…)` içinde `case` ve
      koşullu atama.
    - **zsh.** `>|`, `>>|`, `>!`, `&>|`, `&|` ve `<>` biçimleri eklenir. zsh'nin MULTIOS davranışı nedeniyle bir
      komuttaki her yönlendirme hedefi ayrı ayrı denetlenir.
    - **Yedek yol.** Yanlış ret ölçümü sık kullanılan komutlarda ret gösterirse sade biçimden dar `cd` izlemesine
      dönülür. Dar izlemede yalnızca en üst düzeyde düz `cd`, onun `&&` zinciri ya da ardından gelen `|| exit` izlenir.
      Bu dönüş raporlanır.
    - **Testler.** Şunlar reddedilir:
      - `cd /tmp || return; echo x > a.md`;
      - `echo x > /tmp/a > docs/b.md`.
  - **(B) Onay ölçütü:**
    - kazara yazılabilecek hiçbir atlatma kalmamalı;
    - canlı kancaya göre hiçbir gerileme olmamalı;
    - sık kullanılan komutlarda yanlış ret olmamalı. Bu komutlar: cargo, pnpm, git, gh, rustup, node betikleri,
      `mktemp` kalıbı ve `/tmp`'ye yönlendirme.

    Gözden geçirici her bulguyu "kazara olası" ya da "yalnızca bilerek" diye ayırır. "Yalnızca bilerek" olanlar
    planda "bilinen sınır" listesine yazılır ve Görev 34'e eklenir.
  - **Koşullu onay** (B) ölçütüyle geçerlidir. Ölçüt sağlanırsa şunlar yapılır: commit, CI, v031'e birleştirme,
    canlı gösterim ve temizlik. Sağlanmazsa proje sahibine getirilir.
- **İkinci düzeltme turunun ardından iki ek karar** (proje sahibi, 20 Aralık 2026). İkisi de üçüncü güvenlik
  gözden geçirmesine dahil edilir; koşullu onay (B) ölçütüyle geçerlidir.
  1. **Mutlak yola çözülen değişken.** Değişkenli hedef kancanın ortamından (`$TMPDIR`, `$HOME` vb.) ya da
     `$(mktemp)`'ten mutlak bir yola çözülüyorsa, komutta `cd` olsa da mutlak yol gibi değerlendirilir.
     - `cd` yalnızca göreli hedefleri ve çözülemeyen değişkenleri etkiler.
     - Değişken aynı komutta yeniden atanmışsa bilinmez kalır.
     - Testler:
       - serbest: `cd web && pnpm test > "$TMPDIR/w.log"` ve `t=$(mktemp); cd web && pnpm test > "$t"`;
       - reddedilir: `cd /tmp && echo x > a.txt` ve `export TMPDIR=docs; cd web && echo x > "$TMPDIR/a"`.
  2. **Tırnak içindeki sözcükler** (örneğin commit mesajındaki "eval" ya da "case") anahtar sözcük sayılmaz. Bu
     ucuz değilse bilinen sınır olarak yazılır.
  3. **Mutlak yol olan düz atama** (proje sahibi, 20 Aralık 2026). En üst düzeyde, koşulsuz ve değeri düz yazılmış
     mutlak bir yol olan atama, komutta `cd` olsa da mutlak yol gibi değerlendirilir.
     - Yol önce normalleştirilir (`..` çözülür), sonra depo dışında mı diye denetlenir.
     - Değeri göreli olan atama (`f=docs/a.md`), komutta `cd` varken bilinmez sayılır.
     - Testler:
       - `f=/tmp/a.log; cd web && echo x > "$f"` serbesttir;
       - `f=docs/a.md; cd web && echo x > "$f"` reddedilir;
       - `f=/tmp/../<depo yolu>/docs/a.md; echo x > "$f"` reddedilir.
     - Güvenlik gözden geçirmesi bu kuralı da kapsar. Koşullu onay (B) ölçütüyle geçerlidir.
- **Üçüncü güvenlik gözden geçirmesinin sonucu** (20 Aralık 2026).
  - Kazara oluşabilecek atlatma kalmadı.
  - Canlı kancaya göre gerileme yok.
  - Sık kullanılan komutlarda yanlış ret var; bu yüzden (B) sağlanmadı:
    - heredoc ile `mktemp`/`$TMPDIR` kullanan komutlar;
    - döngü değişkeni ya da `$$` ile `/tmp`'ye yazan komutlar;
    - `cd` varken mutlak yollu düz atama.
- **Düzeltme turu 4 kararları** (proje sahibi, 20 Aralık 2026):
  1. **Mutlak yollu atama kuralı,** gözden geçiricinin üç notuyla:
     - `~` yalnızca tırnaksızsa genişletilir;
     - değerinde `*`, `?` ya da `[` olan atamaya kural uygulanmaz;
     - birden çok kez atanmış değişken bilinmez kalır.
  2. **Anahtar sözcük taraması,** heredoc gövdeleri çıkarılmış metin üzerinde yapılır.
  3. **Döngü değişkeni ve `$$`, seçenek (a):**
     - Yalnızca düz sözcükler üzerinde dönen bir döngüde (`for i in 1 2 3`) her değer yerine konarak ayrı ayrı
       denetlenir.
     - Glob, `$(…)` ya da değişken üzerinde dönen döngülerin değişkeni bilinmez kalır.
     - `$$` bir sayı olarak değerlendirilir.
     - Testler:
       - serbest: `for i in 1 2 3; do cargo test > /tmp/run$i.log; done` ve `> /tmp/run-$$.log`;
       - reddedilir: `for i in a ../docs/x; do echo x > /tmp/$i.md; done` ve `for f in *.md; do echo x > $f; done`.
  4. **Çift tırnak içindeki `$(…)`** de taranır.
  - **Sonrası.** Düzeltmeye özel güvenlik gözden geçirmesi yapılır. Koşullu onay (B) ölçütüyle geçerlidir.

### Task 34: Kancanın kapsam dışı kalan yazma yolları (düşük öncelik; proje sahibi kararı, 20 Aralık 2026; v0.3.1 yayımını bekletmez)

- **Kapsam:**
  - `xargs … sed -i`;
  - `find -exec sed -i`;
  - `python3 - <<EOF`;
  - `bash -c` ve `sh -c`; içteki komut aynı kurallarla denetlenir;
  - `dd of=`;
  - `sort -o`.
- **Kapsam dışı:** `git apply`, `checkout`, `restore` ve `merge`. Bunlar sürüm denetimi işlemleridir; yaptıkları
  değişiklik commit farkında görünür.
- **Onay kuralı:** Görev 30'daki gibidir. Ayrı klasör ve dalda çalışılır; commit'ten önce proje sahibinin onayı
  alınır.
- **Görev 30'dan kalan bilinen sınırlar** (dört güvenlik gözden geçirmesi; hepsi "yalnızca bilerek"). Tam liste
  `task-30-review-d3.md` §8'dedir ve Görev 30'un kayıt alanına kopyalanmıştır. Bunlardan önce yapılması önerilen
  ikisi ucuzdur:
  - kapanan tırnaktan sonra değişken adının devam etmesi (`"$f"docs/a.md`, `$fdocs` diye okunuyor;
    kabuk-yazma.mjs:329-334, :529-531);
  - `((…))` ya da `$[…]` içindeki `<<` işaretinin heredoc sanılması (:120-124, :156). Düzeltme: bu yapılar aritmetik
    olarak atlanır.

  Öteki sınırlar:
  - gizli yeniden atamalar (`time f=`, `print -v`, `${f::=}` …);
  - kılık değiştirmiş `cd`/`eval` (`$x docs`, `$'\x63d'` …);
  - hiç ayrıştırılmayan kod;
  - aynı komutta oluşturulan sembolik bağlantı;
  - sembolik bağlantıdan sonra gelen `..`;
  - çok derin iç içe yapı. Bu durumda kanca çöker ve komutu engellemez; canlı kanca da böyle.
- **Görev 30'un sıkı seçimlerinden doğan retler** (bilinçli; kararlar gereği). Gözden geçirici ilkini en gerçekçi
  bulgu olarak işaretledi:
  - `cd` varken `OUT=$TMPDIR/x; cd web && … > "$OUT"`;
  - `cd … && LOG=/tmp/x && …`;
  - `/tmp` yolunda `$RANDOM`;
  - C biçimli `for ((…))`.

**Yapılacaklar:**
- [ ] Satır içi koddaki hedef yolda ters eğik çizgi (kaçış dizisi) varsa yol "hesaplanmış hedef" sayılır ve
  reddedilir. Bu, bütün kalıplar için geçerlidir (bulgu 1 ve 3).
- [ ] Bir çalışma klasörünün altındaki her yol, arada iç içe bir `.git` (alt modül, iç içe depo) olsa da depo içi
  sayılır (bulgu 2).
- [ ] Her biri için güvenlik incelemesinin örnekleriyle birer ret testi. Testler önce düşer.

### Task 26: CI hızlandırma (A ve D; proje sahibi kararı, 20 Aralık 2026)

Gerekçe (ölçüm, 20 Aralık 2026, son 5 başarılı koşu):
- `ci` işi ortalama 1.182 sn sürüyor; bunun 1.001 sn'si e2e (webkit ≈ 370, firefox ≈ 318, chromium ≈ 280 sn).
- 17 Aralık'tan bu yana v031'deki 93 commit'in 38'i yalnızca `docs/superpowers/` değiştirdi.

Yürütme: tek uygulayıcı, kendi gözden geçirmesiyle. Paralel çalışma kuralı geçerli; en fazla iki uygulayıcı ve
ayrık dosyalar.

**Files:** `.github/workflows/ci.yml`. Gerekirse `scripts/ci-yerel.sh` ve `scripts/olcum-ozeti.mjs`.
`web/playwright.config.ts` değişmez.

- [ ] **A. e2e tarayıcı başına üç paralel işe bölünür.**
  - HTML bir kez, derleme işinde derlenir. e2e işleri aynı dosyayı yapıttan alır.
  - Yapıt adı (`equiset-yapit`) ve içeriği değişmez; yayım akışındaki SHA denetimi aynen çalışır.
  - e2e test sayısı koruması üç işin sonuçlarını birleştirerek denetler.
  - Ölçüm özeti ve ölçüm yapıtları tarayıcı başına korunur.
  - Playwright `workers: 1` değişmez. Bu ayarın nedeni (ölçüm testleri, iptal tohumu vb.) görev raporuna yazılır.
  - B (Playwright konteyneri ya da bağımlılık önbelleği) yalnızca A'dan sonra ölçümle gerekçelenirse ele alınır.
- [ ] **D. Belge commit'lerinde CI koşmaz.**
  - Yalnızca `docs/superpowers/**` değişen push'larda `ci` iş akışı koşmaz (`paths-ignore`). Bu iş akışı `ci`,
    `istatistik` ve `wasm-esitlik` işlerini içerir.
  - Kılavuz kaynağı (`docs/kullanim-kilavuzu*`), `web/kilavuz/` ve `docs/kilavuz.md` CI'dan geçmeye devam eder.
- **C. `pull_request` tetikleyicisi kalır.**
- **Yapıldı (20 Aralık 2026):** `ci-hizlandirma` dalında `3b9af82`, gözden geçirme onaylı. Kararlar (proje sahibi,
  20 Aralık 2026; karar verildi):
  - **`paths-ignore` pull_request'te de kalır.** Brief'teki sapma kabul edildi; sapma denetleyicinin brief'inden
    gelmişti.
  - **Sınır:** Bir dalın açık PR'ı varken (ör. yayımdan önce v031 → main), yalnızca belge değiştiren bir push
    `pull_request` CI'ını yine başlatır, çünkü PR'ın farkında kod da vardır. Bu not `docs/surum-yayimlama.md`'ye de
    eklenir.
  - [x] `docs/surum-yayimlama.md:8`'deki "PR'ın son push koşusu" ifadesi yeni CI düzenine göre düzeltilir ("CI'ın
    koştuğu son commit'in koşusu"). v0.3.1 yayımından önce yapılır. Kontrolcü son gözden geçirmede doğruladı
    (21 Aralık 2026): 8., 11. ve 13. satırlar güncel.
  - README'nin CI bölümü (82. ve 84. satırlar) belge PR'ına kalır.
  - **Birleştirme sırası (onaylı):**
    1. Görev 24c bitince `ci-hizlandirma` v031'e birleştirilir.
    2. Birleşmiş v031'in ilk koşusunda e2e sayısı doğrulanır: tarayıcı başına 108, üç tarayıcı.
    3. Ardından v050 eşitlenir.
- [ ] **Doğrulama:**
  - Aynı commit'te yeni düzenin derlediği HTML'in SHA'sı, bugünkü CI'ın verdiği SHA ile aynıdır.
  - Yeni düzenin ilk koşusunun iş ve adım süreleri raporlanır.
  - Yalnızca `docs/superpowers/` değiştiren bir deneme commit'inin CI'ı tetiklemediği gösterilir.
- **Düzen (proje sahibi, 20 Aralık 2026; onaylandı):** Görev 26, ayrı bir dalda (`ci-hizlandirma`, güncel
  `origin/v031`'den) ve ayrı bir worktree'de çalışır. Çalışan iki uygulayıcıdan biri bitince başlar. Gözden
  geçirmeden sonra v031'e birleştirilir.
- [ ] **Birleşmeden sonra** (proje sahibi, 20 Aralık 2026). Birleşmiş v031'in ilk CI koşusunda doğrulananlar:
  - e2e test sayısı koruması, Görev 25'in eklediği testler dahil, üç tarayıcıda beklenen sayıyı buluyor;
  - toplam e2e test sayısı = birleşmeden önceki v031 koşusundaki sayı + Görev 25'in eklediği testler.

  Ardından v050 güncel v031 ile eşitlenir; v050 de yeni CI düzeniyle koşar.

## Sürüm öncesi elle denetim

### v0.3.1 el ile kontrol listesi (proje sahibi, 21 Aralık 2026; aşağıdaki değişikliklerle onaylandı)

Denetim, yayımlanacak dosyanın kendisiyle yapılır: `equiset-v0.3.1.html`. Dosya, kılavuz commit'inin CI yapıtından
(`equiset-yapit`) alınır; SHA-256'sı ve koşu bağlantısı tabloya yazılır. Tarayıcılar Safari, Chrome ve Edge'dir.
Edge Windows'ta denenir; sistem ve sürüm Not sütununa yazılır. Excel maddeleri Windows Excel ve Mac Excel'de
denenir. Örnek dosya `testdata/ornek-kucuk.xlsx`'tir; eksik veri maddeleri için sentetik dosya `testdata/` altından
verilir.

**Sonuç (proje sahibi, 23 Aralık 2026): elle denetim tamamlandı.** 1–9. maddeler Safari, Chrome ve Edge'de
(Windows), Excel maddesi Windows Excel ve Mac Excel'de sorunsuz. Denetlenen dosya: PR #15 koşusunun (51004274728,
`equiset-yapit`) `equiset-v0.3.1.html` dosyası, SHA-256
`4d666c51b611ed21990cbb9a2f4c30aac313cbffdc3c17c9eadb5b097364e41f`. Kılavuz PDF'i
`182a11025f7326c2b5fdc15e1ebd1e418f5cf0328f04c0f25343c9efd3558c14`. 10. madde yayımdan sonra yapılır. Denetimde
çıkan üç bulgu (B1–B3) v0.4.0'a bırakıldı; v0.3.1'de kod değişikliği yok ("Yayım sonrası" bölümü).

| # | Madde | Safari | Chrome | Edge (Windows) | Not |
| --- | --- | --- | --- | --- | --- |
| 1 | **Önceki maddeler.** `file://` ile çift tıklayarak açılır ve konsol temizdir (CSP ihlali yok). Tema seçimi yeniden açılışta hatırlanır. Beş ekran ve geri düğmesi çalışır. İptal çalışır. Excel indirilmeden ayrılırken uyarı çıkar. Beş ekran yalnızca klavyeyle tamamlanır. Hareketi azalt ayarı uygulanır. | ✓ | ✓ | ✓ | 23 Aralık 2026 |
| 2 | **Excel'de aç-kaydet.** İndirilen dosya Excel'de açılır, kaydedilir, kapatılır ve yeniden açılır. Onarım ya da hata iletisi çıkmaz. Atama, Denge raporu, Parametreler ve iki APA sayfası okunur; hücreler kesilmez. Excel'de kaydedilen bu dosya Dosya adımında [[Önceki bir çalışmanın ayarlarını kullan]] ile seçilir ve ayarlar uygulanır. <br>• `testdata/surumler/v0.3.0-ornek-kucuk-sonuc.xlsx`, `ornek-kucuk.xlsx` ile [[Önceki bir çalışmanın ayarlarını kullan]] üzerinden seçilir; ayarlar uygulanır, hata çıkmaz. | — | — | — | Windows Excel ve Mac Excel: ✓ (23 Aralık 2026) |
| 3 | **İndirilen dosyanın adı.** Türkçe karakterler doğru görünür. α eki (`-alfa-0.001`) seçime göre değişir. | ✓ | ✓ | ✓ | 23 Aralık 2026 |
| 4 | **Sonuç satırı (Görev 32).** Dosya: `testdata/el-denetimi.xlsx` (60 kişi; Burs 24 boş, Yaş 3 boş, K041'de ikisi birden boş). <br>• Kurulum: Bilgiler'de Burs'un anahtarı açılır, Puan'ınki kapatılır; Yaş açık kalır, öteki satırlara dokunulmaz. Gruplar'da [[Gelişmiş]] → «Bilgisi eksik kişiler» → [[Gruplara alma]]. Gruplar ekranında "34 kişi gruplara ayrılabilir. (Bilgisi eksik 26 kişi gruplara alınmayacak.)" yazar. <br>• (a) Varsayılan 17 / 17: "Deney 17 kişi · Kontrol 17 kişi · gruba alınmayan 26"; altında "Eksik bilgi yüzünden 26 kişi (listenin %43'ü) gruplara alınmadı: Burs 24, Yaş 3. Bir kişi birden fazla bilgide eksik olabilir." <br>• (b) 12 / 12: "gruba alınmayan 36"; satır (a)'daki metin ve sonunda "Öteki 10 kişi, grup sayıları listeden az olduğu için rastgele seçimle dışarıda kaldı." <br>• (c) [[Gruplara al]] seçiliyken: Gruplar ekranında "60 kişi gruplara ayrılabilir." yazar. «Denge hassasiyeti» 0,05 seçilir, gruplar 30 / 30 olur. Sonuç: "Deney 30 kişi · Kontrol 30 kişi"; eksik bilgi satırı hiç görünmez. (Varsayılan hassasiyette bu dosyayla "Yeterince dengeli gruplar bulunamadı. Denge hassasiyetini “0,05” yapın ya da dengelenecek bilgi sayısını azaltın." iletisi çıkar; bu, programın beklenen yönlendirmesidir.) <br>• Not: Sonuç ekranında Burs “Herkeste aynı” görünür ve grafikte yer almaz, çünkü gruplara alınan 34 kişinin hepsinde değer “Evet”. Bu beklenen davranıştır (21 Aralık, karar 2). | ✓ | ✓ | ✓ | 23 Aralık 2026 |
| 5 | **Denge grafiği.** <br>• İki temada okunur; eksen aynalıdır (solda deney, sağda kontrol). <br>• Fark sütunu işaretsizdir. <br>• ▲ satırlarında "küçük fark" yazar. <br>• Özet listesi grafikle aynı sıradadır. <br>• Orantılı dağıtılan bilgiler için gri satır görünür. <br>• "Ayrıntılı grafik" açılıp kapanır. <br>• Ekran okuyucu (macOS'ta VoiceOver, Windows'ta Ekran Okuyucusu) satırları değerleriyle okur. <br>• Başlık cümlesi Sonuç kartıyla aynı şeyi söyler. | ✓ | ✓ | ✓ | 23 Aralık 2026 |
| 6 | **Bilgiler adımı.** Dosya: `testdata/el-denetimi.xlsx`. <br>• **Dönem** (herkeste "2026 Güz"): Tam ekran pencerede anahtar sağda durur ve “Herkeste aynı değer.” tek satırdır. Piksel ölçüleri otomatik testte kalır. Altında "“Dönem” sütununda herkeste aynı değer var; bu sütun dengelemeye bir şey katmaz." yazar. Satırda "türü değiştir" yoktur. <br>• **Burs** (yalnızca "Evet" ve boş): "“Burs” sütununda tek bir değer (“Evet”) ve boş hücreler var. Boş hücreler eksik sayılır. Boşlar “Hayır” anlamına geliyorsa dosyada “Hayır” diye açıkça yazın." <br>• **Puan** ("yok" ve "-" içerir): dosya açılınca "11 seçenek" olarak önerilir; uyarı görünmez. Puan satırında [[türü değiştir]] ile Sayı seçilir. Ardından [[Gruplara al]] seçiliyken: "6 kişide “Puan” yerine sayı olmayan bir değer yazıyor (örneğin “yok”). Bu kişilerin “Puan” bilgisi boş sayılacak." Gruplar'da [[Gruplara alma]] seçilip Bilgiler'e dönülünce sonuna şu eklenir: "Bilgisi eksik kişiler gruplara alınmayacağı için bu kişiler de dışarıda kalacak." Yöntem geri alınınca bu cümle kalkar. <br>• **Meslek** (25 seçenek). Kapalıyken: "“Meslek” sütununda 25 farklı seçenek var. Bu kadar çok seçenek öteki bilgilerin dengesini zayıflatabilir; az kişili seçenekleri birleştirin ya da bu bilgiyi kapalı bırakın." Açılınca: "“Meslek” 25 farklı seçenek içeriyor. Bu kadar çok seçenek, öteki bilgilerin dengesini zayıflatabilir; az kişili seçenekleri birleştirmeyi düşünün." | ✓ | ✓ | ✓ | 23 Aralık 2026; bulgu B1 ve B2 "Yayım sonrası"nda |
| 7 | **APA.** "Tabloyu kopyala" ile Word'e yapıştırınca biçim korunur (koyu temada da). α seçimi Karar sütununu ve dosya adını değiştirir. Excel'deki APA Not satırı taşmaz. <br>• Kapalı ama tabloda gösterilen bir bilgi APA tablosunda dipnotuyla görünür; dipnot Word'e yapıştırınca da korunur. | ✓ | ✓ | ✓ | 23 Aralık 2026 |
| 8 | **Kılavuz PDF'i** (`equiset-kullanim-kilavuzu-v0.3.1.pdf`). <br>• Açılır. <br>• Kapak ve künyede baskı tarihi 23 Aralık 2026'dır; ilk satırdaki HTML SHA'sı yayımlanan dosyanınkiyle aynıdır. <br>• Görseller nettir; en küçük yazı basılı çıktıda okunur. <br>• İç bağlantılar ve yöntem kılavuzu bağlantısı çalışır. <br>• Kısa son sayfa yoktur. <br>• Yazdırma önizlemesi düzgündür. | — | — | — | PDF okuyucu ve yazdırma: ✓ (23 Aralık 2026) |
| 9 | **Windows: sayfa listesi.** İndirilmemiş bir sonuç varken Dosya adımındaki sayfa listesi açılır ve Enter ile başka bir sayfa seçilir; "yeni dosyaya geçilsin mi?" sorusu açık kalmalıdır. Otomatik test sistem listesine ulaşamıyor. | — | — | ✓ | yalnızca Windows; 23 Aralık 2026 |
| 10 | **SHA.** Denetlenen ve yayımlanan dosyanın SHA-256'sı aynıdır. Release'ten yeniden indirilerek denetlenir. | — | — | — | yayımdan sonra: ✓ (23 Aralık 2026). Release v0.3.1 yayımlandı (etiket 997663a → ed42d95). Release'ten yeniden indirildi: HTML `4d666c51…e41f`, lisans `a8da97c4…1e4b`, PDF `182a1102…8c14`; üçü de kayıttakiyle aynı. |

**Liste kararları** (proje sahibi, 21 Aralık 2026; liste bu değişikliklerle onaylandı):
1. **Sentetik deneme dosyası.** 4. ve 6. maddeleri tek bir dosya karşılar.
   - Dosya `equiset-testdata-gen` ile belirlenimci olarak üretilir ve `testdata/README.md`'ye yazılır.
   - Sütunlar:
     - Burs: yalnızca "Evet" ve boş hücreler. Görev 31a iletisini ve Sonuç satırını tetikler.
     - Yaş: sayı; birkaç hücresi boş.
     - Sayı türünde bir sütun; birkaç hücresinde "yok" ve "-". Sayı olmayan değer uyarısını tetikler.
     - Herkeste aynı değeri olan bir sütun.
     - Çok seçenek uyarısını tetikleyecek kadar seçenekli bir sütun.
   - En az bir kişi iki bilgide birden eksiktir. Bu, "Bir kişi birden fazla bilgide eksik olabilir." cümlesini
     tetikler.
   - 4. ve 6. maddelere şunlar yazılır:
     - dosyanın adı;
     - hangi sütunun hangi alt maddeyi tetiklediği;
     - girilecek grup büyüklükleri;
     - ekranda beklenen cümleler, sayılarıyla.
   - Bu commit'ten sonra da HTML'in SHA'sı `4d666c51…` kalmalıdır; değişirse durulur.
2. **2. maddeye eklenir.** `testdata/surumler/v0.3.0-ornek-kucuk-sonuc.xlsx` dosyası, `ornek-kucuk.xlsx` ile
   [[Önceki bir çalışmanın ayarlarını kullan]] üzerinden seçilir. Ayarlar uygulanır, hata çıkmaz.
3. **7. maddeye eklenir.** Kapalı ama tabloda gösterilen bir bilgi APA tablosunda dipnotuyla görünür. Dipnot
   Word'e yapıştırınca da korunur.
4. **Eski 10. madde (belge) listeden çıkarıldı.** `docs/surum-yayimlama.md` güncel: 8. satırdaki koşu ifadesi,
   11. satırdaki açık PR notu ve 13. satırdaki `equiset-yapit` adımı. Kontrolcü 21 Aralık'ta doğruladı.
5. **Tablonun altındaki iki kutu kaldırıldı.** Bunlar 9. maddenin ve eski 10. maddenin tekrarıydı.

**Yöntem eki** (proje sahibi, 21 Aralık 2026). Sayı olmayan değer uyarısının yöntem eki kılavuzda yalnızca SSS'de,
bugünkü hâliyle anlatılır: 9. bölüm, "Sayı olmayan değerlerin boş sayılacağını söylüyor." maddesi. 4.4'e ekleme
yapılmaz.

**4(c), "Yeterince dengeli gruplar bulunamadı"** (proje sahibi, 22 Aralık 2026). Bir hata değil; v0.3.0'dan beri
var olan yapısal bir durum. PR #15'i engellemez; kod değişikliği yok.
- Neden: `MeanIndicator`'da tek bir boş hücre bile M'ye bir eksik göstergesi ekler. Kişi hangi gruba düşerse düşsün
  göstergenin standartlaştırılmış farkının karesi 1'dir ve M ≥ d_j²/V_jj olduğu için M ≥ 1 olur. Eşik a = χ²_r(p_a)
  ise p_a = 0,001'de r ≤ 8 için 1'in altındadır. el-denetimi'nde (3 boş hücre) taban 0,345 çıktı; 0,05'te kabul
  oranı yaklaşık %1.
- **Release notlarına girecek paragraf.** Release onayı isteğinde notların tam metni gösterilir:
  > "Bilinen sorun: Bir sayı sütununda bir ya da birkaç boş hücre varsa ve «Bilgisi eksik kişiler» için «Gruplara
  > al» seçiliyse, az sayıda bilgi dengelenirken “Yeterince dengeli gruplar bulunamadı.” iletisi çıkabilir. Denge
  > hassasiyetini 0,05 yapmak her zaman yetmez. Nedeni, boş hücreli kişilerin iki gruba tam eşit bölünememesi
  > yüzünden istenen dengeye ulaşılamamasıdır. Çözüm: boş hücreleri doldurun, «Bilgisi eksik kişiler» için
  > «Gruplara alma»yı seçin ya da o bilgiyi kapatın. Sorun v0.3.0'da da vardı; sonraki bir sürümde giderilecek."

## Yayım sonrası

- [ ] **Ulaşılamayan denge eşiği** (proje sahibi, 22 Aralık 2026). Sonraki sürümde ele alınır. Karar proje
  sahibinde. Seçenekler:
  - (a) Atamadan önce eşiğin ulaşılamaz olduğunu saptayıp sütunu adıyla söyleyen ileti. Mevcut atamaları değiştirmez.
  - (b) Yöntem düzeyinde çözüm: küçük göstergeleri orantılı dağıtmak ya da eşiği randomizasyon dağılımından kalibre
    etmek. Atamaları ve altın dosyaları değiştirir.
  - Kapsam ölçülecek: tek sayıda kişisi olan iki değerli seçenekler (örneğin 31/29), M'deyken ve az bilgi
    dengelenirken aynı etkiyi gösterebilir. v050'deki §5.6 notu (ön çekimde "hiç kabul çıkmadı") bu ölçümle
    birlikte ele alınır.
  - Birlikte ele alınır (proje sahibi, 23 Aralık 2026): v0.5.0 analizinde küçük tabakaları analizden önce
    birleştirmek (v050 planı, "Gizleme kuralları en iyi çabadır", seçenek C).
  - Örnek (elle denetim, 23 Aralık 2026; B2): "türü değiştir" ile 34 seçenekli olan Yaş açıkken kabul 52.552
    çekişte geldi (p_a = 0,01).

**Elle denetim bulguları** (proje sahibi, 23 Aralık 2026). v0.4.0'a bırakıldı; v0.3.1'de kod değişikliği yok.
v0.4.0 başlarken `docs/v040-istekler.md`'ye taşınır.
- [ ] **B1. Bilgiler'deki iki sütunlu ızgara.** Kısa bir kartın altında, yanındaki uzun kartın (ör. Burs'un uyarı
  kutusu) yüksekliği kadar boşluk kalıyor. v0.3.0'dan beri var. Seçenekler v0.4.0 tasarımında değerlendirilecek:
  - kartları sütun sütun dizmek (okuma ve klavye sırası değişir);
  - ayırıcıyı içeriğin hemen altına almak;
  - tek sütun.
- [ ] **B2. Çok seçenekli bilgi.** "türü değiştir" ile seçeneğe çevrilen Yaş 34 seçenekli oldu, hiçbir uyarı
  çıkmadı. Sonuç'taki grafik ve iki tablo onlarca satıra uzadı.
  - (a) "türü değiştir" sonrası 20'den fazla seçenekli olan sütunda da mevcut çok seçenek uyarısı çıksın;
  - (b) ayrıntılı grafikte çok seçenekli bilgiler kapalı başlasın.
  - Bu ayarla kabul 52.552 çekişte geldi (p_a = 0,01); "Ulaşılamayan denge eşiği" maddesinin kapsam ölçümüne örnek
    olarak eklendi.
- [ ] **B3. Hata iletisinin altındaki gri `AZAMI_CEKIM_ASILDI` kodu.** v0.3.0'dan beri bilinçli, ama kullanıcıya
  anlamsız görünüyor. "Ulaşılamayan denge eşiği" maddesindeki yeni iletiyle birlikte ele alınır. Seçenekler:
  - kodu "Hata kodu: …" etiketiyle göstermek;
  - hata olmayan yönlendirme iletilerinde hiç göstermemek.

## Ertelenenler (düşük öncelik)

- [ ] **`apa_goster = false` altın senaryosu** (proje sahibi, 20 Aralık 2026). Altın dosyaların hiçbirinde
  `apa_goster = false` yok. İleride bir altın senaryoya eklenebilir.

## Sonraki belge PR'ına kalanlar

Durum (18 Aralık 2026): CLAUDE.md'deki iki kural PR #13'te (yol haritası belge PR'ı). Kılavuz dizgisi maddeleri
kod ve test gerektirdiği için o PR'a alınmadı; Görev 14'te yapılır.

Durum (19 Aralık 2026): PR #13 main'e birleşti (`3b46c51`); CLAUDE.md kuralları ve `docs/v100-yol-haritasi.md`
main'de. Aşağıdaki CLAUDE.md maddesi bu yüzden kapandı. Kılavuz dizgisi maddeleri Görev 14'te yapıldı.

- [ ] **Yol haritası notu (proje sahibi, 19 Aralık 2026).** Sonraki ilk belge commit'inde (ayrı PR gerekmez;
  v031'de, main birleştirildikten sonra, ya da v0.5.0 dalında) `docs/v100-yol-haritasi.md`'deki v0.5.0
  "Kaynaklar" maddesine şu cümle eklenir: "§2.11 v0.5.0'da güncellenene kadar çelişkide tasarım belgesi
  geçerlidir." Dosya v031'de henüz yok; v031 main'i içerdiğinde ya da v0.5.0 dalı açıldığında yapılır.
- **Ertelenen (proje sahibi notu, 19 Aralık 2026):** başlık bağlaç kuralı bugün yalnızca küçük harfli "ve", "ile",
  "veya", "ya"yı tanır; "ya" için ardından "da" gelmesine bakılmaz. Büyük harfli bağlaçlar ileride kurala alınırsa
  küçük harfe çevirme Türkçe kurallarıyla yapılır (İ→i, I→ı).
- [ ] **CLAUDE.md'ye kanca onay kuralı (proje sahibi, 20 Aralık 2026).** v031 main'e birleşirken eklenir:
  `.claude/**` ve `scripts/kanca/**` altındaki her değişiklik, proje sahibinin açık onayı olmadan commit edilmez.
  Kural, canlı kancanın okuduğu çalışma klasöründeki değişikliği de kapsar. Bu dosyalar her zaman ayrı bir
  klasörde geliştirilir.
- [ ] **CLAUDE.md'ye paralel çalışma kuralı (proje sahibi, 20 Aralık 2026).** v031 main'e birleşirken Global
  Constraints'teki "Paralel çalışma kuralı" eklenir.
- [ ] **CLAUDE.md'ye CI kuralı (proje sahibi, 20 Aralık 2026; 19 Aralık'taki belge commit'i istisnasının yerini
  alır, o istisna gereksizleşti).** v031 main'e birleşirken Global Constraints'teki 20 Aralık metni eklenir:
  - her commit'ten önce yerelde tam takım;
  - push'tan sonra CI beklenmeden devam;
  - kırmızı bir koşu yeni kod push'unu durdurur;
  - görev ancak son commit'in CI'ı yeşilken ve çözülmemiş kırmızı koşu yokken tamamlanır; "son commit", CI'ın
    koştuğu son commit'tir (yalnızca `docs/superpowers/**` değiştiren commit'lerde CI koşmaz);
  - altın yenilemesi, main'e birleştirme, etiket ve Release öncesinde CI yeşil okunur.

- CLAUDE.md'ye iki kalıcı kural (proje sahibi, 17 Aralık 2026):
  - main'e birleştirme ya da push, etiket ve Release işlemleri için açık onay. İstek tek mesajda: ne yapılacak,
    commit ya da SHA, CI durumu, komutlar. "Evet" denmeden işlem yapılmaz.
  - Onaylanan her karar aynı turda plana ya da spec'e yazılır ve commit edilir; yalnızca oturum belleğinde kalmaz.
- Kılavuz dizgisi (PR #12'nin gözden geçirmesinden):
  - başlık, giriş ve görsel birlikte bir sayfadan uzunsa başlık yine yalnız kalabiliyor;
  - liste içindeki görselin girişi tam metin genişliğinde ölçülüyor;
  - `web/kilavuz/isaret.ts`'te eksik bir boşluk; iki noktayla biten üç satırlık giriş için test yok.
