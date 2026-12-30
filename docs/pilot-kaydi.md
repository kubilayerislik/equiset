# Pilot kaydı

## v0.4.0 kapı sınavı (geçti: 28 Aralık 2026)

Görev kâğıdı ve sınav sonrası sorular: `docs/kapi-sinavi-gorev-kagidi.md`.

### Sınavdan önce

- **Aday:** commit `0c1ee4e` (sürüm `0.4.0-rc.1`), CI koşusu 52296846569 (completed / success, wasm eşitlik
  dahil), yapıt `equiset-yapit` içinde `equiset-v0.4.0-rc.1.html`, SHA-256
  `2823ad0c73d96d99fffb2e690b44a336accd7acecbb4b18ac7864031ebfd0d60`. Sınav günü dosyanın SHA-256'sı bu değerle
  karşılaştırılır.
- **Dosya:** `equiset-sample.xlsx` (sentetik, 55 kişi). SHA-256
  `9f38bbed2d07eb736d5435d5e7070d03d96bfdc027610d1563733f2ecbe2621b`. Aday HTML'in içinden indirilen örnek dosya
  (Chromium, İngilizce arayüz, "Download the sample file") bayt bayt aynı; Türkçe arayüzden indirilen
  `equiset-ornek.xlsx` da `testdata/equiset-ornek.xlsx` ile aynı (`cae9d179…faf4`). Belge özelliklerinde yazar ya da
  son değiştiren boş (28 Aralık 2026).
- **Sınav biçimi:** e-postayla, gözlemcisiz (proje sahibi, 28 Aralık 2026). Gözlemci kuralı bu sınavda uygulanmaz.
  Sınav sonrası beş soru, akademisyenin cevapları geldikten sonra ayrı bir e-postayla gönderilir; akademisyen onları
  önceden görmez.
- **Akademisyene gönderilen:** paylaşım bağlantısıyla `kapi-sinavi.zip` (`.html` ekleri e-posta filtrelerinde
  silinebildiği için). İçinde yalnızca `equiset-v0.4.0-rc.1.html`, `equiset-sample.xlsx` ve tek sayfalık
  `gorev-kagidi.pdf` var; `.DS_Store` yok. `kapi-sinavi.zip` SHA-256
  `4b5f2415225ed8fdeb393d89474894c2e38cc77a235ee46d9f3d98ccebe20ed4`; `gorev-kagidi.pdf` SHA-256
  `d2a08a4826406ae86f3003d76e7a3fe6450fd295f7e3df097e4e5c8e71f3f8ba` (yalnızca görev kâğıdının metni, metni PDF'ten
  geri okunup kesin metinle sözcük sözcük karşılaştırıldı; meta veride yalnızca başlık ve "Typst 0.15.1", yazar yok).
- **Tarih:** 28 Aralık 2026 (sonuç dosyasının oluşturma zamanı 15:13:12 UTC).
- **Sınav ortamı:** akademisyenin kendi bilgisayarı; işletim sistemi macOS; tarayıcı Helium (Chromium tabanlı);
  tarayıcı dili bilinmiyor; arayüz İngilizce kullanıldı (sonuç dosyasında `dil` = `en`, sayfa adları İngilizce).
- **HTML'in SHA-256 denetimi:** yapılmadı. Doğru HTML'in kullanıldığı sonuç dosyasındaki sürümden (`0.4.0-rc.1`)
  anlaşılıyor; zip paylaşım bağlantısıyla gönderildi.
- **Ortam notu:** Öncelik akademisyenin kendi bilgisayarı ve tarayıcısıdır. Proje sahibinin bilgisayarında yapılırsa
  tarayıcı dili İngilizce olur ve Equiset'in hatırladığı dil seçimi temizlenir.
- **Akademisyen:** alanı bildirilmedi; rolü bildirilmedi (ad yazılmaz).
- **Ölçüt** ("yardım almadan" akademisyenin kendi bildirimine dayanır)**:** Geçer: yardım almadan görevi bitirir (25 + 25, City kapalı, üç bilgi açık), 1. soruyu doğru cevaplar ve
  2. sorudaki cevabı ekrandakiyle çelişmez. Takıldığı her yer bir bulgudur; bulguların v0.4.0'ı durdurup
  durdurmayacağına proje sahibi karar verir.
