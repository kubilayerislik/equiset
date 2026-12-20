# R ile doğrulama

> `validation/girdiler/` ve `validation/beklenen/` altındaki dosyalar aşağıdaki komutlarla otomatik üretilir; elle düzenlemeyin. CSV ve JSON yorum satırı taşıyamadığı için bu not burada durur.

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
cargo run -p equiset-core --example analiz_girdileri

# 2. Beklenen değerler (validation/beklenen/ altına yazılır)
Rscript validation/kriter.R
Rscript validation/matematik.R
Rscript validation/denge.R
Rscript validation/analiz.R

# 3. Denetim
cargo test -p equiset-core --test dogrulama --test dogrulama_denge --test dogrulama_analiz
Rscript validation/karsilastir.R     # betikleri geçici dizine yazdırıp depodakiyle karşılaştırır
```

**Kural: girdi ya da betik değişince JSON'u yeniden üretin.** JSON içindeki `ozetler`, girdi CSV'lerinin ve
betiklerin SHA-256 özetleridir; Rust testi bunları diskle karşılaştırır ve tutmazsa
"validation/ altındaki beklenen değerler eski" iletisiyle düşer.

## Dosyalar

- `girdiler/<ad>-{matris,tabaka,atama,ozet}.csv`: kodlanmış matris (`{:.17e}`), kişi başına tabaka sırası,
  kişi başına `T`/`C`/`U`, `p_a` değerleri ve tabaka sütunu maskesi.
  Senaryolar: `tabakasiz` (buyuk-1000), `tabakali` (tabakali-600), `tabakali_birlesik` (tabakali-600, n 50/50: Trabzon birleşir), `kotu_kosullu` (X4 ≈ X1 + X2 gürültülü, özdeğer oranı eşiğin hemen üstünde; X5 ≈ X1 − X3, eşiğin çok altında).
- `girdiler/<ad>-ham.csv`: kişi başına grup (`T`/`C`/`U`) ve denge değişkenlerinin gözlenen değerleri
  (başlık `s:<sayısal>`, `k:<kategorik>`; sayısal `{:.17e}`/`NA`, kategorik düzey metni, eksik: `Eksik`).
  Dört senaryo yukarıdakilerdir; ek olarak iki senaryo daha vardır: `denge_seyrek` (40 kişi: 2×2 seyrek Fisher, 3 düzeyli seyrek permütasyon,
  toplamı 0 olup düşen düzey, MeanIndicator'da `Eksik` düzeyi ve gösterge satırı, iki grupta sıfır varyanslı sayısal) ve
  `denge_haric` (aynı veri, ExcludeRows). Senaryolar `crates/core/tests/senaryolar/mod.rs` içinde kurulur; örnek ve
  `dogrulama_denge` testi aynı kodu kullanır. Altıncı senaryo `denge_kapali` (100 kişi, ExcludeRows): dengelenen `Yas`
  (6 eksik) ve `Cins` ile, dengelenmeyip APA tablosuna giren kapalı bilgiler `Boy` (sayı, 20 eksik: Welch t ve
  "Eksik: Boy" gösterge satırı), `Bolge` (3 düzey + "Eksik" düzeyi: ki-kare) ve `Ikili` (seyrek 2×2: Fisher).
  Kapalı sütunlar `-ham.csv`'de dengelenenlerin ardından aynı `s:`/`k:` biçimiyle yazılır; `denge.R` aynı formüllerle
  hesaplar, Rust testi `rapor.satirlar` ile `kapali_satirlar`'ı birlikte denetler. ExcludeRows yalnız dengelenen
  sütunlardaki eksik kişileri düşürür, kapalılardaki eksikler kalır. Atama gerçek `Allocator` çıktısıdır (ham.csv'deki
  `grup` yazılır). Bu iki senaryonun grupları kodda sabitlenir (yalnız `-ham.csv` yazılır).
- `ortak.R`: CSV/JSON yardımcıları ve ölçüt (tasarım §5.6 kurallarıyla).
- `denge.R`: `beklenen/denge.json` (SMD, `t.test`, `chisq.test(correct = FALSE)`, `fisher.test`; seyrek çok düzeyli
  tabloda `chisq.test(simulate.p.value = TRUE, B = 1e6)` p'si `set.seed(1)` ile). Anahtar:
  `<senaryo>|<değişken>|<düzey ya da ->|<alan>`; testler `<değişken>|-|{test,istatistik,df,p}` altındadır
  (test: 1 Welch, 2 ki-kare, 3 Fisher, 4 permütasyon); tanımsız değerin anahtarı yoktur.
  Rust testi (`dogrulama_denge`): p saf göreli `1e-9` (R < 1e-12 ise Rust < 1e-12), SMD/t/X² için
  `|Δ| ≤ 1e-9·max(|y|, 1e-6)`, df saf göreli `1e-9`, permütasyon p'si için
  `|Δ| ≤ 4·sqrt(p(1−p)/10000) + 1e-4` (Rust B = 10000, R B = 1e6); test türü birebir.
- **Analiz modu (v0.5.0, Görev 9).** `girdiler/analiz_<ad>-{kisi,atama,ozet}.csv`
  (`crates/core/examples/analiz_girdileri.rs`; yalnızca `test-helpers` özelliğiyle derlenir, dev
  bağımlılığı bunu açar). Senaryolar `crates/core/tests/analiz_senaryolar/mod.rs` içinde kurulur;
  örnek ve `dogrulama_analiz` testi aynı kodu kullanır:
  `tabakasiz` (ornek-kucuk 10/10, ayrılma yok), `tabakali` (tabakali-600 30/30, tabakaya ve gruba göre
  değişen ayrılma), `bos_tabaka` (aynı tasarım; bir tabakanın Kontrol grubu tamamen ayrılmış, Deney'de
  iki sonuç: gözlenen atamada düşer, referans atamalarının yaklaşık yarısında düşer),
  `kucuk` (ornek-kucuk, 2 Deney + 3 Kontrol sonucu: iki türden her zaman uç atama, bütün gerçek
  sayılar aralığı, K1/K2/K5 açık). Hepsi sayı sonucu, α = 0,05.
  - `-kisi.csv`: atanan her kişi, persons sırasıyla: `tabaka` (plan dizini), `grup` (`T`/`C`), `y`
    (`{:.17e}` ya da `NA`).
  - `-atama.csv`: çekirdeğin çektiği B = 10.000 kabul edilmiş referans ataması (`KosulluCekici::blok`,
    blok 0..100, kabul sırasıyla); satır başına kişi başına bir karakter (`1` Deney, `0` Kontrol).
  - `-ozet.csv`: `tabaka_sayisi`, `alfa`, `b`.
  - `analiz.R` bunlardan bağımsız olarak hesaplar: τ̂, D_b, c_b, her zaman uç (genişletilmiş tanım),
    p₊, p₋, p, aralık (kökler ile ve sayımla, iki ayrı anahtar), ayrılma p'si, WWC sınıfları, grup
    özetleri, g, histogram, sayaçlar. Anahtar `<senaryo>|<alan>`; çekirdeğin vermediği değerin anahtarı
    yoktur, varlık `*_var` alanlarında 0/1'dir. Analiz örneğinde denge (K3) denetlenmez.
  - Rust testi (`dogrulama_analiz`) aynı senaryoları uçtan uca `Analiz` ile çalıştırır. Birebir:
    sayımlar, p₊/p₋/p, en küçük p, ayrılma p'leri, bayraklar, WWC sınıfları, varlık alanları, histogram
    sıklıkları. Göreli `1e-9` (y = 0 ise x = 0): τ̂, aralık sınırları, g, grup ortalaması ve SS'si, MC SE,
    ayrılma oranı ve farkı, tasarım ağırlıkları. Histogram sınırları: `|Δ| ≤ 1e-9·max(|y|, son − ilk)`.
    R'da olup çekirdekte karşılığı olmayan anahtar da hatadır.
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
