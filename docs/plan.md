# Dengeli grup atama aracı: geliştirme planı

Dec 8, 2026 · @Kubilay

## Özet

Araç, katılımcı listesi içeren bir Excel dosyasını demografik özellikleri dengeli olacak şekilde deney ve kontrol grubuna ayırır. Atama tabakalı yeniden rastgeleleme ile yapılır; deney bittikten sonra aynı tasarıma uygun bir randomizasyon testiyle analiz edilir. Tüm hesap tarayıcıda çalışır ve veri bilgisayardan çıkmaz.

| Konu | Karar |
| --- | --- |
| Hesap çekirdeği | Rust, WebAssembly'e derlenir |
| Arayüz | TypeScript + React |
| Dağıtım | Çevrimdışı açılan tek HTML dosyası |
| Atama yöntemi | Tabakalı yeniden rastgeleleme, Mahalanobis uzaklığı ölçütü |
| v1 ek özellikleri | Tabakalama, deney sonrası randomizasyon testi |
| Ölçek | Dosya başına 600+ katılımcı; hedef 10.000 kişiye kadar akıcı çalışma |
| Ekip | Rust ve TypeScript bilen geliştiriciler |

Tahmini süre: v1.0 için 8–10 hafta, analiz modu için 2–3 hafta daha (ilk tahmin; analiz modu ve İngilizce arayüz v1.0'a girer, bkz. [`docs/v100-yol-haritasi.md`](v100-yol-haritasi.md)).

## Kapsam ve gereksinimler

v1 iki gruplu (deney/kontrol) atamayı ve deney sonrası analizi kapsar. İkiden fazla grup ve komut satırı sürümü kapsam dışıdır, ama mimari bunlara kapıyı açık bırakır.

**İşlevsel gereksinimler**

1. xlsx, xls, xlsb ve ods dosyalarını okur; kullanıcı sayfayı ve başlık satırını seçer.
2. Her sütun için tür önerir (kimlik, sayısal, kategorik, tabaka, kullanılmayacak); kullanıcı değiştirebilir.
3. Deney ve kontrol grubu büyüklükleri ayrı ayrı girilir. Toplamları katılımcı sayısından az olabilir; kalanlar "Atanmadı" olarak işaretlenir.
4. Bir ya da birkaç kategorik sütun tabaka olarak seçilebilir; her tabakada gruplar orantılı dağıtılır.
5. Atama, önceden belirlenen denge ölçütünü sağlayana kadar yeniden rastgelelenir. Kullanıcı her atamada kabul olasılığını (p\_a: 0,05, 0,01 ya da 0,001) ve eksik veri yöntemini seçer.
6. Denge raporu her değişken için grup ortalamalarını ya da oranlarını, SMD'yi ve p-değerini gösterir.
7. Sonuç üç sayfalı bir Excel dosyası olarak indirilir: Atama, Denge raporu, Parametreler.
8. Aynı dosya, aynı tohum ve aynı araç sürümü her zaman aynı atamayı üretir.
9. Analiz modu, sonuç dosyasına eklenen sonuç değişkeni sütununu okur; randomizasyon testi ve güven aralığı hesaplar.

**İşlevsel olmayan gereksinimler**

- Gizlilik: hiçbir ağ isteği yapılmaz, dosya hiçbir yere gönderilmez.
- Çevrimdışı: HTML dosyası çift tıklanarak (file://) Chrome, Edge, Firefox ve Safari'nin güncel sürümlerinde açılır.
- Performans: 1.000 katılımcı ve 15 değişkenle atama birkaç saniyede biter; uzun işlerde ilerleme gösterilir ve iş iptal edilebilir.
- Denetlenebilirlik: Parametreler sayfası atamayı yeniden üretmeye yetecek her bilgiyi içerir; girdi dosyasının SHA-256 özeti de kaydedilir.
- Arayüz dili: Türkçe.

**Kapsam dışı (v1)**

- İkiden fazla grup, komut satırı sürümü, sunucu, kullanıcı hesapları, merkezi kayıt.
- Değişkenlere önem ağırlığı ya da katman verme.
- Seçilen alt kümenin tüm listeyi de temsil etmesi için ikinci bir denge ölçütü.
- Kovaryat ayarlı analiz (regresyon).

Bunların hepsi v2 adayıdır.

## Mimari

Araç, tarayıcıda çalışan üç katmandan oluşur: TypeScript arayüz, Web Worker ve WebAssembly'e derlenmiş Rust çekirdeği. Ağ bağlantısı kullanılmaz; dosya yalnızca tarayıcının belleğinde işlenir.

&#91;embedded content: Mimari · 3 katman, 6 çekirdek modülü\]

Arayüz dosyanın baytlarını ve ayarları Worker'a, Worker da Rust çekirdeğine iletir; sonuç ve rapor aynı yoldan geri döner. Vurgulu modül, yöntemin kalbi olan yeniden rastgelelemedir.

**Temel tasarım kararları**

- Excel okuma ve yazma da Rust'ta yapılır; TypeScript dosya biçimlerini hiç bilmez. Böylece aynı girdi her ortamda aynı çıktıyı verir.
- Hesap Worker'da koşar; arayüz uzun işlerde donmaz ve iş iptal edilebilir.
- Çekirdek saf Rust kütüphanesidir; WASM katmanı yalnızca ince bir bağlamadır.

## Yöntem: tabakalı yeniden rastgeleleme

Seçilen atama, önceden sabitlenmiş denge ölçütünü sağlayan ilk rastgele çekimdir. Böylece denge iyileşir ama atama rastgele kalır (Morgan ve Rubin, 2012). Ölçüt ve eşik çalıştırmadan önce belirlenir ve sonradan değiştirilmez.

**Denge ölçütü.** Her çekim, deney ve kontrol ortalamaları arasındaki tabaka ağırlıklı farkın Mahalanobis uzaklığıyla puanlanır (Karar 1, 9 Aralık 2026):

```latex
d = \sum_s w_s \left( \bar{x}_{T,s} - \bar{x}_{C,s} \right), \qquad w_s = \frac{m_s}{m}
```

```latex
V = \sum_s w_s^2 \left( \frac{1}{n_{T,s}} + \frac{1}{n_{C,s}} \right) S_s, \qquad M = d^\top V^{+} d
```

m\_s tabakadaki deney + kontrol sayısı, m = n\_T + n\_C; S\_s tabaka içi kovaryans matrisidir ve tabakadaki tüm kişilerden bir kez hesaplanır. V tasarıma göre fark vektörünün kovaryansıdır; V⁺ sözde terstir. Serbestlik derecesi r = rank(V)'dir; en büyük tekil değerin 1e-10 katından küçük tekil değerler sıfır sayılır. Eşik a, χ²(r) dağılımının p\_a yüzdeliğidir; a ve r Parametreler sayfasına yazılır. Tabaka yoksa (tek tabaka) formül klasik biçime indirgenir: M = (x̄\_T − x̄\_C)ᵀ [(1/n\_T + 1/n\_C) S]⁺ (x̄\_T − x̄\_C), S tüm havuzun kovaryansıdır.

Tabaka değişkenlerinin kuklaları değişken listesinde kalır: normal tabakalarda bu yönler V'de sıfırdır ve sözde ters onları dışarıda bırakır; birleştirilmiş "Küçük tabakalar" tabakasında ise dengelenirler. Kabul oranının p\_a'dan sapması randomizasyon testinin geçerliliğini bozmaz, çünkü analiz aynı a eşiğini Parametreler sayfasından okur ve atama sürecini birebir taklit eder.

**Adımlar**

1. Değişken matrisi: sayısal sütunlar olduğu gibi alınır. Kategorik sütunlar kukla değişkenlere çevrilir (L düzey için L−1 sütun). Toplam sütun sayısı K olur; ölçütün serbestlik derecesi r = rank(V) ≤ K'dır.
2. Eksik değerler: kullanıcı her atamada iki yöntemden birini seçer. Varsayılan yöntemde sayısal sütuna ortalama atanır ve bir "eksik" gösterge sütunu eklenir, kategorik sütunda "Eksik" ayrı bir düzey olur. Diğer yöntemde eksik verisi olan kişiler atanmaz ve "Atanmadı" olarak işaretlenir.
3. Tabakalar (Karar 2, iki aşamalı paylaştırma): seçilen tabaka sütunlarının her birleşimi bir tabakadır.
   - Küçük tabaka: N\_s × min(n\_T, n\_C) / N < 1 olan tabakalar tek bir "Küçük tabakalar" tabakasında birleşir. Bu tabaka da küçükse en küçük normal tabakayla birleşir. Tek tabaka kalırsa tabakalama devre dışı kalır ve uyarı verilir.
   - Aşama 1: m < N ise m\_s, m × N\_s / N üzerinden en büyük kalan yöntemiyle bulunur; m = N ise m\_s = N\_s.
   - Aşama 2: n\_T,s, n\_T × m\_s / m üzerinden en büyük kalan yöntemiyle bulunur; n\_C,s = m\_s − n\_T,s.
   - Eşitlikler tohumla bozulur. Bir tabakada kollardan biri 0 kalırsa o tabaka küçük sayılır ve birleştirme adımına dönülür.
   - Garanti: n\_T × m\_s / m ≤ m\_s olduğundan hiçbir tabakaya kişi sayısından fazla kontenjan düşmez; toplamlar tam tutar; her tabakada her kolun orantıdan sapması 1 kişiden azdır. Birleştirmeler Parametreler sayfasına ve uyarılara yazılır.
4. Çekim: her tabakada katılımcılar Fisher–Yates ile karıştırılır; ilk n\_T,s kişi deney, sonraki n\_C,s kişi kontrol, kalanlar "Atanmadı" olur.
5. Kabul: M ≤ a ise çekim kabul edilir, değilse 4. adıma dönülür. p\_a = 0,001 iken ortalama 1.000 çekimde bir kabul gelir.
6. Rapor: kabul edilen atama için her değişkenin SMD'si ve p-değeri hesaplanır.

**Varsayılan ayarlar**

| Ayar | Seçenekler ve varsayılan | Not |
| --- | --- | --- |
| p\_a (kabul olasılığı) | 0,05 / 0,01 / 0,001; 0,01 ön seçili | Her atamada seçilir; ortalama 20 / 100 / 1.000 çekimde bir kabul |
| Eksik veri | Ortalama + gösterge (varsayılan) ya da eksik satırları dışarıda bırakma | Her atamada seçilir |
| Tohum | Otomatik (crypto.getRandomValues) | Elle değiştirilebilir |
| Azami çekim | 1.000.000 | Aşılırsa hata ve öneri gösterilir |
| SMD uyarı eşiği | 0,1 | Raporda işaretlenir; kabul ölçütü değildir |
| Nadir düzey | %5 altı | "Diğer" altında birleştirme önerilir |

Seçilen p\_a, eksik veri yöntemi ve tohum Parametreler sayfasına yazılır; analiz modu bu değerleri oradan okur.

**Rastgele sayı üreteci.** ChaCha tabanlı üreteç (rand\_chacha) 64 bitlik tohumla başlatılır. Sürümü kilitlenir, çünkü üreteç değişirse aynı tohum farklı atama verir.

**SMD.** Sayısal değişkende (ort\_T − ort\_C) / √((s\_T² + s\_C²) / 2). Kategorik düzeyde (p\_T − p\_C) / √((p\_T(1 − p\_T) + p\_C(1 − p\_C)) / 2).

**p-değerleri.** Sayısal değişkende Welch t-testi, kategorikte ki-kare testi kullanılır. Beklenen frekansı 5'in altında hücre varsa 2×2 tabloda Fisher kesin testine, büyük tablolarda permütasyon p-değerine geçilir. Raporda SMD birincil, p-değeri ikincil gösterilir; p > 0,05 eşitliğin kanıtı değildir.

**Atanmayanlar.** Deney ve kontrol toplamı katılımcı sayısından azsa atanmayan kişiler de rastgele belirlenir (4. adım). Ölçüt yalnızca deney ile kontrolü karşılaştırır.

## Deney sonrası analiz: randomizasyon testi

Analiz, atamadaki ölçütün aynısını sağlayan atamalar üzerinden kurulan bir randomizasyon testidir. Klasik t-testi bu tasarımda temkinli (gereğinden geniş) sonuç verebilir; test atama sürecini birebir taklit ettiği için geçerli kalır.

**Akış**

1. Kullanıcı, aracın ürettiği sonuç dosyasına bir sonuç değişkeni sütunu ekler ve dosyayı analiz modunda açar.
2. Araç Parametreler sayfasını okur ve atamayı aynı tohumla yeniden üretir. Grup sütunuyla birebir eşleşmezse durur ve uyarır (dosya değiştirilmiş ya da başka sürümle üretilmiş olabilir).
3. Gözlenen etki τ̂: tabaka ağırlıklı fark, ağırlıklar w\_s = m\_s / m.
4. Referans dağılımı: atananlar sabit tutulur, aynı tabakalar, aynı V ve aynı a eşiğiyle, atama tohumundan türetilen bir analiz tohumundan B = 10.000 kabul edilebilir atama üretilir. Atamalar saklanmaz; her atama için yalnızca gereken sayılar saklanır.
5. p-değeri: p = min(1, 2 × küçük tek yönlü p); her tek yönlü p (1 + #{…}) / (1 + B).
6. Güven aralığı: %100(1 − α), sabit toplamsal etki varsayımıyla eşit kuyruklu ters çevirme; sınırlar kesin hesaplanır.
7. Rapor: τ̂, p-değeri ve Monte Carlo standart hatası, güven aralığı, B, analiz tohumu, randomizasyon dağılımının histogramı ve ayrılma raporu.

Ayrıntılar ve gerekçeler (18 Aralık 2026'da verilen beş karar): `docs/superpowers/specs/2026-12-18-v050-analiz-modu-design.md`.

**Hesap yükü.** B kabul edilebilir atama için yaklaşık B / p\_a çekim gerekir. Her çekim N × K işlem tuttuğu için iş saniyelerden dakikalara, en kötü durumda saate uzayabilir; paralel işçiler, ilerleme çubuğu ve iptal vardır. p\_a tasarımın parçası olduğu için analizde değiştirilemez; B de kullanıcı tarafından değiştirilemez.

**Eksik sonuçlar.** Sonucu eksik (deneyden ayrılan) katılımcılar istatistiğin dışında kalır; referans dağılımı yine bütün atananlarla kurulur. Ayrılma oranları aynı randomizasyon testiyle karşılaştırılır ve WWC ayrılma sınırlarına göre sınıflandırılır.

**Kapsam sınırı.** Test istatistiği tabaka ağırlıklı farktır; kovaryat ayarlı istatistik v1.0'ın kapsamı dışındadır.

**Görev (v0.5.0 uygulaması, proje sahibi, 19 Aralık 2026):** `docs/kilavuz.md` §2.11 (*p* formülü, "varsayılan B = 2.000"), §3.1 (B = 2.000 sütunu), §3.3 ("Değiştirilebilen tek şey B'dir" → "Kullanıcının seçtiği tek şey analiz α'sıdır.") ve §3.4 ("B = 2.000 için" örneği) analiz modu spec'ine göre güncellenir. Analiz modu bölümüne, Tabakalar sayfasındaki sayıların çok küçük tabakalarda kimin ayrıldığını gösterebileceğini söyleyen cümle eklenir (spec §4.4).

## Rust çekirdeği

Çekirdek, WebAssembly'den bağımsız saf bir Rust kütüphanesidir; WASM bağlamaları ayrı ve ince bir crate'tedir. Böylece testler yerelde hızlı koşar ve ileride komut satırı sürümü aynı çekirdeği kullanabilir.

```text
grup-atama/
  crates/
    core/        saf Rust: okuma, kodlama, atama, rapor, analiz, yazma
    wasm/        wasm-bindgen bağlamaları, TypeScript tipi üretimi
  web/           TypeScript arayüz (Vite)
  testdata/      sentetik Excel dosyaları ve beklenen çıktılar
  validation/    R betiğleri ve simülasyonlar
```

**Modüller**

| Modül | Sorumluluk | Kütüphane |
| --- | --- | --- |
| io::read | Excel'i bayt dizisinden okur, hücre türlerini ayıklar | calamine |
| schema | Sütun türü tahmini, ondalık virgül, metin olarak saklanmış sayılar, tarih sütunları | — |
| encode | Kukla değişkenler, eksik veri göstergeleri, nadir düzey birleştirme | — |
| strata | Tabaka oluşturma, orantılı paylaştırma | — |
| rerand | Çekim, Mahalanobis uzaklığı, kabul döngüsü | nalgebra, rand\_chacha |
| balance | SMD, Welch t, ki-kare, Fisher kesin testi, permütasyon | statrs |
| analysis | Randomizasyon testi, güven aralığı | statrs |
| io::write | Üç sayfalı sonuç Excel'i | rust\_xlsxwriter (wasm özelliği) |
| params | Ayar ve sonuç modeli, sürüm bilgisi, SHA-256 özeti | serde, sha2 |

**WASM arayüzü**

Tarayıcıda tek iş parçacığı olduğundan uzun işler parçalara bölünür. Worker, her parça arasında ilerleme bildirir ve iptal mesajına bakar.

| Dışa açılan | Girdi | Çıktı |
| --- | --- | --- |
| inspect() | Dosya baytları | Sayfalar, başlıklar, önerilen türler, ilk 20 satır |
| Allocator: new() → step(n) → finish() | Dosya baytları + AllocationConfig | İlerleme, sonra AllocationResult (atama, rapor, parametreler) |
| export() | AllocationResult | Sonuç Excel'inin baytları |
| Analyzer: new() → step(n) → finish() | Sonuç dosyası baytları + AnalysisConfig | İlerleme, sonra AnalysisResult |

Tipler Rust'ta tanımlanır ve tsify ile TypeScript tiplerine çevrilir; sınırda serde-wasm-bindgen kullanılır. Böylece tek doğruluk kaynağı Rust tipleridir.

**Kurallar**

- Bağımlılık sürümleri Cargo.lock ile kilitlenir. rand\_chacha, nalgebra ve statrs yükseltmeleri tekrar üretilebilirlik testleri geçmeden birleştirilmez.
- Çekirdekte paralellik ve toplama sırasını değiştiren optimizasyon yoktur; aynı girdi bit düzeyinde aynı sonucu vermelidir.
- panic yerine tipli hata (thiserror) kullanılır; her hata kodu arayüzde Türkçe bir mesaja eşlenir.

## TypeScript arayüzü

Arayüz beş adımlı bir sihirbazdır; ayrı bir analiz modu, sonuç dosyasıyla başlar. Hesabın tamamı Worker'daki WASM çekirdeğinde yapılır; arayüz yalnızca durumdan ve görüntüden sorumludur.

**Atama akışı**

1. Dosya: sürükle-bırak ya da seç; sayfa ve başlık satırı seçimi; ilk 20 satırın önizlemesi.
2. Sütunlar: her sütun için tür (Kimlik, Sayısal, Kategorik, Tabaka, Kullanma), eksik sayısı, düzey sayısı. Uyarılar: sabit sütun, çok düzeyli kategorik, yinelenen kimlik.
3. Ayarlar: deney ve kontrol sayısı (kalan kişi sayısı canlı görünür), grup etiketleri, p\_a (0,05 / 0,01 / 0,001), tohum, eksik veri yöntemi. Ayarlar JSON şablonu olarak kaydedilip yüklenebilir.
4. Çalıştır: çekim sayısı, şu ana kadarki en küçük M, iptal düğmesi.
5. Sonuç: M ve eşik, denge tablosu (|SMD| ≥ 0,1 olanlar işaretli), Love grafiği (değişken başına SMD noktaları), Excel indirme.

**Analiz modu:** sonuç dosyasını yükle → yeniden üretim kontrolü → sonuç değişkeni sütununu ve B'yi seç → çalıştır → etki, p-değeri, güven aralığı, randomizasyon dağılımı histogramı.

**Teknik seçimler**

| Konu | Seçim | Neden |
| --- | --- | --- |
| Derleme | Vite + vite-plugin-singlefile | Tek HTML çıktısı |
| UI kütüphanesi | React | Yaygın ekosistem; paket boyutu WASM ikilisinin yanında önemsiz |
| Durum | Sihirbaz adımlarına bağlı tek durum ağacı (useReducer) | Basit ve test edilebilir |
| Grafikler | Elle SVG (Love grafiği, histogram) | Ek kütüphane yok |
| Worker iletişimi | Tipli mesaj protokolü: komut, ilerleme, sonuç, hata, iptal | İlerleme ve iptal için |
| Dosya indirme | Blob + `<a download>` | file:// altında çalışır |
| Erişilebilirlik | Klavyeyle tam kullanım; renge ek olarak simge ya da metin | Raporlar renk körlüğü olanlar için de okunur |

## Tek HTML dosyası olarak paketleme ve dağıtım

Her sürüm, arayüz kodunu, Worker kodunu ve WASM ikilisini içinde taşıyan tek bir HTML dosyasıdır. Dosya çift tıklanınca internet olmadan açılır. Hedef boyut 5 MB'ın altı.

**Derleme hattı**

1. `wasm-pack build --target web --release`, ardından `wasm-opt -Oz`.
2. WASM ikilisi base64 olarak bir TypeScript modülüne gömülür ve çalışma anında `WebAssembly.instantiate` ile baytlardan başlatılır.
3. Worker kodu Vite'ın inline worker desteğiyle bir Blob URL'den başlatılır.
4. vite-plugin-singlefile tüm JavaScript ve CSS'i HTML'e gömer.
5. Çıktı: `grup-atama-v1.0.0.html` ve yanında SHA-256 özeti.

**file:// kısıtları**

| Kısıt | Çözüm |
| --- | --- |
| Yerel dosya fetch ile yüklenemez | Her şey HTML'e gömülüdür |
| Ayrı dosyadan Worker açılamaz | Blob URL'den inline Worker |
| SharedArrayBuffer yok, çoklu iş parçacığı yok | Tek iş parçacıklı çekirdek; iş parçalara bölünür |
| localStorage davranışı tarayıcıya göre değişir | Ayarlar JSON şablon dosyası olarak dışa ve içe aktarılır |

**Sürümleme ve dağıtım**

- Anlamsal sürümleme kullanılır. Atama sonucunu değiştirebilecek her değişiklik (üreteç, kodlama, ölçüt) sürüm notunda açıkça yazılır.
- Sürüm numarası arayüzde ve Parametreler sayfasında görünür.
- Eski sürümlerin HTML dosyaları arşivde saklanır; eski bir atamayı yeniden üretmek için o sürüm gerekir.
- Dağıtım kurum içi paylaşım klasörü ya da e-postayla yapılır. Her sürümün SHA-256 özeti yayımlanır, ekip kendi kopyasını doğrulayabilir.
- Analiz modu, dosyayı üreten sürümden farklı bir sürümde açılırsa uyarır.

## Test ve doğrulama

Doğrulama üç şeyi kanıtlamalı: kod doğru çalışıyor, istatistik doğru hesaplanıyor, araç gerçek dosyalarla çalışıyor. Gerçek katılımcı verisi depoya girmez; testler sentetik veriyle yapılır.

| Katman | Ne test edilir | Araç |
| --- | --- | --- |
| Birim | Her modül ve sınır durumları | cargo test |
| Özellik testleri | Grup ve tabaka sayıları tam tutuyor; aynı tohum aynı sonucu veriyor; M ≥ 0 | proptest |
| Altın dosyalar | testdata/ dosyalarında çıktı beklenenle birebir aynı | cargo test (anlık görüntü) |
| WASM = yerel | Aynı girdi WASM'da ve yerelde aynı atamayı veriyor | wasm-bindgen-test |
| İstatistiksel | p\_a = 1 iken M dağılımı χ²(r) ile uyumlu; tabakalı ve tabakasız senaryolarda kabul oranı p\_a'nın ±%20'si içinde (en az 200 kabulle ölçülür); sıfır hipotezi altında testin tip-I hatası α'ya yakın | Rust simülasyonları |
| Çapraz kontrol | Mahalanobis, SMD, Welch t ve ki-kare değerleri R ile aynı (10⁻⁹ tolerans) | validation/ R betiğleri |
| Uçtan uca | Derlenmiş HTML file:// ile Chromium, Firefox ve WebKit'te açılıyor, akış tamamlanıyor | Playwright |
| Performans | 1.000 kişi × 15 değişken atama süresi; 10.000 kişi sınırı | criterion + tarayıcı ölçümü |

**Altın dosyalardaki zor durumlar:** Türkçe karakterli başlıklar, birleştirilmiş hücreler, boş satırlar, metin olarak saklanmış sayılar, ondalık virgül, xls ve ods biçimleri, tek düzeyli kategorik, sabit sütun, tamamen boş sütun, yinelenen kimlik, 40 düzeyli kategorik.

Sürekli entegrasyon her değişiklikte tüm katmanları koşar ve derlenmiş HTML'i yapıt olarak ekler.

## Yol haritası

Deney sonrası analiz modu ve İngilizce arayüz v1.0'a girer; v1.0 her şeyin tamamlandığı sürümdür (proje sahibi kararı, 18 Aralık 2026). Aşamalar ve kapı ölçütleri: [`docs/v100-yol-haritasi.md`](v100-yol-haritasi.md).

&#91;embedded content: Yol haritası · 5 faz, 3 kapı\]

Her kapı, sonraki faza geçmeden önce sağlanması gereken ölçütü gösterir; v1.0 yayını pilot onayına bağlıdır.

**İlk hafta yapılacaklar**

- [ ] Kararları kullanıcı kılavuzu taslağına yaz: p\_a seçenekleri, eksik veri yöntemleri, tohum kuralı.
- [ ] Cargo ve pnpm workspace ile CI iskeletini kur.
- [ ] file:// prototipi: WASM'ı gömülü baytlardan başlat, Blob URL'den Worker aç, dosya indir; üç tarayıcıda dene.
- [ ] 10 sentetik test dosyasını ve beklenen çıktılarını hazırla.

## Riskler ve kararlar

En büyük iki risk, file:// davranışının tarayıcılar arasında farklı olması ve kullanıcıların beğenmedikleri atamayı yeniden çalıştırmasıdır. İlki Faz 0'daki prototiple, ikincisi kılavuzdaki kural ve Parametreler sayfasındaki kayıtla yönetilir.

| Risk | Etki | Önlem |
| --- | --- | --- |
| file:// davranışı tarayıcıya göre değişir | Araç bazı bilgisayarlarda açılmaz | Faz 0'da WASM + Worker + indirme prototipi; 3 tarayıcıda uçtan uca test |
| Kullanıcı atamayı beğenmeyip yeni tohumla yeniden çalıştırır | Rastgelelik bozulur, seçim yanlılığı doğar | Kılavuzda "her çalışma için bir kez çalıştır" kuralı; tohum ve çalıştırma zamanı Parametreler sayfasına yazılır |
| Analizde hesap yükü (B / p\_a çekim) | Uzun bekleme | Parçalı çalışma, ilerleme çubuğu, ayarlanabilir B |
| Bağımlılık güncellemesi sonucu değiştirir | Eski atamalar yeniden üretilemez | Kilitli sürümler, altın dosya testleri, eski HTML arşivi |
| Çok düzeyli kategorikler K'yı büyütür | Kabul zorlaşır, S tekilleşir | Nadir düzey birleştirme, sözde ters, uyarı |
| Küçük tabakalar | Orantılı paylaştırma kaba kalır | N\_s × min(n\_T, n\_C) / N < 1 olan tabakalar "Küçük tabakalar"da birleşir; birleştirme uyarısı ve Parametreler kaydı |

**Kararlar**

| Konu | Karar |
| --- | --- |
| Kabul olasılığı (p\_a) | Kullanıcı her atamada 0,05, 0,01 ya da 0,001 seçer; 0,01 ön seçili |
| Eksik demografik veri | Kullanıcı her atamada seçer: ortalama + eksik göstergesi (varsayılan) ya da eksik satırları dışarıda bırakma |
| Tohum | Otomatik üretilir, elle değiştirilebilir; "her çalışma için bir kez çalıştır" kuralı kılavuzda |
| Deneyden ayrılanlar | Tam veriyle analiz; ayrılma oranları gruplara göre raporlanır, karşılaştırılır ve uyarı gösterilir |
| Alt kümenin listeyi temsil etmesi | v1'de aranmaz; yalnızca deney ile kontrol arasındaki denge ölçülür |
| Değişken ağırlıkları | v2 kapsamında |
| Arayüz kütüphanesi | React |
| Tabakalı denge ölçütü | Tabaka ağırlıklı fark d, tasarıma göre kovaryans V, M = dᵀV⁺d, serbestlik derecesi r = rank(V) (Karar 1, 9 Aralık 2026) |
| Tabaka kontenjanları | Küçük tabakaları birleştiren iki aşamalı paylaştırma: önce m\_s, sonra n\_T,s (Karar 2, 9 Aralık 2026) |

## Kaynaklar

- Morgan, K. L. ve Rubin, D. B. (2012). [Rerandomization to improve covariate balance in experiments](https://arxiv.org/abs/1207.5625). Annals of Statistics 40(2).
- Li, X., Ding, P. ve Rubin, D. B. (2018). [Asymptotic theory of rerandomization in treatment-control experiments](https://arxiv.org/pdf/1604.00698v3). PNAS.
- [calamine](https://docs.rs/crate/calamine/0.36.1) ve [rust\_xlsxwriter](https://docs.rs/rust_xlsxwriter/) belgeleri.
