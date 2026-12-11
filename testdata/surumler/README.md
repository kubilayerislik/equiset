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

## Faz 4 uyumluluk kuralı

`parametreler_oku` her alanı zorunlu tutar ve iç tiplerin hepsi `#[serde(deny_unknown_fields)]` taşır
(`AllocationConfig`, `KriterOzeti`, `Uyari` vb.). Bu yüzden bu tiplerden birine eklenen her alan, eski
sonuç dosyalarının okunmasını bozar. Eklemeli her değişiklik ya `BICIM_SURUMU`'nu artırmalı ya da yeni alanda
`#[serde(default)]` kullanmalıdır. Yayımlanan her sürüm için bu dizine bir fikstür eklenir ve
`tests/parametreler.rs` onu okuyarak sınar.
