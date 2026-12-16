# v0.3.0 kullanım kılavuzu (ekran görüntülü) — tasarım

Tarih: 16 Aralık 2026 · Durum: taslak (proje sahibinin onayını bekliyor) · Dal: `kullanim-kilavuzu-v030` (`main` = `2c79358`, v0.3.0 yayımlandıktan sonra)

## 1. Amaç ve neden

Pilot kullanıcılar `docs/kilavuz.md`'yi yöntem başvurusu olarak buluyor; programın adım adım nasıl kullanılacağını gösteren, görselli bir kılavuz istiyorlar. En çok anlaşılmayan yerler Bilgiler adımında:

1. Satırın sağındaki açma/kapama anahtarı açıkken ve kapalıyken ne oluyor?
2. "türü değiştir" ne işe yarıyor (Sayı ↔ "N seçenek")?
3. "Her seçeneği gruplara birebir eşit dağıt" ne demek? (Ekrandaki ifade yanıltıcı: çekirdek her tabakayı grup büyüklükleriyle orantılı böler; kılavuz etiketi aynen anar, gerçek davranışı doğru anlatır.)

Başarı ölçütü: bağlamı olmayan bir okuyucu yalnızca PDF'e ve araca bakarak örnek dosyayla baştan sona bir atama yapabiliyor (§8).

## 2. Okuyucu ve dil

Yazılım bilmeyen, temel istatistik bilen araştırmacılar. Türkçe, "siz" dili, kısa cümleler; yöntem ayrıntısı yok, gerekirse `docs/kilavuz.md`'nin ilgili bölümüne bağlantı.

## 3. Hedefler, hedef dışı olanlar, olmaması gerekenler

**Hedefler**
- `docs/kullanim-kilavuzu.md` (kaynak), `docs/kullanim-kilavuzu/gorseller/*.png` (görseller), aynı kaynaktan PDF `equiset-kullanim-kilavuzu-v0.3.0.pdf`.
- README'den iki kılavuza bağlantı; `docs/kilavuz.md` yöntem başvurusu olarak kalır, adı değişmez.
- Görseller ve PDF tek komutla, betikle yeniden üretilir.
- Kılavuzdaki her arayüz etiketinin kaynaktaki görünür metinle birebir aynı olduğunu bir birim testi denetler.

**Hedef dışı:** arayüz değişikliği; v0.3.1 özellikleri; İngilizce sürüm (v0.4.0; yapı dile göre ayrılabilir olacak).

**Olmaması gerekenler:** kılavuzda arayüzde olmayan ya da farklı yazılmış bir etiket; kaynakta doğrulanmamış davranış iddiası; gerçek katılımcı verisi; aracın HTML'inde ya da `check-dist`'te değişiklik; PDF üretilirken ağ isteği.

## 4. Kısıtlar

- Proje kuralları (CLAUDE.md); altın dosyalara dokunulmaz.
- Ekran görüntüleri `testdata/equiset-ornek.xlsx` (sentetik) ve ondan bellekte türetilen değiştirilmiş kopyalarla alınır; kopyaların kuralları §10 madde 10'da.
- Yalnızca Chromium; yerelde Firefox koşturulmaz.
- Süreç kuralları: `set -o pipefail`, çıkış kodları açıkça, zaman aşımlı ve hata kalıbını yakalayan bekleme, dosyalar düzenleme aracıyla.
- Yeni bağımlılık: yalnızca `marked`, sabit sürüm (`-D -E`, yayımlanmasının üzerinden en az iki hafta geçmiş).

## 5. Yaklaşım (proje sahibinin seçimi: A)

Kılavuz v0.3.0 yayımlandıktan sonra `main`'den açılan dalda yazılır; ekran görüntüleri yayımlanan sürümden alınır; PDF'i proje sahibi v0.3.0 Release'ine ekler. (Diğer seçenek, `v030`'dan dallanıp elle denetimdeki düzeltmelerle görselleri yeniden üretmekti.)

## 6. İçerik

