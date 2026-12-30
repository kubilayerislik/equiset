# Equiset kullanıcı kılavuzu (taslak)

Bu kılavuz Equiset'i kullanacak araştırmacılar için yazıldı. Yöntem dili kullanılır, ama her kavram bu dosyanın içinde açıklanır ve kaynağı verilir. Sayılar ve kararlar `docs/plan.md` ile aynıdır.

Planda bulunmayan yöntemsel öneriler "Öneri — gözden geçirilecek" başlıklı alıntı bloklarında verilir. Bu bloklar proje sahibinin onayını bekleyen önerilerdir; onaylanana kadar bağlayıcı değildir.

Formüllerde şu gösterim kullanılır: T deney grubu, C kontrol grubu, n_T ve n_C grup büyüklükleri, N havuzdaki kişi sayısı, K denge ölçütüne giren sütun sayısı.

Bu kılavuzun İngilizcesi `docs/guide.md` dosyasındadır.

---

## 1. Araç ne yapar, ne yapmaz

**Ne yapar.** Equiset, katılımcı listesi içeren bir Excel dosyasını (xlsx, xls, xlsb ya da ods) deney ve kontrol grubuna ayırır. Ayırma tabakalı yeniden rastgeleleme ile yapılır: rastgele atamalar, önceden belirlenen bir denge ölçütünü sağlayan ilk atama bulunana kadar tekrarlanır. Sonuç beş sayfalı bir Excel dosyası olarak indirilir (Atama, Denge raporu, Parametreler, APA Tablo, APA Table). Deney bittikten sonra aynı dosyaya bir sonuç sütunu eklenerek analiz modunda randomizasyon testi yapılabilir (v0.5.0).

**Verileriniz bilgisayarınızdan çıkmaz.** Equiset tek bir HTML dosyasıdır (`equiset-v<sürüm>.html`). Çift tıklanınca tarayıcıda internet olmadan açılır. Hiçbir ağ isteği yapmaz; dosyanız yalnızca tarayıcının belleğinde işlenir ve hiçbir yere gönderilmez.

**Aynı girdi, aynı sonuç.** Aynı dosya, aynı başlangıç sayısı (tohum, İngilizcede seed) ve aynı Equiset sürümü her zaman bit düzeyinde aynı atamayı üretir. Bu yüzden eski bir atamayı yeniden üretmek için o atamayı üreten sürümün HTML dosyası gerekir.

**v1'in kapsamı.**

- İki grup (deney ve kontrol). Grup büyüklükleri ayrı ayrı girilir; toplamları katılımcı sayısından az olabilir, kalanlar rastgele seçilir ve "Atanmadı" olarak işaretlenir.
- Bir ya da birkaç kategorik sütunla tabakalama.
- Denge raporu: her değişken için grup ortalamaları ya da oranları, SMD ve p-değeri.
- Deney sonrası analiz: randomizasyon testi ve güven aralığı (v0.5.0).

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

**Değişken matrisinin kurulması.** Sayısal sütunlar olduğu gibi alınır. Kategorik bir sütun L düzeye sahipse L − 1 kukla (0/1) sütuna çevrilir. Toplam sütun sayısı K'dır. Görülme sıklığı %5'in altında kalan nadir düzeyler için Equiset bu düzeylerin "Diğer" altında birleştirilmesini önerir; çok düzeyli kategorikler K'yı büyütür ve kabulü zorlaştırır. Veride tam olarak "Diğer" yazılmış bir seçenek birleştirmenin hedefiyle aynı sayılır; v0.4.0 dosyalarında tam olarak "Other" yazılmış seçenek de aynı sayılır. v0.3.1 ve öncesinin dosyalarında yalnızca Türkçe ad tanınır; böylece eski atamalar aynı yeniden üretilir.

**Tabaka değişkenleri ölçütte kalır.** Tabaka değişkenlerinin kuklaları değişken listesinden çıkarılmaz. Normal tabakalarda bu değişkenler tabaka içinde sabittir; d'de ve V'de sıfır yön oluşturur ve sözde ters onları kendiliğinden dışarıda bırakır. Birleştirilmiş "Küçük tabakalar" tabakasında (2.6) ise bu kuklalar tabaka içinde değişir ve ölçüt onları da dengeler.

**Sözde ters ve rank.** V'nin tersi her zaman alınamaz: sabit sütunlar, birbirinin doğrusal bileşimi olan kuklalar ya da tabaka içinde sabit kalan değişkenler V'de sıfır yön oluşturur. Equiset bu yüzden her zaman Moore–Penrose sözde tersini, V⁺, kullanır. V'nin tekil değerlerinden en büyüğünün 1e-10 katından küçük olanlar sıfır sayılır; geri kalanların sayısı V'nin rankıdır, r = rank(V) ≤ K. RANK_DUSUK uyarısı yalnızca tabaka dışı denge değişkenleri arasındaki doğrusal bağımlılıkları bildirir; bilgilendirme amaçlıdır, M her durumda (sözde tersle) doğru hesaplanır; tabaka kuklalarıyla ilgili bağımlılıklar tasarımdan gelir ve uyarı üretmez.

### 2.4 M'nin dağılımı ve eşik a

Rastgele atamada, örneklem yeterince büyük ve fark vektörü yaklaşık normal dağılıyorsa M yaklaşık olarak r serbestlik dereceli ki-kare dağılımına, χ²(r), uyar (Morgan ve Rubin, 2012). Serbestlik derecesi değişken sayısı K değil, V'nin rankı r'dir: V'nin sıfır yönlerinde fark da sıfırdır ve M'ye katkı vermez. Kabul eşiği a, bu dağılımın p_a yüzdeliğidir:

    a = χ²(r) dağılımının p_a yüzdeliği,  yani  P(χ²(r) ≤ a) = p_a

Bir çekim M ≤ a ise kabul edilir, değilse yeni bir çekim yapılır. a ve r Parametreler sayfasına yazılır.

