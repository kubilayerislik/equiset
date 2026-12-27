# v0.4.0 metin tablosu ve terim sözlüğü (Görev 12)

Kayıt: 27 Aralık 2026. Plan: `docs/superpowers/plans/2026-12-24-v040-ingilizce.md`, Görev 12. Spec:
`docs/superpowers/specs/2026-12-24-v040-ingilizce-design.md` (§2, §4.3, §4.5, §5.3, §9).

**Durum: proje sahibinin kesin metinleri bekleniyor (Görev 12, Step 4: DUR).** Bu belge kodda hiçbir metni
değiştirmez. Türkçe sütunu bugünkü koddur (harfiyen); İngilizce sütunu taslaktır. Kesin TR ve EN metinler gelince kod
ve tablo birlikte güncellenir, satırın durumu "Kesin (<tarih>)" olur.

## Nasıl okunur

- **Anahtar.** `core:` çekirdeğin metin kümesi (`crates/core/src/metin/{tr,en}.rs`, `Metinler` yapısının alan yolu;
  örneğin `core:apa.karar_baslik` → `TR.apa.karar_baslik`). `web:` arayüzün metin kümesi
  (`web/src/metin/{tr,en}.ts`, nesnedeki yol; örneğin `web:dosya.baslik` → `tr.dosya.baslik`). `dis:` metin
  kümelerinin dışındaki metinler (bölüm 8); karşılaştırmaya girmez.
- **Yer.** Satırda ekran ya da dosyadaki yer; dosya yolları alt bölümün başındaki "Yer:" satırında.
- **TR (bugünkü, harfiyen).** Koddaki metnin kendisi:
  - sabit metin harfiyen;
  - TS kalıbı (işlev): her parametre yerine `{parametre adı}` yazılarak çağrılmış hâli; sayı biçimlemesi yer
    tutucuyu olduğu gibi bırakır. Dallı kalıplarda her dal `[dal] metin` olarak, `<br>` ile ayrılır.
    `sonuc.yuzde`, `sonuc.alfa*` ve `ortak.sayi` örnek değerle gösterilir (`[y = 35]` gibi);
  - Rust kalıbı (biçim işlevi): işlevin gövdesindeki dize sabitleri kaynaktaki sırayla, ` ‖ ` ile ayrılmış
    (`{x}` koddaki parametre ya da yerel değişkendir; `{x:.4}` Rust biçim belirtecidir);
  - TS listesi: öğeler ` ‖ ` ile ayrılır;
  - kalın parça `**…**`; baştaki ya da sondaki boşluk `␣`; tablodaki `\|` metindeki `|` işaretidir.
- **EN taslak.** Koddaki İngilizce taslak, aynı kuralla. EN kalıpları TR parametre adlarıyla çağrılmıştır.
  "EN tekil–çoğul" durumundaki satırlarda tablo çoğul biçimi gösterir; tekil biçim kalıbın içindedir.
- **Değişen yerler.** TR metnindeki yer tutucular.
- **Durum.** "Taslak": TR bugünkü metin, EN taslak. "TR = EN": iki dilde aynı. "Kesin TR ve EN (v0.3.1)": v0.3.1
  metin tablosunun "Kararlar" bölümündeki ya da v0.3.1'den taşınan APA metni. "dosyaya bugün TR yazılır": sonuç
  dosyası bugün her dilde `TR.excel` ile yazılır (dile göre yazım Görev 13). "**donmuş ad** (K7)" ve "okuyucu tanır
  (K7)": bkz. K7. "iç hata": yalnızca yazılım hatasında görünür. **Kn**: karar maddesi.

## Sayım

| Bölüm | Satır |
|---|---|
| 1. Arayüz | 260 |
| 2. Hata ve yönlendirme | 128 |
| 3. Excel | 69 |
| 4. APA | 22 |
| 5. `ESIK_ULASILAMAZ` | 4 |
| 6. Varsayılan grup adları | 4 |
| 7. `docs/v040-istekler.md`'deki iki gözden geçirme notu | 2 |
| Toplam (kod anahtarı) | 489 (core 170, web 319) |
| 8. Metin kümelerinin dışındaki v0.3.1 metinleri (`dis:`) | 9 |

## 0. Karar maddeleri (proje sahibine)

Her maddede seçenekler ve öneri vardır; ayrıntı ilgili bölümde.

| | Konu | Öneri | Bölüm |
|---|---|---|---|
| K1 | `ESIK_ULASILAMAZ`: tek kalıp yerine gösterge türüne göre dört satır | Dört satır (R0–R3); metinleri proje sahibi verir | 5 |
| K2 | Başlığı boş sütunun adı "Sütun {harf}" | (a) Türkçe kalsın | 8 |
| K3 | `PARAMETRELER_BIRDEN_COK`: "Birini silip…" üç ve daha çok sayfada yanlış | "Yalnızca birini bırakıp öbürlerini silin" | 2, aşağıda |
| K4 | Parametreler bulunamadı ayrıntısı: "sayfası yok" her durumda doğru değil | "Equiset ayar sayfası bulunamadı: …" | 2, aşağıda |
| K5 | `COK_DUZEYLI`: "… ya da bu bilgiyi kapalı bırakın" artık yalnız kapalı sütunda çıkıyor | "açmadan önce … birleştirmeyi düşünün" | 1.10, aşağıda |
| K6 | İngilizce varsayılan grup adları (taslak "Treatment"/"Control") | "Treatment"/"Control" | 6 |
| K7 | İşaretli düzey adları ("Missing", "Other", "TRUE", "FALSE") yayımla donar | (a) Görünen ad = tanınan ad, taslaklar kesinleşsin | aşağıda |
| K8 | `TEK_DEGER_BOS_ILETISI`: "Hayır" her değere uymuyor | İstekler belgesindeki yön | 7 |
| K9 | `EKSIK_DOKUMU_RASTGELE`: "grup sayıları listeden az" tam değil | İstekler belgesindeki yön | 7 |
| K10 | İngilizce taslaktaki terim tutarsızlıkları | Sözlükteki tek terim her yerde | aşağıda, 9 |
| K11 | Dosya adlarının İngilizcesi (spec §9) ve dosyaya yazılan "(atama)" eki | `equiset-result-…`, `equiset-settings-…`, `list`, " (assignment)" | 8 |

### K3. `PARAMETRELER_BIRDEN_COK`

Bugünkü taslak "Birini silip dosyayı yeniden seçin." Ölçütü sağlayan üç ya da daha çok sayfa olduğunda bir sayfayı
silmek yetmez. Öneri (iki iletide de, adlı ve adsız biçim):

| Anahtar | TR öneri | EN öneri |
|---|---|---|
| `hata.metinler.PARAMETRELER_BIRDEN_COK` | Bu dosyada Equiset ayarları birden çok sayfada var. Yalnızca birini bırakıp öbürlerini silin ve dosyayı yeniden seçin. | This file has Equiset settings on more than one sheet. Keep only one of them, delete the others and choose the file again. |
| `hata.parametrelerBirdenCok` | Equiset ayarları birden çok sayfada var: {liste}. Yalnızca birini bırakıp öbürlerini silin ve dosyayı yeniden seçin. | This file has Equiset settings on more than one sheet: {liste}. Keep only one of them, delete the others and choose the file again. |

Seçenek: iki sayfada bugünkü "Birini silip…", üç ve daha çok sayfada öneri (kalıp `denenen` sayısına bakar). Öneri tek
cümle: iki sayfada da doğrudur.

Kod notu (Görev 9 gözden geçirmesi): sayfa adları `HataAlanlari.denenen` alanında taşınıyor
(`crates/core/src/error.rs:136-139` belge yorumu, `:406-409`; `web/src/hatalar.ts:128`). Bu alanın öteki kullanımı
`SAYFA_YOK`'taki "denenen adlar"dır (`error.rs:402-405`, `hatalar.ts:80`); `PARAMETRELER_BIRDEN_COK`'ta ise
"ölçütü sağlayan sayfalar"dır, yani adı içeriğini söylemiyor. Öneri: kesin metin uygulanırken ayrı bir alan
(`sayfalar`) eklenir; `denenen` yalnızca `SAYFA_YOK`'ta kalır. Metin sorusu değildir, karar gerekirse ayrıca sorulur.

### K4. Parametreler bulunamadı ayrıntısı (`ayrinti.parametreler_sayfasi_yok`)

Bugün: "“Parametreler” / “Parameters” sayfası yok (A sütununda bicim_surumu satırı olan sayfa yok)"
(`crates/core/src/metin/tr.rs:380-382`, `en.rs:380-382`; `io/sayfa.rs` `parametreler_sayfasi`). İki durumda yanlış:
- "Parameters" adlı bir sayfa var ama A sütununda `bicim_surumu` satırı yok (Görev 9b: geri dönüş yalnızca
  "Parametreler" adını kabul eder). İleti sayfa yokmuş gibi konuşur.
- Bir sayfada `bicim_surumu` var ama `yapilandirma_json_` satırı yok: ölçüt ikisini birlikte arar
  (`io/sayfa.rs:102-123`), oysa ileti yalnız `bicim_surumu`'nu söyler.

Öneri (kalıba üçüncü argüman: `yapilandirma_json_` öneki):

| | TR öneri | EN öneri |
|---|---|---|
| `ayrinti.parametreler_sayfasi_yok` | Equiset ayar sayfası bulunamadı: hiçbir sayfanın A sütununda hem {anahtar} hem {önek}… satırı yok (varsayılan adlar: {adlar}) | No Equiset settings sheet was found: no sheet has both a {anahtar} row and a {önek}… row in column A (default names: {adlar}) |

Kullanıcıya görünen ileti değişmez (şablon okuyucuda `SABLON_OKUNAMADI`, metin `hata.metinler.SABLON_OKUNAMADI`);
bu metin "Ayrıntı" bölmesindedir.

### K5. `COK_DUZEYLI` (`web:uyari.cokDuzeyli`)

Görev 11 kararı 2'den beri bu uyarı yalnızca kapalı sütunda çıkar; açık sütunda karşılığı `bilgiler.cokSecenekBilgisi`
dir. Bu yüzden "ya da bu bilgiyi kapalı bırakın" önerisi garip: sütun zaten kapalı. Seçenekler:

| | TR öneri | EN öneri |
|---|---|---|
| (a) öneri | “{sutun}” sütununda {n} farklı seçenek var. Bu kadar çok seçenek öteki bilgilerin dengesini zayıflatabilir; bu bilgiyi açmadan önce az kişili seçenekleri birleştirmeyi düşünün. | The “{sutun}” column has {n} different categories. So many categories can weaken the balance of the other variables; consider merging small categories before turning this variable on. |
| (b) | “{sutun}” sütununda {n} farklı seçenek var. Bu kadar çok seçenek öteki bilgilerin dengesini zayıflatabilir; az kişili seçenekleri birleştirin. | The “{sutun}” column has {n} different categories. So many categories can weaken the balance of the other variables; merge small categories. |

### K7. Yayımla donan görünen adlar

- **Donmuş adlar (atamayı etkiler).** `EN.deger.diger`, `eksik`, `dogru`, `yanlis` ("Other", "Missing", "TRUE",
  "FALSE") `metin::TANINAN` aracılığıyla sürüm 3 dosyalarında verideki metni işaretli düzeye katar
  (`crates/core/src/metin/mod.rs`, `TANINAN`; spec §4.3 "Verideki işaretli düzey adları"). Yayımdan sonra değişirse
  sürüm 3 dosyalarının yeniden üretimi değişir (plan Görev 19, Görev 5b notu). Arayüzdeki `web:deger.*` karşılıkları
  çekirdekle aynı tutulur.
- **Okuyucunun tanıdığı adlar (v0.5.0 analizi okur).** `deger.atanmadi`, `eksik_veri`, `secilmedi`,
  `tum_katilimcilar`, `az_kisili`, `az_kisili_arti`, `gosterge` ve Atama başlıkları `excel.satir_no`, `grup`,
  `tabaka`, `neden` (spec §4.3 tablosu). Atamayı etkilemezler; ama sürüm 3 dosyası yazıldıktan sonra İngilizce biçim
  değişirse analiz okuyucusu eski İngilizceyi de tanımalıdır.

Seçenekler: (a) görünen ad = tanınan ad; bu satırların EN taslağı kesinleşir ve yayımdan sonra değişmez. (b) Görünen
ad değişebilir; tanınan ad ayrı bir sabite (`TANINAN`'da `EN.deger`'den bağımsız) alınır, testler dört adı sabitler.
Öneri: (a). "Missing", "Other", "TRUE", "FALSE" Excel'in ve istatistik yazılımlarının olağan adlarıdır.

### K10. İngilizce taslaktaki terim tutarsızlıkları

