<!-- kilavuz: surum=0.4.0 html_sha256=653e9a651119b98f42364b64c0da5e57a50630ef9160bb5be22d67436c05f6a7 yer_tutucu -->
Bu kılavuz Equiset v0.4.0 (`equiset-v0.4.0.html`) içindir.

# Equiset kullanım kılavuzu

Bu kılavuz Equiset'i adım adım anlatır. Her adımda ekranın bir görüntüsü var. Görüntülerdeki mavi numaralar (① ② ③ …) metinde aynı numarayla anılır. Ekrandaki düğme ve başlık adları çerçeve içinde (örneğin [[Devam]]), ekranda çıkan iletiler *tırnak içinde eğik* yazılmıştır.

Yöntemin ayrıntıları (nasıl hesaplandığı, neden böyle yapıldığı) bu kılavuzda yok. Onlar için yöntem kılavuzuna bakın: [docs/kilavuz.md](kilavuz.md). Bu PDF'i tek başına okuyorsanız yöntem kılavuzu Equiset'in kaynak deposunda, `docs/kilavuz.md` dosyasındadır. Bu kılavuzu izlemek için yöntem kılavuzunu okumanız gerekmez.

## Hızlı başlangıç

Equiset'i ilk kez kullanıyorsanız şu beş adımı izleyin. Her adımın ayrıntısı kendi bölümündedir.

