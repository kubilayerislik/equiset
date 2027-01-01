# v0.3.1 §10 metin tablosu (Görev 22; onay bekliyor)

Kayıt: 20 Aralık 2026. Durum: **KARAR VERİLDİ (proje sahibi, 20 Aralık 2026).** Bağlayıcı olan, aşağıdaki
"Kararlar" bölümüdür; bölüm 1–4'teki öneriler yalnızca gerekçe olarak kalır. Katılımcıların bildireceği yeni
maddeler bu tabloya eklenir.

## Kararlar (kesin metinler)

- **a) Anahtar.**
  - Başlığın altındaki satır: "Açık bilgiler iki grupta benzer olacak şekilde dağıtılır. Kapalı bilgiler gruplar
    oluşturulurken kullanılmaz; “APA tablosunda göster” işaretliyse tabloda yine yer alır."
  - Anahtarın yanında görünür durum yazısı: "dengelenir" / "dengelenmez". 900 pikselin altında bu yazı gizlenir;
    yalnızca alt satır kalır.
- **b) "türü değiştir"**, başlığın altındaki ikinci satır: "“türü değiştir”, bilginin sayı mı seçenek mi
  sayılacağını belirler: Sayıda iki grubun ortalaması, seçenekte her seçeneğin oranı karşılaştırılır. Puan ve yaş
  gibi miktarlar sayı; okul ya da il kodu gibi adlar seçenek olmalıdır."
- **c) Eşit dağıtma kutusu.**
  - Etiket: "Her seçeneği gruplara orantılı dağıt".
  - Yardım satırı: "İşaretlenirse bu bilginin her seçeneğindeki kişiler iki gruba, grup büyüklükleriyle orantılı
    dağıtılır (gruplar eşitse eşit sayıda; tam bölünmüyorsa bir kişi fark olabilir). İşaretlenmezse bilgi yine
    dengelenir, ama oranlar arasında küçük farklar kalabilir."
  - Bölüm 3'teki yerler "orantılı dağıtıldı / orantılı dağıtılamadı / orantılı dağıtım" olarak değişir.
    Bölüm 3'teki "paylaştır-" önerilerinin yerine bu sözcükler kullanılır.
  - İngilizce APA Not'u: " Stratified allocation was not possible."
- **2.** Türkçe tabloda ", Ort. (SS)"; İngilizce tabloda ", *M* (*SD*)".
- **3.** ",735" yazımı kalır.
- **4. Not cümlesi.** CONSORT ibaresi çıkar.
  - TR: "Gruplar yeniden rastgeleleme ile oluşturulduğu için *p* değerleri betimleyicidir; dengeyi SMD gösterir.
    Dengelenen değişkenlerde *p* değerleri yükselme eğilimindedir; dengelemede kullanılmayan değişkenlerde ise
    gerçek bir fark olmasa da testlerin yaklaşık *α* oranında anlamlı çıkması beklenir."
  - EN: "Because groups were formed by rerandomization, *p* values are descriptive; balance is shown by the SMD.
    For balanced variables, *p* values tend to be high; for variables not used for balancing, about *α* of the tests
    are expected to be significant even when there is no true difference."
- **1, 5, 6, 7d-1, 7d-2, 9a, 9b, 10 ve öteki yer tutucular:** bölüm 2'deki önerildiği gibi.
- **`TABAKALAMA_KAPALI` son cümlesi** (proje sahibi, 20 Aralık 2026): "Orantılı dağıtım gerekiyorsa az kişili
  seçenekleri birleştirmeyi ya da “orantılı dağıt” kutusunu daha az bilgide işaretlemeyi deneyin."
- **Kilitli satırlarda** "dengelenmez" yazısı kalır (proje sahibi, 20 Aralık 2026).
- **Denge grafiği özetinin gri satırı** (proje sahibi, 20 Aralık 2026). Orantılı dağıtılan bilgilerde ▲ varsa
  eklenir; özet listesi doluyken de boşken de aynı metin kullanılır: "Orantılı dağıtılan bilgilerde, kişiler tam
  bölünemediği için kaçınılmaz küçük farklar kaldı; ayrıntılı grafikte görebilirsiniz."
