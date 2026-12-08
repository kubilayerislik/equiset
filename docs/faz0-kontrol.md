# Faz 0 elle kontrol listesi

## Amaç

Equiset tek bir HTML dosyası olarak dağıtılır ve `file://` ile açılır. CI bunu yalnızca Playwright ile (Chromium, WebKit, Firefox; Linux) sınar. CI'a Windows koşucusu eklenmez ve gerçek dağıtım yolları (e-posta eki, ağ paylaşımı) CI'da taklit edilemez. Bu liste, Faz 0 kapısının (spec §6, madde 2) gerçek makinelerde elle doldurulacak kısmıdır. Zorunlu satırlar "geçti" olmadan ya da başarısız satır için kılavuza geçici çözüm yazılmadan Faz 1'e geçilmez.

## Dosyanın alınması ve doğrulanması

CI yapıtından iki dosya indirilir. Bağlantı Görev 9'dan sonra eklenecektir.

- `equiset-v0.0.1.html`
- `equiset-v0.0.1.html.sha256`

Karma değeri `.sha256` dosyasındaki değerle aynı olmalıdır.

- Windows (Komut İstemi ya da PowerShell): `certutil -hashfile equiset-v0.0.1.html SHA256`
- macOS (Terminal): `shasum -a 256 equiset-v0.0.1.html`

Adımlarda kullanılacak girdi dosyası: `testdata/ornek-kucuk.xlsx` (depodan ya da CI yapıtından alınır). Bozuk dosya adımı için herhangi bir `.txt` dosyasının adını `.xlsx` olarak değiştirin.

## Her satırda denenecek adımlar

Spec §5.9 sırasıyla:

1. **Aç.** HTML dosyasını satırın "Açılış yolu"na göre açın. Sayfada "Equiset — Faz 0 prototipi" ve "sürüm 0.0.1" görünmelidir.
2. **WASM hazır.** "WASM: hazır" yazısını bekleyin. "WASM: hata (...)" görürseniz kod ve fare üzerine gelince çıkan ayrıntıyı Notlar'a yazın.
- **WebKit'te (Linux, Playwright) indirme adındaki boşluklar `_` olur.** WebKitGTK `suggestedFilename` içinde boşlukları alt çizgiye çevirir; e2e testi webkit için iki yanı da NFC'ye ve `_`'ye normalleştirir (uygulamanın ürettiği ad `indirmeAdi` birim testinde birebir sabitlenir). Gerçek Safari'de indirilen dosya adı, el ile Safari satırında kontrol edilmelidir.
3. **Dosya seç.** `ornek-kucuk.xlsx` dosyasını seçin. Dosya seçme düğmesi WASM hazır olmadan kapalıdır.
4. **Tablo.** Sayfa başlığı (ad, satır × sütun) ve önizleme tablosu görünmelidir. Türkçe karakterler doğru görünmelidir.
5. **İndir.** "Yeni Excel'i indir" düğmesine basın. `equiset-onizleme-ornek-kucuk.xlsx` (ya da tarayıcının önerdiği ad) inmelidir. Dosya adındaki Türkçe karakterleri Notlar'a yazın.
6. **İndirileni geri yükle.** İndirilen dosyayı aynı sayfada yeniden seçin. "Önizleme" ve "Parametreler" sayfaları okunmalı, hata çıkmamalıdır.
7. **Bozuk dosya hatası.** `.txt` dosyasından adı değiştirilmiş `.xlsx` dosyasını seçin. Sayfa çökmeden Türkçe bir hata iletisi göstermelidir.
8. **Sonuç dosyasının Excel'de açılması (Windows).** "İndirilenler" klasöründeki sonuç dosyasını Excel'de açın. Korumalı Görünüm uyarısı beklenir. "Düzenlemeyi Etkinleştir" sonrasında iki sayfa (Önizleme, Parametreler) görünmelidir. Sonucu Notlar'a yazın.

Ayrıca her satırda: sayfadaki "Modül aktarımı (deney): ..." yazısını "Modül deneyi" sütununa, tarayıcı konsolunda (F12) CSP ihlali (`Content Security Policy` / `Refused to ...`) olup olmadığını "CSP" sütununa yazın.

## Açılış yolları

**Yerel dosya.** Dosyayı Masaüstü ya da Belgeler gibi yerel bir klasöre kopyalayın ve çift tıklayın (ya da tarayıcıya sürükleyin).

**E-posta eki (Mark-of-the-Web).** Dosyayı kendinize e-postayla gönderin (Outlook ya da web posta). Eki, tarayıcıda açmadan, "Kaydet" ile İndirilenler klasörüne kaydedin. Ardından çift tıklayın. Dosyanın Özellikler penceresinde altta "Güvenlik: Bu dosya başka bir bilgisayardan geldi ..." (Engellemeyi kaldır) ibaresinin bulunması, "internetten indirildi" işaretinin varlığını doğrular. Bu ibare yoksa satır geçerli sayılmaz. İşareti elle kaldırmayın.

