# v0.4.0 için istekler (pilot geri bildirimi)

Kayıt tarihi: 14 Aralık 2026 · Durum: **`v040` dalında uygulandı; henüz yayımlanmadı** (28 Aralık 2026). Kapı
sınavı bekliyor (aday `0.4.0-rc.1`, commit `0c1ee4e`). Her isteğin durumu kendi başlığının altında; ayrıntı
`docs/superpowers/plans/2026-12-24-v040-ingilizce.md` planında.

## 1. Türkçe ve İngilizce arayüz (proje sahibinin çerçevesi)

**Durum:** uygulandı: iki dilde arayüz ve dil seçimi, ekrandaki sayılar, varsayılan grup adları, dosya adları,
iki dilde kılavuzlar, iki dilde Excel ve işaretle sayfa bulma, iki dilde uçtan uca testler. Eksik metin derlemeyi
durdurur; testler de boş ve Türkçe kalmış metni arar. Analiz okuyucusunun (Faz 4) işaretle bulmaya geçişi v050'nin
v040'ın üzerine taşınmasına kaldı (plan, Görev 20). Türkçe bilmeyen akademisyen ölçütü: sınav bekliyor.

Amaç: yabancı akademisyenler de aracı kullanabilsin.

- **Arayüz metinleri:** bütün metinler iki dilde.
  - Dil seçimi ekranın köşesinde. İlk açılışta tarayıcının diline göre seçilir; seçim hatırlanır, depolama yoksa tarayıcı diline dönülür.
  - `<html lang>` seçilen dile göre değişir.
  - Her metin anahtarının iki dilde de karşılığı olduğunu bir test denetler.
- **Ekrandaki sayılar** arayüz diline göre biçimlenir (çekirdeğin biçimleri).
- **İki dilde olacak diğer şeyler:** varsayılan grup adları, ondalık sorusu, dosya adları ve kullanım kılavuzu. ("Katılımcı rehberi" kapsamdan çıkarıldı: ne olduğu belli değildi, listeye bir yanlış anlamayla girmişti; proje sahibi, 24 Aralık 2026.)
- **Excel:**
  - Makine için yazılan her şey dilden bağımsız kalır (ASCII anahtarlar, JSON).
  - Sayfa adları, sütun başlıkları ve açıklamalar seçilen dilde.
  - Dil yapılandırmaya ve Parametreler'e girer.
  - Okuyucu (şablon ve Faz 4) sayfaları adıyla değil, Parametreler'deki sabit bir işaretle bulur; Türkçe ve İngilizce dosyalar birbirinin şablonu olarak okunabilir.
  - APA sayfalarının ikisi de ("APA Tablo", "APA Table") her dilde dosyada kalır.
- **Uçtan uca testler:** en azından ana akış ve kontrast denetimi iki dilde koşar.
- **Faz 3 kapısına ölçüt:** İngilizce arayüz, Türkçe bilmeyen bir akademisyen tarafından yardımsız kullanıldı.

## 2. Örnek tablo ve örnek dosyanın İngilizcesi

**Durum:** uygulandı (plan, Görev 14).

v0.3.0'da eklenen Dosya adımındaki örnek tablo ve "Örnek dosyayı indir" metinleri İngilizceye çevrilir; İngilizce örnek dosya `equiset-sample.xlsx` (İngilizce başlık ve değerlerle, belirlenimci üretilir).

## 3. "Birebir eşit dağıt" ifadeleri (proje sahibi, 14 Aralık 2026)

**v0.3.1 tasarımına taşındı** (`docs/superpowers/specs/2026-12-16-v031-tur-dengelensin-alfa-design.md`, §10/8).

**Durum:** v0.3.1'de uygulandı; İngilizce karşılığı `v040` dalının metinlerinde.

Arayüzdeki "birebir eşit dağıt" ifadeleri (Bilgiler ekranındaki anahtar, `TABAKALAMA_KAPALI` metni, "Birebir eşit dağıtılan bilgiler" grubu, APA Not'undaki "Birebir eşit dağıtım yapılamadı." vb.) grup büyüklükleri farklıyken doğru değil: çekirdek her tabakayı grup büyüklükleriyle orantılı böler. Çeviri sırasında "Bu bilgiye göre gruplara aynı oranda dağıt" gibi bir ifadeyle birlikte gözden geçirilsin. (v0.3.0'da APA dipnotu bu doğru ifadeye geçirildi.)

