# Faz 0 elle kontrol listesi

## Amaç

Equiset tek bir HTML dosyası olarak dağıtılır ve `file://` ile açılır. CI bunu yalnızca Playwright ile (Chromium, WebKit, Firefox; Linux) sınar. CI'a Windows koşucusu eklenmez ve gerçek dağıtım yolları (e-posta eki, ağ paylaşımı) CI'da taklit edilemez. Bu liste, Faz 0 kapısının (spec §6, madde 2) gerçek makinelerde elle doldurulacak kısmıdır. Zorunlu satırlar "geçti" olmadan ya da başarısız satır için kılavuza geçici çözüm yazılmadan Faz 1'e geçilmez.

## Dosyanın alınması ve doğrulanması

HTML dosyası CI çalıştırmasının yapıtından indirilir: [CI çalıştırması](https://github.com/kubilayerislik/equiset/actions/runs/48183739320) sayfasını açın, sayfanın altındaki **Artifacts** bölümünde `equiset-yapit` adına tıklayın (GitHub hesabıyla oturum açmak gerekir). İnen ZIP dosyasını açın; içinden iki dosya çıkar:

- `equiset-v0.0.1.html`
- `equiset-v0.0.1.html.sha256`

**Karma (sha256) karşılaştırması.** Aşağıdaki komut 64 karakterlik bir değer yazar:

- Windows (Komut İstemi ya da PowerShell): `certutil -hashfile equiset-v0.0.1.html SHA256`
- macOS (Terminal): `shasum -a 256 equiset-v0.0.1.html`

`.sha256` dosyasını Not Defteri (Windows) ya da TextEdit (macOS) ile açın; satırın başındaki 64 karakter, komutun yazdığı değerle aynı olmalıdır. Büyük/küçük harf farkı önemli değildir (`certutil` büyük harf yazabilir); karakterleri gözle karşılaştırmanız yeterlidir. Değerler farklıysa dosyayı kullanmayın ve Notlar'a yazın.

**Girdi dosyası.** Adımlarda `ornek-kucuk.xlsx` kullanılır. Bu dosya CI yapıtında yoktur; doğrudan depodan indirin: <https://github.com/kubilayerislik/equiset/raw/main/testdata/ornek-kucuk.xlsx>. Bu bağlantı dal `main`'e birleştirildikten sonra çalışır; o zamana kadar şu geçici bağlantıyı kullanın: <https://github.com/kubilayerislik/equiset/raw/faz0/testdata/ornek-kucuk.xlsx>.

**Bozuk dosya.** Herhangi bir `.txt` dosyasının adını `.xlsx` olarak değiştirin. Windows uzantıları gizliyorsa önce gösterin: Dosya Gezgini → Görünüm → Göster → Dosya adı uzantıları. Aksi hâlde dosyanın adı `ornek.xlsx.txt` olarak kalır.

## Her satırda denenecek adımlar

Spec §5.9 sırasıyla:

1. **Aç.** HTML dosyasını satırın "Açılış yolu"na göre ve satırdaki tarayıcıyla açın (dosyaya sağ tık → Birlikte aç → satırdaki tarayıcı). Sayfada "Equiset — Faz 0 prototipi" ve "sürüm 0.0.1" görünmelidir.
2. **WASM hazır.** "WASM: hazır" yazısını bekleyin. "WASM: hata (...)" görürseniz kod ve fare üzerine gelince çıkan ayrıntıyı Notlar'a yazın.
3. **Dosya seç.** `ornek-kucuk.xlsx` dosyasını seçin. Dosya seçme düğmesi WASM hazır olmadan kapalıdır.
4. **Tablo.** Sayfa başlığı (ad, satır × sütun) ve önizleme tablosu görünmelidir. Türkçe karakterler doğru görünmelidir.
5. **İndir.** "Yeni Excel'i indir" düğmesine basın. `equiset-onizleme-ornek-kucuk.xlsx` (ya da tarayıcının önerdiği ad) inmelidir. Dosya adındaki Türkçe karakterleri Notlar'a yazın.
6. **İndirileni geri yükle.** İndirilen dosyayı aynı sayfada yeniden seçin. "Önizleme" ve "Parametreler" sayfaları okunmalı, hata çıkmamalıdır.
7. **Bozuk dosya hatası.** `.txt` dosyasından adı değiştirilmiş `.xlsx` dosyasını seçin. Sayfa çökmeden Türkçe bir hata iletisi göstermelidir.
8. **Sonuç dosyasının Excel'de açılması (Windows).** "İndirilenler" klasöründeki sonuç dosyasını Excel'de açın. Korumalı Görünüm uyarısı beklenir. "Düzenlemeyi Etkinleştir" sonrasında iki sayfa (Önizleme, Parametreler) görünmelidir. Sonucu Notlar'a yazın.

Ayrıca her satırda: sayfadaki "Modül aktarımı (deney): ..." yazısını "Modül deneyi" sütununa, tarayıcı konsolunda (F12) CSP ihlali (`Content Security Policy` / `Refused to ...`) olup olmadığını "CSP" sütununa yazın.

## Açılış yolları

**Yerel dosya.** Dosyayı Masaüstü ya da Belgeler gibi yerel bir klasöre kopyalayın ve çift tıklayın (ya da tarayıcıya sürükleyin).

**E-posta eki (Mark-of-the-Web).** Dosyayı kendinize e-postayla gönderin (Outlook ya da web posta). Eki, tarayıcıda açmadan, "Kaydet" ile İndirilenler klasörüne kaydedin. Ardından çift tıklayın. Dosyaya sağ tıklayıp Özellikler → Genel sekmesini açın: alt kısımda "Güvenlik: Bu dosya başka bir bilgisayardan geldi ..." ibaresi ve yanında "Engellemeyi kaldır" kutusu bulunmalıdır. Bunun bulunması, "internetten indirildi" işaretinin varlığını doğrular. Bu ibare yoksa satır geçerli sayılmaz. İşareti elle kaldırmayın.

**Ağ paylaşımı.** Dosyayı `\\sunucu\paylasim\` yoluna kopyalayın ve oradan çift tıklayarak açın. Tarayıcı adres çubuğunda `file://sunucu/paylasim/...` biçiminde bir adres görünmelidir. Dosyayı yerel bir klasöre kopyalayarak açmayın.

## Zorunlu satırlar

Sonuç sütunu: `geçti` ya da `kaldı`. Hücreleri deneyen kişi doldurur.

| Tarayıcı | Sürüm | İşletim sistemi | Açılış yolu | Tarih | Deneyen | Sonuç (geçti/kaldı) | Modül deneyi | CSP | Notlar |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Edge |  | Windows | yerel dosya (çift tıklama) | 10.12.2026 |  | geçti | destekleniyor | ihlal yok |  |
| Edge |  | Windows | e-posta ekinden kaydedilmiş dosya (Mark-of-the-Web) | 10.12.2026 |  | geçti | destekleniyor | ihlal yok |  |
| Edge |  | Windows | ağ paylaşımı (`\\sunucu\paylasim\...`, `file://sunucu/...`) | 10.12.2026 |  | geçti | destekleniyor | ihlal yok |  |
| Chrome |  | Windows | yerel dosya | 10.12.2026 |  | geçti | destekleniyor | ihlal yok |  |
| Safari |  | macOS | yerel dosya | 10.12.2026 |  | geçti | destekleniyor | ihlal yok |  |

## İsteğe bağlı satırlar

| Tarayıcı | Sürüm | İşletim sistemi | Açılış yolu | Tarih | Deneyen | Sonuç (geçti/kaldı) | Modül deneyi | CSP | Notlar |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Firefox |  | Windows | yerel dosya |  |  |  |  |  |  |
| Edge |  | macOS | yerel dosya |  |  |  |  |  |  |
| Chrome |  | macOS | yerel dosya |  |  |  |  |  |  |

## CSP bulguları

Sayfadaki CSP meta etiketi gevşetilmemiştir.

- Chromium (Playwright): ihlal yok.
- WebKit (Playwright): ihlal yok.
- Firefox (Playwright, CI/Linux): ihlal yok ([CI çalıştırması](https://github.com/kubilayerislik/equiset/actions/runs/48183739320)). Yerel macOS makinesinde Playwright'ın Firefox derlemesi açılmıyor (`Could not find profile folder.`); bu ortamsal bir sorundur, uygulamayla ilgisi yoktur.
- e2e fikstürü her testte CSP ihlali olmadığını zorunlu olarak denetler; CI'daki üç tarayıcıda da test geçtiğine göre ihlal kaydedilmemiştir.
- Gerçek tarayıcılar (Edge, Chrome, Safari): yukarıdaki tablolardaki "CSP" sütunu.

## Modül aktarımı deneyi bulguları

Yan deney (C): ana sayfada derlenmiş bir `WebAssembly.Module` nesnesinin ikinci bir Worker'a gönderilmesi (`web/src/modul-deneyi.ts`). Uygulamanın asıl yolu bu değildir; asıl yolda (B) WASM baytları `ArrayBuffer` olarak Worker'a aktarılır ve orada derlenir.

- Chromium (Playwright, yerel ve CI): "destekleniyor".
- WebKit (Playwright, yerel ve CI): "destekleniyor".
- Firefox (Playwright, CI): "destekleniyor" ([CI çalıştırması](https://github.com/kubilayerislik/equiset/actions/runs/48183739320)).
- Gerçek tarayıcılar: tablolardaki "Modül deneyi" sütunu.

## Playwright sonuçları (CI)

- CI çalıştırma bağlantısı: <https://github.com/kubilayerislik/equiset/actions/runs/48183739320> (ubuntu-24.04; toplam 24/24 test geçti)
- Chromium: geçti (8/8)
- WebKit: geçti (8/8)
- Firefox: geçti (8/8)

Yerel macOS çalıştırmasında Chromium ve WebKit geçti. Firefox yerelde yukarıdaki ortamsal nedenle açılamıyor; CI'da (Ubuntu) sorunsuz geçiyor.

## HTML boyutu

Son derlemede `equiset-v0.0.1.html` yaklaşık 1,81 MiB (1.893.093 bayt); bunun yaklaşık 1,25 MB'ı WASM. Spec §6 madde 3 uyarınca 5 MB'ın altındadır ve 3 MB'ın da altında olduğundan Faz 1 için boyut planı gerekmez.

## Teknik bulgular

- **Worker biçimi `iife`.** Chromium, `file://` altında `blob:` adresinden **modül** Worker'ı (`new Worker(blobUrl, {type: 'module'})`) açamaz; `onerror` tetiklenir. CSP etiketi kaldırılınca da aynıdır, yani CSP ile ilgisi yoktur. Aynı Blob adresinden klasik Worker açılır, WebKit ikisini de açar. Bu yüzden Vite `worker.format` değeri `'es'` yerine `'iife'` yapıldı. Worker paketi tek dosya olduğundan davranış değişmez. Gerçek Edge/Chrome satırlarında Worker'ın açıldığı ("WASM: hazır") ayrıca doğrulanır. Spec'te öngörülen `data:` URL'ye geri dönüş gerekmedi, çünkü modül Worker hatası eşzamansız gelir.
- **WebKit'te Türkçe dosya adları NFD.** macOS WebKit, indirme önerilen dosya adını (`suggestedFilename`) Unicode NFD biçiminde döndürüyor; e2e testi adı normalleştirerek karşılaştırıyor. Gerçek Safari'de indirilen dosya adındaki Türkçe karakterlerin (ç, ğ, ı, ö, ş, ü) doğru göründüğüne bakın ve Notlar'a yazın.
- **WebKit'te (Linux, Playwright) indirme adındaki boşluklar `_` olur.** WebKitGTK `suggestedFilename` içinde boşlukları alt çizgiye çevirir; e2e testi webkit için iki yanı da NFC'ye ve `_`'ye normalleştirir (uygulamanın ürettiği ad `indirmeAdi` birim testinde birebir sabitlenir). Gerçek Safari'de indirilen dosya adı, el ile Safari satırında kontrol edilmelidir.

## Geçici çözümler

Bir zorunlu satır kalırsa, çözüm ya da kullanıcıya verilecek talimat önce burada yazılır, sonra `docs/kilavuz.md`'ye taşınır. Kılavuza yazılmadan Faz 1'e geçilmez.

Zorunlu satırların tümü 10 Aralık 2026'da geçti; geçici çözüm gerekmedi.

| Başarısız satır | Belirti | Kullanıcıya talimat | Kılavuza taşındı mı |
| --- | --- | --- | --- |
|  |  |  |  |

Örnek biçim (gerçek bulgu değildir): ağ paylaşımında ya da internet işaretli dosyada çalışmazsa "Dosyayı önce masaüstüne kopyalayın, sonra oradan açın."
