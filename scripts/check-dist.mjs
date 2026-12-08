#!/usr/bin/env node
// web/dist/index.html'i sürümlü ada taşır, .sha256 yazar, boyutu ve WASM sayısını denetler.
import { createHash } from 'node:crypto';
import { existsSync, readFileSync, renameSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const kok = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const dist = path.join(kok, 'web', 'dist');

const cargo = readFileSync(path.join(kok, 'crates', 'core', 'Cargo.toml'), 'utf8');
const paket = cargo.split(/^\[/m).find((b) => b.startsWith('package]'));
const surum = paket?.match(/^version\s*=\s*"([^"]+)"/m)?.[1];
if (!surum) {
  console.error('HATA: crates/core/Cargo.toml içinde [package] version bulunamadı');
  process.exit(1);
}

const ad = `equiset-v${surum}.html`;
const kaynak = path.join(dist, 'index.html');
const hedef = path.join(dist, ad);
if (!existsSync(kaynak)) {
  console.error(`HATA: ${path.relative(kok, kaynak)} yok (önce vite build)`);
  process.exit(1);
}
renameSync(kaynak, hedef);

const baytlar = readFileSync(hedef);
const ozet = createHash('sha256').update(baytlar).digest('hex');
writeFileSync(`${hedef}.sha256`, `${ozet}  ${ad}\n`);

const MB = 1024 * 1024;
const boyut = baytlar.length;
console.log(`${ad}: ${boyut} bayt (${(boyut / MB).toFixed(2)} MB)`);
console.log(`sha256: ${ozet}`);

let hata = false;
if (boyut > 5 * MB) {
  console.error('HATA: HTML 5 MB sınırını aşıyor');
  hata = true;
} else if (boyut > 3 * MB) {
  console.log(`::warning::HTML 3 MB'ı aşıyor (${(boyut / MB).toFixed(2)} MB); Faz 1'de sıkıştırılmış gömme planlanmalı`);
}

// WASM sihirli baytlarının base64'ü tam bir kez geçmeli (yalnızca ana sayfa paketinde).
const metin = baytlar.toString('latin1');
const sayi = metin.split('AGFzbQ').length - 1;
console.log(`AGFzbQ: ${sayi}`);
if (sayi !== 1) {
  console.error(`HATA: AGFzbQ sayısı ${sayi}, beklenen 1 (WASM ikilisi Worker paketine de girmiş olabilir)`);
  hata = true;
} else {
  console.log('Worker paketi WASM içermiyor (AGFzbQ yalnızca bir kez, ana sayfada).');
}

process.exit(hata ? 1 : 0);
