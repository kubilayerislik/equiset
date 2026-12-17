# Kullanım kılavuzundaki yöntem kılavuzu göndermeleri (elle denetim)

Hedef: `v0.3.0:docs/kilavuz.md`. Her gönderme elle okundu: gönderilen bölüm cümlenin konusunu anlatıyor mu?
Çapalar GitHub başlık kimliği kuralıyla üretilir; `web/kilavuz/yontem.test.ts` her çapanın v0.3.0
başlıklarında bulunduğunu denetler.

| Yer ve cümle | Hedef bölüm | Gerekçe |
| --- | --- | --- |
| Giriş: "Onlar için yöntem kılavuzuna bakın" | (çapasız) yöntem kılavuzunun tamamı | Genel gönderme; belirli bir bölüm anlatılmıyor. |
| Giriş: "… `docs/kilavuz.md` dosyasındadır (GitHub adresi)" | (bağlantı yok) | Adres künyeye taşındı; cümlenin geri kalanı aynı. |
| 4.2: "Programın türü nasıl tahmin ettiği yöntem kılavuzunda anlatılır" | **kaldırıldı** | **Uyuşmuyordu:** v0.3.0 yöntem kılavuzunda tür önerisi anlatılmıyor. Cümle onaylı kural metniyle değişti (suggest.rs ile doğrulandı); v031-istekler.md §5.1'e not düşüldü. |
| 4.3: "Bunların ayrıntısı için bkz. …" (birebir eşit dağıtım) | §2.6 Tabakalama ve orantılı paylaştırma | Orantılı paylaştırma, en büyük kalan yöntemi ve küçük tabakaların birleştirilmesi 2.6'da. Doğru. |
| 5.1 ①: "Ayrıntı: …" (denge hassasiyeti, p değerleriyle karıştırmayın) | §3 p_a seçimi | Seçenekler, denge ile süre ödünleşimi ve varsayılan 3'te. Doğru (tanım 2.5'te; ayar ayrıntısı 3). |
| 5.1 ②: "Hangisinin ne zaman uygun olduğu yöntem kılavuzunda anlatılır" | §4 Eksik veri yöntemleri | 4.1–4.2 iki yöntemin sonuçlarını, 4.3 "Hangisi ne zaman?" sorusunu anlatır. Doğru. |
| 6.3: "Bunu yapmak, rastgele atamanın sağladığı güvenceyi bozar (ayrıntı: …)" | §5.1 Kural ve gerekçesi | "Bir kez çalıştır" kuralı ve gerekçesi (seçim yanlılığı, geçersiz çıkarım). Doğru. |
| 6.4: "Grafiğin ayrıntılı okunuşu: …" | §6.7 Denge grafiğini okumak | Grafiğin bütün öğeleri 6.7'de. Doğru. |
| 6.5: "Dengeyi SMD sütununa bakarak değerlendirin. Ayrıntı: …" | §2.7 SMD ve 0,1 eşiği; §2.8 p-değerinin ikincil rolü; §6.2 Denge raporu sayfası | **Uyuşmuyordu (6.6):** 6.6 APA tablosunun biçimini anlatır, p'nin betimleyici olduğunu değil. "p-değerleri betimleyicidir, denge için SMD'ye bakın" uyarısı 6.2'de. 6.6 → 6.2 yapıldı; 2.7 ve 2.8 doğru. |
| 6.6 Teknik özet: "Hepsinin anlamı …" (M, eşik a, pₐ, çekim, r, "nominal") | M ve r §2.3; eşik a §2.4; pₐ §2.5; çekim §2.2; "nominal" §6.2 | **Uyuşmuyordu:** eski cümle "2. ve 6.2. bölümlerindedir" diyor, tek bağlantı veriyordu; PDF'te yalnızca 6.2 (Denge raporu sayfası) görünüyordu. M (2.3), r = rank(V) (2.3), a (2.4), pₐ (2.5), çekim (2.2) ayrı bağlandı. "nominal" 6.2'de ("p_a nominaldir: χ² yaklaşımına dayanır …") anlatılır; 6.3'teki not daha kısa. |
| 7: "Sayfaların ayrıntılı anlatımı: …" | §6 Sonuç dosyası ve Parametreler sayfası | Beş sayfanın ayrıntısı 6.1–6.6'da. Doğru. |
| Sözlük, Birebir eşit dağıtım: "Yöntem kılavuzunda "tabakalama" adıyla geçer." | (bağlantı yok) | Ad bilgisi; doğru (2.6 ve 1. bölüm "tabakalama" der). Değiştirilmedi. |
