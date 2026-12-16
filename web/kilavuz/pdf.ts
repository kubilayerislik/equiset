// Kılavuzu (docs/kullanim-kilavuzu.md) ağsız bir PDF'e çevirir: Markdown → HTML → Chromium yazdırma.
// Kullanım: node kilavuz/pdf.ts [kilavuz.md yolu]   (yol verilmezse docs/kullanim-kilavuzu.md)
// Görseller yerel file:// yolundan yüklenir; file: dışındaki her istek reddedilir ve sayılır.
import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { chromium } from '@playwright/test';
import { kilavuzBasligiOku } from './denetim.ts';
import { DEPO_KOKU } from './html.ts';
import { mdHtml } from './md.ts';

const CSS = `
@page { size: A4; margin: 18mm; }
html { font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Helvetica, Arial, sans-serif; font-size: 11pt; line-height: 1.5; color: #111; }
body { margin: 0; }
h1, h2, h3, h4 { break-after: avoid; line-height: 1.25; }
h1 { font-size: 22pt; }
h2 { font-size: 16pt; margin-top: 1.6em; }
h3 { font-size: 13pt; }
img { max-width: 100%; height: auto; break-inside: avoid; }
figure, table, pre, blockquote { break-inside: avoid; }
table { border-collapse: collapse; }
th, td { border: 1px solid #999; padding: 3pt 6pt; }
code, pre { font-family: ui-monospace, Menlo, Consolas, monospace; font-size: 10pt; }
pre { background: #f3f3f3; padding: 6pt; white-space: pre-wrap; }
.etiket { font-weight: 700; }
.alinti { font-style: italic; }
nav.icindekiler { break-after: page; }
nav.icindekiler h2 { margin-top: 0; }
nav.icindekiler ol { list-style: none; padding-left: 0; }
nav.icindekiler li.d3 { margin-left: 1.2em; }
nav.icindekiler a { color: inherit; text-decoration: none; }
`;

function kacis(s: string): string {
  return s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
}

async function main(): Promise<number> {
  const arg = process.argv[2];
  const mdYolu = arg
    ? path.resolve(process.cwd(), arg)
    : path.join(DEPO_KOKU, 'docs', 'kullanim-kilavuzu.md');
  if (!existsSync(mdYolu)) {
    console.error(`kılavuz bulunamadı: ${mdYolu}`);
    return 1;
  }
  const md = readFileSync(mdYolu, 'utf8');
  const { surum } = kilavuzBasligiOku(md);
  const { govde, icindekiler } = mdHtml(md, path.dirname(mdYolu), surum);
  if (/href="file:/i.test(govde)) {
    console.error('kılavuzda file: ile başlayan bağlantı var; PDF üretilmedi.');
    return 1;
  }

  const liste = icindekiler
    .map((o) => `<li class="d${o.duzey}"><a href="#${o.kimlik}">${kacis(o.metin)}</a></li>`)
    .join('\n');
  const html = `<!doctype html>
<html lang="tr"><head><meta charset="utf-8"><title>Equiset kullanım kılavuzu v${surum}</title>
<style>${CSS}</style></head><body>
<nav class="icindekiler"><h2>İçindekiler</h2><ol>
${liste}
</ol></nav>
${govde}
</body></html>
`;

  const cikti = path.join(DEPO_KOKU, 'web', 'dist-kilavuz');
  mkdirSync(cikti, { recursive: true });
  const htmlYolu = path.join(cikti, 'kilavuz.html');
  const pdfYolu = path.join(cikti, `equiset-kullanim-kilavuzu-v${surum}.pdf`);
  writeFileSync(htmlYolu, html);

  let reddedilen = 0;
  const tarayici = await chromium.launch();
  try {
    const sayfa = await tarayici.newPage();
    await sayfa.route('**/*', async (rota) => {
      if (rota.request().url().startsWith('file:')) {
        await rota.continue();
      } else {
        reddedilen += 1;
        console.error(`reddedilen ağ isteği: ${rota.request().url()}`);
        await rota.abort();
      }
    });
    await sayfa.goto(`file://${htmlYolu}`, { waitUntil: 'load' });
    await sayfa.pdf({ format: 'A4', printBackground: true, path: pdfYolu });
  } finally {
    await tarayici.close();
  }

  if (reddedilen > 0) {
    console.error(`${reddedilen} ağ isteği reddedildi; PDF güvenilmez.`);
    return 1;
  }
  const sha = createHash('sha256').update(readFileSync(pdfYolu)).digest('hex');
  console.log(`${pdfYolu}\nSHA-256: ${sha}`);
  return 0;
}

main().then(
  (kod) => process.exit(kod),
  (hata: unknown) => {
    console.error(hata instanceof Error ? hata.message : String(hata));
    process.exit(1);
  },
);
