# Faz 1 performans ölçümü

1.000 kişi × 15 sütun (`testdata/buyuk-1000.xlsx`; Yaş, Boy, Kilo, Puan 1–6 sayısal; Cinsiyet, Öğrenim düzeyi, İl, Şube kategorik; Kimlik ve Ad kullanılmıyor), n_t = n_c = 300 (m = 600 / N = 1.000). İki yapılandırma: tabakasız (İl kategorik değişken) ve İl tabakalı. Her p_a (0,05 / 0,01 / 0,001; hepsi nominal, χ² yaklaşımı) için tohumlar 1..=5.

Ölçüm programı: `crates/core/examples/performans.rs` (`std::time::Instant`; girdi `include_bytes!` ile gömülü). Çekirdek kitaplık saati okumaz; saat yalnızca bu örnekte kullanılır.

## Makine

- CPU: Apple M2
- İşletim sistemi: macOS 27.2.1 (Darwin 27.2.0)
- Rust: rustc 1.100.1 (20ddd0171 2026-11-25)
- wasmtime: 48.0.11 (4a166e807 2026-12-04), `tools.env` sabiti v48.0.11; aarch64-macos sürümü indirildi. (`tools.env`'deki SHA-256 x86_64-linux arşivine aittir, bu makinede doğrulanmadı.)

## Komutlar

```
cargo run --release -p equiset-core --example performans
cargo build --release -p equiset-core --target wasm32-wasip1 --example performans
wasmtime run target/wasm32-wasip1/release/examples/performans.wasm
```

## Sonuçlar

Hücreler "medyan / en kötü" biçimindedir (5 tohum üzerinden); süreler saniye. "toplam" = new + çekim + finish + sonuc_yaz. "finish" denge raporunu içerir.

### Yerel (`--release`)

| Yapılandırma | p_a (nominal) | new | çekim süresi | çekim sayısı | finish | sonuc_yaz | toplam |
|---|---|---|---|---|---|---|---|
| tabakasız | 0.05 | 0.0203 / 0.0411 | 0.0008 / 0.0012 | 32 / 45 | 0.0001 / 0.0002 | 0.0130 / 0.0179 | 0.0344 / 0.0599 |
| tabakasız | 0.01 | 0.0203 / 0.0206 | 0.0040 / 0.0059 | 153 / 227 | 0.0001 / 0.0001 | 0.0130 / 0.0133 | 0.0375 / 0.0399 |
| tabakasız | 0.001 | 0.0203 / 0.0206 | 0.0176 / 0.0774 | 672 / 2967 | 0.0001 / 0.0001 | 0.0131 / 0.0132 | 0.0515 / 0.1108 |
| İl tabakalı | 0.05 | 0.0200 / 0.0202 | 0.0003 / 0.0014 | 13 / 51 | 0.0001 / 0.0002 | 0.0132 / 0.0132 | 0.0336 / 0.0349 |
| İl tabakalı | 0.01 | 0.0200 / 0.0202 | 0.0037 / 0.0134 | 140 / 505 | 0.0001 / 0.0001 | 0.0132 / 0.0133 | 0.0370 / 0.0468 |
| İl tabakalı | 0.001 | 0.0200 / 0.0201 | 0.0099 / 0.1358 | 375 / 5101 | 0.0001 / 0.0002 | 0.0132 / 0.0132 | 0.0433 / 0.1692 |

### wasm32-wasip1 (`--release`, wasmtime)

| Yapılandırma | p_a (nominal) | new | çekim süresi | çekim sayısı | finish | sonuc_yaz | toplam |
|---|---|---|---|---|---|---|---|
| tabakasız | 0.05 | 0.0256 / 0.0266 | 0.0014 / 0.0020 | 32 / 45 | 0.0002 / 0.0002 | 0.0179 / 0.0185 | 0.0454 / 0.0461 |
| tabakasız | 0.01 | 0.0256 / 0.0256 | 0.0067 / 0.0098 | 153 / 227 | 0.0002 / 0.0002 | 0.0178 / 0.0179 | 0.0503 / 0.0535 |
| tabakasız | 0.001 | 0.0257 / 0.0260 | 0.0291 / 0.1283 | 672 / 2967 | 0.0002 / 0.0002 | 0.0179 / 0.0181 | 0.0726 / 0.1718 |
| İl tabakalı | 0.05 | 0.0252 / 0.0255 | 0.0006 / 0.0022 | 13 / 51 | 0.0001 / 0.0002 | 0.0179 / 0.0182 | 0.0441 / 0.0455 |
| İl tabakalı | 0.01 | 0.0252 / 0.0252 | 0.0061 / 0.0222 | 140 / 505 | 0.0001 / 0.0002 | 0.0179 / 0.0180 | 0.0494 / 0.0653 |
| İl tabakalı | 0.001 | 0.0253 / 0.0256 | 0.0165 / 0.2243 | 375 / 5101 | 0.0002 / 0.0002 | 0.0180 / 0.0182 | 0.0603 / 0.2680 |

Çekim sayıları yerel ve wasm'da aynıdır (aynı tohum, aynı sonuç).

## Planın beklentisiyle karşılaştırma

Plan "birkaç saniye" bekliyordu. Ölçülen en kötü toplam süre yerelde 0,17 s (İl tabakalı, p_a = 0,001, tohum 4: 5.101 çekim), wasmtime altında 0,27 s; yani beklentinin yaklaşık 10 kat altında. p_a = 0,05 ve 0,01'de toplam her iki ortamda 0,07 s'nin altında. Süre sabit maliyetlerin (new ≈ 20–26 ms: xlsx okuma ve kodlama; sonuc_yaz ≈ 13–18 ms) ve p_a küçüldükçe artan çekim sayısının toplamıdır; çekim başına maliyet yerelde ≈ 26 µs, wasm'da ≈ 44 µs. Eşik kapısı yoktur; bu belge yalnızca ölçümü kaydeder. Çekim sayısı tohuma çok bağlıdır (p_a = 0,001'de 156 ile 5.101 arası); en kötü durum için tek tohum yeterli değildir, 5 tohumun en kötüsü rapor edilmiştir.