1. **Dosya:** Katılımcı listenizin bulunduğu Excel dosyasını kesikli çizgili alana bırakın ya da alana tıklayıp seçin. Kişi sayısını kendi listenizle karşılaştırın, sonra [[Devam]] düğmesine basın (bkz. 3. bölüm).
2. **Bilgiler:** [[Hangi bilgiler dengelensin?]] ekranında iki grupta benzer olmasını istediğiniz bilgilerin anahtarını açık bırakın, diğerlerini kapatın. Her bilginin türünü denetleyin; yanlışsa [[türü değiştir]] ile düzeltin (bkz. 4. bölüm).
3. **Gruplar:** Grupların adlarını ve kişi sayılarını girin. Kişileri iki gruba eşit bölmek için [[Eşit böl]] düğmesine basabilirsiniz (bkz. 5. bölüm).
4. **Grupları oluştur:** Ayarlarınızdan emin olunca [[Grupları oluştur]] düğmesine basın. Her çalışma için grupları bir kez oluşturun (bkz. 6.3<!-- çapa: bu-calisma-icin -->).
5. **Sonuç:** Sonuç ekranında grupların ne kadar benzediğini okuyun ve [[Excel'i indir]] ile sonuç dosyasını indirin. Sayfayı kapatınca sonuç kaybolur (bkz. 6.2<!-- çapa: sonucu-indirin -->).

## 1. Equiset ne yapar?

Equiset, bir katılımcı listesini iki gruba (örneğin deney ve kontrol) rastgele ayırır. Bunu yaparken sizin seçtiğiniz bilgilerde (yaş, cinsiyet, öğrenim gibi) iki grubun birbirine benzemesini sağlar. Sonunda grupları ve grupların ne kadar benzediğini gösteren bir Excel dosyası verir.

Equiset tek bir HTML dosyasıdır. Dosyayı tarayıcıda açarsınız; kurulum gerekmez, internet bağlantısı gerekmez. Katılımcı listeniz bilgisayarınızdan çıkmaz: hiçbir yere gönderilmez, her hesap kendi bilgisayarınızda yapılır.

## 2. Başlamadan önce: Excel dosyanız

Katılımcı listeniz bir Excel dosyasında olmalı. Üç kural var:

- **İlk satırda başlıklar:** her sütunun adı (örneğin Yaş, Cinsiyet).
- **Her satırda bir kişi:** her katılımcı ayrı bir satırda.
- **Her sütunda bir bilgi:** bir sütunda yalnızca bir tür bilgi.

Bir sütunun kişileri tanıtması iyi olur: öğrenci numarası ya da sizin verdiğiniz bir kod (örnekte Kimlik sütunu, K001, K002 gibi). Böyle bir sütun yoksa kişiler Excel'deki satır numarasıyla tanınır.

İsterseniz önce örnek dosyayla deneyin. Dosya ekranındaki [[Örnek dosyayı indir]] bağlantısı `equiset-ornek.xlsx` dosyasını indirir. Örnek dosyada 55 kişi ve beş sütun var: Kimlik, Yaş, Cinsiyet, Öğrenim, İl. Dosyadaki kişiler gerçek değildir. Yaş ve Öğrenim sütunlarında birkaç hücre bilerek boş bırakılmıştır (3 kişinin yaşı, 2 kişinin öğrenimi yok). Gerçek listelerde de böyle boşluklar olur. Programın boş hücreleri nasıl ele aldığını Gruplar adımındaki [[Bilgisi eksik kişiler]] ayarı belirler (bkz. 5.1<!-- çapa: eksik-kisiler -->).

<!-- çapa: ornek-atama -->
> [!TIP]
> Bu kılavuzdaki görüntüler bu dosyayla alındı. Örnek atama [[Başlangıç sayısı]] olarak 20261216 yazılarak yapıldı. Program ise her açılışta kendiliğinden, uzun (en çok 20 basamaklı) rastgele bir başlangıç sayısı üretir. Bu yüzden siz aynı adımları izlediğinizde Sonuç ekranındaki sayılar kılavuzdakilerden farklı çıkar: örneğin başlık "2 bilgide küçük fark" diyebilir, ortalamalar başka olabilir. Bu normaldir, bir şeyin yanlış gittiği anlamına gelmez. Kılavuzdaki sonucun aynısını görmek isterseniz Gruplar adımında [[Gelişmiş]] bölümünü açıp [[Başlangıç sayısı]] alanına 20261216 yazın (bkz. 5.1<!-- çapa: baslangic-sayisi -->).

![Dosya ekranındaki örnek kart: başlıklı örnek tablo, üç kural ve Örnek dosyayı indir bağlantısı](kullanim-kilavuzu/gorseller/dosya-ornek-karti.png "Adım 1: Dosya ekranındaki örnek kart")

① Dosyanızın nasıl görünmesi gerektiğini gösteren örnek tablo. ② Yukarıdaki üç kural. ③ [[Örnek dosyayı indir]].

## 3. Adım 1 · Dosya

Equiset'i açınca ilk ekran [[Katılımcı listenizi seçin]] başlıklı Dosya ekranıdır. Ekranın en üstünde beş küçük nokta ve kaçıncı adımda olduğunuz yazar ({{Adım 1 / 5}}). Her nokta bir adımdır (Dosya, Bilgiler, Gruplar, Oluşturuluyor, Sonuç); bulunduğunuz adımın noktası uzun ve mavidir. Yine en üstte, sağda çark (⚙) simgeli bir düğme vardır; Equiset'in her ekranında aynı yerde durur ve tema ile dil seçimini açar.

![Dosya ekranı: dosya bırakma alanı, örnek kart, önceki ayarları kullanma bağlantısı ve Devam düğmesi](kullanim-kilavuzu/gorseller/dosya-ekrani.png "Adım 1: Dosya ekranı")

- ① Dosyanızı kesikli çizgili alana sürükleyip bırakın ya da alana tıklayıp dosyayı seçin. Excel dosyaları (xlsx, xls, xlsb) ve ods dosyaları okunur. Alanın altındaki {{Dosya bilgisayarınızdan çıkmaz.}} cümlesi, dosyanın hiçbir yere gönderilmediğini hatırlatır.
- ② [[Dosyanız şöyle görünmeli]] kartı, dosya seçilene kadar görünür.
- ③ [[Önceki bir çalışmanın ayarlarını kullan]]: daha önce kaydettiğiniz ayarları yeniden kullanmak içindir (bkz. 8.2).
- ④ Dosya seçmeden [[Devam]] düğmesi soluk kalır; yanında nedeni yazar: {{Önce bir dosya seçin.}}

Dosya okununca ekran şöyle görünür:

![Dosya yüklendikten sonra: dosya kartı, Başka dosya bağlantısı, başlık satırını değiştirme bağlantısı ve etkin Devam düğmesi](kullanim-kilavuzu/gorseller/dosya-yuklendi.png "Adım 1: Dosya okunduktan sonra")

① Dosya kartı: dosyanın adı, kişi ve sütun sayısı ({{55 kişi · 5 bilgi}}), okunan sayfa ve başlık satırı. Program her sütunu bir "bilgi" olarak sayar; kişileri tanıtan sütun da bu sayıya girer.

Kişi sayısını kendi listenizle karşılaştırın. Tutmuyorsa sayfa ya da başlık satırı yanlış olabilir:

- Dosyada birden çok sayfa varsa sayfa adının yanında bir [[değiştir]] bağlantısı çıkar; doğru sayfayı seçin.
- <!-- çapa: baslik-satiri -->
  ② Başlıklar ilk satırda değilse, [[Başlık satırı: 1 · değiştir]] satırındaki [[değiştir]] ile başlıkların bulunduğu satırın numarasını yazın.

③ [[Başka dosya]] ile başka bir dosya seçebilirsiniz. ④ Her şey doğruysa [[Devam]] düğmesine basın.

<!-- sayfa-sonu -->

### 3.1 Tema ve dil

Çark düğmesine basınca küçük bir panel açılır. [[Tema]] satırında [[Açık]] ya da [[Koyu]]'yu seçerek ekranı açık ya da koyu renklere çevirirsiniz. Bu seçim yalnızca görünüşü değiştirir; bu kılavuzdaki görüntüler açık renklerle alındı. Dünya simgeli [[Dil]] satırındaki listeden programın dilini seçersiniz; diller kendi adlarıyla yazılır ({{Türkçe}}, {{English}}). Equiset tarayıcınızın diliyle açılır (tarayıcınız Türkçe ya da İngilizce değilse İngilizce) ve iki seçimi de hatırlar. Dil, ekrandaki ve Excel dosyasındaki yazıları değiştirir; atamayı değiştirmez. Paneli kapatmak için Esc tuşuna basın ya da panelin dışına tıklayın.

![Tema ve dil paneli: Açık ve Koyu düğmeleriyle Tema satırı, dünya simgeli Dil satırı ve dil listesi](kullanim-kilavuzu/gorseller/tema-ve-dil-paneli.png "Tema ve dil paneli")

## 4. Adım 2 · Bilgiler

Bu adımın başlığı [[Hangi bilgiler dengelensin?]] sorusudur. Burada iki grupta hangi bilgilerin benzer olacağını seçersiniz. Başlığın altındaki cümle bunu özetler: {{Açık bilgiler iki grupta benzer olacak şekilde dağıtılır. Kapalı bilgiler gruplar oluşturulurken kullanılmaz; “APA tablosunda göster” işaretliyse tabloda yine yer alır.}}

![Bilgiler ekranı: kişileri tanıtan sütun, her bilginin satırı, sağdaki anahtarlar, türü değiştir bağlantıları ve orantılı dağıtma kutuları](kullanim-kilavuzu/gorseller/bilgiler-liste.png "Adım 2: Bilgiler ekranı")

Ekranda neler var:

- ① [[Kişileri tanıtan sütun: Kimlik · değiştir]]: program kişileri tanıtan sütunu kendisi bulur. Bu sütun dengelenmez; listede ayrı bir satır olarak görünmez. Yanlış sütun seçildiyse [[değiştir]] ile doğrusunu seçin. [[değiştir]] ile açılan seçim listesinde "Yok" seçeneği de vardır; o zaman kişiler Excel satır numarasıyla tanınır.
- Her sütun bir satırdır: önce sütunun adı (Yaş), altında türü (Sayı ya da kaç seçeneği olduğu, örneğin {{2 seçenek}}). Kapalı ve kullanılamayan bir sütunda (tarih, herkeste aynı değer ya da 20'den fazla farklı değer) tür yerine {{kullanılamaz}} yazar ve [[türü değiştir]] bağlantısı yoktur.
- ② Satırın sağındaki anahtar: bu bilginin dengelenip dengelenmeyeceğini seçer. Yanında durumu yazar: {{dengelenir}} ya da {{dengelenmez}}.
- ③ [[türü değiştir]]: programın bu sütunu nasıl okuduğunu değiştirir.
- ④ [[Her seçeneği gruplara orantılı dağıt]]: yalnızca seçenekli bilgilerde çıkan bir kutu.
- [[Açık: 4 / 4]] ve yanındaki anahtar (listenin sağ üstünde): bütün bilgileri bir seferde açar ya da kapatır. Yanındaki yazı kaç bilginin açık olduğunu gösterir: açık sayısı / toplam. Hepsi açıkken [[Açık: 4 / 4]], hepsi kapalıyken "Açık: 0 / 4", bir kısmı açıkken örneğin "Açık: 3 / 4". Kişileri tanıtan sütun ve herkeste aynı değeri olan sütunlar bu sayıya girmez.

Bu adımda en çok karıştırılan üç şey anahtar, [[türü değiştir]] ve orantılı dağıtma kutusudur. Aşağıda her birini örnek dosyanın sütunlarıyla anlatıyoruz.

### 4.1 Anahtar: bu bilgi dengelenecek mi?

Her bilginin satırının sağında bir anahtar var. Anahtarın yanındaki yazı o bilginin durumunu söyler: {{dengelenir}} ya da {{dengelenmez}}. Dar ekranda (900 pikselden dar) bu yazı gizlenir; anlamını başlıktaki soru ve altındaki satır verir: [[Hangi bilgiler dengelensin?]]

- **Anahtar açıkken mavidir**, yuvarlak düğme sağdadır. Bu bilgi dengelenir: program iki grubu bu bilgide birbirine benzetmeye çalışır.
- **Anahtar kapalıyken gridir**, yuvarlak düğme soldadır. Bu bilgi dengelenmez.

Örnek dosyada Yaş, Cinsiyet, Öğrenim ve İl açık gelir. Kimlik listede yer almaz; üstteki satırda kişileri tanıtan sütun olarak yazar ve dengelenmez.

<!-- çapa: hangi-bilgiler -->
Hangi bilgileri açmalısınız? Sonucu etkileyebileceğini düşündüğünüz, çalışmadan önce ölçülmüş bilgileri. Örneğin yaşın ya da öğrenimin sonucu etkileyebileceğini düşünüyorsanız Yaş ve Öğrenim açık kalsın. Sonuçla ilgisi olmayan bir bilgiyi (örneğin anketin doldurulduğu saat) kapatın. Gereğinden çok bilgi açmak dengeyi zorlaştırır.

**Kapalı bir bilgiye ne olur?**

- Gruplar oluşturulurken kullanılmaz.
- Sonuç ekranındaki bilgi listesine ve denge grafiğine girmez; Excel dosyasındaki Denge raporu sayfasında da yer almaz. Satırındaki "APA tablosunda göster" kutusu açıksa APA tablosunda ve Excel'in APA sayfalarında yer alır; adının yanındaki dipnot, dengelemede kullanılmadığını söyler.
- Bilgisi eksik kişileri gruplara almama seçeneğini seçtiyseniz (bkz. 5.1<!-- çapa: eksik-kisiler -->), kapalı bir bilgideki boş hücre kişiyi dışarıda bırakmaz. Yalnızca açık bilgilerdeki boş hücreler sayılır.
- Excel dosyasının Atama sayfasında olduğu gibi durur. Sütun silinmez, değerleri değişmez.

### 4.2 türü değiştir: Sayı mı, seçenek mi?

Başlığın altındaki ikinci satır bu bağlantıyı özetler: {{“türü değiştir”, bilginin sayı mı seçenek mi sayılacağını belirler: Sayıda iki grubun ortalaması, seçenekte her seçeneğin oranı karşılaştırılır. Puan ve yaş gibi miktarlar sayı; okul ya da il kodu gibi adlar seçenek olmalıdır.}}

Program her sütunun türünü kendisi tahmin eder. İki tür var:

- **Sayı:** bir miktar; büyüklüğü anlamlı. Örnek dosyada Yaş. Sayı türündeki bilgide iki grubun ortalaması birbirine yaklaştırılır.
- **Seçenek:** bir ad ya da sınıf. Örnek dosyada Cinsiyet ({{2 seçenek}}), Öğrenim ({{4 seçenek}}), İl ({{5 seçenek}}). Seçenekli bilgide her seçeneğin iki gruptaki oranı birbirine yaklaştırılır.

Tahmin yanlışsa [[türü değiştir]] bağlantısına basın. Tür Sayı ise seçeneğe, seçenekse Sayı'ya döner. Ne zaman gerekir?

<!-- çapa: on-test-puani -->
Kısa bir ön testin 0–8 arası puanları az sayıda farklı değer olduğu için program bu sütunu seçenek sanabilir. Puan bir miktardır; türünü Sayı yapın. Böylece gruplar arasında ortalaması dengelenir.

![Ön test satırı: tür olarak 9 seçenek görünüyor, yanında türü değiştir bağlantısı](kullanim-kilavuzu/gorseller/varyant-tur-once.png "Adım 2: Ön test sütunu, türü değiştirilmeden önce")

*Örnek dosyanın bu durumu göstermek için değiştirilmiş bir kopyası.*

Bu kopyada dosyaya bir Ön test sütunu eklendi (0 ile 8 arası puanlar). Program onu [[9 seçenek]] diye okudu. ① [[türü değiştir]] bağlantısına basınca tür [[Sayı]] olur:

![Aynı Ön test satırı, türü değiştir bağlantısına basıldıktan sonra: tür artık Sayı](kullanim-kilavuzu/gorseller/varyant-tur-sonra.png "Adım 2: Ön test sütunu, türü Sayı yapıldıktan sonra")

*Örnek dosyanın bu durumu göstermek için değiştirilmiş bir kopyası.*

Tür Sayı olunca orantılı dağıtma kutusu kaybolur; bu kutu yalnızca seçenekli bilgilerde vardır.

Tersi de olabilir: okul kodu gibi 10'dan fazla farklı sayı içeren bir sütunu program Sayı sanar. Bu sayılar bir miktar değil, ad olduğu için türünü seçeneğe çevirin.

> [!WARNING]
> Yaş, puan ya da gelir gibi gerçek bir miktarı seçeneğe çevirmeyin. Program o zaman her farklı değeri ayrı bir seçenek sayar: örnek dosyada Yaş seçeneğe çevrilirse 30 seçenek çıkar ve orantılı dağıtma kutusu belirir. Bu, dengelemeyi anlamsızlaştırır. Yanlışlıkla bastıysanız [[türü değiştir]] bağlantısına bir kez daha basın; tür Sayı'ya döner.

<!-- çapa: sayi-mi-secenek-mi -->
> [!TIP]
> Kısacası şunu sorun: "Bu sütunda 4, 2'nin iki katı mı?" Evetse (puan, yaş, gelir) tür Sayı olmalı. Hayırsa (okul kodu, il kodu, grup numarası) tür seçenek olmalı.

Program, yalnızca sayı içeren ve 10'dan fazla farklı değeri olan sütunları Sayı, daha az farklı değeri olanları seçenek olarak tahmin eder. Listede 20'den az dolu hücre varsa sınır, dolu hücre sayısının yarısıdır. Başında sıfır olan sayılar (ör. 007) seçenek sayılır.

### 4.3 Her seçeneği gruplara orantılı dağıt

Bu kutu yalnızca açık ve seçenekli bilgilerde çıkar (örnekte Cinsiyet, Öğrenim ve İl). Kutuyu işaretlerseniz o bilginin her seçeneğindeki kişiler iki gruba ayrı ayrı paylaştırılır. Kutunun altındaki satır bunu özetler: {{İşaretlenirse bu bilginin her seçeneğindeki kişiler iki gruba, grup büyüklükleriyle orantılı dağıtılır (gruplar eşitse eşit sayıda; tam bölünmüyorsa bir kişi fark olabilir). İşaretlenmezse bilgi yine dengelenir, ama oranlar arasında küçük farklar kalabilir.}}

![Cinsiyet satırında Her seçeneği gruplara orantılı dağıt kutusu işaretli](kullanim-kilavuzu/gorseller/bilgiler-esit-dagit.png "Adım 2: Orantılı dağıtma kutusu işaretli")

① Bu görüntüde kutu Cinsiyet için işaretlendi. Bu kılavuzdaki örnek atama bu ayarla yapıldı.

**"Orantılı" ne demek?** Program her seçeneği iki gruba **grupların büyüklüğüyle orantılı** böler. İki grup eşit büyüklükteyse her seçenekten iki gruba aynı sayıda kişi düşer. Gruplar farklı büyüklükteyse (örneğin 30 ve 20 kişi) büyük gruba orantılı olarak daha çok kişi düşer. Kişiler tam bölünmüyorsa yuvarlama nedeniyle gruplar arasında en fazla bir kişilik fark olur.

Örnekte gruplara alınan 27 erkek iki gruba 14 ve 13, 27 kadın 13 ve 14 olarak bölündü. 27 tek sayı olduğu için tam yarıya bölünemez; aradaki bir kişilik fark bundandır.

<!-- çapa: kutu-isaretlenmeli -->
**Kutu ne zaman işaretlenmeli?** Bir seçenekli bilgide oranların iki grupta mutlaka aynı olmasını istiyorsanız. Örneğin cinsiyetin sonucu güçlü biçimde etkileyeceğini düşünüyorsanız Cinsiyet için işaretleyin. Kutu işaretli değilse de bilgi dengelenir, ama oranlar arasında küçük farklar kalabilir.

<!-- çapa: kutu-isaretlenmemeli -->
**Ne zaman işaretlenmemeli?** Seçenekleri çok ya da seçeneklerinde az kişi olan bilgilerde. Kutuyu birden çok bilgide işaretlerseniz program bu bilgilerin bütün birleşimlerini ayrı ayrı paylaştırır (örneğin Cinsiyet ve İl birlikte 2 × 5 = 10 küçük öbek). Öbeklerde az kişi kalırsa program az kişili olanları birleştirir ve bunu Sonuç ekranında yazar. Hiçbir öbek yeterince büyük değilse orantılı dağıtım yapılamaz; bilgi yine de diğerleriyle birlikte dengelenir ve Sonuç ekranı bunu bir uyarıyla bildirir. Bu yüzden kutuyu en önemli bir ya da iki bilgi için kullanın.

Sonuç ekranında orantılı dağıtılan bilgilerin yanında {{orantılı dağıtıldı}} yazar. Bunların ayrıntısı için bkz. [docs/kilavuz.md](kilavuz.md#26-tabakalama-ve-orantılı-paylaştırma).

### 4.4 Bu adımda çıkabilecek diğer durumlar

Örnek dosyada aşağıdaki durumlar çıkmaz. Göstermek için örnek dosyayı değiştirdik. Her birinde ekrandaki soruyu yanıtlamadan [[Devam]] düğmesi etkinleşmeyebilir; düğmenin yanındaki yazı ne yapmanız gerektiğini söyler.

**Ondalık ayırıcı sorusu.** Bir sütundaki sayılarda nokta ya da virgül iki anlama gelebiliyorsa program sorar. Örneğin Türkçede 12.000 "on iki bin" demektir; İngilizcede "on iki" demektir.

![Gelir satırında ondalık ayırıcı sorusu: 12 bin ve 12 düğmeleri](kullanim-kilavuzu/gorseller/varyant-ondalik.png "Adım 2: Ondalık ayırıcı sorusu")

*Örnek dosyanın bu durumu göstermek için değiştirilmiş bir kopyası.*

① Soru şöyle görünür: {{Gelir sütununda 12.000 yazıyor. Bu 12 bin mi, yoksa 12 mi?}} Dosyanızda bu sayının neyi anlattığını bilen sizsiniz. Doğru okunuşun düğmesine basın ([[12 bin]] ya da [[12]]). Seçim, sütundaki bütün sayılara uygulanır. Seçmeden devam edemezsiniz: {{Gelir sütunu için bir seçim yapın.}}

Bir sütunda bazı sayılar nokta, bazıları virgül kullanıyorsa program soru sormaz, hata verir. O zaman ya bu bilgiyi kapatın ya da dosyayı Excel'de düzeltip yeniden seçin.

**"Diğer" önerisi.** Seçenekli bir bilgide çok az kişide görülen seçenekler varsa program onları "Diğer" adıyla bir araya getirmeyi önerir.

![İl satırında Diğer önerisi: az görülen iki seçenek birlikte ele alınacak, yanında Ayrı tut bağlantısı](kullanim-kilavuzu/gorseller/varyant-diger.png "Adım 2: “Diğer” önerisi")

*Örnek dosyanın bu durumu göstermek için değiştirilmiş bir kopyası.*

① Bu kopyada İl sütununa iki seçenek daha eklendi: {{Az görülen 2 seçenek (Kars, Artvin) “Diğer” adıyla birlikte ele alınacak.}} Bir ya da iki kişilik seçenekleri dengelemek zordur; birlikte ele almak dengeyi kolaylaştırır. Öneri varsayılan olarak uygulanır. ② Seçenekleri ayrı tutmak isterseniz [[Ayrı tut]] bağlantısına basın. Birleştirme yalnızca hesapta kullanılır: Excel'in Atama sayfasında kişilerin özgün değerleri (Kars, Artvin) olduğu gibi kalır. Verinizde tam olarak “Diğer” diye yazılmış bir seçenek varsa o da bu “Diğer” ile aynı seçenek sayılır; v0.4.0 ile yapılan atamalarda tam olarak “Other” diye yazılmış bir seçenek için de böyledir.

**Herkeste aynı değeri olan sütun.** Bir sütunda herkesin değeri aynıysa o bilgi iki grubu ayırt etmez; dengelenecek bir şey yoktur.

![Şube satırı: anahtar kapalı ve soluk, yanında açıklama ve altında bilgi kutusu](kullanim-kilavuzu/gorseller/varyant-sabit.png "Adım 2: Herkeste aynı değeri olan sütun")

*Örnek dosyanın bu durumu göstermek için değiştirilmiş bir kopyası.*

Bu kopyaya herkeste aynı değeri olan bir Şube sütunu eklendi. ① Satırda {{Herkeste aynı değer.}} yazar. ② Anahtar kapalı ve soluktur; açılamaz. ③ Altta bir bilgi kutusu çıkar: {{“Şube” sütununda herkeste aynı değer var; bu sütun dengelemeye bir şey katmaz.}} Bir şey yapmanız gerekmez.

Bir sütunda tek bir değerin yanında boş hücreler de varsa (örneğin yalnızca “Evet” yazılmış bir Burs sütunu) boş hücreler eksik sayılır; boşlar başka bir değer anlamına geliyorsa (örneğin “Hayır” ya da 0) bunu dosyaya açıkça yazın.

**Kimlik numarasına benzeyen sütun.** Bazı sütunlarda her kişinin değeri başkadır, ama bu sütunlar kişileri tanıtan sütun değildir: TC kimlik numarası, telefon numarası, uzun öğrenci numaraları ya da küçük bir listede ad soyad ve e-posta gibi. Program iki tür sütunu kimlik numarasına benzer sayar: bütün değerleri birbirinden farklı, ondalıksız ve en az 9 basamaklı sayı sütunlarını; her seçeneği yalnızca bir kişide geçen seçenek sütunlarını. Böyle bir sütun kapalı gelir, yani dengelenmez. Kapalı satırlarda bilginin APA tablosunda gösterilip gösterilmeyeceğini seçen bir kutu vardır; bu sütunda kutu işaretsiz gelir ve satırda nedeni yazar: {{Bu sütundaki her değer yalnızca bir kişide geçiyor; tabloda gösterilirse kişiler tanınabilir. Bu yüzden kapalı başladı.}} İki nedeni var. Rastgele bir numarayı dengelemek gruplara anlamsız bir koşul ekler ve gerçek bilgilerin dengesini zayıflatır. Bu sütundaki her değer yalnızca bir kişide geçtiği için sütun tabloda gösterilirse kişiler tanınabilir; APA tablosu ise makalenize girer. Program yanıldıysa ikisini de değiştirebilirsiniz: anahtarı açarsanız bilgi dengelenir ve tabloya girer; anahtarı kapalı bırakıp kutuyu işaretlerseniz bilgi dengelenmez ama tabloda gösterilir. Önceki bir çalışmanın ayarlarını kullandığınızda her sütun o ayarlarda kaydedilen seçimle gelir.

**Kişileri tanıtan sütun sorusu.** Önceki bir çalışmanın ayarlarını kullanırken (bkz. 8.2) yeni dosyada kişileri tanıtabilecek ikinci bir sütun varsa program hangisini kullanacağınızı sorar.

![Kişileri tanıtan sütun sorusu: Kimlik ve Öğrenci No düğmeleri](kullanim-kilavuzu/gorseller/varyant-kimlik.png "Adım 2: Kişileri tanıtan sütun sorusu")

*Örnek dosyanın bu durumu göstermek için değiştirilmiş bir kopyası.*

Bu kopyaya bir Öğrenci No sütunu eklendi. ① Soru: {{Kişileri tanıtan sütun hangisi: “Kimlik” mi, “Öğrenci No” mu?}} ② Kişileri tanıtan sütunun düğmesine basın ([[Kimlik]] ya da [[Öğrenci No]]). İki sütun da kapalı kalır, yani dengelenmez. Seçim yapılana kadar devam edemezsiniz: {{Kişileri tanıtan sütunu seçin.}}

**Önceki ayarlarla gelen yeni bilgi ve Onayla.** Önceki bir çalışmanın ayarlarını kullandığınızda program ayarları sütun adlarına göre eşleştirir. Listenin üstünde {{Önceki ayarlar uygulandı.}} bandı çıkar. Dosyada önceki çalışmada olmayan bir sütun varsa sizden onay ister.

![Önceki ayarlar uygulandı bandı](kullanim-kilavuzu/gorseller/sablon-bandi.png "Adım 2: Önceki ayarlar uygulandı bandı")

![Ön test satırı: Yeni rozeti ve Onayla düğmesi](kullanim-kilavuzu/gorseller/sablon-satiri.png "Adım 2: Yeni bilginin satırı")

*Örnek dosyanın bu durumu göstermek için değiştirilmiş bir kopyası.*

Bu kopyada önceki çalışmada olmayan bir Ön test sütunu var. ① Bant: {{Önceki ayarlar uygulandı. Bu dosyada 1 yeni bilgi var; gözden geçirip onaylayın.}} ② Yeni sütunun adının yanında [[Yeni]] rozeti var. ③ Sütunun türünü ve anahtarını gözden geçirin, sonra [[Onayla]] düğmesine basın. Bu örnekte Ön test hâlâ [[9 seçenek]] görünüyor; önce [[türü değiştir]] ile Sayı yapın (bkz. 4.2<!-- çapa: on-test-puani -->), sonra onaylayın. Onaylanmamış bilgi varken devam edemezsiniz: {{Yeni 1 bilgiyi onaylayın.}}

Bilgileri seçtikten sonra [[Devam]] düğmesine basın. Geri dönüp değiştirmek için her adımda [[Geri]] düğmesi vardır.

## 5. Adım 3 · Gruplar

Bu adımda grupların adlarını ve büyüklüklerini belirlersiniz.

![Gruplar ekranı: iki grubun adı ve kişi sayısı, Eşit böl düğmesi, Gelişmiş bölümü ve Grupları oluştur düğmesi](kullanim-kilavuzu/gorseller/gruplar-ekrani.png "Adım 3: Gruplar ekranı")

Başlığın altında kaç kişinin gruplara ayrılabileceği yazar: {{55 kişi gruplara ayrılabilir.}}

- ① Grupların adları: varsayılan olarak Deney ve Kontrol. İstediğiniz adı yazabilirsiniz (örneğin Müdahale ve Bekleme listesi). Adlar boş, birbirinin aynı ya da "Atanmadı" olamaz (ayrıntı: SSS).
- ② Her grubun kişi sayısı. Her grupta en az 2 kişi olmalı. İki grubun toplamı gruplara ayrılabilecek kişi sayısını geçemez. Grupların eşit büyüklükte olması gerekmez.
- <!-- çapa: esit-bol -->
  ③ [[Eşit böl]]: kişileri iki gruba eşit böler. Kişi sayısı tekse bir kişi artar: {{1 kişi hiçbir gruba alınmayacak (kim olacağı rastgele belirlenir).}} Bu kişi Excel'de gruba alınmayan olarak işaretlenir.
- ④ [[Gelişmiş]]: üç ek ayar (aşağıda). Varsayılanlar çoğu çalışma için uygundur.
- ⑤ [[Grupları oluştur]]: grupları oluşturmaya başlar.

> [!IMPORTANT]
> Grupları oluşturmadan önce ayarlarınızdan emin olun. Her çalışma için grupları bir kez oluşturun ve çıkan sonucu kullanın (bkz. 6.3<!-- çapa: bu-calisma-icin -->).

> **Grupları oluşturmadan önce kontrol edin**
>
> - [ ] **Açık bilgiler:** yalnızca sonucu etkileyebilecek bilgiler açık olsun; gereğinden çok bilgi dengeyi zorlaştırır (bkz. 4.1<!-- çapa: hangi-bilgiler -->).
> - [ ] **Türler:** miktarlar Sayı, adlar seçenek olmalı; yanlışsa [[türü değiştir]] ile düzeltin (bkz. 4.2<!-- çapa: sayi-mi-secenek-mi -->).
> - [ ] **Orantılı dağıtma kutuları:** kutuyu yalnızca en önemli bir ya da iki bilgide işaretleyin (bkz. 4.3<!-- çapa: kutu-isaretlenmemeli -->).
> - [ ] **Grup büyüklükleri:** her grupta en az 2 kişi; toplam, gruplara ayrılabilecek kişi sayısını geçemez. Kişi sayısı tekse [[Eşit böl]] bir kişiyi hiçbir gruba almaz (bkz. 5. bölüm<!-- çapa: esit-bol -->).
> - [ ] **Denge hassasiyeti:** daha sıkı denge istiyorsanız şimdi kararlaştırın; değer küçüldükçe gruplar daha çok benzer, ama süre uzayabilir (bkz. 5.1<!-- çapa: denge-hassasiyeti --> ve 6.3<!-- çapa: sonraki-calisma-icin -->).

### 5.1 Gelişmiş

![Gelişmiş bölümü açık: denge hassasiyeti, bilgisi eksik kişiler ve başlangıç sayısı](kullanim-kilavuzu/gorseller/gruplar-gelismis.png "Adım 3: Gelişmiş bölümü")

<!-- çapa: denge-hassasiyeti -->
① [[Denge hassasiyeti (pₐ)]]: grupların ne kadar benzer olacağını seçer. Üç seçenek var: [[0,05]], [[0,01]] (varsayılan) ve [[0,001]]. Altındaki açıklama 0,01 için: {{Rastgele atamaların en dengeli %1'i kadar dengeli bir atama aranır.}} Bu değeri sonuç tablosundaki p değerleriyle karıştırmayın; ikisi ayrı şeylerdir. Ayrıntı: [docs/kilavuz.md](kilavuz.md#3-p_a-seçimi).

<!-- çapa: eksik-kisiler -->
② [[Bilgisi eksik kişiler]]: açık bilgilerden birinde boş hücresi olan kişilere ne olacağını seçer. Hangisinin ne zaman uygun olduğu: [docs/kilavuz.md](kilavuz.md#4-eksik-veri-yöntemleri).

- [[Gruplara al]] (varsayılan): {{Eksik sayılar ortalamayla tamamlanır; eksik seçenekler “Eksik” olarak ayrı tutulur. Herkes gruplara alınabilir.}} Boş hücreler yalnızca hesapta doldurulur; Excel'deki değerler değişmez. Verinizde tam olarak “Eksik” diye yazılmış bir seçenek varsa, boş hücrelerle aynı “Eksik” seçeneği sayılır; v0.4.0 ile yapılan atamalarda tam olarak “Missing” diye yazılmış seçenek de öyle.
- [[Gruplara alma]]: açık bilgilerinden birinde boş hücresi olan kişiler hiçbir gruba alınmaz. Excel'de bu kişilerin grubu "Atanmadı" olur. Bu seçenekte ekranın üstündeki kişi sayısı azalır ve kaç kişinin bu nedenle dışarıda kalacağı yazar.

<!-- çapa: baslangic-sayisi -->
③ [[Başlangıç sayısı]]: rastgele seçimin başladığı sayıdır. Program her açılışta kendiliğinden, uzun (en çok 20 basamaklı) rastgele bir sayı üretir; bir şey yapmanız gerekmez. {{Aynı dosya, aynı ayarlar ve aynı sayı her zaman aynı grupları verir. Bu sayı Excel dosyasına yazılır.}} [[Kopyala]] sayıyı panoya alır. [[Yeni sayı]] yeni bir sayı üretir. Sayıyı yalnızca bir atamayı yeniden üretirken elle yazın (bkz. 8.1).

Bölümün altındaki [[Ayarları şablon olarak kaydet]] bağlantısı, bu ayarları bir dosyaya kaydeder (bkz. 8.2).

## 6. Adım 4–5 · Oluşturuluyor ve Sonuç

### 6.1 Oluşturuluyor

[[Grupları oluştur]] düğmesine basınca kısa bir bekleme ekranı açılır. Önce dosya hazırlanır, sonra dengeli gruplar aranır. Ekranda geçen süre (saniye) ve bir İptal düğmesi görünür. Örnek dosya gibi küçük listelerde bu ekran kısa sürer. Kişi ya da bilgi sayısı arttıkça, denge hassasiyeti küçüldükçe süre uzayabilir. Bitince Sonuç ekranı kendiliğinden açılır.

İptal ederseniz Gruplar ekranına dönersiniz; ayarlarınız korunur.

### 6.2 Sonuç kartı

Gruplar oluşunca Sonuç ekranı açılır.

Bu bölümdeki görüntüler ve sayılar [[Başlangıç sayısı]] 20261216 ile yapılan örnek atamadandır. Kendi başlangıç sayınızla sizin sayılarınız farklı olacaktır; bu normaldir (bkz. 2. bölüm<!-- çapa: ornek-atama -->).

![Sonuç ekranı: hüküm başlığı, grup sayıları, Excel'i indir düğmesi, ayarları kaydetme bağlantısı, bilgi listesi ve Ayrıntılı denge raporu](kullanim-kilavuzu/gorseller/sonuc-karti.png "Adım 5: Sonuç ekranı")

① Başlık, grupların ne kadar benzediğini tek cümleyle söyler:

- Bütün açık bilgilerde iki grup birbirine çok yakınsa başlık yeşildir ve ● Gruplar dengeli yazar.
- Bazı bilgilerde küçük bir fark varsa başlıkta turuncu bir ▲ ve kaç bilgide fark olduğu yazar. Bu örnekte: {{▲ 3 bilgide küçük fark var}}

② Grupların kişi sayıları: {{Deney 27 kişi · Kontrol 27 kişi · gruba alınmayan 1}}

[[Gruplara alma]] seçiliyse ve bilgisi eksik kişi varsa, bu satırın altında kaç kişinin hangi bilgiler eksik olduğu için gruplara alınmadığı yazar; örneğin: {{Eksik bilgi yüzünden 5 kişi (listenin %9'u) gruplara alınmadı: Yaş 3, Öğrenim 2.}} Grupların toplamı gruplara alınabilecek kişi sayısından az olduğu için rastgele dışarıda kalan kişiler de varsa aynı satırın sonunda ayrıca yazar: {{Öteki 2 kişi, grupların toplamı gruplara alınabilecek kişi sayısından az olduğu için rastgele seçimle dışarıda kaldı.}}

③ [[Excel'i indir]]: sonuç dosyasını indirir (bkz. 7. bölüm). İndirince düğmenin altında {{İndirildi.}} yazar.

<!-- çapa: sonucu-indirin -->
> [!WARNING]
> **Sonuç dosyasını mutlaka indirin;** sayfayı kapatınca sonuç kaybolur.

④ [[Bu ayarları sonraki çalışma için kaydet]]: ayarları bir dosyaya kaydeder (bkz. 8.2).

⑤ Bilgi listesi: her açık bilgi için bir satır. Satırın sağındaki rozet o bilgideki durumu gösterir:

- ● Dengeli (yeşil rozet): iki grup bu bilgide çok yakın.
- [[▲ Küçük fark]]: iki grup arasında küçük bir fark var. Altında bir cümle o bilgideki en büyük farkı anlatır. Örneğin İl için: {{“Bursa” seçeneği Deney grubunda biraz daha fazla (%19 / %11).}} Yaş için kartta şu yazar: {{“Yaş” bilgisi boş olan kişiler Kontrol grubunda biraz daha fazla (%7 / %4).}} Bu, Yaş'taki en büyük farktır. Yaş ortalamasında da küçük bir fark var (44,08 ve 41,96); bunu grafiğin özet listesinde ve grafikteki Yaş satırında görürsünüz (bkz. 6.4<!-- çapa: grafik-satirlari -->). Bir bilgideki bütün farkları görmek için grafiğe ya da tabloya bakın.
- Orantılı dağıtılan bilgilerde rozet yoktur; adın yanında {{orantılı dağıtıldı}} yazar (örnekte [[Cinsiyet · orantılı dağıtıldı]]).

⑥ [[Ayrıntılı denge raporu]]: grafik, APA tablosu, ayrıntılı tablo ve teknik özet. Tıklayınca açılır (aşağıda).

Ekranın altında bir düğme ve bir bağlantı var. [[Ayarlara dön]] düğmesi Gruplar ekranına döner. [[Yeni dosyayla başla]] baştan başlar; sonucu indirmediyseniz önce sizi uyarır.

### 6.3 ▲ Küçük fark ne demek, ne yapmalı?

Örnek atamada üç bilgide küçük fark çıktı: İl, Öğrenim ve Yaş. Bu, programın başarısız olduğu anlamına gelmez.

"Küçük fark", iki grup arasındaki standartlaştırılmış farkın, artı ya da eksi yönde, 0,1 ya da daha büyük olduğu demektir (örneğin 0,210 da −0,170 da küçük farktır). İki yönde de 0,1'in altında kalan farklar ihmal edilebilir sayılır. Rastgele atamada küçük farklar her zaman çıkabilir. Özellikle kişi az, seçenek çoksa (örnekte 54 kişi, beş il) bir iki kişinin yer değiştirmesi bile oranı birkaç puan oynatır. Program, seçtiğiniz denge hassasiyetiyle kabul edilen bir atama bulmuştur; ▲ işareti yalnızca bilgi verir.

Ekran da bunu söyler: {{Bu küçük fark çoğu çalışma için sorun değildir. Bu bilgi sizin için çok önemliyse, sonraki çalışmada “Her seçeneği gruplara orantılı dağıt” seçeneğini kullanın.}}

Ne yapmalısınız?

- <!-- çapa: bu-calisma-icin -->
  **Bu çalışma için:** sonucu olduğu gibi kullanın. Sonucu beğenmediğiniz için grupları yeniden oluşturmayın; [[Yeni sayı]] ile "daha iyi" bir sonuç aramayın. Bunu yapmak, rastgele atamanın sağladığı güvenceyi bozar (ayrıntı: [docs/kilavuz.md](kilavuz.md#51-kural-ve-gerekçesi)). Gerçek bir hata yaptıysanız (yanlış dosya, yanlış sütun türü, yanlış grup büyüklüğü), hatayı düzeltip bir kez daha oluşturabilirsiniz; ne yaptığınızı ve nedenini raporunuza yazın.
- <!-- çapa: sonraki-calisma-icin -->
  **Sonraki çalışma için:** bir bilgide daha sıkı denge istiyorsanız bunu grupları oluşturmadan önce kararlaştırın. Seçenekli bir bilgiyse orantılı dağıtma kutusunu işaretleyin (bkz. 4.3<!-- çapa: kutu-isaretlenmeli -->). Ya da daha küçük bir denge hassasiyeti seçin (bkz. 5.1<!-- çapa: denge-hassasiyeti -->).

### 6.4 Denge grafiğini okumak

[[Ayrıntılı denge raporu]] açılınca önce grafiğin başlığı ve küçük farkların özeti görünür. Grafiğin kendisi [[Ayrıntılı grafik]] bölümündedir.

![Denge grafiğinin özeti: başlık cümlesi, küçük farkı olan satırların listesi, öteki satırlar için tek cümle ve kapalı Ayrıntılı grafik bölümü](kullanim-kilavuzu/gorseller/sonuc-grafik-ozeti.png "Adım 5: Denge grafiğinin özeti")

① Başlık Sonuç kartındaki hükümle aynı şeyi söyler: {{3 bilgide gruplar arasında küçük fark var; ayrıntı aşağıda.}}

- ② Liste, küçük farkı olan satırları grafikteki sırayla yazar; her satırda farkın hangi grupta olduğu ve iki grubun değerleri vardır: {{İl · İstanbul: Kontrol grubunda daha fazla (Deney %22,2 · Kontrol %29,6)}}. Eksik göstergesi satırı bilginin adıyla yazılır: {{“Yaş” bilgisi boş olanlar: Kontrol grubunda daha fazla (Deney %3,7 · Kontrol %7,4)}}. Liste en çok 10 satırdır; kalanlar için "ve N satır daha (ayrıntılı grafikte)" yazar.
- ③ Öteki satırlar tek cümleyle özetlenir: {{Grafikteki diğer 5 satırda iki grup birbirine çok yakın.}}
- Orantılı dağıtılan bilgilerin küçük farkları listeye girmez. Böyle bir fark varsa sonda gri bir satır çıkar: "Orantılı dağıtılan bilgilerde, kişiler tam bölünemediği için kaçınılmaz küçük farklar kaldı; ayrıntılı grafikte görebilirsiniz."
- ④ [[Ayrıntılı grafik]]: tıklayınca grafik açılır.

En alttaki [[Aynı bilgiler aşağıdaki tabloda]] bağlantısı, aynı sayıların tablo hâline götürür.

Grafiğin ayrıntılı okunuşu: [docs/kilavuz.md](kilavuz.md#67-denge-grafiğini-okumak).

Açılan bölümde önce iki açıklama satırı, sonra grafik görünür:

![Denge grafiği: her bilgi ve seçenek için iki grubun farkını gösteren noktalar ve üçgenler, gölgeli şerit, Fark, Deney ve Kontrol sütunları](kullanim-kilavuzu/gorseller/sonuc-grafik.png "Adım 5: Ayrıntılı grafik")

① Grafiğin üstündeki cümle nasıl okunacağını özetler: {{Nokta ortadaki çizgiye ne kadar yakınsa iki grup o bilgide o kadar benzer. Gölgeli alan: ihmal edilebilir fark.}} Altındaki satır üçgeni açıklar: {{▲ küçük fark (|fark| ≥ 0,1)}}.

- <!-- çapa: grafik-satirlari -->
  Her satır bir bilgi ya da bir seçenektir. ② İl gibi seçenekli bilgilerde her seçenek ayrı satırdadır (İstanbul, İzmir, …).
- ③ Ortadaki gölgeli şerit ihmal edilebilir fark alanıdır ([[ihmal edilebilir fark (±0,1)]]). Şeridin içindeki mavi noktalar: iki grup o satırda çok yakın.
- Şeridin dışındaki turuncu ▲ üçgenler: küçük fark var.
- ④ Yön: sol yarı [[Deney grubunda daha fazla]], sağ yarı [[Kontrol grubunda daha fazla]] anlamına gelir. Örneğin Bursa'nın üçgeni soldadır: Bursa'dan gelen kişiler Deney grubunda daha fazla.
- ⑤ Sağdaki sütunlar sayıları verir: [[Fark]] (standartlaştırılmış fark), sonra iki grubun değerleri. Sayı bilgilerinde ortalama, seçeneklerde yüzde yazar. Fark sütunu işaretsizdir, yalnızca farkın büyüklüğünü verir; yönü noktanın yeri söyler. İşaretli fark (SMD) APA tablosundadır (bkz. 6.5).
- Ekran okuyucu her satırı sözle okur: fark, yön ve iki grubun değerleri. Örneğin: {{İl, İstanbul: küçük fark; fark 0,170; Kontrol grubunda daha fazla (Deney %22,2, Kontrol %29,6).}}
- Yaş · eksik satırı, yaşı boş olan kişilerin oranını karşılaştırır.
- Orantılı dağıtılan bilgiler en altta ayrı bir başlık altında görünür ([[ORANTILI DAĞITILAN BİLGİLER]]).
### 6.5 APA tablosu ve kopyalama

Grafiğin altında, makalenize koyabileceğiniz APA 7 biçiminde bir tablo var.

![APA tablosu: anlamlılık düzeyi seçimi, dil seçimi, Tabloyu kopyala düğmesi ve Tablo 1 başlıklı tablo ile notu](kullanim-kilavuzu/gorseller/sonuc-apa.png "Adım 5: APA tablosu")

① [[Anlamlılık düzeyi (α)]]: Karar sütununun hangi düzeye göre yazılacağını seçer: [[0,05]] (varsayılan), [[0,01]] ya da [[0,001]]. Bu seçim yalnızca APA tablolarını değiştirir; gruplar değişmez. Excel'in APA sayfaları indirdiğiniz andaki düzeyle yazılır.

② Tablonun dilini ve ondalık ayırıcısını seçin: [[Türkçe, virgül]], [[Türkçe, nokta]] ya da [[English]]. Türkçe arayüzde tablo [[Türkçe, virgül]] ile açılır. Bu seçim yalnızca ekrandaki tabloyu ve kopyalanan tabloyu değiştirir.

③ [[Tabloyu kopyala]]: tabloyu biçimiyle panoya alır. Word'e yapıştırınca eğik yazılar ve çizgiler korunur.

④ Tablo: her bilgi için iki grubun değerleri, test, Karar, *p* ve SMD (standartlaştırılmış fark). Sayı bilgilerinde Türkçe tabloda {{Ort. (SS)}}, İngilizce tabloda *M* (*SD*) yazar. Karar sütunu *p* değerini seçtiğiniz düzeyle karşılaştırır: {{Fark anlamlı}} ya da {{Fark anlamlı değil}}. Tablonun altındaki not, kısaltmaları ve testleri açıklar. Orantılı dağıtılan bilgiler ve dengelemede kullanılmayan bilgiler, adlarının yanındaki küçük bir harfle kendi dipnotlarına bağlanır; dipnot o harfin ne anlama geldiğini söyler. Harfler tablodaki sıraya göre verilir: tabloda ilk geçen dipnot "a", ikincisi "b" olur. Bu yüzden aynı harf her tabloda aynı anlama gelmeyebilir.

Karar sütununa ya da *p* değerlerine göre "gruplar eşit" ya da "değil" diye karar vermeyin. Tablonun notu bunu söyler: {{p değerleri betimleyicidir; dengeyi SMD gösterir}}. Not ayrıca şunu hatırlatır: dengelenen bilgilerde *p* değerleri yükselme eğilimindedir; dengelemede kullanılmayan bilgilerde ise gerçek bir fark olmasa da testlerin yaklaşık α oranında anlamlı çıkması beklenir. Dengeyi SMD sütununa bakarak değerlendirin. Ayrıntı: [docs/kilavuz.md](kilavuz.md#27-standartlaştırılmış-ortalama-farkı-smd-ve-01-eşiği), [docs/kilavuz.md](kilavuz.md#28-p-değerinin-denge-raporundaki-ikincil-rolü) ve [docs/kilavuz.md](kilavuz.md#62-denge-raporu-sayfası).

APA tablosunun altında aynı sayıları içeren ayrıntılı bir tablo ([[Tablo]]) daha var; her satırda bilgi, seçenek, iki grubun değeri, SMD, *p* ve kullanılan test yazar.

### 6.6 Teknik özet

Ayrıntılı denge raporunun en altında bir satırlık teknik özet var.

![Teknik özet satırı ve sonundaki başlangıç sayısı](kullanim-kilavuzu/gorseller/sonuc-teknik-ozet.png "Adım 5: Teknik özet satırı")

Bu satırdaki değerler yöntemle ilgilidir; okumanız gerekmez, atlayabilirsiniz. Merak ederseniz kısaca: M, bulunan atamanın iki grup arasındaki toplam dengesizlik ölçüsüdür; eşik a, kabul edilecek en büyük dengesizliktir; pₐ, seçtiğiniz denge hassasiyetidir; çekim, programın kabul edilen atamayı bulana kadar denediği rastgele atama sayısıdır; r ve "nominal" yöntemin teknik ayrıntılarıdır. Hepsinin anlamı şu bölümlerdedir: M ve r için [docs/kilavuz.md](kilavuz.md#23-mahalanobis-uzaklığı); eşik a için [docs/kilavuz.md](kilavuz.md#24-mnin-dağılımı-ve-eşik-a); pₐ için [docs/kilavuz.md](kilavuz.md#25-kabul-olasılığı-p_a); çekim için [docs/kilavuz.md](kilavuz.md#22-yeniden-rastgeleleme); "nominal" için [docs/kilavuz.md](kilavuz.md#62-denge-raporu-sayfası). Önemli olan ① satırın sonundaki başlangıç sayısıdır (örnekte 20261216). Atamayı yeniden üretmek için bu sayı gerekir. Sayı Excel dosyasının Parametreler sayfasında da yazılıdır.

Atamayla ilgili uyarılar varsa (örneğin orantılı dağıtım yapılamadıysa) teknik özetin altında bir uyarı listesi çıkar.

## 7. Excel çıktısı

[[Excel'i indir]] düğmesi `equiset-sonuc-<dosya adı>-<tarih>.xlsx` adında bir dosya indirir. Örnek dosyada adı `equiset-sonuc-equiset-ornek-2026-12-16.xlsx` olur. APA tablosu için 0,05 dışında bir anlamlılık düzeyi seçtiyseniz dosya adının sonuna bu düzey de eklenir; örneğin 0,01 için `-alfa-0.01`. Dosya, indirdiğiniz andaki arayüz dilinde yazılır; Türkçe arayüzde beş sayfası vardır:

| Sayfa | Ne için? |
| --- | --- |
| **Atama** | Sizin dosyanız, bütün sütunları ve satırlarıyla. Sağa dört sütun eklenir: Satır no (Excel'deki satır numarası), Grup (atanan grup ya da "Atanmadı"), Tabaka (orantılı dağıtımdaki öbek) ve Atanmama nedeni (gruba alınmayanlarda). Grupları bu sayfadan okursunuz. |
| **Denge raporu** | Her açık bilgi ve seçenek için iki grubun değerleri ve farkları. Ekrandaki ayrıntılı tablonun Excel hâli. |
| **Parametreler** | Atamanın kaydı: Equiset sürümü, girdi dosyası, bütün ayarlar, başlangıç sayısı, tarih. Atamayı denetlemek ve yeniden üretmek için gerekir. |
| **APA Tablo** | APA tablosu, Türkçe, ondalık virgül. |
| **APA Table** | APA tablosu, İngilizce, ondalık nokta. |

Grup adları varsayılan çiftse her APA sayfası kendi dilinin adlarını kullanır: APA Tablo'da Deney ve Kontrol, APA Table'da Treatment ve Control. Kendi verdiğiniz adlar iki sayfada da aynı kalır.

Atanmama nedeni iki türlüdür: "Eksik veri" ([[Gruplara alma]] seçiliyken açık bir bilgisi boş olan kişi) ya da "Rastgele seçilmedi" (grupların toplamı gruplara alınabilecek kişi sayısından az olduğu için rastgele dışarıda kalan kişi). Sayfaların ayrıntılı anlatımı: [docs/kilavuz.md](kilavuz.md#6-sonuç-dosyası-ve-parametreler-sayfası).

> [!WARNING]
> **Sonuç dosyası kişisel veri içerir.** Atama sayfası katılımcı listenizin tamamını içerir: dosyanızdaki adlar, numaralar ve diğer bilgiler. Bu dosyayı katılımcı listeniz kadar özenle saklayın:
>
> - Kurumunuzun ve etik kurulunuzun veri saklama kurallarına uyun.
> - Dosyayı şifreli bir klasörde ya da kurumun izin verdiği güvenli bir yerde tutun. Şifrelenmemiş e-postayla göndermeyin; herkese açık paylaşım klasörlerine koymayın.
> - Yayımlayacağınız ya da paylaşacağınız tablolar için yalnızca APA sayfalarını ya da ekrandan kopyaladığınız tabloyu kullanın; bunlarda kişi bilgisi yoktur.
> - İndirdiğiniz dosyanın değiştirilmemiş bir kopyasını arşivleyin. Bu kopyayı Excel'de açıp kaydetmeyin: Excel dosyayı yeniden yazar ve Parametreler sayfasındaki bazı değerleri bozabilir. İncelemek ve çalışmak için ayrı bir kopya kullanın.

Ayar dosyası (bkz. 8.2) kişilerin satırlarını içermez. İçinde yalnızca sütun adları, ayarlar, grup adları ve birleştirilen seçeneklerin adları vardır.

## 8. Aynı atamayı yeniden üretmek ve ayarları yeniden kullanmak

### 8.1 Aynı atamayı yeniden üretmek

Equiset aynı girdiden her zaman aynı sonucu üretir. Bir atamayı (örneğin bir hakemin ya da denetçinin isteğiyle) yeniden üretmek için beş şey aynı olmalıdır:

1. Aynı Equiset dosyası: bu atama için `equiset-v0.4.0.html`. Kullandığınız HTML dosyasını sonuç dosyasıyla birlikte saklayın.
2. Aynı katılımcı dosyası (aynı sayfa ve başlık satırı).
3. Bilgiler adımındaki aynı ayarlar: açık bilgiler, türleri, orantılı dağıtma kutuları, ondalık ve "Diğer" seçimleri.
4. Gruplar adımındaki aynı ayarlar: grup adları, kişi sayıları, denge hassasiyeti, bilgisi eksik kişiler.
5. Aynı başlangıç sayısı.

Bunların hepsi sonuç dosyasının Parametreler sayfasında yazılıdır. Başlangıç sayısını Teknik özetten ya da Parametreler sayfasından alıp [[Başlangıç sayısı]] alanına yazın.

**Yeniden üretmek ile yeniden denemek aynı şey değildir.** Yeniden üretmek, aynı başlangıç sayısıyla aynı sonucu bir daha almaktır; denetim içindir. Sonucu beğenmeyip başka bir başlangıç sayısıyla yeniden denemek ise yapılmamalıdır (bkz. 6.3<!-- çapa: bu-calisma-icin -->). Aynı dosyayla aynı oturumda ikinci kez grup oluşturursanız ya da gruplar oluşturulduktan sonra [[Yeni sayı]] düğmesine basarsanız program sizi bu konuda uyarır.

### 8.2 Ayarları kaydetmek ve yeniden kullanmak

Ayarlarınızı bir sonraki çalışmada ya da yeniden üretimde kullanmak için kaydedebilirsiniz. İki yol var:

- Gruplar ekranında, [[Gelişmiş]] bölümünün altındaki [[Ayarları şablon olarak kaydet]].
- Sonuç ekranındaki [[Bu ayarları sonraki çalışma için kaydet]].

İkisi de `equiset-ayarlar-<dosya adı>.json` adında küçük bir ayar dosyası indirir. Bu dosyada Bilgiler adımındaki ayarlar (sütun adlarına göre), denge hassasiyeti, bilgisi eksik kişiler seçimi ve grup adları vardır. **Grupların kişi sayıları ve başlangıç sayısı ayar dosyasına yazılmaz;** bunları her seferinde Gruplar ekranında kendiniz girin.

Ayarları kullanmak için Dosya ekranında [[Önceki bir çalışmanın ayarlarını kullan]] bağlantısına basın ve ayar dosyasını seçin. Ayar dosyası yerine daha önce indirdiğiniz bir sonuç Excel dosyasını da seçebilirsiniz; program ayarları onun Parametreler sayfasından okur. Seçince ekranda {{Önceki çalışmanın ayarları kullanılacak}} yazar; vazgeçmek için yanındaki [[Vazgeç]] bağlantısına basın. Sonra katılımcı dosyanızı seçin.

Bilgiler ekranında ayarlar sütun adlarına göre uygulanır ve listenin üstünde {{Önceki ayarlar uygulandı.}} yazar. Dosyada yeni bir sütun varsa sizden onay istenir (bkz. 4.4, "Önceki ayarlarla gelen yeni bilgi ve Onayla"). Önceki çalışmadaki bir sütun yeni dosyada yoksa bant bunu da yazar. Ayarlar uygulansa da her ekranı gözden geçirin.

## 9. Sık sorulan sorular ve sorun giderme

### Dosya

**Dosya okunamadı diyor.** Dosya bozuk olabilir ya da gerçek bir Excel dosyası olmayabilir (örneğin uzantısı değiştirilmiş bir metin dosyası). Dosyayı Excel'de açın, "Farklı kaydet" ile xlsx olarak kaydedin ve yeniden seçin.

**Dosya boş diyor ya da kişi sayısı yanlış.** Yanlış sayfa okunmuş olabilir; dosyada birden çok sayfa varsa sayfa adının yanındaki [[değiştir]] ile doğru sayfayı seçin. Başlıklar ilk satırda değilse başlık satırını değiştirin (bkz. 3. bölüm<!-- çapa: baslik-satiri -->). Tamamen boş satırlar sayılmaz.

### Bilgiler

**Devam düğmesi soluk, basamıyorum.** Düğmenin solundaki yazı nedenini söyler. Örneğin Bilgiler adımında bir soru yanıtlanmamıştır, bir yeni bilgi onaylanmamıştır ya da hiçbir bilgi açık değildir. Gruplar adımında bir grup adı ya da kişi sayısı geçersizdir; alanın altında ne olduğu yazar.

**Bir sütun kapalı geliyor.** Program bazı sütunları kendiliğinden kapalı getirir: kişileri tanıtan sütunu, tarih sütunlarını, herkeste aynı değeri olan sütunları ve çok sayıda farklı yazı değeri olan sütunları (örneğin ad soyad). Dengelemek istediğiniz bir bilgi kapalıysa anahtarını açın ve türünü denetleyin.

**{{… farklı seçenek var}} uyarısı çıkıyor.** Program bir bilgiyi dengelerken her seçeneği ayrı bir denge koşulu sayar; 23 seçenekli bir sütun yirmiden fazla ayrı koşul demektir. Koşul sayısı arttıkça program her birini daha az sıkı tutabilir ve her bilgi, bu sütun da dahil, daha gevşek dengelenir. Bu bilgiyi açmadan önce az kişili seçenekleri dosyanızda birleştirmeyi düşünün (örneğin “Diğer” altında) ya da bu bilgiyi kapalı bırakın.

**Kişileri tanıtan bir sütun bulunamadı diyor.** Program kişileri tanıtan bir sütun bulamadıysa kişiler Excel satır numarasıyla tanınır. Böyle bir sütununuz varsa [[değiştir]] ya da seç bağlantısıyla onu seçin.

**Aynı kimliğin birden çok kez geçtiğini söylüyor.** Kişileri tanıtan sütunda aynı değer birden çok satırda var. İleti satır numaralarını verir. Dosyanızda aynı kişinin iki kez yazılmadığını denetleyin, kimlikleri düzeltip dosyayı yeniden seçin.

**Bir sütunda nokta ve virgülün karıştığını söylüyor.** Bazı sayılarda ondalık ayırıcı nokta, bazılarında virgül. Dosyada bu sütunu tek biçime getirip yeniden seçin ya da bu bilgiyi kapatın.

**Sayı olmayan değerlerin boş sayılacağını söylüyor.** Sayı türündeki bir sütunda "yok", "-" gibi yazılar var. Bu hücreler boş sayılır. Gerçekten bir yazıysa düzeltin; boş anlamına geliyorsa bir şey yapmanız gerekmez. «Bilgisi eksik kişiler» için [[Gruplara alma]] seçiliyse bu kişiler gruplara alınmaz ve Sonuç ekranındaki eksik bilgi dökümünde o sütunun sayısına katılır.

### Gruplar ve sonuç

**Hiçbir atama istenen dengeye ulaşamaz diyor.** Seçtiğiniz bilgilerden birinde bir değer çok az kişide var (örneğin birkaç boş hücre ya da birkaç kişinin seçtiği bir seçenek). Bu kişiler iki gruba yeterince eşit bölünemiyor; bu yüzden seçtiğiniz denge hassasiyetiyle hiçbir atama kabul edilemez. Program bunu grupları aramaya başlamadan söyler. İleti hangi bilgide sorun olduğunu ve neler yapabileceğinizi yazar; örneğin denge hassasiyetini 0,05 yapmak ya da bu bilgiyi kapatmak. İletideki önerilerden birini uygulayıp grupları yeniden oluşturun. Aynı sorun başka bilgilerde de varsa ileti onları da sayar.

**Yeterince dengeli gruplar bulunamadı diyor.** Program seçtiğiniz denge hassasiyetiyle bir atama bulamadı. İleti önce denge hassasiyetini “0,05” yapmanızı önerir: [[Gelişmiş]] bölümünde [[0,05]] seçip grupları yeniden oluşturun. Sorun sürerse az kişili seçeneği ya da boş hücresi olan bilgileri kapatmayı deneyin. Gruplar zaten 0,05 ile oluşturulduysa ileti “0,05” önerisini vermez, yalnızca bu bilgileri kapatmayı önerir.

**Grup adıyla ilgili bir hata var.** Grup adları boş olamaz, birbirinin aynı olamaz ve "Atanmadı" olamaz. Alanın altındaki yazı hangisi olduğunu söyler.

**Kişi sayısıyla ilgili bir hata var.** Her grupta en az 2 kişi olmalı ve iki grubun toplamı gruplara ayrılabilecek kişi sayısını geçmemeli. [[Gruplara alma]] seçiliyse bilgisi eksik kişiler bu sayıdan düşer; sayıları yeniden eşit bölmek için [[Eşit böl]] düğmesine basın.

**Orantılı dağıtım yapılamadı diyor.** Orantılı dağıtmak istediğiniz bilgide bazı seçenekler çok az kişide olduğu için kişiler gruplara seçenek seçenek bölünemedi. Bilgi yine de diğerleriyle birlikte dengelendi. Orantılı dağıtım gerekiyorsa az kişili seçenekleri birleştirmeyi ya da “orantılı dağıt” kutusunu daha az bilgide işaretlemeyi deneyin (bkz. 4.3<!-- çapa: kutu-isaretlenmemeli -->).

### Kayıt ve gizlilik

**Dosyam internete gidiyor mu?** Hayır. Equiset hiçbir ağ isteği yapmaz. Dosyanız bilgisayarınızda okunur, sonuç bilgisayarınızda üretilir.

**Sonucu indirmeden sayfayı kapattım.** Sonuç kaybolur. Aynı dosya, aynı ayarlar ve aynı başlangıç sayısıyla aynı atamayı yeniden üretebilirsiniz (bkz. 8.1). Başlangıç sayısını bilmiyorsanız yeni bir atama yapmanız gerekir; bunu raporunuza yazın.

### Hata iletileri

**Ekranda bir hata kodu var (büyük harfli, örneğin IC_HATA).** Sayfayı yenileyip yeniden deneyin. Sorun sürerse kodu ve iletiyi not edip bildirin.

## 10. Kısa sözlük

- **Bilgi:** Excel dosyanızdaki bir sütun (Yaş, Cinsiyet gibi).
- **Dengelemek:** iki grubu bir bilgide birbirine benzetmek. Sayılarda ortalamaları, seçeneklerde oranları yakınlaştırmak.
- **Sayı:** büyüklüğü anlamlı bir bilgi (yaş, puan, gelir).
- **Seçenek:** ad ya da sınıf olan bir bilginin değerleri (Kadın/Erkek, il adları, okul kodları).
- **Orantılı dağıtım:** bir seçenekli bilginin her seçeneğini iki gruba grup büyüklükleriyle orantılı paylaştırmak. Yöntem kılavuzunda "tabakalama" adıyla geçer.
- **Kişileri tanıtan sütun:** her kişiye özgü kod ya da numara (kimlik). Dengelenmez.
- **Denge hassasiyeti (pₐ):** grupların ne kadar benzer olacağını belirleyen ayar. Küçüldükçe gruplar daha çok benzer.
- **Başlangıç sayısı:** rastgele seçimin başladığı sayı. Aynı sayı, aynı dosya ve aynı ayarlar aynı grupları verir.
- **SMD (standartlaştırılmış fark):** iki grup arasındaki farkın ölçüsü. 0'a yakınsa gruplar benzer. Eksi ya da artı, 0,1 ve üstündeki farklar "küçük fark" olarak işaretlenir.
- **Ayar dosyası (şablon):** ayarlarınızı saklayan küçük JSON dosyası. Kişi bilgisi içermez.
- **Sonuç dosyası:** [[Excel'i indir]] ile indirilen, grupları ve denge raporunu içeren Excel dosyası. Kişisel veri içerir.
- **Gruba alınmayan:** hiçbir gruba atanmayan kişi. Excel'de grubu "Atanmadı" yazar.
