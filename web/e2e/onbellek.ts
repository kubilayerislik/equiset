// iptal-uzun.xlsx önbelleği için saf yardımcılar (Playwright'tan bağımsız; birim testi var).
// Anahtar dosyası xlsx'in yanındadır: ilk satır anahtar, ikinci satır "<tohum> <çekim>".
import { createHash } from 'node:crypto';
import { existsSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';

function sha256(veri: Buffer | string): string {
  return createHash('sha256').update(veri).digest('hex');
}

/** Bir dizindeki dosyaların göreli yolları, sıralı ve '/' ayraçlı. */
function dosyalar(kok: string, goreli = ''): string[] {
  const girdiler = readdirSync(path.join(kok, goreli), { withFileTypes: true });
  const sonuc: string[] = [];
  for (const g of girdiler) {
    const yol = goreli === '' ? g.name : `${goreli}/${g.name}`;
    if (g.isDirectory()) sonuc.push(...dosyalar(kok, yol));
    else if (g.isFile()) sonuc.push(yol);
  }
  return sonuc.sort();
}

/**
 * Anahtar = testdata-gen sürümü + `testdata-gen/src` dosyalarının SHA-256'sı
 * (sıralı göreli yol + içerik) + `Cargo.lock`'un SHA-256'sı.
 */
export function onbellekAnahtari(depoKoku: string): string {
  const tg = path.join(depoKoku, 'crates', 'testdata-gen');
  const manifest = readFileSync(path.join(tg, 'Cargo.toml'), 'utf8');
  const surum = /^version\s*=\s*"([^"]+)"/m.exec(manifest)?.[1];
  if (!surum) throw new Error('testdata-gen sürümü okunamadı');
  const src = path.join(tg, 'src');
  const h = createHash('sha256');
  for (const g of dosyalar(src)) {
    h.update(g);
    h.update('\0');
    h.update(sha256(readFileSync(path.join(src, g))));
    h.update('\n');
  }
  const kilit = sha256(readFileSync(path.join(depoKoku, 'Cargo.lock')));
  return `${surum} ${h.digest('hex')} ${kilit}`;
}

export function anahtarYolu(xlsxYolu: string): string {
  return path.join(path.dirname(xlsxYolu), 'iptal-uzun.anahtar');
}

/** xlsx ve anahtar dosyası varsa ve anahtar tutuyorsa true. */
export function onbellekGecerli(yol: string, anahtar: string): boolean {
  const ay = anahtarYolu(yol);
  if (!existsSync(yol) || !existsSync(ay)) return false;
  const satirlar = readFileSync(ay, 'utf8').split('\n');
  return satirlar[0] === anahtar && /^\d+ \d+$/.test(satirlar[1] ?? '');
}

export function onbellekOku(yol: string): { tohum: string; cekim: string } {
  const [tohum, cekim] = (readFileSync(anahtarYolu(yol), 'utf8').split('\n')[1] ?? '').split(' ');
  return { tohum, cekim };
}

export function onbellekYaz(yol: string, anahtar: string, tohum: string, cekim: string): void {
  writeFileSync(anahtarYolu(yol), `${anahtar}\n${tohum} ${cekim}\n`);
}
