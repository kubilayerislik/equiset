// Bileşen toplama (tasarım §12): saf ayıklayıcılar uydurma girdiyle, bütünü deponun kurulu
// bağımlılıklarıyla sınanır. Derleyicinin gerçek modül listesini eklenti verir; burada örneği kullanılır.
import assert from 'node:assert/strict';
import { realpathSync } from 'node:fs';
import { createRequire } from 'node:module';
import os from 'node:os';
import path from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { bilesenleriTopla, crateleriAyikla, npmDizinleri, stdBolumleri, temelStilPaketleri } from './bilesenler.ts';
import { bildirimUret } from './bildirim.ts';
import { ELLE } from './elle.ts';

const KOK = fileURLToPath(new URL('../..', import.meta.url));
const paketDizini = (ad: string) => realpathSync(path.join(KOK, 'web', 'node_modules', ad));
const MODULLER = [
  '\0rolldown/runtime.js',
  path.join(paketDizini('react'), 'index.js'),
  path.join(paketDizini('react-dom'), 'client.js'),
  createRequire(path.join(paketDizini('react-dom'), 'package.json')).resolve('scheduler'),
  path.join(KOK, 'web/src/main.tsx'),
  path.join(KOK, 'web/src/tema.css'),
  path.join(KOK, 'web/src/worker.ts?worker&inline'),
];

const DERLENEN = `equiset-wasm v0.3.1-dev (/ev/equiset/crates/wasm)|
calamine v0.40.0|MIT
serde v1.0.0|MIT OR Apache-2.0
serde v1.0.0|MIT OR Apache-2.0 (*)
equiset-core v0.3.1-dev (/ev/equiset/crates/core)|`;
const TAM = `${DERLENEN}
serde_derive v1.0.0 (proc-macro)|MIT OR Apache-2.0
syn v3.0.0|MIT OR Apache-2.0
syn v2.0.0|MIT OR Apache-2.0
wasm-bindgen-macro-support v0.2.0|MIT OR Apache-2.0`;

test('makrolar ve şablon crate\'i kapsamdadır; kodu çıktıya girmeyen makro bağımlılıkları değildir', () => {
  assert.deepEqual(
    crateleriAyikla(DERLENEN, TAM).map((c) => `${c.ad} ${c.surum} ${c.beyan}`),
    [
      'calamine 0.40.0 MIT',
      'serde 1.0.0 MIT OR Apache-2.0',
      'serde_derive 1.0.0 MIT OR Apache-2.0',
      'wasm-bindgen-macro-support 0.2.0 MIT OR Apache-2.0',
    ],
  );
});

test('sınıflandırılmamış makro bağımlılığı üretimi adıyla durdurur', () => {
  // Makroların bağımlılıkları ana makineye göre çözülür; fazladan gelen biri metni sessizce değiştiremez.
  assert.throws(() => crateleriAyikla(DERLENEN, `${TAM}\nwinapi v0.3.9|MIT`), /sınıflandırılmamış.*winapi 0\.3\.9/);
  assert.throws(() => crateleriAyikla('anlamsız satır', TAM), /beklenmeyen cargo tree satırı/);
});

test('npm paketleri modül listesinden bulunur; tanınmayan modül üretimi durdurur', () => {
  const adlar = (moduller: string[]) => npmDizinleri(KOK, moduller).map((d) => path.basename(d)).sort();
  assert.deepEqual(adlar(MODULLER), ['react', 'react-dom', 'rolldown', 'scheduler', 'tailwindcss', 'vite']);
  // Kapsamlı paket adı ve iç içe node_modules.
  assert.deepEqual(npmDizinleri(KOK, [path.join(KOK, 'node_modules/a/node_modules/@k/b/dist/x.js')]), [path.join(KOK, 'node_modules/a/node_modules/@k/b')]);
  assert.deepEqual(adlar([path.join(KOK, 'web/src/main.tsx')]), []);
  assert.throws(() => adlar(['\0bilinmeyen/yardimci.js']), /paketi bilinmiyor: bilinmeyen\/yardimci\.js/);
  assert.throws(() => adlar(['/baska/yer/x.js']), /depo dışında: \/baska\/yer\/x\.js/);
});

