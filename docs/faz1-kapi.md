# Faz 1 çıkış kapısı

Tarih: 10 Aralık 2026 · Kaynak: `docs/superpowers/specs/2026-12-10-faz1-cekirdek-design.md` §8 · Dal: `faz1c` (1a ve 1b `main`'e birleşti: #1 `242a3fd`, #2 `6694973`)

Bu belge, tasarım §8'in yedi bitti tanımı maddesinin her biri için durumu, kanıtı ve ilgili commit'leri kaydeder. Durum değerleri: **geçti** ya da **kaldı**. Kanıt olarak gösterilen testlerin hepsi `pnpm ci:yerel` ve CI'da koşar (aksi belirtilmedikçe).

## Kapı tablosu

| # | Madde (§8) | Durum | Kanıt | Commit'ler |
| --- | --- | --- | --- | --- |
| 1 | Özellik testleri: grup ve tabaka sayıları tam, tabaka taşmıyor, aynı tohum aynı sonuç | **geçti** | `crates/core/tests/rerand.rs`: `ayni_tohum_ayni_atama_farkli_tohum_farkli`, `tabaka_sayilari_tam`, `sonuc_adim_bolunmesinden_bagimsiz` (proptest); `tests/strata.rs`: `paylastirma_garantileri` (proptest: kontenjan toplamları, taşma yok), `esitlik_tohuma_bagli_ve_belirlenimci`; `tests/tekrar_uretim.rs`: `tekrar_uretim_altin_dosyayla_ayni` (bit düzeyinde); 1c'de `tests/sonuc.rs`: `ayni_sonuc_ayni_bayt` | `f7b94b3`, `efb1b8b`, `43467b5`, `881f3e1` |
| 2 | p_a = 1 iken M ~ χ²(r); kabul oranı p_a'nın ±%20'si içinde (≥ 200 kabul) | **geçti** | `tests/istatistik.rs`: `ki_kare_uyumu_tabakasiz`, `ki_kare_uyumu_tabakali`, `ki_kare_uyumu_tabakali_birlesik` (2.000 çekim, KS D < 1,628/√n); `kabul_orani_p05`, `kabul_orani_p01`, `kabul_orani_p001` (en az 200 kabul; p_a = 0,001 testi `#[ignore]`, CI `istatistik` işinde `--release --ignored`; yerel `ci:yerel` 4. adım koştu ve geçti). Bu testler 1b'de yazıldı; 1c değiştirmedi | `43467b5`, `039be3c` |
| 3 | M, r, a, SMD, Welch t, ki-kare R ile 1e-9 | **geçti** | Ölçüt: `tests/dogrulama.rs` (`kriter_tabakasiz_r_ile_ayni`, `kriter_tabakali_r_ile_ayni`, `kriter_tabakali_birlesik_r_ile_ayni`, `kriter_kotu_kosullu_r_ile_ayni`, `matematik_r_ile_ayni`, özet denetimleri) ve `validation/{kriter,matematik}.R`. Denge: `tests/dogrulama_denge.rs` (`denge_tabakasiz_r_ile_ayni`, `denge_tabakali_r_ile_ayni`, `denge_tabakali_birlesik_r_ile_ayni`, `denge_kotu_kosullu_r_ile_ayni`, `denge_seyrek_r_ile_ayni`, `denge_haric_r_ile_ayni`, `denge_senaryo_kapsami`, `denge_ozet_denetimi`) ve `validation/denge.R`; Welch t, `chisq.test(correct = FALSE)`, `fisher.test`, SMD ve seyrek tablolarda permütasyon (R B = 1e6, 4σ + 1e-4). Tolerans kuralları tasarım §6.4. Rust testleri depodaki `validation/beklenen/*.json`'u okur (R gerektirmez); R betikleri CI `dogrulama.yml` işinde yeniden üretilip karşılaştırılır | `c99a2f6`, `e2db23a`, `ab684a0`, `0a75c40`, `5be6816` |
| 4 | Altın dosyalar birebir; Atama sayfası gidiş-dönüşü bit düzeyinde aynı | **geçti** | `tests/altin.rs`: `ornek_kucuk`, `eksik_veri_ortalama`, `eksik_veri_disarida`, `tabakali_600`, `cokme` (xlsx SHA-256 + anlamsal sayfa dökümleri), `cokme_girdisi_donmus`; `tests/sonuc_atama.rs`: `gidis_donus_testdata` (her `testdata` dosyası; kodlama ve `StrataPlan` bit düzeyinde aynı), `esittir_ile_baslayan_metin_metin_kalir`, `tarih_hucreleri_tarih_kalir`, `hata_hucresi_eksik_kalir`, `yinelenen_ve_bos_basliklar_gidis_donus`, `ek_sutun_ad_cakismasi_sonek_alir`; `tests/sonuc.rs`: Parametreler anahtarları, kritik değerlerin metin ve kayıpsız olması, JSON parçalama ve kısaltma. Yenileme kuralı: `testdata/altin/README.md`. CI: PR #3 `ci` işi ([48639331154](https://github.com/kubilayerislik/equiset/actions/runs/48639331154)) altın xlsx baytlarını x86_64 Linux'ta doğruladı; `dogrulama` işi ([48639331147](https://github.com/kubilayerislik/equiset/actions/runs/48639331147)) R denge karşılaştırmasını Linux'ta geçti | `2d4db9e`, `881f3e1`, `e903417`, `d7803d2`, `b963d15` |
| 5 | 1.000 kişi × 15 değişkende atama süresi ölçülüp `docs/faz1-performans.md`'ye kaydedilmiş | **geçti** | `docs/faz1-performans.md`: Apple M2, `crates/core/examples/performans.rs`; en kötü toplam süre yerelde 0,17 s (İl tabakalı, p_a = 0,001, 5.101 çekim), wasmtime altında 0,27 s; p_a = 0,05 ve 0,01'de her iki ortamda 0,07 s'nin altında (plan beklentisi "birkaç saniye"; eşik kapısı yoktur) | `b80544a` |
| 6 | `scripts/check-core-deps.sh` ve mevcut CI geçiyor; çekirdekte `std` aşkın kayan nokta yöntemi yok (Clippy) | **geçti** (yerel kısıt aşağıda) | `pnpm ci:yerel` 1–11. adımlar geçti: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings` (platforma bağlı kayan nokta yöntemlerinin yasağı dahil), `cargo test --workspace --locked` (238 test), istatistik (`--release --ignored`), `scripts/check-core-deps.sh`, `testdata` yeniden üretimi (değişmedi), `pnpm install`, birim testleri, `pnpm build`, `tsc --noEmit`. 12. adım (e2e): Chromium ve WebKit 18 test geçti; bu makinede Firefox başlamadı (aşağıya bakın). CI işleri: `ci` (tek iş, `pnpm ci:yerel`), `istatistik`, `wasm-esitlik`; `dogrulama.yml` içinde `dogrulama` | `2c52be8`, `039be3c`, `43467b5`, `881f3e1` |
| 7 | Tekrar üretilebilirlik ve altın testleri `wasm32-wasip1` altında da geçiyor, yerel sonuçla aynı | **geçti** | CI `wasm-esitlik` işi: `cargo test -p equiset-core --target wasm32-wasip1 --locked --test tekrar_uretim --test altin` (wasmtime 48.0.11, sürüm ve SHA-256 `tools.env`'de). PR #3 CI çalıştırmasında ([48639331154](https://github.com/kubilayerislik/equiset/actions/runs/48639331154)) `wasm-esitlik` işi `altin` 6/6 ve `tekrar_uretim` 1/1 geçti; aynı çalıştırmada `ci` işi (x86_64 Linux) aynı altın dosyaları yerel olarak doğruladı. Altınlar Apple M2'de üretildiği için bu, aarch64 macOS, x86_64 Linux ve wasm32 arasında bayt eşitliğidir. 1c görev 6'da wasmtime 48.0.11 ile yerelde de koşuldu (`tekrar_uretim` 1/1, `altin` 6/6). Bu makinede şu an wasmtime kurulu olmadığından `ci:yerel` 5. adımı atladı (betik bunu bildirir) | `43467b5`, `d7803d2`, `b80544a` |

Sonuç: yedi maddenin yedisi geçti. Tasarımın kapı tanımı karşılanmıştır; aşağıdaki "açık kalanlar" kapıyı engellemez, ama gizlenmemelidir.

## `pnpm ci:yerel` sonucu (10 Aralık 2026, Apple M2, macOS)

| Adım | Sonuç |
| --- | --- |
| 1 fmt, 2 clippy, 3 cargo test (238 test) | geçti |
| 4 istatistik testleri (`--release`, `--ignored`) | geçti |
| 5 yerel = wasm32 (wasmtime) | **atlandı** (wasmtime bu makinede yok; CI `wasm-esitlik` işi koşar) |
| 6 çekirdek bağımlılık denetimi, 7 testdata yeniden üretimi | geçti |
| 8 pnpm install, 9 birim testleri, 10 build, 11 tsc | geçti |
| 12 e2e (chromium firefox webkit) | Chromium ve WebKit: 18 test geçti. **Firefox: 9 test başlatılamadı** (`browserType.launch: Failed to launch the browser process`, "Could not find profile folder"); kod hatası değil, yerel Firefox sorunu. Çözülmedi, geçici çözüm uygulanmadı; CI'da üç tarayıcıyla koşar |

## Proje sahibinin kontrol listeleri

**1a (okuma, şema, kodlama)** karşılandı: dört biçimden okuma ve eşdeğerlik (`bicimler.rs`), sütun türü önerileri, kodlama birim ve özellik testleri, ondalık ayırıcı kararları, tohum metin olarak, Excel satır numaraları. Ertelenen maddelerin durumu `docs/faz1a-ertelenenler.md`'dedir.

**1b (tabakalama, yeniden rastgeleleme, R altyapısı)** karşılandı: iki aşamalı kontenjan ve `StrataPlan`, ölçeklenmiş V ile Mahalanobis, `RANK_DUSUK`, K ve N·K sınırları, χ² uyumu ve kabul oranı testleri, R doğrulaması (saf göreli tolerans, özet denetimi, ayrı CI işi), yerel = wasm32 tekrar üretimi.

**1c (rapor, Excel, parametreler)** karşılandı; proje sahibinin kontrol listesinin maddeleri:

- Atama: bütün sütunlar özgün sırasıyla + `Satır no`, `Grup`, `Tabaka`, `Atanmama nedeni` (`2d4db9e`); gidiş-dönüşte ayrıştırılmış değerler zorunlu, ham tür hedef; tarih biçimi; formüller değer; hatalar eksik; "=" metin testi (`sonuc_atama.rs`).
- Denge: ortalama/ss ya da oran, SMD ve |SMD| ≥ 0,1 işareti, Welch t, ki-kare, 2 × 2 Fisher, büyük tabloda sabit tohumlu ve kayıtlı sayıda (10.000) permütasyon, akış 2 (`0a75c40`, `balance.rs`); genel satırda M `atama.m`'den (`genel_satir_atama_m_kullanir`), a, r.
- Parametreler: sürüm, oluşturma zamanı (config'ten; çekirdek saat okumaz), girdi adı/sayfa/başlık satırı/SHA-256; tohum, a, M metin (a ve M 17 basamak); p_a "nominal"; K, r, `k_etkin_denge`, `r_denge`, sabit sütunlar; değişkenler ve kodlamaları; eksik veri yöntemi, n_T, n_C, grup etiketleri, çekim sayısı; tabakalama durumu üç hâl, `StrataPlan` ve birleştirme kaydı; sütun başına ve toplam veri özeti; uyarı listesi; Faz 4 alanları sabit ASCII anahtarlı (`parametreler_anahtarlari_sabit_ve_ascii`) (`452bcb9`, `45b64a5`, `881f3e1`, `e903417`).
- Altın xlsx: anlamsal ve bayt eşitliği; yerel = wasm32 bayt eşitliği (`d7803d2`, `b963d15`); performans (`b80544a`).
- Ek kararlar (proje sahibi, 10 Aralık 2026): permütasyon p = (1 + b)/(1 + B); iki grupta sıfır varyansta p "—"; ek sütun ad çakışmasında sonek; JSON UTF-16 ile 30.000'lik parçalar; altın yenileme kuralı ve zorlaması; kılavuzda p-değeri notu (§6.2); Faz 0 `export` "yalnızca prototip, Faz 2'de kaldırılacak"; bu kapı belgesi. Ayrıntı: tasarım §5.7, §5.8, §6.4–6.6.

## Açık kalanlar

Kapıyı engellemez; her biri sahibiyle yazılıdır.

1. **Faz 0 `export` hâlâ kodda** (`io/write.rs`): yalnızca prototip; Faz 2'de kaldırılacak (proje sahibinin kararı). `docs/faz1a-ertelenenler.md` "Faz 2'de kaldırılacak".
2. **Yerel Firefox başlamıyor** ve **wasmtime bu makinede kurulu değil**: `ci:yerel` yalnızca bu iki adımda eksik kalır; CI'da ikisi de koşar. 4. ve 7. maddelerin CI kanıtı PR #3 çalıştırmasıdır (yukarıdaki bağlantılar).
3. **İstatistik tolerans tabanı (onaylandı, kapanmış madde):** SMD, t ve ki-kare için `|Δ| ≤ 1e-9·max(|y|, 1e-6)` (1e-6 tabanı plan kararıdır; SMD sıfıra çok yakın olabildiği için). Proje sahibi onayladı, 10 Aralık 2026 ("Taban uygun").
4. **Kılavuz:** §6.1–6.3 dolduruldu. §6.4, §6.5 ve §7 (kullanım adımları) Faz 2 sonrası doldurulacak; arayüz olmadan yazılamazlar.
5. **Faz 2 öncesi bekleyenler:** zincirleme birleştirme doğrulaması, uyarıların arayüzde gösterilmesinden önceki düzeltmeler ve K ≤ 200 iletisi (`docs/faz1a-ertelenenler.md`).
6. **Birleştirme:** `faz1c` dalı henüz `main`'e birleşmedi (pull request ve gözden geçirme bekliyor).
