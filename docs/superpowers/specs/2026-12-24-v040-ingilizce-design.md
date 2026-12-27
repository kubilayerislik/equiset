# v0.4.0 — Türkçe ve İngilizce arayüz: tasarım

Kayıt tarihi: 24 Aralık 2026 · Durum: **onaylandı (proje sahibi, 24 Aralık 2026; §12'deki cevaplarla).**

Kaynaklar: `docs/v040-istekler.md` (§1–4 ve "Tasarım sırasında dikkat"), `docs/v100-yol-haritasi.md` (v0.4.0
kapsamı ve kapısı), v050 dalındaki `docs/superpowers/specs/2026-12-21-v050-analiz-metinleri.md` (terim sözlüğü,
başlangıç noktası).

## Proje sahibinin kararları (24 Aralık 2026)

1. **Dil anahtarları: tek düzen, seçenek (a).** Rust'ta bir metin yapısı ve onun `TR` ve `EN` örnekleri;
   TypeScript'te aynı tipteki iki nesne. Bir dilde eksik metin derlemeyi durdurur.
   - İçinde sayı ya da ad geçen metinler her dilin kendi kalıbıyla yazılır, parçaların uç uca eklenmesiyle değil:
     Rust'ta biçim işlevi, TypeScript'te işlev. Örnek: Türkçe "%{düzey} güven aralığı", İngilizce "{düzey}%
     confidence interval". İngilizcedeki tekil–çoğul da böyle çözülür.
   - v0.5.0'daki `…_ONCE`/`…_SONRA` parçaları bu biçime geçer (v050 v040'ın üzerine taşınırken).
2. **Sayfaları bulma: seçenek (a).** Parametreler, `bicim_surumu` satırından tanınır (v0.1.0'dan beri bütün
   sürümlerde var). Yeni dosyalarda Parametreler'e sayfaların görev → ad eşlemesi yazılır. Eşlemedeki ad bulunamazsa
   (kullanıcı sayfanın adını değiştirdiyse) okuyucu hata vermeden önce iki dildeki varsayılan adları da dener.
   `bicim_surumu`'nun artıp artmayacağı bu tasarımda önerilir. Altın dosyaların yenilenmesi proje sahibinin
   onayıyla yapılır.
3. **Hata iletilerindeki adlar: seçenek (a).** Sayfa ve sütun adı dosyada nasıl geçiyorsa öyle yazılır;
   bulunamazsa iki dildeki ad birlikte yazılır ("“Atama” / “Assignment” sayfası yok").
4. **Terim sözlüğü ve İngilizce taslak metinleri** uygulayıcı tarafı hazırlar; kesin metinleri proje sahibi
   verir. v1.0 kapı sınavını yapacak akademisyen sözlüğü ve İngilizce metinleri önceden görmez: kapı, Türkçe
   bilmeyen birinin arayüzü yardımsız kullanabilmesini ölçer. Sözlüğü gerekirse başka biri okur.
5. **B1–B3** (`docs/v040-istekler.md` §4.2).
   - B1: Bilgiler'deki ızgarada kartların bulunduğu satır içeriğe göre hizalanır, ayırıcı içeriğin hemen altında
     durur; okuma ve klavye sırası değişmez. Uygulamadan önce önce/sonra ekran görüntüleri proje sahibine gelir;
     görsel onayı proje sahibi verir.
   - B2: (a) "türü değiştir"den sonra 20'den fazla seçenekli olan sütunda da mevcut çok seçenek uyarısı çıkar;
     (b) ayrıntılı grafikte 20'den fazla seçenekli bilgiler kapalı başlar. (b) bir görünüm ayarıdır, ölçüme
     bağlanmaz.
   - B3: Gerçek hatalarda kod "Hata kodu: …" etiketiyle görünür; yönlendirme iletilerinde kod görünmez. Kodlar
     dilden bağımsızdır. Hangi kodun "hata", hangisinin "yönlendirme" olduğu bu tasarımda liste olarak verilir.
6. **Ulaşılamayan eşik: yalnızca kanıtlanabilir durum.** Tek bir sütunun tek başına koyduğu alt sınır,
   M ≥ d_j,min² / V_jj, eşik a'yı aşıyorsa atama imkânsızdır. Bu, eksik göstergelerini ve M'deki iki değerli
   sütunları kapsar.
   - Tabakasız tasarımda d_j,min tam hesaplanır.
   - Tabakalı tasarımda yalnızca kanıtlanabildiği yerde uygulanır; hesaplama yolu bu tasarımda önerilir.
   - Denetim çekilişten önce yapılır. İleti sütunu adıyla söyler ve üç çözümü verir: boş hücreyi doldurmak,
     «Gruplara alma», o bilgiyi kapatmak. Metni proje sahibi verir.
   - Öteki durumlar ve yöntem düzeyindeki çözüm, kapsam ölçümünden sonra ayrıca ele alınır.
7. **Hücre değerleri: seçenek (a).** Değerler dosyanın dilinde yazılır; okuyucu iki dili de tanır. Makinenin geri
   okuduğu bütün değerlerin listesi bu tasarımda verilir; atanmama nedenleri dışında en azından tabaka etiketleri
   ("Tüm katılımcılar", "Az kişili seçenekler") ve seçenek adları ("Eksik", "Diğer") de listeye girer.
8. **v050'nin v040'ın üzerine taşınması** planda ayrı bir adımdır (onaylandı).
9. **Yerel Firefox.** Firefox yerelde koşulmaz; yerel takımın e2e adımı yalnızca Chromium ve WebKit ile koşar.
   Yerel CI betiği Firefox'u varsayılan olarak koşuyorsa bunu düzeltmek planda küçük bir görevdir.
   (Durum: `scripts/ci-yerel.sh:8` varsayılanı `chromium firefox webkit`; düzeltilecek.)

---

## 1. Amaç ve kapsam

