# v0.3.0: APA tablosu ve açıklayıcı denge grafiği — tasarım

Tarih: 14 Aralık 2026 · Durum: onaylandı (proje sahibi, 14 Aralık 2026; üç düzeltmeyle) · Önceki sürüm: v0.2.0 (`eee69a3`)

## 1. Amaç ve neden

Pilot kullanıcılardan iki geri bildirim geldi:

1. Denge raporu tabloları APA 7 standardında değil. Kullanıcılar tabloyu makaleye ya da rapora elle yeniden yazmak zorunda kalıyor.
2. Denge (Love) grafiği açıklayıcı değil. Grafiğe bakan kişi grupların dengeli olup olmadığını kendi başına anlayamıyor.

v0.3.0 bu ikisini giderir. Başarının ölçütü proje sahibinin koyduğu testtir: grafiği eleştiren ekip arkadaşı grafiğe bakınca "gruplar dengeli mi" sorusunu yanıtlayabilmeli. Tablo da Word'e kopyalanınca APA biçiminde kalmalı.

## 2. Hedefler, hedef dışı olanlar, olmaması gerekenler

**Hedefler**

- Excel'e iki yeni sayfa: "APA Tablo" (Türkçe, ondalık virgül) ve "APA Table" (İngilizce, ondalık nokta).
- Ekrandaki "Ayrıntılı denge raporu"nda aynı tablo, dil seçimi (Türkçe virgül / Türkçe nokta / English) ve "Tabloyu kopyala" düğmesi.
- Love grafiğinin yeniden düzenlenmesi: başlık cümlesi, okuma yönergesi, tek gölgeli şerit, yön yazısı, eksen adı, fark ve iki grubun değerleri.
- Sürüm 0.3.0.

**Hedef dışı (bu sürümde yok)**

- Türkçe tabloda Ort./SS kısaltmaları ya da p için "0,73" yazımı. Proje sahibi bunları pilot katılımcılarına soracak; gerekirse v0.3.x'te ekrandaki seçime eklenir.
- Word (.docx) dosyası üretmek. Tablo yalnızca panoya kopyalanır.
- Atama sonucunu, ölçütü, M, a ya da yapılandırmayı değiştiren herhangi bir şey.

**Olmaması gerekenler (iş teknik olarak çalışsa bile başarısızlık sayılır)**

- Excel'deki tablo ile ekrandaki ya da kopyalanan tablonun farklı sayı göstermesi (ör. Excel'de *p* = .05, ekranda .049).
- Grafiğin başlık cümlesi ile Sonuç kartındaki hükmün çelişmesi.
- Mevcut "Atama", "Denge raporu" ya da "Parametreler" sayfasının değişmesi (Faz 4 ve testler bunlara dayanıyor).

## 3. Kısıtlar

- Proje kuralları (CLAUDE.md): tek HTML, `file://`, ağ isteği yok, arayüz metinleri Türkçe (İngilizce tablo dışında), aynı girdi + başlangıç sayısı + sürüm = bit düzeyinde aynı sonuç, depoda gerçek katılımcı verisi yok.
- Yapılandırma (`AllocationConfig`) ve Parametreler sayfası değişmez; yeni alan eklenmez. Dil seçimi yalnızca ekranı ve kopyalamayı etkiler.
- Sonuç dosyası atama bittiğinde Worker'da bir kez yazılır (bugünkü akış); bu akış değişmez.
- Renkler mevcut paletten (`web/src/tema.css`); yeni renk eklenmez.
- Komut ve süreç kuralları (proje sahibi): `set -o pipefail`, çıkış kodları açıkça yazılır, dosyalar düzenleme aracıyla değiştirilir.

## 4. Yaklaşımlar

Açık karar, Excel'deki APA tablosunun dilinin ve ondalık ayırıcısının nerede seçileceğiydi.

- **A) Excel'e sabit tablolar; seçim yalnızca ekran ve kopyalama için.** Yapılandırma ve Parametreler değişmez; dosya yalnızca girdiye, başlangıç sayısına ve sürüme bağlı kalır. Eksisi: Excel'de noktalı Türkçe tablo yok (ekrandan kopyalanır).
- **B) Seçim Gruplar → Gelişmiş'te, yapılandırmaya girer.** Parametreler ve şablon biçimi değişir; beş altın dosyanın Parametreler sayfası değişir.
- **C) Seçim Sonuç ekranında, Excel indirmede yeniden yazılır.** Aynı atamanın iki farklı Excel'i olabilir; Worker akışı değişir.

