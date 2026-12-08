#!/usr/bin/env bash
# equiset-core'un bağımlılık ağacında wasm-bindgen olmadığını denetler.
# - Ana makine hedefi: ağaçta hiç wasm-bindgen yok.
# - wasm32: core'un doğrudan bağımlılıkları arasında wasm-bindgen/js-sys/web-sys yok;
#   wasm-bindgen'e giden her yolda core'un altındaki doğrudan bağımlılık izin listesinde
#   (calamine, rust_xlsxwriter). Gerekçe: tasarım belgesi §5.2 "İstisna (Görev 3)".
set -euo pipefail
cd "$(dirname "$0")/.."

ALLOWED_ROOTS="calamine rust_xlsxwriter"
WASM_TARGET="wasm32-unknown-unknown"
fail=0

# 1) Ana makine hedefi.
host_out="$(cargo tree -p equiset-core -i wasm-bindgen --edges normal 2>&1)" || true
if grep -q '^wasm-bindgen v' <<<"$host_out"; then
  echo "HATA: ana makine hedefinde equiset-core ağacında wasm-bindgen var:" >&2
  echo "$host_out" >&2
  fail=1
else
  echo "tamam: ana makine hedefinde wasm-bindgen yok"
fi

# 2) wasm32: doğrudan bağımlılıklar.
direct="$(cargo tree -p equiset-core --edges normal --target "$WASM_TARGET" --depth 1 --prefix none)"
bad_direct="$(tail -n +2 <<<"$direct" | awk '{print $1}' | grep -Ex 'wasm-bindgen|js-sys|web-sys' || true)"
if [[ -n "$bad_direct" ]]; then
  echo "HATA: equiset-core doğrudan JS bağlaması bağımlılığı içeriyor ($WASM_TARGET):" >&2
  echo "$direct" >&2
  fail=1
else
  echo "tamam: $WASM_TARGET doğrudan bağımlılıklarında wasm-bindgen/js-sys/web-sys yok"
fi

# 3) wasm32: wasm-bindgen'e giden yolların kökleri izin listesinde mi?
inv="$(cargo tree -p equiset-core -i wasm-bindgen --edges normal --target "$WASM_TARGET" --prefix depth 2>&1)" || true
if grep -q '^0wasm-bindgen v' <<<"$inv"; then
  roots="$(awk '
    match($0, /^[0-9]+/) {
      d = substr($0, 1, RLENGTH) + 0
      name = substr($0, RLENGTH + 1); sub(/ .*/, "", name)
      stack[d] = name
      if (name == "equiset-core") print (d > 0 ? stack[d - 1] : "?")
    }' <<<"$inv" | sort -u)"
  bad_roots=""
  for r in $roots; do
    if [[ " $ALLOWED_ROOTS " != *" $r "* ]]; then bad_roots+="$r "; fi
  done
  if [[ -z "$roots" || -n "$bad_roots" ]]; then
    echo "HATA: $WASM_TARGET üzerinde izin listesi dışı wasm-bindgen yolu: ${bad_roots:-çözümlenemedi}" >&2
    echo "$inv" >&2
    fail=1
  else
    echo "tamam: $WASM_TARGET wasm-bindgen yolları yalnızca bilinen istisnalardan: $(echo $roots)"
  fi
else
  echo "tamam: $WASM_TARGET üzerinde wasm-bindgen yok"
fi

exit "$fail"
