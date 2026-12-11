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

# wasm-bindgen için ters ağaç sorgusu. Sonuç $tree_state içinde:
#   bulundu  -> ağaç yazdırıldı (çıktı $tree_out)
#   bos      -> cargo "nothing to print" (çıkış 0) ya da
#               "`wasm-bindgen` did not match any packages" (çıkış != 0) dedi
#   hata     -> başka her durum (bilinmeyen cargo hatası, ağ/kilit sorunu...):
#               denetim kapalı başarısız olur.
inverse_tree() {
  local rc=0
  tree_out="$(cargo tree -p equiset-core -i wasm-bindgen --edges normal "$@" 2>&1)" || rc=$?
  if grep -Eq '^(0)?wasm-bindgen v' <<<"$tree_out"; then
    tree_state=bulundu
  elif [[ $rc -eq 0 ]] && grep -q 'nothing to print' <<<"$tree_out"; then
    tree_state=bos
  elif [[ $rc -ne 0 ]] && grep -q '`wasm-bindgen` did not match any packages' <<<"$tree_out"; then
    tree_state=bos
  else
    tree_state=hata
  fi
}

# 1) Ana makine hedefi.
inverse_tree
case "$tree_state" in
  bos) echo "tamam: ana makine hedefinde wasm-bindgen yok" ;;
  bulundu)
    echo "HATA: ana makine hedefinde equiset-core ağacında wasm-bindgen var:" >&2
    echo "$tree_out" >&2
    fail=1 ;;
  *)
    echo "HATA: cargo tree beklenmeyen biçimde sonuçlandı (ana makine):" >&2
    echo "$tree_out" >&2
    fail=1 ;;
esac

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
# Bu dal bugün gerçekten çalışır: calamine → zip → getrandom ve
# calamine → cfb → web-time → js-sys zincirleri (tasarım §5.2 istisnası).
inverse_tree --target "$WASM_TARGET" --prefix depth
inv="$tree_out"
case "$tree_state" in
  bulundu)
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
    fi ;;
  bos) echo "tamam: $WASM_TARGET üzerinde wasm-bindgen yok" ;;
  *)
    echo "HATA: cargo tree beklenmeyen biçimde sonuçlandı ($WASM_TARGET):" >&2
    echo "$inv" >&2
    fail=1 ;;
esac

# 4) test-helpers özelliği WASM derlemesinde kapalı olmalı.
feat="$(cargo tree -p equiset-wasm --target "$WASM_TARGET" -e features -i equiset-core 2>&1)" || {
  echo "HATA: cargo tree (özellikler) çalışmadı:" >&2
  echo "$feat" >&2
  exit 1
}
if grep -q 'test-helpers' <<<"$feat"; then
  echo "HATA: test-helpers özelliği WASM derlemesinde açık:" >&2
  echo "$feat" >&2
  fail=1
else
  echo "tamam: test-helpers WASM derlemesinde kapalı"
fi

# 5) ts özelliği (ts-rs) WASM derlemesinde kapalı olmalı; ts-rs WASM ağacında hiç olmamalı.
if grep -Eq '"ts"|ts-rs' <<<"$feat"; then
  echo "HATA: ts özelliği WASM derlemesinde açık:" >&2
  echo "$feat" >&2
  fail=1
else
  echo "tamam: ts WASM derlemesinde kapalı"
fi
tsrs="$(cargo tree -p equiset-wasm --target "$WASM_TARGET" -e normal,build --prefix none 2>&1)" || {
  echo "HATA: cargo tree (equiset-wasm) çalışmadı:" >&2
  echo "$tsrs" >&2
  exit 1
}
if grep -Eq '^ts-rs(-macros)? v' <<<"$tsrs"; then
  echo "HATA: ts-rs WASM bağımlılık ağacında:" >&2
  grep -E '^ts-rs' <<<"$tsrs" >&2
  fail=1
else
  echo "tamam: ts-rs WASM bağımlılık ağacında yok"
fi

exit "$fail"
