# v0.5.0 analiz modu: tasarım

Kayıt: 18 Aralık 2026 · Durum: **tasarım sürüyor** (yalnızca belge; uygulama yok) · Yol haritası:
`docs/v100-yol-haritasi.md`

## 1. Amaç

Deney bitince araştırmacı sonuç dosyasına bir sonuç sütunu ekler. Analiz modu atamayı yeniden üretir ve atamadaki
ölçütün aynısını kullanan bir randomizasyon testiyle etkiyi, *p* değerini ve güven aralığını verir.

- **Kaynaklar:** `docs/kilavuz.md` §2.6, §2.11 ve §3; `docs/plan.md`, "Deney sonrası analiz: randomizasyon testi"
  bölümü.
- **`docs/plan.md`'deki taslak kararların yerini bu belgedeki kararlar alır:**
  - Ayrılanlar için Fisher karşılaştırması kalkar (Karar 1).
  - "Kovaryat ayarlı istatistik v2 adayıdır" ifadesi kalkar (Karar 2).
- **Süre ölçüsü:** tarayıcıda (wasm) bir çekim yaklaşık 44 µs sürer. Ölçüm 1.000 kişilik `buyuk-1000` ile
  yapıldı (`docs/faz1-performans.md`).

## 2. Yöntem kararları

### Karar 1 — Ayrılan katılımcılar ve eksik sonuçlar (KARAR VERİLDİ, proje sahibi, 18 Aralık 2026)

**Seçilen: A, değişikliklerle.** Analiz yalnızca sonucu olanlarla yapılır, ayrılma raporlanır.

Reddedilenler:
- **B (Lee sınırları):** v1.0'da yok. Gerekçe (proje sahibi): başka bir etkiyi, yani her durumda kalanlarınkini
  ölçer; tek yönlülük varsayımı ister; belirsizliği tasarıma dayalı olarak verilemez.
- **C (eksikleri doldurma)** ve **D (ayrılma varsa analizi durdurma)**.

Kurallar:

1. **Referans dağılımı özgün tasarımdan gelir.** Kuralın tamamı Karar 3'teki "Referans dağılımı kuralı"dır. O
   kural bütün atanan kişilerle kurulur. İstatistik yalnızca sonucu olanlar üzerinden hesaplanır. Yalnızca analiz
   edilen kişilerle yeniden rastgeleleme yapılmaz.
2. **Ayrılma oranları aynı randomizasyon testiyle karşılaştırılır.** İstatistik, iki grupta sonucu olanların
   oranı arasındaki farktır. Referans dağılımı 1. maddedeki atamalardır. Fisher testi kullanılmaz.
3. **WWC ayrılma standardı.** Rapor genel ayrılma oranını ve gruplar arası ayrılma farkını verir. Bu iki orana
   göre ayrılmayı iyimser ve temkinli sınırların her biriyle ayrı ayrı "düşük" ya da "yüksek" diye sınıflandırır
   (bölüm 3).
4. **Analiz örneğinde başlangıç dengesi.** Ayrılma varsa mevcut denge raporu (SMD) yalnızca sonucu olanlar için
   yeniden üretilir ve atamadaki dengeyle yan yana gösterilir.
5. **Çıktıda açık ifade** (yer tutucu metin; pilot sonrası kesinleşir):
   - Test, "müdahale ne sonucu ne de ayrılmayı etkiledi" birleşik sıfır hipotezini sınar.
   - Güven aralığı, sabit etki ve müdahaleden bağımsız ayrılma varsayımına dayanır.
6. **Bir tabakada bir grubun hiç sonucu yoksa:** Karar 2'deki boş tabaka kuralı uygulanır.

### Karar 2 — Test istatistiği (KARAR VERİLDİ, proje sahibi, 18 Aralık 2026)

**Seçilen: B, tabaka ağırlıklı fark.**

    τ̂ = Σ_s w_s · (ȳ_T,s − ȳ_C,s),   w_s = m_s / m

- **Ortalamalar:** ȳ_T,s ve ȳ_C,s, s tabakasında sonucu olan deney ve kontrol katılımcılarının ortalamasıdır.
- **Ağırlıklar:** m_s, s tabakasında atanan kişi sayısıdır; m bütün tabakaların toplamıdır. Ağırlıklar denge
  ölçütündekiyle aynıdır (`docs/kilavuz.md` §2.6). Sonucu olan kişi sayısı ağırlık olarak kullanılmaz.

Gerekçe (proje sahibi):
- Ayrılma yoksa iki ağırlıklandırma aynı sonucu verir.
- Ayrılma tabakaya göre değişirse özgün bileşim korunur. Tahmin, bütün atanan örneğe karşılık gelir. Bunun
  varsayımı, her tabakada ve grupta ayrılanların kalanlara benzemesidir.
- m_s tasarımla sabittir, bu yüzden testin geçerliliği etkilenmez.
- Tabakasız atamada ham farkla (A) aynı sonucu verir.

