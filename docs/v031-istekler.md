# v0.3.1 için istekler (proje sahibi, 14 Aralık 2026)

Tasarım: docs/superpowers/specs/2026-12-16-v031-tur-dengelensin-alfa-design.md

Durum: **v0.3.0 yayımlandıktan sonra** tasarlanıp uygulanacak. v0.3.0'ı etkilemez.

## 1. APA tablosu için anlamlılık düzeyi (α)

- **Yeri:** Gruplar adımında, denge hassasiyetinden ayrı bir seçim. Metni: "APA tablosu için anlamlılık düzeyi (α): 0,05 · 0,01 · 0,001"; varsayılan 0,05. Sonuç ekranında ayrıca seçim yok.
- **Kayıt:** α yapılandırmaya, Parametreler'e ve şablona girer; şablonda `sablon_surumu` artar.
- **Kullanım:** Excel'deki APA sayfaları ve ekrandaki tablo aynı α'yı kullanır.
- **Altın dosyalar:** bu yeni alan için bilinçli olarak yenilenir. Parametreler dökümü değişeceği için proje sahibinin onayıyla yapılır.

## 2. Karar sütunu

- **Yeri ve başlığı:** Test ile *p* arasında; başlık "Karar (α = .05)", seçilen α'ya göre.
- **Hücreler:**
  - *p* ≥ α → "Fark anlamlı değil"
  - *p* < α → "Fark anlamlı"
  - İngilizce: "Not significant" / "Significant"
  - *p* tanımsızsa "—"
- **Not satırına eklenecek cümle:** "Karar sütunu *p* ≥ α ise farkı anlamlı saymaz; yeniden rastgeleleme dengeli atamaları seçtiği için *p* değerleri büyük çıkma eğilimindedir. Dengeyi SMD'ye bakarak değerlendirin."

## 3. Bütün değişkenler APA tablosunda

