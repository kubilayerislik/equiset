# Görev 11: analiz Excel'inin bütün metinleri

Kayıt: 21 Aralık 2026. Kaynak: Görev 11'in uygulayıcısının tablosu (`f672f9d`). Güncelleme: 23 Aralık 2026, Görev 11
düzeltme turları 1–3 ve K3e'den sonraki kod (proje sahibi, 23 Aralık 2026, "Metin tablosunun güncellenmesi"). İkinci
güncelleme: 23 Aralık 2026, Görev 11 tur 5 (proje sahibi, 23 Aralık 2026: "Gizleme kuralları en iyi çabadır", "K3e
yalnızca etkin tabakalamada", "Hata iletileri metin tablosunda"): küçük tabaka uyarısı (K5'in genişlemesi), K3e'nin
koşulu ve "Hata iletileri" bölümü. Üçüncü güncelleme: 2 Ocak 2027, Görev 20d (v0.4.0'ın metin sistemine taşıma; plan
`docs/superpowers/plans/2026-12-24-v040-ingilizce.md`, Task 20, "20d kararları").

**Kesin metinler** (proje sahibi, 23 Aralık 2026): Türkçe ve İngilizce metinler proje sahibinin kesin metin dosyasından
(`v050-analiz-kesin-metinler.md`, SHA-256 `6ac8c0fd66dd4ed036ff4436ba1ca96aa8e3323c8b7c536285c69e3c7173036b`; depoda
değil) ve plandaki "Kesin metinlerin koşulları ve ek metinler" kararından (`e582381`) aynen alındı (20d kararları, S0).
Görev 20d'nin yeni ve değişen metinleri proje sahibinindir (2 Ocak 2027); "Durum" sütununda "Kesin (2 Ocak)".

- **Kod (Görev 20d).** Metinler v0.4.0'ın metin sistemindedir: `crates/core/src/metin/`, `Metinler::analiz`
  (`tr_analiz.rs`, `en_analiz.rs`) ve analiz Excel'inin sayfa adları `Metinler::sayfa` (`tr.rs`, `en.rs`).
  Eski `analiz::metinler::tr` kaldırıldı; Türkçe metinler onunla karakter karakter aynıdır (altın analiz dosyalarının
  görünen bütün hücreleri değişmedi). Excel'i yazan dosya `crates/core/src/analiz/yaz.rs`'tir.
- **Anahtar** sütunu v0.4.0 metin tablosunun kuralıyla yazılır (`docs/superpowers/specs/2026-12-24-v040-metin-tablosu.md`,
  "Nasıl okunur"): `core:analiz.excel.etiket_p` → `TR.analiz.excel.etiket_p`; analiz sayfa adları
  `core:sayfa.ozet` …. Türkçe ve İngilizce sütunları koddaki metnin kendisidir: sabit metin harfiyen; kalıp (biçim
  işlevi) işlevin gövdesindeki dize sabitleri kaynaktaki sırayla, ` ‖ ` ile ayrılmış (`{x}` koddaki parametre ya da yerel
  değişkendir). Kod ile tablo betikle karşılaştırılır (bölüm "Karşılaştırma").
- **Dil** (20d kararları, S1/S7/S9 yerine proje sahibinin kararı): analiz Excel'i, dosya adı ve ekrandaki sonuç indirme
  anındaki arayüz dilindedir. Tabaka etiketleri ve işaretli seçenekler analiz sonucunda yapıdır; adları ekranda ve Excel
  yazıcısında arayüzün dilinde kurulur. Parametreler'deki analiz JSON'u dilden bağımsızdır (seçenek i). İletiler
  arayüzün dilindedir; içlerindeki sayfa ve sütun adları dosyadaki gerçek adlardır (S2; İngilizce dosyada donmuş
  "Row number" …).
- "Durum" sütunu: "Kesin (23 Aralık)" ve "Kesin (2 Ocak)" proje sahibinin kesin metnidir. "K (…)" önceden kararla
  verilmiş ve değişmeyen metindir.
- Değişen yerler `{…}` ile gösterilir:
  - `{grup1}`, `{grup2}`, `{grup}`: kullanıcının grup adları, atama dosyasının `group_labels`'ından
    (`AnalizSonucu::grup_adlari`; beş noktadaki kararlar 1). Sabit "Deney"/"Kontrol" metni yoktur. Farkın yönü
    değişmez: {grup1} − {grup2}.
  - `{n}`, `{m}`, `{e}`, `{r}`, `{i}`, `{duzey}`: sayılar;
  - `{adlar}` (K3e): tabakalama sütunlarının adları, ", " ile birleşik.
  - Hata iletilerinde: `{atama}`, `{satir_no}`, `{grup}`, `{tabaka}`, `{neden}` dosyadaki sayfa ve sütun adları;
    `{sayfa}` Atama sayfasının dosyadaki adı; `{adlar}` Parametreler sayfasının iki dildeki adı, arayüzün dilindeki önce
    (S6); `{anahtar}`, `{surum}`, `{sutun}` Parametreler okunamadı ayrıntılarında.

## Sayfa adları

| Yer | Anahtar | Türkçe | İngilizce | Durum | Spec karşılığı |
|---|---|---|---|---|---|
| Sayfa 1 | `core:sayfa.ozet` | Özet | Summary | Kesin (23 Aralık) | §4.2 |
| Sayfa 2 | `core:sayfa.ayrilma` | Ayrılma | Attrition | Kesin (23 Aralık) | §4.2 |
| Sayfa 3 (yalnızca ayrılma varken) | `core:sayfa.analiz_denge` | Analiz örneğinde denge | Balance (analysis sample) | Kesin (23 Aralık) | §4.2 |
| Sayfa 4 | `core:sayfa.tabakalar` | Tabakalar | Strata | Kesin (23 Aralık) | §4.2 |
| Sayfa 5 | `core:sayfa.dagilim` | Randomizasyon dağılımı | Randomization distribution | Kesin (23 Aralık) | §4.2 |
| Sayfa 6 | `core:sayfa.parametreler` (sonuç dosyasıyla ortak; v040 tablosunda) | Parametreler | Parameters | Kesin (23 Aralık) | §4.2 |

Sayfa görevleri `io::sayfa::SayfaGorevi`'dedir (`AnalizOzet`, `AnalizAyrilma`, `AnalizDenge`, `AnalizTabakalar`,
`AnalizDagilim`; Parametreler sayfası `Parametreler` görevi). Sonuç dosyası bu görevleri yazmaz.

## Ortak etiketler

| Yer | Anahtar | Türkçe | İngilizce | Durum | Spec karşılığı |
|---|---|---|---|---|---|
| Özet, Ayrılma ve Denge'de grup sütunlarının başlığı (B ve C, kalın) | (anahtar yok; `grup_adlari`) | {grup1} · {grup2} | {grup1} · {grup2} | Kesin (23 Aralık) | beş noktadaki kararlar 1 |
| Özet A sütunu, grup başlığının üstündeki bölümde | `core:analiz.excel.etiket_listede` | Listedeki kişi | People in list | Kesin (23 Aralık) | Görev 11 kararı 3; gözden geçirme Ö2 |
| Özet ve Ayrılma A sütunu | `core:analiz.excel.etiket_atanan` | Atanan | Assigned | Kesin (23 Aralık) | §5.8 |
| Özet ve Ayrılma A sütunu | `core:analiz.excel.etiket_sonuclu` | Sonucu olan | With outcome | Kesin (23 Aralık) | §5.8 |
| Özet A sütunu | `core:analiz.excel.etiket_analize_giren` | Analize giren | Analyzed | Kesin (23 Aralık) | §5.8 |

## Özet

Sıra:
1. K5 uyarısı ya da küçük tabaka uyarısı (ikisinin koşulu da sağlanıyorsa yalnızca K5 uyarısı);
2. sonuç sütunu, tür, α, listedeki kişi;
3. grup başlığı ({grup1}, {grup2}) ve sayımlar;
4. grup özetleri;
5. etki, p, karar, SE, aralık;
6. cümleler. Tahmin yokken (bütün tabakalar düştü) 5. ve 6. bölümün yerinde yalnızca `tau_tanimsiz` vardır; `tasarim`,
   `iki_katman_a`, `iki_katman_b` (ya da `iki_katman_b_dusen`), `sifir_hipotezi`, `aralik_varsayimi` ve
   `coklu_karsilastirma` yazılmaz (kesin metinlerin koşulları, madde 1). `atanmayan` cümlesi kendi koşuluyla yazılır.

