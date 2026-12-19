# Denge grafiği: anlaşılırlık seçenekleri (taslak, v0.3.1)

Bütün görüntüler aynı koşulda alındı: örnek dosya `testdata/equiset-ornek.xlsx`, Cinsiyet "birebir eşit
dağıt" işaretli (kılavuzdaki gibi), başlangıç sayısı 20261216, pencere 940 px, açık tema, Chromium,
ölçek 2. Kod v031 (f2112f0), WASM bu çalışma kopyasında yeniden derlendi. Taslaklar atılacak bir
çalışma kopyasında; depoya hiçbir şey yazılmadı.

v0.3.0 tasarımının (2026-12-14, §6) kararları zaten uygulanmış durumda. Bu yüzden aşağıdakiler
seçenek olarak yeniden önerilmedi: ±0,1 gölgeli şerit ve etiketi, üstteki cümle, alttaki okuma notu,
eksen adı, yön yazıları, aynalı eksen, Fark/deney/kontrol sütunları ve ▲.

| Dosya | Ne |
|---|---|
| `0-bugun.png` | Bugünkü v031 grafiği (karşılaştırma için) |
| `A-rozet.png` | A: Satır başına sözlü hüküm |
| `B-gercek-degerler.png` | B: SMD yerine iki grubun gerçek değeri, satır başına ölçek |
| `C-ozet-kapali.png`, `C-ozet-acik.png` | C: Önce farklı olanların cümleleri, grafik "Ayrıntılı grafik" altında |
| `0-bugun-390.png`, `A-rozet-390.png`, `B-gercek-degerler-390.png` | Aynı görünümler telefon genişliğinde (390 px) |

Bugünkü grafikte gözüme çarpan olası karışıklık kaynağı: Fark sütununda "−0,170" yazan satırın noktası
sağda, "0,210" yazanınki solda. Eksen bilerek aynalı ve sayılar işaretli kalıyor. Okuyucu bir yandan
sayının işaretini, bir yandan noktanın yerini, bir yandan da "standartlaştırılmış ortalama farkı"
kavramını birlikte çözmek zorunda. Katılımcıların yanıtı bunu doğrularsa A ve C işe yarar.

---

## A: Satır başına sözlü hüküm (`A-rozet.png`)

**Kullanıcı ne görür:** Her satırda bilgi adının hemen yanında bir rozet var: yeşil "● çok yakın" ya da
turuncu "▲ küçük fark". Sonuç kartındaki "● Dengeli / ▲ Küçük fark" rozetleriyle aynı görünümde.
Grafik ve deney/kontrol değerleri yerinde kalıyor. Fark sütunu (SMD sayısı) grafikten kalkıyor;
APA tablosunda ve ayrıntılı tabloda duruyor. Eksen ikinci planda kalıyor: satırı anlamak için ekseni
okumak gerekmiyor.

**Neden daha anlaşılır olabilir:** Okuyucu satırı soldan sağa okurken önce ad, sonra hüküm görüyor.
"Bu nokta iyi mi kötü mü?" sorusunun yanıtı yazıyla veriliyor. Hüküm, kartta zaten kullanılan eşiğin
(|SMD| ≥ 0,1, `s.isaret`) aynısı; yeni bir kural yok.

**Maliyet ve risk:**
- Yalnızca arayüz değişiyor (`LoveGrafigi.tsx`), çekirdek değişmiyor. Çaba küçük.
- Genişlik: 104 px'lik rozet sütunu, kalkan 64 px'lik Fark sütununun yerini alıyor. 940 px'te sığıyor.
  900 px altında rozet kalıyor, deney/kontrol gizleniyor (bugünkü kural). 390 px'te çizim alanı
  daralıyor, uzun etiketler iki satıra bölünüyor ama okunuyor (`A-rozet-390.png`).
- Erişilebilirlik: Rozette renk tek başına anlam taşımıyor (● / ▲ ve sözcük var). Ekran okuyucu
  metnine hüküm sözcüğü eklenmeli.
- Risk: "çok yakın / küçük fark" yalnızca iki düzey. 0,11 ile 0,40 aynı rozeti alıyor. Bu, kartla aynı
  sınırlama.
- Kılavuz ve testler: 6.2'deki görsel ve "Fark" sütunundan söz eden metin güncellenir. Testler
  `love-fark` / `love-sutun-basligi` beklentilerini değiştirir.

