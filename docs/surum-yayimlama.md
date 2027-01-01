# Sürüm yayımlama kontrol listesi

v0.2.0 ve v0.3.0 yayımlanırken izlenen sıra. Her yeni sürümde maddeler sırayla işaretlenir; bir madde kalırsa sonrakilere geçilmez.

## Yayımlamadan önce

- [ ] Sürüm dalının PR'ında CI yeşil. `ci.yml`'de derleme işi (`ci`), tarayıcı başına üç `e2e` işi, `e2e-sayisi`,
  `istatistik` ve `wasm-esitlik` vardır; hepsi yeşil olmalıdır.
  - Yalnızca `docs/superpowers/**` değiştiren commit'lerde CI koşmaz. "Son koşu", CI'ın koştuğu son commit'in
    koşusudur.
  - Sınır: dalın açık bir PR'ı varken yalnızca belge değiştiren bir push yine `pull_request` koşusunu başlatır,
    çünkü PR'ın farkında kod da vardır.
- [ ] Yapıtla elle denetim: CI'ın koştuğu son commit'in koşusundan CI yapıtı (`equiset-yapit`) indirilir. Yapıt
  `e2e-sayisi` işinde, üç tarayıcının e2e'si ve sayı koruması geçtikten sonra yüklenir. `equiset-v<sürüm>.html`, `equiset-v<sürüm>-ucuncu-taraf-lisanslari.txt` ve `equiset-v<sürüm>-third-party-licenses.txt` dosyalarının SHA-256'ları ve koşunun bağlantısı kayda yazılır. Elle denetim bu HTML dosyasının kendisiyle Safari, Chrome ve Edge'de yapılır (v0.3.0 için `docs/faz2-kapi.md`, "v0.3.0 yayın öncesi elle denetim").

### Derleme üçüncü taraf bildiriminde durursa

Derleme, lisansı eksik ya da izinli listede olmayan paketi adıyla yazar ve durur. Bağımlılık ya da Rust sürümü değişince de durabilir:

- `kullanılmayan elle kayıt`: `web/lisanslar/elle.ts` içindeki kaydın gerekçesi yeni sürümde yeniden denetlenir; hâlâ gerekiyorsa sürümü güncellenir, gerekmiyorsa kayıt silinir.
- `Rust standart kitaplığı: araç zinciri …`: `web/lisanslar/bilesenler.ts` içindeki `STD` listesi, üstünde yazan komutla yeniden çıkarılır.
- `izinli listede değil`: lisansın MIT ile uyumu incelenmeden listeye eklenmez.

## Birleştirme ve etiket

- [ ] **HTML SHA zinciri** (proje sahibi, 20 Aralık 2026). `equiset-yapit`'teki HTML'in SHA-256'sı şu dört adımın
  her birinde okunur ve aynı olmalıdır:
  1. sürüm commit'i;
  2. kılavuz commit'i (görseller, `metinler.json`, PDF);
  3. main birleştirmesi;
  4. etiket.

  Farklıysa durulur ve proje sahibine bildirilir. Kılavuz dosyaları HTML derlemesine girmez; bu yüzden zincir
  boyunca SHA değişmemelidir.

- [ ] PR `main`'e birleştirme commit'iyle birleştirilir.
- [ ] Birleştirme commit'ine açıklamalı etiket konur: `git tag -a v<sürüm> -m "Equiset v<sürüm> — <kısa özet>"`, ardından `git push origin v<sürüm>`.
- [ ] Etiketin R doğrulaması (`dogrulama.yml`, `v*` etiketlerinde koşar) ve CI'ı yeşil.
- [ ] Etiketin CI yapıtındaki `equiset-v<sürüm>.html`, `equiset-v<sürüm>-ucuncu-taraf-lisanslari.txt` ve `equiset-v<sürüm>-third-party-licenses.txt` dosyalarının SHA-256'ları, elle denetlenen yapıttakilerle aynı.

## Release