- **Bölüm 4.**
  - 1. gözlem düzeltilir: kapalı ve kullanılamaz sütunda tür yazısı "kullanılamaz" olur.
  - 2. gözlem bilinçli davranış olarak kalır.
- **Kilitli satırın açıklaması (Görev 33; proje sahibi, 20 Aralık 2026).** `SABIT_SUTUN_ACIKLAMASI` kısaltılır:
  - eski: "Herkeste aynı değer var; dengelemeye katılamaz."
  - yeni: "Herkeste aynı değer."

  Bu karar, ilk kısaltma kararının ("Herkeste aynı; dengelemeye katılamaz.") yerini alır.

  Gerekçe: Dar satırda eski metin 3–4 satıra kırılıyordu.
- **Kesinleşen üç metin** (proje sahibi, 22 Aralık 2026). Bugünkü hâlleriyle kesin olarak onaylandı; kaynak
  `web/src/metinler-v031.ts`.
  - **`GRAFIK_OKUNAN`** (Görev 27; birlikte kullanılan `GRAFIK_OKUNAN_AYNI` ve `GRAFIK_DEGER_YOK` dahil). Grafik
    satırının ekran okuyucu metni; örnekler:
    - "İl, İstanbul: küçük fark; fark 0,170; Kontrol grubunda daha fazla (Deney %22,2, Kontrol %29,6)."
    - "Yaş: fark hesaplanamadı (Deney 44,08, Kontrol değer yok)."
  - **`TEK_DEGER_BOS_ILETISI`** (Görev 31a): "“{sütun}” sütununda tek bir değer (“{değer}”) ve boş hücreler var.
    Boş hücreler eksik sayılır. Boşlar “Hayır” anlamına geliyorsa dosyada “Hayır” diye açıkça yazın."
  - **`EKSIK_DOKUMU` ve ekleri** (Görev 32):
    - `EKSIK_DOKUMU`: "Eksik bilgi yüzünden {N} kişi (listenin {yüzde}) gruplara alınmadı: {liste}."
    - `EKSIK_DOKUMU_KALAN`: "ve {N} bilgi daha".
    - `EKSIK_DOKUMU_CAKISMA`: "Bir kişi birden fazla bilgide eksik olabilir."
    - `EKSIK_DOKUMU_RASTGELE`: "Öteki {N} kişi, grup sayıları listeden az olduğu için rastgele seçimle dışarıda
      kaldı."
  - İki metin için çeviri sırasında gözden geçirilecek notlar `docs/v040-istekler.md`'de.
