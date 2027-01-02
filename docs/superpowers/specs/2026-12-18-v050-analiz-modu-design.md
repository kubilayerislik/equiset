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
  ölçütündekiyle aynıdır (`docs/kilavuz.md` §2.3). Sonucu olan kişi sayısı ağırlık olarak kullanılmaz.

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
   - Ölçüt tasarımdakinin aynısıdır: aynı V. V, atamada kurulduğu gibi, eksik veri yöntemine göre atamaya uygun
     bütün kişilerin tabaka kovaryanslarıyla kurulur. "Eksik satırlar dışarıda" seçildiyse dışarıda kalanlar bu
     kişilere girmez (K11). V atananlardan yeniden hesaplanmaz.
   - Kabul ve M, tasarımın kod yolunu birebir ve aynı girdi sırasıyla kullanır. r = 0 ise (eşik a yoktur) her
     çekim kabul edilir (bölüm 5, Ö9).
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
   - Analiz α'sı analiz ekranında seçilir: yalnızca 0,05 ya da 0,01; varsayılan 0,05. α = 0,001 çıkarıldı
     (bölüm 5, Ö13).
   - α yalnızca karar eşiğini ve aralığın düzeyini değiştirir; *p*'yi ve B'yi değiştirmez.
   - α çıktıya yazılır. 0,05 değilse analiz dosyasının adı `-alfa-0.01` ekini alır.
   - "Evet/hayır (0/1)" türündeki sonuçta güven aralığı verilmez (4.1, madde 5).
5. **B'nin alt sınırı (Karar 5'e girdi):** ulaşılabilir en küçük *p* 2/(B + 1)'dir. B α'ya bağlanır; kabaca kuyruk
   başına en az ~50 atama gerekir.
6. **Sınırsız aralık.** Kabul edilebilir farklı atama sayısı çok küçükse aralık sınırsız olabilir. Kesin koşul
   bölüm 5, K2'dedir: aralık ya iki yanda da sınırlıdır ya da bütün gerçek sayılardır. Analiz şunları raporlar:
   - ön çekimdeki ve B atamadaki farklı atama sayısını;
   - ulaşılabilir en küçük *p*'yi.

   Sınırsız bir sınır sayı gibi gösterilmez; yerine bir açıklama cümlesi yazılır (yer tutucu metin).

### Karar 5 — B ve süre (KARAR VERİLDİ, proje sahibi, 18 Aralık 2026)

**Seçilen: B, değişikliklerle.** Reddedilenler:
- **A, sabit B = 2.000:** α < 0,05'te en küçük ulaşılabilir *p* yetersiz kalır.
- **C, ardışık durdurma:** kesin aralık bütün B'yi ister.