**Seçilen: A**, proje sahibinin değişiklikleriyle: iki tablo ayrı sayfalarda; biçimlenmiş tablo modelini çekirdek üretir ve Excel ile arayüz aynı modeli çizer.

## 5. APA tablosu

### 5.1 Tek model (proje sahibinin kararı)

Tablonun biçimlenmiş hâlini çekirdek üretir: her hücrenin metni, metnin italik parçaları, yuvarlanmış ve biçimlenmiş sayılar, girinti, dipnotlar ve "Not." satırı. Excel yazıcısı ve arayüz bu modeli olduğu gibi çizer; sayıları kendileri biçimlemez. Böylece aynı sayı her yerde aynı yazılır.

- **Benim kararım (yeri):** yeni modül `crates/core/src/apa.rs`; giriş `AllocationResult` (denge raporu, yapılandırmadaki grup etiketleri ve tabaka sütunları, tabaka planı, atanmayan kişi sayısı). İşlev `apa_tablosu(result: &AllocationResult, bicim: ApaBicimi) -> ApaTablosu`; `ApaBicimi` = `TrVirgul | TrNokta | En`.
- **Benim kararım (model):** `ApaTablosu { numara: Vec<Parca>, baslik: Vec<Parca>, ust_baslik: [Vec<Parca>; 6], alt_baslik: [Vec<Parca>; 6], satirlar: Vec<ApaSatiri>, not: Vec<Parca>, dipnotlar: Vec<Vec<Parca>> }`; `ApaSatiri { girinti: bool, hucreler: [Vec<Parca>; 6] }`; `Parca { metin: String, italik: bool, ust_simge: bool }`. Sütunlar: Değişken, deney, kontrol, Test, *p*, SMD. TS tipleri ts-rs ile üretilir.
- **Benim kararım (aktarım):** WASM atama bittiğinde üç biçimin modelini ve grafik değerlerini (6.3) `atamaBitti` iletisiyle birlikte döndürür (`apa: { tr_virgul, tr_nokta, en }`, `grafik_degerleri`). İletinin birkaç on KB büyümesi kabul edilir. Ekrandaki seçim bunlardan birini gösterir; çekirdeğe yeniden hesaplatılmaz. Excel yazıcısı aynı işlevle `TrVirgul`'u "APA Tablo"ya, `En`'i "APA Table"a yazar; modeller dosyaya ayrıca kaydedilmez, her zaman `AllocationResult`'tan yeniden üretilir (belirlenimci). Gerekli bütün girdiler (denge raporu, grup etiketleri, tabaka sütunları, tabaka planı, `TABAKALAMA_KAPALI` uyarısı, atanmayan sayısı) `AllocationResult` içinde vardır.
- **Grup etiketleri (benim kararım):** başlıkta ve sütunlarda kısaltılmaz; Excel hücresinin sınırı (32.767 karakter) etiket uzunluğu sınırının çok üstündedir.

### 5.2 Yuvarlama ve yazım (proje sahibinin kararı; birim testleriyle sabitlenir)

- *p* (proje sahibi, 14 Aralık 2026; önceki "iki ondalık, gerekirse üç" kuralının yerine): her zaman üç ondalık; .001'in altında "< .001". Baştaki sıfır yazılmaz. ".000" hiçbir zaman görünmez. *p* tanımsızsa "—".
  - Üç ondalıkta 1'e yuvarlanan *p* "1.000" yazılır (Türkçe virgüllüde "1,000"; proje sahibi, 14 Aralık 2026; "> .999" kullanılmaz).
  - Örnekler (English): 0,0493 → ".049"; 0,7349 → ".735"; 0,0012 → ".001"; 0,0499 → ".050"; 0,00049 → "< .001"; 0,9994 → ".999"; 0,9996 → "1.000"; 1 → "1.000". Türkçe virgüllü: ",049", "< ,001", "1,000". Türkçe noktalı English yazımıyla aynı.
- SMD (proje sahibi, 14 Aralık 2026): üç ondalık; APA tablosunun SMD sütununda (üç biçimde), grafiğin Fark sütununda ve Sonuç ekranının ayrıntılı tablosunda. Sıfıra yuvarlanan değer eksisiz "0,000".
- Test istatistikleri (*t*, χ²): iki ondalık. Negatif değerlerde U+2212 eksi işareti.
- Welch *t*'nin df'si iki ondalık (ör. *t*(597,32)); χ²'nin df'si tam sayı; *N* tam sayı.
- **Benim kararlarım:**
  - *M* ve *SD*: iki ondalık. Yüzde: bir ondalık. *n*: tam sayı.
  - Binlik ayırıcı: Türkçe virgüllü biçimde nokta (18.420,50); Türkçe noktalı ve İngilizce biçimde virgül (18,420.50). Dört basamaklı sayılarda da ayırıcı kullanılır.
