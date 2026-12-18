# Analiz modu spec'i: bağımsız gözden geçirme

Belge: `docs/superpowers/specs/2026-12-18-v050-analiz-modu-design.md` (analiz-tasarim dalı, 9d97dff).
Satır numaraları bu sürüme göredir. Ağ isteği yapılmadı; WWC sayfa numaraları ve alıntılar PDF'e karşı denetlenemedi.

Özet: Kritik 0 · Önemli 13 · Küçük 12.

---

## Önemli

### Ö1. c_b = 1 olan çekimlerde eşik yok; "her b bir eşik değeri verir" yanlış (Karar 4.1, s. 143–148)
Türetme: üst kuyruk koşulu τ_b(τ₀) ≥ τ̂(τ₀) ⇔ s_b − τ̂ ≥ τ₀(c_b − 1). c_b ≤ 1 her zaman (her tabaka terimi [−1, 1] içinde, ağırlıkların toplamı 1). c_b < 1 ise koşul τ₀ ≥ t_b, t_b = (τ̂ − s_b)/(1 − c_b). **c_b = 1 ise eşik yoktur:** koşul τ₀'dan bağımsızdır; s_b ≥ τ̂ ise her τ₀'da uçtur, değilse hiçbir zaman.
c_b = 1, çekim sonucu olanlarda gözlenen atamayla aynıysa olur (dahil edilen her tabakada). Ayrıca b, gözlenende kalan bir tabakayı düşürüp kalanlarda W ile çakışırsa da c_b = 1, s_b ≠ τ̂ olabilir.
Spec'i harfiyen uygulayan kod 0/0 = NaN üretir. NaN karşılaştırmaları yanlış döner, bu çekim hiçbir kuyrukta sayılmaz; oysa iki kuyrukta da her zaman sayılmalıdır. Sonuç: *p* küçülür, aralık daralır, sınırsız olması gereken aralık sonlu çıkabilir. Bu çekimler tam da "farklı atama sayısı küçük" durumda sıktır (Karar 4.6). Kayan nokta: c_b = 0,9999999999999998 çıkarsa t_b gürültü/gürültü olur. Spec c_b = 1'in nasıl saptanacağını (tam sayılarla ya da toleransla) ve bu çekimlerin nasıl sayılacağını yazmalı.

### Ö2. Bağlar kayan noktada tanımsız (Karar 4.3, s. 160)
"≥ ve ≤ ile sayılır" tolerans ya da tam aritmetik belirtmiyor. Tabakalı istatistik Σ w̃_s (ȳ_T,s − ȳ_C,s) matematikte eşit olan iki atamada, farklı toplama sırası ya da farklı yeniden ölçeklenmiş ağırlıklarla 1 ulp farklı çıkabilir. Gözlenenle matematikte bağlı bir s_b 1 ulp aşağıda kalırsa uç sayılmaz; *p* olması gerekenden küçük çıkar (anti-konservatif). Risk en çok 0/1 ve tam sayı puanlı sonuçlarda, küçük tabakalarda vardır; bağlar orada yoğundur. Aynı sorun eşiklerin sıralanmasında da vardır: p(0)'ı doğrudan s_b ≥ τ̂ ile, aralığı t_b ≤ 0 ile hesaplayan bir uygulama sınırda tutarsız kalır. 4.3'teki "0 aralıkta değil ⇔ p(0) ≤ α" testi bunu ancak rastlantıyla yakalar. Spec ya göreli bir tolerans (ör. |s_b − τ̂| ≤ 1e-9·ölçek bağ sayılır) ya da p(0) ile aralığın aynı karşılaştırmalardan türetilmesini şart koşmalı.

