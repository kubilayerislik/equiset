// wasm-bindgen --target web yapıştırıcısındaki varsayılan modül yolunu
// (`new URL('equiset_wasm_bg.wasm', import.meta.url)`) `undefined` ile değiştirir.
// Vite bu kalıbı görünce .wasm'ı Worker paketine de gömer (tasarım §5.4 "Tuzak").
// İfade bulunamazsa hata verir: wasm-bindgen sürümü değişmiş demektir.
import { readFileSync, writeFileSync } from 'node:fs';

const file = process.argv[2];
if (!file) {
  console.error('kullanım: node scripts/patch-glue.mjs <equiset_wasm.js>');
  process.exit(2);
}

const src = readFileSync(file, 'utf8');
const pattern = /new\s+URL\(\s*(['"`])equiset_wasm_bg\.wasm\1\s*,\s*import\.meta\.url\s*\)/g;
const count = (src.match(pattern) ?? []).length;
if (count === 0) {
  console.error(`HATA: ${file} içinde varsayılan modül yolu bulunamadı (wasm-bindgen sürümü değişmiş olabilir)`);
  process.exit(1);
}
const out = src.replace(pattern, 'undefined');
if (out.includes('import.meta.url')) {
  console.error(`HATA: ${file} içinde düzeltmeden sonra hâlâ import.meta.url var`);
  process.exit(1);
}
writeFileSync(file, out);
console.log(`yapıştırıcı düzeltildi: ${count} varsayılan modül yolu kaldırıldı`);