**Ağ paylaşımı.** Dosyayı `\\sunucu\paylasim\` yoluna kopyalayın ve oradan çift tıklayarak açın. Tarayıcı adres çubuğunda `file://sunucu/paylasim/...` biçiminde bir adres görünmelidir. Dosyayı yerel bir klasöre kopyalayarak açmayın.

## Zorunlu satırlar

Sonuç sütunu: `geçti` ya da `kaldı`. Hücreleri deneyen kişi doldurur.

| Tarayıcı | Sürüm | İşletim sistemi | Açılış yolu | Tarih | Deneyen | Sonuç (geçti/kaldı) | Modül deneyi | CSP | Notlar |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Edge |  | Windows | yerel dosya (çift tıklama) |  |  |  |  |  |  |
| Edge |  | Windows | e-posta ekinden kaydedilmiş dosya (Mark-of-the-Web) |  |  |  |  |  |  |
| Edge |  | Windows | ağ paylaşımı (`\\sunucu\paylasim\...`, `file://sunucu/...`) |  |  |  |  |  |  |
| Chrome |  | Windows | yerel dosya |  |  |  |  |  |  |
| Safari |  | macOS | yerel dosya |  |  |  |  |  |  |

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
- Firefox: yerel makinede ölçülemedi. Playwright'ın Firefox derlemesi bu macOS sürümünde açılmıyor (`Could not find profile folder.`); ortamsal bir sorundur, uygulamayla ilgisi yoktur. Sonuç CI'dan doldurulacak: (Görev 9'dan sonra doldurulacak)
- Gerçek tarayıcılar (Edge, Chrome, Safari): yukarıdaki tablolardaki "CSP" sütunu.

## Modül aktarımı deneyi bulguları

Yan deney (C): ArrayBuffer'ın Worker'a transfer edilmesi.

- Chromium (Playwright): "destekleniyor".
- WebKit (Playwright): "destekleniyor".
- Firefox: yerel makinede ölçülemedi. (Görev 9'dan sonra doldurulacak)
- Gerçek tarayıcılar: tablolardaki "Modül deneyi" sütunu.

## Playwright sonuçları (CI)

- CI çalıştırma bağlantısı: (Görev 9'dan sonra doldurulacak)
- Chromium: (Görev 9'dan sonra doldurulacak)
- WebKit: (Görev 9'dan sonra doldurulacak)
- Firefox: (Görev 9'dan sonra doldurulacak)

Yerel çalıştırmada Chromium ve WebKit geçti; Firefox yukarıdaki nedenle çalıştırılamadı.

## HTML boyutu

Son derlemede `equiset-v0.0.1.html` yaklaşık 1,80 MB (1.890.574 bayt); bunun yaklaşık 1,25 MB'ı WASM. Spec §6 madde 3 uyarınca 5 MB'ın altındadır ve 3 MB'ın da altında olduğundan Faz 1 için boyut planı gerekmez.

## Teknik bulgular

- **Worker biçimi `iife`.** Chromium, `file://` altında `blob:` adresinden **modül** Worker'ı (`new Worker(blobUrl, {type: 'module'})`) açamaz; `onerror` tetiklenir. CSP etiketi kaldırılınca da aynıdır, yani CSP ile ilgisi yoktur. Aynı Blob adresinden klasik Worker açılır, WebKit ikisini de açar. Bu yüzden Vite `worker.format` değeri `'es'` yerine `'iife'` yapıldı. Worker paketi tek dosya olduğundan davranış değişmez. Gerçek Edge/Chrome satırlarında Worker'ın açıldığı ("WASM: hazır") ayrıca doğrulanır. Spec'teki `data:` URL'ye geri düşüş beklentisi gerçekleşmedi, çünkü modül Worker hatası eşzamansız gelir.
- **WebKit'te Türkçe dosya adları NFD.** macOS WebKit, indirme önerilen dosya adını (`suggestedFilename`) Unicode NFD biçiminde döndürüyor; e2e testi adı normalleştirerek karşılaştırıyor. Gerçek Safari'de indirilen dosya adındaki Türkçe karakterlerin (ç, ğ, ı, ö, ş, ü) doğru göründüğüne bakın ve Notlar'a yazın.

## Geçici çözümler

Bir zorunlu satır kalırsa, çözüm ya da kullanıcıya verilecek talimat önce burada yazılır, sonra `docs/kilavuz.md`'ye taşınır. Kılavuza yazılmadan Faz 1'e geçilmez.

| Başarısız satır | Belirti | Kullanıcıya talimat | Kılavuza taşındı mı |
| --- | --- | --- | --- |
|  |  |  |  |

Örnek biçim (gerçek bulgu değildir): ağ paylaşımında ya da internet işaretli dosyada çalışmazsa "Dosyayı önce masaüstüne kopyalayın, sonra oradan açın."