- [ ] Taslak Release açılır: etiket `v<sürüm>`, elle denetlenen `equiset-v<sürüm>.html` (ve yapıttaki `.html.sha256`), aynı yapıttaki `equiset-v<sürüm>-ucuncu-taraf-lisanslari.txt` ve `equiset-v<sürüm>-third-party-licenses.txt`, sürüm notu (dosya listesinde iki lisans dosyası da yazar).
- [ ] Release yayımlanır.
- [ ] Yayımlanan `equiset-v<sürüm>.html` Release'ten yeniden indirilir (`gh release download v<sürüm> -p 'equiset-v<sürüm>.html' -D <geçici klasör>`); SHA-256'sı denetlenen dosyanınkiyle aynı. Sonuç kayda yazılır.
- [ ] İki üçüncü taraf lisans dosyası da Release'ten yeniden indirilir (`gh release download v<sürüm> -p 'equiset-v<sürüm>-ucuncu-taraf-lisanslari.txt' -p 'equiset-v<sürüm>-third-party-licenses.txt' -D <geçici klasör>`); `shasum -a 256` çıktıları kayıttaki SHA-256'larla aynı. Uygulamadaki "Lisanslar" penceresi arayüz diline göre aynı metni gösterir; bunu CI denetler (`web/e2e/lisanslar.spec.ts`).
- [ ] Kullanım kılavuzu yayımlanan dosyayla tutarlı: `metinler.json`'daki SHA, Release'teki SHA ile aynı.
  - **Sıra (v0.3.1'den beri).** Kılavuz Release'ten sonra değil, yayımdan önce, SHA zincirinin "kılavuz commit'i"
    adımında üretilir (yukarıda, "Birleştirme ve etiket"). Görseller sürüm commit'inin CI yapıtından alınır. Release'ten
    sonra yalnızca SHA'nın aynı olduğu denetlenir. Aşağıdaki adımlar kılavuz commit'inde yapılır.
  - Görseller ve `metinler.json`: `EQUISET_HTML=<sürüm commit'inin CI yapıtındaki dosya> pnpm kilavuz:gorseller`; kılavuzun ilk iki satırı, `web/kilavuz/html.ts` içindeki `YAYIMLANAN_SHA256` ve `KILAVUZ_SURUMU`, `web/kilavuz/kilavuz.test.ts` içindeki `SHA` yeni sürüme göre güncellenir; kılavuzun metni yeni sürümün ekranlarına göre gözden geçirilir; `pnpm test:unit` yeşil.
  - Dizginin sürüme bağlı değerleri de güncellenir:
    - `web/kilavuz/typst.ts` içindeki `BASKI_TARIHI` (tarihin tek kaynağı: kapak ve künyedeki ay ve yıl, künyedeki "Bu baskı" satırı ve PDF'in belge tarihi bundan türer) ile `web/kilavuz/typst.test.ts` içinde beklenen tarihler;
    - `web/kilavuz/typst.test.ts` içindeki sabit `0.3.0` değerleri (`SECENEK`, `YONTEM` ve beklenen çıktılar) ile `web/kilavuz/html.test.ts` içindeki sürüm. CI yalnızca `KILAVUZ_SURUMU` etiketini getirir; eski sürümde kalan test CI'da etiketi bulamaz.
  - PDF: `pnpm kilavuz:pdf` (`web/dist-kilavuz/equiset-kullanim-kilavuzu-v<sürüm>.pdf`); PDF Release'e eklenir, SHA-256'sı sürüm notuna yazılır.
  - İngilizce kılavuz (v0.4.0'dan beri; Görev 16): görseller ve `texts.json` `EQUISET_KILAVUZ_DIL=en EQUISET_HTML=<aynı dosya> pnpm kilavuz:gorseller` (İngilizce arayüz ve `equiset-sample.xlsx`; çıktı `docs/user-guide/images/`), PDF `pnpm kilavuz:pdf en` (`web/dist-kilavuz/equiset-user-guide-v<sürüm>.pdf`). `docs/user-guide.md`'nin ilk satırı Türkçe kılavuzunkiyle aynı sürüm ve SHA'yı taşır. Yayımdan önceki taslaklarda SHA bir yer tutucudur (yerel aday derleme; ilk satırda ` yer_tutucu`, `web/kilavuz/html.ts`'te `SHA_YER_TUTUCU = true`); kılavuz commit'inde CI yapıtının SHA'sı yazılır, işaret iki dosyada da kalkar ve `SHA_YER_TUTUCU` `false` olur; iki PDF de Release'e eklenir, ikisinin SHA-256'sı sürüm notuna yazılır. Yöntem kılavuzunun İngilizcesi `docs/guide.md`'dir; İngilizce kılavuzun bağlantıları onun başlıklarına gider. `pnpm test:unit` iki dilin denetimlerini birlikte koşar.
- [ ] Kılavuz bir sürüm içinde yeniden basılırsa künyedeki baskı tarihi güncellenir, Release'teki PDF değiştirilir ve katılımcılara bildirilir. Baskı tarihi: `web/kilavuz/typst.ts` içindeki `BASKI_TARIHI`.

## Sonra

- [ ] Birleşen dal yerelde ve GitHub'da silinir (yalnızca `main`'e tamamen birleşmişse).
- [ ] Ana çalışma klasöründe ve açık çalışma klasörlerinde, çalışan bir derleme ya da test yokken `cargo clean`
  yapılır; kazanılan alan kayda yazılır. Cargo her derleme varyantını `target/` altında ayrı tutar ve eskilerini
  silmez (v0.4.0'dan sonra ana klasörde 25,5 GB, `../equiset-v050`'de 9,6 GB birikmişti).
