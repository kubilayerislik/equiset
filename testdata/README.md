<!-- Otomatik üretilir (`cargo run -p equiset-testdata-gen`); elle düzenlemeyin. -->

# Sentetik test verisi

Bu dosyalar `cargo run -p equiset-testdata-gen` ile üretilir; elle düzenlemeyin.

Veriler sentetiktir; adlar "Katılımcı 001" biçimindedir, gerçek katılımcı verisi yoktur.

| Dosya | Sınadığı durum |
| --- | --- |
| `ornek-kucuk.xlsx` | 25 satır, temiz; prototipin ve e2e testinin girdisi; Türkçe başlıklar. Sayfa `Katılımcılar`, kimlikler K001–K025. |
| `turkce-basliklar.xlsx` | ğ, ı, İ, ş, ç, ö, ü içeren başlıklar; başlıkta boşluk ve noktalama. |
| `bos-satirlar.xlsx` | Verinin arasına serpiştirilmiş (3. ve 8. veri satırından sonra) ve sonda (3 satır) boş satırlar. |
| `metin-sayilar.xlsx` | Metin olarak saklanmış sayılar (baştaki sıfır, "12" gibi). Sabit konum: sayfa 1, satır 2 (ilk veri satırı), sütun 2 (`Kod`) = metin `012`. |
| `ondalik-virgul.xlsx` | "3,5" gibi metin değerler ile gerçek sayılar karışık (`Puan`, `Ağırlık`). |
| `birlesik-hucreler.xlsx` | Başlıkta (`Ölçümler`, B1:C1) ve gövdede (`Şube`, 5'er satırlık gruplar) birleştirilmiş hücreler; 2. satır alt başlık. |
| `sabit-ve-bos-sutun.xlsx` | Tek değerli sütun (`Sabit değer`), tamamen boş sütun (`Boş sütun`), tek düzeyli kategorik (`Tek düzeyli kategori`). |
| `yinelenen-kimlik.xlsx` | Aynı kimlik (`K007`) iki kez (7. ve 14. veri satırı). |
| `cok-duzeyli.xlsx` | 40 düzeyli kategorik sütun (`Meslek`), 120 veri satırı. |
| `cok-sayfali.xlsx` | Birden çok sayfa; ilk sayfa (`Boş`) hiç hücre içermez, ikinci sayfa (`Veri`) 10 veri satırlı. |
| `buyuk-1000.xlsx` | 1.000 veri satırı × 15 sütun (Faz 1 performans ölçümü için). |
| `eksik-veri.xlsx` | 40 veri satırı; belirlenimci eksik değerler (`Yaş` 4, `Gelir` 5, `Cinsiyet` 3; en az birinde eksik olan 11 satır), tarih (`Kayıt tarihi`, gg.aa.yyyy) ve mantıksal (`Gönüllü`) sütunları; `Bölge` ilk iki satırda `Merkez` ve `Ada`. |
| `tabakali-600.xlsx` | 600 veri satırı; `İl` belirlenimci dağılımlı (Ankara 240, İstanbul 210, İzmir 120, Bursa 24, Trabzon 6); tabakalı denge ve kontenjan testleri için. |
| `equiset-ornek.xlsx` | Dosya adımındaki örnek dosya (arayüze gömülü, "Örnek dosyayı indir"): 55 uydurma veri satırı; `Kimlik` K001–K055, `Yaş` sayısal (3 boş: 12., 29., 47. veri satırı), `Cinsiyet` (Kadın/Erkek), `Öğrenim` (Lise/Lisans/Yüksek lisans/Doktora; 2 boş: 20., 38. veri satırı), `İl` (5 il). Sayfa `Katılımcılar`. |
| `el-denetimi.xlsx` | Sürüm öncesi el ile kontrol listesinin (Sonuç satırı ve Bilgiler adımı maddeleri) deneme dosyası: 60 veri satırı, sayfa `Katılımcılar`, `Kimlik` K001–K060. `Burs` yalnızca `Evet` ve boş (24 boş: sıra no mod 5 = 1 ya da 3); `Yaş` sayısal (3 boş: 7., 29., 41. veri satırı; 41. satırda `Burs` da boş); `Puan` 2–10 arası sayılar, 10., 30., 50. satırda `yok`, 20., 40., 60. satırda `-`; `Dönem` herkeste `2026 Güz`; `Meslek` 25 seçenekli (`Meslek 01`–`Meslek 25`). |
| `ozel-duzeyler.xlsx` | Verideki işaretli düzey adları (spec §4.3, Görev 5b; `testdata/surumler/v0.3.1-ozel-duzeyler-sonuc.xlsx`'in girdisi): 60 veri satırı, sayfa `Katılımcılar`, `Kimlik` K001–K060, `Yaş` sayısal. `Durum` sıra no mod 12'ye göre: 0 boş, 1 `Eksik`, 2 `Diğer`, 3 `Missing`, 4 `Other`, 5 ` Eksik ` (baş ve sonda boşluk), 6 `eksik`, 7–9 `Evet`, 10–11 `Hayır`; 13. satır `Belki`, 26. satır `Bilmiyorum`. `Yanıt` sıra no mod 10'a göre: 0–2 mantıksal DOĞRU, 3–4 mantıksal YANLIŞ, 5 metin `DOĞRU`, 6 metin `YANLIŞ`, 7 `TRUE`, 8 `FALSE` (metin), 9 boş. |
| `equiset-sample.xlsx` | Örnek dosyanın İngilizcesi (arayüze gömülü, İngilizce arayüzde "Download the sample file"): `equiset-ornek.xlsx` ile aynı tohum ve aynı veri (kimlikler, sayılar, boş hücreler); sayfa `Participants`, `ID`, `Age`, `Gender` (Female/Male), `Education` (High school/Bachelor's/Master's/Doctorate), `City` (Ankara/Istanbul/Izmir/Bursa/Antalya). |

Yan dosyalar: `equiset-ornek-satirlar.json` ve `equiset-sample-satirlar.json` — `equiset-ornek.xlsx` ve `equiset-sample.xlsx` dosyalarının başlıkları ve ilk üç veri satırı; arayüz Dosya adımındaki örnek tabloyu (arayüz diline göre) derlemede buradan okur.