İskelet (proje sahibinin listesi):
1. Equiset ne yapar (tek paragraf); verinin bilgisayardan çıkmadığı.
2. Başlamadan önce: Excel dosyası nasıl olmalı (örnek dosya üzerinden: bir satır bir kişi, ilk satır başlık, kimlik sütunu).
3. Adım 1 · Dosya.
4. Adım 2 · Bilgiler — üç konu ayrı alt başlıklarda, örnek dosyanın sütunlarıyla somut örnek (hangisi dengelensin, hangisinin türü neden değişir, "eşit dağıt" hangisinde anlamlı). Bu adımda çıkabilen diğer durumlar: ondalık ayırıcı sorusu, "Diğer" birleştirme önerisi, kimlik sorusu, şablonla gelen "Onayla", herkeste aynı değerli sütun.
5. Adım 3 · Gruplar: grup adları ve büyüklükleri, denge hassasiyeti (pₐ) seçenekleri (metinler arayüzden), Başlangıç sayısı, Bilgisi eksik kişiler.
6. Adım 4–5 · Oluşturuluyor ve Sonuç: Sonuç kartı, "● Dengeli" / "▲ Küçük fark", denge grafiğinin okunuşu, APA tablosu ve kopyalama, Teknik özet, indirme.
7. Excel çıktısı: beş sayfa ve her birinin ne için olduğu; sonuç dosyasının kişisel veri içerdiği ve nasıl saklanacağı.
8. Aynı atamayı yeniden üretmek (başlangıç sayısı + aynı sürüm HTML) ve dosyayı şablon olarak kullanmak.
9. Sık sorulan sorular ve sorun giderme: `web/src/hatalar.ts`'teki kullanıcıya görünen iletilerden en olasıları; her biri için "ne demek, ne yapmalı".
10. Kısa sözlük.

**Anahtar (proje sahibinin düzeltmesi):** anahtarın görünür etiketi yok. Kılavuz anahtarı görünüşü ve yeriyle anlatır ("satırın sağındaki anahtar, açıkken mavi") ve listenin görünür başlığına bağlar: "Hangi bilgiler dengelensin?". Ekran okuyucu etiketi ("{başlık} dengelensin") kılavuzda geçmez.

**Kapalı bir bilginin davranışı (kaynaktan doğrulandı):** rolü "kullanılmayacak" olur; dengelemeye, denge raporuna, APA tablosuna ve grafiğe girmez; "Gruplara alma" yönteminde o bilgideki boş hücre kişiyi dışarıda bırakmaz; Excel'in Atama sayfasında olduğu gibi kalır.

**Doğruluk kuralları (proje sahibinin):**
- Arayüz davranışına dair her cümle kaynakta doğrulanır (bileşen, model, gerekiyorsa çekirdek). PR açıklamasında "iddia → dosya:satır" tablosu.
- Anlaşılmaz bulunan arayüz metinleri değiştirilmez; öneriler `docs/v031-istekler.md` §4'e yazılır (üç öğe için kısa ekran içi açıklama satırı önerisi). Karar proje sahibinin.

## 7. Nasıl yapılır

### 7.1 Dosyalar (benim önerim; dile göre ayrılabilir)

- `docs/kullanim-kilavuzu.md` — kaynak (Türkçe). v0.4.0'da İngilizcesi `docs/user-guide.md` gibi ayrı bir dosya olur.
- `docs/kullanim-kilavuzu/gorseller/<ad>.png` — görseller. Görsel üreticisi bir `dil` parametresi alır (`tr` varsayılan); İngilizce için `docs/kullanim-kilavuzu/gorseller-en/` ya da benzer bir klasör seçilebilir — v0.3.0'da yalnızca `tr`.
- `web/kilavuz/` — görsel üreticisi ve PDF üreticisi (Node + Playwright), test takımının dışında:
  - `web/playwright.kilavuz.config.ts`: `testDir: 'kilavuz'`, yalnız `chromium`, `viewport 1280×800`, `deviceScaleFactor: 2`, açık tema (`colorScheme: 'light'` ve uygulamanın tema düğmesiyle açık), `reducedMotion: 'reduce'`. Normal `playwright.config.ts`'in `testDir`'i `e2e` olduğu için bu dosyalar normal takıma ve CI'a girmez.
  - `web/kilavuz/gorseller.gorsel.ts`: akışı örnek dosyayla yürütür, sabit `page.clock` (16 Aralık 2026 12:00) ve sabit başlangıç sayısı kullanır, ilgili bölgelerin `locator.screenshot()` görüntüsünü alır. Mevcut e2e fikstürünü (`web/e2e/yardimci.ts`: ağ yasağı ve CSP denetimi) kullanır.
  - `web/kilavuz/pdf.ts`: Markdown'ı `marked` ile HTML'e çevirir, yazdırma CSS'iyle sarar (A4, kenar boşlukları, sayfa üst bilgisi yok), görselleri `file://` yolundan okur, Playwright Chromium'da `page.pdf()` ile PDF üretir; sayfada ağ yasağı (route ile `file:` dışındaki her istek reddedilir).
