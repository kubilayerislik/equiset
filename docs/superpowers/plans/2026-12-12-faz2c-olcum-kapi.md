# Faz 2c: ölçümler, kapsamlı testler ve Faz 2 kapısı — uygulama planı

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Faz 2'yi kapatmak: derleme ölçümlerini (boyut bütçesi, Worker'ın hazır olma süresi, seyrek kategorikli performans) kurmak; kontrast ve tarayıcı = yerel bayt eşitliği testlerini eklemek; 2c'ye devredilenleri kapatmak; `docs/faz2-kapi.md`'yi Faz 1 kapısı biçiminde, kanıtlarla yazmak.

**Architecture:** Ölçümler derleme betiğinde (`scripts/check-dist.mjs`) ve Playwright'ta toplanır, `web/test-results/olcumler/` altına JSON olarak yazılır ve CI özetine (`$GITHUB_STEP_SUMMARY`) eklenir. Bayt eşitliği, tarayıcıda üretilen sonuç dosyasını yerel çekirdeğin aynı girdi ve dosyanın kendi Parametreler JSON'undaki yapılandırmayla yeniden ürettiği dosyayla karşılaştıran bir Rust örnek programıyla doğrulanır. Üretim koduna test kancası eklenmez (zaman `page.clock` ile sabitlenir).

**Tech Stack:** Playwright 1.65.2 (+ `@axe-core/playwright`, tam sürüm), Node betikleri, Rust (`crates/core/examples`), GitHub Actions.

**Spec:** `docs/superpowers/specs/2026-12-11-faz2-arayuz-design.md` §11 (ve §7.3, §8, §10). Kontrol listesi: `docs/faz2-kontrol-listesi.md`. Devredilenler: `docs/faz1a-ertelenenler.md` ("2c'ye", "Seyrek kategorik ölçümü", "Playwright koşuları cargo gerektirir").

## Global Constraints

- Proje kuralları (CLAUDE.md): tek HTML, `file://`, ağ isteği yok, Türkçe metinler, aynı girdi + başlangıç sayısı + sürüm = bit düzeyinde aynı sonuç, depoda gerçek katılımcı verisi yok.
- **Boyut bütçesi:** tek HTML **4 MiB'ı aşarsa CI uyarır** (`::warning::`), **5 MiB'ı aşarsa CI kırılır**. (Spec "MB" diyor; mevcut betik MiB = 1024² bayt kullanıyor, aynı birim korunur ve çıktıda "MiB" yazılır.)
- **Worker'ın hazır olma süresi:** her derlemede (CI'da her e2e koşusunda) üç motor için ölçülüp kaydedilir; **eşik yok**, CI bununla kırılmaz.
- **Bayt eşitliği:** tarayıcının ürettiği sonuç dosyası, aynı girdi ve yapılandırmayla yerel çekirdeğin ürettiğiyle bayt bayt aynı; oluşturulma zamanı `page.clock` ile sabitlenir; üretim koduna test kancası yok.
- **Kontrast:** Playwright + axe-core, **iki temada**, hata ve uyarı kutusu olan her ekranda; `color-contrast` ihlali sıfır.
- **Üç motorda tam e2e:** bugünkü 171 test (57 × chromium/firefox/webkit) korunur; hiçbiri silinmez, atlanmaz, `fixme` yapılmaz. Yeni testler eklenir.
- Bağımlılıklar tam sürümle sabitlenir; eklenen tek bağımlılık `@axe-core/playwright` (yayımlanmasının üzerinden en az iki hafta geçmiş en son kararlı sürüm).
- Altın dosyalar değişmez; değişirse iş durur ve proje sahibine sorulur.

## Review Focus