| Yer | Anahtar | Türkçe | İngilizce | Durum | Spec karşılığı |
|---|---|---|---|---|---|
| A1, kalın; K5: tahmin varken analiz örneğinde, yokken sonucu olanlarda (düşen tabakalardakiler dahil) gruplardan birinde 10'dan az kişi (S4) | `core:analiz.excel.kucuk_ornek_uyarisi` | Gruplar küçük olduğu için bu dosyadaki özet değerler bile tek tek kişilerin sonuçlarını ya da kimin sonucunun eksik olduğunu ele verebilir. Bu dosyayı kişisel veri içeren bir dosya gibi saklayın ve paylaşın. | Because the groups are small, even the summary values in this file may reveal individual people's results or who is missing an outcome. Store and share this file as you would a file containing personal data. | Kesin (23 Aralık) | K5, S4; kesin metinlerin koşulları, madde 5 |
| A1, kalın; `kucuk_ornek_uyarisi` yazılmadığında, üç koşulun hepsiyle: tabakalama etkin (`StrataPlan.etkin`), atama anında bir tabakada gruplardan birinde 10'dan az kişi, en az bir atanan kişinin sonucu yok (`kucuk_tabaka_uyarisi`) | `core:analiz.excel.kucuk_tabaka_uyarisi` | Bazı tabakalar küçük olduğu için bu dosyadan kimin sonucunun eksik olduğu çıkarılabilir. Bu dosyayı kişisel veri içeren bir dosya gibi saklayın ve paylaşın. | Because some strata are small, this file may reveal which individuals are missing an outcome. Store and share this file as you would a file containing personal data. | Kesin (23 Aralık) | K5'in genişlemesi |
| A sütunu | `core:analiz.excel.etiket_sonuc_sutunu` | Sonuç sütunu | Outcome column | Kesin (23 Aralık) | §4.2 |
| A sütunu | `core:analiz.excel.etiket_sonuc_turu` | Sonuç türü | Outcome type | Kesin (23 Aralık) | §5.3 |
| B sütunu | `core:analiz.excel.tur_sayi` | Sayı | Number | Kesin (23 Aralık) | §5.3 |
| B sütunu | `core:analiz.excel.tur_evet_hayir` | Evet/hayır (0/1) | Yes/no (0/1) | Kesin (23 Aralık) | §5.3 |
| A sütunu | `core:analiz.excel.etiket_analiz_alfa` | Analiz α'sı | Analysis α | Kesin (23 Aralık) | §5.10 |
| A sütunu (sayı sonucu) | `core:analiz.excel.etiket_ortalama` | Tabaka ağırlıklı ortalama | Stratum-weighted mean | Kesin (23 Aralık) | K7 |
| A sütunu (0/1 sonucu) | `core:analiz.excel.etiket_oran` | Tabaka ağırlıklı oran | Stratum-weighted proportion | Kesin (23 Aralık) | K7 |
| A sütunu (sayı sonucu) | `core:analiz.excel.etiket_ss` | Standart sapma (ağırlıksız) | Standard deviation (unweighted) | Kesin (23 Aralık) | K7 |
| A sütunu (sayı sonucu) | `core:analiz.excel.etiket_g` | Hedges' g | Hedges' g | Kesin (23 Aralık) | §4.2 |
| A sütunu, cümle (K1; iki sonuç türünde de) | `core:analiz.excel.neden_kucuk_grup` | Gruplardan birinde analize giren kişi sayısı 3'ten az olduğu için grupların özet değerleri verilmiyor; bu değerler tek tek kişilerin sonuçlarını ele verebilirdi. | Group summaries are not shown because one group has fewer than 3 people in the analysis; they could reveal individual results. | Kesin (23 Aralık) | §4.2, §5.8 (§4.3 son madde) |
| A sütunu, cümle (SD_p = 0) | `core:analiz.excel.neden_sdp_sifir` | Her grupta bütün sonuçlar birbirine eşit olduğu için (birleşik standart sapma 0) g hesaplanamıyor. | Hedges' g cannot be computed because all outcomes are equal within each group (pooled standard deviation is 0). | Kesin (23 Aralık) | K6 (§4.3 son madde) |
| A sütunu (sayı sonucu); yön grup adlarıyla | `core:analiz.excel.etki` | Tahmin edilen etki, τ̂ ({grup1} − {grup2}) | Estimated effect, τ̂ ({grup1} − {grup2}) | Kesin (23 Aralık) | §4.1 madde 1 |
| A sütunu (0/1 sonucu); yön grup adlarıyla | `core:analiz.excel.oran_farki` | Oranlar arasındaki fark, τ̂ ({grup1} − {grup2}) | Difference in proportions, τ̂ ({grup1} − {grup2}) | Kesin (23 Aralık) | §4.1 madde 5 |
| A sütunu | `core:analiz.excel.etiket_p` | p (iki yönlü) | p (two-sided) | Kesin (23 Aralık) | Karar 4 |
| A sütunu | `core:analiz.excel.etiket_karar` | Karar | Decision | Kesin (23 Aralık) | Karar 4 |
| B sütunu (p ≤ α) | `core:analiz.excel.karar_anlamli` | Anlamlı (p ≤ α) | Significant (p ≤ α) | Kesin (23 Aralık) | Karar 4 |
| B sütunu (p > α) | `core:analiz.excel.karar_anlamsiz` | Anlamlı değil (p > α) | Not significant (p > α) | Kesin (23 Aralık) | Karar 4 |
| A sütunu | `core:analiz.excel.etiket_mc_se` | p'nin Monte Carlo standart hatası | Monte Carlo standard error of p | Kesin (23 Aralık) | Karar 5 madde 3 |
| A sütunu, cümle (\|p − α\| < 2·SE) | `core:analiz.excel.mc_duyarli` | p, α'ya Monte Carlo standart hatasının iki katından daha yakın; bu yüzden karar, referans atamaların rastgele seçiminden etkilenebilir. Raporda p'yi standart hatasıyla birlikte verin. | p is within two Monte Carlo standard errors of α, so the decision may depend on which reference assignments were drawn. Report p together with its standard error. | Kesin (23 Aralık) | Karar 5 madde 3 |
| A sütunu; {duzey} = (1 − α) · 100 (α = 0,05'te 95, α = 0,01'de 99) | `core:analiz.excel.aralik` | %{duzey} güven aralığı (alt, üst) | {duzey}% confidence interval (lower, upper) | Kesin (23 Aralık) | Karar 4 |
| B sütunu (bütün gerçek sayılar) | `core:analiz.excel.aralik_sinirsiz` | Güven aralığı sınırsız: referans atamalarının α/2'den büyük bir bölümü, etki ne olursa olsun en az gözlenen kadar uç sonuç verdiği için hiçbir etki değeri reddedilemiyor. | The confidence interval is unbounded: more than α/2 of the reference assignments give a result at least as extreme as the observed one whatever the effect, so no effect value can be rejected. | Kesin (23 Aralık) | Karar 4 madde 6 |
| B sütunu (0/1 sonucu) | `core:analiz.excel.aralik_ikili_yok` | Evet/hayır sonuçta güven aralığı verilmez: aralığın dayandığı “herkeste aynı etki” varsayımı 0/1 bir sonuçta geçerli olamaz. | No confidence interval is given for a yes/no outcome: the interval assumes the same effect for everyone, which cannot hold for a 0/1 outcome. | Kesin (23 Aralık) | §4.1 madde 5 |
| A sütunu, cümle (τ̂ tanımsız; tek başına) | `core:analiz.excel.tau_tanimsiz` | Bütün tabakalar düştü: her tabakada gruplardan birinde sonucu olan kimse yok. Etki ve p hesaplanamıyor; yalnızca ayrılma raporu verilir. | All strata dropped out: in every stratum, one of the groups has no one with an outcome. The effect and p cannot be computed; only the attrition report is given. | Kesin (23 Aralık) | Karar 2, boş tabaka kuralı madde 4; kesin metinlerin koşulları, madde 1 |
| A sütunu, cümle (tahmin varken ve herkes atanmadıysa). Üç dal: yalnızca {e} (eksik bilgi yüzünden dışarıda kalanlar), yalnızca {r} (rastgele seçimle), ikisi birden; {n} listedeki, {m} atanan kişi | `core:analiz.excel.tasarim` | {e} kişi eksik bilgi yüzünden ‖ {r} kişi rastgele seçimle ‖ {e} kişi eksik bilgi yüzünden, {r} kişi rastgele seçimle ‖ Listedeki {n} kişiden {m} kişi atandı ({nedenler} dışarıda kaldı). Etki tahmini listenin tamamı için değil, atananlar içindir. | {e} left out because of missing information ‖ {r} left out by random selection ‖ {e} left out because of missing information, {r} by random selection ‖ {m} of the {n} people in the list were assigned ({nedenler}). The effect estimate refers to the assigned people, not the whole list. | Kesin (23 Aralık) | Karar 3 madde 4; kesin metinlerin koşulları, madde 2 |
| A sütunu, cümle (tahmin varken) | `core:analiz.excel.iki_katman_a` | Bu tahmin sonucu olan kişileri karşılaştırır; tabakalar atamadaki paylarıyla ağırlıklandırılmıştır. | This estimate compares the people with an outcome; strata are weighted by their shares at assignment. | Kesin (23 Aralık) | §4.1 madde 1 (a) |
| A sütunu, cümle (tahmin varken, hiçbir tabaka düşmediyse) | `core:analiz.excel.iki_katman_b` | Sonucu eksik kişiler kendi tabakasında ve grubunda sonucu olanlara benziyorsa, tahmin bütün atananlar için de geçerlidir. | If the people with a missing outcome resemble those with an outcome in the same stratum and group, the estimate also applies to everyone assigned. | Kesin (23 Aralık) | §4.1 madde 1 (b) |
| A sütunu, cümle (tahmin varken, bazı tabakalar düştüyse; `iki_katman_b` yerine) | `core:analiz.excel.iki_katman_b_dusen` | Sonucu eksik kişiler kendi tabakasında ve grubunda sonucu olanlara benziyorsa, tahmin düşmeyen tabakalardaki bütün atananlar için de geçerlidir. | If the people with a missing outcome resemble those with an outcome in the same stratum and group, the estimate also applies to everyone assigned in the strata that did not drop out. | Kesin (23 Aralık) | §4.1 madde 1 (b); kesin metinlerin koşulları, madde 4 |
| A sütunu, cümle (tahmin varken) | `core:analiz.excel.sifir_hipotezi` | p değeri, “müdahale ne sonucu ne de ayrılmayı etkiledi” birleşik sıfır hipotezini sınar. | The p-value tests the joint null hypothesis that the intervention affected neither the outcome nor attrition. | Kesin (23 Aralık) | Karar 1 madde 5 |
| A sütunu, cümle (aralık verildiğinde) | `core:analiz.excel.aralik_varsayimi` | Güven aralığı iki varsayıma dayanır: etki herkeste aynıdır ve müdahale kimin ayrıldığını etkilemez. | The confidence interval rests on two assumptions: the effect is the same for everyone, and the intervention does not affect who drops out. | Kesin (23 Aralık) | Karar 1 madde 5 |
| A sütunu, cümle (tahmin varken) | `core:analiz.excel.coklu_karsilastirma` | Aynı dosyadaki birden fazla sonuç sütunu analiz edilirse her biri ayrı bir testtir; bazıları yalnızca şans eseri anlamlı çıkabilir. Analiz edeceğiniz sonuçları önceden belirleyin. | If several outcome columns from the same file are analyzed, each is a separate test, and some may be significant by chance alone. Decide in advance which outcomes you will analyze. | Kesin (23 Aralık) | §4.1 madde 6 |
| A sütunu, cümle (atanmayanlarda değer varsa); {n} değeri olan atanmayan kişi sayısı | `core:analiz.excel.atanmayan` | Atanmamış {n} kişinin sonuç hücresi dolu; bu değerler analize katılmadı. Beklenmiyorsa veri girişini kontrol edin. | Unassigned people with an outcome value: {n}. These values were not used in the analysis. If this is unexpected, check the data entry. | Kesin (23 Aralık) | §4.1 madde 9 |

