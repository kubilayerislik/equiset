# Faz 2 kontrol listesi (proje sahibi, 10 Aralık 2026)

Faz 2 planı yazıldığında bu listeyle karşılaştırılır; her madde bir göreve bağlanır.

## WASM ve Worker

- WASM ana sayfaya bir kez base64 olarak gömülür; ana sayfa çözüp `ArrayBuffer`'ı devrederek Worker'a gönderir; Worker `initSync({ module })` ile başlar.
- El sıkışma: Worker "ready" ya da "init-error" gönderir; ana sayfa "ready" gelene kadar komutları kuyrukta tutar; init-error kullanıcıya anlaşılır mesajla gösterilir.
- Tek kopya devredilmez: ikinci bir Worker gerekirse base64 yeniden çözülür.
- Allocator `new → step(n) → finish()`; ilerleme ve iptal mesajları adım aralarında.

## Arayüz (React + TypeScript)

- Beş adım: Dosya → Sütunlar → Ayarlar → Çalıştır → Sonuç.
- Sütunlar adımında: `ONDALIK_AYIRICI_BELIRSIZ` için örnek değerlerle ayırıcı seçimi; `ONDALIK_AYIRICI_CELISKI` için anlaşılır hata.
- Ayarlar: p_a (0,05 / 0,01 / 0,001, 0,01 ön seçili), eksik veri yöntemi, tohum (otomatik, değiştirilebilir, metin olarak), grup etiketleri ("Atanmadı" reddedilir).
- Bütün hata ve uyarı kodlarının Türkçe metinleri; uyarılar listelenirken ertelenenlerdeki boş satır sorunu düzeltilmiş olarak.
- Sonuç ekranı: denge tablosu (|SMD| ≥ 0,1 işaretli, p-değerlerinin betimleyici olduğu notuyla), Love grafiği, Excel indirme.
- Klavyeyle tam kullanım, renge ek olarak simge ya da metin.

## Paketleme

- Vite + vite-plugin-singlefile; tek HTML; hedef 5 MB altı; boyut ve Worker'ın hazır olma süresi her derlemede ölçülüp kaydedilir.
- Faz 0'ın `export` işlevi kaldırılır.

## Ertelenenlerden

- Aşırı uzun hücrelerin okuma sırasında yakalanması.
- Performans ölçümüne seyrek kategorikli yapılandırma.
- `docs/faz1a-ertelenenler.md` içindeki diğer Faz 2 maddeleri.

## Faz 2 kapısı

- Playwright uçtan uca testleri `file://` ile Chromium, Firefox, WebKit'te.
- Elle denetim: Safari, Chrome ve Edge (mümkünse Windows'ta), Faz 0'daki kontrol listesi biçiminde.
- Tarayıcıda üretilen sonuç dosyası, aynı girdi ve config ile yerel çekirdeğin ürettiği dosyayla bayt bayt aynı.

## Kararlar (proje sahibi, 11 Aralık 2026)

- Faz 2 üç alt plana bölünür: 2a WASM, Worker ve bağlamalar (riskli kısım önce); 2b arayüzün beş adımı; 2c paketleme ölçümleri, uçtan uca testler ve kapı. 2b ve 2c'den önce kısa bir Faz 2 tasarım konuşması yapılır.
- 2a'nın ilk görevlerinden biri WASM–Worker el sıkışmasının gerçek derlemeyle kurulmasıdır; o görev bitince Safari'de `file://` ile elle denetim yapılır (kapıyı beklemeden). Denetim adımları o zaman hazırlanır.
- **Komut kuyruğu (plan kararı):** kuyruk yalnızca "ready" öncesi komutlar içindir. Bir iş çalışırken yeni atama komutu kuyruğa alınmaz; arayüz düğmeyi devre dışı bırakır. İptal ayrı bir mesajdır ve adım aralarında işlenir.
- **2c bayt eşitliği testi:** oluşturulma zamanı Playwright'ın `page.clock` API'siyle sabitlenir; üretim koduna test kancası eklenmez.