- **Yuvarlama (proje sahibinin kararı):** yarım değerler sıfırdan uzağa yuvarlanır ve "yarım" sayının **en kısa ondalık gösterimi** üzerinden belirlenir (ikili kayan noktada 2,675 aslında 2,67499… olarak saklanır; doğrudan sayı üzerinde yuvarlamak 2,67 verir). Birim testleri: 2,675 → 2,68; 0,125 → 0,13; −0,125 → −0,13. Excel ve ekran aynı işlevi kullanır.
  - Tanımsız ya da sonlu olmayan her değer "—".

### 5.3 Satırlar ve sütunlar

- **Başlık (proje sahibinin kararı):** "**Tablo 1**" kalın; altında italik başlık: Türkçe "{deney} ve {kontrol} Gruplarının Başlangıç Özellikleri", İngilizce "Baseline Characteristics of the {deney} and {kontrol} Groups". Grup adları kullanıcının etiketlerinden, yazıldığı gibi (büyük-küçük harf değiştirilmez — benim kararım; Türkçe İ/ı dönüşümünden kaçınmak için).
- **Sütun başlıkları:** "Değişken" / "Variable"; grup sütunlarında iki satırlı başlık (grup adı, altında "(*n* = 300)"); "Test"; "*p*"; "SMD".
- **Sıra:** denge raporundaki sıra. Grup sütunlarında deney önce, kontrol sonra; grafiğin değer sütunları da aynı sırada (6.3).
- **Sayısal değişken:** tek satır "Yaş, *M* (*SD*)" — değerler, *t*(df) = x, *p*, SMD.
- **Kategorik değişken:** önce değişkenin satırı (test ve *p*); altında girintili seçenek satırları "Kadın, *n* (%)" — değerler ve SMD. **Benim kararım:** iki seçenekli değişkenlerde de bütün seçenekler yazılır (denge raporuyla aynı; taslakta yalnızca biri görünüyordu).
- **Eksik göstergesi:** yalnızca denge raporunda eksik göstergesi satırı (`Gosterge`) olan değişkenlerde, değişkenin altında girintili "Eksik, *n* (%)" satırı; değerler ve SMD o satırdan, test ve *p* hücreleri boş. **Benim kararım.**
- **Yüzdelerin paydası:** denge raporundaki `Ozet::Oran` alanlarının aynısı (*n* = `sayi`, % = `oran` × 100); tablo yeni bir payda hesaplamaz, Denge raporu sayfasıyla aynı sayıları gösterir. **Benim kararım.**
- **Boş hücre ile "—" farkı (benim kararım):** bir satırın türü gereği o hücreye değer düşmüyorsa hücre boştur (ör. kategorik değişkenin kendi satırında grup değerleri ve SMD; seçenek satırlarında test ve *p*). Değer düşmesi gerekirken tanımsızsa "—" yazılır (ör. herkeste aynı değişkende SMD ve *p*). Düz metin kopyasında boş hücre boş kalır.
- **Herkeste aynı (sabit) değişken:** satır yazılır; tanımsız alanlar "—". Çekirdek bunun için ayrı bir işaret kullanmaz; raporun tanımsız (`None`) değerleri "—" olur.
- **Test hücresi:** Welch "*t*(597,32) = 0,35"; ki-kare "χ²(3, *N* = 600) = 2,98"; Fisher "Fisher kesin testi" / "Fisher's exact test" (istatistik yok, *p* var); permütasyon "χ²(df), permütasyon" / "χ²(df), permutation" ve Not satırında permütasyon sayısı. χ² Yunan harfi olduğu için italik değildir.
- **Tabaka bilgileri (proje sahibinin kararı):**
  - Tabakalama etkinse: tabaka değişkenleri listelenir, adının yanında üst simge "a"; dipnot: "ᵃ Bu değişkenin her seçeneği gruplara birebir eşit dağıtılmıştır."
  - Tabakalama çöktüyse (`TABAKALAMA_KAPALI`): tabaka değişkenleri diğerleri gibi listelenir (dipnotsuz); Not satırına "Birebir eşit dağıtım yapılamadı." eklenir.
