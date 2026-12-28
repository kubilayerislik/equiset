# Equiset

Çevrimdışı, tek HTML dosyası olarak çalışan araç (Rust çekirdeği, WASM, React/Vite). Katılımcı listesini iki gruba dengeli olarak atar. Sonucu Excel dosyası olarak verir: atama, denge raporu ve APA tabloları. Yayımlanan sürümler GitHub Release'lerindedir.

## Gereken araçlar

Sürümler depodaki dosyalardan okunur:

- Rust: `rust-toolchain.toml` (1.100.1; `wasm32-unknown-unknown` hedefi ve rustfmt/clippy otomatik kurulur)
- Node: `.nvmrc` (26.12.0)
- pnpm: kök `package.json` içindeki `packageManager` alanı (12.28.0). Node 26'da Corepack yoktur; kurulum: `npm i -g pnpm@12.28.0`
- wasm-pack: `tools.env` içindeki `WASM_PACK_VERSION` (`cargo install wasm-pack --locked --version 0.15.1`)
- binaryen (wasm-opt): `tools.env` içindeki `BINARYEN_VERSION` (version_134; macOS'ta `brew install binaryen`). `BINARYEN_RELEASE_TAG` (version_134.a) GitHub sürüm etiketidir; CI arşivi bundan indirir ve açmadan önce `BINARYEN_SHA256` ile doğrular, sürüm denetimi yalnızca `BINARYEN_VERSION` ile yapılır
- Typst: `tools.env` içindeki `TYPST_VERSION` (v0.15.1); resmî sürüm arşivi, `tools.env`'deki SHA-256 ile doğrulanarak kurulur (aşağıda "Typst kurulumu"). Kullanım kılavuzu PDF'ini dizer (`pnpm kilavuz:pdf`); şablon testleri (`pnpm test:unit`) de gerektirir. Derleme sistem yazı tiplerini kullanmaz, yalnız `docs/kullanim-kilavuzu/yazitipleri/` altındaki Inter'i ve Typst'e gömülü Libertinus Serif'i kullanır; ağ isteği yapmaz. Başka bir sürüm bulunursa `pnpm kilavuz:pdf` durur
- wasm-bindgen CLI: ayrıca kurulmaz; wasm-pack derleme sırasında `Cargo.lock`'taki `wasm-bindgen` sürümüne uyan CLI'yi kendisi indirir (ilk derlemede ağ gerekir)

### Typst kurulumu

Arşiv açılmadan önce SHA-256'sı `tools.env`'deki sabit değerle karşılaştırılır; tutmazsa kurulum durur. macOS (Apple silikon) için `TYPST_SHA256_MACOS_ARM64` kullanılır. Depo kökünde, bash ya da zsh ile:

```sh
(
  set -euo pipefail
  source tools.env
  arsiv=typst-aarch64-apple-darwin.tar.xz
  hedef="${HEDEF:-$HOME/.local/bin}"
  gecici="$(mktemp -d)"
  curl -fsSL -o "$gecici/$arsiv" "https://github.com/typst/typst/releases/download/${TYPST_VERSION}/${arsiv}"
  (cd "$gecici" && echo "${TYPST_SHA256_MACOS_ARM64}  ${arsiv}" | shasum -a 256 -c -)
  tar -xJf "$gecici/$arsiv" -C "$gecici" --strip-components=1
  mkdir -p "$hedef"
  install -m 755 "$gecici/typst" "$hedef/typst"
  "$hedef/typst" --version
)
```

`$HOME/.local/bin` PATH'te olmalı (`typst --version` → `typst 0.15.1 …`). Linux (x86_64) aynı yolu izler: arşiv `typst-x86_64-unknown-linux-musl.tar.xz`, sabit değer `TYPST_SHA256`, denetim `sha256sum -c`. CI'daki "Typst" adımı da böyle kurar.

İkincil seçenek (arşiv doğrulaması yok, kaynaktan derler): `cargo install typst-cli --locked --version 0.15.1`.

## Kurulum

```sh
pnpm install
pnpm --filter @equiset/web exec playwright install chromium firefox webkit
cargo test --workspace
```

İkinci satır, yeni bir klonda e2e testleri için Playwright tarayıcılarını indirir (bir kez yeterlidir).

## Komutlar

- `pnpm build`: WASM ve arayüzü derleyip tek HTML dosyası üretir
- `pnpm test:unit`: arayüz birim testleri (derlenmiş WASM paketi gerekir: önce `pnpm wasm` ya da `pnpm build` çalıştırın)
- `pnpm test:e2e`: uçtan uca testler (Chromium, Firefox, WebKit)
- `pnpm ci:yerel`: CI adımlarının tümünü yerelde sırayla çalıştırır, ilk hatada durur
- `cargo run -p equiset-testdata-gen`: sentetik test verisi üretir

`pnpm ci:yerel` varsayılan olarak Chromium ve WebKit'i çalıştırır; Firefox yalnızca CI'da koşar. Firefox'u yerelde de katmak için:

```sh
E2E_PROJECTS="chromium firefox webkit" pnpm ci:yerel
```

## Doğrulama

Karar 1 ölçütü ve sayısal işlevler R ile çapraz denetlenir; beklenen değerler depoya işlenmiştir ve Rust testi R gerektirmez. Ayrıntı ve yeniden üretme adımları: [validation/README.md](validation/README.md).

## Belgeler

- [docs/kullanim-kilavuzu.md](docs/kullanim-kilavuzu.md): ekran görüntülü kullanım kılavuzu (v0.3.1); PDF'i `pnpm kilavuz:pdf` Typst ile üretir (iki kez derler, iki PDF'in SHA-256'sı aynı olmalı)
- [docs/kilavuz.md](docs/kilavuz.md): yöntem kılavuzu (§6.1–6.3: sonuç dosyası, Denge raporu, Parametreler)
- [docs/surum-yayimlama.md](docs/surum-yayimlama.md): sürüm yayımlama kontrol listesi
- [docs/superpowers/specs/2026-12-10-faz1-cekirdek-design.md](docs/superpowers/specs/2026-12-10-faz1-cekirdek-design.md): Faz 1 çekirdek tasarımı
- [docs/faz1-kapi.md](docs/faz1-kapi.md): Faz 1 çıkış kapısı (durum ve kanıtlar)
- [docs/faz1-performans.md](docs/faz1-performans.md): 1.000 × 15 performans ölçümü
- [docs/faz1a-ertelenenler.md](docs/faz1a-ertelenenler.md): ertelenen maddeler
- [testdata/altin/README.md](testdata/altin/README.md): altın dosyalar ve yenileme kuralı

## CI

`.github/workflows/ci.yml` her push ve pull request'te `ubuntu-24.04` üzerinde koşar. Araçlar `tools.env`, `.nvmrc`, `rust-toolchain.toml` ve `packageManager` sürümleriyle kurulur. İşler:

- `ci`: derleme ve testler;
- `e2e`: tarayıcı başına bir iş (Chromium, Firefox, WebKit);
- `e2e-sayisi`: üç tarayıcının test sayısını denetler ve yapıtı yükler;
- `istatistik`: yavaş istatistik testleri (`--ignored`, release derlemesi);
- `wasm-esitlik`.

Yalnızca `docs/superpowers/**` değiştiren commit'lerde CI koşmaz. Yerelde aynı adımlar `pnpm ci:yerel` ile çalışır; yavaş testler `EQUISET_YAVAS=1` ile eklenir.

Yapıtlar 14 gün saklanır: `equiset-yapit` (`equiset-v*.html`, `.html.sha256`, `equiset-v*-ucuncu-taraf-lisanslari.txt` ve `equiset-v*-third-party-licenses.txt`) ve başarısızlıkta `test-results` (Playwright izleri).

## Lisans

© 2026 Kubilay Erişlik

- Kod: MIT ([LICENSE](LICENSE))
- Belgeler ve kullanım kılavuzu (`docs/`): CC BY 4.0 ([docs/LICENSE](docs/LICENSE))
- İstisna: `docs/kullanim-kilavuzu/yazitipleri/` altındaki Inter yazı tipi dosyaları SIL Open Font License 1.1 altında kalır ([OFL.txt](docs/kullanim-kilavuzu/yazitipleri/OFL.txt))
- HTML'e giren üçüncü taraf yazılımların bildirimleri derlemede üretilir (`web/lisanslar/`): uygulamadaki "Lisanslar" penceresinde ve `equiset-v<sürüm>-ucuncu-taraf-lisanslari.txt` dosyasında aynı metin vardır; İngilizce pencerenin metni `equiset-v<sürüm>-third-party-licenses.txt` dosyasındadır