- Kök `package.json`'a iki komut: `pnpm kilavuz:gorseller` ve `pnpm kilavuz:pdf`. Çıktı PDF: `web/dist-kilavuz/equiset-kullanim-kilavuzu-v0.3.0.pdf` (`.gitignore`'a eklenir, depoya girmez). Sürüm numarası `crates/core/Cargo.toml`'dan okunur.

### 7.2 Numaralı işaretler (benim önerim)

Anlatılan öğelerin üstüne, yalnızca görüntü alınırken `page.evaluate` ile sayfaya mutlak konumlu numaralı daireler eklenir (uygulama kodu değişmez). Her görselin işaret listesi üreticide tanımlıdır: `{ secici, numara }`. Kılavuzda aynı numaralar metinde ① ② ③ olarak geçer. İşaretler görüntüden sonra kaldırılır.

### 7.3 Etiket eşleşme testi (proje sahibinin kuralı; işaretleme benim önerim)

- Kılavuzda arayüz etiketleri tek bir işaretlemeyle yazılır: `[[Tabloyu kopyala]]`. Markdown'ı HTML'e çevirirken bu işaretleme kalın ve tırnaksız biçime dönüşür (okuyucu köşeli parantezi görmez).
- **Güncel kural §10 madde 13'tedir** (proje sahibi, 16 Aralık 2026): etiketler ve alıntılar kaynak koda değil, görsel üreticisinin yazdığı `metinler.json`'a karşı denetlenir. Aşağıdaki ilk taslak artık geçerli değildir: ~~Birim testi kılavuzdaki her `[[…]]` metnini `web/src` altındaki `.ts`/`.tsx` dosyalarının görünür metinlerinde arar.~~

### 7.4 Görseller

- Yalnız Chromium; aynı komut aynı görselleri üretir (sabit pencere, ölçek, tema, saat, başlangıç sayısı, veri).
- Tüm sayfa yerine ilgili bölge; anlamlı alt metin.
- Bütçe: görsel başına yaklaşık 300 KB, toplam yaklaşık 5 MB; üretici her görselin boyutunu yazdırır ve sınırı aşanı bildirir (PNG; gerekirse bölge küçültülür).
- Görsel listesi (taslak, ~18 görsel): örnek dosya kartı; Dosya ekranı; Bilgiler listesi (anahtarlar, "türü değiştir", "eşit dağıt"); ondalık ayırıcı sorusu; "Diğer" önerisi; kimlik sorusu; şablon bandı ve "Onayla"; herkeste aynı sütun; Gruplar; Gelişmiş (pₐ, Başlangıç sayısı, Bilgisi eksik kişiler); Oluşturuluyor; Sonuç kartı; bilgi durumları; denge grafiği; APA tablosu ve dil seçimi; Teknik özet; indirme. Ondalık sorusu, kimlik sorusu ve şablon için örnek dosya yetmiyorsa betik, örnek dosyadan türetilmiş küçük bir sentetik varyantı bellekte üretir (`web/e2e/xlsx-uret.ts`) — gerçek veri yok.

### 7.5 PDF

- `marked` ile HTML, yazdırma CSS'i (sistem yazı tipi, 11 pt, görseller sayfa genişliğine göre, başlıklar sayfa sonunda yalnız kalmaz), içindekiler tablosu başta.
- Üretim komutu ve SHA-256 proje sahibine verilir; Release'e yüklemeyi ve SHA kontrolünü proje sahibi yapar. (Not: PDF içinde oluşturma tarihi bulunduğu için iki üretimin SHA'sı farklı olabilir; verilen SHA, teslim edilen dosyanındır.)

## 8. Okunabilirlik denetimi

Bitince bağlamı olmayan bir alt ajana yalnızca PDF ve araç (`equiset-v0.3.0.html`) verilir; kılavuza bakarak örnek dosyayla baştan sona bir atama yapar ve takıldığı her yeri listeler. Bulgular düzeltilir; liste PR'a eklenir.

## 9. Teslim

- PR `kullanim-kilavuzu-v030` → `main`; yalnız kılavuzla ilgili değişiklikler. PR açıklamasında: iddia → dosya:satır tablosu, okunabilirlik denetimi listesi, PDF üretim komutu ve SHA-256.
- Birleşince dal silinir.

