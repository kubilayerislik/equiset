# §10 metin tablosu: taslak (yalnızca olgular; "Öneri" sütunu boş)

Kaynak dal: `v031` (0.3.1-dev, `f2112f0`). v0.3.0 metinleri `v0.3.0` etiketinden (`fd1cfe7`) okundu.
Satır numaraları bu iki sürüme aittir. Metinler kaynaktan harfi harfine kopyalandı. `${…}` ile gösterilen
yerler çalışma anında doldurulur.

Ad notu: Pilot kaydındaki adlar ekrandakiyle aynı değil. "Tür değiştir" düğmesinin ekrandaki adı
"türü değiştir". "Her grubu birebir eşit dağıt" kutusunun ekrandaki adı "Her seçeneği gruplara birebir eşit
dağıt" (`docs/pilot-kaydi.md:10-11`).

---

## 1. Pilotta anlaşılmayan üç yer (a, b, c)

### Özet tablo

| | Yer | v0.3.0 metni | v0.3.1 metni (bugün) | Ekran metni soruyu yanıtlıyor mu? | Öneri |
|---|---|---|---|---|---|
| a | Adım 2 · Bilgiler, her bilgi satırının sağındaki anahtar | Görünür etiket yok. Ekran okuyucu adı: `${b.baslik} dengelensin`. Sayfa başlığı: "Hangi bilgiler dengelensin?" Alt satır: "Açık olan bilgiler iki grupta benzer olacak şekilde dağıtılır." | v0.3.0 ile aynı. Kapalı satırda ayrıca "APA tablosunda göster" kutusu çıkar. | **Hayır.** "Açık" durumu alt satırda kısaca anlatılıyor. "Kapalı" durumun ne yaptığı hiçbir yerde yazmıyor; v0.3.1'de kapalı bilgi APA tablosunda yine de yer alıyor. | |
| b | Adım 2 · Bilgiler, satırda türün yanındaki bağlantı | Görünür: "Sayı · türü değiştir" ya da "`${n}` seçenek · türü değiştir". Ekran okuyucu adı: `${b.baslik} türünü değiştir` | Görünür metin aynı. Ekran okuyucu adı: `türü değiştir: ${b.baslik}` | **Hayır.** Bağlantı yalnızca eylemin adını veriyor. Sayı ile seçenek arasındaki farkı (ortalama mı, oranlar mı dengelenir), ne zaman değiştirileceğini ve yan etkilerini söylemiyor. | |
| c | Adım 2 · Bilgiler, açık ve seçenekli satırdaki onay kutusu | "Her seçeneği gruplara birebir eşit dağıt" (görünür etiket; ayrı bir ekran okuyucu adı yok, etiket `<label>` içinde) | v0.3.0 ile aynı | **Hayır.** "Birebir eşit" ifadesi eşit olmayan gruplarda yanlış: çekirdek orantılı böler. Kutu işaretlenmezse ne olduğunu da söylemiyor (bilgi yine dengelenir). Birden çok bilgide birleşimlerin paylaştırıldığını ve dağıtımın yapılamayabileceğini de söylemiyor. | |

### a) Bilgiler adımındaki anahtar ("dengelensin")

**Yer**
- v0.3.1: `web/src/ekranlar/Bilgiler.tsx:328-334` (satırdaki `Anahtar`)
  - başlık: `:582-584`; alt satır: `:585`
  - bileşen: `web/src/ui/Anahtar.tsx:26-52`; `aria-label` `:32`'de
- v0.3.0: `web/src/ekranlar/Bilgiler.tsx:236-242`; başlık `:491`, alt satır `:493`

**v0.3.0 metni (harfi harfine)**
- Başlık (`Bilgiler.tsx:491`): `Hangi bilgiler dengelensin?`
- Alt satır (`:493`): `Açık olan bilgiler iki grupta benzer olacak şekilde dağıtılır.`
- Anahtarın görünür etiketi: yok.
- Anahtarın ekran okuyucu adı (`:238`): `` `${b.baslik} dengelensin` `` (ör. "Yaş dengelensin"), `role="switch"`, `aria-checked`.
- İpucu (`title`): yok.
- Kilitli satırda anahtarın yanındaki metin (`aria-describedby` ile bağlı, `:235`): `SABIT_SUTUN_ACIKLAMASI` = "Herkeste aynı değer var; dengelemeye katılamaz."
- "Tümü" anahtarı (`:518`): `etiket="Tüm bilgileri aç ya da kapat"`. Yanındaki yazı (`:444-448`): 'Tümü açık' / 'Tümü kapalı' / `` `${acikSayisi} / ${adaylar.length} açık` ``

**v0.3.1 metni (bugün)**
- Başlık (`Bilgiler.tsx:583`) ve alt satır (`:585`): v0.3.0 ile aynı.
- Anahtarın ekran okuyucu adı (`:330`): `` `${b.baslik} dengelensin` ``. Görünür etiket yok, `title` yok.
- Kilitli satırda anahtarın yanındaki metin (`:323-327`):
  - herkeste aynı: `SABIT_SUTUN_ACIKLAMASI` (`web/src/hatalar.ts:183`) = "Herkeste aynı değer var; dengelemeye katılamaz."
  - boş: `BOS_SUTUN_ACIKLAMASI` (`hatalar.ts:186`) = "Hiç değer yok; dengelemeye katılamaz."
- Yeni: kapalı satırda onay kutusu `APA_GOSTER_ETIKETI` = "APA tablosunda göster" (`web/src/metinler-v031.ts:27`, çizim `Bilgiler.tsx:294-310`).
  - Kimlik benzeri sütunda kutu kapalıyken altta `KIMLIK_BENZERI_NEDENI` yazar (bkz. §10/10).
- "Tümü" yazısı (`:536-540`) ve anahtarı (`:610`): v0.3.0 ile aynı.