**Gerçek kabul oranı.** χ²(r) bir yaklaşımdır; küçük örneklemlerde ya da seyrek kukla sütunlarda gerçek kabul oranı p_a'dan sapabilir. Az sayıda 1 içeren 0/1 sütunlarda (eksik göstergeleri, az kişili seçenekler) gerçek kabul oranı p_a'nın çok altında kalabilir. Bazı tasarımlarda hiçbir atama kabul edilemez; nedeni M ≥ d_j² / V_jj eşitsizliğidir: böyle bir sütun iki gruba tam orantılı bölünemiyorsa d_j sıfır olamaz ve M'nin altına bir taban koyar. Örneğin tabakasız, eşit gruplarda ve herkes gruplara alındığında tek bir boş hücre M'nin altına 1'lik bir taban koyar; eşik a ise p_a = 0,001'de r ≤ 8 için, p_a = 0,01'de r ≤ 6 için 1'in altındadır. 60 kişilik bir örnekte (30'ar kişilik iki grup, herkes gruplara alındı) üç boş hücre yaklaşık 0,345'lik bir taban koydu: 0,001 ve 0,01'de hiç atama kabul edilmedi, 0,05'te çekimlerin yaklaşık %1'i kabul edildi. Equiset'in doğrulama testleri, sınanan tabakalı ve tabakasız senaryolarda kabul oranının p_a'nın ±%20'si içinde kaldığını en az 200 kabulle ölçerek denetler; bu sonuç yalnızca sınanan senaryolar için geçerlidir. Bu sapma randomizasyon testinin geçerliliğini bozmaz: analiz modu aynı a eşiğini Parametreler sayfasından okur ve atama sürecini birebir taklit eder (2.11).

### 2.5 Kabul olasılığı p_a

p_a, rastgele bir çekimin ölçütü sağlama olasılığıdır. Equiset'te üç seçenek vardır: 0,05, 0,01 ve 0,001; 0,01 ön seçilidir. Her çekim bağımsız olduğu için kabul edilen çekime kadar gereken çekim sayısı ortalama 1 / p_a'dır: p_a = 0,05 için 20, p_a = 0,01 için 100, p_a = 0,001 için 1.000 çekim. Seçim ayrıntısı 3. bölümdedir.

p_a küçüldükçe kabul edilen atamalar daha dengeli olur. Morgan ve Rubin (2012), değişkenler normal dağıldığında her değişkenin ortalama farkının varyansının rastgele atamaya göre şu oranla küçüldüğünü gösterir:

    v_a = P(χ²(r + 2) ≤ a) / P(χ²(r) ≤ a)
    varyanstaki yüzde azalma = 100 · (1 − v_a)

Sonuç değişkeninin denge değişkenleriyle açıklanan varyans oranı R² ise, etki tahmininin varyansı da 100 · (1 − v_a) · R² oranında azalır (Morgan ve Rubin, 2012).

**Ön denetim ve azami çekim.** Equiset (v0.4.0'dan beri) çekilişe başlamadan 0/1 sütunlara (eksik göstergeleri ve kategorik değişkenlerin kukla sütunları) bakar: 2.4'teki taban yüzünden hiçbir atamanın kabul edilemeyeceği kesinse çekim yapmadan bunu bilginin adıyla bildirir (`ESIK_ULASILAMAZ`). Tabakalı tasarımlarda denetim yalnızca bir tabakanın içinde değişen, öteki tabakalarda sabit olan sütunlara uygulanır; tabakalama sütunları denetlenmez. Ölçüt sayısal olarak kararsızsa denetim yapılmaz: 2.3'teki sözde ters, yakın doğrusal bağımlılık yüzünden bir yönü sıfır saydıysa ya da V'nin tutulan en küçük tekil değeri en büyüğünün 10⁻⁴'ünden küçükse. Denetimin yapılmadığı ya da sonucun kesin olmadığı durumlarda Equiset en çok 1.000.000 çekim yapar; bu sınır aşılırsa iş durur, hata ve öneri gösterilir. χ²(r) yaklaşımı geçerliyse sınıra ulaşılması beklenmez (p_a = 0,001 iken bile ortalama 1.000 çekim yeterlidir); sınırın aşılması gerçek kabul oranının p_a'nın çok altında kaldığını gösterir: örneğin örneklem K'ya göre çok küçüktür ya da az sayıda 1 içeren 0/1 sütunlar vardır (bkz. 2.4).

### 2.6 Tabakalama ve orantılı paylaştırma

Bir ya da birkaç kategorik sütun tabaka olarak seçilebilir. Seçilen tabaka sütunlarının her birleşimi bir tabakadır (örneğin "Kadın × Ankara"). Her tabakada gruplar orantılı paylaştırılır. Equiset kontenjanları iki aşamada bulur; N toplam katılımcı, N_s tabaka s'deki katılımcı, m = n_T + n_C atanacak toplam kişi sayısıdır.

1. **Küçük tabakaların birleştirilmesi.** N_s × min(n_T, n_C) / N < 1 olan tabakalar, yani küçük kola orantılı olarak bir kişi bile düşmeyecek tabakalar, tek bir "Az kişili seçenekler" tabakasında birleşir. Bu tabaka da küçükse en küçük normal tabakayla birleşir. Sonunda tek tabaka kalırsa tabakalama devre dışı kalır ve uyarı verilir.
2. **Aşama 1, tabakaya düşen atanacak kişi sayısı.** m < N ise m_s, m × N_s / N oranından en büyük kalan yöntemiyle bulunur; m = N ise m_s = N_s.
3. **Aşama 2, deney ve kontrol.** n_T,s, n_T × m_s / m oranından en büyük kalan yöntemiyle bulunur; n_C,s = m_s − n_T,s.
4. Eşitlikler başlangıç sayısıyla rastgele bozulur. Bir tabakada kollardan biri 0 kalırsa o tabaka küçük sayılır ve 1. adıma dönülür.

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

### 2.9 Başlangıç sayısı ve yeniden üretilebilirlik

Equiset'teki bütün rastgelelik, 64 bitlik bir başlangıç sayısıyla başlatılan ChaCha tabanlı bir sözde rastgele sayı üretecinden gelir. Başlangıç sayısı varsayılan olarak tarayıcının güvenli rastgele sayı kaynağıyla (`crypto.getRandomValues`) otomatik üretilir; elle değiştirilebilir.

Aynı dosya, aynı ayarlar, aynı başlangıç sayısı ve aynı Equiset sürümü her zaman bit düzeyinde aynı atamayı üretir. Üreteç, kodlama ya da ölçüt bir sürümde değişirse aynı başlangıç sayısı farklı atama verebilir; bu tür değişiklikler sürüm notunda açıkça yazılır ve eski sürümlerin HTML dosyaları arşivde saklanır. Seçilen p_a, eksik veri yöntemi, başlangıç sayısı ve çalıştırma zamanı Parametreler sayfasına yazılır.

Yeniden üretilebilirlik denetim içindir: başka biri atamanın gerçekten bu ayarlarla ve bu başlangıç sayısıyla üretildiğini doğrulayabilir. Başlangıç sayısını değiştirerek farklı atamalar denemek ise yasaktır (bkz. 5. bölüm).

### 2.10 Eksik veri

Denge değişkenlerinde eksik değer varsa kullanıcı her atamada iki yöntemden birini seçer: ortalama + eksik göstergesi (varsayılan) ya da eksik satırları dışarıda bırakma. Ayrıntı 4. bölümdedir.

### 2.11 Randomizasyon testi (analiz modu)

Randomizasyon testi, p-değerini bir dağılım varsayımından değil, atama mekanizmasının kendisinden hesaplar (Fisher, 1935; Imbens ve Rubin, 2015). Keskin sıfır hipotezi altında (hiçbir katılımcıda müdahalenin etkisi yok) her katılımcının sonucu hangi gruba atanırsa atansın aynı olurdu. O hâlde aynı mekanizmanın üretebileceği başka atamalarla gözlenen sonuçlar yeniden gruplanabilir ve gözlenen etkinin bu dağılımda ne kadar uç olduğuna bakılabilir.

Yeniden rastgelelemede "aynı mekanizma", aynı tabakalar ve aynı a eşiğiyle kabul edilebilir atamalardır. Equiset analiz modunda B = 10.000 kabul edilebilir atama üretir (B sabittir) ve p-değerini eşit kuyruklu, iki yönlü olarak

    p₊ = (1 + #{ τ_b ≥ τ̂ }) / (B + 1),   p₋ = (1 + #{ τ_b ≤ τ̂ }) / (B + 1)
    p = min(1, 2 · min(p₊, p₋))

biçiminde hesaplar; τ̂ gözlenen ortalama farkı, τ_b ise b. atamadaki farktır. Bu test atama sürecini birebir taklit ettiği için yeniden rastgelelemede de geçerlidir (Morgan ve Rubin, 2012). %95 güven aralığı, sabit toplamsal etki varsayımıyla (etkinin her katılımcıda aynı τ0 olduğu varsayımı) testin tersine çevrilmesiyle bulunur. Analiz modu v0.5.0 ile gelecektir; bu bölüm o sürümde ayrıntılı olarak belgelenecektir.

---

## 3. p_a seçimi

### 3.1 Seçenekler

| p_a | Ortalama çekim sayısı | Analizde gereken yaklaşık çekim (B = 10.000) |
| --- | --- | --- |
| 0,05 | 20 | 200.000 |
| 0,01 (ön seçili) | 100 | 1.000.000 |
| 0,001 | 1.000 | 10.000.000 |

Ortalama çekim sayısı 1 / p_a'dır. Bu bir ortalamadır; tek bir çalıştırmada kabul daha erken ya da daha geç gelebilir. Analiz modunda B kabul edilebilir atama gerektiği için yaklaşık B / p_a çekim yapılır. Gerçek kabul oranı p_a'nın altındaysa daha fazla çekim gerekir (bkz. 2.4).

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

Atama aşamasında süre genellikle sorun değildir: 1.000 katılımcı ve 15 değişkenle atama birkaç saniyede biter. Asıl yük analizdedir: p_a = 0,001 ile analiz 10 milyon çekim gerektirir ve uzun sürebilir (ilerleme çubuğu ve iptal düğmesi vardır).

### 3.3 p_a analizde değiştirilemez

p_a tasarımın parçasıdır: kabul edilebilir atamalar kümesini o belirler. Randomizasyon testi geçerli olmak için atamada kullanılan p_a ile aynı kümeden çekim yapmak zorundadır. Bu yüzden analiz modu p_a'yı Parametreler sayfasından okur ve değiştirilmesine izin vermez. B de sabittir.

### 3.4 Varsayılan neden 0,01?

> **Öneri — gözden geçirilecek:** 0,01, denge kazancının büyük kısmını makul bir hesap yüküyle sağlayan orta noktadır. Morgan ve Rubin'in (2012) varyans azalması formülüne göre (3.2'deki tablo) 0,01, 0,001'in sağladığı azalmanın tipik K değerlerinde büyük kısmını sağlar; 0,001 ise yaklaşık 5–10 puanlık ek azalma için atama ve analiz yükünü 10 kat artırır (B = 10.000 için 1.000.000 yerine 10.000.000 çekim). Li, Ding ve Rubin (2018) de yeniden rastgelelemenin kazancını p_a'nın işlevi olarak asimptotik olarak inceler ve p_a küçüldükçe ek kazancın azaldığını gösterir. Öneri: K küçükse (yaklaşık 10'un altında) ya da analizde uzun hesap kabul edilemiyorsa 0,05; denge değişkenlerinin sonucu güçlü biçimde öngördüğü ve analiz süresinin sorun olmadığı çalışmalarda 0,001; diğer durumlarda 0,01. Seçim her durumda çalıştırmadan önce yapılır ve gerekçesi ön kayda yazılır (bkz. 5.2). K sınırları kaynakta yoktur; bunlar yazarın önerisidir.

---

## 4. Eksik veri yöntemleri

Denge değişkenlerinde eksik değer varsa kullanıcı her atamada iki yöntemden birini seçer. Seçilen yöntem Parametreler sayfasına yazılır ve analiz modu onu oradan okur. Bu bölüm yalnızca **atamadan önceki** (demografik, temel) değişkenlerdeki eksiklikle ilgilidir; deney sırasında sonucu eksik kalan (ayrılan) katılımcılar analiz modunun konusudur.

### 4.1 Ortalama + eksik göstergesi (varsayılan)

- **Sayısal sütun:** eksik hücreye o sütunun ortalaması yazılır ve sütun için ayrıca bir "eksik" gösterge sütunu (eksikse 1, değilse 0) eklenir.
- **Kategorik sütun:** "Eksik" ayrı bir düzey olur ve diğer düzeyler gibi kukla sütuna çevrilir. Veride tam olarak "Eksik" yazılmış bir seçenek, boş hücrelerin "Eksik" seçeneğiyle aynı sayılır; v0.4.0 dosyalarında tam olarak "Missing" yazılmış seçenek de aynı sayılır. v0.3.1 ve öncesinin dosyalarında yalnızca Türkçe ad tanınır; böylece eski atamalar aynı yeniden üretilir.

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

**Her çalışma için atama bir kez çalıştırılır ve çıkan atama kullanılır.** Beğenilmeyen bir atamayı yeni bir başlangıç sayısıyla ya da küçük bir ayar değişikliğiyle yeniden çalıştırmak yasaktır.

Gerekçe şudur. Yeniden rastgelelemenin geçerliliği, kabul ölçütünün çalıştırmadan önce sabitlenmiş olmasına dayanır (Morgan ve Rubin, 2012). Araştırmacı atamayı görüp "bu olmadı" diyerek yeniden çalıştırırsa, gerçekte kullanılan kabul ölçütü artık M ≤ a değil, "M ≤ a **ve** araştırmacının beğenmesi"dir. Bunun iki sonucu vardır:

1. **Seçim yanlılığı.** Araştırmacının beğenisi, katılımcılar hakkındaki bilgisine dayanabilir: örneğin belirli kişilerin deney grubunda olmasını istemek. Bu, rastgele atamanın önlemeye çalıştığı yanlılığın ta kendisidir; atamanın önceden kestirilememesi ve araştırmacının etkisinden korunması bu yüzden önemlidir (Schulz ve Grimes, 2002).
2. **Geçersiz çıkarım.** Randomizasyon testi atamanın yalnızca M ≤ a ölçütüyle seçildiğini varsayar. Ek, yazılı olmayan bir ölçüt devreye girerse gerçek atama dağılımı bilinmez; analiz modundaki p-değeri ve güven aralığı artık doğru değildir.

Denge raporunda |SMD| ≥ 0,1 ile işaretlenmiş bir değişken görmek de yeniden çalıştırma gerekçesi değildir: SMD bir kabul ölçütü değildir. Bir değişkende daha sıkı denge isteniyorsa bu çalıştırmadan önce düşünülmelidir.

> **Öneri — gözden geçirilecek:** Belirli bir değişkende daha sıkı denge isteniyorsa, çalıştırmadan önce o değişken (kategorikse) tabaka yapılabilir ya da daha küçük bir p_a seçilebilir. Tabakalama tabaka değişkeninde dengeyi kesin olarak sağlar (bkz. 2.6); daha küçük p_a bütün değişkenlerde dengeyi artırır (bkz. 3.2). Bu karar da ön kayda yazılır (bkz. 5.2). Kaynak eklenecek.

### 5.2 Ayarları çalıştırmadan önce sabitleyin

Çalıştırmadan önce şunları yazılı olarak sabitleyin: girdi dosyası, her sütunun türü (sayı ya da seçenek), dengelenip dengelenmeyeceği ve tabaka olup olmadığı, kimlik sütunu, grup büyüklükleri, p_a, eksik veri yöntemi ve nadir düzey birleştirmeleri. Equiset ayarları JSON şablonu olarak kaydetmeye izin verir; bu şablon sabitlenen ayarların kaydı olarak saklanabilir.

> **Öneri — gözden geçirilecek:** Ayarlar ve JSON şablonu, atama çalıştırılmadan önce bir ön kayıt platformuna (örneğin OSF) ya da tarihli bir kurum içi kayda konmalıdır. Ön kayıt, analiz ve tasarım kararlarının veriler görülmeden verildiğini belgelemenin yerleşik yoludur (Nosek, Ebersole, DeHaven ve Mellor, 2018). Başlangıç sayısı ön kayda yazılmayabilir; otomatik üretilen başlangıç sayısı Parametreler sayfasında kaydedilir.

### 5.3 Parametreler sayfasındaki kayıt

Her çalıştırmanın başlangıç sayısı ve çalıştırma zamanı Parametreler sayfasına yazılır; seçilen p_a ve eksik veri yöntemi de oradadır. Böylece hangi atamanın ne zaman, hangi ayarlarla üretildiği sonradan denetlenebilir. Özgün sonuç dosyasının bir kopyası değiştirilmeden saklanmalıdır (analiz modu için sonuç sütunu başka bir kopyaya eklenir).

### 5.4 Hata yapıldığında

Gerçek bir hata, atamanın içeriğine bakmadan tanımlanabilen bir sorundur: yanlış dosya ya da sayfa seçilmiştir, bir sütunun türü yanlış ayarlanmıştır, grup büyüklükleri yanlış girilmiştir, katılım koşulunu sağlamayan kişiler listede kalmıştır. "Bir gruptaki ortalama yaş fazla yüksek çıktı" bir hata değildir.

> **Öneri — gözden geçirilecek:** (1) Gerçek bir hata fark edilirse, hata düzeltilir ve atama düzeltilmiş ayarlarla bir kez daha çalıştırılır; ikinci çalıştırmanın sonucu kullanılır. Düzeltme dışında hiçbir ayar değiştirilmez. (2) Aynı ayarlarla yanlışlıkla iki kez çalıştırıldıysa (örneğin sonuç kaydedilmeden pencere kapandıysa), ilk çalıştırmanın sonucu elde varsa o kullanılır; yoksa aynı başlangıç sayısıyla yeniden üretilir (aynı dosya, ayarlar, başlangıç sayısı ve sürüm aynı atamayı verir). İlk çalıştırmanın başlangıç sayısı bilinmiyorsa ikinci çalıştırmanın sonucu kullanılır ve durum raporlanır. (3) Her durumda bütün çalıştırmaların sonuç dosyaları silinmeden saklanır ve makalede ya da raporda kaç çalıştırma yapıldığı, nedeni, tarihleri ve başlangıç sayıları açıkça yazılır. Bu, rastgele deneylerin raporlanmasında rastgeleleme yönteminin ve plandan sapmaların ayrıntılı bildirilmesi ilkesine dayanır (Schulz, Altman ve Moher, 2010). (4) Katılımcılara grupları bildirildikten ya da müdahale başladıktan sonra yeniden atama yapılmaz; hata bu noktadan sonra fark edilirse atama olduğu gibi korunur ve hata raporlanır. Bu dört adım kaynakta bu biçimde yer almaz; yazarın CONSORT ilkelerinden çıkardığı önerilerdir.

---

## 6. Sonuç dosyası ve Parametreler sayfası

Her çalıştırma tek bir Excel dosyası üretir; dosyada beş sayfa vardır: **Atama**, **Denge raporu**, **Parametreler**, **APA Tablo** ve **APA Table**. Dosyayı açıp denetlemek için Excel yeterlidir; Equiset'e geri yüklemek gerekmez. Aynı girdi, aynı ayarlar, aynı başlangıç sayısı, aynı α ve aynı Equiset sürümü her seferinde aynı dosyayı verir.

Dosya, indirildiği andaki arayüz dilinde yazılır: Türkçe arayüzde sayfalar Atama, Denge raporu ve Parametreler, İngilizce arayüzde Assignment, Balance report ve Parameters adını alır. İki APA sayfasının adı iki dilde de aynıdır. Atama dile göre değişmez.

**Dosyanın adı.** İndirilen dosyanın adı `equiset-sonuc-<dosya adı>-<tarih>.xlsx` biçimindedir: `<dosya adı>` girdi dosyasının uzantısız ve dosya adında kullanılamayan karakterlerden temizlenmiş adı, `<tarih>` grupların oluşturulduğu gün (yerel saatle, YYYY-AA-GG). APA tablosu için 0,05 dışında bir anlamlılık düzeyi (α) seçildiyse adın sonuna α eklenir; ekte virgül değil nokta kullanılır: α 0,01'de `equiset-sonuc-<dosya adı>-<tarih>-alfa-0.01.xlsx`, α 0,001'de `equiset-sonuc-<dosya adı>-<tarih>-alfa-0.001.xlsx`. α 0,05'te ek yoktur. Böylece aynı çalıştırmanın farklı α ile indirilen dosyaları adından ayırt edilir. Ekli adla inen dosya da önceki çalışmanın ayarları olarak yüklenebilir; α'sı Parametreler sayfasından okunur, addan değil. Şablonun (`equiset-ayarlar-<dosya adı>.json`) adı α'ya göre değişmez. İngilizce arayüzde aynı adlar `equiset-result-<dosya adı>-<tarih>.xlsx`, `-alpha-0.01` eki ve `equiset-settings-<dosya adı>.json` biçimindedir.

> **Önemli:** Sonuç dosyasını Excel'de açıp kaydetmeyin. Excel dosyayı yeniden yazar; metin olarak saklanan kritik değerleri (başlangıç sayısı, a, M, özetler) ve sayfaların biçimini değiştirebilir. Özgün dosyanın değiştirilmemiş bir kopyasını arşivleyin; incelemek ve düzenlemek için ayrı bir kopya kullanın. **Parametreler sayfası çalıştırmanın denetim kaydıdır**; arşivlenen dosyada olduğu gibi kalmalıdır.

### 6.1 Atama sayfası

Atama sayfası girdi dosyanızın sayfasıdır: bütün sütunlar özgün sırasıyla ve her katılımcı satırı özgün sırasıyla gelir (boş satırlar hariç). Sağda dört sütun eklenir:

| Sütun | Anlamı |
| --- | --- |
| **Satır no** | Katılımcının girdi dosyasındaki Excel satır numarası. |
| **Grup** | Atanan grubun etiketi (varsayılan olarak ayarlarda yazdığınız deney ve kontrol etiketleri) ya da **Atanmadı**. |
| **Tabaka** | Katılımcının atandığı tabakanın etiketi. Tabakalama kullanılmadıysa ya da tek tabakaya inildiyse "Tüm katılımcılar"; Eksik veri nedeniyle atanmayan kişilerde boş ("Rastgele seçilmedi" olanlar tabaka etiketini korur). |
| **Atanmama nedeni** | Atanmayan kişilerde nedeni; atananlarda boş (aşağıya bakın). |

Bu adlar girdi dosyanızdaki bir başlıkla çakışırsa eklenen sütunun adına "(atama)" eklenir (örneğin "Grup (atama)"; o da doluysa "Grup (atama 2)"). İngilizce dosyada bu adlar Row number, Group, Stratum ve Reason not assigned, ek ise "(assignment)" olur. Gerçek adlar Parametreler sayfasında yazılıdır.

**Atanmama nedenleri**

- **Eksik veri:** Eksik veri yöntemi "eksik satırlar dışarıda" iken, dengelenen bir sütunda değeri eksik olan kişi (dengelenmeyen sütunlardaki eksikler kimseyi dışarıda bırakmaz). Bu kişi hiçbir gruba girmez; Grup sütununda "Atanmadı" yazar.
- **Rastgele seçilmedi:** Uygun olduğu halde grup büyüklükleri toplamı uygun kişi sayısından küçük olduğu için (n_T + n_C < uygun kişi sayısı) rastgele dışarıda kalan kişi.

**Hücreler olduğu gibi geri yazılır.** Metin metin kalır ("012" ya da "3,5" gibi değerler sayıya çevrilmez), sayı sayı, mantıksal değer mantıksal, tarih tarih olarak yazılır. Yazılan değer ile okunan değer aynıdır; bu sayede sonuç dosyasındaki Atama sayfası aynı sütun ayarlarıyla yeniden okunduğunda özgün girdiyle aynı kodlamayı verir. Birleştirilmiş hücrelerde kopyalanmış değer, formüllü hücrelerde son hesaplanan değer yazılır; hata hücreleri boş yazılır (ikisi de eksik sayılır). Excel'in sayı olarak saklayamadığı değerler (ör. 1E+400) "Hatalı hücre" uyarısı verir ve metin olarak yazılır; özgün metin okuyucudan alınamadığı için metin `inf`, `-inf` ya da `NaN` biçimindedir. Metin "=" ile başlıyorsa metin olarak kalır, formüle dönüşmez.

### 6.2 Denge raporu sayfası

Sayfanın üstünde genel satırlar yer alır: M (kabul edilen atamanın dengesizlik ölçütü), eşik a, ölçütün sıra sayısı r, değişken sütun sayısı k, p_a, çekim sayısı ve grup büyüklükleri n_T ve n_C. M, atama sırasında hesaplanan değerdir; rapor onu yeniden hesaplamaz. **p_a nominaldir:** χ² yaklaşımına dayanır ve küçük ya da eşit olmayan gruplarda gerçekleşen kabul oranı bundan farklı olabilir (bkz. 2.4).

Altındaki tabloda her denge değişkeni (ve kategorik değişkenin her düzeyi) için bir satır vardır. Sütunlar: Değişken, Düzey, Deney, Kontrol, SMD, |SMD| ≥ 0,1, p-değeri, Test ve Eksik (D/K).

- **Deney ve Kontrol:** sayısal değişkenlerde "ortalama (standart sapma)"; kategorik değişkenlerde her düzeyin oranı. Yalnızca gözlenen değerler kullanılır; ortalamayla doldurulmuş değerler raporda yer almaz. Eksik veriler "Eksik (D/K)" sütununda deney/kontrol sayısı olarak gösterilir. Eksik veri yöntemi ortalama ve eksik göstergesi ise eksik değeri olan her sayısal sütun için ayrıca "Eksik: <sütun>" adlı bir ikili değişken satırı bulunur; kategorik sütunlarda eksik değerler zaten "Eksik" adlı bir düzey olarak görünür.
- **SMD (birincil denge ölçüsü):** iki grup arasındaki standartlaştırılmış ortalama farkı, (ortalama_D − ortalama_K) / √((s_D² + s_K²)/2). Kategorik değişkenlerde her düzey için aynı fark oranlara uygulanır. |SMD| ≥ 0,1 olan satırlar ✓ ile işaretlenir; bu işaret yalnızca bilgidir, bir kabul ölçütü değildir ve yeniden çalıştırma gerekçesi olamaz (bkz. 5.1).
- **p-değeri (ikincil, betimleyici):** değişken başına bir test uygulanır ve p-değeri yalnızca ilk düzeyin satırında gösterilir. Test seçimi şöyledir: sayısal değişkende Welch t; kategorik değişkende Yates düzeltmesiz Pearson ki-kare; beklenen sıklığı 5'in altında hücre varsa 2 × 2 tabloda iki yönlü Fisher kesin testi; daha büyük tablolarda kenar toplamları sabit tutan permütasyon testi (10.000 permütasyon; p = (1 + b) / (1 + 10.000); b, ki-kare istatistiği gözlenenden küçük olmayan permütasyonların sayısıdır). Test sütunu hangisinin kullanıldığını yazar. Tanımsız durumlarda (örneğin iki grupta da sıfır varyans, ya da düzeylerden yalnızca biri doluyken) SMD ya da p-değeri "—" olarak gösterilir. İki grubun toplamı sıfır olan düzeyler teste girmez.

> **p-değerleri hakkında uyarı.** Yeniden rastgeleleme dengeli atamaları seçtiği için denge raporundaki p-değerleri büyük çıkma eğilimindedir ve tabakalamayı hesaba katmaz; denge için SMD'ye bakın, p-değerleri betimleyicidir. Ayrıca p > 0,05 olması grupların eşit olduğunun kanıtı değildir (Altman ve Bland, 1995); küçük bir p-değeri de çalıştırmayı yenilemek için bir gerekçe sayılmaz (bkz. 5.1).

### 6.3 Parametreler sayfası

Parametreler sayfası atamayı denetlemek ve yeniden üretmek için gereken her şeyi içerir. Üç sütunludur: **Anahtar** (makine adı, sabit ASCII), **Ayar** (Türkçe açıklama) ve **Değer**. Anahtar/değer satırlarında her değer bir metin hücresidir (alt tablolardaki index, n_s, m_s, n_t, n_c, hedef gibi sütunlar sayı hücresidir); bu bilinçlidir: Excel 15 basamaktan uzun sayıları kırpar ve çok büyük tamsayıları (başlangıç sayısı) sayıya çevirip bozar, metin hücresi ise değeri olduğu gibi korur. Boş değerler "-" ile gösterilir.

Başlıca satırlar:

- **Sürüm ve girdi:** biçim sürümü, Equiset sürümü, oluşturma zamanı (UTC; ayarlardan gelir, aracın saatinden değil), girdi dosyasının adı, sayfası, başlık satırı ve SHA-256 özeti, ayrıca kullanılan sütunların ayrıştırılmış değerlerinden hesaplanan sütun başına ve toplam veri özeti. Girdi dosyasının özetini kendi kopyanızınkiyle karşılaştırarak aynı dosyadan çalışıldığını doğrulayabilirsiniz.
- **Ölçüt ve atama:** başlangıç sayısı, p_a (nominal), a ve M (17 anlamlı basamakla, örneğin 1.2345678901234567e0 biçiminde, nokta ondalık ayırıcıyla), k, r, denge için etkin k ve r, sabit sütunlar, eksik veri yöntemi, n_T, n_C, toplam ve uygun katılımcı sayısı, grup etiketleri, çekim sayısı.
- **Tabakalama durumu:** üç durumdan biri yazılır: *istenmedi* (tabaka sütunu seçilmedi), *istendi, devre dışı kaldı* (tabaka sütunu seçildi ama tabakalar birleştirilince tek tabaka kaldığı için tabakalama uygulanmadı) ve *etkin*. Tabakaların büyüklükleri, kontenjanları ve birleştirilen küçük tabakalar tabloda yazılıdır.
- **Atama sayfasının sütun adları:** Satır no, Grup, Tabaka, Atanmama nedeni için kullanılan gerçek adlar (çakışma olduysa sonekli).
- **Sütun ayarları:** sayfanın sonundaki yapılandırma JSON'unda her sütun için dört ayrı alan vardır: türü (`tur`: `sayi`, `secenek` ya da `kullanilamaz`), dengelenip dengelenmediği (`dengelensin`), her seçeneğinin gruplara orantılı dağıtılıp dağıtılmadığı, yani tabaka olup olmadığı (`esit_dagit`; yalnızca dengelenen bir seçenek sütununda açık olabilir) ve dengelenmeyen sütunun APA tablosunda gösterilip gösterilmediği (`apa_goster`; dengelenen sütunda ve kimlikte her zaman `true`). Kişileri tanıtan sütun ayrıca `kimlik_sutunu` alanında yazılıdır; bu sütun dengelenmez ve APA tablosuna girmez. APA tablosunun anlamlılık düzeyi `alfa` alanındadır.
- **Değişkenler:** dengelenen her sütunun ölçütteki yeri (`rol`: `numeric` sayısal, `categorical` kategorik, `stratum` tabaka; yukarıdaki alanlardan türetilir), ondalık ayırıcısı, düzey sırası, referans düzey, doldurma ortalaması ve nadir düzey birleştirmeleri.
- **Uyarılar:** çalıştırma sırasında üretilen bütün uyarılar, kodlarıyla. Önce dosya okunurken üretilen uyarılar gelir (hatalı hücre, yinelenen başlık, birleştirilmiş hücre vb.), ardından kodlama ve atama uyarıları. Kullanılan sütunların (kimlik sütunu, dengelenen sütunlar ve dengelenmeyip yalnızca APA tablosuna giren sütunlar) okuma uyarıları eksiksiz yazılır; öteki sütunların okuma uyarıları ise tek satırda (`KULLANILMAYAN_SUTUN_UYARILARI`: kaç uyarı, kaç sütun) özetlenir. Gerekçe: sonuç dosyası atamanın denetim kaydıdır; kullanılan bir sütunda bir hücrenin hatalı okunması atamayı etkileyebilir ve izi dosyada kalmalıdır.
- **Yapılandırma (JSON):** sayfanın sonunda, yeniden üretim için gereken bütün bilgiyi içeren makine kaydı. Excel'in hücre sınırını aşmamak için gerekirse sıralı parçalara bölünür; parçalar sırayla art arda eklenerek birleştirilir. Bu kayıt analiz modunun (v0.5.0) okuduğu kayıttır.

**Kısaltılmış hücreler.** Ekranda okunmak için gösterilen çok uzun hücreler (örneğin pek çok uyarı içeren bir liste) 30.000 UTF-16 biriminden (yaklaşık karakter) sonra kesilir ve sonuna "… (kısaltıldı; tam değer yapılandırma JSON'unda)" eklenir. Kesilmeyen tam değer her zaman JSON kaydındadır.

**p_a ile ilgili not.** Parametreler ve Denge raporu sayfalarında p_a "nominal" olarak adlandırılır: kabul eşiği χ² yaklaşımından türetilir, yaklaşım küçük ya da eşit olmayan gruplarda ya da az sayıda 1 içeren 0/1 sütunlarda (bkz. 2.4) tam tutmayabilir.

### 6.4 Yeniden üretim için gereken sürüm

Eski bir atamayı yeniden üretmek için o atamayı üreten `equiset-v<sürüm>.html` dosyası gerekir (bkz. 2.9). Atamayı üreten sürüm, sonuç dosyasının Parametreler sayfasında yazar. Her sürümün HTML dosyası GitHub'daki Releases sayfasında, o sürümün altında durur.

### 6.5 SHA-256 ile doğrulama

Her sürümle birlikte HTML dosyasının SHA-256 özeti de yayımlanır. Kendi kopyanızın özetini hesaplayıp yayımlanan özetle karşılaştırarak dosyanın değişmediğini doğrulayabilirsiniz: Windows'ta komut isteminde `certutil -hashfile equiset-v0.4.0.html SHA256`, macOS'ta Terminal'de `shasum -a 256 equiset-v0.4.0.html` yazın. Çıkan değer yayımlanan özetle aynı olmalıdır (eski Windows sürümlerinde değer büyük harflerle ve aralarında boşluklarla yazılabilir; karşılaştırırken bunları dikkate almayın). Girdi dosyanızın özetini de aynı komutla hesaplayıp Parametreler sayfasındaki değerle karşılaştırabilirsiniz.

### 6.6 APA tablosu

Sonuç dosyasında Parametreler sayfasından sonra iki sayfa daha bulunur: **APA Tablo** (Türkçe, ondalık virgül) ve **APA Table** (İngilizce, ondalık nokta). İkisi de APA 7 biçiminde bir denge tablosudur: yalnızca üç yatay çizgi, *M*, *SD*, *n*, *N*, *t* ve *p* simgeleri italik. Sonuç ekranındaki "Ayrıntılı denge raporu" bölümünde aynı tablo ekranda da görünür.

- **Tabloya giren sütunlar:** kimlik sütunu dışındaki bütün sayı ve seçenek sütunları, dengelenmeyenler de dahil. Dengelenmeyenler bir dipnotla işaretlenir; Denge raporu sayfasında ve denge grafiğinde yer almazlar. Tarih sütunları ile sayı olarak okunmayan ve 20'den fazla farklı değeri olan sütunlar tabloya yalnızca dengelendiklerinde girer; dengelenmediklerinde türleri "kullanılamaz"dır. Boş ve herkeste aynı olan sütunlar ile ondalık ayırıcısı belirlenemeyen ve dengelenmeyen sayı sütunları tabloya hiç girmez.
- **"APA tablosunda göster" kutusu:** Bilgiler ekranında dengelenmeyen (kapalı) her sayı ve seçenek satırında bulunur. Kutu kapatılan sütun tabloya, Parametreler sayfasındaki veri özetlerine ve tam yazılan okuma uyarılarına girmez; atamayı etkilemez. Dengelenen bilgiler her zaman tablodadır, kişileri tanıtan sütun hiçbir zaman. Kimlik numarasına benzeyen sütunlar (bütün dolu hücreler ondalıksız tam sayı, hepsi birbirinden farklı ve her biri en az 9 basamaklı, baştaki sıfırlar dahil: TC kimlik numarası, telefon, uzun öğrenci numarası) kapalı başlar ve kutuları kapalı gelir; satırda nedeni yazar. Kural temkinlidir: gelir gibi 5–6 basamaklı gerçek miktarlar yakalanmaz. Aynı şekilde, önerilen türü seçenek olan bir sütunda dolu hücrelerin hepsi farklıysa, yani her seçenek yalnızca bir kişiye aitse (ad soyad, e-posta, "+90 …" biçiminde telefon), sütun yine kimlik benzeri sayılır: kapalı başlar, kutusu kapalı gelir ve satırda nedeni yazar; böylece katılımcı adları yayımlanacak tabloda satır satır görünmez. Bu ikinci kural en az iki dolu hücre ister; tek dolu hücreli sütun ya da tek değer ve boş hücrelerden oluşan sütun etkilenmez. Küçük bir listede gerçek bir özellik de her değeri farklı çıkabilir (örneğin üç kişi, üç ayrı şube); o sütun da kapalı ve tabloda gizli başlar, çünkü her seçeneği tek kişide olan sütun tabloda anlamsız, tek kişilik satırlar üretir ve kişiyi tanınır kılar. Kullanıcı isterse açabilir. Sütunu açmak ya da kutuyu işaretlemek öneriyi geçersiz kılar. Seçim şablona ve Parametreler sayfasına (`apa_goster`) yazılır; şablon ya da sonuç dosyası kendi kaydettiği seçimle açılır. Bu alanın olmadığı eski dosyalarda sütunlar gösterilir.
- **Anlamlılık düzeyi (α) ve Karar sütunu:** α, Sonuç ekranında tablonun üstünde seçilir: 0,05 (varsayılan), 0,01 ya da 0,001. Karar sütunu yuvarlanmamış *p* değerini α ile karşılaştırır. α yalnızca APA tablolarını değiştirir; atama, M, a, Denge raporu ve grafik aynı kalır. İndirilen Excel dosyası seçili α ile yazılır ve α, Parametreler sayfasındaki JSON kaydına ve şablona geçer.
- **Dil seçimi:** ekranda Türkçe virgül, Türkçe nokta ve English seçeneklerinden biri seçilir. Tablo arayüzün diliyle açılır (Türkçe arayüzde "Türkçe, virgül", İngilizce arayüzde "English"); biçimi kendiniz seçmediyseniz dil değişince tablo da arayüzü izler. Seçim yalnızca ekranı ve kopyalamayı etkiler; Excel dosyasındaki iki sayfayı değiştirmez.
- **APA sayfalarında grup adları:** grup adları varsayılan çiftse (Deney/Kontrol ya da İngilizce Treatment/Control), her APA sayfası dosyanın dilinden bağımsız olarak başlıkta, sütun başlıklarında ve notta kendi dilinin çiftini kullanır: "APA Tablo"da Deney/Kontrol, "APA Table"da Treatment/Control. Kullanıcının verdiği adlar iki sayfada da olduğu gibi kalır. Ekrandaki önizleme ve "Tabloyu kopyala" da aynı kurala uyar.
- **Tabloyu kopyala:** düğme tabloyu biçimiyle panoya alır; Word'e yapıştırınca italikler ve çizgiler korunur. Tarayıcı panoya yazmaya izin vermezse yedek yol çalışır: tablo seçilip tarayıcının kopyalama komutuyla kopyalanır; o da olmazsa tablo seçili bırakılır ve Ctrl+C / Cmd+C ile kopyalanabilir.
- ***p* yazımı:** üç ondalık yazılır (yuvarlanınca α'ya eşit görünen *p*, Karar ile çelişmesin diye α'dan ayrılana kadar en çok altı ondalıkla yazılır; altı ondalıkta da eşit görünüyorsa ve *p* α'dan küçükse eşitsizlik yazılır, ör. "< .05"), 1'in altında baştaki sıfır yazılmaz (ör. ".049", ".735"). .001'in altı "< .001", üç ondalıkta 1'e yuvarlanan değer "1.000" yazılır (Türkçe virgüllü biçimde ",049", "< ,001", "1,000"). ".000" hiç yazılmaz; tanımsız değer "—" olur.
- **SMD yazımı:** üç ondalık (ör. "0,049", "−0,074"); APA tablosunda ve Sonuç ekranındaki ayrıntılı tabloda aynı metin görünür; grafiğin Fark sütunu aynı metni işaretsiz yazar (bkz. 6.7). *t*, χ², *M* ve *SD* iki ondalık, yüzdeler bir ondalık yazılır.
- **Not satırı:** tablonun altında kısaltmaları ve testleri açıklar. "SMD > 0: {deney} grubunda daha yüksek" ifadesi SMD'nin her yerde deney eksi kontrol olarak hesaplandığını, işaretin çevrilmediğini söyler. Tabakalama etkinse bir tabaka dipnotu da eklenir: "Bu değişkenler tabakalama için kullanılmıştır; her tabakada katılımcılar gruplara, grup büyüklükleriyle orantılı olarak dağıtılmıştır (yuvarlama nedeniyle en fazla bir kişilik fark olabilir)."

### 6.7 Denge grafiğini okumak

Ayrıntılı denge raporundaki grafik kendi başına okunacak biçimde tasarlanmıştır.

- **Başlık cümlesi:** grafiğin üstündeki cümle, Sonuç kartındaki hükümle aynıdır (ör. gruplar dengeli ya da küçük fark var).
- **Orta çizgi ve nokta:** her satırdaki nokta SMD'yi gösterir. Nokta orta çizgiye yakınsa gruplar o değişkende benzerdir.
- **Gölgeli şerit:** orta çizginin iki yanındaki ±0,1'lik şerit ihmal edilebilir fark bölgesidir; şeridin içindeki noktalar ihmal edilebilir fark demektir.
- **Yön (aynalı grafik):** grafiğin iki yanı, yanındaki deney ve kontrol sütunlarıyla aynı yöndedir. SMD deney eksi kontrol olduğundan pozitif değerler sola, negatif değerler sağa çizilir. Sol yarı "{deney} grubunda daha fazla", sağ yarı "{kontrol} grubunda daha fazla" anlamına gelir. Eksen etiketleri işaretsizdir (0,2 · 0,1 · 0 · 0,1 · 0,2). Grafiğin yanındaki Fark sütunu da işaretsizdir: farkın büyüklüğünü yazar (ör. "0,170"), yönü noktanın hangi yanda durduğu gösterir. İşaretli SMD (ör. "−0,170") APA tablosunda ve ayrıntılı tabloda kalır.
- **Değer sütunları:** satırın sağında Fark, deney ve kontrol değerleri APA tablosundaki sırayla yazılır.
- **▲ işareti:** |SMD| ≥ 0,1 olan satırı gösterir. Bu işaret yalnızca bilgidir; yeniden çalıştırma gerekçesi olamaz (bkz. 5.1). ▲ işareti yuvarlanmamış değere göre konur; bu yüzden ▲'sız bir satırda fark '0,100' görünebilir.

---

## 7. Kullanım adımları

Ekranların adım adım anlatımı kullanım kılavuzundadır: [Equiset kullanım kılavuzu](https://github.com/kubilayerislik/equiset/releases/tag/v0.4.0). Sihirbaz adımlarının başlıkları:

1. **Dosya**
2. **Bilgiler** ("Hangi bilgiler dengelensin?")
3. **Gruplar** (grup adları ve kişi sayıları; Gelişmiş: denge hassasiyeti, bilgisi eksik kişiler, başlangıç sayısı)
4. **Oluşturuluyor**
5. **Sonuç**

**Dosya adımındaki örnek kart.** Dosya seçilmeden önce "Dosyanız şöyle görünmeli" başlıklı küçük bir örnek tablo görünür. Kart üç kuralı hatırlatır: ilk satırda başlıklar, her satırda bir kişi, her sütunda bir bilgi. "Örnek dosyayı indir" düğmesi aynı yapıda bir `equiset-ornek.xlsx` dosyası indirir (İngilizce arayüzde `equiset-sample.xlsx`; ağ isteği yapılmaz; dosya sayfanın içindedir). Örnek dosyadaki veriler uydurmadır; aracı denemek için kullanılabilir.

Denge hassasiyeti: 0,05, 0,01 (varsayılan) ya da 0,001; bu değer çekimin kabul eşiğidir (p_a) ve tablodaki p değerleriyle karıştırılmamalıdır. Değer küçüldükçe gruplar birbirine daha çok benzer, atama daha uzun sürebilir. Ekranda başlık "Denge hassasiyeti (pₐ)" olarak yazılır; seçeneklerin altındaki açıklama seçilen değere göre değişir: 0,05 için "Rastgele atamaların en dengeli %5'i kadar dengeli bir atama aranır.", 0,01 için "%1'i", 0,001 için "%0,1'i".

Arayüzdeki adlar: p_a "Denge hassasiyeti" olarak seçilir (seçenekler yalnızca sayısal değerle yazılır: 0,05, 0,01, 0,001; 0,01 ön seçili); eksik veri yöntemi "Gruplara al" (eksiklik göstergesi, varsayılan) ya da "Gruplara alma" (eksik satırlar dışarıda kalır); tohum "Başlangıç sayısı"; tabakalama "Her seçeneği gruplara orantılı dağıt"; bir sütunun dengelenip dengelenmeyeceği Bilgiler adımındaki anahtarla, türü (sayı ya da seçenek) "türü değiştir" ile, kimlik sütunu "Kişileri tanıtan sütun" ile belirlenir. Anahtarı kapatmak sayı ve seçenek sütunlarında türü değiştirmez; sütun türüyle APA tablosunda kalır. Tarih sütunları ile sayı olarak okunmayan ve 20'den fazla farklı değeri olan sütunlar ise yalnızca açıkken seçenek sayılır, kapatılınca türleri yeniden "kullanılamaz" olur. Boş ve herkeste aynı olan sütunlar açılamaz.

**Analiz modu** v0.5.0 ile gelecektir.

**ISO 8601 tarih metinleri.** Excel'de gerçek tarih olarak saklanan hücreler doğrudan tarih sayılır. Bazı dosyalarda tarih hücresi ISO 8601 metni olarak okunur; çekirdek bu metinlerden yalnızca şu iki biçimi tarih olarak kabul eder:

- `YYYY-AA-GG`, örneğin `2025-01-01` ve `2024-02-29`.
- `YYYY-AA-GGTSS:DD:SS` ve isteğe bağlı kesirli saniyeyle `YYYY-AA-GGTSS:DD:SS.fff`, örneğin `2025-01-01T12:00:00` ve `2025-01-01T12:00:00.5`. Tarih ile saat arasında `T` harfi bulunur.

Yıl dört; ay, gün, saat, dakika ve saniye ikişer basamaktır; ayırıcılar `-`, `:` ve `T` olmalıdır. Metnin başında ya da sonunda boşluk bulunursa metin tarih sayılmaz. Takvimde var olmayan günler (`2025-02-30`, artık yıl olmayan bir yılın 29 Şubat günü), `2025-13-01` gibi geçersiz aylar ve `25:00:00` gibi geçersiz saatler kabul edilmez. Excel'in var olmayan `1900-02-29` günü de kabul edilmez; 1900 yılı artık yıl sayılmaz.

Bu kurallara uymayan her ISO tarih metni (`2025-01-01T12:00` gibi saniyesiz saat, `2025-1-1` gibi tek basamaklı ay ve gün, başında ya da sonunda boşluk olan metinler, `2025-01-01T12:00:00Z` gibi saat dilimi eki içeren metinler) tarih sayılmaz; kırpılmış **metin** olarak ele alınır. Bu okuma yalnızca ISO 8601 tarih metni olarak okunan hücreler için geçerlidir; düz metin hücrelerdeki `01.01.2025` ya da `2025/01/01` gibi yazımlar da zaten tarih değil, metin sayılır.

**Açılış sorunları ve geçici çözümler** için kullanım kılavuzunun "Sık sorulan sorular ve sorun giderme" bölümüne (Ek A) bakın.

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
