# Görev 11: analiz Excel'inin bütün metinleri

Kayıt: 21 Aralık 2026. Kaynak: Görev 11'in uygulayıcısının tablosu (`f672f9d`). Güncelleme: 23 Aralık 2026, Görev 11
düzeltme turları 1–3 ve K3e'den sonraki kod (proje sahibi, 23 Aralık 2026, "Metin tablosunun güncellenmesi"). İkinci
güncelleme: 23 Aralık 2026, Görev 11 tur 5 (proje sahibi, 23 Aralık 2026: "Gizleme kuralları en iyi çabadır", "K3e
yalnızca etkin tabakalamada", "Hata iletileri metin tablosunda"): küçük tabaka uyarısı (K5'in genişlemesi), K3e'nin
koşulu ve "Hata iletileri" bölümü.

**Kesin metinler** (proje sahibi, 23 Aralık 2026): Türkçe ve İngilizce metinler proje sahibinin kesin metin dosyasından
(`v050-analiz-kesin-metinler.md`, SHA-256 `6ac8c0fd66dd4ed036ff4436ba1ca96aa8e3323c8b7c536285c69e3c7173036b`; depoda
değil) ve plandaki "Kesin metinlerin koşulları ve ek metinler" kararından (`e582381`) aynen alındı. Bu belgedeki her
Türkçe metin `metinler::tr`'dekiyle karakter karakter aynıdır (kod ile tablo betikle karşılaştırılır).

- Kod: `crates/core/src/analiz/metinler.rs`, modül `tr`. Bu modül dil anahtarıdır; İngilizce v0.4.0'da aynı adlarla bir
  `en` modülüne gelir (beş noktadaki kararlar 3). Bu turda İngilizce yalnızca bu tablodadır. Excel'i yazan dosya
  `crates/core/src/analiz/yaz.rs`'tir.
- "Durum" sütunu: "Kesin (23 Aralık)" proje sahibinin kesin metnidir. "K (…)" önceden kararla verilmiş ve kesin metin
  dosyasında değişmeyen metindir.
- Altın analiz dosyaları bu tablonun kesin metinleriyle üretilir (Görev 11 kararı 2); şu an üretilmedi. Üretim proje
  sahibinin ayrı onayını ister.
- Değişen yerler `{…}` ile gösterilir:
  - `{grup1}`, `{grup2}`: kullanıcının grup adları, atama dosyasının `group_labels`'ından (`AnalizSonucu::grup_adlari`;
    beş noktadaki kararlar 1). Sabit "Deney"/"Kontrol" metni yoktur. Farkın yönü değişmez: {grup1} − {grup2}.
  - `{N}`, `{m}`, `{e}`, `{r}`, `{i}`, `{n}`, `{düzey}`: sayılar;
  - `{sütun}`, `{sütun adları}`, `{seçenek}`, `{tabaka}`: atama dosyasından gelen adlar.
  - Hata iletilerinde: `{sürüm}`, `{satır}`, `{değer}`, `{neden}`, `{bölge}`, `{kimlik}`, `{grup}`, `{M}`, `{deneme}`,
    `{ayrıntı}`, `{sayfa}`, `{arac_surumu}` (bkz. "Hata iletileri").
- Bir cümle kodda `…_ONCE` / `…_SONRA` gibi parçalara bölünüyorsa, buradaki tam cümleden aynı yerlerden bölünür;
  parçaların arasına birer boşluk ve değişen yer gelir.

## Sayfa adları

| Yer | Sabit | Türkçe | İngilizce | Durum | Spec karşılığı |
|---|---|---|---|---|---|
| Sayfa 1 | `SAYFA_OZET` | Özet | Summary | Kesin (23 Aralık) | §4.2 |
| Sayfa 2 | `SAYFA_AYRILMA` | Ayrılma | Attrition | Kesin (23 Aralık) | §4.2 |
| Sayfa 3 (yalnızca ayrılma varken) | `SAYFA_DENGE` | Analiz örneğinde denge | Balance (analysis sample) | Kesin (23 Aralık) | §4.2 |
| Sayfa 4 | `SAYFA_TABAKALAR` | Tabakalar | Strata | Kesin (23 Aralık) | §4.2 |
| Sayfa 5 | `SAYFA_DAGILIM` | Randomizasyon dağılımı | Randomization distribution | Kesin (23 Aralık) | §4.2 |
| Sayfa 6 | `SAYFA_PARAMETRELER` | Parametreler | Parameters | Kesin (23 Aralık) | §4.2 |

## Ortak etiketler

| Yer | Sabit | Türkçe | İngilizce | Durum | Spec karşılığı |
|---|---|---|---|---|---|
| Özet, Ayrılma ve Denge'de grup sütunlarının başlığı (B ve C, kalın) | (sabit yok; `grup_adlari`) | {grup1} · {grup2} | {grup1} · {grup2} | Kesin (23 Aralık) | beş noktadaki kararlar 1 |
| Özet A sütunu, grup başlığının üstündeki bölümde | `ETIKET_LISTEDE` | Listedeki kişi | People in list | Kesin (23 Aralık) | Görev 11 kararı 3; gözden geçirme Ö2 |
| Özet ve Ayrılma A sütunu; Tabakalar başlığında "Atanan ({grup1})" | `ETIKET_ATANAN` | Atanan | Assigned | Kesin (23 Aralık) | §5.8 |
| Özet ve Ayrılma A sütunu; Tabakalar başlığında "Sonucu olan ({grup1})" | `ETIKET_SONUCLU` | Sonucu olan | With outcome | Kesin (23 Aralık) | §5.8 |
| Özet A sütunu | `ETIKET_ANALIZE_GIREN` | Analize giren | Analyzed | Kesin (23 Aralık) | §5.8 |

## Özet

Sıra:
1. K5 uyarısı ya da küçük tabaka uyarısı (ikisinin koşulu da sağlanıyorsa yalnızca K5 uyarısı);
2. sonuç sütunu, tür, α, listedeki kişi;
3. grup başlığı ({grup1}, {grup2}) ve sayımlar;
4. grup özetleri;
5. etki, p, karar, SE, aralık;
6. cümleler. Tahmin yokken (bütün tabakalar düştü) 5. ve 6. bölümün yerinde yalnızca `TAU_TANIMSIZ` vardır; `TASARIM`,
   `IKI_KATMAN_A`, `IKI_KATMAN_B` (ya da `IKI_KATMAN_B_DUSEN`), `SIFIR_HIPOTEZI`, `ARALIK_VARSAYIMI` ve
   `COKLU_KARSILASTIRMA` yazılmaz (kesin metinlerin koşulları, madde 1). `ATANMAYAN_…` cümlesi kendi koşuluyla yazılır.