- **Not satırı (proje sahibinin kararı):** italik "*Not.*" ile başlar. İçerik (Türkçe): SMD tanımı ("SMD = standartlaştırılmış ortalama farkı ({deney} − {kontrol})"), hemen ardından yönü (proje sahibinin kararı): "SMD > 0: {deney} grubunda daha yüksek." / "SMD > 0 indicates higher values in the {deney} group."; testler (sürekli değişkenler Welch *t*, kategorikler ki-kare; kullanıldıysa Fisher ve permütasyon); "Gruplar yeniden rastgeleleme ile oluşturulduğundan *p* değerleri betimleyicidir; denge için SMD'ye bakılmalıdır."; atanmayan kişi varsa "Gruplara alınmayan 21 kişi tabloya dahil değildir." İngilizce karşılıkları aynı sırayla.
- **Simgeler (proje sahibinin kararı):** iki tabloda da İngilizce ve italik: *M*, *SD*, *n*, *N*, *t*, *p*.

### 5.4 Excel sayfaları

- Sayfa adları "APA Tablo" ve "APA Table". **Benim kararım:** Parametreler'den sonra eklenir (sıra: Atama, Denge raporu, Parametreler, APA Tablo, APA Table), böylece mevcut sayfaların sırası değişmez.
- Biçim: yalnızca yatay çizgiler (başlık satırlarının üstünde, sütun başlıklarının altında, son satırın altında); dikey çizgi yok; italik parçalar zengin metin (`write_rich_string`) ile. **Benim kararım:** yazı tipi Times New Roman 12; sütun genişlikleri içeriğe göre sabit; hücreler metin hücresi (sayılar biçimlenmiş metin olarak, ki Excel yeniden yuvarlamasın).
- Kullanıcı sayfada tabloyu seçip kopyalayabilir.

### 5.5 Ekranda tablo ve kopyalama

- "Ayrıntılı denge raporu"nda, grafiğin altında: dil seçimi (bölümlü düğme: "Türkçe, virgül" · "Türkçe, nokta" · "English"; varsayılan Türkçe virgül), "Tabloyu kopyala" düğmesi ve tablo.
- Tablo serif yazı tipiyle, APA görünümünde çizilir; telefonda kendi içinde yana kaydırılır, sayfa taşmaz.
- **Kopyalama (proje sahibinin kararı):** önce panoya HTML (satır içi biçimlerle: yatay kenarlıklar, italik, kalın) ve düz metin (sekmeyle ayrılmış) birlikte yazılır. Bu çalışmazsa ekrandaki tablo seçilip kopyalanır. O da olmazsa tablo seçili bırakılır ve işletim sistemine göre tek kısayolu gösteren bir ileti çıkar: Mac'te "Tablo seçildi; ⌘C ile kopyalayın.", diğer sistemlerde "Tablo seçildi; Ctrl+C ile kopyalayın." (proje sahibinin kararı). Başarıda kısa bir "Tablo kopyalandı." bildirimi.
- Dil seçimi oturum içinde hatırlanır; yapılandırmaya ve dosyaya girmez.

## 6. Denge grafiği

Taslak: `.superpowers/brainstorm/…/denge-grafigi-v4.html` (proje sahibi gördü; sağ ve sol oklar kaldırıldı).

### 6.1 Başlık cümlesi ve yönerge

- Grafiğin üstünde sonuca göre değişen bir cümle. **Sonuç kartındaki hükümle aynı kuralı izler**: bugünkü `web/src/model/sonuc.ts` (`durumlari`/`hukum`) gibi **bilgi (değişken) sayar**; bir bilgi, seçenek satırlarından ya da eksik göstergesi satırından herhangi birinin |SMD|'si ≥ 0,1 ise "küçük fark"tır; herkeste aynı olanlar ve birebir eşit dağıtılan tabaka bilgileri hesaba girmez.
  - Fark yoksa: "Bütün bilgilerde iki grup birbirine çok yakın."
  - Bir ya da iki bilgide fark varsa: "Eğitim (Lisans) dışında bütün bilgilerde iki grup birbirine çok yakın." Kategorik bilgide farklı seçenekler bilgi adıyla birlikte parantez içinde yazılır (proje sahibinin kararı); sayısal bilgi yalnız adıyla; eksik göstergesi "Yaş (eksik)". **Benim kararım:** bir bilgide iki seçenek farklıysa "Eğitim (Lisans, Doktora)"; üç ya da daha fazlaysa "Eğitim (3 seçenek)". İki bilgi "… ve …" ile bağlanır.
  - Üç ya da daha fazla bilgide fark varsa: "{k} bilgide gruplar arasında küçük fark var; ayrıntı aşağıda." (**benim kararım**, eşik 3).
  - **Benim kararım (yer):** cümle arayüzde, Sonuç kartının hükmünü üreten aynı işlevlerin çıktısından kurulur (`web/src/model/sonuc.ts`); ayrı bir kural kodu yazılmaz. Birim testleri, her senaryoda cümlenin ve kart hükmünün aynı bilgi kümesine dayandığını denetler.
  - Ölçüt yoksa ya da bütün bilgiler sabitse: Sonuç kartının açıklamasıyla aynı durum; cümle "Dengelenecek bilgi olmadığı için grafikte karşılaştırma yok." (benim kararım).
