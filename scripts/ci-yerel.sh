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

adim 1/10 "cargo fmt --check"
cargo fmt --check

adim 2/10 "cargo clippy"
cargo clippy --workspace --all-targets -- -D warnings

adim 3/10 "cargo test"
cargo test --workspace --locked

adim 4/10 "çekirdek bağımlılık denetimi"
bash scripts/check-core-deps.sh

adim 5/10 "test verisi yeniden üretimi"
cargo run -p equiset-testdata-gen --locked
test -z "$(git status --porcelain testdata/)" || {
  echo "HATA: testdata/ yeniden üretimde değişti" >&2
  git status --porcelain testdata/ >&2
  exit 1
}

adim 6/10 "pnpm install"
pnpm install --frozen-lockfile

adim 7/10 "birim testleri"
pnpm test:unit

adim 8/10 "pnpm build"
pnpm build

adim 9/10 "tip denetimi"
pnpm --filter @equiset/web exec tsc --noEmit

adim 10/10 "e2e ($E2E_PROJECTS)"
proje_bayraklari=()
for p in $E2E_PROJECTS; do
  proje_bayraklari+=("--project=$p")
done
pnpm test:e2e "${proje_bayraklari[@]}"

echo
echo "Tüm adımlar geçti."
