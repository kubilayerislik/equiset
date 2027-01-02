# Altın analiz dosyaları

> Bu dizindeki `.json` dosyaları `crates/core/tests/altin_analiz.rs` testiyle otomatik üretilir; elle düzenlemeyin.

Analiz Excel'inin (v0.5.0 analiz modu, Görev 11) altın dosyaları (proje sahibi, 23 Aralık 2026, "Altın analiz
dosyaları"). Veri sentetiktir. Eski sürümlerin sonuç dosyalarına dayanan yedi senaryonun (`v020_ornek_kucuk`,
`v030_ornek_kucuk`, `kucuk`, `tau_tanimsiz`, `sdp_sifir`, `v031_ozel_duzeyler`, `v031_not_assigned`) girdisi
sonuç sütunlu sabit dosyadır (`testdata/surumler/…-sonuclu*.xlsx`; Görev 20e, proje sahibi, 1 Ocak 2027); altı
"v0.4.0 girdisi" senaryosunun (`tabakali`, `bos_tabaka`, `evet_hayir`, `grup_adli`, `cokmus_tabakali`,
`tasarim_eksik_rastgele`) girdisi test içinde bugünkü yazıcıyla kurulur. Sonradan eklenen senaryoların
(`v031_diger_other`, `v031_diger_other_etki15`, `v040_evet_hayir_negatif`, `v040_gosterge`, `v040_gosterge_en`,
`evet_hayir_en`) girdileri de sabit dosyadır. `v040_gosterge_en`'in ve `evet_hayir_en`'in analiz Excel'i İngilizce
arayüzde, öbürlerininki Türkçe arayüzde
yazılır (`altin!(…, Dil::En)`). Analiz ürün akışıyla koşar: ön çekim, 100 blok,
`bitir`; B = 10 000. Çalışma ölçümleri sabittir: analiz zamanı 2026-12-21 12:00:00 UTC, süre 1,5 s, ön çekim
1.000 deneme, 100 kabul.

## Biçim

