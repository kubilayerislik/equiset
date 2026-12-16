# Faz 2 çıkış kapısı

Tarih: 12 Aralık 2026 · Kaynak: `docs/superpowers/specs/2026-12-11-faz2-arayuz-design.md` §11 ve `docs/faz2-kontrol-listesi.md` · Dal: `faz2c` (2a, 2b-1 ve 2b-2 `main`'e birleşti: #4 `33339d1`, #5 `d501edd`, #6 `74f4d47`; 2c: #7 https://github.com/kubilayerislik/equiset/pull/7; CI kanıtı `d1e74a5` için PR koşusu https://github.com/kubilayerislik/equiset/actions/runs/48974632084 ve push koşusu https://github.com/kubilayerislik/equiset/actions/runs/48974627971)

Bu belge, tasarım §11'in dört kapı maddesinin ve kontrol listesinin ertelenenler ile kapı bölümlerinin her biri için durumu, kanıtı ve ilgili commit'leri kaydeder. Durum değerleri: **geçti**, **kaldı** ya da **bekliyor** (yalnızca proje sahibinin elle denetimi). Kanıt olarak gösterilen testlerin hepsi `pnpm ci:yerel` ve CI'da koşar (aksi belirtilmedikçe). Firefox sayıları ve CI bağlantıları PR'ın son yeşil koşusundan alınır; bu değerler `d1e74a5`'in PR CI koşusundan doldurulmuştur.

## Kapı tablosu

| # | Madde (§11) | Durum | Kanıt | Commit'ler |
| --- | --- | --- | --- | --- |
| 1 | Üç motorda (Chromium, Firefox, WebKit) `file://` ile uçtan uca testler yeşil | **geçti** | Motor başına 71 test (taban 71, `web/e2e/sayilar.json`; `scripts/olcum-ozeti.mjs --denetle` tabanın altına inmeyi, başarısız ve atlanan testi reddeder, koşullu `test.skip`/`fixme`/`only` statik testle yasak). Yerel koşu (12 Aralık 2026): Chromium 71 geçti, WebKit 71 geçti, 0 başarısız, 0 atlanan (toplam 142, 5,6 dk). CI (Linux, `ci` işi https://github.com/kubilayerislik/equiset/actions/runs/48974632084/job/150633058289): Chromium 71, Firefox 71, WebKit 71 geçti, 0 başarısız, 0 atlanan (toplam 213, 13,6 dk); `--denetle chromium firefox webkit` geçti. Firefox bu makinede başlamadığı için yalnızca CI'da koşar. Kapsam: beş ekranın mutlu yolu (`akis.spec.ts`), ayırıcı sorusu ve şablon içe aktarma (`bilgiler.spec.ts`, `dosya.spec.ts`), kurulum aşamasında iptal (`akis.spec.ts:163`), çekim aşamasında iptal ≤ 500 ms (`akis.spec.ts:121`), tekrar uyarısı (`gruplar.spec.ts:183`), geçmiş (`akis.spec.ts:271`, `sonuc.spec.ts:153`), tema düğmesi ve hareketi azalt (`akis.spec.ts:341`, `kontrast.spec.ts`), uyarılar (`uyarilar.spec.ts`), ağ yasağı (`ag-yasagi.spec.ts:7`), yalnız klavyeyle 1→5 (`akis.spec.ts:401`) | `f34b381`, `41a51db`, `5746c0d`, `f0d9042`, `f72b92c` |
| 2 | Tarayıcıda üretilen sonuç dosyası, aynı girdi ve yapılandırmayla yerel çekirdeğinkiyle bayt bayt aynı | **geçti** | `web/e2e/bayt-esitligi.spec.ts`: her saat diliminde (`Europe/Istanbul`, `America/New_York`) üç senaryo, test adı `<senaryo>: tarayıcının sonuç dosyası yerel çekirdekle bayt bayt aynı`: `ornek-kucuk, önerilen ayarlar`; `tabakali-600, İl birebir eşit (Az kişili seçenekler), Sıkı`; `eksik-veri, Gruplara alma`. Zaman `page.clock` ile sabit (üretim koduna kanca yok). Karşı taraf `crates/core/examples/yeniden_uret.rs` (kendi testleri `cargo test --workspace` içinde). Yerel: Chromium ve WebKit 12/12 `ayni`; SHA-256'lar motor ve saat diliminden bağımsız: ornek-kucuk `202196d4…486e1`, tabakali-600 `1dc3fa87f548…a6214af107d00`, eksik-veri `03c38908…be580`. tabakali-600'ün SHA-256'sı `59949f7` (kaydırılmış ortalama) ile değişti (eskisi `11447525…fe33`); ornek-kucuk ve eksik-veri değişmedi. Firefox (CI): 6/6 `ayni` (aynı `ci` işi). Altın yenilemeden sonra (`59949f7`) bu spec yeniden koşuldu ve geçti. Yerel çekirdek = wasm32 eşitliği (`wasm-esitlik` işi, yenilenmiş altın `1c-tabakali_600` wasm32 altında dahil), istatistik testleri (`--release --ignored`) ve R doğrulama koşusu CI'da koşar: wasm-esitlik geçti (https://github.com/kubilayerislik/equiset/actions/runs/48974632084/job/150633058035); istatistik geçti (https://github.com/kubilayerislik/equiset/actions/runs/48974632084/job/150633058332); doğrulama (R 4.6.1) geçti (https://github.com/kubilayerislik/equiset/actions/runs/48974632134/job/150633058256) | `0948921`, `c6f44da`, `59949f7` |
| 3 | Boyut bütçesi: tek HTML ≤ 5 MiB (4 MiB'tan sonra uyarı) | **geçti** | `equiset-v0.1.0.html` = 2.610.177 bayt = 2,49 MiB (uyarı eşiği 4 MiB, sınır 5 MiB); sürüm 0.2.0'dan sonra `equiset-v0.2.0.html` = 2.610.420 bayt yerelde, 2,49 MiB; v0.3.0: equiset-v0.3.0.html 2.673.905 bayt (2,55 MiB, yerel, `dbe41f4`); `scripts/check-dist.mjs` her derlemede denetler (5 MiB üstü hata, 4 MiB üstü uyarı) ve değer `scripts/olcum-ozeti.mjs` çıktısına ve CI özetine yazılır. Not: birim "MiB" (1 MiB = 1.048.576 bayt); 2c'de proje sahibi kararıyla MB yerine MiB. Derlenen HTML'de test kütüphanesi (axe) yok (arama sonucu 0) | `88d8f21`, `45ff488`, `e03c619` |
| 4 | Worker'ın hazır olma süresi her derlemede ölçülüp kaydedilir (eşik yok) | **geçti** | `web/e2e/olcum.spec.ts`: `Worker hazır olma süresi ölçülür ve kaydedilir` (5 açılış, ortanca; `web/test-results/olcumler/hazir-<motor>.json`; `performance` işaretleri `equiset-baslangic` ve `equiset-wasm-hazir`). Süre, `WasmIstemcisi` oluşturulduğu andan (Worker başlatıldıktan ve wasm baytları Worker'a devredildikten sonra) Worker'ın "hazir" iletisine kadar geçen aralığı kapsar; sayfa yükleme ve Worker başlatma süresi dahil değildir. Ortancalar (yerel, Apple M2): Chromium 5,5 ms, WebKit 34 ms (5'er ölçüm); CI (Linux): Chromium 27,6 ms, Firefox 55 ms, WebKit 68 ms. Eşik yoktur (proje sahibinin kararı: yalnız kaydedilir) | `0e4eebd`, `88d8f21`, `45ff488` |
| 5 | Kontrast: axe-core, her ekranda iki temada; ihlal yok | **geçti** (belirsiz düğümler elle denetimde) | `web/e2e/kontrast.spec.ts`: `kontrast: bütün kutulu ekranlar, açık tema`; `…, koyu tema, tema düğmesiyle`; `…, koyu tema, sistem ayarıyla ilk açılış` (her kipte 17 durum, motor başına 51). v0.3.0: her kipte 18 durum, motor başına 54; 0 ihlal; 30 belirsiz. `color-contrast` ihlali: Chromium 0, Firefox 0 (CI), WebKit 0. axe "incomplete" (belirsiz): motor başına 30 düğüm (Chromium 30, Firefox 30 (CI), WebKit 30), üç kipte aynı liste. Önceki koşularda görülen 24 ve 27, tohumlar sabitlenmeden (`f72b92c`) önceydi; tohumlar sabit olduğundan sayı artık oynamaz. Test belirsiz sayısıyla kırılmaz; düğümlerin tamamı aşağıdaki "Elle denetim: belirsiz düğümler" bölümünde listelidir ve elle denetim listesine girer. Metin dışı kontrast (anahtar, odak halkası, grafik işaretleri) axe kapsamında değildir; elle denetim listesindedir. Kod rengi düzeltmesi `462bf7f`. Tohumlar sabitlendi (dengeli 20261211, tekrar 20261213, uyarı 20261212), `f72b92c` içine girdi | `e03c619`, `f9cdf71`, `f72b92c`, `462bf7f` |
| 6 | Performans ölçümüne seyrek kategorikli yapılandırma (ertelenenlerden) | **geçti** | `docs/faz1-performans.md` "Faz 2c: seyrek kategorik": 1.000 kişi, 5 seyrek kategorik; "Diğer" kapalı K = 203 > 200 (`DEGISKEN_SAYISI_COK_FAZLA`, sınır aşıldı); "Diğer" açık K = 33: p_a = 0,05'te toplam 0,049 s (en kötü 0,066 s), p_a = 0,01'de 0,045 s (en kötü 0,048 s), Apple M2. Yanında e2e iptal girdisi önbelleği: `web/e2e/onbellek.test.ts` (birim), ardışık iki koşuda `cargo` çağrılmadı | `6d2edb0`, `cd78d1c`, `8724389` |
| 7 | Elle denetim: Safari, Chrome, Edge | **geçti** | Aşağıdaki "Elle denetim listesi": `equiset-v0.2.0.html` (`4046dd8`, SHA-256 `bb68f957…f00cea22`) ile bütün maddeler üç tarayıcıda geçti (proje sahibi, 13 Aralık 2026) | `22f39b1`, `4046dd8` |

Sonuç: yedi maddenin yedisi geçti (Firefox dahil, CI'da; elle denetim 13 Aralık 2026). Faz 2 kapısı karşılanmıştır.

## Kontrol listesi eşlemesi

`docs/faz2-kontrol-listesi.md` maddelerinin her biri ya bir kapı satırına ya elle denetim listesine ya da önceki alt planın kanıtına bağlıdır.

| Kontrol listesi maddesi | Nerede |
| --- | --- |
| WASM bir kez base64, Worker `initSync`, el sıkışma, kuyruk, allocator `new → step → finish`, iptal ≤ 500 ms (2a) | Satır 1 (`akis.spec.ts:121`, `akis.spec.ts:163`); 2a testleri `pnpm ci:yerel` birim adımında |
| Beş adım, ayırıcı seçimi, ayarlar, hata ve uyarı metinleri, sonuç ekranı, klavye (2b-2) | Satır 1 (`akis.spec.ts:401` klavyeyle tam akış) ve elle denetim listesi |
| Renge ek olarak simge ya da metin | Elle denetim listesi (axe bunu denetlemez; satır 5 yalnız renk kontrastını kapsar) |
| Vite + singlefile, 5 MB altı, boyut ve hazır olma süresi her derlemede | Satır 3 ve 4 |
| Faz 0 `export` kaldırıldı; `#deneme` kaldırıldı, güvenceler beş ekranlı arayüze taşındı | `kabuk.spec.ts:109` (kaldırılan `#deneme` adresi Dosya ekranını açar), `1045285`; güvenceler satır 1 |
| Aşırı uzun hücreler; seyrek kategorik ölçüm; `faz1a-ertelenenler.md` Faz 2 maddeleri | Satır 6 ve "2c'de kapatılanlar" aşağıda |
| Playwright `file://` üç motor | Satır 1 |
| Elle denetim: Safari, Chrome, Edge | Satır 7 |
| Tarayıcı = yerel bayt eşitliği | Satır 2 |

## 2c'de kapatılanlar (Task 9 raporuyla)

| Madde | Durum | Commit'ler |
| --- | --- | --- |
| Love ekseni etiketleri (en az mesafe, adımlar 0,1 / 0,2 / 0,5 / 1 / 2 / 5) | yapıldı | `5746c0d`, `f0d9042`, `f72b92c` |
| Worker hazır olma süresi | yapıldı | `0e4eebd` |
| Seyrek kategorik ölçüm; e2e girdi önbelleği | yapıldı | `6d2edb0`, `cd78d1c`, `8724389` |
| Sabit sayısal sütunda SS tam 0 (kaydırılmış ortalama) | yapıldı | `59949f7` |
| Gri kod kontrastı | yapıldı | `e03c619`, `f9cdf71`, `462bf7f` |
| Bayt eşitliği | yapıldı | `0948921`, `c6f44da` |
| Firefox 600 sn iptal testi CI süresi | ölçüldü, bölme gerekmedi (`ci` işi 14:16, 11:05, 13:41 dk; sınır 45 dk; test 1,3 dk / 58 sn / 1,2 dk) | `c664d33` |
| ArrowDown dalı yalnız Linux | yapıldı (CI günlüğünde üç koşuda geçti) | `c664d33` |

faz2c PR'ının `ci` işi süresi: 16 dk 40 sn (PR koşusu), 14 dk 27 sn (push koşusu); 45 dakikalık sınırın %70'inin (31,5 dk) altında, bölme gerekmez (`docs/faz1a-ertelenenler.md`'deki "PR koşusunda Task 10 bu satıra ekleyecek" kaydı bu satırla kapanır).

## `pnpm ci:yerel` sonucu (12 Aralık 2026, Apple M2, macOS; `E2E_PROJECTS="chromium webkit"`)

Komut çıkış kodu 0 ("Tüm adımlar geçti.").

| Adım | Sonuç |
| --- | --- |
| 1 fmt, 2 clippy, 3 clippy (`ts` özelliği), 4 cargo test (356 test geçti, 5 `#[ignore]`) | geçti |
| 5 istatistik testleri (`--release`, `--ignored`) ve T_IPTAL | geçti |
| 6 yerel = wasm32 (wasmtime) | **atlandı** (wasmtime bu makinede yok; CI `wasm-esitlik` işi koşar) |
| 7 çekirdek bağımlılık denetimi, 8 testdata yeniden üretimi (değişmedi), 9 üretilen TS tipleri güncel | geçti |
| 10 pnpm install, 11 build (HTML 2,49 MiB), 12 birim testleri (web 177/177, betikler 12/12), 13 tsc | geçti |
| 14 e2e (chromium webkit) | Chromium 71, WebKit 71 test geçti (142, 5,6 dk); `--denetle` tamam. **Firefox bu makinede başlamıyor** (Playwright'ın Firefox derlemesi, "Could not find profile folder"); kod hatası değil; CI'da üç tarayıcıyla koştu: 213 geçti (https://github.com/kubilayerislik/equiset/actions/runs/48974632084/job/150633058289) |

## Ölçüm tablosu, v0.3.0 (yerel, Chromium ve WebKit)

| Ölçüm | Chromium | Firefox | WebKit |
| --- | --- | --- | --- |
| Kontrast: denetlenen durum / ihlal / belirsiz | 54 / 0 / 30 | CI | 54 / 0 / 30 |
| e2e: geçen / başarısız / atlanan | 79 / 0 / 0 | CI | 79 / 0 / 0 |

## Ölçüm tablosu, v0.2.0 (`node scripts/olcum-ozeti.mjs`, yerel)

| Ölçüm | Chromium | Firefox | WebKit |
| --- | --- | --- | --- |
| HTML boyutu | 2,49 MiB (2.610.177 bayt; tek dosya, bütçe 4 / 5 MiB) | aynı dosya | aynı dosya |
| Worker hazır (ortanca, 5 ölçüm) | 5,5 ms (CI 27,6 ms) | 55 ms (CI) | 34 ms (CI 68 ms) |
| Kontrast: denetlenen durum / ihlal / belirsiz | 51 / 0 / 30 | 51 / 0 / 30 (CI) | 51 / 0 / 30 |
| e2e: geçen / başarısız / atlanan | 71 / 0 / 0 | 71 / 0 / 0 (CI) | 71 / 0 / 0 |

Firefox sütunu ve parantez içindeki değerler PR CI'ının (Linux) "Ölçüm özeti" adımından alınmıştır. CI'da derlenen HTML 2.608.712 bayt (2,49 MiB, durum: tamam).

## Elle denetim listesi (Safari, Chrome, Edge)

Faz 0 kontrol listesinin biçimidir (`docs/faz0-kontrol.md`). Denetlenen dosya: `equiset-v0.2.0.html`, SHA-256 `bb68f957ba54155da01f53fbd0ebb1e0fb459c10c3f1f4ee3b3cba73f00cea22`, `4046dd8`'in push koşusunun CI yapıtı (`equiset-yapit`): https://github.com/kubilayerislik/equiset/actions/runs/48984686575/artifacts/16621546933. Girdi dosyası `testdata/ornek-kucuk.xlsx`. Sonuç sütunları: `geçti` ya da `kaldı`. Durum (13 Aralık 2026, proje sahibi): **bütün maddeler üç tarayıcıda geçti**. Tarayıcı sürümü, işletim sistemi ve "Deneyen" hücrelerini proje sahibi doldurur.

Bu tablo v0.2.0 denetimidir; v0.3.0 denetimi aşağıda ayrı tablodadır.

**Edge notu:** Edge mümkünse Windows'ta denenir; Windows yoksa macOS'ta denenir ve bu satır Notlar'da belirtilir.

| Madde | Safari | Chrome | Edge | Not |
| --- | --- | --- | --- | --- |
| Tarayıcı sürümü |  |  |  |  |
| İşletim sistemi |  |  |  | Edge: Windows mümkünse; değilse macOS ve not düşülür |
| Deneyen |  |  |  |  |
| Tarih | 13.12.2026 | 13.12.2026 | 13.12.2026 |  |
| `file://` ile açılır (çift tıklama); "WASM hazır", beş adımlı arayüz görünür, konsolda CSP ihlali yok | geçti | geçti | geçti |  |
| Tema düğmesi: açık ve koyu geçişi çalışır; iki temada beş ekran okunur | geçti | geçti | geçti |  |
| **Tema seçimi yeniden açılışta hatırlanıyor mu** (sekmeyi kapatıp `file://` sayfasını yeniden aç; Safari `file://` için yerel depolamayı farklı ele alabilir, hatırlanmıyorsa sistem ayarıyla açılması da kabul edilir, ama sonuç Notlar'a yazılır) | geçti | geçti | geçti |  |
| Dosya seçme ve sürükleyip bırakma | geçti | geçti | geçti |  |
| Beş ekran yalnız klavyeyle (Tab, Enter, Boşluk, oklar) tamamlanır; odak görünür | geçti | geçti | geçti |  |
| Hareketi azalt (sistem ayarı açıkken geçişler ve dönen gösterge durağan) | geçti | geçti | geçti |  |
| İptal: kurulum aşamasında ve çekim aşamasında İptal çalışır, Gruplar'a dönülür, sonraki atama tamamlanır | geçti | geçti | geçti |  |
| **Excel indirilmeden ayrılırken uyarı çıkıyor mu** (sonuç indirilmeden sekmeyi kapat ya da yeniden yükle; her tarayıcıda bir kez) | geçti | geçti | geçti |  |
| **İndirilen dosya Excel'de hatasız açılıyor mu**: Atama sayfası (Korumalı Görünüm uyarısı beklenir; "Düzenlemeyi Etkinleştir" sonrası) | geçti | geçti | geçti |  |
| **İndirilen dosya Excel'de hatasız açılıyor mu**: Denge raporu sayfası | geçti | geçti | geçti |  |
| **İndirilen dosya Excel'de hatasız açılıyor mu**: Parametreler sayfası | geçti | geçti | geçti |  |
| İndirilen dosya adında Türkçe karakterler doğru görünür | geçti | geçti | geçti |  |
| Metin dışı kontrast: anahtar, odak halkası ve Love grafiği işaretleri iki temada seçilebilir (axe bunları denetlemez) | geçti | geçti | geçti |  |
| Belirsiz düğümler (aşağıdaki liste): Love grafiğindeki ▲ işaretleri (`--warning`) gri ±0,1 bandının üstünde ve dışında iki temada seçilebilir | geçti | geçti | geçti |  |
| Belirsiz düğümler: Love grafiğinde 8'den fazla seçenekli bilginin katlama oku ▸/▾ (`--link`) iki temada seçilebilir | geçti | geçti | geçti |  |

## v0.3.0 yayın öncesi elle denetim (Safari, Chrome, Edge)

Yayımlanacak dosyanın kendisiyle yapılır. Denetlenen dosya: `equiset-v0.3.0.html`, SHA-256 `afcc95d3fa6dd3478e8805066734c069e212c6c29dfbf772e79502b4bc68dc69`, `21c0f54`'ün push koşusunun CI yapıtı (`equiset-yapit`): https://github.com/kubilayerislik/equiset/actions/runs/49389431780/artifacts/16809417255. Durum (15 Aralık 2026, proje sahibi): **1–7. maddeler üç tarayıcıda geçti, sorun çıkmadı**. Edge mümkünse Windows'ta denenir; denendiği sistem proje sahibince Not sütununa yazılır.

| # | Madde | Safari | Chrome | Edge | Not |
| --- | --- | --- | --- | --- | --- |
| 1 | Önceki maddeler: `file://` ile açılış ve konsol temiz; tema seçimi yeniden açılışta hatırlanıyor; beş ekran ve geri düğmesi; iptal; Excel indirilmeden ayrılırken uyarı; indirilen dosya Excel'de hatasız açılıyor | geçti | geçti | geçti |  |
| 2 | Dosya adımı: örnek tablo görünüyor; "Örnek dosyayı indir" `file://` altında çalışıyor; örnek dosyayla akış Sonuç'a kadar tamamlanıyor | geçti | geçti | geçti |  |
| 3 | Gruplar adımı: "Denge hassasiyeti (pₐ)" 0,05 · 0,01 · 0,001; açıklama seçime göre değişiyor | geçti | geçti | geçti |  |
| 4 | APA tablosu: "Tabloyu kopyala" ile Word'e yapıştırınca biçim korunuyor (yatay çizgiler, italikler; koyu temada da); *p* ve SMD üç ondalık; dil seçimi çalışıyor | geçti | geçti | geçti |  |
| 5 | Excel'deki APA sayfaları: Not satırı kısa ve uzun hâlde (atanmayan kişi ve tabaka cümleleri birlikte) taşmadan görünüyor; hiçbir hücre kesilmiyor; Windows ve Mac Excel | geçti | geçti | geçti |  |
| 6 | Denge grafiği iki temada okunuyor; solda deney, sağda kontrol; başlık cümlesi Sonuç kartıyla aynı şeyi söylüyor | geçti | geçti | geçti |  |
| 7 | Grafiği eleştiren ekip arkadaşı yeni grafiğe bakınca grupların dengeli olup olmadığını anlıyor mu? | geçti | — | — |  |
| 8 | Denetlenen ve yayımlanan dosyanın SHA-256'sı aynı | geçti | — | — | Release'ten (https://github.com/kubilayerislik/equiset/releases/tag/v0.3.0) yeniden indirilen `equiset-v0.3.0.html`: SHA-256 `afcc95d3fa6dd3478e8805066734c069e212c6c29dfbf772e79502b4bc68dc69`; denetlenen dosyayla aynı (etiket `v0.3.0` = `fd1cfe7`, etiket CI yapıtı da aynı, 16 Aralık 2026) |
| — | Edge'in denendiği sistem ve sürüm | — | — | *(proje sahibi yazacak: işletim sistemi ve Edge sürümü)* |  |

### Elle denetim: belirsiz düğümler (axe "incomplete")

axe-core, grafikteki ▲ işaretlerinin gri ±0,1 bandının üstüne bindiği yerlerde arka planı kararlaştıramaz; bu yüzden aşağıdaki düğümleri "belirsiz" bırakır (ihlal sayılmaz, ama göz denetimi gerekir). Liste v0.3.0 grafiğine göredir (v0.2.0'daki `text[x="…%"]` ve `svg[…] > text` seçicileri artık yoktur; işaretler `span[data-smd="…"]` öğesidir). Yalnızca iki "Sonuç: ayrıntılı rapor açık" durumunda çıkar ve üç kipte (açık, koyu tema düğmesiyle, koyu sistem ayarıyla) aynıdır. Toplam: motor başına 30 (kip başına 10; Chromium 30, WebKit 30, yerel; Firefox CI'da). İki tür düğüm vardır, ikisi de Love grafiğindedir: (1) |SMD| ≥ 0,1 olan satırlardaki ▲ işaretleri, `span[data-smd="…"]` (`--warning`); (2) `button[aria-controls] > span[aria-hidden="true"]`, yani 8'den fazla seçenekli bilginin başlık düğmesindeki katlama oku ▸/▾ (`--link`; kip başına 1). Yeni "APA tablosu" durumu (v0.3.0) üç kipte de 0 belirsiz düğüm verdi. Düğüm seçicileri (`web/test-results/olcumler/kontrast-chromium.json`; WebKit'te aynı liste):

- **Sonuç: küçük fark, ayrıntılı rapor açık** (her kipte 4 düğüm, 3 kipte toplam 12; hepsi ▲): `span[data-smd="0.2789797128846858"]`, `span[data-smd="0.2455871402949693"]`, `span[data-smd="0.23249527748763876"]`, `span[data-smd="-0.11603549294988773"]`.
- **Sonuç: ayrıntılı rapor açık, uyarı listesi kodlarıyla** (her kipte 6 düğüm, 3 kipte toplam 18): ▲ işaretleri `span[data-smd="-0.25194082321798456"]` ve `[data-testid="love-satiri"]` altında `data-smd` değeri 0,7071…, 0,7071…, −0,7071…, −0,7071… olan dört öğe (satır 1, 2, 4 ve 8); ayrıca katlama oku `button[aria-controls="_r_1b_"] > span[aria-hidden="true"]`.

Elle bakılan: bu iki durumda (rapor açık) ▲ işaretleri (`--warning`) bandın üstünde ve dışında seçilebiliyor mu; katlama oku (`--link`) yanındaki bilgi adı kadar net mi. İki renk de paletin değişkenleridir (`--warning`: 5,6–9,4:1; `--link`: 3,9–5,1:1, proje sahibinin hesabı); v0.2.0 denetiminde üç tarayıcıda gözle onaylandı. `data-smd` değerleri ve `aria-controls` kimliği tohum ve sütunlar değişirse değişir; tohumlar sabit olduğundan sayı (30) ve liste her üç kipte ve her motorda aynıdır.

## 2c sırasında verilen kararlar

Kararların gerekçesi aşağıda satır içinde yazılıdır.

- **Bayt eşitliği, senaryo 2:** `tabakali-600` senaryosunda İl için "Ayrı tut" seçilir ve gruplar 50/50 yapılır; çünkü arayüzün ön seçili "Diğer" önerisi ve 300/300 gruplarla küçük tabaka oluşmuyor, "Az kişili seçenekler" birleşmesi (birleştirme yolu) kapsanmıyordu. Maliyet: yalnızca senaryo seçimi (`0948921`).
- **Love ekseni kademeleri ve geri dönüş:** adımlar 0,1 / 0,2 / 0,5 olmak üzere 1 / 2 / 5 kademeleriyle genişletildi (yalnız |SMD| > 2 olan uç eksenlerde devreye girer); adım üçten az etiket veriyorsa, aralık izin verdiğinde [−r, 0, r] etiketlerine geri dönülür (yalnızca "0" etiketli bir eksenin ölçeği olmaz) (`f0d9042`, `f72b92c`).
- **Kaydırılmış ortalama (proje sahibi, seçenek a):** denge raporundaki bütün betimleyici ortalamalar (`sayisal_ozet` çağıranları) kaydırılmış ortalamayla hesaplanır, sabit sütunda SS tam 0 olur; encode'daki ortalama doldurma ve atamayı besleyen hiçbir şey değişmedi. Altın `1c-tabakali_600` kasıtlı yenilendi (yalnız `Puan` satırında SMD ve p'nin son bitleri, ≤ 1e-14 göreli; xlsx SHA-256 değişti); yenilemeden önce bütün altınlarda Atama, M ve a'nın birebir aynı kaldığı doğrulandı. R betikleri ve beklenen JSON'lar değişmedi (`59949f7`).
- **Birim MiB:** boyut bütçesi ve özet MB yerine MiB ile (1 MiB = 1.048.576 bayt; uyarı 4, sınır 5 MiB) (`88d8f21`).
- **e2e test tabanı:** motor başına taban 71 (ölçülen sayı; önceki taban 70'ti); yeni test eklendiğinde taban büyütülür, sayı tabanın altına inemez, başarısız ya da atlanan test de reddedilir.
- **Kontrast tohumları:** `kontrast.spec.ts` içindeki dengeli (20261211), tekrar (20261213) ve uyarı (20261212) senaryolarının tohumları, hükmün tohuma bağlı değişmesi (flake) bulununca sabitlendi; bu değişiklik, iki uygulayıcının paralel çalışması yüzünden `f72b92c` commit'inin içine girdi (geçmiş korundu; PR gövdesinde belirtilecek).

## Açık kalanlar

Kapıyı engellemez (7. madde hariç); her biri sahibiyle yazılıdır.

1. **Elle denetim (madde 7):** geçti (13 Aralık 2026). Tarayıcı sürümü, işletim sistemi (Edge'in Windows'ta mı macOS'ta mı denendiği dahil) ve "Deneyen" hücreleri proje sahibince doldurulacak.
2. **CI bağlantıları ve Firefox sayıları:** dolduruldu (`docs: Faz 2 kapısı CI bağlantıları`; kaynak `d1e74a5`'in PR koşusu). Bu belge commit'i yalnızca belgeyi değiştirir; birleştirmeden önce CI yeniden yeşil olmalıdır.
3. **Yerel Firefox başlamıyor** ve **wasmtime bu makinede kurulu değil**: `ci:yerel` yalnızca bu iki adımda eksik kalır; CI'da ikisi de koşar.
4. **axe belirsiz düğümleri** (yukarıdaki liste): otomatik karar verilemez, elle denetim listesindedir.
5. **Metin dışı kontrast** (anahtar, odak halkası, grafik işaretleri): axe denetlemez; elle denetim listesindedir.
6. **Kılavuz:** `docs/kilavuz.md` §6.4, §6.5 ve §7 (kullanım adımları) hâlâ "Faz 1'de doldurulacak" metniyle duruyor; arayüz tamamlandığı için doldurulmalıdır (Faz 1 kapısından kalan madde).
7. **Tek yanlış etiketli commit:** kontrast tohumlarının sabitlenmesi `f72b92c` ("fix(web): Love ekseni tek "0" etiketiyle kalmaz") içine girdi; geçmiş yeniden yazılmadı.