- Altında okuma yönergesi (proje sahibinin metni): "Nokta ortadaki çizgiye ne kadar yakınsa iki grup o bilgide o kadar benzer. Gölgeli alan: ihmal edilebilir fark."

### 6.2 Çizim

- ±0,1 aralığı bütün satırları kesen tek bir gölgeli şerit (`--surface-2`); şeridin üstünde "ihmal edilebilir fark (±0,1)". Satır başına gri çubuk kalkar.
- Sıfır çizgisi, noktalar (`--accent`), ▲ işareti (`--warning`), eksen adımları (mevcut kurallar, 0,1 / 0,2 / 0,5 / 1 / 2 / 5, en az 40 px) korunur.
- **[v0.3.1'de geri geldi; Fark sütunu işaretsiz: proje sahibinin kararı, 20 Aralık 2026; v031 planı Görev 27.]**
  - Görev 25 aynalamayı bir süre kaldırmıştı (eksi solda, artı sağda). Aynı gün aşağıdaki aynalı eksene geri
    dönüldü: deney solda, kontrol sağda; etiketler işaretsiz.
  - Gerekçe: grafiğin iki yanı, yanındaki Deney | Kontrol sütunlarıyla aynı yönde olsun.
  - Çelişkinin kaynağı olan işaret kaldırılır: grafiğin yanındaki Fark sütunu mutlak değerle yazılır. APA
    tablosundaki işaretli SMD değişmez.
- **Grafik aynalanır (proje sahibinin kararı, 14 Aralık 2026):** SMD her yerde "deney − kontrol" olarak kalır (pozitif: deney grubunda daha yüksek; işaret çevrilmez), ama pozitif fark sıfırın **soluna**, negatif fark **sağına** çizilir. Böylece grafikte ve tabloda aynı yön olur: solda deney, sağda kontrol.
- Eksen etiketleri **işaretsiz** yazılır (0,2 · 0,1 · 0 · 0,1 · 0,2); uç etiket yedeği (−r, 0, r) de işaretsiz.
- Eksenin altında yön yazısı, **oksuz**: sol yarının altında "{deney} grubunda daha fazla", sağ yarının altında "{kontrol} grubunda daha fazla". Ek uyumu sorunu olmasın diye "… grubunda" kalıbı.
- Altında eksen adı: "Standartlaştırılmış ortalama farkı".
- Mevcut kurallar korunur: seçenek başına satır, 8'den fazla seçenekli bilgi katlı başlar (fark varsa açık), eksik göstergesi bilginin altında, tabaka bilgileri sonda "Birebir eşit dağıtılan bilgiler" grubunda, herkeste aynı bilgilerin satırı yok.

### 6.3 Değer sütunları

- **[v0.3.1'de değişti: proje sahibinin kararı, 20 Aralık 2026; Görev 27.]** Grafiğin yanındaki Fark sütunu artık
  işaretsizdir (mutlak değer, ör. "0,170"). İşaretli SMD APA tablosunda ve ayrıntılı tabloda kalır. Aşağıdaki
  "işareti çevrilmez" cümlesi kayıt için duruyor.

- Grafiğin sağında sütunlar: **Fark**, **deney**, **kontrol** (proje sahibinin kararı, 14 Aralık 2026; APA tablosuyla ve aynalanmış grafiğin yönüyle aynı sıra). Sütun adları kullanıcının etiketleri, **oksuz**. Fark, SMD'nin kendisidir (deney − kontrol), işareti çevrilmez.
- Fark: SMD, üç ondalık (proje sahibi, 14 Aralık 2026); |SMD| ≥ 0,1 ise ▲ ile ve `--warning` renginde.
- Değer: kategorik seçenekte ve eksik göstergesinde oran ("%42,0"); sayısal bilgide ortalama ("34,12"). Ekran biçimi Türkçe (binlik nokta, ondalık virgül). **Benim kararım:** bu sayılar da çekirdekte, APA modeliyle aynı yuvarlama işlevleriyle biçimlenir: çekirdek, denge raporunun her satırı için (aynı sırayla) `GrafikDegeri { fark: String, kontrol: String, deney: String, p: String, deney_ozet: String, kontrol_ozet: String }` listesini APA modelleriyle birlikte döndürür; arayüz kendi yuvarlamasını yapmaz. Sonuç ekranının ayrıntılı tablosu da grup değerlerini ("34,12 (5,01)" ya da "%42,0"), SMD'yi ve *p*'yi bu metinlerden yazar (proje sahibi, 14 Aralık 2026); böylece iki tablo her zaman aynı metni gösterir.
- Katlı satırda değer sütunları boş, Fark en büyük |SMD|.
- 900 pikselin altında değer sütunları gizlenir, Fark kalır.

### 6.4 Erişilebilirlik (proje sahibinin kararı)

- Başlık cümlesi grafiğin erişilebilir açıklamasıdır (`aria-describedby`).
- Satırlardaki değerler ekran okuyucuya metin olarak okunur (fark ve iki grubun değeri).
  - **[v0.3.1: proje sahibinin kararı, 20 Aralık 2026; Görev 27.]** Satır metni işaretsiz farkı ve yönü sözle
    verir, ardından iki grubun değerini okur. Örnek: "İl, İstanbul: küçük fark; fark 0,170; Kontrol grubunda daha
    fazla (Deney %22,2, Kontrol %29,6)."
  - Fark tanımsızsa yön söylenmez. Örnek: "Yaş: fark hesaplanamadı (Deney 44,08, Kontrol değer yok)."
- Grafiğin altında "Aynı bilgiler aşağıdaki tabloda" bağlantısı APA tablosuna gider.

## 7. Altın dosyalar, sürüm ve testler

- **Altın dosyalar (proje sahibinin kararı):** `xlsx_sha256` ve yeni iki sayfanın dökümleri bilinçli olarak yenilenir. Atama, Denge raporu ya da Parametreler dökümlerinde fark çıkarsa iş durur ve proje sahibine sorulur.
  - **Benim kararım (sıra):** sürüm numarası en sonda ayrı bir commit'le 0.3.0'a çıkar. O commit'te Parametreler'deki `arac_surumu` hücresi değişir; bu, v0.2.0'daki gibi bilinen ve tek başına doğrulanan bir farktır. Böylece APA işinin altın denetimi sürüm farkına karışmaz.
- **Birim testleri:** *p* yuvarlama kuralları (5.2'deki örneklerin hepsi, üç biçimde), SMD/istatistik/df yazımı, binlik ayırıcılar, eksi işareti, "—"; model satırları (sayısal, kategorik, eksik, sabit, Fisher, permütasyon, tabakalama etkin ve çökmüş, atanmayan kişi var ve yok); başlık cümlesi kuralları ve Sonuç kartı hükmüyle aynılık.
- **Excel:** yeni sayfaların dökümü altın dosyada; zengin metin parçaları ve kenarlıklar okunarak denetlenir.
- **Uçtan uca:** tablo üç biçimde görünür; "Tabloyu kopyala" Chromium'da panoya HTML ve düz metin yazar; grafiğin başlık cümlesi, yön yazısı ve sütun sırası; telefon genişliğinde yatay kaydırma yok; kontrast denetimi (`kontrast.spec.ts`) yeni tabloyu ve grafiği iki temada kapsar; bayt eşitliği testleri (yeni sayfalar dahil) yeşil kalır; test sayısı tabanı yükseltilir.
- **Elle denetim (proje sahibinin kararı):** Safari listesine "Tabloyu kopyala, Word'e yapıştır; biçim korunuyor mu?" eklenir (Chrome ve Edge'de de denenir).
- **Kılavuz:** APA tablosu ve grafiğin okunuşu kısa birer bölümle `docs/kilavuz.md`'ye eklenir.

## 8. Uygulayıcıya kalanlar

- Excel'de sütun genişlikleri ve satır yükseklikleri, ekranda tablonun boşlukları.
- İngilizce Not satırının tam metni (5.3'teki Türkçe metnin doğrudan karşılığı).
- Kopyalama bildirimlerinin süresi ve yeri.
- Başlık cümlesinde bilgi adları uzunsa nasıl kısaltılacağı (kısaltılmaz; satır kırılır).