**Kovaryat düzeltmeli istatistik (C) v1.0'ın kapsamı dışındadır.** Gerekçe ve kaynak: Li, X. ve Ding, P. (2020).
Rerandomization and regression adjustment. *Journal of the Royal Statistical Society: Series B*, 82(1), 241–268.
Yeniden rastgeleleme ile regresyon düzeltmesinin birlikte kullanımı ayrı bir çıkarım kuramı ister. Bu kuram, ayrı
bir doğrulama ve açıklama yükü getirir.

İstatistik araç tarafından sabittir. Kullanıcı sonuçları gördükten sonra istatistik seçemez.

**Boş tabaka kuralı (KARAR VERİLDİ, proje sahibi, 18 Aralık 2026).**

1. Bir atamada bir tabakadaki gruplardan birinin hiç sonucu yoksa o tabaka τ̂'nın hesabından çıkar. Kalan
   tabakaların m_s ağırlıkları, toplamları 1 olacak biçimde yeniden ölçeklenir.
2. Kural gözlenen atamaya da referans dağılımındaki her atamaya da aynen uygulanır. Sonucu olan kişiler kümesi
   sıfır hipotezi altında sabittir; ancak her atamada bu kişilerin gruplara dağılışı değişir. Bu yüzden düşen
   tabakalar atamadan atamaya değişebilir.
3. Referans dağılımında istatistiğin tanımsız kaldığı atamalar (bütün tabakalar düştü) "en az gözlenen kadar uç"
   sayılır ve sayıları raporlanır.
4. Gözlenen atamada istatistik tanımsızsa etki ve *p* verilmez, yalnızca ayrılma raporu verilir.
5. Aynı kural güven aralığında da geçerlidir (Karar 4).
6. Rapor şunları yazar:
   - düşen tabakalar;
   - bu tabakalarda atanan ve sonucu olan kişi sayıları;
   - atanan örneğin yüzde kaçının hesap dışında kaldığı.

**Tasarımda tek kişilik ya da çok küçük tabakalar** (proje sahibinin sorusu; kaynak `docs/kilavuz.md` §2.6):
- N_s × min(n_T, n_C) / N < 1 olan tabakalar, yani küçük gruba orantılı olarak bir kişi bile düşmeyecek tabakalar,
  "Az kişili seçenekler" tabakasında birleşir. Bu tabaka da küçükse en küçük normal tabakayla birleşir.
- Paylaştırmadan sonra bir tabakada gruplardan biri 0 kalırsa o tabaka küçük sayılır ve birleştirme yinelenir
  (§2.6, adım 4).
- Tek tabaka kalırsa tabakalama devre dışı kalır.
- **Sonuç:** Tasarım, her tabakada iki grupta da en az bir atanan kişi olmasını güvence eder. Ayrılma olmadan bir
  grubu boş kalan tabaka oluşamaz. Boş tabakalar yalnızca ayrılmadan doğar.
- Kural, ölçütün ele alışıyla tutarlıdır: ölçüt de her tabakada iki grubun dolu olduğu birleştirilmiş tabakalarla
  çalışır. Analiz bu birleştirilmiş tabakaları ve m_s'leri Parametreler'deki `plan`'dan okur.

### Karar 3 — Atanmayan kişiler varken tahmin edilen etki (KARAR VERİLDİ, proje sahibi, 18 Aralık 2026)

**Seçilen: A, atananlara koşullu.** Seçilmeyenler:
- **B (bütün listeyle yeniden çekmek):** uygulanamaz. Bir çekimde atanmamış biri bir gruba düşebilir, ama
  atanmayanların sonucu yoktur.
- **C'nin listeye genelleme cümlesi:** reddedildi (aşağıda 4. madde).