- **Beklenen:** Sonuç başlığı büyük olasılıkla ▲ Küçük fark gösterecek (denemede 1.000 seed'in 995'inde). 3. soruya
  'yeniden oluştururum' cevabı ya da grupların birden çok kez oluşturulması önemli bulgudur.
- **Yeniden sınav:** Sınavdan sonra HTML'de yalnızca sürüm adı değişirse (0.4.0-rc.1 → 0.4.0) yeniden sınav gerekmez.
  Başka her kod değişikliğinde yeniden sınav gerekip gerekmediğine proje sahibi karar verir.
- **Deneme (28 Aralık 2026; aday `dd1207b`, aynı ayarlar, öteki her şey varsayılan: denge hassasiyeti 0,01, «Gruplara
  al»):** 1.000 tohumun 1.000'i atamayla bitti, hata yok. Çekim sayısı ortanca 76, en çok 883. Tarayıcıda en uzun süre
  219 ms. Sonuç başlığı: 1 bilgide ▲ 264, 2 bilgide ▲ 589, 3 bilgide ▲ 142; "● Gruplar dengeli" 5.

### Sınavdan sonra

- **Süre (akademisyenin bildirimi):** 2 dakika.
- **Takıldığı yerler (akademisyenin bildirimi, kendi sözleriyle):** yok.
- **Sorduğu sorular (e-postayla sorduysa, an ve soru):** yok.
- **Cevaplar ve izlenim:** Aşağıdakiler proje sahibinin Türkçe özetidir. Akademisyenin İngilizce asıl sözleri
  ayrıca gelecek; gelince her maddeye asıl söz yazılır, Türkçe özet yanında kalır.
  - Genel izlenim: asıl söz _ · Türkçe özet: "Her şey uygun, anlaşılır ve kullanımı kolay."
  - 1. soru (K017): asıl söz _ · Türkçe özet: "Treatment"
  - 2. soru (yaş benzerliği): asıl söz _ · Türkçe özet: "ortalama 44 e 41 ama istatistiksel olarak eşit"
  - 3. soru (olduğu gibi kullanır mı): asıl söz _ · Türkçe özet: "olduğu gibi kullanılabilir"
- **Sınav sonrası sorulara cevaplar** (asıl sözler ayrıca gelecek):
  - 1: asıl söz _ · Türkçe özet: "olmadı"
  - 2: asıl söz _ · Türkçe özet: "yoktu"
  - 3: asıl söz _ · Türkçe özet: "rasgele randomizasyonun dışında kaldı gruplara atanmadı"
  - 4: asıl söz _ · Türkçe özet: "seed değiştirerek grupların değişip değişmediğini inceledim."
  - 5: asıl söz _ · Türkçe özet: "gayet her şeyi söylüyor. Bir tek ingilizce dil kullanılırken türkçe apa
    tablolarını görmeye gerek yok"
- **Grupları kaç kez oluşturdu:** birden çok kez (sınav sonrası 4. cevap). Kaç kez olduğu ve gönderilen dosyanın
  hangi denemeden olduğu bildirilmedi (B1).
