// Eklenti, küçük bir projenin gerçek Vite derlemesiyle sınanır: modül listesi, gömme, ayrı dosya, durma.
import assert from 'node:assert/strict';
import { mkdtempSync, readdirSync, readFileSync, realpathSync, rmSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { after, test } from 'node:test';
import { build } from 'vite';
import { viteSingleFile } from 'vite-plugin-singlefile';
import { betikDizesi } from './bildirim.ts';
import { lisansEklentileri } from './eklenti.ts';

const proje = realpathSync(mkdtempSync(path.join(os.tmpdir(), 'equiset-lisans-')));
after(() => rmSync(proje, { recursive: true, force: true }));
writeFileSync(path.join(proje, 'index.html'), '<!doctype html><body><script type="module" src="/ana.js"></script></body>');
writeFileSync(
  path.join(proje, 'ana.js'),
  `import metin from 'virtual:ucuncu-taraf-lisanslari';\nimport Isci from './isci.js?worker&inline';\ndocument.body.append(metin);\nnew Isci();\n`,
);
writeFileSync(path.join(proje, 'isci.js'), `import { yanit } from './yalniz-isci.js';\npostMessage(yanit);\n`);
writeFileSync(path.join(proje, 'yalniz-isci.js'), 'export const yanit = Date.now();\n');

async function derle(uret: (moduller: string[]) => string, lisanslar = lisansEklentileri('1.2.3', uret)) {
  await build({
    root: proje,
    configFile: false,
    logLevel: 'silent',
    plugins: [lisanslar.ana, viteSingleFile()],
    worker: { format: 'iife', plugins: () => [lisanslar.isci] },
  });
}

test('metin betiğe ve ayrı dosyaya aynen yazılır; üretici ana sayfanın ve Worker\'ın modüllerini görür', async () => {
  const zor = `A</script><link rel="stylesheet" href="https://ornek.invalid/a.css"><style>b</style><!-- $& $1 \\ "'\`\${c} ğ\n`;
  let gorulen: string[] = [];
  await derle((moduller) => {
    gorulen = moduller;
    return zor;
  });
  const dist = path.join(proje, 'dist');
  assert.deepEqual(readdirSync(dist).sort(), ['equiset-v1.2.3-ucuncu-taraf-lisanslari.txt', 'index.html']);
  assert.equal(readFileSync(path.join(dist, 'equiset-v1.2.3-ucuncu-taraf-lisanslari.txt'), 'utf8'), zor);
  const html = readFileSync(path.join(dist, 'index.html'), 'utf8');
  assert.equal(html.split(betikDizesi(zor)).length, 2);
  assert.ok(!/<link|<style/.test(html));

  const adlar = gorulen.map((id) => path.relative(proje, id));
  for (const ad of ['ana.js', 'isci.js?worker&inline', 'isci.js', 'yalniz-isci.js']) assert.ok(adlar.includes(ad), ad);
  // Eklentinin kendi sanal modülü üçüncü taraf kodu değildir.
  assert.ok(!gorulen.some((id) => id.includes('ucuncu-taraf-lisanslari')));
});

test('İngilizce metin de sürümden adlanan ayrı bir dosyaya aynen yazılır', async () => {
  const ana = path.join(proje, 'ana.js');
  const onceki = readFileSync(ana, 'utf8');
  const en = `English text $& "'\n`;
  writeFileSync(
    ana,
    `import tr from 'virtual:ucuncu-taraf-lisanslari';\nimport en from 'virtual:ucuncu-taraf-lisanslari-en';\ndocument.body.append(tr, en);\n`,
  );
  try {
    await derle(() => '', lisansEklentileri('1.2.3', () => 'Türkçe metin', () => en));
  } finally {
    writeFileSync(ana, onceki);
  }
  const dist = path.join(proje, 'dist');
  assert.deepEqual(readdirSync(dist).sort(), [
    'equiset-v1.2.3-third-party-licenses.txt',
    'equiset-v1.2.3-ucuncu-taraf-lisanslari.txt',
    'index.html',
  ]);
  assert.equal(readFileSync(path.join(dist, 'equiset-v1.2.3-third-party-licenses.txt'), 'utf8'), en);
  assert.equal(readFileSync(path.join(dist, 'equiset-v1.2.3-ucuncu-taraf-lisanslari.txt'), 'utf8'), 'Türkçe metin');
});

test('aynı eklentiyle ikinci derleme önceki derlemenin modüllerini taşımaz', async () => {
  const gorulen: string[][] = [];
  const lisanslar = lisansEklentileri('1.2.3', (moduller) => {
    gorulen.push(moduller.map((id) => path.relative(proje, id)));
    return 'metin';
  });
  const ana = path.join(proje, 'ana.js');
  const onceki = readFileSync(ana, 'utf8');
  try {
    await derle(() => '', lisanslar);
    writeFileSync(ana, `import metin from 'virtual:ucuncu-taraf-lisanslari';\ndocument.body.append(metin);\n`);
    await derle(() => '', lisanslar);
  } finally {
    writeFileSync(ana, onceki);
  }
  assert.ok(gorulen[0].includes('yalniz-isci.js'));
  assert.ok(gorulen[1].includes('ana.js'));
  for (const ad of ['isci.js', 'isci.js?worker&inline', 'yalniz-isci.js']) assert.ok(!gorulen[1].includes(ad), ad);
});

test('üretici durursa derleme de durur', async () => {
  await assert.rejects(
    derle(() => {
      throw new Error('ornek-paket 1.0.0: MIT metnini taşıyan dosya yok');
    }),
    /ornek-paket 1\.0\.0/,
  );
});

test('metni kullanan betik yoksa derleme durur', async () => {
  const ana = path.join(proje, 'ana.js');
  const onceki = readFileSync(ana, 'utf8');
  writeFileSync(ana, 'document.title = "x";\n');
  try {
    await assert.rejects(derle(() => 'metin'), /lisans metni betikte 0 yere yerleşti/);
  } finally {
    writeFileSync(ana, onceki);
  }
});