| Terim (TR) | Taslakta görülen biçimler | Öneri |
|---|---|---|
| «Gruplara alma» | `gruplar.eksikYontemleri.exclude_rows.ad` "Exclude"; `ESIK_ULASILAMAZ` iletileri «Do not assign» | "Exclude" her yerde (iletide «Exclude») |
| denge hassasiyeti | `gruplar.hassasiyetBasligi` "Balance strictness"; `AZAMI_CEKIM_ASILDI`, `KABUL_YOK` "balance precision" | "balance strictness" her yerde |
| lisans | `lisanslar.*` "License" (ABD yazımı); `lisansCercevesi.*` "licence" (İngiliz yazımı) | ABD yazımı "license" (taslağın geri kalanı ABD yazımıyla: "Standardized") |
| seçenek / düzey | arayüz "category"; Denge raporu sütunu `excel.duzey` "Level"; `ayrinti.degisken_sayisi` "levels" | "Category" (Excel'i aynı kullanıcı okur); Ayrıntı'da "categories" |
| Deney / Kontrol (rol) | `excel.deney` "Treatment", `excel.eksik_dk` "Missing (T/C)", `excel.n_t` "Treatment group size", `ayrinti.etiket_cok_uzun` "Treatment" | K6'nın kararına uyar |

## 1. Arayüz

`bilgiler.tekDegerBos` ve `sonuc.eksikDokumuRastgele` bölüm 7'de, `grup.*` bölüm 6'da.

### 1.1 `ortak`

Yer: ortak (birçok ekran).

| Anahtar | Yer | TR (bugünkü, harfiyen) | EN taslak | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `web:ortak.iptal` | ortak | İptal | Cancel | — | Taslak |
| `web:ortak.vazgec` | ortak | Vazgeç | Cancel | — | Taslak |
| `web:ortak.geri` | ortak | Geri | Back | — | Taslak |
| `web:ortak.devam` | ortak | Devam | Continue | — | Taslak |
| `web:ortak.saniye` | ortak | {n} sn | {n} s | `{n}` | Taslak |
| `web:ortak.sayi` | ortak | [n = 1234.5] 1.234,5 | [n = 1234.5] 1,234.5 | — | Taslak |

### 1.2 `kabuk`

Yer: üst çubuk · App.tsx, ui/DilDugmesi.tsx.

| Anahtar | Yer | TR (bugünkü, harfiyen) | EN taslak | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `web:kabuk.adimAdlari` | üst çubuk | Dosya ‖ Bilgiler ‖ Gruplar ‖ Oluşturuluyor ‖ Sonuç | File ‖ Variables ‖ Groups ‖ Creating ‖ Result | — | Taslak |
| `web:kabuk.adim` | üst çubuk | Adım {n} / {toplam} | Step {n} of {toplam} | `{n}`, `{toplam}` | Taslak |
| `web:kabuk.dil` | üst çubuk | Dil | Language | — | Taslak |
| `web:kabuk.gorunum` | üst çubuk | Görünüm | Appearance | — | Taslak |
| `web:kabuk.acikTema` | üst çubuk | Açık tema | Light theme | — | Taslak |
| `web:kabuk.koyuTema` | üst çubuk | Koyu tema | Dark theme | — | Taslak |

### 1.3 `lisanslar`

Yer: Lisanslar penceresi.

| Anahtar | Yer | TR (bugünkü, harfiyen) | EN taslak | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `web:lisanslar.baglanti` | Lisanslar | Lisanslar | Licenses | — | Taslak |
| `web:lisanslar.baslik` | Lisanslar | Üçüncü taraf lisansları | Third-party licenses | — | Taslak |
| `web:lisanslar.aciklama` | Lisanslar | Equiset’in içinde yer alan üçüncü taraf yazılımların telif bildirimleri ve lisans metinleri. Lisans metinleri özgün dilindedir. | Copyright notices and license texts of the third-party software included in Equiset. License texts are in their original language. | — | Taslak |
| `web:lisanslar.bolge` | Lisanslar | Lisans metinleri | License texts | — | Taslak |
| `web:lisanslar.kapat` | Lisanslar | Kapat | Close | — | Taslak |

### 1.4 `dosya`

Yer: Dosya · ekranlar/Dosya.tsx.

| Anahtar | Yer | TR (bugünkü, harfiyen) | EN taslak | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `web:dosya.baslik` | Dosya | Katılımcı listenizi seçin | Choose your participant list | — | Taslak |
| `web:dosya.altBaslik` | Dosya | Excel dosyası (xlsx, xls, xlsb, ods). | Excel file (xlsx, xls, xlsb, ods). | — | Taslak |
| `web:dosya.okunuyor` | Dosya | Dosya okunuyor… | Reading the file… | — | Taslak |
| `web:dosya.okunuyorEtiketi` | Dosya | Dosya okunuyor | Reading the file | — | Taslak |
| `web:dosya.ozet` | Dosya | {kisi} kişi · {bilgi} bilgi | {kisi} people · {bilgi} variables | `{kisi}`, `{bilgi}` | Taslak · EN tekil–çoğul |
| `web:dosya.sayfa` | Dosya | Sayfa: {ad} | Sheet: {ad} | `{ad}` | Taslak |
| `web:dosya.sayfaDegistir` | Dosya | Sayfa değiştir | Change sheet | — | Taslak |
| `web:dosya.degistir` | Dosya | değiştir | change | — | Taslak |
| `web:dosya.sayfaSecimi` | Dosya | Sayfa | Sheet | — | Taslak |
| `web:dosya.baslikSatiri` | Dosya | Başlık satırı: {n} | Header row: {n} | `{n}` | Taslak |
| `web:dosya.baslikSatiriDegistir` | Dosya | Başlık satırı değiştir | Change header row | — | Taslak |
| `web:dosya.baslikSatiriGirdisi` | Dosya | Başlık satırı | Header row | — | Taslak |
| `web:dosya.baskaDosya` | Dosya | Başka dosya | Another file | — | Taslak |
| `web:dosya.birak` | Dosya | Dosyayı buraya bırakın | Drop the file here | — | Taslak |
| `web:dosya.birakAlt` | Dosya | ya da tıklayıp seçin | or click to choose | — | Taslak |
| `web:dosya.yerelKalir` | Dosya | Dosya bilgisayarınızdan çıkmaz. | The file does not leave your computer. | — | Taslak |
| `web:dosya.sablonKullanilacak` | Dosya | ✓ Önceki çalışmanın ayarları kullanılacak ({ad}). | ✓ The settings of a previous run will be used ({ad}). | `{ad}` | Taslak |
| `web:dosya.sablonKullan` | Dosya | Önceki bir çalışmanın ayarlarını kullan | Use the settings of a previous run | — | Taslak |

### 1.5 `ornek`

Yer: Dosya, örnek kart · ui/OrnekKarti.tsx.

| Anahtar | Yer | TR (bugünkü, harfiyen) | EN taslak | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `web:ornek.baslik` | Dosya | Dosyanız şöyle görünmeli | Your file should look like this | — | Taslak |
| `web:ornek.devami` | Dosya | … | … | — | TR = EN |
| `web:ornek.kurallar` | Dosya | İlk satırda başlıklar ‖ Her satırda bir kişi ‖ Her sütunda bir bilgi | Headers in the first row ‖ One person per row ‖ One variable per column | — | Taslak |
| `web:ornek.indir` | Dosya | Örnek dosyayı indir | Download the sample file | — | Taslak |

### 1.6 `gruplar`

Yer: Gruplar · ekranlar/Gruplar.tsx.

| Anahtar | Yer | TR (bugünkü, harfiyen) | EN taslak | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `web:gruplar.baslik` | Gruplar | Gruplar | Groups | — | Taslak |
| `web:gruplar.kisiHesaplaniyor` | Gruplar | Kişi sayısı hesaplanıyor… | Counting people… | — | Taslak |
| `web:gruplar.kisiHesaplanamadi` | Gruplar | Kişi sayısı hesaplanamadı. | The number of people could not be counted. | — | Taslak |
| `web:gruplar.kisiSayisi` | Gruplar | [eksik yok] {kalan} kişi gruplara ayrılabilir.<br>[eksik var] {kalan} kişi gruplara ayrılabilir. (Bilgisi eksik {eksik} kişi gruplara alınmayacak.) | [eksik yok] {kalan} people can be assigned to groups.<br>[eksik var] {kalan} people can be assigned to groups. ({eksik} people with missing information will not be assigned.) | `{kalan}`, `{eksik}` | Taslak · EN tekil–çoğul |
| `web:gruplar.kalanKisi` | Gruplar | {n} kişi hiçbir gruba alınmayacak (kim olacağı rastgele belirlenir). | {n} people will not be assigned to any group (chosen at random). | `{n}` | Taslak · EN tekil–çoğul |
| `web:gruplar.herkesAlinacak` | Gruplar | Herkes bir gruba alınacak. | Everyone will be assigned to a group. | — | Taslak |
| `web:gruplar.hazirlaniyor` | Gruplar | Hazırlanıyor… | Preparing… | — | Taslak |
| `web:gruplar.grupAdiEtiketi` | Gruplar | [sira = 0] Birinci grubun adı<br>[sira = 1] İkinci grubun adı | [sira = 0] Name of the first group<br>[sira = 1] Name of the second group | — | Taslak |
| `web:gruplar.grupSayisiEtiketi` | Gruplar | [sira = 0] Birinci grubun kişi sayısı<br>[sira = 1] İkinci grubun kişi sayısı | [sira = 0] Number of people in the first group<br>[sira = 1] Number of people in the second group | — | Taslak |
| `web:gruplar.esitBol` | Gruplar | Eşit böl | Split equally | — | Taslak |
| `web:gruplar.gelismis` | Gruplar | Gelişmiş | Advanced | — | Taslak |
| `web:gruplar.hassasiyetBasligi` | Gruplar | Denge hassasiyeti (pₐ) | Balance strictness (pₐ) | — | Taslak |
| `web:gruplar.hassasiyetEtiketi` | Gruplar | Denge hassasiyeti | Balance strictness | — | Taslak |
| `web:gruplar.hassasiyetler['0.05'].ad` | Gruplar | 0,05 | 0.05 | — | Taslak |
| `web:gruplar.hassasiyetler['0.05'].aciklama` | Gruplar | Rastgele atamaların en dengeli %5'i kadar dengeli bir atama aranır. | Looks for an assignment as balanced as the most balanced 5% of random assignments. | — | Taslak |
| `web:gruplar.hassasiyetler['0.01'].ad` | Gruplar | 0,01 | 0.01 | — | Taslak |
| `web:gruplar.hassasiyetler['0.01'].aciklama` | Gruplar | Rastgele atamaların en dengeli %1'i kadar dengeli bir atama aranır. | Looks for an assignment as balanced as the most balanced 1% of random assignments. | — | Taslak |
| `web:gruplar.hassasiyetler['0.001'].ad` | Gruplar | 0,001 | 0.001 | — | Taslak |
| `web:gruplar.hassasiyetler['0.001'].aciklama` | Gruplar | Rastgele atamaların en dengeli %0,1'i kadar dengeli bir atama aranır. | Looks for an assignment as balanced as the most balanced 0.1% of random assignments. | — | Taslak |
| `web:gruplar.eksikBasligi` | Gruplar | Bilgisi eksik kişiler | People with missing information | — | Taslak |
| `web:gruplar.eksikYontemleri.mean_indicator.ad` | Gruplar | Gruplara al | Include | — | Taslak |
| `web:gruplar.eksikYontemleri.mean_indicator.aciklama` | Gruplar | Eksik sayılar ortalamayla tamamlanır; eksik seçenekler “Eksik” olarak ayrı tutulur. Herkes gruplara alınabilir. | Missing numbers are filled in with the mean; missing options are kept separately as “Missing”. Everyone can be assigned to groups. | — | Taslak |
| `web:gruplar.eksikYontemleri.exclude_rows.ad` | Gruplar | Gruplara alma | Exclude | — | Taslak · **K10** |
| `web:gruplar.eksikYontemleri.exclude_rows.aciklama` | Gruplar | Bilgisi eksik kişiler gruplara alınmaz; Excel'de “Atanmadı” olarak işaretlenir. | People with missing information are not assigned to groups; they are marked “Not assigned” in Excel. | — | Taslak |
| `web:gruplar.tohumBasligi` | Gruplar | Başlangıç sayısı | Seed | — | Taslak |
| `web:gruplar.kopyala` | Gruplar | Kopyala | Copy | — | Taslak |
| `web:gruplar.yeniSayi` | Gruplar | Yeni sayı | New seed | — | Taslak |
| `web:gruplar.kopyalandi` | Gruplar | Kopyalandı. | Copied. | — | Taslak |
| `web:gruplar.tohumAciklamasi` | Gruplar | Aynı dosya, aynı ayarlar ve aynı sayı her zaman aynı grupları verir. Bu sayı Excel dosyasına yazılır. | The same file, the same settings and the same seed always give the same groups. The seed is written to the Excel file. | — | Taslak |
| `web:gruplar.sablonKaydet` | Gruplar | Ayarları şablon olarak kaydet | Save settings as a template | — | Taslak |
| `web:gruplar.olustur` | Gruplar | Grupları oluştur | Create groups | — | Taslak |

### 1.7 `olusturuluyor`

Yer: Oluşturuluyor · ekranlar/Olusturuluyor.tsx.

| Anahtar | Yer | TR (bugünkü, harfiyen) | EN taslak | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `web:olusturuluyor.hazirlaniyor` | Oluşturuluyor | Dosya hazırlanıyor… | Preparing the file… | — | Taslak |
| `web:olusturuluyor.olusturuluyor` | Oluşturuluyor | Dengeli gruplar oluşturuluyor… | Creating balanced groups… | — | Taslak |
| `web:olusturuluyor.ayrintilar` | Oluşturuluyor | Ayrıntılar | Details | — | Taslak |
| `web:olusturuluyor.denemeler` | Oluşturuluyor | {n} deneme yapıldı · en iyi değer {enIyi} | {n} attempts made · best value {enIyi} | `{n}`, `{enIyi}` | Taslak · EN tekil–çoğul |

### 1.8 `bilgiler`

Yer: Bilgiler · ekranlar/Bilgiler.tsx.

| Anahtar | Yer | TR (bugünkü, harfiyen) | EN taslak | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `web:bilgiler.baslik` | Bilgiler | Hangi bilgiler dengelensin? | Which variables should be balanced? | — | Taslak |
| `web:bilgiler.altSatir` | Bilgiler | Açık bilgiler iki grupta benzer olacak şekilde dağıtılır. Kapalı bilgiler gruplar oluşturulurken kullanılmaz; “APA tablosunda göster” işaretliyse tabloda yine yer alır. | Variables that are on are distributed so that the two groups are similar. Variables that are off are not used when forming the groups; if “Show in APA table” is ticked, they still appear in the table. | — | Taslak |
| `web:bilgiler.turYardimi` | Bilgiler | “türü değiştir”, bilginin sayı mı seçenek mi sayılacağını belirler: Sayıda iki grubun ortalaması, seçenekte her seçeneğin oranı karşılaştırılır. Puan ve yaş gibi miktarlar sayı; okul ya da il kodu gibi adlar seçenek olmalıdır. | “change type” decides whether a variable counts as a number or as categories: for a number the two groups’ means are compared, for categories the share of each category. Amounts such as scores and ages should be numbers; names such as school or province codes should be categories. | — | Taslak |
| `web:bilgiler.anahtarDurumu` | Bilgiler | [açık] dengelenir<br>[kapalı] dengelenmez | [açık] balanced<br>[kapalı] not balanced | — | Taslak |
| `web:bilgiler.esitDagitEtiketi` | Bilgiler | Her seçeneği gruplara orantılı dağıt | Distribute each category proportionally between the groups | — | Taslak |
| `web:bilgiler.esitDagitYardimi` | Bilgiler | İşaretlenirse bu bilginin her seçeneğindeki kişiler iki gruba, grup büyüklükleriyle orantılı dağıtılır (gruplar eşitse eşit sayıda; tam bölünmüyorsa bir kişi fark olabilir). İşaretlenmezse bilgi yine dengelenir, ama oranlar arasında küçük farklar kalabilir. | If ticked, the people in each category of this variable are distributed between the two groups in proportion to the group sizes (equally if the groups are equal; if it does not divide exactly, there may be a difference of one person). If not ticked, the variable is still balanced, but small differences between the shares may remain. | — | Taslak |
| `web:bilgiler.tumuDurumu` | Bilgiler | Açık: {acik} / {toplam} | On: {acik} of {toplam} | `{acik}`, `{toplam}` | Taslak |
| `web:bilgiler.tumunuAcKapa` | Bilgiler | Tüm bilgileri aç ya da kapat | Turn all variables on or off | — | Taslak |
| `web:bilgiler.kullanilamazTuru` | Bilgiler | kullanılamaz | unusable | — | Taslak |
| `web:bilgiler.secenekSayisi` | Bilgiler | {n} seçenek | {n} categories | `{n}` | Taslak · EN tekil–çoğul |
| `web:bilgiler.sayi` | Bilgiler | Sayı | Number | — | Taslak |
| `web:bilgiler.turuDegistir` | Bilgiler | türü değiştir | change type | — | Taslak |
| `web:bilgiler.turuDegistirEtiketi` | Bilgiler | türü değiştir: {baslik} | change type: {baslik} | `{baslik}` | Taslak |
| `web:bilgiler.onayla` | Bilgiler | Onayla | Confirm | — | Taslak |
| `web:bilgiler.onaylaEtiketi` | Bilgiler | Onayla: {baslik} | Confirm: {baslik} | `{baslik}` | Taslak |
| `web:bilgiler.dengelensinEtiketi` | Bilgiler | {baslik} dengelensin | Balance {baslik} | `{baslik}` | Taslak |
| `web:bilgiler.kimlikBenzeriNedeni` | Bilgiler | Bu sütundaki her değer yalnızca bir kişide geçiyor; tabloda gösterilirse kişiler tanınabilir. Bu yüzden kapalı başladı. | Every value in this column occurs for only one person; if shown in the table, people could be identified. That is why it starts off. | — | Taslak |
| `web:bilgiler.apaGosterEtiketi` | Bilgiler | APA tablosunda göster | Show in APA table | — | Taslak |
| `web:bilgiler.cokSecenekBilgisi` | Bilgiler | “{sutun}” {n} farklı seçenek içeriyor. Bu kadar çok seçenek, öteki bilgilerin dengesini zayıflatabilir; az kişili seçenekleri birleştirmeyi düşünün. | “{sutun}” has {n} different categories. So many categories can weaken the balance of the other variables; consider merging small categories. | `{sutun}`, `{n}` | Taslak · **K5** |
| `web:bilgiler.sabitSutunAciklamasi` | Bilgiler | Herkeste aynı değer. | Same value for everyone. | — | Taslak |
| `web:bilgiler.bosSutunAciklamasi` | Bilgiler | Hiç değer yok; dengelemeye katılamaz. | No values; cannot be balanced. | — | Taslak |
| `web:bilgiler.kapaliCeliski` | Bilgiler | “{sutun}” sütununda bazı sayılar ondalık için nokta, bazıları virgül kullanıyor. Bu bilgi dengelenmiyor; APA tablosunda yer alması için ondalık ayırıcıyı seçin. Seçime uymayan sayılar boş sayılır. | In the “{sutun}” column some numbers use a point and others a comma as the decimal separator. This variable is not balanced; choose the decimal separator for it to appear in the APA table. Numbers that do not fit the choice count as empty. | `{sutun}` | Taslak |
| `web:bilgiler.rozetYeni` | Bilgiler | Yeni | New | — | Taslak |
| `web:bilgiler.rozetGozden` | Bilgiler | Gözden geçirin | Review | — | Taslak |
| `web:bilgiler.ondalikSorusu` | Bilgiler | {sutun} sütununda {ornek} yazıyor. Bu {binlik} {binlikEk}, yoksa {ondalik} {ondalikEk}? | The {sutun} column contains {ornek}. Is this {binlik} or {ondalik}? | `{sutun}`, `{ornek}`, `{binlik}`, `{binlikEk}`, `{ondalik}`, `{ondalikEk}` | Taslak |
| `web:bilgiler.ondalikGenel` | Bilgiler | [örnekli] {sutun} sütununda {ornek} yazıyor. Ondalık ayırıcı hangisi?<br>[örneksiz] {sutun} sütunundaki sayılarda ondalık ayırıcı hangisi? | [örnekli] The {sutun} column contains {ornek}. Which is the decimal separator?<br>[örneksiz] Which is the decimal separator for the numbers in the {sutun} column? | `{sutun}`, `{ornek}` | Taslak |
| `web:bilgiler.nokta` | Bilgiler | Nokta | Point | — | Taslak |
| `web:bilgiler.virgul` | Bilgiler | Virgül | Comma | — | Taslak |
| `web:bilgiler.ayiriciGrubu` | Bilgiler | {baslik} ondalık ayırıcı | {baslik} decimal separator | `{baslik}` | Taslak |
| `web:bilgiler.digerOnerisi` | Bilgiler | [hedefli] Az görülen {n} seçenek ({duzeyler}) “{hedef}” adıyla birlikte ele alınacak.<br>[hedefsiz] Az görülen {n} seçenek ({duzeyler}) ayrı tutulacak. | [hedefli] {n} rare categories ({duzeyler}) will be treated together as “{hedef}”.<br>[hedefsiz] {n} rare categories ({duzeyler}) will be kept separate. | `{n}`, `{duzeyler}`, `{hedef}` | Taslak · EN tekil–çoğul |
| `web:bilgiler.ayriTut` | Bilgiler | Ayrı tut | Keep separate | — | Taslak |
| `web:bilgiler.birlestir` | Bilgiler | Birleştir | Merge | — | Taslak |
| `web:bilgiler.sablonUygulandi` | Bilgiler | Önceki ayarlar uygulandı. | Previous settings applied. | — | Taslak |
| `web:bilgiler.sablonYeni` | Bilgiler | Bu dosyada **{yeni} yeni bilgi** var; gözden geçirip onaylayın. | This file has **{yeni} new variables**; review and confirm. | `{yeni}` | Taslak · EN tekil–çoğul |
| `web:bilgiler.sablonGozden` | Bilgiler | **{gozden} bilgiyi** gözden geçirip onaylayın. | Review and confirm **{gozden} variables**. | `{gozden}` | Taslak · EN tekil–çoğul |
| `web:bilgiler.sablonYeniVeGozden` | Bilgiler | Bu dosyada **{yeni} yeni bilgi** var ve **{gozden} bilgi** gözden geçirilmeli; onaylayın. | This file has **{yeni} new variables** and **{gozden} variables** to review; confirm them. | `{yeni}`, `{gozden}` | Taslak · EN tekil–çoğul |
| `web:bilgiler.sablonDosyadaYok` | Bilgiler | ␣{liste} bu dosyada yok, atlandı. | ␣{liste} not in this file, skipped. | `{liste}` | Taslak |
| `web:bilgiler.sablonDuzeyYok` | Bilgiler | ␣{sutun}: {liste} bu dosyada yok. | ␣{sutun}: {liste} not in this file. | `{sutun}`, `{liste}` | Taslak |
| `web:bilgiler.kimlikSorusu` | Bilgiler | Kişileri tanıtan sütun hangisi: “{sablondaki}” {sablondakiEk}, “{yeni}” {yeniEk}? | Which column identifies the participants: “{sablondaki}” or “{yeni}”? | `{sablondaki}`, `{sablondakiEk}`, `{yeni}`, `{yeniEk}` | Taslak |
| `web:bilgiler.kimlikEtiketi` | Bilgiler | Kişileri tanıtan sütun: | Column identifying participants: | — | Taslak |
| `web:bilgiler.kimlikDegistirEtiketi` | Bilgiler | Kişileri tanıtan sütunu değiştir | Change the column identifying participants | — | Taslak |
| `web:bilgiler.degistir` | Bilgiler | değiştir | change | — | Taslak |
| `web:bilgiler.kimlikYok` | Bilgiler | Kişileri tanıtan bir sütun bulunamadı; kişiler Excel satır numarasıyla tanınacak. | No column identifying participants was found; participants will be identified by their Excel row number. | — | Taslak |
| `web:bilgiler.kimlikSecEtiketi` | Bilgiler | Kişileri tanıtan sütunu seç | Choose the column identifying participants | — | Taslak |
| `web:bilgiler.sec` | Bilgiler | seç | choose | — | Taslak |
| `web:bilgiler.kimlikSecimi` | Bilgiler | Kişileri tanıtan sütun | Column identifying participants | — | Taslak |
| `web:bilgiler.kimlikYokSecenegi` | Bilgiler | Yok (Excel satır numarası) | None (Excel row number) | — | Taslak |

### 1.9 `denetim`

Yer: Bilgiler/Gruplar denetimi · model/durum.ts.

| Anahtar | Yer | TR (bugünkü, harfiyen) | EN taslak | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `web:denetim.onceDosya` | Bilgiler, Gruplar | Önce bir dosya seçin. | Choose a file first. | — | Taslak |
| `web:denetim.eslestiriliyor` | Bilgiler, Gruplar | Ayarlar eşleştiriliyor… | Matching the settings… | — | Taslak |
| `web:denetim.belirsizSecim` | Bilgiler, Gruplar | {baslik} sütunu için bir seçim yapın. | Make a choice for the {baslik} column. | `{baslik}` | Taslak |
| `web:denetim.celiskiOkunamiyor` | Bilgiler, Gruplar | {baslik} sütunundaki sayılar okunamıyor; bu bilgiyi kapatın ya da dosyayı düzeltin. | The numbers in the {baslik} column cannot be read; turn this variable off or fix the file. | `{baslik}` | Taslak |
| `web:denetim.gozdenOnayla` | Bilgiler, Gruplar | {n} bilgiyi gözden geçirip onaylayın. | Review and confirm {n} variables. | `{n}` | Taslak · EN tekil–çoğul |
| `web:denetim.yeniOnayla` | Bilgiler, Gruplar | Yeni {n} bilgiyi onaylayın. | Confirm {n} new variables. | `{n}` | Taslak · EN tekil–çoğul |
| `web:denetim.kimlikSecin` | Bilgiler, Gruplar | Kişileri tanıtan sütunu seçin. | Choose the column identifying participants. | — | Taslak |
| `web:denetim.enAzBir` | Bilgiler, Gruplar | En az bir bilgi seçin. | Choose at least one variable. | — | Taslak |
| `web:denetim.adBos` | Bilgiler, Gruplar | Grup adı boş olamaz. | A group name cannot be empty. | — | Taslak |
| `web:denetim.adYasak` | Bilgiler, Gruplar | Grup adı “{ad}” olamaz. | A group name cannot be “{ad}”. | `{ad}` | Taslak |
| `web:denetim.adlarAyni` | Bilgiler, Gruplar | İki grubun adı aynı olamaz. | The two groups cannot have the same name. | — | Taslak |
| `web:denetim.adUzun` | Bilgiler, Gruplar | Grup adı en çok {sinir} karakter olabilir. | A group name can be at most {sinir} characters. | `{sinir}` | Taslak |
| `web:denetim.sayiAz` | Bilgiler, Gruplar | Her grupta en az 2 kişi olmalı. | Each group needs at least 2 people. | — | Taslak |
| `web:denetim.sayiToplam` | Bilgiler, Gruplar | Toplam {kalan} kişiyi geçemez. | The total cannot exceed {kalan} people. | `{kalan}` | Taslak · EN tekil–çoğul |
| `web:denetim.tohumGecersiz` | Bilgiler, Gruplar | Başlangıç sayısı geçersiz. | The seed is invalid. | — | Taslak |

### 1.10 `uyari`

Yer: uyarılar (Bilgiler, Sonuç) · hatalar.ts, model/sonuc.ts.

| Anahtar | Yer | TR (bugünkü, harfiyen) | EN taslak | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `web:uyari.ve` | Bilgiler, Sonuç | ␣ve␣ | ␣and␣ | — | Taslak |
| `web:uyari.tirnak` | Bilgiler, Sonuç | “{s}” | “{s}” | `{s}` | TR = EN |
| `web:uyari.satirKalan` | Bilgiler, Sonuç | {ilk} ve {kalan} satır daha | {ilk} and {kalan} more rows | `{ilk}`, `{kalan}` | Taslak · EN tekil–çoğul |
| `web:uyari.listeKalan` | Bilgiler, Sonuç | {ilk} ve {kalan} tane daha | {ilk} and {kalan} more | `{ilk}`, `{kalan}` | Taslak |
| `web:uyari.kimlikOrnegi` | Bilgiler, Sonuç | “{deger}” (satır {satirlar}) | “{deger}” (rows {satirlar}) | `{deger}`, `{satirlar}` | Taslak |
| `web:uyari.yinelenenKimlik` | Bilgiler, Sonuç | [kalan = 0] “{sutun}” sütununda aynı kimlik birden çok kez geçiyor: {ornekler}. Kimlikleri düzeltip dosyayı yeniden seçin.<br>[kalan > 0] “{sutun}” sütununda aynı kimlik birden çok kez geçiyor: {ornekler} ve {kalan} değer daha. Kimlikleri düzeltip dosyayı yeniden seçin. | [kalan = 0] The same ID appears more than once in the “{sutun}” column: {ornekler}. Fix the IDs and choose the file again.<br>[kalan > 0] The same ID appears more than once in the “{sutun}” column: {ornekler} and {kalan} more values. Fix the IDs and choose the file again. | `{sutun}`, `{ornekler}`, `{kalan}` | Taslak · EN tekil–çoğul |
| `web:uyari.sabitSutun` | Bilgiler, Sonuç | “{sutun}” sütununda herkeste aynı değer var; bu sütun dengelemeye bir şey katmaz. | Everyone has the same value in the “{sutun}” column; this column adds nothing to the balancing. | `{sutun}` | Taslak |
| `web:uyari.bosSutun` | Bilgiler, Sonuç | “{sutun}” sütununda hiç değer yok. | The “{sutun}” column has no values. | `{sutun}` | Taslak |
| `web:uyari.cokDuzeyli` | Bilgiler, Sonuç | “{sutun}” sütununda {n} farklı seçenek var. Bu kadar çok seçenek öteki bilgilerin dengesini zayıflatabilir; az kişili seçenekleri birleştirin ya da bu bilgiyi kapalı bırakın. | The “{sutun}” column has {n} different categories. So many categories can weaken the balance of the other variables; merge small categories or leave this variable off. | `{sutun}`, `{n}` | Taslak · **K5** |
| `web:uyari.nadirDuzey` | Bilgiler, Sonuç | “{sutun}” sütununda çok az kişide görülen seçenekler var: {liste}. Bunları birleştirmeyi düşünün. | The “{sutun}” column has categories that very few people have: {liste}. Consider merging them. | `{sutun}`, `{liste}` | Taslak |
| `web:uyari.birlesikHucre` | Bilgiler, Sonuç | [n = 1] Dosyada bir birleştirilmiş alan var. Birleştirilen alandaki değer, alanın kapsadığı bütün hücrelere yazıldı. Bu doğru değilse birleştirmeyi Excel'de kaldırıp her satıra kendi değerini yazın.<br>[n > 1] Dosyada {n} birleştirilmiş alan var. Birleştirilen alandaki değer, alanın kapsadığı bütün hücrelere yazıldı. Bu doğru değilse birleştirmeyi Excel'de kaldırıp her satıra kendi değerini yazın. | [n = 1] The file has one merged area. The value of a merged area was written into every cell it covers. If this is not right, unmerge the cells in Excel and write each row’s own value.<br>[n > 1] The file has {n} merged areas. The value of a merged area was written into every cell it covers. If this is not right, unmerge the cells in Excel and write each row’s own value. | `{n}` | Taslak · EN tekil–çoğul |
| `web:uyari.hataliHucre` | Bilgiler, Sonuç | “{sutun}” sütununda Excel hata değeri içeren hücreler eksik sayıldı (satır {satirlar}). | Cells with Excel error values in the “{sutun}” column were counted as missing (rows {satirlar}). | `{sutun}`, `{satirlar}` | Taslak |
| `web:uyari.bosSatir` | Bilgiler, Sonuç | {n} boş satır atlandı. | {n} empty rows were skipped. | `{n}` | Taslak · EN tekil–çoğul |
| `web:uyari.yinelenenBaslik` | Bilgiler, Sonuç | “{baslik}” başlığı birden çok sütunda geçiyor; bu sütuna “{yeniAd}” adı verildi. | The header “{baslik}” appears in more than one column; this column was named “{yeniAd}”. | `{baslik}`, `{yeniAd}` | Taslak |
| `web:uyari.hataliBaslik` | Bilgiler, Sonuç | {sutun}. sütunun başlığı okunamadı; “{yeniAd}” adı verildi. | The header of column {sutun} could not be read; it was named “{yeniAd}”. | `{sutun}`, `{yeniAd}` | Taslak |
| `web:uyari.sayiOlmayanSatirlar` | Bilgiler, Sonuç | “{sutun}” sütununda sayı olmayan değerler eksik sayıldı (satır {satirlar}). | Values that are not numbers in the “{sutun}” column were counted as missing (rows {satirlar}). | `{sutun}`, `{satirlar}` | Taslak |
| `web:uyari.sayiOlmayan` | Bilgiler, Sonuç | [tek değer, dışarıda değil] {n} kişide “{sutun}” yerine “{ornek}” yazıyor. Bu kişilerin “{sutun}” bilgisi boş sayılacak.<br>[çok değer, dışarıda] {n} kişide “{sutun}” yerine sayı olmayan bir değer yazıyor (örneğin “{ornek}”). Bu kişilerin “{sutun}” bilgisi boş sayılacak. Bilgisi eksik kişiler gruplara alınmayacağı için bu kişiler de dışarıda kalacak. | [tek değer, dışarıda değil] For {n} people, “{ornek}” is written instead of “{sutun}”. Their “{sutun}” value will be counted as empty.<br>[çok değer, dışarıda] For {n} people, a value that is not a number (for example “{ornek}”) is written instead of “{sutun}”. Their “{sutun}” value will be counted as empty. Because people with missing information are not assigned, these people will be left out too. | `{n}`, `{sutun}`, `{ornek}` | Taslak · EN tekil–çoğul |
| `web:uyari.eksikNedeniyleDisarida` | Bilgiler, Sonuç | [adlarla] {n} kişinin bazı bilgileri eksik olduğu için “{deney}” ya da “{kontrol}” grubuna alınmadı.<br>[adsız] {n} kişinin bazı bilgileri eksik olduğu için gruplara alınmadı. | [adlarla] {n} people with some missing information were not assigned to “{deney}” or “{kontrol}”.<br>[adsız] {n} people with some missing information were not assigned to a group. | `{n}`, `{deney}`, `{kontrol}` | Taslak · EN tekil–çoğul |
| `web:uyari.birlestirme` | Bilgiler, Sonuç | [tek, ortakla] {liste} seçeneğinde az kişi olduğu için “{ortak}” ile birlikte orantılı dağıtıldı.<br>[tek, ortaksız] {liste} seçeneğinde az kişi olduğu için bu seçenek “Az kişili seçenekler” adıyla ayrı olarak orantılı dağıtıldı.<br>[çok, ortaksız] {liste} seçeneklerinde az kişi olduğu için bu seçenekler “Az kişili seçenekler” adıyla birlikte orantılı dağıtıldı. | [tek, ortakla] Because few people have the category {liste}, it was distributed proportionally together with “{ortak}”.<br>[tek, ortaksız] Because few people have the category {liste}, this category was distributed proportionally on its own as “Small categories”.<br>[çok, ortaksız] Because few people have the categories {liste}, these categories were distributed proportionally together as “Small categories”. | `{liste}`, `{ortak}` | Taslak |
| `web:uyari.birlestirmeCoktu` | Bilgiler, Sonuç | Seçeneklerde gruplara bölünecek kadar kişi olmadığı için bu bilgi orantılı dağıtılamadı. | This variable could not be distributed proportionally because its categories do not have enough people to split between the groups. | — | Taslak |
| `web:uyari.tabakalamaKapali` | Bilgiler, Sonuç | [n = 0] Orantılı dağıtım yapılamadı: bazı seçenekler çok az kişide olduğu için gruplar bu bilgiye göre bölünemedi. Bu bilgi yine de diğerleriyle birlikte dengelendi. Orantılı dağıtım gerekiyorsa az kişili seçenekleri birleştirmeyi ya da “orantılı dağıt” kutusunu daha az bilgide işaretlemeyi deneyin.<br>[n = 1] {liste} bilgisine göre orantılı dağıtım yapılamadı: bazı seçenekler çok az kişide olduğu için gruplar bu bilgiye göre bölünemedi. Bu bilgi yine de diğerleriyle birlikte dengelendi. Orantılı dağıtım gerekiyorsa az kişili seçenekleri birleştirmeyi ya da “orantılı dağıt” kutusunu daha az bilgide işaretlemeyi deneyin.<br>[n > 1] {liste} bilgilerine göre orantılı dağıtım yapılamadı: bazı seçenekler çok az kişide olduğu için gruplar bu bilgilere göre bölünemedi. Bu bilgiler yine de diğerleriyle birlikte dengelendi. Orantılı dağıtım gerekiyorsa az kişili seçenekleri birleştirmeyi ya da “orantılı dağıt” kutusunu daha az bilgide işaretlemeyi deneyin. | [n = 0] Proportional distribution was not possible: some categories have so few people that the groups could not be split by this variable. This variable was still balanced together with the others. If you need proportional distribution, try merging small categories or ticking the “distribute proportionally” box for fewer variables.<br>[n = 1] Proportional distribution by {liste} was not possible: some categories have so few people that the groups could not be split by this variable. This variable was still balanced together with the others. If you need proportional distribution, try merging small categories or ticking the “distribute proportionally” box for fewer variables.<br>[n > 1] Proportional distribution by {liste} was not possible: some categories have so few people that the groups could not be split by these variables. These variables were still balanced together with the others. If you need proportional distribution, try merging small categories or ticking the “distribute proportionally” box for fewer variables. | `{liste}` | Taslak |
| `web:uyari.olcutYok` | Bilgiler, Sonuç | [orantili] Dengelenecek ek bir bilgi kalmadı. Gruplar seçtiğiniz bilgilere göre orantılı dağıtıldı; geri kalanı rastgele belirlendi. Seçtiğiniz bilgiler ya herkeste aynı ya da orantılı dağıtılan bilgilerle zaten belirleniyor. Başka bilgilerin de dengelenmesini istiyorsanız Bilgiler adımından ekleyin.<br>[rastgele] Dengelenecek bir bilgi kalmadığı için gruplar yalnızca rastgele oluşturuldu. Seçtiğiniz bilgiler ya herkeste aynı ya da orantılı dağıtılan bilgilerle zaten belirleniyor. Başka bilgilerin de dengelenmesini istiyorsanız Bilgiler adımından ekleyin.<br>[baglamsiz] Dengelenecek ek bir bilgi kalmadığı için gruplar ek bir denge araması yapılmadan oluşturuldu. Seçtiğiniz bilgiler ya herkeste aynı ya da orantılı dağıtılan bilgilerle zaten belirleniyor. Başka bilgilerin de dengelenmesini istiyorsanız Bilgiler adımından ekleyin. | [orantili] No further variable was left to balance. The groups were distributed proportionally by the variables you chose; the rest was decided at random. The variables you chose are either the same for everyone or already determined by the proportionally distributed variables. If you want other variables balanced too, add them on the Variables step.<br>[rastgele] No variable was left to balance, so the groups were formed at random only. The variables you chose are either the same for everyone or already determined by the proportionally distributed variables. If you want other variables balanced too, add them on the Variables step.<br>[baglamsiz] No further variable was left to balance, so the groups were formed without a further balance search. The variables you chose are either the same for everyone or already determined by the proportionally distributed variables. If you want other variables balanced too, add them on the Variables step. | — | Taslak |
| `web:uyari.rankDusuk` | Bilgiler, Sonuç | Seçtiğiniz bilgilerden bazıları birbirini tekrarlıyor: biri bilinince diğeri de biliniyor. Bunlar dengelemeye bir kez katıldı; bu sonucu etkilemez. İsterseniz tekrarlayan bilgilerden birini kapatabilirsiniz. | Some of the variables you chose repeat each other: knowing one tells you the other. They were used once in the balancing; this does not affect the result. If you like, you can turn one of the repeating variables off. | — | Taslak |
| `web:uyari.sonluOlmayanIstatistik` | Bilgiler, Sonuç | “{degisken}” için bir istatistik hesaplanamadı ve “—” gösterildi. | A statistic for “{degisken}” could not be computed and “—” was shown. | `{degisken}` | Taslak |
| `web:uyari.kullanilmayanSutunUyarilari` | Bilgiler, Sonuç | Kullanılmayan {sutunSayisi} sütunda {uyariSayisi} okuma uyarısı var. | {sutunSayisi} unused columns have {uyariSayisi} reading warnings. | `{sutunSayisi}`, `{uyariSayisi}` | Taslak · EN tekil–çoğul |
| `web:uyari.kapaliSutunAtlandi` | Bilgiler, Sonuç | “{sutun}” sütununun ondalık ayırıcısı belirlenemediği için bu sütun APA tablosuna alınmadı. Bilgiler adımında ayırıcıyı seçerseniz tabloya girer. | The “{sutun}” column was not included in the APA table because its decimal separator could not be determined. If you choose the separator on the Variables step, it will be included. | `{sutun}` | Taslak |

### 1.11 `sonuc`

Yer: Sonuç · ekranlar/Sonuc.tsx, model/sonuc.ts.

| Anahtar | Yer | TR (bugünkü, harfiyen) | EN taslak | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `web:sonuc.pNotu` | Sonuç | p-değerleri yalnızca betimleyicidir: bu yöntem dengeli atamaları seçtiği için büyük çıkma eğilimindedir ve tabakalamayı hesaba katmaz. Dengeyi SMD'ye bakarak değerlendirin. | p-values are descriptive only: this method selects balanced assignments, so they tend to be large, and it does not account for stratification. Judge the balance by the SMD. | — | Taslak |
| `web:sonuc.testAdlari.WelchT` | Sonuç | Welch t | Welch t | — | TR = EN |
| `web:sonuc.testAdlari.KiKare` | Sonuç | Ki-kare | Chi-square | — | Taslak |
| `web:sonuc.testAdlari.FisherKesin` | Sonuç | Fisher kesin | Fisher exact | — | Taslak |
| `web:sonuc.testAdlari.Permutasyon` | Sonuç | Permütasyon | Permutation | — | Taslak |
| `web:sonuc.kucukFark` | Sonuç | ▲ Küçük fark | ▲ Small difference | — | Taslak |
| `web:sonuc.dengeli` | Sonuç | ● Dengeli | ● Balanced | — | Taslak |
| `web:sonuc.herkesteAyni` | Sonuç | — Herkeste aynı | — Same for everyone | — | Taslak |
| `web:sonuc.orantiliDagitildi` | Sonuç | ␣· orantılı dağıtıldı | ␣· distributed proportionally | — | Taslak |
| `web:sonuc.orantiliDagitilamadi` | Sonuç | · orantılı dağıtılamadı | · could not be distributed proportionally | — | Taslak |
| `web:sonuc.tabloBilgi` | Sonuç | Bilgi | Variable | — | Taslak |
| `web:sonuc.tabloSecenek` | Sonuç | Seçenek | Category | — | Taslak |
| `web:sonuc.tabloEksik` | Sonuç | eksik | missing | — | Taslak |
| `web:sonuc.grupSayilari` | Sonuç | {deneyAdi} {nT} kişi · {kontrolAdi} {nC} kişi | {deneyAdi} {nT} people · {kontrolAdi} {nC} people | `{deneyAdi}`, `{nT}`, `{kontrolAdi}`, `{nC}` | Taslak · EN tekil–çoğul |
| `web:sonuc.disarida` | Sonuç | ␣· gruba alınmayan {n} | ␣· not assigned {n} | `{n}` | Taslak |
| `web:sonuc.excelIndir` | Sonuç | Excel'i indir | Download Excel | — | Taslak |
| `web:sonuc.indirildi` | Sonuç | İndirildi. | Downloaded. | — | Taslak |
| `web:sonuc.sablonKaydet` | Sonuç | Bu ayarları sonraki çalışma için kaydet | Save these settings for the next study | — | Taslak |
| `web:sonuc.ayrintiliRapor` | Sonuç | Ayrıntılı denge raporu | Detailed balance report | — | Taslak |
| `web:sonuc.tablo` | Sonuç | Tablo | Table | — | Taslak |
| `web:sonuc.teknikOzet` | Sonuç | Teknik özet | Technical summary | — | Taslak |
| `web:sonuc.teknikOzetBas` | Sonuç | M = {m} · eşik a = {a} · r = {r} · p | M = {m} · threshold a = {a} · r = {r} · p | `{m}`, `{a}`, `{r}` | Taslak |
| `web:sonuc.teknikOzetSon` | Sonuç | ␣= {pA} (nominal) · {cekim} çekim · başlangıç sayısı␣ | ␣= {pA} (nominal) · {cekim} draws · seed␣ | `{pA}`, `{cekim}` | Taslak · EN tekil–çoğul |
| `web:sonuc.uyarilar` | Sonuç | Uyarılar | Warnings | — | Taslak |
| `web:sonuc.ayarlaraDon` | Sonuç | Ayarlara dön | Back to settings | — | Taslak |
| `web:sonuc.yeniDosya` | Sonuç | Yeni dosyayla başla | Start with a new file | — | Taslak |
| `web:sonuc.oneri` | Sonuç | Bu küçük fark çoğu çalışma için sorun değildir. Bu bilgi sizin için çok önemliyse, sonraki çalışmada “Her seçeneği gruplara orantılı dağıt” seçeneğini kullanın. | This small difference is not a problem for most studies. If this variable is very important to you, use “Distribute each category proportionally between the groups” in your next study. | — | Taslak |
| `web:sonuc.farkSayisal` | Sonuç | {grup} grubunda biraz daha yüksek. | Slightly higher in {grup}. | `{grup}` | Taslak |
| `web:sonuc.farkDuzey` | Sonuç | “{secenek}” seçeneği {grup} grubunda biraz daha fazla ({a} / {b}). | The category “{secenek}” is slightly more common in {grup} ({a} / {b}). | `{secenek}`, `{grup}`, `{a}`, `{b}` | Taslak |
| `web:sonuc.farkGosterge` | Sonuç | “{bilgi}” bilgisi boş olan kişiler {grup} grubunda biraz daha fazla ({a} / {b}). | People with an empty “{bilgi}” value are slightly more common in {grup} ({a} / {b}). | `{bilgi}`, `{grup}`, `{a}`, `{b}` | Taslak |
| `web:sonuc.olusturuldu` | Sonuç | ● Gruplar oluşturuldu | ● Groups created | — | Taslak |
| `web:sonuc.orantiliEkAramaYok` | Sonuç | Seçilen bilgiler orantılı dağıtıldı; ek denge araması yapılmadı. | The chosen variables were distributed proportionally; no further balance search was made. | — | Taslak |
| `web:sonuc.rastgele` | Sonuç | Gruplar rastgele oluşturuldu; dengelenecek bilgi bulunmadı. | The groups were formed at random; there was no variable to balance. | — | Taslak |
| `web:sonuc.gruplarDengeli` | Sonuç | ● Gruplar dengeli | ● Groups are balanced | — | Taslak |
| `web:sonuc.birFark` | Sonuç | ▲ Bir bilgide küçük fark var | ▲ Small difference on one variable | — | Taslak |
| `web:sonuc.cokFark` | Sonuç | ▲ {k} bilgide küçük fark var | ▲ Small difference on {k} variables | `{k}` | Taslak |
| `web:sonuc.eksikDokumu` | Sonuç | Eksik bilgi yüzünden {kisi} kişi (listenin {yuzde}) gruplara alınmadı: {liste}. | Because of missing information, {kisi} people ({yuzde} of the list) were not assigned: {liste}. | `{kisi}`, `{yuzde}`, `{liste}` | Taslak · EN tekil–çoğul |
| `web:sonuc.eksikDokumuKalan` | Sonuç | ve {n} bilgi daha | and {n} more variables | `{n}` | Taslak · EN tekil–çoğul |
| `web:sonuc.eksikDokumuCakisma` | Sonuç | Bir kişi birden fazla bilgide eksik olabilir. | One person may be missing more than one variable. | — | Taslak |
| `web:sonuc.yuzde` | Sonuç | [y = 35] %35'i<br>[y = 50] %50'si | [y = 35] 35%<br>[y = 50] 50% | — | Taslak |
| `web:sonuc.yuzdeBirdenAz` | Sonuç | %1'inden azı | less than 1% | — | Taslak |
| `web:sonuc.yuzdeDoksanDokuzdanFazla` | Sonuç | %99'undan fazlası | more than 99% | — | Taslak |
| `web:sonuc.alfaEtiketi` | Sonuç | Anlamlılık düzeyi (α) | Significance level (α) | — | Taslak |
| `web:sonuc.alfa` | Sonuç | [alfa = 0.01] 0,01 | [alfa = 0.01] 0.01 | — | Taslak |
| `web:sonuc.alfaIndirmeNotu` | Sonuç | [alfa = 0.01] APA sayfaları α = 0,01 ile yazılır. | [alfa = 0.01] The APA sheets are written with α = 0.01. | — | Taslak |
| `web:sonuc.tekrarUyarisi` | Sonuç | Bu dosya için bu oturumda daha önce de gruplar oluşturdunuz. Her çalışma için tek bir sonuç kullanın; beğenileni seçmek sonuçları yanıltabilir. | You have already created groups for this file in this session. Use a single result per study; picking the one you like can make the results misleading. | — | Taslak |
| `web:sonuc.yeniDosyaSorusu` | Sonuç | Excel'i indirmediniz. Yine de yeni dosyaya geçilsin mi? | You have not downloaded the Excel file. Switch to a new file anyway? | — | Taslak |
| `web:sonuc.yeniDosyaSorusuAlfa` | Sonuç | [alfa = 0.01] α = 0,01 ile yazılan Excel'i indirmediniz. Yine de yeni dosyaya geçilsin mi? | [alfa = 0.01] You have not downloaded the Excel file written with α = 0.01. Switch to a new file anyway? | — | Taslak |

### 1.12 `yeniDosyaOnayi`

Yer: Sonuç, yeni dosya onayı · ui/YeniDosyaOnayi.tsx.

| Anahtar | Yer | TR (bugünkü, harfiyen) | EN taslak | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `web:yeniDosyaOnayi.gec` | Sonuç | Yeni dosyaya geç | Switch to a new file | — | Taslak |

### 1.13 `grafik`

Yer: Sonuç, denge grafiği · model/sonuc.ts.

| Anahtar | Yer | TR (bugünkü, harfiyen) | EN taslak | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `web:grafik.hepsiYakin` | Sonuç | Bütün bilgilerde iki grup birbirine çok yakın. | The two groups are very close on all variables. | — | Taslak |
| `web:grafik.disinda` | Sonuç | {ogeler} dışında bütün bilgilerde iki grup birbirine çok yakın. | The two groups are very close on all variables except {ogeler}. | `{ogeler}` | Taslak |
| `web:grafik.cokFark` | Sonuç | {k} bilgide gruplar arasında küçük fark var; ayrıntı aşağıda. | There is a small difference between the groups on {k} variables; details below. | `{k}` | Taslak · EN tekil–çoğul |
| `web:grafik.karsilastirmaYok` | Sonuç | Dengelenecek bilgi olmadığı için grafikte karşılaştırma yok. | There is nothing to compare in the chart because there is no variable to balance. | — | Taslak |
| `web:grafik.secenekSayisi` | Sonuç | {n} seçenek | {n} categories | `{n}` | Taslak · EN tekil–çoğul |
| `web:grafik.eksik` | Sonuç | eksik | missing | — | Taslak |
| `web:grafik.yonerge` | Sonuç | Nokta ortadaki çizgiye ne kadar yakınsa iki grup o bilgide o kadar benzer. Gölgeli alan: ihmal edilebilir fark. | The closer a dot is to the middle line, the more similar the two groups are on that variable. Shaded area: negligible difference. | — | Taslak |
| `web:grafik.serit` | Sonuç | ihmal edilebilir fark (±0,1) | negligible difference (±0.1) | — | Taslak |
| `web:grafik.eksenAdi` | Sonuç | Standartlaştırılmış ortalama farkı | Standardized mean difference | — | Taslak |
| `web:grafik.yon` | Sonuç | {grup} grubunda daha fazla | Higher in {grup} | `{grup}` | Taslak |
| `web:grafik.fark` | Sonuç | Fark | Difference | — | Taslak |
| `web:grafik.tabloBaglantisi` | Sonuç | Aynı bilgiler aşağıdaki tabloda | The same information in the table below | — | Taslak |
| `web:grafik.grafikAdi` | Sonuç | Denge grafiği | Balance chart | — | Taslak |
| `web:grafik.orantiliBilgiler` | Sonuç | Orantılı dağıtılan bilgiler | Proportionally distributed variables | — | Taslak |
| `web:grafik.ozetDegerleri` | Sonuç | ({deneyAdi} {deney} · {kontrolAdi} {kontrol}) | ({deneyAdi} {deney} · {kontrolAdi} {kontrol}) | `{deneyAdi}`, `{deney}`, `{kontrolAdi}`, `{kontrol}` | TR = EN |
| `web:grafik.ozetGostergeEtiketi` | Sonuç | “{bilgi}” bilgisi boş olanlar | People with an empty “{bilgi}” value | `{bilgi}` | Taslak |
| `web:grafik.ozetYakin` | Sonuç | Grafikteki diğer {n} satırda iki grup birbirine çok yakın. | On the other {n} rows of the chart the two groups are very close. | `{n}` | Taslak · EN tekil–çoğul |
| `web:grafik.ozetKalan` | Sonuç | ve {n} satır daha (ayrıntılı grafikte) | and {n} more rows (in the detailed chart) | `{n}` | Taslak · EN tekil–çoğul |
| `web:grafik.ozetOrantili` | Sonuç | Orantılı dağıtılan bilgilerde, kişiler tam bölünemediği için kaçınılmaz küçük farklar kaldı; ayrıntılı grafikte görebilirsiniz. | Small unavoidable differences remain in the proportionally distributed variables because people could not be split exactly; you can see them in the detailed chart. | — | Taslak |
| `web:grafik.ayrintiliGrafik` | Sonuç | Ayrıntılı grafik | Detailed chart | — | Taslak |
| `web:grafik.isaretAciklamasi` | Sonuç | ▲ küçük fark (\|fark\| ≥ 0,1) | ▲ small difference (\|difference\| ≥ 0.1) | — | Taslak |
| `web:grafik.okunan` | Sonuç | [fark var] {ad}: küçük fark; fark {fark}; {yon}{degerler}.<br>[fark yok] {ad}: fark hesaplanamadı. | [fark var] {ad}: small difference; difference {fark}; {yon}{degerler}.<br>[fark yok] {ad}: difference could not be computed. | `{ad}`, `{fark}`, `{yon}`, `{degerler}` | Taslak |
| `web:grafik.okunanDegerler` | Sonuç | ␣({deneyAdi} {deney}, {kontrolAdi} {kontrol}) | ␣({deneyAdi} {deney}, {kontrolAdi} {kontrol}) | `{deneyAdi}`, `{deney}`, `{kontrolAdi}`, `{kontrol}` | TR = EN |
| `web:grafik.okunanAyni` | Sonuç | iki grupta aynı | the same in both groups | — | Taslak |
| `web:grafik.degerYok` | Sonuç | değer yok | no value | — | Taslak |

### 1.14 `apaTablosu`

Yer: Sonuç, APA tablosu · ui/ApaTablosu.tsx.

| Anahtar | Yer | TR (bugünkü, harfiyen) | EN taslak | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `web:apaTablosu.dilGrubu` | Sonuç | Tablo dili ve ondalık ayırıcı | Table language and decimal separator | — | Taslak |
| `web:apaTablosu.trVirgul` | Sonuç | Türkçe, virgül | Turkish, comma | — | Taslak |
| `web:apaTablosu.trNokta` | Sonuç | Türkçe, nokta | Turkish, point | — | Taslak |
| `web:apaTablosu.en` | Sonuç | English | English | — | TR = EN |
| `web:apaTablosu.kopyala` | Sonuç | Tabloyu kopyala | Copy table | — | Taslak |
| `web:apaTablosu.kopyalandi` | Sonuç | Tablo kopyalandı. | Table copied. | — | Taslak |
| `web:apaTablosu.secildi` | Sonuç | Tablo seçildi; {kisayol} ile kopyalayın. | Table selected; copy it with {kisayol}. | `{kisayol}` | Taslak |

### 1.15 `deger`

Yer: seçenek ve tabaka adları (Bilgiler, Sonuç) · model/duzey.ts.

| Anahtar | Yer | TR (bugünkü, harfiyen) | EN taslak | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `web:deger.diger` | Bilgiler, Sonuç | Diğer | Other | — | Taslak · **donmuş ad** (K7) |
| `web:deger.eksik` | Bilgiler, Sonuç | Eksik | Missing | — | Taslak · **donmuş ad** (K7) |
| `web:deger.dogru` | Bilgiler, Sonuç | DOĞRU | TRUE | — | Taslak · **donmuş ad** (K7) |
| `web:deger.yanlis` | Bilgiler, Sonuç | YANLIŞ | FALSE | — | Taslak · **donmuş ad** (K7) |
| `web:deger.azKisili` | Bilgiler, Sonuç | Az kişili seçenekler | Small categories | — | Taslak |
| `web:deger.azKisiliArti` | Bilgiler, Sonuç | Az kişili seçenekler + {etiket} | Small categories + {etiket} | `{etiket}` | Taslak |
| `web:deger.tumKatilimcilar` | Bilgiler, Sonuç | Tüm katılımcılar | All participants | — | Taslak |
| `web:deger.atanmadi` | Bilgiler, Sonuç | Atanmadı | Not assigned | — | Taslak |

### 1.16 `lisansCercevesi`

Yer: Lisanslar penceresi ve lisans .txt · web/lisanslar/bildirim.ts.

| Anahtar | Yer | TR (bugünkü, harfiyen) | EN taslak | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `web:lisansCercevesi.gomuluEtiket` | Lisanslar, .txt | {kimlik} [{paket} {surum} içinde; {lisans}] | {kimlik} [in {paket} {surum}; {lisans}] | `{kimlik}`, `{paket}`, `{surum}`, `{lisans}` | Taslak |
| `web:lisansCercevesi.telifMetinde` | Lisanslar, .txt | (Telif satırları aşağıdaki lisans metninin içinde.) | (The copyright lines are in the licence text below.) | — | Taslak · **K10** |
| `web:lisansCercevesi.telifYok` | Lisanslar, .txt | (Lisans dosyasında telif satırı yok.) | (The licence file has no copyright line.) | — | Taslak · **K10** |
| `web:lisansCercevesi.bolum` | Lisanslar, .txt | {sira}. {lisans} ({bilesen} bileşen) | {sira}. {lisans} ({bilesen} components) | `{sira}`, `{lisans}`, `{bilesen}` | Taslak · EN tekil–çoğul |
| `web:lisansCercevesi.lisansMetni` | Lisanslar, .txt | Lisans metni: | Licence text: | — | Taslak · **K10** |
| `web:lisansCercevesi.giris` | Lisanslar, .txt | Equiset {surum}: üçüncü taraf lisansları<br><br>equiset-v{surum}.html dosyasına kodu ya da çıktısı giren {bilesen} bileşenin telif<br>bildirimleri ve lisans metinleri. Aynı lisans metni bir kez yazılır; üstünde onu<br>kullanan bileşenler, her birinin kendi telif satırlarıyla listelenir. Köşeli<br>ayraçta bileşenin kaynağı ve beyan ettiği lisans vardır; seçenekli lisanslarda<br>bölüm başlığındaki seçilmiştir. wasm-bindgen'in ürettiği JavaScript,<br>wasm-bindgen'in bildirimi kapsamındadır. | Equiset {surum}: third-party licences<br><br>Copyright notices and licence texts of the {bilesen} components whose code or<br>output is part of equiset-v{surum}.html. Each licence text is written once; above it<br>the components that use it are listed, each with its own copyright lines. The<br>square brackets give the component's source and declared licence; for licences<br>with a choice, the one in the section heading was chosen. The JavaScript<br>generated by wasm-bindgen is covered by wasm-bindgen's notice. | `{surum}`, `{bilesen}` | Taslak · **K10** |
| `web:lisansCercevesi.rustStd` | Lisanslar, .txt | Rust standart kitaplığı | Rust standard library | — | Taslak |
| `web:lisansCercevesi.rustStdBolum` | Lisanslar, .txt | Rust standart kitaplığı, {yol} | Rust standard library, {yol} | `{yol}` | Taslak |
| `web:lisansCercevesi.yolsuzBolum` | Lisanslar, .txt | belgede yolu yazılmamış bölüm | section without a path in the document | — | Taslak |

## 2. Hata ve yönlendirme

`ESIK_ULASILAMAZ`'ın dört anahtarı bölüm 5'te.

### 2.1 `hataKutusu`

Yer: hata kutusu · ui/HataKutusu.tsx.

| Anahtar | Yer | TR (bugünkü, harfiyen) | EN taslak | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `web:hataKutusu.ayrinti` | hata kutusu | Ayrıntı | Details | — | Taslak |
| `web:hataKutusu.hataKodu` | hata kutusu | Hata kodu: {kod} | Error code: {kod} | `{kod}` | Taslak |

### 2.2 `hata.metinler` (genel iletiler)

Yer: hata kutusu · hatalar.ts.

| Anahtar | Yer | TR (bugünkü, harfiyen) | EN taslak | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `web:hata.metinler.OKUNAMADI` | hata kutusu | Dosya okunamadı. Dosyanın açılabilen bir Excel dosyası olduğunu denetleyip yeniden seçin. | The file could not be read. Check that it is an Excel file that opens, then choose it again. | — | Taslak |
| `web:hata.metinler.BOS_DOSYA` | hata kutusu | Dosya boş. İçinde veri olan bir dosya seçin. | The file is empty. Choose a file that contains data. | — | Taslak |
| `web:hata.metinler.YAZILAMADI` | hata kutusu | Sonuç dosyası oluşturulamadı. Yeniden deneyin; sorun sürerse sayfayı yenileyin. | The result file could not be created. Try again; if the problem persists, reload the page. | — | Taslak |
| `web:hata.metinler.SAYFA_YOK` | hata kutusu | Seçilen sayfa dosyada bulunamadı. Dosyayı yeniden seçip sayfayı listeden seçin. | The selected sheet was not found in the file. Choose the file again and pick the sheet from the list. | — | Taslak |
| `web:hata.metinler.BASLIK_SATIRI_GECERSIZ` | hata kutusu | Başlık satırı olarak seçilen satır sayfadaki verinin dışında kalıyor. Başlıkların bulunduğu satırı seçin. | The row chosen as the header row lies outside the data on the sheet. Choose the row that contains the headers. | — | Taslak |
| `web:hata.metinler.SUTUN_YAPILANDIRMASI_UYUMSUZ` | hata kutusu | Dosyadaki sütunlar ayarlarla uyuşmuyor; dosya ayarlar yapıldıktan sonra değişmiş olabilir. Dosyayı yeniden seçip ayarları denetleyin. | The columns in the file do not match the settings; the file may have changed after the settings were made. Choose the file again and check the settings. | — | Taslak |
| `web:hata.metinler.BIRDEN_FAZLA_KIMLIK` | hata kutusu | Birden fazla sütun kimlik olarak seçilmiş. Yalnızca bir sütunu kimlik olarak bırakın. | More than one column is set as the ID. Keep only one column as the ID. | — | Taslak |
| `web:hata.metinler.GRUP_BUYUKLUGU_ASIMI` | hata kutusu | İki grubun toplamı gruplara alınabilecek kişi sayısını aşıyor. Grup büyüklüklerini azaltın. | The two groups together are larger than the number of people who can be assigned. Make the groups smaller. | — | Taslak |
| `web:hata.metinler.GRUP_COK_KUCUK` | hata kutusu | Her grupta en az 2 kişi olmalı. Grup büyüklüklerini artırın. | Each group needs at least 2 people. Make the groups larger. | — | Taslak |
| `web:hata.metinler.AZAMI_CEKIM_ASILDI` | hata kutusu | Yeterince dengeli gruplar bulunamadı. Denge hassasiyetini “0,05” yapın ya da dengelenecek bilgi sayısını azaltın. | No sufficiently balanced groups were found. Set the balance precision to “0.05” or balance fewer variables. | — | Taslak · **K10** |
| `web:hata.metinler.KABUL_YOK` | hata kutusu | Yeterince dengeli gruplar bulunamadı. Denge hassasiyetini “0,05” yapıp yeniden deneyin. | No sufficiently balanced groups were found. Set the balance precision to “0.05” and try again. | — | Taslak · **K10** |
| `web:hata.metinler.GECERSIZ_YAPILANDIRMA` | hata kutusu | Ayarlardan biri geçersiz. Başlangıç sayısını ve diğer ayarları denetleyin. | One of the settings is invalid. Check the seed and the other settings. | — | Taslak |
| `web:hata.metinler.ONDALIK_AYIRICI_CELISKI` | hata kutusu | Bir sütunda bazı sayılar ondalık için nokta, bazıları virgül kullanıyor; bu bilgiyi kapatın ya da dosyayı düzeltin. | In one column some numbers use a point and others a comma as the decimal separator; turn this variable off or fix the file. | — | Taslak |
| `web:hata.metinler.ONDALIK_AYIRICI_BELIRSIZ` | hata kutusu | Bir sütundaki sayılarda ondalık ayırıcının nokta mı virgül mü olduğu anlaşılamadı. Sütunun ayarından birini seçin. | For the numbers in one column it is unclear whether the decimal separator is a point or a comma. Choose one in the column’s setting. | — | Taslak |
| `web:hata.metinler.DEGISKEN_SAYISI_COK_FAZLA` | hata kutusu | Dengelenecek bilgi sayısı çok fazla. Bazı bilgileri kapatın ya da çok seçenekli sütunlarda az kişili seçenekleri birleştirin. | There are too many variables to balance. Turn some variables off or merge small categories in columns with many categories. | — | Taslak |
| `web:hata.metinler.MATRIS_COK_BUYUK` | hata kutusu | Veri bu araç için çok büyük. Kişi sayısını ya da dengelenecek bilgi sayısını azaltın. | The data is too large for this tool. Reduce the number of people or of variables to balance. | — | Taslak |
| `web:hata.metinler.HUCRE_COK_UZUN` | hata kutusu | Bir hücre Excel'in hücre sınırını (32.767 karakter) aşıyor. Hücreyi kısaltıp dosyayı yeniden seçin. | A cell exceeds Excel’s cell limit (32,767 characters). Shorten the cell and choose the file again. | — | Taslak |
| `web:hata.metinler.BICIM_SURUMU_YENI` | hata kutusu | Bu sonuç dosyası Equiset'in daha yeni bir sürümüyle oluşturulmuş. Equiset'in güncel sürümünü kullanın. | This result file was created with a newer version of Equiset. Use the current version of Equiset. | — | Taslak |
| `web:hata.metinler.PARAMETRELER_OKUNAMADI` | hata kutusu | Bu Excel dosyasında Equiset ayarları bulunamadı. | No Equiset settings were found in this Excel file. | — | Taslak |
| `web:hata.metinler.PARAMETRELER_BIRDEN_COK` | hata kutusu | Bu dosyada Equiset ayarları birden çok sayfada var. Birini silip dosyayı yeniden seçin. | This file has Equiset settings on more than one sheet. Delete one of them and choose the file again. | — | Taslak · **K3** |
| `web:hata.metinler.SABLON_SURUMU_YENI` | hata kutusu | Bu ayar dosyası Equiset'in daha yeni bir sürümüyle oluşturulmuş. Equiset'in güncel sürümünü kullanın. | This settings file was created with a newer version of Equiset. Use the current version of Equiset. | — | Taslak |
| `web:hata.metinler.SABLON_OKUNAMADI` | hata kutusu | Bu dosya bir Equiset ayar dosyası ya da sonuç dosyası olarak okunamadı. | This file could not be read as an Equiset settings file or result file. | — | Taslak |
| `web:hata.metinler.IC_HATA` | hata kutusu | Beklenmeyen bir iç hata oluştu. Sayfayı yenileyip yeniden deneyin; sorun sürerse alttaki kodla bildirin. | An unexpected internal error occurred. Reload the page and try again; if the problem persists, report it with the code below. | — | Taslak |
| `web:hata.metinler.GECERSIZ_DURUM` | hata kutusu | Gruplar oluşturulurken bir sorun çıktı. Gruplar oluşturmayı yeniden başlatın. | Something went wrong while creating the groups. Start creating the groups again. | — | Taslak |
| `web:hata.metinler.WORKER_ACILAMADI` | hata kutusu | Hesap motoru başlatılamadı. Sayfayı yenileyin; sorun sürerse tarayıcınızı güncelleyin. | The calculation engine could not be started. Reload the page; if the problem persists, update your browser. | — | Taslak |
| `web:hata.metinler.WORKER_HATASI` | hata kutusu | Hesap motoru beklenmedik biçimde durdu. Sayfayı yenileyip yeniden deneyin. | The calculation engine stopped unexpectedly. Reload the page and try again. | — | Taslak |
| `web:hata.metinler.BASLATMA_ZAMAN_ASIMI` | hata kutusu | Hesap motoru zamanında başlamadı. Sayfayı yenileyin. | The calculation engine did not start in time. Reload the page. | — | Taslak |
| `web:hata.metinler.ISTEMCI_KAPALI` | hata kutusu | Hesap motoru kapalı. Sayfayı yenileyin. | The calculation engine is closed. Reload the page. | — | Taslak |
| `web:hata.metinler.ILETI_GONDERILEMEDI` | hata kutusu | Dosya hesap motoruna gönderilemedi. Dosyayı yeniden seçin. | The file could not be sent to the calculation engine. Choose the file again. | — | Taslak |
| `web:hata.metinler.IS_SURUYOR` | hata kutusu | Gruplar zaten oluşturuluyor. Bitmesini bekleyin ya da iptal edin. | Groups are already being created. Wait for it to finish or cancel it. | — | Taslak |
| `web:hata.metinler.IPTAL_EDILDI` | hata kutusu | İptal edildi. Ayarları değiştirip yeniden deneyebilirsiniz. | Cancelled. You can change the settings and try again. | — | Taslak |
| `web:hata.metinler.OKUMA_IPTAL_EDILDI` | hata kutusu | İptal edildi. | Cancelled. | — | Taslak |
| `web:hata.metinler.ANALIZ_YOK` | hata kutusu | Dosyanın bilgileri hesap motorunda bulunamadı. Dosyayı yeniden seçin. | The file’s information was not found in the calculation engine. Choose the file again. | — | Taslak |
| `web:hata.metinler.WASM_BASLATILAMADI` | hata kutusu | Hesaplama modülü bu tarayıcıda başlatılamadı. Tarayıcınızı güncelleyip sayfayı yeniden açın. | The calculation module could not be started in this browser. Update your browser and open the page again. | — | Taslak |
| `web:hata.metinler.BILINMEYEN` | hata kutusu | Beklenmeyen bir hata oluştu. Sayfayı yenileyip yeniden deneyin. | An unexpected error occurred. Reload the page and try again. | — | Taslak |

### 2.3 `hata` (adlı ve sayılı iletiler)

Yer: hata kutusu · hatalar.ts.

| Anahtar | Yer | TR (bugünkü, harfiyen) | EN taslak | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `web:hata.hucreSatirSutun` | hata kutusu | {satir}. satırın {sutun} sütunundaki hücre Excel'in hücre sınırını (32.767 karakter) aşıyor. Hücreyi kısaltıp dosyayı yeniden seçin. | The cell in row {satir}, column {sutun} exceeds Excel’s cell limit (32,767 characters). Shorten the cell and choose the file again. | `{satir}`, `{sutun}` | Taslak |
| `web:hata.hucreSatir` | hata kutusu | {satir}. satırdaki bir hücre Excel'in hücre sınırını (32.767 karakter) aşıyor. Hücreyi kısaltıp dosyayı yeniden seçin. | A cell in row {satir} exceeds Excel’s cell limit (32,767 characters). Shorten the cell and choose the file again. | `{satir}` | Taslak |
| `web:hata.ondalikCeliski` | hata kutusu | “{sutun}” sütununda bazı sayılar ondalık için nokta, bazıları virgül kullanıyor; bu bilgiyi kapatın ya da dosyayı düzeltin. | In the “{sutun}” column some numbers use a point and others a comma as the decimal separator; turn this variable off or fix the file. | `{sutun}` | Taslak |
| `web:hata.ondalikBelirsiz` | hata kutusu | “{sutun}” sütunundaki sayıların nasıl okunacağı belirsiz; Bilgiler ekranında bu sütun için bir seçim yapın. | It is unclear how to read the numbers in the “{sutun}” column; make a choice for this column on the Variables screen. | `{sutun}` | Taslak |
| `web:hata.grupCokKucuk` | hata kutusu | Gruplar {nT} ve {nC} kişi olarak ayarlanmış; her grupta en az 2 kişi olmalı. Grup büyüklüklerini artırın. | The groups are set to {nT} people and {nC} people; each group needs at least 2 people. Make the groups larger. | `{nT}`, `{nC}` | Taslak · EN tekil–çoğul |
| `web:hata.grupBuyukluguAsimi` | hata kutusu | Gruplar {nT} ve {nC} kişi olarak ayarlanmış; toplam {toplam} kişi, gruplara alınabilecek {n} kişiyi aşıyor. Grup büyüklüklerini azaltın. | The groups are set to {nT} people and {nC} people; the total of {toplam} people is more than the {n} people who can be assigned. Make the groups smaller. | `{nT}`, `{nC}`, `{toplam}`, `{n}` | Taslak · EN tekil–çoğul |
| `web:hata.sayfaYok` | hata kutusu | “{trAd}” / “{enAd}” sayfası yok | Sheet “{enAd}” / “{trAd}” is missing | `{trAd}`, `{enAd}` | Taslak |
| `web:hata.parametrelerBirdenCok` | hata kutusu | Equiset ayarları birden çok sayfada var: {liste}. Birini silip dosyayı yeniden seçin. | This file has Equiset settings on more than one sheet: {liste}. Delete one of them and choose the file again. | `{liste}` | Taslak · **K3** |

### 2.4 `teknik` (Ayrıntı)

Yer: hata kutusu, Ayrıntı · wasm-client.ts, worker.ts.

| Anahtar | Yer | TR (bugünkü, harfiyen) | EN taslak | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `web:teknik.isIptal` | Ayrıntı | İş iptal edildi | Job cancelled | — | Taslak |
| `web:teknik.atamaSuruyor` | Ayrıntı | Bir atama zaten çalışıyor | An assignment is already running | — | Taslak |
| `web:teknik.zamanAsimi` | Ayrıntı | Worker {ms} ms içinde hazır olmadı | Worker was not ready within {ms} ms | `{ms}` | Taslak |
| `web:teknik.kullanilamaz` | Ayrıntı | Worker kullanılamaz ({kod}): {ayrinti} | Worker unavailable ({kod}): {ayrinti} | `{kod}`, `{ayrinti}` | Taslak |
| `web:teknik.sonucCozulemedi` | Ayrıntı | Atama sonucu çözülemedi: {neden} | Assignment result could not be decoded: {neden} | `{neden}` | Taslak |
| `web:teknik.workerHatasi` | Ayrıntı | Worker hatası | Worker error | — | Taslak |
| `web:teknik.yanitCozulemedi` | Ayrıntı | messageerror: Worker yanıtı çözülemedi | messageerror: Worker response could not be decoded | — | Taslak |
| `web:teknik.analizYok` | Ayrıntı | Önce analizKur ile bir sayfa kurulmalı | A sheet must be set up with analizKur first | — | Taslak |

### 2.5 Çekirdek `ayrinti` (Ayrıntı)

Yer: hata kutusu, Ayrıntı · error.rs.

| Anahtar | Yer | TR (bugünkü, harfiyen) | EN taslak | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `core:ayrinti.sayfa` | Ayrıntı | sayfa: {s} | sheet: {s} | `{s}` | Taslak |
| `core:ayrinti.baslik_satiri` | Ayrıntı | satır: {satir}, son satır: {son_satir} | row: {satir}, last row: {son_satir} | `{satir}`, `{son_satir}` | Taslak |
| `core:ayrinti.sutunlar` | Ayrıntı | sütunlar: {adlar} | columns: {adlar} | `{adlar}` | Taslak |
| `core:ayrinti.surum` | Ayrıntı | sürüm: {surum}, desteklenen: {desteklenen} | version: {surum}, supported: {desteklenen} | `{surum}`, `{desteklenen}` | Taslak |
| `core:ayrinti.azami_cekim` | Ayrıntı | çekim: {cekim}, r: {r}, K: {k}, N: {n} | draws: {cekim}, r: {r}, K: {k}, N: {n} | `{cekim}`, `{r}`, `{k}`, `{n}` | Taslak |
| `core:ayrinti.ondalik_celiski` | Ayrıntı | sütun: {sutun}; nokta örnekleri: {nokta}; virgül örnekleri: {virgul} | column: {sutun}; examples with a point: {nokta}; examples with a comma: {virgul} | `{sutun}`, `{nokta}`, `{virgul}` | Taslak |
| `core:ayrinti.ondalik_belirsiz` | Ayrıntı | sütun: {sutun}; örnekler: {ornekler} | column: {sutun}; examples: {ornekler} | `{sutun}`, `{ornekler}` | Taslak |
| `core:ayrinti.degisken_sayisi` | Ayrıntı | kodlanmış değişken sayısı: {k}, sınır: {sinir}; çok düzeyli kategorik sütunlarda nadir düzeyleri birleştirin | encoded variables: {k}, limit: {sinir}; merge rare levels in categorical columns with many levels | `{k}`, `{sinir}` | Taslak · **K10** |
| `core:ayrinti.matris` | Ayrıntı | katılımcı: {n}, değişken: {k}; hücre sayısı en çok 10.000.000 olabilir | participants: {n}, variables: {k}; the number of cells can be at most 10,000,000 | `{n}`, `{k}` | Taslak |
| `core:ayrinti.hucre` | Ayrıntı | satır: {satir}, sütun: {sutun}, uzunluk: {uzunluk} | row: {satir}, column: {sutun}, length: {uzunluk} | `{satir}`, `{sutun}`, `{uzunluk}` | Taslak |
| `core:ayrinti.olusturma_zamani` | Ayrıntı | Oluşturulma zamanı geçerli aralıkta değil (1900–9999) | Creation time is outside the valid range (1900–9999) | — | Taslak |
| `core:ayrinti.kimlik_listede_yok` | Ayrıntı | Kişileri tanıtan sütun ({k}) sütun listesinde yok | The column identifying participants ({k}) is not in the column list | `{k}` | Taslak |
| `core:ayrinti.kimlik_dengelenemez` | Ayrıntı | {sutun}: kişileri tanıtan sütun dengelenemez | {sutun}: the column identifying participants cannot be balanced | `{sutun}` | Taslak |
| `core:ayrinti.kimlik_orantili_dagitilamaz` | Ayrıntı | {sutun}: kişileri tanıtan sütun orantılı dağıtılamaz | {sutun}: the column identifying participants cannot be distributed proportionally | `{sutun}` | Taslak |
| `core:ayrinti.orantili_secenekli_olmali` | Ayrıntı | {sutun}: orantılı dağıtılan bilgi seçenekli olmalı | {sutun}: a proportionally distributed variable must be categorical | `{sutun}` | Taslak |
| `core:ayrinti.orantili_dengelenmeli` | Ayrıntı | {sutun}: orantılı dağıtılan bilgi dengelenmeli | {sutun}: a proportionally distributed variable must be balanced | `{sutun}` | Taslak |
| `core:ayrinti.kullanilamaz_dengelenemez` | Ayrıntı | {sutun}: kullanılamaz bilgi dengelenemez | {sutun}: an unusable variable cannot be balanced | `{sutun}` | Taslak |
| `core:ayrinti.turu_bilinmeyen_dengelenemez` | Ayrıntı | {sutun}: türü bilinmeyen ya da kullanılamaz bilgi dengelenemez | {sutun}: a variable of unknown type or an unusable variable cannot be balanced | `{sutun}` | Taslak |
| `core:ayrinti.etiket_bos` | Ayrıntı | Grup etiketi boş olamaz | Group label cannot be empty | — | Taslak |
| `core:ayrinti.etiketler_ayni` | Ayrıntı | Grup etiketleri aynı olamaz | Group labels cannot be the same | — | Taslak |
| `core:ayrinti.etiket_cok_uzun` | Ayrıntı | Deney ‖ Kontrol ‖ {ad} grubu etiketi çok uzun ({birim} karakter); en çok {sinir} karakter olabilir | Treatment ‖ Control ‖ {ad} group label is too long ({birim} characters); it can be at most {sinir} characters | `{ad}`, `{birim}`, `{sinir}` | Taslak |
| `core:ayrinti.etiket_ayrilmis` | Ayrıntı | Grup etiketi "{deger}" olamaz (atanmayan katılımcılar için ayrılmıştır) | Group label cannot be "{deger}" (reserved for unassigned participants) | `{deger}` | Taslak |
| `core:ayrinti.duzey_cok_birlestirmede` | Ayrıntı | {sutun}: "{duzey}" düzeyi birden fazla birleştirmede ({onceki}, {hedef}) | {sutun}: level "{duzey}" is in more than one merge ({onceki}, {hedef}) | `{sutun}`, `{duzey}`, `{onceki}`, `{hedef}` | Taslak |
| `core:ayrinti.zincirleme_birlestirme` | Ayrıntı | {sutun}: zincirleme birleştirme; "{duzey}" hem hedef hem kaynak | {sutun}: chained merge; "{duzey}" is both a target and a source | `{sutun}`, `{duzey}` | Taslak |
| `core:ayrinti.duzey_veride_yok` | Ayrıntı | Birleştirilecek düzey veride yok: {duzey} | Level to merge is not in the data: {duzey} | `{duzey}` | Taslak |
| `core:ayrinti.tohum_gecersiz` | Ayrıntı | tohum geçersiz: {s} | invalid seed: {s} | `{s}` | Taslak |
| `core:ayrinti.baslik_yinelenmis` | Ayrıntı | başlık yinelenmiş: {baslik} | duplicate header: {baslik} | `{baslik}` | Taslak |
| `core:ayrinti.birden_fazla_kimlik` | Ayrıntı | birden fazla kimlik sütunu: {adlar} | more than one ID column: {adlar} | `{adlar}` | Taslak |
| `core:ayrinti.sablonda_birden_fazla_kimlik` | Ayrıntı | Şablonda birden fazla kimlik sütunu var: {adlar} | The template has more than one ID column: {adlar} | `{adlar}` | Taslak |
| `core:ayrinti.config_yok` | Ayrıntı | config yok | config is missing | — | Taslak |
| `core:ayrinti.sablon_surumu_yok` | Ayrıntı | sablon_surumu yok ya da sayı değil | sablon_surumu is missing or not a number | — | Taslak |
| `core:ayrinti.gecersiz_sablon_surumu` | Ayrıntı | geçersiz sablon_surumu: {surum} | invalid sablon_surumu: {surum} | `{surum}` | Taslak |
| `core:ayrinti.gecersiz_bicim_surumu` | Ayrıntı | geçersiz bicim_surumu: {surum} | invalid bicim_surumu: {surum} | `{surum}` | Taslak |
| `core:ayrinti.gecersiz_durum` | Ayrıntı | atama tamamlandı; yeni atama için yeni bir Atayici oluşturun | assignment finished; create a new Atayici for a new assignment | — | Taslak |
| `core:ayrinti.parametreler_sayfasi_yok` | Ayrıntı | {adlar} sayfası yok (A sütununda {anahtar} satırı olan sayfa yok) | no {adlar} sheet (no sheet has a {anahtar} row in column A) | `{adlar}`, `{anahtar}` | Taslak · **K4** |
| `core:ayrinti.parametreler_birden_cok` | Ayrıntı | birden çok Parametreler sayfası: {adlar} | more than one Parameters sheet: {adlar} | `{adlar}` | Taslak · **K3** |
| `core:ayrinti.dosya_acilamadi` | Ayrıntı | dosya açılamadı: {e} | file could not be opened: {e} | `{e}` | Taslak |
| `core:ayrinti.sayfa_okunamadi` | Ayrıntı | "{ad}" sayfası okunamadı: {e} | sheet "{ad}" could not be read: {e} | `{ad}`, `{e}` | Taslak |
| `core:ayrinti.gecersiz_parca_adi` | Ayrıntı | geçersiz parça adı: {a} | invalid part name: {a} | `{a}` | Taslak |
| `core:ayrinti.parca_metin_degil` | Ayrıntı | {a} parçası metin değil | part {a} is not text | `{a}` | Taslak |
| `core:ayrinti.parca_yinelenmis` | Ayrıntı | {a} parçası yinelenmiş | part {a} is duplicated | `{a}` | Taslak |
| `core:ayrinti.parca_yok` | Ayrıntı | yapılandırma JSON'u parçası yok | no configuration JSON part | — | Taslak |
| `core:ayrinti.parca_eksik` | Ayrıntı | {ad} parçası eksik (kesintili numara) | part {ad} is missing (numbering has a gap) | `{ad}` | Taslak |
| `core:ayrinti.bicim_surumu_yok` | Ayrıntı | bicim_surumu yok ya da sayı değil | bicim_surumu is missing or not a number | — | Taslak |
| `core:ayrinti.tohum_serde` | Ayrıntı | geçersiz yapılandırma: tohum geçersiz: {s} | invalid configuration: invalid seed: {s} | `{s}` | Taslak |
| `core:ayrinti.duzey_bekleniyor` | Ayrıntı | metin ya da {"ozel": "diger" \| "eksik" \| "dogru" \| "yanlis"} | a string or {"ozel": "diger" \| "eksik" \| "dogru" \| "yanlis"} | — | Taslak |
| `core:ayrinti.birlestirme` | Ayrıntı | birleştirme | merge | — | Taslak |
| `core:ayrinti.sutun_sayisi_uyusmuyor` | Ayrıntı | sütun sayısı uyuşmuyor: yapılandırmada {yapilandirma}, sayfada {sayfa} | number of columns does not match: {yapilandirma} in the configuration, {sayfa} in the sheet | `{yapilandirma}`, `{sayfa}` | Taslak |
| `core:ayrinti.sutun_uyusmuyor` | Ayrıntı | {sira}. sütun: yapılandırmada "{yapilandirma}", dosyada "{dosya}" | column {sira}: "{yapilandirma}" in the configuration, "{dosya}" in the file | `{sira}`, `{yapilandirma}`, `{dosya}` | Taslak |
| `core:ayrinti.sonlu_degil` | Ayrıntı | (kök) ‖ sonlu olmayan sayı ({x}) yolu: {yer} | (root) ‖ non-finite number ({x}) at path: {yer} | `{x}`, `{yer}` | Taslak |
| `core:ayrinti.sonlu_degil_adli` | Ayrıntı | {ad}: {ileti} | {ad}: {ileti} | `{ad}`, `{ileti}` | TR = EN |
| `core:ayrinti.sonuc_sonlu_degil` | Ayrıntı | sonuç: {ileti} | result: {ileti} | `{ileti}` | Taslak |
| `core:ayrinti.denge_sonlu_degil` | Ayrıntı | denge: sonlu olmayan değer: satirlar[{satir}].{yol} | balance: non-finite value: satirlar[{satir}].{yol} | `{satir}`, `{yol}` | Taslak |
| `core:ayrinti.ic_tabaka_kisi_tasti` | Ayrıntı | tabakalama: kişi sayısı taştı | stratification: person count overflow | — | Taslak · iç hata |
| `core:ayrinti.ic_tabaka_grup_buyuklugu` | Ayrıntı | tabakalama: grup büyüklükleri geçersiz | stratification: invalid group sizes | — | Taslak · iç hata |
| `core:ayrinti.ic_tabaka_anahtar_sayisi` | Ayrıntı | tabakalama: tabaka anahtarı sayısı kişi sayısıyla uyuşmuyor | stratification: number of stratum keys does not match number of persons | — | Taslak · iç hata |
| `core:ayrinti.ic_tabaka_sutunu_eksik` | Ayrıntı | tabakalama: tabaka sütunu eksik | stratification: stratum column missing | — | Taslak · iç hata |
| `core:ayrinti.ic_tabaka_degiskeni_yok` | Ayrıntı | tabakalama: tabaka değişkeni yok | stratification: stratum variable missing | — | Taslak · iç hata |
| `core:ayrinti.ic_tabaka_duzey_dizini` | Ayrıntı | tabakalama: düzey dizini aralık dışı | stratification: level index out of range | — | Taslak · iç hata |
| `core:ayrinti.ic_tabaka_ozgun_degil` | Ayrıntı | tabakalama: katılınan tabaka özgün değil | stratification: joined stratum is not an original stratum | — | Taslak · iç hata |
| `core:ayrinti.ic_tabaka_sayisi_tasti` | Ayrıntı | tabakalama: tabaka sayısı taştı | stratification: stratum count overflow | — | Taslak · iç hata |
| `core:ayrinti.ic_tabaka_dongu` | Ayrıntı | tabakalama: döngü ilerlemiyor | stratification: loop makes no progress | — | Taslak · iç hata |
| `core:ayrinti.ic_olcut_veri_boyutu` | Ayrıntı | ölçüt: veri boyutu planla uyuşmuyor | criterion: data size does not match the plan | — | Taslak · iç hata |
| `core:ayrinti.ic_olcut_tabaka_maskesi` | Ayrıntı | ölçüt: tabaka sütunu maskesi K ile uyuşmuyor | criterion: stratum column mask does not match K | — | Taslak · iç hata |
| `core:ayrinti.ic_olcut_yetersiz` | Ayrıntı | ölçüt: yetersiz katılımcı | criterion: too few participants | — | Taslak · iç hata |
| `core:ayrinti.ic_olcut_plan` | Ayrıntı | ölçüt: geçersiz tabaka planı | criterion: invalid stratum plan | — | Taslak · iç hata |
| `core:ayrinti.ic_denge_grup_sayisi` | Ayrıntı | denge: grup sayısı kişi sayısı değil | balance: number of groups is not the number of persons | — | Taslak · iç hata |
| `core:ayrinti.ic_denge_sutun_yok` | Ayrıntı | denge: değişken sütunu yapılandırmada yok | balance: variable column not in the configuration | — | Taslak · iç hata |
| `core:ayrinti.ic_kapali_atanmamis` | Ayrıntı | kapalı: düzeyi atanmamış kişi | not balanced: person without a level | — | Taslak · iç hata |
| `core:ayrinti.ic_ozdeger_boyut` | Ayrıntı | özdeğer ayrışımı: boyut uyuşmuyor | eigendecomposition: size mismatch | — | Taslak · iç hata |
| `core:ayrinti.ic_ozdeger_sonlu` | Ayrıntı | özdeğer ayrışımı: sonlu olmayan değer | eigendecomposition: non-finite value | — | Taslak · iç hata |
| `core:ayrinti.ic_ozdeger_yakinsamadi` | Ayrıntı | özdeğer ayrışımı yakınsamadı | eigendecomposition did not converge | — | Taslak · iç hata |
| `core:ayrinti.ic_tabaka_degeri_atanmamis` | Ayrıntı | Tabaka değeri atanmamış kişi | Person without a stratum value | — | Taslak · iç hata |
| `core:ayrinti.ic_kodlama_sutun_tasti` | Ayrıntı | kodlama: sütun sayısı taştı | encoding: column count overflow | — | Taslak · iç hata |
| `core:ayrinti.ic_kodlama_satir_tasti` | Ayrıntı | kodlama: satır sayısı taştı | encoding: row count overflow | — | Taslak · iç hata |

## 3. Excel

Makine için yazılan her şey dilden bağımsızdır: Parametreler'in A sütunundaki anahtarlar (`bicim_surumu`, `tohum`,
`yapilandirma_json_N` …) ve JSON alan adları bu tabloda yoktur, çevrilmez (spec §4.4). Sonuç dosyası bugün her dilde
`TR.excel` ile yazılır; dile göre yazım Görev 13'tedir.