**Metin değişiklikleri:**
- Eklenen: sütun başlığı "Durum"; rozetler "● çok yakın" ve "▲ küçük fark".
- Kaldırılan (yalnızca grafikten): sütun başlığı "Fark" ve satırdaki SMD sayısı ("▲ −0,170" vb.).
- Önerilen ek: ekran okuyucu metni "{ad}: çok yakın, fark {fark}, …" ya da "{ad}: küçük fark, fark {fark}, …".
- Değişmeyen: başlık cümlesi, okuma notu, "ihmal edilebilir fark (±0,1)", yön yazıları, eksen adı,
  "Aynı bilgiler aşağıdaki tabloda".

---

## B: SMD yerine iki grubun gerçek değeri (`B-gercek-degerler.png`)

**Kullanıcı ne görür:** Her satırda bir çizgi üzerinde iki nokta var: dolu mavi nokta Deney, boş halka
Kontrol. İki nokta arasındaki çubuk farkın kendisi. Fark küçük farksa (▲) çubuk ve dolu nokta turuncu,
satır adının yanında ▲ var. SMD ekseni, ortak ±0,1 şeridi, yön yazıları ve Fark sütunu kalkıyor.
Deney/Kontrol değer sütunları kalıyor.

**Farklı ölçekler nasıl çözüldü (proje sahibinin notu):** Ortak bir eksen yok. Ölçek **satır başına**
ve görüntüde açıkça yazılı:
- Oran satırlarında (seçenekler, "eksik" göstergeleri) çizginin iki ucunda "%0" ve "%100" var.
- Sayısal bilgide (Yaş) uçlarda o satırın kendi sayıları var ("15" ve "72"). Taslakta bu aralık
  iki grubun ortalama ± 2 standart sapmasını kapsıyor.
- Grafiğin altında tek cümlelik bir not ölçeği açıklıyor (aşağıda).

Böylece satırlar arasında noktaların **yerleri** karşılaştırılmıyor. Her satır yalnızca kendi içinde
okunuyor: "iki nokta birbirine ne kadar yakın?"

**±0,1 "ihmal edilebilir fark" ne oluyor:** Kaldırılmıyor, **satır başına bir gölgeli alana**
dönüşüyor. Kontrol değerinin çevresinde ±0,1 × (birleşik standart sapma) genişliğinde gri bir kutu
çiziliyor. Birleşik standart sapma, çekirdeğin SMD paydasıyla aynı formül: oranda
√((p₁(1−p₁)+p₂(1−p₂))/2), sayısalda √((s₁²+s₂²)/2) (`balance.rs` 175 ve 208).

Dolu nokta kutunun içindeyse |SMD| < 0,1 demek, yani "ihmal edilebilir". Bu, tanım gereği bugünkü
eşikle aynı ölçüt. Görüntüde Ankara (0,092) içeride, Antalya (0,110) kutunun hemen dışında. Kutunun
genişliği satırdan satıra değişiyor: %50 civarındaki bir oranda yaklaşık ±5 puan, %4 civarındakinde
yaklaşık ±2 puan, Yaş'ta yaklaşık ±1,3 yıl. Böylece "aynı 7 puanlık fark bir satırda önemsiz, öbüründe
küçük fark" durumu görünür oluyor. Ortak anlam kutunun **içinde mi dışında mı** sorusunda korunuyor,
kutunun boyunda değil.

**Neden daha anlaşılır olabilir:** SMD kavramı gerekmiyor. Öğretmen "%22 ile %30" ya da "44 yaş ile
42 yaş" görüyor ve farkın büyüklüğünü kendi biriminde algılıyor. Aynalı eksen ve işaretli sayı
çelişkisi ortadan kalkıyor: sol/sağ yön yok, iki grubun kendi işareti var.

**Maliyet ve risk:**
- **Çekirdek gerekebilir.** Taslak, kutuyu ve ölçeği çekirdeğin yuvarlanmış metinlerinden ("%22,2",
  "44,08 (12,31)") yeniden hesaplıyor. 0,1 sınırına çok yakın satırlarda yuvarlama yüzünden ▲ ile
  kutu çelişebilir. Doğru uygulama için çekirdek `GrafikDegeri`'ne satırın ölçek uçlarını ve kutu
  sınırlarını (ya da SMD paydasını) eklemeli. Bu bir çekirdek ve ts-rs tip değişikliği, altın
  dosyaları da etkileyebilir.
