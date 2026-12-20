# v0.3.1 tasarımı: tür ile dengeleme ayrımı, α ve Karar sütunu, bütün değişkenler APA tablosunda

Tarih: 16 Aralık 2026. Dal: `v031` (main'den). Kaynak istek: `docs/v031-istekler.md` §1–4.

## 1. Amaç ve gerekçe

Araştırmacı, atamada dengelemediği bilgileri de başlangıç özellikleri tablosunda raporlamak ister. Bugün
bu mümkün değil: Bilgiler adımında anahtarı kapatılan bilginin rolü `unused` oluyor. Çekirdek yalnızca
dengelenen bilgileri kodladığı için kapalı bilgi APA tablosuna girmiyor. Ayrıca rol alanı (`Role`) birbirinden bağımsız dört şeyi
tek değerde taşıyor: tür (sayı/seçenek), dengelenip dengelenmeyeceği, eşit dağıtım (tabaka) ve kimlik.

v0.3.1 bunları ayırır. APA tablosuna α'ya göre bir Karar sütunu ekler ve dengelenmeyen bilgileri de
tabloya alır. Atama bundan etkilenmez: aynı girdi, aynı ayarlar ve aynı başlangıç sayısı v0.3.0 ile aynı
grupları verir.

**Yayım:** v0.3.1 pilot bitmeden yayımlanmaz. Uygulama birinci katmanla (§4–§9) başlar. İkinci katman (§10)
pilot sonrası kesinleşir. Yayımlanırken kullanım kılavuzu yeni sürümün dosyasından yeniden üretilir
(`docs/surum-yayimlama.md`).

## 2. Hedefler, hedef dışı olanlar, başarısızlık sayılacaklar

**Hedefler**
- Yapılandırmada ve Parametreler'de tür, dengeleme, eşit dağıtım ve kimlik ayrı alanlarda tutulur.
- APA tablosu kimlik dışındaki bütün sayı ve seçenek sütunlarını içerir. Dengelenmeyenler dipnotla işaretlenir.
- APA tablosuna α'ya göre Karar sütunu gelir. α Sonuç ekranında seçilir.
- v0.1.0, v0.2.0 ve v0.3.0'ın sonuç dosyaları ve şablonları okunmaya devam eder.

**Hedef dışı**
- Atama algoritmasında, dengeleme ölçütünde ve tabakalamada değişiklik yok.
- Excel'deki Atama ve Denge raporu sayfaları ile denge grafiği değişmez. Grafik ve Denge raporu yalnızca
  dengelenen bilgileri göstermeye devam eder.
- İkinci katmandaki metinler (§10) bu turda kesinleşmez.

**Başarısızlık sayılacaklar**
- Aynı girdi, ayarlar ve başlangıç sayısıyla Atama sayfası, *M* ya da *a* v0.3.0'dan farklı çıkarsa.
- α değişince grupların yeniden oluşturulması gerekirse ya da atama değişirse.
- Eski bir sonuç dosyası ya da şablon okunamazsa ya da sessizce yanlış okunursa.
- Kapalı bir bilgi dengeleme ölçütüne, "Gruplara alma" yöntemindeki eksik denetimine ya da Denge raporu
  sayfasına sızarsa.

## 3. Yaklaşımlar

Üç yol değerlendirildi:

- **A. Rolü bölmek (seçilen, sadeleştirilmiş).** Üst düzeyde `kimlik_sutunu`, sütun başına `tur`,
  `dengelensin` ve `esit_dagit`. Kaydedilen yapı ekrandaki seçimlerle birebir örtüşür; eski rolün çevirisi
  tek fonksiyonda toplanır. Bedeli: Parametreler JSON'unun alan adları değişir, okuyucunun sürüme göre
  dallanması gerekir.
- **B. `role` alanını koruyup yanına `dengelensin` eklemek.** En küçük değişiklik. Ancak `role` hem türü hem
  kullanımı taşımayı sürdürür; `id`/`stratum`/`unused` ile `dengelensin` alanının anlamsız birleşimleri için
  ayrı kurallar gerekir.
- **C. Yeni rol değerleri** (`numeric_kapali` gibi). Değer sayısı katlanarak artar, tür yine ayrı değildir.

Proje sahibi A'yı seçti ve bir sadeleştirme ekledi: kimlik ve tabaka bir `kullanim` alanında
birleşmeyecek. Kimlik üst düzeyde tek alan olacak, tabaka ise sütun başına bir anahtar.

## 4. Veri modeli

### 4.1 Yapılandırma (`AllocationConfig`, Parametreler JSON'u)

- `kimlik_sutunu`: tek bir sütunun `index` değeri ya da `null`. Ekrandaki "Kişileri tanıtan sütun"
  seçimine karşılık gelir. Yapı gereği iki kimlik sütunu kaydedilemez.
- `columns[]` öğesi (`ColumnSpec`):
  - `index`, `header`, `merges`, `ondalik_ayirici`: bugünkü gibi.
  - `tur`: `sayi | secenek | kullanilamaz`.
  - `dengelensin`: `bool`.
  - `esit_dagit`: `bool`.
  - `role` kalkar.
- `alfa`: `"0.05" | "0.01" | "0.001"`; `p_a` ile aynı biçimde metin anahtarlı bir enum. Atamayı etkilemez,
  yalnızca APA tablolarını belirler (§6).
- Kimlik sütunu `columns[]` içinde kalır ve sayfadaki sırası korunur. Türü `kullanilamaz` ya da önerilen
  tür olabilir; kimlik olduğu için APA tablosuna girmez.

**Doğrulama kuralları** (`AllocationConfig::dogrula`). İhlalde `GECERSIZ_YAPILANDIRMA` döner:
- `esit_dagit` açıksa `tur = secenek` olmalı ve `dengelensin` açık olmalı.
- `tur = kullanilamaz` ise `dengelensin` kapalı olmalı.
- `kimlik_sutunu` olarak seçilen sütunda `dengelensin` ve `esit_dagit` kapalı olmalı.
- `kimlik_sutunu`, `columns[]` içinde bulunan bir `index` olmalı.

**Kodlama ve atama:** Çekirdek yalnızca `dengelensin = true` olan sütunları kodlar. Bunlar sayı ya da
seçenek, `esit_dagit` açıksa tabaka olarak kodlanır. Bugünkü `Numeric`/`Categorical`/`Stratum` davranışı
birebir aynen kalır. "Gruplara alma" (`ExcludeRows`) yönteminde eksik denetimi yalnızca dengelenen
sütunlara bakar; kapalı bilgideki boş hücre kişiyi dışarıda bırakmaz. Bu bugünkü davranıştır ve korunur.

**İç kullanım (uygulayıcıya bırakıldı):** `Role` enum'u çekirdek içinde kodlama için kalabilir ya da
kaldırılabilir. Kalırsa yalnızca yeni alanlardan türetilir, serileştirilmez.

### 4.2 Şablon (`Sablon`)

- `sablon_surumu: 2`.
- `kimlik_sutunu`: başlık metni ya da `null`.
- `sutunlar[]`: `baslik`, `tur`, `dengelensin`, `esit_dagit`, `birlestirmeler`, `ondalik_ayirici`.
  - Şablon modelinde `tur` "bilinmiyor" değerini alabilir (ör. `Option<Tur>`, JSON'da `null`). Yalnızca
    eski şablon çevirisinden çıkar. Eşleştirmede türü yeni dosyadan önerilir. Önerilen tür `kullanilamaz`
    da olabilir.
- `p_a`, `eksik`, `grup_etiketleri`: bugünkü gibi.
- `alfa`: son kullanılan α. Şablon içe aktarılınca Sonuç ekranındaki α'nın başlangıç değeri olur.
- `kimlik_sutunu` eşleştirmesi bugünkü kimlik çakışması kurallarıyla aynı davranır (`sablon/eslestir.rs`,
  `KimlikCakismasi`). Şablondaki kimlik başlığı dosyada bulunursa yeni dosyanın kimlik önerisi geri çekilir.
- **Tür anlaşmazlıklarının eşleştirmede çözümü (benim kararım):**
  - Şablonda tür "bilinmiyor" ya da `kullanilamaz` ise tür yeni dosyadan önerilir. Şablondaki
    `kullanilamaz` eski dosyanın özelliğidir; yeni dosyada sütun kullanılabilir olabilir.
  - Şablonda `sayi` ya da `secenek` varsa ve dosya da sütunu kullanılabilir buluyorsa şablonun türü geçerlidir.
    Bugünkü kural sürer: şablon `sayi` derken dosya sayı bulmuyorsa sütun "gözden geçirin" işaretlenir
    (`GozdenGecir`).
  - Şablonda `sayi` ya da `secenek` varsa ama dosya `kullanilamaz` öneriyorsa (ör. sütun artık boş ya da
    herkeste aynı), sütun `kullanilamaz` olur, `dengelensin` ve `esit_dagit` kapanır ve sütun "gözden
    geçirin" işaretlenir. Doğrulama kuralı bozulmaz.
- **`alfa` (benim kararım):** Şablon kaydedilirken Sonuç ekranında o an seçili olan α yazılır ("son
  kullanılan α"). Şablon Sonuç ekranından önce kaydedilirse yapılandırmadaki α yazılır; bu varsayılan
  olarak 0,05'tir.

### 4.3 Sürümler

- Sonuç dosyası biçimi: `BICIM_SURUMU` 1 → 2 (`io/sonuc.rs`).
- Şablon biçimi: `SABLON_SURUMU` 1 → 2 (`sablon/mod.rs`).
- Bu iki artış, α alanı ve rolün bölünmesi tek değişiklikte birleşir. Altın dosyalar tek seferde,
  proje sahibinin onayıyla yenilenir (§8).
- v0.3.0 bir v0.3.1 dosyasını açmaya çalışırsa mevcut `BICIM_SURUMU_YENI` / `SABLON_SURUMU_YENI`
  iletilerini verir.

## 5. Eski dosyaların okunması

Sürüm 1 dosyalar (v0.1.0, v0.2.0, v0.3.0 sonuç dosyaları ve şablonları) **tek bir çeviri fonksiyonundan**
geçer. Okuyucu `bicim_surumu` / `sablon_surumu` değerine bakıp sürüm 1 için eski yapıyı ayrıştırır, sonra
çevirir:

| Eski `role` | Yeni |
|---|---|
| `id` | `kimlik_sutunu` = bu sütun. Kendisi `dengelensin` kapalı, `esit_dagit` kapalı. |
| `numeric` | `tur = sayi`, `dengelensin` açık |
| `categorical` | `tur = secenek`, `dengelensin` açık |
| `stratum` | `tur = secenek`, `dengelensin` açık, `esit_dagit` açık |
| `unused` | `dengelensin` kapalı. Tür: şablonda "bilinmiyor" (eşleştirmede dosyadan önerilir); Parametreler okunurken `kullanilamaz` (aşağıya bakın) |

- Eski dosyalarda `alfa` = 0,05.
- Kimliğin tür değeri: şablonda "bilinmiyor", Parametreler okunurken `kullanilamaz`. Kimlik
  hiçbir hesaba girmediği için sonucu etkilemez.
- **Parametreler okunurken (Faz 4) `unused`:** önerinin dayanacağı bir dosya olmadığı için `tur = kullanilamaz`,
  `dengelensin` kapalı olur. Analiz için anlam aynıdır, çünkü sütun o atamaya girmemişti.
- **Sonuç xlsx'inden şablon okunurken:** `sablon_oku` bugün xlsx'i `parametreler_oku` ile okuyup
  `Sablon::yapilandirmadan` ile şablona çeviriyor. Sürüm 1 xlsx'te bu yol `unused`'ı `kullanilamaz` yapardı ve
  tür yeniden önerilmezdi. Bu yüzden şablon yolu, sürüm 1 için Parametreler sonucunu değil, eski yapıyı doğrudan
  şablona çeviren kendi modunu kullanır: `unused` → tür "bilinmiyor". Sürüm 2 xlsx'te yapılandırmanın türü
  şablona olduğu gibi geçer; `kullanilamaz` eşleştirmede yeniden önerilir (§4.2).
- **Birden fazla `id` içeren eski şablon:** bugün `sablon_oku` bunu zaten reddediyor ("Şablonda birden
  fazla kimlik sütunu var"). Bu kural sürüm 1 çevirisinde de korunur.

**Fikstürler:** `testdata/surumler/README.md` her yayımlanan sürüm için bir fikstür ister; bugün yalnızca
v0.1.0'ınki var. v0.2.0 ve v0.3.0 sonuç dosyaları kendi etiketlerinden (geçici `git worktree`) v0.1.0 ile
aynı yöntemle üretilir ve README'ye kaynak, üretim ve SHA-256 bilgileriyle eklenir. Bunlara ek olarak her
sürümün şablon JSON'u da konur (v0.2.0 ve v0.3.0 `sablon_yaz` çıktısı). Testler:
- Üç sonuç fikstürü `parametreler_oku` ile okunur, beklenen çeviriyle karşılaştırılır.
- v0.2.0 ve v0.3.0 sonuç xlsx'leri ve şablon JSON'ları `sablon_oku` ile okunur. `unused` sütunun türü
  eşleştirmede dosyadan önerilir; önerinin `kullanilamaz` çıktığı bir durum da sınanır (tarih sütunu
  ya da 20'den fazla farklı değerli metin).

## 6. α ve Karar sütunu

### 6.1 α seçimi

- **Yeri:** Sonuç ekranındaki APA bölümü, tablonun üstünde. Bölümlü seçim: "0,05 · 0,01 · 0,001";
  varsayılan 0,05. Gruplar adımında α yoktur (orada aynı üç sayıyı sunan *p*ₐ var; iki seçim karışır).
- **Etkisi:** α yalnızca APA tablolarını (ekran, kopyalama, Excel'deki "APA Tablo" ve "APA Table"
  sayfaları) değiştirir. Atama, *M*, *a*, Denge raporu ve grafik değişmez. α'yı değiştirmek grupların
  yeniden oluşturulmasını gerektirmez, "aynı dosya, farklı başlangıç sayısı" uyarısını da tetiklemez.
- **Excel:** İndirilen dosyanın APA sayfaları **indirme anındaki** α ile yazılır. Parametreler bu α'yı
  `alfa` alanında kaydeder. Belirlenimcilik kuralı α'yı da kapsar: aynı girdi, ayarlar, başlangıç sayısı,
  α ve sürüm bayt bayt aynı dosyayı verir.
- **Dosya adı (proje sahibi, 17 Aralık 2026):** α 0,05 değilse Excel dosyasının adına ek konur; ekte virgül değil
  nokta kullanılır.
  - 0,05 → `equiset-sonuc-<dosya>-<tarih>.xlsx` (bugünkü ad, değişmez);
  - 0,01 → `equiset-sonuc-<dosya>-<tarih>-alfa-0.01.xlsx`;
  - 0,001 → `equiset-sonuc-<dosya>-<tarih>-alfa-0.001.xlsx`.

  Adı tek bir işlev üretir; ekranda gösterilen ad da oradan gelir. Şablonun (JSON) adı değişmez.
- **Şablon:** son kullanılan α saklanır (§4.2). Aynı dosyayla çalışırken seçilen α, gruplar yeniden
  oluşturulunca ve sayfa ya da başlık satırı değişince korunur; şablon yüklenince şablonun α'sı geçerli olur; yeni
  dosya 0,05 ile başlar (Görev 10'da uygulandı).
- **Uygulama yolu (benim kararım, değiştirilebilir):** Bugün `finish()` sonuç dosyasını ve üç APA biçimini
  bir kez üretiyor; atayıcı tüketiliyor (`crates/wasm/src/ic.rs`). Önerim, `finish()`'in üç α için üç
  xlsx ve 3 α × 3 biçim APA tablosu döndürmesi. Ekran ve indirme seçili α'nınkini kullanır. Worker'da
  durum tutulmaz, yeni mesaj gerekmez. Bedeli: bitişte iki fazladan `sonuc_yaz` çağrısı ve belleğe üç dosya.
  1.000 kişilik dosyada süre ölçülüp kaydedilir. Yük kabul edilemezse alternatif şudur:
  `AllocationResult` worker'da tutulur ve α değişince yalnızca APA sayfaları ile xlsx yeniden yazılır.
- **Test:** Üç α ile üretilen üç dosyada Atama ve Denge raporu sayfaları aynıdır. Parametreler'de fark
  yalnızca `alfa` alanındadır. Ayrıca tarayıcı ile yerel çekirdek arasındaki bayt eşitliği testi α = 0,01
  ile de koşar.

### 6.2 Karar sütunu

- **Yeri:** Test ile *p* arasında.
- **Başlık:** "Karar (*α* = .05)". Sayı, tablonun biçimine uyar: Türkçe virgüllüde ",05", Türkçe
  noktalıda ve İngilizcede ".05" (İngilizce başlık metni §10'da).
- **Hücre:** testin ve *p*'nin bulunduğu satırda dolu.
  - *p* < α → "anlamlı" yer tutucusu; *p* ≥ α → "anlamlı değil" yer tutucusu.
  - *p* tanımsızsa "—".
  - Testi olmayan satırlar boş kalır: seçeneklerin düzey satırları ve "Eksik, *n* (%)" satırı (bugün bu
    satırda *p* hücresi boş).
  - Kesin ifade pilot sonrası (§10). Karşılaştırma yuvarlanmış *p* ile değil, ham *p* ile yapılır.
  - **Tutarlılık (proje sahibi kararı):** Ham *p* α'dan küçükken üç ondalıklı *p* metni α'ya eşit
    görünüyorsa (ör. ",050"), o satırın *p*'si dört ondalıkla yazılır (",0496"). Gerekirse α'dan ayrışana
    kadar ondalık artırılır, en çok 6. Altı ondalıkta da eşit görünüyorsa APA'nın eşitsizlik biçimi
    kullanılır: ham *p* < α ise "< ,05" (İngilizcede ve Türkçe noktalıda "< .05"). Ters yönde, yani ham *p* ≥ α iken metnin α'dan küçük görünmesinde
    de aynı kural geçerlidir; üç ondalıkta bu durum oluşmaz, ama kural genel yazılır. Yalnızca APA
    tablosu etkilenir.
- **Çekirdek üretir:** Karar hücreleri de APA modelinin (`apa/tablo.rs`) parçasıdır. Excel yazıcısı ve
  arayüz bu tek modeli çizer.

## 7. Bütün değişkenler APA tablosunda

### 7.1 Kapsam

APA tablosuna giren sütunlar: kimlik sütunu olmayan ve `tur` değeri `sayi` ya da `secenek` olan her sütun.
`dengelensin` açık ya da kapalı fark etmez. `tur = kullanilamaz` olan sütunlar, anahtarın durumundan
bağımsız olarak girmez.

**`kullanilamaz` önerisi** (`schema/suggest.rs`, bugün `Unused` önerilen dört durum): boş sütun (n = 0),
herkeste aynı sütun (d = 1 ve boş hücre yok), tarih sütunu, 20'den fazla farklı değerli sütun. Dolayısıyla
boş ve sabit sütunlar APA tablosuna girmez (`docs/v031-istekler.md` §3 ile uyumlu).
**Tek dolu değer + boş hücre (proje sahibi, 17 Aralık 2026):** d = 1 olup boş hücre de içeren sütun sabit
sayılmaz; `secenek` önerilir, kapalı başlar, kilitlenmez ve kapalıyken APA tablosuna girer ("Eksik" ayrı
seçenek olur). Gerçek dosyalarda bu çoğu zaman ikili bir bilgidir (Evet / boş); boş hücrelerin "Eksik" mi
"Hayır" mı sayılacağı pilot sonrası kararıdır (`docs/v031-istekler.md`).

**`kullanilamaz` önerilen sütunun açılması (proje sahibi kararı: B).**
- Boş ve herkeste aynı sütunlar Bilgiler'de kilitlidir. Herkeste aynı sütunlar bugün de kilitli
  (`sabitMi`); boş sütunlar da artık aynı şekilde kilitlenir.
- Tarih ve 20'den fazla farklı değerli sütunlar açılabilir. Açıkken `tur = secenek` olur, kapatılınca
  `kullanilamaz`'a döner. Bu sütunlar yalnızca dengelenirken APA tablosuna girer. Tür bilgisi, sütunun
  şemadaki önerisinden (`suggested`) türetilir; ayrı bir alan gerekmez.
- **Seçenek sayısı uyarısı:** Böyle bir sütun açıkken satırın altında seçenek sayısı ve bunun dengeyi
  zayıflatabileceği görünür. Bugünkü `COK_DUZEYLI` uyarısı bunu karşılamıyor (kaynaktan doğrulandı):
  - Yalnızca 20'den fazla farklı değeri olan, en az bir metin hücresi içeren ve her satırı farklı olmayan
    (d < n) sütunlarda üretiliyor (`schema/suggest.rs:266-272`). Tarih sütunlarında, her satırı farklı
    sütunlarda ve başında sıfır olan sayı sütunlarında hiç çıkmıyor.
  - Çıktığı yerde anahtarın durumundan bağımsız, her zaman görünüyor (`Bilgiler.tsx`, `gosterilenUyarilar`).
    Metni de dengeye etkiden söz etmiyor (`hatalar.ts`, `COK_DUZEYLI`).

  Tasarım: `kullanilamaz` önerilen bir sütun (tarih ya da 20'den fazla farklı değerli) açıldığında satırın
  altına bir bilgi satırı gelir. Satır seçenek sayısını (`ColumnSchema.distinct`, birleştirmelerden sonra
  kalan sayı) ve dengeye etkisini söyler. Sütun kapalıyken bu satır görünmez. Açıkken aynı sütunun
  `COK_DUZEYLI` uyarısı yinelenmez; kapalıyken bugünkü gibi görünür. Metin pilot sonrası (§10/9).
  Her satırı farklı bir sütun (ör. ad soyad) açılırsa kukla sayısı 200 sınırını aşabilir; bugünkü
  `MATRIS_COK_BUYUK` / sütun sınırı hatası geçerli kalır.

**Kapalı sütunlarda okuma sorunları (benim kararım).** Kapalı bilgi atamayı hiçbir şekilde etkilememeli ve
v0.3.0'da çalışan bir dosya v0.3.1'de de çalışmalı:
- Kapalı bir `sayi` sütununda sayı olmayan hücreler eksik sayılır. Uyarı olarak bugünkü
  `SAYI_OLMAYAN_DEGER` kullanılır; Uyarılar listesine girer.
- **Ondalık ayırıcısı belirsiz ya da çelişkili kapalı `sayi` sütunu (proje sahibi kararı).** Bu durumlar
  `ONDALIK_AYIRICI_BELIRSIZ` ve `ONDALIK_AYIRICI_CELISKI` kodlarıyla gelir. Bilgiler'de satırın altında
  açık sütundakiyle aynı denetim gösterilir: belirsizlikte ondalık sorusu (`AyiriciSorusu`), çelişkide hata
  kutusu ve ayırıcı seçimi. Kullanıcı orada cevaplayabilir; bugün bu denetimler yalnızca açık sayı
  sütununda çiziliyor (`Bilgiler.tsx`, `sayisalAcik`).
  - Cevaplanırsa seçilen ayırıcı `ondalik_ayirici`'ye yazılır ve sütun APA tablosuna girer. Çelişkide
    seçilen ayırıcıya uymayan hücreler sayı olmayan değer sayılır (eksik + `SAYI_OLMAYAN_DEGER`).
  - Cevaplanmazsa sütun atamayı durdurmaz, APA tablosuna girmez ve bunu söyleyen yeni bir uyarı eklenir.
  - Kapalı sütun için Devam kilitlenmez. Açık sütundaki bugünkü kilit kuralı değişmez.

**Veri özetleri ve okuma uyarıları (benim kararım).** `ozet.rs` `veri_ozetleri` ve `rerand.rs`
`okuma_uyarilari` bugün `role != Unused` süzgecini kullanıyor; bu süzgece kimlik sütunu da giriyor. Yeni
kural: "kullanılan sütun" = kimlik sütunu + APA tablosuna giren her sütun. APA sayıları kapalı sütunlara da
dayandığı için bu sütunların özetleri de dosyada olmalı. Bu, Parametreler'deki `veri_ozeti_*` satırlarını
ve toplam özeti v0.3.0'a göre değiştirir; §8'deki beklenen farklar listesine eklendi.

### 7.2 Hesap

- Kapalı bilgiler, dengelenen bilgilerle **aynı betimleyici fonksiyonlardan** geçer: `sayisal_ozet`,
  `sayisal_karsilastir`, `duzey_satiri`, `kategorik_test`. Atama ölçütüne girmezler.
- Rapor iki kısma ayrılır:
  - Denge raporu (Excel sayfası, ekrandaki ayrıntılı tablo, grafik): yalnızca dengelenen bilgiler;
    bugünkü gibi.
  - APA tablosu: dengelenenler ile kapalı bilgiler birlikte.
- Kapalı bilgilerin satırlarının nasıl tutulacağı (ayrı bir liste ya da satıra bir işaret) uygulayıcıya
  bırakıldı. Tek koşul, Denge raporu sayfasının ve grafiğin değişmemesi.
- **Permütasyon akışı:** Büyük seçenek tablolarında permütasyonlu test aynı üreteç akışından
  (`Akis::Permutasyon`) çekiyor. Kapalı bilgilerin testleri, dengelenen bilgilerin hepsinden **sonra**
  çekilir. Böylece dengelenen bilgilerin *p* değerleri v0.3.0 ile bit düzeyinde aynı kalır; bunun testi
  yazılır.
  - **Değişti (proje sahibi kararı, 18 Aralık 2026; plan Görev 19).** Kapalı bilgiler artık ortak bir
    akıştan sırayla çekmez; her kapalı bilginin kendi akışı vardır. Gerekçe: ortak akışta permütasyonlu
    bir kapalı sütunu gizlemek, ondan sonra gelen kapalı bilgilerin *p* değerlerini değiştiriyordu.
  - **Dengelenen bilgiler değişmez:** akış `Akis::Permutasyon` (2), çekim sırası değişken sırası. *p*
    değerleri v0.3.0 ile bit düzeyinde aynıdır.
  - **Kapalı bilgilerin türetme yöntemi:** her kapalı sütun için ayrı bir ChaCha20 üreteci kurulur.
    - Anahtar, öteki akışlardakiyle aynıdır: tohumun küçük-endian 8 baytı + 24 sıfır bayt.
    - Akış numarası (`set_stream`) `(4 << 32) | index` olur. Üst 32 bit yeni taban `Akis::Kapali = 4`'tür.
      Alt 32 bit sütunun dosyadaki özgün numarasıdır (`ColumnSpec::index`, `u32`).
    - Kod: `rng::kapali_akisi(index)` ve `rng::kapali_uretec(tohum, index)`.
    - Sütunun permütasyonları yalnızca bu üreteçten çeker; her sütun üretecin başından başlar. Akış,
      tablodaki sıraya, başka kapalı sütunların varlığına ve "APA tablosunda göster" seçimine bağlı
      değildir.
  - **Ayrıklık:** akış numaraları birbiriyle çakışmaz.
    - Bugünkü akışlar `Akis::Cekim` (0), `Akis::EsitlikBozma` (1) ve `Akis::Permutasyon` (2).
    - v0.5.0 için ayrılmış `Akis::AnalizTohumu` (3).
    - v0.5.0 analiz akışları `(1 << 32) | i` ve `(2 << 32) | i`. Bunlar türetilmiş analiz tohumunda
      kurulur; akış numaraları da ayrıktır, çünkü kapalı akışların üst 32 biti 4'tür.
    - Bunu `rng.rs`'teki `akis_numaralari_birbirinden_farkli` testi denetler.
  - **Altın dosyalar:** kapalı permütasyonlu satırların *p* değerleri (ve onlara bağlı Karar) değişebilir.
    Yenileme pilot sonrası, onayla, tek seferde yapılır. O zamana kadar altın testi APA sayfalarında
    yalnızca kapalı bilgilerin değişken satırlarındaki *p* ve Karar hücrelerini atlar
    (`KAPALI_AKIS_GECIS`, `crates/core/tests/altin.rs`).
- **Seçeneklerin kodlanması:** Kapalı bir seçenek bilgisinin seçenekleri, birleştirmeler (`merges`) dahil,
  dengelenen seçeneklerle aynı kuralla (`build_levels`) kurulur.
- **Kapalı seçeneklerin "Diğer" birleştirmesi (proje sahibi kararı):** Kapalı bir `secenek` sütununda
  varsayılan "birleştirme yok"tur; APA tablosu bütün seçenekleri gösterir. Gerekçe: birleştirme dengeleme
  ölçütünün kararlılığı için gerekiyor; kapalı sütun ölçüte girmiyor; seyrek hücrelerde testler zaten
  Fisher'a ya da permütasyona geçiyor.
  - İstisna: kullanıcı sütun açıkken "Diğer" birleştirmesini **kendisi** seçtiyse bu seçim, anahtar
    kapatılınca da korunur ve `merges`'e yazılır.
  - Programın varsayılan önerisi (`rare_merge`, açılışta `digerBirlestir` olarak gelir) kendi seçim
    sayılmaz. Arayüz durumu bu ikisini ayırmalıdır (ör. "kullanıcı dokundu" bilgisi).
  - Şablondan gelen birleştirmeler kayıtlı bir seçimdir; kapalı sütunda da korunur.
  - Bugün `web/src/model/yapilandirma.ts` kapalı her sütun için `merges: []` yazıyor; yalnızca yukarıdaki
    istisna için değişir.
- **Satır sırası:** Bütün değişkenler sütunların dosyadaki sırasıyla gelir. Dengelenen bilgilerin bugünkü
  sırası, tabakaların yeri dahil, değişmez; kapalılar dosyadaki yerlerine göre araya girer. Bugünkü
  sıranın tam olarak ne olduğunu uygulayıcı `encode/matrix.rs` ve `apa/tablo.rs`'den doğrular. Kural
  "dengelenenlerin göreli sırası değişmez".

### 7.3 Eksik değerler (proje sahibi kararı: A, ekleriyle)

Kapalı bilgilerde, dengelenen bilgilerde bugün geçerli olan kural aynen uygulanır. Bugünkü kural
kaynaktan doğrulandı:

- **Sayı:** *M* (*SD*) yalnızca dolu hücrelerden hesaplanır (`balance.rs`, `denge_raporu`). Altına girintili
  bir "Eksik, *n* (%)" satırı **yalnızca o sütunda en az bir boş hücre varsa** eklenir. Dengelenen bilgide
  bu, `matrix.rs:370` `has_missing` koşuludur. Satırın yüzde paydası gruptaki herkestir; satırın kendi 2×2
  testi ve SMD'si vardır. APA tablosunda bu satırın Test, *p* ve Karar hücreleri boştur.
- **Seçenek:** Boş hücre, sütunda varsa en sona "Eksik" adlı bir seçenek olarak eklenir (`encode/levels.rs:67`,
  `DUZEY_EKSIK`, "Diğer" ve "Eksik" en sonda). Bu seçenek χ²/Fisher/permütasyon testine öteki seçeneklerle
  birlikte girer (düzey sayısı *L*, "Eksik" dahil). Yüzdelerin paydası gruptaki herkestir, eksikler
  dahil (`balance.rs`, `duzey_satiri`).
- **Kapalı bilgilerde fark:** Dengelenen bilgide "Gruplara alma" yöntemi seçiliyse eksik kalmaz. Kapalı
  bilgide iki yöntemde de eksik kalabilir; kural her iki yöntemde de aynıdır.
- **Not satırı:** Tablodaki herhangi bir bilgide eksik varsa Not'a tek bir genel cümle eklenir: özetlerin
  verisi olan kişilerle hesaplandığını söyler. Metin yer tutucudur (§10).

### 7.4 Dipnot

- Dengelemede kullanılmayan değişkenler, adlarının yanında üst simge "b" ile işaretlenir. Tabaka dipnotu
  "a" olarak kalır. Tabaka dipnotu yoksa kapalı bilgilerin dipnotu yine "b" mi olsun yoksa "a"'ya mı
  kaysın, uygulayıcının kararı. Önerim: harf sırası kesintisiz olsun, yani ilk görünen dipnot "a" olsun.
- **Harf sırası (proje sahibi, 18 Aralık 2026):** harfler tabloda ilk geçiş sırasıyla verilir. Eşit dağıtılan bir
  bilgi ile kapalı bilgilerin birlikte olduğu bir birim testi bunu gösterir. Kullanım kılavuzu "a"yı eşit
  dağıtımla tanımlamaz; "harfler tablodaki sıraya göre verilir" der (Görev 14).
- Dipnot metni yer tutucudur: "Bu değişkenler dengelemede kullanılmamıştır." / "These variables were not
  used for balancing." (§10).
- Satır dipnotu mu, ayrı bir blok mu: pilot sonrası (§10). Şimdilik satır dipnotu uygulanır.

### 7.5 Not satırı

- Bugünkü cümle (`tablo.rs:352`: "*p* değerleri betimleyicidir; denge için SMD'ye bakılmalıdır"), Karar
  açıklaması (§2 istekleri) ve CONSORT cümlesi **tek cümlede birleşir**. Okur aynı uyarıyı üç kez
  okumamalı. Metin pilot sonrası (§10). Şimdilik bugünkü cümle ile Karar cümlesinin yer tutucusu yan yana durur.
- **İçerik şartı (proje sahibi):** Birleşik cümle şunları söylemeli:
  - *p* değerleri betimleyicidir; denge SMD ile değerlendirilir. CONSORT, randomize çalışmalarda başlangıç
    farklarına anlamlılık testi önermez.
  - Dengelenen bilgilerde *p* değerleri tasarım gereği yüksektir (yeniden rastgeleleme dengeli atamaları
    seçer).
  - Dengelemede kullanılmayan bilgilerde öyle değildir: gruplar arasında gerçek bir fark olmasa da yaklaşık
    α oranında "anlamlı" sonuç beklenir.

## 8. Altın dosyalar, R doğrulaması, testler

- **Altın dosyalar:** Tek seferde, proje sahibinin onayıyla yenilenir. Beklenen farklar:
  - Parametreler JSON'u: `bicim_surumu`, sütun alanları, `kimlik_sutunu`, `alfa`; kapalı sütunlar eklendiği
    için `veri_ozeti_*` satırları ve toplam özet; kapalı sütunların okuma uyarıları.
  - APA sayfaları: Karar sütunu, kapalı bilgiler, Not ve dipnot.
  - `xlsx_sha256`.

  Atama ve Denge raporu sayfalarında, *M*'de ya da *a*'da fark çıkarsa dur ve proje sahibine bildir.
- **R doğrulaması:** R betikleri Parametreler'i okumaz; `crates/core/examples/dogrulama_girdileri.rs`'nin
  ürettiği CSV'leri okur. `denge.R`'ye kapalı bir sayı bilgisi ve kapalı bir seçenek bilgisi eklenir;
  ikisinde de boş hücre olur. Böylece kapalı bilgilerin özetleri ve testleri R ile 1e-9 toleransla
  doğrulanır. Girdiler değiştiği için CI'daki R işi tetiklenir.
- **Parametreler'i ve rolü okuyan her yer güncellenir:**
  - Çekirdek:
    - Parametreler okuyucusu `io/parametreler.rs` `parametreler_oku`. Faz 4 de bunu kullanacak; Faz 4'ün
      kendi okuyucusu henüz yok.
    - `sablon/{mod,oku,eslestir}.rs`, `encode/matrix.rs`, `balance.rs`, `apa/tablo.rs`.
    - `schema/suggest.rs` (öneri `tur` döndürür), `io/sonuc.rs`, `ozet.rs`, `rerand.rs`, `config.rs`, `lib.rs`.
    - `examples/{dogrulama_girdileri,performans,yeniden_uret}.rs`.
    - `crates/core/tests/` altındaki ilgili dosyalar ve `crates/wasm/tests/`.
  - Arayüz:
    - `web/src/model/{yapilandirma,durum,sonuc,sayi-olmayan}.ts`.
    - Bilgiler, Dosya, Gruplar ve Sonuç ekranları.
    - ts-rs ile üretilen tipler (`web/src/tipler/cekirdek/`, CI güncelliği denetliyor).
    - `web/e2e/` testleri ve `web/kilavuz/` araçları.
- **Arayüz eşlemesi:** Bilgiler adımındaki anahtar `dengelensin`'i, "türü değiştir" `tur`'u (sayi ↔ secenek),
  "eşit dağıt" kutusu `esit_dagit`'i, "Kişileri tanıtan sütun" `kimlik_sutunu`'nu yazar. Ekranın görünüşü
  bu turda değişmez; istisnalar boş sütunların kilitlenmesi ve çok seçenekli sütun bilgi satırıdır (§7.1).
  Kapalı bir bilginin türü bundan sonra kaybolmaz: anahtarı kapatıp açmak türü korur. `kullanilamaz`
  önerilen sütunlar bunun dışındadır, kapatılınca `kullanilamaz`'a dönerler.
- **Yeni testler (özet):**
  - Doğrulama kuralları.
  - Eski çeviri tablosunun her satırı ve fikstürler.
  - Kapalı bilgide boşluklu ve boşluksuz sayı ile seçenek (Eksik satırı ya da seçeneği yalnızca boşluk
    varsa çıkar).
  - "Gruplara alma" yönteminde kapalı bilgideki boşluk kişiyi dışarıda bırakmaz.
  - `kullanilamaz` sütun anahtar açık olamaz ve tabloya girmez.
  - Kimlik sütunu tabloya girmez.
  - Karar sınırı (ham *p* ile).
  - α'nın atamayı değiştirmediği.
  - Dengelenen *p*'lerin v0.3.0 ile bit eşitliği.
  - e2e: α değişince tablo ve indirilen dosyanın değişmesi, grupların değişmemesi.

## 9. Kullanım kılavuzu ve yayım

- v0.3.1 yayımlanırken kılavuz yeni sürümün dosyasından yeniden üretilir. `metinler.json`'daki SHA,
  Release'teki SHA ile aynı olur (`docs/surum-yayimlama.md`).
- Sonuç ekranındaki α seçimi ve Karar sütunu için kılavuza kısa bir bölüm eklenir. Metni ikinci katmanın
  metinleri kesinleşince yazılır.
- **"Sayfa düzeni kararlı değil" iletisi (proje sahibi isteği, 17 Aralık 2026).** Kılavuz yeniden üretilirken
  Typst yerleşimi kararlı hâle getiremezse üretim zaten durur (`web/kilavuz/typst-derle.ts`), ama ileti yalnızca
  Typst'in uyarısını yineler. İleti Türkçe olur ve şunları söyler:
  - kararsızlığın hangi bölümde ya da sayfada olduğu;
  - ne yapılacağı: ör. ilgili paragrafı kısaltmak ya da görselin genişliğini değiştirmek.
  Yer ölçümle bulunur, tahmin edilmez; tek bir yere indirilemiyorsa ileti bulunan en dar aralığı verir ve
  bunun bir aralık olduğunu söyler. Typst'in özgün uyarısı iletinin sonunda kalır. Bu iş sürüm yayımlanmadan,
  kılavuzun yeniden üretilmesinden önce biter.

## 10. Pilot sonrası kesinleşecekler (ikinci katman, yalnızca taslak)

Bu maddeler pilot geri bildirimiyle kesinleşir. Uygulamada yer tutucu metinlerle başlanır; her yer tutucu
tek bir sabitte durur ki sonradan tek yerden değişsin.

1. **Karar hücresinin ifadesi.** Taslak: "Fark anlamlı değil" / "Fark anlamlı"; İngilizce "Not significant" /
   "Significant". Başlığın İngilizcesi: "Decision (*α* = .05)".
2. **Ort./SS mi, *M*/*SD* mi** (Türkçe tabloda).
3. **",73" yazımı** (Türkçe virgüllü tabloda baştaki sıfırın atılması).
4. **Birleşik Not cümlesi** (§7.5'teki içerik şartıyla).
   - Proje sahibi, 18 Aralık 2026: "*p* değerleri tasarım gereği yüksektir" fazla kesin. Kesin metinde
     "yükselme eğilimindedir" gibi bir ifade kullanılır (bugünkü yer tutucu: `crates/core/src/apa/metinler.rs`
     `NOT_KARAR_TR` ve İngilizce karşılığı). §7.5'teki içerik şartı da bu yumuşatmayla okunur.
5. **Eksik veri Not cümlesi** (§7.3). Taslak: "Özetler, ilgili bilgisi olan katılımcılarla hesaplanmıştır."
6. **Kapalı bilgilerin gösterimi:** her satırda "b" dipnotu mu, yoksa tablonun altında "Dengelemede
   kullanılmayan değişkenler" ara başlığıyla ayrı bir blok mu? Kapalı bilgi çoksa ayrı blok daha kolay
   okunur. Şimdilik dipnotlu hâl uygulanır. Dipnot metni de buraya bağlı.
7. **Ekran içi açıklamalar** (`docs/v031-istekler.md` §4.1–4.4):
   - Anahtarın görünür açıklaması (§4.1). Kapalı bilgilerin APA tablosuna "dengelemede kullanılmadı"
     işaretiyle girdiği bu sürümle doğru olur; metin buna göre kesinleşir.
   - "türü değiştir" açıklaması (§4.2).
   - "Her seçeneği gruplara birebir eşit dağıt" açıklaması (§4.3).
   - Okunabilirlik önerileri (§4.4).
8. **"Her seçeneği gruplara birebir eşit dağıt" için yeni ifade.** v0.4.0'dan buraya çekildi
   (`docs/v040-istekler.md` §3). Çekirdek her tabakayı grup büyüklükleriyle orantılı böler; aday ifade
   "Bu bilgiye göre gruplara aynı oranda dağıt" ya da "Her seçeneği gruplara orantılı paylaştır".
   `TABAKALAMA_KAPALI` gibi iletilerdeki "birebir eşit" ifadeleri de birlikte gözden geçirilir.
   `docs/v040-istekler.md`'ye taşındığını gösteren bir not düşülür.
9. **Çok seçenekli sütun açıldığında çıkan bilgi satırı** (§7.1). Taslak: "“{sütun}” {n} farklı seçenek
   içeriyor. Bu kadar çok seçenek, öteki bilgilerin dengesini zayıflatabilir; az kişili seçenekleri
   birleştirmeyi düşünün." `COK_DUZEYLI` metni de birlikte gözden geçirilir.

10. **Kimlik benzeri sütunun neden satırı** (§13). Taslak: "Kimlik numarasına benzediği için tabloya
    alınmadı." Aynı ya da benzer metin, sütunun neden kapalı başladığını da söyler.
    - Not (proje sahibi, 19 Aralık 2026): Görev 20'nin kuralı yalnızca kimlik sütunlarını değil, değerleri her
      kişide farklı olan her seçenek sütununu yakalar. Kesin metin şu iki duruma da uymalı: "100 satırda 2 dolu
      hücre" ve "4 kişi, 4 sınıf". Örnek yön: "Bu sütundaki her değer yalnızca bir kişide geçiyor; tabloda
      gösterilirse kişiler tanınabilir." Bu yan etki gizlilik gerekçesiyle tutarlı olduğu için kabul edildi.

## 11. Uygulayıcıya bırakılanlar

- `Role`'ün çekirdek içinde kalıp kalmayacağı (§4.1).
- Kapalı bilgi satırlarının rapor modelinde nasıl tutulacağı, koşullarıyla (§7.2).
- Tabaka dipnotu yokken kapalı dipnotun harfi (§7.4, önerim: kesintisiz harf sırası).
- α için üç dosyayı önceden üretme ya da sonucu worker'da tutma (§6.1). Önerim önceden üretmek; süre
  ölçümüne bağlı.


## 12. Üçüncü taraf lisansları (proje sahibi isteği, 17 Aralık 2026)

Gerekçe: MIT, BSD ve Apache-2.0 lisansları, dağıtılan kopyada telif bildirimlerinin de bulunmasını ister.
Yayımlanan v0.3.0 HTML'inde düz metin aramasında böyle bir bildirim bulunamadı.

İstenen:

- Dağıtılan HTML'e giren bütün paketlerin telif bildirimleri, uygulamanın içinde bir "Lisanslar"
  bağlantısıyla gösterilir.
- Aynı metin Release'e ayrı bir dosya olarak eklenir.
- Bildirimler bağımlılıklardan otomatik üretilir; CI'da eksik bildirim varsa derleme durur.
- Aynı lisans metnini taşıyan paketler gruplanır: her lisans metni bir kez yazılır, altında onu kullanan
  paketler listelenir. Pakete özgü telif satırları ayrı kalır.
- HTML boyutundaki artış ve `check-dist` bütçesine göre durum raporlanır (uyarı 4 MiB, sınır 5 MiB).
- Lisans metni HTML'e düz veri olarak gömülür; CSS'e ya da kaynak gibi yorumlanabilecek bir öğeye girmez.
  Penceredeki adresler tıklanabilir bağlantı değildir, düz metin kalır. `check-dist`'in dış kaynak denetimi
  değiştirilmeden geçer.

Tasarım önerileri (uygulayıcıyı bağlar; proje sahibi değiştirebilir):

- **Kapsam:** WASM'a derlenen crate'ler (`wasm32-unknown-unknown`, yalnızca normal bağımlılıklar; tam
  küme `Cargo.lock`'tan), Rust standart kitaplığı ve arayüz paketine gerçekten giren npm paketleri (derleyicinin
  modül listesinden, `package.json`'dan değil). Derleme aracı olup çıktısı HTML'e giren paketler de kapsamdadır:
  Tailwind CSS (temel stiller), wasm-bindgen'in ürettiği JS, derleyicinin eklediği yardımcı kod. Çıktısı
  HTML'e girmeyen geliştirme paketleri girmez.
- **İçerik:** paket adı, sürüm, lisans ve paketin kendi lisans dosyasının metni; Apache-2.0 paketlerinde varsa
  `NOTICE` dosyası da. Gruplamada yalnızca telif satırları ve boşluk/satır sonu farkları ayrılır; metni başka
  bir yerde farklı olan lisans ayrı grup olur, farkı sessizce silinmez.
- **Gömme:** metin betik içinde bir dize olarak durur ve ekrana metin düğümü olarak yazılır (`innerHTML` yok).
  İçinde `</script>`, `<link` ya da `<style` geçse de HTML bozulmaz ve `check-dist` yanlış alarm vermez.
  Seçenekli lisanslarda (ör. "MIT OR Apache-2.0") MIT varsa MIT seçilir. Lisans metinleri çevrilmez;
  ekranın Türkçe bir başlığı ve bir açıklama cümlesi olur.
- **Eksik bildirim:** paketin lisans dosyası yoksa ya da lisansı izinli listede değilse üretim, paketin adını
  vererek durur. Elle eklenen bildirimler depoda paket adı, sürüm ve gerekçeyle ayrı bir listede durur;
  kullanılmayan kayıt da hatadır.
- **Belirlenimcilik ve ağ:** metin yalnızca yerel bağımlılık kaynaklarından, sabit sırayla üretilir; ağa
  çıkılmaz. Uygulamadaki metin ile ayrı dosya bayt bayt aynıdır.
- **Dosya:** `equiset-v<sürüm>-ucuncu-taraf-lisanslari.txt`; CI yapıtına girer, `docs/surum-yayimlama.md`'deki
  Release adımlarına eklenir.

## 13. KARAR VERİLDİ: kimlik benzeri sayı sütunlarının APA tablosuna girmesi (18 Aralık 2026)

**Karar (proje sahibi, 18 Aralık 2026): A**, şu ayrıntılarla (uygulama: plan Görev 18):
- **Kutu:** "APA tablosunda göster", yalnızca kapalı satırlarda. Açık (dengelenen) bilgiler her zaman
  tablodadır; kimlik sütunu hiçbir zaman.
- **Kimlik benzeri kuralı (temkinli):** bütün dolu hücreler ondalıksız, hepsi birbirinden farklı ve her biri en az
  **9 basamaklı** (TC kimlik, telefon, uzun öğrenci numaraları). Başında sıfır olan değerlerde sıfır da
  basamak sayılır ("0532…" 11 basamak). Gelir gibi 5–6 basamaklı gerçek miktarlar yakalanmaz. Gerekçe:
  "Bilgiyi tablodan sessizce düşürmek, tabloda görünen gereksiz bir satırdan daha kötü."
- **Neden satırı:** kutu bu kuralla kapalı önerildiğinde satırda nedeni yazar. Yer tutucu: "Kimlik numarasına
  benzediği için tabloya alınmadı." Kesin metin pilot sonrası (§10/10).
- **Saklama:** şablon ve Parametreler bu seçimi saklar. Eski dosyalarda (v0.3.0 sonuçları, sürüm 1
  şablonları) varsayılan "göster"dir; kural eski dosyadan gelen bir sütunu kendiliğinden gizlemez.
- **Kullanıcının seçimi** öneriyi iki yönde de geçersiz kılar.
- **Testler:** TC kimlik, telefon ve 10 haneli öğrenci numarası kapalı önerilir. 6 haneli gelir, ondalıklı
  tepki süresi ve 0–8 ön test açık kalır. İki yönde kullanıcı seçimi.
- **Altın dosyalar:** bu seçim Parametreler'i değiştirirse altı altın dosya pilot sonrası metin değişikliğiyle
  birlikte **tek seferde** yenilenir; o zamana kadar yeni alan altın testinin geçiş modunda bekler.

- **Saklama (18 Aralık 2026, uygulamada düzeltildi):** yeni alan `apa_goster` (sütun başına, varsayılan
  `true`). Alan eklemeden `tur = kullanilamaz` yazmak denendi; §4.2'nin yeniden öneri kuralı yüzünden
  şablonda seçim kayboluyordu. Altın dosyalar geçiş modunda bekler (plan Görev 18).

**Ek karar (proje sahibi, 18 Aralık 2026): kimlik benzeri sütunlar Bilgiler'de kapalı başlar.**
- Kural yukarıdaki temkinli kuraldır: ondalıksız, hepsi farklı, her biri en az 9 basamak.
- Gerekçe (proje sahibi): rastgele bir numarayı dengelemek ölçüte anlamsız bir boyut ekler ve gerçek
  bilgilerin dengesini zayıflatır. v0.3.0'daki varsayılan bu yüzden kusurluydu.
- Satırda neden kapalı başladığı yazar. Tabloya alınmama açıklamasıyla aynı metin olabilir; yer tutucudur
  (§10/10).
- Kullanıcı açarsa sütun dengelenir; kutu ve öneri buna göre davranır (açık satırda kutu yoktur).
- Kayıtlı şablonlar ve sonuç dosyaları kendi kaydettikleri seçimle açılır. Kural yalnızca yeni dosyanın
  varsayılanını belirler. Bunu bir test gösterir.
- **Altın dosyalar:** varsayılanlarla çalışan bir senaryoda böyle bir sütun varsa atama değişir. Değişiklikten
  önce altı senaryo taranır. Atama ya da denge raporu değişecekse durulur ve proje sahibine bildirilir.

**Ek karar (proje sahibi, 18 Aralık 2026): her değeri farklı seçenek sütunları da kimlik benzeridir.**
- **Sorun (proje sahibi):** 20 ya da daha az satırlı listelerde her değeri farklı olan metin sütunlarına (ad soyad,
  e-posta, "+90 …" telefon) `secenek` öneriliyor. Bu sütunlar kapalıyken bile §7.1'e göre APA tablosuna giriyor,
  yani katılımcı adları yayımlanacak tabloda satır satır görünür. Pilot sonrasına bırakılmaz; Görev 14'ten önce
  yapılır (plan Görev 20).
- **Kural:** `secenek` türündeki bir sütunda her seçenek yalnızca bir kişiye aitse, yani dolu hücrelerin hepsi
  farklıysa, sütun kimlik benzeri sayılır. Böyle bir sütun kapalı başlar, "APA tablosunda göster" kapalı önerilir
  ve satırda nedeni yazar. Kullanıcı isterse açabilir.
- `sayi` sütunlarına uygulanmaz; onlar için yukarıdaki 9 basamak kuralı geçerlidir.
- **Testler:**
  - 15 kişilik listede ad soyad, e-posta ve "+90 …" telefonu kimlik benzeri sayılır.
  - 20'den fazla satırda da sonuç aynıdır: sütun `kullanilamaz` ya da kimlik benzeri olur; iki durumda da
    tabloda yer almaz.
  - 15 kişilik listede 3 seçenekli cinsiyet ve 0–8 ön test bu kuraldan etkilenmez.
- **v0.3.0'daki durum (koddan, `v0.3.0` etiketi):** 20 ya da daha az farklı değerli metin sütunu
  `Categorical` önerilirdi (`schema/suggest.rs`, `d <= 20` dalı). Bilgiler ekranı bu sütunu **açık (dengelenen)**
  başlatırdı (`web/src/model/durum.ts`, `acik: suggested !== "unused" && suggested !== "id"`). İstisna ilk
  sütundu: bütün değerleri farklıysa kimlik önerilirdi. Yani v0.3.0'da 15 kişilik bir listede ad soyad (ilk
  sütun değilse), e-posta ve telefon dengelenen bilgi olarak başlıyordu.

Aşağıdaki karşılaştırma karar öncesi durumu kaydeder.

**Sorun (proje sahibi).** §7.1'e göre kapalı her `sayi` ve `secenek` sütunu APA tablosuna girer. Gerçek
listelerdeki telefon, öğrenci numarası ya da ikinci bir kimlik sütunu da böylece tabloya girer:
"Telefon, *M* (*SD*) = …".

**Bugünkü kod ne yapıyor** (`schema/suggest.rs`):
- Kimlik önerisi en çok bir sütuna verilir: başlığında "kimlik", "id", "no", "numara" ya da "sicil"
  geçen, ya da ilk sütunda olup bütün değerleri farklı olan tam sayı veya metin sütunu. İkinci bir kimlik
  sütunu (ör. hem "Öğrenci no" hem "TC") `sayi` olur ve kapalıyken tabloya girer.
- Başında sıfır olan değerler ("0532…") sayı sayılmaz. 20'den fazla farklı değer varsa `kullanilamaz`
  olur ve tabloya girmez. 20 ya da daha az satırlı bir listede ise `secenek` olur ve her numara bir
  seçenek satırı olarak tabloya girer.
- Başında sıfır olmayan numaralar (ör. "5321234567", "2021104512") `sayi` olur ve tabloya girer.

**Seçenekler:**

| | Ne | Kazanç | Bedel |
|---|---|---|---|
| A (proje sahibinin önerisi) | Kapalı satırlarda "APA tablosunda göster" kutusu, varsayılan açık. Kimlik benzeri sütunlarda varsayılan kapalı önerilir: bütün değerleri farklı, ondalıksız ve uzun (ör. 6+ basamak) sayılar | Yanlış öneri kullanıcı tarafından düzeltilebilir. Telefon ve numaralar kendiliğinden dışarıda kalır | Her kapalı satırda yeni bir denetim, ekran biraz kalabalıklaşır. Yapılandırmaya ve şablona taşınması gerekir; bir sonraki madde bunu yeni alansız yapar. Testler: kutu, öneri, şablon gidiş-dönüşü, e2e |
| B | Yalnızca sezgisel kural, kutu yok | En ucuzu, ekran değişmez | Yanlış öneri düzeltilemez. Küçük bir örneklemde bütün değerleri farklı 6+ basamaklı gerçek bir ölçüm (ör. TL cinsinden gelir) sessizce tablodan düşer. Kurala uymayan numaralar tabloya girmeye devam eder: kısa öğrenci numaraları ya da kardeşlerde tekrar eden bir aile numarası |
| C | Yalnızca kutu, varsayılan açık | Kural yok; ne olduğu açık | Kutuya bakmayan kullanıcının tablosunda "Telefon, *M* = …" görünür. APA tablosu doğrudan makaleye kopyalandığı için bu hata dışarı taşınır |
| D | Kapalı bilgiler tabloya hiç girmez | En basiti; sorun ortadan kalkar | v0.3.1'in ana isteği ("bütün değişkenler APA tablosunda", `docs/v031-istekler.md` §3) ve §7'nin büyük kısmı geri alınır. Görev 6, 7 ve 16'nın işi boşa gider. Altın dosyalar yeniden yenilenir |

**A'nın uygulama biçimi için önerim:** yeni bir alan eklemeden mevcut `tur` alanını kullanmak.
- Kutu kapatıldığında kapalı sütunun `tur`'u yapılandırmaya `kullanilamaz` olarak yazılır. Bu, §7.1'de önerisi
  `kullanilamaz` olan sütunun kapalıyken yazılış biçimiyle aynıdır. Arayüz durumu seçilen türü ayrıca saklar;
  sütun açılınca o türle döner.
- Böylece `BICIM_SURUMU`, şablon biçimi ve çekirdek değişmez. Değişiklik arayüz ile öneri kuralının
  (`ColumnSchema`'ya bir "kimlik benzeri" işareti) sınırında kalır.

**Sezgisel kuralın ayrıntıları (A ve B için):**
- Başında sıfır olan değerler de basamak sayısına girer, aksi hâlde "0532…" küçük listelerde kaçar.
- Başlık sözcükleri ek bir işaret olarak kullanılabilir: kimlik sözcüklerine "telefon", "tel", "gsm"
  eklenir.
- Eşik (6 basamak) ve "bütün değerler farklı" koşulu, pilot verisinde yanlış öneri sayısına bakılarak
  ayarlanır.

**Önerim: A**, yukarıdaki uygulama biçimiyle. Gerekçe: B'nin sessiz yanlışı (gerçek bir ölçümün tablodan
düşmesi) ve C'nin dışarı taşan yanlışı, ancak kural ile kutunun birlikte olmasıyla önlenir. D v0.3.1'in
amacını geri alır.
