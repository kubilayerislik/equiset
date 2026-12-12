# Faz 2 kontrol listesi (proje sahibi, 10 Aralık 2026)

Faz 2 planı yazıldığında bu listeyle karşılaştırılır; her madde bir göreve bağlanır.

## WASM ve Worker

- WASM ana sayfaya bir kez base64 olarak gömülür; ana sayfa çözüp `ArrayBuffer`'ı devrederek Worker'a gönderir; Worker `initSync({ module })` ile başlar. (2a)
- El sıkışma: Worker "ready" ya da "init-error" gönderir; ana sayfa "ready" gelene kadar komutları kuyrukta tutar; init-error kullanıcıya anlaşılır mesajla gösterilir. (2a)
- Tek kopya devredilmez: ikinci bir Worker gerekirse base64 yeniden çözülür. (2a)
- Allocator `new → step(n) → finish()`; ilerleme ve iptal mesajları adım aralarında. (2a; 500 ms iptal e2e testi dahil)

## Arayüz (React + TypeScript)

- Beş adım: Dosya → Sütunlar → Ayarlar → Çalıştır → Sonuç. (2b-2: Dosya → Bilgiler → Gruplar → Oluşturuluyor → Sonuç; kabuk 70b9414, ekranlar 53671c4, 559a55a, 3a788f7, d4326da; durum ve geçmiş c1337b2)
- Sütunlar adımında: `ONDALIK_AYIRICI_BELIRSIZ` için örnek değerlerle ayırıcı seçimi; `ONDALIK_AYIRICI_CELISKI` için anlaşılır hata. (2b-2: Bilgiler ekranı 559a55a; sayı okunuşu 437c2eb)
- Ayarlar: p_a (0,05 / 0,01 / 0,001, 0,01 ön seçili), eksik veri yöntemi, tohum (otomatik, değiştirilebilir, metin olarak), grup etiketleri ("Atanmadı" reddedilir). (2b-2: Gruplar ekranı 3a788f7, 00d1e36; başlangıç sayısı 437c2eb)
- Bütün hata ve uyarı kodlarının Türkçe metinleri; uyarılar listelenirken ertelenenlerdeki boş satır sorunu düzeltilmiş olarak. (2b-2: a585048, 144d447, b515b44)
- Sonuç ekranı: denge tablosu (|SMD| ≥ 0,1 işaretli, p-değerlerinin betimleyici olduğu notuyla), Love grafiği, Excel indirme. (2b-2: sonuç modeli 7cce22f; ekran d4326da, b515b44)
- Klavyeyle tam kullanım, renge ek olarak simge ya da metin. (2b-2: ekranlarda; yalnız klavyeyle 1→5 ve indirme e2e testi f34b381 — `web/e2e/akis.spec.ts`)

## Paketleme

- Vite + vite-plugin-singlefile; tek HTML; hedef 5 MB altı; boyut ve Worker'ın hazır olma süresi her derlemede ölçülüp kaydedilir.
  - Not (2b-2): Worker'ın hazır olma süresini gösteren 2a ölçümü 2a deneme ekranıyla birlikte kaldırıldı (`#deneme`, "Hazır olma süresi"); ölçüm 2c'de geri geldi (Task 2, 0e4eebd): `web/e2e/olcum.spec.ts` her e2e koşusunda üç motorda ölçüp `web/test-results/olcumler/hazir-<motor>.json`a yazar. Boyut ölçümü `scripts/check-dist.mjs`'te sürüyor.
- Faz 0'ın `export` işlevi kaldırılır. (2a)
- 2a deneme ekranı (`#deneme`) ve ona bağlı dosyalar kaldırılır; güvenceleri (iptal gecikmesi ≤ 500 ms, iptalden sonra aynı sonuç, bayt eşitliği, dosya hataları, Türkçe dosya adı, ağ yasağı) beş ekranlı arayüzün e2e testlerine taşınır. (2b-2: testler f34b381, silme bu kontrol listesi güncellemesiyle aynı commit)

## Ertelenenlerden

- Aşırı uzun hücrelerin okuma sırasında yakalanması. (2a)
- Performans ölçümüne seyrek kategorikli yapılandırma.
- `docs/faz1a-ertelenenler.md` içindeki diğer Faz 2 maddeleri.

## Faz 2 kapısı

Durum, kanıt ve elle denetim listesi: `docs/faz2-kapi.md` (2c, Task 10).

- Playwright uçtan uca testleri `file://` ile Chromium, Firefox, WebKit'te.
- Elle denetim: Safari, Chrome ve Edge (mümkünse Windows'ta), Faz 0'daki kontrol listesi biçiminde.
- Tarayıcıda üretilen sonuç dosyası, aynı girdi ve config ile yerel çekirdeğin ürettiği dosyayla bayt bayt aynı. (2a'da yalnız aynı sayfada iki koşunun bayt eşitliği; yerel çekirdekle eşitlik 2c) **2c'de yapıldı (Task 4, 0948921, c6f44da):** `web/e2e/bayt-esitligi.spec.ts` üç senaryoyu iki saat diliminde arayüzden yürütür; indirilen dosyayı `crates/core/examples/yeniden_uret.rs` yerelde yeniden üretip karşılaştırır.

## Kararlar (proje sahibi, 11 Aralık 2026)

- Faz 2 üç alt plana bölünür: 2a WASM, Worker ve bağlamalar (riskli kısım önce); 2b arayüzün beş adımı; 2c paketleme ölçümleri, uçtan uca testler ve kapı. 2b ve 2c'den önce kısa bir Faz 2 tasarım konuşması yapılır.
- 2a'nın ilk görevlerinden biri WASM–Worker el sıkışmasının gerçek derlemeyle kurulmasıdır; o görev bitince Safari'de `file://` ile elle denetim yapılır (kapıyı beklemeden). Denetim adımları o zaman hazırlanır.
- **Komut kuyruğu (plan kararı):** kuyruk yalnızca "ready" öncesi komutlar içindir. Bir iş çalışırken yeni atama komutu kuyruğa alınmaz; arayüz düğmeyi devre dışı bırakır. İptal ayrı bir mesajdır ve adım aralarında işlenir.
- **2c bayt eşitliği testi:** oluşturulma zamanı Playwright'ın `page.clock` API'siyle sabitlenir; üretim koduna test kancası eklenmez.
