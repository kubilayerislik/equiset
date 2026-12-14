# v0.3.0: APA tablosu ve açıklayıcı denge grafiği — uygulama planı

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Denge sonucunu APA 7 tablosu olarak (Excel'de iki yeni sayfa, ekranda kopyalanabilir tablo) vermek ve Love grafiğini kendi başına okunur hâle getirmek; sürüm 0.3.0.

**Architecture:** Tablonun biçimlenmiş modeli ve bütün sayı yazımı çekirdekte (`crates/core/src/apa/`) üretilir; Excel yazıcısı ve arayüz bu modeli olduğu gibi çizer. WASM, atama bittiğinde üç biçimin modelini ve grafik değerlerini `atamaBitti` iletisiyle döndürür; yapılandırma ve Parametreler değişmez. Grafiğin başlık cümlesi, Sonuç kartı hükmünü üreten işlevlerin çıktısından arayüzde kurulur.

**Tech Stack:** Rust (rust_xlsxwriter zengin metin ve kenarlık, ts-rs), wasm-bindgen, React + TypeScript + Tailwind v4, Playwright.

**Spec:** `docs/superpowers/specs/2026-12-14-v030-apa-denge-grafigi-design.md` (onaylı, 14 Aralık 2026).

## Global Constraints

- CLAUDE.md: tek HTML, `file://`, ağ isteği yok; arayüz metinleri Türkçe (İngilizce tablo hariç); aynı girdi + başlangıç sayısı + sürüm = bit düzeyinde aynı sonuç; depoda gerçek katılımcı verisi yok.
- `AllocationConfig` ve Parametreler sayfası değişmez; yeni yapılandırma alanı yok. Dil seçimi yalnızca ekranı ve kopyalamayı etkiler.
- Mevcut Atama, Denge raporu ve Parametreler dökümleri değişmez. Değişirse dur, değişiklikleri geri al, BLOCKED bildir (proje sahibi karar verir).
- Yeni sayfalar: "APA Tablo" (Türkçe, ondalık virgül) ve "APA Table" (İngilizce, ondalık nokta); sıra: Atama, Denge raporu, Parametreler, APA Tablo, APA Table.
- *p* (proje sahibi, 14 Aralık 2026): her zaman üç ondalık (".049", ".735"); .001'in altında "< .001"; üç ondalıkta 1'e yuvarlanırsa "1.000" (Türkçe virgüllü ",049", "< ,001", "1,000"); 1'in altında baştaki sıfır yok; ".000" asla; tanımsızsa "—".
- SMD (proje sahibi, 14 Aralık 2026): üç ondalık (APA tablosu, grafiğin Fark sütunu, Sonuç ekranının ayrıntılı tablosu; sonuncusu sayıları çekirdeğin `GrafikDegeri` metinlerinden yazar).
- *t*, χ²: iki ondalık; Welch df iki ondalık; χ² df ve *N* tam sayı; *M*, *SD* iki ondalık; yüzde bir ondalık; eksi işareti U+2212.
- Yarım değerler sıfırdan uzağa, sayının **en kısa ondalık gösterimi** üzerinden: 2,675 → 2,68; 0,125 → 0,13; −0,125 → −0,13.
- Binlik ayırıcı: Türkçe virgüllü biçimde nokta; Türkçe noktalı ve İngilizce biçimde virgül; dört basamaklı sayılarda da.
- Simgeler iki tabloda da İngilizce ve italik: *M*, *SD*, *n*, *N*, *t*, *p*; χ² italik değil.
- Grafik (proje sahibi, 14 Aralık 2026): değer sütunları Fark, deney, kontrol (APA tablosuyla aynı); SMD her yerde deney − kontrol, işaret çevrilmez; grafik aynalanır — pozitif SMD sıfırın soluna, negatif sağına; eksen etiketleri işaretsiz (0,2 · 0,1 · 0 · 0,1 · 0,2); yön yazısı sol yarıda "{deney} grubunda daha fazla", sağ yarıda "{kontrol} grubunda daha fazla"; başlıklarda ve yön yazısında ok yok. APA Not'una "SMD > 0: {deney} grubunda daha yüksek." / "SMD > 0 indicates higher values in the {deney} group."
- Renkler yalnızca `web/src/tema.css` paletinden.
- Sürüm 0.3.0'a en son, ayrı bir görevde çıkar.
- Süreç kuralları: `set -o pipefail`; çıkış kodları açıkça yazılır; pipe hata gizlemez; arka planda bekleme döngüsü yok, uzun komutlar ön planda `timeout` ile; dosyalar yalnızca düzenleme/yazma aracıyla değişir (sed, dosya yeniden yazan betik yok).

## Review Focus

1. **Çok uzun ya da Türkçe karakterli grup etiketleri** (ör. "İleri Düzey Müdahale Grubu", "ığüşöç"): tablo başlığında, sütun başlıklarında, yön yazısında ve Excel'de bozulmadan, kısaltılmadan çıkar. → Task 2 ve Task 6 testleri.
2. **Atamadan sonra tanımsız değerler** (bir grupta *n* < 2, SS tanımsız, herkeste aynı sütun): tabloda ve grafikte "—", hiçbir yerde "NaN", "Infinity" ya da boş sayı yok. → Task 2 testi.
3. **Çok büyük ve negatif sayılar** (gelir 1.234.567,891; ortalama −0,005): binlik ayırıcı ve eksi işareti üç biçimde doğru; −0,005 iki ondalıkta "−0,01" (sıfırdan uzağa), "−0,00" asla yazılmaz (sıfıra yuvarlanan negatif "0,00"). → Task 1 testi.
4. **Kopyalamada panonun reddedilmesi** (`navigator.clipboard` yok ya da izin yok): yedek yol çalışır, kullanıcı takılı kalmaz. → Task 5 e2e (pano API'si kaldırılmış sayfa).
5. **Excel'de italik parçalar ve kenarlıklar**: sayfa açılınca *M*, *SD*, *p* italik, yalnızca üç yatay çizgi. → Task 3 testi (sayfa XML'i okunarak).

---

## Dosya yapısı

- Create `crates/core/src/apa/mod.rs` (genel API ve model tipleri), `crates/core/src/apa/bicim.rs` (sayı yazımı), `crates/core/src/apa/tablo.rs` (model kurucu), `crates/core/tests/apa.rs`.
- Modify `crates/core/src/lib.rs`, `crates/core/src/io/sonuc.rs`, `crates/core/tests/altin.rs`, `testdata/altin/1c-*.json`.
- Modify `crates/wasm/src/ic.rs` (ve `SonucView`), `web/src/protocol.ts`, `web/src/worker.ts`, `web/src/tipler/cekirdek/*` (üretilen).
- Create `web/src/ui/ApaTablosu.tsx`, `web/src/model/kopyala.ts` (+test). Modify `web/src/ekranlar/Sonuc.tsx`, `web/src/ui/LoveGrafigi.tsx`, `web/src/model/sonuc.ts` (+test), `web/src/hatalar.ts`.
- e2e: `web/e2e/apa.spec.ts` (yeni), `web/e2e/sonuc.spec.ts`, `web/e2e/kontrast.spec.ts`, `web/e2e/sayilar.json`.
- Docs: `docs/kilavuz.md`, `docs/faz2-kapi.md` (elle denetim listesine kopyalama maddesi).

---

### Task 1: Sayı yazımı (çekirdek)

**Files:** Create `crates/core/src/apa/mod.rs`, `crates/core/src/apa/bicim.rs`; Modify `crates/core/src/lib.rs` (`pub mod apa;`).

**Interfaces:**
- Produces (`equiset_core::apa`):
  - `#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)] pub enum ApaBicimi { TrVirgul, TrNokta, En }` (ts-rs ile dışa aktarılır).
  - `pub fn yuvarla_metin(x: f64, basamak: u32) -> String` — sayının en kısa ondalık gösteriminden (Rust `format!("{x}")`/ryu çıktısı) yarım değerleri sıfırdan uzağa yuvarlayarak, ayırıcısız, "." ondalıklı ve "-" eksili metin. Sıfıra yuvarlanan negatif "0.00" (eksisiz).
  - `pub fn sayi(x: Option<f64>, basamak: u32, bicim: ApaBicimi) -> String` — biçime göre ondalık ve binlik ayırıcı, U+2212 eksi; `None` ya da sonlu değil → "—".
  - `pub fn p_degeri(p: Option<f64>, bicim: ApaBicimi) -> String` — Global Constraints'teki *p* kuralı; baştaki sıfırsız.
  - `pub fn yuzde(oran: Option<f64>, bicim: ApaBicimi) -> String` — oran × 100, bir ondalık.
- Algoritma (gövde serbest): `format!("{}", x)` ile en kısa gösterimi al (bilimsel gösterim gerekiyorsa `{:e}` çözülerek ondalığa açılır); ondalık basamaklar üzerinde metin olarak "yarıdan yukarı, büyüklükte" yuvarla; taşmayı (9,995 → 10,00) taşı.

- [ ] **Step 1: Testleri yaz** (`bicim.rs` içinde `#[cfg(test)]`):
  - `yuvarla_metin(2.675, 2) == "2.68"`, `(0.125, 2) == "0.13"`, `(-0.125, 2) == "-0.13"`, `(9.995, 2) == "10.00"`, `(-0.004, 2) == "0.00"`, `(1e-7, 2) == "0.00"`, `(1234567.891, 2) == "1234567.89"`.
  - `sayi(Some(1234567.891), 2, TrVirgul) == "1.234.567,89"`, `TrNokta == "1,234,567.89"`, `En == "1,234,567.89"`; `sayi(Some(1234.5), 2, TrVirgul) == "1.234,50"`; `sayi(Some(-0.005), 2, TrVirgul) == "−0,01"`; `sayi(Some(-0.004), 2, En) == "0.00"`; `sayi(None, 2, En) == "—"`; `sayi(Some(f64::NAN), 2, En) == "—"`.
  - `p_degeri` (proje sahibi, 14 Aralık 2026; üç ondalık): `0.7349 → ".735"`, `0.0493 → ".049"`, `0.0012 → ".001"`, `0.00049 → "< .001"`, `0.0499 → ".050"`, `0.9994 → ".999"`, `0.9996 → "1.000"`, `1.0 → "1.000"`, `None → "—"`; TrVirgul: `0.0493 → ",049"`, `0.00049 → "< ,001"`, `0.9996 → "1,000"`; TrNokta aynı English yazımı; 0..=1 aralığında 10.001 değerlik döngü testi: çıktı hiçbir zaman ".000", ",000" ya da baştaki "0." içermez; "1.000"/"1,000" yalnızca ≥ 0,9995 için.
  - `yuzde(Some(0.4200), TrVirgul) == "42,0"`, `yuzde(Some(1.0/3.0), En) == "33.3"`.
- [ ] **Step 2:** `set -o pipefail; cargo test -p equiset-core --locked apa::bicim; echo "exit=$?"` → FAIL (tanımsız).
- [ ] **Step 3:** Uygula.
- [ ] **Step 4:** Aynı komut → PASS; `cargo clippy --workspace --all-targets --locked -- -D warnings` ve `cargo fmt --check` çıkış 0.
- [ ] **Step 5:** Commit `feat(core): APA sayı yazımı (en kısa gösterimden yuvarlama, p kuralları)`.

### Task 2: APA tablo modeli ve grafik değerleri (çekirdek)

**Files:** Create `crates/core/src/apa/tablo.rs`, `crates/core/tests/apa.rs`; Modify `crates/core/src/apa/mod.rs`.

**Interfaces:**
- Consumes: Task 1.
- Produces (`equiset_core::apa`, hepsi `Serialize` + ts-rs):
  - `pub struct Parca { pub metin: String, pub italik: bool, pub ust_simge: bool }`
  - `pub type Hucre = Vec<Parca>;` (boş vektör = boş hücre)
  - `pub struct ApaSatiri { pub girinti: bool, pub hucreler: [Hucre; 6] }` — sütunlar: Değişken, deney, kontrol, Test, *p*, SMD.
  - `pub struct ApaTablosu { pub numara: Hucre, pub baslik: Hucre, pub ust_baslik: [Hucre; 6], pub alt_baslik: [Hucre; 6], pub satirlar: Vec<ApaSatiri>, pub not: Hucre, pub dipnotlar: Vec<Hucre> }`
  - `pub fn apa_tablosu(r: &AllocationResult, bicim: ApaBicimi) -> ApaTablosu`
  - `pub struct GrafikDegeri { pub fark: String, pub kontrol: String, pub deney: String }`; `pub fn grafik_degerleri(r: &AllocationResult) -> Vec<GrafikDegeri>` — `r.rapor.satirlar` ile aynı uzunluk ve sıra; Türkçe ekran biçimi (`TrVirgul` sayıları; oran satırlarında "%42,0", sayısalda ortalama iki ondalık; SMD iki ondalık; tanımsız "—").
- Kurallar spec §5.3'teki gibi; metinler birebir:
  - numara: TR "Tablo 1", EN "Table 1" (kalın Excel/ekran çizimde; modelde düz).
  - baslik (tamamı italik): TR "{deney} ve {kontrol} Gruplarının Başlangıç Özellikleri"; EN "Baseline Characteristics of the {deney} and {kontrol} Groups". Etiketler yazıldığı gibi.
  - ust_baslik: ["", deney, kontrol, "", "", ""]; alt_baslik: ["Değişken"/"Variable", "(*n* = n_T)", "(*n* = n_C)", "Test", "*p*", "SMD"] (*n*, *p* italik parça).
  - Sayısal satır: "{ad}, *M* (*SD*)" | "34,12 (8,40)" | … | "*t*(597,32) = 0,35" | p | SMD.
  - Kategorik: değişken satırı (Test, *p*; diğerleri boş); girintili seçenek satırları "{seçenek}, *n* (%)" | "152 (50,7)" | … | boş | boş | SMD. Bütün seçenekler yazılır.
  - Eksik göstergesi (`SatirTuru::Gosterge`) varsa değişkenin altında girintili "Eksik, *n* (%)" / "Missing, *n* (%)"; test ve *p* boş.
  - Test hücresi: WelchT "*t*(df) = x"; KiKare "χ²(df, *N* = N) = x"; FisherKesin "Fisher kesin testi" / "Fisher's exact test"; Permutasyon "χ²(df), permütasyon" / "χ²(df), permutation".
  - Tabakalama etkin (plan etkin ve `TABAKALAMA_KAPALI` yok): tabaka değişkeninin adına üst simge "a", dipnot "ᵃ Bu değişkenin her seçeneği gruplara birebir eşit dağıtılmıştır." / "ᵃ Each category of this variable was distributed equally between the groups." Çöktüyse dipnot yok, Not'a "Birebir eşit dağıtım yapılamadı." / "Exact equal allocation was not possible."
  - Not (italik "Not." / "Note." sonra düz metin): "SMD = standartlaştırılmış ortalama farkı ({deney} − {kontrol}). Sürekli değişkenler Welch *t* testiyle, kategorik değişkenler ki-kare testiyle karşılaştırılmıştır." + Fisher kullanıldıysa " Beklenen frekansı 5'in altında hücre bulunan 2 × 2 tablolarda Fisher kesin testi kullanılmıştır." + permütasyon kullanıldıysa " Büyük tablolarda *p* değeri {B} permütasyonla hesaplanmıştır." + " Gruplar yeniden rastgeleleme ile oluşturulduğundan *p* değerleri betimleyicidir; denge için SMD'ye bakılmalıdır." + atanmayan > 0 ise " Gruplara alınmayan {k} kişi tabloya dahil değildir." (İngilizce karşılıkları: "SMD = standardized mean difference ({deney} − {kontrol}). Continuous variables were compared with Welch's *t* test and categorical variables with the chi-square test." / " Fisher's exact test was used for 2 × 2 tables with expected cell frequencies below 5." / " For larger tables, *p* values were computed with {B} permutations." / " Because groups were formed by rerandomization, *p* values are descriptive; balance should be judged by SMD." / " {k} unassigned participants are not included in the table.")
  - Boş hücre ile "—": spec §5.3.
- [ ] **Step 1: Testleri yaz** (`crates/core/tests/apa.rs`; girdiler `testdata/` sentetik dosyalarından, mevcut testlerin `Allocator` kurulum yardımcılarıyla):
  - `ornek_kucuk_tr_virgul`: satır sayısı = sayısal değişken + kategorik değişken + seçenek + gösterge sayısı; ilk sayısal satırın 2. hücresi düz metinde `"{M} ({SD})"` biçiminde ve `sayi()` çıktısıyla aynı; *M*/*SD* parçaları italik; başlık tamamı italik.
  - `tabakali_600_etkin`: tabaka değişkeninde üst simge "a" ve dipnot var; `cokme` girdisinde dipnot yok ve Not "Birebir eşit dağıtım yapılamadı." içerir.
  - `eksik_veri_disarida`: Not "Gruplara alınmayan {k} kişi tabloya dahil değildir." içerir, k = atanmayan sayısı; `eksik_veri_ortalama`: "Eksik, *n* (%)" satırı yalnız eksik verili değişkenlerde.
  - `en_bicimi`: aynı sonuç için EN tabloda "Variable", "Table 1", ".73" gibi noktalı *p* ve virgüllü binlik; TR noktalı tablo TR metin + nokta.
  - `tanimsiz_degerler_tire` (Review Focus 2): herkeste aynı sayısal sütun içeren sentetik girdide SMD ve *p* "—"; hiçbir hücre metninde "NaN", "inf" yok (bütün tablolarda tarama).
  - `uzun_turkce_etiketler` (Review Focus 1): grup etiketleri "İleri Düzey Müdahale Grubu" ve "ığüşöç Bekleme" ile başlık ve sütun başlıkları etiketleri birebir içerir.
  - `grafik_degerleri_sira`: uzunluk ve sıra `rapor.satirlar` ile aynı; oran satırında "%" ile başlar; fark `sayi(smd, 2, TrVirgul)` ile aynı.
- [ ] **Step 2:** `set -o pipefail; cargo test -p equiset-core --locked --test apa; echo "exit=$?"` → FAIL.
- [ ] **Step 3:** Uygula.
- [ ] **Step 4:** → PASS; clippy, fmt çıkış 0; `pnpm tipler` ile TS tipleri üretilir ve `web/src/tipler/cekirdek/` güncellenir.
- [ ] **Step 5:** Commit `feat(core): APA tablo modeli ve grafik değerleri`.

### Task 3: Excel'de "APA Tablo" ve "APA Table" sayfaları; altın kapısı

**Files:** Modify `crates/core/src/io/sonuc.rs`, `crates/core/tests/altin.rs`, `testdata/altin/1c-*.json`; Test `crates/core/tests/apa_excel.rs`.

**Interfaces:**
- Consumes: Task 2 (`apa_tablosu`).
- Produces: `pub const SAYFA_APA_TR: &str = "APA Tablo"; pub const SAYFA_APA_EN: &str = "APA Table";` `sonuc_yaz` sonuna iki sayfa (Parametreler'den sonra). Çizim: Times New Roman 12; numara kalın; başlık italik; italik parçalar `write_rich_string`; yalnız üç yatay kenarlık (üst başlık satırının üstü, alt başlık satırının altı, son veri satırının altı); girintili satırlarda hücre girintisi (`set_indent(1)`); bütün değerler metin hücresi; Not ve dipnotlar tablonun altında, birleştirilmiş tek satırlık hücrelerde, metin kaydırmalı.
- [ ] **Step 1: Testleri yaz:** `crates/core/tests/apa_excel.rs`: `sonuc_yaz` çıktısında sayfa adları sırası `["Atama", "Denge raporu", "Parametreler", "APA Tablo", "APA Table"]` (calamine); "APA Tablo" hücreleri `apa_tablosu(TrVirgul)` modelinin düz metinleriyle aynı; Review Focus 5: xlsx zip'inden `xl/worksheets/sheet4.xml` ve `xl/sharedStrings.xml` okunur (`zip` crate'i dev-dependency olarak, `Cargo.lock`'taki sürümle `=9.9.0`), *M* ve *p* içeren paylaşılan dizgide `<i/>` var; `xl/styles.xml`'de sol/sağ kenarlıklı stil yok.
- [ ] **Step 2:** → FAIL.
- [ ] **Step 3:** Uygula. `altin.rs`'nin `uret`/`dogrula` döngüsüne iki yeni sayfa eklenir.
- [ ] **Step 4 (KAPI):** `EQUISET_ALTIN_GUNCELLE=1 EQUISET_ALTIN_ANLAMSAL=1 timeout 900 cargo test -p equiset-core --locked --test altin`; ardından her `testdata/altin/1c-*.json` için HEAD ile karşılaştır: `sayfalar.Atama`, `sayfalar."Denge raporu"`, `sayfalar.Parametreler` birebir aynı olmalı; değişen yalnızca `xlsx_sha256` ve yeni iki sayfa anahtarı. Başka fark varsa `git checkout -- testdata/altin`, kodu commit etmeden BLOCKED bildir (dosya, sayfa, hücre, önce/sonra).
- [ ] **Step 5:** `cargo test --workspace --locked` çıkış 0; `cargo run -q --locked -p equiset-testdata-gen` sonrası `git status --porcelain testdata/` boş; commit `feat(core): Excel'e APA Tablo ve APA Table sayfaları` — gövdede altın değişikliğinin yalnız `xlsx_sha256` ve yeni sayfalar olduğu yazılır.

### Task 4: WASM ve Worker aktarımı

**Files:** Modify `crates/wasm/src/ic.rs` (ve `SonucView`), `web/src/protocol.ts`, `web/src/worker.ts`, `web/src/atama-dongusu.ts`, `web/src/App.tsx` (durum), testleri.

**Interfaces:**
- Consumes: Task 2.
- Produces: `SonucView` yeni alanlar `apa: String` (JSON `{ "tr_virgul": ApaTablosu, "tr_nokta": ApaTablosu, "en": ApaTablosu }`) ve `grafik: String` (JSON `GrafikDegeri[]`); sonlu değer denetimi bunlara da uygulanır. Protokol: `{ tur: 'atamaBitti'; …; apa: string; grafik: string }`. Uygulama durumu sonuçta `apa: { tr_virgul, tr_nokta, en }` ve `grafik: GrafikDegeri[]` taşır (ayrıştırılmış).
- [ ] **Step 1:** Testler: `crates/wasm` testinde (mevcut biçim) `finish` çıktısında `apa` üç anahtarlı ve `grafik` uzunluğu rapor satırı sayısına eşit; `web/src/atama-dongusu.test.ts`'de `atamaBitti` iletisinin `apa`/`grafik` alanlarının sonuca geçtiği.
- [ ] **Step 2–4:** FAIL → uygula → `cargo test --workspace --locked`, `pnpm build`, `pnpm test:unit` çıkış 0; bayt eşitliği spec'i (`cd web && timeout 900 npx playwright test bayt-esitligi.spec.ts --project=chromium --project=webkit`) yeşil.
- [ ] **Step 5:** Commit `feat: APA modelleri ve grafik değerleri atama sonucuyla arayüze`.

### Task 5: Ekranda APA tablosu ve kopyalama

**Files:** Create `web/src/ui/ApaTablosu.tsx`, `web/src/model/kopyala.ts`, `web/src/model/kopyala.test.ts`, `web/e2e/apa.spec.ts`; Modify `web/src/ekranlar/Sonuc.tsx`, `web/src/hatalar.ts`.

**Interfaces:**
- Consumes: Task 4 (`apa`).
- Produces:
  - `kopyala.ts`: `tabloHtml(t: ApaTablosu): string` (satır içi stiller: `border-collapse`, yalnız `border-top`/`border-bottom` 1px solid, italik `<i>`, numara `<b>`, Times New Roman 12pt; dışarıdan stil yok); `tabloMetni(t: ApaTablosu): string` (sekmeyle ayrılmış, satırlar `\n`, boş hücre boş, Not ve dipnotlar en altta); `kopyalaKisayolu(platform: string): '⌘C' | 'Ctrl+C'` (`/Mac|iPhone|iPad/` → ⌘C).
  - `ApaTablosu.tsx`: bölümlü düğme "Türkçe, virgül" · "Türkçe, nokta" · "English" (varsayılan ilki, seçim oturum içinde React durumunda); "Tabloyu kopyala" düğmesi; serif tablo; dar ekranda kendi içinde yatay kaydırma (`overflow-x: auto`, sayfa taşmaz).
  - Kopyalama sırası: (1) `navigator.clipboard.write([new ClipboardItem({ 'text/html': …, 'text/plain': … })])`; (2) başarısızsa ekrandaki tablo bir `Range` ile seçilir ve `document.execCommand('copy')`; (3) o da false/hata dönerse tablo seçili bırakılır ve ileti. Metinler `hatalar.ts`'te: başarı "Tablo kopyalandı.", yedek "Tablo seçildi; {kısayol} ile kopyalayın."
  - "Ayrıntılı denge raporu"nda yer: grafiğin hemen altı; kimlik `id="apa-tablosu"`.
- [ ] **Step 1: Testler:** `kopyala.test.ts`: `tabloHtml` yalnız `border-top`/`border-bottom` içerir, `border-left`/`border-right` içermez; italik parçalar `<i>`; `tabloMetni` satır ve sekme sayısı modelle uyumlu; `kopyalaKisayolu('MacIntel') === '⌘C'`, `('Win32') === 'Ctrl+C'`, `('Linux x86_64') === 'Ctrl+C'`. `apa.spec.ts`: tablo görünür, "Değişken" başlığı; "English" seçilince "Variable" ve ".73" biçimi (noktalı *p*); "Türkçe, nokta" seçilince Türkçe başlık ve noktalı sayı; Chromium'da `context.grantPermissions(['clipboard-read','clipboard-write'])` ile kopyala → `navigator.clipboard.read()` `text/html` içerir ve "Tablo kopyalandı." görünür; Review Focus 4: `page.addInitScript` ile `navigator.clipboard` silinmiş sayfada kopyala → "Tablo seçildi;" iletisi ya da `execCommand` başarısı, sayfada hata yok; 390 px'te `scrollWidth <= innerWidth`.
- [ ] **Step 2–4:** FAIL → uygula → `pnpm build && pnpm test:unit` ve `cd web && timeout 900 npx playwright test apa.spec.ts --project=chromium --project=webkit` çıkış 0.
- [ ] **Step 5:** Commit `feat(web): ekranda APA tablosu, dil seçimi ve tabloyu kopyala`.

### Task 6: Denge grafiğinin yeni düzeni

**Files:** Modify `web/src/ui/LoveGrafigi.tsx`, `web/src/model/sonuc.ts`, `web/src/model/sonuc.test.ts`, `web/src/hatalar.ts`, `web/src/ekranlar/Sonuc.tsx`, `web/e2e/sonuc.spec.ts`.

**Interfaces:**
- Consumes: Task 4 (`grafik`), mevcut `bilgiDurumlari`, `hukum`, `loveSatirlari`.
- Produces: `grafikBasligi(durumlar: BilgiDurumu[], ayrinti: FarkAyrintisi[]): string` — `durumlar` yalnız `hukum`'un kullandığı listeden; `FarkAyrintisi = { degisken: string; secenekler: string[]; gosterge: boolean }` (|SMD| ≥ 0,1 olan seçenek ve gösterge satırları). Metinler spec §6.1 birebir: "Bütün bilgilerde iki grup birbirine çok yakın."; "{A} dışında bütün bilgilerde iki grup birbirine çok yakın."; "{A} ve {B} dışında bütün bilgilerde iki grup birbirine çok yakın."; "{k} bilgide gruplar arasında küçük fark var; ayrıntı aşağıda."; ölçütsüz/hepsi sabit: "Dengelenecek bilgi olmadığı için grafikte karşılaştırma yok." Öğe yazımı: sayısal "Yaş"; gösterge "Yaş (eksik)"; kategorik bir seçenek "Eğitim (Lisans)", iki "Eğitim (Lisans, Doktora)", üç+ "Eğitim (3 seçenek)".
- Çizim: spec §6.2–6.4; yönerge metni birebir; şerit etiketi "ihmal edilebilir fark (±0,1)"; eksen adı "Standartlaştırılmış ortalama farkı"; aynalı çizim: konum `yuzde(-smd, r)` (pozitif SMD solda), eksen etiketleri ve uç etiket yedeği işaretsiz (`eksenEtiketMetni` mutlak değer yazar); yön yazısı "{deney} grubunda daha fazla" (sol) ve "{kontrol} grubunda daha fazla" (sağ), ok yok; değer sütunları Fark, deney, kontrol (başlıklar etiketler, ok yok), Fark SMD'nin işaretli değeri, değerler `grafik` dizisinden; ▲ ve uyarı rengi korunur; 900 px altında kontrol/deney sütunları gizli; grafik kapsayıcısı `aria-describedby` → başlık cümlesinin `id`'si; her satırda ekran okuyucu için görünmez metin "{ad}: fark {fark}, {kontrol} {değer}, {deney} {değer}"; altında `#apa-tablosu`'na bağlantı "Aynı bilgiler aşağıdaki tabloda".
- [ ] **Step 1: Testler:** `sonuc.test.ts`: `grafikBasligi` için yukarıdaki beş metnin her biri; kategorik iki/üç seçenek yazımı; her senaryoda `hukum(...).tur === 'iyi'` ⇔ başlık "Bütün bilgilerde…" (kart ile başlığın aynı bilgi kümesine dayandığı: aynı fixture'lar üzerinde döngü). `sonuc.spec.ts`: başlık cümlesi görünür ve grafik `aria-describedby` ile ona bağlı; yön yazıları kullanıcının etiketleriyle (sol deney, sağ kontrol) ve `←`/`→` içermez; eksen etiketlerinde "−" yok; sütun başlık sırası [Fark, deney etiketi, kontrol etiketi]; pozitif SMD'li bir satırın noktasının x'i sıfır çizgisinin solunda, negatif SMD'li bir satırınki sağında (bounding box ile; proje sahibinin testi); Lisans benzeri bir satırda ▲ ve fark metni `grafik` değeriyle aynı; satır başına gri çubuk yok (şerit tek öğe); 390 px'te yatay kaydırma yok.
- [ ] **Step 2–4:** FAIL → uygula → `pnpm build && pnpm test:unit` ve `cd web && timeout 900 npx playwright test sonuc.spec.ts uyarilar.spec.ts --project=chromium --project=webkit` çıkış 0.
- [ ] **Step 5:** Commit `feat(web): açıklayıcı denge grafiği (başlık cümlesi, şerit, yön, değerler)`.

### Task 7: Kapsam, kontrast, belgeler

**Files:** Modify `web/e2e/kontrast.spec.ts`, `web/e2e/sayilar.json`, `docs/kilavuz.md`, `docs/faz2-kapi.md`.

- [ ] **Step 1:** `kontrast.spec.ts`'e "Sonuç: ayrıntılı rapor açık, APA tablosu" durumu (üç kipte); durum sayısı denetimi yeni sayıya göre; yeni axe "incomplete" düğümleri raporda listelenir.
- [ ] **Step 2:** Tam takım: `set -o pipefail; E2E_PROJECTS="chromium webkit" timeout 2700 pnpm ci:yerel; echo "exit=$?"` → 0. Motor başına geçen test sayısını `sayilar.json` tabanına yaz.
- [ ] **Step 3:** `docs/kilavuz.md`'ye iki kısa bölüm: "APA tablosu" (sayfalar, dil seçimi, kopyalama, *p* yazımı ve Not satırı) ve "Denge grafiğini okumak" (başlık cümlesi, şerit, yön, değerler). `docs/faz2-kapi.md` elle denetim listesine (Safari, Chrome, Edge) "**Tabloyu kopyala, Word'e yapıştır; biçim korunuyor mu?**" satırı ("bekliyor").
- [ ] **Step 3b:** CI'da Firefox da koştuğundan yerel taban Chromium/WebKit sayısıdır; Firefox sayısı aynı olmalı (`--denetle` CI'da denetler).
- [ ] **Step 4:** Commit `test, docs: APA tablosu kontrastı, test tabanı, kılavuz ve elle denetim maddesi`.

### Task 7b: Dosya adımında örnek tablo ve örnek dosya (proje sahibi, 14 Aralık 2026)

**Files:** Modify `crates/testdata-gen/src/` (yeni üreteç), `testdata/` (üretilen `equiset-ornek.xlsx` ve üretilen README), `web/src/ekranlar/Dosya.tsx`, `web/src/hatalar.ts`, `web/vite.config.ts` (gerekirse satır içi gömme), `web/e2e/dosya.spec.ts`, `docs/faz2-kapi.md` (elle denetim maddesi).

**Interfaces:**
- testdata-gen: `pub fn ornek_dosya() -> Vec<u8>` — sabit tohumdan belirlenimci, 55 satırlık uydurma veri (gerçek veri yok); sütunlar Kimlik (K001…), Yaş (sayısal, 3 boş hücre), Cinsiyet (Kadın/Erkek), Öğrenim (Lise/Lisans/Yüksek lisans/Doktora, 2 boş hücre), İl (5 il); ilk satır başlık. `testdata/equiset-ornek.xlsx` olarak yazılır ve üretilen README'de anlatılır; CI'ın yeniden üretim denetimi kapsar.
- Arayüz: Dosya ekranında, yükleme alanının altında, **yalnızca dosya seçilmeden önce** görünen kart: başlık "Dosyanız şöyle görünmeli"; 5 sütun × 3 satır örnek (Kimlik, Yaş, Cinsiyet, Öğrenim, İl) ve altında "…" satırı; üç kural "İlk satırda başlıklar", "Her satırda bir kişi", "Her sütunda bir bilgi"; "Örnek dosyayı indir" bağlantısı. Dosya HTML'e gömülüdür (ağ yok), indirme adı `equiset-ornek.xlsx`. Örnek tablodaki üç satır, örnek dosyanın ilk üç satırıyla aynıdır.
- [ ] Step 1: Testler: testdata-gen birim testi (55 veri satırı, beş başlık, boş hücre sayıları, iki çalıştırmada aynı bayt); `dosya.spec.ts`: kart dosya seçilmeden görünür, dosya yüklenince kaybolur; "Örnek dosyayı indir" ile inen dosyanın SHA-256'sı `testdata/equiset-ornek.xlsx` ile aynı; inen dosya yüklendiğinde akış (önerilen ayarlarla) Sonuç'a kadar hatasız tamamlanır.
- [ ] Step 2–4: FAIL → uygula → `cargo test --workspace --locked`, `cargo run -q --locked -p equiset-testdata-gen` sonrası `git status --porcelain testdata/` boş (commit'ten sonra), `pnpm build` (boyut bütçesi içinde), `pnpm test:unit`, `cd web && timeout 900 npx playwright test dosya.spec.ts --project=chromium --project=webkit` çıkış 0; test tabanı güncellenir.
- [ ] Step 5: `docs/faz2-kapi.md` elle denetim listesine "**Örnek dosya üç tarayıcıda `file://` altında iniyor mu?**" (bekliyor). Commit `feat: Dosya adımında örnek tablo ve gömülü örnek dosya`.
- v0.4.0 notu: bu metinler ve `equiset-sample.xlsx` İngilizce desteğe dahildir (`docs/v040-istekler.md`).

### Task 8: Sürüm 0.3.0

**Files:** Modify `crates/core/Cargo.toml`, `crates/wasm/Cargo.toml`, `crates/testdata-gen/Cargo.toml`, `web/package.json`, `crates/core/src/lib.rs` (`surum_cargo_ile_ayni`), `Cargo.lock`, `testdata/altin/1c-*.json`.

- [ ] **Step 1:** Sürümleri düzenleme aracıyla 0.3.0 yap; `timeout 300 cargo update -w --offline`.
- [ ] **Step 2 (KAPI):** altın yenile; `git diff -U0 testdata/altin` yalnız `"s:0.2.0"` → `"s:0.3.0"` (Parametreler `arac_surumu`) ve `xlsx_sha256` satırlarını içermeli; APA sayfalarında sürüm geçmez. Başka fark varsa dur ve bildir.
- [ ] **Step 3:** Commit (yenileme `ci:yerel`'in testdata denetiminden önce commit edilmeli): `chore: sürüm 0.3.0; altın dosyalarda arac_surumu bilinçli yenilendi` (gövde: beş dosya, yalnız iki satır türü).
- [ ] **Step 4:** `set -o pipefail; E2E_PROJECTS="chromium webkit" timeout 2700 pnpm ci:yerel; echo "exit=$?"` → 0 ve "equiset-v0.3.0.html".
