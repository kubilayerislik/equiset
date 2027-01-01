# Equiset

[![DOI](https://zenodo.org/badge/DOI/10.5281/zenodo.25814224.svg)](https://doi.org/10.5281/zenodo.25814224)

[English](#english) · [Türkçe](#türkçe)

## English

### What Equiset is

Equiset divides the people in an Excel list into two balanced groups for a study (for example a treatment and a
control group). It uses stratified rerandomization with the Mahalanobis distance criterion: it draws random
assignments until it finds one in which the groups are balanced on the variables you choose. The result is an Excel
file with the assignment, a balance report and APA tables. The same file, settings, seed and Equiset version always
give the same assignment.

Equiset is a single HTML file that opens in your web browser. It needs no installation and no internet connection.
The interface is available in English and Turkish. It works in current versions of Chrome, Edge, Firefox and Safari.

### Download

Download `equiset-v<version>.html` from the [Releases page](https://github.com/kubilayerislik/equiset/releases) and
open it in your browser. The user guides are attached to the same release as PDF files.

### Check the file (SHA-256)

Each release lists the SHA-256 digest of its HTML file. Compute the digest of your copy and compare:

- Windows (Command Prompt): `certutil -hashfile equiset-v0.4.0.html SHA256`
- macOS (Terminal): `shasum -a 256 equiset-v0.4.0.html`

The value must be the same as the published digest (older versions of Windows may print it in capital letters with
spaces in between; ignore these when comparing).

### Guides

- User guide (PDF): [English](https://github.com/kubilayerislik/equiset/releases/download/v0.4.0/equiset-user-guide-v0.4.0.pdf) · [Türkçe](https://github.com/kubilayerislik/equiset/releases/download/v0.4.0/equiset-kullanim-kilavuzu-v0.4.0.pdf)
- Method guide: [English](docs/guide.md) · [Türkçe](docs/kilavuz.md)

### Your data stay on your computer

Equiset makes no network requests. The list you open is read in your browser and is not sent anywhere.

### Licenses

© 2026 Kubilay Erişlik

- Code: MIT ([LICENSE](LICENSE))
- Documentation and guides (`docs/`): CC BY 4.0 ([docs/LICENSE](docs/LICENSE))
- The Inter font files under `docs/kullanim-kilavuzu/yazitipleri/` remain under the SIL Open Font License 1.1
  ([OFL.txt](docs/kullanim-kilavuzu/yazitipleri/OFL.txt)).
- Third-party notices are in the program's "Licenses" window and in `equiset-v<version>-third-party-licenses.txt`.

### How to cite

Erişlik, K. (2026). *Equiset* (Version 0.4.0) [Computer software]. Zenodo. https://doi.org/10.5281/zenodo.25814225

To cite all versions, use the concept DOI [10.5281/zenodo.25814224](https://doi.org/10.5281/zenodo.25814224). Citation
details are also in [CITATION.cff](CITATION.cff).

## Türkçe

### Equiset nedir

Equiset, bir Excel listesindeki kişileri bir çalışma için iki dengeli gruba ayırır (örneğin deney ve kontrol grubu).
Mahalanobis uzaklığı ölçütüyle tabakalı yeniden randomizasyon kullanır: seçtiğiniz bilgilerde grupların dengeli olduğu
bir atama bulana kadar rastgele atamalar çeker. Sonuç bir Excel dosyasıdır: atama, denge raporu ve APA tabloları. Aynı
dosya, aynı ayarlar, aynı başlangıç sayısı ve aynı Equiset sürümü her zaman aynı atamayı verir.

Equiset, web tarayıcınızda açılan tek bir HTML dosyasıdır. Kurulum ve internet bağlantısı gerektirmez. Arayüzü Türkçe
ve İngilizcedir. Chrome, Edge, Firefox ve Safari'nin güncel sürümlerinde çalışır.

### İndirme

`equiset-v<sürüm>.html` dosyasını [Releases sayfasından](https://github.com/kubilayerislik/equiset/releases) indirip
tarayıcınızda açın. Kullanım kılavuzlarının PDF'leri aynı sürümün altında durur.

### Dosyayı doğrulama (SHA-256)

Her sürümle birlikte HTML dosyasının SHA-256 özeti yayımlanır. Kendi kopyanızın özetini hesaplayıp karşılaştırın:

- Windows (komut istemi): `certutil -hashfile equiset-v0.4.0.html SHA256`
- macOS (Terminal): `shasum -a 256 equiset-v0.4.0.html`

Çıkan değer yayımlanan özetle aynı olmalıdır (eski Windows sürümlerinde değer büyük harflerle ve aralarında
boşluklarla yazılabilir; karşılaştırırken bunları dikkate almayın).

### Kılavuzlar

- Kullanım kılavuzu (PDF): [Türkçe](https://github.com/kubilayerislik/equiset/releases/download/v0.4.0/equiset-kullanim-kilavuzu-v0.4.0.pdf) · [English](https://github.com/kubilayerislik/equiset/releases/download/v0.4.0/equiset-user-guide-v0.4.0.pdf)
- Yöntem kılavuzu: [Türkçe](docs/kilavuz.md) · [English](docs/guide.md)

### Verileriniz bilgisayarınızda kalır

Equiset hiçbir ağ isteği yapmaz. Açtığınız liste tarayıcınızda okunur ve hiçbir yere gönderilmez.

### Lisanslar

© 2026 Kubilay Erişlik

- Kod: MIT ([LICENSE](LICENSE))
- Belgeler ve kılavuzlar (`docs/`): CC BY 4.0 ([docs/LICENSE](docs/LICENSE))
- `docs/kullanim-kilavuzu/yazitipleri/` altındaki Inter yazı tipi dosyaları SIL Open Font License 1.1 altında kalır
  ([OFL.txt](docs/kullanim-kilavuzu/yazitipleri/OFL.txt)).
- Üçüncü taraf bildirimleri programın "Lisanslar" penceresinde ve `equiset-v<sürüm>-ucuncu-taraf-lisanslari.txt`
  dosyasındadır.

### Nasıl atıf yapılır

Erişlik, K. (2026). *Equiset* (Sürüm 0.4.0) [Bilgisayar yazılımı]. Zenodo. https://doi.org/10.5281/zenodo.25814225

Bütün sürümlere atıf için kavram DOI'sini kullanın: [10.5281/zenodo.25814224](https://doi.org/10.5281/zenodo.25814224).
Atıf bilgileri [CITATION.cff](CITATION.cff) dosyasında da vardır.

## Development / Geliştirme

The development notes below are in Turkish.

### Gereken araçlar

Sürümler depodaki dosyalardan okunur:

- Rust: `rust-toolchain.toml` (1.100.1; `wasm32-unknown-unknown` hedefi ve rustfmt/clippy otomatik kurulur)
- Node: `.nvmrc` (26.12.0)
- pnpm: kök `package.json` içindeki `packageManager` alanı (12.28.0). Node 26'da Corepack yoktur; kurulum: `npm i -g pnpm@12.28.0`
- wasm-pack: `tools.env` içindeki `WASM_PACK_VERSION` (`cargo install wasm-pack --locked --version 0.15.1`)
- binaryen (wasm-opt): `tools.env` içindeki `BINARYEN_VERSION` (version_134; macOS'ta `brew install binaryen`). `BINARYEN_RELEASE_TAG` (version_134.a) GitHub sürüm etiketidir; CI arşivi bundan indirir ve açmadan önce `BINARYEN_SHA256` ile doğrular, sürüm denetimi yalnızca `BINARYEN_VERSION` ile yapılır
- Typst: `tools.env` içindeki `TYPST_VERSION` (v0.15.1); resmî sürüm arşivi, `tools.env`'deki SHA-256 ile doğrulanarak kurulur (aşağıda "Typst kurulumu"). Kullanım kılavuzu PDF'ini dizer (`pnpm kilavuz:pdf`); şablon testleri (`pnpm test:unit`) de gerektirir. Derleme sistem yazı tiplerini kullanmaz, yalnız `docs/kullanim-kilavuzu/yazitipleri/` altındaki Inter'i ve Typst'e gömülü Libertinus Serif'i kullanır; ağ isteği yapmaz. Başka bir sürüm bulunursa `pnpm kilavuz:pdf` durur
- wasm-bindgen CLI: ayrıca kurulmaz; wasm-pack derleme sırasında `Cargo.lock`'taki `wasm-bindgen` sürümüne uyan CLI'yi kendisi indirir (ilk derlemede ağ gerekir)
- Python ve cffconvert: Python `tools.env` içindeki `PYTHON_VERSION` (3.12.16); cffconvert ve bütün bağımlılıkları `.github/cffconvert-requirements.txt` içinde sürüm ve SHA-256 ile sabittir. Yalnızca `CITATION.cff` doğrulaması için gerekir; yerelde yoksa adım atlanır, CI'da zorunludur

#### Typst kurulumu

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

### Kurulum

```sh
pnpm install
pnpm --filter @equiset/web exec playwright install chromium firefox webkit
cargo test --workspace
```

İkinci satır, yeni bir klonda e2e testleri için Playwright tarayıcılarını indirir (bir kez yeterlidir).

### Komutlar

- `pnpm build`: WASM ve arayüzü derleyip tek HTML dosyası üretir
- `pnpm test:unit`: arayüz birim testleri (derlenmiş WASM paketi gerekir: önce `pnpm wasm` ya da `pnpm build` çalıştırın)
- `pnpm test:e2e`: uçtan uca testler (Chromium, Firefox, WebKit)
- `pnpm ci:yerel`: CI adımlarının tümünü yerelde sırayla çalıştırır, ilk hatada durur
- `cargo run -p equiset-testdata-gen`: sentetik test verisi üretir

`pnpm ci:yerel` varsayılan olarak Chromium ve WebKit'i çalıştırır; Firefox yalnızca CI'da koşar. Firefox'u yerelde de katmak için:

```sh
E2E_PROJECTS="chromium firefox webkit" pnpm ci:yerel
```

### Doğrulama

Karar 1 ölçütü ve sayısal işlevler R ile çapraz denetlenir; beklenen değerler depoya işlenmiştir ve Rust testi R gerektirmez. Ayrıntı ve yeniden üretme adımları: [validation/README.md](validation/README.md).

### Belgeler

- [docs/kullanim-kilavuzu.md](docs/kullanim-kilavuzu.md): ekran görüntülü kullanım kılavuzu (v0.4.0); PDF'i `pnpm kilavuz:pdf` Typst ile üretir (iki kez derler, iki PDF'in SHA-256'sı aynı olmalı)
- [docs/user-guide.md](docs/user-guide.md): İngilizce kullanım kılavuzu (v0.4.0); PDF'i `pnpm kilavuz:pdf en` üretir
- [docs/kilavuz.md](docs/kilavuz.md): yöntem kılavuzu (§6.1–6.3: sonuç dosyası, Denge raporu, Parametreler)
- [docs/guide.md](docs/guide.md): İngilizce yöntem kılavuzu
- [docs/surum-yayimlama.md](docs/surum-yayimlama.md): sürüm yayımlama kontrol listesi
- [docs/superpowers/specs/2026-12-10-faz1-cekirdek-design.md](docs/superpowers/specs/2026-12-10-faz1-cekirdek-design.md): Faz 1 çekirdek tasarımı
- [docs/faz1-kapi.md](docs/faz1-kapi.md): Faz 1 çıkış kapısı (durum ve kanıtlar)
- [docs/faz1-performans.md](docs/faz1-performans.md): 1.000 × 15 performans ölçümü
- [docs/faz1a-ertelenenler.md](docs/faz1a-ertelenenler.md): ertelenen maddeler
- [testdata/altin/README.md](testdata/altin/README.md): altın dosyalar ve yenileme kuralı

### CI

`.github/workflows/ci.yml` her push ve pull request'te `ubuntu-24.04` üzerinde koşar. Araçlar `tools.env`, `.nvmrc`, `rust-toolchain.toml` ve `packageManager` sürümleriyle kurulur. İşler:

- `ci`: derleme ve testler;
- `e2e`: tarayıcı başına bir iş (Chromium, Firefox, WebKit);
- `e2e-sayisi`: üç tarayıcının test sayısını denetler ve yapıtı yükler;
- `istatistik`: yavaş istatistik testleri (`--ignored`, release derlemesi);
- `wasm-esitlik`.

Yalnızca `docs/superpowers/**` değiştiren commit'lerde CI koşmaz. Yerelde aynı adımlar `pnpm ci:yerel` ile çalışır; yavaş testler `EQUISET_YAVAS=1` ile eklenir.

Yapıtlar 14 gün saklanır: `equiset-yapit` (`equiset-v*.html`, `.html.sha256`, `equiset-v*-ucuncu-taraf-lisanslari.txt` ve `equiset-v*-third-party-licenses.txt`) ve başarısızlıkta `test-results` (Playwright izleri).