1. **Bayt eşitliğinde saat dilimi ve yerel ayar:** tarayıcı ile yerel çekirdek farklı saat diliminde çalışsa da dosya aynı (zaman çekirdeğe `created_at_unix_ms` olarak gider; tarih yalnız dosya adında). → Task 4 testi iki saat diliminde (`timezoneId: 'Europe/Istanbul'` ve `'America/New_York'`) çalışır.
2. **Tabaka birleştirmeli ve eksik verili gerçek akış:** bayt eşitliği yalnız basit dosyada değil, "Az kişili seçenekler" birleşmesi ve "Gruplara alma" yöntemiyle de tutar. → Task 4 senaryoları.
3. **Koyu temada ve sistem temasıyla açılan sayfada kontrast:** tema düğmesiyle seçilen koyu tema ve `colorScheme: 'dark'` ile ilk açılış ayrı ayrı denetlenir. → Task 5.
4. **Love grafiğinde çok geniş eksen** (|SMD| ≈ 2,3): etiketler çakışmaz, en az mesafe şartı tutar. → Task 7 birim testleri.
5. **Sabit sayısal sütunda ikili sistemde tam gösterilemeyen değer** (36,6; 0,1; farklı grup büyüklükleri): çekirdeğin ortalaması tam değeri, SS tam 0 verir; "— Herkeste aynı" doğru gösterilir; sabit olmayan sütun asla sabit sayılmaz. → Task 8 testleri.

---

## Dosya yapısı

- `scripts/check-dist.mjs` — boyut bütçesi (4/5 MiB), ölçüm JSON'u.
- `scripts/olcum-ozeti.mjs` (yeni) — `web/test-results/olcumler/*.json` ve `web/dist/olcum-boyut.json` → Markdown özet (CI özeti ve yerel çıktı).
- `web/src/wasm-istemci-cekirdek.ts` — `performance.mark` ile hazır olma anı (üretim ölçümü, test kancası değil).
- `web/e2e/olcum.spec.ts` (yeni) — hazır olma süresi; `web/e2e/kontrast.spec.ts` (yeni); `web/e2e/bayt-esitligi.spec.ts` (yeni).
- `crates/core/examples/yeniden_uret.rs` (yeni) — girdi + sonuç xlsx → yerel yeniden üretim ve bayt karşılaştırması.
- `crates/core/examples/performans.rs`, `docs/faz1-performans.md` — seyrek kategorikli yapılandırma.
- `web/e2e/genel-kurulum.ts` — iptal girdisi önbelleği.
- `web/src/model/sonuc.ts` (+test), `web/src/ui/LoveGrafigi.tsx` — eksen etiketleri.
- `crates/core/src/balance.rs`, `validation/denge.R` — kaydırılmış ortalama.
- `.github/workflows/ci.yml`, `scripts/ci-yerel.sh` — özet ve yapıt.
- `docs/faz2-kapi.md` (yeni), `docs/faz2-kontrol-listesi.md`, `docs/faz1a-ertelenenler.md`.

---

### Task 1: Boyut bütçesi ve ölçüm özeti

**Files:** Modify `scripts/check-dist.mjs`, `.github/workflows/ci.yml`, `scripts/ci-yerel.sh`; Create `scripts/olcum-ozeti.mjs`, `scripts/olcum-ozeti.test.mjs` (node --test).

**Interfaces:**
- Produces: `web/dist/olcum-boyut.json` = `{ "dosya": "equiset-v<sürüm>.html", "bayt": number, "mib": number, "uyari_mib": 4, "sinir_mib": 5 }`.
- Produces: `scripts/olcum-ozeti.mjs` — `node scripts/olcum-ozeti.mjs` okuduğu bütün ölçüm dosyalarından (boyut + Task 2'nin `hazir-<motor>.json`'ları + e2e test sayıları) Markdown tablo yazar; `GITHUB_STEP_SUMMARY` tanımlıysa ona da ekler. Dışa aktarılan saf işlev `ozetMarkdown(olcumler): string`.
- `check-dist.mjs`: `> 5 MiB` → hata (çıkış 1); `> 4 MiB` → `::warning::HTML 4 MiB'ı aşıyor (<x> MiB)`; çıktı satırı "sınır 5 MiB, uyarı 4 MiB".
- CI: `ci` işinin sonunda `node scripts/olcum-ozeti.mjs` (her durumda, `if: always()`), `web/dist/olcum-boyut.json` ve `web/test-results/olcumler/` yapıt olarak yüklenir (`olcumler-<sha>`).

