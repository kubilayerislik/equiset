# Equiset kullanıcı kılavuzu (taslak)

Bu kılavuz Equiset'i kullanacak araştırmacılar için yazıldı. Yöntem dili kullanılır, ama her kavram bu dosyanın içinde açıklanır ve kaynağı verilir. Sayılar ve kararlar `docs/plan.md` ile aynıdır.

Planda bulunmayan yöntemsel öneriler "Öneri — gözden geçirilecek" başlıklı alıntı bloklarında verilir. Bu bloklar proje sahibinin onayını bekleyen önerilerdir; onaylanana kadar bağlayıcı değildir.

Formüllerde şu gösterim kullanılır: T deney grubu, C kontrol grubu, n_T ve n_C grup büyüklükleri, N havuzdaki kişi sayısı, K denge ölçütüne giren sütun sayısı.

---

## 1. Araç ne yapar, ne yapmaz

**Ne yapar.** Equiset, katılımcı listesi içeren bir Excel dosyasını (xlsx, xls, xlsb ya da ods) deney ve kontrol grubuna ayırır. Ayırma tabakalı yeniden rastgeleleme ile yapılır: rastgele atamalar, önceden belirlenen bir denge ölçütünü sağlayan ilk atama bulunana kadar tekrarlanır. Sonuç üç sayfalı bir Excel dosyası olarak indirilir (Atama, Denge raporu, Parametreler). Deney bittikten sonra aynı dosyaya bir sonuç sütunu eklenerek analiz modunda randomizasyon testi yapılabilir (v1.1).

**Verileriniz bilgisayarınızdan çıkmaz.** Equiset tek bir HTML dosyasıdır (`equiset-v<sürüm>.html`). Çift tıklanınca tarayıcıda internet olmadan açılır. Hiçbir ağ isteği yapmaz; dosyanız yalnızca tarayıcının belleğinde işlenir ve hiçbir yere gönderilmez.

**Aynı girdi, aynı sonuç.** Aynı dosya, aynı tohum ve aynı Equiset sürümü her zaman bit düzeyinde aynı atamayı üretir. Bu yüzden eski bir atamayı yeniden üretmek için o atamayı üreten sürümün HTML dosyası gerekir.

**v1'in kapsamı.**

- İki grup (deney ve kontrol). Grup büyüklükleri ayrı ayrı girilir; toplamları katılımcı sayısından az olabilir, kalanlar rastgele seçilir ve "Atanmadı" olarak işaretlenir.
- Bir ya da birkaç kategorik sütunla tabakalama.
- Denge raporu: her değişken için grup ortalamaları ya da oranları, SMD ve p-değeri.
- Deney sonrası analiz: randomizasyon testi ve güven aralığı (v1.1).

**Ne yapmaz (v1).**

- İkiden fazla grup, komut satırı sürümü, sunucu, kullanıcı hesabı ya da merkezi kayıt yoktur.
- Değişkenlere önem ağırlığı verilemez.
- Seçilen alt kümenin tüm listeyi temsil etmesi aranmaz; yalnızca deney ile kontrol arasındaki denge ölçülür.
- Kovaryat ayarlı analiz (regresyon) yapılmaz.

Bunlar v2 adayıdır.

---

## 2. Temel kavramlar

### 2.1 Rastgele atama

Rastgele atamada her katılımcının hangi gruba gireceğini araştırmacı değil, önceden tanımlanmış bir şans mekanizması belirler. Bunun iki sonucu vardır. Birincisi, gruplar ölçülen ve ölçülmeyen bütün özellikler bakımından ortalamada benzer olur; gruplar arasında sonradan görülen fark, şans dışında yalnızca müdahaleye bağlanabilir. İkincisi, atama mekanizması bilindiği için çıkarım doğrudan bu mekanizmaya dayandırılabilir (randomizasyon testi, bkz. 2.11) (Fisher, 1935; Imbens ve Rubin, 2015).

"Ortalamada benzer" ifadesi önemlidir: tek bir rastgele atamada, özellikle küçük örneklemlerde ya da çok sayıda değişken olduğunda, bazı değişkenlerde gruplar şans eseri belirgin biçimde farklı çıkabilir.

### 2.2 Yeniden rastgeleleme

Yeniden rastgeleleme bu sorunu atama aşamasında çözer. Önce bir denge ölçütü ve bir eşik belirlenir. Sonra rastgele atamalar çekilir; ölçütü sağlayan ilk çekim kabul edilir. Kabul edilen atama hâlâ rastgeledir: ölçütü sağlayan atamalar kümesinden şansla seçilmiştir. Ama bu kümedeki atamalar dengeli olduğu için gruplar arasındaki şans farkları küçülür ve etki tahmini daha kesin olur (Morgan ve Rubin, 2012).

Bunun bir koşulu vardır: **ölçüt ve eşik çalıştırmadan önce belirlenir ve sonradan değiştirilmez.** Analiz de aynı ölçütü hesaba katmalıdır; bu yüzden Equiset analiz modunda aynı ölçütü kullanan bir randomizasyon testi sunar (bkz. 2.11). Klasik t-testi bu tasarımda temkinli, yani gereğinden geniş sonuç verebilir (Morgan ve Rubin, 2012).