**Karar: Hayır.** Alt satır açık bilgide ne olduğunu söylüyor ("iki grupta benzer olacak şekilde dağıtılır").
Kapalı bilgide ne olduğu ekranda yazmıyor. v0.3.1'de bu daha da önemli, çünkü kapalı bilgi atamada
kullanılmıyor ama APA tablosunda yine de yer alabiliyor. Ayrıca anahtarın yanında görünür bir etiket yok;
anlamı yalnızca sayfa başlığından çıkarılıyor. Kılavuz da bunu söylüyor (4.1, satır 90).

**Kılavuzun açıklaması (`docs/kullanim-kilavuzu.md`)**
- 73: "Bu adımın başlığı [[Hangi bilgiler dengelensin?]] sorusudur. Burada iki grupta hangi bilgilerin benzer olacağını seçersiniz. Başlığın altındaki cümle bunu özetler: {{Açık olan bilgiler iki grupta benzer olacak şekilde dağıtılır.}}"
- 81: "② Satırın sağındaki anahtar: bu bilginin dengelenip dengelenmeyeceğini seçer."
- 90: "Her bilginin satırının sağında bir anahtar var. Anahtarın yanında yazı yoktur; anlamını başlıktaki soru verir: [[Hangi bilgiler dengelensin?]]"
- 92: "**Anahtar açıkken mavidir**, yuvarlak düğme sağdadır. Bu bilgi dengelenir: program iki grubu bu bilgide birbirine benzetmeye çalışır."
- 93: "**Anahtar kapalıyken gridir**, yuvarlak düğme soldadır. Bu bilgi dengelenmez."
- 98: "Hangi bilgileri açmalısınız? Sonucu etkileyebileceğini düşündüğünüz, çalışmadan önce ölçülmüş bilgileri. Örneğin yaşın ya da öğrenimin sonucu etkileyebileceğini düşünüyorsanız Yaş ve Öğrenim açık kalsın. Sonuçla ilgisi olmayan bir bilgiyi (örneğin anketin doldurulduğu saat) kapatın. Gereğinden çok bilgi açmak dengeyi zorlaştırır."
- 100-105:
  - "**Kapalı bir bilgiye ne olur?**"
  - "- Gruplar oluşturulurken kullanılmaz."
  - "- Sonuç ekranındaki bilgi listesine ve denge grafiğine girmez; Excel dosyasındaki Denge raporu sayfasında da yer almaz. Satırındaki "APA tablosunda göster" kutusu açıksa APA tablosunda ve Excel'in APA sayfalarında yer alır; adının yanındaki dipnot, dengelemede kullanılmadığını söyler."
  - "- Bilgisi eksik kişileri gruplara almama seçeneğini seçtiyseniz (bkz. 5.1<!-- çapa: eksik-kisiler -->), kapalı bir bilgideki boş hücre kişiyi dışarıda bırakmaz. Yalnızca açık bilgilerdeki boş hücreler sayılır."
  - "- Excel dosyasının Atama sayfasında olduğu gibi durur. Sütun silinmez, değerleri değişmez."

**Kodun gerçekte yaptığı (v0.3.1)**
- **Anahtar yalnızca `acik` alanını değiştirir:** `durum.ts:435-438`. Tür, eşit dağıtma işareti ve APA seçimi korunur (`durum.ts:342-343`).
  - Kimlik sütunu ve kilitli (boş ya da herkeste aynı) sütun açılamaz (`durum.ts:346-348`, `:356-362`).
- **Açık bilgi:** yapılandırmada `dengelensin: true` olur (`yapilandirma.ts:43-45`, `:51`). Rolü `Numeric`, `Categorical` ya da `Stratum` olur (`crates/core/src/config.rs:123-138`).
  - Kodlanır ve atama ölçütüne girer (`encode/matrix.rs:270-279`, `ham_sutunlar`).
  - Sonuç ekranındaki listede, grafikte ve Denge raporu sayfasında yer alır.
  - APA tablosunda her zaman bulunur (`yapilandirma.ts:62`, `apa_goster` true).