- **Sonuç dosyasının denetimi** (`equiset-result-equiset-sample-2026-12-28.xlsx`, SHA-256
  `4217e121f45dcf37adf4ad4044bccff0e326ace0444656c78c47e2c7b953ac3a`; dosya Equiset'in yazdığı gibi, Excel'de
  kaydedilmemiş):
  - Parametreler: `arac_surumu` = `0.4.0-rc.1`, `bicim_surumu` = 3, girdi dosyasının SHA-256'sı örnek dosyanınkiyle
    aynı (`9f38bbed…621b`).
  - Gruplar 25 + 25; 5 kişi "Not assigned", nedeni "Left out at random".
  - Age, Gender ve Education dengelendi; City dengelenmedi (yapılandırmada `dengelensin: false`). City APA
    tablosunda "dengelemede kullanılmamıştır" dipnotuyla görünüyor (varsayılan davranış). Öteki ayarlar
    varsayılan: denge hassasiyeti 0,01, «Gruplara al»; yapılandırma, denemede arayüzden yakalanan yapılandırmayla
    tohum ve zaman dışında aynı.
  - Dosyanın dili İngilizce.
  - Atama sayfasında K017 "Treatment": 1. cevapla tutuyor.
  - Denge raporunda Age: Treatment 43.792 (13.648), Control 41.043 (14.005). 2. cevaptaki ortalamalar (44 ve 41)
    bununla tutuyor.
  - Tohum `9330184861059151998` ile aday çekirdekten yeniden üretildi: 12 çekim, M = 1.0124195220746928, dosyadaki
    değerlerle bit düzeyinde aynı. Aday HTML'le (SHA-256 `2823ad0c…0d60`) Chromium'da aynı tohumla sonuç ekranı:
    başlık "▲ Small difference on one variable"; Age "▲ Small difference" ("Slightly higher in the Treatment group.
    This small difference is not a problem for most studies. …"), Gender ve Education "● Balanced".
- **Ölçüte göre sonuç: geçer.** Dosya denetimine göre görev tamam: 25 + 25, City kapalı, Age, Gender ve Education
  açık. Akademisyenin bildirimine göre yardım almadı ve takılmadı. 1. cevap ("Treatment") gönderilen dosyadaki K017
  ile tutuyor. 2. cevaptaki sayılar ekrandakilerle tutuyor ve cevap ekrandakiyle çelişmiyor: p değeri anlamlı fark
  göstermiyor, Karar "Not significant". Cevap ▲'ya ve SMD'ye değinmiyor (B2).
- **Bulgular** (her biri ayrı; durdurucu olup olmadıklarına proje sahibi, ek soruların cevabından sonra karar verir):
  - **B1. Gruplar birden çok kez oluşturuldu.** Akademisyen tohumu değiştirerek grupları birden çok kez oluşturdu
    (sınav sonrası 4. soru). Sınavdan önce "önemli bulgu" diye kayda yazılmıştı. Aday HTML'le (SHA-256
    `2823ad0c…0d60`) Chromium'da yeniden üretildi (aynı dosya ve ayarlar, iki koşu: Excel indirilmeden ve
    indirildikten sonra; ikisinde de aynı sonuç, ağ isteği yok):
    - "Back to settings" ile Gruplar adımına dönüşte yeni bir uyarı çıkmıyor.
    - "New seed"e basınca Gruplar adımında, tohum alanının altında şu uyarı çıkıyor: "You have already created
      groups for this file in this session. Use a single result per study; picking the one you like can make the
      results misleading."
    - İkinci oluşturmanın sonuç ekranında aynı uyarı görünüyor.
    - Kodda (`web/src/model/durum.ts`): uyarı, aynı dosya bu oturumda bir kez atandıktan sonra "New seed"e
      basılınca ya da aynı dosya ikinci kez atanınca çıkıyor. Tohum elle yazılırsa Gruplar adımında çıkmıyor,
      ikinci sonuç ekranında çıkıyor.
    - Proje sahibi akademisyene uyarıyı görüp görmediğini ve kaydettiği dosyanın hangi denemeden olduğunu sordu;
      cevap bekleniyor. 1. cevap gönderilen dosyayla tuttuğu için bu cevap başka bir denemeden gelmiş görünmüyor.
  - **B2. 2. soruya "istatistiksel olarak eşit" cevabı.** Eşitlik p değerinden ya da Karar sütunundan çıkarılmış.
    Yeniden üretilen sonuçta yaş satırı: SMD 0,199 (Denge raporunda 0.19874960821048893, |SMD| ≥ 0.1 işaretli),
    p = .499 (Welch t; t(44.78) = 0.68), Karar "Not significant" (Türkçe APA sayfasında "Fark anlamlı değil").
    APA notu buna karşı uyarıyor: "Because groups were formed by rerandomization, p values are descriptive; balance
    is shown by the SMD." Ekrandaki ayrıntılı rapor da şunu söylüyor: "p-values are descriptive only: … Judge the
    balance by the SMD."
  - **B3. İstek: İngilizce arayüzde Türkçe APA sayfasına gerek yok** (sınav sonrası 5. soru). Bugün her sonuç
    dosyasına iki APA sayfası birden yazılıyor. Planın "Sonraki sürümler" bölümüne yazıldı.
