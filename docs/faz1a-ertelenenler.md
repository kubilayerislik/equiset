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
| Seyrek kategorik ölçümü | `docs/faz1-performans.md`, bench | Seyrek kategorik içeren bir yapılandırma performans belgesine ve bench'e eklenmeli. **Faz 2'ye kaldı.** |

## 2b'ye devredilenler (2a final incelemesi)

Kaynak: `faz2a` dalının bütün dal gözden geçirmesi (11 Aralık 2026). 2a'da bilerek bırakılan, 2b'nin ele alması gereken maddeler.

| Konu | Yer | Not |
| --- | --- | --- |
| Analiz ve atayıcı kurulumu iptal edilemez | `web/src/worker.ts` (`analiz`, `new Atayici`), `web/src/App.tsx` | 20.000 × 100 girdide `analyzeSheet` ve `Atayici` kurulumu ~3–6 sn sürer ve tek parça çalışır; iptal yalnızca çekim dilimleri arasında işlenir. 2b ya kurulumu dilimlemeli ya da kurulum sırasında iptali (ör. Worker'ı sonlandırıp yeniden açarak) sağlamalı. |
| NaN/∞ JSON'da `null`, TS tipi `number` | `crates/core` (`BalanceReport`, `KriterOzeti` vb. `f64` alanları), `web/src/tipler/cekirdek/` | `serde_json` sonlu olmayan `f64`'ü `null` yazar; ts-rs ile üretilen tipler bu alanları `number` gösterir. 2b `rapor`u ayrıştırmadan önce çözülmeli: ilgili alanlarda `#[ts(type = "number \| null")]` ya da sonlu olmayan değeri açıkça kodlayan bir serileştirici. **2b-1'de yapıldı (fee8b4e, sınır `null` düzeltmesi b0cfc87).** |
| Arayüzde sabit hata metni | `web/src/App.tsx` (`ornekAtama`: "Dosyada veri içeren bir sayfa bulunamadı.") | İleti `hatalar.ts`'ten gelmiyor. Geçici ekran 2b'de değişirken tüm iletiler `hatalar.ts`'e taşınmalı. |
| Playwright koşuları cargo gerektirir | `web/e2e/genel-kurulum.ts` | `globalSetup` iptal girdisini her koşuda `cargo run -p equiset-testdata-gen -- --iptal-girdisi` ile üretir; Rust araç zinciri olmadan e2e çalışmaz. Üretilen dosyanın anahtara (testdata-gen sürümü) göre önbelleğe alınması düşünülmeli. |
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