| Yer | Sabit | Türkçe | İngilizce | Durum | Spec karşılığı |
|---|---|---|---|---|---|
| A1, kalın; K5: tahmin varken analiz örneğinde, yokken sonucu olanlarda (düşen tabakalardakiler dahil) gruplardan birinde 10'dan az kişi (S4) | `KUCUK_ORNEK_UYARISI` | Gruplar küçük olduğu için bu dosyadaki özet değerler bile tek tek kişilerin sonuçlarını ya da kimin sonucunun eksik olduğunu ele verebilir. Bu dosyayı kişisel veri içeren bir dosya gibi saklayın ve paylaşın. | Because the groups are small, even the summary values in this file may reveal individual people's results or who is missing an outcome. Store and share this file as you would a file containing personal data. | Kesin (23 Aralık) | K5, S4; kesin metinlerin koşulları, madde 5 |
| A1, kalın; `KUCUK_ORNEK_UYARISI` yazılmadığında, üç koşulun hepsiyle: tabakalama etkin (`StrataPlan.etkin`), atama anında bir tabakada gruplardan birinde 10'dan az kişi, en az bir atanan kişinin sonucu yok (`kucuk_tabaka_uyarisi`) | `KUCUK_TABAKA_UYARISI` | Bazı tabakalar küçük olduğu için bu dosyadan kimin sonucunun eksik olduğu çıkarılabilir. Bu dosyayı kişisel veri içeren bir dosya gibi saklayın ve paylaşın. | Because some strata are small, this file may reveal which individuals are missing an outcome. Store and share this file as you would a file containing personal data. | Kesin (23 Aralık) | K5'in genişlemesi |
| A sütunu | `ETIKET_SONUC_SUTUNU` | Sonuç sütunu | Outcome column | Kesin (23 Aralık) | §4.2 |
| A sütunu | `ETIKET_SONUC_TURU` | Sonuç türü | Outcome type | Kesin (23 Aralık) | §5.3 |
| B sütunu | `TUR_SAYI` | Sayı | Number | Kesin (23 Aralık) | §5.3 |
| B sütunu | `TUR_EVET_HAYIR` | Evet/hayır (0/1) | Yes/no (0/1) | Kesin (23 Aralık) | §5.3 |
| A sütunu | `ETIKET_ANALIZ_ALFA` | Analiz α'sı | Analysis α | Kesin (23 Aralık) | §5.10 |
| A sütunu (sayı sonucu) | `ETIKET_ORTALAMA` | Tabaka ağırlıklı ortalama | Stratum-weighted mean | Kesin (23 Aralık) | K7 |
| A sütunu (0/1 sonucu) | `ETIKET_ORAN` | Tabaka ağırlıklı oran | Stratum-weighted proportion | Kesin (23 Aralık) | K7 |
| A sütunu (sayı sonucu) | `ETIKET_SS` | Standart sapma (ağırlıksız) | Standard deviation (unweighted) | Kesin (23 Aralık) | K7 |
| A sütunu (sayı sonucu) | `ETIKET_G` | Hedges' g | Hedges' g | Kesin (23 Aralık) | §4.2 |
| A sütunu, cümle (K1; iki sonuç türünde de) | `NEDEN_KUCUK_GRUP` | Gruplardan birinde analize giren kişi sayısı 3'ten az olduğu için grupların özet değerleri verilmiyor; bu değerler tek tek kişilerin sonuçlarını ele verebilirdi. | Group summaries are not shown because one group has fewer than 3 people in the analysis; they could reveal individual results. | Kesin (23 Aralık) | §4.2, §5.8 (§4.3 son madde) |
| A sütunu, cümle (SD_p = 0) | `NEDEN_SDP_SIFIR` | Her grupta bütün sonuçlar birbirine eşit olduğu için (birleşik standart sapma 0) g hesaplanamıyor. | Hedges' g cannot be computed because all outcomes are equal within each group (pooled standard deviation is 0). | Kesin (23 Aralık) | K6 (§4.3 son madde) |
| A sütunu (sayı sonucu); yön grup adlarıyla | `ETIKET_ETKI` + " ({grup1} − {grup2})" | Tahmin edilen etki, τ̂ ({grup1} − {grup2}) | Estimated effect, τ̂ ({grup1} − {grup2}) | Kesin (23 Aralık) | §4.1 madde 1 |
| A sütunu (0/1 sonucu); yön grup adlarıyla | `ETIKET_ORAN_FARKI` + " ({grup1} − {grup2})" | Oranlar arasındaki fark, τ̂ ({grup1} − {grup2}) | Difference in proportions, τ̂ ({grup1} − {grup2}) | Kesin (23 Aralık) | §4.1 madde 5 |
| A sütunu | `ETIKET_P` | p (iki yönlü) | p (two-sided) | Kesin (23 Aralık) | Karar 4 |
| A sütunu | `ETIKET_KARAR` | Karar | Decision | Kesin (23 Aralık) | Karar 4 |
| B sütunu (p ≤ α) | `KARAR_ANLAMLI` | Anlamlı (p ≤ α) | Significant (p ≤ α) | Kesin (23 Aralık) | Karar 4 |
| B sütunu (p > α) | `KARAR_ANLAMSIZ` | Anlamlı değil (p > α) | Not significant (p > α) | Kesin (23 Aralık) | Karar 4 |
| A sütunu | `ETIKET_MC_SE` | p'nin Monte Carlo standart hatası | Monte Carlo standard error of p | Kesin (23 Aralık) | Karar 5 madde 3 |
| A sütunu, cümle (\|p − α\| < 2·SE) | `MC_DUYARLI` | p, α'ya Monte Carlo standart hatasının iki katından daha yakın; bu yüzden karar, referans atamaların rastgele seçiminden etkilenebilir. Raporda p'yi standart hatasıyla birlikte verin. | p is within two Monte Carlo standard errors of α, so the decision may depend on which reference assignments were drawn. Report p together with its standard error. | Kesin (23 Aralık) | Karar 5 madde 3 |
| A sütunu; {düzey} = (1 − α) · 100 (α = 0,05'te 95, α = 0,01'de 99) | `ARALIK_ONEK` + {düzey} + " " + `ETIKET_ARALIK` | %{düzey} güven aralığı (alt, üst) | {düzey}% confidence interval (lower, upper) | Kesin (23 Aralık) | Karar 4 |
| B sütunu (bütün gerçek sayılar) | `ARALIK_SINIRSIZ` | Güven aralığı sınırsız: referans atamalarının α/2'den büyük bir bölümü, etki ne olursa olsun en az gözlenen kadar uç sonuç verdiği için hiçbir etki değeri reddedilemiyor. | The confidence interval is unbounded: more than α/2 of the reference assignments give a result at least as extreme as the observed one whatever the effect, so no effect value can be rejected. | Kesin (23 Aralık) | Karar 4 madde 6 |
| B sütunu (0/1 sonucu) | `ARALIK_IKILI_YOK` | Evet/hayır sonuçta güven aralığı verilmez: aralığın dayandığı “herkeste aynı etki” varsayımı 0/1 bir sonuçta geçerli olamaz. | No confidence interval is given for a yes/no outcome: the interval assumes the same effect for everyone, which cannot hold for a 0/1 outcome. | Kesin (23 Aralık) | §4.1 madde 5 |
| A sütunu, cümle (τ̂ tanımsız; tek başına) | `TAU_TANIMSIZ` | Bütün tabakalar düştü: her tabakada gruplardan birinde sonucu olan kimse yok. Etki ve p hesaplanamıyor; yalnızca ayrılma raporu verilir. | All strata dropped out: in every stratum, one of the groups has no one with an outcome. The effect and p cannot be computed; only the attrition report is given. | Kesin (23 Aralık) | Karar 2, boş tabaka kuralı madde 4; kesin metinlerin koşulları, madde 1 |
| A sütunu, cümle (tahmin varken ve herkes atanmadıysa); yalnızca {e}: eksik bilgi yüzünden dışarıda kalanlar | `TASARIM_ONCE` {N} `TASARIM_ORTA` {m} `TASARIM_ATANDI` ({e} `TASARIM_EKSIK` `TASARIM_DISARIDA`). `TASARIM_SONRA` | Listedeki {N} kişiden {m} kişi atandı ({e} kişi eksik bilgi yüzünden dışarıda kaldı). Etki tahmini listenin tamamı için değil, atananlar içindir. | {m} of the {N} people in the list were assigned ({e} left out because of missing information). The effect estimate refers to the assigned people, not the whole list. | Kesin (23 Aralık) | Karar 3 madde 4; kesin metinlerin koşulları, madde 2 |
| Aynı cümle; yalnızca {r}: rastgele seçimle dışarıda kalanlar | `TASARIM_ONCE` {N} `TASARIM_ORTA` {m} `TASARIM_ATANDI` ({r} `TASARIM_RASTGELE` `TASARIM_DISARIDA`). `TASARIM_SONRA` | Listedeki {N} kişiden {m} kişi atandı ({r} kişi rastgele seçimle dışarıda kaldı). Etki tahmini listenin tamamı için değil, atananlar içindir. | {m} of the {N} people in the list were assigned ({r} left out by random selection). The effect estimate refers to the assigned people, not the whole list. | Kesin (23 Aralık) | aynı |
| Aynı cümle; ikisi birden | `TASARIM_ONCE` {N} `TASARIM_ORTA` {m} `TASARIM_ATANDI` ({e} `TASARIM_EKSIK`, {r} `TASARIM_RASTGELE` `TASARIM_DISARIDA`). `TASARIM_SONRA` | Listedeki {N} kişiden {m} kişi atandı ({e} kişi eksik bilgi yüzünden, {r} kişi rastgele seçimle dışarıda kaldı). Etki tahmini listenin tamamı için değil, atananlar içindir. | {m} of the {N} people in the list were assigned ({e} left out because of missing information, {r} by random selection). The effect estimate refers to the assigned people, not the whole list. | Kesin (23 Aralık) | aynı |
| A sütunu, cümle (tahmin varken) | `IKI_KATMAN_A` | Bu tahmin sonucu olan kişileri karşılaştırır; tabakalar atamadaki paylarıyla ağırlıklandırılmıştır. | This estimate compares the people with an outcome; strata are weighted by their shares at assignment. | Kesin (23 Aralık) | §4.1 madde 1 (a) |
| A sütunu, cümle (tahmin varken, hiçbir tabaka düşmediyse) | `IKI_KATMAN_B` | Sonucu eksik kişiler kendi tabakasında ve grubunda sonucu olanlara benziyorsa, tahmin bütün atananlar için de geçerlidir. | If the people with a missing outcome resemble those with an outcome in the same stratum and group, the estimate also applies to everyone assigned. | Kesin (23 Aralık) | §4.1 madde 1 (b) |
| A sütunu, cümle (tahmin varken, bazı tabakalar düştüyse; `IKI_KATMAN_B` yerine) | `IKI_KATMAN_B_DUSEN` | Sonucu eksik kişiler kendi tabakasında ve grubunda sonucu olanlara benziyorsa, tahmin düşmeyen tabakalardaki bütün atananlar için de geçerlidir. | If the people with a missing outcome resemble those with an outcome in the same stratum and group, the estimate also applies to everyone assigned in the strata that did not drop out. | Kesin (23 Aralık) | §4.1 madde 1 (b); kesin metinlerin koşulları, madde 4 |
| A sütunu, cümle (tahmin varken) | `SIFIR_HIPOTEZI` | p değeri, “müdahale ne sonucu ne de ayrılmayı etkiledi” birleşik sıfır hipotezini sınar. | The p-value tests the joint null hypothesis that the intervention affected neither the outcome nor attrition. | Kesin (23 Aralık) | Karar 1 madde 5 |
| A sütunu, cümle (aralık verildiğinde) | `ARALIK_VARSAYIMI` | Güven aralığı iki varsayıma dayanır: etki herkeste aynıdır ve müdahale kimin ayrıldığını etkilemez. | The confidence interval rests on two assumptions: the effect is the same for everyone, and the intervention does not affect who drops out. | Kesin (23 Aralık) | Karar 1 madde 5 |
| A sütunu, cümle (tahmin varken) | `COKLU_KARSILASTIRMA` | Aynı dosyadaki birden fazla sonuç sütunu analiz edilirse her biri ayrı bir testtir; bazıları yalnızca şans eseri anlamlı çıkabilir. Analiz edeceğiniz sonuçları önceden belirleyin. | If several outcome columns from the same file are analyzed, each is a separate test, and some may be significant by chance alone. Decide in advance which outcomes you will analyze. | Kesin (23 Aralık) | §4.1 madde 6 |
| A sütunu, cümle (atanmayanlarda değer varsa); {N} değeri olan atanmayan kişi sayısı | `ATANMAYAN_ONCE` … `ATANMAYAN_SONRA` | Atanmamış {N} kişinin sonuç hücresi dolu; bu değerler analize katılmadı. Beklenmiyorsa veri girişini kontrol edin. | Unassigned people with an outcome value: {N}. These values were not used in the analysis. If this is unexpected, check the data entry. | Kesin (23 Aralık) | §4.1 madde 9 |