- **Öteki gözlemler (bulgu değil):** 3. soruya "olduğu gibi kullanılabilir" cevabı verildi; ▲ yeniden oluşturmaya
  yöneltmedi.
- **Kararlar (proje sahibi, 28 Aralık 2026):**
  - B1 v0.4.0'ı durdurmaz: uyarı metni var ve ikinci sonuçta her yoldan çıkıyor. Ek soruların cevabı geldiğinde
    kayda işlenir ve sonraki sürüm için değerlendirilir. Planın "Sonraki sürümler" bölümüne: "Back to settings" ile
    geri dönüp yeniden oluşturmada uyarı, yeniden oluşturmadan önce de çıksın.
  - B2 v0.4.0'ı durdurmaz. Planın "Sonraki sürümler" bölümüne: APA tablosundaki Karar sütununun ve notun, p
    değerinden eşitlik çıkarılmasını önleyecek biçimde gözden geçirilmesi.
  - B3 v0.4.0'ı durdurmaz; zaten planın "Sonraki sürümler" bölümünde.
  - **Kapı sınavı geçti; Görev 17 kapandı.** İngilizce asıl sözler ve ek soruların cevabı gelince ayrıca işlenir.
- **Sınavdan sonraki kod değişiklikleri:**
  - Görev 19'un gözden geçirme düzeltme turu (A grubu; proje sahibi, 28 Aralık 2026). Nadir hata yollarındaki
    metinleri ve görünmeyen bir doğrulama kuralını ("Not assigned" grup adı yasağının eski sürüm dosyalarında
    uygulanışı) değiştirir. Görünür bir değişiklik de var: grup adında "Atanmadı" ya da "Not assigned" olan bir
    şablon artık reddedilmiyor; ayarlar yükleniyor ve hata Gruplar adımında, grup adı alanında görünüyor. Proje
    sahibinin kararı: yeniden sınav gerekmez.
  - Görev 19c (30 Aralık 2026): Kapı sınavından sonra dil ve tema seçimi tek bir ayarlar düğmesinde toplandı. Sınav
    görevinin akışına dokunmadığı için yeniden sınav gerekmez (proje sahibinin kararı, 30 Aralık).

## v0.3.0 pilotu (kapandı: 19 Aralık 2026)

- **Sürüm:** pilotlar v0.3.0 ile yapıldı.
- **Hata:** yeni hata bildirilmedi.
- **Geri bildirimler:**
  1. **Arayüzdeki bazı metinler anlaşılır değil.** Proje sahibinin daha önce bildirdiği üç yer:
     - a) 2. adımdaki anahtar: bir bilginin seçilip seçilmemesi ne demek;
     - b) "Tür değiştir" düğmesi ne işe yarıyor;
     - c) "Her grubu birebir eşit dağıt" ne demek.

     Bu üç yer §10 metin tablosunun en üstüne alınır (v031 planı, "Pilot sonrası").
  2. **Denge grafiği daha anlaşılır olmalı.** Neyin anlaşılmadığı katılımcılara soruldu. Yanıt gelince grafik
     seçenekleri buna göre daraltılır.
  3. **İngilizce arayüz istendi.** v0.4.0'da yapılacak, `docs/v040-istekler.md` §1'de.
- **Sonuç:** v0.3.1'in pilot sonrası işleri öne alındı. v0.5.0 (analiz modu) v0.3.1 yayımlandıktan sonra
  başlar.
