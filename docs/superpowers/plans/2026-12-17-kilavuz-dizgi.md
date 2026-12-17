# Kullanım kılavuzu kitap dizgisi (Typst) — uygulama planı

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** `docs/kullanim-kilavuzu.md`'den Typst ile kitap dizgisinde, belirlenimci bir PDF üretmek. Kapak,
künye, kısımlar, bölüm açılışları, numaralı şekiller, uyarı kutuları, SSS ve sözlük olacak.

**Architecture:**
- `marked` belirteçlerini Typst kaynağına çeviren saf bir TS modülü (`web/kilavuz/typst.ts`) ve elle
  yazılmış bir Typst şablonu (`web/kilavuz/sablon/kilavuz.typ`).
- `web/kilavuz/pdf.ts` ikisini birleştirir; `typst compile`'ı sistem fontları kapalı, yerel fontlarla
  çağırır.
- Onaylanmış örnek şablon `.kilavuz-ornek/sablon.typ`'tedir. Commit edilmez, başlangıç noktası olarak
  kullanılır.

**Tech Stack:** Typst 0.15.1 (typst-cli), Node 24 + TypeScript (`node --test`), marked 18.4.0,
Playwright (yalnız görseller), Inter 4.1 (OFL).

**Spec:** `docs/superpowers/specs/2026-12-17-kilavuz-dizgi-design.md`

## Global Constraints

- **Çalışma yeri:** worktree `/Users/kubilayerislik/Developer/equiset-kilavuz-tasarim`, dal `kilavuz-tasarim`.
  Ana depo klasörüne (`/Users/kubilayerislik/Developer/equiset`, v031 dalı) dokunulmaz.
- **Metin değişmez.** İzin verilen değişiklikler yalnızca spec'in "Değişmeyecekler" maddesinde sayılanlar.
- `[[…]]` / `{{…}}` denetimi (`web/kilavuz/kilavuz.test.ts`, `metinler.json`) ve SHA kuralları aynen
  geçerli; yeni metinler de denetlenir.
- **Ağ isteği yok.**
  - Typst derlemesi `--ignore-system-fonts --font-path docs/kullanim-kilavuzu/yazitipleri` ile yapılır.
  - Typst paketi (`@preview/…`) kullanılmaz; bir test şablonda `#import "@` geçmediğini denetler.
- **Belirlenimcilik:**
  - `set document(date: datetime(year: 2026, month: 12, day: 16))`.
  - Aynı girdiden iki derleme bayt bayt aynı PDF verir; `pdf.ts` iki kez derleyip karşılaştırır.
- **Sabit sürüm:** Typst 0.15.1. Kurulum README'de:
  `cargo install typst-cli --locked --version 0.15.1`. `pdf.ts`, `typst --version` çıktısı
  `typst 0.15.1` ile başlamıyorsa durur.
- **Türkçe büyük harf:** büyük harfli her etiket `buyuk()` ile yazılır; şablonda düz `upper(` yalnızca
  `buyuk` tanımında geçer.
- **Palet:**
  - vurgu #0071E3, mürekkep #1D1D1F, mürekkep-2 #6E6E73, çizgi #E5E5EA, çizgi-koyu #D2D2D7, yüzey #F5F5F7;
  - Not #0058B0/#EAF2FD, İpucu #1E7B34/#EAF6EC, Önemli #8250DF/#F3EEFC, Dikkat #8A4B00/#FFF4E0.
- **Komutlar:** `set -o pipefail` ve açık çıkış kodu; dosyalar düzenleme aracıyla (sed/Python ile değil);
  yerelde Firefox yok; uygulayıcı alt ajan başlatmaz.
- **Testler:** `pnpm test:unit` (kök) geçer; `pnpm --filter @equiset/web exec tsc --noEmit` temiz.

## Review Focus

1. Uzun bir arayüz etiketi (`[[Kişileri tanıtan sütun: Kimlik · değiştir]]`) satır sonuna denk gelince
   satır aralığı açılmamalı, kutu satırdan taşmamalı. Test Görev 2'de: Typst derleme testi, satır
   yüksekliği karşılaştırması.