**Amaç.** Türkçe bilmeyen bir akademisyen Equiset'i İngilizce arayüzle yardımsız kullanabilsin (v1.0 kapısı,
madde 2). Türkçe kullanıcı için hiçbir şey değişmez; yalnızca dil seçimi eklenir.

**Hedefler.**
- Arayüzün bütün metinleri iki dilde; dil ekranın köşesinden seçilir (`docs/v040-istekler.md` §1).
- Ekrandaki sayılar arayüz diline göre biçimlenir.
- Excel çıktısında sayfa adları, sütun başlıkları, açıklamalar ve okunacak hücre değerleri seçilen dilde; makine
  için yazılan her şey dilden bağımsız.
- Türkçe ve İngilizce sonuç dosyaları birbirinin şablonu olarak okunur; v0.1.0–v0.3.1 dosyaları okunmaya devam eder.
- Örnek tablo ve örnek dosya İngilizce (`equiset-sample.xlsx`; §2 istekleri).
- Kullanım kılavuzu ve `docs/kilavuz.md` iki dilde.
- B1–B3 ve ulaşılamayan eşiğin kanıtlanabilir durumu (kararlar 5–6).

**Kapsam dışı.**
- Atama yöntemi, tohum, M ve eşik a değişmez: aynı girdi + aynı tohum aynı atamayı verir (dil, atamayı etkilemez).
- Ulaşılamayan eşiğin kanıtlanamayan durumları ve yöntem düzeyindeki çözüm (`docs/v040-istekler.md` §4.1, (b)).
- Üçüncü bir dil. Düzen buna izin verir, ama v0.4.0'da yalnızca TR ve EN vardır.

**Karşı hedefler** (çalışsa bile başarısızlık sayılır).
- Atamanın dile göre değişmesi; Türkçe ve İngilizce arayüzde aynı ayarlarla farklı gruplar çıkması.
- Eski bir sonuç dosyasının okunamaması.
- Ekranda bir dilde metin kalması ya da iki dilin karışması (çekirdekten gelen Türkçe bir ayrıntı İngilizce
  ekranda görünmesi dahil; §6).

## 2. Metin düzeni (karar 1)

### 2.1 Rust

- `crates/core/src/metin/` altında dil başına bir yapı: `pub struct Metinler { … }` alanları `&'static str` ya da
  `fn(...) -> String` (içinde sayı ya da ad geçenler). İki örnek: `pub const TR: Metinler`, `pub const EN: Metinler`.
  Bir alan eksikse derleme durur.
- `pub enum Dil { Tr, En }`; `Dil::metinler(self) -> &'static Metinler`. Dil, `config` içinde taşınır (§4.1).
- APA'nın `_TR`/`_EN` çiftleri bu yapıya taşınır; `apa/metinler.rs` kalkar.
- Biçimli metinler kalıp işlevidir, parça birleştirmesi değildir: `guven_araligi: fn(duzey: &str) -> String`
  (TR `format!("%{duzey} güven aralığı")`, EN `format!("{duzey}% confidence interval")`). İngilizce tekil–çoğul
  işlevin içinde çözülür (`1 person`, `2 people`).
- v050 taşınırken `analiz::metinler::tr` ve `…_ONCE`/`…_SONRA` çiftleri aynı yapıya, kalıp işlevi olarak geçer
  (§10).

### 2.2 TypeScript

- `web/src/metin/` altında `type Metinler = { … }` ve `export const tr: Metinler`, `export const en: Metinler`.
  Değer `string` ya da `(…) => string`. Bir anahtar eksikse `tsc` durur.
- Ekranlardaki satır içi Türkçe metinlerin hepsi buraya taşınır (bugün yaklaşık 500 satır: `hatalar.ts`,
  `model/sonuc.ts`, beş ekran dosyası, `metinler-v031.ts`, `model/durum.ts`, `model/sayi-okunusu.ts` vb.).
  `metinler-v031.ts` kalkar.
- Etkin dil bir React bağlamından gelir (`useMetinler()`); seçim `localStorage`'da tutulur, yoksa tarayıcı diline
  dönülür (§1 istekleri).

### 2.3 Eksiksizlik denetimi

- Derleyici: iki dilde aynı tip (Rust yapısı, TS tipi).
- Test: iki dilde hiçbir metin boş değildir ve İngilizce metinlerde Türkçeye özgü harf (ç ğ ı ö ş ü İ) yoktur
  (kullanıcı verisi dışındaki sabitler için).
- Kalıntı testi: `web/src` ve `crates/core/src` altında metin modüllerinin dışında Türkçe harf içeren kullanıcıya
  dönük dize kalmaz (yorumlar ve test dosyaları hariç; izin listesi açıkça yazılır).

## 3. Sayılar ve biçim

- Ekranda: `Intl.NumberFormat` dil koduyla (`tr-TR`, `en-US`). Bugünkü `toLocaleString('tr-TR')`,
  `replace('.', ',')` ve `sayiBicim` çağrıları tek bir `sayiBiçimle(dil, …)` işlevine iner. Eksi işareti iki dilde
  "−" (U+2212) kalır.
- Ekran okuyucu metni (`model/sayi-okunusu.ts`) dile göre yazılır.
- Excel'de: hücre değeri sayıdır (değişmez); gösterim biçimi dile göre. APA'nın biçimleri (`apa/bicim.rs`) zaten
  iki dilde.
- Denge raporundaki metin gösterimi (`sonuc.rs` `gosterim`, bugün yalnızca virgül) dile göre olur.

## 4. Excel

### 4.1 Dil ve biçim sürümü

- `config`'e `dil: "tr" | "en"` alanı girer. Arayüzün o anki dili yazılır. Şablon okunurken dil alanı şablondan
  alınmaz; yeni dosya o anki arayüz dilinde yazılır (bir Türkçe şablon İngilizce arayüzde İngilizce dosya verir).