`tasarim` (kesin metinlerin koşulları, madde 2): {e} ve {r} atama dosyasının "Atanmama nedeni" sütunundaki "Eksik veri"
ve "Rastgele seçilmedi" sayılarıdır; Equiset bu sütunu v0.2.0'dan beri yalnızca bu iki değerle yazar. Kod onları yeniden
üretilen tasarımdan, sütunu yazan kuralla sayar (`Sayimlar::eksik_bilgi`: kodlamaya girmeyen satırlar;
`Sayimlar::rastgele_secilmedi`: kodlamada olup atanmayan kişiler); test bu sayıların sütundakilerle aynı olduğunu da
denetler. Sıfır olan neden yazılmaz; ikisi de sıfırsa (herkes atandı) cümle yazılmaz.

**Kararlar notu.** `ETKI_KIMLER` ("Tahmin edilen etki atanan (ve sonucu olan) kişiler içindir.") kaldırıldı (kesin
metinler, değişiklik özeti 4): söylediğini `iki_katman_a` ve `tasarim` söylüyor; ikisi olmadan tek başına çıktığı bir
durum yoktu.

## Ayrılma

| Yer | Anahtar | Türkçe | İngilizce | Durum | Spec karşılığı |
|---|---|---|---|---|---|
| A sütunu | `core:analiz.excel.etiket_genel_ayrilma` | Genel ayrılma | Overall attrition | Kesin (23 Aralık) | Karar 1 madde 3 |
| A sütunu; yön grup adlarıyla | `core:analiz.excel.ayrilma_farki` | Ayrılma farkı ({grup1} − {grup2}) | Differential attrition ({grup1} − {grup2}) | Kesin (23 Aralık) | §5.2; beş noktadaki kararlar 1 |
| A sütunu | `core:analiz.excel.etiket_ayrilma_p` | Ayrılma farkının p'si (iki yönlü) | p for differential attrition (two-sided) | Kesin (23 Aralık) | §4.1 madde 2 |
| A sütunu | `core:analiz.excel.etiket_wwc_temkinli` | WWC sınıflandırması, temkinli sınır | WWC rating, cautious boundary | Kesin (23 Aralık) | bölüm 3 |
| A sütunu | `core:analiz.excel.etiket_wwc_iyimser` | WWC sınıflandırması, iyimser sınır | WWC rating, optimistic boundary | Kesin (23 Aralık) | bölüm 3 |
| B sütunu | `core:analiz.excel.wwc_dusuk` | Düşük ayrılma | Low attrition | Kesin (23 Aralık) | bölüm 3 (§4.3) |
| B sütunu | `core:analiz.excel.wwc_yuksek` | Yüksek ayrılma | High attrition | Kesin (23 Aralık) | bölüm 3 (§4.3) |
| A sütunu | `core:analiz.excel.etiket_kaynak` | Kaynak | Source | Kesin (23 Aralık) | bölüm 3 |
| B sütunu | `core:analiz.excel.wwc_kaynak` | What Works Clearinghouse, Procedures and Standards Handbook, sürüm 5.0 (Aralık 2022 gözden geçirmesi), Tablo C.1, s. 150–151; PDF SHA-256 e603da1684993273e8cc3a4f7ebd76060261ef61107b8db9776c99efcfaf07ea | What Works Clearinghouse, Procedures and Standards Handbook, Version 5.0 (December 2022 revision), Table C.1, pp. 150–151; PDF SHA-256 e603da1684993273e8cc3a4f7ebd76060261ef61107b8db9776c99efcfaf07ea | K (Görev 6; değişmez) | bölüm 3 |

## Analiz örneğinde denge

Sıra: K3e cümlesi (tabakalama etkinse) → boş satır → başlık ve satırlar → K3a/K3b özet satırı → boş satır → grup
başlığı ve grup toplamları. Gösterilecek satır kalmadıysa başlık ve boş satır yazılmaz; sayfada K3e cümlesi ve grup
toplamları kalır (K3e). Tabakalama tek tabakaya çöktüyse (`StrataPlan.etkin` değil) K3e cümlesi yazılmaz; tabakalama
sütunları öteki seçenekli bilgiler gibi gösterilir (K3a/K3b) ve başlık A1'dedir.

