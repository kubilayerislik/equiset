# Sürüm fikstürleri

Eski sürümlerin ürettiği sonuç dosyaları ve dondurulmuş sürüm 3 dosyaları; yeni sürümlerin bunları
okuyabildiğini sınar.

## v0.1.0-ornek-kucuk-sonuc.xlsx

- Kaynak sürüm: `v0.1.0` etiketi.
- Üretim: `v0.1.0` ağacında (geçici `git worktree`), `crates/core/tests/altin.rs` içindeki `ornek_kucuk`
  senaryosunun yapılandırmasıyla (`testdata/ornek-kucuk.xlsx`, sayfa "Katılımcılar", roller
  Id/Numeric/Categorical/Unused/Unused/Unused, n_t = n_c = 10, p_a = 0,05, eksik = ortalama + gösterge,
  tohum 1, created_at 1_700_000_000_000 ms) geçici bir testle `sonuc_yaz` çıktısı dosyaya yazıldı;
  etiketin kendisine hiçbir şey işlenmedi.
- Doğrulama: SHA-256 değeri `git show v0.1.0:testdata/altin/1c-ornek_kucuk.json` içindeki `xlsx_sha256` ile
  aynıdır: `9419eb0e4e939e3c7b29256b408e2dc2d5ab59f8befd5acd54b45cc8d3f426ff`.
- Veri tamamen sentetiktir; gerçek katılımcı verisi içermez.

## v0.2.0-ornek-kucuk-sonuc.xlsx

- Kaynak sürüm: `v0.2.0` etiketi.
- Üretim: v0.1.0 fikstürüyle aynı yöntem. `v0.2.0` ağacında (geçici `git worktree`, depo dışında)
  `crates/core/tests/altin.rs` içindeki `uret` işlevine geçici olarak, `ornek_kucuk` senaryosunun
  `sonuc_yaz` çıktısını bir ortam değişkeninin gösterdiği dosyaya yazan birkaç satır eklendi ve
  `cargo test -p equiset-core --locked --test altin ornek_kucuk` çalıştırıldı (senaryo: v0.1.0 ile aynı
  yapılandırma, `input_name` "altin.xlsx"). Etikete hiçbir şey işlenmedi; worktree kaldırıldı.
- Doğrulama: SHA-256 değeri `git show v0.2.0:testdata/altin/1c-ornek_kucuk.json` içindeki `xlsx_sha256` ile
  aynıdır: `c62a7643f933633ee11c88626b9f6703dc07cfe4f746ca3f2c23e5200ff7d27d`.
- Veri tamamen sentetiktir; gerçek katılımcı verisi içermez.

## v0.3.0-ornek-kucuk-sonuc.xlsx

- Kaynak sürüm: `v0.3.0` etiketi.
- Üretim: v0.2.0 fikstürüyle aynı yöntem, `v0.3.0` ağacında.
- Doğrulama: SHA-256 değeri `git show v0.3.0:testdata/altin/1c-ornek_kucuk.json` içindeki `xlsx_sha256` ile
  aynıdır: `cbf105783fa93aa1a4169fb9d7a789609f9848add3f495a038a0f2621470a92d`.
- Veri tamamen sentetiktir; gerçek katılımcı verisi içermez.

## v0.3.1-ornek-kucuk-sonuc.xlsx

- Kaynak sürüm: `v0.3.1` etiketi (`bicim_surumu` 2).
- Üretim (24 Aralık 2026): v0.2.0 fikstürüyle aynı yöntem. `v0.3.1` ağacında, depo dışında geçici
  bir `git worktree` (`git worktree add --detach <geçici-dizin>/v031 v0.3.1`) açıldı;
  `crates/core/tests/altin.rs` içindeki `uret` işlevine, `sonuc_yaz` çağrısının hemen ardından,
  `ad == "ornek_kucuk"` iken baytları `EQUISET_FIKSTUR_YAZ` ortam değişkeninin gösterdiği dosyaya
  yazan birkaç satır geçici olarak eklendi ve şu komut çalıştırıldı:
  `EQUISET_FIKSTUR_YAZ=<depo>/testdata/surumler/v0.3.1-ornek-kucuk-sonuc.xlsx cargo test -p
  equiset-core --locked --test altin ornek_kucuk` (ayrı `CARGO_TARGET_DIR` ile). Etikete hiçbir
  şey işlenmedi; worktree `git worktree remove --force` ile kaldırıldı.
