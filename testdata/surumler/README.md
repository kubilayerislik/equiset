# Sürüm fikstürleri

Eski sürümlerin ürettiği sonuç dosyaları; yeni sürümlerin bunları okuyabildiğini sınar.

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

## Sürüm 1 dosyalarının okunması

Bu üç fikstür `bicim_surumu` 1'dir (sütunlarda `role` alanı). `parametreler_oku` sürüm 1'in `config`'ini
`crates/core/src/io/eski.rs` içindeki tek çeviriden (`rol_cevir`, spec §5) geçirir: `id` →
`kimlik_sutunu`; `numeric` → sayı + dengelensin; `categorical` → seçenek + dengelensin; `stratum` →
seçenek + dengelensin + eşit dağıt; `unused` ve kimliğin türü → `kullanilamaz`, kapalı; `alfa` = 0,05.
Birden fazla `id` reddedilir. `tests/parametreler.rs` (`v010_v020_v030_fikstur_okunur`,
`fiksturler_donmus`) üçünü de sınar.

## Faz 4 uyumluluk kuralı

`parametreler_oku` her alanı zorunlu tutar ve iç tiplerin hepsi `#[serde(deny_unknown_fields)]` taşır
(`AllocationConfig`, `KriterOzeti`, `Uyari` vb.). Bu yüzden bu tiplerden birine eklenen her alan, eski
sonuç dosyalarının okunmasını bozar. Eklemeli her değişiklik ya `BICIM_SURUMU`'nu artırmalı ya da yeni alanda
`#[serde(default)]` kullanmalıdır. Yayımlanan her sürüm için bu dizine bir fikstür eklenir ve
`tests/parametreler.rs` onu okuyarak sınar.
