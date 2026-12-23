// Bileşen toplama (tasarım §12): saf ayıklayıcılar uydurma girdiyle, bütünü deponun kurulu
// bağımlılıklarıyla sınanır. Derleyicinin gerçek modül listesini eklenti verir; burada örneği kullanılır.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync, realpathSync } from 'node:fs';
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
    crateleriAyikla(DERLENEN, TAM, TAM).map((c) => `${c.ad} ${c.surum} ${c.beyan}`),
    [
      'calamine 0.40.0 MIT',
      'serde 1.0.0 MIT OR Apache-2.0',
      'serde_derive 1.0.0 MIT OR Apache-2.0',
      'wasm-bindgen-macro-support 0.2.0 MIT OR Apache-2.0',
    ],
  );
});

test('yalnız derleme bağımlılığı olarak gelen crate sınıflandırılmadıysa üretim durur; şablon taşıyorsa girer', () => {
  // Bugün derleme bağımlılığı yalnızca normal ağaçta da olan crate'lerdir: liste değişmez.
  assert.equal(crateleriAyikla(DERLENEN, TAM, TAM).length, 4);
  assert.throws(() => crateleriAyikla(DERLENEN, TAM, `${TAM}\ncc v1.2.0|MIT OR Apache-2.0`), /sınıflandırılmamış derleme bağımlılığı.*cc 1\.2\.0/);
  // Derleme betiğinin kullandığı bilinen araç girmez, kod şablonu taşıyan girer.
  const derleme = `${TAM}\nsyn v1.0.0|MIT OR Apache-2.0\nwasm-bindgen-macro-support v0.3.0|MIT OR Apache-2.0`;
  assert.deepEqual(
    crateleriAyikla(DERLENEN, TAM, derleme).map((c) => `${c.ad} ${c.surum}`).slice(4),
    ['wasm-bindgen-macro-support 0.3.0'],
  );
});

test('sınıflandırılmamış makro bağımlılığı üretimi adıyla durdurur', () => {
  // Makroların bağımlılıkları ana makineye göre çözülür; fazladan gelen biri metni sessizce değiştiremez.
  const fazla = `${TAM}\nwinapi v0.3.9|MIT`;
  assert.throws(() => crateleriAyikla(DERLENEN, fazla, fazla), /sınıflandırılmamış makro bağımlılığı.*winapi 0\.3\.9/);
  assert.throws(() => crateleriAyikla('anlamsız satır', TAM, TAM), /beklenmeyen cargo tree satırı/);
});

test('npm paketleri modül listesinden bulunur; tanınmayan modül üretimi durdurur', () => {
  const adlar = (moduller: string[]) => npmDizinleri(KOK, moduller).map((d) => path.basename(d)).sort();
  assert.deepEqual(adlar(MODULLER), ['react', 'react-dom', 'rolldown', 'scheduler', 'tailwindcss', 'vite']);
  // Kapsamlı paket adı ve iç içe node_modules.
  assert.deepEqual(npmDizinleri(KOK, [path.join(KOK, 'node_modules/a/node_modules/@k/b/dist/x.js')]), [path.join(KOK, 'node_modules/a/node_modules/@k/b')]);
  assert.deepEqual(adlar([path.join(KOK, 'web/src/main.tsx')]), []);
  assert.throws(() => adlar(['\0bilinmeyen/yardimci.js']), /paketi bilinmiyor: bilinmeyen\/yardimci\.js/);
  assert.throws(() => adlar(['/baska/yer/x.js']), /depo dışında: \/baska\/yer\/x\.js/);
  // Depo içinde yalnızca arayüz kaynağı, örnek dosya ve sayfa beklenir.
  assert.deepEqual(adlar([path.join(KOK, 'testdata/equiset-ornek.xlsx?inline'), path.join(KOK, 'web/index.html')]), []);
  for (const yer of ['scripts/check-dist.mjs', 'web/vite.config.ts', 'web/srcx/a.ts', 'web/lisanslar/elle.ts']) {
    assert.throws(() => adlar([path.join(KOK, yer)]), new RegExp(`beklenmeyen yerde: ${yer.replaceAll('.', '\\.')}`));
  }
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

  // Rust'ın kendi telif satırı ve kutudaki Unicode satırı, dosyadaki eşleriyle tek satır olur.
  const unicode = gruplar.find((g) => g.lisans === 'Unicode-3.0')!.bilesenler.find((b) => b.ad.endsWith('library/core/src/unicode'))!;
  assert.deepEqual(unicode.telif, ['Copyright © 1991-2024 Unicode, Inc.']);

  // Makineye özgü yol ve doldurulmamış şablon satırı yok; ikinci üretim bayt bayt aynı.
  for (const iz of [os.homedir(), KOK, 'node_modules/.pnpm', '<year>', '<copyright holders>']) assert.ok(!metin.includes(iz), iz);
  assert.equal(uret().metin, metin);
});

test("standart kitaplığın içindeki musl kökenli libm kodu, libm crate'i bağımlılıklarda olmasa da bildirilir", () => {
  // compiler_builtins'in libm_math bölümü (log2, round) bağlayıcı haritasında; bildirimi araç zincirinin belgesinde yok.
  const crateSiz = bilesenleriTopla(KOK, MODULLER).filter((b) => !(b.kaynak === 'crates.io' && b.ad === 'libm'));
  const { metin, gruplar } = bildirimUret(crateSiz, ELLE, '0.0.0');
  const ad = 'Rust standart kitaplığı, library/compiler-builtins/libm';
  assert.deepEqual(gruplar.filter((g) => g.bilesenler.some((b) => b.ad === ad)).map((g) => g.lisans), ['MIT']);
  for (const parca of ['Copyright © 2005-2020 Rich Felker, et al.', 'Copyright © 1993,2004 Sun Microsystems', 'Copyright (c) 2018 Jorge Aparicio']) {
    assert.ok(metin.includes(parca), parca);
  }
});

test('depodaki standart kitaplık bildirimi kaynağıyla aynıdır; silinirse üretim durur', () => {
  const dosya = path.join(KOK, 'web', 'lisanslar', 'rust', 'compiler-builtins-libm-LICENSE.txt');
  // Kaynak: rust-lang/compiler-builtins deposunun libm/LICENSE.txt'i, libm 0.2.16 crate'iyle yayımlanan kopya.
  assert.equal(createHash('sha256').update(readFileSync(dosya)).digest('hex'), '3823dda7cf046602f4b4e77ec8e227863dc4736037cc85bb33d9f19febe16bb7');
  const bilesenler = bilesenleriTopla(KOK, MODULLER).map((b) => ({ ...b, dosyalar: b.dosyalar.filter((d) => d.ad !== path.basename(dosya)) }));
  assert.throws(() => bildirimUret(bilesenler, ELLE, '0.0.0'), /compiler-builtins\/libm 1\.100\.1: elle kaydın kaynağı yok/);
});