### 3.1 Sayfa adları

Yer: sonuç dosyası, sayfa adı · io/sonuc.rs, io/sayfa.rs. Okuyucu bir görevin sayfasını eşlemedeki ad, Türkçe ad,
İngilizce ad sırasıyla arar (spec §4.2).

| Anahtar | Yer | TR (bugünkü, harfiyen) | EN taslak | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `core:sayfa.atama` | sekme adı | Atama | Assignment | — | Taslak |
| `core:sayfa.denge` | sekme adı | Denge raporu | Balance report | — | Taslak |
| `core:sayfa.parametreler` | sekme adı | Parametreler | Parameters | — | Taslak |
| `core:sayfa.apa_tr` | sekme adı | APA Tablo | APA Tablo | — | TR = EN · her dilde aynı |
| `core:sayfa.apa_en` | sekme adı | APA Table | APA Table | — | TR = EN · her dilde aynı |

### 3.2 Atama sayfasının sütun başlıkları

Yer: sonuç dosyası · io/sonuc.rs. Girdi başlıklarıyla çakışırsa " (atama)", " (atama 2)" … eki gelir (bölüm 8).

| Anahtar | Yer | TR (bugünkü, harfiyen) | EN taslak | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `core:excel.satir_no` | Atama | Satır no | Row no | — | Taslak · dosyaya bugün TR yazılır · okuyucu tanır (K7) |
| `core:excel.grup` | Atama | Grup | Group | — | Taslak · dosyaya bugün TR yazılır · okuyucu tanır (K7) |
| `core:excel.tabaka` | Atama | Tabaka | Stratum | — | Taslak · dosyaya bugün TR yazılır · okuyucu tanır (K7) |
| `core:excel.neden` | Atama | Atanmama nedeni | Reason not assigned | — | Taslak · dosyaya bugün TR yazılır · okuyucu tanır (K7) |

