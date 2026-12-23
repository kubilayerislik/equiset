# Görev 11: analiz Excel'inin bütün metinleri (yer tutucu tablosu)

Kayıt: 21 Aralık 2026. Kaynak: Görev 11'in uygulayıcısının tablosu (`f672f9d`). Güncelleme: 23 Aralık 2026, Görev 11
düzeltme turları 1–3 ve K3e'den sonraki kod (proje sahibi, 23 Aralık 2026, "Metin tablosunun güncellenmesi"). İkinci
güncelleme: 23 Aralık 2026, Görev 11 tur 5 (proje sahibi, 23 Aralık 2026: "Gizleme kuralları en iyi çabadır", "K3e
yalnızca etkin tabakalamada", "Hata iletileri metin tablosunda"): küçük tabaka uyarısı (K5'in genişlemesi), K3e'nin
koşulu ve "Hata iletileri" bölümü. Bu belge kesin metinler verilene kadar taslaktır.

- Kod: `crates/core/src/analiz/metinler.rs`, modül `tr`. Bu modül dil anahtarıdır; İngilizce v0.4.0'da aynı adlarla
  bir `en` modülüne gelir. Excel'i yazan dosya `crates/core/src/analiz/yaz.rs`'tir.
- "Durum" sütunu:
  - E: kodda "YER TUTUCU" işaretli taslak;
  - K: önceden kararla verilmiş metin. Değişmesi istenirse yine burada belirtilir;
  - K (yer tutucu): proje sahibinin kararla verdiği, kodda yine "YER TUTUCU" işaretli metin. Kesin metni sonra
    onaylanır.
- İngilizce sütunu boş. Kesin metinler Türkçe ve İngilizce birlikte verilir (Görev 11 kararı 8).
- Altın analiz dosyaları bu tablonun kesin metinleriyle üretilir (Görev 11 kararı 2); şu an üretilmedi.
- Değişen yerler `{…}` ile gösterilir:
  - `{grup1}`, `{grup2}`: kullanıcının grup adları, atama dosyasının `group_labels`'ından (`AnalizSonucu::grup_adlari`;
    beş noktadaki kararlar 1). Sabit "Deney"/"Kontrol" metni yoktur. Farkın yönü değişmez: {grup1} − {grup2}.
  - `{N}`, `{m}`, `{i}`, `{n}`, `{düzey}`: sayılar;
  - `{sütun}`, `{sütun adları}`, `{seçenek}`, `{tabaka}`: atama dosyasından gelen adlar.
  - Hata iletilerinde: `{sürüm}`, `{satır}`, `{değer}`, `{neden}`, `{bölge}`, `{kimlik}`, `{grup}`, `{M}`, `{deneme}`,
    `{ayrıntı}` (bkz. "Hata iletileri").

## Sayfa adları

| Yer | Sabit | Taslak metin | İngilizce | Durum | Spec karşılığı |
|---|---|---|---|---|---|
| Sayfa 1 | `SAYFA_OZET` | Özet | | K | §4.2 |
| Sayfa 2 | `SAYFA_AYRILMA` | Ayrılma | | K | §4.2 |
| Sayfa 3 (yalnızca ayrılma varken) | `SAYFA_DENGE` | Analiz örneğinde denge | | K | §4.2 |
| Sayfa 4 | `SAYFA_TABAKALAR` | Tabakalar | | K | §4.2 |
| Sayfa 5 | `SAYFA_DAGILIM` | Randomizasyon dağılımı | | K | §4.2 |
| Sayfa 6 | `SAYFA_PARAMETRELER` | Parametreler | | K | §4.2 |

## Ortak etiketler

| Yer | Sabit | Taslak metin | İngilizce | Durum | Spec karşılığı |
|---|---|---|---|---|---|
| Özet, Ayrılma ve Denge'de grup sütunlarının başlığı (B ve C, kalın) | (sabit yok; `grup_adlari`) | {grup1} · {grup2} | — | K | beş noktadaki kararlar 1 |
| Özet A sütunu, grup başlığının üstündeki bölümde | `ETIKET_LISTEDE` | Listedeki kişi | | E | Görev 11 kararı 3; gözden geçirme Ö2 |
| Özet ve Ayrılma A sütunu; Tabakalar başlığında "Atanan ({grup1})" | `ETIKET_ATANAN` | Atanan | | E | §5.8 |
| Özet ve Ayrılma A sütunu; Tabakalar başlığında "Sonucu olan ({grup1})" | `ETIKET_SONUCLU` | Sonucu olan | | E | §5.8 |
| Özet A sütunu | `ETIKET_ANALIZE_GIREN` | Analize giren | | E | §5.8 |

## Özet

Sıra:
1. K5 uyarısı ya da küçük tabaka uyarısı (ikisinin koşulu da sağlanıyorsa yalnızca K5 uyarısı);
2. sonuç sütunu, tür, α, listedeki kişi;
3. grup başlığı ({grup1}, {grup2}) ve sayımlar;
4. grup özetleri;
5. etki, p, karar, SE, aralık;
6. cümleler.