`TASARIM` (kesin metinlerin koşulları, madde 2): {e} ve {r} atama dosyasının "Atanmama nedeni" sütunundaki "Eksik veri"
ve "Rastgele seçilmedi" sayılarıdır; Equiset bu sütunu v0.2.0'dan beri yalnızca bu iki değerle yazar. Kod onları yeniden
üretilen tasarımdan, sütunu yazan kuralla sayar (`Sayimlar::eksik_bilgi`: kodlamaya girmeyen satırlar;
`Sayimlar::rastgele_secilmedi`: kodlamada olup atanmayan kişiler); test bu sayıların sütundakilerle aynı olduğunu da
denetler. Sıfır olan neden yazılmaz; ikisi de sıfırsa (herkes atandı) cümle yazılmaz.

**Kararlar notu.** `ETKI_KIMLER` ("Tahmin edilen etki atanan (ve sonucu olan) kişiler içindir.") kaldırıldı (kesin
metinler, değişiklik özeti 4): söylediğini `IKI_KATMAN_A` ve `TASARIM` söylüyor; ikisi olmadan tek başına çıktığı bir durum
yoktu.

## Ayrılma

| Yer | Sabit | Türkçe | İngilizce | Durum | Spec karşılığı |
|---|---|---|---|---|---|
| A sütunu | `ETIKET_GENEL_AYRILMA` | Genel ayrılma | Overall attrition | Kesin (23 Aralık) | Karar 1 madde 3 |
| A sütunu; yön grup adlarıyla | `ETIKET_AYRILMA_FARKI` + " ({grup1} − {grup2})" | Ayrılma farkı ({grup1} − {grup2}) | Differential attrition ({grup1} − {grup2}) | Kesin (23 Aralık) | §5.2; beş noktadaki kararlar 1 |
| A sütunu | `ETIKET_AYRILMA_P` | Ayrılma farkının p'si (iki yönlü) | p for differential attrition (two-sided) | Kesin (23 Aralık) | §4.1 madde 2 |
| A sütunu | `ETIKET_WWC_TEMKINLI` | WWC sınıflandırması, temkinli sınır | WWC rating, cautious boundary | Kesin (23 Aralık) | bölüm 3 |
| A sütunu | `ETIKET_WWC_IYIMSER` | WWC sınıflandırması, iyimser sınır | WWC rating, optimistic boundary | Kesin (23 Aralık) | bölüm 3 |
| B sütunu | `WWC_DUSUK` | Düşük ayrılma | Low attrition | Kesin (23 Aralık) | bölüm 3 (§4.3) |
| B sütunu | `WWC_YUKSEK` | Yüksek ayrılma | High attrition | Kesin (23 Aralık) | bölüm 3 (§4.3) |
| A sütunu | `ETIKET_KAYNAK` | Kaynak | Source | Kesin (23 Aralık) | bölüm 3 |
| B sütunu | `wwc::WWC_KAYNAK` | What Works Clearinghouse, Procedures and Standards Handbook, sürüm 5.0 (Aralık 2022 gözden geçirmesi), Tablo C.1, s. 150–151; PDF SHA-256 e603da1684993273e8cc3a4f7ebd76060261ef61107b8db9776c99efcfaf07ea | What Works Clearinghouse, Procedures and Standards Handbook, Version 5.0 (December 2022 revision), Table C.1, pp. 150–151; PDF SHA-256 e603da1684993273e8cc3a4f7ebd76060261ef61107b8db9776c99efcfaf07ea | K (Görev 6; değişmez) | bölüm 3 |

## Analiz örneğinde denge

Sıra: K3e cümlesi (tabakalama etkinse) → boş satır → başlık ve satırlar → K3a/K3b özet satırı → boş satır → grup
başlığı ve grup toplamları. Gösterilecek satır kalmadıysa başlık ve boş satır yazılmaz; sayfada K3e cümlesi ve grup
toplamları kalır (K3e). Tabakalama tek tabakaya çöktüyse (`StrataPlan.etkin` değil) K3e cümlesi yazılmaz; tabakalama
sütunları öteki seçenekli bilgiler gibi gösterilir (K3a/K3b) ve başlık A1'dedir.