- Doğrulama: SHA-256 değeri `git show v0.3.1:testdata/altin/1c-ornek_kucuk.json` içindeki
  `xlsx_sha256` ile aynıdır: `19c75d6067a1f99b6000428cd2523778d7497d9da93087986d8c005588d52370`.
- Veri tamamen sentetiktir; gerçek katılımcı verisi içermez.

## v0.3.1-ozel-duzeyler-sonuc.xlsx

- Kaynak sürüm: `v0.3.1` etiketi (`bicim_surumu` 2). Amaç: verideki işaretli düzey adlarının
  (spec §4.3, Görev 5b) eski sürüm dosyasında bit düzeyinde aynı yeniden üretildiğini sınamak.
- Girdi: `testdata/ozel-duzeyler.xlsx`, `equiset-testdata-gen` ile belirlenimci
  (`cargo run -p equiset-testdata-gen --locked`; içeriği `testdata/README.md`'de). SHA-256:
  `7bd51f3662114ec3e55c0b07bf7d9fb1d057056e0ad02e9940264856c610f037`.
- Üretim (25 Aralık 2026): depo dışında geçici bir worktree açıldı
  (`git worktree add --detach <geçici-dizin>/v031 v0.3.1`); o ağaca geçici bir örnek,
  `crates/core/examples/fikstur_yaz.rs`, eklendi. Örnek aşağıdaki yapılandırmayı
  `serde_json::from_str` ile `AllocationConfig`'e çevirir, `Allocator::new` → `step(100_000)`
  (kabule dek) → `finish` → `sonuc_yaz` ile sonucu ikinci argümandaki dosyaya yazar. Komut, geçici
  ağaçta:
  `CARGO_TARGET_DIR=<geçici-dizin>/hedef-v031 cargo run -q --locked -p equiset-core --example
  fikstur_yaz -- <depo>/testdata/ozel-duzeyler.xlsx
  <depo>/testdata/surumler/v0.3.1-ozel-duzeyler-sonuc.xlsx`. Aynı komut ikinci kez geçici bir
  dosyaya çalıştırıldı; iki çıktı bayt bayt aynıdır. Etikete hiçbir şey işlenmedi; worktree
  `git worktree remove --force` ile kaldırıldı.
- Yapılandırma (v0.3.1 tipleriyle, örneğin içindeki metin):

  ```json
  {
    "input_name": "ozel-duzeyler.xlsx",
    "sheet": "Katılımcılar",
    "header_row": 1,
    "kimlik_sutunu": 0,
    "columns": [
      {"index": 0, "header": "Kimlik", "tur": "kullanilamaz", "dengelensin": false, "esit_dagit": false, "merges": []},
      {"index": 1, "header": "Yaş", "tur": "sayi", "dengelensin": true, "esit_dagit": false, "merges": []},
      {"index": 2, "header": "Durum", "tur": "secenek", "dengelensin": true, "esit_dagit": false,
       "merges": [{"from": ["Belki", "Bilmiyorum"], "to": "Diğer"}]},
      {"index": 3, "header": "Yanıt", "tur": "secenek", "dengelensin": true, "esit_dagit": true, "merges": []}
    ],
    "n_t": 20,
    "n_c": 20,
    "group_labels": ["Deney", "Kontrol"],
    "p_a": "0.05",
    "alfa": "0.05",
    "missing": "mean_indicator",
    "seed": "5",
    "created_at_unix_ms": 1700000000000
  }
  ```

- v0.3.1'in kurduğu düzeyler (örneğin standart hata çıktısı): `Durum` `Evet`, `Hayır`, `Missing`,
  `Other`, `eksik`, `Diğer` (4 metin `Diğer` + birleştirilen `Belki`, `Bilmiyorum`), `Eksik`
  (5 boş + 4 `Eksik` + 5 ` Eksik `); `Yanıt` `DOĞRU` (mantıksal ve metin), `YANLIŞ`, `TRUE`,
  `FALSE`, `Eksik`.
- SHA-256: `e6fea3c77f8a23add9a9527e3f81f23e990aab33ef71d18282f3eb3ad55c9acd`
  (`tests/parametreler.rs`, `fiksturler_donmus`).
- Sınayan testler: `tests/bicim3.rs` (`v031_ozel_duzeyler_ayni_uretilir`,
  `surum3_ingilizce_adlar_katilir`, `eski_surum_atamalari_ayni_uretilir`).
- Veri tamamen sentetiktir; gerçek katılımcı verisi içermez.

## v0.2.0-sablon.json ve v0.3.0-sablon.json

- Kaynak sürüm: `v0.2.0` ve `v0.3.0` etiketleri (şablon v0.2.0'da geldi; v0.1.0'da yoktu).
- Üretim: sonuç fikstürleriyle aynı yöntem. Her etiketin ağacında (geçici `git worktree`, depo dışında)
  `crates/core/tests/altin.rs` içindeki `uret` işlevine geçici olarak, `ornek_kucuk` senaryosunun
  yapılandırmasından `sablon_yaz(&Sablon::yapilandirmadan(&c))` çıktısını bir ortam değişkeninin
  gösterdiği dosyaya yazan birkaç satır eklendi ve `cargo test -p equiset-core --locked --test altin
  ornek_kucuk` çalıştırıldı (yapılandırma: sonuç fikstürleriyle aynı). Etiketlere hiçbir şey işlenmedi;
  worktree'ler kaldırıldı.
- İki etiketin çıktısı bayt bayt aynıdır (şablon biçimi v0.2.0 ile v0.3.0 arasında değişmedi).
  SHA-256, ikisi için de: `a7df9bde69006fc250990335693df1506d3994d3bb6d068a454370cfc1120803`.
- `sablon_surumu` 1'dir (sütunlarda `rol` alanı); `tests/sablon.rs` (`sablon_fiksturleri_donmus`) bu
  değeri sınar.
- Veri tamamen sentetiktir; gerçek katılımcı verisi içermez.

## bicim3-ornek-kucuk-sonuc.xlsx

- Sentetik `ornek-kucuk` sürüm 3 sonucu, Excel kopyasının (aşağıda) kaynağı olan dosyanın baytları; `4092d1a` commit'inin çekirdeğiyle (altın `ornek_kucuk` yapılandırması, `input_name` "altin.xlsx") geçici bir testten yazıldı, dondurulmuştur. SHA-256: `18b092e0381dec1dbea9a1255cde49f7ffe87356ad2088d54ac9b8de5466d552`. Sınayan testler: `tests/bicim3.rs` (`excel_kaydedilmis_okunur`, `eski_surum_atamalari_ayni_uretilir`).

## bicim3-excel-kaydedilmis-ornek-kucuk-sonuc.xlsx

- Sentetik `ornek-kucuk` sürüm 3 sonucu, Microsoft Macintosh Excel 16.0300'de (macOS; build 11219) açılıp kaydedildi; sonra yalnızca iki parça kişisel bilgiden temizlendi (`docProps/core.xml`'deki "son değiştiren" alanı ve `xl/workbook.xml`'deki kayıt klasörü yolu), öteki parçalar Excel'in yazdığı gibidir. SHA-256: `c2ffc55d7883ae94ae1c55d8fcaa2af403cfd10814ecb36b31d57371da9ac1c3`. Sınayan testler: `tests/bicim3.rs` (`excel_kaydedilmis_okunur`, `eski_surum_atamalari_ayni_uretilir`).

## Sürüm 1 dosyalarının okunması

v0.1.0, v0.2.0 ve v0.3.0 fikstürleri `bicim_surumu` 1'dir (sütunlarda `role` alanı). `parametreler_oku` sürüm 1'in `config`'ini
`crates/core/src/io/eski.rs` içindeki tek çeviriden (`rol_cevir`, spec §5) geçirir: `id` →
`kimlik_sutunu`; `numeric` → sayı + dengelensin; `categorical` → seçenek + dengelensin; `stratum` →
seçenek + dengelensin + orantılı dağıt; `unused` ve kimliğin türü → `kullanilamaz`, kapalı; `alfa` = 0,05.
Birden fazla `id` reddedilir. `tests/parametreler.rs` (`v010_v020_v030_fikstur_okunur`,
`fiksturler_donmus`) üçünü de sınar.

Şablon olarak okunurken (`sablon_oku`) sürüm 1 sonuç dosyaları ve sürüm 1 şablon JSON'ları aynı
`rol_cevir`'den, ama Parametreler çevirisinden ayrı bir yoldan (`v1_sablon`, `v1_sablon_json`) geçer:
`unused`'ın ve kimliğin türü "bilinmiyor" (`null`) kalır ve eşleştirmede yeni dosyadan önerilir.
`tests/sablon.rs` (`v010_sonucu_sablon_olur`, `v030_sonuc_xlsx_sablon_olarak_okunur`,
`v020_v030_sablon_json_okunur`) ve `tests/sablon_eslestir.rs` (`v010_sonucu_eslesir`,
`v030_xlsx_unused_tarih_kullanilamaz_onerilir`) sınar.

## Sürüm 2 ve 3; makine değerlerinin çevrilmesi

`bicim_surumu` 2 (v0.3.1) alanları bugünkü tiplerle okunur. Sürüm 3 (v0.4.0) `config.dil`'i,
`sayfalar` eşlemesini (görev → sayfa adı), işaretli düzeyleri (`Duzey`: verideki değer düz metin,
`{"ozel": "diger" | "eksik" | "dogru" | "yanlis"}`) ve yapılı tabaka etiketlerini (`TabakaEtiketi`)
ekler; `sablon_surumu` de 3'tür. Sürüm 1–2 dosyalarında ve şablonlarında Türkçe yazılmış makine
değerleri okunurken sürüm 3'ün yapısına çevrilir (`io::eski::sonuc_duzeylerini_cevir`,
`sablon_duzeylerini_cevir`; spec §4.3): `Diğer`, `Eksik`, `DOĞRU`, `YANLIŞ` işaretli düzeye;
`Tüm katılımcılar`, `Az kişili seçenekler`, `Az kişili seçenekler + …` ve `a × b` tabaka
etiketine. Sürüm 3'te düz metin her zaman verideki değerdir. 0 ve negatif sürüm reddedilir.