Not: spec §4.3 tablosunda "Satır no" için "Row no." (noktalı) yazıyor; kod taslağı "Row no" (noktasız). Kesin metinle
birlikte biri seçilir.

### 3.3 Makine değerleri (hücreler)

Yer: sonuç dosyası, hücre değeri · io/sonuc.rs, strata.rs, levels.rs, balance.rs. Dosyada dosyanın dilindeki ad
yazılır; okuyucu iki dili de tanır (spec §4.3, `metin::TANINAN`).

| Anahtar | Yer | TR (bugünkü, harfiyen) | EN taslak | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `core:deger.atanmadi` | hücre | Atanmadı | Not assigned | — | Taslak · okuyucu tanır (K7) |
| `core:deger.eksik_veri` | hücre | Eksik veri | Missing data | — | Taslak · okuyucu tanır (K7) |
| `core:deger.secilmedi` | hücre | Rastgele seçilmedi | Not randomly selected | — | Taslak · okuyucu tanır (K7) |
| `core:deger.tum_katilimcilar` | hücre | Tüm katılımcılar | All participants | — | Taslak · okuyucu tanır (K7) |
| `core:deger.az_kisili` | hücre | Az kişili seçenekler | Small categories | — | Taslak · okuyucu tanır (K7) |
| `core:deger.az_kisili_arti` | hücre | Az kişili seçenekler + {etiket} | Small categories + {etiket} | `{etiket}` | Taslak · okuyucu tanır (K7) |
| `core:deger.diger` | hücre | Diğer | Other | — | Taslak · **donmuş ad** (K7) |
| `core:deger.eksik` | hücre | Eksik | Missing | — | Taslak · **donmuş ad** (K7) |
| `core:deger.dogru` | hücre | DOĞRU | TRUE | — | Taslak · **donmuş ad** (K7) |
| `core:deger.yanlis` | hücre | YANLIŞ | FALSE | — | Taslak · **donmuş ad** (K7) |
| `core:deger.gosterge` | hücre | Eksik: {baslik} | Missing: {baslik} | `{baslik}` | Taslak · okuyucu tanır (K7) |