### 2.3 Mahalanobis uzaklığı

Equiset her çekimi tek bir sayıyla puanlar: deney ve kontrol ortalamaları arasındaki farkın Mahalanobis uzaklığı (Mahalanobis, 1936; Morgan ve Rubin, 2012). Tabakalama yoksa ölçüt klasik biçimdedir:

    M = (x̄_T − x̄_C)ᵀ [ (1/n_T + 1/n_C) · S ]⁺ (x̄_T − x̄_C)

Burada x̄_T ve x̄_C, K değişkenin deney ve kontrol grubundaki ortalamalarını içeren vektörlerdir; S, tüm havuzdaki katılımcılar üzerinden hesaplanan K × K kovaryans matrisidir ve bir kez hesaplanır. (1/n_T + 1/n_C) · S, rastgele atamada ortalama farkı vektörünün kovaryans matrisidir; ⁺ sözde tersi gösterir.

**Tabakalı atamada.** Tabakalama yapıldığında fark ve kovaryans tasarıma göre hesaplanır:

    d = Σ_s w_s (x̄_T,s − x̄_C,s),   w_s = m_s / m
    V = Σ_s w_s² (1/n_T,s + 1/n_C,s) · S_s
    M = dᵀ V⁺ d

m_s tabakadaki deney + kontrol sayısı, m = n_T + n_C, S_s ise tabakadaki tüm kişilerden hesaplanan tabaka içi kovaryans matrisidir. V, tabakalı rastgele çekimde d'nin gerçek kovaryansıdır; bu yüzden M tabakalı atamada da doğru ölçeklenir. Tek tabaka varsa bu formül yukarıdaki klasik biçime indirgenir.

**Neden tek sayı?** M, her değişkendeki ortalama farkını o farkın rastgele atamada beklenen yayılımına böler ve değişkenler arasındaki ilişkileri hesaba katarak toplar. Bunun üç sonucu vardır:

- Birimden bağımsızdır: yaşın yıl ya da ay olarak girilmesi M'yi değiştirmez.
- Birbiriyle ilişkili değişkenler çifte sayılmaz: örneğin yaş ile kıdem güçlü biçimde ilişkiliyse, ikisindeki aynı yöndeki fark büyük ölçüde tek bir fark olarak sayılır.
- Hiçbir değişken kayırılmaz: değişkenler yaklaşık normal dağıldığında ölçüt, her değişkenin ortalama farkının varyansını aynı oranda küçültür (Morgan ve Rubin, 2012). Değişkenlere önem ağırlığı verilmesi v1 kapsamında değildir.

M ≥ 0'dır; gruplar ortalamalarda tam eşitse M = 0 olur.

**Değişken matrisinin kurulması.** Sayısal sütunlar olduğu gibi alınır. Kategorik bir sütun L düzeye sahipse L − 1 kukla (0/1) sütuna çevrilir. Toplam sütun sayısı K'dır. Görülme sıklığı %5'in altında kalan nadir düzeyler için Equiset bu düzeylerin "Diğer" altında birleştirilmesini önerir; çok düzeyli kategorikler K'yı büyütür ve kabulü zorlaştırır.

**Tabaka değişkenleri ölçütte kalır.** Tabaka değişkenlerinin kuklaları değişken listesinden çıkarılmaz. Normal tabakalarda bu değişkenler tabaka içinde sabittir; d'de ve V'de sıfır yön oluşturur ve sözde ters onları kendiliğinden dışarıda bırakır. Birleştirilmiş "Küçük tabakalar" tabakasında (2.6) ise bu kuklalar tabaka içinde değişir ve ölçüt onları da dengeler.

**Sözde ters ve rank.** V'nin tersi her zaman alınamaz: sabit sütunlar, birbirinin doğrusal bileşimi olan kuklalar ya da tabaka içinde sabit kalan değişkenler V'de sıfır yön oluşturur. Equiset bu yüzden her zaman Moore–Penrose sözde tersini, V⁺, kullanır. V'nin tekil değerlerinden en büyüğünün 1e-10 katından küçük olanlar sıfır sayılır; geri kalanların sayısı V'nin rankıdır, r = rank(V) ≤ K. RANK_DUSUK uyarısı yalnızca tabaka dışı denge değişkenleri arasındaki doğrusal bağımlılıkları bildirir; bilgilendirme amaçlıdır, M her durumda (sözde tersle) doğru hesaplanır; tabaka kuklalarıyla ilgili bağımlılıklar tasarımdan gelir ve uyarı üretmez.

### 2.4 M'nin dağılımı ve eşik a

Rastgele atamada, örneklem yeterince büyük ve fark vektörü yaklaşık normal dağılıyorsa M yaklaşık olarak r serbestlik dereceli ki-kare dağılımına, χ²(r), uyar (Morgan ve Rubin, 2012). Serbestlik derecesi değişken sayısı K değil, V'nin rankı r'dir: V'nin sıfır yönlerinde fark da sıfırdır ve M'ye katkı vermez. Kabul eşiği a, bu dağılımın p_a yüzdeliğidir:

    a = χ²(r) dağılımının p_a yüzdeliği,  yani  P(χ²(r) ≤ a) = p_a

