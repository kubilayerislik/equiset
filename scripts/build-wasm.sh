#!/usr/bin/env bash
# crates/wasm'ı derler, sabit sürümlü wasm-opt ile küçültür, yapıştırıcıyı düzeltir
# ve .wasm'ı web/src/generated/wasm-base64.ts içine gömer.
set -euo pipefail
cd "$(dirname "$0")/.."
ROOT="$(pwd)"

# shellcheck source=/dev/null
source "$ROOT/tools.env"

PKG_DIR="$ROOT/web/src/generated/wasm-pkg"
WASM="$PKG_DIR/equiset_wasm_bg.wasm"
GLUE="$PKG_DIR/equiset_wasm.js"

# 1. Derle (mutlak yollar .wasm'a girmesin diye yol öneki yeniden eşlenir).
export RUSTFLAGS="--remap-path-prefix=$HOME=~ --remap-path-prefix=$ROOT=."
wasm-pack build crates/wasm --target web --release \
  --out-dir ../../web/src/generated/wasm-pkg --no-pack

# 2. wasm-opt sürümü tools.env ile aynı mı? (ana sayılar karşılaştırılır)
want_major="${BINARYEN_VERSION#version_}"
want_major="${want_major%%.*}"
have_out="$(wasm-opt --version)"
have_major="$(sed -nE 's/.*version[ _]([0-9]+).*/\1/p' <<<"$have_out" | head -n1)"
if [[ -z "$have_major" || "$have_major" != "$want_major" ]]; then
  echo "HATA: wasm-opt sürümü uyuşmuyor: beklenen $BINARYEN_VERSION, bulunan '$have_out'" >&2
  exit 1
fi

# 3. Küçült.
wasm-opt -Oz -o "$WASM" "$WASM"

# 4. Yapıştırıcıdaki varsayılan modül yolunu kaldır (bulunamazsa hata).
node "$ROOT/scripts/patch-glue.mjs" "$GLUE"

# 5. .wasm içinde mutlak yol olmamalı (ev dizini ya da depo kökü).
for yol in "$HOME" "$ROOT"; do
  if grep -aqF "$yol" "$WASM"; then
    echo "HATA: wasm içinde mutlak yol var ($yol)" >&2
    exit 1
  fi
done

# 6. base64 gömme.
node "$ROOT/scripts/embed-wasm.mjs"
