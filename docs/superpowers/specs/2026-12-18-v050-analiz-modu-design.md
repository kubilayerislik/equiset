# v0.5.0 analiz modu: tasarım

Kayıt: 18 Aralık 2026 · Durum: **tasarım sürüyor** (yalnızca belge; uygulama yok) · Yol haritası:
`docs/v100-yol-haritasi.md`

## 1. Amaç

Deney bitince araştırmacı sonuç dosyasına bir sonuç sütunu ekler. Analiz modu atamayı yeniden üretir ve atamadaki
ölçütün aynısını kullanan bir randomizasyon testiyle etkiyi, *p* değerini ve güven aralığını verir.

- **Kaynaklar:** `docs/kilavuz.md` §2.11 ve §3, `docs/plan.md` "Deney sonrası analiz: randomizasyon testi".
- **Önceki taslak kararlar:** `docs/plan.md`'deki taslak kararlar bu belgedeki kararlarla değişir. Ayrılan
  katılımcılar için Fisher karşılaştırması kalkar (Karar 1). Kovaryat düzeltmesine Karar 2 karar verir.
- **Süre ölçüsü:** Tarayıcıda (wasm) her çekim ≈ 44 µs sürer. Ölçüm 1.000 kişilik `buyuk-1000` dosyasında
  yapıldı (`docs/faz1-performans.md`).

## 2. Yöntem kararları

### Karar 1 — Ayrılan katılımcılar ve eksik sonuçlar (KARAR VERİLDİ, proje sahibi, 18 Aralık 2026)

**Seçilen: A, değişikliklerle.** Analiz yalnızca sonucu olanlarla yapılır; ayrılma raporlanır.

Reddedilenler:
- **B (Lee sınırları):** v1.0'da yok. Gerekçe (proje sahibi): başka bir etkiyi (her durumda kalanlarınkini)
  ölçer, tek yönlülük varsayımı ister ve belirsizliği tasarıma dayalı olarak verilemez.
- **C (eksikleri doldurma)** ve **D (ayrılma varsa analizi durdurma)** da reddedildi.

Kurallar:

1. **Referans dağılımı özgün tasarımdan gelir.** Analizdeki atamalar bütün atanan kişilerle kurulur: aynı tabakalar,
   aynı ölçüt (M), aynı eşik (a). İstatistik yalnızca sonucu olanlar üzerinden hesaplanır. Analiz edilen kişilerle
   (yalnızca sonucu olanlarla) yeniden rastgeleleme yapılmaz.
2. **Ayrılma oranlarının karşılaştırılması aynı randomizasyon testiyle yapılır.** İstatistik, iki grupta sonucu
   olanların oranı arasındaki farktır; referans dağılımı 1. maddedeki atamalardır. Fisher testi kullanılmaz.
3. **WWC ayrılma standardı.** Rapor genel ayrılma oranını ve iki grubun ayrılma oranları arasındaki farkı verir.
   Bu ikisine göre ayrılmayı iyimser ve temkinli sınırların her biri için ayrı ayrı "düşük" ya da "yüksek" diye
   sınıflandırır. Sınır değerleri bölüm 3'tedir.
4. **Analiz örneğinde başlangıç dengesi.** Ayrılma varsa mevcut denge raporu (SMD) yalnızca sonucu olanlar için
   yeniden üretilir. Atamadaki dengeyle yan yana gösterilir.
5. **Çıktıda açık ifade** (yer tutucu metin, pilot sonrası kesinleşir):
   - Test, "müdahale ne sonucu ne de ayrılmayı etkiledi" birleşik sıfır hipotezini sınar.
   - Güven aralığı sabit etki ve müdahaleden bağımsız ayrılma varsayımına dayanır.