- **Öneri: `BICIM_SURUMU` 2 → 3.** Gerekçe: yeni zorunlu yapı (dil, sayfa eşlemesi, işaretli düzeyler; §4.3–4.4)
  eski okuyucunun anlayamayacağı biçimdir. v0.3.1 bir Türkçe v0.4.0 dosyasını "daha yeni sürüm" diye açıkça
  reddeder; İngilizce bir v0.4.0 dosyasında ise sürüme bakmadan önce "“Parametreler” sayfası yok" der
  (`io/parametreler.rs:66-68`). İki durumda da dosyayı yanlış okumaz. Okuyucu 1, 2 ve 3'ü okur; 0 ve negatifler artık reddedilir (bugün 0 sürüm 2 gibi okunuyor).
  `SABLON_SURUMU` de 2 → 3.
- Altın dosyaların hepsi değişir (Parametreler'de yeni satırlar, sürüm 3). Yenileme proje sahibinin onayıyla, tek
  seferde yapılır.

### 4.2 Sayfaları bulma (karar 2)

- Parametreler sayfası içeriğinden tanınır: A sütununda hem `bicim_surumu` satırı hem de `yapilandirma_json_`
  ile başlayan bir satır olan sayfadır (ikisi de bütün sürümlerde var; v0.1.0–v0.3.0 dosyalarında doğrulandı).
  Önce "Parametreler", sonra "Parameters" adlı sayfa denenir; bu ölçütü sağlamazlarsa bütün sayfalar kitaptaki
  sırayla taranır ve ölçütü sağlayan ilk sayfa alınır. (Görev 3'ün güvenlik sertleştirmesi, `897fe8a`: yalnızca
  `bicim_surumu`'na bakmak, bu değeri taşıyan bir veri sayfasının Parametreler sanılmasına yol açıyordu.)
- **Birden çok uyan sayfa (proje sahibi, 25 Aralık 2026):** Tarama ölçütü sağlayan birden çok sayfa bulursa
  dosya reddedilir; ilk uyan sayfa seçilmez. İleti yönlendirme sınıfındadır (§7), iki sayfanın adını söyler ve
  birini silmeyi önerir. Metni proje sahibi Görev 12'de verir. Böylece adı değiştirilmiş Parametreler'in önünde bu
  iki değeri taşıyan bir veri sayfası olduğunda da yanlış sayfa okunmaz. (Varsayılan adlı bir sayfa ölçütü
  sağlıyorsa tarama yapılmaz.) Uygulandı: `PARAMETRELER_BIRDEN_COK` (yönlendirme), Görev 9, `be8c841`.
- **Geri dönüş (proje sahibi, 26 Aralık 2026; onaylı):** Hiçbir sayfa ölçütü sağlamazsa "Parametreler" adlı sayfa
  v0.3.1'deki gibi okunur. Böylece Parametreler sayfası duran ama ayar satırları bozuk bir dosyada ileti "sayfa yok"
  yerine "yapılandırma JSON'u parçası yok" olur (Görev 3 M-1). Yan etkisi: `yapilandirma_json_` satırları olan ama
  `bicim_surumu` satırı olmayan "Parametreler" sayfası yeniden kabul edilir; v0.3.1 de kabul ediyordu. Koşul: davranış
  v0.3.1'in aynısıdır.
  - Sürüm: v0.3.1 A sütunundaki `bicim_surumu` satırına bakmaz; sürümü makine JSON'undaki `bicim_surumu` alanından
    okur, alan yoksa dosyayı reddeder. Geri dönüşte de böyledir; yeni bir varsayım ya da yorum eklenmez.
  - Ad: yalnızca "Parametreler". "Parameters" geri dönüşe girmez (v0.3.1 o adı tanımıyordu); "Parameters" adlı sayfa
    yalnızca ölçütü sağlarsa okunur.
  - Gözden geçirme (Görev 9): geri dönüş yalnızca ölçütü sağlayan sayfa yokken çalıştığı ve yalnızca birebir adı kabul
    ettiği için Görev 3'ün kapattığı gölgeleme açığını yeniden açmaz.
  - Test (Görev 9b): v0.3.1'in bu durumdaki davranışını sabitler.
- Sürüm 3 dosyalarda Parametreler'e `sayfalar` satırı ve JSON'a `sayfalar` alanı girer: görev → ad
  (`atama`, `denge`, `parametreler`, `apa_tr`, `apa_en`; v0.5.0 analiz dosyasının görevleri v050 taşınırken
  eklenir).
- Bir görevin sayfası şu sırayla aranır: eşlemedeki ad → Türkçe varsayılan ad → İngilizce varsayılan ad. Hiçbiri
  yoksa hata (§4.5).
- Eski dosyalarda eşleme yoktur; doğrudan Türkçe ve İngilizce varsayılan adlar denenir.
- Ürünün bugün adla bulduğu tek sayfa Parametreler'dir (`io/parametreler.rs:67`); testler (`tests/altin.rs`,
  `tests/sonuc.rs`, `tests/apa_excel.rs` …) aynı bulma işlevini kullanacak biçimde değişir. v0.5.0'ın analiz
  okuyucusu da bu işleve geçer (v050 Görev 13 önkoşulu).

### 4.3 Makinenin okuduğu dile bağlı değerler (karar 7)

Okuyucu her değerin iki dildeki biçimini de tanır; yazarken dosyanın dili kullanılır.

Kesin İngilizce adlar (proje sahibi, 27 Aralık 2026) metin tablosunun K7 bölümündedir
(`2026-12-24-v040-metin-tablosu.md`); aşağıdaki "EN taslak" sütununun yerini alır. Değişenler: `Row no.` →
`Row number`, `Not randomly selected` → `Left out at random`; çakışma eki " (assignment)" / " (assignment {n})".

| Değer (TR) | EN taslak | Nerede yazılır | Kim okur / karşılaştırır |
|---|---|---|---|
| `Parametreler` (sayfa) | `Parameters` | sonuc.rs:918 | şablon okuyucu (§4.2) |
| `Atanmadı` (Grup hücresi) | `Not assigned` | sonuc.rs:170,175 | v0.5.0 analiz okuyucusu; ayrıca grup adı olarak yasak sözcük (config.rs:210, durum.ts:641,673) |
| `Eksik veri` (Atanmama nedeni) | `Missing data` | sonuc.rs:170 | v0.5.0 analiz okuyucusu |
| `Rastgele seçilmedi` | `Not randomly selected` | sonuc.rs:175 | v0.5.0 analiz okuyucusu |
| Atama sütun başlıkları `Satır no`, `Grup`, `Tabaka`, `Atanmama nedeni` (ve " (atama N)" ekleri) | `Row no.`, `Group`, `Stratum`, `Reason not assigned` | sonuc.rs:19-22, 59-62 | v0.5.0 analiz okuyucusu (sütunları başlıkla bulur) |
| `Tüm katılımcılar` (tabaka etiketi) | `All participants` | strata.rs:12 | arayüz `TABAKA_BIRLESTIRILDI` uyarısını metinden ayrıştırıyor (hatalar.ts:247-271) |
| `Az kişili seçenekler`, `Az kişili seçenekler + X` | `Small categories`, `Small categories + X` | strata.rs:13 | aynı |
| `Diğer` (birleştirme hedefi) | `Other` | levels.rs:12, JSON `merges[].to` | sıralama ve öneri (levels.rs:85,117), APA çevirisi (tablo.rs:87) |
| `Eksik` (eksik düzeyi) | `Missing` | levels.rs:14 | levels.rs:86,113; tablo.rs:86,370 |
| `Eksik: {başlık}` (gösterge satırı adı) | `Missing: {header}` | balance.rs:468 | arayüz `GOSTERGE_ONEKI` (Sonuc.tsx:45,111) |
| Varsayılan grup adları `Deney`, `Kontrol` | `Treatment`, `Control` | config.rs:11, durum.ts:203 | geri okunur ama karşılaştırılmaz (serde) |
| Mantıksal hücre metni `DOĞRU`, `YANLIŞ` | `TRUE`, `FALSE` | levels.rs:23-24 (seçenek anahtarı), parse.rs:84-85 ve suggest.rs:85-86 (başlık metni) | birleştirmelerin `from` değerleri, şablon, tabaka etiketleri; şablon sütunları başlıkla eşler (§12, soru 5) |

**Önerilen düzen (uygulayıcının kararı, proje sahibinin görmesi için):** Metin karşılaştırması kalkar. Çekirdek,
eşanlamlı metin yerine yapı taşır:
- `Diğer` ve `Eksik` düzeyleri JSON'da işaretli düzey olarak yazılır (`{"ozel": "diger"}` / `{"ozel": "eksik"}`);
  görünen ad dosyanın dilinden gelir. Eski dosyalarda (sürüm 1–2) metin olarak `Diğer`/`Eksik` görülürse işaretli
  düzeye çevrilir.
- **Verideki işaretli düzey adları (proje sahibi, 25 Aralık 2026; Görev 5b).** Veride işaretli bir düzeyin adıyla
  birebir aynı yazılmış metin o düzeye katılır; bu v0.3.1'in davranışıdır. "Eksik" eksik düzeyine, "Diğer"
  Diğer'e, metin olarak yazılmış "DOĞRU"/"YANLIŞ" mantıksal değerlere katılır. Kural arayüzün diline bağlı
  değildir:
  - `bicim_surumu` 1–2 dosyalarında yalnızca Türkçe adlar katılır; yeniden üretim v0.3.1 ile bit düzeyinde aynı
    kalır;
  - sürüm 3 dosyalarında Türkçe ve İngilizce adlar ("Missing", "Other", "TRUE", "FALSE") birlikte katılır.

  Büyük/küçük harf ve boşluk eşleşmesi v0.3.1'deki gibidir. Gerekçe: v0.5.0'ın analizi atamayı bugünkü çekirdekle
  yeniden üretir ve v0.2.0'dan beri bütün sonuç dosyalarını destekler; ayrı düzey sayılsaydı böyle verisi olan bir
  v0.3.1 dosyası analizde reddedilir, Türkçe ekranda da aynı adlı iki satır çıkardı. (Görev 5'in ilk uygulaması
  bunları ayrı düzey sayıyordu; bu karar onun yerini alır.)
- **Genel ilke (proje sahibi, 25 Aralık 2026):** Atamayı etkileyen hiçbir değişiklik eski sürüm dosyalarının
  yeniden üretimini değiştiremez; gerekiyorsa davranış `bicim_surumu`'na bağlanır.
- Tabaka etiketleri ve gösterge satırları için uyarı ve sonuç yapıları alan taşır (tabaka türü, sütun indeksi);
  arayüz metni kendi dilinde kurar, çekirdeğin metnini ayrıştırmaz.
- `Atanmadı` her iki dilde de grup adı olarak yasaktır (Türkçe arayüzde "Not assigned" de reddedilir).
- Okuyucunun geri tanıdığı bütün metinler bir tabloda (`metin::TANINAN`) iki dilde tutulur; bir test, yazılan her
  değerin okunduğunu iki dilde de gösterir.

**Yalnızca yazılan, serbestçe çevrilen metinler:** öteki sayfa adları (`Atama`, `Denge raporu`, `APA Tablo`,
`APA Table` — APA sayfalarının ikisi her dilde kalır), Denge raporu sayfasının tamamı, Parametreler'in açıklama
sütunu ve tablo başlıkları, makine değerlerinin açıklamaları, APA metinleri.

### 4.4 Parametreler anahtarları

ASCII anahtarlar (`bicim_surumu`, `tohum`, `yapilandirma_json_N` …) ve JSON alan adları değişmez; iki dilde
aynıdır. Yalnızca B sütunundaki açıklamalar ("Ayar") ve tablo başlıkları çevrilir.

### 4.5 Hata iletilerindeki adlar (karar 3)

- Sayfa ve sütun adı, dosyada nasıl geçiyorsa öyle yazılır (eşlemeden ya da bulunan sayfanın adından).
- Bulunamazsa iki dildeki varsayılan ad birlikte yazılır: TR "“Atama” / “Assignment” sayfası yok", EN "Sheet
  “Assignment” / “Atama” is missing" (arayüzün dili önce).

## 5. Ulaşılamayan eşik: kanıtlanabilir durum (karar 6)

### 5.1 Sınır

- M = d′Ṽ⁺d ve tek bir koordinat için Cauchy–Schwarz: M ≥ d_j² / V_jj (V_jj > 0). Ölçekleme D sadeleşir.
- **Koşul (uygulayıcının kararı; bağımsız okumanın bulgusuyla düzeltildi).** Kesilmiş sözde-ters
  (`kriter.rs:234-247`) yalnızca **tam sıfır** satırlara karşılık gelen yönleri attıysa denetim uygulanır: V_jj = 0
  olan sütunlar (tabakalama göstergeleri tabaka içinde sabittir, `kriter.rs:158-170`; herkeste aynı sütunlar)
  çıkarıldıktan sonra kalan alt matrisin rankı, tutulan özdeğer sayısı r'ye eşittir. Bu sütunlarda d de sıfırdır,
  bu yüzden eşitsizlik bozulmaz. Bunun dışında bir yön atıldıysa (yakın doğrusal bağımlılık) denetim yapılmaz;
  hiçbir atama yanlışlıkla reddedilmez. ("r = K" koşulu tabakalı tasarımda hiç sağlanmadığı için kullanılmaz.)
- Uygulandığı sütunlar (uygulayıcının kararı): kodlanmış matristeki bütün 0/1 sütunlar, yani eksik göstergeleri
  (`MissingIndicator`) ve seçenekli sütunların göstergeleri (`Dummy`; «Gruplara al»daki "Eksik" seçeneğinin
  göstergesi dahil, `levels.rs:67`, `matrix.rs:458-470`). Sınır her 0/1 sütun için aynı biçimde kanıtlanır. İleti,
  göstergenin geldiği özgün sütunu adıyla söyler. Tabakalama sütunları (V_jj = 0) dışarıda kalır.
- Karar: d_j,min² / V_jj > a ise atama imkânsızdır. Eşitlikte imkânsız sayılmaz. Sayısal güvenlik için karşılaştırma
  `> a · (1 + 1e-9)` ile yapılır. Bu pay, p_a ≥ 0,001 ve N·K ≤ 10⁷ için güvenlidir (Görev 6 gözden geçirmesi: en
  kötü durumda yaklaşık 3 kat pay).
- **Koşul sayısı sınırı (Görev 6 uygulayıcısının kararı, `KOSUL_SINIRI`):** Tutulan en küçük özdeğer en büyüğünün
  1e-4'ünden küçükse denetim yapılmaz. Gerekçe: kesme 1e-10'da olduğu için koşul sayısı 10¹⁰'a çıkabilir ve M'deki
  yuvarlama hatası 1e-9 payını aşar. Kural yalnızca reddetmeyi azaltır; böyle tasarımlar eskisi gibi
  `AZAMI_CEKIM_ASILDI` ile biter.
- Tabakalama sütunları, tabakalama tek tabakaya çökmüş olsa da denetlenmez (yalnızca kapsam kaybı).
- Bağımsız sınama (Görev 6 gözden geçirmesi, 25 Aralık 2026): gerçek çekirdekle 120.000 rastgele dosya ve bütün
  atamaların denendiği 51.265 yapılandırmada 6.268 reddin hiçbiri yanlış değildi.

### 5.2 d_j,min

- **Tabakasız** (tek tabaka "Tüm katılımcılar"): n₁ = n_t, n₂ = n_c, u = N − n₁ − n₂ atanmayan, k birlerin sayısı.
  T'de a, C'de b bir: d = a/n₁ − b/n₂.
  - u = 0: b = k − a; a ∈ [max(0, k − n₂), min(n₁, k)]; d_min = min |a·N − k·n₁| / (n₁·n₂), a = round(k·n₁/N)
    sınırlara kıstırılarak.
  - u > 0: a üzerinde döngü; her a için b, [max(0, k − u − a), min(n₂, k − a)] içinde a·n₂/n₁'e en yakın tam sayı.
    O(n₁).
  - V_jj = (1/n₁ + 1/n₂) · k(N − k) / (N(N − 1)), N bütün uygun kişiler (`kriter.rs:184-206` ile aynı tanım).
- **Tabakalı** (öneri). Her tabakada n_t,s, n_c,s, üyeler ve ağırlık w_s sabittir; d_j = Σ_s w_s (a_s/n_t,s −
  b_s/n_c,s).
  - Uygulanır: sütun yalnızca **bir** tabakada değişkense (örneğin boş hücreler tek tabakada). O zaman d_j,min =
    w_s × o tabakanın tek tabaka minimumu, tam.
  - Uygulanmaz: birden çok tabakada değişkense. (Bütün değişken tabakalar tam atanmışsa kafes uzaklığıyla bir sınır
    kanıtlanabilir; v0.4.0'a alınmaz, kapsam ölçümüyle birlikte ele alınır.)
- Denetim `Allocator::new`'da (`rerand.rs:167-217`), `Kriter::kur`'dan sonra, çekilişten önce yapılır; `Kriter`
  diag(V)'yi saklar.

### 5.3 İleti

- Yeni kod: `ESIK_ULASILAMAZ` (yönlendirme; §7). Ayrıntı alanları yapıdır: sütunun başlığı, gösterge türü (eksik ya da
  seçenek), sınır değeri, a.
- Metin: sütunu adıyla söyler ve üç çözümü verir (boş hücreyi doldurmak, «Gruplara alma», o bilgiyi kapatmak).
  Kesin metni proje sahibi verir; taslak metin tablosunda.
- Testler: tabakasız u = 0 ve u > 0 durumlarında d_min'in kaba kuvvetle (bütün a, b) aynı çıktığı; tek boş hücreli
  sütunun reddedildiği; sınırın a'nın hemen altında olduğu durumda atamanın yapıldığı; özdeğer atılan durumda
  denetimin uygulanmadığı; tabakalı tek-tabaka durumu ve iki tabakalı uygulanmayan durum.

## 6. Çekirdekten arayüze giden metinler

- Bugün çekirdeğin `ayrinti()` metinleri Türkçe ("satır:", "sütun:", "örnekler:" …) ve arayüz bunları düzenli
  ifadelerle ayrıştırıyor (`hatalar.ts:74-99`; `Bilgiler.tsx:249-252` aynı metni kendisi kuruyor).
- Öneri: `Hata` WASM'a yapı olarak geçer (kod + alanlar: satır, sütun, örnekler, n_t …). Arayüz metni kendi dilinde
  kurar. "Ayrıntı" bölmesinde gösterilen serbest ayrıntı da dile göre seçilir; çekirdekte Türkçe kalan doğrulama
  ayrıntıları (`config.rs`, `sablon/oku.rs:83-116`, `eski.rs`) metin yapısına taşınır.

## 7. B3: hata ve yönlendirme kodları

Bugün `HataKutusu.tsx:29-31` gri kod satırını her kutuda gösteriyor. v0.4.0'da:
- **Hata** (kod "Hata kodu: …" / "Error code: …" etiketiyle görünür): `YAZILAMADI`, `SAYFA_YOK`,
  `SUTUN_YAPILANDIRMASI_UYUMSUZ`, `BIRDEN_FAZLA_KIMLIK`, `KABUL_YOK`, `GECERSIZ_YAPILANDIRMA`, `BICIM_SURUMU_YENI`,
  `PARAMETRELER_OKUNAMADI`, `IC_HATA`, `GECERSIZ_DURUM`, `WORKER_ACILAMADI`, `WORKER_HATASI`,
  `BASLATMA_ZAMAN_ASIMI`, `ISTEMCI_KAPALI`, `ILETI_GONDERILEMEDI`, `WASM_BASLATILAMADI`, `ANALIZ_YOK`, `BILINMEYEN`.
- **Yönlendirme** (kod görünmez): `OKUNAMADI`, `BOS_DOSYA`, `BASLIK_SATIRI_GECERSIZ`, `GRUP_BUYUKLUGU_ASIMI`,
  `GRUP_COK_KUCUK`, `AZAMI_CEKIM_ASILDI`, `ONDALIK_AYIRICI_CELISKI`, `ONDALIK_AYIRICI_BELIRSIZ`,
  `DEGISKEN_SAYISI_COK_FAZLA`, `MATRIS_COK_BUYUK`, `HUCRE_COK_UZUN`, `SABLON_SURUMU_YENI`, `SABLON_OKUNAMADI`,
  `IS_SURUYOR`, `IPTAL_EDILDI`, `OKUMA_IPTAL_EDILDI`, yeni `ESIK_ULASILAMAZ`.
- **Ölçüt (proje sahibi, 24 Aralık 2026):** kullanıcının kendi dosyası ya da seçimiyle düzeltebileceği her durum
  yönlendirmedir; kullanıcının düzeltemeyeceği ya da hiç ulaşamayacağı durumlar hatadır.
- **Bu ölçütle gözden geçirme (24 Aralık 2026):**
  - `SAYFA_YOK` hata kalır: sayfa adı arayüzün `inspect` ile o dosyadan okuduğu adlardan seçilir; şablon sayfa adı
    taşımaz (`sablon/mod.rs:61`), bayt dizisi bellekte tutulur. Kullanıcının dosyasından ya da şablonundan doğamaz.
  - `SUTUN_YAPILANDIRMASI_UYUMSUZ` hata kalır: sütun listesi arayüzde o dosyanın başlıklarından kurulur, şablon
    sütunları başlıkla eşlenir; denetim (`encode/matrix.rs:129-145`) yalnızca arayüz ile çekirdek arasındaki
    tutarsızlığı yakalar.
  - **Değişen satırlar:** `BICIM_SURUMU_YENI` ve `PARAMETRELER_OKUNAMADI` yönlendirmeden hataya geçti. İkisine de
    arayüzde ulaşılamaz: şablon okuyucu bunları `SABLON_SURUMU_YENI` ve `SABLON_OKUNAMADI`'ya çevirir
    (`sablon/oku.rs:20-23`); kullanıcının gördüğü bu ikisidir ve onlar yönlendirmedir. `KABUL_YOK` ve
    `GECERSIZ_YAPILANDIRMA` proje sahibinin kararıyla hatadır.
- Kodlar dilden bağımsızdır; sınıf, kod tablosunda bir alandır (`tur: "hata" | "yonlendirme"`); bir test her kodun
  sınıflandırıldığını denetler.

## 8. B1 ve B2

- **B1.** Bugün liste `grid … items-start … min-[900px]:grid-cols-2` (`Bilgiler.tsx:654`) ve her kart kendi alt
  çizgisini çiziyor (`border-b`, `Bilgiler.tsx:283`); kısa kartın çizgisi yanındaki uzun kartınkinden yukarıda
  kalıyor ve altında boşluk oluyor. Karar 5'in uygulanması proje sahibinin görsel onayına bağlıdır; önce/sonra
  ekran görüntüleri (900 px'in hemen altı ve üstü, 1280 px; Burs'un uyarı kutusunun olduğu satır) getirilir.
  Uygulama biçimi §12, soru 1'de.
- **B2.** (a) Tür değiştirildikten sonra seçenek sayısı 20'yi aşarsa, Bilgiler'de çok seçenek uyarısı
  (`COK_DUZEYLI`) aynı metinle çıkar. Bugün bu uyarı yalnızca öneri aşamasında, kendiliğinden kapatılan metin
  sütunları için üretiliyor (`schema/suggest.rs:336-344`); tür değişikliğinden sonra yeni bir tetik gerekir.
  (b) Sonuç'taki ayrıntılı grafikte 20'den fazla seçenekli bilgiler kapalı başlar; kullanıcı açabilir. Eşik 20,
  bugün `suggest.rs:336`'da sabit bir sayı; adlı bir sabite alınır ve iki yerde de o kullanılır.

## 9. Kılavuz, kapı sınavı görev kâğıdı ve `docs/kilavuz.md`

- Kullanım kılavuzu iki dilde derlenir. Kaynak `docs/kullanim-kilavuzu.md` (görseller ve `metinler.json`
  `docs/kullanim-kilavuzu/` altında); Typst şablonu `web/kilavuz/sablon/kilavuz.typ`. Çevrilen, Markdown
  kaynağıdır (İngilizcesi `docs/user-guide.md`). Çıktılar: `equiset-kullanim-kilavuzu-v0.4.0.pdf` ve
  `equiset-user-guide-v0.4.0.pdf`. Görseller her dilde o dilin arayüzünden alınır. Mevcut yerleşim denetimleri
  (6 punto, kısa son sayfa, "…" kuralı) iki dilde de koşar.
- `docs/kilavuz.md` İngilizceye çevrilir (`docs/guide.md`); "Faz 1'de doldurulacak" bölümleri de çevrilir
  (`docs/v100-yol-haritasi.md`).
- İngilizce kılavuzun ve `docs/guide.md`'nin taslağını uygulayıcı tarafı, kesin terim sözlüğüyle yazar; proje sahibi
  satır satır kesin metin vermez, terimleri ve doğruluğu gözden geçirip düzeltmeleri verir (24 Aralık 2026).
- **Kapı sınavı görev kâğıdı** (proje sahibi, 24 Aralık 2026). En çok bir sayfalık İngilizce bir metin: sınavı yapacak
  akademisyene yapılacak işi ve kullanılacak örnek dosyayı söyler; arayüzü, düğmeleri ya da adımları anlatmaz
  (anlatırsa sınav yardımsız kullanımı ölçemez). Taslağı uygulayıcı tarafı yazar, kesin metni proje sahibi verir.
  Sınav v0.4.0'ın aday sürümüyle, yayımdan önce yapılır; sınavı yapan kişi terim sözlüğünü ve İngilizce metinleri
  önceden görmez. Sonuçlar ve gözlemler `docs/pilot-kaydi.md`'ye yazılır; sınavda çıkan sorunlar yayımdan önce
  düzeltilir.
- Dosya adları dile göre: `equiset-v0.4.0.html` tek dosyadır (iki dil içinde); sonuç dosyasının adı arayüzün
  dilinde kurulur (bugünkü kuralın İngilizce karşılığı metin tablosunda).

## 10. v050'nin v040'ın üzerine taşınması (karar 8)

- v0.4.0 main'e birleştikten sonra ayrı bir adım: v050 dalı v040'ı (main) içine alır.
- Çakışacak yerler: `io/sonuc.rs`, `io/parametreler.rs`, metin modülleri, `tests/altin*.rs`, CI.
- Taşımada: analiz metinleri `Metinler` yapısına (TR ve EN) geçer, `…_ONCE`/`…_SONRA` kalıp işlevi olur; analiz
  okuyucusu §4.2'nin bulma işlevini ve §4.3'ün iki dilli değer tanımasını kullanır; analiz dosyasının sayfa
  görevleri eşlemeye girer. Analiz altın dosyaları bu adımda proje sahibinin onayıyla yenilenir.

## 11. Doğrulama ve kapı

v1.0 yol haritasındaki v0.4.0 kapısı:
- Her metin anahtarının iki dilde karşılığı var (derleyici + §2.3 testleri).
- Ana akış ve kontrast denetimi iki dilde, üç tarayıcıda geçer (CI'da; yerelde Chromium ve WebKit).
- Türkçe ve İngilizce sonuç dosyaları birbirinin şablonu olarak okunur (çapraz test, dört yön).
- v0.1.0–v0.3.1 dosyaları okunmaya devam eder (`testdata/surumler/` + v0.3.1 dosyası eklenir).
- Atama dilden bağımsızdır: aynı girdi, ayar ve tohumla TR ve EN dosyalarında JSON'daki `atama` (kişi başına grup
  indeksi) bayt bayt aynıdır. Grup hücresindeki metin grup adlarına ve "Atanmadı"/"Not assigned"a göre değişebilir.
- Altın dosyalar proje sahibinin onayıyla yenilenmiştir.
- `CLAUDE.md`'deki "Arayüz metinleri Türkçe" kuralı "Türkçe ve İngilizce" olur.

## 12. Proje sahibine açık sorular

Bağımsız okumadan sonra (24 Aralık 2026) proje sahibine tek mesajda sunuldu.

**Cevaplar (proje sahibi, 24 Aralık 2026). Bu cevaplarla belge onaylanmıştır.**
1. B1: (a). Uygulamadan önce önce/sonra ekran görüntüleri gelir; son kararı proje sahibi görüntülere bakarak verir.
2–3. `KABUL_YOK` ve `GECERSIZ_YAPILANDIRMA` hata. §7'nin listesi ölçütle yeniden gözden geçirildi (§7, "Bu ölçütle
   gözden geçirme"; değişen satırlar `BICIM_SURUMU_YENI` ve `PARAMETRELER_OKUNAMADI`).
4. Öneri onaylandı, bir ekle: adlar bir dildeki varsayılan çifte ("Deney"/"Kontrol" ya da İngilizce karşılığı)
   birebir eşitse varsayılan sayılır ve arayüzün diline uyar; şablondan gelen adlar için de geçerlidir. Öteki adlar
   olduğu gibi kalır. İngilizce varsayılan adların kesin metnini proje sahibi verir.
   - Ekler (proje sahibi, 26–27 Aralık 2026): kesin İngilizce çift "Treatment"/"Control". Atamadan sonra dil değişirse
     varsayılan adlar Sonuç'ta ve indirilen dosyada da dile uyar (Görev 11). **APA sayfaları:** adlar varsayılan çiftse
     her APA sayfası dosyanın dilinden bağımsız olarak kendi dilinin çiftini kullanır ("APA Tablo"da Deney/Kontrol,
     "APA Table"da Treatment/Control); kural sayfanın tamamında geçerlidir: başlık, grup sütunlarının başlıkları ve
     nottaki fark yönü ile "SMD > 0" cümlesi. Arayüzdeki APA önizlemesi ve "Tabloyu kopyala" da aynı kurala uyar.
     Kullanıcının verdiği adlar iki sayfada da olduğu gibi kalır (Görev 13b).
5. `DOĞRU`/`YANLIŞ`: öneri onaylandı.
6. Katılımcı rehberi: **kapsamdan çıkarıldı** (proje sahibi, 24 Aralık 2026). Ne olduğu belli değildi; istek
   listesine bir yanlış anlamayla girmişti. Yerine kapı sınavı görev kâğıdı gelir (§9).
7. Kimlik sözcükleri: İngilizce sözcükler ancak kimlik önerisi aynı zamanda sütundaki bütün değerlerin birbirinden
   farklı olmasını şart koşuyorsa eklenir. **Durum:** bugün bu şart yok. `suggest.rs:258`: `id_adayi = id_turu &&
   (baslik_kimlik_mi(header) || (j == 0 && d == n))`; sözcük eşleşmesi yolunda bütün değerlerin farklı olması
   aranmıyor (yalnızca ilk sütunun sözcüksüz yolunda aranıyor). Bu yüzden liste değişmez.
8. Öneri durumundaki maddeler onaylandı: `BICIM_SURUMU` ve `SABLON_SURUMU` 3, işaretli düzeyler ve yapılı uyarılar,
   hatanın WASM'a yapı olarak geçmesi, §7'nin gözden geçirilmiş listesi, §5'in kararları. **Koşul doğrulandı:**
   `testdata/surumler/` dosyalarının hepsi (v0.1.0, v0.2.0, v0.3.0) `bicim_surumu = 1` yazıyor; v0.3.1
   `BICIM_SURUMU = 2` yazıyor (`sonuc.rs:34`). Yayımlanmış hiçbir sürüm 0 yazmadı; 0 reddedilir. Plan
   `testdata/surumler/`'e bir v0.3.1 dosyası ekler.

**Sorular (24 Aralık 2026):**

1. **B1'in biçimi.** Onaylanan "ayırıcı içeriğin hemen altında" bugünkü durumdur ve boşluğun nedenidir. Seçenekler:
   (a) kartlar satırın yüksekliğine uzar, alt çizgiler satırın altında hizalanır (boşluk kartın içinde kalır);
   (b) kartlar sütun sütun dizilir (okuma ve klavye sırası değişir). Öneri (a); önce/sonra ekran görüntüleriyle.
2. **`KABUL_YOK`.** Kullanıcı bu koda ulaşamaz (`atama-dongusu.ts:43`); öneri "hata".
3. **`GECERSIZ_YAPILANDIRMA`.** Tohum arayüzde önceden denetlendiği için kalan kaynakların hepsi iç tutarsızlık;
   öneri "hata".
4. **Dosyanın dili ne zaman sabitlenir; varsayılan grup adları.** Öneri: dosya indirme anındaki arayüz dilinde
   yazılır (Sonuç'ta dil değişirse dosya yeniden kurulur, atama aynı kalır). Varsayılan grup adları kullanıcı
   değiştirmediyse dile uyar; şablondan ya da kullanıcıdan gelen adlar olduğu gibi kalır.
5. **`DOĞRU`/`YANLIŞ`.** Öneri: işaretli değer (makine için `true`/`false`), görünen metin dosyanın dilinde; eski
   dosyalarda metin olarak görülürse çevrilir.
6. **Katılımcı rehberi.** Depoda bu adla bir belge yok. Nedir, kim yazar, hangi biçimde? (Cevap: kapsamdan çıktı.)
7. **Kimlik sütunu sözcükleri.** `suggest.rs:68` yalnızca Türkçe ve kısa sözcükleri tanıyor
   (`kimlik`, `id`, `no`, `numara`, `sicil`). Öneri: İngilizce sözcükler (`participant`, `subject`, `code`)
   iki dilde birlikte eklenir; Türkçe kullanıcının önerileri de değişebilir.
8. **Öneri durumundaki tasarım maddeleri** (bu belgenin onayıyla kabul edilmiş sayılır): `BICIM_SURUMU` ve
   `SABLON_SURUMU` 3 (§4.1); işaretli düzeyler ve yapılı uyarılar (§4.3); hatanın WASM'a yapı olarak geçmesi (§6);
   §7'nin listesi; §5'in uygulayıcı kararları.

## 13. Uygulayıcıya bırakılanlar

- Metin modüllerinin dosya bölümlemesi, alan adları, React bağlamının biçimi.
- `Intl` kullanımının ayrıntıları; eksi işareti dönüşümü.
- Kalıntı testinin izin listesinin biçimi.