## Permütasyon yolu

`buyuk-1000` seyrek tablo içermediği için permütasyon yolu bu ölçümlerde çalışmaz. Maliyeti B·(n_t+n_c)·(seyrek kategorik sayısı) ile ölçeklenir; örneğin N = 1000, n_t+n_c = 100 ve her biri 40 düzeyli beş seyrek kategorik değişkenle yerelde ölçülen süre ≈ 82 ms'dir. Seyrek kategorik içeren yapılandırma aşağıda "Faz 2c: seyrek kategorik" bölümünde ölçüldü.

## kalan_kisi (canlı kişi sayısı)

| Girdi | Yöntem | Süre (yerel, `--release`) |
|---|---|---|
| 20.000 satır × 100 sayısal sütun, her hücrede ~%1 eksik (bellekte kurulu sayfa) | `ExcludeRows`, 100 sütun açık | ≈ 40 ms (ilk koşu 65 ms; 3 koşu: 65 / 40 / 40) |

Ölçüm: `cargo test -p equiset-core --release --test istatistik --locked -- --ignored kalan_kisi_suresi --nocapture`. Hedef ≤ 50 ms; testteki üst sınır 250 ms (CI payı).

## Faz 2c: seyrek kategorik

- Makine: Apple M2
- Tarih: 12 Aralık 2026
- Komut: `cargo run --release -p equiset-core --example performans` (yerel, `--release`; seyrek satırlar çıktının sonundadır)
- Girdi: bellekte üretilen 1.000 satır, 15 sütun (Kimlik, Ad, 8 sayısal, 5 kategorik); her kategorik değişkenin 40 düzeyi var: 5 sık düzey kalanı paylaşır, 35 düzeyin her biri 1–3 kişidedir. Üretim sabit tohumlu SplitMix64 ile deterministiktir; dosya depoya girmez. n_t = n_c = 300, 5 tohum (1–5), medyan / en kötü.
- K (tasarım matrisi değişkeni) = 5 × (düzey − 1) + 8 sayısal. "Diğer" kapalı: K = 203; "Diğer" açık (35 seyrek düzey → "Diğer", 6 düzey): K = 33.

| Yapılandırma | p_a (nominal) | new | çekim süresi | çekim sayısı | finish | sonuc_yaz | toplam |
|---|---|---|---|---|---|---|---|
| Seyrek, "Diğer" kapalı | 0.05 | sınır aşıldı (K = 203 > 200, `DEGISKEN_SAYISI_COK_FAZLA`) | – | – | – | – | – |
| Seyrek, "Diğer" kapalı | 0.01 | sınır aşıldı (K = 203 > 200, `DEGISKEN_SAYISI_COK_FAZLA`) | – | – | – | – | – |
| Seyrek, "Diğer" açık | 0.05 | 0.0333 / 0.0391 | 0.0013 / 0.0020 | 25 / 29 | 0.0002 / 0.0005 | 0.0157 / 0.0248 | 0.0493 / 0.0664 |
| Seyrek, "Diğer" açık | 0.01 | 0.0269 / 0.0272 | 0.0024 / 0.0053 | 53 / 118 | 0.0002 / 0.0002 | 0.0155 / 0.0155 | 0.0452 / 0.0480 |

Süreler saniye, "medyan / en kötü". Bu yapılandırmada "Diğer" kapalıyken 40 düzeyli beş değişken K sınırını (200) aşar; kullanıcı düzeyleri birleştirmek zorundadır. Birleştirilince süre `buyuk-1000` ölçümleriyle aynı mertebededir (toplam < 0,07 s).

Seyrek senaryo yalnız p_a 0,05 ve 0,01 ile ölçüldü; 0,001 ölçülmedi (bu bölümün amacı K sınırı ve seyrek düzeylerin maliyetini görmek; p_a = 0,001 etkisi `buyuk-1000` tablosunda zaten var).