- **Anlamsal:**
  - `sonuc`: `AnalizSonucu`'nun JSON'u, tohum metin olarak. Tabaka etiketleri ve işaretli seçenekler dilden
    bağımsız yapıdır (`"tum"`, `{"degerler": [...]}`, `{"kucuk_arti": [...]}`, `{"ozel": "diger"}`; Görev 20d, proje
    sahibi, 2 Ocak 2027); görünen adları `sayfalar`'da, analiz Excel'inin yazıldığı dilde (altınlarda Türkçe arayüz).
  - `sayfalar`: altı sayfanın hücre dökümü, `tur:deger` (`tests/altin.rs`'teki biçim).
  - Girdinin SHA-256'sı anlamsal dökümde `<girdi_sha256>` olarak durur. Parametreler'deki analiz JSON parçaları
    `<analiz_json>` olarak durur; birleşimleri `sonuc`'tadır.
- **Bayt düzeyi:**
  - `girdi_sha256`: analiz edilen dosyanın baytları.
  - `xlsx_sha256`: analiz Excel'inin baytları.

## Senaryolar

| Dosya | Senaryo | Sınadığı kurallar ve metinler |
|---|---|---|
| `v030_ornek_kucuk.json` | v0.3.0 ornek-kucuk + sabit sonuç; atanmayan iki satırda da değer var | tabakasız ve ayrılmasız (Denge sayfası yok); `TASARIM` yalnızca rastgele seçimle; sınırlı aralık; `ARALIK_VARSAYIMI`; histogram; `IKI_KATMAN_B`; `ATANMAYAN_…` |
| `v020_ornek_kucuk.json` | aynı sonuç, v0.2.0 fikstürü | desteklenen en eski sürüm |
| (yok) | v030'un Atama'sı sıralanmış (`siralanmis_atama`) | v030_ornek_kucuk'un anlamsal değerleri |
| `tabakali.json` | R senaryosu `tabakali` | S2 (`ANALIZ_ORNEGI_DENGESI_YOK`); K3d; `KUCUK_TABAKA_UYARISI` |
| `bos_tabaka.json` | R senaryosu `bos_tabaka` | bazı tabakaların düşmesi: `DUSEN_TABAKA`, `IKI_KATMAN_B_DUSEN`, "—"/"düştü", hesap dışı pay; K3e; K3a/K3b özet satırı; K3d |
| `kucuk.json` | R senaryosu `kucuk` | K1 `NEDEN_KUCUK_GRUP`; K2 `HISTOGRAM_YOK`; K5; `ARALIK_SINIRSIZ` |
| `tau_tanimsiz.json` | ornek-kucuk, Kontrol'ün bütün sonuçları boş | `TAU_TANIMSIZ` tek başına; `DAGILIM_TAU_YOK`; hepsi düştü, `DUSEN_TABAKA` yok; tahmin yokken K5 (S4) |
| `evet_hayir.json` | R senaryosu `evet_hayir` | evet/hayır sonuç: `ETIKET_ORAN`, `ETIKET_ORAN_FARKI`, `ARALIK_IKILI_YOK`; `ARALIK_VARSAYIMI` yok |
| `grup_adli.json` | tabakali-600, grup adları "Müdahale"/"Karşılaştırma" | kullanıcının grup adları; farkın yönü etikette |
| `cokmus_tabakali.json` | tabakalama tek tabakaya çökmüş (120 kişi) | K3e yok; tabakalama sütunlarına K3a/K3b |
| `tasarim_eksik_rastgele.json` | 40 kişi, 4 eksik X ("dışarıda bırak"), 15/15 | `TASARIM` iki nedenle |
| `sdp_sifir.json` | ornek-kucuk, bütün sonuçlar 5 | `NEDEN_SDP_SIFIR` |
| `v031_ozel_duzeyler.json` | v0.3.1'in yazdığı `testdata/surumler/v0.3.1-ozel-duzeyler-sonuc.xlsx` + sabit sonuç (tohum 9311); yavaş | Görev 20a: dosyanın biçim sürümüyle yeniden üretim; verideki "Other"/"Missing"/"TRUE"/"FALSE" düz değer kalır, tabaka etiketleri "TRUE"/"FALSE"; anlamsal değerler `1fb9a63`'ünkiyle aynı (yalnızca araç sürümü farklı) |
| `v031_not_assigned.json` | v0.3.1'in yazdığı `testdata/surumler/v0.3.1-not-assigned-sonuc.xlsx` + sabit sonuç (tohum 9321) | Görev 20a: sürüm 2 dosyasında "Not assigned" grup adı kabul edilir; grup adı etiketlerde; anlamsal değerler `1fb9a63`'ünkiyle aynı |
| `v031_diger_other.json` | v0.3.1'in yazdığı `testdata/surumler/v0.3.1-diger-other-sonuc.xlsx` + sabit sonuç (`…-sonuclu.xlsx`, tohum 9341, etki 0,25, atananın sonucu 0,1 olasılıkla boş); yavaş | Görev 20e (a): ayrılmalı analizde denge sayfası; sürüm 2'de düz metin "Other" ve birleştirilmiş "Diğer" ayrı satırlar, hiçbiri gizli değil; p ortalarda (0,117), sınırlı aralık 0'ı içerir. SMD'ler elle doğrulandı (proje sahibi, 2 Ocak 2027) |
| `v031_diger_other_etki15.json` | aynı v0.3.1 dosyası, sonuç sütunu etki 1,5 ile (`…-sonuclu-etki15.xlsx`); yavaş | Görev 20e, A: p ulaşılabilir en küçük değerde (`en_kucuk_p` = 2/(B+1)); aralık tamamen pozitif |
| `v040_evet_hayir_negatif.json` | v0.4.0'ın yazdığı `tabakali_60` ataması (`testdata/surumler/v0.4.0-tabakali-60-sonuc.xlsx`) + evet/hayır sonuç, Deney'e −0,25 oran farkı (tohum 9351) | Görev 20e, B: negatif oran farkı, p p₋'den (0,034); `ARALIK_IKILI_YOK`; ayrılma 4 kişi, denge verilmez (S2) |
| `evet_hayir_en.json` | `evet_hayir`'in İngilizce ikizi: `tabakali-600`'ün İngilizcesinin v0.4.0'ın yazdığı ataması (`testdata/surumler/v0.4.0-en-tabakali-60-sonuc.xlsx`) + aynı evet/hayır kuralı ("Post test"); İngilizce arayüz | Görev 20d: İngilizce evet/hayır metinleri ("Difference in proportions", `ARALIK_IKILI_YOK`, aralık yok), ara WWC durumu ("High"/"Low attrition"), "Small categories + Bursa"; sayı alanları `evet_hayir` ile bit düzeyinde aynı, yalnızca adlar (grup adları, sütun, İstanbul/Istanbul, İzmir/Izmir, parmak izi, SHA'lar) farklı |
| `v040_gosterge.json` | v0.4.0'ın yazdığı gösterge senaryosu ataması (`testdata/surumler/v0.4.0-gosterge-sonuc.xlsx`: 80 kişi, "Yaş" 30 boş, eksik = ortalama + gösterge, 40/40) + sayı sonucu (`…-sonuclu.xlsx`, tohum 9361, etki 0,5, ~%15 ayrılma); Türkçe arayüz | Görev 20d: eksik göstergesi satırı "Eksik: Yaş" (K7, seçenek ii); p 0,218, aralık sınırlı; yüksek ayrılma (WWC iki sınırda da Yüksek) |
| `v040_gosterge_en.json` | aynı senaryonun İngilizce ikizi (`v0.4.0-en-gosterge-…`: "ID", "Age", "Gender", Treatment/Control, "Post test"); İngilizce arayüz | Görev 20d: İngilizce analiz Excel'ini sabitleyen ilk altın ("Missing: Age", "All participants", İngilizce sayfa adları); sayı alanları `v040_gosterge` ile bit düzeyinde aynı, yalnızca adlar (ve parmak izi, SHA'lar) farklı |

