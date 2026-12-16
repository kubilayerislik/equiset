# Kullanım kılavuzu (v0.3.0) uygulama planı

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Yayımlanan `equiset-v0.3.0.html` için ekran görüntülü Türkçe kullanım kılavuzu (`docs/kullanim-kilavuzu.md`), betikle üretilen görseller, aynı kaynaktan PDF ve kılavuzdaki etiketleri yayımlanan sürümün ekran metinlerine karşı denetleyen birim testi.

**Architecture:** `web/kilavuz/` altında üç parça: (1) Playwright "testi" olarak yazılmış görsel üreticisi; yayımlanan HTML'i SHA denetimiyle açar, ekranları yürütür, bölge görüntüleri ve her ekranın görünür metnini (`metinler.json`) yazar; (2) `marked` ile Markdown → HTML → Chromium `page.pdf()`; (3) saf denetim işlevleri ve birim testleri. Normal e2e takımı ve CI'daki e2e işi bunlara dokunmaz; yalnızca birim testleri (`pnpm test:unit`) CI'da koşar.

**Tech Stack:** TypeScript (Node 26, tür ayıklama ile doğrudan `.ts`), `@playwright/test` 1.65.2 (yalnız Chromium), `marked` (yeni, `web/` geliştirme bağımlılığı, tam sürüm), `node:test`, `node:zlib`.