## 10. Gözden geçirmeden sonra verilen kararlar (benim kararlarım)

1. **Hangi HTML:** görseller yayımlanan dosyayla alınır. Üretici `EQUISET_HTML` yolunu kullanır (varsayılan `web/dist-kilavuz/equiset-v0.3.0.html`); dosyanın SHA-256'sı v0.3.0 Release'indeki değerle (`afcc95d3…bc68dc69`) karşılaştırılır, tutmazsa üretici durur. Dosyayı Release'ten indirmek ayrı bir adımdır (`gh release download v0.3.0 -p 'equiset-v0.3.0.html' -D web/dist-kilavuz`), aracın kendisi ağa çıkmaz. Yerel derleme kullanılmaz: yerel araç zincirinin çıktısı CI'ınkiyle bayt bayt aynı değildir.
2. **"Aynı komut aynı görseller":** aynı makinede aynı sonuç anlamına gelir. Görseller depoya girer ve her sürümde yeniden üretilip gözle gözden geçirilir; piksel eşitliği testi yoktur.
3. **Boyut bütçesi:** üretici her görselin boyutunu yazar; 300 KB'ı aşan görsel ve 5 MB'ı aşan toplam **uyarıdır**, hata değil, ve PR'da bildirilir. Önce bölge daraltılır; yetmezse o görsel için ölçek 1,5'e indirilir.
4. ~~**Etiket testi:** TypeScript derleyici API'siyle `web/src` görünür metinleri taranır.~~ **Yerini 13. madde aldı** (kaynak kod taraması yok). SSS'de bir iletinin yalnızca bir parçası alıntılanabilir; alıntılanan her parça `metinler.json`'da birebir geçmelidir.
5. **Üreticiler Playwright testi olarak yazılır** (`testMatch: '**/*.gorsel.ts'`), mevcut fikstürle (ağ yasağı, CSP, sayfa hatası). `globalSetup` kullanılmaz. Numaralı işaretler `document.createElement` ile eklenir ve biçimleri `element.style` üzerinden JavaScript'le verilir (CSP satır içi `style` özniteliğini değil, yalnızca satır içi stil bloklarını sınırlar; yine de fikstür ihlal görürse işaretler bir `<style>` yerine yalnız CSSOM ile çizilir).
6. **Tür denetimi:** `web/kilavuz/` için ayrı bir `tsconfig.kilavuz.json`; `pnpm kilavuz:gorseller` önce `tsc --noEmit -p tsconfig.kilavuz.json` çalıştırır. Etiket testi `pnpm test:unit` içindedir ve depo kökündeki `docs/kullanim-kilavuzu.md`'yi okur (CI tam depoyla çalışır).
7. **PDF ayrıntıları:** başlıklara `marked` özel çizicisiyle kimlik verilir; içindekiler tablosu bu kimliklerle başa yazılır. `marked` `web/` geliştirme bağımlılığıdır (tam sürüm; yayın tarihi `pnpm view marked time` ile denetlenir). Kök komutlar `pnpm --filter @equiset/web exec` üzerinden çalışır.
8. **İddia → dosya:satır tablosu** yalnızca PR açıklamasında yer alır (`main` = `2c79358` satırlarıyla). Doğrulama, iddiayı kesinleştiren katmana kadar iner: arayüz davranışı için bileşen ve model; tabakalama ve eksik veri gibi hesap davranışı için çekirdek.
9. **Okunabilirlik denetimi** ana oturumdan (uygulayıcıdan değil) bağlamı olmayan bir alt ajana yaptırılır. Denetlenen PDF'in SHA-256'sı PR'a yazılır. Bulgular düzeltildikten sonra son PDF yeniden üretilir; son PDF'in SHA-256'sı ve denetlenen sürümle farkı (hangi bölümler değişti) PR'a yazılır.

### Proje sahibinin kararları (16 Aralık 2026)