**Referans dağılımı kuralı** (Karar 1 ve Karar 3'ün tek kuralı):

1. **Kimin atandığı gözlenen hâliyle sabittir.** Referans dağılımındaki her atamada yalnızca atanan kişiler, kendi
   tabakalarında ve gözlenen grup sayılarıyla (n_T,s, n_C,s) deney ve kontrol arasında yeniden bölünür.
   - Ölçüt tasarımdakinin aynısıdır: aynı V, yani bütün listenin tabaka kovaryanslarıyla kurulmuş V. V atananlardan
     yeniden hesaplanmaz.
   - Aynı eşik (a), aynı birleştirilmiş tabakalar ve aynı m_s kullanılır. Hepsi Parametreler'deki makine
     JSON'undan okunur.
   - Bir atama, M ≤ a ise referans dağılımına girer.
   - m = N olduğunda (atanmayan yok) kural, tam tasarımla yeniden rastgelelemenin aynısıdır.
   - Geçerlilik: atama tek bir çekimdir. Kimin atanacağı ile hangi gruba gireceği birlikte çekilir ve kabul
     yalnızca M ≤ a'ya bağlıdır. Bu yüzden atananlar sabitken her kabul edilebilir grup dağılımı eşit
     olasılıklıdır.
2. **Denetim.** Gözlenen atamanın M değeri bu V ile yeniden hesaplanır ve eşiğin altında olduğu doğrulanır. Değilse
   analiz durur ve nedenini yazar: dosya ile tasarım uyuşmuyor.
3. **Koşullu kabul oranı.** Atananlar sabitken kabul oranı pₐ'dan sapabilir.
   - Analiz önce kısa bir ön çekimle bu oranı ölçer.
   - Süre tahmini bu orandan yapılır.
   - Oran raporda yazar.
   - Süre sınırı Karar 5'tedir.
4. **Rapor dili** (yer tutucu; pilot sonrası kesinleşir):
   - Önce tasarımı betimleyen cümle: "Listedeki N kişiden m kişi, her tabakada rastgele seçilerek atandı."
   - Sonra: "Tahmin edilen etki atanan (ve sonucu olan) kişiler içindir."
   - Listeye genelleme ya da "yansız" iddiası yoktur. Gerekçeler:
     - Aralık, listeden örnekleme belirsizliğini kapsamaz.
     - Yeniden rastgelelemede yansızlık, eşit grup büyüklüğü ve simetrik ölçüt koşuluna bağlıdır (Morgan ve
       Rubin, 2012).
     - Ayrılma ek bir varsayım getirir.

### Karar 4 — Güven aralığı (KARAR VERİLDİ, proje sahibi, 18 Aralık 2026)

**Seçilen: B, eşit kuyruklu ters çevirme.** Seçilmeyenler:
- **A, simetrik ters çevirme:** kabul kümesi tek parça olmayabilir.
- **C, Welch t aralığı:** tasarıma dayanmaz.

Welch t karşılaştırma notu da çıktıda yer almaz.

1. **Hesap.** Sabit etki varsayımı altında τ₀ için sonuçlar Y − τ₀·W'ya kaydırılır.
   - Her referans ataması b için tek yönlü karşılaştırmalar τ₀'ın doğrusal işlevidir:
     τ_b(τ₀) = s_b − τ₀·c_b ve τ̂(τ₀) = τ̂ − τ₀.
     - s_b: b ataması altında gözlenen Y ile hesaplanan istatistik.
     - c_b: aynı istatistiğin gözlenen grup göstergesine (W) uygulanmış hâli.
   - Bu yüzden her b bir eşik değeri verir. Tek yönlü *p* değerleri τ₀ ile tek yönde değişir.
   - Aralığın sınırları eşikler sıralanarak kesin bulunur. İkiye bölme ya da ızgara taraması kullanılmaz.
   - Bütün τ₀'lar için aynı saklı B atama kullanılır. Saklanması gereken, atamaların kendisi değil, her b için
     (s_b, c_b) ve boş tabaka bilgisidir.
   - Hangi tabakanın düşeceği τ₀'a bağlı değildir. Bu yüzden boş tabaka kuralı doğrusallığı bozmaz.
2. ***p* değeri (yalnızca analiz modu).**
   - p_alt(τ₀) ve p_üst(τ₀) iki tek yönlü randomizasyon *p* değeridir. Pay ve paydada 1 eklenir:
     (1 + #{…}) / (1 + B).
   - **Tek işlev:** p(τ₀) = min(1, 2 × min(p_alt(τ₀), p_üst(τ₀))).
   - Kılavuz §2.11'deki mutlak değerli formülün yerine bu gelir. Denge tablosundaki *p* değerleri değişmez.
3. **Tutarlılık.**
   - Aralık = { τ₀ : p(τ₀) > α }.
   - Test kararı: p(0) ≤ α ise "anlamlı".
   - Eşitlik ve bağ kuralı ikisinde aynıdır: "en az gözlenen kadar uç", ≥ ve ≤ ile sayılır. Tanımsız atamalar
     (bütün tabakalar düştü) her iki yönde de "uç" sayılır.
   - Testler:
     - Küçük sentetik verilerde kesin yöntem sık bir ızgara taramasıyla karşılaştırılır.
     - Rastgele durumlarda "0 aralıkta değil ⇔ p(0) ≤ α" denkliği denetlenir. Bağlı istatistik ve boş tabaka
       durumları da bu denetime girer.
4. **Düzey.** Aralık %100(1 − α) düzeyindedir. Buradaki α analizin kendi α'sıdır.
   - Denge tablosunun α'sı değildir; o, başlangıç farkları içindir.
   - Analiz α'sı analiz ekranında seçilir: 0,05, 0,01 ya da 0,001; varsayılan 0,05.
   - α çıktıya yazılır. 0,05 değilse analiz dosyasının adı, sonuç dosyasındaki gibi `-alfa-0.01` /
     `-alfa-0.001` ekini alır.
   0/1 ya da iki değerli sonuçta güven aralığı verilmez (4.1, madde 5).
5. **B'nin alt sınırı (Karar 5'e girdi):** ulaşılabilir en küçük *p* 2/(B + 1)'dir. B α'ya bağlanır; kabaca kuyruk
   başına en az ~50 atama gerekir.
6. **Sınırsız aralık.** Kabul edilebilir farklı atama sayısı çok küçükse aralık bir ya da iki yanda sınırsız
   olabilir. Analiz şunları raporlar:
   - ön çekimdeki ve B atamadaki farklı atama sayısını;
   - ulaşılabilir en küçük *p*'yi.

   Sınırsız bir sınır sayı gibi gösterilmez; yerine bir açıklama cümlesi yazılır (yer tutucu metin).

### Karar 5 — B ve süre (KARAR VERİLDİ, proje sahibi, 18 Aralık 2026)

**Seçilen: B, değişikliklerle.** Reddedilenler:
- **A, sabit B = 2.000:** α < 0,05'te en küçük ulaşılabilir *p* yetersiz kalır.
- **C, ardışık durdurma:** kesin aralık bütün B'yi ister.

1. **B, analiz α'sından belirlenir.**
   - Formül B = 100/α: α = 0,05 → 2.000; 0,01 → 10.000; 0,001 → 100.000.
   - Arayüzde B seçeneği yoktur; kullanıcı B'yi değiştiremez.
   - Gerekçe (proje sahibi): kuyruk başına ~50 atamada *p*'nin Monte Carlo hatası α'nın ~%14'üdür. B'yi ya da
     tohumu değiştirip yeniden çalıştırmak, sonuca bakıp *p* seçmek olur.
2. **Analiz tohumu kullanıcıdan alınmaz.**
   - Atama tohumundan sabit bir etiketle belirlenimci olarak türetilir (`tohum.rs`'teki akış türetme düzeni).
   - Tohum, B ve sürüm çıktıya yazılır.
   - Aynı dosya, aynı analiz α'sı ve aynı sürüm her zaman bit düzeyinde aynı sonucu verir.
3. **Monte Carlo belirsizliği.**
   - Rapor *p*'nin Monte Carlo standart hatasını (SE) yazar.
   - |p − α| < 2·SE ise kararın bu belirsizliğe duyarlı olduğunu söyleyen bir cümle eklenir (yer tutucu).
4. **Paralel çalışma.**
   - Blok büyüklüğü sabittir; çekirdek sayısına bağlı değildir.
   - i. blok, (analiz tohumu, i)'den türeyen akışla, sabit sayıda kabul edilmiş atama üretene kadar çeker.
   - Bloklar indeks sırasıyla birleştirilir.
   - Ön çekim aynı blok düzenini kullanır, ama kendi etiketli akışıyla çeker (4.1, madde 4).
   - Test: 1, 2, 3 ve 8 işçiyle sonuçlar bit düzeyinde aynıdır.
5. **Süre.**
   - Ön çekimden (Karar 3) sonra süre tahmini gösterilir.
   - Tahmin 10 dakikayı aşarsa kullanıcı onay vermeden çalışma başlamaz.
   - İlerleme çubuğu ve iptal düğmesi olur.
   - Sekme kapanırsa çalışmanın iptal olacağı yazılır.
   - Çalışırken ekran kilidi (Screen Wake Lock) istenir. API yoksa ya da izin verilmezse çalışma yine sürer.
   - Edge'de arka plan sekmesindeki işçilerin yavaşlayıp yavaşlamadığı denenir; sonuç raporlanır.
   - Tahmini süreler, tek çekirdekte ve 1.000 kişide çekim başına ≈ 44 µs ile (`docs/faz1-performans.md`):

     | Analiz α (B) | pₐ = 0,05 | pₐ = 0,01 | pₐ = 0,001 |
     |---|---|---|---|
     | 0,05 (2.000) | 2 sn | 9 sn | 1,5 dk |
     | 0,01 (10.000) | 9 sn | 45 sn | 7 dk |
     | 0,001 (100.000) | 1,5 dk | 7 dk | ~73 dk |

     Süre kişi sayısıyla yaklaşık doğrusal artar. Çekirdek sayısıyla yaklaşık bölünür.
6. **Bellek.**
   - Her atama için yalnızca gereken sayılar saklanır: Karar 4'teki s_b ve c_b, ayrılma istatistiği, boş tabaka
     bilgisi.
   - Atamalar bit dizisi olarak saklanmaz; `docs/plan.md`'deki bu adım çıkarıldı.
   - R doğrulaması için atamaları dosyaya yazan bir **test modu** vardır. Bu mod üründe yer almaz.
7. **Analiz α seçenekleri:** 0,05 / 0,01 / 0,001, varsayılan 0,05 (proje sahibi onayı).

## 3. WWC ayrılma sınırları (Karar 1, madde 3)

**Kaynak.** What Works Clearinghouse, *Procedures and Standards Handbook, Version 5.0*, WWC 2022008, U.S.
Department of Education, IES/NCEE. Ağustos 2022, Aralık 2022'de gözden geçirildi. Appendix C, **Table C.1**,
s. 150–151 (PDF'in 158–159. sayfaları). Tablonun başlığı: "Highest differential attrition rate for a sample to
maintain low attrition, by overall attrition rate, under cautious and optimistic assumptions".

- **Dosya:** https://ies.ed.gov/ncee/WWC/Docs/referenceresources/Final_WWC-HandbookVer5_0-0-508.pdf. Bu, WWC el
  kitapları sayfasının (https://ies.ed.gov/ncee/wwc/Handbooks) bağlantı verdiği dosyadır. 19 Aralık 2026'da
  indirildi.
  - PDF'in değiştirilme tarihi: 8 Aralık 2022.
  - SHA-256: `e603da1684993273e8cc3a4f7ebd76060261ef61107b8db9776c99efcfaf07ea`.
- **Doğrulama:** 66 satırın hepsi sayfaların görüntüsünden (pdftoppm, 220 dpi) gözle okundu. Ayrıca PDF metniyle
  karşılaştırıldı.
- **Uyarı, ayrı dosya:** Aynı sürümün Ağustos 2022 tarihli dosyası, `…HandbookVer5.0-0-508.pdf` adresinde, hâlâ
  yayında.
  - SHA-256: `779e8aeff9f09cbb87922869b7f6176021780d0bae3a7fae9c969dedc567bd62`.
  - Değiştirilme tarihi: 9 Ağustos 2022.
  - Bu dosyada iyimser sınır, genel ayrılma 22, 23, 44 ve 45 için 10.9, 10.8, 7.0 ve 6.7 olarak basılı. Bu bir
    metin çıkarımı hatası değil; sayfa görüntüsünde de böyle görünüyor. Aralık 2022 dosyası bu dört değeri 9.7,
    9.5, 5.1 ve 4.9 olarak veriyor.
  - Kaynak olarak yalnızca Aralık 2022 dosyası kullanılır.

**Tanımlar** (el kitabı, Chapter III, s. 39–40):
- **Genel ayrılma:** rastgele atanan birimlerden sonucu gözlenmeyenlerin yüzdesi.
- **Gruplar arası ayrılma:** iki grubun ayrılma oranları arasındaki farkın mutlak değeri, yüzde puanı olarak.
- **Doldurulmuş sonuçlar:** ayrılma sayılır.
- **Yüksek ayrılma:** olası yanlılık ≥ 0,05 standart sapma.

**Sınır seçimi.** El kitabına göre sınırı inceleme ekibi seçer. İyimser sınır, ayrılmanın müdahaleyle ilgisinin
düşük olduğu durumlar içindir. "If review teams find that they cannot defensibly choose between optimistic and
cautious assumptions, they should articulate this and should use the cautious assumptions." (s. 40). Equiset iki
sınıflandırmayı da verir; seçim araştırmacınındır.

**Tablo C.1.** Genel ayrılma yüzde olarak, sınırlar yüzde puanı olarak verilir. "N/A": genel ayrılma %58 ya da
üzerindeyse temkinli sınırda hiçbir fark "düşük" sayılmaz.

| Genel | Temkinli | İyimser |   | Genel | Temkinli | İyimser |   | Genel | Temkinli | İyimser |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 5.7 | 10.0 | | 22 | 5.2 | 9.7 | | 44 | 2.0 | 5.1 |
| 1 | 5.8 | 10.1 | | 23 | 5.1 | 9.5 | | 45 | 1.8 | 4.9 |
| 2 | 5.9 | 10.2 | | 24 | 4.9 | 9.4 | | 46 | 1.6 | 4.6 |
| 3 | 5.9 | 10.3 | | 25 | 4.8 | 9.2 | | 47 | 1.5 | 4.4 |
| 4 | 6.0 | 10.4 | | 26 | 4.7 | 9.0 | | 48 | 1.3 | 4.2 |
| 5 | 6.1 | 10.5 | | 27 | 4.5 | 8.8 | | 49 | 1.2 | 3.9 |
| 6 | 6.2 | 10.7 | | 28 | 4.4 | 8.6 | | 50 | 1.0 | 3.7 |
| 7 | 6.3 | 10.8 | | 29 | 4.3 | 8.4 | | 51 | 0.9 | 3.5 |
| 8 | 6.3 | 10.9 | | 30 | 4.1 | 8.2 | | 52 | 0.7 | 3.2 |
| 9 | 6.3 | 10.9 | | 31 | 4.0 | 8.0 | | 53 | 0.6 | 3.0 |
| 10 | 6.3 | 10.9 | | 32 | 3.8 | 7.8 | | 54 | 0.4 | 2.8 |
| 11 | 6.2 | 10.9 | | 33 | 3.6 | 7.6 | | 55 | 0.3 | 2.6 |
| 12 | 6.2 | 10.9 | | 34 | 3.5 | 7.4 | | 56 | 0.2 | 2.3 |
| 13 | 6.1 | 10.8 | | 35 | 3.3 | 7.2 | | 57 | 0.0 | 2.1 |
| 14 | 6.0 | 10.8 | | 36 | 3.2 | 7.0 | | 58 | N/A | 1.9 |
| 15 | 5.9 | 10.7 | | 37 | 3.1 | 6.7 | | 59 | N/A | 1.6 |
| 16 | 5.9 | 10.6 | | 38 | 2.9 | 6.5 | | 60 | N/A | 1.4 |
| 17 | 5.8 | 10.5 | | 39 | 2.8 | 6.3 | | 61 | N/A | 1.1 |
| 18 | 5.7 | 10.3 | | 40 | 2.6 | 6.0 | | 62 | N/A | 0.9 |
| 19 | 5.5 | 10.2 | | 41 | 2.5 | 5.8 | | 63 | N/A | 0.7 |
| 20 | 5.4 | 10.0 | | 42 | 2.3 | 5.6 | | 64 | N/A | 0.5 |
| 21 | 5.3 | 9.9 | | 43 | 2.1 | 5.3 | | 65 | N/A | 0.3 |

**Uygulama kuralları (KARAR VERİLDİ, proje sahibi, 18 Aralık 2026):**
- **Tam sayı olmayan genel ayrılma:** iki komşu satırdan sınırı küçük olan kullanılır. Gerekçe: sınır her yerde
  azalmaz. İlk satırlarda (yaklaşık 0–10) artar, sonra azalır. Kural sınırın yönüne dayanmadığı için her yerde
  geçerlidir ve "düşük ayrılma" kararını hiçbir zaman yuvarlamaya bırakmaz.
- **Karşılaştırma:** gruplar arası ayrılma yuvarlanmadan sınırla karşılaştırılır. Sınıra eşit ya da altındaysa
  ayrılma düşük sayılır.
- **Temkinli sınırın olmadığı aralık:** temkinli sınır %58–65 arasında yoktur. Bu aralıktaki ayrılma temkinli
  sınıra göre yüksek sayılır. %65'in üstü iki sınıra göre de yüksektir.
- **Koddaki yeri:** tablo kodda tek bir veri bloğu olarak durur. Yanında kaynağı yazılır: sürüm (5.0, Aralık 2022
  gözden geçirmesi), tablo numarası (C.1), sayfa (150–151) ve PDF'in SHA-256 özeti.

## 4. Tutarlılık gözden geçirmesi (19 Aralık 2026)

### 4.1 Açık konular 1–8 (KARAR VERİLDİ, proje sahibi, 19 Aralık 2026)

1. **Tahmin edilen etki: rapor iki katmanı ayrı söyler** (yer tutucu metin).
   - (a) Sonucu olanlar için tahmin; tabakalar atamadaki paylarıyla ağırlıklandırılmıştır.
   - (b) Ayrılanlar her tabakada ve grupta kalanlara benziyorsa bu, bütün atanan örneğin etkisidir.

   Karar 2'nin gerekçesi ile Karar 3'ün rapor dili bu iki katmanla okunur.
2. **Ayrılma testi** (Karar 1, madde 2'yi tamamlar).
   - İstatistik, WWC tanımındaki ağırlıksız gruplar arası ayrılma farkıdır. Raporda görünen sayı ile sınanan sayı
     aynıdır.
   - Analizin referans atamaları kullanılır; ek çekim yapılmaz. Bütün tabakalar dahildir, bu yüzden istatistik
     hiçbir atamada tanımsız kalmaz.
   - *p*, Karar 4'teki iki yönlü tanımla hesaplanır.
   - "Anlamlı" etiketi yoktur; yargı WWC sınıflandırmasından gelir.
3. **Denetim sırası:** biçim ve sürüm denetimi → atamanın yeniden üretilmesi → M denetimi (Karar 3, madde 2).
   Biri tutmazsa analiz durur ve nedenini yazar.
   - Gruplar, satır sırasıyla değil kimlik sütunuyla karşılaştırılır.
   - Satır eksik ya da fazlaysa ileti şunu söyler: "Ayrılan kişinin satırını silmeyin, sonuç hücresini boş
     bırakın."
   - Bütün eski biçim sürümleri desteklenir, v0.3.0 dahil. Altın test: v0.3.0 ile üretilmiş bir dosyanın analizi.
4. **Ön çekim** ayrı bir akışla yapılır. Kabul edilen atamaları B'ye sayılmaz.
5. **Sonuç türü:** sayı sütunu ve 0/1 sütunu.
   - İki değerli sonuç **yalnızca 0/1**'dir; 1, olayın gerçekleştiğini gösterir (proje sahibi, 19 Aralık 2026).
     - Evet/Hayır metni ve 1/2 gibi başka iki değerli kodlar analizi durdurur. İleti, sütunu 0/1'e çevirmeyi ister
       (yer tutucu).
   - 0/1 sonuçta test ve fark verilir. Fark "oranlar arasındaki fark" olarak etiketlenir.
   - 0/1 sonuçta güven aralığı verilmez. Gerekçe cümlesi (yer tutucu): sabit etki varsayımı evet/hayır sonuçta
     sağlanamaz.
   - İkiden fazla seçenekli sonuç desteklenmez; ileti bunu söyler.
6. **Her çalıştırmada tek sonuç sütunu.**
   - Analiz tohumu yalnızca atama tohumundan türetilir; sütun adı türetmeye katılmaz. Böylece aynı dosyadaki bütün
     sonuçlar aynı atamaları kullanır.
   - Raporda çoklu karşılaştırma uyarısı yer alır (yer tutucu metin).
7. **Çıktı ayrı bir Excel dosyasıdır; sonuç dosyası değiştirilmez.**
   - Analiz dosyasında kişi düzeyinde satır yoktur (ad yok, kimlik yok); yalnızca toplamlar vardır.
   - **Dosya adı** (kesin kural, proje sahibi, 19 Aralık 2026):
     - Sonuç dosyasının kökü aracın kendi yazdığı `-alfa-X` ekiyle bitiyorsa bu ek atılır. Gerekçe: denge α'sı
       atamayı etkilemez; α'sı farklı sonuç dosyaları aynı analizi verir.
     - Kökten sonra `-analiz-<sütun adı, güvenli karakterlere çevrilmiş>` gelir.
     - Analiz α'sı 0,05 değilse sona `-alfa-X` eki eklenir.
     - Örnek: `calisma-alfa-0.01.xlsx` → `calisma-analiz-kaygi-alfa-0.001.xlsx`.
     - Kullanıcı dosyayı yeniden adlandırmışsa ve ek tam aracın biçiminde olsa da sonda değilse, ada dokunulmaz.
     - Testler üç durumu kapsar: ek var, ek yok, ek ortada.
   - Ekranda kısa bir özet de gösterilir.
   - Sayfa yapısı önerisi aşağıdadır (4.2).
8. **Eksik sayılan tek şey boş hücredir.**
   - Sonuç sütununda sayı olmayan her değer (yok, NA, -, metin olarak yazılmış sayı) analizi durdurur.
   - Sorunlu hücreler kimlik ve değerle listelenir: en fazla 20 hücre, kalanların yalnızca sayısı.
9. **Atanmayan kişide sonuç değeri** (proje sahibi, 19 Aralık 2026).
   - Analiz durmaz ve bu değerler kullanılmaz.
   - Ekranda ve Özet'te şu cümle yazar (yer tutucu): "Atanmayan N kişinin sonuç değeri var; analize katılmadı. Bu
     beklenmiyorsa veri girişini kontrol edin."
   - Gerekçe: son test çoğu zaman bütün sınıfa uygulanır.

### 4.2 Analiz dosyasının sayfa yapısı (ONAYLANDI, proje sahibi, 19 Aralık 2026)

| Sayfa | İçerik |
|---|---|
| **Özet** | Sonuç sütunu; analiz α'sı. Atanan ve sonucu olan kişi sayıları (gruplara göre). Etki (ya da oran farkı), *p*, Monte Carlo SE, güven aralığı (ya da neden verilmediği). Varsayım ve yorum cümleleri: Karar 1 madde 5, 4.1 madde 1, çoklu karşılaştırma uyarısı. |
| **Ayrılma** | Genel ayrılma ve gruplar arası ayrılma farkı. WWC sınıflandırması, iki sınırla. Ayrılma testinin *p*'si. Gruplara göre atanan ve sonucu olan kişi sayıları. |
| **Analiz örneğinde denge** | Ayrılma varsa: her denge bilgisi için atamadaki SMD ile sonucu olanlardaki SMD yan yana. |
| **Tabakalar** | Her tabaka için m_s, w_s, gruplara göre atanan ve sonucu olan sayısı, düşen tabakalar. |
| **Randomizasyon dağılımı** | Histogramın sınıf aralıkları ve sıklıkları (toplu sayılar). |
| **Parametreler** | Makine JSON'u, sabit ASCII anahtarlarla. İçerik: sonuç dosyasının SHA-256'sı, sürüm, analiz tohumu, B, α, ön çekimdeki kabul oranı, farklı atama sayısı, ulaşılabilir en küçük *p*, tanımsız atama sayısı, süre. |

**Koruma ilkesi** (proje sahibi, 19 Aralık 2026): sonuç değerlerinden hesaplanan her istatistik yalnızca grup ve
bütün örnek düzeyinde verilir; tabaka ya da tabaka × grup düzeyinde verilmez. Örneğin "Tabakalar" sayfasında yalnızca
kişi sayıları ve ağırlıklar bulunur, çünkü tek kişilik bir hücrenin ortalaması o kişinin sonucudur.

**Özet'te gruplara göre** (proje sahibi, 19 Aralık 2026):
- sonucu olan kişi sayısı (n);
- tabaka ağırlıklı ortalama, Σ_s w_s · ȳ_g,s. Ağırlıklar Karar 2'deki gibidir; boş tabaka kuralıyla yeniden
  ölçeklenir. Böylece iki grubun ortalamaları arasındaki fark τ̂'ya tam eşittir.
- standart sapma: gruptaki sonucu olanların ağırlıksız örneklem standart sapması (n − 1 paydalı);
- Hedges' g, aşağıdaki formülle. g için aralık verilmez.

İstisnalar:
- 0/1 sonuçta oranlar verilir, g verilmez.
- Bir grupta sonucu olan kişi 2'den azsa standart sapma ve g verilmez; nedeni yazar.

**Hedges' g.** Kaynak: WWC *Procedures and Standards Handbook, Version 5.0* (Aralık 2022 dosyası; bölüm 3'teki
SHA-256), Appendix E, "General effect size formulas", s. 162–163 (PDF'in 170–171. sayfaları), denklemler E.1–E.4:

    g = ω · b / SD_p                                        [E.1]
    SD_p = √( ((n_i − 1)·SD_i² + (n_c − 1)·SD_c²) / (n_i + n_c − 2) )   [E.2]
    ω = 1 − 3 / (4·df − 1)                                  [E.3]
    df = N − 2,  N = n_i + n_c                              [E.4]

- b, ortalama farkıdır. Equiset'te b = τ̂, yani tabaka ağırlıklı fark (Karar 2).
- n_i, n_c, SD_i ve SD_c, sonucu olan kişilerin sayıları ve ağırlıksız standart sapmalarıdır. El kitabı standart
  sapmaların düzeltilmemiş istatistiklerden alınmasını ister: "standard deviations used to compute the standardized
  effect size should always be based on unadjusted statistics" (s. 162).
- ω, küçük örneklem düzeltmesidir; el kitabına göre her zaman uygulanır.
- **Analiz örneği** (proje sahibi, 19 Aralık 2026): n_i, n_c, SD_i, SD_c ve N, etkiyle aynı analiz örneğinden
  hesaplanır. Boş tabaka kuralıyla düşen tabakalardaki kişiler bu hesaba katılmaz. Özet'teki n ve standart sapma
  da aynı örnekten gelir.

### 4.3 Yer tutucu metinler (pilot sonrası kesinleşir)

- Karar 1, madde 5: birleşik sıfır hipotezi cümlesi ve güven aralığının varsayımları cümlesi.
- Karar 2, boş tabaka kuralı, madde 6: düşen tabakaların raporu.
- Karar 3, madde 4: tasarımı betimleyen cümle ve "Tahmin edilen etki atanan (ve sonucu olan) kişiler içindir."
- Karar 4, madde 6: sınırsız aralık açıklaması.
- Karar 5, madde 3: Monte Carlo duyarlılığı cümlesi.
- Karar 5, madde 5: 10 dakikayı aşan süre onayı ve "sekme kapanırsa iptal olur" uyarısı.
- Bölüm 3: "düşük / yüksek ayrılma" sınıflandırmasının ekrandaki ifadesi.
- 4.1 madde 1: iki katmanlı etki cümlesi.
- 4.1 madde 3: denetim iletileri ("Ayrılan kişinin satırını silmeyin, sonuç hücresini boş bırakın." dahil).
- 4.1 madde 5: 0/1 sonuçta güven aralığının verilmeme gerekçesi; ikiden fazla seçenekli sonuç iletisi.
- 4.1 madde 6: çoklu karşılaştırma uyarısı.
- 4.1 madde 8: sayı olmayan değer iletisi.
- 4.1 madde 5: 0/1 dışındaki iki değerli kodlar için "0/1'e çevirin" iletisi.
- 4.1 madde 9: atanmayan kişilerin sonuç değerleri cümlesi.
- 4.2: standart sapma ve g verilmediğinde yazan neden cümlesi.

### 4.4 Uygulamada güncellenecek belgeler

- `docs/kilavuz.md`:
  - §2.11: *p* formülü (Karar 4), "varsayılan B = 2.000" (Karar 5).
  - §3.1 tablosundaki "Analizde gereken yaklaşık çekim (B = 2.000)" sütunu.
  - §3.4'teki "B = 2.000 için" örneği.
  - §3.3: "Değiştirilebilen tek şey B'dir" cümlesi "Kullanıcının seçtiği tek şey analiz α'sıdır." olur (proje
    sahibi, 19 Aralık 2026).
  - Analiz modu bölümüne şu içerikte bir cümle eklenir (proje sahibi, 19 Aralık 2026): Analiz dosyasında kişi düzeyinde
    satır ve kişinin sonucunu gösteren bir istatistik yoktur. Ama çok küçük tabakalarda Tabakalar sayfasındaki
    sayılar kimin ayrıldığını gösterebilir; paylaşmadan önce bu sayfaya bakın.
- Bu güncelleme `docs/plan.md`'de v0.5.0'ın bir görevi olarak yazılıdır.
- `docs/plan.md`'deki analiz bölümü bu belgeye göre güncellendi (19 Aralık 2026).