| Yer | Anahtar | Türkçe | İngilizce | Durum | Spec karşılığı |
|---|---|---|---|---|---|
| A1 (S2 durumunda sayfanın tek içeriği) | `core:analiz.excel.analiz_ornegi_dengesi_yok` | Bu sayfa gösterilmiyor: gruplar küçük ya da sonucu eksik kişi çok az olduğu için tablo, tek tek kişilerin bilgilerini ele verebilirdi. | This sheet is not shown: because the groups are small or very few people are missing an outcome, the table could reveal information about individuals. | Kesin (23 Aralık) | S2 |
| A1, satırların üstünde (tabakalama etkinse); {adlar} "Her seçeneği gruplara orantılı dağıt" işaretli sütunların adları, atama dosyasındaki sırayla, ", " ile birleşik | `core:analiz.excel.k3e` | Tabakalamada kullanılan bilgiler ({adlar}) bu sayfada yok: analiz her tabakayı kendi içinde karşılaştırıp tabakaları atamadaki paylarıyla ağırlıklandırdığı için bu bilgiler tahminde zaten dengelidir. | Variables used for stratification ({adlar}) are not shown on this sheet: because the analysis compares the groups within each stratum and weights strata by their shares at assignment, these variables are already balanced in the estimate. | Kesin (23 Aralık) | K3e |
| Başlık (A; K3e cümlesi varsa A3, yoksa A1) | `core:analiz.excel.etiket_bilgi` | Bilgi | Variable | Kesin (23 Aralık) | Karar 1 madde 4 |
| Başlık (B) | `core:analiz.excel.etiket_secenek` | Seçenek | Category | Kesin (23 Aralık) | Karar 1 madde 4 |
| Başlık (C) | `core:analiz.excel.etiket_smd_atama` | SMD (atamada) | SMD (at assignment) | Kesin (23 Aralık) | Görev 11 kararı 1 |
| Başlık (D) | `core:analiz.excel.etiket_smd_analiz` | SMD (analiz örneğinde) | SMD (analysis sample) | Kesin (23 Aralık) | Görev 11 kararı 1 |
| Satırların altında, gizlenen satır varsa; {n} gizlenen satır sayısı (az kişili seçenekler, tamamlayıcı gizlenenler, az eksikli göstergeler; K3e'nin çıkardığı tabakalama satırları sayılmaz) | `core:analiz.excel.az_kisili_secenek` | Az kişili seçenekleri korumak için {n} satır gösterilmiyor. | Rows hidden to protect categories with few people: {n}. | Kesin (23 Aralık) | K3a/K3b |
| Grup başlığı | (anahtar yok; `grup_adlari`) | {grup1} · {grup2} | {grup1} · {grup2} | Kesin (23 Aralık) | beş noktadaki kararlar 1 |
| A sütunu (grup toplamları) | `core:analiz.excel.etiket_n_analiz` | Analize giren | Analyzed | Kesin (23 Aralık) | K3 |

`etiket_n_analiz`: bu satırdaki sayılar (`AnalizOrnegiDengesi::n_deney/n_kontrol`) Özet'teki "Analize giren" ile aynı
kişileri sayar. Denge raporu, analiz örneği maskesinin (`ozet::analiz_ornegi`: düşmeyen tabakalarda sonucu olanlar)
dışındakiler `Atanmadi` yapılarak hesaplanır ve Deney/Kontrol'deki kişileri sayar; Özet'in `analize_giren`'i aynı
maskeyle sayılır. Bu yüzden etiket de "Analize giren"dir (kesin metin dosyasındaki not).

Satır adları (A ve B sütunu) atama dosyasının sütun ve seçenek adlarıdır. İşaretli seçenekler (Diğer, Eksik, DOĞRU,
YANLIŞ) ve eksik göstergesi satırı analiz sonucunda yapıdır; adları indirme dilinde yazılır (bkz. "Çekirdekten gelen
metinler").

## Tabakalar

| Yer | Anahtar | Türkçe | İngilizce | Durum | Spec karşılığı |
|---|---|---|---|---|---|
| Başlık | `core:analiz.excel.etiket_tabaka` | Tabaka | Stratum | Kesin (23 Aralık) | §4.2 |
| Başlık | `core:analiz.excel.etiket_m_s` | Atanan kişi, toplam (m_s) | Assigned, total (m_s) | Kesin (23 Aralık) | §4.2 |
| Başlık | `core:analiz.excel.etiket_tasarim_agirligi` | Tasarım ağırlığı | Design weight | Kesin (23 Aralık) | Görev 8 kararı 1 |
| Başlık | `core:analiz.excel.etiket_analiz_agirligi` | Analizde kullanılan ağırlık | Weight used in analysis | Kesin (23 Aralık) | Görev 8 kararı 1 |
| Başlık (×2: {grup1}, {grup2}) | `core:analiz.excel.atanan_grup` | Atanan ({grup}) | Assigned ({grup}) | Kesin (23 Aralık) | §4.2; beş noktadaki kararlar 1 |
| Başlık (×2: {grup1}, {grup2}) | `core:analiz.excel.sonuclu_grup` | Sonucu olan ({grup}) | With outcome ({grup}) | Kesin (23 Aralık) | §4.2; beş noktadaki kararlar 1 |
| Başlık | `core:analiz.excel.etiket_durum` | Durum | Status | Kesin (23 Aralık) | §4.2 |
| Durum sütunu | `core:analiz.excel.dustu` | düştü | dropped | Kesin (23 Aralık) | Görev 8 kararı 1 |
| Analiz ağırlığı sütunu (düşen tabaka) | `core:analiz.excel.tire` | — | — | Kesin (23 Aralık) | Görev 8 kararı 1 |
| "Sonucu olan" iki hücresi, K3d ile gizlenen tabakada (boş bırakılmaz) | `core:analiz.excel.k3d_gizli` | gizli | hidden | Kesin (23 Aralık) | K3d; Görev 11 düzeltme turu 3 |
| Tablonun hemen altında, K3d ile gizlenen tabaka varsa; {n} gizlenen tabaka sayısı | `core:analiz.excel.k3d_tabaka` | Az kişili tabakaları korumak için {n} tabakada sonucu olan kişi sayıları gösterilmiyor. | Strata whose outcome counts are hidden to protect small strata: {n}. | Kesin (23 Aralık) | K3d |
| Bir boş satırdan sonra, yalnızca bazı tabakalar düştüyse (hepsi düştüyse yazılmaz) | `core:analiz.excel.dusen_tabaka` | “düştü” işaretli tabakalarda gruplardan birinde sonucu olan kimse kalmadığı için bu tabakalar analize girmedi. Kalan tabakaların ağırlıkları, toplamları 1 olacak biçimde yeniden ölçeklendi; bu yüzden tahmin düşen tabakaları temsil etmez. | Strata marked “dropped” have no one with an outcome in one of the groups, so they were left out of the analysis. The weights of the remaining strata were rescaled to sum to 1; the estimate therefore does not represent the dropped strata. | Kesin (23 Aralık) | Karar 2, boş tabaka kuralı madde 6; kesin metinlerin koşulları, madde 3 |
| A sütunu (düşen tabaka varsa, hepsi düştüyse de) | `core:analiz.excel.etiket_hesap_disi` | Düşen tabakalardaki atanan kişilerin payı | Share of assigned people in dropped strata | Kesin (23 Aralık) | Karar 2, boş tabaka kuralı madde 6 |

Tabaka adları (A sütunu) analiz sonucunda yapıdır (`TabakaEtiketi`); metni indirme dilinde kurulur (bkz. "Çekirdekten
gelen metinler").

## Randomizasyon dağılımı

| Yer | Anahtar | Türkçe | İngilizce | Durum | Spec karşılığı |
|---|---|---|---|---|---|
| A1 (histogram varken) | `core:analiz.excel.dagilim_aciklama` | Etki yokken (τ₀ = 0) referans atamalarında istatistiğin dağılımı; 40 eşit genişlikte sınıf. p, gözlenen τ̂'nın bu dağılımın neresine düştüğüne bakar. | Distribution of the statistic over the reference assignments under no effect (τ₀ = 0), in 40 equal-width bins. The p-value reflects where the observed τ̂ falls in this distribution. | Kesin (23 Aralık) | K12 |
| Başlık | `core:analiz.excel.etiket_sinif_alt` | Sınıfın alt sınırı | Bin lower bound | Kesin (23 Aralık) | K12 |
| Başlık | `core:analiz.excel.etiket_sinif_ust` | Sınıfın üst sınırı | Bin upper bound | Kesin (23 Aralık) | K12 |
| Başlık | `core:analiz.excel.etiket_siklik` | Sıklık | Frequency | Kesin (23 Aralık) | K12 |
| D sütunu, gözlenen τ̂'nın sınıfında | `core:analiz.excel.gozlenen_isareti` | ◀ gözlenen τ̂ | ◀ observed τ̂ | Kesin (23 Aralık) | K12 |
| A sütunu | `core:analiz.excel.etiket_gozlenen` | Gözlenen τ̂ | Observed τ̂ | Kesin (23 Aralık) | K12 |
| A sütunu | `core:analiz.excel.etiket_tanimsiz` | İstatistiği hesaplanamayan referans ataması (histogramda yok) | Reference assignments with undefined statistic (not in histogram) | Kesin (23 Aralık) | K12 |
| A1 (K2: küçük örnek) | `core:analiz.excel.histogram_yok` | Gruplar küçük olduğu için randomizasyon dağılımının histogramı gösterilmiyor; histogram tek tek kişilerin sonuçlarını ele verebilirdi. | The histogram of the randomization distribution is not shown because the groups are small; it could reveal individual results. | Kesin (23 Aralık) | K2 |
| A1 (τ̂ tanımsız) | `core:analiz.excel.dagilim_tau_yok` | Bütün tabakalar düştüğü için randomizasyon dağılımı gösterilmiyor. | The randomization distribution is not shown because all strata dropped out. | Kesin (23 Aralık) | Görev 11 kararı 7 |

## Parametreler (A: anahtar, B: açıklama, C: değer)

Çalışma ölçümleri (proje sahibi, 22 Aralık 2026): `analiz_zamani`, `on_cekim_deneme`, `on_cekim_kabul`,
`on_cekim_kabul_orani`, `on_cekim_farkli_atama` ve `sure_sn`. Sonucun dışındadır; yalnızca bu satırlarda yazılır,
analiz JSON'unda yoktur. Aynı dosyanın iki analizi yalnızca bu satırlarda (ve dosyanın oluşturma tarihinde) ayrışabilir.
Aşağıda "Yer" sütununda "(çalışma ölçümü)" diye işaretlidir; açıklamaları "her çalıştırmada değişir/değişebilir" der.
A sütunundaki anahtarlar ve C sütunundaki makine değerleri (`Sayi`/`EvetHayir`, `-`) iki dilde aynıdır.

| Yer | Anahtar | Türkçe | İngilizce | Durum | Spec karşılığı |
|---|---|---|---|---|---|
| Başlık A1 | `core:analiz.excel.etiket_anahtar` | Anahtar | Key | Kesin (23 Aralık) | Görev 11 kararı 5 |
| Başlık B1 | `core:analiz.excel.etiket_aciklama` | Açıklama | Description | Kesin (23 Aralık) | Görev 11 kararı 5 |
| Başlık C1 | `core:analiz.excel.etiket_deger` | Değer | Value | Kesin (23 Aralık) | Görev 11 kararı 5 |
| `arac_surumu` | `core:analiz.excel.p_arac_surumu` | Araç sürümü | Tool version | Kesin (23 Aralık) | §4.2 |
| `atama_zamani`; değer atama dosyasının Parametreler'indeki `olusturma_zamani` hücresinden olduğu gibi (metin olmayan hücre okuyucunun gösterimiyle), yoksa "-" | `core:analiz.excel.p_atama_zamani` | Atama zamanı (atama dosyasından) | Assignment time (from the assignment file) | Kesin (23 Aralık) | beş noktadaki kararlar 2; Görev 11 kararı 4 |
| `analiz_zamani` (çalışma ölçümü) | `core:analiz.excel.p_analiz_zamani` | Analiz zamanı (UTC; her çalıştırmada değişir) | Analysis time (UTC; differs between runs) | Kesin (23 Aralık) | Görev 11 kararı 4 |
| `dosya_sha256` | `core:analiz.excel.p_dosya_sha256` | Analiz edilen dosyanın SHA-256'sı | SHA-256 of the analyzed file | Kesin (23 Aralık) | §4.2, §5.5 |
| `parmak_izi` | `core:analiz.excel.p_parmak_izi` | Atamanın parmak izi (dosya içeriğinden hesaplanır) | Assignment fingerprint (computed from the file contents) | Kesin (23 Aralık) | §5.5 |
| `analiz_tohumu` (değer metin) | `core:analiz.excel.p_analiz_tohumu` | Analiz tohumu (atamanın tohumundan türetilir) | Analysis seed (derived from the assignment seed) | Kesin (23 Aralık) | §4.2, Karar 5 madde 2 |
| `b` | `core:analiz.excel.p_b` | Referans atama sayısı (B) | Number of reference assignments (B) | Kesin (23 Aralık) | §4.2 |
| `alfa` | `core:analiz.excel.p_alfa` | Analiz α'sı | Analysis α | Kesin (23 Aralık) | §4.2 |
| `sonuc_sutunu` | `core:analiz.excel.p_sonuc_sutunu` | Sonuç sütunu | Outcome column | Kesin (23 Aralık) | — |
| `sonuc_turu` (değer `Sayi`/`EvetHayir`) | `core:analiz.excel.p_sonuc_turu` | Sonuç türü | Outcome type | Kesin (23 Aralık) | §5.3 |
| `on_cekim_deneme` (çalışma ölçümü) | `core:analiz.excel.p_on_cekim_deneme` | Ön çekim (süre tahmini için): deneme sayısı (her çalıştırmada değişebilir) | Pre-draw (for the time estimate): number of tries (may differ between runs) | Kesin (23 Aralık) | §5.6 |
| `on_cekim_kabul` (çalışma ölçümü) | `core:analiz.excel.p_on_cekim_kabul` | Ön çekim: kabul edilen atama sayısı (her çalıştırmada değişebilir) | Pre-draw: accepted assignments (may differ between runs) | Kesin (23 Aralık) | §5.6 |
| `on_cekim_kabul_orani` (çalışma ölçümü) | `core:analiz.excel.p_on_cekim_kabul_orani` | Ön çekim: kabul oranı (her çalıştırmada değişebilir) | Pre-draw: acceptance rate (may differ between runs) | Kesin (23 Aralık) | §4.2 |
| `on_cekim_farkli_atama` (çalışma ölçümü) | `core:analiz.excel.p_on_cekim_farkli` | Ön çekim: birbirinden farklı atama sayısı (her çalıştırmada değişebilir) | Pre-draw: distinct assignments (may differ between runs) | Kesin (23 Aralık) | §4.2 |
| `farkli_atama` | `core:analiz.excel.p_farkli_atama` | B referans ataması içinde birbirinden farklı olanların sayısı | Distinct assignments among the B reference assignments | Kesin (23 Aralık) | §4.2, K4 |
| `en_kucuk_p` | `core:analiz.excel.p_en_kucuk_p` | Ulaşılabilir en küçük p | Smallest attainable p | Kesin (23 Aralık) | §4.2 |
| `tanimsiz_atama` | `core:analiz.excel.p_tanimsiz` | İstatistiği hesaplanamayan referans ataması sayısı | Reference assignments with undefined statistic | Kesin (23 Aralık) | §4.2 |
| `ayni_bolunme` | `core:analiz.excel.p_ayni_bolunme` | Gözlenen atamayla aynı bölünmeyi veren referans ataması sayısı | Reference assignments giving the same split as the observed one | Kesin (23 Aralık) | §5.1 madde 1 |
| `dusen_cekilis` | `core:analiz.excel.p_dusen_cekilis` | En az bir tabakası düşen referans ataması sayısı | Reference assignments with at least one dropped stratum | Kesin (23 Aralık) | Karar 5 madde 6 düzeltmesi |
| `sure_sn` (çalışma ölçümü) | `core:analiz.excel.p_sure` | Analiz süresi (saniye; her çalıştırmada değişir) | Analysis duration (seconds; differs between runs) | Kesin (23 Aralık) | §4.2 |
| `denetim_kapsami` (açıklama) | `core:analiz.excel.p_denetim_kapsami` | Denetim kapsamı | Scope of checks | Kesin (23 Aralık) | plan, "Denetim kapsamı satırı" |
| `denetim_kapsami` (değer) | `core:analiz.excel.denetim_kapsami` | Denetlenenler: sütunların sırası ve başlıkları, grup sütunu (satır satır, atama yeniden üretilerek), M değeri (bit düzeyinde) ve kimlik sütunu, dengelenen bilgiler ile APA tablosunda gösterilen bilgilerin veri özetleri (Parametreler'deki kayıtla). Öteki sütunların değerleri denetlenmez; bu değerler analizi etkilemez. | Checked: column order and headers, the group column (row by row, by reproducing the assignment), M (bit for bit), and data summaries of the identifier column, the balanced variables and the variables shown in the APA table (against the record in Parameters). Values in other columns are not checked; they do not affect the analysis. | Kesin (23 Aralık) | plan, "Sütun düzeni ve denetim kapsamının metni"; kesin metinlerin koşulları, madde 6 |
| `analiz_json_{i}` (açıklama); {i} parça sırası, {n} parça sayısı | `core:analiz.excel.json_parcasi` | Analiz JSON'u, parça {i}/{n} — parçalar sırayla art arda birleştirilir | Analysis JSON, part {i}/{n} — concatenate the parts in order | Kesin (23 Aralık) | §4.2 |

Analiz JSON'u (`analiz_json_{i}` değerleri) makine içindir ve dilden bağımsızdır: tabaka etiketleri ve işaretli
seçenekler yapı olarak yazılır (`"tum"`, `{"degerler": [...]}`, `{"kucuk_arti": [...]}`, `{"ozel": "diger"}`; 20d
kararları, seçenek i).

## Çekirdekten gelen metinler

Bunlar `Metinler::analiz`'in dışındaki, atama çekirdeğinin metinleridir (v0.4.0 metin tablosu, 3.3; K7 donmuş adlar).
Analiz sonucunda yapıdır; ekran ve Excel yazıcısı adı indirme dilinde kurar (Görev 20d).

| Yer | Kaynak | Türkçe | İngilizce | Durum | Spec karşılığı |
|---|---|---|---|---|---|
| Tabakalar A sütunu (tabakasız ya da tek tabakaya çökmüş tasarım) | `core:deger.tum_katilimcilar` | Tüm katılımcılar | All participants | K (v0.2; donmuş ad, K7) | tabaka planı |
| Tabakalar A sütunu (birleşen küçük seçenekler ayrı bir tabaka olduğunda) | `core:deger.az_kisili` | Az kişili seçenekler | Small categories | K (v0.3; donmuş ad, K7) | spec "Tasarımda tek kişilik ya da çok küçük tabakalar" |
| Tabakalar A sütunu (küçük seçenekler en küçük tabakaya katıldığında) | `core:deger.az_kisili_arti` | Az kişili seçenekler + {etiket} | Small categories + {etiket} | K (v0.3; donmuş ad, K7) | aynı |
| Tabakalar A sütunu (birden fazla tabakalama sütunu) | `strata.rs` (seçenekler " × " ile) | {seçenek} × {seçenek} | {seçenek} × {seçenek} | K (v0.2; değişmez) | tabaka planı |
| Denge B sütunu (eksik değer bir seçenek sayıldığında) | `core:deger.eksik` | Eksik | Missing | K (v0.2; donmuş ad, K7) | denge raporu |
| Denge B sütunu (birleşen az kişili seçenekler) | `core:deger.diger` | Diğer | Other | K (v0.2; donmuş ad, K7) | denge raporu |
| Denge B sütunu; iletilerde mantıksal hücre | `core:deger.dogru`, `core:deger.yanlis` | DOĞRU · YANLIŞ | TRUE · FALSE | K (donmuş ad, K7) | denge raporu; kesin metinler, değişiklik özeti 10 |
| Denge A sütunu (sayı sütununun eksik bilgi göstergesi satırı; sonuçta satır türü `Gosterge` ve sütunun başlığı) | `core:deger.gosterge` | Eksik: {baslik} | Missing: {baslik} | K (v0.3; donmuş ad, K7); 20d kararları, seçenek ii | denge raporu |
| Parametreler C sütunu, boş değer (ör. atama zamanı yoksa) | `yaz.rs` (sonuç dosyasıyla aynı kural) | - | - | K (değişmez) | Parametreler'in boş değer düzeni |

Tabaka etiketinin İngilizcesi K7'nin donmuş adıdır ("Small categories"; Görev 20b düzeltmesi, proje sahibi, 2 Ocak
2027). Bu tablonun eski "Categories with few people" taslağı kullanılmaz.

## Hata iletileri

Analiz başlamadan (ya da ön çekimde) duran analizin iletileri (proje sahibi, 23 Aralık 2026, "Hata iletileri metin
tablosunda"). Excel'e girmez; ekranda arayüzün dilinde gösterilir. Kod: `Metinler::analiz.hata`; iletiler `hata.rs`'te
(`AnalizHatasi::ileti`) birleştirilir. Teknik ayrıntı (çekirdek hatasının ayrıntısı, iç hata ayrıntısı) iletinin
metnine girmez; katlanan "Ayrıntı" / "Details" altında ve yalnızca varsa gösterilir (`AnalizHatasi::ayrinti_dilde`;
v0.4.0 B3 kuralı). Çekirdeğin kendi hataları (`AnalizHatasi::Cekirdek`) arayüzde çekirdek hatası olarak (v0.4.0 metin
tablosu, bölüm 2) gösterilir; bu tabloda değildir (Parametreler okunamadı ayrıntıları dışında).

İletilerdeki sayfa ve sütun adları dosyadaki gerçek adlardır (20d kararları, S2): `{atama}` Atama sayfasının, `{satir_no}`,
`{grup}`, `{tabaka}`, `{neden}` Equiset'in eklediği dört sütunun adları (Parametreler'deki `atama_sutunlari`, çakışma
ekiyle: "Grup (atama)", "Group (assignment)"). İngilizce dosyada bunlar K7'nin donmuş adlarıdır (Assignment, Row
number, Group, Stratum, Reason not assigned).

### Sabitler

| Yer | Anahtar | Türkçe | İngilizce | Durum | Spec karşılığı |
|---|---|---|---|---|---|
| Sürüm iletisi, sürümden önce | `core:analiz.hata.surum_desteklenmiyor` | Bu dosya, analizin desteklemediği bir Equiset sürümüyle üretilmiş | This file was created with a version of Equiset that the analysis does not support | Kesin (23 Aralık) | §4.1 madde 3, §5.4 |
| Sürüm iletisi, sonda | `core:analiz.hata.surum_desteklenen` | Analiz, Equiset v0.2.0 ve sonraki sürümlerin sonuç dosyalarıyla çalışır. | The analysis works with result files from Equiset v0.2.0 and later. | Kesin (23 Aralık) | §4.1 madde 3, §5.4 |
| Atama sayfası yok (yönlendirme); {sayfa} eşlemedeki ad, yoksa dosyanın dilindeki varsayılan ad | `core:analiz.hata.sayfa_yok` | Bu dosyada “{sayfa}” sayfası bulunamadı. Analiz için Equiset'in yazdığı sonuç dosyasının değiştirilmemiş bir kopyasını kullanın: sonuç sütununu o kopyanın “{sayfa}” sayfasına ekleyin ve dosyayı yeniden seçin. | The sheet “{sayfa}” was not found in this file. For the analysis, use an unchanged copy of the result file that Equiset produced: add the outcome column to the “{sayfa}” sheet of that copy and choose the file again. | Kesin (2 Ocak) | 20d kararları, metin 1 |
| Parametreler sayfası yok (yönlendirme); {adlar} “Parametreler” / “Parameters”, arayüzün dilindeki önce | `core:analiz.hata.parametreler_yok` | Bu dosyada Equiset'in Parametreler sayfası ({adlar}) bulunamadı. Analiz için Equiset'in yazdığı sonuç dosyasının değiştirilmemiş bir kopyasını kullanın: sonuç sütununu o kopyaya ekleyin ve dosyayı yeniden seçin. | Equiset's Parameters sheet ({adlar}) was not found in this file. For the analysis, use an unchanged copy of the result file that Equiset produced: add the outcome column to that copy and choose the file again. | Kesin (2 Ocak) | 20d kararları, metin 2; S6 |
| `Satır no` iletisi, başta | `core:analiz.hata.satir_no_gecersiz` | {atama} sayfasındaki “{satir_no}” sütunu değiştirilmiş. Bu sütun her kişinin özgün dosyadaki Excel satır numarasını tutar; her değer birbirinden farklı bir pozitif tam sayı olmalıdır. | The “{satir_no}” column on the {atama} sheet has been changed. It holds each person's Excel row number in the original file; every value must be a distinct positive whole number. | Kesin (2 Ocak) | plan, "`Satır no` kuralı"; 20d kararları, 6 |
| `Satır no` iletisi, neden (değer yineleniyor) | `core:analiz.hata.satir_no_yinelenen` | bu değer başka bir satırda da var | this value also appears in another row | Kesin (23 Aralık) | plan, "`Satır no` kuralı" |
| `Satır no` iletisi, neden (değer pozitif tam sayı değil) | `core:analiz.hata.satir_no_tam_sayi_degil` | pozitif tam sayı değil | not a positive whole number | Kesin (23 Aralık) | plan, "`Satır no` kuralı" |
| Yeniden üretim iletisi, başta; ardından ": " ve neden | `core:analiz.hata.yeniden_uretilemedi` | Dosya, kaydedilen tasarımla uyuşmuyor; atama yeniden üretilemiyor | The file does not match the recorded design; the assignment cannot be reproduced | Kesin (23 Aralık) | §4.1 madde 3 |
| Neden: Grup sütununda tanınmayan grup adı | `core:analiz.hata.grup_taninmiyor` | {grup} sütununda tanınmayan bir grup adı var | The {grup} column contains an unrecognized group name | Kesin (2 Ocak) | §4.1 madde 3; 20d kararları, 10 |
| Neden: sütun düzeni, başta | `core:analiz.hata.sutunlar_uyusmuyor` | {atama} sayfasının sütunları Equiset'in yazdığı sırada değil | The columns of the {atama} sheet are not in the order Equiset wrote them | Kesin (2 Ocak) | §4.1 madde 3; katı düzen (20 Aralık); 20d kararları, 7 |
| Neden: sütun düzeni, beklenen sütunun adından önce | `core:analiz.hata.sutun_beklenen` | beklenen | expected | Kesin (23 Aralık) | katı düzen (20 Aralık) |
| Neden: sütun düzeni, bulunan sütunun adından önce | `core:analiz.hata.sutun_bulunan` | bulunan | found | Kesin (23 Aralık) | katı düzen (20 Aralık) |
| Neden: sütun düzeni, beklenen konumda sütun yoksa sütun adı yerine | `core:analiz.hata.sutun_yok` | (sütun yok) | (no column) | Kesin (23 Aralık) | katı düzen (20 Aralık) |
| Neden: sütun düzeni, sonda | `core:analiz.hata.sonuc_sutunu_en_saga` | Sonuç sütununu en sağa, Equiset'in eklediği dört sütundan ({satir_no}, {grup}, {tabaka}, {neden}) sonra ekleyin; özgün sütunların yerini ve adını değiştirmeyin. | Add the outcome column at the far right, after the four columns Equiset added ({satir_no}, {grup}, {tabaka}, {neden}); do not move or rename the original columns. | Kesin (2 Ocak) | katı düzen (20 Aralık); 20d kararları, 8 |
| Birleştirilmiş hücre iletisi, başta; ardından ": " ve bölge | `core:analiz.hata.birlesik_hucre` | {atama} sayfasında birleştirilmiş hücre var | The {atama} sheet contains merged cells | Kesin (2 Ocak) | birleştirilmiş hücre kuralı (20 Aralık); 20d kararları, 9 |
| Birleştirilmiş hücre iletisi, sonda | `core:analiz.hata.birlesik_hucre_kaldir` | Birleştirmeyi kaldırın; her kişinin değeri kendi satırında olsun. | Unmerge them so that each person's value is in their own row. | Kesin (23 Aralık) | birleştirilmiş hücre kuralı (20 Aralık) |
| Neden: Grup sütunu yeniden üretimden farklı, başta | `core:analiz.hata.grup_farkli` | {grup} sütunu, yeniden üretilen atamayla aynı değil | The {grup} column differs from the reproduced assignment | Kesin (2 Ocak) | Görev 2, birinci denetim; 20d kararları, 11 |
| Grup sütunu nedeninde dosyadaki grubun önünde; M iletisinde dosyadaki M'nin önünde | `core:analiz.hata.grup_dosyada` | dosyada | in the file | Kesin (23 Aralık) | Görev 2; §5.7 |
| Grup sütunu nedeninde yeniden üretilen grubun önünde; M iletisinde yeniden üretilen M'nin önünde | `core:analiz.hata.grup_uretilen` | yeniden üretimde | reproduced | Kesin (23 Aralık) | Görev 2; §5.7 |
| Neden: yeniden üretimde çekirdeğin hatası (satır 12; yönlendirme, kod satırı yok; çekirdeğin ayrıntısı katlanan "Ayrıntı" / "Details" altında, yalnızca varsa) | `core:analiz.hata.dosya_degismis` | atamadan sonra değiştirilmiş görünüyor. Analiz için Equiset'in yazdığı sonuç dosyasının değiştirilmemiş bir kopyasını kullanın. | the file appears to have been changed after Equiset created it. For the analysis, use an unchanged copy of the result file that Equiset produced. | Kesin (2 Ocak) | 20d kararları, 12 |
| Yeniden üretim iletisinin sonunda, Atama'daki satır sayısı Parametreler'deki kişi sayısından azsa | `core:analiz.hata.satir_silmeyin` | Sonucu olmayan kişinin satırını silmeyin; sonuç hücresini boş bırakın. | Do not delete the row of a person without an outcome; leave the outcome cell empty. | Kesin (23 Aralık) | §4.1 madde 3; plan, "Satır iletisi (seçenek B)"; kesin metinlerin koşulları, madde 7 |
| M iletisi, başta | `core:analiz.hata.m_tutmadi` | Atamanın M değeri yeniden üretilemedi; dosya, kaydedilen tasarımla uyuşmuyor | The assignment's M value could not be reproduced; the file does not match the recorded design | Kesin (23 Aralık) | §5.7, Karar 3 madde 2 |
| Neden: veri özetleri farklı; ardından ": “{sütun}”" (ilk farklı sütun bulunursa) | `core:analiz.hata.veri_ozeti_farkli` | Atama dosyasındaki bir sütunun değerleri atamadan sonra değiştirilmiş | The values of a column in the assignment file have changed since the assignment | Kesin (23 Aralık) | Görev 2, üçüncü denetim; kesin metinlerin koşulları, madde 6 |
| Kimlik yerine `Satır no` gösterilirken önek (sorunlu hücre listesi); `Satır no` iletisinde ve Grup sütunu nedeninde satır numarasından önce | `core:analiz.hata.satir` | Satır | Row | Kesin (23 Aralık) | plan, "Satır N" biçimi (20 Aralık) |
| Tanınmayan grup adı nedeninde satır numarasından önce | `core:analiz.hata.satir_kucuk` | satır | row | Kesin (23 Aralık) | kesin metinler, değişiklik özeti 10 |
| Sorunlu hücre listesinde değer yerine: yalnızca boşluk içeren metin | `core:analiz.hata.deger_bosluk` | (yalnızca boşluk) | (spaces only) | Kesin (23 Aralık) | düzeltme turu 1 (20 Aralık) |
| Sorunlu hücre listesinde değer yerine: formülün verdiği boş metin | `core:analiz.hata.deger_bos_metin` | (formülden boş metin) | (empty text from a formula) | Kesin (23 Aralık) | düzeltme turu 1 (20 Aralık) |
| Sorunlu hücre listesinde değer yerine: tarih hücresi | `core:analiz.hata.deger_tarih` | (tarih) | (date) | Kesin (23 Aralık) | düzeltme turu 1 (20 Aralık) |
| Sayı olmayan değer iletisi, başta | `core:analiz.hata.sayi_degil` | Sonuç sütununda sayı olmayan değerler var. Eksik sonuç için hücreyi boş bırakın; NA, - ya da metin olarak yazılmış sayı kabul edilmez. | The outcome column contains values that are not numbers. Leave the cell empty for a missing outcome; NA, - or numbers stored as text are not accepted. | Kesin (23 Aralık) | §4.1 madde 8 |
| Evet/hayır iletisi, başta | `core:analiz.hata.iki_degerli_kod` | Evet/hayır sonucu yalnızca 0 ve 1 olabilir; 1, olayın gerçekleştiğini gösterir. Sütunu 0/1 olarak yeniden kodlayın. | A yes/no outcome may only contain 0 and 1, where 1 means the event occurred. Recode the column as 0/1. | Kesin (23 Aralık) | §4.1 madde 5 |
| Evet/hayır iletisi, `iki_degerli_kod`'dan sonra | `core:analiz.hata.ikiden_fazla_secenek` | İkiden fazla seçenekli sonuç desteklenmez. | Outcomes with more than two categories are not supported. | Kesin (23 Aralık) | §4.1 madde 5 |
| Sorunlu hücre listesinin son satırında, listelenmeyen hücre sayısından önce | `core:analiz.hata.ve_kalan` | Listelenmeyen hücre sayısı | Cells not listed | Kesin (23 Aralık) | §4.1 madde 8 |
| Ön çekim iletisi, başta | `core:analiz.hata.on_cekim_kabul_yok` | Analiz yapılamıyor: ön çekimde, atamadaki denge eşiğini karşılayan hiçbir referans ataması bulunamadı | The analysis cannot run: the pre-draw found no reference assignment that meets the balance threshold used at assignment | Kesin (23 Aralık) | §5.6 |
| Ön çekim iletisi, deneme sayısından sonra | `core:analiz.hata.deneme` | deneme | tries | Kesin (23 Aralık) | §5.6 |
| İç hata iletisi (ayrıntı "Ayrıntı" altında) | `core:analiz.hata.ic_hata` | İç hata | Internal error | Kesin (23 Aralık) | — |

Mantıksal hücrenin değeri (DOĞRU / YANLIŞ, TRUE / FALSE) iletinin dilindeki donmuş addır (`core:deger.dogru`,
`core:deger.yanlis`; eski `MANTIKSAL_DOGRU` / `MANTIKSAL_YANLIS` kaldırıldı, metin aynı).

### Parametreler okunamadı ayrıntıları

Çekirdeğin `ParametrelerOkunamadi` iletisine eklenen ayrıntılar (`oku.rs`), iki dilde (`Ayrinti`). Eski
`OKUNAMADI_SAYFA_YOK` ("“{sayfa}” sayfası yok") kaldırıldı: Parametreler sayfası yoksa ileti artık `parametreler_yok`
yönlendirmesidir.

| Yer | Anahtar | Türkçe | İngilizce | Durum |
|---|---|---|---|---|
| `arac_surumu` değeri metin değil | `core:analiz.okunamadi.deger_metin_degil` | {anahtar} değeri metin değil | the {anahtar} value is not text | Kesin (23 Aralık) |
| `arac_surumu` satırı yok | `core:analiz.okunamadi.satir_yok` | {anahtar} satırı yok | the {anahtar} row is missing | Kesin (23 Aralık) |
| Sürüm metni çözülemedi | `core:analiz.okunamadi.surum` | {anahtar} okunamadı: {surum} | {anahtar} could not be read: {surum} | Kesin (23 Aralık) |
| `atama_basliklari` ek sütunlarla bitmiyor | `core:analiz.okunamadi.ek_sutunlar` | atama_basliklari, Equiset'in eklediği sütunlarla bitmiyor | atama_basliklari does not end with the columns Equiset added | Kesin (23 Aralık) |
| Kimlik sütunu özgün sütunlarda yok; {sutun} sütunun adı (yapılandırmadaki sütun tanımının başlığı; kesin metinlerin koşulları, madde 7) | `core:analiz.okunamadi.kimlik` | kimlik sütunu “{sutun}” yok | identifier column “{sutun}” is missing | Kesin (23 Aralık) |
| Aynı durum, sütunun adı hiçbir yerde yoksa; {n} 1'den sayılan sıra numarası (altın analiz dosyaları kararı, madde 3) | `core:analiz.okunamadi.kimlik_sira` | kimlik sütunu ({n}. sütun) yok | identifier column (column {n}) is missing | Kesin (23 Aralık) |

### İç hata ayrıntıları

`AnalizHatasi::IcHata`'nın ayrıntısı (f1–f20; 20d kararları: yalnızca "Ayrıntı" / "Details" altında görünür, İngilizce
taslaklar kabul). Yalnızca yazılım hatasında görünür. "daralt", "bitir" işlev adlarıdır. `wwc_aralik`'te aralık dışı
girdinin adı dile göredir (gözden geçirme M3, proje sahibi, 2 Ocak 2027): TR "genel" / "fark", EN "overall attrition" /
"differential attrition".

| Yer | Anahtar | Türkçe | İngilizce | Durum |
|---|---|---|---|---|
| f1, `akis.rs` | `core:analiz.ic.daralt_satir_sayisi` | daralt: analiz örneği ve atama raporlarının satır sayısı farklı | daralt: the analysis-sample and assignment reports have different row counts | Kesin (2 Ocak) |
| f2, `akis.rs` | `core:analiz.ic.daralt_eslesmiyor` | daralt: satırlar eşleşmiyor ({a} / {b}) | daralt: rows do not match ({a} / {b}) | Kesin (2 Ocak) |
| f3, `akis.rs` | `core:analiz.ic.daralt_sayisal_ozet` | daralt: seçenek ya da gösterge satırında sayısal özet | daralt: numeric summary in a category or indicator row | Kesin (2 Ocak) |
| f4, `akis.rs` | `core:analiz.ic.bitir_blok_sayisi` | bitir: {n} blok geldi, {beklenen} beklenirdi | bitir: {n} blocks received, {beklenen} expected | Kesin (2 Ocak) |
| f5, `akis.rs` | `core:analiz.ic.bitir_blok_sirasi` | bitir: {i}. sırada blok {blok} var | bitir: block {blok} at position {i} | Kesin (2 Ocak) |
| f6, `akis.rs` | `core:analiz.ic.bitir_kayit_sayisi` | bitir: blok {i}'de {n} kayıt var, {beklenen} beklenirdi | bitir: block {i} has {n} records, {beklenen} expected | Kesin (2 Ocak) |
| f7, `akis.rs` | `core:analiz.ic.bitir_on_cekim_yok` | bitir: ön çekim yapılmadı | bitir: no pre-draw was run | Kesin (2 Ocak) |
| f8, `cekim.rs` | `core:analiz.ic.sure_isci_yok` | süre tahmini: işçi sayısı 0 | time estimate: worker count is 0 | Kesin (2 Ocak) |
| f9, `cekim.rs` | `core:analiz.ic.sure_gecersiz` | süre tahmini: geçen süre geçersiz ({gecen_sn}) | time estimate: invalid elapsed time ({gecen_sn}) | Kesin (2 Ocak) |
| f10, `ozet.rs` | `core:analiz.ic.ornek_maskesi` | analiz örneği maskesinin uzunluğu kişi sayısı değil | the analysis-sample mask length is not the number of people | Kesin (2 Ocak) |
| f11, `sonuc.rs` | `core:analiz.ic.aday_degil` | aday olmayan sütun: {sutun} | not a candidate column: {sutun} | Kesin (2 Ocak) |
| f12, `sonuc.rs` | `core:analiz.ic.aday_uzunlugu` | aday sütunu uzunluğu | candidate column length | Kesin (2 Ocak) |
| f13, `tasarim.rs` | `core:analiz.ic.parmak_izi` | parmak izi: {e} | fingerprint: {e} | Kesin (2 Ocak) |
| f14, `tasarim.rs` | `core:analiz.ic.persons_satiri` | persons satırı {s} yok | persons row {s} does not exist | Kesin (2 Ocak) |
| f15, `tasarim.rs` | `core:analiz.ic.grup_sayisi` | grup sayısı satır sayısından farklı | group count differs from row count | Kesin (2 Ocak) |
| f16, `wwc.rs` | `core:analiz.ic.wwc_aralik` | genel ‖ fark ‖ wwc: {ad} değeri 0–100 aralığında değil: {v} | overall attrition ‖ differential attrition ‖ wwc: the {ad} value is not in the range 0–100: {v} | Kesin (2 Ocak) |
| f17, `yaz.rs` | `core:analiz.ic.tabakalar_m_s` | tabakalar: düşmeyen tabaka var ama m_s toplamı 0 | strata: some strata did not drop out but the m_s total is 0 | Kesin (2 Ocak) |
| f18, `yaz.rs` | `core:analiz.ic.dagilim_tutarsiz` | dağılım: sınır ve sıklık sayıları tutarsız | distribution: bin bound and frequency counts are inconsistent | Kesin (2 Ocak) |
| f19, `yaz.rs` | `core:analiz.ic.alfa_yazilamadi` | parametreler: α yazılamadı | parameters: α could not be written | Kesin (2 Ocak) |
| f20, `yaz.rs` (iki yerde) | `core:analiz.ic.analiz_json` | analiz JSON'u: {e} | analysis JSON: {e} | Kesin (2 Ocak) |

Dört panik ve `debug_assert` iletisi (`akis.rs` `unreachable!`, `cikarim.rs` iki, `ozet.rs` bir) metin kümesinde değildir;
Türkçe kalır ve gerekçesiyle `crates/core/tests/metin_kalinti.rs`'in IZINLI listesindedir (20d kararları, P).

### Birleşik iletiler

Sabitler iletide aşağıdaki biçimlerde birleşir. İngilizce biçim aynıdır (anahtarların İngilizcesiyle).

| İleti (`AnalizHatasi`) | Biçim |
|---|---|
| `AnalizSurumDesteklenmiyor` | `surum_desteklenmiyor` ({sürüm}). `surum_desteklenen` |
| `AnalizSayfaYok` | `sayfa_yok` |
| `AnalizParametrelerYok` | `parametreler_yok` |
| `AnalizSatirNo` | `satir_no_gecersiz` `satir` {satır}: “{değer}”, `satir_no_yinelenen` ya da `satir_no_tam_sayi_degil`. |
| `AnalizSayiDegil` | `sayi_degil`; ardından en çok 20 satır "{kimlik}: “{değer}”"; listelenmeyen varsa son satır "`ve_kalan`: {N}". {kimlik} kimlik hücresi ya da "`satir` {satır}"; {değer} hücre metni ya da `deger_bosluk`, `deger_bos_metin`, `deger_tarih`, `core:deger.dogru`, `core:deger.yanlis` |
| `AnalizIkiDegerliKod` | `iki_degerli_kod` `ikiden_fazla_secenek`; ardından `AnalizSayiDegil`'deki gibi liste |
| `AnalizYenidenUretilemedi` | `yeniden_uretilemedi`: {neden}. Neden yeniden üretimdense (Grup sütunu farklı, veri özetleri farklı ya da çekirdeğin yeniden üretimdeki hatası) ve Atama'daki satır sayısı Parametreler'deki kişi sayısından azsa {neden} sonuna `satir_silmeyin` eklenir (neden noktayla bitiyorsa " " ile, bitmiyorsa ". " ile); okumadan gelen nedenlerde (sütun düzeni, tanınmayan grup adı) eklenmez |
| Neden: sütun düzeni | `sutunlar_uyusmuyor`: `sutun_beklenen` “{sütun}”, `sutun_bulunan` “{sütun}” (sütun yoksa “`sutun_yok`”). `sonuc_sutunu_en_saga` |
| Neden: tanınmayan grup adı | `grup_taninmiyor`: `satir_kucuk` {satır}, “{değer}” |
| Neden: Grup sütunu farklı | `grup_farkli`: `satir` {satır}, `grup_dosyada` “{grup}”, `grup_uretilen` “{grup}” |
| Neden: veri özetleri farklı | `veri_ozeti_farkli`: “{sütun}” (sütun bulunamazsa yalnızca `veri_ozeti_farkli`) |
| Neden: çekirdeğin yeniden üretimdeki hatası (satır 12) | `dosya_degismis`; çekirdeğin ayrıntısı (`CoreError::ayrinti_dilde`) yalnızca "Ayrıntı" / "Details" altında |
| `AnalizMTutmadi` | `m_tutmadi`: `grup_dosyada` {M}, `grup_uretilen` {M}. |
| `AnalizBirlesikHucre` | `birlesik_hucre`: {bölge}. `birlesik_hucre_kaldir` ({bölge} "F12:F13" biçiminde) |
| `AnalizOnCekimKabulYok` | `on_cekim_kabul_yok` ({deneme} `deneme`). |
| `IcHata` | `ic_hata`; ayrıntı (`core:analiz.ic.*` ya da alttaki kütüphanenin iletisi) yalnızca "Ayrıntı" / "Details" altında |

Satır 12'nin kesin tam hâli (proje sahibi, 2 Ocak 2027; satır silinmişse):
- TR: "Dosya, kaydedilen tasarımla uyuşmuyor; atama yeniden üretilemiyor: atamadan sonra değiştirilmiş görünüyor. Analiz
  için Equiset'in yazdığı sonuç dosyasının değiştirilmemiş bir kopyasını kullanın. Sonucu olmayan kişinin satırını
  silmeyin; sonuç hücresini boş bırakın."
- EN: "The file does not match the recorded design; the assignment cannot be reproduced: the file appears to have been
  changed after Equiset created it. For the analysis, use an unchanged copy of the result file that Equiset produced. Do
  not delete the row of a person without an outcome; leave the outcome cell empty."

## Analiz dosyasının adı

Dosya adı metin kümesinin dışındadır (v0.4.0 metin tablosu, bölüm 8, `dis:`; K11 gibi ASCII), indirme anındaki arayüz
dilinde kurulur (`web/src/model/dosya-adi.ts`, `analizDosyaAdi`; spec v050 §4.1 madde 7):

| Parça | Türkçe | İngilizce | Durum |
|---|---|---|---|
| Analiz eki | `{kök}-analiz-{sütun}` | `{kök}-analysis-{sütun}` | Kesin (2 Ocak) |
| Analiz α'sı 0,01 | `-alfa-0.01` | `-alpha-0.01` | Kesin (2 Ocak) |
| Sütun adı temizlenince boş kalırsa | `liste` | `list` | Kesin (2 Ocak) |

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

## Karşılaştırma

Betik depo dışında (`.superpowers/sdd/2026-12-19-v050-analiz-modu/kanit/gorev20d/tablo.py`), v0.4.0 metin tablosunun 10.
bölümündeki yöntemle: anahtar listesi `metin/mod.rs`'teki `metin_yapilari!` tanımından (`AnalizExcelMetinleri`,
`AnalizHataMetinleri`, `AnalizOkunamadiMetinleri`, `AnalizIcMetinleri` ve `SayfaAdlari`'nın beş analiz alanı); sabit
metinler ve kalıpların dize sabitleri `tr.rs`, `en.rs`, `tr_analiz.rs`, `en_analiz.rs`'ten. İki yön: koddaki her anahtar
tabloda tam bir kez ve TR ile EN metni harfiyen aynı; tablodaki her analiz anahtarı kodda var. TR ve EN alan kümelerinin
aynı olduğunu ayrıca `crates/core/tests/metin.rs` (`iki_dilde_ayni_alanlar`, `alanlar()`) denetler.

Sonuç (2 Ocak 2027, Görev 20d): kodda 168 anahtar (5 sayfa adı, 102 Excel, 35 ileti, 6 Parametreler okunamadı
ayrıntısı, 20 iç hata ayrıntısı), tabloda 168 satır; yinelenen 0, tabloda olup kodda olmayan 0, kodda olup tabloda
olmayan 0, TR metni farklı 0, EN metni farklı 0. **Fark (TR): 0. Fark (EN): 0.** Betiğin bozulmuş bir tablo kopyasında
farkları yakaladığı ayrıca denendi. Eski `analiz::metinler::tr`'nin 159 sabitinin Türkçesi bu tablonun 23 Aralık
metinleriyle aynıydı (fark 0); taşımadan sonra altın analiz dosyalarının görünen hücreleri (`sayfalar`) değişmedi.
