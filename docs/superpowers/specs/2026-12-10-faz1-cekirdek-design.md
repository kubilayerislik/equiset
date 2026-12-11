# Faz 1: Rust çekirdeği — tasarım

Tarih: 10 Aralık 2026 · Kaynak: `docs/plan.md` (Karar 1 ve Karar 2, 9 Aralık 2026), `docs/kilavuz.md`, Faz 0 tasarımı (`2026-12-09-faz0-iskelet-design.md`)

Bu belgede "(benim kararım)" ile işaretli maddeler proje sahibinin değil, tasarımı yazanın önerisidir; proje sahibi düzeltebilir. İşaretsiz maddeler plandan, kararlardan ya da bu tasarım konuşmasında proje sahibinin verdiği yanıtlardan gelir.

## 1. Amaç ve neden

Faz 1, aracın bütün hesabını `crates/core` içinde, saf Rust olarak kurar: dosyayı okur, sütun türlerini önerir, değişkenleri kodlar, tabakaları paylaştırır, Mahalanobis ölçütüyle yeniden rastgeleler, denge raporunu çıkarır ve üç sayfalı sonuç Excel'ini yazar. Faz 2'de WASM katmanı bu çekirdeği ince bir bağlamayla saracak; Faz 4'teki analiz modu ise atamayı yalnızca sonuç dosyasından, aynı çekirdek koduyla yeniden üretecek.

Bu yüzden Faz 1'in iki temel sözü vardır:

1. **Doğruluk:** yöntem Karar 1 ve Karar 2'yi birebir uygular; istatistikler R ile 1e-9 toleransla aynıdır; kabul oranı kuramsal değere uyar.
2. **Yeniden üretilebilirlik:** aynı girdi baytları + aynı yapılandırma + aynı tohum + aynı sürüm, bit düzeyinde aynı atamayı ve aynı sonuç dosyasını verir. Sonuç dosyası da atamayı yeniden üretmeye tek başına yeter.

## 2. Hedefler, hedef dışı olanlar, anti-hedefler

**Hedefler**

- `io::read` + `schema`: xlsx, xls, xlsb, ods okuma; sayfa ve başlık satırı seçimi; sütun türü önerisi; metin olarak saklanmış sayılar, ondalık virgül, tarih sütunları, yinelenen kimlik.
- `encode`: kukla değişkenler (L düzey → L−1), %5 altı nadir düzeyler için "Diğer" önerisi, iki eksik veri yöntemi.
- `strata`: Karar 2'deki iki aşamalı paylaştırma.
- `rerand`: tabaka içinde Fisher–Yates, Karar 1'deki ölçüt, kabul döngüsü; `new → step(n) → finish()` biçiminde adım adım ilerleyen, ilerleme bildiren bir Allocator.
- `balance`: SMD, Welch t, ki-kare, Fisher kesin testi, permütasyon p-değeri.
- `io::write` + `params`: Atama, Denge raporu, Parametreler sayfalı xlsx.
- `validation/` altında R betikleri ve depoya işlenmiş beklenen değerler; R'ı koşan ayrı CI işi.
- `docs/kilavuz.md` 6. bölümünün (sonuç dosyası) Faz 1'de belli olan kısmı.

**Hedef dışı (Faz 1)**

- WASM bağlamaları, Worker protokolü, arayüz (Faz 2).
- Analiz modu ve randomizasyon testi (Faz 4). Ancak Faz 1'in sonuç dosyası biçimi analiz modunun ihtiyacını karşılar (bkz. 5.8).
- Değişken ağırlıkları, alt kümenin listeyi temsil etmesi, ikiden fazla grup (v2).
- Kesilen işin kaydedilip başka bir oturumda sürdürülmesi (bkz. 4.2).

**Anti-hedefler (çalışsa bile başarısızlık sayılır)**

- Yerel derlemeyle WASM derlemesinin aynı tohumla farklı atama verebilmesi.
- Sonuç dosyasından atamanın yeniden üretilememesi (hücre türlerinin gidiş-dönüşte değişmesi gibi).
- Bir tabakaya kişi sayısından fazla kontenjan düşmesi ya da grup toplamlarının tutmaması.
- Çekirdekte `panic` ile sonlanan bir kullanıcı girdisi yolu.
- Atamanın kullanıcıya "beğenene kadar yeniden çalıştır" kolaylığı sağlayan bir API (ör. "sonraki kabul edilen atamayı ver").

## 3. Kısıtlar

- `crates/core` WASM'a bağımlı değildir (`scripts/check-core-deps.sh` geçerli kalır). Ağ ve dosya sistemi erişimi yoktur; girdi bayt dizisidir, zaman damgası dışarıdan verilir.
- `panic` yerine `thiserror` ile tipli hata. Her hata ve uyarının kalıcı bir kodu (`kod()`) ve yapılandırılmış ayrıntısı vardır; Türkçe mesaj eşlemesi arayüzde yapılır.
- Paralellik yok; toplama sırası belgelenmiş ve sabit; bağımlılık sürümleri `Cargo.lock` ile kilitli. `rand_chacha`, `libm`, `calamine`, `rust_xlsxwriter` yükseltmeleri altın dosya ve tekrar üretilebilirlik testleri geçmeden birleştirilmez.
- Kütüphaneler: calamine, rust_xlsxwriter, rand_chacha, sha2, serde, thiserror; testlerde proptest (criterion kullanılmadı; ölçüm `examples/performans.rs`, bkz. 6.6). statrs için bkz. 5.1. nalgebra kullanılmadı (Jacobi, 5.1-6).
- Gerçek katılımcı verisi depoya girmez; testler `testdata/` altındaki sentetik dosyalarla yapılır.
- Arayüz metinleri Türkçedir; çekirdeğin ürettiği sayfa adları, sütun başlıkları ve etiketler de Türkçedir.

## 4. Yaklaşımlar ve seçimler

### 4.1 İş bölümü ve sıra

| Yaklaşım | Artı | Eksi |
| --- | --- | --- |
| A) Veri akışı sırasıyla: 1a okuma+şema+kodlama → 1b tabakalama+yeniden rastgeleleme → 1c rapor+yazma+parametreler | Her alt plan öncekinin gerçek çıktısını kullanır | En riskli kısım (χ² uyumu, R eşleşmesi) geç sınanır; 1b, 1a bitmeden başlayamaz |
| B) Önce istatistik: tabakalama+rerand+rapor sentetik matrislerle → okuma+şema+kodlama → yazma | Çıkış kapısının en zor maddeleri en önce kapanır | Uçtan uca yol en sonda birleşir |
| **C) A'nın sırası, ama 1a'nın ilk görevi ortak tipleri sabitlemek; R altyapısı 1b'de** | Sıra korunur; 1b sentetik matrislerle 1a'yı beklemeden başlayabilir; istatistik riski ikinci adımda kapanır | Ortak tiplerin erken sabitlenmesi gerekir |

**Seçilen: C** (proje sahibi seçti). Alt planlar için bkz. 7.

### 4.2 Allocator'ın kesilip sürdürülmesi

| Yaklaşım | Artı | Eksi |
| --- | --- | --- |
| **A) Yalnızca bellek içinde: `step(n)` döner, sonraki çağrı kaldığı yerden sürer; iptal edilen iş baştan başlar** | Basit; durum biçimi sürüme bağlı değil | Sekme kapanırsa iş kaybolur (atama birkaç saniye sürdüğü için önemsiz) |
| B) Serileştirilebilir ara durum | Kapanan oturum sürdürülebilir | Ek biçim, ek test, sürüm bağımlılığı |

**Seçilen: A** (proje sahibi seçti).

### 4.3 Atama sayfasının içeriği

| Yaklaşım | Artı | Eksi |
| --- | --- | --- |
| **A) Girdinin bütün sütunları özgün sırasıyla + Grup, Tabaka, Atanmama nedeni** | Analiz modu yalnızca sonuç dosyasıyla çalışır; kullanıcı tek dosya saklar | Ham hücre türlerinin birebir geri yazılması ve gidiş-dönüş testi gerekir |
| B) Yalnızca Kimlik, Grup, Tabaka | Küçük dosya; katılımcı verisi kopyalanmaz | Analizde özgün girdi dosyası da gerekir |

**Seçilen: A** (proje sahibi seçti).

### 4.4 R doğrulamasının çalışma biçimi

| Yaklaşım | Artı | Eksi |
| --- | --- | --- |
| Yalnızca yerel üretim, betik özeti denetimi | CI hızlı | Girdi ya da R değişince eskime yakalanmaz |
| Her CI çalışmasında R | Kayma olmaz | Her çalışmaya R kurulumu |
| **Yerel üretim + betik ve girdi özetleri denetimi + yalnızca gerektiğinde koşan ayrı R işi** | İkisinin iyi yanı | İki iş tanımı |

**Seçilen: üçüncüsü** (proje sahibinin önerisi). Ayrıntı 6.4'te.

## 5. Tasarım

### 5.1 Belirlenimcilik kuralları

Bunlar bütün modüller için bağlayıcıdır.

1. **Rastgelelik.** Tek kaynak `rand_chacha::ChaCha20Rng`. Tohum `u64`'tür; 32 baytlık anahtar, tohumun küçük-endian 8 baytı + 24 sıfır bayt olarak açıkça kurulur (`seed_from_u64`'ün iç genişletmesine güvenilmez). *(benim kararım)* Ayrı amaçlar ayrı akışlar (`set_stream`) kullanır, böylece birindeki değişiklik diğerini kaydırmaz:
   - akış 0: atama çekimleri (Fisher–Yates);
   - akış 1: Karar 2'deki eşitlik bozmaları;
   - akış 2: denge raporundaki permütasyon p-değerleri.