- Sayısal ölçek için "ortalama ± 2 SS" bir varsayım. Gerçek en küçük ve en büyük değer de olabilir;
  o da çekirdekten gelmeli. Karar gerekiyor.
- Gösterim yoğun: her satırda iki uç etiketi, iki nokta, bir çubuk ve bir kutu. Satır aralığı biraz
  açıldı, grafik bugünkünden uzun değil (610 ile 600 css px).
- Telefon: 390 px'te çizgi çok kısalıyor, noktalar üst üste biniyor, açıklama kutusu kesiliyor
  (`B-gercek-degerler-390.png`). Dar ekranda ayrı bir düzen gerekir (örneğin uç etiketlerini çizginin
  altına almak). Bu, en büyük iş kalemi.
- Renk: Lejantta Deney mavi, ama küçük fark satırlarında dolu nokta turuncu. Lejanta "turuncu: küçük
  fark" eklenmeli ya da nokta mavi kalıp yalnızca çubuk turuncu olmalı.
- Erişilebilirlik: Deney ve Kontrol hem renkle hem biçimle (dolu / halka) ayrılıyor. ▲ yazıyla
  duruyor. Ekran okuyucu metni bugünküyle aynı kalabilir.
- Tasarım §6'nın büyük kısmı (aynalı eksen, şerit, yön yazıları, eksen adımları) bu seçenekte
  geçersiz olur. Kılavuz 6.2 baştan yazılır. Bu, kararların en çok değiştiği seçenek.

**Metin değişiklikleri:**
- Değişen okuma notu: "Nokta ortadaki çizgiye ne kadar yakınsa iki grup o bilgide o kadar benzer.
  Gölgeli alan: ihmal edilebilir fark." metni şöyle olur: "Her satırda iki nokta iki grubun değeridir:
  dolu nokta {deney}, boş halka {kontrol}. Dolu nokta gölgeli alanın içindeyse fark ihmal edilebilir."
- Eklenen lejant: "{deney}", "{kontrol}", "ihmal edilebilir fark".
- Eklenen ölçek notu: "Her satır kendi ölçeğinde çizilir: oranlarda %0–%100, sayısal bilgide uçtaki
  sayılar (ortalama ± 2 standart sapma). Gölgeli alan, o satırda ihmal edilebilir sayılan farktır
  ({kontrol} değerinin çevresinde)."
- Eklenen uç etiketleri: "%0", "%100" ve sayısal satırda iki sayı.
- Kaldırılan: "ihmal edilebilir fark (±0,1)", "{deney} grubunda daha fazla", "{kontrol} grubunda daha
  fazla", "Standartlaştırılmış ortalama farkı", eksen adımları (0,1 / 0,2 …), sütun başlığı "Fark"
  ve SMD sayıları.
- Değişmeyen: başlık cümlesi, "Birebir eşit dağıtılan bilgiler", "Aynı bilgiler aşağıdaki tabloda".

---

## C: Önce özet cümleler, grafik katlı (`C-ozet-kapali.png`, `C-ozet-acik.png`)

**Kullanıcı ne görür:** Başlık cümlesinin altında yalnızca küçük farkı olan satırların listesi var.
Her biri tek bir cümle: "▲ **İl · İstanbul**: Kontrol grubunda daha fazla (Deney %22,2 · Kontrol
%29,6)". Altında "● Grafikteki diğer 5 satırda iki grup birbirine çok yakın." yazıyor. Bugünkü
grafik, okuma notuyla birlikte, kapalı bir "› Ayrıntılı grafik" bölümünün içinde ve hiç
değiştirilmedi.

**Neden daha anlaşılır olabilir:** Sonuç kartı yalnızca "Öğrenim: ▲ Küçük fark" diyor. Bu liste
**hangi seçenekte, hangi yönde, hangi değerlerle** olduğunu düz Türkçeyle söylüyor. Grafiği okumak
gerekmiyor. Yön sözcükleri bugünkü "{grup} grubunda daha fazla" metninin kendisi, yani yeni bir kavram
yok. Grafiği isteyen yine buluyor; kılavuzdaki 6.2 görseli değişmeden kalabilir (yalnızca açılış adımı
eklenir).