Bir çekim M ≤ a ise kabul edilir, değilse yeni bir çekim yapılır. a ve r Parametreler sayfasına yazılır.

**Gerçek kabul oranı.** χ²(r) bir yaklaşımdır; küçük örneklemlerde ya da seyrek kukla sütunlarda gerçek kabul oranı p_a'dan biraz sapabilir. Equiset'in doğrulama testleri, tabakalı ve tabakasız senaryolarda kabul oranının p_a'nın ±%20'si içinde kaldığını en az 200 kabulle ölçerek denetler. Bu sapma randomizasyon testinin geçerliliğini bozmaz: analiz modu aynı a eşiğini Parametreler sayfasından okur ve atama sürecini birebir taklit eder (2.11).

### 2.5 Kabul olasılığı p_a

p_a, rastgele bir çekimin ölçütü sağlama olasılığıdır. Equiset'te üç seçenek vardır: 0,05, 0,01 ve 0,001; 0,01 ön seçilidir. Her çekim bağımsız olduğu için kabul edilen çekime kadar gereken çekim sayısı ortalama 1 / p_a'dır: p_a = 0,05 için 20, p_a = 0,01 için 100, p_a = 0,001 için 1.000 çekim. Seçim ayrıntısı 3. bölümdedir.

p_a küçüldükçe kabul edilen atamalar daha dengeli olur. Morgan ve Rubin (2012), değişkenler normal dağıldığında her değişkenin ortalama farkının varyansının rastgele atamaya göre şu oranla küçüldüğünü gösterir:

    v_a = P(χ²(r + 2) ≤ a) / P(χ²(r) ≤ a)
    varyanstaki yüzde azalma = 100 · (1 − v_a)

Sonuç değişkeninin denge değişkenleriyle açıklanan varyans oranı R² ise, etki tahmininin varyansı da 100 · (1 − v_a) · R² oranında azalır (Morgan ve Rubin, 2012).

**Azami çekim.** Equiset en çok 1.000.000 çekim yapar. Bu sınır aşılırsa iş durur, hata ve öneri gösterilir. χ²(r) yaklaşımı geçerliyse bu neredeyse olanaksızdır (p_a = 0,001 iken bile ortalama 1.000 çekim yeterlidir); sınırın aşılması genellikle yaklaşımın bozulduğunu gösterir: örneğin örneklem K'ya göre çok küçüktür ya da çok sayıda seyrek kukla sütun vardır.

### 2.6 Tabakalama ve orantılı paylaştırma

Bir ya da birkaç kategorik sütun tabaka olarak seçilebilir. Seçilen tabaka sütunlarının her birleşimi bir tabakadır (örneğin "Kadın × Ankara"). Her tabakada gruplar orantılı paylaştırılır. Equiset kontenjanları iki aşamada bulur; N toplam katılımcı, N_s tabaka s'deki katılımcı, m = n_T + n_C atanacak toplam kişi sayısıdır.

1. **Küçük tabakaların birleştirilmesi.** N_s × min(n_T, n_C) / N < 1 olan tabakalar, yani küçük kola orantılı olarak bir kişi bile düşmeyecek tabakalar, tek bir "Küçük tabakalar" tabakasında birleşir. Bu tabaka da küçükse en küçük normal tabakayla birleşir. Sonunda tek tabaka kalırsa tabakalama devre dışı kalır ve uyarı verilir.
2. **Aşama 1, tabakaya düşen atanacak kişi sayısı.** m < N ise m_s, m × N_s / N oranından en büyük kalan yöntemiyle bulunur; m = N ise m_s = N_s.
3. **Aşama 2, deney ve kontrol.** n_T,s, n_T × m_s / m oranından en büyük kalan yöntemiyle bulunur; n_C,s = m_s − n_T,s.
4. Eşitlikler tohumla rastgele bozulur. Bir tabakada kollardan biri 0 kalırsa o tabaka küçük sayılır ve 1. adıma dönülür.

En büyük kalan yönteminde önce tam kısımlar verilir, kalan kişiler kesirli kısmı en büyük olan tabakalara sırayla dağıtılır. Bu kural üç şeyi garanti eder: n_T × m_s / m ≤ m_s olduğundan hiçbir tabakaya kişi sayısından fazla kontenjan düşmez; grup toplamları tam tutar; her tabakada her kolun orantıdan sapması 1 kişiden azdır. Yapılan birleştirmeler Parametreler sayfasına ve uyarılara yazılır.

Her çekimde her tabakanın içindeki katılımcılar Fisher–Yates yöntemiyle rastgele sıralanır; ilk n_T,s kişi deney, sonraki n_C,s kişi kontrol grubuna girer, kalanlar "Atanmadı" olur. Yeniden rastgeleleme bu tabakalı çekimin üstünde çalışır: tabakalama, tabaka değişkenlerinde dengeyi kesin olarak sağlar; Mahalanobis ölçütü diğer değişkenlerdeki dengeyi iyileştirir.

### 2.7 Standartlaştırılmış ortalama farkı (SMD) ve 0,1 eşiği