- **Kullanım kılavuzu, 5. bölüm, kontrol listesi** (Görev 31 A, seçenek A; proje sahibi, 20 Aralık 2026). Madde adları
  aynı kalır. Bu değişiklik, 5. bölümün kısa bir son sayfayla bitmemesi için yapıldı (`kilavuz-a` `8961da3`).
  1. **Açık bilgiler.**
     - eski: "yalnızca sonucu etkileyebileceğini düşündüğünüz bilgiler açık olsun. Gereğinden çok bilgi açmak dengeyi
       zorlaştırır (bkz. 4.1)."
     - yeni: "yalnızca sonucu etkileyebilecek bilgiler açık olsun; gereğinden çok bilgi dengeyi zorlaştırır (bkz. 4.1)."
  2. **Türler.**
     - eski: "puan, yaş, gelir gibi miktarlar Sayı, okul kodu gibi adlar seçenek olmalı. Yanlışsa [[türü değiştir]] ile
       düzeltin (bkz. 4.2)."
     - yeni: "miktarlar Sayı, adlar seçenek olmalı; yanlışsa [[türü değiştir]] ile düzeltin (bkz. 4.2)."
  3. **Orantılı dağıtma kutuları.**
     - eski: "[[Her seçeneği gruplara orantılı dağıt]] kutusunu yalnızca en önemli bir ya da iki bilgide işaretleyin
       (bkz. 4.3)."
     - yeni: "kutuyu yalnızca en önemli bir ya da iki bilgide işaretleyin (bkz. 4.3)."
  4. **Grup büyüklükleri.**
     - eski: "her grupta en az 2 kişi olmalı; iki grubun toplamı gruplara ayrılabilecek kişi sayısını geçemez. Kişi sayısı
       tekse [[Eşit böl]] bir kişiyi hiçbir gruba almaz (bkz. 5. bölüm)."
     - yeni: "her grupta en az 2 kişi; toplam, gruplara ayrılabilecek kişi sayısını geçemez. Kişi sayısı tekse [[Eşit
       böl]] bir kişiyi hiçbir gruba almaz (bkz. 5. bölüm)."
     - "En az 2 kişi" programın gerçek kuralıdır. Arayüzde `web/src/model/durum.ts:683`'te, çekirdekte
       `crates/core/src/encode/matrix.rs:352`'de (`GrupCokKucuk`) ve `crates/core/src/strata.rs:98`'de uygulanır.
  5. **Denge hassasiyeti.**
     - eski: "bir bilgide daha sıkı denge istiyorsanız bunu şimdi kararlaştırın. Değer küçüldükçe gruplar birbirine
       daha çok benzer, ama grupları oluşturmak daha uzun sürebilir (bkz. 5.1 ve 6.3)."
     - yeni: "daha sıkı denge istiyorsanız şimdi kararlaştırın; değer küçüldükçe gruplar daha çok benzer, ama süre
       uzayabilir (bkz. 5.1 ve 6.3)." Ara metin de 901 ve 1280 pikselde yalnızca CSS ile tek
  satıra sığmadı; ölçüm planda, Görev 33'te. "Dengelemeye katılamaz" bilgisini yanındaki "dengelenmez" durum
  yazısı veriyor. Kılavuzdaki 4.4 alıntısı (`docs/kullanim-kilavuzu.md:190`)
  A düzeltmelerinde yeni metne uyarlanır.

- **Kaynaklar:**
  - spec §10 (`2026-12-16-v031-tur-dengelensin-alfa-design.md`);
  - kullanım kılavuzu 4.1–4.3;
  - `docs/v031-istekler.md` §4;
  - kaynak koddaki metinler: v0.3.0 etiketi ve bugünkü `v031`.
- **Kanıt dosyası:** Her metnin dosya ve satır yeri, kodun gerçekte ne yaptığı ve "birebir eşit" geçen bütün
  yerler `2026-12-20-v031-metin-tablosu-olgular.md`'de.
- **Ad notu:** Pilot kaydındaki adlar ekrandakinden biraz farklı. Ekrandaki adlar şunlar:
  - "türü değiştir" bağlantısı;
  - "Her seçeneği gruplara birebir eşit dağıt" kutusu.
- **v0.5.0 analiz modu, analiz örneğinde denge (K3a/K3b; proje sahibi, 21 Aralık 2026; yer tutucu).** Özet satırı:
  "Az kişili seçenekleri korumak için N satır gösterilmiyor."
  - Eski yer tutucu: "Az kişili N seçenek gösterilmiyor."
  - Gerekçe: Sayım artık gizlenen eksik veri göstergesi satırlarını da kapsıyor. Yalnızca küçük bir seçeneği korumak
    için gizlenen büyük seçenekleri de kapsıyor.
  - Kod: `metinler::AZ_KISILI_SECENEK_ONCE` / `_SONRA`. Uygulama Görev 11'de, Excel metniyle birlikte yapılır.

## 1. Pilotta anlaşılmayan üç yer