**Maliyet ve risk:**
- Yalnızca arayüz değişiyor. Cümleler çekirdeğin mevcut `grafik` metinlerinden ve `isaret`ten
  kuruluyor. Çaba küçük ya da orta (sıralama, uzun listede kısaltma kuralı).
- Liste uzun olabilir: çok seçenekli bir bilgide 10'dan fazla ▲ satırı çıkabilir. "En büyük 5 fark +
  've {k} satır daha'" gibi bir kural gerekir.
- Grafik varsayılan olarak gizli olduğu için grafiği hiç görmeyen kullanıcı olur. APA raporu yazan
  araştırmacı bir tık daha atar.
- Başlık "3 bilgide …" diyor, liste 8 satır gösteriyor. Bilgi ile seçenek ayrımı bugün de var, ama
  burada yan yana görünüyor. Liste bilgi adına göre gruplanabilir.
- Telefon: Düz metin olduğu için en sorunsuz seçenek bu. Cümleler satır kırarak akıyor.
- Erişilebilirlik: Liste gerçek bir `<ul>`; ekran okuyucu grafikten önce düz cümleleri okuyor (en iyi
  sonuç). `<details>` klavyeyle açılıyor.
- Kılavuz testlerinin `love-grafigi` görünürlük beklentisi bir tık sonrasına kayar.

**Metin değişiklikleri:**
- Eklenen satır cümlesi: "{bilgi} · {seçenek}: {deney|kontrol} grubunda daha fazla ({deney} {değer} ·
  {kontrol} {değer})". Sayısal bilgide "{bilgi}: …", eksikte "{bilgi} · eksik: …".
- Eklenen kalan satırlar cümlesi: "Grafikteki diğer {n} satırda iki grup birbirine çok yakın."
- Eklenen açılır başlık: "Ayrıntılı grafik".
- Taşınan: okuma notu "Nokta ortadaki çizgiye …" artık açılır bölümün içinde.
- Değişmeyen: başlık cümlesi ve grafiğin bütün metinleri.

---

## Öneri

**Önerim C + A'nın rozeti**, yani önce düz cümleler, grafik katlı ve katlı grafikte satır rozetleri.
Tek başına seçmem gerekirse **C**.

Gerekçe: Yalnızca arayüz değişiyor, çekirdek ve altın dosyalar değişmiyor, telefonda sorunsuz, ve
v0.3.0'ın grafik kararlarını bozmuyor (grafik aynen kalıyor). Öğretmenin asıl sorusu olan "neresi
farklı, hangi grupta daha çok?" sorusunu grafiksiz yanıtlıyor.

B en "kavramsız" seçenek, ama çekirdek değişikliği, satır başına ölçek açıklaması ve dar ekran düzeni
gerektiriyor. v0.3.1'in sıkı takviminde en riskli olanı.

**Katılımcı yanıtına göre seçim:**
- "Standartlaştırılmış ortalama farkı / 0,170 ne demek, birimi ne?" ya da "yüzdeleri görmek
  istiyorum" → **B** (kavramı tamamen kaldırır). İkinci tercih C (değerleri cümlede verir).
- "Hangisi iyi, hangisi kötü bilemedim", "üçgen ne demek?" → **A** (her satırda sözcükle hüküm).
- "Sağ/sol karıştı", "eksi sayı neden sağda?", "hangi grup fazla anlamadım" → **C** (yönü cümleyle
  söyler). A yetmez, B de çözer ama pahalı.
- "Çok kalabalık, nereye bakacağımı bilemedim" ya da "grafiğe hiç bakmadım" → **C** (grafiği ikinci
  plana alır).
- "Grafik güzel ama küçük farkın büyüklüğünü sezemedim" → **B**.

## Uygulama notu (taslağın kendisi)

Taslak kodu atılacak çalışma kopyasında: `web/src/ui/LoveGrafigi.tsx` (seçim
`window.__grafikSecenegi`). Görüntü betiği `web/deneme/cek.deneme.ts` ve
`web/deneme/playwright.deneme.config.ts` içinde. Kılavuzun üreticisi (`gorseller.gorsel.ts`)
yalnızca yayımlanan v0.3.0 HTML'iyle (SHA denetimi) çalıştığı için kullanılmadı. Onun akışı ve
ayarları (pencere 940, ölçek 2, açık tema, tr-TR, Cinsiyet eşit dağıt, aynı tohum) küçük bir
Playwright betiğinde tekrarlandı.