6. **Açık nokta (Karar 2'ye bağlı):** bir tabakada bir grubun hiç sonucu yoksa tabakalı tahminci tanımsız kalır.
   Kural Karar 2 ile birlikte önerilecek.

### Karar 2 — Test istatistiği

Karar bekliyor.

### Karar 3 — Atanmayan kişiler varken tahmin edilen etki

Karar bekliyor.

### Karar 4 — Güven aralığı

Karar bekliyor.

### Karar 5 — B'nin varsayılanı ve süre

Karar bekliyor.

## 3. WWC ayrılma sınırları (Karar 1, madde 3)

**Kaynak:**
- What Works Clearinghouse, *Procedures and Standards Handbook, Version 5.0*, WWC 2022008, U.S. Department of
  Education, IES/NCEE, Ağustos 2022 (Aralık 2022'de gözden geçirildi).
- Değerler Appendix C, **Table C.1**, s. 150–151'den alındı. Tablonun başlığı: "Highest differential attrition rate
  for a sample to maintain low attrition, by overall attrition rate, under cautious and optimistic assumptions".
- WWC el kitapları sayfasında (https://ies.ed.gov/ncee/wwc/Handbooks) 18 Aralık 2026'da güncel sürüm olarak 5.0
  görünüyordu.
- PDF'in SHA-256'sı: `779e8aeff9f09cbb87922869b7f6176021780d0bae3a7fae9c969dedc567bd62`.
- Değerler sayfa görüntüsünden ve metninden ayrı ayrı okundu.

**Tanımlar** (el kitabı, Chapter III, s. 39–40):
- **Genel ayrılma:** rastgele atanan birimlerden sonucu gözlenmeyenlerin yüzdesi.
- **Gruplar arası ayrılma:** iki grubun ayrılma oranları arasındaki farkın mutlak değeri, yüzde puanı olarak.
- **Doldurulmuş sonuç:** ayrılma sayılır.
- **Yüksek ayrılma:** olası yanlılık ≥ 0,05 standart sapma.

Tabloda her genel ayrılma oranı için, ayrılmanın "düşük" sayılabileceği en yüksek gruplar arası fark verilir.

**Sınır seçimi:**
- El kitabına göre hangi sınırın kullanılacağını inceleme ekibi seçer. İyimser sınır, ayrılmanın müdahaleyle
  ilgisinin düşük olduğu durumlar içindir.
- "If review teams find that they cannot defensibly choose between optimistic and cautious assumptions, they should
  articulate this and should use the cautious assumptions." (s. 40)
- Equiset iki sınıflandırmayı da verir. Seçim araştırmacınındır.

**Tablo C.1** (genel ayrılma %; sınırlar yüzde puanı). Genel ayrılma 58 ve üzerindeyken temkinli sınır yoktur
("N/A"): bu durumda hiçbir fark temkinli sınırda "düşük" sayılmaz.

| Genel | Temkinli | İyimser |   | Genel | Temkinli | İyimser |   | Genel | Temkinli | İyimser |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 5.7 | 10.0 | | 22 | 5.2 | **10.9** ⚠ | | 44 | 2.0 | **7.0** ⚠ |
| 1 | 5.8 | 10.1 | | 23 | 5.1 | **10.8** ⚠ | | 45 | 1.8 | **6.7** ⚠ |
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

**⚠ Sürüm 5.0'daki dört değer — KARAR BEKLİYOR.**
- Genel ayrılma 22, 23, 44 ve 45 için iyimser sınır 5.0'da 10.9, 10.8, 7.0 ve 6.7 olarak basılmış. Bu değerler
  komşu satırlarla tutarsız: sınır, genel ayrılma arttıkça azalmalı.
- Aynı dört değer, tablonun 12, 13, 36 ve 37 satırlarındaki değerlerle aynı; bir kopyalama hatası olası.
- Önceki sürümde (*Standards Handbook, Version 4.1*, Ekim 2020, Table II.1, s. 12) bu satırlar 9.7, 9.5, 5.1 ve
  4.9. Öteki bütün değerler iki sürümde aynı.
- 4.1 tablosunun kaynağı: "WWC Technical Paper on Assessing Attrition Bias".
- Önerim:
  - Kaynak 5.0 kalır.
  - Bu dört satırda 4.1 değerleri kullanılır ve bu durum hem spec'te hem kodda belirtilir.
  - Ayrıca WWC'ye düzeltme sorulabilir.

**Sınırın uygulanması — açık nokta.**
- Tablo yalnızca tam sayı genel ayrılma oranlarını verir. El kitabında küsuratlı oranın hangi satıra düşeceğine
  dair bir yuvarlama kuralı bulunamadı ("round" araması).
- Seçenekler:
  - en yakın tam sayıya yuvarlamak;
  - iki komşu satırdan sınırı küçük olanı almak (temkinli);
  - doğrusal ara değer.
- Önerim: iki komşu satırdan sınırı küçük olanı almak. Böylece "düşük" kararı hiçbir zaman yuvarlamaya dayanmaz.
- Gruplar arası fark sınıra eşit ya da küçükse ayrılma "düşük" sayılır ("highest differential attrition rate for a
  sample to maintain low attrition").
- Genel ayrılma 65'in üstündeyse iki sınıflandırma da "yüksek"tir.
