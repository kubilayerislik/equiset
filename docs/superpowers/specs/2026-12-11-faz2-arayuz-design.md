# Faz 2: arayüz, paketleme ve kapı — tasarım (2b + 2c)

Tarih: 11 Aralık 2026 · Kaynak: `docs/faz2-kontrol-listesi.md`, `docs/faz1a-ertelenenler.md` ("2b'ye devredilenler" ve "Proje sahibinin kararları"), 2a planı (`docs/superpowers/plans/2026-12-11-faz2a-wasm-worker.md`), Faz 1 tasarımı, bu tasarım görüşmesi ve onaylanan tıklanabilir taslak (`.superpowers/brainstorm/…/akis-v13.html`, depoya girmez).

Bu belgede "(benim kararım)" ile işaretli maddeler proje sahibinin değil, tasarımı yazanın önerisidir; proje sahibi düzeltebilir. İşaretsiz maddeler kontrol listesinden, ertelenenler belgesinden ya da bu görüşmede proje sahibinin verdiği kararlardan gelir.

## 1. Amaç ve neden

2a, çekirdeği tarayıcıda çalıştıran altyapıyı kurdu: base64 gömülü WASM, Worker el sıkışması, komut kuyruğu, dilimli ve iptal edilebilir atama, sonuç xlsx'inin indirilmesi. Ekran ise hâlâ geliştirici için bir deneme yüzeyi.

Faz 2'nin geri kalanı aracı, istatistik bilmeyen bir araştırmacının tek başına kullanabileceği hâle getirir. Proje sahibinin ilkesi:

> Kullanıcı yalnızca üç şeyi görmeli: **dosyamı ver**, **hangi bilgilere göre dengeleyeyim**, **gruplarım dengeli mi**. Teknik ayrıntılar varsayılan olarak gizli. Ekran başına tek ana iş ve tek belirgin düğme. Bütün metinler düz Türkçe, istatistik terimsiz.

- **2b:** beş ekranlı arayüz ve onun gerektirdiği çekirdek eklemeleri (şablon, canlı kişi sayısı, girdi özeti, `Option<f64>`, yapılandırma denetimleri).
- **2c:** paketleme ölçümleri, erişilebilirlik ve kontrast denetimi, tarayıcı ile yerel çekirdek arasında bayt eşitliği, Faz 2 kapısı.

## 2. Hedefler, hedef dışı olanlar, anti-hedefler

**Hedefler**

- Beş ayrı ekran: Dosya → Hangi bilgiler dengelensin? → Gruplar → Oluşturuluyor → Sonuç.
- Ayar şablonu: dışa aktarma ve içe aktarma (şablon JSON'u ya da önceki sonuç xlsx'i), sütun eşleştirmesi.
- Bütün hata ve uyarı kodlarının düz Türkçe metinleri; bütün iletiler `web/src/hatalar.ts`'te.
- Klavyeyle tam kullanım; renge ek olarak simge ya da metin.
- Tailwind v4 ile, derlemede HTML'e gömülü, onaylanan palet ve kurallarla görünüm; açık ve koyu tema.
- 2c: boyut ve hazır olma süresi ölçümü, axe-core kontrast denetimi, tarayıcı = yerel bayt eşitliği, üç motorda uçtan uca testler, elle denetim.

**Hedef dışı (Faz 2)**

- Analiz modu, randomizasyon testi, sonuç dosyasından atamanın yeniden üretilmesi (Faz 4). Şablon yeniden üretim aracı değildir (bkz. 6).
- İkiden fazla grup, değişken ağırlıkları (v2).
- Kesilen bir atamanın başka bir oturumda sürdürülmesi.
- Arayüzün İngilizce ya da başka dile çevrilmesi.

**Anti-hedefler (çalışsa bile başarısızlık sayılır)**

- Ana ekranlarda M, a, r, p_a, SMD, p-değeri gibi terimlerin ya da yalnız başına hata kodlarının görünmesi.
- Aynı girdi, aynı ayarlar ve aynı başlangıç sayısıyla tarayıcının, yerel çekirdekten bayt olarak farklı bir sonuç dosyası üretmesi.
- Kullanıcının, sonuçlardan beğendiğini seçmeye (aynı dosyayı tekrar tekrar atamaya) arayüz tarafından kolaylıkla yönlendirilmesi.
- Herhangi bir ağ isteği; CDN'den yazı tipi, stil ya da betik yüklenmesi.
- Renkli zemin üstünde okunmayan metin; yalnızca renkle anlatılan durum.

## 3. Kısıtlar

- Proje kuralları (CLAUDE.md): saf Rust çekirdek; WASM bağlamaları `crates/wasm`; arayüz TypeScript; tek HTML, `file://` ile açılır; ağ isteği yok; aynı girdi + tohum + sürüm = bit düzeyinde aynı sonuç; depoda gerçek katılımcı verisi yok; arayüz metinleri Türkçe.
- Mevcut yığın korunur: React 19.3.1, Vite 8.4.1, `vite-plugin-singlefile` 2.3.4, `@vitejs/plugin-react`. Eklenen bağımlılıklar tam sürümle sabitlenir (mevcut uygulama).
- Çekirdekten gelen bütün sonuç tipleri ts-rs ile üretilir (2a kararı); elle TS tipi yazılmaz. CI üretilen tiplerin güncelliğini denetler.
- 2a'nın Worker protokolü ve komut kuyruğu kuralı geçerlidir: kuyruk yalnızca "ready" öncesi komutlar içindir; bir iş sürerken yeni atama komutu kuyruğa alınmaz, arayüz düğmeyi pasif tutar; iptal ayrı bir mesajdır.
- Çekirdek saati okumaz; oluşturulma zamanı yapılandırmadaki `created_at_unix_ms`'ten gelir (arayüz `Date.now()` verir).

## 4. Yaklaşımlar

Görüşmede üç kez yaklaşım seçildi:

1. **Ekran düzeni.** İlk taslak bütün adımları ve teknik ayrıntıları tek uzun sayfada gösteriyordu; proje sahibi "fazla karışık" bularak reddetti. Seçilen: her an tek ekran, adım göstergesi, Geri + tek Devam, teknik ayrıntılar katlı. Alternatif olan "tek sayfada sekmeler" de aynı nedenle elendi.
2. **Şablonun amacı.** (a) yeni çalışmada ayarları yeniden kullanmak, (b) geçmiş atamayı yeniden üretmek. Seçilen (a); (b) sonuç dosyasının Parametreler JSON'u ve Faz 4'ün işi. (b), "her çalışma için bir kez" ilkesiyle de çelişiyordu.
3. **Love grafiği satırları.** (a) düzey başına, değişken altında gruplu; (b) değişken başına tek satır, en büyük |SMD| ile. Seçilen (a), katlama kurallarıyla (bkz. 5.5).

Yönlendirme için kütüphane (react-router vb.) yerine küçük, elle yazılmış bir adım durumu + `#adim-N` eşlemesi (benim kararım): beş sabit ekran ve özel geçmiş kuralı (bkz. 5.0) için bir kütüphane gerekmez; tek HTML boyutunu da büyütmez.

## 5. Akış ve ekranlar (2b)

### 5.0 Ortak davranış

- **Tek ekran.** Her an yalnızca o anki adım görünür. Üstte küçük adım göstergesi (noktalar + "Adım 3 / 5"); sağda tema düğmesi (bkz. 7.2).
- **Alt çubuk.** Her ekranın altında "Geri" ve tek belirgin "Devam" (ekrana özgü adla: "Grupları oluştur" gibi). Adım tamamlanmadan Devam pasiftir; nedeni düğmenin yanında kısa bir cümleyle yazar ("Maaş sütunu için bir seçim yapın."). Dar ekranda neden metni alt satıra iner.
- **Adres ve geçmiş.** Adres çubuğunda `#adim-N`. Tarayıcının geri/ileri düğmeleri adımlar arasında gezinir; girilen bilgiler kaybolmaz (durum bellekte, ekranlar yalnızca görünüm). Kural: geçmiş her zaman adım sırasını izler.
  - İleri gitmek geçmişe kayıt ekler; geri gitmek (ekrandaki Geri, Sonuç'taki "Ayarlara dön") yeni kayıt **eklemez**, geçmişte geri sarar. Böylece ekrandaki Geri ve tarayıcının geri düğmesi her zaman bir önceki adıma döner (taslakta bulunan hata: "Ayarlara dön"den sonra Geri, Sonuç'a dönüyordu).
  - "Oluşturuluyor" geçmişe girmez: bitince Sonuç ile yer değiştirir (`location.replace`). Sonuç'tan geri → Gruplar.
  - Henüz açılmamış bir adıma adresle gidilirse izin verilen en ileri adıma yönlendirilir. Sayfa yenilenirse durum kaybolur ve Dosya ekranına dönülür (benim kararım; dosya baytları yeniden seçilmeden geri yüklenemez).
- **Geçiş efekti.** Adım değişirken kısa (≈200 ms) kayma + solma; yön ileri/geri'ye göre. `prefers-reduced-motion: reduce` ise efekt yok. **Aynı ekranda** yeniden çizimde (anahtar açma, seçim) efekt oynamaz; kaydırma konumu ve odak korunur (taslakta bulunan hata: her anahtarda ekran kararıyordu).
- **Odak.** Adım değişince odak yeni ekranın başlığına taşınır (ekran okuyucu için). Aynı ekrandaki değişiklikte odak değişikliği yapan öğede kalır.
- **Genişlik.** İçerik en çok 1.120 px; kenar boşlukları ve başlık boyutu ekran genişliğine göre ölçeklenir. 900 px üstünde bilgi listesi ve sonuç durum listesi iki sütun; altında tek sütun. 390 px genişlikte yatay kaydırma olmaz.
- **Teknik ayrıntılar** (M, a, r, p_a, SMD, p-değeri) varsayılan olarak katlı "Ayrıntılı denge raporu"/"Gelişmiş" bölümlerindedir.
- **Tanımsız sayılar** (`null`) her yerde "—" gösterilir.

### 5.1 Dosya