Verideki hücreler için ayrı bir kural vardır (spec §4.3, Görev 5b; v0.3.1'in davranışı): veride
işaretli bir düzeyin adıyla birebir aynı yazılmış metin (baştan ve sondan kırpıldıktan sonra,
büyük/küçük harfe duyarlı) o düzeye katılır. Sürüm 1–2 dosyaları yeniden üretilirken yalnızca
Türkçe adlar (`Diğer`, `Eksik`, `DOĞRU`, `YANLIŞ`), sürüm 3'te Türkçe ve İngilizce adlar
(`Other`, `Missing`, `TRUE`, `FALSE`) katılır (`Allocator::surumle`, `encode_surumle`,
`level_key_surumle`; adlar `metin::TANINAN`'dan). `tests/bicim3.rs`
(`eski_surum_atamalari_ayni_uretilir`) bu dizindeki her sonuç dosyasının atamasını dosyanın
sürümünün kuralıyla yeniden üretir ve dosyadakiyle bit düzeyinde karşılaştırır.
`tests/bicim3.rs` (`eski_surumler_okunur`, `eski_metinler_isaretli_duzeye_cevrilir`,
`surum_sifir_reddedilir`) ve `tests/parametreler.rs` (`v031_fikstur_okunur`) sınar.

## Faz 4 uyumluluk kuralı

`parametreler_oku` her alanı zorunlu tutar ve iç tiplerin hepsi `#[serde(deny_unknown_fields)]` taşır
(`AllocationConfig`, `KriterOzeti`, `Uyari` vb.). Bu yüzden bu tiplerden birine eklenen her alan, eski
sonuç dosyalarının okunmasını bozar. Eklemeli her değişiklik ya `BICIM_SURUMU`'nu artırmalı ya da yeni alanda
`#[serde(default)]` kullanmalıdır. Yayımlanan her sürüm için bu dizine bir fikstür eklenir ve
`tests/parametreler.rs` onu okuyarak sınar.