| Yer | Sabit | Taslak metin | İngilizce | Durum | Spec karşılığı |
|---|---|---|---|---|---|
| A1, kalın; küçük örnekte (τ̂ tanımsızken de) | `KUCUK_ORNEK_UYARISI` | Gruplar küçük olduğu için bu dosyadaki toplam değerler bile tek tek kişilerin sonuçlarını ele verebilir. Paylaşırken dikkat edin. | | K (yer tutucu) | K5, S4 |
| A1, kalın; `KUCUK_ORNEK_UYARISI` yazılmadığında, üç koşulun hepsiyle: tabakalama etkin (`StrataPlan.etkin`), atama anında bir tabakada gruplardan birinde 10'dan az kişi, en az bir atanan kişinin sonucu yok (`kucuk_tabaka_uyarisi`) | `KUCUK_TABAKA_UYARISI` | Bazı tabakalar küçük olduğu için bu dosyadan tek tek kişilerin ayrılıp ayrılmadığı çıkarılabilir. Paylaşırken dikkat edin. | | K (yer tutucu, 23 Aralık) | K5'in genişlemesi |
| A sütunu | `ETIKET_SONUC_SUTUNU` | Sonuç sütunu | | E | §4.2 |
| A sütunu | `ETIKET_SONUC_TURU` | Sonuç türü | | E | §5.3 |
| B sütunu | `TUR_SAYI` | Sayı | | E | §5.3 |
| B sütunu | `TUR_EVET_HAYIR` | Evet/hayır (0/1) | | E | §5.3 |
| A sütunu | `ETIKET_ANALIZ_ALFA` | Analiz α'sı | | E | §5.10 |
| A sütunu (sayı sonucu) | `ETIKET_ORTALAMA` | Tabaka ağırlıklı ortalama | | E | K7 |
| A sütunu (0/1 sonucu) | `ETIKET_ORAN` | Tabaka ağırlıklı oran | | E | K7 |
| A sütunu (sayı sonucu) | `ETIKET_SS` | Standart sapma (ağırlıksız) | | E | K7 |
| A sütunu (sayı sonucu) | `ETIKET_G` | Hedges' g | | E | §4.2 |
| A sütunu, cümle (K1; iki sonuç türünde de) | `NEDEN_KUCUK_GRUP` | Gruplardan birinde analize giren kişi sayısı 3'ten az olduğu için ortalamalar, standart sapmalar ve g verilmiyor. | | E | §4.2, §5.8 (§4.3 son madde) |
| A sütunu, cümle (SD_p = 0) | `NEDEN_SDP_SIFIR` | Bütün sonuçlar eşit olduğu için (birleşik standart sapma 0) g verilmiyor. | | E | K6 (§4.3 son madde) |
| A sütunu (sayı sonucu) | `ETIKET_ETKI` | Tahmin edilen etki (τ̂) | | E | §4.1 madde 1 |
| A sütunu (0/1 sonucu) | `ETIKET_ORAN_FARKI` | Oranlar arasındaki fark (τ̂) | | E | §4.1 madde 5 |
| A sütunu | `ETIKET_P` | p (iki yönlü) | | E | Karar 4 |
| A sütunu | `ETIKET_KARAR` | Karar | | E | Karar 4 |
| B sütunu (p ≤ α) | `KARAR_ANLAMLI` | Anlamlı (p ≤ α) | | E | Karar 4 |
| B sütunu (p > α) | `KARAR_ANLAMSIZ` | Anlamlı değil (p > α) | | E | Karar 4 |
| A sütunu | `ETIKET_MC_SE` | Monte Carlo standart hatası | | E | Karar 5 madde 3 |
| A sütunu, cümle (\|p − α\| < 2·SE) | `MC_DUYARLI` | p, α'ya Monte Carlo standart hatasının iki katından daha yakın; karar, referans atamaların rastgeleliğine duyarlıdır. | | E | Karar 5 madde 3 |
| A sütunu; {düzey} = (1 − α) · 100 (α = 0,05'te 95, α = 0,01'de 99) | `ARALIK_ONEK` + {düzey} + " " + `ETIKET_ARALIK` | %{düzey} güven aralığı (alt, üst) | | E | Karar 4 |
| B sütunu (bütün gerçek sayılar) | `ARALIK_SINIRSIZ` | Güven aralığı bütün gerçek sayıları kapsıyor: referans atamalarının çoğu en az gözlenen kadar uç olduğu için hiçbir etki değeri reddedilemiyor. | | E | Karar 4 madde 6 |
| B sütunu (0/1 sonucu) | `ARALIK_IKILI_YOK` | Evet/hayır sonuçta güven aralığı verilmez: aralığın dayandığı sabit etki varsayımı evet/hayır sonuçta sağlanamaz. | | E | §4.1 madde 5 |
| A sütunu, cümle (τ̂ tanımsız) | `TAU_TANIMSIZ` | Gözlenen atamada bütün tabakalar düştü (her tabakada gruplardan birinde sonucu olan kimse yok); etki ve p hesaplanamıyor. Yalnızca ayrılma raporu verilir. | | E | Karar 2, boş tabaka kuralı madde 4 |
| A sütunu, cümle; {N} listedeki, {m} atanan kişi sayısı | `TASARIM_ONCE` … `TASARIM_ORTA` … `TASARIM_SONRA` | Listedeki {N} kişiden {m} kişi, her tabakada rastgele seçilerek atandı. | | E (spec taslağı) | Karar 3 madde 4 |
| A sütunu, cümle | `ETKI_KIMLER` | Tahmin edilen etki atanan (ve sonucu olan) kişiler içindir. | | E (spec taslağı) | Karar 3 madde 4 |
| A sütunu, cümle | `IKI_KATMAN_A` | Bu tahmin, sonucu olan kişiler içindir; tabakalar atamadaki paylarıyla ağırlıklandırılmıştır. | | E | §4.1 madde 1 (a) |
| A sütunu, cümle | `IKI_KATMAN_B` | Ayrılan kişiler her tabakada ve grupta kalanlara benziyorsa bu, bütün atanan örneğin etkisidir. | | E | §4.1 madde 1 (b) |
| A sütunu, cümle | `SIFIR_HIPOTEZI` | Test, “müdahale ne sonucu ne de ayrılmayı etkiledi” birleşik sıfır hipotezini sınar. | | E (spec taslağı) | Karar 1 madde 5 |
| A sütunu, cümle (aralık verildiğinde) | `ARALIK_VARSAYIMI` | Güven aralığı, sabit etki ve müdahaleden bağımsız ayrılma varsayımına dayanır. | | E (spec taslağı) | Karar 1 madde 5 |
| A sütunu, cümle | `COKLU_KARSILASTIRMA` | Aynı dosyadaki birden fazla sonuç sütunu analiz edilirse her biri ayrı bir testtir; testlerden bazıları yalnızca şans eseri anlamlı çıkabilir. | | E | §4.1 madde 6 |
| A sütunu, cümle (atanmayanlarda değer varsa); {N} değeri olan atanmayan kişi sayısı | `ATANMAYAN_ONCE` … `ATANMAYAN_SONRA` | Atanmayan {N} kişinin sonuç değeri var; analize katılmadı. Bu beklenmiyorsa veri girişini kontrol edin. | | E (spec taslağı) | §4.1 madde 9 |

