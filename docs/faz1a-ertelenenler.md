# Faz 1a'dan ertelenen bulgular (1b planına girdi)

Faz 1a'nın görev ve dal gözden geçirmelerinde bulunan, birleştirmeyi engellemeyen ama sonraki fazlarda ele alınması gereken maddeler. Kaynak: `faz1a` dalının görev başına ve bütün dal gözden geçirmeleri (10 Aralık 2026). "Ne zaman" sütunu genel gözden geçirmenin önerisidir.

## 1b'de yapılacaklar

| Konu | Yer | Ne yapılmalı |
| --- | --- | --- |
| Eksik tabaka değeri | `encode/matrix.rs`, 1b tabakalama testleri | `MeanIndicator`'da tabaka sütunu eksik olan kişinin "Eksik" tabakasına girdiği, tabakalama testlerinde de sınanmalı (encode düzeyinde test var). **1b'de yapıldı (f7b94b3).** |
| `allow(dead_code)` | `rng.rs` | 1b `uretec`/`aralikli`'yi kullanmaya başlayınca kaldırılmalı. **1b'de yapıldı (f7b94b3);** `Akis::Permutasyon` üzerindeki `allow(dead_code)` 1c'de kaldırıldı (0a75c40). |
| İl dağılımı | `tabakali-600.xlsx` | 240 / 210 / 120 / 24 / 6 sayıları 1b tabakalama testlerinde doğrulanmalı. **1b'de yapıldı (f7b94b3).** |
| K × N boyut sınırı | `encode` / `Allocator::new` | Çok düzeyli bir sütun kategorik seçilirse matris çok büyüyebilir (WASM bellek sınırı). Bir üst sınır ve tipli hata düşünülmeli. **1b'de yapıldı (8320529, düzeltme: final gözden geçirme):** K ≤ 200 (`DEGISKEN_SAYISI_COK_FAZLA`), N·K ≤ 10 milyon (`MATRIS_COK_BUYUK`); `encode` içinde, sütun verisi ayrılmadan önce düzey tablolarından hesaplanan K ile denetlenir (`Kriter::kur` güvence olarak kalır). |
| r < K uyarısı | 1b `Allocator` | rank(V) < K olduğunda (değişkenler birbirini belirliyor ya da tabaka içinde sabit) `OLCUT_YOK`'tan (r = 0) ayrı bir uyarı kodu verilmeli; ayrıntıda r, K ve mümkünse düşen yönlere katkı veren sütunlar. **1b'de yapıldı (8320529, 8f72d64):** `RANK_DUSUK`, yalnızca denge sütunlarında. |

## 1b'den ertelenenler