### Ö3. İki yönlü *p*'nin tek yönlü kümeleri yazılmamış (Karar 4.2, s. 153–155)
"(1 + #{…}) / (1 + B)" kümenin içi boş bırakılmış. p_alt ve p_üst'ün hangisinin τ_b(τ₀) ≤ τ̂(τ₀), hangisinin ≥ olduğu, ve tanımsız çekimlerin pay sayısına nasıl girdiği yalnızca 4.3'teki cümleden çıkarılıyor. Formül açık yazılmalı:
p_üst(τ₀) = (1 + #{b : τ_b(τ₀) ≥ τ̂(τ₀) ya da b tanımsız}) / (1 + B); p_alt aynı, ≤ ile.

### Ö4. Ayrılma testinin istatistiği: işaretli mi, mutlak mı; ayrılma mı, yanıt oranı mı? (Karar 1.2, s. 35–36; 4.1.2, s. 311–315)
Karar 1.2: "iki grupta sonucu olanların oranı arasındaki fark" (yanıt oranı farkı). 4.1.2: "WWC tanımındaki … gruplar arası ayrılma farkı", "raporda görünen sayı ile sınanan sayı aynıdır". WWC tanımı (bölüm 3, s. 253) **mutlak değerdir**, yüzde puanıdır. Mutlak değer Karar 4'ün iki yönlü tanımıyla sınanırsa p_alt her zaman ~1, p = 2·P(|D_b| ≥ |D|) olur; doğru *p*'nin yaklaşık iki katı. Doğru olan: işaretli fark sınanır, mutlak değeri gösterilir. Bu durumda "görünen sayı = sınanan sayı" cümlesi tam doğru değildir; ölçek (oran ya da yüzde puanı) ve işaret yönü (ayrılma ya da yanıt) belirtilmeli. Not: n_T ve n_C sabit olduğundan istatistik gruptaki yanıt sayısının monoton işlevidir; hangi işaret seçilirse seçilsin iki yönlü *p* aynıdır, yeter ki işaretli olsun.

### Ö5. Sonuç türünün belirlenmesi tanımsız (4.1.5, s. 324–331; Karar 4.4, s. 171)
Sütunun "sayı" mı "0/1" mi olduğu kullanıcı seçimiyle mi, verinin aldığı değerlerle mi belirlenir? Yazılmamış. Veriden belirlenirse:
- Gözlenen değerleri yalnızca {0, 1} olan bir sayı sonucu (ör. hata sayısı, küçük örneklem) 0/1 sayılır ve güven aralığı kaybolur.
- Gözlenen değerleri {3, 4} olan bir puan "1/2 gibi başka iki değerli kod" sayılıp analizi durdurur.
- Bütün değerleri 0 olan bir 0/1 sütunu tek değerlidir; hangi türdür?
- "İkiden fazla seçenekli sonuç desteklenmez": 1–3 arası tam sayı puanı bir sayı sütunu mu, üç seçenekli bir sonuç mu?
Kullanıcı seçiyorsa: seçim ekranı, varsayılan ve tutarsızlık (0/1 seçilip 2 değeri girilmesi) iletisi yazılmalı. Ayrıca Excel mantıksal hücreleri (DOĞRU/YANLIŞ) 4.1.8'e göre "sayı olmayan" mıdır?
Karar 4.4'teki "0/1 ya da iki değerli sonuçta" ifadesi 4.1.5'teki daraltmayla çelişiyor (iki değerli başka kodlar artık analizi durduruyor).

### Ö6. Kimlik sütunu tanımsız; v0.3.0 dosyalarında yok (4.1.3, s. 319–322)
"Gruplar kimlik sütunuyla karşılaştırılır" diyor, ama hangi sütun olduğunu yazmıyor. Çekirdekte `kimlik_sutunu: Option<u32>` isteğe bağlıdır ve `bicim_surumu 2` ile (v0.3.0'dan sonra, 9f2567f) gelmiştir. Altın test dosyası v0.3.0'dır; orada kimlik sütunu yoktur. Kimlik sütunu yoksa ne yapılacağı (Satır no mu? satır sırası mı? analiz durur mu?) ve kimlik değerleri yinelenirse ne olacağı yazılmalı.

### Ö7. Sonuç sütununu eklemek için dosyayı düzenlemek, kılavuzun "Excel'de açıp kaydetmeyin" uyarısıyla çelişiyor (§1, s. 8; kılavuz §6)
Kılavuz: Excel dosyayı yeniden yazar, metin olarak saklanan tohum, a, M ve Parametreler'in biçimi bozulabilir. Analiz modu ise kullanıcının sonuç dosyasına sütun eklemesini bekliyor. Spec şunları söylemiyor: hangi sayfaya ve nereye eklenecek; Excel'de kaydedilmiş dosyanın "biçim denetiminden" geçip geçmeyeceği; Parametreler JSON'u Excel'de bozulursa ne olacağı; Analiz Parametreler'ine yazılan "sonuç dosyasının SHA-256'sı" (4.2) neyin özetidir (düzenlenmiş dosyanın; bu durumda arşivdeki özgünle eşleşmez). Ayrıca kılavuz §6.4 "farklı sürümde açılınca uyarır, o sürümün HTML'i gerekir" diyor; 4.1.3 "bütün eski biçim sürümleri desteklenir" diyor. Hangi sürüm farkının durdurduğu, hangisinin desteklendiği belirsiz.

### Ö8. Ön çekim: büyüklüğü, sıfır kabul durumu ve azami çekim yok (Karar 3.3, s. 120–124; Karar 5.4–5.5)
"Kısa bir ön çekim" kaç çekim ya da kaç kabul? Tanımsız. Bu sayı raporlanan kabul oranını, süre tahminini ve "ön çekimdeki farklı atama sayısını" (Karar 4.6) belirler, bit düzeyinde yeniden üretilebilirlik için de sabit olmalı. Atananlar sabitken koşullu kabul oranı çok küçük olabilir (V bütün listeden kurulur, A'ya koşullu kovaryans farklıdır). Ön çekim hiç kabul bulamazsa ne olur? Atamadaki 1.000.000 azami çekim gibi bir sınır analizde de var mı? Yazılmamış; şu an analiz sonsuza kadar sürebilir, tek koruma "10 dakikayı aşarsa onay".

### Ö9. r = 0 (a yok) durumu (Karar 3.1, s. 109–113; Karar 3.2)
Çekirdekte r = 0 ise `a = None` ve her çekim kabul edilir (`rerand.rs` 247–250). Spec her yerde "M ≤ a" ve "eşiğin altında olduğu doğrulanır" diyor. a yoksa referans dağılımı düz tabakalı rastgelelemedir, M denetimi atlanır; spec bunu söylemeli. Aksi hâlde uygulayıcı `None` ile karşılaştırmada hata verir ya da analizi durdurur.

### Ö10. Özet'te iki farklı "sonucu olan n" (4.2, s. 361 ve 372–398)
Özet satırı "Atanan ve sonucu olan kişi sayıları (gruplara göre)" der. Aynı sayfadaki "gruplara göre sonucu olan n" ise 4.2'nin son maddesine göre analiz örneğinden (düşen tabakalar hariç) gelir. Bir tabaka düştüğünde bu iki sayı farklıdır, ve o tabakanın öteki grubundaki sonucu olanlar ikisinin arasında kaybolur. Hangisinin nerede gösterileceği ve etiketleri yazılmalı. Aynı soru Karar 1.4 (analiz örneğinde denge SMD'si: bütün sonucu olanlar mı, düşen tabakalar hariç mi?) ve Ayrılma sayfası (bütün tabakalar) için de geçerli.

### Ö11. Tek kişilik grupta ortalama, koruma ilkesini bozar (4.2, s. 368–381)
Koruma ilkesinin gerekçesi: "tek kişilik bir hücrenin ortalaması o kişinin sonucudur". Ama Özet'te bir grupta analiz örneğinde 1 kişi kalırsa yalnızca SD ve g kaldırılıyor; grup ortalaması (Σ w_s ȳ_g,s) hâlâ veriliyor ve o tek kişinin sonucuna eşittir. Aynısı, analiz örneğinde tek tabaka kalıp o tabakanın bir grubunda tek kişi varsa da olur. Kural ya ortalamayı da kapsamalı ya da istisna açıkça kabul edilmeli.

### Ö12. Monte Carlo SE formülü yazılmamış (Karar 5.3, s. 196–198)
Hangi SE? p̂'ye mi α'ya mı dayanıyor; iki yönlü p = 2·min olduğundan SE = 2·√(p_k(1 − p_k)/B) mi (p_k küçük kuyruğun tahmini)? p = 1'e kırpıldığında ne yazılır? "|p − α| < 2·SE" cümlesi bu seçime bağlıdır. (Gerekçedeki sayı doğru: aşağıda D1.)

### Ö13. Analiz α'sı sonuca bakıldıktan sonra değiştirilebilir; Karar 5.1'in gerekçesiyle çelişiyor (Karar 4.4, Karar 5.1–5.2)
Gerekçe: "B'yi ya da tohumu değiştirip yeniden çalıştırmak, sonuca bakıp *p* seçmek olur." Ama α analiz ekranında seçiliyor ve B = 100/α. Kullanıcı 0,05 ile çalıştırıp sonra 0,01 ile yeniden çalıştırırsa farklı B ile farklı bir Monte Carlo *p* ve farklı aralık alır. Bloklar aynı tohumdan türediği için ilk 2.000 çekim ortak olabilir, ama *p* yine değişir. Spec'in seçimi olabilir; ama gerekçeyle tutarlılığı, ya da α'nın neden bu kapsamın dışında tutulduğu, yazılmalı. Kılavuz §3.3 için önerilen "Kullanıcının seçtiği tek şey analiz α'sıdır" cümlesi bu açığı görünür kılıyor.

---

## Küçük

- **K1. Aralığın uçları açık mı kapalı mı (Karar 4.3).** Bağlar her iki kuyrukta sayıldığı için τ₀ = t_b'de iki gösterge de 1'dir; {p > α} kümesi kapalı [t_(i), t_(j)] olur. Uygulayıcı için bir cümle yeter.
- **K2. Ulaşılabilir en küçük *p* (Karar 4.5, 4.6).** 2/(B + 1) yalnızca hiçbir çekim "her zaman uç" değilse doğru. Tanımsız çekimler ve c_b = 1, s_b ≥ τ̂ çekimleri bunu büyütür. Raporlanan değer hangisi? Aralığın bir yanının sınırsız olması da tam olarak (1 + #her zaman uç)/(1 + B) > α/2 koşuluna bağlıdır; Karar 4.6 bu koşulu yazmıyor.
- **K3. Tanımsız gözlenen atamada *p* verilmemesi (Boş tabaka kuralı 3–4).** Tanımsız çekimleri iki kuyrukta uç saymak koşulsuz olarak geçerlidir (Bonferroni ile 2·min de geçerli). Ama gözlenen tanımsızken *p* verilmeyip yalnızca tanımlıyken verilmesi, "tanımlı olduğuna koşullu" geçerliliği tam garanti etmez: P(p ≤ α | tanımlı) ≤ α / P(tanımlı). Pratikte P(tanımlı) ≈ 1; aşırı ayrılmalı küçük tasarımlarda bir not yeter.
- **K4. "Farklı atama sayısı" bellek kuralıyla çelişiyor (Karar 4.6, Karar 5.6).** Atamalar saklanmıyor; farklıları saymak için her atamanın bir özeti (karması) tutulmalı. Karma türü, çakışma ve "farklı"nın bütün atananlar üzerinden mi yoksa yalnızca sonucu olanlar üzerinden mi sayılacağı yazılmamış. Aralığın sınırlılığı için önemli olan ikincisi.
- **K5. M denetiminde kayan nokta (Karar 3.2).** Yeniden hesaplanan M, atamadaki hesaptan farklı toplama sırasıyla gelirse (çekirdekte `cekim_yap` ile `Kriter::m` farklı döngüler) M ≈ a sınırındaki bir atama denetimi 1 ulp ile geçemeyebilir. Ya aynı kod yolu ya bir tolerans belirtilmeli. Aynı not referans çekimlerinin kabulü için de geçerli (geçerliliği pratikte etkilemez).
- **K6. Hedges' g'de SD_p = 0.** Bütün sonuçlar eşitse g tanımsız (0/0 ya da b/0). Neden cümlesi yalnızca "n < 2" için tanımlı.
- **K7. Ağırlıklı ortalama yanında ağırlıksız SD (4.2).** Özet'te "ortalama" tabaka ağırlıklı, "standart sapma" ağırlıksız ve tabakalar arası farkı da içeriyor. WWC'ye uygun (düzeltilmemiş SD), ama "ortalama (SD)" diye yan yana okunursa yanıltıcı; etiket gerekir. 0/1'de verilen "oranlar" da ağırlıklı mı ağırlıksız mı, yazılmamış.
- **K8. WWC tablosunda 57 < genel ayrılma < 58 (bölüm 3, s. 291–297).** Komşu satırlar 57 (0.0) ve 58 (N/A). "Küçük olan sınır" N/A ile tanımsız. "%58–65 arasında yok" kuralı 57,4'ü kapsamıyor. Pratik etkisi yalnızca fark tam 0 olduğunda.
- **K9. Kılavuz güncelleme listesi eksik (4.4).** §3.2'nin son paragrafı "B düşürülebilir" diyor (Karar 5.1 ile çelişiyor) ve listede yok. §2.11'deki "%95 güven aralığı" ifadesi de α seçimiyle değişmeli; liste yalnızca *p* formülünü ve B'yi anıyor. §2.4'teki "atama sürecini birebir taklit eder" cümlesi atananlara koşullu olmayı söylemiyor.
- **K10. Kaynak gösterimi (Karar 2, s. 55).** w_s ve d'nin tanımı kılavuz §2.3'tedir, §2.6'da değil.
- **K11. "Bütün liste" (Karar 3.1).** V, eksik veri yöntemi "eksik satırlar dışarıda" iken dışarıda kalanlar hariç uygun kişilerin tabaka kovaryanslarıyla kurulur. "Bütün listenin" ifadesi bu kişileri de kapsıyor gibi okunabilir.
- **K12. Biçim.** Karar 4.4'ün son satırı (s. 171) maddenin içine değil madde düzeyine taşmış görünüyor. 4.3 listesinde "4.1 madde 5" iki ayrı satırda. "Randomizasyon dağılımı" sayfasında histogramın hangi değeri (s_b, yani τ₀ = 0'daki τ_b) ve hangi sınıf aralığı kuralıyla çizileceği yazılmamış. Ön çekimdeki blok düzeninde B'nin blok büyüklüğüne bölünmediği durumda son blok da tanımsız.

---

## Doğrulananlar (kısa)

- **D1. Monte Carlo SE ~%14.** B = 100/α, kuyruk başına beklenen sayı Bα/2 = 50. p = 2·p_k olduğundan SE(p) = 2√((α/2)(1 − α/2)/B) ≈ α·√2/10 ≈ 0,141·α. Doğru. (Tek kuyruk için olsaydı ~%10 olurdu.)
- **D2. Atananlara koşullu geçerlilik.** Çekirdekte her çekim tabaka içinde kısmi Fisher–Yates'tir (önceki sıradan sürse de her çekim düzgün dağılımlıdır); kabul yalnızca M(A, W) ≤ a'ya bağlıdır; V ve kontenjanlar çekimlerden önce sabitlenir (kontenjan eşitlik bozma ayrı akıştan). Bu yüzden A'ya koşullu W, kabul edilebilir W'ler üzerinde düzgündür. V'yi atananlardan yeniden hesaplamamak doğrudur. Ölçüt kodu v0.3.0'dan bu yana değişmemiş (`kriter.rs`, `strata.rs` farkı yok).
- **D3. Doğrusallık ve monotonluk.** T(W_b, ·) sabit tabaka kümesi için sonuçlarda doğrusaldır; düşen tabakalar yalnızca R ve W_b'ye bağlıdır, τ₀'a değil. τ̂(τ₀) = τ̂ − τ₀ çünkü T(W, W) = 1. c_b ∈ [−1, 1]; c_b < 1 için üst kuyruk göstergesi τ₀'da artan, alt kuyruk azalan; {p > α} bir aralıktır. Eşit kuyruklu aralığın kapsaması ≥ 1 − α. Gözlenende düşen bir tabaka b'de dahil olursa c_b'ye katkısı 0'dır; doğrusallık bozulmaz.
- **D4. Ağırlıklar ve boş tabaka.** m_s tasarımla sabit; düşen tabakalarla yeniden ölçekleme istatistiği W ve R'nin bir işlevi olarak bırakır; test geçerli. Tasarım her tabakada iki grupta en az bir atanan kişi garanti eder (kılavuz §2.6 adım 4).
- **D5. Süre tablosu.** B/pₐ × 44 µs hesapları tutarlı (ör. 10⁸ × 44 µs ≈ 73 dk). Gerçek koşullu kabul oranı farklıysa tablo kayar; spec bunu ön çekimle ele alıyor.
- **D6. Ulaşılabilir en küçük p = 2/(B + 1)** (her zaman uç çekim yoksa); p(0) ≤ α ⇔ 0 ∉ aralık tanımdan gelir.
