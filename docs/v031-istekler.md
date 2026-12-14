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