| | Yer | v0.3.0 metni | v0.3.1 metni (bugün) | Ekran soruyu yanıtlıyor mu? | Önerilen kesin metin | Öneriyle yanıtlıyor mu? |
|---|---|---|---|---|---|---|
| a | 2. adım (Bilgiler), her satırın sağındaki anahtar; başlığın altındaki cümle | Anahtarın görünür etiketi yok (ekran okuyucuya "Yaş dengelensin"). Alt satır: "Açık olan bilgiler iki grupta benzer olacak şekilde dağıtılır." | Aynı. Kapalı satırda ayrıca "APA tablosunda göster" kutusu çıkıyor. | **Hayır.** "Bu açık/kapalı olursa ne olur?" sorusunun yalnızca "açık" yarısı yanıtlanıyor. Kapalının ne yaptığı hiç yazmıyor. v0.3.1'de kapalı bilgi APA tablosunda yine görünebildiği için bu daha da önemli. | **Alt satır:** "Açık bilgiler iki grupta benzer olacak şekilde dağıtılır. Kapalı bilgiler gruplar oluşturulurken kullanılmaz; “APA tablosunda göster” işaretliyse tabloda yine yer alır." **Anahtarın yanında görünür durum yazısı:** "dengelenir" / "dengelenmez". | **Evet.** Alt satır iki durumu da anlatıyor; anahtarın yanındaki sözcük o satırın durumunu söylüyor. |
| b | 2. adım, satırda türün yanındaki bağlantı | Görünür: "Sayı · türü değiştir" ya da "9 seçenek · türü değiştir". Yardım satırı yok. | Aynı (ekran okuyucu adı: "türü değiştir: Yaş"). | **Hayır.** "Bu düğme neyi değiştirir?" sorusuna yanıt yok. Ekranda yalnızca eylemin adı var. Sayı ile seçenek arasındaki fark (ortalama mı, oranlar mı karşılaştırılır) ve ne zaman değiştirileceği yazmıyor. | **Başlığın altına, alt satırdan sonra ikinci yardım satırı:** "“türü değiştir” bilginin sayı mı seçenek mi sayılacağını değiştirir: sayıda iki grubun ortalaması, seçenekte her seçeneğin oranı karşılaştırılır. Puan ve yaş gibi miktarlar Sayı, okul ya da il kodu gibi adlar seçenek olmalıdır." Bağlantının metni aynı kalır. | **Evet.** Düğmenin neyi değiştirdiğini ve hangi türün ne zaman doğru olduğunu söylüyor. |
| c | 2. adım, açık ve seçenekli satırdaki onay kutusu | "Her seçeneği gruplara birebir eşit dağıt". Yardım satırı yok. | Aynı. | **Hayır.** "Bu kutu işaretlenirse ne olur?" sorusu yanıtlanmıyor. Ayrıca etiket yanlış: program tam eşit değil, grup büyüklükleriyle orantılı böler (gruplar 30/20 ise 10 kişilik seçenek 6/4 bölünür). İşaretlenmezse bilginin yine dengelendiği de yazmıyor. | **Etiket:** "Her seçeneği gruplara orantılı paylaştır". **Kutunun altında yardım satırı:** "İşaretlenirse bu bilginin her seçeneğindeki kişiler iki gruba, grup büyüklükleriyle orantılı bölünür (en çok bir kişi fark). İşaretlenmezse bilgi yine dengelenir, ama oranlar arasında küçük farklar kalabilir." | **Evet.** Kutunun işaretli ve işaretsiz hâlinin ikisi de anlatılıyor. |

Ek notlar:
- **a için iki yerleşim arasında seçim:** Alt satır mı, anahtarın yanındaki sözcük mü, ikisi birden mi? Önerim ikisi
  birden. Alt satır kuralı bir kez anlatır; sözcük her satırda durumu gösterir. Dar ekranda sözcük satırı
  uzatır; 900 pikselin altında yalnızca alt satır kalabilir.
