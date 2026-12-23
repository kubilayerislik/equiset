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
 *              hazir?: {<motor>: {motor, ms, olcum_sayisi, ortanca_ms}},
 *              kontrast?: {<motor>: {motor, durumlar: [{ekran, tema, ihlal, belirsiz, ...}]}},
 *              e2e?: {<motor>: {gecen, basarisiz, atlanan}} }
 * Her kaynak için tek isteğe bağlı anahtar; yeni kaynaklar eklenebilir.
 */
export function ozetMarkdown(olcumler = {}) {
  const { boyut, hazir, kontrast, e2e } = olcumler ?? {};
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
  satirlar.push('', '### e2e testleri', '', '| Motor | Geçen | Başarısız | Atlanan |', '| --- | --- | --- | --- |');
  for (const m of MOTORLAR) {
    const e = e2e?.[m];
    const g = (x) => (sayi(x) === null ? YOK : x);
    satirlar.push(`| ${m} | ${g(e?.gecen)} | ${g(e?.basarisiz)} | ${g(e?.atlanan)} |`);
  }
  return `${satirlar.join('\n')}\n`;
}

/**
 * Playwright JSON raporundan motor başına sayılar. 'expected' ve 'flaky' geçen,
 * 'unexpected' başarısız, 'skipped' atlanan sayılır.
 */
export function e2eSayilari(rapor) {
  const sayilar = {};
  const gez = (suite) => {
    for (const spec of suite?.specs ?? []) {
      for (const t of spec.tests ?? []) {
        const motor = t.projectName;
        if (typeof motor !== 'string') continue;
        const s = (sayilar[motor] ??= { gecen: 0, basarisiz: 0, atlanan: 0 });
        if (t.status === 'expected' || t.status === 'flaky') s.gecen += 1;
        else if (t.status === 'skipped') s.atlanan += 1;
        else s.basarisiz += 1;
      }
    }
    for (const alt of suite?.suites ?? []) gez(alt);
  };
  for (const suite of rapor?.suites ?? []) gez(suite);
  return sayilar;
}

/**
 * Birden çok raporun motor başına sayılarını toplar (CI'da her tarayıcı ayrı işte koşar).
 * Liste boşsa ya da hiçbir öğe tanımlı değilse undefined döner.
 */
export function e2eSayilariBirlestir(liste) {
  const tanimli = (liste ?? []).filter((s) => s && typeof s === 'object');
  if (tanimli.length === 0) return undefined;
  const toplam = {};
  for (const sayilar of tanimli) {
    for (const [motor, s] of Object.entries(sayilar)) {
      const t = (toplam[motor] ??= { gecen: 0, basarisiz: 0, atlanan: 0 });
      t.gecen += sayi(s?.gecen) ?? 0;
      t.basarisiz += sayi(s?.basarisiz) ?? 0;
      t.atlanan += sayi(s?.atlanan) ?? 0;
    }
  }
  return toplam;
}

/** Test sayısı koruması: gerekli her motorda geçen ≥ taban, başarısız = 0 ve atlanan = 0. Boş liste = tamam. */
export function testSayisiDenetle(sayilar, taban, motorlar) {
  const hatalar = [];
  for (const m of motorlar) {
    const s = sayilar?.[m];
    if (!s) {
      hatalar.push(`${m}: e2e sonucu bulunamadı (motor koşmadı ya da rapor eksik).`);
      continue;
    }
    if (s.gecen < taban) hatalar.push(`${m}: geçen test sayısı ${s.gecen}, taban ${taban} (test silinmiş ya da başarısız).`);
    if (s.basarisiz > 0) hatalar.push(`${m}: ${s.basarisiz} test başarısız; başarısız test kabul edilmez.`);
    if (s.atlanan > 0) hatalar.push(`${m}: ${s.atlanan} test atlanmış; atlama ve fixme yasaktır.`);
  }
  return hatalar;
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
  const argumanlar = process.argv.slice(2);
  const di = argumanlar.indexOf('--denetle');
  // `--rapor <yol>` (tekrarlanabilir, `--denetle`'den önce): raporlar birleştirilir. Yoksa varsayılan rapor okunur.
  const secenekler = di === -1 ? argumanlar : argumanlar.slice(0, di);
  const raporYollari = [];
  for (let i = 0; i < secenekler.length; i++) {
    if (secenekler[i] === '--rapor' && i + 1 < secenekler.length) raporYollari.push(path.resolve(secenekler[++i]));
  }
  if (raporYollari.length === 0) raporYollari.push(path.join(olcumDizini, 'e2e-rapor.json'));
  const e2e = e2eSayilariBirlestir(
    raporYollari.map((y) => oku(y)).filter((r) => r !== undefined).map((r) => e2eSayilari(r)),
  );
  if (di !== -1) {
    const motorlar = argumanlar.slice(di + 1);
    const taban = oku(path.join(kok, 'web', 'e2e', 'sayilar.json'))?.taban;
    const hatalar = Number.isInteger(taban)
      ? testSayisiDenetle(e2e, taban, motorlar)
      : ['web/e2e/sayilar.json okunamadı ya da "taban" tamsayı değil.'];
    if (hatalar.length > 0) {
      for (const h of hatalar) console.error(`HATA: ${h}`);
      process.exit(1);
    }
    const toplam = motorlar.reduce((t, m) => t + e2e[m].gecen, 0);
    console.log(
      `e2e test sayısı tamam (${motorlar.map((m) => `${m} ${e2e[m].gecen}`).join(', ')}; toplam ${toplam}; taban ${taban}).`,
    );
    return;
  }
  const hazir = {};
  for (const m of MOTORLAR) hazir[m] = oku(path.join(olcumDizini, `hazir-${m}.json`));
  const kontrast = {};
  for (const m of MOTORLAR) kontrast[m] = oku(path.join(olcumDizini, `kontrast-${m}.json`));
  const olcumler = {
    boyut: oku(path.join(kok, 'web', 'dist', 'olcum-boyut.json')),
    hazir,
    kontrast,
    e2e,
  };
  const md = ozetMarkdown(olcumler);
  process.stdout.write(md);
  if (process.env.GITHUB_STEP_SUMMARY) appendFileSync(process.env.GITHUB_STEP_SUMMARY, `\n${md}`);
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) main();