- [ ] Step 1: `olcum-ozeti.test.mjs`: `ozetMarkdown` boyut + üç motor hazır süresi + test sayılarıyla beklenen tabloyu üretir; eksik dosyalar "—" olur. `check-dist` sınır mantığını saf bir işleve (`butceDurumu(bayt) → 'tamam' | 'uyari' | 'hata'`) çıkar ve 4 MiB−1, 4 MiB+1, 5 MiB+1 baytla test et.
- [ ] Step 2: Çalıştır → FAIL. Step 3: Uygula. Step 4: `node --test scripts/*.test.mjs` PASS; `pnpm build` çıktısında yeni satır ve `olcum-boyut.json`.
- [ ] Step 5: Commit `feat(ci): HTML boyut bütçesi 4/5 MiB ve ölçüm özeti`.

### Task 2: Worker'ın hazır olma süresi (üç motor)

**Files:** Modify `web/src/wasm-istemci-cekirdek.ts` ("ready" iletisinin işlendiği yer); Create `web/e2e/olcum.spec.ts`.

**Interfaces:**
- Produces: üretim kodunda `performance.mark('equiset-wasm-hazir')` — istemci `hazir` aldığında bir kez (ilk başlatma); `performance.mark('equiset-baslangic')` istemci oluşturulurken. Bu bir ölçüm işaretidir, test kancası değildir; davranışı değiştirmez.
- Produces: `web/test-results/olcumler/hazir-<motor>.json` = `{ "motor": "chromium", "ms": number, "olcum_sayisi": 5, "ortanca_ms": number }` — her motorda sayfa 5 kez açılır, `equiset-baslangic` → `equiset-wasm-hazir` farkı ölçülür, ortanca kaydedilir. Eşik yok; test yalnızca ölçümün sonlu ve pozitif olduğunu iddia eder.
- [ ] Step 1–4: test yaz (FAIL: işaret yok) → işaretleri ekle → `pnpm build && pnpm test:e2e --project chromium --project webkit -- e2e/olcum.spec.ts` PASS, JSON'lar yazıldı; `node scripts/olcum-ozeti.mjs` tabloda iki motoru gösterir.
- [ ] Step 5: `docs/faz2-kontrol-listesi.md`'deki "hazır olma süresi" notunu "2c'de geri geldi (SHA)" ile güncelle. Commit `feat: Worker'ın hazır olma süresi her e2e koşusunda ölçülür`.

### Task 3: Seyrek kategorikli performans ölçümü ve e2e girdi önbelleği

**Files:** Modify `crates/core/examples/performans.rs`, `docs/faz1-performans.md`, `web/e2e/genel-kurulum.ts`, `docs/faz1a-ertelenenler.md`.

**Interfaces:**
- `performans.rs`: mevcut yapılandırmalara **seyrek kategorik** bir senaryo eklenir: 1.000 kişi; 15 değişkenden 5'i, her biri 40 düzeyli ve düzeylerin çoğu 1–3 kişide (deterministik üretim, sabit tohum); "Diğer" birleştirmesi kapalı ve açık iki satır. Çıktı tablosu mevcut biçimde; süreler `docs/faz1-performans.md`'ye "Faz 2c: seyrek kategorik" başlığıyla (makine, tarih, komut) yazılır. K sınırı (`DEGISKEN_SAYISI_COK_FAZLA`) aşılırsa o satır "sınır aşıldı" olarak kaydedilir.
- `genel-kurulum.ts`: iptal girdisi `web/test-results/girdi/iptal-uzun.xlsx` yanında `iptal-uzun.anahtar` dosyasıyla önbelleğe alınır. Anahtar = `crates/testdata-gen/Cargo.toml` sürümü + `crates/testdata-gen/src` altındaki dosyaların SHA-256'sı + `Cargo.lock`'un SHA-256'sı. Anahtar ve dosya varsa ve tutuyorsa `cargo run` atlanır, tohum ve çekim sayısı anahtar dosyasından okunur; yoksa bugünkü gibi üretilir ve anahtar yazılır.
- [ ] Step 1: `cargo run --release -p equiset-core --example performans` yeni satırları basar; belgeye işle.
- [ ] Step 2: önbellek için Node birim testi (saf yardımcı `web/e2e/onbellek.ts`: `onbellekAnahtari(depoKoku): string`, `onbellekGecerli(yol, anahtar): boolean`; test `web/e2e/onbellek.test.ts`, `pnpm test:unit` kapsamına alınır): anahtar değişince yeniden üretim, tutunca atlama.
- [ ] Step 3: `docs/faz1a-ertelenenler.md`'deki iki satırı "2c'de yapıldı (SHA)" ile işaretle. Commit `feat: seyrek kategorikli performans ölçümü; e2e iptal girdisi önbelleği`.