2. Markdown'da işaret (①) bir paragrafın ortasında, bir maddenin başında ya da bir uyarı kutusunun içinde
   geçebilir; üçünde de aynı daire çıkmalı. Test Görev 2'de.
3. `bkz. 4.4, "Önceki ayarlarla gele…"` gibi tırnaklı ek içeren göndermeler ve "bkz. 2. bölüm" biçimi de
   tıklanabilir olmalı; tanınmayan bir gönderme derlemeyi kırmalı, sessizce düz metin kalmamalı. Test
   Görev 2'de.
4. Bir uyarı kutusunun içinde liste ve `[[…]]` olabilir (kontrol listesi). Kutu sayfa sonunda bölünmemeli,
   başlığı tek kalmamalı. Test Görev 3'te: tam dizgi denetimi.
5. Görsel yeniden üretimi yayımlanan v0.3.0 dosyası dışında bir HTML ile çalıştırılırsa durmalı (bugünkü SHA
   kuralı). Test Görev 4'te mevcut kontrolün korunduğuyla.

---

### Task 1: Şablon, yazı tipleri ve Typst ile derleme hattı

**Files:**
- Create:
  - `web/kilavuz/sablon/kilavuz.typ` (`.kilavuz-ornek/sablon.typ`'ten; kapak, künye, içindekiler, kısım
    açılışı ve sözlük işlevleri dahil).
  - `docs/kullanim-kilavuzu/yazitipleri/` (Inter-Regular/Medium/SemiBold/Bold/Italic.ttf ve `OFL.txt`;
    kaynak: rsms/inter v4.1 sürüm zip'i, SHA-256
    `9883fdd4a49d4fb66bd8177ba6625ef9a64aa45899767dde3d36aa425756b11e`; dosyalar
    `.kilavuz-ornek/yazitipleri/` altında hazır).
  - `docs/kullanim-kilavuzu/yazitipleri/README.md` (kaynak, sürüm, zip SHA'sı, lisans).
- Modify:
  - `web/kilavuz/pdf.ts`: HTML/Chromium yolu kalkar.
  - Kök `README.md`: Typst kurulumu.
  - `.gitattributes`: ttf ikili.
- Test: `web/kilavuz/sablon.test.ts` (yeni).

**Interfaces:**
- Produces:
  - Şablon işlevleri: `kilavuz(govde)` (belge ayarı), `kapak(surum, tarih)`, `kunye(...)`,
    `icindekiler()`, `kisim(no, ad, tanitim)`, `bolum(no, ad, ust: none)`, `altbolum(no, ad)`,
    `sekil(yol, no, alt, genis: true, degistirilmis: false)`, `kutu(tur, baslik: none, govde)` (`tur` ∈
    `"not" | "ipucu" | "onemli" | "dikkat"`), `isaret(n)`, `isaretli-madde(n, govde)`, `etiket(s)`,
    `ileti(s)`, `bkz(hedef-etiket, metin)`, `yontem(bolum, url)`, `sss-grup(ad)`, `soru(s, cevap)`,
    `sozluk(terimler)`, `buyuk(s)`, `ilk-buyuk(s)`.
  - İçindekiler ve kısım içindekileri Typst `outline`/`query` ile gerçek sayfa numaralarını yazar (örnek
    sayfalardaki elle girilmiş numaralar yerine).
  - `pdf.ts`: `node kilavuz/pdf.ts [md yolu]` sırasıyla:
    - `typst.ts`'in ürettiği `kilavuz.typ` içeriğini `web/dist-kilavuz/kilavuz-govde.typ`'ye yazar;
    - `typst compile --root <depo> --ignore-system-fonts --font-path docs/kullanim-kilavuzu/yazitipleri`
      ile iki kez derler ve iki SHA-256'yı karşılaştırır;
    - aynıysa `equiset-kullanim-kilavuzu-v<sürüm>.pdf` yolunu ve SHA'yı yazar; farklıysa çıkış 1.
  - Görev 2 hazır olana kadar `pdf.ts` gövde olarak sabit bir deneme gövdesi kullanabilir; Görev 2 bunu
    çeviriciye bağlar.
- Consumes: yok.

- [ ] **Step 1: Testleri yaz** (`sablon.test.ts`, `node --test`):
  - `sablonda_duz_upper_yok`: `kilavuz.typ` içinde `upper(` yalnızca `buyuk` tanımında geçer.
  - `sablonda_paket_yok`: `#import "@` yok.
  - `buyuk_turkce`: `typst compile` ile yalnızca `#import "sablon/kilavuz.typ": buyuk, ilk-buyuk` ve
    `#assert(buyuk("önemli") == "ÖNEMLİ")`, `#assert(buyuk("dikkat ılık") == "DİKKAT ILIK")`,
    `#assert(ilk-buyuk("iki grubu") == "İki grubu")` içeren geçici bir dosya hatasız derlenir.
  - `typst_surumu`: `typst --version` "typst 0.15.1" ile başlar.

  Typst yoksa bu testler `skip` olmaz, anlaşılır bir iletiyle düşer.
- [ ] **Step 2: Testlerin düştüğünü gör.** `pnpm test:unit` → FAIL.
- [ ] **Step 3: Uygula.** Örnek şablonu taşı; `kirp-sol` parametresini kaldır, çünkü görseller Görev 4'te
  yeniden kırpılacak. Elle sayfa numarası veren içindekiler işlevlerini `query`/`outline` tabanlı yap.
  Yazı tiplerini kopyala; README'ye kurulumu yaz.
- [ ] **Step 4: Testleri çalıştır** → PASS. `node kilavuz/pdf.ts` deneme gövdesiyle iki derlemede aynı SHA'yı
  yazar.
- [ ] **Step 5: Commit.** `feat(kilavuz): Typst şablonu, Inter yazı tipleri ve belirlenimci PDF hattı`

### Task 2: Markdown → Typst çevirici

**Files:**
- Create: `web/kilavuz/typst.ts`, `web/kilavuz/typst.test.ts`.
- Modify: `web/kilavuz/pdf.ts` (gövdeyi çeviriciden alır), `web/kilavuz/md.ts` (ortak yardımcılar gerekirse).

**Interfaces:**
- Produces: `export function mdTypst(md: string, secenek: { docsDizini: string; surum: string; depoKoku: string }): string`.
  Dönen Typst kaynağı:
  - `#import "/web/kilavuz/sablon/kilavuz.typ": *` ve `#show: kilavuz` satırlarıyla başlar;
  - ardından kapak, künye, hızlı başlangıç, içindekiler ve gövde gelir.
- Çeviri kuralları:
  - **Kısımlar:** H2 bölüm numarası 1–2 → I "Başlarken", 3–6 → II "Adım adım", 7–8 → III "Sonuçlar ve
    sonrası", 9 → Ek A, 10 → Ek B ("Ekler"). Kısım tanıtım cümleleri spec'teki üç cümle; Ekler'de yok.
  - **Başlıklar:** H2 `## 4. Adım 2 · Bilgiler` → `bolum(4, "Bilgiler", ust: "Adım 2")`. "Adım N ·" yoksa
    `ust: none`; "Adım 4–5 ·" → `ust: "Adım 4–5"`. H3 `### 4.1 Başlık` → `altbolum("4.1", "Başlık")`.
    H3 numarasızsa (SSS konu başlığı) → `sss-grup`.
  - **Paragraflar ve listeler:** madde listesi, numaralı liste, kalın, eğik, satır içi kod korunur. Madde
    `①`–`⑳` ile başlıyorsa → `isaretli-madde(n, …)`. Metin içindeki `①`–`⑳` → `isaret(n)`.
  - **Etiket ve ileti:** `[[x]]` → `etiket("x")`, `{{x}}` → `ileti("x")`, Typst kaçışlarıyla.
  - **Uyarı kutuları:** `> [!NOTE]` / `[!TIP]` / `[!IMPORTANT]` / `[!WARNING]` → `kutu("not" | "ipucu" |
    "onemli" | "dikkat", …)`. Kutunun ilk paragrafı tamamen kalınsa `baslik:` olur. Diğer `>` alıntıları
    düz alıntı kalır.
  - **Görseller:** `![alt](yol "Alt yazı")` → `sekil(yol, "<bölüm>.<sıra>", "Alt yazı", genis: …)`.
    - Başlık (title) zorunludur; yoksa hata.
    - `genis`, görselin piksel genişliği 1400'den azsa `false`.
    - Görselin hemen ardından gelen *Örnek dosyanın bu durumu göstermek için değiştirilmiş bir kopyası.*
      paragrafı tüketilir ve `degistirilmis: true` verilir.
    - Görselin alt metni PDF'te `image(alt: …)` olarak korunur.
  - **Göndermeler:** `bkz. 4.2`, `bkz. 4.4`, `bkz. 2. bölüm`, `bkz. 3. bölüm` → `bkz(<hedef>, metin)`;
    metin aynı kalır, şablon ", s. N" ekler.
    - Hedef etiketi bölüm/alt bölüm numarasından üretilir (`<b-4-2>`, `<b-2>`).
    - Tanınmayan hedef (ör. 4.9) → çevirici hata verir.
  - **Yöntem kılavuzu bağlantıları:** `[docs/kilavuz.md](kilavuz.md#<çapa>)` →
    `yontem("<numara>", "https://github.com/kubilayerislik/equiset/blob/v<surum>/docs/kilavuz.md#<çapa>")`.
    - Numara, `v<surum>:docs/kilavuz.md` başlığından okunur; çapa → başlık eşlemesi `kilavuzBasliklari()`
      ile kurulur.
    - Çapasız `kilavuz.md` → `yontem(none, url)`; yalnızca "Yöntem kılavuzu" yazar.
  - **Sözlük:** Bölüm 10'daki madde listesi (`**Terim:** tanım`) → `sozluk(((terim, tanım), …))`;
    tanımın ilk harfi şablonda `ilk-buyuk` ile büyütülür.
- `export function githubCapasi(baslik: string): string`: GitHub başlık kimliği. Küçük harf (Türkçe harfler
  korunur, `toLocaleLowerCase('tr')` değil, GitHub'ınki gibi `toLowerCase()`); harf, rakam, boşluk, `-` ve
  `_` dışındaki karakterler silinir; boşluk → `-`. Örnekler testte.
- `export function kilavuzBasliklari(md: string): Map<string, { numara: string | null; metin: string }>`:
  çapa → başlık.
- Consumes: Görev 1'in şablon işlev adları ve imzaları.

- [ ] **Step 1: Testleri yaz** (`typst.test.ts`):
  - `githubCapasi`:
    - "3. p_a seçimi" → "3-p_a-seçimi"
    - "2.7 Standartlaştırılmış ortalama farkı (SMD) ve 0,1 eşiği" →
      "27-standartlaştırılmış-ortalama-farkı-smd-ve-01-eşiği"
    - "5. \"Her çalışma için bir kez çalıştır\" kuralı" → "5-her-çalışma-için-bir-kez-çalıştır-kuralı"
  - Satır içi: `isaret_paragraf_madde_kutu` (Review Focus 2: üç konumda da `isaret(1)` ya da
    `isaretli-madde(1, …)`); `etiket_ileti_kacis` (`[[Excel'i indir]]`, `{{“Bursa” seçeneği …}}`, `#`, `*`,
    `$`, `@`, `<` içeren metinler doğru kaçar).
  - Göndermeler: `bkz_bicimleri` (Review Focus 3: "bkz. 5.1", "bkz. 2. bölüm", `bkz. 4.4, "Önceki ayarlarla
    gele…"` → doğru hedef etiketleri); `bilinmeyen_bkz_hata`.
  - Uyarı kutuları: `uyari_kutulari_dort_tur` ve `kutu_kalin_ilk_paragraf_baslik`.
  - Görseller: `gorsel_basliksiz_hata`; `degistirilmis_kopya_satiri_tuketilir` (eğik satır çıktıda yok,
    `degistirilmis: true` var); `sekil_numaralari_bolum_basina`.
  - Kısımlar ve sözlük: `kisim_esleme` (1–2 → I …, 9 → Ek A); `sozluk_iki_sutun_terimleri`.
  - Yöntem kılavuzu: `yontem_capali_ve_capasiz`.
  - Uçtan uca: `gercek_kilavuz_derlenir`. Bugünkü `docs/kullanim-kilavuzu.md` çevrilir ve `typst compile`
    hatasız biter; çevirici bu aşamada hata veriyorsa nedeni bildirilir (görsel başlıkları Görev 3'te
    eklenir; o zamana kadar bu test `docs/kullanim-kilavuzu.md` yerine Görev 3'ün biçimini taşıyan küçük
    bir örnek md'yi derler).
  - `etiket_satir_yuksekligi` (Review Focus 1): aynı paragraf etiketli ve etiketsiz derlenir; `typst query`
    ile ölçülen satır taban çizgisi aralıkları eşittir (±0,1 pt).
- [ ] **Step 2: Testlerin düştüğünü gör.** `pnpm test:unit` → FAIL.
- [ ] **Step 3: Uygula.** `marked`'ın `lexer` belirteçleri üzerinde yürüyen bir yazıcı kullanılır. Mevcut
  `[[…]]` / `{{…}}` uzantıları `md.ts`'ten paylaşılır.
- [ ] **Step 4: Testleri çalıştır** → PASS.
- [ ] **Step 5: Commit.** `feat(kilavuz): Markdown'dan Typst'e çevirici`

### Task 3: Markdown düzenlemeleri, yeni sayfalar ve gönderme testleri

**Files:**
- Modify: `docs/kullanim-kilavuzu.md`, `docs/v031-istekler.md`.
- Test:
  - `web/kilavuz/yontem.test.ts` (yeni).
  - `web/kilavuz/kilavuz.test.ts`: yeni metinler `[[…]]` denetimine girer.

**Interfaces:**
- Consumes: `githubCapasi`, `kilavuzBasliklari` (Görev 2), çevirinin kuralları.
- Produces: tam dizgiye hazır Markdown.

- [ ] **Step 1: Testleri yaz** (`yontem.test.ts`):
  - `yontem_capalari_v030_basliklarinda_var`: `git show v0.3.0:docs/kilavuz.md` başlıklarından
    `githubCapasi` ile kurulan kümede, kılavuzdaki her `kilavuz.md#…` çapası bulunur.
  - `github_adresi_yalnizca_kunyede`: Markdown'da `https://github.com` geçmez; çevirinin çıktısında yalnızca
    künyede geçer.
  - `gorsellerin_hepsi_basliklı`: her görselde başlık var.
  - `onemli_on_eki_kutuda_yok`: `[!IMPORTANT]` kutularında "**Önemli:**" ön eki yok.
- [ ] **Step 2: Testlerin düştüğünü gör.** → FAIL.
- [ ] **Step 3: Markdown'u düzenle.** Yalnızca spec'in izin verdiği değişiklikler:
  - Yöntem kılavuzu bağlantılarına çapa ekle. Her göndermeyi elle denetle: gönderilen bölüm, cümlenin söz
    ettiği konuyu gerçekten anlatıyor mu?
    - Örnek: Teknik özet satırındaki M, a ve r için 2.3–2.5; çekim için 2.2; "nominal" için 6.2/6.3'ten
      hangisi anlatıyorsa o.
    - Uyuşmayanları düzelt.
    - Gönderme listesini (cümle → bölüm → gerekçe) `docs/kullanim-kilavuzu/gondermeler.md`'ye yaz; PR'a
      eklenecek.
  - Girişteki GitHub adresli cümleyi sadeleştir: adres künyeye taşınır. Cümlenin geri kalanı aynı kalır.
  - 4.2'deki tür önerisi cümlesini spec'teki metinle değiştir; bağlantıyı kaldır. `docs/v031-istekler.md`'ye
    not düş.
  - Uyarı kutuları: spec'teki kurallarla. Hangi notların kutuya alındığı commit mesajında listelenir.
    - En az: 2. bölümdeki "Bu normaldir…" paragrafı (İpucu);
    - 5. bölümdeki "**Önemli:** Grupları oluşturmadan önce…" (Önemli; ön ek atılır);
    - 4.2'deki "Yaş, puan ya da gelir gibi…" (Dikkat);
    - 4.2'deki "Kısacası şunu sorun…" (İpucu);
    - 6.2'deki "**Sonuç dosyasını mutlaka indirin;**" cümlesinin paragrafı (Dikkat).
  - Her görsele kısa bir alt yazı (title) ekle: "Adım N: …" biçiminde; adım dışı görsellerde ekranın adı.
  - 5. bölüm sonuna kontrol listesi kutusu ekle: `> [!IMPORTANT]`, ilk paragraf
    `**Grupları oluşturmadan önce kontrol edin**`, beş madde.
    - Maddeler açık bilgiler, türler, eşit dağıtma kutuları, grup büyüklükleri ve denge hassasiyeti üzerine.
    - Her madde kılavuzda zaten yazan bir uyarıya dayanır; dayandığı bölüm "bkz." ile verilir.
  - En başa `## Hızlı başlangıç` ekle: beş numaralı adım, `[[…]]` etiketleriyle. Çevirici bunu numarasız,
    içindekilerde kısımlardan önce gelen bir sayfa olarak dizer.
  - SSS'yi konu gruplarına ayır (spec'teki beş `###`). Soruların sırası grup içinde korunur.
- [ ] **Step 4: Testleri çalıştır** → PASS, `kilavuz.test.ts` dahil. Yeni `[[…]]` etiketleri `metinler.json`'da
  yoksa test düşer: etiketi düzelt, testi gevşetme.
- [ ] **Step 5: Commit.** `docs(kilavuz): kutular, çapalar, hızlı başlangıç, kontrol listesi, SSS grupları`

### Task 4: Görsellerin yeniden kırpılması

**Files:**
- Modify: `web/kilavuz/gorseller.gorsel.ts` (gerekirse `isaret.ts`), `docs/kullanim-kilavuzu/gorseller/*.png`,
  `docs/kullanim-kilavuzu/metinler.json`.

- [ ] **Step 1: Kırpımı düzelt.** Kırpım kutusu, sayfa zemini (`--bg`) görünmeyecek biçimde kartın/öğenin
  sınırına göre alınır. İşaret daireleri kırpımın içinde kalmaya devam eder.
- [ ] **Step 2: Yeniden üret.** `EQUISET_HTML=<yayımlanan equiset-v0.3.0.html yolu> pnpm kilavuz:gorseller`.
  - Yayımlanan dosya, Release'ten indirilmiş ve SHA-256'sı afcc95d3… olan dosyadır. Yerelde yoksa dur ve
    bildir.
  - Review Focus 5: SHA uyuşmazlığında durduğu, mevcut testle doğrulanır.
- [ ] **Step 3: Denetle.** Her PNG'yi Read ile aç: kenarda gri şerit yok, işaretler görünür, bütçe görsel
  başına ≈ 300 KB.
- [ ] **Step 4: Testler.** `pnpm test:unit` → PASS (`metinler.json` SHA'sı dahil).
- [ ] **Step 5: Commit.** `fix(kilavuz): görseller kart sınırından kırpıldı`

### Task 5: Tam dizgi, sayfa denetimi ve dış göz

- [ ] **Step 1: Derle.** `pnpm kilavuz:pdf` → iki derleme aynı SHA.
- [ ] **Step 2: Bütün sayfaları denetle.** `pdftoppm -r 80` ile her sayfayı Read ile aç.
  - Yalnız kalan başlık yok.
  - Sayfanın üçte birinden büyük boşluk yok; bölüm sonu sayfaları hariç, orada da mümkünse dengelenir.
  - Kutular bölünmemiş (Review Focus 4).
  - Üst bilgiler doğru; Türkçe büyük harfler doğru.
  - Bulunan her sorun şablonda ya da şekil yerleşiminde düzeltilir.
- [ ] **Step 3: Dış göz.** Bağlamı olmayan bir alt ajana yalnızca PDF verilir ve şu sorulur: "Profesyonel bir
  yazılım kılavuzu gibi mi; nerede amatör kalıyor?" Bulgular düzeltilir; yapılmayanlar gerekçesiyle
  listelenir.
- [ ] **Step 4: Commit ve PR.** PR açıklaması şunları içerir:
  - gönderme denetim listesi (`gondermeler.md`);
  - kutuya alınan notlar;
  - yeni metinler (hızlı başlangıç, kontrol listesi, kısım cümleleri, alt yazılar, SSS başlıkları, 4.2
    cümlesi);
  - PDF'in yolu ve SHA'sı.

  PDF depoya girmez; Release'e sahibi yükler.
