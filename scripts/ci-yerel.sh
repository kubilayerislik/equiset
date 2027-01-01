#!/usr/bin/env bash
# CI ile aynı adımları aynı sırayla çalıştırır; ilk hatada durur.
# E2E_PROJECTS ile e2e projeleri seçilir (varsayılan: chromium ve webkit; Firefox yalnızca CI'da).
# Yavaş (#[ignore]) testler varsayılan olarak koşmaz; EQUISET_YAVAS=1 ile 5. adımda koşar.
# Yalnız CI: EQUISET_CI_ISTATISTIK_AYRI=1 ve EQUISET_CI_E2E_AYRI=1 ilgili adımı ayrı işe bırakır.
set -euo pipefail
cd "$(dirname "$0")/.."

E2E_PROJECTS="${E2E_PROJECTS:-chromium webkit}"
# CI'daki gibi artımlı derleme kapalı: target/debug/incremental yerelde birikip GB'larca yer tutuyordu.
export CARGO_INCREMENTAL="${CARGO_INCREMENTAL:-0}"

adim() {
  echo
  echo "==> [$1] $2"
}

adim 1/14 "cargo fmt --check"
cargo fmt --check

adim 2/14 "cargo clippy"
cargo clippy --workspace --all-targets -- -D warnings

adim 3/14 "cargo clippy (ts özelliği)"
cargo clippy -p equiset-core --all-targets --features ts -- -D warnings

adim 4/14 "cargo test"
cargo test --workspace --locked

adim 5/14 "yavaş testler (#[ignore], --release)"
if [ "${EQUISET_CI_ISTATISTIK_AYRI:-}" = "1" ]; then
  echo "EQUISET_CI_ISTATISTIK_AYRI=1: yavaş testler ayrı CI işinde (istatistik) çalışır; bu adım atlandı."
elif [ "${EQUISET_YAVAS:-}" = "1" ]; then
  cargo test -p equiset-core --release --test istatistik --locked -- --ignored
  cargo test -p equiset-core --release --test analiz_her_zaman_uc --locked -- --ignored --nocapture
  cargo test -p equiset-core --release --test analiz_kapsama --locked -- --ignored --nocapture
  cargo test -p equiset-core --release --test analiz_akis --locked -- --ignored
  cargo test -p equiset-core --release --test altin_analiz --locked -- --ignored
  cargo test -p equiset-core --release --test analiz_eski_surum --locked -- --ignored
  cargo test -p equiset-testdata-gen --release --test iptal --locked -- --ignored
else
  echo "Yavaş testler varsayılan olarak koşmaz; EQUISET_YAVAS=1 ile koşar. Bu adım atlandı."
fi

adim 6/14 "yerel = wasm32 (wasmtime)"
if command -v wasmtime >/dev/null 2>&1; then
  rustup target add wasm32-wasip1
  CARGO_TARGET_WASM32_WASIP1_RUNNER=wasmtime \
    cargo test -p equiset-core --target wasm32-wasip1 --locked --test tekrar_uretim --test altin
  # Altın analiz dosyalarının hepsi wasm'da; --include-ignored yalnızca bu test dosyasına.
  CARGO_TARGET_WASM32_WASIP1_RUNNER=wasmtime \
    cargo test -p equiset-core --target wasm32-wasip1 --locked --test altin_analiz -- --include-ignored
else
  echo "wasmtime bulunamadı; wasm adımı atlandı (CI'da wasm-esitlik işi çalışır)."
fi

adim 7/14 "çekirdek bağımlılık denetimi"
bash scripts/check-core-deps.sh

adim 8/14 "test verisi yeniden üretimi"
cargo run -p equiset-testdata-gen --locked
test -z "$(git status --porcelain testdata/)" || {
  echo "HATA: testdata/ yeniden üretimde değişti" >&2
  git status --porcelain testdata/ >&2
  exit 1
}

adim 9/14 "üretilen TS tipleri güncel mi"
pnpm tipler
# Değişen/silinen dosyalar `git diff`, yeni (izlenmeyen) dosyalar `git status` ile yakalanır.
if ! git diff --exit-code -- web/src/tipler/cekirdek \
  || [ -n "$(git status --porcelain --untracked-files=all -- web/src/tipler/cekirdek)" ]; then
  echo "HATA: web/src/tipler/cekirdek üretimle uyuşmuyor; 'pnpm tipler' çalıştırıp commit edin" >&2
  git status --porcelain --untracked-files=all -- web/src/tipler/cekirdek >&2
  exit 1
fi

adim 10/14 "pnpm install"
pnpm install --frozen-lockfile

adim 11/14 "pnpm build"
pnpm build

# Birim testleri build'den sonra koşar: wasm-baglama.test.ts derlenmiş WASM paketini yükler.
adim 12/14 "birim testleri"
pnpm test:unit
# scripts/atif-denetimi.test.mjs: .zenodo.json ↔ CITATION.cff ↔ crates/core/Cargo.toml (her yerde koşar).
node --test scripts/*.test.mjs
# CITATION.cff şema doğrulaması; CI'da ayrı adımda zorunludur (.github/cffconvert-requirements.txt).
if command -v cffconvert >/dev/null 2>&1; then
  cffconvert --validate -i CITATION.cff
else
  echo "cffconvert yok; CITATION.cff doğrulaması atlandı (CI'da zorunlu)."
fi

adim 13/14 "tip denetimi"
pnpm --filter @equiset/web exec tsc --noEmit

adim 14/14 "e2e ($E2E_PROJECTS)"
if [ "${EQUISET_CI_E2E_AYRI:-}" = "1" ]; then
  echo "EQUISET_CI_E2E_AYRI=1: e2e testleri tarayıcı başına ayrı CI işlerinde çalışır; bu adım atlandı."
  echo
  echo "Tüm adımlar geçti (e2e ayrı işlerde)."
  exit 0
fi
proje_bayraklari=()
for p in $E2E_PROJECTS; do
  proje_bayraklari+=("--project=$p")
done
pnpm test:e2e "${proje_bayraklari[@]}"
# shellcheck disable=SC2086
node scripts/olcum-ozeti.mjs --denetle $E2E_PROJECTS

echo
echo "Tüm adımlar geçti."