test('stil dosyasının içe aktardığı paketler bulunur', () => {
  const css = `/* @import "yorumda"; */\n@import "tailwindcss";\n@import '@k/b/tema.css' layer(x);\n@import "./yerel.css";`;
  assert.deepEqual(temelStilPaketleri(css), ['tailwindcss', '@k/b']);
});

test('standart kitaplık belgesinin bölümleri okunur; biçimi değişirse üretim durur', () => {
  const kutu = (yol: string, beyan: string, telif: string) =>
    `<div><p>\n<b>File/Directory:</b> ${yol}\n</p><p><b>License:</b> ${beyan}</p>\n<p><b>Copyright:</b> ${telif}</p></div>`;
  const html = `<h2 id="in-tree-files">x</h2>${kutu('<code>.</code>', 'Apache-2.0 OR MIT', 'A &#38; B')}${kutu('', 'MIT', '2003 C')}<h2 id="out-of-tree-dependencies">y</h2>`;
  assert.deepEqual(stdBolumleri(html), [
    { yol: '.', beyan: 'Apache-2.0 OR MIT', telif: ['Copyright A & B'] },
    { yol: '', beyan: 'MIT', telif: ['Copyright 2003 C'] },
  ]);
  assert.throws(() => stdBolumleri('<html></html>'), /beklenen biçimde değil/);
  assert.throws(() => stdBolumleri(html.replace('<b>License:</b> MIT', '')), /beklenen biçimde değil/);
});

test('deponun bağımlılıklarından üretim: kapsam, içerik ve belirlenimcilik', () => {
  const uret = () => bildirimUret(bilesenleriTopla(KOK, MODULLER), ELLE, '0.0.0');
  const { metin, gruplar } = uret();
  const adlar = new Set(gruplar.flatMap((g) => g.bilesenler.map((b) => b.ad)));
  for (const ad of [
    'react', 'react-dom', 'scheduler', 'tailwindcss', 'vite', 'rolldown', 'esbuild',
    'calamine', 'zopfli', 'zlib-rs', 'encoding_rs', 'wasm-bindgen', 'serde_derive', 'tsify-macros',
    'Rust standart kitaplığı', 'dlmalloc',
  ]) {
    assert.ok(adlar.has(ad), `${ad} eksik`);
  }
  // Geliştirme ve derleme araçları: adları metnin hiçbir yerinde geçmez.
  for (const ad of ['axe-core', 'nalgebra', 'simba', 'proptest', 'lightningcss', 'graceful-fs', 'typescript', 'binding-darwin', 'binding-linux']) {
    assert.ok(!metin.includes(ad), `${ad} metinde`);
  }
  for (const ad of ['syn', 'quote', 'proc-macro2']) assert.ok(!adlar.has(ad), `${ad} kapsamda`);
  assert.ok(![...adlar].some((ad) => ad.startsWith('equiset')));

  const lisanslari = (ad: string) => gruplar.filter((g) => g.bilesenler.some((b) => b.ad === ad)).map((g) => g.lisans);
  assert.deepEqual(lisanslari('zopfli'), ['Apache-2.0']);
  assert.deepEqual(lisanslari('zlib-rs'), ['Zlib']);
  assert.deepEqual(lisanslari('encoding_rs'), ['BSD-3-Clause', 'MIT']);
  assert.deepEqual(lisanslari('unicode-ident'), ['MIT', 'Unicode-3.0']);

  // Makineye özgü yol ve doldurulmamış şablon satırı yok; ikinci üretim bayt bayt aynı.
  for (const iz of [os.homedir(), KOK, 'node_modules/.pnpm', '<year>', '<copyright holders>']) assert.ok(!metin.includes(iz), iz);
  assert.equal(uret().metin, metin);
});
