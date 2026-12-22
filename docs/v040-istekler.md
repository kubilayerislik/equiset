# v0.4.0 için istekler (pilot geri bildirimi)

Kayıt tarihi: 14 Aralık 2026 · Durum: **v0.3.0 yayımlandıktan sonra tasarlanacak** (v0.3.0'ı etkilemez).

## 1. Türkçe ve İngilizce arayüz (proje sahibinin çerçevesi)

Amaç: yabancı akademisyenler de aracı kullanabilsin.

- **Arayüz metinleri:** bütün metinler iki dilde.
  - Dil seçimi ekranın köşesinde. İlk açılışta tarayıcının diline göre seçilir; seçim hatırlanır, depolama yoksa tarayıcı diline dönülür.
  - `<html lang>` seçilen dile göre değişir.
  - Her metin anahtarının iki dilde de karşılığı olduğunu bir test denetler.
- **Ekrandaki sayılar** arayüz diline göre biçimlenir (çekirdeğin biçimleri).
- **İki dilde olacak diğer şeyler:** varsayılan grup adları, ondalık sorusu, dosya adları, kılavuz ve katılımcı rehberi.
- **Excel:**
  - Makine için yazılan her şey dilden bağımsız kalır (ASCII anahtarlar, JSON).
  - Sayfa adları, sütun başlıkları ve açıklamalar seçilen dilde.
  - Dil yapılandırmaya ve Parametreler'e girer.
  - Okuyucu (şablon ve Faz 4) sayfaları adıyla değil, Parametreler'deki sabit bir işaretle bulur; Türkçe ve İngilizce dosyalar birbirinin şablonu olarak okunabilir.
  - APA sayfalarının ikisi de ("APA Tablo", "APA Table") her dilde dosyada kalır.
- **Uçtan uca testler:** en azından ana akış ve kontrast denetimi iki dilde koşar.
- **Faz 3 kapısına ölçüt:** İngilizce arayüz, Türkçe bilmeyen bir akademisyen tarafından yardımsız kullanıldı.

## 2. Örnek tablo ve örnek dosyanın İngilizcesi

v0.3.0'da eklenen Dosya adımındaki örnek tablo ve "Örnek dosyayı indir" metinleri İngilizceye çevrilir; İngilizce örnek dosya `equiset-sample.xlsx` (İngilizce başlık ve değerlerle, belirlenimci üretilir).

## 3. "Birebir eşit dağıt" ifadeleri (proje sahibi, 14 Aralık 2026)

**v0.3.1 tasarımına taşındı** (`docs/superpowers/specs/2026-12-16-v031-tur-dengelensin-alfa-design.md`, §10/8).

Arayüzdeki "birebir eşit dağıt" ifadeleri (Bilgiler ekranındaki anahtar, `TABAKALAMA_KAPALI` metni, "Birebir eşit dağıtılan bilgiler" grubu, APA Not'undaki "Birebir eşit dağıtım yapılamadı." vb.) grup büyüklükleri farklıyken doğru değil: çekirdek her tabakayı grup büyüklükleriyle orantılı böler. Çeviri sırasında "Bu bilgiye göre gruplara aynı oranda dağıt" gibi bir ifadeyle birlikte gözden geçirilsin. (v0.3.0'da APA dipnotu bu doğru ifadeye geçirildi.)

## Tasarım sırasında dikkat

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