- **Kapalı bilgi:** `dengelensin: false` → rol `Unused` (`config.rs:126-127`).
  - Kodlanmaz, ölçüte girmez (`matrix.rs:276`).
  - Sonuç listesine, grafiğe ve Denge raporuna girmez (tasarım §7.2).
  - "Gruplara alma" yönteminde eksik denetimi yalnızca kodlanan sütunlara bakar (`matrix.rs:263-266`: `ham_sutunlar`'ı `encode` ve `kalan_kisi` ortak kullanır).
- **Kapalı ama APA tablosunda:** türü `sayi` ya da `secenek` ise ve "APA tablosunda göster" açıksa APA tablosuna ve Excel'in APA sayfalarına girer (`matrix.rs:209-231`, `kapali_okuma`).
  - Adının yanında kapalı dipnotu yazar: `DIPNOT_KAPALI_TR`, `tablo.rs:330-333` ve `:503`.
  - "APA tablosunda göster" varsayılan olarak açıktır. Kimlik benzeri sütunda kapalı başlar (`durum.ts:264`).
- **APA tablosuna hiç girmeyenler:** önerisi "kullanılamaz" olan (tarih, 20'den fazla farklı değer, boş, herkeste aynı) kapalı sütun. Türü yeniden `kullanilamaz` olur (`yapilandirma.ts:15-18`). Kutu bu satırlarda hiç çıkmaz (`durum.ts:369-371`).
- **Excel:** Atama sayfasında özgün sütun olarak kalır. APA tablosuna giren kapalı sütunun veri özeti Parametreler'e de yazılır (tasarım §7.1, "Veri özetleri ve okuma uyarıları").
- **Varsayılan durum (yeni dosya):** önerisi kullanılabilir, kimlik önerisi ya da kimlik benzeri olmayan ve en az iki farklı değeri olan sütun açık başlar (`durum.ts:254`).
  - Kimlik benzeri sütun kapalı başlar.
  - Tek dolu değer ile boş hücreleri olan sütun da kapalı başlar ve APA tablosuna girer.
- **v0.3.0 farkı:** v0.3.0'da kapalı bilgi `unused` rolüyle hiçbir hesaba ve APA tablosuna girmiyordu (v0.3.0 `web/src/model/yapilandirma.ts:12`: `if (!b.acik) return "unused";`).

### b) "türü değiştir"

**Yer**
- v0.3.1: `web/src/ekranlar/Bilgiler.tsx:269-279`
  - tür metni: `:203`
  - eylem: `durum.ts:449-450` (`turDegistir`)
- v0.3.0: `Bilgiler.tsx:198-208` (tür metni `:151`); eylem `rolDegistir`

**v0.3.0 metni**
- Tür metni (`:151`): `` kategorik ? `${sutun?.distinct ?? 0} seçenek` : 'Sayı' ``. Ekranda "Sayı" ya da ör. "9 seçenek".
- Ayırıcı: `' · '`.
- Bağlantının görünür metni (`:207`): `türü değiştir`.
- Ekran okuyucu adı (`:203`): `` `${b.baslik} türünü değiştir` ``.
- İpucu ya da yardım satırı: yok.

**v0.3.1 metni (bugün)**
- Tür metni (`:203`) ve görünür metin (`:278`): v0.3.0 ile aynı.
- Ekran okuyucu adı (`:274`): `` `türü değiştir: ${b.baslik}` `` (v0.3.0'dan farklı).
- İpucu ya da yardım satırı: yok.

**Karar: Hayır.** Ekranda yalnızca bugünkü tür ("Sayı" / "9 seçenek") ve eylemin adı var. "Sayı" ile "seçenek"in
dengelemede ne demek olduğu yazmıyor. Kılavuzdaki karar sorusu ("4, 2'nin iki katı mı?") ve yan etkiler de
yazmıyor (eşit dağıtma kutusunun kaybolması, APA satırının biçimi).

**Kılavuzun açıklaması (`docs/kullanim-kilavuzu.md`)**
- 82: "③ [[türü değiştir]]: programın bu sütunu nasıl okuduğunu değiştirir."
- 109: "Program her sütunun türünü kendisi tahmin eder. İki tür var:"
- 111: "- **Sayı:** bir miktar; büyüklüğü anlamlı. Örnek dosyada Yaş. Sayı türündeki bilgide iki grubun ortalaması birbirine yaklaştırılır."
- 112: "- **Seçenek:** bir ad ya da sınıf. Örnek dosyada Cinsiyet ({{2 seçenek}}), Öğrenim ({{4 seçenek}}), İl ({{5 seçenek}}). Seçenekli bilgide her seçeneğin iki gruptaki oranı birbirine yaklaştırılır."
- 114: "Tahmin yanlışsa [[türü değiştir]] bağlantısına basın. Tür Sayı ise seçeneğe, seçenekse Sayı'ya döner. Ne zaman gerekir?"
- 117: "Kısa bir ön testin 0–8 arası puanları az sayıda farklı değer olduğu için program bu sütunu seçenek sanabilir. Puan bir miktardır; türünü Sayı yapın. Böylece gruplar arasında ortalaması dengelenir."
- 129: "Tür Sayı olunca eşit dağıtma kutusu kaybolur; bu kutu yalnızca seçenekli bilgilerde vardır."
- 131: "Tersi de olabilir: okul kodu gibi 10'dan fazla farklı sayı içeren bir sütunu program Sayı sanar. Bu sayılar bir miktar değil, ad olduğu için türünü seçeneğe çevirin."
- 134: "> Yaş, puan ya da gelir gibi gerçek bir miktarı seçeneğe çevirmeyin. Program o zaman her farklı değeri ayrı bir seçenek sayar: örnek dosyada Yaş seçeneğe çevrilirse 30 seçenek çıkar ve eşit dağıtma kutusu belirir. Bu, dengelemeyi anlamsızlaştırır. Yanlışlıkla bastıysanız [[türü değiştir]] bağlantısına bir kez daha basın; tür Sayı'ya döner."
- 138: "> Kısacası şunu sorun: "Bu sütunda 4, 2'nin iki katı mı?" Evetse (puan, yaş, gelir) tür Sayı olmalı. Hayırsa (okul kodu, il kodu, grup numarası) tür seçenek olmalı."
- 140: "Program, yalnızca sayı içeren ve 10'dan fazla farklı değeri olan sütunları Sayı, daha az farklı değeri olanları seçenek olarak tahmin eder. Listede 20'den az dolu hücre varsa sınır, dolu hücre sayısının yarısıdır. Başında sıfır olan sayılar (ör. 007) seçenek sayılır."

**Kodun gerçekte yaptığı (v0.3.1)**
- **Yalnızca sayı ↔ seçenek arasında çevirir:** `Bilgiler.tsx:276`: `yeniTur: kategorik ? 'sayi' : 'secenek'`. `durum.ts:449-450` yalnızca `tur` alanını yazar.
  - "Kullanılamaz"a ya da kullanılamazdan çevirmez; `SecilenTur` "kullanilamaz"ı dışlar (`durum.ts:34`).
  - Bağlantı her satırda var: açık, kapalı ve kimlik benzeri satırlarda.
- **Açık bilgide atamayı değiştirir:**
  - Sayı → rol `Numeric`: ortalama dengelenir, boş hücre varsa eksik göstergesi eklenir.
  - Seçenek → rol `Categorical`: her seçenek bir kukla sütun olur, oranlar dengelenir (`config.rs:131-134`).
- **Eşit dağıtma kutusu:** yalnızca seçenekli ve açık satırda çizilir (`Bilgiler.tsx:280`).
  - Sayı'ya çevrilince kutu kaybolur ve `esit_dagit` false yazılır (`yapilandirma.ts:57`).
  - Durumdaki `tabaka` işareti silinmez. Seçeneğe geri çevrilince kutu önceki işaretiyle geri gelir (`durum.ts:450` yalnızca `tur`'u değiştirir).
- **"Diğer" birleştirmesi** yalnızca seçenekte uygulanır (`yapilandirma.ts:37`).
- **Ondalık ayırıcı denetimi** yalnızca sayı türünde yapılır (`durum.ts:589`, `Bilgiler.tsx:197-199`).
- **APA tablosu:** Sayı → "*M* (*SD*)" satırı ve Welch *t*. Seçenek → seçenek başına satır ve ki-kare/Fisher/permütasyon (`tablo.rs:330-345` ve devamı).
  - v0.3.1'de bu kapalı bilgiyi de etkiler, çünkü kapalı bilgi APA tablosuna girer. v0.3.0'da kapalı bilgide tür hiçbir çıktıyı etkilemiyordu.
- **Kapalı ve önerisi kullanılamaz olan sütun** (tarih, 20'den fazla farklı değer): tür kapalıyken yapılandırmaya `kullanilamaz` gider (`yapilandirma.ts:16`); bağlantıya basmak açılana kadar sonucu değiştirmez.
  - Not: bu satırda tür metni yine `` `${distinct} seçenek` `` gösterir (`Bilgiler.tsx:203`). `Bilgiler.tsx`'te "kullanılamaz" yazan bir dal bulunamadı, oysa `durum.ts:47`'deki yorum "kapalıyken kullanılamaz yazılır" diyor.

### c) "Her seçeneği gruplara birebir eşit dağıt" (`esit_dagit`)

**Yer**
- v0.3.1: `web/src/ekranlar/Bilgiler.tsx:280-293` (etiket `:290`); eylem `durum.ts:451-452`; yapılandırma `yapilandirma.ts:57`
- v0.3.0: `Bilgiler.tsx:209-222` (etiket `:219`)

**v0.3.0 metni**
- Etiket (`:219`): `Her seçeneği gruplara birebir eşit dağıt`. Ekran okuyucu adı da budur (`<label>` sarmalı).
- İpucu ya da yardım satırı: yok.

**v0.3.1 metni (bugün)**
- Etiket (`:290`): `Her seçeneği gruplara birebir eşit dağıt`. v0.3.0 ile aynı; ipucu ya da yardım satırı yok.

**Karar: Hayır.**
- "Birebir eşit" ifadesi gruplar eşit değilse yanlış: çekirdek orantılı böler.
- Kutu işaretlenmezse bilginin yine dengelendiği yazmıyor.
- Birden çok kutu işaretlenince bütün birleşimlerin ayrı ayrı paylaştırıldığı, az kişili seçeneklerin birleştirildiği ve dağıtımın hiç yapılamayabileceği yazmıyor.

**Kılavuzun açıklaması (`docs/kullanim-kilavuzu.md`)**
- 83: "④ [[Her seçeneği gruplara birebir eşit dağıt]]: yalnızca seçenekli bilgilerde çıkan bir kutu."
- 144: "Bu kutu yalnızca açık ve seçenekli bilgilerde çıkar (örnekte Cinsiyet, Öğrenim ve İl). Kutuyu işaretlerseniz o bilginin her seçeneğindeki kişiler iki gruba ayrı ayrı paylaştırılır."
- 150: "**"Birebir eşit" ne demek?** Etiket "birebir eşit" diyor, ama program her seçeneği iki gruba **grupların büyüklüğüyle orantılı** böler. İki grup eşit büyüklükteyse her seçenekten iki gruba aynı sayıda kişi düşer. Gruplar farklı büyüklükteyse (örneğin 30 ve 20 kişi) büyük gruba orantılı olarak daha çok kişi düşer. Kişiler tam bölünmüyorsa yuvarlama nedeniyle gruplar arasında en fazla bir kişilik fark olur."
- 152: "Örnekte gruplara alınan 27 erkek iki gruba 14 ve 13, 27 kadın 13 ve 14 olarak bölündü. 27 tek sayı olduğu için tam yarıya bölünemez; aradaki bir kişilik fark bundandır."
- 155: "**Kutu ne zaman işaretlenmeli?** Bir seçenekli bilgide oranların iki grupta mutlaka aynı olmasını istiyorsanız. Örneğin cinsiyetin sonucu güçlü biçimde etkileyeceğini düşünüyorsanız Cinsiyet için işaretleyin. Kutu işaretli değilse de bilgi dengelenir, ama oranlar arasında küçük farklar kalabilir."
- 158: "**Ne zaman işaretlenmemeli?** Seçenekleri çok ya da seçeneklerinde az kişi olan bilgilerde. Kutuyu birden çok bilgide işaretlerseniz program bu bilgilerin bütün birleşimlerini ayrı ayrı paylaştırır (örneğin Cinsiyet ve İl birlikte 2 × 5 = 10 küçük öbek). Öbeklerde az kişi kalırsa program az kişili olanları birleştirir ve bunu Sonuç ekranında yazar. Hiçbir öbek yeterince büyük değilse eşit dağıtım yapılamaz; bilgi yine de diğerleriyle birlikte dengelenir ve Sonuç ekranı bunu bir uyarıyla bildirir. Bu yüzden kutuyu en önemli bir ya da iki bilgi için kullanın."
- 160: "Sonuç ekranında eşit dağıtılan bilgilerin yanında {{birebir eşit dağıtıldı}} yazar. Bunların ayrıntısı için bkz. [docs/kilavuz.md](kilavuz.md#26-tabakalama-ve-orantılı-paylaştırma)."
- 460 (sözlük): "- **Birebir eşit dağıtım:** bir seçenekli bilginin her seçeneğini iki gruba grup büyüklükleriyle orantılı paylaştırmak. Yöntem kılavuzunda "tabakalama" adıyla geçer."

**Kodun gerçekte yaptığı (v0.3.1)**
- **Kutunun görünmesi ve etkisi:** kutu yalnızca seçenekli ve açık satırda görünür (`Bilgiler.tsx:280`).
  - `esit_dagit = dengelensin && tabaka && tur === "secenek"` (`yapilandirma.ts:57`). İşaretli sütunun rolü `Stratum` olur (`config.rs:128-129`).
  - Çekirdek, açık olmayan ya da seçenekli olmayan bir sütunda `esit_dagit`'i reddeder (`config.rs:171-179`).
- **Tam eşit değil, orantılı:**
  - Önce her tabakanın atanacak kişi sayısı, en büyük kalan yöntemiyle tabaka büyüklüğüne orantılı bulunur (`m_s`, `strata.rs:303`).
  - Sonra her tabakada deney grubunun payı bulunur: `n_t · m_s / (n_t + n_c)`, en büyük kalan yöntemiyle (`strata.rs:304`; yöntem `strata.rs:62-86`).
  - Gruplar 30/20 ise 10 kişilik bir tabaka 6/4 bölünür. Eşit gruplarda tek sayılı tabakada fark 1 kişidir.
- **Birden çok bilgi:** işaretli her sütunun seçenek dizini kişinin tabaka anahtarına eklenir (`encode/matrix.rs:475-483`). Tabakalar bu sütunların seçenek birleşimleridir.
- **Az kişili tabakalar:**
  - `n_s · min(n_t, n_c) < n` olan tabakalar "Az kişili seçenekler" adıyla birleştirilir; bu birleşim de küçükse en küçük tabakaya katılır (`strata.rs:176-245`).
  - Bir tabakada gruplardan birine 0 kişi düşerse o tabaka da birleşime alınır (`strata.rs:306-327`).
  - Uyarı: `TABAKA_BIRLESTIRILDI`.
- **Çökme:** tek tabaka kalırsa tabakalama kapanır ("Tüm katılımcılar") ve `TABAKALAMA_KAPALI` uyarısı verilir (`strata.rs:275-298`). Bilgi yine dengelenir.
- **Atama ölçütü:** tabaka sütunlarının kodlanmış sütunları ölçütte maskelenir (`rerand.rs:176-192`, `maske`).
  - Tabaka içindeki kesin paylaştırma bu bilginin dengesini zaten sağlar; yeniden rastgeleleme öteki bilgiler için yapılır.
  - Bütün bilgiler tabakaysa `OLCUT_YOK` uyarısı verilir: "Gruplar seçtiğiniz bilgilere göre birebir eşit dağıtıldı…".
- **Durumun korunması:** satır kapatılınca ya da tür Sayı yapılınca kutu gizlenir, ama `tabaka` işareti durumda kalır.
  - Satır yeniden açılınca ya da tür seçeneğe döndürülünce kutu işaretli geri gelir (`durum.ts:342-343`, `:450-452`).
- **APA:** etkin tabaka bilgisine "a" dipnotu eklenir (`tablo.rs:497-501`): "…grup büyüklükleriyle orantılı olarak dağıtılmıştır (yuvarlama nedeniyle en fazla bir kişilik fark olabilir)." Çökmede Not'a " Birebir eşit dağıtım yapılamadı." eklenir (`tablo.rs:471-476`).

---

## 2. Tasarım §10 maddeleri 1–10

Kaynak: `docs/superpowers/specs/2026-12-16-v031-tur-dengelensin-alfa-design.md:401-438`. Yer tutucu sabitler
`crates/core/src/apa/metinler.rs` (çekirdek, APA) ve `web/src/metinler-v031.ts` (arayüz) dosyalarında.

| # | Madde | Yer | v0.3.0 metni | v0.3.1 yer tutucusu (sabit, dosya:satır) | İngilizce karşılığı | Tasarımın şartları | Öneri |
|---|---|---|---|---|---|---|---|
| 1a | Karar sütununun başlığı | APA tablosu alt başlığı, Test ile *p* arasında; `crates/core/src/apa/tablo.rs:312-317` | yok (v0.3.1'de yeni) | `KARAR_BASLIK_TR` = "Karar" (`metinler.rs:5`); ardından kod " (*α* = ,05)" ekler (`alfa_metni`, `bicim.rs:152`) | `KARAR_BASLIK_EN` = "Decision" (`metinler.rs:7`) → "Decision (*α* = .05)" | §6.2: sayı tablonun biçimine uyar: TR virgüllüde ",05", TR noktalıda ve EN'de ".05". §10/1: başlığın İngilizcesi "Decision (*α* = .05)". | |
| 1b | Karar hücresi | APA tablosu, testli her satır; `tablo.rs:154-160` | yok (v0.3.1'de yeni) | `KARAR_ANLAMLI_TR` = "Fark anlamlı" (`metinler.rs:10`); `KARAR_ANLAMSIZ_TR` = "Fark anlamlı değil" (`metinler.rs:12`); *p* tanımsızsa "—" | `KARAR_ANLAMLI_EN` = "Significant" (`:14`); `KARAR_ANLAMSIZ_EN` = "Not significant" (`:16`) | §6.2: karşılaştırma ham *p* ile yapılır (*p* < α → anlamlı). Testi olmayan satırlar (düzey satırları, "Eksik, *n* (%)") boş kalır. | |
| 2 | Ort./SS mi, *M*/*SD* mi | APA tablosu, sayı satırının adı; `tablo.rs:340` | `", *M* (*SD*)"` (v0.3.0 `tablo.rs:233`; TR ve EN aynı) | Sabit yok: `ad.isaretli(", *M* (*SD*)")` (`tablo.rs:340`), TR ve EN ortak | aynı: ", *M* (*SD*)" | Yalnızca "Türkçe tabloda" sorusu (§10/2). | |
| 3 | ",73" yazımı | TR virgüllü tabloda *p* ve α: `bicim.rs:136-149` (`p_degeri`), `:152-160` (`alfa_metni`), `:169` (`p_degeri_alfa`) | v0.3.0 `bicim.rs:132-148`: *p* "1'in altında baştaki sıfırsız" (ör. ",735", "< ,001") | Sabit yok. Kural kodda: `format!("{ondalik}{kuyruk}")` → ",735"; α ",05" | TR noktalı ve EN: ".735", ".05" | §10/3: Türkçe virgüllü tabloda baştaki sıfırın atılması. | |
| 4 | Birleşik Not cümlesi | APA tablosu Not satırı; `tablo.rs:462-467` | v0.3.0 `tablo.rs:352-355`: " Gruplar yeniden rastgeleleme ile oluşturulduğundan *p* değerleri betimleyicidir; denge için SMD'ye bakılmalıdır." | Aynı cümle (`tablo.rs:463`) + `NOT_KARAR_TR` (`metinler.rs:32`) = "Karar sütunu *p* değerini *α* ile karşılaştırır; dengelenen değişkenlerde *p* değerleri tasarım gereği yüksektir, dengelemede kullanılmayan değişkenlerde ise gruplar arasında gerçek bir fark olmasa da testlerin yaklaşık *α* oranında anlamlı çıkması beklenir." | " Because groups were formed by rerandomization, *p* values are descriptive; balance should be judged by SMD." (`tablo.rs:464`) + `NOT_KARAR_EN` (`metinler.rs:34`) = "The Decision column compares *p* with *α*; for balanced variables, *p* values are high by design, whereas for variables not used for balancing, about *α* of the tests are expected to be significant even when there is no true difference between the groups." | §7.5: bugünkü cümle, Karar açıklaması ve CONSORT cümlesi tek cümlede birleşir; okur aynı uyarıyı üç kez okumamalı. İçerik: (i) *p* betimleyicidir, denge SMD ile değerlendirilir, CONSORT başlangıç farklarına anlamlılık testi önermez; (ii) dengelenen bilgilerde *p* yüksektir; (iii) dengelemede kullanılmayan bilgilerde gerçek fark olmasa da yaklaşık α oranında "anlamlı" sonuç beklenir. §10/4 (proje sahibi, 18 Aralık 2026): "tasarım gereği yüksektir" fazla kesin; "yükselme eğilimindedir" gibi bir ifade kullanılır. §7.5 de bu yumuşatmayla okunur. | |
| 5 | Eksik veri Not cümlesi | APA Not'u, tabloda eksik varsa; `tablo.rs:468-470` | yok (v0.3.1'de yeni) | `NOT_EKSIK_TR` = "Özetler, ilgili bilgisi olan katılımcılarla hesaplanmıştır." (`metinler.rs:19`) | `NOT_EKSIK_EN` = "Summaries were computed from participants with available data." (`metinler.rs:21`) | §7.3: tabloda herhangi bir bilgide eksik varsa tek bir genel cümle; özetlerin verisi olan kişilerle hesaplandığını söyler. | |
| 6 | Kapalı bilgilerin gösterimi ve dipnotu | APA tablosu, kapalı bilginin adında üst simge; dipnot `tablo.rs:503`; işaretleme `tablo.rs:330-333` ve öteki satır türleri | yok (v0.3.1'de yeni) | `DIPNOT_KAPALI_TR` = "Bu değişkenler dengelemede kullanılmamıştır." (`metinler.rs:24`) | `DIPNOT_KAPALI_EN` = "These variables were not used for balancing." (`metinler.rs:26`) | §10/6: her satırda dipnot mu, yoksa "Dengelemede kullanılmayan değişkenler" ara başlıklı ayrı blok mu? Şimdilik dipnotlu hâl. §7.4: harfler ilk geçiş sırasıyla. Kılavuz "a"yı eşit dağıtımla tanımlamaz. | |
| 7a | Anahtarın görünür açıklaması (§4.1) | bkz. 1(a) | bkz. 1(a) | Sabit yok; ekranda yalnızca başlık ve alt satır (`Bilgiler.tsx:583`, `:585`) | yok (arayüz yalnızca Türkçe; İngilizce v0.4.0) | §10/7: kapalı bilgilerin APA tablosuna "dengelemede kullanılmadı" işaretiyle girdiği bu sürümle doğru olur; metin buna göre kesinleşir. `v031-istekler.md:48` iki aday verir: (i) başlık altına tek satır "Açık bilgiler iki grup arasında dengelenir; kapalı bilgiler atamada kullanılmaz."; (ii) anahtarın yanında kısa etiket ("dengelenir" / "kullanılmaz"). | |
| 7b | "türü değiştir" açıklaması (§4.2) | bkz. 1(b) | bkz. 1(b) | Sabit yok | yok | `v031-istekler.md:60` adayı: "Sayı: ortalaması dengelenir (yaş, puan). Seçenek: her seçeneğin oranı dengelenir (cinsiyet, il, okul kodu)." İsteğe bağlı ipucu: "Bu bir puan ya da miktarsa türünü Sayı yapın." | |
| 7c | Eşit dağıtma kutusu açıklaması (§4.3) | bkz. 1(c) | bkz. 1(c) | Sabit yok | yok | `v031-istekler.md:67` adayı: kutunun altına "Bu bilginin her seçeneği iki gruba, grup büyüklükleriyle orantılı paylaştırılır (en fazla bir kişilik fark)." Etiket adayı: "Her seçeneği gruplara orantılı paylaştır". APA dipnotuyla (`tablo.rs:500`) uyumlu olmalı. `:68` ek: ikinci bilgide işaretlenince "Birden çok bilgi işaretlenince bütün birleşimler ayrı ayrı paylaştırılır; az kişili olanlar birleştirilir." | |
| 7d-1 | Okunabilirlik (§4.4): eksik göstergesi cümlesi | Sonuç kartı, küçük fark açıklaması; `web/src/model/sonuc.ts:169` | v0.3.0 `sonuc.ts:171`: `` `Bu bilgisi boş olan kişiler ${grup} grubunda biraz daha fazla (${yuzde(a)} / ${yuzde(b)}).` `` | Aynı metin, `sonuc.ts:169`, sabit yok | yok | `v031-istekler.md:74` adayı: "“Yaş” bilgisi boş olan kişiler Kontrol grubunda biraz daha fazla (%7 / %4)." (bilginin adı; ek uyumu zor olduğu için tırnaklı biçim) | |
| 7d-2 | Okunabilirlik (§4.4): "Tümü açık" yazısı | Bilgiler, kimlik satırının sağı; `Bilgiler.tsx:536-540` | v0.3.0 `Bilgiler.tsx:444-448`: 'Tümü açık' / 'Tümü kapalı' / `` `${acikSayisi} / ${adaylar.length} açık` `` | Aynı, `Bilgiler.tsx:536-540`, sabit yok. Not: v0.3.1'de boş sütunlar da sayıya girmez (`:532-533`, `kilitNedeni`). | yok | `v031-istekler.md:75` adayı: kısmi biçim "4 bilgiden 3'ü açık" ya da üç durumda tek kalıp ("Açık: 3 / 4"; hepsi açıkken "Açık: 4 / 4"). Kılavuz 84 bugünkü biçimi anlatıyor: "{{4 / 6 açık}}". | |
| 8 | "Her seçeneği gruplara birebir eşit dağıt" için yeni ifade | Etiket `Bilgiler.tsx:290`; öteki yerler aşağıda, bölüm 3 | v0.3.0 `Bilgiler.tsx:219`: "Her seçeneği gruplara birebir eşit dağıt" | Aynı, sabit yok | yok (APA dipnotunun EN'si var: bölüm 3) | §10/8: çekirdek her tabakayı grup büyüklükleriyle orantılı böler. Aday ifadeler: "Bu bilgiye göre gruplara aynı oranda dağıt" ya da "Her seçeneği gruplara orantılı paylaştır". `TABAKALAMA_KAPALI` gibi iletilerdeki "birebir eşit" ifadeleri de birlikte gözden geçirilir. `docs/v040-istekler.md`'ye taşındığını gösteren not düşülür (bugün var: `v040-istekler.md:30`). | |
| 9a | Çok seçenekli sütun açılınca çıkan bilgi satırı | Bilgiler, açık ve önerisi kullanılamaz olan sütunun altı; `Bilgiler.tsx:240-244`; koşul `durum.ts:389-395` | yok (v0.3.1'de yeni; v0.3.0'da bu sütunlar açılamıyordu) | `COK_SECENEK_BILGISI` (`metinler-v031.ts:33-34`): `` `“${sutun}” ${n.toLocaleString('tr-TR')} farklı seçenek içeriyor. Bu kadar çok seçenek, öteki bilgilerin dengesini zayıflatabilir; az kişili seçenekleri birleştirmeyi düşünün.` `` | yok | §7.1: satır seçenek sayısını (birleştirmelerden sonra kalan) ve dengeye etkisini söyler; yalnızca açıkken görünür. Açıkken aynı sütunun `COK_DUZEYLI` uyarısı yinelenmez (`Bilgiler.tsx:217`). | |
| 9b | `COK_DUZEYLI` uyarısı (birlikte gözden geçirilecek) | Bilgiler satır uyarısı ve uyarı listesi; `web/src/hatalar.ts:314-315` | v0.3.0 `hatalar.ts:304-305`: `` `${tirnak(u.sutun)} sütununda ${sayi(u.duzey_sayisi)} farklı seçenek var. Az kişili seçenekleri birleştirmeyi ya da bu sütunu kullanmamayı düşünün.` `` | Aynı metin, `hatalar.ts:314-315` | yok | §7.1: bugünkü metin dengeye etkiden söz etmiyor. Yalnızca 20'den fazla farklı değerli, en az bir metin hücreli ve d < n sütunlarda üretiliyor. | |
| 10 | Kimlik benzeri sütunun neden satırı | Bilgiler, kapalı satırın altı ("APA tablosunda göster" kapalıyken); `Bilgiler.tsx:222-226`; koşul `durum.ts:374-378` | yok (v0.3.1'de yeni) | `KIMLIK_BENZERI_NEDENI` = "Kimlik numarasına benzediği için tabloya alınmadı." (`metinler-v031.ts:24`) | yok | §10/10 ve §13: aynı metin sütunun neden kapalı başladığını da söyler. Not (proje sahibi, 19 Aralık 2026): kural, her değeri her kişide farklı olan seçenek sütunlarını da yakalar. Kesin metin hem "100 satırda 2 dolu hücre" hem "4 kişi, 4 sınıf" durumuna uymalı. Örnek yön: "Bu sütundaki her değer yalnızca bir kişide geçiyor; tabloda gösterilirse kişiler tanınabilir." | |

**§10'a bağlı başka yer tutucular** (`metinler-v031.ts`; §10'da numarası yok, ama dosya "pilot sonrası
kesinleşecek" diyor):
- `ALFA_ETIKETI` = 'Anlamlılık düzeyi (α)' (`:7`; çizim `web/src/ui/ApaTablosu.tsx:103`)
- `ALFA_INDIRME_NOTU` = `` `APA sayfaları α = ${alfaMetni(alfa)} ile yazılır.` `` (`:13`)
- `YENI_DOSYA_SORUSU_ALFA` = `` `α = ${alfaMetni(alfa)} ile yazılan Excel'i indirmediniz. Yine de yeni dosyaya geçilsin mi?` `` (`:16-17`)
- `APA_GOSTER_ETIKETI` = 'APA tablosunda göster' (`:27`)

---

## 3. "birebir eşit" geçen öteki yerler (v0.3.1)

Etiketin kendisi (`Bilgiler.tsx:290`) bölüm 1'de. Başka yerler:

### Arayüz ve çekirdek kaynağı

| Yer | Dosya:satır | Metin (harfi harfine) | v0.3.0'da | Öneri |
|---|---|---|---|---|
| Sonuç kartı, tabaka bilgisinin adının yanı | `web/src/ekranlar/Sonuc.tsx:66` | ` · birebir eşit dağıtıldı` | aynı (`Sonuc.tsx:63`) | |
| Sonuç kartı, çökmüş tabaka rozeti | `web/src/ekranlar/Sonuc.tsx:70` | `· birebir eşit dağıtılamadı` | aynı (`:67`) | |
| `TABAKALAMA_KAPALI` metni (uyarı listesi ve Sonuç'ta çöken tabaka satırının altı, `Sonuc.tsx:75`) | `web/src/hatalar.ts:172-180` | Baş, bilgi adı yoksa: 'Birebir eşit dağıtım yapılamadı'. Varsa: `` `${veListesi(bilgiler)} ${coklu ? 'bilgilerine' : 'bilgisine'} göre birebir eşit dağıtım yapılamadı` ``. Gövde: `` `${bas}: bazı seçenekler çok az kişide olduğu için gruplar ${coklu ? 'bu bilgilere' : 'bu bilgiye'} göre bölünemedi. ${bunlar} yine de diğerleriyle birlikte dengelendi. Birebir eşitlik gerekiyorsa az kişili seçenekleri birleştirmeyi ya da birebir eşit dağıtımı daha az bilgiyle yapmayı deneyin.` `` | aynı (`hatalar.ts:172-180`) | |
| `TABAKA_BIRLESTIRILDI`, çökmede (`BIRLESTIRME_COKTU`) | `web/src/hatalar.ts:258` | 'Seçeneklerde gruplara bölünecek kadar kişi olmadığı için bu bilgi birebir eşit dağıtılamadı.' | aynı (`:248`) | |
| `OLCUT_YOK`, tabaka etkin | `web/src/hatalar.ts:346` | 'Dengelenecek ek bir bilgi kalmadı. Gruplar seçtiğiniz bilgilere göre birebir eşit dağıtıldı; geri kalanı rastgele belirlendi.' | aynı (`:336`) | |
| `OLCUT_YOK`, ortak ikinci cümle | `web/src/hatalar.ts:348` | `` `${ilk} Seçtiğiniz bilgiler ya herkeste aynı ya da birebir eşit dağıtılan bilgilerle zaten belirleniyor. Başka bilgilerin de dengelenmesini istiyorsanız Bilgiler adımından ekleyin.` `` | aynı (`:338`) | |
| Sonuç hükmü alt satırı (ölçüt yok, tabaka etkin) | `web/src/model/sonuc.ts:214` | "Seçilen bilgiler birebir eşit dağıtıldı; ek denge araması yapılmadı." | aynı (`:216`) | |
| Küçük fark önerisi (etiketi anıyor) | `web/src/model/sonuc.ts:17` | "Bu küçük fark çoğu çalışma için sorun değildir. Bu bilgi sizin için çok önemliyse, sonraki çalışmada “Her seçeneği gruplara birebir eşit dağıt” seçeneğini kullanın." | aynı (`:17`) | |
| Denge grafiği, tabaka grubu başlığı | `web/src/ui/LoveGrafigi.tsx:245` | Birebir eşit dağıtılan bilgiler | aynı (`:245`) | |
| APA Not'u, tabakalama çöktüyse | `crates/core/src/apa/tablo.rs:473` (EN `:474`) | " Birebir eşit dağıtım yapılamadı." / EN " Exact equal allocation was not possible." | aynı (`tablo.rs:358-359`) | |

**İlgili, "birebir" geçmeyen ama "eşit dağıt" diyen metinler**
- `web/src/hatalar.ts:280`: `` `${neden} ${tirnak(ortak)} ile birlikte eşit dağıtıldı.` ``
- `web/src/hatalar.ts:283`: `` `${neden} bu seçenek ${ad} adıyla ayrı olarak eşit dağıtıldı.` ``
- `web/src/hatalar.ts:284`: `` `${neden} bu seçenekler ${ad} adıyla birlikte eşit dağıtıldı.` ``

Burada `neden` = `` `${veListesi(kucukler)} ${tek ? 'seçeneğinde' : 'seçeneklerinde'} az kişi olduğu için` `` (`:279`).

**Zaten doğru olan karşılaştırma metni:** APA tabaka dipnotu (`tablo.rs:500`): "Bu değişkenler tabakalama için
kullanılmıştır; her tabakada katılımcılar gruplara, grup büyüklükleriyle orantılı olarak dağıtılmıştır
(yuvarlama nedeniyle en fazla bir kişilik fark olabilir)."

EN (`:501`): "These variables were used for stratification; within each stratum, participants were allocated in
proportion to group sizes (allowing a difference of at most one participant due to rounding)."

### Belgeler (metin değişince birlikte güncellenecek)

- `docs/kullanim-kilavuzu.md`: 83, 142 (bölüm başlığı), 146 (görsel alt yazısı), 150, 160, 234, 293, 305, 442, 460
- `docs/kilavuz.md:370`: 'tabakalama "Her seçeneği gruplara birebir eşit dağıt"'
- `docs/kullanim-kilavuzu/gorseller/metinler.json:15`, `:19`: ekran görüntüsü metinleri
- `docs/kullanim-kilavuzu/gondermeler.md:12`, `:20`

### Testler (metni harfi harfine sabitleyenler)

- `web/e2e`:
  - `apa.spec.ts:21`
  - `bayt-esitligi.spec.ts:117`, `:125`
  - `bilgiler.spec.ts:104`, `:129`, `:139`
  - `kontrast.spec.ts:184`, `:244`, `:256`
  - `lisanslar.spec.ts:110`
  - `sonuc.spec.ts:33`, `:84`, `:462`
  - `uyarilar.spec.ts:73`, `:76`, `:109`, `:139-140`
- `web/kilavuz/gorseller.gorsel.ts:620`
- `web/src`:
  - `hatalar.test.ts:214`, `:216`, `:231`, `:235`, `:246`, `:249`, `:254`, `:315`
  - `model/sonuc.test.ts:29`, `:239`
  - `model/kopyala.test.ts:56`, `:119`. Bu ikisi eski dipnot metnini taşıyan bir test örneği: "ᵃ Bu değişkenin her seçeneği gruplara birebir eşit dağıtılmıştır."
- `crates/core/tests/apa.rs:350`, `:358`
- Altın dosya: `testdata/altin/1c-cokme.json:160` (Not satırında " Birebir eşit dağıtım yapılamadı.")