2. **Aralıklı tamsayı.** `0..n` aralığında tamsayı, `next_u64` üzerinden reddetmeli örneklemeyle üretilir (Lemire yöntemi; algoritma kodda belgelenir ve birim testle sabitlenir). `rand`'ın `gen_range`/`shuffle` işlevleri kullanılmaz; sürümler arasında algoritmaları değişebilir. *(benim kararım)*
3. **Kayan nokta.** Atamayı ya da sonuç dosyasını etkileyen her hesapta yalnızca IEEE-754'ün tam yuvarlanan işlemleri (+ − × ÷ √) ve `libm` crate'inin işlevleri kullanılır. Rust'ın `f64::ln`, `exp`, `powf`, `hypot` gibi yöntemleri yerelde işletim sisteminin matematik kütüphanesine, `wasm32`'de başka bir uygulamaya gider ve son basamakta farklı sonuç verebilir; çekirdekte bunlar yasaktır (Clippy `disallowed_methods` ile denetlenir). Derleyici bayrağıyla FMA birleştirmesi açılmaz. *(benim kararım)*
4. **Özel işlevler.** χ² yüzdeliği (a), χ² ve t dağılım işlevleri, log-gamma ve hipergeometrik olasılıklar çekirdekteki `math` modülünde, `libm` üzerine yazılır. statrs, iç hesaplarında `std` yöntemlerini kullandığı için çekirdeğin normal bağımlılığı olmaz; yalnızca geliştirme bağımlılığı olarak çapraz kontrolde kullanılır. (Planın kütüphane listesinden sapma; proje sahibi onayladı, 10 Aralık 2026. Her işlev R ile 1e-9 toleransla doğrulanır; kesin kural saf göreli 1e-9 ve R < 1e-12 olasılıklarda Rust < 1e-12'dir, bkz. 6.4.)
5. **Toplama sırası.** Bütün toplamlar belgelenmiş sabit sırada yapılır: tabakalar tabaka sırasında (5.4), kişiler ilgili dizideki sırada, sütunlar sütun sırasında. Kahan toplaması gibi sırayı değiştiren iyileştirmeler yapılmaz.
6. **Doğrusal cebir.** V'nin ayrışımı yalnızca bir kez (çekim döngüsünden önce) yapılır. Kullanılan nalgebra yolunun (simetrik özdeğer ya da SVD) 3. kurala uyduğu, yani `hypot` gibi `std` aşkın işlevleri çağırmadığı derleyici tarafından doğrulanır; uymuyorsa yalnızca + − × ÷ √ kullanan döngüsel Jacobi özdeğer ayrışımı çekirdekte yazılır (K en fazla birkaç yüz olduğu için yeterince hızlıdır).
   **Karar:** nalgebra kullanılmadı; çekirdekte `linalg` modülünde döngüsel Jacobi yazıldı. *(1b planında karara bağlandı)* Süpürme satır öncelikli (p < q) sırayla yapılır; |a_pq| ≤ 1e-300 olan çift atlanır; dış köşegen kareleri toplamı off² ≤ (1e-15)² · Σ a_ii² olunca durulur; 100 süpürmede yakınsamazsa `IC_HATA`. Özdeğerler azalan sırada döner (eşitlikte kararlı sıralama).
7. **Saat yok.** Çalıştırma zamanı yapılandırmanın parçasıdır (`created_at_unix_ms`); çekirdek saati okumaz.

### 5.2 Ortak tipler (1a'nın ilk görevi)

Kesin alan adları derleyiciye bırakılmıştır; aşağıdaki yapı bağlayıcıdır. Bütün tipler `serde` ile serileşir (Faz 2'de tsify aynaları `crates/wasm`'da yazılır, Faz 0'daki gibi).

```text
AllocationConfig {
  input_name: String,             // Parametreler sayfasına yazılır
  sheet: String,
  header_row: u32,                // Excel satır numarası, 1'den başlar
  columns: Vec<ColumnSpec>,       // girdi sütun sırasıyla, her sütun için bir kayıt
  n_t: u32, n_c: u32,
  group_labels: (String, String), // varsayılan ("Deney", "Kontrol")
  p_a: AcceptanceProb,            // P05 | P01 | P001 (serde'de "0.05" | "0.01" | "0.001")
  missing: MissingMethod,         // MeanIndicator (varsayılan) | ExcludeRows
  seed: u64,                      // Rust'ta u64; JSON'da ondalık metin "18446744073709551615" (proje sahibinin kararı, 10 Aralık 2026; tohum_metni/tohum_coz)
  created_at_unix_ms: i64,
}
ColumnSpec { index: u32, header: String, role: Role, merges: Vec<LevelMerge>, ondalik_ayirici: OndalikAyirici }
OndalikAyirici = Otomatik | Nokta | Virgul   // serde "otomatik" | "nokta" | "virgul"; alan yoksa otomatik (proje sahibinin kararı, 10 Aralık 2026)
Role = Id | Numeric | Categorical | Stratum | Unused
LevelMerge { from: Vec<String>, to: String }   // ör. nadir düzeyler → "Diğer"
```

- p_a arayüzde ve yapılandırmada yalnızca üç değer alır. Çıkış kapısındaki "p_a = 1" ve diğer simülasyonlar için çekirdek içinde, herkese açık olmayan bir yapıcı (`pub(crate)` ya da `#[doc(hidden)]`) keyfi bir eşikle çalışmaya izin verir. *(benim kararım)*
- En fazla bir `Id` sütunu olabilir; birden fazlası hata.
- `Stratum` rolündeki sütunlar hem tabaka tanımına hem de kategorik değişken olarak denge ölçütüne girer (Karar 1: tabaka kuklaları değişken listesinde kalır).

Akış tipleri:

```text
ParsedSheet     başlık + veri satırları (ham Cell), satırların Excel satır numaraları
SheetSchema     sütun başına önerilen rol, eksik sayısı, düzey sayıları, nadir düzey önerileri, uyarılar
EncodedMatrix   uygun kişiler (sıra: dosya sırası), K sütunlu f64 matris, sütun tanımları
                (hangi girdi sütunundan, kukla düzeyi, eksik göstergesi mi), atanmayanlar ve nedenleri
StrataPlan      tabakalar (etiket, üye dizinleri, N_s, m_s, n_T,s, n_C,s), birleştirme kaydı, uyarılar
Allocation      kişi başına Grup (T | C | Atanmadı), çekim sayısı, M, a, r
BalanceReport   genel satır (M, a, r, p_a, çekim) + değişken/düzey satırları
AllocationResult { config, schema_summary, encoded_summary, strata, allocation, report, warnings, input_sha256 }
```

### 5.3 `io::read` ve `schema`

**Herkese açık işlevler**

- `inspect(bytes) -> WorkbookInfo` (Faz 0'dan; değişmez).
- `analyze_sheet(bytes, sheet, header_row) -> SheetSchema`: arayüzün Sütunlar adımı için öneriler.
- İç kullanım: `parse_sheet(bytes, sheet, header_row) -> ParsedSheet`.

**Okuma kuralları**

- Biçim calamine'in otomatik tanımasıyla bulunur (xlsx, xls, xlsb, ods).
- Başlık satırı Excel satır numarasıyla verilir; calamine aralığının başlangıç ofseti hesaba katılır. Başlığın üstündeki satırlar okunmaz.
- Başlık hücresi boşsa sütun adı "Sütun X" olur (X Excel harfi). Aynı başlık iki kez geçerse ikincisine " (2)" eklenir ve uyarı verilir. *(benim kararım)*
- Bütün hücreleri boş olan satırlar katılımcı sayılmaz, atlanır ve sayısı uyarıyla bildirilir.
- **Birleştirilmiş hücreler (gövdede):** calamine'in birleştirme bilgisini verdiği biçimlerde, birleştirilmiş aralığın değeri aralıktaki her hücreye kopyalanır ve `BIRLESIK_HUCRE` uyarısı verilir. Bilgi verilmeyen biçimlerde boş kalan hücreler eksik sayılır. *(benim kararım — kullanıcının niyeti büyük olasılıkla "bu 5 satırın şubesi A"dır.)*
- Hata hücreleri (`#DIV/0!` gibi) eksik sayılır; `HATALI_HUCRE` uyarısı.
- **Birleştirme bilgisi:** xlsx, xls ve xlsb için calamine'in `merge_cells_by_sheet_name` işleviyle okunur; ods bilgi vermez *(1a planında karara bağlandı)*.

**Değer yorumlama** (bir hücrenin sayı olup olmadığı)

- `Float`, `Int` → sayı. `Int(n)` ile `Float(n)` her yerde eşdeğerdir (gidiş-dönüşte biri diğerine dönebilir). Taşan rakam dizileri metin olur, sonlu olmayan kayan noktalı değerler eksik sayılır *(1a planında karara bağlandı)*.
- `String`: baştaki ve sondaki boşluk atılır; sayı dilbilgisi aşağıdaki "Sütun başına ondalık ayırıcı" maddesindedir (binlik gruplu biçimler dahil). Baştaki sıfırlı tamsayı metni ("012") sayıya çevrilebilir ama sütunda böyle değerler varsa sayısal önerilmez (kimlik ya da kod olduğu varsayılır). *(benim kararım)*
- **Sütun başına ondalık ayırıcı:** *(proje sahibinin kararı, 10 Aralık 2026)* Metin yalnızca ASCII rakam, `.` ve `,` içerir (işaret isteğe bağlı). `sayi_bicimi` her metni `Ayiricisiz`, `Kesin(nokta|virgül)` ya da `Belirsiz` sınıflar: iki tür ayırıcı birlikteyse sonda tek geçen ondalıktır, öncesi binlik gruplamasıdır (ilk grup 1–3 rakam ve `0` ile başlamaz, sonrakiler tam 3); tek ayırıcı bir kez ve sonrasında 3'ten farklı sayıda rakam varsa ondalıktır; sonrasında tam 3 rakam, öncesinde 1–3 rakam (ilk rakam `0` değil) varsa `Belirsiz` ("12.500"); aynı ayırıcı birden çok kez yalnızca binlik olabilir. `ondalik_cikar` sütunun metin hücrelerinden `Gereksiz`, `Kesin`, `Belirsiz { ornekler }` ya da `Celiski { nokta, virgul }` (en çok 5 yinelenmeyen örnek) üretir; Excel'in gerçek sayıları sayılmaz. `ColumnSpec.ondalik_ayirici` `Otomatik` ise sayısal sütunda `Belirsiz` ve `Celiski` hata olur; kategorik ve tabaka sütununda hata verilmez (belirsiz metin düzey metni kalır). `Nokta`/`Virgul` seçimi çıkarımı geçersiz kılar; seçilen ayırıcıya göre çözülemeyen metin sayı olmayan değerdir. `ColumnSchema.ondalik` çıkarımı arayüze taşır; rol önerisinde `Belirsiz` yalnızca sayısal kuralı (kural 3) için nokta sayılır; kimlik denetimi, farklı değer sayısı, düzeyler ve nadir düzey önerisi kodlamanın kategorik sütunda kullanacağı ayırıcıyla hesaplanır (belirsiz metin metin kalır).
- `Bool` → kategorik düzey ("DOĞRU"/"YANLIŞ").
- `DateTime(seri)` ve `DateTimeIso` → tarih. Tarih sütunu "Kullanılmayacak" önerilir; kullanıcı sayısal yaparsa değer Excel seri gün sayısıdır (ISO metin aynı seriye çevrilir). *(benim kararım)*

**Rol önerisi** (sırayla ilk uyan) *(eşikler benim kararım)*

1. Tamamen boş ya da tek değerli → Kullanılmayacak (`BOS_SUTUN` / `SABIT_SUTUN` uyarısı).
2. Değerlerin tamamı farklı, metin ya da tamsayı, ve başlık "kimlik", "id", "no", "numara", "sicil" içeriyor ya da ilk sütun → Kimlik. Başlığı kimlik sözcüğü içeren sütun yinelenen değer içerse de kimlik önerilir *(1a planında karara bağlandı)*. Kimlik sütunu en fazla bir kez önerilir.
3. Boş olmayan değerlerin tamamı sayı, baştaki sıfırlı metin yok, farklı değer sayısı `d > min(10, n/2)` → Sayısal *(1a planında karara bağlandı)*.
4. Tarih → Kullanılmayacak.
5. Farklı değer sayısı ≤ 20 → Kategorik; 20'nin üstünde metin → Kullanılmayacak (`COK_DUZEYLI` uyarısı; kullanıcı yine de kategorik seçebilir). `COK_DUZEYLI` yalnızca d < n ise verilir *(1a planında karara bağlandı)*.
6. Geri kalan sayısal görünümlü sütunlar → Sayısal.

Tabaka rolü hiçbir zaman otomatik önerilmez: tabakalama araştırmacının çalıştırmadan önce sabitlediği bir tasarım kararıdır (kılavuz 5.2). *(benim kararım)*

**Yinelenen kimlik:** engellemez; `YINELENEN_KIMLIK` uyarısı yinelenen değerleri ve satır numaralarını taşır. Kişiler satır konumuyla izlendiği için atama etkilenmez. *(benim kararım)*

### 5.4 `encode`

**Uygun kişiler ve eksik veri**

- Değişkenler: `Numeric`, `Categorical`, `Stratum` rolündeki sütunlar. `Id` ve `Unused` eksikliği hiçbir şeyi etkilemez.
- Sayısal sütunda sayı olmayan değer eksik sayılır ve `SAYI_OLMAYAN_DEGER` uyarısı verilir *(1a planında karara bağlandı)*. Hiç gözlenen değeri olmayan sayısal sütunun ortalaması 0.0 olur *(1a planında karara bağlandı)*.
- `MeanIndicator` (varsayılan): sayısal sütunda eksik hücreye, uygun havuzdaki gözlenen değerlerin ortalaması yazılır; sütunda en az bir eksik varsa bir gösterge sütunu (eksik = 1) eklenir. Kategorik ve tabaka sütunlarında "Eksik" ayrı bir düzey olur (tabakada "Eksik" de bir tabaka değeridir).
- `ExcludeRows`: değişkenlerden herhangi birinde eksik olan kişi uygun havuzdan çıkar, Grup = Atanmadı, neden = "Eksik veri".
- N = uygun havuzdaki kişi sayısı. `n_T + n_C > N` hata (`GRUP_BUYUKLUGU_ASIMI`, ayrıntıda N). `n_T < 2` ya da `n_C < 2` hata (Welch t ve kovaryans için). *(alt sınır benim kararım)*

**Kategorik kodlama**

- Düzey değeri: kırpılmış metin, büyük-küçük harf korunur; sayı hücreleri kategorik sütunda en kısa ondalık gösterimine çevrilir (`3` ve `3.0` aynı düzeydir). `-0` ile `0` aynı düzeydir *(1a planında karara bağlandı)*.
- Önce `merges` uygulanır (ör. nadir düzeyler → "Diğer").
- Düzey sırası: sıklığa göre azalan; eşitlikte dosyada ilk görülme sırası; "Diğer" ve "Eksik" her zaman sonda (bu sırayla). Kukla matriste ilk düzey (en sık) referans olarak düşürülür (L → L−1). Rapor bütün L düzeyi gösterir. *(benim kararım — referans seçimi M'yi değiştirmez, yalnızca matrisin görünümünü belirler.)*
- **Nadir düzey önerisi:** uygun havuzda payı %5'in altında olan düzeyler en az iki taneyse `SheetSchema`/şema önerisinde "Diğer" altında birleştirme önerilir (tek bir nadir düzeyi yeniden adlandırmak işe yaramaz). Öneri yalnızca öneridir; uygulanması `merges` ile yapılandırmaya yazılır. Eksik ve tabaka sütunları için de aynı öneri yapılır. Bütün düzeyler nadirse öneri yapılmaz *(1a planında karara bağlandı)*.
- Sabit (tek düzeyli) sütunlar ve doğrusal bağımlılıklar matriste kalabilir; sözde ters onları dışarıda bırakır (Karar 1).

`persons` ve `excluded`, dosya satır konumlarını platformdan bağımsız `Vec<u32>` olarak tutar (5.5'teki `u32` kuralı; dönüşüm `u32::try_from`, taşma `IcHata`). `EncodedMatrix` ayrıca `person_rows` ve `excluded_rows` taşır: sırasıyla `persons` ve `excluded` ile aynı sırada Excel satır numaraları (`ParsedRow::excel_row`); 1c'de `ParsedSheet` ile kodlanmış matrisi bağlayan anahtardır.

**Sütun sırası (K):** girdi sütun sırasıyla; sayısal sütunun hemen ardından onun eksik göstergesi; kategorik sütunun kuklaları düzey sırasıyla.

### 5.5 `strata` (Karar 2)

Girdi: uygun havuz, tabaka sütunlarının kodlanmış düzeyleri, n_T, n_C, akış 1.

- Tabaka = tabaka sütunlarındaki düzeylerin bileşimi. **Tabaka sırası:** düzey dizinlerinden oluşan demetin sözlük sırası (5.4'teki düzey sırasına göre). Eşit sıklıktaki düzeyler dosyadaki ilk görünüş sırasıyla; yerel ayara bağlı sıralama kullanılmaz. Parametreler sayfası tabakaları okunabilirlik için başka sırada listeleyebilir; her tabakanın yanında iç sıra numarası yazılır (1c) *(proje sahibinin kararı, 10 Aralık 2026)*. Üyeler dosya sırasıyla. Tabaka sütunu yoksa tek tabaka vardır.
- **Bütün paylaştırma tamsayı aritmetiğiyle yapılır** (`u64`/`u128`); kayan nokta kullanılmaz. Küçüklük ölçütü `N_s · min(n_T, n_C) < N`; en büyük kalan yönteminde kalanlar `m · N_s mod N` gibi tam sayılarla karşılaştırılır. *(benim kararım — eşitlik durumları kesin olur.)*
- **Eşitlik bozma:** akış 1'den bir kez, tabaka sayısı uzunluğunda rastgele bir öncelik permütasyonu çekilir; her eşitlik (en büyük kalan, en küçük normal tabaka seçimi) bu öncelikle bozulur. Birleştirmeden sonra yeni oluşan tabakalara (Küçük tabakalar) öncelik, üyelerinin en yüksek önceliği olarak verilir. *(benim kararım)*
  **Tanım:** öncelik, akış 1'deki Fisher–Yates permütasyonunda tabakanın konumudur (küçük değer = önce gelir, eşitlikte kazanır); birleşik tabakanın önceliği üyelerinin en küçük konum değeridir. *(1b planında karara bağlandı)*
- Adımlar Karar 2'deki gibidir:
  1. Küçük tabakalar "Az kişili seçenekler" adlı tek tabakada birleşir; o da küçükse en küçük N_s'li normal tabakayla birleşir (etiket: "Az kişili seçenekler + <tabaka>"). Tek tabaka kalırsa tabakalama devre dışı kalır, `TABAKALAMA_KAPALI` uyarısı.
     Yerleşim ve kayıt *(1b planında karara bağlandı)*: "Az kişili seçenekler" tabaka sırasında en sona konur; "Az kişili seçenekler + X" X'in yerinde kalır. İkisi de kayıtta TEK birleştirme olarak geçer. Havuzlanan "Az kişili seçenekler"in kolu boş kalırsa (4. adım) o tabaka en küçük normal tabakayla birleştirilir (sonlanma güvencesi). Tabaka sütunu yoksa tek tabaka "Tüm katılımcılar" olur ve uyarı verilmez. **Çökme etiketi** *(proje sahibinin kararı, 10 Aralık 2026)*: `StrataPlan.etkin == false` olduğunda tek tabakanın etiketi her durumda "Tüm katılımcılar"dır; `birlesmeler` kayıtları ve `TABAKA_BIRLESTIRILDI` / `TABAKALAMA_KAPALI` uyarıları korunur. **`istendi`** *(aynı karar)*: `StrataPlan.istendi: bool`, kullanıcı en az bir tabaka sütunu seçtiyse `true`; böylece Parametreler sayfası "Tabakalama: istenmedi" (`istendi = false`) ile "Tabakalama: istendi, devre dışı kaldı" (`istendi = true, etkin = false`) durumlarını ayırır (sayfa 1c'nin işi). **`Birlesme` kimliği etiketten bağımsızdır** *(aynı karar)*: `kaynak: Vec<Vec<u32>>` (birleşen özgün tabakaların düzey dizini demetleri, `strata_keys` biçiminde, özgün sırayla), `hedef: u32` (hedef tabakanın son plandaki sıra numarası), `kaynak_etiketler` ve `hedef_etiket` yalnızca görüntü içindir. Çökmede `hedef` = 0 ve `hedef_etiket` = "Tüm katılımcılar". `Uyari::TabakaBirlestirildi` görüntü amaçlı olduğundan etiket metinleriyle kalır. **Platformdan bağımsız genişlik** *(aynı karar)*: serileştirilen ya da karşılaştırılan tiplerde `usize` kullanılmaz; üye konumları `u32`'dir (`Tabaka.uyeler: Vec<u32>`), dönüşümler `u32::try_from` ile yapılır ve taşma `IcHata` verir (N zaten N·K ≤ 10M sınırıyla sınırlıdır).
  2. m < N ise m_s, m · N_s / N üzerinden en büyük kalanla; m = N ise m_s = N_s.
  3. n_T,s, n_T · m_s / m üzerinden en büyük kalanla; n_C,s = m_s − n_T,s.
  4. Bir tabakada n_T,s = 0 ya da n_C,s = 0 ise o tabaka küçük sayılır ve 1. adıma dönülür. Her turda küçük kümesi büyüdüğü için döngü sonlanır.
- Çıktı her birleştirmeyi (hangi özgün tabakalar, neden) kaydeder; Parametreler sayfasına ve uyarılara (`TABAKA_BIRLESTIRILDI`) gider.
- Özellik testleri: Σ n_T,s = n_T, Σ n_C,s = n_C, her s için n_T,s + n_C,s = m_s ≤ N_s, n_T,s ≥ 1, n_C,s ≥ 1 (tabakalama açıksa), orantıdan sapma < 1.

### 5.6 `rerand` (Karar 1)

**Hazırlık (`Allocator::new`, bir kez)**

- Her tabaka için kovaryans S_s: tabakadaki bütün uygun kişilerden, bölen N_s − 1. N_s = 1 ise S_s = 0. (Karar 2'den sonra her tabakada m_s ≥ 2 olur.) Bu, yerine koymadan atamada fark vektörünün kesin kovaryansını verir ve R'ın `cov()` işleviyle aynıdır.
- w_s = m_s / m; V = Σ_s w_s² (1/n_T,s + 1/n_C,s) S_s (tabaka sırasıyla toplanır).
- **Ölçekleme (proje sahibi onayladı, 10 Aralık 2026):** rank eşiği ham V'ye değil, ölçeklenmiş V'ye uygulanır. D = diag(1/s_k), s_k: k. sütunun bütün uygun havuzdaki standart sapması (bölen N − 1); havuzda sabit sütunlarda (s_k = 0) D_kk = 0. Ṽ = D V D, d̃ = D d. Böylece maaş gibi büyük varyanslı bir sütun, küçük varyanslı bir kuklanın yönünü sessizce sıfırlatamaz. Tam ranklı durumda M değişmez; yalnızca r'nin belirlenmesi birimden bağımsız olur. R betikleri aynı kuralı uygular.
- Ṽ'nin ayrışımı; λ ≤ 1e-10 · λ_max olan bileşenler sıfır (kesin eşik; bkz. aşağıdaki bit düzeyi kuralları); r = kalanların sayısı; beyazlatma matrisi W = Σ_r^{-1/2} U_rᵀ D (r × K). M = ‖W d‖² = d̃ᵀ Ṽ⁺ d̃.
- a = χ²(r) dağılımının p_a yüzdeliği (`math` modülü).
- **Bit düzeyi kuralları** *(1b planında karara bağlandı)*: havuzda bit düzeyinde sabit sütun s_k = 0 alınır, hesaptan dışarıda kalır ve `sabit_sutunlar`'da listelenir. Bir tabaka içinde bit düzeyinde sabit sütun S_s'ye tam olarak 0 katkı verir. `k_etkin`, sabit olmayan (bit eşitsizliğiyle belirlenen) sütun sayısıdır *(proje sahibinin kararı, 10 Aralık 2026)*. Eşik kesin eşitsizliktir: λ > 1e-10 · λ_max. `-0.0`, `+0.0`'a ölçütte değil okuma sırasında (`schema/value.rs`) normalleştirilir.
- **RANK_DUSUK** *(1b planında karara bağlandı)*: r < k_etkin olduğunda uyarı; yalnızca tabaka dışı (denge) sütunlarında değerlendirilir (`k_etkin_denge`, `r_denge`), çünkü birleştirilmiş tabakalarda tabaka kuklaları yapısal olarak bağımlıdır. Ayrıntıda r, k_etkin ve mümkünse düşen yönlere katkı veren sütunlar bulunur; `OLCUT_YOK`'tan (r = 0) ayrıdır.
- **Sınırlar** *(1b planında karara bağlandı)*: K ≤ 200 (aşılırsa `DEGISKEN_SAYISI_COK_FAZLA`; kategorik düzeyleri birleştirme önerilir; sınır proje sahibinin kararıdır) ve N · K ≤ 10.000.000 hücre (`MATRIS_COK_BUYUK`). Sınırlar `encode` içinde, düzey tablolarından hesaplanan K ile, hiçbir sütun verisi ayrılmadan önce denetlenir (`Kriter::kur` aynı denetimi güvence olarak korur); böylece WASM belleği gerçekten korunur. Tabaka kuklaları da K'ya sayılır: örneğin 81 düzeyli bir tabaka sütunu 80 yuva kullanır (K ≤ 200 içinde); Faz 2 iletileri bunu belirtmelidir. **p_a nominaldir** (χ² yaklaşımı): küçük ya da eşit olmayan gruplarda gerçekleşen kabul oranı nominalden sapabilir (örn. İl×Şube, n 20/70: nominal %5'te ≈ %3,4). Eşik nominalden sıkıdır; yeniden rastgeleleme testinin geçerliliği etkilenmez. 1c, Parametreler ve denge sayfalarında "p_a nominal" ifadesini açıkça belirtmelidir.
- **r = 0** (değişken seçilmemiş ya da hepsi tabaka içinde sabit): ölçüt tanımsızdır; ilk çekim kabul edilir, `OLCUT_YOK` uyarısı verilir, Parametreler sayfasında r = 0 ve a = "—" yazılır. Bu, yeniden rastgelelemesiz tabakalı rastgele atamadır. *(benim kararım)*

**Çekim (her adım)**

- Her tabakada, tabaka sırasıyla, üye dizisi üzerinde **kısmi ileri Fisher–Yates**: i = 0..m_s−1 için j = i + aralıklı_tamsayı(N_s − i), dizi[i] ↔ dizi[j]. İlk n_T,s konum T, sonraki n_C,s konum C, kalanlar Atanmadı. Dizi her çekimde baştan kurulmaz, bir önceki çekimin sırası üzerinden karıştırılır. *(benim kararım — dağılım aynıdır, yeniden üretim için biçim sabitlenir.)*
- d: her tabakada T ve C toplamları (konum sırasıyla), x̄ = toplam / n, d = Σ_s w_s (x̄_T,s − x̄_C,s). Çekim toplamları konum sırasıyla alınır; `Kriter::m` toplamları üye sırasıyla alır. 1c, M'yi yeniden hesaplamaz, `atama.m`'yi kullanır. *(1b planında karara bağlandı)*
- M ≤ a ise kabul.

**API**

```text
Allocator::new(bytes: &[u8], config: AllocationConfig) -> Result<Allocator, CoreError>
    // okuma + şema + kodlama + tabakalama + hazırlık; uyarılar burada toplanır
Allocator::step(&mut self, max_draws: u32) -> Result<Progress, CoreError>
    // en çok max_draws çekim yapar, kabul gelince durur
    // Progress { draws: u64, best_m: f64, accepted: bool }
Allocator::finish(self) -> Result<AllocationResult, CoreError>
    // kabul yoksa hata (KABUL_YOK); rapor burada hesaplanır
export(result: &AllocationResult) -> Result<Vec<u8>, CoreError>
```

- Azami çekim 1.000.000; aşılırsa `step` `AZAMI_CEKIM_ASILDI` döner (ayrıntıda r, K, N; arayüz öneriyi gösterir). Gerçekleşen biçim *(1b planında karara bağlandı)*: `AzamiCekimAsildi { cekim, r, k, n }`.
- Sonuç `step` çağrılarının nasıl bölündüğünden bağımsızdır (özellik testi: rastgele bölmelerle aynı atama).
- İptal, nesnenin bırakılmasıdır; ayrı bir çağrı yoktur.
- Kabul edildikten sonra `step` çağrılırsa yeni çekim yapmaz (anti-hedef: "sonraki kabul edilen atama" yok).

**Gerçekleşen API (1b)** *(1b planında karara bağlandı)*

```text
Kriter::kur(veri: Vec<f64>, k, &StrataPlan, p_a, tabaka_sutunu: &[bool]) -> Result<(Kriter, KriterOzeti, Vec<Uyari>), CoreError>
Allocator::kriter(&self) -> &KriterOzeti
KriterOzeti { k, k_etkin, r, k_etkin_denge, r_denge, sabit_sutunlar, a: Option<f64>, p_a }
AllocationResult { config, kodlama, plan, kriter, atama, uyarilar }
    // 1c: rapor ve girdi SHA-256'sı eklenir
```

- Test yardımcıları `cekim_m` ve `esik_ile` `test-helpers` özelliğinin arkasındadır *(proje sahibinin kararı, 10 Aralık 2026)*; WASM derlemesine girmez ve `scripts/check-core-deps.sh` bunu denetler. `cekim_m`, `step` ile karıştırılmamalıdır.

### 5.7 `balance`

Rapor kabul edilen atama için, yalnızca T ve C üzerinden hesaplanır.

- **Sayısal değişken:** gözlenen (eksik olmayan) değerlerle n, ortalama, standart sapma (bölen n − 1) her grupta; SMD = (ort_T − ort_C) / √((s_T² + s_C²)/2); Welch t, Welch–Satterthwaite serbestlik derecesi, iki yönlü p. Eksik sayısı gruplara göre. Ortalama ile doldurulmuş değerler raporda kullanılmaz. *(benim kararım — doldurma yalnızca atama içindir; kılavuz 4.1.)*
- **Eksik göstergesi:** "Eksik: <sütun>" adlı ikili değişken olarak raporlanır (oranlar, SMD, test).
- **Kategorik ve tabaka değişkeni:** her düzey (L'nin tamamı) için p_T, p_C ve düzey SMD'si; değişken başına bir test: L × 2 tabloda Yates düzeltmesiz Pearson ki-kare (R'da `correct = FALSE`). Beklenen frekansı 5'in altında hücre varsa: 2 × 2'de iki yönlü Fisher kesin testi (R'ın `fisher.test` yöntemi: gözlenen tablonun olasılığına, göreli 1e-7 toleransla, eşit ya da ondan küçük olasılıklı tabloların toplamı); daha büyük tablolarda kenar toplamları sabit permütasyon p-değeri, B = 10.000, (1 + #{X² ≥ X²_gözlenen}) / (1 + B), akış 2. *(B ve tolerans benim kararım)*
- **Tanımsız durumlar:** paydalar sıfırsa SMD ya da p yoktur (`None`), raporda "—". |SMD| ≥ 0,1 işaretlenir (yalnızca bilgi, kabul ölçütü değil).
- **Genel satır:** M, a, r, K, p_a, çekim sayısı.

**1c'de karara bağlananlar** *(1c planında karara bağlandı; işaretli olanlar proje sahibinin kararı, 10 Aralık 2026)*:

- Kategorik testte toplamı 0 olan düzeyler (bu çekimde T ve C'de de yok) test tablosundan çıkarılır; geriye 2'den az düzey kalırsa (ya da bir grup boşsa) test yoktur ve p "—" olur. Düzey satırlarının SMD'si yine gösterilir.
- Sayısal değişkende iki grupta da varyans sıfırsa t ve p "—" olur *(proje sahibinin kararı)*.
- Permütasyon p-değeri p = (1 + b) / (1 + B) *(biçim proje sahibinin kararı)*; B = 10.000 (`PERMUTASYON_SAYISI`); b, X²_b ≥ X²_gözlenen · (1 − 64ε) olan permütasyonların sayısıdır (ε = `f64::EPSILON`; toplama sırası farkından doğan eşitlik bozulmalarına karşı). Akış 2 (`Akis::Permutasyon`); rapor başına tek üreteç, sütun sırasıyla kullanılır (aynı rapor aynı p'leri verir, sütun eklemek sonrakilerin akışını kaydırır). Permütasyon tablosu için beklenen sıklıklar gözlenen kenar toplamlarından hesaplanır.
- 2 × 2 Fisher: iki yönlü p, olasılığı p_gözlenen · (1 + 1e-7) değerinden küçük ya da eşit tabloların toplamıdır (R `fisher.test` kuralı).
- Satır sırası: sayısal değişkenin satırını hemen ardından "Eksik: <sütun>" satırı izler; kategorik değişkenin testi (ki-kare, Fisher ya da permütasyon) ilk düzey satırında gösterilir, diğer düzey satırlarında test boştur.

### 5.8 `io::write` ve `params`

Sayfa adları: "Atama", "Denge raporu", "Parametreler". Oluşturulma zamanı `created_at_unix_ms`'ten; aynı sonuç aynı baytları verir (Faz 0'daki gibi).

**Atama sayfası** (Karar: 4.3 A)

- 1. satır: girdinin başlık satırı (5.3'teki ad düzeltmeleri uygulanmış) + dört ek sütun, sonda: "Satır no", "Grup", "Tabaka", "Atanmama nedeni".
- Sonraki satırlar: girdideki her katılımcı satırı (boş satırlar hariç), özgün sırasıyla, bütün sütunlar özgün sırasıyla. Grup değeri grup etiketi ya da "Atanmadı"; neden "Eksik veri" ya da "Rastgele seçilmedi" (atanan kişilerde boş).
- **Hücreler ham türleriyle geri yazılır:** metin metin olarak ("3,5" ve "012" dahil), sayı sayı, mantıksal mantıksal, tarih seri sayı + tarih biçimi. Birleştirilmiş hücrelerin kopyalanmış değeri yazılır; hata hücreleri boş yazılır (her ikisi de eksiktir). `DurationIso` metin olarak yazılır.
- **Gidiş-dönüş sözü:** sonuç dosyasının Atama sayfası, başlık satırı 1 ve aynı `columns` ile okunduğunda, `EncodedMatrix` ve `StrataPlan` özgün girdidekiyle bit düzeyinde aynıdır. Bu, her `testdata` dosyası için test edilir. Faz 4'teki analiz modu buna dayanır.

**Denge raporu sayfası:** üstte genel satır (M, a, r, K, p_a, çekim sayısı, n_T, n_C); altında tablo: Değişken | Düzey | Deney | Kontrol | SMD | |SMD| ≥ 0,1 | p-değeri | Test | Eksik (D/K). Deney/Kontrol hücreleri sayısalda "ort (ss)", kategorikte oran. Sütun biçimleri (ondalık sayısı) derleyiciye bırakılmıştır.

**Parametreler sayfası** — iki bölüm:

1. **İnsan için:** `Anahtar | Ayar | Değer` satırları (üç sütun): araç sürümü; çalıştırma zamanı (UTC, ISO 8601); tohum (**metin olarak**, çünkü 2^53'ün üstündeki tamsayılar Excel'de sayı olarak kaybolur; `tohum_metni` ile metin hücresine yazılır, `tohum_coz` ile okunur); p_a; a (17 anlamlı basamakla metin olarak da); r; K; eksik veri yöntemi; n_T, n_C; N (toplam satır) ve uygun N; çekim sayısı; M; grup etiketleri; girdi dosyasının adı, sayfası, başlık satırı ve SHA-256 özeti; değişkenler ve kodlamaları (sütun, rol, sütun başına ondalık ayırıcı *(proje sahibinin kararı, 10 Aralık 2026)*, düzey sırası, referans düzey, birleştirmeler, doldurma ortalaması); tabakalar tablosu (etiket, N_s, m_s, n_T,s, n_C,s, birleştirilen özgün tabakalar).
2. **Makine için:** son satırda "Yapılandırma (JSON)" hücresi (1c: bkz. aşağıdaki karar; gerçekleşen biçim `yapilandirma_json_N` satırları ve `bicim_surumu: 1`): `AllocationConfig`'in tamamı + sonuç özeti (r, a, çekim sayısı, M, girdi SHA-256'sı, `format_version: 1`). Analiz modu yalnızca bu hücreyi okur; insan satırları yalnızca bilgidir. JSON 30.000 UTF-16 birimini aşarsa (Excel sınırı 32.767) sıradaki hücrelere bölünür (birleştirme kuralı belgelenir). *(benim kararım)*

Kılavuzun 6.1–6.3 bölümleri bu biçime göre doldurulur; 6.4–6.5 Faz 2'ye kalır.

**1c'de karara bağlananlar (Atama sayfası ve Parametreler)** *(1c planında karara bağlandı; işaretli olanlar proje sahibinin kararı, 10 Aralık 2026)*:

- **Atama sütunları:** `Satır no` (Excel satır numarası), `Grup`, `Tabaka`, `Atanmama nedeni`, girdi sütunlarının **sonuna** bu sırayla eklenir (yukarıdaki "1. satır" kuralı bu biçimde okunur). Ad girdi başlıklarından biriyle çakışırsa `"<ad> (atama)"`, o da doluysa `"<ad> (atama 2)"`, … soneki verilir *(proje sahibinin kararı)*; gerçek adlar Parametreler'de `atama_sutun_*` anahtarlarında ve JSON'da `atama_sutunlari` altındadır. Çökme (tek tabaka) durumunda `Tabaka` değeri "Tüm katılımcılar"dır.
- **Hücre yazma kuralları:** kullanıcı verisindeki bütün metinler `write_string` ile yazılır; "=" ile başlayan metin metin kalır (formüle dönüşmez). Sonlu olmayan sayılar ve hata hücreleri boş yazılır. `DateTimeIso` metni çözümlenebiliyorsa seri sayı + tarih biçimi (`yyyy-mm-dd hh:mm:ss`), çözümlenemiyorsa metin yazılır. Eksik / boş Excel metin hücresi yazılamadığından Parametreler'de boş değer "-" olarak yazılır.
- **Parametreler biçimi:** üç sütun, `Anahtar | Ayar | Değer`. Her `Değer` bir **metin hücresidir** (sayılar da). Anahtarlar sabit ASCII `snake_case`'tir (aşağıdaki liste; Faz 4 yalnızca anahtarlara bakar, Türkçe `Ayar` metnine değil): `bicim_surumu`, `arac_surumu`, `olusturma_zamani`, `girdi_dosyasi`, `girdi_sayfasi`, `baslik_satiri`, `girdi_sha256`, `veri_ozeti_toplam`, `veri_ozeti_<sütun dizini>` (her kullanılan sütun için; `Ayar` sütunun başlığıdır), `tohum`, `p_a`, `a`, `m`, `k`, `r`, `k_etkin_denge`, `r_denge`, `sabit_sutunlar`, `eksik_veri_yontemi`, `n_t`, `n_c`, `n_toplam`, `n_uygun`, `grup_etiketi_deney`, `grup_etiketi_kontrol`, `cekim`, `tabakalama_durumu`, `atama_sutun_satir_no`, `atama_sutun_grup`, `atama_sutun_tabaka`, `atama_sutun_neden`, `atama_basliklari` ve en sonda `yapilandirma_json_1`, `yapilandirma_json_2`, … Bunların ardındaki bölümler (değişkenler, tabakalar, birleştirmeler, uyarılar) kendi başlık satırlarıyla ayrılır (`index/baslik/rol/…`, `sira/etiket/n_s/…`, `kaynak/hedef/…`, `kod/ayrinti`).
- **Sayı biçimleri:** `a` ve `m` 17 anlamlı basamakla `format!("{:.16e}", x)` (`sayi_metni`; `str::parse::<f64>` aynı bitleri verir); a yoksa "-"; `tohum` `tohum_metni` ile; `p_a` ondalık metin ve `Ayar` sütununda "nominal, χ² yaklaşımı" notu (Denge raporu genel satırlarında da). `olusturma_zamani` `created_at_unix_ms`'ten UTC ISO 8601; çekirdek saat okumaz.
- **`tabakalama_durumu`:** `istenmedi` (`plan.istendi = false`), `istendi_devre_disi` (`istendi = true`, `etkin = false`; tek tabakaya çökme dahil) ya da `etkin`. `Ayar` metni üç durumu da Türkçe yazar.
- **Makine JSON'u eksiksizdir:** `yapilandirma_json_N` hücreleri art arda birleştirilince (tek JSON, `bicim_surumu: 1`) şunları içerir: `config`, `kriter`, `atama` (gruplar, M, çekim), `plan` (`StrataPlan`: tabakalar, üyeler, birleşmeler, `istendi`, `etkin`), `girdi_sha256`, `veri_ozetleri`, `atama_sutunlari`, `atama_basliklari`, `degiskenler`, `uyarilar`, `bicim_surumu`. **Faz 4 makine değerlerini yalnızca bu JSON'dan okur; hiçbir değeri insan için yazılmış hücrelerden okumaz** *(proje sahibinin kararı, 10 Aralık 2026)*. Gerekçe: insan hücrelerinde boş değer "-" ile gösterilir ve "-" bir grup etiketi ya da başlık olarak da geçebilir; ayrıca uzun hücreler kısaltılmış olabilir. JSON eksiksiz olduğu için bu belirsizlikler Faz 4'ü etkilemez. Parçalama: JSON, UTF-16 birimiyle ölçülen **30.000**'lik parçalara, karakter sınırında (vekil çiftler bölünmez) bölünür *(proje sahibinin kararı; ilk taslaktaki 32.000 yerine 30.000, Excel sınırı 32.767)*. Birleştirme kuralı `Ayar` metninde yazılıdır: parçalar `yapilandirma_json_1`, `_2`, … sırasıyla ve araya hiçbir şey eklenmeden art arda eklenir. `serde_json`'da `float_roundtrip` özelliği açıktır, böylece JSON'daki f64'ler (örneğin `a`, M) bit düzeyinde geri okunur.
- **İnsan hücrelerinin kısaltılması:** ekranda okunmak için yazılan hücreler (uyarı ayrıntıları, düzey listeleri vb.) 30.000 UTF-16 birimini aşarsa karakter sınırında kesilir ve sonuna `" … (kısaltıldı; tam değer yapılandırma JSON'unda)"` eklenir (toplam Excel sınırının altında kalır). Tam değer her zaman JSON'dadır.
- **Kurallı veri özeti** (`ozet.rs`; Faz 4 aynı kuralı uygular). Girdi dosyası: ham baytların SHA-256'sı (hex, küçük harf). Kullanılan (rolü `Unused` olmayan) her sütun için, her kişi satırı sütunun ayırıcısıyla yorumlanır ve bir satır üretir: `M` (eksik), `N:<16 hex bit deseni>:<0|1>` (sayı: `f64::to_bits`, baştaki sıfır bayrağı), `T:<UTF-8 bayt uzunluğu>:<metin>`, `B:0|1`, `D:<16 hex>` (tarih seri sayısının bitleri). Satırlar `\n` ile birleştirilip SHA-256'sı alınır (sütun özeti). Toplam, sütun özetlerinin hex metinlerinin sütun sırasıyla `\n` ile birleşiminin SHA-256'sıdır. Metin satırındaki uzunluk öneki, satır sonu içeren metinlerde bile kodlamayı birebir (injective) yapar (güvenlik incelemesi sonrası eklendi, `45b64a5`). **Kurallı yazım ayrıntıları** *(proje sahibinin isteğiyle tam tanım, 10 Aralık 2026)*: sayılar ve tarihler ondalık metin olarak değil, IEEE-754 bit deseniyle yazılır: `f64::to_bits()` değeri 16 haneli, baştaki sıfırlarla doldurulmuş, küçük harfli onaltılık sayı (`format!("{:016x}")`); böylece ondalık biçimlendirme belirsizliği hiç yoktur. `-0.0` okuma sırasında `+0.0`'a normalleştirildiği için yalnızca `0000000000000000` görülür. Baştaki sıfır bayrağı `1`, metin hücresinden okunan sayının (binlik ayırıcılar atıldıktan sonra) tamsayı kısmının birden uzun olup `0` ile başlaması demektir; Excel'in gerçek sayıları her zaman `0`'dır. Metin uzunluğu ondalık tamsayıdır (baştaki sıfır yok). Boş metin hücresi eksik sayıldığı için `T:0:` satırı üretilmez. Satır ayırıcı tek bayt `0x0A`'dır; sonda ayırıcı yoktur; boş sütun özeti boş dizinin SHA-256'sıdır. Hex özetler 64 karakter, küçük harf. *(Bu yazımlar yalnızca veri özeti içindir. JSON'daki sayılar `serde_json`'ın en kısa geri dönüşlü ondalık yazımıyla, Parametreler'deki `a`/`m` metinleri `{:.16e}` ile yazılır; ikisi de platformdan bağımsızdır ve bit düzeyinde geri okunur.)*
- **Faz 0 `export`:** yalnızca prototiptir; Faz 2'de kaldırılacak, tek yazma yolu `sonuc_yaz` olacak *(proje sahibinin kararı, 10 Aralık 2026)*.

### 5.9 Hatalar ve uyarılar

`CoreError`'a eklenecek kodlar (bağlayıcı küme; ayrıntı alanları derleyiciye bırakılmıştır): `SAYFA_YOK`, `BASLIK_SATIRI_GECERSIZ`, `SUTUN_YAPILANDIRMASI_UYUMSUZ` (yapılandırmadaki sütunlar dosyayla eşleşmiyor), `BIRDEN_FAZLA_KIMLIK`, `GRUP_BUYUKLUGU_ASIMI`, `GRUP_COK_KUCUK`, `AZAMI_CEKIM_ASILDI`, `KABUL_YOK`, `GECERSIZ_YAPILANDIRMA`, `ONDALIK_AYIRICI_CELISKI` (sütunda hem nokta hem virgül ondalık kanıtı var), `ONDALIK_AYIRICI_BELIRSIZ` (yalnızca "12.500" gibi belirsiz metin var; sayısal sütunda ayırıcı seçilmeden devam edilmez) *(proje sahibinin kararı, 10 Aralık 2026)*, `IC_HATA` (beklenmeyen sayısal durum; panik yerine), `DEGISKEN_SAYISI_COK_FAZLA` (K > 200, proje sahibinin kararı, 10 Aralık 2026) ve `MATRIS_COK_BUYUK` (N · K > 10 milyon hücre) *(1b planında karara bağlandı)*. Var olanlar (`OKUNAMADI`, `BOS_DOSYA`, `YAZILAMADI`) korunur.

Uyarılar ayrı bir `Uyari` tipidir (kod + ayrıntı), atamayı durdurmaz: `YINELENEN_KIMLIK`, `SABIT_SUTUN`, `BOS_SUTUN`, `COK_DUZEYLI`, `NADIR_DUZEY`, `BIRLESIK_HUCRE`, `HATALI_HUCRE`, `SAYI_OLMAYAN_DEGER`, `BOS_SATIR`, `YINELENEN_BASLIK`, `TABAKA_BIRLESTIRILDI`, `TABAKALAMA_KAPALI`, `OLCUT_YOK`, `EKSIK_NEDENIYLE_DISARIDA` (kaç kişi), `RANK_DUSUK` (r_denge < k_etkin_denge; alanlar `k_etkin_denge`, `r_denge`; yalnızca denge sütunlarında) *(1b planında karara bağlandı)*.

### 5.10 Bağımlılıklar

Normal: calamine, rust_xlsxwriter, serde, serde_json (Parametreler JSON'u), thiserror, rand_chacha, libm, sha2 (nalgebra kullanılmadı, bkz. 5.1-6 *(1b planında karara bağlandı)*). Geliştirme: proptest, statrs, equiset-testdata-gen (criterion kullanılmadı; ölçüm `examples/performans.rs`, bkz. 6.6). Sürümler `[workspace.dependencies]`'te tam sürümle yazılır; `scripts/check-core-deps.sh` yeni bağımlılıklarla da geçmelidir.

## 6. Test ve doğrulama

### 6.1 Test verisi

- `testdata-gen` Faz 1'in ihtiyacı kadar genişletilir: tabakalı senaryo için yeterli büyüklükte bir dosya (ör. 600 kişi, 2 tabaka sütunu, küçük tabakalar içeren), eksik veri içeren bir dosya. Mevcut 11 dosyanın içeriği değişmez (Faz 0 e2e testi `ornek-kucuk.xlsx`'e bağlı).
- **xls, xlsb, ods:** `ornek-kucuk.xlsx`, `turkce-basliklar.xlsx`, `metin-sayilar.xlsx` ve `ondalik-virgul.xlsx` proje sahibi tarafından Excel for Mac'te bir kez "Farklı Kaydet" ile üç biçime çevrilir ve `testdata/bicimler/` altına işlenir (yapıldı, 10 Aralık 2026; Excel'in yazdığı kullanıcı adı belge özelliklerinden temizlendi). testdata-gen bunları üretmez ve CI yeniden üretip karşılaştırmaz; `testdata/README.md` testdata-gen tarafından üretildiği için nasıl üretildikleri `testdata/bicimler/README.md`'de yazılır. Test: dört biçimden okunan `ParsedSheet` değerce eşdeğerdir (tür farkları 5.3'teki eşdeğerlik kurallarıyla).

### 6.2 Birim ve özellik testleri

- Her modülün sınır durumları (5.3–5.8'de geçen her kural için en az bir test).
- proptest: grup ve tabaka sayıları tutar, hiçbir tabaka taşmaz, M ≥ 0, aynı tohum aynı sonuç, `step` bölünmesinden bağımsızlık, paylaştırma garantileri (5.5).
- Aralıklı tamsayı ve ChaCha anahtar kurulumu için sabit beklenen dizilerle birim testleri (üreteç ya da algoritma değişirse hemen yakalanır).

### 6.3 İstatistiksel testler (sabit tohumlu, belirlenimci)

- **p_a = 1 iken M'nin dağılımı χ²(r) ile uyumlu:** tabakasız ve tabakalı senaryoda en az 2.000 çekim, Kolmogorov–Smirnov testi p > 0,01. *(çekim sayısı ve eşik benim kararım)* Gerçekleşen ölçüt *(1b planında karara bağlandı)*: 2000 çekim, D < 1,628/√n (asimptotik α = 0,01 kritik değeri).
- **Kabul oranı:** tabakasız ve tabakalı senaryoda, her üç p_a için en az 200 kabul gelene kadar çekim; gözlenen oran p_a'nın ±%20'si içinde. Senaryolar χ² yaklaşımının geçerli olacağı büyüklükte seçilir (N ≈ 600, K ≈ 10). p_a = 0,001 testi uzun sürebilir; `--release` ile ayrı bir CI adımında koşar. Gerçekleşen biçim *(1b planında karara bağlandı)*: kabul döngüsü en az 200 kabul gelene kadar sürer; p_a = 0,001 testi `#[ignore]`'dır ve `--release` CI işinde (`--ignored`) koşar. Birleşik tabaka senaryosu *(final gözden geçirme)*: `tabakali_birlesik` (tabakali-600, İl tabakası, n_T = n_C = 50; Trabzon "Küçük tabakalar + Bursa"ya birleşir, r = 8) KS (D = 0,0183 < 0,0364) ve p_a = 0,05 / 0,01 kabul oranı (0,0487 / 0,0098) testlerine eklenir; testte planda birleşme bulunduğu doğrulanır.

### 6.4 R çapraz kontrolü

- `validation/` altında R betikleri. Yalnızca base R ve `stats` kullanılır; ek paket yok. Sözde ters, base `svd()` ile Rust'takiyle aynı kuralla (λ ≤ 1e-10 · λ_max olanlar sıfır, kesin eşik; bkz. 5.6 bit düzeyi kuralları) yazılır; `mahalanobis()` tabakasız tam ranklı senaryoda ek kontrol olarak kullanılır.
- R ChaCha çekimlerini üretemediği için atama vektörleri depoda sabit dosyalardır (`validation/atamalar/*.csv`). R aynı veri ve atama için M, r, a (`qchisq`), SMD, Welch t (`t.test(var.equal = FALSE)`), ki-kare (`chisq.test(correct = FALSE)`) ve 2 × 2 Fisher (`fisher.test`) değerlerini hesaplar. Kodlanmış matris de R'a hazır verilir (Rust'ın yazdığı CSV), böylece R kodlamayı yeniden uygulamaz; kodlama ayrıca Rust birim testleriyle sınanır. *(benim kararım)*
- Çıktı: `validation/beklenen/*.json`, 17 anlamlı basamak. JSON'da ayrıca betiğin SHA-256'sı, okuduğu her girdi dosyasının (veri, atama, matris) SHA-256'sı ve `R.version.string` bulunur. Rust testi bütün özetleri denetler; biri tutmazsa "beklenen değerleri yeniden üretin" iletisiyle düşer.
- Tolerans: aşağıdaki "Gerçekleşen tolerans" kuralı bu ilk taslağın yerine geçer (proje sahibinin kararı). Permütasyon p-değeri karşılaştırmaya girmez.
- **Gerçekleşen tolerans** *(proje sahibinin kararı, 10 Aralık 2026; 1b planında uygulandı)*: sayısal işlevlerde saf göreli 1e-9 (y = 0 ise x = 0); R değeri 1e-12'den küçük olasılıklarda Rust değerinin 1e-12'den küçük olması yeter. `a` için saf göreli 1e-9. M için |ΔM| ≤ 1e-9 · max(|M|, 1e-6 · a). r ve `k_etkin` birebir. `kotu_kosullu` senaryosunda M için aynı biçimde 1e-6; tutulan özdeğer oranı [1e-9, 1e-8] aralığında, düşen oran ≤ 1e-12 olarak denetlenir. R betikleri Rust'taki bit düzeyi kurallarını (5.6) aynen uygular. `mahalanobis()` kontrolü tabakasız tam ranklı senaryoda `solve()` ile yapılır. Birleşik tabaka senaryosu `tabakali_birlesik` (n 50/50) aynı kurallarla eklenir: r = 8, r_denge = 7, M ve a için saf göreli fark ≤ 1,5e-15, özdeğer boşluğu koşulu sağlanır (sayılan oran 0,26, sıfır sayılan en çok 8,9e-17; yapısal sıfırlar serbest).
- **Biçim** *(1b planında karara bağlandı)*: beklenen JSON'lar düzdür (iç içe nesne yok; anahtar = değer). `karsilastir.R`, depodaki JSON'u yeniden üretilenle karşılaştırır: özetler birebir, değerler saf göreli 1e-12 (R sürümleri arası farkları yakalamak için).
- **Koşullanma.** M, eşiğin hemen üstündeki küçük tekil değerlere bölündüğü için kötü koşullu V'de iki ayrı SVD uygulaması 1e-9'dan çok ayrışabilir; eşiğe çok yakın bir tekil değer r'yi bile değiştirebilir. Bu yüzden: (a) r her senaryoda **birebir** karşılaştırılır; (b) 1e-9 kapısına giren senaryolar, sıfır sayılan yönler dışında tekil değer oranları eşikten en az 10³ kat uzak olacak biçimde kurulur (yapısal sıfırlar, ör. tabaka içinde sabit kuklalar, serbesttir) ve bu koşul R betiğinde denetlenip JSON'a yazılır; (c) ayrıca bilerek kötü koşullu bir senaryo (eşiğe yakın, neredeyse doğrusal bağımlı kuklalar) eklenir; onda yalnızca r eşitliği ve M için gevşek tolerans (1e-6) denetlenir. *(benim kararım)*
- **CI:** ana iş R kurmaz. Ayrı `validation` işi R'ı sabit sürümle kurar, betikleri koşar ve depodaki JSON'larla karşılaştırır; yalnızca `validation/**` ya da `testdata/**` değiştiğinde (`paths:` süzgeci), sürüm etiketinde ve elle tetiklendiğinde çalışır. Gerçekleşen tetikleyiciler *(1b planında karara bağlandı)*: ilgili dallar + `paths` (girdiyi belirleyen çekirdek kodu da dahil), etiketler ve `workflow_dispatch`.

**1c'de eklenenler** *(1c planında karara bağlandı; tolerans kuralı proje sahibinin kararı, 10 Aralık 2026)*: `validation/denge.R`, SMD, `t.test` (Welch), `chisq.test(correct = FALSE)` ve `fisher.test` değerlerini ve seyrek çok düzeyli tabloda `chisq.test(simulate.p.value = TRUE, B = 1e6)` p'sini (`set.seed(1)`) `validation/beklenen/denge.json`'a yazar. Rust testi `dogrulama_denge.rs`: p-değerleri saf göreli 1e-9 (R değeri < 1e-12 ise Rust < 1e-12 yeter); SMD, t ve ki-kare istatistiği |Δ| ≤ 1e-9 · max(|y|, 1e-6) (taban 1e-6: SMD sıfıra çok yakın olabildiği için, proje sahibinin kararı, 10 Aralık 2026); serbestlik derecesi saf göreli 1e-9; permütasyon p'si |Δ| ≤ 4 · √(p(1−p)/10.000) + 1e-4 (Rust B = 10.000, R B = 1e6); test türü birebir. Senaryolar: `tabakasiz`, `tabakali`, `tabakali_birlesik`, `kotu_kosullu` ve yeni `denge_seyrek` (40 kişi: 2 × 2 seyrek Fisher, 3 düzeyli seyrek permütasyon, toplamı 0 olup düşen düzey, `Eksik` düzeyi, iki grupta sıfır varyans) ile `denge_haric` (aynı veri, `ExcludeRows`). Senaryo kurulumu `tests/senaryolar/mod.rs`'te ortaktır.

### 6.5 Altın dosyalar

`testdata/altin/` altında senaryo başına: `AllocationResult`'ın kurallı JSON'u ve sonuç xlsx'inin SHA-256'sı. Test, aynı girdi ve yapılandırmayla yeniden hesaplayıp birebir karşılaştırır. Güncelleme yalnızca `EQUISET_ALTIN_GUNCELLE=1` ile yapılır ve sürüm notu gerektirir. *(benim kararım — xlsx baytlarının kendisini saklamak yerine özet: rust_xlsxwriter yükseltmesi içerik aynıyken baytı değiştirirse fark ayrıca görülür.)*

**Gerçekleşen biçim (1c)** *(1c planında karara bağlandı; yenileme kuralı proje sahibinin kararı, 10 Aralık 2026)*: senaryo başına `testdata/altin/1c-<senaryo>.json` iki alan taşır: `xlsx_sha256` (sonuç xlsx baytlarının SHA-256'sı) ve `sayfalar` (anlamsal döküm: Denge raporu ve Parametreler için hücre dökümü `tür:değer` biçiminde; Atama için sayfa dökümünün SHA-256'sı, dosya küçük kalsın diye). Beş senaryo: `ornek_kucuk`, `eksik_veri_ortalama`, `eksik_veri_disarida`, `tabakali_600`, `cokme` (tek tabakaya çökme). `cokme` girdisi bir kez üretilip `testdata/altin/cokme-girdi.xlsx` olarak **donmuştur** (bağımlılık yükseltmesinde yeniden üretilmez; `cokme_girdisi_donmus` SHA-256'sını sabitler). Yenileme kuralı: anlamsal altınlar hiçbir bağımlılık yükseltmesinde değişmez; yalnızca bayt düzeyindeki `xlsx_sha256`, rust_xlsxwriter/zip gibi bir yükseltmede anlamsal altınlar aynı kalırken bilinçli olarak yenilenir ve commit mesajında `altın xlsx baytları yenilendi: <bağımlılık> <eski> → <yeni>` biçiminde belirtilir. Uygulama: test, anlamsal fark yokken yalnızca bayt farkı varsa bu kuralı hatırlatan iletiyle düşer; anlamsal döküm değişmişse `EQUISET_ALTIN_GUNCELLE=1` güncellemeyi reddeder (yalnızca bilinçli değişiklikte `EQUISET_ALTIN_ANLAMSAL=1`). Aynı altın dosyalar `wasm32-wasip1` altında da doğrulanır (6.7). Ayrıca `sonuc_atama.rs`, her `testdata` dosyası için Atama sayfası gidiş-dönüşünü (kodlama ve `StrataPlan` bit düzeyinde aynı) sınar.

### 6.6 Performans

*(Aşağıdaki yöntem 1c'de değişti; bkz. "Gerçekleşen ölçüm yöntemi".)* criterion ile `buyuk-1000.xlsx` (1.000 kişi × 15 değişken) üzerinde `Allocator::new` + p_a = 0,01 ve 0,001 için kabul edilene kadar çekim süresi. Sonuç, makine bilgisiyle `docs/faz1-performans.md`'ye yazılır. Planın "birkaç saniye" beklentisi bu ölçümle karşılaştırılır; Faz 1'de bir eşik kapısı yoktur.

**Gerçekleşen ölçüm yöntemi** *(1c planında karara bağlandı)*: criterion yerine `std::time::Instant` kullanan bir örnek program (`crates/core/examples/performans.rs`, girdi `include_bytes!` ile gömülü) yazıldı; böylece aynı program hem yerelde hem `wasm32-wasip1` altında wasmtime ile çalışır (criterion wasm32'de çalışmaz). Çekirdek kitaplık saati hâlâ okumaz; saat yalnızca örnektedir. 1.000 × 15, her p_a (nominal) için 5 tohum, tabakasız ve İl tabakalı; `new`, çekim, `finish` (denge raporu dahil) ve `sonuc_yaz` süreleri ayrı ölçülür. Sonuçlar, makine bilgisi ve komutlar `docs/faz1-performans.md`'dedir.

### 6.7 Yerel = wasm32 (Faz 1'de)

Anti-hedeflerden biri yerel ile WASM'ın ayrışması olduğu ve sonuç dosyası biçimi Faz 1'de sabitlendiği için bu denetim Faz 2'ye bırakılmaz. CI'a bir iş eklenir: çekirdeğin tekrar üretilebilirlik ve altın dosya testleri `wasm32-wasip1` hedefinde derlenip wasmtime altında koşar (wasmtime, binaryen gibi sabit sürümle ve SHA-256 doğrulamasıyla indirilir). Çekirdek `std` aşkın işlevleri kullanmadığı için (5.1-3) `wasm32-wasip1` ile tarayıcıdaki `wasm32-unknown-unknown` aynı kayan nokta yolunu izler; tarayıcıdaki asıl denetim Faz 2'de wasm-bindgen-test ile yapılır. İş 1b'de eklenir; altın dosya testleri 1c'de ona bağlanır. *(benim kararım)* Gerçekleşen biçim *(1b planında karara bağlandı)*: `wasm32-wasip1` + wasmtime işi (wasmtime sürümü ve SHA-256'sı `tools.env`'de) `tekrar_uretim` testini koşar; bu test bit düzeyinde birebir altın değerleri (gruplar, çekim sayısı, m ve a'nın bitleri) denetler.

## 7. Alt planlar

Her alt plan ayrı bir uygulama planı (`superpowers:writing-plans`) ve ayrı bir dal olur.

**1a — Ortak tipler, okuma, şema, kodlama**

- 5.2'deki tipler, 5.9'daki hata/uyarı tipleri, 5.1'deki belirlenimcilik altyapısı (ChaCha anahtar kurulumu, akışlar, aralıklı tamsayı, Clippy yasakları, `math` modülünün iskeleti).
- 5.3 ve 5.4; testdata-gen eklemeleri; `testdata/bicimler/` (proje sahibinin Excel adımı bu alt planın başında istenir).
- Çıkış: dört biçimden okuma testi, şema önerileri her testdata dosyasında beklenen, kodlama birim ve özellik testleri.

**1b — Tabakalama, yeniden rastgeleleme, R altyapısı**

- 5.5, 5.6; `math` modülünde χ² yüzdeliği; 5.1-6'daki doğrusal cebir doğrulaması.
- `validation/` betikleri, beklenen JSON'lar, özet denetimi, ayrı CI işi.
- 6.3'teki istatistiksel testler.
- Çıkış: özellik testleri, χ² uyumu, kabul oranı, M/r/a için R eşleşmesi.

**1c — Denge raporu, Excel yazma, parametreler**

- 5.7, 5.8; `math` modülünde t, ki-kare, Fisher; SMD/Welch/ki-kare/Fisher için R eşleşmesi.
- Gidiş-dönüş testi, altın dosyalar, performans ölçümü, kılavuz 6.1–6.3.
- Çıkış: Faz 1 çıkış kapısının tamamı (bkz. 8).

## 8. Faz 1 çıkış kapısı (bitti tanımı)

1. Özellik testleri: grup ve tabaka sayıları tam tutuyor, hiçbir tabaka taşmıyor, aynı tohum aynı sonucu veriyor.
2. p_a = 1 iken M'nin dağılımı χ²(r) ile uyumlu; tabakalı ve tabakasız senaryolarda kabul oranı p_a'nın ±%20'si içinde (en az 200 kabulle).
3. Mahalanobis (M, r, a), SMD, Welch t ve ki-kare değerleri `validation/` R betikleriyle 1e-9 toleransla aynı.
4. Altın dosyalar birebir aynı çıktıyı veriyor; Atama sayfası gidiş-dönüşü bit düzeyinde aynı.
5. 1.000 kişi × 15 değişkende atama süresi ölçülüp `docs/faz1-performans.md`'ye kaydedilmiş.
6. `scripts/check-core-deps.sh` ve mevcut CI geçiyor; çekirdekte `std` aşkın kayan nokta yöntemi kullanılmıyor (Clippy).
7. Tekrar üretilebilirlik ve altın dosya testleri `wasm32-wasip1` altında da geçiyor ve yerel sonuçla aynı (6.7).

**Durum** *(1c sonunda; kanıtlar, test adları ve commit'ler `docs/faz1-kapi.md`'dedir)*: 1 geçti; 2 geçti; 3 geçti (ölçüt ve denge istatistikleri); 4 geçti; 5 geçti (`docs/faz1-performans.md`); 6 geçti (`pnpm ci:yerel` 1–11. adımlar; e2e'de yerel Firefox başlamadı, CI'da koşar); 7 geçti (CI `wasm-esitlik` işi; wasmtime 48.0.11 ile yerelde 1c görev 6'da koşuldu). Kapı engelleyen açık madde yoktur; açık kalanlar (Faz 0 `export`, `main`'e birleştirme) `docs/faz1-kapi.md`'de yazılıdır.

## 9. Plandan sapmalar ve Karar 1'in yorumu (onaylandı)

- **statrs yerine `libm` üzerinde kendi `math` modülü (5.1-4).** statrs, `std`'nin platforma bağlı matematik işlevlerini kullandığı için yerel ve WASM derlemelerinin aynı a eşiğini ve aynı p-değerlerini bit düzeyinde vereceğini garanti edemez. statrs yalnızca geliştirme bağımlılığıdır; log-gamma, düzenli tamamlanmamış gamma ve beta, χ² yüzdeliği, t ve χ² dağılım işlevleri ve hipergeometrik olasılıklar `libm` üzerine yazılır. Proje sahibi onayladı (10 Aralık 2026).
- **Rank eşiği ölçeklenmiş V'de (5.6).** Karar 1'deki "en büyük tekil değerin 1e-10 katı" eşiği, sütunlar havuz standart sapmasıyla ölçeklendikten sonra uygulanır. Proje sahibi onayladı (10 Aralık 2026).

## 10. Diğer belge işleri

- `docs/faz0-kontrol.md`: proje sahibi bütün elle denetimlerin geçtiğini bildirdi (10 Aralık 2026). Zorunlu ve isteğe bağlı satırlar "geçti" ve tarihle işlenir; sürüm ve "Deneyen" hücreleri proje sahibine bırakılır.
- `docs/kilavuz.md`: tabakalı ölçüt ve kontenjanlarla ilgili iki açık soru `d420b7d` commit'inde Karar 1 ve Karar 2'ye göre zaten kapatılmıştır. 1b'de 2.3'teki "Sözde ters ve rank" paragrafına ölçekleme kuralı eklenir (ve `docs/plan.md`'deki Karar 1 açıklamasına bir cümle); 6.1–6.3 bölümleri 1c'de doldurulur.

## 11. Derleyiciye bırakılanlar

- Tip ve alan adları, modül içi dosya düzeni, `Progress` alanlarının ayrıntısı.
- Hata ve uyarı ayrıntı alanları (kodlar bağlayıcıdır).
- Denge raporu sayfasının görsel biçimi (ondalık basamak, sütun genişliği, işaret biçimi).
- testdata-gen'e eklenecek dosyaların kesin içeriği (kapsam 6.1'de bağlayıcı).
- `math` modülündeki sayısal algoritmaların seçimi (R'la 1e-9 eşleşme ve 5.1-3 koşuluyla).
- Çekirdek sürüm numarasının Faz 1 sonunda ne olacağı.