## 4. v0.3.1 yayımından kalanlar (proje sahibi, 22–23 Aralık 2026)

v0.3.1 planının (`docs/superpowers/plans/2026-12-16-v031-tur-dengelensin-alfa.md`) "Yayım sonrası" bölümünden
taşındı (24 Aralık 2026). v0.3.1'de kod değişikliği yok.

### 4.1 Ulaşılamayan denge eşiği (proje sahibi, 22 Aralık 2026)

**Durum:** kısmen uygulandı. (a) yalnızca kanıtlanabilen durum için yapıldı (proje sahibinin kararı, 24 Aralık
2026; plan, Görev 6 ve 12b): tek bir 0/1 sütun (eksik göstergesi ya da kukla sütun) eşiği tek başına aşıyorsa
çekilişten önce `ESIK_ULASILAMAZ` iletisi çıkar. Tabakalı tasarımlarda denetim yalnızca tek bir tabakada değişen
sütunlara uygulanır; ölçüt sayısal olarak kararsızsa (yakın doğrusal bağımlılık ya da en küçük tekil değer en
büyüğünün 10⁻⁴'ünden küçük) denetim yapılmaz (spec §5.1–5.2). Proje sahibi ertelediği için yapılmayanlar:
kanıtlanamayan durumlar, (b) yöntem düzeyinde çözüm ve kapsam ölçümü; ölçümden sonra ayrıca ele alınacak, sürümü belli değil (v0.4.0 tasarımı, karar 6). Küçük tabakaları
birleştirme v050 planında duruyor.

Karar proje sahibinde. Seçenekler:
- (a) Atamadan önce eşiğin ulaşılamaz olduğunu saptayıp sütunu adıyla söyleyen ileti. Mevcut atamaları değiştirmez.
- (b) Yöntem düzeyinde çözüm: küçük göstergeleri orantılı dağıtmak ya da eşiği randomizasyon dağılımından kalibre
  etmek. Atamaları ve altın dosyaları değiştirir.
- Kapsam ölçülecek: tek sayıda kişisi olan iki değerli seçenekler (örneğin 31/29), M'deyken ve az bilgi
  dengelenirken aynı etkiyi gösterebilir. v050'deki §5.6 notu (ön çekimde "hiç kabul çıkmadı") bu ölçümle
  birlikte ele alınır.
- Birlikte ele alınır (proje sahibi, 23 Aralık 2026): v0.5.0 analizinde küçük tabakaları analizden önce
  birleştirmek (v050 planı, "Gizleme kuralları en iyi çabadır", seçenek C).
- Örnek (elle denetim, 23 Aralık 2026; B2): "türü değiştir" ile 34 seçenekli olan Yaş açıkken kabul 52.552
  çekişte geldi (p_a = 0,01).
- Bilinen sorun olarak v0.3.1 sürüm notlarında: sayı sütununda boş hücre varken ve «Gruplara al» seçiliyken
  "Yeterince dengeli gruplar bulunamadı." iletisi çıkabilir (v0.3.1 planı, 4(c)).

### 4.2 Elle denetim bulguları (proje sahibi, 23 Aralık 2026)

**Durum:** üçü de uygulandı.
- B1: kartların bulunduğu satır içeriğe göre hizalandı (görsel onay, 26 Aralık 2026; plan, Görev 10).
- B2: (a) ve (b) uygulandı; eşik 20 seçenek (plan, Görev 10).
- B3: gerçek hatalarda "Hata kodu: …" etiketi var; yönlendirme iletilerinde kod görünmez (plan, Görev 9).

- **B1. Bilgiler'deki iki sütunlu ızgara.** Kısa bir kartın altında, yanındaki uzun kartın (ör. Burs'un uyarı
  kutusu) yüksekliği kadar boşluk kalıyor. v0.3.0'dan beri var. Seçenekler:
  - kartları sütun sütun dizmek (okuma ve klavye sırası değişir);
  - ayırıcıyı içeriğin hemen altına almak;
  - tek sütun.
