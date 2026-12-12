#!/usr/bin/env node
// Ölçüm dosyalarını okuyup Markdown özeti yazar (GITHUB_STEP_SUMMARY tanımlıysa ona da ekler).
// Eksik dosya hata değildir; ilgili hücre "—" olur.
import { appendFileSync, existsSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

export const MIB = 1024 * 1024;
export const UYARI_MIB = 4;
export const SINIR_MIB = 5;
export const MOTORLAR = ['chromium', 'firefox', 'webkit'];

/** HTML bayt sayısının bütçe durumu: > 5 MiB hata, > 4 MiB uyarı. */
export function butceDurumu(bayt) {
  if (bayt > SINIR_MIB * MIB) return 'hata';
  if (bayt > UYARI_MIB * MIB) return 'uyari';
  return 'tamam';
}

const YOK = '—';

/**
 * olcumler = { boyut?: {dosya, bayt, mib, ...}, hazir?: {<motor>: {hazir_ms}},
 *              e2e?: {<motor>: testSayisi} }
 */
export function ozetMarkdown(olcumler = {}) {
  const { boyut, hazir = {}, e2e = {} } = olcumler;
  const satirlar = ['## Ölçümler', '', '### HTML boyutu', ''];
  satirlar.push('| Dosya | Boyut | Uyarı | Sınır |', '| --- | --- | --- | --- |');
  const mib = boyut ? (boyut.mib ?? boyut.bayt / MIB) : null;
  satirlar.push(
    `| ${boyut?.dosya ?? YOK} | ${mib === null ? YOK : `${mib.toFixed(2)} MiB`} | ${UYARI_MIB} MiB | ${SINIR_MIB} MiB |`,
  );
  satirlar.push('', '### Motorlar', '', '| Motor | Worker hazır | e2e testi |', '| --- | --- | --- |');
  for (const m of MOTORLAR) {
    const ms = hazir[m]?.hazir_ms;
    const n = e2e[m];
    satirlar.push(`| ${m} | ${typeof ms === 'number' ? `${ms} ms` : YOK} | ${typeof n === 'number' ? n : YOK} |`);
  }
  return `${satirlar.join('\n')}\n`;
}

function oku(yol) {
  if (!existsSync(yol)) return undefined;
  try {
    return JSON.parse(readFileSync(yol, 'utf8'));
  } catch {
    return undefined;
  }
}

function main() {
  const kok = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
  const olcumDizini = path.join(kok, 'web', 'test-results', 'olcumler');
  const hazir = {};
  for (const m of MOTORLAR) hazir[m] = oku(path.join(olcumDizini, `hazir-${m}.json`));
  const olcumler = {
    boyut: oku(path.join(kok, 'web', 'dist', 'olcum-boyut.json')),
    hazir,
    e2e: oku(path.join(olcumDizini, 'e2e-rapor.json')),
  };
  const md = ozetMarkdown(olcumler);
  process.stdout.write(md);
  if (process.env.GITHUB_STEP_SUMMARY) appendFileSync(process.env.GITHUB_STEP_SUMMARY, `\n${md}`);
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) main();
