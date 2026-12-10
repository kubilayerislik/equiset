#!/usr/bin/env bash
# CI ile aynı adımları aynı sırayla çalıştırır; ilk hatada durur.
# E2E_PROJECTS="chromium webkit" ile e2e projeleri daraltılabilir (varsayılan: üçü de).
set -euo pipefail
cd "$(dirname "$0")/.."

E2E_PROJECTS="${E2E_PROJECTS:-chromium firefox webkit}"

adim() {
  echo
  echo "==> [$1] $2"
}

adim 1/12 "cargo fmt --check"
cargo fmt --check

adim 2/12 "cargo clippy"
cargo clippy --workspace --all-targets -- -D warnings

adim 3/12 "cargo test"
cargo test --workspace --locked

adim 4/12 "istatistik testleri (yavaş, --release)"
if [ "${EQUISET_CI_ISTATISTIK_AYRI:-}" = "1" ]; then
  echo "EQUISET_CI_ISTATISTIK_AYRI=1: istatistik testleri ayrı CI işinde çalışır; bu adım atlandı."
else
  cargo test -p equiset-core --release --test istatistik --locked -- --ignored
fi

adim 5/12 "yerel = wasm32 (wasmtime)"
if command -v wasmtime >/dev/null 2>&1; then
  rustup target add wasm32-wasip1
  CARGO_TARGET_WASM32_WASIP1_RUNNER=wasmtime \
    cargo test -p equiset-core --target wasm32-wasip1 --locked --test tekrar_uretim --test altin
else
  echo "wasmtime bulunamadı; wasm adımı atlandı (CI'da wasm-esitlik işi çalışır)."
fi

adim 6/12 "çekirdek bağımlılık denetimi"
bash scripts/check-core-deps.sh

adim 7/12 "test verisi yeniden üretimi"
cargo run -p equiset-testdata-gen --locked
test -z "$(git status --porcelain testdata/)" || {
  echo "HATA: testdata/ yeniden üretimde değişti" >&2
  git status --porcelain testdata/ >&2
  exit 1
}

adim 8/12 "pnpm install"
pnpm install --frozen-lockfile

adim 9/12 "birim testleri"
pnpm test:unit

adim 10/12 "pnpm build"
pnpm build

adim 11/12 "tip denetimi"
pnpm --filter @equiset/web exec tsc --noEmit

adim 12/12 "e2e ($E2E_PROJECTS)"
proje_bayraklari=()
for p in $E2E_PROJECTS; do
  proje_bayraklari+=("--project=$p")
done
pnpm test:e2e "${proje_bayraklari[@]}"

echo
echo "Tüm adımlar geçti."