1. **B = 10.000, sabit** (19 Aralık 2026'da değişti; bölüm 5, Ö13). İlk karar B = 100/α idi.
   - B analiz α'sına bağlı değildir. Arayüzde B seçeneği yoktur; kullanıcı B'yi değiştiremez.
   - Gerekçe (proje sahibi): B'yi, α'yı ya da tohumu değiştirip yeniden çalıştırmak, sonuca bakıp *p* seçmek
     olur. B sabitken α *p*'yi değiştirmez.
   - α = 0,01'de kuyruk başına beklenen yaklaşık 50 atama, *p*'nin Monte Carlo hatasını α'nın ~%14'ünde tutar.
     α = 0,05'te kuyruk başına yaklaşık 250 atama düşer.
2. **Analiz tohumu kullanıcıdan alınmaz.**
   - Atama tohumundan sabit bir etiketle belirlenimci olarak türetilir (`tohum.rs`'teki akış türetme düzeni).
   - Tohum, B ve sürüm çıktıya yazılır.
   - Aynı dosya, aynı analiz α'sı ve aynı sürüm her zaman bit düzeyinde aynı sonucu verir.
3. **Monte Carlo belirsizliği.**
   - Rapor *p*'nin Monte Carlo standart hatasını yazar: SE = 2·√(p̃(1 − p̃)/B), p̃ = min(p₊, p₋) (bölüm 5, Ö12).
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

     | B | pₐ = 0,05 | pₐ = 0,01 | pₐ = 0,001 |
     |---|---|---|---|
     | 10.000 (her α) | 9 sn | 45 sn | ~7 dk |

     Süre kişi sayısıyla yaklaşık doğrusal artar; 10.000 kişide yaklaşık 10 katıdır. Çekirdek sayısıyla yaklaşık
     bölünür.
6. **Bellek.**
   - Her atama için yalnızca gereken sayılar saklanır: Karar 4'teki s_b (bölüm 5'te D_b(Y)) ve c_b, ayrılma
     istatistiği, boş tabaka bilgisi, "her zaman uç" işareti ve 64 bitlik atama özeti (K4).
   - Atamalar bit dizisi olarak saklanmaz; `docs/plan.md`'deki bu adım çıkarıldı.
   - R doğrulaması için atamaları dosyaya yazan bir **test modu** vardır. Bu mod üründe yer almaz.
7. **Analiz α seçenekleri:** 0,05 / 0,01, varsayılan 0,05 (19 Aralık 2026; 0,001 çıkarıldı, bölüm 5, Ö13).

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
- **N/A (K8):** "sınır yok, yüksek ayrılma" demektir. Küçük sınır kuralında N/A en küçük sayılır.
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
   - Özgün sıra `Satır no` ile kurulur; kimlik sütunu eşleştirmede kullanılmaz (bölüm 5.4, 19 Aralık 2026).
   - Satır eksik ya da fazlaysa ileti şunu söyler: "Ayrılan kişinin satırını silmeyin, sonuç hücresini boş
     bırakın."
   - Dışarıya verilmiş bütün sürümlerin dosyaları desteklenir: v0.2.0, v0.3.0 ve sonrası. v0.2.0'dan eski bir
     sürümle üretilmiş dosya, açık bir "desteklenmiyor" iletisiyle durur (bölüm 5.4). Altın test: v0.3.0 ile
     üretilmiş bir dosyanın analizi.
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
     - Analiz α'sı 0,05 değilse (yani 0,01 ise) sona `-alfa-0.01` eki eklenir.
     - Örnek: `calisma-alfa-0.001.xlsx` → `calisma-analiz-kaygi-alfa-0.01.xlsx` (19 Aralık 2026'da güncellendi;
       analiz α'sı artık 0,001 olamaz).
     - Dosya adının dile bağlı parçaları indirme anındaki arayüz dilinde kurulur (v0.4.0 K11 gibi; Görev 20d, proje
       sahibi, 2 Ocak 2027): Türkçe `{kök}-analiz-{sütun}[-alfa-0.01].xlsx`, İngilizce
       `{kök}-analysis-{sütun}[-alpha-0.01].xlsx`. Sonuç dosyasının kökünden atılan α eki iki dilde de tanınır
       (`-alfa-X`, `-alpha-X`). Örnek (İngilizce arayüz): `equiset-result-list-2026-12-18-alpha-0.001.xlsx`, sütun
       "Final test", analiz α'sı 0,01 → `equiset-result-list-2026-12-18-analysis-Final test-alpha-0.01.xlsx`.
     - Kullanıcı dosyayı yeniden adlandırmışsa ve ek tam aracın biçiminde olsa da sonda değilse, ada dokunulmaz.
     - Testler üç durumu kapsar: ek var, ek yok, ek ortada.
   - Ekranda kısa bir özet de gösterilir.
   - Sayfa yapısı önerisi aşağıdadır (4.2).
8. **Eksik sayılan tek şey boş hücredir.**
   - Sonuç sütununda sayı olmayan her değer (yok, NA, -, metin olarak yazılmış sayı) analizi durdurur.
   - Sorunlu hücreler kimlik ve değerle listelenir: en fazla 20 hücre, kalanların yalnızca sayısı. Kimlik sütunu
     yoksa kimlik yerine `Satır no` yazılır. Bu yalnızca listeleme içindir; eşleştirme `Satır no` ile yapılır (5.4).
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
- Analize girenler arasında bir grupta 3'ten az kişi varsa o grubun ortalaması, standart sapması ve g verilmez;
  nedeni yazar. Etki ve *p* verilir (bölüm 5.8; ilk kural "2'den az" idi).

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
- 4.1 madde 5: 0/1 sonuçta güven aralığının verilmeme gerekçesi; ikiden fazla seçenekli sonuç iletisi; 0/1
  dışındaki iki değerli kodlar için "0/1'e çevirin" iletisi.
- 4.1 madde 6: çoklu karşılaştırma uyarısı.
- 4.1 madde 8: sayı olmayan değer iletisi.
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
  - §3.2'nin son paragrafındaki "B düşürülebilir" (K9).
  - §2.11'deki "%95 güven aralığı": düzey %100(1 − α), α 0,05 ya da 0,01 (K9).
  - §2.4'teki "atama sürecini birebir taklit eder" cümlesi: referans dağılımı atananlara koşulludur (Karar 3) (K9).
  - §6'daki "Excel'de açıp kaydetmeyin" uyarısı ve §6.4 analiz akışına göre yeniden yazılır: sonuç sütunu Atama
    sayfasının en sağına eklenir ve dosya kaydedilir (bölüm 5, Ö7).
- Bu güncelleme `docs/plan.md`'de v0.5.0'ın bir görevi olarak yazılıdır.
- `docs/plan.md`'deki analiz bölümü bu belgeye göre güncellendi (19 Aralık 2026).

## 5. Bağımsız gözden geçirmenin bulguları: kararlar (KARAR VERİLDİ, proje sahibi, 19 Aralık 2026)

Gözden geçirme: `docs/superpowers/specs/2026-12-19-v050-analiz-modu-inceleme.md` (spec `9d97dff` üzerinde).
Aşağıdaki kurallar Karar 1–5'i ve §4'ü tamamlar. Çelişki olursa bu bölüm geçerlidir.

### 5.1 Sayım ve karşılaştırma (Ö1, Ö2, Ö3, K1, K2)

Gösterim: b = 1…B referans atamaları. τ̂ gözlenen istatistiktir.
- D_b(Y): b ataması altında gözlenen Y ile hesaplanan istatistiktir (Karar 4'teki s_b).
- c_b: aynı istatistiğin gözlenen grup göstergesine uygulanmış hâlidir.
- Sabit etki τ₀ altında T_b(τ₀) = D_b(Y) − τ₀·c_b ve gözlenen τ̂(τ₀) = τ̂ − τ₀.

1. **Her zaman uç atamalar (Ö1).** İki tür atama, her τ₀'da iki tek yönlü sayıma da girer:
   - istatistiği tanımsız atamalar (bütün tabakalar düştü);
   - sonucu olan kişileri gözlenen atamayla aynı biçimde bölen atamalar. Bu atamalar gözlenen atamanın kendisi
     gibi sayılır.

   İkinci tür, c_b == 1 kayan nokta karşılaştırmasıyla değil, bölünmenin tam sayı karşılaştırmasıyla belirlenir:
   sonucu olan her kişinin b'deki grubu ile gözlenen grubu aynıysa atama bu türdendir. A, her zaman uç atamaların
   sayısıdır.
2. **Tek karşılaştırma işlevi (Ö2).**
   - Her atama için (D_b(Y), c_b) bir kez hesaplanır ve saklanır.
   - Karşılaştırma şu doğrusal biçim üzerinden yapılır:
     g_b(τ₀) = (D_b(Y) − τ̂) + τ₀·(1 − c_b).
   - "Üst uç" g_b(τ₀) ≥ −ε, "alt uç" g_b(τ₀) ≤ +ε demektir. Böylece |g_b| ≤ ε olan bağlar iki yönde de "en az o
     kadar uç" sayılır; bu temkinli yöndür.
   - p(τ₀), p(0) ve aralığın sınırları yalnızca bu işlevden türetilir. Sınırlar g_b(τ₀) = ±ε eşitliklerinin
     kökleridir: τ₀ = (−(D_b(Y) − τ̂) ∓ ε)/(1 − c_b), yalnızca c_b < 1 olan atamalar için. Bu kökler sıralanarak
     bulunur.
   - **Tolerans (KARAR VERİLDİ, 19 Aralık 2026):** ε = 10⁻⁹ · max(1, maxᵢ |Yᵢ|). Maksimum, analize giren kişiler
     üzerinden alınır.
     - Gerekçe: ε, toplama sırasından doğan kayan nokta hatasının (yaklaşık n · 10⁻¹⁶ · ölçek) çok üstündedir.
     - Tabakalı tasarımda iki gerçek fark 10⁻⁹'dan daha yakın olabilir. O durumda iki değer bağ sayılır; hata
       yalnızca temkinli yöndedir (*p* biraz büyür) ve ihmal edilebilir.
   - **Testler:**
     - 0/1 ve tam sayı puanlı sonuçlarda bilinen bağlar sayıma girer.
     - Kesin yöntem sık bir ızgara taramasıyla aynı sonucu verir.
3. **Sayımlar (Ö3).**
   - p₊(τ₀) = (1 + #{b : g_b(τ₀) ≥ −ε ya da b her zaman uç}) / (B + 1)
   - p₋(τ₀) = (1 + #{b : g_b(τ₀) ≤ +ε ya da b her zaman uç}) / (B + 1)
   - p(τ₀) = min(1, 2 · min(p₊(τ₀), p₋(τ₀)))
   - Test kararı: p(0) ≤ α ise "anlamlı". Aralık = { τ₀ : p(τ₀) > α }.
4. **Aralık kapalıdır (K1).** Bağlar iki kuyrukta da sayıldığı için sınır noktalarında *p* > α'dır.
5. **En küçük ulaşılabilir *p* ve sınırsız aralık (K2, sayımlardan türetildi).**
   - Her τ₀'da p₊ ve p₋ en az (1 + A)/(B + 1)'dir. Bu yüzden en küçük ulaşılabilir *p*
     min(1, 2(1 + A)/(B + 1))'dir. Rapor bu değeri yazar. A = 0 iken 2/(B + 1) olur.
   - c_b < 1 olan her atamada g_b(τ₀), τ₀ → +∞ iken +∞'a gider. Bu yüzden p₊ → 1 ve
     p₋ → (1 + A)/(B + 1) olur; τ₀ → −∞ iken durum simetriktir.
   - Sonuç: aralık, 2(1 + A)/(B + 1) ≤ α ise iki yanda da sınırlıdır. Değilse bütün gerçek sayılardır ve test
     hiçbir zaman "anlamlı" demez. Tek yanı sınırsız bir aralık oluşmaz.
   - Karar 4.6'daki rapor bu koşulla verilir (onaylandı, 19 Aralık 2026).
   - "Bütün gerçek sayılar" durumunun yer tutucu metni bunun neden olduğunu da açıklar: küçük deneylerde kabul
     edilebilir farklı atama sayısı azdır. Bu yüzden hiçbir sonuç, tesadüfen ortaya çıkabilecek sonuçlardan yeterince
     ayrışamaz.

### 5.2 Ayrılma testi (Ö4)

- İstatistik, ayrılma oranlarının işaretli farkıdır: deney − kontrol. Yanıt oranı kullanılmaz.
- *p*, iki yönlü olarak bölüm 5.1'deki tanımla hesaplanır. Ayrılma istatistiği her atamada tanımlıdır.
- Rapor işaretli farkı ve *p*'yi yazar. WWC satırı aynı sayının mutlak değerini kullanır.

### 5.3 Sonuç türü (Ö5)

- Sonuç türünü kullanıcı seçer: "Sayı" ya da "Evet/hayır (0/1)". Tür veriden çıkarılmaz.
- Sütunda yalnızca 0 ve 1 varsa "Evet/hayır" önceden seçili gelir; öbür durumlarda "Sayı" seçili gelir.
- "Evet/hayır" seçilmişse 0 ve 1 dışındaki her değer analizi durdurur.
- Tür *p*'yi değiştirmez. Yalnızca etiketi ("oranlar arasındaki fark") ve aralığın verilip verilmeyeceğini
  değiştirir.

### 5.4 Eşleştirme ve yeniden üretim (Ö6)

**Karar** (proje sahibi, 19 Aralık 2026; ilk kararın yerini alır):
- Bütün dosyalarda özgün sıra `Satır no` ile kurulur. Kimlik sütunu eşleştirmede kullanılmaz.
- `Satır no`, 1..N'in her sayısını bir kez içermelidir. İçermiyorsa analiz durur ve nedenini yazar. Burada N,
  Atama sayfasındaki kişi satırlarının sayısıdır.
- Sıralamadan sonra bütün özgün sütunlar ve grup sütunu hücre hücre karşılaştırılır. Fark varsa analiz durur.
- **Desteklenen sürümler.** Denetim (19 Aralık 2026):
  - GitHub'da yayımlanan sürümler yalnızca v0.2.0 (13 Aralık 2026) ve v0.3.0'dır (16 Aralık 2026).
  - v0.1.0 yalnızca bir etikettir (Faz 1, Rust çekirdeği); Release'i yoktur, dışarıya verilmedi.
  - Bu yüzden v0.2.0'dan eski bir araç sürümüyle üretilmiş dosya açık bir "desteklenmiyor" iletisiyle durur. 4.1
    madde 3 buna göre düzeltildi.

**Denetim sonucu** (proje sahibinin sorusu; çekirdek kodundan, 19 Aralık 2026):
- **Yeniden üretim satır sırasına bağlıdır.** Her tabakanın üyeleri satır sırasıyla dizilir ve Fisher–Yates
  karıştırması bu dizi üzerinde yapılır (`crates/core/src/rerand.rs`, `cekim_yap`). Satırların sırası değişirse
  aynı tohum başka bir atama verir.
- **Özgün sıra kurtarılabilir.** Atama sayfasında `Satır no` sütunu vardır: katılımcının girdi dosyasındaki Excel
  satır numarası (`io/sonuc.rs`, `SUTUN_SATIR_NO`). Bu sütun v0.2.0, v0.3.0 ve v0.3.1 dosyalarında bulunur.
  Kimlikle ya da başka bir sütunla sıralanmış bir dosyada özgün sıra, `Satır no`'ya göre sıralanarak geri
  kurulabilir. Kullanıcı bu sütunu silmediyse ya da değiştirmediyse bu yol hep açıktır.
- Bu bulgu üzerine yukarıdaki karar verildi.

### 5.5 Analiz akışı ve dosya denetimi (Ö7)

- Araştırmacı sonuç dosyasının Atama sayfasına, en sağa yeni bir sütun ekler ve dosyayı kaydeder. Analiz
  ekranında bu sütunu seçer.
- Denetim baytlara değil içeriğe dayanır.
- Parametreler'e iki şey yazılır:
  - analize verilen dosyanın SHA-256'sı;
  - atamanın içerikten hesaplanan parmak izi.
- Kılavuzdaki "Excel'de açıp kaydetmeyin" uyarısı ve §6.4 bu akışa göre yeniden yazılır (4.4).
- **v0.5.0'ın el ile kontrol listesine (proje sahibi, Windows Excel):**
  - Altın sonuç dosyalarından en büyüğü Excel'de açılır, sütun eklenir, kaydedilir ve analiz edilir.
  - Parametreler JSON'unun boyu (hücre başına 32.767 karakter sınırı) denetlenir.
  - Sayı, metin ve baştaki sıfır gibi değerlerin korunduğu denetlenir.
- **Ölçüm (19 Aralık 2026):** altın dosyalardaki en uzun Parametreler hücresi 12.194 karakterdir. Bu hücre
  `1c-tabakali_600`'ün yapılandırma JSON'udur; sınırın %37'si. Öteki senaryolarda 2.507–3.543 karakter. JSON zaten
  "parça 1/1" biçiminde parçalara bölünerek yazılıyor (`yapilandirma_json_N`), bu yüzden sınır aşılırsa ek
  parçalar kullanılır.

### 5.6 Ön çekim (Ö8)

- Ön çekim şu üç koşuldan hangisi önce gelirse onunla durur (KARAR VERİLDİ, 19 Aralık 2026):
  - 100 kabul edilmiş atamaya ulaşmak;
  - 100.000 denemeye ulaşmak;
  - 60 saniye geçmesi.

  100.000 deneme, 1.000 kişide yaklaşık 4,4 saniye sürer ve pₐ = 0,001'de beklenen
  100 kabulü karşılar. 60 saniyelik sınır büyük dosyalar içindir; ön çekim yalnızca süre tahminini etkiler,
  sonucu etkilemez.
- Hiç kabul edilmiş atama çıkmazsa analiz durur ve nedenini yazar.
- 100'den az kabul edilmiş atama çıkarsa süre tahmini bir aralık olarak gösterilir. Aralık, kabul oranının %95
  Clopper–Pearson aralığından türetilir (KARAR VERİLDİ, proje sahibi, 19 Aralık 2026).

### 5.7 Kod yolu ve r = 0 (Ö9, K5)

- Analiz, kabul ve M için tasarımın kod yolunu birebir ve aynı girdi sırasıyla kullanır.
- r = 0 ise her çekim kabul edilir.
- Gözlenen M denetimi bit düzeyinde eşitliktir; tolerans gerekmez.

### 5.8 Özet akışı ve küçük gruplar (Ö10, Ö11, K6, K7)

- **Özet'teki sıra:** atanan → sonucu olan → analize giren (düşen tabakalardan sonra).
- Grup istatistikleri, g ve Karar 1.4'teki SMD analize girenlerden hesaplanır.
- **Küçük grup:** Analize girenler arasında bir grupta 3'ten az kişi varsa o grubun ortalaması, standart sapması
  ve g verilmez; nedeni yazılır. Etki ve *p* verilir. Bu kural 4.2'deki "2'den az" kuralının yerini alır.
- **K6:** SD_p = 0 ise, yani bütün sonuçlar eşitse, g verilmez; nedeni yazılır.
- **K7:**
  - Özet'teki etiketler: "tabaka ağırlıklı ortalama" ve "standart sapma (ağırlıksız)".
  - 0/1 sonuçta oranlar ortalamalarla aynı biçimde tabaka ağırlıklıdır. Böylece oranlar arasındaki fark τ̂'ya
    eşittir.

### 5.9 Monte Carlo standart hatası (Ö12)

SE = 2 · √(p̃(1 − p̃)/B), p̃ = min(p₊(0), p₋(0)). Karar 5.3'teki "|p − α| < 2·SE" cümlesi bu SE ile kullanılır.

### 5.10 B ve analiz α'sı (Ö13)

- B = 10.000, α'dan bağımsız ve sabittir.
- Analiz α'sı yalnızca 0,05 ya da 0,01 olabilir; 0,001 çıkarıldı.
- α yalnızca karar eşiğini ve aralığın düzeyini değiştirir; *p*'yi değiştirmez.
- Karar 4.4, Karar 5.1, Karar 5.5'teki süre tablosu, Karar 5.7 ve 4.1 madde 7 buna göre güncellendi.

### 5.11 Öteki küçük bulgular

- **K3:** Gözlenen atamada istatistik tanımsızken *p* verilmez. Tanımlı olduğuna koşullu geçerlilik tam
  güvenceli değildir: P(p ≤ α | tanımlı) ≤ α / P(tanımlı). Pratikte P(tanımlı) ≈ 1'dir. Aşırı ayrılmalı küçük
  tasarımlar için kılavuza bir not yazılır.
- **K4:** Her atama için 64 bitlik bir özet saklanır. Farklı atamalar bütün atananlar üzerinden sayılır.
- **K8:** WWC tablosunda "N/A", sınır yok, yani yüksek ayrılma demektir. "Küçük olan sınır" kuralında N/A en
  küçük sayılır. Örneğin genel ayrılma 57 ile 58 arasındaysa temkinli sınıra göre ayrılma yüksektir.
- **K9:** Kılavuz listesine eklendi (4.4).
- **K10:** w_s'nin tanımı kılavuz §2.3'tedir; Karar 2'deki gönderme düzeltildi.
- **K11:** Karar 3.1'deki V tanımı düzeltildi.
- **K12:**
  - Biçim düzeltmeleri yapıldı.
  - **Histogram (KARAR VERİLDİ, 19 Aralık 2026).**
    - 40 eşit genişlikli sınıf.
    - Çizilen: τ₀ = 0'da referans atamaların istatistikleri, D_b(Y). Gözlenen değer τ̂ işaretlenir.
    - Sınıflar, bu değerlerin ve gözlenen değerin en küçüğünden en büyüğüne uzanır.
    - Tanımsız atamaların sayısı ayrıca yazılır.
  - **Blok büyüklüğü (KARAR VERİLDİ, 19 Aralık 2026):** 100 atama, yani 100 blok.
    - Gerekçe (proje sahibi): reddetmeli örneklemede blok süreleri değişkendir. 500'lük blokla 8 çekirdekte son
      turda işçilerin yarısı boşta kalır.
    - 10.000'i tam böler, bu yüzden son blok eksik kalmaz.
    - Ön çekim bir bloğun ortasında durabilir; durma kuralı belirlenimcidir.