- **Kapsam:** rolü sayısal ya da kategorik olan her sütun APA tablosunda yer alır; dengelemeye seçilmiş olması gerekmez.
- **Dışarıda kalanlar:** "kullanılmayacak" rolündeki sütunlar, kimlik ve kullanılamayan sütunlar.
- **İşaretleme:** dengelemede kullanılmayan değişkenler bir dipnotla gösterilir.
- **Değişmeyenler:** grafik ile mevcut üç sayfa (Atama, Denge raporu, Parametreler; Parametreler'e eklenecek α alanı hariç).

### Tasarımda çözülecek (proje sahibi, 15 Aralık 2026)

Bu bölüm §4.1 ile çelişiyor: Bilgiler adımında anahtarı kapatılan bilginin rolü "kullanılmayacak" (`unused`) olur; yukarıdaki kural da "kullanılmayacak" rolündekileri APA tablosunun dışında bırakır. Böylece kapalı bilgiler yine tabloya girmez. Oysa istek, 2. adımda dengelemeye seçilmeyen bilgilerin de tabloya girmesidir. Şimdi uygulanmaz; v0.3.1 tasarımında çözülür:

- **Önerilen çözüm:** tür (sayısal / kategorik) ile "dengelensin" (açık / kapalı) yapılandırmada ve Parametreler'de ayrı alanlar olur. APA tablosu türü sayısal ya da kategorik olan her bilgiyi alır, anahtar kapalı olsa da. Dışarıda kalanlar: kimlik sütunu ile herkeste aynı (sabit) ya da kullanılamayan sütunlar.
- **Tek sürüm artışı:** bu değişiklik ve §1'deki α alanı aynı `sablon_surumu` artışında birleşir; altın dosyalar tek seferde, proje sahibinin onayıyla yenilenir.
- **Eski şablonlar:** v0.2.0 ve v0.3.0 şablonları okunabilmeli. `unused` rolü "tür bilinmiyor, kapalı" diye okunur ve tür dosyadan yeniden önerilir.
- **Açık soru:** kapalı bir bilgide eksik değer varsa kişi atamadan çıkarılmaz (eksik kontrolü yalnızca dengelenen bilgilere bakar). APA tablosunda bu bilginin *n*'si nasıl gösterilecek?

## 4. Arayüz metinleri ve ekran içi açıklamalar (kılavuz çalışmasından)

Kararı proje sahibi verir; kılavuz çalışması arayüz metinlerini değiştirmez, yalnızca öneri yazar.

### 4.1 Bilgiler adımındaki açma/kapama anahtarının görünür açıklaması (proje sahibi, 15 Aralık 2026)

Anahtarın görünür bir etiketi yok; "{başlık} dengelensin" yalnızca ekran okuyucuya gidiyor. Pilot kullanıcıların kafa karışıklığının kaynağı büyük ölçüde bu.

- **Öneri:** "Hangi bilgiler dengelensin?" başlığının altına tek satır: "Açık bilgiler iki grup arasında dengelenir; kapalı bilgiler atamada kullanılmaz." Ya da anahtarın yanında kısa bir etiket ("dengelenir" / "kullanılmaz"). Kapalı bilgilerin sonuç dosyasında ve APA tablosunda ne olduğu, §3'teki "Tasarımda çözülecek" kararına göre ayrıca yazılır: v0.3.0'da yalnızca Excel'deki Atama sayfasında olduğu gibi kalırlar; §3 uygulanınca APA tablosunda da "dengelemede kullanılmadı" dipnotuyla yer alırlar. Açıklama metni v0.3.1 tasarımında buna göre kesinleşir.
- **Kapalı bir bilginin bugünkü davranışı (kaynaktan doğrulandı):**
  - Rolü "kullanılmayacak" olur (`web/src/model/yapilandirma.ts:12`, `acik=false` → `unused`).
  - Çekirdek yalnızca sayısal, kategorik ve tabaka rolündeki sütunları kodlar (`crates/core/src/encode/matrix.rs`, `ham_sutunlar`, ≈ satır 185). Bu yüzden kapalı bilgi dengeleme ölçütüne, denge raporuna (Excel "Denge raporu" sayfası), APA tablosuna ve denge grafiğine girmez.
  - "Bilgisi eksik kişiler: Gruplara alma" yönteminde, kapalı bir bilgideki boş hücre kişiyi dışarıda bırakmaz (eksik kontrolü yalnızca kodlanan sütunlara bakar).
  - Excel'in Atama sayfasında özgün sütun olarak, olduğu gibi durur; Parametreler'de rolüyle (`unused`) yazılır.
- **Not:** Bu sürümdeki §3 ("bütün değişkenler APA tablosunda") uygulanırsa kapalı ama sayısal ya da kategorik türdeki bilgiler APA tablosuna "dengelemede kullanılmadı" dipnotuyla girer; açıklama metni o zaman buna göre yazılmalıdır.

### 4.2 "türü değiştir" için kısa ekran içi açıklama (kılavuz çalışması, 16 Aralık 2026)

Bağlantı yalnızca "Sayı · türü değiştir" ya da "9 seçenek · türü değiştir" olarak görünüyor; türün neyi değiştirdiği ve ne zaman değiştirilmesi gerektiği ekranda yazmıyor. Kılavuz bunu `Ön test` (0–8 puan, program "9 seçenek" önerir) ve okul kodu (program Sayı sanar) örnekleriyle anlatıyor.

- **Öneri:** türün yanına küçük bir açıklama ya da bağlantıya basınca çıkan tek satır: "Sayı: ortalaması dengelenir (yaş, puan). Seçenek: her seçeneğin oranı dengelenir (cinsiyet, il, okul kodu)." İsteğe bağlı olarak, az farklı değerli bir sayı sütunu seçenek önerildiğinde satırda kısa bir ipucu: "Bu bir puan ya da miktarsa türünü Sayı yapın."
- **Davranış (kaynaktan doğrulandı):** tür önerisi `crates/core/src/schema/suggest.rs:249-267`; bağlantı rolü sayısal ↔ kategorik çevirir (`web/src/ekranlar/Bilgiler.tsx:201-208`, `web/src/model/durum.ts:326-331`). Seçenekten Sayı'ya çevrilince "eşit dağıt" kutusu kalkar (kutu yalnız kategorik ve açık bilgide çizilir, `Bilgiler.tsx:209`).

### 4.3 "Her seçeneği gruplara birebir eşit dağıt" için kısa ekran içi açıklama (kılavuz çalışması, 16 Aralık 2026)

Etiket "birebir eşit" diyor; çekirdek ise her tabakayı grup büyüklükleriyle orantılı böler, yuvarlama nedeniyle en fazla bir kişilik fark kalabilir (`crates/core/src/strata.rs:62-86`, `:301-304`). Eşit olmayan gruplarda (ör. 30/20) "birebir eşit" ifadesi yanlış anlaşılır. Birden çok bilgide işaretlenince bilgilerin birleşimleri ayrı ayrı paylaştırıldığı ve az kişili birleşimlerin birleştirildiği de ekranda yazmıyor. Kılavuz etiketi aynen anıyor, davranışı doğru anlatıyor.

- **Öneri:** kutunun altına tek satır: "Bu bilginin her seçeneği iki gruba, grup büyüklükleriyle orantılı paylaştırılır (en fazla bir kişilik fark)." Etiketin kendisi de değiştirilebilir: "Her seçeneği gruplara orantılı paylaştır". APA dipnotu zaten "grup büyüklükleriyle orantılı … en fazla bir kişilik fark" diyor (`crates/core/src/apa/tablo.rs:383` ve Türkçe karşılığı); ekran metni bununla uyumlu olur.
- **Ek öneri:** kutu ikinci bir bilgide işaretlenince kısa bir bilgi satırı: "Birden çok bilgi işaretlenince bütün birleşimler ayrı ayrı paylaştırılır; az kişili olanlar birleştirilir."

### 4.4 Okunabilirlik denetiminden iki metin önerisi (kılavuz çalışması, 16 Aralık 2026)

Bağlamı olmayan bir okurun denetiminde (kılavuz PDF'i ve `equiset-v0.3.0.html` ile) iki metin takıldı. Kılavuz bu metinleri olduğu gibi anıyor; arayüz değişmedi.

- **"Bu bilgisi boş olan kişiler …" (Sonuç kartı, eksik göstergesi farkı; `web/src/model/sonuc.ts:171`):** okur cümlenin dilbilgisine takıldı ("Bu bilginin"?). **Öneri:** bilginin adını kullanmak: "Yaşı boş olan kişiler Kontrol grubunda biraz daha fazla (%7 / %4)." Genel biçim için ek uyumu zor olduğundan: "“Yaş” bilgisi boş olan kişiler Kontrol grubunda biraz daha fazla (%7 / %4)."
- **"Tümü açık" yazısı (Bilgiler, `web/src/ekranlar/Bilgiler.tsx:441-448`):** yazı üç biçim alıyor: "Tümü açık", "Tümü kapalı" ve kısmi durumda "3 / 4 açık". Okur kısmi biçimin anlamını (ve kimlik ile herkeste aynı sütunların sayılmadığını) açıklamasız buldu. **Öneri:** kısmi biçimi "4 bilgiden 3'ü açık" yapmak ya da üç durumda da aynı kalıbı kullanmak ("Açık: 3 / 4"; hepsi açıkken "Açık: 4 / 4").

## 5. Sonraki sürüm ve pilot sonrası notları (kılavuz dizgisi çalışmasından, 17 Aralık 2026)

### 5.1 Yöntem kılavuzu tür önerisi kuralını anlatmalı (v0.3.1)

v0.3.0'ın yöntem kılavuzunda (`docs/kilavuz.md`) programın sütun türünü nasıl önerdiği anlatılmıyor. Kullanım kılavuzu 4.2 bu yüzden artık yöntem kılavuzuna göndermiyor; kuralı kısaca kendisi veriyor (proje sahibinin onaylı metni). v0.3.1'in yöntem kılavuzu kuralı anlatmalı; kullanım kılavuzu o zaman oraya gönderebilir.

- **Kural (v0.3.0, `crates/core/src/schema/suggest.rs`, tür önerisi):** bütün dolu hücreleri sayı olan, başında sıfır olan sayı (ör. 007) içermeyen ve farklı değer sayısı min(10, dolu hücre sayısı / 2)'den büyük olan sütun Sayı'dır. Diğer sütunlar 20 ya da daha az farklı değerliyse seçenek olur. Tarih içeren sütunlar ve 20'den fazla farklı değerli metin sütunları kullanılamaz (kapalı gelir).

### 5.2 Tek değerli ve boş hücreli sütunlar APA tablosunda (pilot sonrası, proje sahibi)

Tek değerli ve boş hücreli sütunlar gerçek dosyalarda çoğu zaman ikili bir bilgiyi kodlar (ör. bursu olanlara "Evet", olmayanlara boş). Dengeleme doğru çalışıyor, ama APA tablosu boş hücreleri "Eksik, n (%)" diye raporluyor; oysa bunlar "Hayır" yanıtları. Seçenekler: Bilgiler'de böyle sütunlar için "boş hücreler: eksik / ayrı bir seçenek (ör. Hayır)" seçimi, ya da yalnızca kılavuzda ve ekranda bir uyarı. Pilottan sonra karar verilecek.

**Karar (proje sahibi, 20 Aralık 2026): kapandı.** Boş hücre eksik sayılmaya devam eder. Gerekçe: pilotta geri bildirim yok; "boş = hayır" tahmini veri uydurmak olur. Kullanıcıya, boşlar "hayır" anlamına geliyorsa dosyaya açıkça yazması söylenir; kılavuz 4.4 bunu bir cümleyle anlatır (v031 planı, Görev 31).