- **c'nin yan etkisi:** "birebir eşit" ifadesi 10 yerde daha geçiyor (Sonuç kartı, uyarılar, grafik başlığı,
  APA Not'u). Etiket değişirse bunlar da aynı sözcükle değişmeli (bölüm 3).
- **c'de birden çok kutu işaretlenince** birleşimlerin ayrı ayrı paylaştırıldığını söyleyen ek satır
  önermiyorum. Yardım satırı iki cümleyi aşar. Kılavuz bu durumu anlatıyor; Sonuç ekranı da birleştirmeyi ve
  paylaştırmanın yapılamadığını uyarıyla bildiriyor.

## 2. spec §10 maddeleri

| # | Madde | Yer | v0.3.0 metni | v0.3.1 metni (bugün, yer tutucu) | Önerilen kesin metin | Gerekçe |
|---|---|---|---|---|---|---|
| 1 | Karar sütunu | APA tablosu | yok (yeni) | Başlık: "Karar (*α* = ,05)". Hücreler: "Fark anlamlı" / "Fark anlamlı değil". EN: "Decision (*α* = .05)", "Significant" / "Not significant". | **Aynen kalsın.** | Kısa ve tabloya sığıyor. Neden temkinli okunması gerektiğini Not cümlesi (madde 4) söylüyor. |
| 2 | Ort./SS mi, *M*/*SD* mi | APA tablosu, sayı satırının adı | ", *M* (*SD*)" (TR ve EN) | Aynı | **Türkçe tabloda ", Ort. (SS)"; İngilizce tabloda ", *M* (*SD*)" kalır.** | Türkçe dergilerde ve tezlerde "Ort." ve "SS" yaygın. Türkçe tablo zaten virgüllü ve Türkçe başlıklı; *M*/*SD* bu tabloda tek İngilizce kısaltma kalıyor. Karar sizin; iki yazım da APA'ya aykırı değil. |
| 3 | ",73" yazımı | Türkçe virgüllü tabloda *p* ve α | ",735", "< ,001" | Aynı | **Aynen kalsın (",735").** | APA, 1'i aşamayan değerlerde baştaki sıfırı atar. Türkçe uyarlamalar bu kuralı virgülle uygular. "0,735" yazımı Türkçe okura daha tanıdık gelebilir, ama bu tablonun İngilizce tabloyla tutarlılığını bozar. |
| 4 | Birleşik Not cümlesi | APA Not'u | "Gruplar yeniden rastgeleleme ile oluşturulduğundan *p* değerleri betimleyicidir; denge için SMD'ye bakılmalıdır." | O cümle + "Karar sütunu *p* değerini *α* ile karşılaştırır; dengelenen değişkenlerde *p* değerleri tasarım gereği yüksektir, dengelemede kullanılmayan değişkenlerde ise gruplar arasında gerçek bir fark olmasa da testlerin yaklaşık *α* oranında anlamlı çıkması beklenir." | **TR:** "Gruplar yeniden rastgeleleme ile oluşturulduğu için *p* değerleri betimleyicidir ve dengeyi SMD gösterir; CONSORT, başlangıç farkları için anlamlılık testi önermez. Dengelenen değişkenlerde *p* değerleri yükselme eğilimindedir; dengelemede kullanılmayan değişkenlerde ise gerçek bir fark olmasa da testlerin yaklaşık *α* oranında anlamlı çıkması beklenir." **EN:** "Because groups were formed by rerandomization, *p* values are descriptive and balance is shown by the SMD; CONSORT does not recommend significance tests for baseline differences. For balanced variables, *p* values tend to be high; for variables not used for balancing, about *α* of the tests are expected to be significant even when there is no true difference." | §7.5'teki üç içerik iki cümlede veriliyor; okur aynı uyarıyı üç kez okumuyor. "Tasarım gereği yüksektir" yerine "yükselme eğilimindedir" kullanıldı (sizin kararınız, 18 Aralık). |
| 5 | Eksik veri Not cümlesi | APA Not'u, eksik varsa | yok (yeni) | "Özetler, ilgili bilgisi olan katılımcılarla hesaplanmıştır." / EN "Summaries were computed from participants with available data." | **Aynen kalsın.** | Kısa ve doğru. |
| 6 | Kapalı bilgilerin gösterimi | APA tablosu | yok (yeni) | Satır başına dipnot harfi; dipnot: "Bu değişkenler dengelemede kullanılmamıştır." / EN "These variables were not used for balancing." | **Dipnotlu hâl ve metni kalsın.** | Ayrı blok, değişkenlerin dosyadaki sırasını bozar ve tabloyu ikiye böler. Harfler ilk geçiş sırasıyla verilir, kılavuzda anlatıldı. |
| 7a–c | Ekran içi açıklamalar | 2. adım | — | — | **Bölüm 1, a–c.** | |
| 7d-1 | Eksik göstergesi cümlesi | Sonuç kartı | "Bu bilgisi boş olan kişiler Kontrol grubunda biraz daha fazla (%7 / %4)." | Aynı | **"“Yaş” bilgisi boş olan kişiler Kontrol grubunda biraz daha fazla (%7 / %4)."** | "Bu bilgisi" hangi bilgi olduğunu söylemiyor. Tırnaklı ad, ek uyumu sorununu önlüyor. |
| 7d-2 | "Tümü açık" yazısı | 2. adım, üst satır | "Tümü açık" / "Tümü kapalı" / "3 / 4 açık" | Aynı | **"Açık: 3 / 4"**; hepsi açıkken "Açık: 4 / 4", hepsi kapalıyken "Açık: 0 / 4". | Tek kalıp, üç durumda aynı yerde aynı biçimle okunuyor. |
| 8 | "birebir eşit" için yeni ifade | Etiket ve 10 yer daha | "Her seçeneği gruplara birebir eşit dağıt" | Aynı | **Bölüm 1 c ve bölüm 3.** | |
| 9a | Çok seçenekli sütun açılınca çıkan satır | 2. adım | yok (yeni) | "“Okul” 37 farklı seçenek içeriyor. Bu kadar çok seçenek, öteki bilgilerin dengesini zayıflatabilir; az kişili seçenekleri birleştirmeyi düşünün." | **Aynen kalsın.** | Seçenek sayısını ve etkisini söylüyor (§7.1). |
| 9b | `COK_DUZEYLI` uyarısı | 2. adım ve uyarı listesi | "“Okul” sütununda 37 farklı seçenek var. Az kişili seçenekleri birleştirmeyi ya da bu sütunu kullanmamayı düşünün." | Aynı | **"“Okul” sütununda 37 farklı seçenek var. Bu kadar çok seçenek öteki bilgilerin dengesini zayıflatabilir; az kişili seçenekleri birleştirin ya da bu bilgiyi kapalı bırakın."** | 9a ile aynı gerekçeyi veriyor. "Kullanmamak" yerine ekrandaki eylemin adını ("kapalı bırakın") kullanıyor. |
| 10 | Kimlik benzeri sütunun neden satırı | 2. adım, kapalı satırın altı | yok (yeni) | "Kimlik numarasına benzediği için tabloya alınmadı." | **"Bu sütundaki her değer yalnızca bir kişide geçiyor; tabloda gösterilirse kişiler tanınabilir. Bu yüzden kapalı başladı."** | Hem "100 satırda 2 dolu hücre" hem "4 kişi, 4 sınıf" durumuna uyuyor (sizin notunuz, 19 Aralık). Neden kapalı başladığını da söylüyor. |
| — | Öteki yer tutucular | Sonuç ekranı | — | "Anlamlılık düzeyi (α)"; "APA sayfaları α = ,01 ile yazılır."; "α = ,01 ile yazılan Excel'i indirmediniz. Yine de yeni dosyaya geçilsin mi?"; "APA tablosunda göster" | **Aynen kalsın.** | Kısa ve doğru. |

