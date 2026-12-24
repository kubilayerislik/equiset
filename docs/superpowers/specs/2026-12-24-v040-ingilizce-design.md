# v0.4.0 — Türkçe ve İngilizce arayüz: tasarım

Kayıt tarihi: 24 Aralık 2026 · Durum: **taslak; kararlar bölümü proje sahibinin onayıyla yazıldı, geri kalanı
yazılıyor.**

Kaynaklar: `docs/v040-istekler.md` (§1–4 ve "Tasarım sırasında dikkat"), `docs/v100-yol-haritasi.md` (v0.4.0
kapsamı ve kapısı), v050 dalındaki `docs/superpowers/specs/2026-12-21-v050-analiz-metinleri.md` (terim sözlüğü,
başlangıç noktası).

## Proje sahibinin kararları (24 Aralık 2026)

1. **Dil anahtarları: tek düzen, seçenek (a).** Rust'ta bir metin yapısı ve onun `TR` ve `EN` örnekleri;
   TypeScript'te aynı tipteki iki nesne. Bir dilde eksik metin derlemeyi durdurur.
   - İçinde sayı ya da ad geçen metinler her dilin kendi kalıbıyla yazılır, parçaların uç uca eklenmesiyle değil:
     Rust'ta biçim işlevi, TypeScript'te işlev. Örnek: Türkçe "%{düzey} güven aralığı", İngilizce "{düzey}%
     confidence interval". İngilizcedeki tekil–çoğul da böyle çözülür.
   - v0.5.0'daki `…_ONCE`/`…_SONRA` parçaları bu biçime geçer (v050 v040'ın üzerine taşınırken).
2. **Sayfaları bulma: seçenek (a).** Parametreler, `bicim_surumu` satırından tanınır (v0.1.0'dan beri bütün
   sürümlerde var). Yeni dosyalarda Parametreler'e sayfaların görev → ad eşlemesi yazılır. Eşlemedeki ad bulunamazsa
   (kullanıcı sayfanın adını değiştirdiyse) okuyucu hata vermeden önce iki dildeki varsayılan adları da dener.
   `bicim_surumu`'nun artıp artmayacağı bu tasarımda önerilir. Altın dosyaların yenilenmesi proje sahibinin
   onayıyla yapılır.
3. **Hata iletilerindeki adlar: seçenek (a).** Sayfa ve sütun adı dosyada nasıl geçiyorsa öyle yazılır;
   bulunamazsa iki dildeki ad birlikte yazılır ("“Atama” / “Assignment” sayfası yok").
4. **Terim sözlüğü ve İngilizce taslak metinleri** uygulayıcı tarafı hazırlar; kesin metinleri proje sahibi
   verir. v1.0 kapı sınavını yapacak akademisyen sözlüğü ve İngilizce metinleri önceden görmez: kapı, Türkçe
   bilmeyen birinin arayüzü yardımsız kullanabilmesini ölçer. Sözlüğü gerekirse başka biri okur.
5. **B1–B3** (`docs/v040-istekler.md` §4.2).
   - B1: Bilgiler'deki ızgarada kartların bulunduğu satır içeriğe göre hizalanır, ayırıcı içeriğin hemen altında
     durur; okuma ve klavye sırası değişmez. Uygulamadan önce önce/sonra ekran görüntüleri proje sahibine gelir;
     görsel onayı proje sahibi verir.
   - B2: (a) "türü değiştir"den sonra 20'den fazla seçenekli olan sütunda da mevcut çok seçenek uyarısı çıkar;
     (b) ayrıntılı grafikte 20'den fazla seçenekli bilgiler kapalı başlar. (b) bir görünüm ayarıdır, ölçüme
     bağlanmaz.
   - B3: Gerçek hatalarda kod "Hata kodu: …" etiketiyle görünür; yönlendirme iletilerinde kod görünmez. Kodlar
     dilden bağımsızdır. Hangi kodun "hata", hangisinin "yönlendirme" olduğu bu tasarımda liste olarak verilir.
6. **Ulaşılamayan eşik: yalnızca kanıtlanabilir durum.** Tek bir sütunun tek başına koyduğu alt sınır,
   M ≥ d_j,min² / V_jj, eşik a'yı aşıyorsa atama imkânsızdır. Bu, eksik göstergelerini ve M'deki iki değerli
   sütunları kapsar.
   - Tabakasız tasarımda d_j,min tam hesaplanır.
   - Tabakalı tasarımda yalnızca kanıtlanabildiği yerde uygulanır; hesaplama yolu bu tasarımda önerilir.
   - Denetim çekilişten önce yapılır. İleti sütunu adıyla söyler ve üç çözümü verir: boş hücreyi doldurmak,
     «Gruplara alma», o bilgiyi kapatmak. Metni proje sahibi verir.
   - Öteki durumlar ve yöntem düzeyindeki çözüm, kapsam ölçümünden sonra ayrıca ele alınır.
7. **Hücre değerleri: seçenek (a).** Değerler dosyanın dilinde yazılır; okuyucu iki dili de tanır. Makinenin geri
   okuduğu bütün değerlerin listesi bu tasarımda verilir; atanmama nedenleri dışında en azından tabaka etiketleri
   ("Tüm katılımcılar", "Az kişili seçenekler") ve seçenek adları ("Eksik", "Diğer") de listeye girer.
8. **v050'nin v040'ın üzerine taşınması** planda ayrı bir adımdır (onaylandı).
9. **Yerel Firefox.** Firefox yerelde koşulmaz; yerel takımın e2e adımı yalnızca Chromium ve WebKit ile koşar.
   Yerel CI betiği Firefox'u varsayılan olarak koşuyorsa bunu düzeltmek planda küçük bir görevdir.
