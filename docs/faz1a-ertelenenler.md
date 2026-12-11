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
| Hücre/başlık uzunluğu | girdi çözümleme | 32.767 UTF-16 birimini aşan girdi hücre ve başlıkları çözümleme sırasında denetlenmeli; böylece `sonuc_yaz` başarılı bir ayırmadan sonra hata veremez. **2a'da yapıldı (04af388):** çözümleme `HUCRE_COK_UZUN` ile durur. |
| Seyrek kategorik ölçümü | `docs/faz1-performans.md`, bench | Seyrek kategorik içeren bir yapılandırma performans belgesine ve bench'e eklenmeli. **Faz 2'ye kaldı.** |

## Faz 2'de kaldırılacak

| Konu | Yer | Ne yapılmalı |
| --- | --- | --- |
| Faz 0 `export` | `io/write.rs` | Yalnızca prototip; Faz 2'de kaldırılacak (proje sahibinin kararı, 10 Aralık 2026). Tek yazma yolu `sonuc_yaz` (1c'de eklendi, 881f3e1). **2a'da kaldırıldı (44c90f0):** `export`, `ExportMeta`, `SHEET_PREVIEW`, `SHEET_PARAMS`, WASM `exportXlsx` ve protokoldeki `disaAktar` silindi. |

## Faz 2'de uyarılar arayüzde gösterilmeden önce

| Konu | Yer | Ne yapılmalı |
| --- | --- | --- |
| Boş sayılan satırdaki hata hücresi | `io/parse.rs` | `HATALI_HUCRE`, sonradan boş satır olarak atlanan satırları da listeleyebiliyor. Yalnızca tutulan satırlar yazılmalı. |
| Başlık satırında hata hücresi | `io/parse.rs` | "Sütun X" adıyla sessizce geçiyor; uyarı verilebilir. |
| `BIRLESIK_HUCRE` sayısı | `io/parse.rs` | Aralığın tamamen dışındaki bölgeleri de sayıyor; yalnızca gösterilen sayıyı şişirir. |
| Sütun uyuşmazlığı ayrıntısı | `encode/matrix.rs` | `SUTUN_YAPILANDIRMASI_UYUMSUZ` ayrıntısı 0 tabanlı sıra gösteriyor; beklenen ve bulunan başlık adı ile 1 tabanlı konum gösterilmeli. |
| Yinelenen kimlik | `schema/suggest.rs` | Yinelenen kimlik tespiti `level_key` kullandığı için "012" ile "12" aynı kimlik sayılıyor; kimlik sütununda kırpılmış ham metin kullanılmalı. |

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