### 3.4 Denge raporu ve Parametreler: sütun başlıkları, test adları

Yer: sonuç dosyası · io/sonuc.rs.

| Anahtar | Yer | TR (bugünkü, harfiyen) | EN taslak | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `core:excel.anahtar` | Denge, Param. | Anahtar | Key | — | Taslak · dosyaya bugün TR yazılır |
| `core:excel.ayar` | Denge, Param. | Ayar | Setting | — | Taslak · dosyaya bugün TR yazılır |
| `core:excel.deger` | Denge, Param. | Değer | Value | — | Taslak · dosyaya bugün TR yazılır |
| `core:excel.degisken` | Denge, Param. | Değişken | Variable | — | Taslak · dosyaya bugün TR yazılır |
| `core:excel.duzey` | Denge, Param. | Düzey | Level | — | Taslak · dosyaya bugün TR yazılır · **K10** |
| `core:excel.deney` | Denge, Param. | Deney | Treatment | — | Taslak · dosyaya bugün TR yazılır |
| `core:excel.kontrol` | Denge, Param. | Kontrol | Control | — | Taslak · dosyaya bugün TR yazılır |
| `core:excel.smd_isareti` | Denge, Param. | \|SMD\| ≥ 0,1 | \|SMD\| ≥ 0.1 | — | Taslak · dosyaya bugün TR yazılır |
| `core:excel.p_degeri` | Denge, Param. | p-değeri | p-value | — | Taslak · dosyaya bugün TR yazılır |
| `core:excel.eksik_dk` | Denge, Param. | Eksik (D/K) | Missing (T/C) | — | Taslak · dosyaya bugün TR yazılır |
| `core:excel.welch_t` | Denge, Param. | Welch t | Welch t | — | TR = EN · dosyaya bugün TR yazılır |
| `core:excel.ki_kare` | Denge, Param. | Ki-kare | Chi-square | — | Taslak · dosyaya bugün TR yazılır |
| `core:excel.fisher_kesin` | Denge, Param. | Fisher kesin | Fisher exact | — | Taslak · dosyaya bugün TR yazılır |
| `core:excel.permutasyon` | Denge, Param. | Permütasyon (10.000) | Permutation (10,000) | — | Taslak · dosyaya bugün TR yazılır |
| `core:excel.kisaltma_soneki` | Denge, Param. | ␣… (kısaltıldı; tam değer yapılandırma JSON'unda) | ␣… (shortened; full value in the configuration JSON) | — | Taslak · dosyaya bugün TR yazılır |
| `core:excel.eksik_gostergesi` | Denge, Param. | {baslik} (eksik göstergesi) | {baslik} (missing indicator) | `{baslik}` | Taslak · dosyaya bugün TR yazılır |

### 3.5 Parametreler ve Denge raporu: Ayar sütunu (açıklamalar)

Yer: sonuç dosyası · io/sonuc.rs. B sütunundaki açıklamalar; A sütunundaki anahtarlar değişmez.

| Anahtar | Yer | TR (bugünkü, harfiyen) | EN taslak | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `core:excel.m` | Param., Denge | Dengesizlik ölçütü (M) | Imbalance criterion (M) | — | Taslak · dosyaya bugün TR yazılır |
| `core:excel.a` | Param., Denge | Eşik (a) | Threshold (a) | — | Taslak · dosyaya bugün TR yazılır |
| `core:excel.r` | Param., Denge | Ölçüt sıra sayısı (r) | Criterion rank (r) | — | Taslak · dosyaya bugün TR yazılır |
| `core:excel.k` | Param., Denge | Değişken sütun sayısı (k) | Number of variable columns (k) | — | Taslak · dosyaya bugün TR yazılır |
| `core:excel.p_a` | Param., Denge | Kabul olasılığı (nominal, χ² yaklaşımı) | Acceptance probability (nominal, χ² approximation) | — | Taslak · dosyaya bugün TR yazılır |
| `core:excel.cekim` | Param., Denge | Çekim sayısı | Number of draws | — | Taslak · dosyaya bugün TR yazılır |
| `core:excel.n_t` | Param., Denge | Deney grubu büyüklüğü | Treatment group size | — | Taslak · dosyaya bugün TR yazılır |
| `core:excel.n_c` | Param., Denge | Kontrol grubu büyüklüğü | Control group size | — | Taslak · dosyaya bugün TR yazılır |
| `core:excel.bicim_surumu` | Param., Denge | Biçim sürümü | Format version | — | Taslak · dosyaya bugün TR yazılır |
| `core:excel.arac_surumu` | Param., Denge | Araç sürümü | Tool version | — | Taslak · dosyaya bugün TR yazılır |
| `core:excel.dil` | Param., Denge | Dosyanın dili | File language | — | Taslak · dosyaya bugün TR yazılır |
| `core:excel.sayfalar` | Param., Denge | Sayfa adları (görev → ad) | Sheet names (role → name) | — | Taslak · dosyaya bugün TR yazılır |
| `core:excel.olusturma_zamani` | Param., Denge | Oluşturma zamanı (UTC) | Creation time (UTC) | — | Taslak · dosyaya bugün TR yazılır |
| `core:excel.girdi_dosyasi` | Param., Denge | Girdi dosyası | Input file | — | Taslak · dosyaya bugün TR yazılır |
| `core:excel.girdi_sayfasi` | Param., Denge | Girdi sayfası | Input sheet | — | Taslak · dosyaya bugün TR yazılır |
| `core:excel.baslik_satiri` | Param., Denge | Başlık satırı | Header row | — | Taslak · dosyaya bugün TR yazılır |
| `core:excel.girdi_sha256` | Param., Denge | Girdi dosyası SHA-256 | Input file SHA-256 | — | Taslak · dosyaya bugün TR yazılır |
| `core:excel.veri_ozeti_toplam` | Param., Denge | Veri özeti (toplam) SHA-256 | Data digest (total) SHA-256 | — | Taslak · dosyaya bugün TR yazılır |
| `core:excel.tohum` | Param., Denge | Başlangıç sayısı | Seed | — | Taslak · dosyaya bugün TR yazılır |
| `core:excel.k_etkin_denge` | Param., Denge | Etkin değişken sütun sayısı (denge) | Effective number of variable columns (balance) | — | Taslak · dosyaya bugün TR yazılır |
| `core:excel.r_denge` | Param., Denge | Ölçüt sıra sayısı (denge) | Criterion rank (balance) | — | Taslak · dosyaya bugün TR yazılır |
| `core:excel.sabit_sutunlar` | Param., Denge | Sabit sütunlar | Constant columns | — | Taslak · dosyaya bugün TR yazılır |
| `core:excel.eksik_ortalama` | Param., Denge | Eksik veri: ortalama ve eksik göstergesi | Missing data: mean and missing indicator | — | Taslak · dosyaya bugün TR yazılır |
| `core:excel.eksik_disarida` | Param., Denge | Eksik veri: eksik satırlar dışarıda | Missing data: rows with missing values excluded | — | Taslak · dosyaya bugün TR yazılır |
| `core:excel.n_toplam` | Param., Denge | Toplam satır sayısı | Total number of rows | — | Taslak · dosyaya bugün TR yazılır |
| `core:excel.n_uygun` | Param., Denge | Uygun katılımcı sayısı | Number of eligible participants | — | Taslak · dosyaya bugün TR yazılır |
| `core:excel.etiket_deney` | Param., Denge | Deney grubu etiketi | Treatment group label | — | Taslak · dosyaya bugün TR yazılır |
| `core:excel.etiket_kontrol` | Param., Denge | Kontrol grubu etiketi | Control group label | — | Taslak · dosyaya bugün TR yazılır |
| `core:excel.tabakalama_istenmedi` | Param., Denge | Tabakalama: istenmedi | Stratification: not requested | — | Taslak · dosyaya bugün TR yazılır |
| `core:excel.tabakalama_devre_disi` | Param., Denge | Tabakalama: istendi, devre dışı kaldı | Stratification: requested, turned off | — | Taslak · dosyaya bugün TR yazılır |
| `core:excel.tabakalama_etkin` | Param., Denge | Tabakalama: etkin | Stratification: active | — | Taslak · dosyaya bugün TR yazılır |
| `core:excel.atama_basliklari` | Param., Denge | Atama sayfası başlıkları | Assignment sheet headers | — | Taslak · dosyaya bugün TR yazılır |
| `core:excel.yapilandirma_parcasi` | Param., Denge | Yapılandırma JSON'u, parça {sira}/{sayi} — parçalar sırayla art arda birleştirilir | Configuration JSON, part {sira}/{sayi} — parts are joined in order | `{sira}`, `{sayi}` | Taslak · dosyaya bugün TR yazılır |

## 4. APA

### 4.1 APA sayfaları

Yer: "APA Tablo"/"APA Table" sayfaları · apa/. TR ve EN metinler v0.3.1'de kesinleşti
(`2026-12-20-v031-metin-tablosu.md`, "Kararlar"; geri kalanı v0.3.1'deki İngilizce APA metinleri, taslak değil).
Bu görevde değişiklik önerilmez.

| Anahtar | Yer | TR (bugünkü, harfiyen) | EN taslak | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `core:apa.karar_baslik` | APA sayfaları | Karar | Decision | — | Kesin TR ve EN (v0.3.1) |
| `core:apa.karar_anlamli` | APA sayfaları | Fark anlamlı | Significant | — | Kesin TR ve EN (v0.3.1) |
| `core:apa.karar_anlamsiz` | APA sayfaları | Fark anlamlı değil | Not significant | — | Kesin TR ve EN (v0.3.1) |
| `core:apa.sayi_satiri` | APA sayfaları | , Ort. (SS) | , *M* (*SD*) | — | Kesin TR ve EN (v0.3.1) |
| `core:apa.not_eksik` | APA sayfaları | Özetler, ilgili bilgisi olan katılımcılarla hesaplanmıştır. | Summaries were computed from participants with available data. | — | Kesin TR ve EN (v0.3.1) |
| `core:apa.dipnot_kapali` | APA sayfaları | Bu değişkenler dengelemede kullanılmamıştır. | These variables were not used for balancing. | — | Kesin TR ve EN (v0.3.1) |
| `core:apa.not_p` | APA sayfaları | Gruplar yeniden rastgeleleme ile oluşturulduğu için *p* değerleri betimleyicidir; dengeyi SMD gösterir. Dengelenen değişkenlerde *p* değerleri yükselme eğilimindedir; dengelemede kullanılmayan değişkenlerde ise gerçek bir fark olmasa da testlerin yaklaşık *α* oranında anlamlı çıkması beklenir. | Because groups were formed by rerandomization, *p* values are descriptive; balance is shown by the SMD. For balanced variables, *p* values tend to be high; for variables not used for balancing, about *α* of the tests are expected to be significant even when there is no true difference. | — | Kesin TR ve EN (v0.3.1) |
| `core:apa.numara` | APA sayfaları | Tablo 1 | Table 1 | — | Kesin TR ve EN (v0.3.1) |
| `core:apa.baslik` | APA sayfaları | {deney} ve {kontrol} Gruplarının Başlangıç Özellikleri | Baseline Characteristics of the {deney} and {kontrol} Groups | `{deney}`, `{kontrol}` | Kesin TR ve EN (v0.3.1) |
| `core:apa.degisken` | APA sayfaları | Değişken | Variable | — | Kesin TR ve EN (v0.3.1) |
| `core:apa.eksik` | APA sayfaları | Eksik | Missing | — | Kesin TR ve EN (v0.3.1) |
| `core:apa.fisher` | APA sayfaları | Fisher kesin testi | Fisher's exact test | — | Kesin TR ve EN (v0.3.1) |
| `core:apa.permutasyon` | APA sayfaları | permütasyon | permutation | — | Kesin TR ve EN (v0.3.1) |
| `core:apa.not_etiketi` | APA sayfaları | Not. | Note. | — | Kesin TR ve EN (v0.3.1) |
| `core:apa.not_smd` | APA sayfaları | SMD = standartlaştırılmış ortalama farkı ( | SMD = standardized mean difference ( | — | Kesin TR ve EN (v0.3.1) |
| `core:apa.not_smd_yonu` | APA sayfaları | ␣SMD > 0: {deney} grubunda daha yüksek. | ␣SMD > 0 indicates higher values in the {deney} group. | `{deney}` | Kesin TR ve EN (v0.3.1) |
| `core:apa.not_testler` | APA sayfaları | ␣Sürekli değişkenler Welch *t* testiyle, kategorik değişkenler ki-kare testiyle karşılaştırılmıştır. | ␣Continuous variables were compared with Welch's *t* test and categorical variables with the chi-square test. | — | Kesin TR ve EN (v0.3.1) |
| `core:apa.not_fisher` | APA sayfaları | ␣Beklenen frekansı 5'in altında hücre bulunan 2 × 2 tablolarda Fisher kesin testi kullanılmıştır. | ␣Fisher's exact test was used for 2 × 2 tables with expected cell frequencies below 5. | — | Kesin TR ve EN (v0.3.1) |
| `core:apa.not_permutasyon` | APA sayfaları | ␣Büyük tablolarda *p* değeri {sayi} permütasyonla hesaplanmıştır. | ␣For larger tables, *p* values were computed with {sayi} permutations. | `{sayi}` | Kesin TR ve EN (v0.3.1) |
| `core:apa.not_orantili_yapilamadi` | APA sayfaları | ␣Orantılı dağıtım yapılamadı. | ␣Stratified allocation was not possible. | — | Kesin TR ve EN (v0.3.1) |
| `core:apa.not_atanmayan` | APA sayfaları | ␣Gruplara alınmayan {sayi} kişi tabloya dahil değildir. | ␣Participants not assigned to a group (*n* = {sayi}) are not included in the table. | `{sayi}` | Kesin TR ve EN (v0.3.1) |
| `core:apa.dipnot_tabaka` | APA sayfaları | Bu değişkenler tabakalama için kullanılmıştır; her tabakada katılımcılar gruplara, grup büyüklükleriyle orantılı olarak dağıtılmıştır (yuvarlama nedeniyle en fazla bir kişilik fark olabilir). | These variables were used for stratification; within each stratum, participants were allocated in proportion to group sizes (allowing a difference of at most one participant due to rounding). | — | Kesin TR ve EN (v0.3.1) |

## 5. `ESIK_ULASILAMAZ` (K1)

Yer: hata kutusu · hatalar.ts (yönlendirme, kod görünmez); çekirdeğin taslağı `crates/core/src/metin/{tr,en}.rs`
`hata.esik_ulasilamaz` (bugün yalnızca `crates/core/tests/esik.rs:441-449` kullanır: TS kalıbıyla aynı olduğunu
denetler); Ayrıntı · error.rs.

### 5.1 Bugünkü metinler

| Anahtar | Yer | TR (bugünkü, harfiyen) | EN taslak | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `web:hata.metinler.ESIK_ULASILAMAZ` | hata kutusu | Bir bilgi yüzünden hiçbir atama istenen dengeye ulaşamaz: bu bilgide çok az kişide bulunan bir değer (örneğin boş hücreler) iki gruba eşit bölünemiyor. Boş hücreleri doldurun, «Bilgisi eksik kişiler» için «Gruplara alma»yı seçin ya da bu bilgiyi kapatın. | Because of one variable no assignment can reach the required balance: a value that only a few people have (for example empty cells) cannot be split evenly between the two groups. Fill in the empty cells, choose «Do not assign» for «People with missing information», or turn this variable off. | — | Taslak · **K1** |
| `web:hata.esikUlasilamaz` | hata kutusu | “{sutun}” bilgisi yüzünden hiçbir atama istenen dengeye ulaşamaz: bu bilgide çok az kişide bulunan bir değer (örneğin boş hücreler) iki gruba eşit bölünemiyor. Boş hücreleri doldurun, «Bilgisi eksik kişiler» için «Gruplara alma»yı seçin ya da bu bilgiyi kapatın. | No assignment can reach the required balance because of “{sutun}”: a value that only a few people have (for example empty cells) cannot be split evenly between the two groups. Fill in the empty cells, choose «Do not assign» for «People with missing information», or turn this variable off. | `{sutun}` | Taslak · **K1** |
| `core:hata.esik_ulasilamaz` | yalnız test | “{sutun}” bilgisi yüzünden hiçbir atama istenen dengeye ulaşamaz: bu bilgide çok az kişide bulunan bir değer (örneğin boş hücreler) iki gruba eşit bölünemiyor. Boş hücreleri doldurun, «Bilgisi eksik kişiler» için «Gruplara alma»yı seçin ya da bu bilgiyi kapatın. | No assignment can reach the required balance because of “{sutun}”: a value that only a few people have (for example empty cells) cannot be split evenly between the two groups. Fill in the empty cells, choose «Do not assign» for «People with missing information», or turn this variable off. | `{sutun}` | Taslak · **K1** |
| `core:ayrinti.esik_ulasilamaz` | Ayrıntı | sütun: {sutun}; seçenek: {s}; sınır: {sinir}; a: {a} ‖ sütun: {sutun}; eksik göstergesi; sınır: {sinir}; a: {a} | column: {sutun}; option: {s}; bound: {sinir:.4}; a: {a:.4} ‖ column: {sutun}; missing indicator; bound: {sinir:.4}; a: {a:.4} | `{sutun}`, `{s}`, `{sinir}`, `{a}` | Taslak · **K1** |

### 5.2 Sorun ve önerilen satırlar

Ret çoğu zaman seçenek göstergelerinden gelir (Görev 6 gözden geçirmesi, I1; örnek: 30/30, boş hücre yok, 29 "Hayır").
Orada "boş hücreleri doldurun" ve «Gruplara alma» işe yaramaz. İleti tek kalıpla doğru yazılamaz. Çekirdek göstergeyi
yapı olarak taşır (`HataAlanlari.gosterge`: eksik göstergesi `"eksik"`, seçenek göstergesi `{"secenek": <düzey>}`;
`crates/core/src/esik.rs`, `GostergeTuru`); arayüz bugün bu alana bakmıyor.

Hangi gösterge hangi seçimde çıkar (kod: `encode/matrix.rs:443-447`, `levels.rs`):
- Eksik göstergesi ve "Eksik" seçeneğinin göstergesi yalnızca «Gruplara al»da vardır. «Gruplara alma»da eksik bilgili
  kişiler dışarıda kalır, gösterge kurulmaz. Bu iki satırda «Gruplara alma» önerisi her zaman geçerlidir.
- Başka bir seçeneğin göstergesi iki seçimde de çıkabilir. Bu satırda «Gruplara alma» ve "boş hücreleri doldurun"
  yazılmaz. «Gruplara alma» zaten seçiliyken çıkan ret her zaman bu satırdır; bugünkü iki metin orada da «Gruplara
  alma»yı önerir.

Önerilen satırlar (metinleri proje sahibi verir; aşağıdakiler taslaktır):

| Satır | Ne zaman | TR taslak | EN taslak |
|---|---|---|---|
| R0 | Sütun adı yok (`sutun` boş; çekirdek her zaman doldurduğu için yedek) | Bugünkü genel metin değişmeden kalabilir; öneri: R3 gibi genel bir çözüm cümlesi: "Bir bilgi yüzünden hiçbir atama istenen dengeye ulaşamaz: bu bilgideki bazı kişiler iki gruba yeterince eşit bölünemiyor. Bu bilgiyi kapatın ya da denge hassasiyetini “0,05” yapın." | No assignment can reach the required balance because of one variable: some people in it cannot be split evenly enough between the two groups. Turn this variable off or set the balance strictness to “0.05”. |
| R1 | Eksik göstergesi (sayı sütununda boş hücre; yalnız «Gruplara al») | “{sütun}” bilgisi boş olan kişiler iki gruba yeterince eşit bölünemediği için hiçbir atama istenen dengeye ulaşamaz. Boş hücreleri doldurun, «Bilgisi eksik kişiler» için «Gruplara alma»yı seçin ya da bu bilgiyi kapatın. | No assignment can reach the required balance: the people with an empty “{column}” value cannot be split evenly enough between the two groups. Fill in the empty cells, choose «Exclude» under «People with missing information», or turn this variable off. |
| R2 | "Eksik" seçeneğinin göstergesi (seçenekli sütunda boş hücre; yalnız «Gruplara al») | “{sütun}” bilgisi boş olan kişiler (“Eksik” seçeneği) iki gruba yeterince eşit bölünemediği için hiçbir atama istenen dengeye ulaşamaz. Boş hücreleri doldurun, «Bilgisi eksik kişiler» için «Gruplara alma»yı seçin ya da bu bilgiyi kapatın. | No assignment can reach the required balance: the people with an empty “{column}” value (the “Missing” category) cannot be split evenly enough between the two groups. Fill in the empty cells, choose «Exclude» under «People with missing information», or turn this variable off. |
| R3 | Başka bir seçeneğin göstergesi (iki seçimde de; «Gruplara alma» önerisi yok) | “{sütun}” bilgisinin “{seçenek}” seçeneğindeki kişiler iki gruba yeterince eşit bölünemediği için hiçbir atama istenen dengeye ulaşamaz. Bu bilgi için «Her seçeneği gruplara orantılı dağıt»ı işaretleyin, denge hassasiyetini “0,05” yapın ya da bu bilgiyi kapatın. | No assignment can reach the required balance: the people in the “{option}” category of “{column}” cannot be split evenly enough between the two groups. Tick «Distribute each category proportionally between the groups» for this variable, set the balance strictness to “0.05”, or turn this variable off. |

Gerekçeler ve seçenekler:
- R3'ün çözümleri: orantılı dağıtılan sütunun göstergeleri tabaka içinde sabittir (V_jj = 0), denetime ve M'ye girmez
  (spec §5.1); tabakalama çökerse ret yeniden çıkabilir. Denge hassasiyetini büyütmek eşiği (a) büyütür; yetmeyebilir,
  bu yüzden "deneyin" demek de seçenektir. Hassasiyet zaten "0,05" ise bu öneri yazılmayabilir (arayüz değeri bilir).
- Spec kararı 6'daki üç çözüm (boş hücreyi doldurmak, «Gruplara alma», kapatmak) R1 ve R2'de aynen durur.
- Ayrıntı satırı (`ayrinti.esik_ulasilamaz`) iki biçimiyle kalır; değişiklik önerilmez. EN biçimi `{sinir:.4}` ile
  nokta, TR biçimi virgülle yazar.
- K10: EN taslak «Do not assign» yerine arayüzdeki ad («Exclude») kullanılmalı.

Uygulama notu (kesin metin gelince, Step 4): her satır TS'te `hata` altında bir kalıp olur ve `HATA_TABLOSU`'nun
`ESIK_ULASILAMAZ` satırı `gosterge` alanına göre seçer. Çekirdekte `Metinler::hata` aynı satırları taşır. Bugün
yalnızca sütunlu kalıp TS ile denetleniyor (`tests/esik.rs:441-449`). TS'teki genel cümlenin (`web/src/hatalar.ts:59-61`,
`alanli` → `m.hata.metinler.ESIK_ULASILAMAZ`) Rust karşılığı ve testi de bu adımda eklenir: bütün satırlar için
"çekirdeğin metni = arayüzün metni" denetimi, iki dilde.

## 6. Varsayılan grup adları (K6)

Yer: Gruplar, varsayılan adlar · model/durum.ts; çekirdekte `config::VARSAYILAN_ETIKETLER_TR`, `_EN`
(`crates/core/src/config.rs:11-26`), sonuç dosyasında grup adı olarak.

| Anahtar | Yer | TR (bugünkü, harfiyen) | EN taslak | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `web:grup.varsayilanDeney` | Gruplar | Deney | Treatment | — | Taslak · **K6** |
| `web:grup.varsayilanKontrol` | Gruplar | Kontrol | Control | — | Taslak · **K6** |
| `core:grup.varsayilan_deney` | Gruplar, dosya | Deney | Treatment | — | Taslak · **K6** |
| `core:grup.varsayilan_kontrol` | Gruplar, dosya | Kontrol | Control | — | Taslak · **K6** |

**Soru.** İngilizce varsayılan çift (spec §4.3, §12/4): taslak "Treatment"/"Control". Seçenekler: "Treatment"/
"Control"; "Experimental"/"Control" ("Deney"in harfî karşılığı; eğitim araştırmalarında yaygın); "Intervention"/
"Control". Öneri: "Treatment"/"Control". Excel'deki rol adları zaten bu terimle yazılıyor ("Treatment group size",
"Missing (T/C)", `ayrinti.etiket_cok_uzun`); başka bir çift seçilirse bu rol adlarının da ona uyup uymayacağı birlikte
kararlaştırılır (K10, son satır). APA başlığı adları kalıba yerleştirir: "Baseline Characteristics of the Treatment and
Control Groups".

**Çiftin bulunduğu yerler** (kesinleşince tek bir denetimle bağlanır):
- Değer, Rust: `crates/core/src/metin/en.rs:203-206` (`EN.grup`); `config::VARSAYILAN_ETIKETLER_EN` buradan okur.
- Değer, TS: `web/src/metin/en.ts:130-133` (`en.grup`).
- Sabitleyen test, Rust: `crates/wasm/tests/dil.rs:73` (`assert_eq!(VARSAYILAN_ETIKETLER_EN, ("Treatment", "Control"))`);
  ayrıca `dil.rs:184-185` APA metninde "Treatment" arar.
- Sabitleyen test, TS: `web/src/model/durum.test.ts:1293` (`assert.deepEqual(EN_CIFT, ["Treatment", "Control"])`).
- Öneri: Rust tarafında bir test `web/src/metin/en.ts`'i okuyup `EN.grup` çiftinin oradaki `varsayilanDeney` /
  `varsayilanKontrol` değerleriyle aynı olduğunu denetler (`tests/esik.rs:441-449`'daki yöntem); iki dosyadaki
  harfî "Treatment"/"Control" sabitleri bu tek denetime bağlanır. Aynısı Türkçe çift için de yapılır.

**Bilinen davranış** (soru değil; proje sahibi, 26 Aralık 2026): elle yazılmış bir ad çifti bir dilin varsayılan
çiftine birebir eşitse (ör. elle "Deney"/"Kontrol" ya da "Treatment"/"Control") varsayılan sayılır ve dil değişince
diline uyar; atamadan sonra dil değişirse Sonuç'ta ve indirilen dosyada da. Bunun için ayrı bir kural eklenmez. Öteki
adlar olduğu gibi kalır.

## 7. `docs/v040-istekler.md`'deki iki gözden geçirme notu

Yer: Bilgiler · ekranlar/Bilgiler.tsx; Sonuç · ekranlar/Sonuc.tsx, model/sonuc.ts. Notlar: proje sahibi,
22 Aralık 2026 (`docs/v040-istekler.md`, "Çeviri sırasında gözden geçirilecek iki v0.3.1 metni").

| Anahtar | Yer | TR (bugünkü, harfiyen) | EN taslak | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `web:bilgiler.tekDegerBos` | Bilgiler | “{sutun}” sütununda tek bir değer (“{deger}”) ve boş hücreler var. Boş hücreler eksik sayılır. Boşlar “Hayır” anlamına geliyorsa dosyada “Hayır” diye açıkça yazın. | The “{sutun}” column has a single value (“{deger}”) and empty cells. Empty cells count as missing. If the empty cells mean “No”, write “No” in the file explicitly. | `{sutun}`, `{deger}` | Taslak · **K8** |
| `web:sonuc.eksikDokumuRastgele` | Sonuç | Öteki {n} kişi, grup sayıları listeden az olduğu için rastgele seçimle dışarıda kaldı. | The other {n} people were left out by random selection because the group sizes are smaller than the list. | `{n}` | Taslak · **K9** · EN tekil–çoğul |

**K8 (`TEK_DEGER_BOS_ILETISI`).** “Hayır” her değere uymaz (tek değer “1” ya da “Var” olabilir). Öneri (istekler
belgesindeki yön):
- TR: "“{sutun}” sütununda tek bir değer (“{deger}”) ve boş hücreler var. Boş hücreler eksik sayılır. Boşlar başka bir
  değer anlamına geliyorsa (örneğin “Hayır” ya da 0) bunu dosyaya açıkça yazın."
- EN: "The “{sutun}” column has a single value (“{deger}”) and empty cells. Empty cells count as missing. If the empty
  cells mean another value (for example “No” or 0), write it in the file explicitly."

**K9 (`EKSIK_DOKUMU_RASTGELE`).** Rastgele seçim eksik bilgili kişiler çıktıktan sonra kalanlarla yapılır; "grup
sayıları listeden az" karşılaştırması bu yüzden tam değil. Öneri (istekler belgesindeki yön):
- TR: "Öteki {n} kişi, grupların toplamı gruplara alınabilecek kişi sayısından az olduğu için rastgele seçimle dışarıda
  kaldı."
- EN: "The other {n} people were left out by random selection because the two groups together are smaller than the
  number of people who could be assigned." (tekil: "The other person was left out …")

## 8. Metin kümelerinin dışındaki v0.3.1 metinleri

Analiz dışı: v0.5.0 analiz Excel'inin metinleri bu tabloda yoktur; kesin metinleri kendi tablosundadır
(`2026-12-21-v050-analiz-metinleri.md`, v050 dalı) ve v050 taşınırken (Görev 20) `Metinler`'e girer. Bu bölüm v0.3.1'den
kalan, `Metinler` kümelerine girmemiş metinleri listeler; karşılaştırma betiği `dis:` satırlarına bakmaz. Kalıntı
testinin izin listesindeki programcı hataları (`web/src/metin/kalinti.test.ts`) kullanıcıya görünmez, burada yoktur.

| Anahtar | Yer | TR (bugünkü, harfiyen) | EN taslak | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `dis:parse.bos_baslik` | sütun adı (Bilgiler, dosya, yapılandırma) · crates/core/src/io/parse.rs:235 | Sütun {harf} | (K2 b) Column {harf} | `{harf}` | **K2** |
| `dis:parse.yinelenen_baslik` | sütun adı · io/parse.rs:246 | {ad} ({n}) | {ad} ({n}) | `{ad}`, `{n}` | TR = EN |
| `dis:sonuc.atama_eki` | Atama başlıkları (çakışmada) · io/sonuc.rs:62-72 | {ad} (atama) ‖ {ad} (atama {n}) | {ad} (assignment) ‖ {ad} (assignment {n}) | `{ad}`, `{n}` | Taslak · okuyucu tanır · **K11** |
| `dis:sonuc.yok` | Denge raporu hücresi · io/sonuc.rs:47 | — | — | — | TR = EN |
| `dis:dosya_adi.sonuc` | indirilen sonuç dosyası · web/src/model/dosya-adi.ts:29-33 | equiset-sonuc-{ad}-{yıl}-{ay}-{gün}.xlsx ‖ -alfa-{α} eki (α ≠ 0,05) | equiset-result-{ad}-{yıl}-{ay}-{gün}.xlsx ‖ -alpha-{α} | `{ad}`, `{α}` | Taslak · **K11** |
| `dis:dosya_adi.sablon` | indirilen şablon · dosya-adi.ts:36-38 | equiset-ayarlar-{ad}.json | equiset-settings-{ad}.json | `{ad}` | Taslak · **K11** |
| `dis:dosya_adi.bos_ad` | temizlenmiş ad boşsa · dosya-adi.ts:17 | liste | list | — | Taslak · **K11** |
| `dis:ornek.dosya_adi` | Dosya, örnek kart · ui/OrnekKarti.tsx:11 | equiset-ornek.xlsx | equiset-sample.xlsx | — | Ad istekler §2'de verildi |
| `dis:ornek.icerik` | örnek tablo ve dosya · testdata/equiset-ornek-satirlar.json, testdata/equiset-ornek.xlsx | Türkçe başlık ve değerler | İngilizce başlık ve değerlerle ayrı, belirlenimci dosya (istekler §2) | — | Taslak yok |

### K2. Başlığı boş sütunun adı "Sütun {harf}"

Başlık hücresi boş ya da hatalıysa program sütuna "Sütun {harf}" adını verir (`io/parse.rs:233-241`). Ad yapılandırmaya
(`header`), şablona ve sonuç dosyasına girer; bugün dile bağlı değil, İngilizce ekranda da "Sütun C" görünür
(`uyari.hataliBaslik` iletisinde de).
- (a) **Türkçe kalsın** (bugünkü davranış). Değişiklik yok.
- (b) **Sürüm 3'te dile göre** ("Column {harf}"). Eski dosyaların yeniden üretimini etkilememesi için (spec §4.3 genel
  ilke) ad, ayrıştırmanın diline bağlanır: `bicim_surumu` 1–2 yapılandırmalarıyla ve v0.5.0 analizinin yeniden
  üretiminde "Sütun", sürüm 3'te dosyanın `dil` alanındaki dil. Aksi hâlde eski bir yapılandırmadaki "Sütun C" yeni
  ayrıştırmadaki "Column C" ile eşleşmez ve `SUTUN_YAPILANDIRMASI_UYUMSUZ` çıkar. Şablon eşleşmesi ("Sütun C" ↔
  "Column C") de iki adı tanımalıdır.
- Öneri: (a). Boş başlık seyrek bir durum; ad bir makine adı gibi davranır ve (b) yeniden üretim, şablon eşleşmesi ve
  testlerde iş çıkarır. İngilizce ekranda "Sütun C" anlaşılır kalır.

### K11. Dosya adları ve "(atama)" eki

Spec §9: sonuç dosyasının adı arayüzün dilinde kurulur; İngilizce karşılık bu tabloda. Öneri: yukarıdaki EN taslak
sütunu (`equiset-result-…`, `-alpha-0.01`, `equiset-settings-….json`, `list`). Atama sütunlarının çakışma eki
(" (atama)") dosyaya yazılır ve v0.5.0 analizi Atama başlıklarını başlıkla bulur; dile göre yazılırsa (Görev 13)
okuyucu iki dili tanımalıdır (K7'deki "okuyucu tanır" satırları gibi). Seçenek: ek her dilde " (atama)" kalır.
Öneri: dile göre (" (assignment)").

## 9. Terim sözlüğü

Başlangıç v050 sözlüğüdür (`2026-12-21-v050-analiz-metinleri.md`, "Terim sözlüğü"); v0.3 arayüzünün terimleri eklendi.
İngilizce sütun bugünkü taslaktan alındı; kesin sözlüğü proje sahibi verir. "Not" sütunundaki K10 maddeleri taslakta
birden çok biçimle geçen terimlerdir.

| Türkçe | English (taslak) | Not |
|---|---|---|
| bilgi (dengelenen sütun) | variable | v050 |
| seçenek | category | v050; Excel'deki "Düzey" sütunu bugün "Level" (K10) |
| seçenekli (sütun) / sayı (tür) | categorical / number | |
| kullanılamaz (tür) | unusable | |
| türü değiştir | change type | |
| dengelensin / dengelenir / dengelenmez | balance / balanced / not balanced | `bilgiler.dengelensinEtiketi`, `anahtarDurumu` |
| açık / kapalı (bilgi) | on / off | |
| her seçeneği gruplara orantılı dağıt (eski: "eşit dağıt", "birebir eşit dağıt") | distribute each category proportionally between the groups | v0.3.1 kararı (c) |
| orantılı dağıtıldı / orantılı dağıtılamadı | distributed proportionally / could not be distributed proportionally | APA Not'unda "Stratified allocation was not possible." (kesin) |
| tabaka, tabakalama | stratum (çoğulu strata), stratification | v050 |
| denge hassasiyeti (pₐ) | balance strictness (pₐ) | K10: hata iletilerinde "balance precision" |
| Bilgisi eksik kişiler | People with missing information | |
| Gruplara al / Gruplara alma | Include / Exclude | K10: `ESIK_ULASILAMAZ`'da «Do not assign» |
| eksik (değer) / Eksik (seçenek) | missing / Missing | Missing: donmuş ad (K7) |
| eksik göstergesi | missing indicator | |
| Diğer / Az kişili seçenekler | Other / Small categories | Other: donmuş ad (K7) |
| Atanmadı / Eksik veri / Rastgele seçilmedi | Not assigned / Missing data / Not randomly selected | okuyucu tanır (K7) |
| şablon; ayar dosyası | template; settings file | TR'de ikisi de geçiyor ("Ayarları şablon olarak kaydet", "Bu ayar dosyası …") |
| önceki çalışmanın ayarları | settings of a previous run | |
| başlangıç sayısı (tohum) | seed | v050 "tohum → seed" |
| kişileri tanıtan sütun (kimlik) | column identifying participants (ID) | |
| başlık satırı / sayfa | header row / sheet | |
| grup adı; grup etiketi (Ayrıntı) | group name; group label | |
| Deney / Kontrol (varsayılan ad) | Treatment / Control | K6 |
| deney grubu / kontrol grubu (rol) | treatment group / control group | K6, K10 |
| hüküm (Sonuç kartının başlığı: "Gruplar dengeli", "Bir bilgide küçük fark var") | verdict (iç terim; ekranda geçmez) | kılavuzda geçer |
| küçük fark / dengeli / ihmal edilebilir fark | small difference / balanced / negligible difference | |
| denge grafiği / Ayrıntılı grafik / Ayrıntılı denge raporu | balance chart / detailed chart / detailed balance report | |
| Denge raporu (sayfa) | Balance report | |
| standartlaştırılmış ortalama farkı (SMD) | standardized mean difference (SMD) | |
| anlamlılık düzeyi (α); anlamlı / anlamlı değil | significance level (α); significant / not significant | v050 |
| yeniden rastgeleleme | rerandomization | APA Not'u (kesin) |
| dengesizlik ölçütü (M) / eşik (a) / kabul olasılığı | imbalance criterion (M) / threshold (a) / acceptance probability | |
| çekim / deneme | draw / attempt | |
| ondalık ayırıcı; nokta / virgül | decimal separator; point / comma | |
| birleştir / ayrı tut | merge / keep separate | |
| Ayrıntı / Hata kodu | Details / Error code | |
| hesap motoru / hesaplama modülü | calculation engine / calculation module | |
| hata / yönlendirme (ileti sınıfı) | error / guidance (iç terim) | spec §7 |
| lisans | license | K10: Lisanslar penceresinin çerçevesinde "licence" |
| kilitli satır (Bilgiler'de açılamayan boş ya da herkeste aynı sütun; `model/durum.ts` `kilitNedeni`) | locked row (iç terim) | Ekranda terim geçmez, yalnız açıklaması görünür: `bilgiler.sabitSutunAciklamasi`, `bilgiler.bosSutunAciklamasi` |

## 10. Karşılaştırma (Step 3)

Betik depo dışında, geçicidir: `.superpowers/sdd/2026-12-24-v040-ingilizce/kanit/task12/` (`tablo.py`,
`ts-dok.mjs`). Yöntem:
- TS: `web/src/metin/tr.ts` ve `en.ts` Node ile yüklenir, nesne düzleştirilir; işlevler "Nasıl okunur"daki kuralla
  çağrılır.
- Rust: anahtar listesi `metin/mod.rs`'teki `metin_yapilari!` tanımından; sabit metinler ve kalıpların dize sabitleri
  `metin/tr.rs`'ten okunur. Ayrıca derlenmiş `metin::alanlar(&TR)` çıktısıyla (depo dışında küçük bir program)
  anahtar kümesi ve 170 anahtarın sabit metinleri denetlenir.
- İki yön: koddaki her anahtar tabloda tam bir kez ve TR metni harfiyen aynı; tablodaki her `core:`/`web:` anahtarı
  kodda var.

Sonuç (27 Aralık 2026, `596d531`): kodda 489 anahtar (core 170, web 319), tabloda 489 satır; yinelenen 0, tabloda olup
kodda olmayan 0, kodda olup tabloda olmayan 0, TR metni farklı 0; `alanlar()` denetimi 0 sorun. **Fark: 0.**

