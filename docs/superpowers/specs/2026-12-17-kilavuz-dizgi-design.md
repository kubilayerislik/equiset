# Kullanım kılavuzu PDF'inin kitap dizgisi (Typst) — kısa tasarım

Tarih: 17 Aralık 2026. Dal: `kilavuz-tasarim` (main'den, worktree `../equiset-kilavuz-tasarim`).
v0.3.1'den bağımsızdır; v0.3.0 kılavuzunu (yayımlanan `equiset-v0.3.0.html`) anlatmaya devam eder.

## Amaç

Bugünkü PDF, yazdırılmış bir Markdown dosyası gibi görünüyor. Pilot katılımcılarının çoğu PDF'i ekranda,
aracın yanında açık tutarak okuyacak; bir kısmı yazdıracak. Hedef, gerçek bir yazılım kılavuzu havası:

- kapak, künye, sayfa numaralı içindekiler;
- kısım ve bölüm açılışları, üst bilgi;
- numaralı şekiller ve uyarı kutuları;
- düzenli SSS ve sözlük.

Örnek alınan yapı: braydenlook.github.io/jamovi-handbook (Quarto + Typst, "orange-book" tarzı). Yapısı
alınır; renkleri, kapağı, bölüm çerçevesi ve görselleri kopyalanmaz.

## Değişmeyecekler (karşı hedefler)

- **Metin değişmez.** İzin verilen değişiklikler yalnızca şunlar:
  - uyarı kutularına alma (kutuya giren "**Önemli:**" gibi ön ekler atılır);
  - çapraz göndermeleri biçimlendirme ("bkz. 4.2, s. 12");
  - yöntem kılavuzu göndermelerini sadeleştirme ("Yöntem kılavuzu, §2.6");
  - yeni hızlı başlangıç sayfası;
  - 5. bölümün girişindeki kontrol listesi kutusu (Önemli kutusunun hemen ardında);
  - üç kısım tanıtım cümlesi;
  - şekil alt yazıları;
  - SSS konu başlıkları;
  - 4.2'deki tür önerisi cümlesinin onaylı düzeltmesi;
  - giriş cümlesi (onaylı): "Ekrandaki düğme ve başlık adları çerçeve içinde (örneğin [[Devam]]), ekranda çıkan
    iletiler *tırnak içinde eğik* yazılmıştır.";
  - künyede yeni satır (onaylı): "Bu baskı: 17 Aralık 2026";
  - künyede telif ve lisans cümlesi (onaylı): "© 2026 Kubilay Erişlik. Bu kılavuz CC BY 4.0 lisansıyla
    paylaşılmıştır. Equiset MIT lisanslıdır."
- `[[…]]` / `{{…}}` denetimi, `metinler.json` testi ve SHA kuralları aynen geçerli. Yeni metinlerdeki
  etiketler de teste girer.
- Ağ isteği yok. Hazır Typst şablonu ya da Typst Universe paketi yok.

## Yaklaşım (proje sahibinin kararı)

Typst 0.15.1 kullanılır; kurulumu `cargo install typst-cli --locked --version 0.15.1`. Paged.js
değerlendirildi ve elendi.

Markdown tek kaynak kalır. `marked` belirteçlerinden Typst kaynağı üreten bir çevirici
(`web/kilavuz/typst.ts`) ve elle yazılmış bir şablon (`web/kilavuz/sablon/kilavuz.typ`) olur. PDF şu
komutla derlenir:

```
typst compile --root <depo> --ignore-system-fonts --font-path docs/kullanim-kilavuzu/yazitipleri
```

`set document(date: …)` sabittir: aynı girdiden bayt bayt aynı PDF çıkar. Bu, iki üretimle sınanır.
Tarihin tek kaynağı `typst.ts`'teki `BASKI_TARIHI`'dir (17 Aralık 2026): belge tarihi, kapak ve künyedeki
ay ve künyedeki "Bu baskı" satırı ondan türer; saat okunmaz.

## Görünüm kararları (örnek sayfalarla onaylandı)

- **Yazı tipleri:**
  - Gövde Libertinus Serif (Typst'e gömülü), 10,8 pt, iki yana yaslı, `lang: "tr"`, heceleme açık.
  - Başlıklar ve arayüz etiketleri Inter 4.1 (OFL). Beş ağırlık ve `OFL.txt` depoda,
    `docs/kullanim-kilavuzu/yazitipleri/` altında.
- **Palet:** `web/src/tema.css`.
  - Vurgu #0071E3.
  - Önemli kutusu mor (#8250DF), Not mavi, İpucu yeşil, Dikkat turuncu.
- **Kapak:**
  - Yalnızca "Kullanım kılavuzu", "Equiset", "Sürüm 0.3.0", "Aralık 2026".
  - Terazi kolunda aynı düzende iki grup: biri dolu, biri halka noktalar.
- **Kısımlar:**
  - I. Başlarken (1–2), II. Adım adım (3–6), III. Sonuçlar ve sonrası (7–8), Ekler (SSS A, sözlük B).
  - Açılış sayfasında büyük Roma rakamı, tanıtım cümlesi ve sayfa numaralı küçük içindekiler var.
  - Tanıtım cümleleri (onaylı):
    - I: "Equiset'in ne yaptığı ve katılımcı listenizin nasıl hazırlanacağı."
    - II: "Dosyayı seçmekten sonucu okumaya kadar programın beş ekranı."
    - III: "Excel çıktısını okumak, atamayı yeniden üretmek ve ayarları yeniden kullanmak."
    - Ekler'de cümle yok.
- **Bölüm başlığı (seçenek B):**
  - Sol kenar boşluğundan taşan mavi numara şeridi.
  - "BÖLÜM 4 · ADIM 2" etiketi, iri başlık ve kısa vurgu çubuğu.
  - Bölüm ve ek açılışları yeni sayfada başlar; bu sayfalarda üst bilgi yoktur, sayfa numarası alttadır.
- **Alt bölüm numaraları** sol kenar boşluğunda. Üst bilgide alt bölüm adı ve sayfa numarası var: sayfada
  başlayan alt bölüm varsa onun adı, yoksa son alt bölüm.
- **Şekiller:**
  - İnce çerçeveli, yuvarlak köşeli kart; alt yazı "Şekil 4.1 — Adım 2: Bilgiler ekranı". Numara bölüm
    başına sayılır.
  - Tek satırlık görüntüler dar (%64), ekran görüntüleri geniş; Şekil 5.2 %90, Şekil 6.1 %91
    (en küçük yazı en az 6 punto).
  - Şekiller metnin akışında durur. Büyük şekillerde `placement: auto` denendi ve alınmadı: bölüm sonu
    boşluklarını azaltmıyor, Şekil 4.1 ve 5.1'i bölüm başlığının üstüne, 6.5'in açıklamalarını şeklin önüne
    geçiriyor.
  - Varyant görsellerinde "Değiştirilmiş örnek dosya" etiketi olur; Markdown'daki eğik not satırı bu
    etikete dönüşür.
- **Uyarı kutuları:**
  - Kaynak, GitHub uyarı sözdizimi: `> [!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]`.
  - Görünüm: simgeli başlık bandıyla Not, İpucu, Önemli, Dikkat.
  - Siyah-beyazda da ayırt edilir: simge farklı; çerçeve ince düz, kesikli, kalın ya da daha kalın.
  - Kutudaki ilk paragraf tamamen kalınsa kutunun başlığı olur. Kontrol listesi kutusu böyle yazılır.
- **İşaretler:** ①…⑳ metinde görsellerdeki mavi daireyle aynı görünür. Madde başındaysa madde noktası
  yerine geçer.
- **Arayüz etiketleri ve iletiler:**
  - `[[…]]` Inter ile, ince çerçeveli zemin üzerinde; satır aralığını büyütmez.
  - `{{…}}` tırnak içinde eğik.
- **Büyük harf:** büyük harfli bütün etiketler Türkçe dönüşümle yazılır (`buyuk()`: i→İ, ı→I). Bir test
  şablonda düz `upper(` kullanımını yasaklar.
- **Çapraz göndermeler:** metindeki "bkz. 4.2" ve "bkz. 2. bölüm" tıklanabilir olur ve
  "bkz. 4.2, s. 12" biçiminde sayfa numarası eklenir; metin aynı kalır. Bir paragrafa, maddeye ya da
  kutuya giden gönderme görünmez yorumla bağlanır ve o öğenin sayfasını basar: hedefin önünde kendi
  satırında (maddede ilk satır) `<!-- çapa: ad -->`, göndermede numaraya bitişik
  `bkz. 6.2<!-- çapa: ad -->`. Tanımsız, yinelenen, kullanılmayan ya da bölüm dışı çapa çeviriyi durdurur.
- **Yöntem kılavuzu göndermeleri:**
  - Markdown'da `[docs/kilavuz.md](kilavuz.md#<çapa>)` biçiminde yazılır.
  - Çapa GitHub'ın başlık kimliği kuralıyla üretilir: küçük harf, noktalama silinir, boşluk → `-`,
    Türkçe harfler korunur. Bağlantı GitHub'da da doğru yere gider.
  - PDF'te "Yöntem kılavuzu, §N" olarak görünür ve `blob/v0.3.0/docs/kilavuz.md#<çapa>` adresine
    tıklanır.
  - GitHub adresi metinde yalnızca künyede geçer.
  - Bir test, `v0.3.0:docs/kilavuz.md` başlıklarından aynı kuralla çapaları üretip her göndermeyi
    karşılaştırır.
  - Ayrıca her gönderme elle denetlenir: gönderilen bölüm cümlenin konusunu anlatıyor mu? Liste PR'a
    eklenir.
- **SSS** konu gruplarına ayrılır. Konu başlıkları Markdown'da `###` olarak durur: Dosya; Bilgiler;
  Gruplar ve sonuç; Kayıt ve gizlilik; Hata iletileri. **Sözlük** iki sütunludur; tanımın ilk harfi
  yalnızca dizgide büyütülür.
- **Sayfa akışı:** yalnız kalan başlık olmaz (`sticky`).
  - Görselden hemen önce gelen ve dizgide en çok iki satır tutan paragraf, görselle bölünmez bir blok olur;
    başlık da bu bloğa yapışıktır. Satır sayısı gerçek yazı tipi ve metin genişliğiyle ölçülür.
  - Sayfanın üçte birinden büyük boşluk bölüm içinde olmaz (test denetler, sayfayı ve büyüklüğü yazar).
    Bölüm sonunda olabilir: bölümler yeni sayfada başlar. Bölüm içi boşluk şekil genişliğiyle kapatılır.
  - Tam dizgide her sayfa ayrıca Read ile denetlenir.

## Yeni metinler (proje sahibi PR'da okur)

- **Hızlı başlangıç sayfası:** beş adım, `[[…]]` etiketleriyle.
- **"Grupları oluşturmadan önce kontrol edin" kutusu:** yalnızca kılavuzda zaten yazan uyarılardan;
  açık bilgiler, türler, eşit dağıtma kutuları, grup büyüklükleri, denge hassasiyeti.
- **4.2'deki tür önerisi cümlesi** (onaylı istisna). `suggest.rs` kuralına göre, v0.3.0'da birebir
  doğrulandı. Kural: bütün dolu hücreleri sayı olan, başında sıfır olan sayı içermeyen ve farklı değer
  sayısı min(10, dolu hücre sayısının yarısı)'ndan büyük olan sütun Sayı'dır. Önerilen metin:
  "Program, yalnızca sayı içeren ve 10'dan fazla farklı değeri olan sütunları Sayı, daha az farklı
  değeri olanları seçenek olarak tahmin eder. Listede 20'den az dolu hücre varsa sınır, dolu hücre
  sayısının yarısıdır. Başında sıfır olan sayılar (ör. 007) seçenek sayılır." Bağlantı kaldırılır.
  `docs/v031-istekler.md`'ye şu not düşülür: v0.3.1 yöntem kılavuzu tür önerisi kuralını anlatmalı.

## Görseller

Görseller yayımlanan v0.3.0 dosyasından (SHA afcc95d3…) yeniden üretilir. Kırpım kart sınırına göre
yapılır; soldaki gri şerit kalkar. `metinler.json` aynı kurallarla yeniden yazılır.

Baskıdaki yazı büyüsün diye görsellerin çoğu dar pencerede (900–1020 px) alınır; genişlikler
`gorseller.gorsel.ts`'te görsel başına yazılıdır. Üretici her dar görselin yerleşimini 1280 px ile
karşılaştırır (`yerlesim.ts`): öğe kümesi, sıra, satır ve sütun yerleri ile satır kırılmaları aynı olmalı,
değilse durur. Tek izin (onaylı): `sonuc-karti`'nde paragraf içi satır kırılması serbest.

İşaret daireleri baskıda bütün görsellerde 9 puntodur (`isaret.ts`, `ISARET_CAPI`). CSS boyu, görselin
şablondaki baskı genişliğinden ve kırpımın genişliğinden hesaplanır. Üretici, alınan PNG'deki çapı ölçer
(±%2); çap tutmazsa ya da bir işaret metnin üzerine gelirse durur.

## Bitiş

- Bütün sayfalar Read ile denetlenir.
- Bağlamı olmayan bir alt ajana "profesyonel bir yazılım kılavuzu gibi mi; nerede amatör kalıyor?" diye
  sorulur; bulgular düzeltilir.
- Kurulum README'ye yazılır. PR açılır; göndermelerin elle denetim listesi PR'a eklenir.