Denge raporunun birincil ölçüsü SMD'dir. Sayısal bir değişken için:

    SMD = (ort_T − ort_C) / √( (s_T² + s_C²) / 2 )

Kategorik bir değişkenin her düzeyi için, p_T ve p_C o düzeydeki kişilerin gruplardaki oranı olmak üzere:

    SMD = (p_T − p_C) / √( ( p_T(1 − p_T) + p_C(1 − p_C) ) / 2 )

SMD, farkı ortak standart sapma cinsinden verir; örneklem büyüklüğüne bağlı değildir. Bu yüzden farklı birimlerdeki değişkenler ve farklı büyüklükteki çalışmalar karşılaştırılabilir (Austin, 2009).

Equiset |SMD| ≥ 0,1 olan değişkenleri raporda işaretler. 0,1, denge tanılamasında yaygın kullanılan bir uyarı eşiğidir (Austin, 2009). **Bu eşik bir kabul ölçütü değildir:** atamanın kabulü yalnızca M ≤ a koşuluna bağlıdır. İşaretli bir değişken görmek atamayı yeniden çalıştırmak için gerekçe değildir (bkz. 5. bölüm).

### 2.8 p-değerinin denge raporundaki ikincil rolü

Raporda her değişken için bir p-değeri de verilir: sayısal değişkenlerde Welch t-testi, kategoriklerde ki-kare testi. Beklenen frekansı 5'in altında hücre varsa 2×2 tablolarda Fisher kesin testi, daha büyük tablolarda permütasyon p-değeri kullanılır.

p-değeri raporda SMD'nin ardından, ikincil bilgi olarak gösterilir. Bunun iki nedeni vardır. Birincisi, atama rastgele yapıldığı için "gruplar aynı popülasyondan geliyor" sıfır hipotezi tasarım gereği doğrudur; testin sınadığı şey zaten bilinmektedir (Senn, 1994). İkincisi, p-değeri örneklem büyüklüğüne bağlıdır: büyük örneklemde önemsiz bir fark anlamlı, küçük örneklemde önemli bir fark anlamsız çıkabilir. **p > 0,05 eşitliğin kanıtı değildir** (Altman ve Bland, 1995).

### 2.9 Tohum ve yeniden üretilebilirlik

Equiset'teki bütün rastgelelik, 64 bitlik bir tohumla başlatılan ChaCha tabanlı bir sözde rastgele sayı üretecinden gelir. Tohum varsayılan olarak tarayıcının güvenli rastgele sayı kaynağıyla (`crypto.getRandomValues`) otomatik üretilir; elle değiştirilebilir.

Aynı dosya, aynı ayarlar, aynı tohum ve aynı Equiset sürümü her zaman bit düzeyinde aynı atamayı üretir. Üreteç, kodlama ya da ölçüt bir sürümde değişirse aynı tohum farklı atama verebilir; bu tür değişiklikler sürüm notunda açıkça yazılır ve eski sürümlerin HTML dosyaları arşivde saklanır. Seçilen p_a, eksik veri yöntemi, tohum ve çalıştırma zamanı Parametreler sayfasına yazılır.

Yeniden üretilebilirlik denetim içindir: başka biri atamanın gerçekten bu ayarlarla ve bu tohumla üretildiğini doğrulayabilir. Tohumu değiştirerek farklı atamalar denemek ise yasaktır (bkz. 5. bölüm).

### 2.10 Eksik veri

Denge değişkenlerinde eksik değer varsa kullanıcı her atamada iki yöntemden birini seçer: ortalama + eksik göstergesi (varsayılan) ya da eksik satırları dışarıda bırakma. Ayrıntı 4. bölümdedir.

### 2.11 Randomizasyon testi (analiz modu)

Randomizasyon testi, p-değerini bir dağılım varsayımından değil, atama mekanizmasının kendisinden hesaplar (Fisher, 1935; Imbens ve Rubin, 2015). Keskin sıfır hipotezi altında (hiçbir katılımcıda müdahalenin etkisi yok) her katılımcının sonucu hangi gruba atanırsa atansın aynı olurdu. O hâlde aynı mekanizmanın üretebileceği başka atamalarla gözlenen sonuçlar yeniden gruplanabilir ve gözlenen etkinin bu dağılımda ne kadar uç olduğuna bakılabilir.

