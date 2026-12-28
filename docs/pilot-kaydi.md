# Pilot kaydı

## v0.4.0 kapı sınavı (açık)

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
- **Tarih:** _
- **Sınav ortamı:** kimin bilgisayarı _; işletim sistemi _; tarayıcı _; tarayıcı dili _; Equiset'in açıldığı dil _.
  Öncelik akademisyenin kendi bilgisayarı ve tarayıcısıdır. Proje sahibinin bilgisayarında yapılırsa tarayıcı dili
  İngilizce olur ve Equiset'in hatırladığı dil seçimi temizlenir.
- **Akademisyen:** alanı _; rolü _ (ad yazılmaz).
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

- **Süre (akademisyenin bildirimi):** _
- **Takıldığı yerler (akademisyenin bildirimi, kendi sözleriyle):** _
- **Sorduğu sorular (e-postayla sorduysa, an ve soru):** _
- **Cevaplar:** 1. _ · 2. _ · 3. _
- **Sınav sonrası sorulara cevaplar:** 1. _ · 2. _ · 3. _ · 4. _ · 5. _
- **Grupları kaç kez oluşturdu:** _
- **Bulgular ve kararlar:** _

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