**Spec:** `docs/superpowers/specs/2026-12-16-kullanim-kilavuzu-design.md` (§10 madde 1–13 bağlayıcıdır; §7.3'ün ilk taslağı ve §10 madde 4 geçersizdir, yerini madde 13 almıştır).

## Global Constraints

- Hiçbir ağ isteği yok: görsel üreticisi mevcut fikstürü (`web/e2e/yardimci.ts` `test`) kullanır; PDF üreticisi `file:` dışındaki her isteği reddeder ve sayarsa durur. Betikler dosya indirmez.
- Yayımlanan HTML yolu `EQUISET_HTML` ortam değişkeninden gelir (göreli ise depo köküne göre; varsayılan `web/dist-kilavuz/equiset-v0.3.0.html`); SHA-256'sı birebir `afcc95d3fa6dd3478e8805066734c069e212c6c29dfbf772e79502b4bc68dc69` olmalı, değilse üretici iki özeti de yazarak durur.
- Veri: yalnızca `testdata/equiset-ornek.xlsx` ve ondan bellekte türetilen beş varyant (depoya xlsx eklenmez). Gerçek katılımcı verisi yok.
- Görseller: Chromium, `viewport 1280×800`, `deviceScaleFactor: 2`, açık tema, `reducedMotion: 'reduce'`, `locale: 'tr-TR'`, `timezoneId: 'Europe/Istanbul'`, `page.clock.setFixedTime(new Date(2026, 11, 16, 12, 0, 0))`, Başlangıç sayısı `20261216`. Bölge görüntüsü (`locator.screenshot`), tüm sayfa değil.
- Bütçe: görsel başına 300 KB, toplam 5 MB; aşım **uyarıdır** (çıkış kodu 0), konsola `BÜTÇE AŞIMI` satırıyla yazılır. Önce bölge daraltılır, yetmezse o görsel için ölçek 1,5.
- Varyant görsellerinin altındaki not birebir: `Örnek dosyanın bu durumu göstermek için değiştirilmiş bir kopyası.`
- İşaretleme: `[[…]]` ekrandaki etiket, `{{…}}` ekrandaki ileti alıntısı. İkisi de yalnızca `docs/kullanim-kilavuzu/gorseller/metinler.json`'a karşı denetlenir; kaynak kod taranmaz.
- `metinler.json` biçimi: `{ "surum": "0.3.0", "html_sha256": "<64 hex>", "ekranlar": [{ "ad": string, "metin": string }] }`.
- Kılavuzun ilk satırı birebir: `<!-- kilavuz: surum=0.3.0 html_sha256=afcc95d3fa6dd3478e8805066734c069e212c6c29dfbf772e79502b4bc68dc69 -->`.
- Arayüz metinleri ve uygulama kodu (`web/src`) değişmez; aracın HTML'i ve `check-dist` aynı kalır. Altın dosyalara dokunulmaz.
- Kılavuz dili: Türkçe, "siz", kısa cümleler; ekran okuyucu etiketi ("{başlık} dengelensin") kılavuzda geçmez; anahtar görünüşü ve yeriyle anlatılır ("satırın sağındaki anahtar, açıkken mavi").
- Süreç: `set -o pipefail`, çıkış kodları açıkça yazdırılır; bekleme döngüleri zaman aşımlı ve hata satırlarını (`exited with code`, `ELIFECYCLE`, `Error`) yakalar; dosyalar düzenleme aracıyla (sed/Python ile değil); yerelde Firefox koşturulmaz; alt ajan başlatılmaz.

## Review Focus

1. Kılavuzdaki bir etiket, `metinler.json`'da yalnızca satır sonu ya da çoklu boşlukla farklı geçiyor → eşleşmeli (her iki taraf boşluk birleştirilerek karşılaştırılır). Test: Görev 1, `normalize ile satır sonu farkı eşleşir`.
2. Bir varyant görseli kılavuzda notsuz kullanılıyor ya da not bir harf farklı → test kırılmalı. Test: Görev 5, `varyant görsellerinin altında birebir not var`.
3. Kılavuzdaki bir görsel diskte yok, alt metni boş, ya da diskteki bir görsel kılavuzda hiç kullanılmıyor → test kırılmalı. Test: Görev 5, `görseller var, alt metinli ve artık görsel yok`.
4. `EQUISET_HTML` yanlış sürümü (ör. yerel derleme) gösteriyor → üretici görüntü almadan, iki özeti yazarak durmalı. Test: Görev 3, `yanlış SHA iki özeti de içeren hatayla durur`.
5. Kılavuz ekran okuyucu etiketini anlatıyor (`… dengelensin` biçimi, başlık dışında) → test kırılmalı. Test: Görev 5, `ekran okuyucu etiketi kılavuzda geçmez`.

---

### Task 1: İskelet ve saf denetim işlevleri

**Files:**
- Create: `web/kilavuz/denetim.ts`
- Test: `web/kilavuz/denetim.test.ts`
- Modify: `web/package.json` (`test:unit` glob'una `'kilavuz/**/*.test.ts'`), `web/tsconfig.json` (`include`'a `"kilavuz"`, `"playwright.kilavuz.config.ts"`), `.gitignore` (`web/dist-kilavuz/`)

**Interfaces:**
- Produces:
  - `type Isaret = { tur: 'etiket' | 'alinti'; metin: string }`
  - `isaretleriCikar(md: string): Isaret[]` — `[[x]]` → etiket, `{{x}}` → alıntı; kod blokları (```` ``` ````) ve satır içi kod (`` `…` ``) içindekiler sayılmaz; boş işaret (`[[]]`) hata fırlatır.
  - `bosluklariBirlestir(s: string): string` — `\s+` → tek boşluk, baş/son kırpılır.
  - `eksikIsaretler(isaretler: Isaret[], ekranlar: { ad: string; metin: string }[]): Isaret[]`
  - `type KilavuzBasligi = { surum: string; htmlSha256: string }`; `kilavuzBasligiOku(md: string): KilavuzBasligi` — yalnız ilk satırdaki `<!-- kilavuz: surum=… html_sha256=… -->`; yoksa ya da SHA 64 küçük hex değilse hata.
  - `type Metinler = { surum: string; html_sha256: string; ekranlar: { ad: string; metin: string }[] }`

- [ ] **Step 1: Testleri yaz** (`node:test`, `node:assert/strict`)
  - `isaretleriCikar iki türü sırayla döner`: `'[[Devam]] ve {{Bu 12 bin 500 mü?}}'` → `[{tur:'etiket',metin:'Devam'},{tur:'alinti',metin:'Bu 12 bin 500 mü?'}]`
  - `kod içindeki işaretler sayılmaz`: ``'`[[x]]` ve\n```\n{{y}}\n```\n[[z]]'`` → yalnız `z`
  - `boş işaret hata verir`: `assert.throws(() => isaretleriCikar('[[]]'))`
  - `normalize ile satır sonu farkı eşleşir`: `eksikIsaretler([{tur:'etiket',metin:'Excel\'i  indir'}], [{ad:'sonuc',metin:'… Excel\'i\nindir …'}])` → `[]`
  - `bulunmayan işaret döner`: ekranlarda yoksa o işaret listede.
  - `başlık okunur`: `'<!-- kilavuz: surum=0.3.0 html_sha256=' + 'a'.repeat(64) + ' -->\n# X'` → `{surum:'0.3.0', htmlSha256:'a'.repeat(64)}`
  - `başlık ilk satırda değilse hata`, `kısa SHA hata`.
- [ ] **Step 2:** `pnpm test:unit` → yeni testler FAIL (modül yok).
- [ ] **Step 3:** `web/kilavuz/denetim.ts`'i yaz; `package.json`, `tsconfig.json`, `.gitignore` değişiklikleri.
- [ ] **Step 4:** `pnpm test:unit` PASS; `pnpm --filter @equiset/web exec tsc --noEmit` çıkış 0.
- [ ] **Step 5:** Commit: `feat(kilavuz): etiket ve alıntı denetimi işlevleri`.

### Task 2: Örnek dosya okuyucu ve beş varyant

**Files:**
- Create: `web/kilavuz/xlsx-oku.ts`, `web/kilavuz/varyantlar.ts`
- Test: `web/kilavuz/xlsx-oku.test.ts`, `web/kilavuz/varyantlar.test.ts`

**Interfaces:**
- Consumes: `xlsxDosyasi(ad, satirlar)` ve `type Hucre` (`web/e2e/xlsx-uret.ts`).
- Produces:
  - `ilkSayfayiOku(xlsx: Buffer): Hucre[][]` — zip merkez dizini + `inflateRaw`; `xl/sharedStrings.xml`, ilk sayfa; `t="s"`, `t="inlineStr"`, `t="str"`, sayılar; boş hücre `null`; başlık satırı dahil.
  - `ORNEK_YOLU: string` (`testdata/equiset-ornek.xlsx`, mutlak).
  - Beş varyant, her biri `{ name: string; mimeType: string; buffer: Buffer }` döner (Playwright `setInputFiles` biçimi). **Bütün değişiklikler yalnız `varyantlar.ts`'te, her biri yorumlu, sabit değerlerle:**
    - `ondalikVaryanti()` — `equiset-ornek-ondalik.xlsx`: sona `Gelir` sütunu; satır `i` (0'dan) için metin `` `${12 + (i % 9)}.${String((i * 125) % 1000).padStart(3, '0')}` `` (hep 3 basamaklı tek ayırıcı → belirsiz).
    - `turVaryanti()` — `equiset-ornek-tur.xlsx`: sona `Ön test` sütunu; satır `i` (0'dan) için **sayı** (metin değil) `i % 9` (0–8 arası puan, bir miktar; 9 farklı değer 10'un altında kaldığı için program "9 seçenek" önerir, kullanıcı türü "Sayı"ya çevirir — proje sahibi, 16 Aralık 2026).
    - `digerVaryanti()` — `equiset-ornek-diger.xlsx`: `İl` sütununda veri satırı 1'i `Kars`, satır 2'yi `Artvin` yap (her biri tek kişi, %5 altı).
    - `sabitVaryanti()` — `equiset-ornek-sabit.xlsx`: sona `Şube` sütunu, her satırda `Merkez`.
    - `kimlikVaryanti()` — `equiset-ornek-kimlik.xlsx`: başa `Öğrenci No` sütunu (`1001 + i`), `Kimlik` sütunu kalır (şablonla kimlik çakışması sorusu için).

- [ ] **Step 1: Testleri yaz**
  - `örnek dosya okunur`: `ilkSayfayiOku(readFileSync(ORNEK_YOLU))`; `[0]` = `testdata/equiset-ornek-satirlar.json` `basliklar`; satır 1–3 hücreleri JSON `satirlar` ile (`String(hucre)` karşılaştırması) aynı; veri satırı sayısı 50–60 arası; en az bir `null` hücre var.
  - `varyantlar belirlenimci`: her varyant için iki çağrının `buffer`'ı `deepEqual`.
  - `varyantlar yalnız tanımlı değişikliği yapar`: her varyant `ilkSayfayiOku` ile geri okunur; örnekten farkı yalnız yukarıdaki sütun/hücreler (ör. `sabitVaryanti` için son sütun hep `Merkez`, ilk beş sütun örnekle aynı; `digerVaryanti` için yalnız iki `İl` hücresi farklı).
- [ ] **Step 2:** `pnpm test:unit` → FAIL.
- [ ] **Step 3:** İki modülü yaz.
- [ ] **Step 4:** `pnpm test:unit` PASS; `tsc --noEmit` 0.
- [ ] **Step 5:** Commit: `feat(kilavuz): örnek dosya okuyucu ve beş belirlenimci varyant`.

### Task 3: Görsel üreticisi ve `metinler.json`

**Önkoşul (denetleyici yapar, görevden önce):** yayımlanan dosya `web/dist-kilavuz/equiset-v0.3.0.html` konumundadır (Release'ten indirilmiş, SHA doğrulanmış).

**Files:**
- Create: `web/playwright.kilavuz.config.ts`, `web/kilavuz/html.ts`, `web/kilavuz/isaret.ts`, `web/kilavuz/gorseller.gorsel.ts`
- Test: `web/kilavuz/html.test.ts`
- Modify: kök `package.json` (`"kilavuz:gorseller": "pnpm --filter @equiset/web exec playwright test -c playwright.kilavuz.config.ts"`)
- Üretilen (commit edilir): `docs/kullanim-kilavuzu/gorseller/*.png`, `docs/kullanim-kilavuzu/gorseller/metinler.json`

**Interfaces:**
- Consumes: Görev 1 `Metinler`; Görev 2 `ORNEK_YOLU` ve beş varyant; `test`, `expect` (`web/e2e/yardimci.ts`).
- Produces:
  - `YAYIMLANAN_SHA256 = 'afcc95d3fa6dd3478e8805066734c069e212c6c29dfbf772e79502b4bc68dc69'`, `KILAVUZ_SURUMU = '0.3.0'` (`html.ts`)
  - `kilavuzHtml(ortam?: string): { url: string; sha256: string }` — yolu çözer, okur, SHA'yı denetler; uyuşmazsa `Error` iletisi beklenen ve bulunan özeti içerir; dosya yoksa yolu içeren hata.
  - `isaretKoy(page: Page, isaretler: { secici: string; numara: number }[]): Promise<void>` ve `isaretleriKaldir(page: Page): Promise<void>` — `document.createElement` + `element.style` ile mutlak konumlu daireler (zemin `--accent` değişkeninin hesaplanmış değeri, beyaz rakam, 24 px çap, `pointer-events: none`), `data-kilavuz-isaret` özniteliği; satır içi `<style>` bloğu yok.
  - Görsel adları (dosya adları, `.png`): `dosya-ornek-karti`, `dosya-ekrani`, `dosya-yuklendi`, `bilgiler-liste`, `bilgiler-esit-dagit`, `varyant-tur-once`, `varyant-tur-sonra`, `varyant-ondalik`, `varyant-diger`, `varyant-sabit`, `sablon-bandi`, `varyant-kimlik`, `gruplar-ekrani`, `gruplar-gelismis`, `sonuc-karti`, `sonuc-grafik`, `sonuc-apa`, `sonuc-teknik-ozet`. (`varyant-` öneki kılavuzdaki zorunlu notu tetikler.)

- [ ] **Step 1: `html.test.ts`**
  - `doğru SHA kabul edilir`: geçici dosya içeriği `x`, beklenen SHA parametreyle verilebilir olsun: imza `kilavuzHtml(ortam?: string, beklenen = YAYIMLANAN_SHA256)`; dönen `url` `file://` ile başlar.
  - `yanlış SHA iki özeti de içeren hatayla durur`: ileti hem beklenen hem bulunan 64 hex'i içerir.
  - `dosya yoksa yol iletide`.
  - `göreli yol depo köküne göre çözülür`.
- [ ] **Step 2:** FAIL → **Step 3:** `html.ts`, `isaret.ts`, yapılandırma (`testDir: './kilavuz'`, `testMatch: '**/*.gorsel.ts'`, `outputDir: './test-results/kilavuz'`, yalnız `chromium` projesi, `workers: 1`, `globalSetup` yok, Global Constraints'teki `use` değerleri, `acceptDownloads: true`) → **Step 4:** `pnpm test:unit` PASS.
- [ ] **Step 5: `gorseller.gorsel.ts`'i yaz.** Tek bir `test` içinde, sırayla: Dosya (örnek kart; örnek dosya yüklenmiş kart) → Bilgiler (liste; "Her seçeneği gruplara birebir eşit dağıt" — örnek dosyada `Cinsiyet` satırında işaretlenmiş hâli) → Gruplar (ana ekran; `Gelişmiş` açık, `0,01` seçili, Başlangıç sayısı `20261216`) → oluştur → Sonuç (kart ve bilgi durumları; "Ayrıntılı denge raporu" açık: grafik, APA tablosu, Teknik özet) → `Excel'i indir` ile sonuç dosyasını `test-results/kilavuz` altına kaydet → yeni sayfada şablon olarak bu sonuç dosyası + örnek dosya (`sablon-bandi`) → yeni sayfada şablon + `kimlikVaryanti()` (`kimlik-sorusu` görünür; `varyant-kimlik`) → yeni sayfalarda `turVaryanti()` (Bilgiler'de `Sınıf` satırı türü `Sayı` gösterirken `varyant-tur-once`; o satırda "türü değiştir" tıklanınca `4 seçenek` görünür, `varyant-tur-sonra`), `ondalikVaryanti()` (`ayirici-sorusu`), `digerVaryanti()` (`diger-onerisi`), `sabitVaryanti()` (`sabit-aciklama`). Her görüntüden önce ilgili `data-testid` için `expect(...).toBeVisible()`; görüntü öncesi `isaretKoy`, sonrası `isaretleriKaldir`. Her ziyaret edilen ekran durumu için `metinler.json`'a `{ ad, metin }`: `document.body.innerText`, kapalı `<details>` geçici olarak açılarak (sonra eski hâline döner). Sonda `metinler.json` (`surum`, `html_sha256` = `kilavuzHtml().sha256`, `ekranlar`), her PNG'nin boyutu ve toplam konsola; Global Constraints'teki bütçe uyarısı. Oluşturuluyor ekranı görüntülenmez (kısa sürdüğü için belirlenimci yakalanamaz; kılavuz onu metinle anlatır).
- [ ] **Step 6:** Önkoşul'daki dosyayla: `set -o pipefail; timeout 600 pnpm kilavuz:gorseller 2>&1 | tail -40; echo "exit=$?"` → çıkış 0, 18 PNG ve `metinler.json` yazıldı, ağ/CSP/sayfa hatası yok.
- [ ] **Step 7: Belirlenimcilik:** komutu ikinci kez çalıştır; `git status --porcelain docs/kullanim-kilavuzu/gorseller` boş (aynı makinede birebir aynı). Değilse nedeni bul ve düzelt (ör. imleç, odak halkası, animasyon).
- [ ] **Step 8:** PNG'leri gözle aç (Read aracı); işaret numaralarını görsel başına not et (Görev 5 bu notu kullanır, raporda listele).
- [ ] **Step 9:** Commit: `feat(kilavuz): görsel üreticisi; v0.3.0 görselleri ve metinler.json`.

### Task 4: PDF üreticisi

**Files:**
- Create: `web/kilavuz/md.ts`, `web/kilavuz/pdf.ts`
- Test: `web/kilavuz/md.test.ts`
- Modify: `web/package.json` (`marked` geliştirme bağımlılığı, tam sürüm, `pnpm add -D -E marked@<sürüm>`; seçilen sürümün yayın tarihi `pnpm view marked time` ile en az 14 gün önce), `pnpm-lock.yaml`, kök `package.json` (`"kilavuz:pdf": "pnpm --filter @equiset/web exec node kilavuz/pdf.ts"`)

**Interfaces:**
- Consumes: Görev 1 `kilavuzBasligiOku`.
- Produces:
  - `mdHtml(md: string, docsDizini: string): { govde: string; icindekiler: { duzey: 2 | 3; metin: string; kimlik: string }[] }` — `marked` satır içi uzantılarıyla `[[x]]` → `<strong class="etiket">x</strong>`, `{{x}}` → `<q class="alinti"><em>x</em></q>`; başlıklara kimlik (Türkçe harfler ASCII'ye: ç→c ğ→g ı→i İ→i ö→o ş→s ü→u, sonra `[^a-z0-9]+` → `-`); göreli görsel yolları `docsDizini`'ne göre `file://` mutlak yola; ilk satırdaki başlık yorumu çıktıya girmez.
  - `pdf.ts`: kılavuzu okur, `mdHtml` + yazdırma CSS'i (A4, 18 mm kenar, sistem yazı tipi 11 pt, görseller `max-width:100%`, başlıklar `break-after: avoid`, görseller `break-inside: avoid`) + başta içindekiler; `web/dist-kilavuz/kilavuz.html`'e yazar; `chromium.launch()` ile açar, `page.route('**/*')` `file:` dışını reddedip sayar; `page.pdf({ format: 'A4', printBackground: true })` → `web/dist-kilavuz/equiset-kullanim-kilavuzu-v<surum>.pdf` (`surum` kılavuz başlığından); reddedilen istek varsa çıkış 1; SHA-256'yı yazdırır.

- [ ] **Step 1: `md.test.ts`**
  - `etiket kalın, alıntı tırnaklı italik`: `mdHtml('[[Devam]] {{Bu ne?}}', '/d').govde` `<strong class="etiket">Devam</strong>` ve `<q class="alinti"><em>Bu ne?</em></q>` içerir; `[[` ve `{{` içermez.
  - `başlık kimliği Türkçe harfleri sadeleştirir`: `'## Adım 2 · Bilgiler'` → kimlik `adim-2-bilgiler`, `icindekiler[0]` = `{duzey:2, metin:'Adım 2 · Bilgiler', kimlik:'adim-2-bilgiler'}`.
  - `görsel yolu file:// olur`: `'![a](kullanim-kilavuzu/gorseller/x.png)'`, `'/d'` → `src="file:///d/kullanim-kilavuzu/gorseller/x.png"`.
  - `başlık yorumu çıktıya girmez`.
- [ ] **Step 2:** FAIL → **Step 3:** bağımlılık + iki modül → **Step 4:** `pnpm test:unit` PASS, `tsc --noEmit` 0.
- [ ] **Step 5:** Geçici bir deneme: `docs/kullanim-kilavuzu.md` henüz yoksa `pdf.ts`'in anlamlı hatayla (`kılavuz bulunamadı: <yol>`) çıkış 1 verdiğini doğrula; `pnpm build` ve `node scripts/check-dist.mjs` önceki gibi geçer (HTML değişmedi).
- [ ] **Step 6:** Commit: `feat(kilavuz): Markdown'dan ağsız PDF üretimi (marked)`.

### Task 5: Kılavuz metni, gerçek dosya testleri ve belgeler

**Files:**
- Create: `docs/kullanim-kilavuzu.md`, `docs/surum-yayimlama.md`
- Test: `web/kilavuz/kilavuz.test.ts`
- Modify: `README.md` (iki kılavuza bağlantı), `docs/v031-istekler.md` (§4'e 4.2 "türü değiştir" ve 4.3 "Her seçeneği gruplara birebir eşit dağıt" için ekran içi kısa açıklama önerileri; 4.1'e dokunulmaz)

**Interfaces:**
- Consumes: Görev 1 işlevleri; Görev 3 `metinler.json`, görsel adları ve işaret numaraları; Görev 4 `pnpm kilavuz:pdf`.

- [ ] **Step 1: `kilavuz.test.ts`** (gerçek dosyalar)
  - `kılavuzdaki her işaret metinler.json'da var`: `eksikIsaretler(...)` = `[]` (ileti, eksikleri listeler).
  - `SHA ve sürüm kılavuzla aynı`: `kilavuzBasligiOku(md)` = `{ surum: metinler.surum, htmlSha256: metinler.html_sha256 }` ve `htmlSha256 === 'afcc95d3fa6dd3478e8805066734c069e212c6c29dfbf772e79502b4bc68dc69'`.
  - `görseller var, alt metinli ve artık görsel yok`: her `![alt](yol)` için dosya var ve `alt.trim().length >= 10`; `gorseller/*.png` kümesi = kılavuzda geçenler kümesi.
  - `varyant görsellerinin altında birebir not var`: `varyant-*.png` ve `sablon-bandi.png` (o da `Ön test` sütunlu değiştirilmiş kopyayla alınır) görsellerinden sonraki ilk boş olmayan satır `*Örnek dosyanın bu durumu göstermek için değiştirilmiş bir kopyası.*`.
  - `türü değiştir iki yönüyle anlatılır`: "türü değiştir" bölümü hem `Ön test` örneğini (az farklı değerli puan sütunu seçenek sanılır → türü Sayı yapılır, ortalaması dengelenir) hem `okul kodu` örneğini (10'dan fazla farklı sayı içeren ad sütunu Sayı sanılır → seçeneğe çevrilir) içerir. Metin proje sahibinin verdiği cümleleri kullanır: "Kısa bir ön testin 0–8 arası puanları az sayıda farklı değer olduğu için program bu sütunu seçenek sanabilir. Puan bir miktardır; türünü Sayı yapın. Böylece gruplar arasında ortalaması dengelenir." ve aynen: "Tersi de olabilir: okul kodu gibi 10'dan fazla farklı sayı içeren bir sütunu program Sayı sanar. Bu sayılar bir miktar değil, ad olduğu için türünü seçeneğe çevirin." Kuralın kesin hâli (kişi sayısının yarısı koşulu, başında sıfır olan değerler) kılavuzda verilmez; gerekirse `docs/kilavuz.md`'ye bağlantı.
  - `ekran okuyucu etiketi kılavuzda geçmez`: `"Hangi bilgiler dengelensin?"` çıkarıldıktan sonra metinde `/dengelensin/` yok.
- [ ] **Step 2:** FAIL (kılavuz yok).
- [ ] **Step 3: Kılavuzu yaz** — spec §6 iskeleti (1–10), §6 "Anahtar" ve "Kapalı bir bilginin davranışı", üç kafa karışıklığı ayrı alt başlıklarda ve örnek dosyanın sütunlarıyla (`Yaş`, `Cinsiyet`, `Öğrenim`, `İl`): "Her seçeneği gruplara birebir eşit dağıt" etiketi aynen anılır, davranış "grup büyüklükleriyle orantılı; yuvarlama nedeniyle en fazla bir kişilik fark" olarak anlatılır. "türü değiştir" `Ön test` varyantıyla (`varyant-tur-once`, `varyant-tur-sonra`) ve yukarıdaki test cümlesiyle anlatılır. Diğer dört varyant durumu metinde, iletileri `{{…}}` ile birebir alıntılanarak. Görsellerde işaretlenen öğeler metinde ① ② ③ ile, Görev 3'ün numaralarıyla. Oluşturuluyor görselsiz anlatılır. Excel'in beş sayfası (Atama, Denge raporu, Parametreler, APA Tablo, APA Table) ve sonuç dosyasının kişisel veri içerdiği, nasıl saklanacağı. Yöntem ayrıntısı yerine `docs/kilavuz.md` bölüm bağlantıları. İlk satır Global Constraints'teki yorum; ikinci satırda okura görünen "Bu kılavuz Equiset v0.3.0 (`equiset-v0.3.0.html`) içindir."
- [ ] **Step 4:** Her davranış iddiası için kaynak satırı: rapor dosyasına `| İddia | dosya:satır |` tablosu (`main` = `2c79358` satırlarıyla; hesap davranışı için çekirdeğe kadar). Kılavuza girmez.
- [ ] **Step 5:** `docs/surum-yayimlama.md`: v0.2.0/v0.3.0'da izlenen sıra (CI yeşil → yapıtla elle denetim → birleştirme commit'i → açıklamalı etiket → etiketin R doğrulaması ve CI'ı → etiket yapıtının SHA'sı denetlenen dosyayla aynı → taslak Release → yayımlama → yayımlanan dosyanın yeniden indirilip SHA'sının denetlenmesi → birleşen dalın silinmesi) ve birebir şu madde: "Kullanım kılavuzu yeni sürümün dosyasından yeniden üretildi; metinler.json'daki SHA, Release'teki SHA ile aynı."
- [ ] **Step 6:** README bağlantıları; `docs/v031-istekler.md` 4.2 ve 4.3.
- [ ] **Step 7:** `pnpm test:unit` PASS; `set -o pipefail; timeout 300 pnpm kilavuz:pdf 2>&1 | tail -5; echo "exit=$?"` → çıkış 0, PDF yolu ve SHA-256 yazıldı; PDF'in sayfalarını Read aracıyla gözden geçir (görseller, içindekiler, işaretlemeler çözülmüş).
- [ ] **Step 8:** Commit: `docs: v0.3.0 kullanım kılavuzu, sürüm yayımlama listesi`.

## Görevlerden sonra (denetleyici)

1. Okunabilirlik denetimi (spec §8, §10 madde 9): bağlamı olmayan bir alt ajana yalnız PDF ve `equiset-v0.3.0.html`; denetlenen PDF'in SHA-256'sı kaydedilir; bulgular düzeltilir, görseller/PDF yeniden üretilir.
2. Bütün dal gözden geçirmesi.
3. PR (`kullanim-kilavuzu-v030` → `main`): iddia → dosya:satır tablosu, okunabilirlik listesi, denetlenen ve son PDF'in SHA-256'ları ve farkı, `pnpm kilavuz:gorseller` ve `pnpm kilavuz:pdf` komutları, bütçe uyarıları varsa.