| Yer | Sabit | Türkçe | İngilizce | Durum | Spec karşılığı |
|---|---|---|---|---|---|
| A1 (S2 durumunda sayfanın tek içeriği) | `ANALIZ_ORNEGI_DENGESI_YOK` | Bu sayfa gösterilmiyor: gruplar küçük ya da sonucu eksik kişi çok az olduğu için tablo, tek tek kişilerin bilgilerini ele verebilirdi. | This sheet is not shown: because the groups are small or very few people are missing an outcome, the table could reveal information about individuals. | Kesin (23 Aralık) | S2 |
| A1, satırların üstünde (tabakalama etkinse); {sütun adları} "Her seçeneği gruplara orantılı dağıt" işaretli sütunların adları, atama dosyasındaki sırayla, ", " ile birleşik | `K3E_ONCE` + " ({sütun adları}) " + `K3E_SONRA` | Tabakalamada kullanılan bilgiler ({sütun adları}) bu sayfada yok: analiz her tabakayı kendi içinde karşılaştırıp tabakaları atamadaki paylarıyla ağırlıklandırdığı için bu bilgiler tahminde zaten dengelidir. | Variables used for stratification ({sütun adları}) are not shown on this sheet: because the analysis compares the groups within each stratum and weights strata by their shares at assignment, these variables are already balanced in the estimate. | Kesin (23 Aralık) | K3e |
| Başlık (A; K3e cümlesi varsa A3, yoksa A1) | `ETIKET_BILGI` | Bilgi | Variable | Kesin (23 Aralık) | Karar 1 madde 4 |
| Başlık (B) | `ETIKET_SECENEK` | Seçenek | Category | Kesin (23 Aralık) | Karar 1 madde 4 |
| Başlık (C) | `ETIKET_SMD_ATAMA` | SMD (atamada) | SMD (at assignment) | Kesin (23 Aralık) | Görev 11 kararı 1 |
| Başlık (D) | `ETIKET_SMD_ANALIZ` | SMD (analiz örneğinde) | SMD (analysis sample) | Kesin (23 Aralık) | Görev 11 kararı 1 |
| Satırların altında, gizlenen satır varsa; {N} gizlenen satır sayısı (az kişili seçenekler, tamamlayıcı gizlenenler, az eksikli göstergeler; K3e'nin çıkardığı tabakalama satırları sayılmaz) | `AZ_KISILI_SECENEK_ONCE` … `AZ_KISILI_SECENEK_SONRA` | Az kişili seçenekleri korumak için {N} satır gösterilmiyor. | Rows hidden to protect categories with few people: {N}. | Kesin (23 Aralık) | K3a/K3b |
| Grup başlığı | `grup_adlari` | {grup1} · {grup2} | {grup1} · {grup2} | Kesin (23 Aralık) | beş noktadaki kararlar 1 |
| A sütunu (grup toplamları) | `ETIKET_N_ANALIZ` | Analize giren | Analyzed | Kesin (23 Aralık) | K3 |

`ETIKET_N_ANALIZ`: bu satırdaki sayılar (`AnalizOrnegiDengesi::n_deney/n_kontrol`) Özet'teki "Analize giren" ile aynı
kişileri sayar. Denge raporu, analiz örneği maskesinin (`ozet::analiz_ornegi`: düşmeyen tabakalarda sonucu olanlar)
dışındakiler `Atanmadi` yapılarak hesaplanır ve Deney/Kontrol'deki kişileri sayar; Özet'in `analize_giren`'i aynı
maskeyle sayılır. Bu yüzden etiket de "Analize giren"dir (kesin metin dosyasındaki not).

Satır adları (A ve B sütunu) atama dosyasının sütun ve seçenek adlarıdır; çekirdekten gelen düzey adları için bkz.
"Çekirdekten gelen metinler".

## Tabakalar

| Yer | Sabit | Türkçe | İngilizce | Durum | Spec karşılığı |
|---|---|---|---|---|---|
| Başlık | `ETIKET_TABAKA` | Tabaka | Stratum | Kesin (23 Aralık) | §4.2 |
| Başlık | `ETIKET_M_S` | Atanan kişi, toplam (m_s) | Assigned, total (m_s) | Kesin (23 Aralık) | §4.2 |
| Başlık | `ETIKET_TASARIM_AGIRLIGI` | Tasarım ağırlığı | Design weight | Kesin (23 Aralık) | Görev 8 kararı 1 |
| Başlık | `ETIKET_ANALIZ_AGIRLIGI` | Analizde kullanılan ağırlık | Weight used in analysis | Kesin (23 Aralık) | Görev 8 kararı 1 |
| Başlık (×4) | `ETIKET_ATANAN` / `ETIKET_SONUCLU` + " ({grup})" | Atanan ({grup1}) · Atanan ({grup2}) · Sonucu olan ({grup1}) · Sonucu olan ({grup2}) | Assigned ({grup1}) · Assigned ({grup2}) · With outcome ({grup1}) · With outcome ({grup2}) | Kesin (23 Aralık) | §4.2; beş noktadaki kararlar 1 |
| Başlık | `ETIKET_DURUM` | Durum | Status | Kesin (23 Aralık) | §4.2 |
| Durum sütunu | `DUSTU` | düştü | dropped | Kesin (23 Aralık) | Görev 8 kararı 1 |
| Analiz ağırlığı sütunu (düşen tabaka) | `TIRE` | — | — | Kesin (23 Aralık) | Görev 8 kararı 1 |
| "Sonucu olan" iki hücresi, K3d ile gizlenen tabakada (boş bırakılmaz) | `K3D_GIZLI` | gizli | hidden | Kesin (23 Aralık) | K3d; Görev 11 düzeltme turu 3 |
| Tablonun hemen altında, K3d ile gizlenen tabaka varsa; {N} gizlenen tabaka sayısı | `K3D_TABAKA_ONCE` … `K3D_TABAKA_SONRA` | Az kişili tabakaları korumak için {N} tabakada sonucu olan kişi sayıları gösterilmiyor. | Strata whose outcome counts are hidden to protect small strata: {N}. | Kesin (23 Aralık) | K3d |
| Bir boş satırdan sonra, yalnızca bazı tabakalar düştüyse (hepsi düştüyse yazılmaz) | `DUSEN_TABAKA` | “düştü” işaretli tabakalarda gruplardan birinde sonucu olan kimse kalmadığı için bu tabakalar analize girmedi. Kalan tabakaların ağırlıkları, toplamları 1 olacak biçimde yeniden ölçeklendi; bu yüzden tahmin düşen tabakaları temsil etmez. | Strata marked “dropped” have no one with an outcome in one of the groups, so they were left out of the analysis. The weights of the remaining strata were rescaled to sum to 1; the estimate therefore does not represent the dropped strata. | Kesin (23 Aralık) | Karar 2, boş tabaka kuralı madde 6; kesin metinlerin koşulları, madde 3 |
| A sütunu (düşen tabaka varsa, hepsi düştüyse de) | `ETIKET_HESAP_DISI` | Düşen tabakalardaki atanan kişilerin payı | Share of assigned people in dropped strata | Kesin (23 Aralık) | Karar 2, boş tabaka kuralı madde 6 |

Tabaka adları (A sütunu) atama dosyasının seçenek adlarından ve çekirdekten gelir; bkz. "Çekirdekten gelen metinler".

## Randomizasyon dağılımı

| Yer | Sabit | Türkçe | İngilizce | Durum | Spec karşılığı |
|---|---|---|---|---|---|
| A1 (histogram varken) | `DAGILIM_ACIKLAMA` | Etki yokken (τ₀ = 0) referans atamalarında istatistiğin dağılımı; 40 eşit genişlikte sınıf. p, gözlenen τ̂'nın bu dağılımın neresine düştüğüne bakar. | Distribution of the statistic over the reference assignments under no effect (τ₀ = 0), in 40 equal-width bins. The p-value reflects where the observed τ̂ falls in this distribution. | Kesin (23 Aralık) | K12 |
| Başlık | `ETIKET_SINIF_ALT` | Sınıfın alt sınırı | Bin lower bound | Kesin (23 Aralık) | K12 |
| Başlık | `ETIKET_SINIF_UST` | Sınıfın üst sınırı | Bin upper bound | Kesin (23 Aralık) | K12 |
| Başlık | `ETIKET_SIKLIK` | Sıklık | Frequency | Kesin (23 Aralık) | K12 |
| D sütunu, gözlenen τ̂'nın sınıfında | `GOZLENEN_ISARETI` | ◀ gözlenen τ̂ | ◀ observed τ̂ | Kesin (23 Aralık) | K12 |
| A sütunu | `ETIKET_GOZLENEN` | Gözlenen τ̂ | Observed τ̂ | Kesin (23 Aralık) | K12 |
| A sütunu | `ETIKET_TANIMSIZ` | İstatistiği hesaplanamayan referans ataması (histogramda yok) | Reference assignments with undefined statistic (not in histogram) | Kesin (23 Aralık) | K12 |
| A1 (K2: küçük örnek) | `HISTOGRAM_YOK` | Gruplar küçük olduğu için randomizasyon dağılımının histogramı gösterilmiyor; histogram tek tek kişilerin sonuçlarını ele verebilirdi. | The histogram of the randomization distribution is not shown because the groups are small; it could reveal individual results. | Kesin (23 Aralık) | K2 |
| A1 (τ̂ tanımsız) | `DAGILIM_TAU_YOK` | Bütün tabakalar düştüğü için randomizasyon dağılımı gösterilmiyor. | The randomization distribution is not shown because all strata dropped out. | Kesin (23 Aralık) | Görev 11 kararı 7 |

## Parametreler (A: anahtar, B: açıklama, C: değer)

Çalışma ölçümleri (proje sahibi, 22 Aralık 2026): `analiz_zamani`, `on_cekim_deneme`, `on_cekim_kabul`,
`on_cekim_kabul_orani`, `on_cekim_farkli_atama` ve `sure_sn`. Sonucun dışındadır; yalnızca bu satırlarda yazılır,
analiz JSON'unda yoktur. Aynı dosyanın iki analizi yalnızca bu satırlarda (ve dosyanın oluşturma tarihinde) ayrışabilir.
Aşağıda "Yer" sütununda "(çalışma ölçümü)" diye işaretlidir; açıklamaları "her çalıştırmada değişir/değişebilir" der.

| Yer | Sabit | Türkçe | İngilizce | Durum | Spec karşılığı |
|---|---|---|---|---|---|
| Başlık A1 | `ETIKET_ANAHTAR` | Anahtar | Key | Kesin (23 Aralık) | Görev 11 kararı 5 |
| Başlık B1 | `ETIKET_ACIKLAMA` | Açıklama | Description | Kesin (23 Aralık) | Görev 11 kararı 5 |
| Başlık C1 | `ETIKET_DEGER` | Değer | Value | Kesin (23 Aralık) | Görev 11 kararı 5 |
| `arac_surumu` | `P_ARAC_SURUMU` | Araç sürümü | Tool version | Kesin (23 Aralık) | §4.2 |
| `atama_zamani`; değer atama dosyasının Parametreler'indeki `olusturma_zamani` hücresinden olduğu gibi (metin olmayan hücre okuyucunun gösterimiyle), yoksa "-" | `P_ATAMA_ZAMANI` | Atama zamanı (atama dosyasından) | Assignment time (from the assignment file) | Kesin (23 Aralık) | beş noktadaki kararlar 2; Görev 11 kararı 4 |
| `analiz_zamani` (çalışma ölçümü) | `P_ANALIZ_ZAMANI` | Analiz zamanı (UTC; her çalıştırmada değişir) | Analysis time (UTC; differs between runs) | Kesin (23 Aralık) | Görev 11 kararı 4 |
| `dosya_sha256` | `P_DOSYA_SHA256` | Analiz edilen dosyanın SHA-256'sı | SHA-256 of the analyzed file | Kesin (23 Aralık) | §4.2, §5.5 |
| `parmak_izi` | `P_PARMAK_IZI` | Atamanın parmak izi (dosya içeriğinden hesaplanır) | Assignment fingerprint (computed from the file contents) | Kesin (23 Aralık) | §5.5 |
| `analiz_tohumu` (değer metin) | `P_ANALIZ_TOHUMU` | Analiz tohumu (atamanın tohumundan türetilir) | Analysis seed (derived from the assignment seed) | Kesin (23 Aralık) | §4.2, Karar 5 madde 2 |
| `b` | `P_B` | Referans atama sayısı (B) | Number of reference assignments (B) | Kesin (23 Aralık) | §4.2 |
| `alfa` | `P_ALFA` | Analiz α'sı | Analysis α | Kesin (23 Aralık) | §4.2 |
| `sonuc_sutunu` | `P_SONUC_SUTUNU` | Sonuç sütunu | Outcome column | Kesin (23 Aralık) | — |
| `sonuc_turu` (değer `Sayi`/`EvetHayir`) | `P_SONUC_TURU` | Sonuç türü | Outcome type | Kesin (23 Aralık) | §5.3 |
| `on_cekim_deneme` (çalışma ölçümü) | `P_ON_CEKIM_DENEME` | Ön çekim (süre tahmini için): deneme sayısı (her çalıştırmada değişebilir) | Pre-draw (for the time estimate): number of tries (may differ between runs) | Kesin (23 Aralık) | §5.6 |
| `on_cekim_kabul` (çalışma ölçümü) | `P_ON_CEKIM_KABUL` | Ön çekim: kabul edilen atama sayısı (her çalıştırmada değişebilir) | Pre-draw: accepted assignments (may differ between runs) | Kesin (23 Aralık) | §5.6 |
| `on_cekim_kabul_orani` (çalışma ölçümü) | `P_ON_CEKIM_KABUL_ORANI` | Ön çekim: kabul oranı (her çalıştırmada değişebilir) | Pre-draw: acceptance rate (may differ between runs) | Kesin (23 Aralık) | §4.2 |
| `on_cekim_farkli_atama` (çalışma ölçümü) | `P_ON_CEKIM_FARKLI` | Ön çekim: birbirinden farklı atama sayısı (her çalıştırmada değişebilir) | Pre-draw: distinct assignments (may differ between runs) | Kesin (23 Aralık) | §4.2 |
| `farkli_atama` | `P_FARKLI_ATAMA` | B referans ataması içinde birbirinden farklı olanların sayısı | Distinct assignments among the B reference assignments | Kesin (23 Aralık) | §4.2, K4 |
| `en_kucuk_p` | `P_EN_KUCUK_P` | Ulaşılabilir en küçük p | Smallest attainable p | Kesin (23 Aralık) | §4.2 |
| `tanimsiz_atama` | `P_TANIMSIZ` | İstatistiği hesaplanamayan referans ataması sayısı | Reference assignments with undefined statistic | Kesin (23 Aralık) | §4.2 |
| `ayni_bolunme` | `P_AYNI_BOLUNME` | Gözlenen atamayla aynı bölünmeyi veren referans ataması sayısı | Reference assignments giving the same split as the observed one | Kesin (23 Aralık) | §5.1 madde 1 |
| `dusen_cekilis` | `P_DUSEN_CEKILIS` | En az bir tabakası düşen referans ataması sayısı | Reference assignments with at least one dropped stratum | Kesin (23 Aralık) | Karar 5 madde 6 düzeltmesi |
| `sure_sn` (çalışma ölçümü) | `P_SURE` | Analiz süresi (saniye; her çalıştırmada değişir) | Analysis duration (seconds; differs between runs) | Kesin (23 Aralık) | §4.2 |
| `denetim_kapsami` (açıklama) | `P_DENETIM_KAPSAMI` | Denetim kapsamı | Scope of checks | Kesin (23 Aralık) | plan, "Denetim kapsamı satırı" |
| `denetim_kapsami` (değer) | `DENETIM_KAPSAMI` | Denetlenenler: sütunların sırası ve başlıkları, grup sütunu (satır satır, atama yeniden üretilerek), M değeri (bit düzeyinde) ve kimlik sütunu, dengelenen bilgiler ile APA tablosunda gösterilen bilgilerin veri özetleri (Parametreler'deki kayıtla). Öteki sütunların değerleri denetlenmez; bu değerler analizi etkilemez. | Checked: column order and headers, the group column (row by row, by reproducing the assignment), M (bit for bit), and data summaries of the identifier column, the balanced variables and the variables shown in the APA table (against the record in Parameters). Values in other columns are not checked; they do not affect the analysis. | Kesin (23 Aralık) | plan, "Sütun düzeni ve denetim kapsamının metni"; kesin metinlerin koşulları, madde 6 |
| `analiz_json_{i}` (açıklama); {i} parça sırası, {n} parça sayısı | `P_JSON` + " {i}/{n} " + `P_JSON_SONRA` | Analiz JSON'u, parça {i}/{n} — parçalar sırayla art arda birleştirilir | Analysis JSON, part {i}/{n} — concatenate the parts in order | Kesin (23 Aralık) | §4.2 |

## Çekirdekten gelen metinler

Bunlar `metinler::tr`'nin dışındaki, atama çekirdeğinin ya da okumanın metinleridir; analiz Excel'i onları olduğu
gibi yazar. Türkçe değişmez; İngilizce v0.4.0 içindir (Görev 11 gözden geçirmesi m1).

| Yer | Kaynak | Türkçe | İngilizce | Durum | Spec karşılığı |
|---|---|---|---|---|---|
| Tabakalar A sütunu (tabakasız ya da tek tabakaya çökmüş tasarım) | `strata.rs` `ETIKET_TUMU` | Tüm katılımcılar | All participants | K (v0.2; değişmez) | tabaka planı |
| Tabakalar A sütunu (birleşen küçük seçenekler ayrı bir tabaka olduğunda) | `strata.rs` `ETIKET_KUCUK` | Az kişili seçenekler | Categories with few people | K (v0.3; değişmez) | spec "Tasarımda tek kişilik ya da çok küçük tabakalar" |
| Tabakalar A sütunu (küçük seçenekler en küçük tabakaya katıldığında) | `strata.rs` (`ETIKET_KUCUK` + " + " + etiket) | Az kişili seçenekler + {tabaka} | Categories with few people + {tabaka} | K (v0.3; değişmez) | aynı |
| Tabakalar A sütunu (birden fazla tabakalama sütunu) | `strata.rs` (seçenekler " × " ile) | {seçenek} × {seçenek} | {seçenek} × {seçenek} | K (v0.2; değişmez) | tabaka planı |
| Denge B sütunu (eksik değer bir seçenek sayıldığında) | `encode/levels.rs` `DUZEY_EKSIK` | Eksik | Missing | K (v0.2; değişmez) | denge raporu |
| Denge B sütunu (birleşen az kişili seçenekler) | `encode/levels.rs` `DUZEY_DIGER` | Diğer | Other | K (v0.2; değişmez) | denge raporu |
| Denge A sütunu (sayı sütununun eksik bilgi göstergesi satırı) | `balance.rs` ("Eksik: " + başlık) | Eksik: {sütun} | Missing: {sütun} | K (v0.3; değişmez) | denge raporu |
| Parametreler C sütunu, boş değer (ör. atama zamanı yoksa) | `yaz.rs` (sonuç dosyasıyla aynı kural) | - | - | K (değişmez) | Parametreler'in boş değer düzeni |

## Hata iletileri

Analiz başlamadan (ya da ön çekimde) duran analizin iletileri (proje sahibi, 23 Aralık 2026, "Hata iletileri metin
tablosunda"). Excel'e girmez; ekranda gösterilir. Kod: `metinler::tr`'nin sabitleri; iletiler `hata.rs`'te
(`AnalizHatasi`'nın `Display`'i) ve `oku.rs`, `tasarim.rs`, `sonuc.rs`'te birleştirilir. Çekirdeğin kendi hataları
(`AnalizHatasi::Cekirdek`) çekirdeğin metniyle yazılır; bu tabloda değildir (Parametreler okunamadı ayrıntıları dışında).

İngilizce iletilerdeki sayfa ve sütun adları (Assignment, “Row no”, “Group”, “Stratum”, “Reason not assigned”,
Parameters) İngilizce sonuç dosyasındaki adlar varsayılarak yazıldı. v0.4.0'da bu adlar dosyanın kendi dilinden
gelmeli; tasarımda ele alınır.

### Sabitler

| Yer | Sabit | Türkçe | İngilizce | Durum | Spec karşılığı |
|---|---|---|---|---|---|
| Sürüm iletisi, sürümden önce | `SURUM_DESTEKLENMIYOR` | Bu dosya, analizin desteklemediği bir Equiset sürümüyle üretilmiş | This file was created with a version of Equiset that the analysis does not support | Kesin (23 Aralık) | §4.1 madde 3, §5.4 |
| Sürüm iletisi, sonda | `SURUM_DESTEKLENEN` | Analiz, Equiset v0.2.0 ve sonraki sürümlerin sonuç dosyalarıyla çalışır. | The analysis works with result files from Equiset v0.2.0 and later. | Kesin (23 Aralık) | §4.1 madde 3, §5.4 |
| `Satır no` iletisi, başta | `SATIR_NO_GECERSIZ` | Atama sayfasındaki “Satır no” sütunu değiştirilmiş. Bu sütun her kişinin özgün dosyadaki Excel satır numarasını tutar; her değer birbirinden farklı bir pozitif tam sayı olmalıdır. | The “Row no” column on the Assignment sheet has been changed. It holds each person's Excel row number in the original file; every value must be a distinct positive whole number. | Kesin (23 Aralık) | plan, "`Satır no` kuralı" |
| `Satır no` iletisi, neden (değer yineleniyor) | `SATIR_NO_YINELENEN` | bu değer başka bir satırda da var | this value also appears in another row | Kesin (23 Aralık) | plan, "`Satır no` kuralı" |
| `Satır no` iletisi, neden (değer pozitif tam sayı değil) | `SATIR_NO_TAM_SAYI_DEGIL` | pozitif tam sayı değil | not a positive whole number | Kesin (23 Aralık) | plan, "`Satır no` kuralı" |
| Yeniden üretim iletisi, başta; ardından ": " ve neden | `YENIDEN_URETILEMEDI` | Dosya, kaydedilen tasarımla uyuşmuyor; atama yeniden üretilemiyor | The file does not match the recorded design; the assignment cannot be reproduced | Kesin (23 Aralık) | §4.1 madde 3 |
| Neden: Grup sütununda tanınmayan grup adı | `GRUP_TANINMIYOR` | Grup sütununda tanınmayan bir grup adı var | The group column contains an unrecognized group name | Kesin (23 Aralık) | §4.1 madde 3 |
| Neden: sütun düzeni, başta | `SUTUNLAR_UYUSMUYOR` | Atama sayfasının sütunları Equiset'in yazdığı sırada değil | The columns of the Assignment sheet are not in the order Equiset wrote them | Kesin (23 Aralık) | §4.1 madde 3; katı düzen (20 Aralık) |
| Neden: sütun düzeni, beklenen sütunun adından önce | `SUTUN_BEKLENEN` | beklenen | expected | Kesin (23 Aralık) | katı düzen (20 Aralık) |
| Neden: sütun düzeni, bulunan sütunun adından önce | `SUTUN_BULUNAN` | bulunan | found | Kesin (23 Aralık) | katı düzen (20 Aralık) |
| Neden: sütun düzeni, beklenen konumda sütun yoksa sütun adı yerine | `SUTUN_YOK` | (sütun yok) | (no column) | Kesin (23 Aralık) | katı düzen (20 Aralık) |
| Neden: sütun düzeni, sonda | `SONUC_SUTUNU_EN_SAGA` | Sonuç sütununu en sağa, Equiset'in eklediği dört sütundan (Satır no, Grup, Tabaka, Atanmama nedeni) sonra ekleyin; özgün sütunların yerini ve adını değiştirmeyin. | Add the outcome column at the far right, after the four columns Equiset added (Row no, Group, Stratum, Reason not assigned); do not move or rename the original columns. | Kesin (23 Aralık) | katı düzen (20 Aralık) |
| Birleştirilmiş hücre iletisi, başta; ardından ": " ve bölge | `BIRLESIK_HUCRE` | Atama sayfasında birleştirilmiş hücre var | The Assignment sheet contains merged cells | Kesin (23 Aralık) | birleştirilmiş hücre kuralı (20 Aralık) |
| Birleştirilmiş hücre iletisi, sonda | `BIRLESIK_HUCRE_KALDIR` | Birleştirmeyi kaldırın; her kişinin değeri kendi satırında olsun. | Unmerge them so that each person's value is in their own row. | Kesin (23 Aralık) | birleştirilmiş hücre kuralı (20 Aralık) |
| Neden: Grup sütunu yeniden üretimden farklı, başta | `GRUP_FARKLI` | Grup sütunu, yeniden üretilen atamayla aynı değil | The group column differs from the reproduced assignment | Kesin (23 Aralık) | Görev 2, birinci denetim |
| Grup sütunu nedeninde dosyadaki grubun önünde; M iletisinde dosyadaki M'nin önünde | `GRUP_DOSYADA` | dosyada | in the file | Kesin (23 Aralık) | Görev 2; §5.7 |
| Grup sütunu nedeninde yeniden üretilen grubun önünde; M iletisinde yeniden üretilen M'nin önünde | `GRUP_URETILEN` | yeniden üretimde | reproduced | Kesin (23 Aralık) | Görev 2; §5.7 |
| Yeniden üretim iletisinin sonunda, Atama'daki satır sayısı Parametreler'deki kişi sayısından azsa | `SATIR_SILMEYIN` | Sonucu olmayan kişinin satırını silmeyin; sonuç hücresini boş bırakın. | Do not delete the row of a person without an outcome; leave the outcome cell empty. | Kesin (23 Aralık) | §4.1 madde 3; plan, "Satır iletisi (seçenek B)"; kesin metinlerin koşulları, madde 7 |
| M iletisi, başta | `M_TUTMADI` | Atamanın M değeri yeniden üretilemedi; dosya, kaydedilen tasarımla uyuşmuyor | The assignment's M value could not be reproduced; the file does not match the recorded design | Kesin (23 Aralık) | §5.7, Karar 3 madde 2 |
| Neden: veri özetleri farklı; ardından ": “{sütun}”" (ilk farklı sütun bulunursa) | `VERI_OZETI_FARKLI` | Atama dosyasındaki bir sütunun değerleri atamadan sonra değiştirilmiş | The values of a column in the assignment file have changed since the assignment | Kesin (23 Aralık) | Görev 2, üçüncü denetim; kesin metinlerin koşulları, madde 6 |
| Kimlik yerine `Satır no` gösterilirken önek (sorunlu hücre listesi); `Satır no` iletisinde ve Grup sütunu nedeninde satır numarasından önce | `SATIR` | Satır | Row | Kesin (23 Aralık) | plan, "Satır N" biçimi (20 Aralık) |
| Tanınmayan grup adı nedeninde satır numarasından önce | `SATIR_KUCUK` | satır | row | Kesin (23 Aralık) | kesin metinler, değişiklik özeti 10 |
| Sorunlu hücre listesinde değer yerine: yalnızca boşluk içeren metin | `DEGER_BOSLUK` | (yalnızca boşluk) | (spaces only) | Kesin (23 Aralık) | düzeltme turu 1 (20 Aralık) |
| Sorunlu hücre listesinde değer yerine: formülün verdiği boş metin | `DEGER_BOS_METIN` | (formülden boş metin) | (empty text from a formula) | Kesin (23 Aralık) | düzeltme turu 1 (20 Aralık) |
| Sorunlu hücre listesinde değer yerine: tarih hücresi | `DEGER_TARIH` | (tarih) | (date) | Kesin (23 Aralık) | düzeltme turu 1 (20 Aralık) |
| İletilerde mantıksal hücrenin değeri (doğru) | `MANTIKSAL_DOGRU` | DOĞRU | TRUE | Kesin (23 Aralık) | kesin metinler, değişiklik özeti 10 |
| İletilerde mantıksal hücrenin değeri (yanlış) | `MANTIKSAL_YANLIS` | YANLIŞ | FALSE | Kesin (23 Aralık) | kesin metinler, değişiklik özeti 10 |
| Sayı olmayan değer iletisi, başta | `SAYI_DEGIL` | Sonuç sütununda sayı olmayan değerler var. Eksik sonuç için hücreyi boş bırakın; NA, - ya da metin olarak yazılmış sayı kabul edilmez. | The outcome column contains values that are not numbers. Leave the cell empty for a missing outcome; NA, - or numbers stored as text are not accepted. | Kesin (23 Aralık) | §4.1 madde 8 |
| Evet/hayır iletisi, başta | `IKI_DEGERLI_KOD` | Evet/hayır sonucu yalnızca 0 ve 1 olabilir; 1, olayın gerçekleştiğini gösterir. Sütunu 0/1 olarak yeniden kodlayın. | A yes/no outcome may only contain 0 and 1, where 1 means the event occurred. Recode the column as 0/1. | Kesin (23 Aralık) | §4.1 madde 5 |
| Evet/hayır iletisi, `IKI_DEGERLI_KOD`'dan sonra | `IKIDEN_FAZLA_SECENEK` | İkiden fazla seçenekli sonuç desteklenmez. | Outcomes with more than two categories are not supported. | Kesin (23 Aralık) | §4.1 madde 5 |
| Sorunlu hücre listesinin son satırında, listelenmeyen hücre sayısından önce | `VE_KALAN` | Listelenmeyen hücre sayısı | Cells not listed | Kesin (23 Aralık) | §4.1 madde 8 |
| Ön çekim iletisi, başta | `ON_CEKIM_KABUL_YOK` | Analiz yapılamıyor: ön çekimde, atamadaki denge eşiğini karşılayan hiçbir referans ataması bulunamadı | The analysis cannot run: the pre-draw found no reference assignment that meets the balance threshold used at assignment | Kesin (23 Aralık) | §5.6 |
| Ön çekim iletisi, deneme sayısından sonra | `DENEME` | deneme | tries | Kesin (23 Aralık) | §5.6 |
| İç hata iletisi, başta; ardından ": " ve ayrıntı | `IC_HATA` | İç hata | Internal error | Kesin (23 Aralık) | — |

### Parametreler okunamadı ayrıntıları

Çekirdeğin `ParametrelerOkunamadi` iletisine eklenen ayrıntılar (`oku.rs`). Sabit adları uygulayıcınındır (kesin
metinler, değişiklik özeti 10).

| Yer | Sabitler ve biçim | Türkçe | İngilizce | Durum |
|---|---|---|---|---|
| Parametreler sayfası yok | “{sayfa}” + " " + `OKUNAMADI_SAYFA_YOK` | “{sayfa}” sayfası yok | sheet “{sayfa}” is missing | Kesin (23 Aralık) |
| `arac_surumu` değeri metin değil | {arac_surumu} + " " + `OKUNAMADI_DEGER_METIN_DEGIL` | {arac_surumu} değeri metin değil | the {arac_surumu} value is not text | Kesin (23 Aralık) |
| `arac_surumu` satırı yok | {arac_surumu} + " " + `OKUNAMADI_SATIR_YOK` | {arac_surumu} satırı yok | the {arac_surumu} row is missing | Kesin (23 Aralık) |
| Sürüm metni çözülemedi | {arac_surumu} + " " + `OKUNAMADI_SURUM` + ": " + {sürüm} | {arac_surumu} okunamadı: {sürüm} | {arac_surumu} could not be read: {sürüm} | Kesin (23 Aralık) |
| `atama_basliklari` ek sütunlarla bitmiyor | "atama_basliklari, " + `OKUNAMADI_EK_SUTUNLAR` | atama_basliklari, Equiset'in eklediği sütunlarla bitmiyor | atama_basliklari does not end with the columns Equiset added | Kesin (23 Aralık) |
| Kimlik sütunu özgün sütunlarda yok; {sütun} sütunun adı (yapılandırmadaki sütun tanımının başlığı; kesin metinlerin koşulları, madde 7) | `OKUNAMADI_KIMLIK_ONCE` + " “{sütun}” " + `OKUNAMADI_KIMLIK_SONRA` | kimlik sütunu “{sütun}” yok | identifier column “{sütun}” is missing | Kesin (23 Aralık) |
| Aynı durum, sütunun adı hiçbir yerde yoksa; {n} 1'den sayılan sıra numarası (altın analiz dosyaları kararı, madde 3) | `OKUNAMADI_KIMLIK_ONCE` + " ({n}" + `OKUNAMADI_KIMLIK_SIRA` + ") " + `OKUNAMADI_KIMLIK_SONRA` | kimlik sütunu ({n}. sütun) yok | identifier column (column {n}) is missing | Kesin (23 Aralık) |

### Birleşik iletiler

Sabitler iletide aşağıdaki biçimlerde birleşir. İngilizce biçim aynıdır (sabitlerin İngilizcesiyle).

| İleti (`AnalizHatasi`) | Biçim |
|---|---|
| `AnalizSurumDesteklenmiyor` | `SURUM_DESTEKLENMIYOR` ({sürüm}). `SURUM_DESTEKLENEN` |
| `AnalizSatirNo` | `SATIR_NO_GECERSIZ` `SATIR` {satır}: “{değer}”, `SATIR_NO_YINELENEN` ya da `SATIR_NO_TAM_SAYI_DEGIL`. |
| `AnalizSayiDegil` | `SAYI_DEGIL`; ardından en çok 20 satır "{kimlik}: “{değer}”"; listelenmeyen varsa son satır "`VE_KALAN`: {N}". {kimlik} kimlik hücresi ya da "`SATIR` {satır}"; {değer} hücre metni ya da `DEGER_BOSLUK`, `DEGER_BOS_METIN`, `DEGER_TARIH`, `MANTIKSAL_DOGRU`, `MANTIKSAL_YANLIS` |
| `AnalizIkiDegerliKod` | `IKI_DEGERLI_KOD` `IKIDEN_FAZLA_SECENEK`; ardından `AnalizSayiDegil`'deki gibi liste |
| `AnalizYenidenUretilemedi` | `YENIDEN_URETILEMEDI`: {neden}. Neden yeniden üretimdense (Grup sütunu farklı, veri özetleri farklı ya da çekirdeğin yeniden üretimdeki hatası, çekirdeğin metniyle) ve Atama'daki satır sayısı Parametreler'deki kişi sayısından azsa {neden} sonuna ". `SATIR_SILMEYIN`" eklenir; okumadan gelen nedenlerde (sütun düzeni, tanınmayan grup adı) eklenmez |
| Neden: sütun düzeni | `SUTUNLAR_UYUSMUYOR`: `SUTUN_BEKLENEN` “{sütun}”, `SUTUN_BULUNAN` “{sütun}” (sütun yoksa “`SUTUN_YOK`”). `SONUC_SUTUNU_EN_SAGA` |
| Neden: tanınmayan grup adı | `GRUP_TANINMIYOR`: `SATIR_KUCUK` {satır}, “{değer}” |
| Neden: Grup sütunu farklı | `GRUP_FARKLI`: `SATIR` {satır}, `GRUP_DOSYADA` “{grup}”, `GRUP_URETILEN` “{grup}” |
| Neden: veri özetleri farklı | `VERI_OZETI_FARKLI`: “{sütun}” (sütun bulunamazsa yalnızca `VERI_OZETI_FARKLI`) |
| `AnalizMTutmadi` | `M_TUTMADI`: `GRUP_DOSYADA` {M}, `GRUP_URETILEN` {M}. |
| `AnalizBirlesikHucre` | `BIRLESIK_HUCRE`: {bölge}. `BIRLESIK_HUCRE_KALDIR` ({bölge} "F12:F13" biçiminde) |
| `AnalizOnCekimKabulYok` | `ON_CEKIM_KABUL_YOK` ({deneme} `DENEME`). |
| `IcHata` | `IC_HATA`: {ayrıntı} |

### Koda gömülü metinler

Görev 11 tur 5 gözden geçirmesinin (M3) listelediği gömülü metinler kesin metinler turunda (kesin metinler, değişiklik
özeti 10) `metinler::tr`'ye alındı:

| Eski yer | Eski metin | Sabit |
|---|---|---|
| `hata.rs`, `AnalizSatirNo` iletisi | Satır | `SATIR` |
| `oku.rs`, `GRUP_TANINMIYOR` nedeni | satır | `SATIR_KUCUK` |
| `oku.rs`, `hucre_metni` (mantıksal hücre) | DOĞRU / YANLIŞ | `MANTIKSAL_DOGRU` / `MANTIKSAL_YANLIS` |
| `oku.rs`, Parametreler okunamadı ayrıntıları | "{sayfa}" sayfası yok; {arac_surumu} değeri metin değil; {arac_surumu} satırı yok; {arac_surumu} çözülemedi: {sürüm}; atama_basliklari ek sütunlarla bitmiyor; kimlik sütunu {sıra} yok | `OKUNAMADI_SAYFA_YOK`, `OKUNAMADI_DEGER_METIN_DEGIL`, `OKUNAMADI_SATIR_YOK`, `OKUNAMADI_SURUM`, `OKUNAMADI_EK_SUTUNLAR`, `OKUNAMADI_KIMLIK_ONCE`/`OKUNAMADI_KIMLIK_SONRA` |

Kullanıcıya görünebilen başka gömülü metin kalmadı. `IcHata` ayrıntıları (ör. "bitir: ön çekim yapılmadı") geliştirici
içindir ve Türkçe kalır.

## Terim sözlüğü (v0.4.0'ın İngilizce sözlüğüne başlangıç)

| Türkçe | English |
|---|---|
| bilgi (dengelenen sütun) | variable |
| seçenek | category |
| tabaka, tabakalama | stratum (çoğulu strata), stratification |
| atanan | assigned |
| sonucu olan / sonucu eksik | with outcome / missing an outcome |
| analize giren | analyzed |
| ayrılma, ayrılma farkı | attrition, differential attrition |
| referans ataması | reference assignment |
| randomizasyon dağılımı | randomization distribution |
| ön çekim | pre-draw |
| tahmin edilen etki | estimated effect |
| güven aralığı | confidence interval |
| anlamlı / anlamlı değil | significant / not significant |
| tasarım ağırlığı | design weight |
| düştü (tabaka) | dropped |
| gizli (hücre) | hidden |
| parmak izi | fingerprint |
| tohum | seed |
| temkinli / iyimser sınır (WWC) | cautious / optimistic boundary |

## Sayı biçimleri

Hücredeki değer tamdır; aşağıdakiler yalnızca gösterimdir.
- τ̂, ortalamalar, SS, aralık sınırları ve sınıf sınırları: 0.000.
- p, Monte Carlo SE ve ağırlıklar: 0.0000.
- g, SMD'ler ve analiz α'sı: 0.00.
- Ayrılma oranları, ayrılma farkı ve hesap dışı pay: yüzde, 0.0%.
- Kişi sayıları: tam sayı.