## Ayrılma

| Yer | Sabit | Taslak metin | İngilizce | Durum | Spec karşılığı |
|---|---|---|---|---|---|
| A sütunu | `ETIKET_GENEL_AYRILMA` | Genel ayrılma | | E | Karar 1 madde 3 |
| A sütunu; yön grup adlarıyla | `ETIKET_AYRILMA_FARKI` + " ({grup1} − {grup2})" | Ayrılma farkı ({grup1} − {grup2}) | | E | §5.2; beş noktadaki kararlar 1 |
| A sütunu | `ETIKET_AYRILMA_P` | Ayrılma testinin p'si (iki yönlü) | | E | §4.1 madde 2 |
| A sütunu | `ETIKET_WWC_TEMKINLI` | WWC sınıflandırması, temkinli sınır | | E | bölüm 3 |
| A sütunu | `ETIKET_WWC_IYIMSER` | WWC sınıflandırması, iyimser sınır | | E | bölüm 3 |
| B sütunu | `WWC_DUSUK` | Düşük ayrılma | | E | bölüm 3 (§4.3) |
| B sütunu | `WWC_YUKSEK` | Yüksek ayrılma | | E | bölüm 3 (§4.3) |
| A sütunu | `ETIKET_KAYNAK` | Kaynak | | E | bölüm 3 |
| B sütunu | `wwc::WWC_KAYNAK` | What Works Clearinghouse, Procedures and Standards Handbook, sürüm 5.0 (Aralık 2022 gözden geçirmesi), Tablo C.1, s. 150–151; PDF SHA-256 e603da1684993273e8cc3a4f7ebd76060261ef61107b8db9776c99efcfaf07ea | | K (Görev 6) | bölüm 3 |

## Analiz örneğinde denge

Sıra: K3e cümlesi (tabakalama etkinse) → boş satır → başlık ve satırlar → K3a/K3b özet satırı → boş satır → grup
başlığı ve grup toplamları. Gösterilecek satır kalmadıysa başlık ve boş satır yazılmaz; sayfada K3e cümlesi ve grup
toplamları kalır (K3e). Tabakalama tek tabakaya çöktüyse (`StrataPlan.etkin` değil) K3e cümlesi yazılmaz; tabakalama
sütunları öteki seçenekli bilgiler gibi gösterilir (K3a/K3b) ve başlık A1'dedir.