## 3. "birebir eşit" geçen öteki yerler (c onaylanırsa)

| Yer | Bugün | Önerilen |
|---|---|---|
| Sonuç kartı, bilgi adının yanı | "· birebir eşit dağıtıldı" | "· orantılı paylaştırıldı" |
| Sonuç kartı, çöken tabaka | "· birebir eşit dağıtılamadı" | "· orantılı paylaştırılamadı" |
| `TABAKALAMA_KAPALI` başı | "Birebir eşit dağıtım yapılamadı" / "Cinsiyet bilgisine göre birebir eşit dağıtım yapılamadı" | "Orantılı paylaştırma yapılamadı" / "Cinsiyet bilgisine göre orantılı paylaştırma yapılamadı" |
| `TABAKALAMA_KAPALI` sonu | "Birebir eşitlik gerekiyorsa … birebir eşit dağıtımı daha az bilgiyle yapmayı deneyin." | "Orantılı paylaştırma gerekiyorsa … daha az bilgide işaretlemeyi deneyin." |
| `BIRLESTIRME_COKTU` | "… bu bilgi birebir eşit dağıtılamadı." | "… bu bilgi orantılı paylaştırılamadı." |
| `OLCUT_YOK` (iki cümle) | "… birebir eşit dağıtıldı …", "… birebir eşit dağıtılan bilgilerle …" | "… orantılı paylaştırıldı …", "… orantılı paylaştırılan bilgilerle …" |
| Sonuç hükmü alt satırı | "Seçilen bilgiler birebir eşit dağıtıldı; ek denge araması yapılmadı." | "Seçilen bilgiler orantılı paylaştırıldı; ek denge araması yapılmadı." |
| Küçük fark önerisi | "… “Her seçeneği gruplara birebir eşit dağıt” seçeneğini kullanın." | "… “Her seçeneği gruplara orantılı paylaştır” seçeneğini kullanın." |
| Denge grafiği grup başlığı | "Birebir eşit dağıtılan bilgiler" | "Orantılı paylaştırılan bilgiler" |
| APA Not'u (çökme) | " Birebir eşit dağıtım yapılamadı." / EN " Exact equal allocation was not possible." | " Orantılı paylaştırma yapılamadı." / EN " Stratified allocation was not possible." |
| Birleştirme iletileri (3 yer) | "… ile birlikte eşit dağıtıldı." | "… ile birlikte orantılı paylaştırıldı." |