| Konu | Yer | Not |
| --- | --- | --- |
| χ² yüzdeliği yavaş yakınsama | `math` | Büyük serbestlik derecesinde p ≈ 1e-300 için yakınsama yavaş (1e-30'dan itibaren sorunsuz). 0 < df < 1 kabul ediliyor; `ln_gamma` x ≤ 0 için NaN döndürmüyor. |
| Rank-eksik test boşluğu | `linalg` | n ≈ 100 boyutunda rank-eksik matris testi yok. |
| Ulaşılamayan dallar | `strata` | Yeniden başlatma ve zorla birleştirme yolları büyük olasılıkla ulaşılamaz ve sınanmamış; `as u32` dönüşümleri gözden geçirilmeli. |
| `best_m` ve `cekim_m` | `kriter`, `rerand` | Çekimden önce `best_m` 0,0 döner. `cekim_m`, `step` ile karıştırılmamalı. 1c, M'yi yeniden hesaplamamalı, `atama.m`'yi kullanmalı. **1c'de yapıldı (0a75c40, 881f3e1;** `genel_satir_atama_m_kullanir`**).** |
| Tabakasız KS sınırı | `istatistik` testleri | Tabakasız KS D değeri kritik değerin %86'sında. RNG sırası değişirse tohum yeniden seçilmeli; eşik asla gevşetilmemeli. |
| Altın senaryolar | `testdata`, altın testler | Senaryolar kategorik sütunlarda zayıf. |

## 1c'de yapılacaklar

| Konu | Yer | Ne yapılmalı |
| --- | --- | --- |
| Tek tabakaya çökme etiketi | 1c rapor/Parametreler | **Karara bağlandı (10 Aralık 2026):** çökmede etiket her durumda "Tüm katılımcılar"; birleşme kayıtları ve uyarılar korunur. Çekirdekte `StrataPlan.istendi` eklendi. **1c'de yapıldı (881f3e1; altın `cokme` senaryosu d7803d2).** |
| Tabakalama durum ayrımı | 1c Parametreler | "Tabakalama: istenmedi" (`istendi = false`) ile "Tabakalama: istendi, devre dışı kaldı" (`istendi = true, etkin = false`) ayrı gösterilmeli. **1c'de yapıldı (881f3e1):** Parametreler `tabakalama_durumu` = `istenmedi` / `istendi_devre_disi` / `etkin`; test `tabakalama_durumu_uc_hal`. |
| `atama.m` yeniden kullanımı | 1c rapor | M, `AllocationResult::atama.m` alanından alınmalı; yeniden hesaplanmamalı. **1c'de yapıldı (881f3e1).** |
| p_a nominal ifadesi | 1c Parametreler ve denge sayfaları | p_a nominaldir (χ² yaklaşımı); küçük/eşit olmayan gruplarda gerçekleşen kabul oranı farklı olabilir (İl×Şube, n 20/70: nominal %5'te ≈ %3,4). Sayfalarda "p_a nominal" yazılmalı; Faz 2 iletileri tabaka kuklalarının K ≤ 200 sınırına sayıldığını (81 düzey = 80 yuva) da belirtmeli. **1c'de yapıldı (881f3e1):** sayfalarda p_a "nominal" notuyla gösterilir (`p_a_nominal_notu`). Faz 2 iletisinin K ≤ 200 sayımı notu **Faz 2'ye kaldı.** |

## Yapılandırma dosyadan yüklenmeden önce (1c / Faz 2)

| Konu | Yer | Ne yapılmalı |
| --- | --- | --- |
| Zincirleme ve çakışan birleştirmeler | `encode/levels.rs` | A→B ve B→C gibi zincirler ya da aynı düzeyin iki birleştirmede geçmesi doğrulanmıyor. Arayüz bunları üretmez; elle düzenlenmiş JSON üretebilir. `GECERSIZ_YAPILANDIRMA` ile reddedilmeli. **2a'da yapıldı (04af388):** yapılandırma artık JSON olarak geldiği için `birlestirmeleri_dogrula` zincirleme ve çakışan birleştirmeleri reddeder. |

## Faz 2'de yapılacak (1c final incelemesi)

| Konu | Yer | Not |
| --- | --- | --- |
| Ayrılmış grup etiketi | grup etiketi doğrulaması | "Atanmadı" ayrılmıştır; buna eşit bir grup etiketi reddedilmeli. **2a'da yapıldı (04af388):** `AllocationConfig::dogrula` `GECERSIZ_YAPILANDIRMA` verir; arayüz iletisi 2b'de. |
| Hücre/başlık uzunluğu | girdi çözümleme, yapılandırma, sonuç yazımı | 32.767 UTF-16 birimini aşan girdi hücre ve başlıkları çözümleme sırasında denetlenmeli; böylece `sonuc_yaz` başarılı bir ayırmadan sonra hata veremez. **2a'da yapıldı (04af388, 124826d):** ham girdi hücreleri ve başlıklar çözümlemede `HUCRE_COK_UZUN` ile durur (04af388). Kalan açıklar 2a final incelemesinde kapatıldı (124826d): yinelenen başlığa eklenen `" (2)"` soneki başlığı sınırın üstüne taşırsa yine `HUCRE_COK_UZUN` (başlık satırı); grup etiketleri en çok 255 UTF-16 birimi (`GRUP_ETIKETI_SINIRI`, aşan etiket `GECERSIZ_YAPILANDIRMA`); düzey adlarının birleşimi olan tabaka etiketi Atama sayfasına 30.000 birime kısaltılarak yazılır (Parametreler ve Denge raporu gösterim hücreleri zaten kısaltılıyordu; yapılandırma JSON'u tam değeri taşır). **Açık kalan:** `created_at_unix_ms` aralık denetimi (aşağıda, 2b'ye devredilenler). |
| Seyrek kategorik ölçümü | `docs/faz1-performans.md`, bench | Seyrek kategorik içeren bir yapılandırma performans belgesine ve bench'e eklenmeli. **Faz 2'ye kaldı.** **2c'de yapıldı (6d2edb0).** |

## 2b'ye devredilenler (2a final incelemesi)

Kaynak: `faz2a` dalının bütün dal gözden geçirmesi (11 Aralık 2026). 2a'da bilerek bırakılan, 2b'nin ele alması gereken maddeler.

| Konu | Yer | Not |
| --- | --- | --- |
| Analiz ve atayıcı kurulumu iptal edilemez | `web/src/worker.ts` (`analiz`, `new Atayici`), `web/src/App.tsx` | 20.000 × 100 girdide `analyzeSheet` ve `Atayici` kurulumu ~3–6 sn sürer ve tek parça çalışır; iptal yalnızca çekim dilimleri arasında işlenir. 2b ya kurulumu dilimlemeli ya da kurulum sırasında iptali (ör. Worker'ı sonlandırıp yeniden açarak) sağlamalı. |
| NaN/∞ JSON'da `null`, TS tipi `number` | `crates/core` (`BalanceReport`, `KriterOzeti` vb. `f64` alanları), `web/src/tipler/cekirdek/` | `serde_json` sonlu olmayan `f64`'ü `null` yazar; ts-rs ile üretilen tipler bu alanları `number` gösterir. 2b `rapor`u ayrıştırmadan önce çözülmeli: ilgili alanlarda `#[ts(type = "number \| null")]` ya da sonlu olmayan değeri açıkça kodlayan bir serileştirici. **2b-1'de yapıldı (fee8b4e, sınır `null` düzeltmesi b0cfc87).** |
| Arayüzde sabit hata metni | `web/src/App.tsx` (`ornekAtama`: "Dosyada veri içeren bir sayfa bulunamadı.") | İleti `hatalar.ts`'ten gelmiyor. Geçici ekran 2b'de değişirken tüm iletiler `hatalar.ts`'e taşınmalı. |
| Playwright koşuları cargo gerektirir | `web/e2e/genel-kurulum.ts` | `globalSetup` iptal girdisini her koşuda `cargo run -p equiset-testdata-gen -- --iptal-girdisi` ile üretir; Rust araç zinciri olmadan e2e çalışmaz. Üretilen dosyanın anahtara (testdata-gen sürümü) göre önbelleğe alınması düşünülmeli. **2c'de yapıldı (6d2edb0).** |
| `created_at_unix_ms` aralık denetimi | `crates/core/src/config.rs` (`dogrula`), `io/sonuc.rs` (`sonuc_yaz`) | Aralık dışı bir değer, ayırma bittikten sonra `ExcelDateTime::from_timestamp` içinde `YAZILAMADI` verir. Arayüz `Date.now()` kullandığı için bugün ekrandan tetiklenemez; yapılandırma dosyadan yüklenmeye başlamadan önce `dogrula`da `GECERSIZ_YAPILANDIRMA` ile reddedilmeli. **2b-1'de yapıldı (fee8b4e).** |
| `.d.ts` parametre adları snake_case | `crates/wasm/src/lib.rs` → `web/src/generated/wasm-pkg/equiset_wasm.d.ts` | wasm-bindgen Rust parametre adlarını (`header_row` gibi) olduğu gibi yazar; yalnızca görünüm, davranış değil. |

### Proje sahibinin kararları (11 Aralık 2026)

- **Kurulum aşamasındaki iptal:** analiz ya da atayıcı kurulumu sürerken iptal edilirse Worker sonlandırılır ve ana sayfadaki base64'ten yeniden başlatılır (çekirdek dilimlenmez). Ekranda "Dosya hazırlanıyor" durumu ve bu aşamada da çalışan bir iptal düğmesi olur. Kurulumu hızlandırmak gerekirse önce süre ölçülür.
- **Tanımsız olabilen sayısal değerler:** Rust'ta `Option<f64>` olur (üretilen TS tipinde `number | null`); arayüz `null`'u "—" gösterir. Sonlu olmayan bir `f64`'ün JSON'a `null` olarak yazılmasını yakalayan bir test eklenir (sonuç JSON'larında hiçbir `f64` alanı sonlu olmayan değer taşımamalı).

## Faz 2'de kaldırılacak

| Konu | Yer | Ne yapılmalı |
| --- | --- | --- |
| Faz 0 `export` | `io/write.rs` | Yalnızca prototip; Faz 2'de kaldırılacak (proje sahibinin kararı, 10 Aralık 2026). Tek yazma yolu `sonuc_yaz` (1c'de eklendi, 881f3e1). **2a'da kaldırıldı (44c90f0):** `export`, `ExportMeta`, `SHEET_PREVIEW`, `SHEET_PARAMS`, WASM `exportXlsx` ve protokoldeki `disaAktar` silindi. |

## Faz 2'de uyarılar arayüzde gösterilmeden önce

| Konu | Yer | Ne yapılmalı |
| --- | --- | --- |
| Boş sayılan satırdaki hata hücresi | `io/parse.rs` | `HATALI_HUCRE`, sonradan boş satır olarak atlanan satırları da listeleyebiliyor. Yalnızca tutulan satırlar yazılmalı. **2b-1'de yapıldı (a7d555b).** |
| Başlık satırında hata hücresi | `io/parse.rs` | "Sütun X" adıyla sessizce geçiyor; uyarı verilebilir. **2b-1'de yapıldı (a7d555b).** |
| `BIRLESIK_HUCRE` sayısı | `io/parse.rs` | Aralığın tamamen dışındaki bölgeleri de sayıyor; yalnızca gösterilen sayıyı şişirir. **2b-1'de yapıldı (a7d555b).** |
| Sütun uyuşmazlığı ayrıntısı | `encode/matrix.rs` | `SUTUN_YAPILANDIRMASI_UYUMSUZ` ayrıntısı 0 tabanlı sıra gösteriyor; beklenen ve bulunan başlık adı ile 1 tabanlı konum gösterilmeli. **2b-1'de yapıldı (a7d555b).** |
| Yinelenen kimlik | `schema/suggest.rs` | Yinelenen kimlik tespiti `level_key` kullandığı için "012" ile "12" aynı kimlik sayılıyor; kimlik sütununda kırpılmış ham metin kullanılmalı. **2b-1'de yapıldı (a7d555b).** |

## 1c'de (Atama sayfası gidiş-dönüşü)

| Konu | Yer | Ne yapılmalı |
| --- | --- | --- |
| Sayısal veride `-0.0` | `schema/value.rs` | Düzey anahtarında `-0` = `0` yapıldı; sayısal değerde `-0.0` korunuyor. Gidiş-dönüşte bir yazıcı/okuyucu normalleştirirse bit eşitliği bozulabilir; `interpret`'te `value + 0.0` ile normalleştirilmeli. **1b'de yapıldı (efb1b8b);** gidiş-dönüş `sonuc_atama.rs` ile sınandı (2d4db9e). |
| ISO tarih biçimleri | `schema/value.rs` | `Z`, saat dilimi, boşluk ayırıcı ve saniyesiz `HH:MM` metne düşüyor; calamine bunları üretmiyor, ama belgelenmeli. **Faz 2'ye kaldı** (kılavuz §7, Dosya adımı). |
| `DateTimeIso` geri dönüşü | `schema/value.rs` | Çözümlenemeyen `DateTimeIso` metni kırpılmadan `Text` oluyor; `.trim()` eklenmeli. **1c'de yapıldı (2d4db9e):** `" bozuk "` testi. |
| Çalışma kitabı oluşturulma zamanı | `io/write.rs`, sonuç dosyası yazıcısı | rust_xlsxwriter belge özelliklerine varsayılan olarak o anki saati yazar; `DocProperties::set_creation_datetime` `created_at_unix_ms`'ten ayarlanmalı (Faz 0 `export` bunu zaten yapıyor; sonuç dosyası yazıcısında da korunmalı) ve "aynı girdi aynı bayt" testiyle sabitlenmeli. **1c'de yapıldı (881f3e1):** `sonuc_yaz` oluşturulma zamanını `created_at_unix_ms`'ten yazar; `ayni_sonuc_ayni_bayt` ve altın dosyalar (d7803d2) sabitler. |

## İstenirse (davranış doğru, kapsam ya da üslup)

- Proje sahibinin hazırlayacağı `birlesik-hucreler.xls` / `.xlsb` ile xls ve xlsb birleştirme dallarının ve `OKUNAMADI` eşlemesinin sınanması.
- `levels.rs` test kapsamı: Diğer/Eksik yeniden sıralamasından sonra `counts`/`assignment`, sayıca ilk olan "Eksik", nadir öneride "Eksik"in yok sayılması, var olan düzeye birleştirme.
- `suggest` kenar durumu birim testleri: mantıksal, karışık, baştaki sıfırlı ve tarih sütunu; ikinci kimlik adayı; tamamen eksik sütun; `levels` içeriği; uyarı sırası.
- `encode` testleri: sayısal sütunda tarih hücresinin seri sayı olarak kabulü; kimlik ve kullanılmayan sütunların dışlanmasının doğrudan denetimi.
- `encode_ozellik.rs`: `Err` dalının baskın olmadığını gösteren sayaç; sayısal sütunların `starts_with('S')` ile bulunması yerine açık liste.
- Üslup: `tabakali_600`'da `kimlik()` yardımcısı, `HashMap<&str, ()>` yerine `HashSet`, `proptest` sürüm yazımının diğer bağımlılıklarla aynı biçime getirilmesi.
- Kabul edildi, değişiklik gerekmez: kesirli saniyenin `format!` ile çözümlenmesi; 400 sıfırlı "0,000…1" metninin 0'a yuvarlanması.

## 2b-1'den devredilenler (11 Aralık 2026)

Kaynak: 2b-1 görev gözden geçirmeleri ve bütün dal incelemesi (PR #5).

### Proje sahibinin kararı (Karar 3 değişikliği, 2b-2'de yapıldı: bb45fec)

- **Okuma uyarıları sonuç dosyasında:** kullanılan sütunlara (rolü "kullanılmayacak" olmayan) ait okuma uyarıları sonuç dosyasının Uyarılar listesine **tam olarak** girer; kullanılmayan sütunlarınki tek satırlık bir sayı özetiyle geçer. Altın dosyalar bilinçli olarak yenilenir. Gerekçe: sonuç dosyası atamanın denetim kaydıdır; bir hücrenin eksik sayılması atamayı etkiler ve izi dosyada kalmalıdır.

### 2b-2 arayüzünün karşılaması gerekenler

| Konu | Not | Durum |
| --- | --- | --- |
| Yeni kodların Türkçe metinleri | Hata: `SABLON_SURUMU_YENI`, `SABLON_OKUNAMADI`, `PARAMETRELER_OKUNAMADI`, `BICIM_SURUMU_YENI`. Uyarı: `HATALI_BASLIK`, `SONLU_OLMAYAN_ISTATISTIK`. | 2b-2'de yapıldı (a585048) |
| `SABLON_OKUNAMADI` ayrıntısı | serde/UTF-8 iletisi İngilizce ve teknik; ekranda Türkçe başlık + gri teknik ayrıntı olarak gösterilir. | 2b-2'de yapıldı (a585048, 53671c4) |
| Kapsamlı kod eşlemesi | `HataKodu` yalnızca çekirdek kodları + `GECERSIZ_DURUM`; web'e özgü kodlar (`ILETI_GONDERILEMEDI`, `IS_SURUYOR` …) için `HataKodu \| WebKodu` birleşimi. | 2b-2'de yapıldı (a585048) |
| `HATALI_BASLIK.sutun` | 1 tabanlı sütun **numarası**; diğer uyarılarda `sutun` başlık metnidir. | 2b-2'de yapıldı (a585048, 144d447) |
| `kalanKisi` hataları | `BIRDEN_FAZLA_KIMLIK`, `ONDALIK_AYIRICI_BELIRSIZ` vb. arayüz durumudur (Devam pasif + neden), çökme değil. | 2b-2'de yapıldı (f261b8c, c1337b2, 3a788f7) |
| Hüküm | "Küçük fark" hükmü `smd` üzerinden verilir (`smd_isareti` değil; `null` SMD hükme katılmaz). | 2b-2'de yapıldı (7cce22f) |
| `en_iyi_m` gösterimi | Sonlu olmayan/`null` değer "—" (savunmacı biçimlendirme). | 2b-2'de yapıldı (7cce22f, d4326da) |
| Kimlik çakışması | `SablonEslesmesi.kimlik_cakismasi` Bilgiler ekranında gösterilir (geri çekildi / öneri kaldı). | 2b-2'de yapıldı (559a55a) |
| Dosya adı temizleme | Tasarım §6.4 (TS tarafı). | 2b-2'de yapıldı (437c2eb) |

### Ertelenen küçük bulgular (çekirdek/test bakımı)

- `sonlu.rs`: eşlem anahtarı yolu `{anahtar N}` (anahtar metni yok).
- `rerand`: bütün M'ler NaN ise `best_m` `Some(INFINITY)` olabilir; `IlerlemeView` yolu sonlu denetiminden geçmez (`finish` yakalar).
- Testlerde senaryo yapılandırmaları iki yerde (`tests/sonlu.rs`, `tests/altin.rs` ↔ `tests/senaryolar`).
- `sablon_surumu` 0 ve eski sürümler sessizce kabul edilir.
- `tests/sablon_eslestir.rs` `ayarlar_kopyalanir`: varsayılan `MissingMethod` ile zayıf iddia.
- `suggest.rs`: `d < n` kaldırıldıktan sonra boş `{}` bloğu; yalnız "012"/"12" içeren kimlik sütunu kimlik denetiminden önce sabit sütun sayılır (nadir).
- `parse.rs`: `baslik_alti_bolge` adı artık yanıltıcı.
- `HATA_KODLARI` üçüncü elle tutulan liste (22 sayısıyla korunuyor); `sablon_yaz_metni` `ic::json`'dan geçmez (f64 yok; yorum eklenmeli).
- `web/src/wasm-baglama.test.ts` test adı; `crates/wasm/tests/baglama.rs` `kalan_kisi` iki kez çağrılıyor.

## 2b-2'den devredilenler (11 Aralık 2026)

Kaynak: 2b-2 görev gözden geçirmeleri (Görev 1–12), bütün dal incelemesi ve son düzeltme dalgası.
"Ertelenen" maddeler görev gözden geçirmelerinin küçük bulgularıdır; "Karar" maddeleri görevler
sırasında verilen kararlardır (gerekçe ve yanılırsa bedeli). Son düzeltme dalgasında kapanan
maddeler **yapıldı (son dalga)** diye işaretlidir.

### Proje sahibine sorular

- **(a) Renkli kutularda gri kod kontrastı:** gri kod (`ink-2` #6E6E73) `danger-bg` (#FDEDED) üstünde 4,47:1; 12 px metin için AA eşiği 4,5:1. Tasarım §8 `ink-2`'yi şart koşuyor; 2c'deki axe kapısı bu yüzden düşecek. Renkli zeminlerde daha koyu bir belirteç mi kullanılsın? **Karar (12 Aralık 2026):** kod kutunun eş metin renginde, tek aralıklı ve küçük puntoyla; `ink-2` renkli zeminde kullanılmaz — yapıldı (462bf7f).
- **(b) `SAYI_OLMAYAN_DEGER` Bilgiler ekranında gösterilemiyor:** çekirdek bu uyarıyı yalnız kodlama (encode) sırasında üretir, şemaya (`SheetSchema`) koymaz. Tasarım §5.2'deki "3 kişide gelir yerine “bilinmiyor” yazıyor…" örneği bu yüzden atamadan önce çıkamaz (sonuç uyarılarında çıkıyor). Ekran uyarı gelirse gösteriyor; şemaya eklemek çekirdek değişikliğidir. **Karar:** çekirdek okuma sırasında üretir, Bilgiler'de sütunun altında — yapıldı (bed57cd, 2a61608, 88bb614).
- **(c) Metinlerin denetimi:** `OLCUT_YOK`, `RANK_DUSUK`, `TABAKALAMA_KAPALI`, `BIRLESIK_HUCRE` metinleri çekirdeğin davranışından türetildi (`web/src/hatalar.ts`); sözcük seçimini proje sahibi denetlesin.
- **(d) "Ayrıntı" satırının yeri:** hata kutusunda gri "Ayrıntı:" satırı metinle kod arasında; tasarım "kod hemen altında" diyor. Sıra böyle mi kalsın? **Karar:** sıra metin, kod, en altta katlı "Ayrıntı" — yapıldı (462bf7f).
- **(e) `TABAKA_BIRLESTIRILDI` etiketi:** çekirdeğin birleşik tabaka etiketi "Küçük tabakalar" / "Küçük tabakalar + <etiket>" ("tabaka" terimi). Arayüz bunu düz Türkçe cümleye çeviriyor (`birlestirmeMetni`); çekirdek etiketi değişmedi. Çekirdekte de değişsin mi? **Karar:** çekirdek etiketi "Az kişili seçenekler" — yapıldı (c0bc9a4).

### Çekirdek

- Ertelenen (Görev 1): `HataliBaslik`/`YinelenenBaslik` uyarılarının sütuna bağlanmasının doğrudan testi yok; kullanılmayan sütunun yanındaki `BosSatir` test edilmedi.
- Karar (Görev 1): `HATALI_BASLIK`, sütuna 1 tabanlı sütun numarasıyla değil `yeni_ad` ("Sütun X") ile bağlanır (`ParsedSheet` tablonun başladığı sütunu taşımıyor); eşleşmeyen ya da belirsiz olan tam yazılır — güvenli yönde. Yanılırsa bedeli: kullanılmayan bir sütunun hatalı başlığı özetlenmek yerine tam görünür.

### İstemci (Worker ve `wasm-istemci-cekirdek`)

- Ertelenen (Görev 2): `analizKur` sırasında iptal, süren atamayı da durdurur (belgelendi; Görev 8/11'de arayüz açısından denetlenecekti).
- Ertelenen (Görev 2): yeniden açılış zaman aşımından sonra hata kodu `ISTEMCI_KAPALI` değil `BASLATMA_ZAMAN_ASIMI`.
- Ertelenen (Görev 2): `durumBildir` dinleyicileri try/catch ile sarılı değil; geçiş ortasında atan bir arayüz dinleyicisi istemciyi yarım geçişte bırakabilir.
- Ertelenen (Görev 2): aynı nesildeki örtük yeniden kurulum sırasında kullanıcı yeni bir `analizKur` başlatırsa `sablonEslestir` yersiz bir `ANALIZ_YOK` ile reddedilebilir.
- Karar (ön tarama, Görev 3): `indir.ts`'teki `indirmeAdi` 2a deneme ekranı ve e2e'si kalkana (Görev 12) kadar silinmez — dalda test boşluğu olmasın. Bedeli: Görev 12'ye kadar kısa süre ölü kod. (Görev 12'de kaldırıldı.)

### Ekranlar ve model

- Ertelenen (Görev 3): `sayiOkunusu` "1000,5" → "bin,5" doğal değil (`ondalikSorusu` üzerinden ulaşılamaz).
- Ertelenen (Görev 3): `soruEki` rakam ya da parantezle biten başlıklarda "mi"ye düşer; NFC normalleştirmesi yok (Görev 9'da da "Sürüm 2,5" örneğiyle ertelendi).
- Ertelenen (Görev 3): `ondalikSorusu` belirsiz olmayan örnekte `RangeError` atar; çağıran yalnız `Belirsiz` örneklerini vermeli.
- Ertelenen (Görev 3): `sayi-okunusu.ts:319`'da gereksiz koşul.
- Ertelenen (Görev 4): tekrar uyarısı ikinci atamadan sonra "Yeni sayı"ya basılmadan da Gruplar'da görünür (aşağıdaki Görev 10 kararıyla kabul edildi).
- Ertelenen (Görev 4): kimlik sorusu açıkken "Tümü" sorudaki iki sütunu da açar.
- Ertelenen (Görev 4): `sablonKaldir` elle değiştirilmiş grup adlarını sıfırlar.
- Ertelenen (Görev 4): yeniden yüklemeden sonra eskimiş `history.state` konumu kayıt eklemeye düşer.
- Karar (Görev 4): kimlik sorusu yalnız `kimlik_cakismasi.geri_cekildi = true` iken açılır; `false` iken şablonun kimlik sütunu dosyada yok, sorulacak ikinci seçenek yoktur: sütun kimlik kalır ve "gözden geçir" (onay ister) işaretlenir. Yanılırsa bedeli: proje sahibi iki durumda da soru istiyorsa Görev 9 tek düğmeli onay ekler.
- Karar (Görev 4): Bilgiler'de engel varsa (`devamNedeni(d, 2) !== null`) `izinliEnIleri` 2 döner (tasarım §6.3 planın "dosya → 3" kuralını bağlar). Bedeli: yok (daha sıkı).
- Karar (Görev 4): `hashDegisti` yığın konumunu tahmin etmez; konum `history.state`'e yazılır ve `popstate`'te okunur (tasarım §5.0 "geçmiş her zaman adım sırasını izler"). Bedeli: biraz ek kod.
- Karar (Görev 4): boş birleştirmeli şablon sütununda "Ayrı tut" geri alınabilsin diye şemanın `rare_merge` önerisine düşülür. Bedeli: yok.
- Ertelenen (Görev 5): iki düzeyli bilgide hüküm ile Love eşiği |SMD| ≈ 0,1'de 1 ulp farkla ayrışabilir.
- Ertelenen (Görev 5): `sayiBicim` |x| ≥ 1e21'de üstel yazar.
- Karar (Görev 5): eksik göstergesi satırının açıklaması "Bu bilgisi boş olan kişiler <grup> grubunda biraz daha fazla (%a / %b)." kabul edildi (tasarım sessiz). Bedeli: yalnız sözcük değişikliği.
- Karar (Görev 5): `TABAKA_BIRLESTIRILDI` metni her tabaka bilgisine eklenir (uyarı tek bir bilgiye bağlı değil; etiketler tabaka birleşimleri). Yanılırsa bedeli: birden çok tabaka bilgisinde cümle yinelenir.
- Ertelenen (Görev 6): `durumRef` çizim sırasında yazılıyor; Worker çizim sırasında oluşturuluyor (modül önbelleği ikinciyi engelliyor); anahtar topuzu `bg-white`. ("Yeniden yüklemeden yazılan `#deneme` yok sayılır" maddesi `#deneme` Görev 12'de kalktığı için geçersiz.)
- Ertelenen (Görev 6): `Anahtar` erişilebilir adsız kullanılabiliyor — **yapıldı (son dalga):** `etiket` ya da `etiketKimligi` tip düzeyinde zorunlu.
- Ertelenen (Görev 7): tekil `TABAKA_BIRLESTIRILDI` cümlesinde "birlikte" boşta kalıyor; `ONDALIK_AYIRICI_BELIRSIZ` özel metni ile genel metni tutarsız.
- Ertelenen (Görev 7): "Ayrıntı" satırının yeri (yukarıda soru d).
- Karar (Görev 7): metinle ilgili küçük bulgular 4–8 aynı turda düzeltildi (hepsi `hatalar.ts`'teki kullanıcı metni; 8. madde "r, K, N" gibi istatistik simgelerini ekrandan uzak tutar). Bedeli: yok.
- Ertelenen (Görev 8): başlık satırı alanından ayrılırken (blur) çift onay olasılığı; bildirim `main` içinde.
- Ertelenen (Görev 8): pencere düzeyinde `dragover`/`drop` engellemesi metin sürüklemesini de engelliyordu — **yapıldı (son dalga):** yalnız `Files` taşıyan sürüklemeler engellenir.
- Ertelenen (Görev 8): eşleştirme başarısız olunca grup adları, hassasiyet ve eksik yöntemi sıfırlanır.
- Karar (Görev 8): şablon eşleştirilirken Devam pasif ("Ayarlar eşleştiriliyor…"); eşleşme başarısızsa ✓ satırı şablonun kullanılacağını söylemez. Bedeli: küçük.
- Karar (Görev 8): pencere düzeyinde `dragover`/`drop` engellenir (alan dışına bırakılan dosya `file://` sayfasını terk ettirip bütün durumu kaybettiriyordu). Bedeli: küçük.
- Karar (Görev 8): Dosya ekranındaki okuma iptali için ayrı metin "İptal edildi." (`OKUMA_IPTAL_EDILDI`); tasarım §5.4 cümlesi atama iptali içindir. Bedeli: yok.
- Ertelenen (Görev 9): okuma mantığı Bilgiler ile `ondalikSorusu` arasında yinelenmiş; yedek soru sabit yazılmış ve test edilmemiş.
- Ertelenen (Görev 9): çelişki kutusunda "bu bilgiyi kapatın" yoktu — **yapıldı (son dalga):** kutu Devam nedeniyle aynı öneriyi taşır.
- Ertelenen (Görev 9): `baslikSoruEki` "Sürüm 2,5" gibi başlıklarda.
- Ertelenen (Görev 9): "değiştir"/"seç" bağlantılarında `aria-expanded`/`aria-controls` yok; seçim listesi pencere odağı kaybolunca kapanır.
- Karar (Görev 9): `SAYI_OLMAYAN_DEGER` Bilgiler'de kullanılamaz (yukarıda soru b). Bedeli: tasarımdaki örnek ileti atamadan önce görünmez (sonuç uyarılarında görünür).
- Karar (Görev 9): şablon bandının "yeni" sayısını fazla sayması (küçük bulgu 1) aynı turda düzeltildi — kullanıcıya görünen sayı yanlıştı. Bedeli: yok.
- Ertelenen (Görev 10): çekirdek hata bandı ayar değişince de kalıyor; boş kişi sayısı `NaN` olarak tutuluyor.
- Ertelenen (Görev 10): `hataNesnesi` üç kopya — **yapıldı (son dalga):** `hatalar.ts`'te tek tanım.
- Karar (Görev 10): Devam'ın "Hazırlanıyor…"da takılması (hazır olayı abonelikten önce gelirse) ve atama yanıtı çözülemeyince 4. adımda takılma düzeltmeye yükseltildi; geçerli ad alanındaki `aria-invalid`/kırmızı kenar da aynı turda. Bedeli: küçük.
- Karar (Görev 10): ikinci atamadan sonra tekrar uyarısı Gruplar'da da gösterilir (yalnız "Yeni sayı"dan sonra değil): aynı uyarı orada da geçerli; proje sahibinin kuralı yalnız "Yeni sayı"nın tetiklemesini istiyordu. Yanılırsa bedeli: bir fazla uyarı gösterimi.
- Ertelenen (Görev 10 → son dalga): Dosya ekranında `yenidenBaslatiliyor` için abone-sonra-oku yarışı — **yapıldı (son dalga):** abone olunca değer yeniden okunur (Gruplar gibi).
- Ertelenen (Görev 11): `hataNesnesi`/`durduruluyor` yinelemesi — **yapıldı (son dalga):** `hatalar.ts` `hataNesnesi`, `durum.ts` `calismaSuruyor`.
- Ertelenen (Görev 11): geri ile iptalden sonra ileri gidilince eski sonuç görünür (modelle tutarlı).
- Ertelenen (Görev 11): tabaka çöktüğünde yedek birleştirme cümlesi ile `TABAKALAMA_KAPALI` yan yana; ikisi de sütunu adlandırmadan "bu bilgi" diyor.
- Karar (Görev 11): eksen sınırı birim testi ve Love katlamasının klavye e2e'si (küçük bulgu 3), `aria-controls` ve Vazgeç'ten sonra odağın "Yeni dosyayla başla"ya dönmesi (küçük bulgu 4) aynı turda — erişilebilirlik ve tasarım maddeleri. Bedeli: küçük.
- Ertelenen (Görev 12): adım 4 sürerken adrese `#adim-5` yazılırsa geçmiş [1,2,3,4,3] olur (bir fazla Geri); geri sarıldıktan sonra İleri sessizce yeniden geri sarar (History API sınırı).
- Karar (Görev 12): yazılan adresin yönlendirmesi yinelenen geçmiş kaydı bırakmaz (`gecmis.ts`, tasarım §5.0 bağlar; proje sahibine sormaya gerek yok) + Gruplar'da yazılan `#adim-5`'ten sonra Geri'nin Bilgiler'e gittiğini denetleyen e2e. Bedeli: küçük.
- Karar (Görev 12): ölü `analiz` protokol yolu kaldırıldı (testler `analizKur`/`incele`'ye geçti); kurulum iptali testinde aşama tıklama dinleyicisinin içinde kaydedilir.

### Testler

- Ertelenen (Görev 2): "son istek kazanır" birim testi zayıf.
- Ertelenen (Görev 3): "999 milyar" testinde soru eki denetimi yok; testte saat dilimi geri yüklenmiyor.
- Karar (Görev 3): Görev 3 için e2e ve `ci:yerel` koşulmadı — yeni modüllerin henüz kullanıcısı yoktu (birim testleri ve `tsc` koştu). Yanılırsa bedeli: yok, sonraki görevler e2e koştu.
- Ertelenen (Görev 4): yazılan adres için `replaceState` damgalaması test edilmedi.
- Ertelenen (Görev 5): birden çok `TABAKA_BIRLESTIRILDI`'nin birleştirilmesi test edilmedi.
- Ertelenen (Görev 8): e2e boşlukları: Space tuşu, zayıf sayfa değişikliği denetimi; eşleştirme hatası testinin ikinci yarısı zayıf. ("Başka dosya" tıklaması **yapıldı (son dalga):** onay e2e'si düğmeye tıklayıp dosya seçme penceresini açar.)
- Ertelenen (Görev 9): testte `MutationObserver` birikmesi.
- Ertelenen (Görev 10): RF2 (eski sayım sonucunu atma) dalı e2e'de çalışmıyor; pano yokken "Kopyala" test edilmedi; `kalanKisi` hata/IPTAL yollarının birim testi yok.
- Ertelenen (Görev 12): hareketi azaltma anahtarı testindeki `getAnimations` denetimi zayıf olabilir.
- Son dalga: `|SMD| ≥ 0,1` açıklamasının e2e'si eklendi (`web/e2e/sonuc.spec.ts`, sentetik 20 kişilik dosya) — **yapıldı (son dalga).**

### 2c'ye

- **Love grafiği eksen etiketleri (proje sahibi, 12 Aralık 2026):** eksen genişlediğinde (|SMD| > 0,2) "−0,1 0 0,1" etiketleri sıkışıyor. Etiket adımı eksen aralığına göre seçilsin (0,1 / 0,2 / 0,5) ve komşu etiketler arasında en az bir mesafe şartı olsun; şart sağlanmıyorsa etiket atlanır. — **Yapıldı (Task 7: 5746c0d, f0d9042, f72b92c):** adımlar 0,1/0,2/0,5/1/2/5; komşu etiketler en az 40 px; sığmazsa yedek −r/0/r; tek "0" etiketiyle kalmaz. Kanıt: çakışmazlık e2e testi.

- Worker'ın hazır olma süresi ölçümü 2a deneme ekranıyla kalktı; 2c ölçüp kaydetmeli (`docs/faz2-kontrol-listesi.md`). — **Yapıldı (Task 2: 0e4eebd):** `web/e2e/olcum.spec.ts` her e2e koşusunda üç motorda ölçer.
- Firefox'ta 600 sn'lik çekim iptali testinin CI süresi (Görev 12). — **Yapıldı (Task 9, ölçüm; bölme gerekmedi):** son üç CI koşusunda (48958687426 main, 48955001142 faz2b2 PR, 48954996135 faz2b2 push) `ci` işi 14 dk 16 sn, 11 dk 05 sn ve 13 dk 41 sn sürdü; 45 dakikalık sınırın %70'inin (31,5 dk) çok altında, en çoğu %32. Firefox'taki `akis.spec.ts:121` uzun iptal testi 1,3 dk, 58,0 sn, 1,2 dk; kurulum aşaması iptali (`akis.spec.ts:163`) 12,6 sn, 8,8 sn, 10,6 sn. Bölme eşiği aşılmadığından test olduğu gibi kaldı. faz2c'nin eklediği testlerle (bayt eşitliği, kontrast, ölçüm) PR #7'nin `ci` işi 16 dk 40 sn (PR koşusu) ve 14 dk 27 sn (push koşusu) sürdü; sınırın %70'inin altında, bölme gerekmedi (`docs/faz2-kapi.md`).
- Bilgiler'deki `ArrowDown` klavye dalı yalnız Linux CI'da koşuyor (Görev 9). — **Yapıldı (Task 9, kanıt):** üç CI koşusunda da Linux'ta koştu ve geçti: `bilgiler.spec.ts:287` "kimlik seçim listesi klavyeyle gezilir: oklar seçer…" ve `bilgiler.spec.ts:321`; ayrıca `akis.spec.ts:401` "klavyeyle tam akış". Örnek log satırı (koşu 48958687426): `✓ 20 [chromium] › e2e/bilgiler.spec.ts:287:1 › kimlik seçim listesi klavyeyle gezilir …` (firefox ve webkit de listelenir).
- Sabit sayısal tam eşitlik → 2c'de kaynakta düzeltildi (Task 8, 59949f7, `fix(core): sayısal özet kaydırılmış ortalamayla; sabit sütunda SS tam 0`): denge raporunun ortalaması `x0 + Σ(x − x0)/n`; sabit sütunda ortalama birebir değer, SS tam 0, "Herkeste aynı" tam eşitlikle görünür. Altın `1c-tabakali_600` Puan SMD/p son basamakları bilerek yenilendi.
- Gri kod kontrastı axe kapısında düşecek (yukarıda soru a). — Yapıldı (Task 5: e03c619, f9cdf71; 462bf7f kod rengi; tohumlar f72b92c içinde sabitlendi): kod kutunun eş metin renginde olduğundan axe `color-contrast` kapısı iki temada, bütün kutulu ekranlarda ihlalsiz geçti.

## v0.3.0 sonrası (16 Aralık 2026)

- **Yerel derleme CI ile bayt bayt aynı değil.** Aynı commit'ten (`dbe41f4` dolayı) yerelde derlenen `equiset-v0.3.0.html` 2.673.905 bayt, CI yapıtı 2.672.386 bayt çıktı; SHA-256'lar farklı. Kılavuz görselleri bu yüzden yerel derlemeyle değil, yayımlanan dosyayla alınır. Farkın yeri henüz incelenmedi. Olası neden: WASM ikilisine gömülü mutlak dosya yolları (`/Users/…` ile `/home/runner/…`; panik iletileri ve hata ayıklama bilgisi) ve wasm-pack/wasm-opt sürüm farkı. Denenecek: `RUSTFLAGS="--remap-path-prefix=$PWD=. --remap-path-prefix=$HOME/.cargo=cargo"` ile her iki ortamda derleyip WASM'ları ve HTML'leri karşılaştırmak; kalan fark varsa base64'ten çözülen WASM üzerinde `wasm-objdump`/bayt farkıyla bölümü bulmak. Kapsam: proje sahibinin kararıyla şimdi çözülmeyecek (kılavuz işinin dışında).
