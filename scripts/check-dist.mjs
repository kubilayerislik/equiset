#!/usr/bin/env node
// web/dist/index.html'i sürümlü ada taşır, .sha256 yazar, boyutu ve WASM sayısını denetler.
import { createHash } from 'node:crypto';
import { existsSync, readFileSync, renameSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { MIB, SINIR_MIB, UYARI_MIB, butceDurumu } from './olcum-ozeti.mjs';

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

// Eşikler MiB (1024 × 1024 bayt) cinsindendir: 5 MiB üstü hata, 4 MiB üstü uyarı.
const MB = MIB;
const boyut = baytlar.length;
console.log(`${ad}: ${boyut} bayt (${(boyut / MB).toFixed(2)} MiB; sınır ${SINIR_MIB} MiB, uyarı ${UYARI_MIB} MiB)`);
console.log(`sha256: ${ozet}`);

let hata = false;
const durum = butceDurumu(boyut);
if (durum === 'hata') {
  console.error(`HATA: HTML ${SINIR_MIB} MiB sınırını aşıyor`);
  hata = true;
} else if (durum === 'uyari') {
  console.log(`::warning::HTML ${UYARI_MIB} MiB'ı aşıyor (${(boyut / MB).toFixed(2)} MiB)`);
}
writeFileSync(
  path.join(dist, 'olcum-boyut.json'),
  `${JSON.stringify({ dosya: ad, bayt: boyut, mib: Number((boyut / MB).toFixed(4)), uyari_mib: UYARI_MIB, sinir_mib: SINIR_MIB })}\n`,
);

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

// Son HTML'de CSP meta etiketi bulunmalı ve ağ erişimini kapatmalı.
const metinUtf8 = baytlar.toString('utf8');
const cspMetalari = [...metinUtf8.matchAll(/<meta\b[^>]*http-equiv\s*=\s*["']Content-Security-Policy["'][^>]*>/gi)];
const cspIcerikleri = cspMetalari.map((m) => m[0].match(/content\s*=\s*"([^"]*)"|content\s*=\s*'([^']*)'/i)).map((c) => (c ? (c[1] ?? c[2]) : ''));
const cspTamam = cspIcerikleri.some((c) => c.includes("default-src 'none'") && c.includes("connect-src 'none'"));
if (cspTamam) {
  console.log("CSP: meta etiketi default-src 'none' ve connect-src 'none' içeriyor.");
} else {
  console.error(
    `HATA: HTML'de default-src 'none' ve connect-src 'none' içeren CSP meta etiketi yok (bulunan: ${cspIcerikleri.length})`,
  );
  hata = true;
}

// Dış kaynak başvurusu olmamalı: stil ve betik HTML'e gömülü (Tailwind derlemede üretilir).
// Denetlenen: <link> (data: dışı href), src'li <script>, <style> içinde @import ve http(s)://
// ya da //-ile başlayan url(). Hariç tutulan güvenli kalıplar: <style> içindeki /* … */ yorumları
// (Tailwind'in lisans başlığı "https://tailwindcss.com" içerir; yorum bir istek değildir) ve
// betik gövdelerindeki düz metin URL'leri (React hata bağlantıları, SVG/XHTML ad alanları;
// bunlar kaynak yüklemesi değildir, CSP de connect-src/default-src 'none' ile engeller).
const disKaynaklar = [];
for (const m of metinUtf8.matchAll(/<link\b[^>]*>/gi)) {
  const href = m[0].match(/\bhref\s*=\s*["']?([^"'\s>]*)/i)?.[1] ?? '';
  if (!href.startsWith('data:')) disKaynaklar.push(`<link>: ${m[0].slice(0, 120)}`);
}
for (const m of metinUtf8.matchAll(/<script\b[^>]*\bsrc\s*=\s*["']?([^"'\s>]*)[^>]*>/gi)) {
  if (!/^(data|blob):/.test(m[1])) disKaynaklar.push(`<script src>: ${m[1].slice(0, 120)}`);
}
const stiller = [...metinUtf8.matchAll(/<style\b[^>]*>([\s\S]*?)<\/style>/gi)].map((m) =>
  m[1].replace(/\/\*[\s\S]*?\*\//g, ''),
);
for (const css of stiller) {
  for (const m of css.matchAll(/@import\b[^;]*/gi)) disKaynaklar.push(`@import: ${m[0].slice(0, 120)}`);
  for (const m of css.matchAll(/url\(\s*["']?\s*((?:https?:)?\/\/[^)"'\s]*)/gi)) {
    disKaynaklar.push(`url(): ${m[1].slice(0, 120)}`);
  }
  for (const m of css.matchAll(/https?:\/\/[^\s"')]*/gi)) disKaynaklar.push(`CSS içinde adres: ${m[0].slice(0, 120)}`);
}
console.log(`<style> blokları: ${stiller.length}`);
if (stiller.length === 0) {
  console.error('HATA: HTML\'de gömülü <style> yok (Tailwind çıktısı gömülmemiş olabilir)');
  hata = true;
}
if (disKaynaklar.length > 0) {
  console.error(`HATA: dış kaynak başvurusu bulundu:\n  ${disKaynaklar.join('\n  ')}`);
  hata = true;
} else {
  console.log('Dış kaynak yok: <link>, src\'li <script>, @import ve dış url() bulunmadı.');
}

process.exit(hata ? 1 : 0);