Yeniden rastgelelemede "aynı mekanizma", aynı tabakalar ve aynı a eşiğiyle kabul edilebilir atamalardır. Equiset analiz modunda B adet kabul edilebilir atama üretir (varsayılan B = 2.000) ve p-değerini

    p = (1 + #{ |τ_b| ≥ |τ̂| }) / (1 + B)

olarak hesaplar; τ̂ gözlenen ortalama farkı, τ_b ise b. atamadaki farktır. Bu test atama sürecini birebir taklit ettiği için yeniden rastgelelemede de geçerlidir (Morgan ve Rubin, 2012). %95 güven aralığı, sabit toplamsal etki varsayımıyla (etkinin her katılımcıda aynı τ0 olduğu varsayımı) testin tersine çevrilmesiyle bulunur. Analiz modu Faz 1'den sonra ayrıca belgelenecektir.

---

## 3. p_a seçimi

### 3.1 Seçenekler

| p_a | Ortalama çekim sayısı | Analizde gereken yaklaşık çekim (B = 2.000) |
| --- | --- | --- |
| 0,05 | 20 | 40.000 |
| 0,01 (ön seçili) | 100 | 200.000 |
| 0,001 | 1.000 | 2.000.000 |

Ortalama çekim sayısı 1 / p_a'dır. Bu bir ortalamadır; tek bir çalıştırmada kabul daha erken ya da daha geç gelebilir. Analiz modunda B kabul edilebilir atama gerektiği için yaklaşık B / p_a çekim yapılır.

### 3.2 Denge ile hesap süresi arasındaki ödünleşim

p_a küçüldükçe kabul edilen atama daha dengeli olur, ama hem atama hem analiz için gereken çekim sayısı aynı oranda artar. Dengedeki kazanç ise azalarak artar. 2.5'teki formülle, değişkenler normal dağıldığında ortalama farkının varyansındaki yüzde azalma (Morgan ve Rubin, 2012):

| r | p_a = 0,05 | p_a = 0,01 | p_a = 0,001 |
| --- | --- | --- | --- |
| 5 | %84,3 | %92,2 | %97,0 |
| 10 | %69,0 | %79,4 | %87,9 |
| 15 | %59,8 | %70,5 | %80,0 |
| 20 | %53,6 | %64,0 | %73,8 |
| 30 | %45,5 | %55,2 | %64,8 |

(Değerler 100 · (1 − v_a) formülünden hesaplanmıştır. r, ölçütün serbestlik derecesidir; değişkenler doğrusal bağımsızsa ve tabaka içinde sabit değilse r = K olur.) Örneğin r = 15 iken 0,05'ten 0,01'e geçmek çekim sayısını 5 kat artırıp yaklaşık 11 puanlık ek azalma getirir; 0,01'den 0,001'e geçmek çekim sayısını 10 kat artırıp yaklaşık 9,5 puan getirir. Tablo ayrıca r büyüdükçe aynı p_a'nın her değişkende daha az denge sağladığını gösterir (Morgan ve Rubin, 2012).

> **Öneri — gözden geçirilecek:** K ile denge arasındaki bu ödünleşim nedeniyle, sonucu öngörmesi beklenmeyen değişkenleri ölçüte koymamak ve nadir düzeyleri birleştirmek, sonucu öngören değişkenlerde dengeyi artırır. Sonucu öngören bir değişkeni ölçütten çıkarmak ise o değişkenin sağladığı R² kazancını kaybettirir (etki tahminindeki varyans azalması 100 · (1 − v_a) · R² olduğu için; Morgan ve Rubin, 2012). Hangi değişkenlerin sonucu öngördüğü önceki çalışmalara ya da kurama dayanarak, atamadan önce belirlenmelidir.

Atama aşamasında süre genellikle sorun değildir: 1.000 katılımcı ve 15 değişkenle atama birkaç saniyede biter. Asıl yük analizdedir: p_a = 0,001 ile analiz 2 milyon çekim gerektirir ve saniyelerden dakikalara uzayabilir (ilerleme çubuğu ve iptal düğmesi vardır; B düşürülebilir).

### 3.3 p_a analizde değiştirilemez

p_a tasarımın parçasıdır: kabul edilebilir atamalar kümesini o belirler. Randomizasyon testi geçerli olmak için atamada kullanılan p_a ile aynı kümeden çekim yapmak zorundadır. Bu yüzden analiz modu p_a'yı Parametreler sayfasından okur ve değiştirilmesine izin vermez. Değiştirilebilen tek şey B'dir.

### 3.4 Varsayılan neden 0,01?

> **Öneri — gözden geçirilecek:** 0,01, denge kazancının büyük kısmını makul bir hesap yüküyle sağlayan orta noktadır. Morgan ve Rubin'in (2012) varyans azalması formülüne göre (3.2'deki tablo) 0,01, 0,001'in sağladığı azalmanın tipik K değerlerinde büyük kısmını sağlar; 0,001 ise yaklaşık 5–10 puanlık ek azalma için atama ve analiz yükünü 10 kat artırır (B = 2.000 için 200.000 yerine 2.000.000 çekim). Li, Ding ve Rubin (2018) de yeniden rastgelelemenin kazancını p_a'nın işlevi olarak asimptotik olarak inceler ve p_a küçüldükçe ek kazancın azaldığını gösterir. Öneri: K küçükse (yaklaşık 10'un altında) ya da analizde uzun hesap kabul edilemiyorsa 0,05; denge değişkenlerinin sonucu güçlü biçimde öngördüğü ve analiz süresinin sorun olmadığı çalışmalarda 0,001; diğer durumlarda 0,01. Seçim her durumda çalıştırmadan önce yapılır ve gerekçesi ön kayda yazılır (bkz. 5.2). K sınırları kaynakta yoktur; bunlar yazarın önerisidir.

---

## 4. Eksik veri yöntemleri

Denge değişkenlerinde eksik değer varsa kullanıcı her atamada iki yöntemden birini seçer. Seçilen yöntem Parametreler sayfasına yazılır ve analiz modu onu oradan okur. Bu bölüm yalnızca **atamadan önceki** (demografik, temel) değişkenlerdeki eksiklikle ilgilidir; deney sırasında sonucu eksik kalan (ayrılan) katılımcılar analiz modunun konusudur.

### 4.1 Ortalama + eksik göstergesi (varsayılan)

- **Sayısal sütun:** eksik hücreye o sütunun ortalaması yazılır ve sütun için ayrıca bir "eksik" gösterge sütunu (eksikse 1, değilse 0) eklenir.
- **Kategorik sütun:** "Eksik" ayrı bir düzey olur ve diğer düzeyler gibi kukla sütuna çevrilir.

**Örneklem açısından sonuç.** Kimse dışarıda kalmaz; bütün katılımcılar atanır. Gösterge sütunları denge ölçütüne girer, yani K artar; ama bunun karşılığında eksiklik deseni de gruplar arasında dengelenir: örneğin geliri eksik olanlar iki gruba benzer oranda dağılır.

**Genellenebilirlik açısından sonuç.** Deney örneklemi başlangıçtaki listenin tamamıdır; sonuçlar bu listeye genellenebilir. Ortalama atama yalnızca atamayı dengelemek için yapılan bir hesap aracıdır; katılımcının gerçek değeri hakkında bir tahmin olarak raporlanmamalıdır.

**Neden geçerli?** Yeniden rastgeleleme, atamadan önceki değişkenler üzerine kurulan ve çalıştırmadan önce sabitlenen her denge ölçütüyle geçerli kalır; analiz aynı ölçütü hesaba kattığı sürece (bkz. 2.11) çıkarım doğrudur (Morgan ve Rubin, 2012). Eksik değerlerin nasıl kodlandığı ölçütün bir parçasıdır: geçerliliği değil, yalnızca ne kadar denge kazanıldığını etkiler. Analiz aşamasında da rastgele deneylerde eksik temel değişkenler için ortalama atama ve eksik göstergesi, gözlemsel çalışmaların aksine, etki tahminini yanlı kılmayan yöntemler olarak önerilir (White ve Thompson, 2005; Groenwold ve ark., 2012).

### 4.2 Eksik satırları dışarıda bırakma

Denge değişkenlerinin herhangi birinde eksik değeri olan katılımcı atanmaz ve "Atanmadı" olarak işaretlenir. Atama, eksiksiz verisi olan kişiler arasında yapılır.

**Örneklem açısından sonuç.** Deneye girecek kişi sayısı azalır. Eksiklik birkaç değişkene dağılmışsa kayıp beklenenden büyük olabilir: her değişkende %5 eksiklik, 10 değişkende yaklaşık %40'a varan bir kayıp demektir (eksiklikler birbirinden bağımsızsa 1 − 0,95¹⁰ ≈ 0,40). Deney ve kontrol büyüklükleri kalan kişi sayısına sığmalıdır.

**Genellenebilirlik açısından sonuç.** Grup karşılaştırması rastgele atama sayesinde geçerli kalır (dışarıda bırakma atamadan önce, gruptan bağımsız biçimde yapılır), ama sonuçlar yalnızca **verisi eksiksiz olan kişilere** genellenebilir. Veri eksikliği katılımcının özellikleriyle ilişkiliyse (örneğin geliri yazmayanlar belirli bir gruptan geliyorsa) deney örneklemi hedef listeden sistematik olarak farklılaşır.

### 4.3 Hangisi ne zaman?

> **Öneri — gözden geçirilecek:** Varsayılan yöntem (ortalama + eksik göstergesi) çoğu çalışma için uygundur, çünkü kimseyi dışarıda bırakmaz ve rastgele deneylerde temel değişkenlerdeki eksiklik için önerilen basit yöntemlerdendir (White ve Thompson, 2005; Groenwold ve ark., 2012). Dışarıda bırakma yalnızca şu durumlarda düşünülmelidir: (a) eksik değişken katılım koşulunun parçasıdır (örneğin yaşı bilinmeyen kişi uygunluk ölçütü gereği zaten çalışmaya alınamaz); ya da (b) eksiklik çok azdır (birkaç kişi) ve gösterge sütunlarının K'yı büyütmesi istenmez. Her iki durumda da dışarıda kalan kişi sayısı ve özellikleri raporlanmalıdır. Hangi yöntemin kullanılacağı verideki eksiklik deseni görüldükten sonra ama atama çalıştırılmadan önce seçilir ve ön kayda yazılır; atama görüldükten sonra yöntem değiştirilip yeniden çalıştırılmaz (bkz. 5. bölüm). Eşik olarak "birkaç kişi" kaynakta yoktur; yazarın önerisidir.

---

## 5. "Her çalışma için bir kez çalıştır" kuralı

### 5.1 Kural ve gerekçesi

**Her çalışma için atama bir kez çalıştırılır ve çıkan atama kullanılır.** Beğenilmeyen bir atamayı yeni bir tohumla ya da küçük bir ayar değişikliğiyle yeniden çalıştırmak yasaktır.

Gerekçe şudur. Yeniden rastgelelemenin geçerliliği, kabul ölçütünün çalıştırmadan önce sabitlenmiş olmasına dayanır (Morgan ve Rubin, 2012). Araştırmacı atamayı görüp "bu olmadı" diyerek yeniden çalıştırırsa, gerçekte kullanılan kabul ölçütü artık M ≤ a değil, "M ≤ a **ve** araştırmacının beğenmesi"dir. Bunun iki sonucu vardır:

1. **Seçim yanlılığı.** Araştırmacının beğenisi, katılımcılar hakkındaki bilgisine dayanabilir: örneğin belirli kişilerin deney grubunda olmasını istemek. Bu, rastgele atamanın önlemeye çalıştığı yanlılığın ta kendisidir; atamanın önceden kestirilememesi ve araştırmacının etkisinden korunması bu yüzden önemlidir (Schulz ve Grimes, 2002).
2. **Geçersiz çıkarım.** Randomizasyon testi atamanın yalnızca M ≤ a ölçütüyle seçildiğini varsayar. Ek, yazılı olmayan bir ölçüt devreye girerse gerçek atama dağılımı bilinmez; analiz modundaki p-değeri ve güven aralığı artık doğru değildir.

Denge raporunda |SMD| ≥ 0,1 ile işaretlenmiş bir değişken görmek de yeniden çalıştırma gerekçesi değildir: SMD bir kabul ölçütü değildir. Bir değişkende daha sıkı denge isteniyorsa bu çalıştırmadan önce düşünülmelidir.

> **Öneri — gözden geçirilecek:** Belirli bir değişkende daha sıkı denge isteniyorsa, çalıştırmadan önce o değişken (kategorikse) tabaka yapılabilir ya da daha küçük bir p_a seçilebilir. Tabakalama tabaka değişkeninde dengeyi kesin olarak sağlar (bkz. 2.6); daha küçük p_a bütün değişkenlerde dengeyi artırır (bkz. 3.2). Bu karar da ön kayda yazılır (bkz. 5.2). Kaynak eklenecek.

### 5.2 Ayarları çalıştırmadan önce sabitleyin

Çalıştırmadan önce şunları yazılı olarak sabitleyin: girdi dosyası, sütun türleri (hangi sütunların denge değişkeni, hangilerinin tabaka olduğu), grup büyüklükleri, p_a, eksik veri yöntemi ve nadir düzey birleştirmeleri. Equiset ayarları JSON şablonu olarak kaydetmeye izin verir; bu şablon sabitlenen ayarların kaydı olarak saklanabilir.

> **Öneri — gözden geçirilecek:** Ayarlar ve JSON şablonu, atama çalıştırılmadan önce bir ön kayıt platformuna (örneğin OSF) ya da tarihli bir kurum içi kayda konmalıdır. Ön kayıt, analiz ve tasarım kararlarının veriler görülmeden verildiğini belgelemenin yerleşik yoludur (Nosek, Ebersole, DeHaven ve Mellor, 2018). Tohum ön kayda yazılmayabilir; otomatik üretilen tohum Parametreler sayfasında kaydedilir.

### 5.3 Parametreler sayfasındaki kayıt

Her çalıştırmanın tohumu ve çalıştırma zamanı Parametreler sayfasına yazılır; seçilen p_a ve eksik veri yöntemi de oradadır. Böylece hangi atamanın ne zaman, hangi ayarlarla üretildiği sonradan denetlenebilir. Özgün sonuç dosyasının bir kopyası değiştirilmeden saklanmalıdır (analiz modu için sonuç sütunu başka bir kopyaya eklenir).

### 5.4 Hata yapıldığında

Gerçek bir hata, atamanın içeriğine bakmadan tanımlanabilen bir sorundur: yanlış dosya ya da sayfa seçilmiştir, bir sütunun türü yanlış ayarlanmıştır, grup büyüklükleri yanlış girilmiştir, katılım koşulunu sağlamayan kişiler listede kalmıştır. "Bir gruptaki ortalama yaş fazla yüksek çıktı" bir hata değildir.

> **Öneri — gözden geçirilecek:** (1) Gerçek bir hata fark edilirse, hata düzeltilir ve atama düzeltilmiş ayarlarla bir kez daha çalıştırılır; ikinci çalıştırmanın sonucu kullanılır. Düzeltme dışında hiçbir ayar değiştirilmez. (2) Aynı ayarlarla yanlışlıkla iki kez çalıştırıldıysa (örneğin sonuç kaydedilmeden pencere kapandıysa), ilk çalıştırmanın sonucu elde varsa o kullanılır; yoksa aynı tohumla yeniden üretilir (aynı dosya, ayarlar, tohum ve sürüm aynı atamayı verir). İlk çalıştırmanın tohumu bilinmiyorsa ikinci çalıştırmanın sonucu kullanılır ve durum raporlanır. (3) Her durumda bütün çalıştırmaların sonuç dosyaları silinmeden saklanır ve makalede ya da raporda kaç çalıştırma yapıldığı, nedeni, tarihleri ve tohumları açıkça yazılır. Bu, rastgele deneylerin raporlanmasında rastgeleleme yönteminin ve plandan sapmaların ayrıntılı bildirilmesi ilkesine dayanır (Schulz, Altman ve Moher, 2010). (4) Katılımcılara grupları bildirildikten ya da müdahale başladıktan sonra yeniden atama yapılmaz; hata bu noktadan sonra fark edilirse atama olduğu gibi korunur ve hata raporlanır. Bu dört adım kaynakta bu biçimde yer almaz; yazarın CONSORT ilkelerinden çıkardığı önerilerdir.

---

## 6. Sonuç dosyası ve Parametreler sayfası

*Faz 1'de doldurulacak.* Bu bölümde şunlar yer alacak:

### 6.1 Atama sayfası

Faz 1'de doldurulacak: sütunlar (kimlik, grup, tabaka), "Atanmadı" işareti.

### 6.2 Denge raporu sayfası

Faz 1'de doldurulacak: M ve eşik a, değişken başına grup ortalamaları ya da oranları, SMD, p-değeri ve kullanılan test, |SMD| ≥ 0,1 işaretleri.

### 6.3 Parametreler sayfası

Faz 1'de doldurulacak: Equiset sürümü, tohum, çalıştırma zamanı, p_a, eksik veri yöntemi, girdi dosyasının SHA-256 özeti ve atamayı yeniden üretmeye yeten diğer bilgiler.

### 6.4 Yeniden üretim için gereken sürüm

Faz 1'de doldurulacak: eski bir atamayı yeniden üretmek için o atamayı üreten `equiset-v<sürüm>.html` dosyasının gerektiği; arşivden doğru sürümün nasıl bulunacağı; analiz modunun farklı sürümde açılınca uyarması.

### 6.5 SHA-256 ile doğrulama

Faz 1'de doldurulacak: her sürümle yayımlanan `equiset-v<sürüm>.html.sha256` özetiyle kendi kopyanızı doğrulama (Windows, macOS komutları); girdi dosyasının özetinin Parametreler sayfasındaki değerle karşılaştırılması.

---

## 7. Kullanım adımları

*Faz 1'de doldurulacak.* Sihirbaz adımlarının başlıkları:

1. **Dosya** — Faz 1'de doldurulacak.
2. **Sütunlar** — Faz 1'de doldurulacak.
3. **Ayarlar** — Faz 1'de doldurulacak.
4. **Çalıştır** — Faz 1'de doldurulacak.
5. **Sonuç** — Faz 1'de doldurulacak.

**Analiz modu** — Faz 1'de doldurulacak.

**Açılış sorunları ve geçici çözümler** — Faz 1'de doldurulacak (Faz 0 elle denetim bulgularına göre, örneğin ağ paylaşımından ya da e-posta ekinden açılan dosyalar için).

---

## 8. Kaynaklar

- Altman, D. G. ve Bland, J. M. (1995). Absence of evidence is not evidence of absence. *BMJ*, 311, 485.
- Austin, P. C. (2009). Balance diagnostics for comparing the distribution of baseline covariates between treatment groups in propensity-score matched samples. *Statistics in Medicine*, 28(25), 3083–3107.
- Fisher, R. A. (1935). *The Design of Experiments*. Edinburgh: Oliver and Boyd.
- Groenwold, R. H. H., White, I. R., Donders, A. R. T., Carpenter, J. R., Altman, D. G. ve Moons, K. G. M. (2012). Missing covariate data in clinical research: when and when not to use the missing-indicator method for analysis. *CMAJ*, 184(11), 1265–1269.
- Imbens, G. W. ve Rubin, D. B. (2015). *Causal Inference for Statistics, Social, and Biomedical Sciences: An Introduction*. Cambridge: Cambridge University Press.
- Li, X., Ding, P. ve Rubin, D. B. (2018). Asymptotic theory of rerandomization in treatment-control experiments. *Proceedings of the National Academy of Sciences*, 115(37), 9157–9162. https://arxiv.org/abs/1604.00698
- Mahalanobis, P. C. (1936). On the generalised distance in statistics. *Proceedings of the National Institute of Sciences of India*, 2(1), 49–55.
- Morgan, K. L. ve Rubin, D. B. (2012). Rerandomization to improve covariate balance in experiments. *The Annals of Statistics*, 40(2), 1263–1282. https://arxiv.org/abs/1207.5625
- Nosek, B. A., Ebersole, C. R., DeHaven, A. C. ve Mellor, D. T. (2018). The preregistration revolution. *Proceedings of the National Academy of Sciences*, 115(11), 2600–2606.
- Schulz, K. F., Altman, D. G. ve Moher, D. (2010). CONSORT 2010 Statement: updated guidelines for reporting parallel group randomised trials. *BMJ*, 340, c332.
- Schulz, K. F. ve Grimes, D. A. (2002). Allocation concealment in randomised trials: defending against deciphering. *The Lancet*, 359(9306), 614–618.
- Senn, S. (1994). Testing for baseline balance in clinical trials. *Statistics in Medicine*, 13(17), 1715–1726.
- White, I. R. ve Thompson, S. G. (2005). Adjusting for partially missing baseline measurements in randomized trials. *Statistics in Medicine*, 24(7), 993–1007.
