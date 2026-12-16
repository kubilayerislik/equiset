# v0.3.1 için istekler (proje sahibi, 14 Aralık 2026)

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