10. **Örnek dosyanın üretmediği durumlar** — beşinci olarak sayıyla kodlanmış kategori ("türü değiştir"; proje sahibi, 16 Aralık 2026: `Ön test` sütunu, satır `i` için `i % 9` (0–8 arası puan), sayı olarak; program "9 seçenek" önerir, kullanıcı türü "Sayı"ya çevirir; ters yön (okul kodu gibi 10'dan fazla farklı sayı → Sayı sanılır) yalnızca metinde anlatılır; ilk `Sınıf` 1–4 önerisi program onu zaten seçenek okuduğu için değiştirildi) — ve şu dört durum (ondalık ayırıcı sorusu, "Diğer" birleştirme önerisi, herkeste aynı değerli sütun, kimlik sorusu) **örnek dosyanın bellekte değiştirilmiş kopyalarıyla** gösterilir (seçenek A):
    - Değişiklikler betikte **tek bir yerde**, yorumlarıyla tanımlanır ve belirlenimcidir (sabit değerler, rastgelelik yok). Varyantlar yalnızca bellekte üretilir; depoya xlsx eklenmez.
    - Bu görsellerin altındaki not birebir: "Örnek dosyanın bu durumu göstermek için değiştirilmiş bir kopyası."
    - Bu dört durum metinde de anlatılır; ekrandaki ileti **birebir** alıntılanır ve etiket testi bunları da denetler (aşağıdaki 12. madde).
11. **HTML yolu:** betik dosyayı ağdan **indirmez**. Yayımlanan HTML'in yolunu parametre olarak alır (`EQUISET_HTML`), SHA-256'sını `afcc95d3fa6dd3478e8805066734c069e212c6c29dfbf772e79502b4bc68dc69` ile karşılaştırır, uyuşmazsa durur. (1. maddedeki indirme komutu yalnızca kullanıcıya bir hatırlatmadır; betiğin parçası değildir.)
12. **İki işaretleme (benim kararım):** `[[…]]` ekrandaki etiket (düğme, başlık, seçenek adı); `{{…}}` ekranda görünen ileti alıntısı (değişken içerebilir, ör. ondalık sorusu). Okuyucu işaretleri görmez: PDF'te `[[…]]` kalın, `{{…}}` tırnak içinde italik çizilir.
13. **Denetim kaynağı: `metinler.json` (proje sahibi, 16 Aralık 2026).** Kılavuz yayımlanan v0.3.0 dosyasını anlatır; `main`'deki kaynak koda bakan bir test, v0.3.1'deki ilk metin değişikliğinde v0.3.0 kılavuzu hâlâ doğruyken kırılırdı. Bu yüzden:
    - Görsel üreticisi, ziyaret ettiği **her ekranın bütün görünür metnini** (yalnızca kırpılan bölgeyi değil; `document.body.innerText` ve açılan katlı bölümler) `docs/kullanim-kilavuzu/gorseller/metinler.json`'a yazar. Dosyanın başında sürüm (`"surum": "0.3.0"`) ve HTML'in SHA-256'sı (`"html_sha256"`) yer alır; ekranlar `{ "ad", "metin" }` listesidir. Dosya depoya girer.
    - `[[…]]` ve `{{…}}` ikisi de **yalnızca `metinler.json`'a karşı** denetlenir (birim testi `web/src/kilavuz-etiketleri.test.ts`, `pnpm test:unit` kapsamında). Kaynak kod taraması yoktur.
    - Birim testi ayrıca `metinler.json`'daki `html_sha256`'nın kılavuzun anlattığı sürümün SHA'sı (`afcc95d3fa6dd3478e8805066734c069e212c6c29dfbf772e79502b4bc68dc69`, kılavuz dosyasının başında da yazılı) ile aynı olduğunu denetler.
    - **Sürüm yayımlama kontrol listesi:** bugün depoda böyle bir liste yok (benim kararım: yeni dosya `docs/surum-yayimlama.md`; v0.2.0 ve v0.3.0'da izlenen adımlar: CI yeşil, yapıtla elle denetim, birleştirme, açıklamalı etiket, etiketin R doğrulaması ve CI'ı, etiket yapıtının SHA'sının denetlenen dosyayla aynılığı, taslak Release, yayımlama, dalın silinmesi). Listeye proje sahibinin maddesi eklenir: "Kullanım kılavuzu yeni sürümün dosyasından yeniden üretildi; metinler.json'daki SHA, Release'teki SHA ile aynı."

## 11. Uygulayıcıya kalanlar

- Yazdırma CSS'inin ayrıntıları, görsellerin kesin listesi ve kırpma bölgeleri, işaretlerin görünümü (palet rengi `--accent`, beyaz rakam).
- SSS'ye girecek iletilerin seçimi (en olasılar: OKUNAMADI, BOS_DOSYA, ondalık çelişkisi, KABUL_YOK / AZAMI_CEKIM_ASILDI, grup adı hataları, TABAKALAMA_KAPALI).
