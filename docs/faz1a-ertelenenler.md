# Faz 1a'dan ertelenen bulgular (1b planına girdi)

Faz 1a'nın görev ve dal gözden geçirmelerinde bulunan, birleştirmeyi engellemeyen ama sonraki fazlarda ele alınması gereken maddeler. Kaynak: `faz1a` dalının görev başına ve bütün dal gözden geçirmeleri (10 Aralık 2026). "Ne zaman" sütunu genel gözden geçirmenin önerisidir.

## 1b'de yapılacaklar

| Konu | Yer | Ne yapılmalı |
| --- | --- | --- |
| Eksik tabaka değeri | `encode/matrix.rs`, 1b tabakalama testleri | `MeanIndicator`'da tabaka sütunu eksik olan kişinin "Eksik" tabakasına girdiği, tabakalama testlerinde de sınanmalı (encode düzeyinde test var). |
| `allow(dead_code)` | `rng.rs` | 1b `uretec`/`aralikli`'yi kullanmaya başlayınca kaldırılmalı. |
| İl dağılımı | `tabakali-600.xlsx` | 240 / 210 / 120 / 24 / 6 sayıları 1b tabakalama testlerinde doğrulanmalı. |
| K × N boyut sınırı | `encode` / `Allocator::new` | Çok düzeyli bir sütun kategorik seçilirse matris çok büyüyebilir (WASM bellek sınırı). Bir üst sınır ve tipli hata düşünülmeli. |
| r < K uyarısı | 1b `Allocator` | rank(V) < K olduğunda (değişkenler birbirini belirliyor ya da tabaka içinde sabit) `OLCUT_YOK`'tan (r = 0) ayrı bir uyarı kodu verilmeli; ayrıntıda r, K ve mümkünse düşen yönlere katkı veren sütunlar. |

## Yapılandırma dosyadan yüklenmeden önce (1c / Faz 2)

| Konu | Yer | Ne yapılmalı |
| --- | --- | --- |
| Zincirleme ve çakışan birleştirmeler | `encode/levels.rs` | A→B ve B→C gibi zincirler ya da aynı düzeyin iki birleştirmede geçmesi doğrulanmıyor. Arayüz bunları üretmez; elle düzenlenmiş JSON üretebilir. `GECERSIZ_YAPILANDIRMA` ile reddedilmeli. |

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
| Sayısal veride `-0.0` | `schema/value.rs` | Düzey anahtarında `-0` = `0` yapıldı; sayısal değerde `-0.0` korunuyor. Gidiş-dönüşte bir yazıcı/okuyucu normalleştirirse bit eşitliği bozulabilir; `interpret`'te `value + 0.0` ile normalleştirilmeli. |
| ISO tarih biçimleri | `schema/value.rs` | `Z`, saat dilimi, boşluk ayırıcı ve saniyesiz `HH:MM` metne düşüyor; calamine bunları üretmiyor, ama belgelenmeli. |
| `DateTimeIso` geri dönüşü | `schema/value.rs` | Çözümlenemeyen `DateTimeIso` metni kırpılmadan `Text` oluyor; `.trim()` eklenmeli. |
| Çalışma kitabı oluşturulma zamanı | `io/write.rs`, sonuç dosyası yazıcısı | rust_xlsxwriter belge özelliklerine varsayılan olarak o anki saati yazar; `DocProperties::set_creation_datetime` `created_at_unix_ms`'ten ayarlanmalı (Faz 0 `export` bunu zaten yapıyor; sonuç dosyası yazıcısında da korunmalı) ve "aynı girdi aynı bayt" testiyle sabitlenmeli. |

## İstenirse (davranış doğru, kapsam ya da üslup)

- Proje sahibinin hazırlayacağı `birlesik-hucreler.xls` / `.xlsb` ile xls ve xlsb birleştirme dallarının ve `OKUNAMADI` eşlemesinin sınanması.
- `levels.rs` test kapsamı: Diğer/Eksik yeniden sıralamasından sonra `counts`/`assignment`, sayıca ilk olan "Eksik", nadir öneride "Eksik"in yok sayılması, var olan düzeye birleştirme.
- `suggest` kenar durumu birim testleri: mantıksal, karışık, baştaki sıfırlı ve tarih sütunu; ikinci kimlik adayı; tamamen eksik sütun; `levels` içeriği; uyarı sırası.
- `encode` testleri: sayısal sütunda tarih hücresinin seri sayı olarak kabulü; kimlik ve kullanılmayan sütunların dışlanmasının doğrudan denetimi.
- `encode_ozellik.rs`: `Err` dalının baskın olmadığını gösteren sayaç; sayısal sütunların `starts_with('S')` ile bulunması yerine açık liste.
- Üslup: `tabakali_600`'da `kimlik()` yardımcısı, `HashMap<&str, ()>` yerine `HashSet`, `proptest` sürüm yazımının diğer bağımlılıklarla aynı biçime getirilmesi.
- Kabul edildi, değişiklik gerekmez: kesirli saniyenin `format!` ile çözümlenmesi; 400 sıfırlı "0,000…1" metninin 0'a yuvarlanması.
