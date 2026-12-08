// web/src/generated/wasm-pkg/equiset_wasm_bg.wasm dosyasını base64 olarak
// web/src/generated/wasm-base64.ts içine yazar ve boyutunu yazdırır.
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const wasmPath = join(root, 'web/src/generated/wasm-pkg/equiset_wasm_bg.wasm');
const outPath = join(root, 'web/src/generated/wasm-base64.ts');

const bytes = readFileSync(wasmPath);
const magic = [0x00, 0x61, 0x73, 0x6d];
if (bytes.length < 4 || !magic.every((b, i) => bytes[i] === b)) {
  console.error(`HATA: ${wasmPath} geçerli bir WASM ikilisi değil`);
  process.exit(1);
}

const b64 = bytes.toString('base64');
mkdirSync(dirname(outPath), { recursive: true });
writeFileSync(
  outPath,
  '// Otomatik üretildi (scripts/embed-wasm.mjs); elle düzenlemeyin.\n' +
    `export const WASM_BASE64: string = '${b64}';\n`,
);
console.log(`wasm boyutu: ${bytes.length} bayt (${(bytes.length / 1024).toFixed(1)} KiB); base64: ${b64.length} karakter`);