| Yer | Sabit | Taslak metin | İngilizce | Durum | Spec karşılığı |
|---|---|---|---|---|---|
| A1 (S2 durumunda sayfanın tek içeriği) | `ANALIZ_ORNEGI_DENGESI_YOK` | Analiz örneğinde denge, gruplar küçük olduğu ya da gruplardan ayrılan kişi az olduğu için gösterilmiyor; az sayıda kişinin bilgisi tek tek görülebilirdi. | | K (yer tutucu) | S2 |
| A1, satırların üstünde (tabakalama etkinse); {sütun adları} "Her seçeneği gruplara orantılı dağıt" işaretli sütunların adları, atama dosyasındaki sırayla, ", " ile birleşik | `K3E_ONCE` + " ({sütun adları}) " + `K3E_SONRA` | Tabakalamada kullanılan bilgiler ({sütun adları}) bu sayfada gösterilmez: analiz her tabakayı kendi içinde karşılaştırdığı ve tabakaları atamadaki paylarıyla ağırlıklandırdığı için bu bilgiler tahminde dengelidir. | | K (yer tutucu, 23 Aralık) | K3e |
| Başlık (A; K3e cümlesi varsa A3, yoksa A1) | `ETIKET_BILGI` | Bilgi | | E | Karar 1 madde 4 |
| Başlık (B) | `ETIKET_SECENEK` | Seçenek | | E | Karar 1 madde 4 |
| Başlık (C) | `ETIKET_SMD_ATAMA` | SMD (atamada) | | E | Görev 11 kararı 1 |
| Başlık (D) | `ETIKET_SMD_ANALIZ` | SMD (analiz örneğinde) | | E | Görev 11 kararı 1 |
| Satırların altında, gizlenen satır varsa; {N} gizlenen satır sayısı (az kişili seçenekler, tamamlayıcı gizlenenler, az eksikli göstergeler; K3e'nin çıkardığı tabakalama satırları sayılmaz) | `AZ_KISILI_SECENEK_ONCE` … `AZ_KISILI_SECENEK_SONRA` | Az kişili seçenekleri korumak için {N} satır gösterilmiyor. | | K (yer tutucu, 21 Aralık) | K3a/K3b |
| Grup başlığı | `grup_adlari` | {grup1} · {grup2} | — | K | beş noktadaki kararlar 1 |
| A sütunu (grup toplamları) | `ETIKET_N_ANALIZ` | Analiz örneğindeki kişi | | E | K3 |

Satır adları (A ve B sütunu) atama dosyasının sütun ve seçenek adlarıdır; çekirdekten gelen düzey adları için bkz.
"Çekirdekten gelen metinler".

## Tabakalar

| Yer | Sabit | Taslak metin | İngilizce | Durum | Spec karşılığı |
|---|---|---|---|---|---|
| Başlık | `ETIKET_TABAKA` | Tabaka | | E | §4.2 |
| Başlık | `ETIKET_M_S` | Atanan kişi (m_s) | | E | §4.2 |
| Başlık | `ETIKET_TASARIM_AGIRLIGI` | Tasarım ağırlığı | | K | Görev 8 kararı 1 |
| Başlık | `ETIKET_ANALIZ_AGIRLIGI` | Analizde kullanılan ağırlık | | K | Görev 8 kararı 1 |
| Başlık (×4) | `ETIKET_ATANAN` / `ETIKET_SONUCLU` + " ({grup})" | Atanan ({grup1}) · Atanan ({grup2}) · Sonucu olan ({grup1}) · Sonucu olan ({grup2}) | | E | §4.2; beş noktadaki kararlar 1 |
| Başlık | `ETIKET_DURUM` | Durum | | E | §4.2 |
| Durum sütunu | `DUSTU` | düştü | | K | Görev 8 kararı 1 |
| Analiz ağırlığı sütunu (düşen tabaka) | `TIRE` | — | | K | Görev 8 kararı 1 |
| "Sonucu olan" iki hücresi, K3d ile gizlenen tabakada (boş bırakılmaz) | `K3D_GIZLI` | gizli | | K (yer tutucu, 22 Aralık) | K3d; Görev 11 düzeltme turu 3 |
| Tablonun hemen altında, K3d ile gizlenen tabaka varsa; {N} gizlenen tabaka sayısı | `K3D_TABAKA_ONCE` … `K3D_TABAKA_SONRA` | Az kişili tabakaları korumak için {N} tabakada sonucu olan kişi sayıları gösterilmiyor. | | K (yer tutucu, 22 Aralık) | K3d |
| Bir boş satırdan sonra, düşen tabaka varsa | `DUSEN_TABAKA` | “düştü” işaretli tabakalarda gruplardan birinde sonucu olan kimse kalmadığı için bu tabakalar analize girmedi; ağırlıkları kalan tabakalar arasında yeniden ölçeklendi. | | E | Karar 2, boş tabaka kuralı madde 6 |
| A sütunu (aynı durumda) | `ETIKET_HESAP_DISI` | Düşen tabakalarda kalan atanan kişilerin payı | | E | Karar 2, boş tabaka kuralı madde 6 |

Tabaka adları (A sütunu) atama dosyasının seçenek adlarından ve çekirdekten gelir; bkz. "Çekirdekten gelen metinler".

## Randomizasyon dağılımı

| Yer | Sabit | Taslak metin | İngilizce | Durum | Spec karşılığı |
|---|---|---|---|---|---|
| A1 (histogram varken) | `DAGILIM_ACIKLAMA` | Referans atamalarında (τ₀ = 0) istatistiğin dağılımı; 40 eşit genişlikli sınıf. | | E | K12 |
| Başlık | `ETIKET_SINIF_ALT` | Sınıfın alt sınırı | | E | K12 |
| Başlık | `ETIKET_SINIF_UST` | Sınıfın üst sınırı | | E | K12 |
| Başlık | `ETIKET_SIKLIK` | Sıklık | | E | K12 |
| D sütunu, gözlenen τ̂'nın sınıfında | `GOZLENEN_ISARETI` | ◀ gözlenen τ̂ | | E | K12 |
| A sütunu | `ETIKET_GOZLENEN` | Gözlenen τ̂ | | E | K12 |
| A sütunu | `ETIKET_TANIMSIZ` | İstatistiği tanımsız referans ataması (histogramda yok) | | E | K12 |
| A1 (K2: küçük örnek) | `HISTOGRAM_YOK` | Gruplar küçük olduğu için randomizasyon dağılımının histogramı gösterilmiyor. | | K (yer tutucu) | K2 |
| A1 (τ̂ tanımsız) | `DAGILIM_TAU_YOK` | Gözlenen atamada bütün tabakalar düştüğü için randomizasyon dağılımı gösterilmiyor. | | E | Görev 11 kararı 7 |

## Parametreler (A: anahtar, B: açıklama, C: değer)

Çalışma ölçümleri (proje sahibi, 22 Aralık 2026): `analiz_zamani`, `on_cekim_deneme`, `on_cekim_kabul`,
`on_cekim_kabul_orani`, `on_cekim_farkli_atama` ve `sure_sn`. Sonucun dışındadır; yalnızca bu satırlarda yazılır,
analiz JSON'unda yoktur. Aynı dosyanın iki analizi yalnızca bu satırlarda (ve dosyanın oluşturma tarihinde) ayrışabilir.
Aşağıda "Yer" sütununda "(çalışma ölçümü)" diye işaretlidir.

| Yer | Sabit | Taslak metin | İngilizce | Durum | Spec karşılığı |
|---|---|---|---|---|---|
| Başlık A1 | `ETIKET_ANAHTAR` | Anahtar | | K | Görev 11 kararı 5 |
| Başlık B1 | `ETIKET_ACIKLAMA` | Açıklama | | K | Görev 11 kararı 5 |
| Başlık C1 | `ETIKET_DEGER` | Değer | | K | Görev 11 kararı 5 |
| `arac_surumu` | `P_ARAC_SURUMU` | Araç sürümü | | E | §4.2 |
| `atama_zamani`; değer atama dosyasının Parametreler'indeki `olusturma_zamani` hücresinden olduğu gibi (metin olmayan hücre okuyucunun gösterimiyle), yoksa "-" | `P_ATAMA_ZAMANI` | Atama zamanı (atama dosyasından) | | E | beş noktadaki kararlar 2; Görev 11 kararı 4 |
| `analiz_zamani` (çalışma ölçümü) | `P_ANALIZ_ZAMANI` | Analiz zamanı (UTC) | | E | Görev 11 kararı 4 |
| `dosya_sha256` | `P_DOSYA_SHA256` | Analiz edilen dosyanın SHA-256'sı | | E | §4.2, §5.5 |
| `parmak_izi` | `P_PARMAK_IZI` | Atamanın parmak izi (içerikten) | | E | §5.5 |
| `analiz_tohumu` (değer metin) | `P_ANALIZ_TOHUMU` | Analiz tohumu | | E | §4.2, Karar 5 madde 2 |
| `b` | `P_B` | Referans atama sayısı (B) | | E | §4.2 |
| `alfa` | `P_ALFA` | Analiz α'sı | | E | §4.2 |
| `sonuc_sutunu` | `P_SONUC_SUTUNU` | Sonuç sütunu | | E | — |
| `sonuc_turu` (değer `Sayi`/`EvetHayir`) | `P_SONUC_TURU` | Sonuç türü | | E | §5.3 |
| `on_cekim_deneme` (çalışma ölçümü) | `P_ON_CEKIM_DENEME` | Ön çekimdeki deneme sayısı | | E | §5.6 |
| `on_cekim_kabul` (çalışma ölçümü) | `P_ON_CEKIM_KABUL` | Ön çekimdeki kabul sayısı | | E | §5.6 |
| `on_cekim_kabul_orani` (çalışma ölçümü) | `P_ON_CEKIM_KABUL_ORANI` | Ön çekimdeki kabul oranı | | E | §4.2 |
| `on_cekim_farkli_atama` (çalışma ölçümü) | `P_ON_CEKIM_FARKLI` | Ön çekimdeki farklı atama sayısı | | E | §4.2 |
| `farkli_atama` | `P_FARKLI_ATAMA` | B referans ataması arasında farklı atama sayısı | | E | §4.2, K4 |
| `en_kucuk_p` | `P_EN_KUCUK_P` | Ulaşılabilir en küçük p | | E | §4.2 |
| `tanimsiz_atama` | `P_TANIMSIZ` | İstatistiği tanımsız referans ataması | | E | §4.2 |
| `ayni_bolunme` | `P_AYNI_BOLUNME` | Gözlenen atama gibi bölen referans ataması | | E | §5.1 madde 1 |
| `dusen_cekilis` | `P_DUSEN_CEKILIS` | En az bir tabakası düşen referans ataması | | E | Karar 5 madde 6 düzeltmesi |
| `sure_sn` (çalışma ölçümü) | `P_SURE` | Süre (saniye) | | E | §4.2 |
| `denetim_kapsami` (açıklama) | `P_DENETIM_KAPSAMI` | Denetim kapsamı | | E | plan, "Denetim kapsamı satırı" |
| `denetim_kapsami` (değer) | `DENETIM_KAPSAMI` | Denetlenen: sütunların sırası ve başlıkları, grup sütunu (satır satır), M (bit düzeyinde) ve veri özetleri (Parametreler'le). Dengede kullanılmayan sütunların değerleri denetlenmez; bu değerler analizi etkilemez. | | K (yer tutucu, 20 Aralık) | plan, "Sütun düzeni ve denetim kapsamının metni" |
| `analiz_json_{i}` (açıklama); {i} parça sırası, {n} parça sayısı | `P_JSON` + " {i}/{n} " + `P_JSON_SONRA` | Analiz JSON'u, parça {i}/{n} — parçalar sırayla art arda birleştirilir | | E | §4.2 |

## Çekirdekten gelen metinler

Bunlar `metinler::tr`'nin dışındaki, atama çekirdeğinin ya da okumanın metinleridir; analiz Excel'i onları olduğu
gibi yazar. v0.4.0'da İngilizce karşılık isterler (Görev 11 gözden geçirmesi m1).

| Yer | Kaynak | Taslak metin | İngilizce | Durum | Spec karşılığı |
|---|---|---|---|---|---|
| Tabakalar A sütunu (tabakasız ya da tek tabakaya çökmüş tasarım) | `strata.rs` `ETIKET_TUMU` | Tüm katılımcılar | | K (v0.2) | tabaka planı |
| Tabakalar A sütunu (birleşen küçük seçenekler ayrı bir tabaka olduğunda) | `strata.rs` `ETIKET_KUCUK` | Az kişili seçenekler | | K (v0.3) | spec "Tasarımda tek kişilik ya da çok küçük tabakalar" |
| Tabakalar A sütunu (küçük seçenekler en küçük tabakaya katıldığında) | `strata.rs` (`ETIKET_KUCUK` + " + " + etiket) | Az kişili seçenekler + {tabaka} | | K (v0.3) | aynı |
| Tabakalar A sütunu (birden fazla tabakalama sütunu) | `strata.rs` (seçenekler " × " ile) | {seçenek} × {seçenek} | | K (v0.2) | tabaka planı |
| Denge B sütunu (eksik değer bir seçenek sayıldığında) | `encode/levels.rs` `DUZEY_EKSIK` | Eksik | | K (v0.2) | denge raporu |
| Denge B sütunu (birleşen az kişili seçenekler) | `encode/levels.rs` `DUZEY_DIGER` | Diğer | | K (v0.2) | denge raporu |
| Denge A sütunu (sayı sütununun eksik bilgi göstergesi satırı) | `balance.rs` ("Eksik: " + başlık) | Eksik: {sütun} | | K (v0.3) | denge raporu |
| Parametreler C sütunu, boş değer (ör. atama zamanı yoksa) | `yaz.rs` (sonuç dosyasıyla aynı kural) | - | | K | Parametreler'in boş değer düzeni |

## Hata iletileri

Analiz başlamadan (ya da ön çekimde) duran analizin iletileri (proje sahibi, 23 Aralık 2026, "Hata iletileri metin
tablosunda"). Excel'e girmez; ekranda gösterilir. Kod: `metinler::tr`'nin 31 sabiti; iletiler `hata.rs`'te
(`AnalizHatasi`'nın `Display`'i) ve `oku.rs`, `tasarim.rs`, `sonuc.rs`'te birleştirilir. Çekirdeğin kendi hataları
(`AnalizHatasi::Cekirdek`) çekirdeğin metniyle yazılır; bu tabloda değildir.

### Sabitler

| Yer | Sabit | Taslak metin | İngilizce | Durum | Spec karşılığı |
|---|---|---|---|---|---|
| Sürüm iletisi, sürümden önce | `SURUM_DESTEKLENMIYOR` | Bu dosya, analizin desteklemediği bir Equiset sürümüyle üretilmiş; sürüm desteklenmiyor | | E | §4.1 madde 3, §5.4 |
| Sürüm iletisi, sonda | `SURUM_DESTEKLENEN` | Analiz, v0.2.0 ve sonraki sürümlerle üretilmiş sonuç dosyalarını destekler. | | E | §4.1 madde 3, §5.4 |
| `Satır no` iletisi, başta | `SATIR_NO_GECERSIZ` | Atama sayfasındaki “Satır no” sütunu bozulmuş. Her değer, girdi dosyasındaki Excel satır numarasıdır ve birbirinden farklı bir pozitif tam sayı olmalıdır. | | E | plan, "`Satır no` kuralı" |
| `Satır no` iletisi, neden (değer yineleniyor) | `SATIR_NO_YINELENEN` | bu değer başka bir satırda da var | | E | plan, "`Satır no` kuralı" |
| `Satır no` iletisi, neden (değer pozitif tam sayı değil) | `SATIR_NO_TAM_SAYI_DEGIL` | pozitif tam sayı değil | | E | plan, "`Satır no` kuralı" |
| Yeniden üretim iletisi, başta; ardından ": " ve neden | `YENIDEN_URETILEMEDI` | Dosya ile tasarım uyuşmuyor; atama yeniden üretilemez | | E | §4.1 madde 3 |
| Neden: Grup sütununda tanınmayan etiket | `GRUP_TANINMIYOR` | Grup sütununda tanınmayan etiket | | E | §4.1 madde 3 |
| Neden: sütun düzeni, başta | `SUTUNLAR_UYUSMUYOR` | Atama sayfasının sütunları, aracın yazdığı sütunlarla aynı sırada değil | | E | §4.1 madde 3; katı düzen (20 Aralık) |
| Neden: sütun düzeni, beklenen sütunun adından önce | `SUTUN_BEKLENEN` | beklenen | | E | katı düzen (20 Aralık) |
| Neden: sütun düzeni, bulunan sütunun adından önce | `SUTUN_BULUNAN` | bulunan | | E | katı düzen (20 Aralık) |
| Neden: sütun düzeni, beklenen konumda sütun yoksa sütun adı yerine | `SUTUN_YOK` | (sütun yok) | | E | katı düzen (20 Aralık) |
| Neden: sütun düzeni, sonda | `SONUC_SUTUNU_EN_SAGA` | Sonuç sütununu en sağa, aracın eklediği dört sütundan (Satır no, Grup, Tabaka, Atanmama nedeni) sonra ekleyin; özgün sütunların yerini ve adını değiştirmeyin. | | E | katı düzen (20 Aralık) |
| Birleştirilmiş hücre iletisi, başta; ardından ": " ve bölge | `BIRLESIK_HUCRE` | Atama sayfasında birleştirilmiş hücre var | | E | birleştirilmiş hücre kuralı (20 Aralık) |
| Birleştirilmiş hücre iletisi, sonda | `BIRLESIK_HUCRE_KALDIR` | Birleştirmeyi kaldırın; her kişinin değeri kendi satırında olsun. | | E | birleştirilmiş hücre kuralı (20 Aralık) |
| Neden: Grup sütunu yeniden üretimden farklı, başta | `GRUP_FARKLI` | Grup sütunu, yeniden üretilen atamayla aynı değil | | E | Görev 2, birinci denetim |
| Grup sütunu nedeninde dosyadaki grubun önünde; M iletisinde dosyadaki M'nin önünde | `GRUP_DOSYADA` | dosyada | | E | Görev 2; §5.7 |
| Grup sütunu nedeninde yeniden üretilen grubun önünde; M iletisinde yeniden üretilen M'nin önünde | `GRUP_URETILEN` | yeniden üretimde | | E | Görev 2; §5.7 |
| Yeniden üretim iletisinin sonunda, Atama'daki satır sayısı Parametreler'deki kişi sayısından farklıysa | `SATIR_SILMEYIN` | Ayrılan kişinin satırını silmeyin, sonuç hücresini boş bırakın. | | K (düzeltme turu 1, seçenek B) | §4.1 madde 3; plan, "Satır iletisi (seçenek B)" |
| M iletisi, başta | `M_TUTMADI` | Atamanın M değeri yeniden üretilemedi; dosya ile tasarım uyuşmuyor | | E | §5.7, Karar 3 madde 2 |
| Neden: veri özetleri farklı; ardından ": " ve ilk farklı sütunun adı (bulunursa) | `VERI_OZETI_FARKLI` | Atamada kullanılan bir sütunun değerleri, atamadakiyle aynı değil | | E | Görev 2, üçüncü denetim |
| Kimlik yerine `Satır no` gösterilirken önek (sorunlu hücre listesi; Grup sütunu nedeni) | `SATIR` | Satır | | E | plan, "Satır N" biçimi (20 Aralık) |
| Sorunlu hücre listesinde değer yerine: yalnızca boşluk içeren metin | `DEGER_BOSLUK` | (yalnızca boşluk) | | E | düzeltme turu 1 (20 Aralık) |
| Sorunlu hücre listesinde değer yerine: formülün verdiği boş metin | `DEGER_BOS_METIN` | (formülden boş metin) | | E | düzeltme turu 1 (20 Aralık) |
| Sorunlu hücre listesinde değer yerine: tarih hücresi | `DEGER_TARIH` | (tarih) | | E | düzeltme turu 1 (20 Aralık) |
| Sayı olmayan değer iletisi, başta | `SAYI_DEGIL` | Sonuç sütununda sayı olmayan değerler var. Eksik sonuç için hücreyi boş bırakın; NA, - ya da metin olarak yazılmış sayı kabul edilmez. | | E | §4.1 madde 8 |
| Evet/hayır iletisi, başta | `IKI_DEGERLI_KOD` | Evet/hayır sonucu yalnızca 0 ve 1 olabilir; 1, olayın gerçekleştiğini gösterir. Sütunu 0/1'e çevirin. | | E | §4.1 madde 5 |
| Evet/hayır iletisi, `IKI_DEGERLI_KOD`'dan sonra | `IKIDEN_FAZLA_SECENEK` | İkiden fazla seçenekli sonuç desteklenmez. | | E | §4.1 madde 5 |
| Sorunlu hücre listesinin sonunda, listelenmeyen hücre sayısından önce | `VE_KALAN` | listelenmeyen hücre sayısı | | E | §4.1 madde 8 |
| Ön çekim iletisi, başta | `ON_CEKIM_KABUL_YOK` | Ön çekimde hiçbir referans ataması kabul edilmedi; atananlar sabitken eşiği karşılayan bir grup dağılımı bulunamadığı için analiz yapılamaz | | E | §5.6 |
| Ön çekim iletisi, deneme sayısından sonra | `DENEME` | deneme | | E | §5.6 |
| İç hata iletisi, başta; ardından ": " ve ayrıntı | `IC_HATA` | İç hata | | E | — |

### Birleşik iletiler

Sabitler iletide aşağıdaki biçimlerde birleşir. "Satır" ve "satır" sözcüklerinden ikisi koddaki sabit metindir;
`SATIR` sabitinden gelmez (aşağıda işaretli).

| İleti (`AnalizHatasi`) | Biçim |
|---|---|
| `AnalizSurumDesteklenmiyor` | `SURUM_DESTEKLENMIYOR` ({sürüm}). `SURUM_DESTEKLENEN` |
| `AnalizSatirNo` | `SATIR_NO_GECERSIZ` Satır {satır}: “{değer}”, `SATIR_NO_YINELENEN` ya da `SATIR_NO_TAM_SAYI_DEGIL`. ("Satır" `hata.rs`'te sabit metin) |
| `AnalizSayiDegil` | `SAYI_DEGIL`; ardından en çok 20 satır "{kimlik}: “{değer}”"; listelenmeyen varsa son satır "`VE_KALAN`: {N}". {kimlik} kimlik hücresi ya da "`SATIR` {satır}"; {değer} hücre metni ya da `DEGER_BOSLUK`, `DEGER_BOS_METIN`, `DEGER_TARIH` |
| `AnalizIkiDegerliKod` | `IKI_DEGERLI_KOD` `IKIDEN_FAZLA_SECENEK`; ardından `AnalizSayiDegil`'deki gibi liste |
| `AnalizYenidenUretilemedi` | `YENIDEN_URETILEMEDI`: {neden}. Neden yeniden üretimdense (Grup sütunu farklı, veri özetleri farklı ya da çekirdeğin yeniden üretimdeki hatası, çekirdeğin metniyle) ve Atama'daki satır sayısı Parametreler'deki kişi sayısından farklıysa {neden} sonuna ". `SATIR_SILMEYIN`" eklenir; okumadan gelen nedenlerde (sütun düzeni, tanınmayan grup etiketi) eklenmez |
| Neden: sütun düzeni | `SUTUNLAR_UYUSMUYOR`: `SUTUN_BEKLENEN` “{sütun}”, `SUTUN_BULUNAN` “{sütun}” (sütun yoksa “`SUTUN_YOK`”). `SONUC_SUTUNU_EN_SAGA` |
| Neden: tanınmayan grup etiketi | `GRUP_TANINMIYOR`: satır {satır}, “{değer}” ("satır" `oku.rs`'te sabit metin) |
| Neden: Grup sütunu farklı | `GRUP_FARKLI`: `SATIR` {satır}, `GRUP_DOSYADA` “{grup}”, `GRUP_URETILEN` “{grup}” |
| Neden: veri özetleri farklı | `VERI_OZETI_FARKLI`: “{sütun}” (sütun bulunamazsa yalnızca `VERI_OZETI_FARKLI`) |
| `AnalizMTutmadi` | `M_TUTMADI`: `GRUP_DOSYADA` {M}, `GRUP_URETILEN` {M}. |
| `AnalizBirlesikHucre` | `BIRLESIK_HUCRE`: {bölge}. `BIRLESIK_HUCRE_KALDIR` ({bölge} "F12:F13" biçiminde) |
| `AnalizOnCekimKabulYok` | `ON_CEKIM_KABUL_YOK` ({deneme} `DENEME`). |
| `IcHata` | `IC_HATA`: {ayrıntı} |

### Koda gömülü metinler (henüz `metinler::tr`'de değil)

Görev 11 tur 5 gözden geçirmesi (M3, 23 Aralık 2026). Bunlar kullanıcıya görünebilir ama sabit değildir; kesin
metinler gelince `metinler::tr`'ye alınır (v0.4.0'ın İngilizce arayüzü için gerekli).

| Yer | Koddaki metin | İngilizce | Not |
|---|---|---|---|
| `hata.rs`, `GRUP_FARKLI` iletisi | Satır | | yukarıda `SATIR` diye geçer |
| `oku.rs`, `GRUP_TANINMIYOR` iletisi | satır | | |
| `oku.rs`, `hucre_metni` (mantıksal hücre iletilerde) | DOĞRU / YANLIŞ | | Excel'in Türkçe mantıksal değerleri |
| `oku.rs`, Parametreler okunamadı (`ParametrelerOkunamadi` ayrıntısı) | "{Parametreler sayfa adı}" sayfası yok | | çekirdeğin `ParametrelerOkunamadi` iletisine eklenir |
| aynı | {arac_surumu} değeri metin değil | | |
| aynı | {arac_surumu} satırı yok | | |
| aynı | {arac_surumu} çözülemedi: {sürüm} | | |
| aynı | atama_basliklari ek sütunlarla bitmiyor | | |
| aynı | kimlik sütunu {sütun} yok | | |

## Sayı biçimleri

Hücredeki değer tamdır; aşağıdakiler yalnızca gösterimdir.
- τ̂, ortalamalar, SS, aralık sınırları ve sınıf sınırları: 0.000.
- p, Monte Carlo SE ve ağırlıklar: 0.0000.
- g, SMD'ler ve analiz α'sı: 0.00.
- Ayrılma oranları, ayrılma farkı ve hesap dışı pay: yüzde, 0.0%.
- Kişi sayıları: tam sayı.