**Birlikte güncellenecekler:**
- kullanım kılavuzu (10 yer) ve `docs/kilavuz.md:370`;
- kılavuz görsel metinleri;
- yaklaşık 30 test satırı;
- `1c-cokme` altın dosyasının Not satırı. Bu satır, altın dosyaların tek seferlik yenilenmesinde değişir.

## 4. Metin dışı iki gözlem (onayınız olmadan dokunulmayacak)

1. **Kapalı ve kullanılamaz sütunda tür yazısı.** Kapalı bir tarih sütunu ya da 20'den fazla farklı değeri
   olan kapalı bir sütun, ekranda "N seçenek" gösteriyor. Kodun yorumu "kullanılamaz" yazılmasını söylüyor
   (`durum.ts:47`), ama çizimde bu dal yok (`Bilgiler.tsx:203`). Öneri: bu satırlarda tür yazısı
   "kullanılamaz" olsun.
2. **Eşit dağıtma işareti saklı kalıyor.** Kutu işaretliyken satır kapatılır ya da tür Sayı yapılırsa kutu
   gizlenir, ama işaret durumda saklı kalır. Satır yeniden açılınca kutu işaretli geri gelir. Yapılandırmaya
   yanlış bir şey gitmiyor (`yapilandirma.ts:57`), yalnızca ekran önceki seçimi hatırlıyor. Bunu bilinçli bir
   davranış sayıp bırakmayı öneriyorum.
