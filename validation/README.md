# R ile doğrulama

Karar 1 ölçütü (r, M, k_etkin, a) ve `math` modülündeki sayısal işlevler, bağımsız yazılmış R betikleriyle
çapraz denetlenir. Beklenen değerler `validation/beklenen/*.json` içinde depoya işlenir; Rust testi
(`cargo test -p equiset-core --test dogrulama`) R gerektirmez, bu JSON'ları okur.

Tolerans: sayısal işlevlerde saf göreli `|x − y| ≤ 1e-9·|y|` (y = 0 ise x = 0; olasılıklarda R değeri
`1e-12`'den küçükse Rust değerinin `1e-12`'den küçük olması yeter); `a` için saf göreli `1e-9`;
`M` için `|ΔM| ≤ 1e-9·max(|M|, 1e-6·a)` (`kotu_kosullu`: `1e-6`); `r`, `k_etkin` birebir.

## Yeniden üretme

R 4.6.1, yalnızca base + stats.

```sh
# 1. Girdiler (Allocator ile sabit tohumdan atama; validation/girdiler/ altına yazılır)
cargo run -p equiset-core --example dogrulama_girdileri

# 2. Beklenen değerler (validation/beklenen/ altına yazılır)
Rscript validation/kriter.R
Rscript validation/matematik.R

# 3. Denetim
cargo test -p equiset-core --test dogrulama
Rscript validation/karsilastir.R     # betikleri geçici dizine yazdırıp depodakiyle karşılaştırır
```

**Kural: girdi ya da betik değişince JSON'u yeniden üretin.** JSON içindeki `ozetler`, girdi CSV'lerinin ve
betiklerin SHA-256 özetleridir; Rust testi bunları diskle karşılaştırır ve tutmazsa
"validation/ altındaki beklenen değerler eski" iletisiyle düşer.

## Dosyalar

- `girdiler/<ad>-{matris,tabaka,atama,ozet}.csv`: kodlanmış matris (`{:.17e}`), kişi başına tabaka sırası,
  kişi başına `T`/`C`/`U`, `p_a` değerleri ve tabaka sütunu maskesi.
  Senaryolar: `tabakasiz` (buyuk-1000), `tabakali` (tabakali-600), `tabakali_birlesik` (tabakali-600, n 50/50: Trabzon birleşir), `kotu_kosullu` (X4 ≈ X1 + X2 gürültülü, özdeğer oranı eşiğin hemen üstünde; X5 ≈ X1 − X3, eşiğin çok altında).
- `ortak.R`: CSV/JSON yardımcıları ve ölçüt (tasarım §5.6 kurallarıyla).
- `kriter.R`, `matematik.R`: JSON üretir (`[çıktı_dizini]` verilebilir). `kriter.R` 1e-9 senaryolarında
  özdeğer boşluğu koşulunu (`bosluk_tamam`) da yazar.
- `karsilastir.R`: depodaki JSON'u yeni üretilenle karşılaştırır (özetler birebir); değerler anahtara göre
  toleranslıdır (platformlar arası son bit farkı için, ör. macOS ↔ Linux):
  `*.bosluk_oran_sifir` (gürültü düzeyinde atılan özdeğer oranı) eski ve yeni ikisi de `≤ 1e-12` ise geçer;
  `kotu_kosullu.*` göreli `1e-6` (Rust testindeki senaryo toleransı); diğer her şey göreli `1e-12`
  (y = 0 ise x = 0). Anahtar kümesi farklıysa yalnız eskide/yalnız yenide olan anahtarlar yazdırılır.
  Fark varsa çıkış kodu 1.
- `matematik.R` ızgara argümanları platformdan bağımsız olmalıdır (anahtar argüman metninden kurulur):
  `qchisq`/`qt`/`which.min` ile hesaplanan noktalar, `beklenen/matematik.json` anahtarlarından alınan sabitlerle
  dondurulmuştur; yeni nokta eklerken de değeri sabit olarak yazın.