`MC_DUYARLI` doğal bir senaryoda çıkmaz; dalını `analiz_yaz` testindeki `kosullu_cumleler` sınar.

## Yenileme kuralı

`testdata/altin/README.md`'deki kuralın aynısıdır:
- Anlamsal altın (`sonuc`, `sayfalar`) bağımlılık yükseltmesinde değişmez; değişirse hata vardır.
- `girdi_sha256` ve `xlsx_sha256` yalnızca rust_xlsxwriter/zip gibi bir bağımlılık yükseltmesinde, anlamsal altın aynı
  kalırken bilinçli olarak yenilenir.
- Sürüm istisnası: `arac_surumu` anlamsal altındadır. Crate sürümü yükseltildiğinde `EQUISET_ALTIN_ANLAMSAL=1` ile
  yenilenir ve bu commit mesajında belirtilir.

Komutlar:
- Yenileme (yalnızca yerelde): `EQUISET_ALTIN_GUNCELLE=1 cargo test -p equiset-core --release --test altin_analiz -- --include-ignored`.
  Anlamsal döküm değişmişse güncelleme reddedilir; bilinçli, gerekçeli bir değişiklikte `EQUISET_ALTIN_ANLAMSAL=1` de
  verilir.
- Denetim:
  - normal takım: `cargo test -p equiset-core --test altin_analiz`;
  - yavaş senaryolar (debug'da 10 saniyeden uzun, `#[ignore]`; CI istatistik işi):
    `cargo test -p equiset-core --release --test altin_analiz -- --ignored`;
  - wasm32 (CI `wasm-esitlik` işi): `cargo test -p equiset-core --target wasm32-wasip1 --test altin_analiz`.

"v0.4.0 girdisi" senaryolarının girdileri test içinde kurulur ve oluşturma zamanları sabittir
(`analiz_senaryolar::sabit_zaman`); baytları yalnızca rust_xlsxwriter/zip yükseltmesinde ya da atama yazıcısı
değiştiğinde değişebilir. Sabit girdili yedi senaryonun `girdi_sha256`'sı değişmez; anlamsal altınları yalnızca
analiz kodu değiştiğinde değişir.