- Büyük bırakma alanı: "Dosyayı buraya bırakın / ya da tıklayıp seçin". Tıklama dosya seçme penceresini açar (`accept=".xlsx,.xls,.xlsb,.ods"`); sürükle-bırak çalışır; klavyeyle odaklanıp Enter/Boşluk ile açılır. Altında: "Dosya bilgisayarınızdan çıkmaz."
- Dosya seçilince kart: dosya adı, kişi sayısı, bilgi (sütun) sayısı, sayfa adı; "Başka dosya" bağlantısı.
- **Sayfa ve başlık satırı otomatik bulunur.** Çekirdeğin mevcut kuralı: veri içeren ilk sayfa, başlık satırı 1. Birden çok veri sayfası varsa kartta "Sayfa: X · değiştir" seçimi; başlık satırı da aynı yerden değiştirilebilir (benim kararım: varsayılan otomatik, değiştirme bağlantı arkasında).
- **Okuma süresi.** `analyzeSheet` büyük dosyada saniyeler sürer (20.000 × 100'de 3–6 sn). Bu sürede kartta "Dosya okunuyor…", belirsiz ilerleme göstergesi, geçen süre ve **İptal**. İptal, kurulum iptali kuralıyla (5.4) Worker'ı sonlandırıp yeniden başlatır.
- Excel olmayan dosya ya da okunamayan dosya: alanın altında düz Türkçe hata + kod (bkz. 8).
- **"Önceki bir çalışmanın ayarlarını kullan"** bağlantısı (bırakma alanının altında): şablon JSON'u ya da önceki sonuç xlsx'i seçilir (bkz. 6). Seçilince "✓ Önceki çalışmanın ayarları kullanılacak (ad)" + "Vazgeç".
- Devam: dosya okunmadan pasif ("Önce bir dosya seçin.").

### 5.2 Hangi bilgiler dengelensin?

- Üstte tek satır: "Kişileri tanıtan sütun: **Kimlik** · değiştir" (kimlik rolü önerisi otomatik; değiştirme bir seçim listesi açar). Kimlik sütunu bulunamazsa engellenmez: "Kişileri tanıtan bir sütun bulunamadı; kişiler Excel satır numarasıyla tanınacak. · seç" (çekirdekte kimlik isteğe bağlıdır; Atama sayfası zaten "Satır no" taşır). Sağında **"Tümü"** anahtarı: hepsi açıksa hepsini kapatır, değilse hepsini açar; yanında durum metni ("Tümü açık", "Tümü kapalı", "4 / 10 açık").
- Her sütun için bir satır: ad, tür kısa metni ("Sayı", "4 seçenek"), açma/kapama anahtarı. Tür otomatik belirlenir; kullanıcıya tür seçimi gösterilmez (benim kararım: tür değişikliği bir "türü değiştir" bağlantısı arkasında, çok nadir gerekir). "Kullanılmayacak" önerilen sütunlar (tarih, tamamen boş, metin) varsayılan kapalı gelir.
- Kategorik sütunda anahtar açıkken: "Her seçeneği gruplara birebir eşit dağıt" onay kutusu = **tabaka** rolü. Çekirdek tabakayı hiç otomatik önermez (Faz 1 kuralı); şablondan gelebilir.
- **Sorun varsa yalnızca o sütunun altında**, düz Türkçe:
  - Ondalık ayırıcı belirsiz (`ONDALIK_AYIRICI_BELIRSIZ`): "Maaş sütununda **12.500** yazıyor. Bu **on iki bin beş yüz** mü, **on iki buçuk** mu?" + iki seçenek düğmesi. Örnek değer çekirdeğin verdiği örneklerden ilki; sayının okunuşu arayüzde üretilir (bkz. 5.2.1). Seçim yapılmadan Devam pasif.
  - Ondalık ayırıcı çelişkili (`ONDALIK_AYIRICI_CELISKI`): "Maaş sütununda hem 3,5 hem 1.234,5 gibi farklı yazımlar var; sayılar güvenle okunamıyor. Sütunu düzeltip dosyayı yeniden seçin ya da bu bilgiyi kapatın." Sütun açıkken Devam pasif.
  - Sayı olmayan hücreler (`SAYI_OLMAYAN_DEGER`): "3 kişide gelir yerine “bilinmiyor” yazıyor. Bu kişilerin geliri boş sayılacak." (bilgi; Devam'ı engellemez).
  - "Diğer" birleştirmesi (öneri varsa): "Az görülen 4 meslek (Pilot, Avukat, Diyetisyen, Mimar) “Diğer” adıyla birlikte ele alınacak. · Ayrı tut" (benim kararım: "Ayrı tut" ile öneri geri alınabilir; çekirdek önerisi varsayılan açık).
  - Çok düzeyli, yinelenen kimlik vb. diğer şema uyarıları aynı yerleşimle.
- **Şablonla gelindiyse** (bkz. 6.3) listenin üstünde bilgi bandı ve yeni sütunlarda "Yeni" rozeti + "Onayla" düğmesi.
- Devam pasif nedenleri (öncelik sırasıyla): ayırıcı seçimi bekleyen sütun; çelişkili sütun açık; onaylanmamış yeni sütun; hiç bilgi açık değil. Kimlik sütununun olmaması Devam'ı engellemez.

**5.2.1 Sayının okunuşu (benim kararım).** "12.500" için iki yorum hem rakamla hem kelimeyle gösterilir; kelimeye çevirme küçük bir TS işlevidir (tamsayı kısmı + "buçuk"/"virgül …" ondalık). 999.999.999'u aşan ya da 3'ten çok ondalık basamaklı örneklerde kelime yerine yalnızca rakam ("12500" / "12,5") gösterilir.

### 5.3 Gruplar

- Başlık "Gruplar"; altında "N kişi gruplara ayrılabilir." **N canlıdır**: eksik veri yöntemine ve açık bilgilere göre anında değişir; "Gruplara alma" seçiliyse "(Bilgisi eksik K kişi gruplara alınmayacak.)".
  - Canlı sayım için çekirdeğe yeni, ucuz bir işlev: satır başına "açık sütunlardan birinde eksik mi" hesabı. `analyzeSheet` yeniden çağrılmaz. Bkz. 9.1.
- İki grup kartı: grup adı (düzenlenebilir, varsayılan "Deney"/"Kontrol") ve kişi sayısı (büyük sayı alanı). Varsayılan `⌊N/2⌋` ve `⌊N/2⌋`. "Eşit böl" düğmesi aynı değeri yeniden kurar. Toplam N'den azsa: "X kişi hiçbir gruba alınmayacak (kim olacağı rastgele belirlenir)."; eşitse "Herkes bir gruba alınacak.".
- Doğrulama (alanın yanında, danger çifti): grup adı "Atanmadı" olamaz; iki ad aynı olamaz; ad en çok 255 UTF-16 birimi; her grupta **en az 2 kişi** (çekirdeğin `GRUP_COK_KUCUK` kuralıyla aynı; arayüz aynı sınırı önceden uygular); toplam N'yi aşamaz. Çekirdekteki tabaka kuralları (her kolda en az 1, küçük tabaka birleştirme) atama sırasında uygulanır; arayüz bunları önceden tahmin etmez.
- **"Gelişmiş"** (katlı):
  - **Denge hassasiyeti:** bölümlü düğme Normal / Sıkı / Çok sıkı = p_a 0,05 / 0,01 / 0,001; Sıkı ön seçili. Altında tek cümle açıklama (Normal: "Hızlı. Gruplar çoğu durumda yeterince benzer olur."; Sıkı: "Önerilen. Gruplar daha benzer olur; birkaç saniye sürebilir."; Çok sıkı: "Gruplar en benzer hâle gelir; büyük listelerde uzun sürebilir.").
  - **Bilgisi eksik kişiler:** "Gruplara al" (varsayılan: sayıda ortalama + eksik göstergesi, kategorikte "Eksik" düzeyi) / "Gruplara alma" (eksik bilgisi olan kişi atanmaz, Excel'de "Atanmadı"). Altında yöntemin düz açıklaması.
  - **Başlangıç sayısı** (tohum): proje sahibinin kararıyla terim **her yerde aynıdır**: arayüzde, Parametreler sayfasındaki Türkçe ayar adında (bugün "Tohum"; anahtar `tohum` değişmez, yalnızca insan için yazılan ad) ve kılavuzda. Kılavuzda ilk geçtiği yerde bir kez "Başlangıç sayısı (tohum, İngilizcede seed)" diye açıklanır; kılavuzun geri kalanında "tohum" kelimesi "başlangıç sayısı" olur. metin alanı (tek aralıklı yazı), "Kopyala", "Yeni sayı". Metin olarak tutulur, çekirdekte `tohum_coz` ile u64'e çevrilir; geçersizse alan yanında hata. Açıklama: "Aynı dosya, aynı ayarlar ve aynı sayı her zaman aynı grupları verir. Bu sayı Excel dosyasına yazılır." İlk değer `crypto.getRandomValues` ile 64 bit.
  - "Ayarları şablon olarak kaydet" (bkz. 6.1).
- Devam = "Grupları oluştur".

### 5.4 Oluşturuluyor

- İki aşama, tek ekran: **"Dosya hazırlanıyor…"** (atayıcı kurulumu: kodlama, tabakalar, ölçüt hazırlığı) → **"Dengeli gruplar oluşturuluyor…"** (çekim dilimleri). Belirsiz ilerleme göstergesi (dönen halka; hareketi azalt açıkken dönmeyen durağan biçim) ve **geçen süre** (saniye). Teknik sayılar (çekim, en küçük M) bu ekranda gösterilmez; "Ayrıntılar" altında görülebilir (benim kararım: katlı küçük satır "142 deneme yapıldı · en iyi değer 9,84").
- **İptal**:
  - Çekim aşamasında: 2a'daki iptal mesajı, bir sonraki dilim sınırında (≤ birkaç yüz ms) işlenir.
  - Kurulum aşamasında (ve Dosya ekranındaki okuma sırasında): Worker sonlandırılır ve ana sayfadaki base64'ten yeniden başlatılır (çekirdek dilimlenmez). Yeniden başlatma bitene kadar Devam düğmeleri pasiftir. Kurulumu hızlandırmak gerekirse önce süre ölçülür.
  - İptal sonrası Gruplar ekranına dönülür; üstte info çifti bildirim: "İptal edildi. Ayarları değiştirip yeniden deneyebilirsiniz."
- Bitince Sonuç'a kendiliğinden geçilir (geçmişte yer değiştirerek).
- Çekirdek hatası (örn. küçük tabaka sonrası kollar kurulamıyor) olursa Gruplar ekranına dönülür ve hata metni + kod ekranın üstünde gösterilir.

### 5.5 Sonuç

- **Durum başlığı** (büyük, ortada):
  - Her dengelenen bilgide |SMD| < 0,1: "● Gruplar dengeli" (success).
  - En az birinde |SMD| ≥ 0,1: "▲ Bir bilgide küçük fark var" / "▲ N bilgide küçük fark var" (warning).
  - Ölçüt yok ya da r = 0 (`OLCUT_YOK`): "● Gruplar oluşturuldu" + alt satır (benim kararım): tabakalama etkinse "Seçilen bilgiler birebir eşit dağıtıldı; ek denge araması yapılmadı."; tabakalama da yoksa ya da çöktüyse "Gruplar rastgele oluşturuldu; dengelenecek bilgi bulunmadı.".
- Altında: "Deney 300 kişi · Kontrol 300 kişi · gruba alınmayan 21" (grup adlarıyla).
- **"Excel'i indir"** (ekranın tek accent düğmesi, büyük). Altında bağlantı: "Bu ayarları sonraki çalışma için kaydet" (şablon).
- **Hüküm kuralı** (başlık ve bilgi satırları için; benim kararım): bir bilgi, Denge raporundaki **kendi düzey satırlarından ya da eksik göstergesi satırından** birinde |SMD| ≥ 0,1 ise "Küçük fark" sayılır (eksik göstergesi o bilgiye aittir). SMD'si tanımsız (`null`) satırlar hükme katılmaz. **Tabaka bilgileri hükme katılmaz** (tasarım gereği eşit dağıtılırlar); listede ayrı gösterilirler.
- **Bilgi başına tek satır** (yalnızca dengelenen bilgiler; benim kararım: dengelenmeyen sütunlar gösterilmez): ad + "● Dengeli" / "▲ Küçük fark". Tabaka bilgileri listenin sonunda:
  - Tabakalama etkinse: "· birebir eşit dağıtıldı". Küçük tabakalar birleştirildiyse (`TABAKA_BIRLESTIRILDI`) altında info satırı: "Bursa ve Trabzon'da az kişi olduğu için bu iki il birlikte eşit dağıtıldı."
  - Tabakalama tek tabakaya çöktüyse (`TABAKALAMA_KAPALI`): "· birebir eşit dağıtılamadı" (warning çifti) ve altında: "Seçeneklerde gruplara bölünecek kadar kişi yok; bu bilgi diğer bilgilerle birlikte dengelendi." Bu durumda "birebir eşit dağıtıldı" ifadesi hiçbir yerde kullanılmaz.
  - |SMD| ≥ 0,1 kalan bilgi için kısa açıklama: hangi seçeneğin/hangi grubun yüksek olduğu ("“Tıp” seçeneği Deney grubunda biraz daha fazla (%14 / %10).") ve öneri: **yeniden çalıştırmak değil**, gerekirse **sonraki çalışmada** bu bilgiyi "birebir eşit dağıt" olarak seçmek. Örnek metin: "Bu küçük fark çoğu çalışma için sorun değildir. Bu bilgi sizin için çok önemliyse, sonraki çalışmada “Her seçeneği gruplara birebir eşit dağıt” seçeneğini kullanın." (Taslaktaki "Çok sıkı seçip yeniden oluşturun" önerisi kaldırıldı.)
- **"Ayrıntılı denge raporu"** (katlı, tam genişlik):
  - Love grafiği (bkz. 5.5.1).
  - Tablo: bilgi, seçenek, iki grubun ortalama (SS) ya da oranı, SMD (▲ ≥ 0,1), p-değeri, test adı. Tanımsızlar "—".
  - Not: "p-değerleri yalnızca betimleyicidir: bu yöntem dengeli atamaları seçtiği için büyük çıkma eğilimindedir ve tabakalamayı hesaba katmaz. Dengeyi SMD'ye bakarak değerlendirin."
  - Teknik özet: M, eşik a, r, p_a (nominal), çekim sayısı, başlangıç sayısı.
  - Uyarı listesi: her uyarının metni + kodu; boş satır üretmez (ertelenenlerdeki boş satır sorunu).
- Alt çubuk: "Ayarlara dön" (Gruplar'a, geri sararak) ve bağlantı "Yeni dosyayla başla".
- **Ayrılma uyarısı:** Sonuç üretildikten sonra Excel henüz indirilmediyse, sayfa yenilenirken, kapatılırken ya da başka adrese gidilirken tarayıcının kendi ayrılma uyarısı çıkar (`beforeunload`; metni tarayıcı belirler). Excel indirildikten sonra, ya da sonuç yokken uyarı çıkmaz. Uygulama içi gezinme (Ayarlara dön, adımlar arası geri) uyarı tetiklemez; "Yeni dosyayla başla" indirilmemiş sonuç varken önce uygulama içinde onay sorar (benim kararım: "Excel'i indirmediniz. Yine de yeni dosyaya geçilsin mi?").
- **Tekrar uyarısı** (warning çifti, ekranın üstünde, engellemez): aynı oturumda aynı girdi özetiyle ikinci kez atama yapılırsa ya da bir atamadan sonra "Yeni sayı"ya basılırsa. Metin: "Bu dosya için bu oturumda daha önce de gruplar oluşturdunuz. Her çalışma için tek bir sonuç kullanın; beğenileni seçmek sonuçları yanıltabilir." "Yeni sayı" durumunda uyarı Gruplar ekranında, alanın altında gösterilir. Girdi özetleri yalnızca bellekte tutulur, tarayıcı depolamasına yazılmaz.

**5.5.1 Love grafiği kuralları**

- Yatay eksen SMD, −0,2…0,2 (daha büyük |SMD| varsa eksen o değeri kapsayacak kadar genişler; benim kararım); 0 çizgisi; ±0,1 bandı `surface-2`.
- Satırlar düzey başına, değişken başlığı altında gruplu. Değişkenler en büyük |SMD|'lerine göre azalan sırada; düzeyler değişken içinde Denge raporundaki sırayla.
- **2 düzeyli** değişken: tek satır, düzeyi belirtilerek ("Cinsiyet · Erkek").
- **8'den fazla düzeyli** değişken: tek satıra katlı başlar (en büyük |SMD| ile, "▸ Meslek · 12 seçenek"); herhangi bir düzeyinde |SMD| ≥ 0,1 varsa açık gelir. Katlama klavyeyle açılıp kapanır.
- Eksik göstergeleri değişkenin altında ayrı satır ("Yaş · eksik"). "Gruplara alma" yönteminde gösterge sütunu hiç oluşmaz (çekirdek zaten oluşturmuyor; arayüz bu satırı yalnızca çekirdek verirse çizer).
- Tabaka değişkenleri sonda, "Birebir eşit dağıtılan bilgiler" grubunda.
- Noktalar `accent`; |SMD| ≥ 0,1 olanlar `warning` renkli ▲; sağda sayı (▲ işaretli).
- Grafik SVG; her satırın erişilebilir adı "Bilgi, seçenek: SMD 0,134". Grafiğin yanında aynı veriyi taşıyan tablo olduğu için grafik ek bilgi taşımaz.
- **Excel'deki Denge raporu değişmez:** her zaman düzey başına ve tam.

## 6. Ayar şablonu

### 6.1 İçerik ve dışa aktarma

- İçerik: sütun rolleri (kimlik, sayısal, kategorik, tabaka, kullanılmayacak), "Diğer" birleştirmeleri, p_a, eksik veri yöntemi, grup etiketleri, sütun başına ondalık ayırıcı tercihi, `sablon_surumu` (ilk sürüm 1).
- **Girmez:** tohum, oluşturulma zamanı, n_T/n_C.
- Dışa aktarma: Gruplar ekranının "Gelişmiş" bölümünden ve Sonuç ekranından ("Bu ayarları sonraki çalışma için kaydet"). Dosya adı `equiset-ayarlar-<girdi-adı>.json` (bkz. 6.4).
- Sütunlar şablonda **başlık adıyla** tutulur (dizinle değil).

### 6.2 İçe aktarma

- Dosya ekranındaki "Önceki bir çalışmanın ayarlarını kullan" bağlantısıyla. Kabul edilen: şablon JSON'u ya da önceki bir **sonuç xlsx'i**.
- xlsx'ten yalnızca Parametreler sayfasındaki makine JSON'u okunur (insan için yazılmış hücreler okunmaz; Faz 4 kuralıyla aynı); tohum ve zaman atılır, n_T/n_C atılır.
- Çözümleme ve doğrulama **çekirdekte** (benim kararım): yeni `Sablon` tipi, `deny_unknown_fields`, ts-rs ile üretilen TS tipi; WASM'da `sablonOku(bytes) -> Sablon` (JSON ya da xlsx'i baytlardan tanır) ve `sablonYaz(config) -> String`.
- `sablon_surumu` bilinen en yüksek sürümden büyükse anlaşılır bir iletiyle reddedilir: "Bu ayar dosyası Equiset'in daha yeni bir sürümüyle oluşturulmuş. Equiset'in güncel sürümünü kullanın." (yeni hata kodu, bkz. 9.3).

### 6.3 Eşleştirme (Bilgiler ekranının başında)

- Başlıklar, baştaki ve sondaki boşluklar atıldıktan sonra **birebir** karşılaştırılır; büyük/küçük harf eşitlenmez (İ/ı platform farkı).
- Üç grup gösterilir: **eşleşen**, **şablonda olup dosyada olmayan** (bilgi: "“Bölüm” bu dosyada yok, atlandı."), **dosyada yeni olan**.
- Yeni sütunlar önerilen rolle gelir ve "Yeni" rozeti taşır; **onaylanmadan Devam'a geçilmez**.
- Şablonda sayısal olup yeni dosyada sayısal önerilmeyen eşleşen sütun da "gözden geçirin" işareti alır ve onay ister.
- Şablondaki "Diğer" birleştirmesinin bu dosyada bulunamayan düzeyleri listelenir ("Öğrenim düzeyi: “Doktora” bu dosyada yok."); bulunanlar uygulanır.
- **Ondalık ayırıcı tercihi** yalnızca yeni dosyadaki sütun belirsizse uygulanır; sütun kesin biçimdeyse dosyadaki kesin biçim geçerlidir.
- Şablondaki p_a, eksik veri yöntemi ve grup etiketleri Gruplar ekranına ön değer olarak gelir.

### 6.4 İndirilen dosyaların adı

- Sonuç: `equiset-sonuc-<girdi-adı>-<YYYY-AA-GG>.xlsx`. Tarih, atamanın oluşturulma zamanının (`created_at_unix_ms`) **kullanıcının yerel saat dilimindeki** günüdür (benim kararım; Parametreler'deki zamanla aynı an).
- Şablon: `equiset-ayarlar-<girdi-adı>.json`.
- `<girdi-adı>`: seçilen dosyanın adı, son uzantısı atılmış. Temizleme (benim kararım, tek bir TS işlevi ve birim testleri):
  - Windows, macOS ve Linux'ta geçersiz karakterler `\ / : * ? " < > |` ve denetim karakterleri (U+0000–U+001F, U+007F) `_` olur.
  - Baştaki ve sondaki boşluk ve noktalar atılır; art arda `_` tek `_`'ye iner.
  - Windows'un ayrılmış adları (`CON`, `PRN`, `AUX`, `NUL`, `COM1`–`COM9`, `LPT1`–`LPT9`, büyük/küçük harf duyarsız) sonuna `_` eklenerek kaçınılır.
  - Türkçe harfler korunur (ğ, ı, İ, ş, ç, ö, ü geçerlidir).
  - Ad en çok 100 karakter (UTF-16) olacak biçimde kısaltılır; temizlik sonrası boş kalırsa `liste` kullanılır.
- Bugünkü `web/src/indir.ts` adlandırması bu kurala göre değiştirilir.

## 7. Görünüm

### 7.1 Teknik

- **Tailwind v4**, derleme sırasında üretilip HTML'e gömülür (`@tailwindcss/vite`, tam sürüm sabit); CDN yok, ağ isteği yok.
- Sistem yazı tipi yığını (`-apple-system, BlinkMacSystemFont, "Segoe UI", system-ui, sans-serif`); başlangıç sayısı için `ui-monospace`.
- Apple tarzı minimal: bol boşluk, açık zemin, tek vurgu rengi, yuvarlak kartlar (≈18 px), hap biçimli düğmeler, bölümlü düğmeler, açma/kapama anahtarları.

### 7.2 Renkler ve tema

Onaylanan değişkenler (açık tema ve yumuşatılmış koyu tema) birebir:

```css
@import "tailwindcss";

:root {
  --bg: #F5F5F7;        --surface: #FFFFFF;   --surface-2: #E8E8ED;
  --line: #E5E5EA;      --line-strong: #D2D2D7;
  --ink: #1D1D1F;       --ink-2: #6E6E73;
  --accent: #0071E3;    --on-accent: #FFFFFF; --link: #0066CC;
  --success: #1E7B34;   --success-bg: #EAF6EC;
  --warning: #8A4B00;   --warning-bg: #FFF4E0;
  --danger: #C4001A;    --danger-bg: #FDEDED;
  --info: #0058B0;      --info-bg: #EAF2FD;
  --segment-selected: var(--surface);
}
/* Koyu tema: data-tema="koyu" (bkz. tema düğmesi) */
:root[data-tema="koyu"] {
  --bg: #1F1F22;      --surface: #2A2A2E;   --surface-2: #3A3A3F;
  --line: #3A3A3F;    --line-strong: #4A4A50;
  --ink: #F5F5F7;     --ink-2: #AEAEB2;
  --accent: #0071E3;  --on-accent: #FFFFFF; --link: #409CFF;
  --success: #4ADE80; --success-bg: #1E3A28;
  --warning: #FFB547; --warning-bg: #3D3020;
  --danger: #FF6B61;  --danger-bg: #422424;
  --info: #64B0FF;    --info-bg: #1E3550;
  --segment-selected: #55555C;
  color-scheme: dark;
}
@theme inline {
  --color-bg: var(--bg); --color-surface: var(--surface);
  --color-surface-2: var(--surface-2); --color-line: var(--line);
  --color-line-strong: var(--line-strong); --color-ink: var(--ink);
  --color-ink-2: var(--ink-2); --color-accent: var(--accent);
  --color-on-accent: var(--on-accent); --color-link: var(--link);
  --color-success: var(--success); --color-success-bg: var(--success-bg);
  --color-warning: var(--warning); --color-warning-bg: var(--warning-bg);
  --color-danger: var(--danger); --color-danger-bg: var(--danger-bg);
  --color-info: var(--info); --color-info-bg: var(--info-bg);
}
```

**Tema seçimi.** Proje sahibinin son kararı: her adımda üst çubuğun sağında **güneş ve ay simgeli** iki parçalı düğme ("Açık tema", "Koyu tema" erişilebilir adlarıyla); "Otomatik" seçeneği yok. İlk açılışta (kayıtlı seçim yoksa) başlangıç değeri sistem ayarından (`prefers-color-scheme`) alınır; kullanıcı seçtikten sonra sistem ayarı izlenmez. Seçim tarayıcının yerel depolamasında hatırlanır. Her okuma ve yazma try/catch içindedir; depolama yoksa, okunamıyorsa ya da kayıtlı değer geçersizse **sistem ayarına dönülür** ve seçim yalnızca o oturum boyunca geçerli olur. Tema hiçbir zaman sayfanın çalışmasını engellemez. İlk boyamada yanlış tema yanıp sönmesin diye tema, React'ten önce çalışan küçük satır içi betikle `<html>`'e uygulanır (benim kararım).

> Not: Görüşmenin bir aşamasında "Koyu tema sistemi izler" denmişti; sonraki kararla bu, "ilk açılışta sistemden başlar, sonra kullanıcının seçimi geçerlidir" biçimine dönüştü. Belge son kararı uygular.

**Kullanım kuralları**

- Renkli kutular her zaman eşli: `bg-warning-bg text-warning`, `bg-danger-bg text-danger`, `bg-info-bg text-info`, `bg-success-bg text-success`. Renkli zemin üstüne asla `text-ink`.
- Ekran başına tek `bg-accent` düğme; diğer düğmeler `bg-surface-2 text-ink`; bağlantılar `text-link`.
- Durumlar renge ek olarak simgeyle: "● Dengeli", "▲ Küçük fark".
- Love grafiği: noktalar `accent`, |SMD| ≥ 0,1 `warning` + ▲, ±0,1 bandı `surface-2`.
- Odak halkası: `focus-visible` ile 2 px `accent` dış çizgi, 2 px boşluk.
- Bölümlü düğmede seçili parçanın zemini `--segment-selected` (açıkta `surface`, koyuda `#55555C`).
- Açma/kapama anahtarı: açık hâl `accent`; **kapalı hâl `line-strong` zemin + 1 px `ink-2` kenar** (benim kararım: kenarsız kapalı anahtar açık temada `surface` üzerinde ≈1,5:1 ile WCAG 1.4.11'in 3:1 şartını karşılamıyor; `ink-2` kenar iki temada da ≥4,5).

### 7.3 Ölçülen kontrastlar (taslak, WCAG oranı)

Bütün metin çiftleri iki temada AA'yı (4,5) geçer; en düşükler açıkta `ink-2/bg` 4,66 ve `on-accent/accent` 4,70. Metin dışı: koyuda `accent/surface` 3,04 (3:1'i kıl payı geçer); ±0,1 bandı ≈1,25 (bilgiyi ▲ ve sayı da taşıdığı için kabul).

## 8. Hata ve uyarı yerleşimi

- **Yerleşim B (proje sahibinin 12 Aralık 2026 kararıyla güncellendi):** düz Türkçe metin; hemen altında küçük puntolu, tek aralıklı, **seçilebilir** kod (`ONDALIK_AYIRICI_BELIRSIZ` gibi), **kutunun eş metin renginde** (`text-danger`, `text-warning`, `text-info`, `text-success`); en altta katlı "Ayrıntı" (teknik ayrıntı varsa). Kodun metinden ayrımını yalnızca yazı tipi ve punto sağlar; `ink-2` renkli zemin üstünde kullanılmaz (açık temada `danger-bg` üzerinde 4,47:1 ile AA'nın altında kalıyordu). Kod, destek isterken ve kılavuzda aramada işe yarar.
  - Bu, "kodlar varsayılan olarak gizli" ilkesinin istisnasıdır: ekranda bir hata ya da uyarı **gösterildiğinde** kodu yanında görünür; hata yokken hiçbir yerde kod görünmez. Sonuç ekranında uyarı listesi "Ayrıntılı denge raporu" içindedir.
- Alanla ilgili olanlar alanın hemen altında; genel olanlar (Worker başlatılamadı, çekirdek hatası, iptal bildirimi) ekranın üstünde bant olarak.
- Bütün metinler `web/src/hatalar.ts`'te; arayüzde sabit metinle hata yazılmaz (2a final incelemesindeki `App.tsx` iletisi buraya taşınır). Her çekirdek hata ve uyarı koduna bir metin karşılığı olduğu birim testle denetlenir (kod listesi üretilen TS tiplerinden).
- Metinler sorunu ve kullanıcının yapacağı şeyi söyler; istatistik terimi içermez.

## 9. Çekirdek ve bağlama eklemeleri (2b)

### 9.1 Canlı kişi sayısı

Bir hücrenin "eksik" sayılması sütunun o anki yorumuna bağlıdır (rol, ondalık ayırıcı; "bilinmiyor" sayısal sütunda eksik, kategorikte bir seçenektir). Bu yüzden sayım bir kez hesaplanan bit kümesiyle değil, **o anki sütun ayarlarıyla, kodlamanın kullandığı kuralın aynısıyla** çekirdekte yapılır (benim kararım):

- Worker, analiz edilmiş sayfayı bellekte tutar; yeni WASM işlevi `kalanKisi(sutunAyarlari) -> { kalan, eksikNedeniyle }` yalnızca açık sütunların hücrelerini o anki rol ve ayırıcıyla yorumlar; dosya yeniden okunmaz.
- Sözleşme: "Gruplara alma" yönteminde dönen `kalan`, aynı ayarlarla kurulan atayıcının kişi sayısına **birebir eşittir**; bunu sınayan bir çekirdek testi vardır.
- Hedef: 20.000 × 100'de ≤ 50 ms. Arayüz değişiklikleri kısa bir gecikmeyle (≈150 ms) toplu gönderir.

### 9.2 Girdi özeti

Tekrar uyarısı için girdi baytlarının SHA-256'sı çekirdekten (`sha2`, zaten bağımlılık) WASM üzerinden alınır (benim kararım: `crypto.subtle` `file://` bağlamında her tarayıcıda güvenilir değil). Özet Parametreler'deki `girdi_sha256` ile aynı değerdir.

### 9.3 Tipler ve doğrulama

- **`Option<f64>`:** tanımsız olabilen bütün sonuç sayıları (p-değeri, SMD, SS, `en_iyi_m` r = 0'da, `KriterOzeti.a` vb.) Rust'ta `Option<f64>`, üretilen TS'de `number | null`. Sonuç JSON'larında hiçbir `f64` alanı sonlu olmayan değer taşımaz; bunu yakalayan bir test eklenir (sonlu olmayan bir değer `null` olarak yazılırsa test kırılır).
- **`created_at_unix_ms` aralık denetimi:** `AllocationConfig::dogrula`'da, `ExcelDateTime`'ın kabul ettiği aralık dışındaki değer `GECERSIZ_YAPILANDIRMA` ile reddedilir (ayırma başlamadan).
- **Şablon:** `Sablon` tipi, `sablon_surumu`, yeni hata kodu `SABLON_SURUMU_YENI` (ad benim kararım) ve şablon okunamadığında `SABLON_OKUNAMADI`.
- `.d.ts` parametre adlarının snake_case olması yalnızca görünümdür; değiştirilmez.
- **Parametreler sayfasında ad değişikliği:** `tohum` satırının Türkçe adı "Tohum" → "Başlangıç sayısı" (makine JSON'u ve anahtar sütunu değişmez). Altın dosyaların bayt özetleri değişir; 1c kuralıyla bilinçli yenilenir ve commit mesajında belirtilir. Kılavuz aynı işte güncellenir.

### 9.4 Uyarılar kullanıcıya ulaşmadan önce (ertelenenlerden, 2b-1 kapsamında)

`docs/faz1a-ertelenenler.md` "Faz 2'de uyarılar arayüzde gösterilmeden önce" tablosunun bütün maddeleri 2b-1'de yapılır, çünkü bu uyarılar ilk kez 2b'de kullanıcıya görünür:

- `HATALI_HUCRE` yalnızca tutulan satırları listeler (sonradan boş satır olarak atlananlar yazılmaz).
- Başlık satırındaki hata hücresi sessizce "Sütun X" olmaz; uyarı verilir.
- `BIRLESIK_HUCRE` yalnızca okunan aralıkla kesişen bölgeleri sayar.
- `SUTUN_YAPILANDIRMASI_UYUMSUZ` ayrıntısı beklenen ve bulunan başlık adını ve 1 tabanlı konumu gösterir.
- Yinelenen kimlik denetimi kırpılmış ham metni kullanır ("012" ile "12" farklıdır).
- Kılavuz §7'ye ISO tarih biçimleri yazılır.

Bunlardan biri altın dosyaları değiştirirse, Faz 1c kuralı geçerlidir: değişiklik bilinçli yapılır ve commit mesajında belirtilir.

## 10. Erişilebilirlik

- Klavyeyle tam kullanım: bırakma alanı, anahtarlar (`role="switch"`, `aria-checked`), bölümlü düğmeler (`aria-pressed`), katlı bölümler (`<details>`), Love grafiğindeki katlama düğmeleri, tema düğmesi.
- Her ekranın başlığı `h1`; adım değişince odak başlığa; adım göstergesi metinle de ("Adım 3 / 5").
- Durumlar renge ek olarak simge ve metinle; ilerleme bölgesi `aria-live="polite"` ile yalnızca aşama değişiminde konuşur (saniye sayacı konuşmaz).
- Hareketi azalt: geçiş efekti, anahtar animasyonu ve dönen gösterge kapanır.

## 11. Paketleme, ölçüm ve kapı (2c)

- **Boyut bütçesi:** tek HTML 4 MB'ı aşarsa CI uyarı verir, 5 MB'ı aşarsa CI kırılır. Boyut (bayt) ve Worker'ın hazır olma süresi (ms, Playwright'ta üç motorda) her derlemede ölçülür, CI özetine ve bir yapıt dosyasına yazılır. Hazır olma süresi için eşik yoktur: yalnızca kaydedilir (proje sahibinin kararı "ölçülüp kaydedilir"); CI bu yüzden kırılmaz.
- **Kontrast:** Playwright + axe-core, her ekranda, **iki temada** (tema düğmesiyle ve sistem ayarıyla ilk açılışta). axe-core metin dışı kontrastı denetlemediği için anahtar, odak halkası ve grafik işaretleri elle denetim listesine girer.
- **Bayt eşitliği:** aynı girdi, aynı yapılandırma ve aynı başlangıç sayısıyla tarayıcıda üretilen sonuç xlsx'i, yerel çekirdeğin ürettiğiyle bayt bayt aynı. Oluşturulma zamanı Playwright'ın `page.clock` API'siyle sabitlenir; üretim koduna test kancası eklenmez. Yerel karşı taraf, aynı yapılandırma JSON'unu kullanan bir Rust testidir.
- **Uçtan uca testler:** `file://` ile Chromium, Firefox, WebKit'te; beş ekranın mutlu yolu, ayırıcı sorusu, şablon içe aktarma (JSON ve xlsx), kurulum aşamasında iptal, çekim aşamasında iptal, tekrar uyarısı, geçmiş (tarayıcı geri/ileri, "Ayarlara dön"den sonra Geri), tema düğmesi, hareketi azalt.
- **Ertelenenlerden:** Playwright'ın iptal girdisini her koşuda `cargo run` ile üretmesi yerine testdata-gen sürümüne göre önbelleğe alma; performans ölçümüne seyrek kategorikli yapılandırma.
- **Faz 2 kapısı:**
  - Üç motorda uçtan uca testler yeşil.
  - Elle denetim: Safari, Chrome ve Edge'de (mümkünse Windows'ta Edge), Faz 0 kontrol listesi biçiminde; iki tema, klavyeyle tam akış, hareketi azalt, metin dışı kontrast maddeleri. Safari listesine ayrıca: "Tema seçimi, `file://` sayfası kapatılıp yeniden açılınca hatırlanıyor mu?" (Safari `file://` için yerel depolamayı farklı ele alabilir; hatırlanmıyorsa sistem ayarıyla açılması da kabul edilir, ama sonuç not edilir). Ayrılma uyarısı (5.5) her tarayıcıda bir kez denenir.
  - Tarayıcı = yerel bayt eşitliği.
  - Boyut bütçe içinde (≤ 5 MB); boyut ve hazır olma süresi kaydedilmiş.

## 12. Alt planlar

- **2b-1 (çekirdek ve bağlama):** `Option<f64>`, `created_at` denetimi, `Sablon` + okuma/yazma, canlı kişi sayısı (`kalanKisi`), girdi özeti, yeni hata kodları, 9.4'teki uyarı düzeltmeleri, Parametreler'de "Başlangıç sayısı" adı ve kılavuz terimi, üretilen TS tipleri.
- **2b-2 (arayüz):** Tailwind v4 kurulumu ve tema; adım durumu ve geçmiş; beş ekran; şablon eşleştirme; hata metinleri; Love grafiği; erişilebilirlik; dosya adları ve temizleme (6.4); ayrılma uyarısı.
- **2c:** bölüm 11.

(benim kararım: 2b'yi iki plana bölmek; 2b-1 bitmeden 2b-2'nin ekranları çekirdek verisine bağlanamaz, ama Tailwind/tema/geçmiş işi paralel başlayabilir.)

## 13. Kurucuya bırakılanlar

- React bileşen yapısı, durum yönetimi (tek reducer önerilir, kütüphane yok), dosya düzeni.
- Tailwind sınıflarının ayrıntısı, boşluk ölçüleri, simgelerin çizimi (satır içi SVG; simge kütüphanesi eklenmez).
- Love grafiğinin SVG çizim ayrıntısı, eksen etiketleri.
- Sayının kelimeyle okunuşu işlevinin iç yapısı (5.2.1'deki sınırlar içinde).
- Uçtan uca testlerin dosya bölümlemesi.
