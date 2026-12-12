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
const sayi = (x) => (typeof x === 'number' && Number.isFinite(x) ? x : null);
const DURUM_ETIKETI = { tamam: 'tamam', uyari: 'uyarı', hata: 'hata' };

/**
 * olcumler = { boyut?: {dosya, bayt, mib, ...},
 *              hazir?: {<motor>: {motor, ms, olcum_sayisi, ortanca_ms}} }
 *              kontrast?: {<motor>: {motor, durumlar: [{ekran, tema, ihlal, belirsiz, ...}]}} }
 * Her kaynak için tek isteğe bağlı anahtar; yeni kaynaklar (e2e) eklenebilir.
 */
export function ozetMarkdown(olcumler = {}) {
  const { boyut, hazir, kontrast } = olcumler ?? {};
  const satirlar = ['## Ölçümler', '', '### HTML boyutu', ''];
  satirlar.push('| Dosya | Boyut | Durum | Uyarı | Sınır |', '| --- | --- | --- | --- | --- |');
  const bayt = sayi(boyut?.bayt);
  const mib = bayt !== null ? bayt / MIB : sayi(boyut?.mib);
  const dosya = typeof boyut?.dosya === 'string' ? boyut.dosya : YOK;
  const durum = bayt !== null ? DURUM_ETIKETI[butceDurumu(bayt)] : mib !== null ? DURUM_ETIKETI[butceDurumu(mib * MIB)] : YOK;
  satirlar.push(
    `| ${dosya} | ${mib === null ? YOK : `${mib.toFixed(2)} MiB`} | ${durum} | ${UYARI_MIB} MiB | ${SINIR_MIB} MiB |`,
  );
  satirlar.push('', '### Worker hazır süresi', '', '| Motor | Süre |', '| --- | --- |');
  for (const m of MOTORLAR) {
    const h = hazir?.[m];
    const ms = sayi(h?.ortanca_ms) ?? sayi(h?.ms);
    const n = sayi(h?.olcum_sayisi);
    satirlar.push(`| ${m} | ${ms === null ? YOK : `${ms} ms ortanca${n === null ? '' : ` (${n} ölçüm)`}`} |`);
  }
  satirlar.push(
    '',
    '### Kontrast (axe-core, color-contrast)',
    '',
    '| Motor | Denetlenen durum | İhlal | Belirsiz |',
    '| --- | --- | --- | --- |',
  );
  for (const m of MOTORLAR) {
    const durumlar = kontrast?.[m]?.durumlar;
    if (!Array.isArray(durumlar)) {
      satirlar.push(`| ${m} | ${YOK} | ${YOK} | ${YOK} |`);
      continue;
    }
    const topla = (anahtar) => durumlar.reduce((t, d) => t + (sayi(d?.[anahtar]) ?? 0), 0);
    satirlar.push(`| ${m} | ${durumlar.length} | ${topla('ihlal')} | ${topla('belirsiz')} |`);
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
  const kontrast = {};
  for (const m of MOTORLAR) kontrast[m] = oku(path.join(olcumDizini, `kontrast-${m}.json`));
  const olcumler = {
    boyut: oku(path.join(kok, 'web', 'dist', 'olcum-boyut.json')),
    hazir,
    kontrast,
  };
  const md = ozetMarkdown(olcumler);
  process.stdout.write(md);
  if (process.env.GITHUB_STEP_SUMMARY) appendFileSync(process.env.GITHUB_STEP_SUMMARY, `\n${md}`);
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) main();
