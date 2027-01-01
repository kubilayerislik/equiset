# Altın dosyalar

> Bu dizindeki `.json`, `cokme-girdi.xlsx` ve `kapali-girdi.xlsx` dosyaları testlerle otomatik üretilir (bkz. aşağıdaki yenileme kuralı); elle düzenlemeyin. JSON yorum satırı taşıyamadığı için bu not burada durur.

- `1b-tekrar.json`: atama tekrar üretimi (grup dizisi, M ve a bitleri). `tekrar_uretim` testi.
- `1c-<senaryo>.json`: sonuç çalışma kitabı. `altin` testi. Senaryolar: `ornek_kucuk`,
  `eksik_veri_ortalama`, `eksik_veri_disarida`, `tabakali_600`, `cokme`, `kapali_bilgiler`.
  `kapali_bilgiler` (v0.3.1, Görev 16): kapalı bilgiler (eksik değerli sayı, nadir seçenekli ve
  birleştirmesiz seçenek, tek değer + boş, gruba bağlı kurulmuş "Fark anlamlı" sayı), tablodan dışlanan
  tarih sütunu, α = 0,01, eksik veri yöntemi "dışarıda bırak".
  Biçim: `xlsx_sha256` (xlsx baytları) ve `sayfalar` (Atama için sayfa dökümünün SHA-256'sı;
  Denge raporu, Parametreler, APA Tablo ve APA Table için hücre dökümü, `tur:deger`; ayrıntı `crates/core/tests/altin.rs`).
- `en-<senaryo>.json` (v0.4.0, Görev 13): aynı altı senaryonun İngilizce sonuç dosyası (`config.dil` İngilizce,
  varsayılan grup adları "Treatment"/"Control"). Biçim aynıdır; `sayfalar` anahtarları İngilizce sayfa adlarıdır
  (Assignment, Balance report, Parameters, APA Tablo, APA Table). Senaryolar `crates/core/tests/altin_senaryolari/`.
  Yapılandırma JSON'undaki `atama` Türkçe eşiyle bayt bayt aynıdır (`tests/dil_bagimsiz.rs`).

Aynı altın dosya yerelde ve `wasm32-wasip1` altında doğrulanır (CI `wasm-esitlik` işi): yerel = wasm32 bayt eşitliği.

## Yenileme kuralı (proje sahibinin kararı, 10 Aralık 2026)

- Anlamsal altınlar (sayfa dökümleri) hiçbir bağımlılık yükseltmesinde değişmez; değişirse hata vardır.
- Bayt düzeyindeki `xlsx_sha256` yalnızca rust_xlsxwriter/zip gibi bir bağımlılık yükseltmesinde,
  anlamsal altınlar aynı kalırken bilinçli olarak yenilenir. Commit mesajında şu biçimde belirtilir:
  `altın xlsx baytları yenilendi: <bağımlılık> <eski> → <yeni>`.
- Sürüm istisnası: anlamsal altınlar `arac_surumu` içerir; bu yüzden crate sürümü yükseltildiğinde anlamsal altınlar
  meşru olarak değişir ve `EQUISET_ALTIN_ANLAMSAL=1` ile yenilenir; bu commit mesajında belirtilir.
- JSON parçaları metin olarak karşılaştırılır: yalnızca biçimlendirme değiştiren bir serde_json yükseltmesi
  anlamsal fark olarak görünür; bu körü körüne yenilenmez, nedeni araştırılır.
- Test, anlamsal fark yokken yalnızca bayt farkı varsa bu kuralı hatırlatan bir iletiyle düşer.

Yenileme (yalnızca yerelde): `EQUISET_ALTIN_GUNCELLE=1 cargo test -p equiset-core --test altin`.
Anlamsal döküm değişmişse güncelleme reddedilir; yalnızca bilinçli, gerekçeli bir değişiklikte
`EQUISET_ALTIN_ANLAMSAL=1` de verilir.

## Donmuş girdi: `cokme-girdi.xlsx`

`cokme` senaryosunun girdisi bir kez üretilip depoya konmuştur; `girdi_sha256`'sı anlamsal altının
(`Parametreler`) parçasıdır. Bu dosya **donmuştur**: rust_xlsxwriter/zip yükseltmelerinde
**yeniden üretilmez** (üretilirse anlamsal altın değişir, bu kurala aykırıdır).
`cokme_girdisi_donmus` testi dosyanın SHA-256'sını sabitler; sapma "girdi sapması" olarak bildirilir.

## Donmuş girdi: `kapali-girdi.xlsx`

`kapali_bilgiler` senaryosunun girdisi; aynı kuralla donmuştur (`kapali_girdisi_donmus`). "Kaygı puanı"
sütunu, sütunsuz dosyanın atamasından sonra gruba bağlı kurulmuştur (`kapali_girdisi_uret`); kapalı
bilginin atamayı değiştirmediğini `kapali_bilgiler_atamayi_degistirmez` gösterir.