- **B2. Çok seçenekli bilgi.** "türü değiştir" ile seçeneğe çevrilen Yaş 34 seçenekli oldu, hiçbir uyarı
  çıkmadı. Sonuç'taki grafik ve iki tablo onlarca satıra uzadı.
  - (a) "türü değiştir" sonrası 20'den fazla seçenekli olan sütunda da mevcut çok seçenek uyarısı çıksın;
  - (b) ayrıntılı grafikte çok seçenekli bilgiler kapalı başlasın.
  - Bu ayarla kabul 52.552 çekişte geldi (p_a = 0,01); 4.1'in kapsam ölçümüne örnek.
- **B3. Hata iletisinin altındaki gri `AZAMI_CEKIM_ASILDI` kodu.** v0.3.0'dan beri bilinçli, ama kullanıcıya
  anlamsız görünüyor. 4.1'deki yeni iletiyle birlikte ele alınır. Seçenekler:
  - kodu "Hata kodu: …" etiketiyle göstermek;
  - hata olmayan yönlendirme iletilerinde hiç göstermemek.

## Tasarım sırasında dikkat

**Durum:**
- Parametreler'deki dil alanı ve altın dosyalar: yapıldı; altın dosyalar proje sahibinin onayıyla yenilendi.
- İşaret tabanlı sayfa bulma: yapıldı; eski dosyalar okunuyor (plan, Görev 3).
- Tek düzen metin yapısı ve eksiksizlik denetimi: yapıldı (plan, Görev 2 ve 7a). v0.5.0 analiz metinlerinin bu
  düzene geçişi Görev 20'ye kaldı.
- İki v0.3.1 metni: ikisi de önerilen yönde değiştirildi (plan, Görev 12).
- Analiz okuyucusunun işaret tabanlı bulmayı kullanması: Görev 20'ye kaldı.

- Parametreler'e dil alanı girmesi altın dosyaların Parametreler dökümünü değiştirir; bu, bilinçli yenileme ve proje sahibinin onayı gerektirir (v0.3.0'daki "mevcut sayfalar değişmez" kuralı orada geçerliydi).
- Sayfaları adla bulan mevcut okuyucu (`parametreler_oku`, şablon okuma, `crates/core/tests/altin.rs`) işaret tabanlı bulmaya taşınmalı; eski (v0.2.0, v0.3.0) dosyalar da okunabilmeli.
- **Metinlerde dil anahtarı tek düzene inmeli** (proje sahibi, 21 Aralık 2026). Bugün iki düzen var:
  - APA metinleri `_TR`/`_EN` son ekiyle duruyor;
  - v0.5.0 analiz Excel'inin metinleri `analiz::metinler::tr` modülünde duruyor (İngilizce aynı adlarla bir `en`
    modülüne gelecek).

  v0.4.0 tasarımında iki düzen birleştirilir. Her metnin iki dilde de bulunduğunu denetleyen bir eksiksizlik
  denetimi eklenir. v0.5.0'da şimdilik yeniden adlandırma yapılmaz.
- **Çeviri sırasında gözden geçirilecek iki v0.3.1 metni** (proje sahibi, 22 Aralık 2026):
  1. **`TEK_DEGER_BOS_ILETISI`.** İletideki “Hayır” her değere uymuyor; örneğin tek değer “1” ya da “Var” olabilir.
     Önerilen yön: "Boşlar başka bir değer anlamına geliyorsa (örneğin “Hayır” ya da 0) bunu dosyaya açıkça yazın."
  2. **`EKSIK_DOKUMU_RASTGELE`.** "grup sayıları listeden az" karşılaştırması tam değil, çünkü rastgele seçim eksik
     bilgili kişiler çıktıktan sonra kalanlarla yapılıyor. Önerilen yön: "grupların toplamı, gruplara alınabilecek
     kişi sayısından az olduğu için".
- v0.5.0'ın analiz okuyucusu (`analiz_dosyasi_oku`) da sayfaları adla buluyor; v0.4.0'ın işaret tabanlı bulma işlevi
  gelince onu kullanacak (v050 planı, Görev 13 önkoşulu).