### Task 4: Tarayıcı = yerel bayt eşitliği

**Files:** Create `crates/core/examples/yeniden_uret.rs`, `web/e2e/bayt-esitligi.spec.ts`.

**Interfaces:**
- `cargo run -q --locked --release -p equiset-core --example yeniden_uret -- <girdi.xlsx> <sonuc.xlsx>`: sonuç dosyasından `equiset_core::io::parametreler::parametreler_oku` ile yapılandırmayı (ve `girdi_sha256`'yı) okur; girdinin SHA-256'sı tutmazsa çıkış 2 ("girdi farklı"); `Allocator::new(girdi, config)` → `step` döngüsü → `finish` → `io::sonuc::sonuc_yaz`; baytlar sonuç dosyasıyla aynıysa çıkış 0 ve `ayni <sha256>`; değilse çıkış 1 ve `farkli tarayici=<sha> yerel=<sha>` (+ farklı ilk bayt konumu).
- e2e: `page.clock.setFixedTime(1_700_000_000_000)`; arayüzde akış uçtan uca yürütülür (Dosya → Bilgiler → Gruplar, Gelişmiş'te sabit başlangıç sayısı → Oluşturuluyor → Sonuç → Excel'i indir), indirilen dosya ve girdi `execFileSync` ile örneğe verilir, çıktı `ayni` olmalı. Senaryolar:
  1. `testdata/ornek-kucuk.xlsx`, önerilen ayarlar.
  2. `testdata/tabakali-600.xlsx`, "İl" birebir eşit dağıtılır (Az kişili seçenekler birleşmesi oluşur), Sıkı.
  3. `testdata/eksik-veri.xlsx`, "Gruplara alma".
  Her senaryoda ayrıca (proje sahibi): **(a)** indirilen dosyadaki yapılandırma (`parametreler_oku` → `config`), testin arayüzde girdiği ayarlardan **bağımsız** olarak test içinde elle kurulan beklenen yapılandırmayla alan alan aynı olmalı (sütun rolleri, birleştirmeler, ondalık ayırıcılar, p_a, eksik veri yöntemi, n_T, n_C, grup adları, başlangıç sayısı, `created_at_unix_ms` = sabitlenen saat); örnek program `--yapilandirma-yaz <yol>` ile dosyadaki yapılandırmayı JSON olarak döker, test bunu beklenenle `deepStrictEqual` karşılaştırır. **(b)** dosyadaki girdi özeti (`girdi_sha256`), testin yüklediği dosyanın Node'da hesaplanan SHA-256'sıyla aynı olmalı.
  Her senaryo iki saat diliminde (`test.use({ timezoneId })`: `Europe/Istanbul`, `America/New_York`) — Review Focus 1, 2. Üç motorda koşar.
- [ ] Step 1: önce örnek programı yaz ve bir Rust entegrasyon testiyle sına (`crates/core/tests/yeniden_uret.rs`: `sonuc_yaz` çıktısı kendisiyle `ayni`; bir bayt bozulunca `farkli`; başka girdi → çıkış 2). FAIL → uygula → PASS.
- [ ] Step 2: e2e'yi yaz, `pnpm build && pnpm test:e2e --project chromium --project webkit -- e2e/bayt-esitligi.spec.ts` PASS.
- [ ] Step 3: `docs/faz2-kontrol-listesi.md`'deki bayt eşitliği satırını "2c'de yapıldı (SHA)" ile işaretle. Commit `test: tarayıcının sonuç dosyası yerel çekirdekle bayt bayt aynı (page.clock, iki saat dilimi)`.

### Task 5: Kontrast denetimi (axe-core, iki tema)

**Files:** Modify `web/package.json`, `pnpm-lock.yaml`; Create `web/e2e/kontrast.spec.ts`.

**Interfaces:**
- `@axe-core/playwright` tam sürümle (`-D -E`); yalnız `color-contrast` kuralı (`withRules(['color-contrast'])`), `wcag2aa`.
- Denetlenen durumlar (her biri **açık** ve **koyu** temada; koyu tema hem tema düğmesiyle hem `colorScheme: 'dark'` ilk açılışla — Review Focus 3):
  1. Dosya: boş ekran; OKUNAMADI hata kutusu (`.txt`); dosya okunmuş kart.
  2. Bilgiler: ondalık ayırıcı sorusu (warning kutusu), çelişki (danger kutusu), şablon bandı (info), kimlik sorusu (warning).
  3. Gruplar: geçersiz grup adı (danger), Gelişmiş açık, tekrar uyarısı (warning).
  4. Oluşturuluyor: kurulum aşaması.
  5. Sonuç: dengeli; küçük fark (warning rozetleri); ayrıntılı rapor açık (Love grafiği, tablo, uyarı listesi kodlarıyla); yeni dosya onayı.
  Her durumda `results.violations` boş olmalı. `results.incomplete` (axe'nin karar veremediği düğümler, ör. gradyan ya da üst üste binen öğeler) **sayılıp kaydedilir**: `web/test-results/olcumler/kontrast-<motor>.json` = `{ "motor", "durumlar": [{ "ekran", "tema", "ihlal": 0, "belirsiz": n, "belirsiz_dugumler": [seçici…] }] }`; `olcum-ozeti.mjs` toplam belirsiz sayısını tabloya ekler. Sıfır değilse Task 10'da kapı belgesinde her biri elle denetlenecek madde olarak listelenir (test bununla kırılmaz); ihlal varsa mesajda düğüm seçicisi, ön/arka plan rengi ve oran yazılır.
- [ ] Step 1: testi yaz ve çalıştır. İhlal çıkarsa: tasarım §7.2 paletine ya da §7 kullanım kurallarına aykırı bir sınıf kullanımı varsa onu düzelt; palet değerinin kendisi yetmiyorsa **dur ve BLOCKED bildir** (paleti proje sahibi belirler).
- [ ] Step 2: üç motorda PASS. `docs/faz1a-ertelenenler.md`'deki "Gri kod kontrastı axe kapısında düşecek" satırını sonuçla güncelle. Commit `test: axe-core ile kontrast denetimi (iki tema, bütün kutulu ekranlar)`.

### Task 6: Üç motorda tam takım ve test sayısı koruması

**Files:** Modify `scripts/olcum-ozeti.mjs`, `scripts/ci-yerel.sh`, `.github/workflows/ci.yml`; Create `web/e2e/sayilar.json` (`{ "taban": <motor başına geçen test sayısı> }`).

**Interfaces:**
- e2e koşusu JSON raporu da üretir (`--reporter=list,json`, çıktı `web/test-results/olcumler/e2e-rapor.json`); `olcum-ozeti.mjs` motor başına geçen/başarısız/atlanan sayılarını tabloya ekler.
- Koruma: motor başına **geçen test sayısı ≥ taban** ve **atlanan/fixme = 0**; taban `web/e2e/sayilar.json` dosyasındadır (bugün 57 + bu planda eklenen testler; her yeni test eklendiğinde taban güncellenir). CI'da üç motor için denetlenir; yerelde yalnız koşan motorlar.
- [ ] Step 1: `ozetMarkdown`/koruma işlevi için birim testleri (eksik motor, atlanan test, taban altı). Step 2: uygula, `pnpm ci:yerel` (chromium + webkit) yeşil. Commit `ci: e2e sayıları özetlenir; test sayısı tabanı ve atlama yasağı`.

### Task 7: Love grafiği eksen etiketleri

**Files:** Modify `web/src/model/sonuc.ts` (+ `sonuc.test.ts`), `web/src/ui/LoveGrafigi.tsx`.

**Interfaces:**
- `eksenEtiketleri(sinir: number, genislikPx: number, enAzAralikPx = 40): number[]` — `sinir` = mevcut `eksenSiniri` çıktısı. Adım: `sinir ≤ 0,3` → 0,1; `≤ 1` → 0,2; aksi hâlde 0,5. Etiketler `−sinir…sinir` arasında adımın katları, 0 her zaman dahil. Komşu iki etiketin piksel aralığı (`genislikPx · adım / (2·sinir)`) `enAzAralikPx`'ten küçükse adım bir üst kademeye (0,1→0,2→0,5→1,0) çıkar. ±0,1 bandı etiketlerden bağımsız çizilmeye devam eder.
- `LoveGrafigi` eksen etiketlerini bu işlevden çizer (bugünkü sabit "−0,2 −0,1 0 0,1 0,2" ya da genişletilmiş dizi yerine).
- [ ] Step 1: testler: `eksenEtiketleri(0,2, 320)` → `[-0,2, -0,1, 0, 0,1, 0,2]`; `(0,75, 320)` → adım 0,2 (`[-0,6, -0,4, -0,2, 0, 0,2, 0,4, 0,6]`) ve her komşu aralık ≥ 40 px; `(2,3, 320)` → adım 0,5 ya da üst kademe, aralık ≥ 40 px (Review Focus 4); dar genişlik (160 px) adımı büyütür; 0 her zaman var.
- [ ] Step 2: FAIL → uygula → PASS; mevcut Love e2e testleri geçer. Commit `fix(web): Love grafiği eksen etiketleri aralığa göre adımlı, en az mesafeli`.

### Task 8: Sabit sayısal sütun — ortalamanın kaydırılmış hesabı (kaynakta)

**Files:** Modify `crates/core/src/balance.rs` (`sayisal_ozet`), `validation/denge.R` (ve gerekiyorsa `validation/ortak.R`), `validation/beklenen/*` (yeniden üretim), `web/src/model/sonuc.test.ts`; Test: `crates/core/tests/` içinde yeni birim testi (ya da `balance.rs` içi `#[cfg(test)]`).

**Karar (proje sahibi):** "— Herkeste aynı" görünümü (`sabitAtananlar`) çekirdeğin denge raporundaki ortalama ve SS'den beslendiği için sorun kaynakta düzeltilir; arayüzdeki tam eşitlik denetimi korunur (tolerans eklenmez).

**Interfaces:**
- `sayisal_ozet(v: &[f64]) -> (u32, Option<f64>, Option<f64>)` imzası aynı. Ortalama kaydırılmış biçimde: `x0 = v[0]`, `m = x0 + (Σ_i (v[i] − x0)) / n` (toplama sırası dizideki sıra, tek döngü). SS bugünkü gibi `sqrt(Σ (x − m)² / (n − 1))`. Tek değerli dizide her fark tam 0 olduğundan `m == x0` ve SS tam `0.0` çıkar.
- R: `validation/denge.R`'deki sayısal özet aynı formülü kullanır (`x0 <- x[1]; m <- x0 + sum(x - x0) / length(x)`; SS aynı `m` ile), R'ın `mean()`/`sd()`'si yerine. Beklenen JSON'lar `validation/` README'sindeki komutla yeniden üretilir; özet satırları güncellenir. R ile 1e-9 karşılaştırması geçmeli.

- [ ] Step 1: Rust testleri: `[36.6; 7]` ve `[36.6; 13]`, `[0.1; 7]`, `[0.1; 13]` için ortalama bit düzeyinde `36.6`/`0.1` ve SS tam `0.0`; `[36.6, 36.600001]` için SS > 0; boş dizi `(0, None, None)`, tek eleman `(1, Some(x), None)`. Eski kodda ilk grup FAIL vermeli (en az birinde; vermezse daha uzun bir dizi seç ve FAIL'i göster).
- [ ] Step 2: FAIL → uygula → PASS. `cargo test --workspace --locked`.
- [ ] Step 3: Arayüz birim testi (`sonuc.test.ts`): çekirdeğin yeni hesabını JS'te taklit ederek üretilen 36,6 ve 0,1 özetleri (grup büyüklükleri 7 ve 13) `sabitAtananlar`'da "Herkeste aynı"; 36,6 / 36,600001 karışık değil; bir grupta SS = 1e-3 değil.
- [ ] Step 4 (**kapı**): altın dosyaları `EQUISET_ALTIN_GUNCELLE=1 EQUISET_ALTIN_ANLAMSAL=1 cargo test -p equiset-core --locked --test altin` ile **yalnızca karşılaştırmak için** çalıştır; `git diff testdata/altin` boş değilse **dur, değişiklikleri geri al ve BLOCKED bildir** (fark proje sahibine sorulacak). Boşsa devam.
- [ ] Step 5: R doğrulamasını yeniden üret ve `cargo test -p equiset-core --locked --test dogrulama` PASS. `docs/faz1a-ertelenenler.md`'ye "Sabit sayısal tam eşitlik → 2c'de kaynakta düzeltildi (SHA)". Commit `fix(core): sayısal özet kaydırılmış ortalamayla; sabit sütunda SS tam 0`.

### Task 9: Kalan 2c maddeleri

**Files:** `docs/faz1a-ertelenenler.md` ("2c'ye" bölümü ve 2c'ye işaretli diğer satırlar), gerekirse `.github/workflows/ci.yml`.

- Her "2c'ye" maddesi için ya yapılır ya da gerekçeli olarak "Faz 3'e" taşınır; boş bırakılmaz. Bilinenler: (a) gri kod kontrastı — Task 5 sonucu; (b) hazır olma süresi — Task 2; (c) Firefox 600 sn'lik çekim iptali testinin CI süresi — son üç CI koşusunun `ci` iş süresi ve testin süresi belgeye yazılır; iş süresi 45 dakikalık sınırın %70'ini aşıyorsa test `test.slow()` yerine daha küçük bir "Çok sıkı" girdiyle bölünür (yalnız süre, güvence aynı kalmalı); (d) `ArrowDown` dalının yalnız Linux'ta koşması — CI'da koştuğunun kanıtı (log satırı) belgeye yazılır.
- [ ] Commit `docs: 2c'ye devredilenler kapatıldı`.

### Task 10: Faz 2 kapısı belgesi

**Files:** Create `docs/faz2-kapi.md`; Modify `docs/faz2-kontrol-listesi.md`.

**Interfaces:** `docs/faz1-kapi.md` biçimi: başlık, tarih, kaynak, dal; **Kapı tablosu** (`# | Madde | Durum | Kanıt | Commit'ler`, durum **geçti/kaldı**); `pnpm ci:yerel` sonucu tablosu; CI bağlantıları; proje sahibinin kontrol listesi maddeleri; açık kalanlar.
- Kapı maddeleri (tasarım §11 + kontrol listesi): (1) üç motorda e2e — test sayıları ve CI bağlantısı; (2) tarayıcı = yerel bayt eşitliği — `bayt-esitligi.spec.ts` test adları; (3) boyut bütçesi — ölçülen bayt ve MiB; (4) hazır olma süresi — üç motor ortancaları; (5) kontrast — `kontrast.spec.ts`; axe "incomplete" sayısı ve, sıfır değilse, düğümlerin elle denetim listesi; (6) seyrek kategorik performans — belge satırı; (7) elle denetim — aşağıdaki liste (durum "bekliyor", proje sahibi doldurur).
- **Elle denetim listesi** (Faz 0 kontrol listesi biçiminde: `| Madde | Safari | Chrome | Edge | Not |`, sürüm ve "Deneyen" sütunları boş): `file://` ile açılır; tema düğmesi; **tema seçimi yeniden açılışta hatırlanıyor mu**; dosya seçme ve bırakma; beş ekran klavyeyle; hareketi azalt; İptal (kurulum ve çekim); **Excel indirilmeden ayrılırken uyarı çıkıyor mu**; **indirilen dosya Excel'de hatasız açılıyor mu** (Atama, Denge raporu, Parametreler); metin dışı kontrast (anahtar, odak halkası, grafik işaretleri); Edge mümkünse Windows'ta (değilse macOS'ta, not düşülür).
- Her madde test adı, commit SHA'sı ve CI bağlantısıyla yazılır. CI bağlantıları PR'ın son yeşil koşusundan alınır: **bu adım PR CI'ı yeşil olduktan sonra controller tarafından tamamlanır** (taslak bağlantı yeri "CI: <eklenecek>" ile işaretlenir, PR birleştirilmeden önce doldurulur).
- [ ] Commit `docs: Faz 2 kapısı` (taslak), PR sonrası `docs: Faz 2 kapısı CI bağlantıları`.
