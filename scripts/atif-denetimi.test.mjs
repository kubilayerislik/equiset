import assert from 'node:assert/strict';
import test from 'node:test';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { atifDenetle, cargoSurumu, cffOku, depoyuDenetle } from './atif-denetimi.mjs';

const KOK = path.join(path.dirname(fileURLToPath(import.meta.url)), '..');
const oku = (p) => readFileSync(path.join(KOK, p), 'utf8');
const gercek = () => ({
  zenodoMetni: oku('.zenodo.json'),
  cffMetni: oku('CITATION.cff'),
  cargoMetni: oku('crates/core/Cargo.toml'),
});

test('depodaki .zenodo.json, CITATION.cff ve Cargo.toml tutarlı', () => {
  assert.deepEqual(depoyuDenetle(KOK), []);
});

test('depodaki CITATION.cff beklenen alanları okur', () => {
  const c = cffOku(oku('CITATION.cff'));
  assert.equal(c['cff-version'], '1.2.0');
  assert.equal(c.version, cargoSurumu(oku('crates/core/Cargo.toml')));
  assert.equal(c.authors.length, 1);
  assert.ok(!c.abstract.includes('\n'));
});

// Her bozma tek bir alanı değiştirir; denetimin ilk iletisi o alanı adıyla bildirmeli.
const bozmalar = [
  ['başlık', (g) => ({ ...g, cffMetni: g.cffMetni.replace(/^title: .*$/m, 'title: Equiset2') }), /başlık farklı/],
  ['yazar adı', (g) => ({ ...g, cffMetni: g.cffMetni.replace('given-names: Kubilay', 'given-names: K.') }), /yazar adı farklı/],
  [
    'kurum',
    (g) => ({ ...g, zenodoMetni: g.zenodoMetni.replace('"Fenerbahçe University"', '"Fenerbahce University"') }),
    /kurumu farklı/,
  ],
  [
    'ORCID (CITATION.cff)',
    (g) => ({ ...g, cffMetni: g.cffMetni.replace('https://orcid.org/0000-0002-0744-4435', 'https://orcid.org/0000-0002-0744-4436') }),
    /ORCID'i farklı/,
  ],
  [
    'ORCID (.zenodo.json URL olarak)',
    (g) => ({ ...g, zenodoMetni: g.zenodoMetni.replace('"0000-0002-0744-4435"', '"https://orcid.org/0000-0002-0744-4435"') }),
    /yalın kimlik değil/,
  ],
  ['lisans', (g) => ({ ...g, cffMetni: g.cffMetni.replace(/^license: .*$/m, 'license: Apache-2.0') }), /lisans farklı/],
  ['sürüm', (g) => ({ ...g, cffMetni: g.cffMetni.replace(/^version: .*$/m, 'version: 0.3.1') }), /Cargo\.toml \[package\] version/],
  [
    '.zenodo.json version',
    (g) => ({ ...g, zenodoMetni: JSON.stringify({ ...JSON.parse(g.zenodoMetni), version: '0.4.0' }) }),
    /"version" alanı olmamalı/,
  ],
  [
    'açıklama',
    (g) => ({ ...g, zenodoMetni: g.zenodoMetni.replace('two balanced groups', 'two groups') }),
    /description ile CITATION\.cff abstract farklı/,
  ],
];

for (const [ad, boz, beklenen] of bozmalar) {
  test(`bozuk kopya yakalanır: ${ad}`, () => {
    const hatalar = atifDenetle(boz(gercek()));
    assert.ok(hatalar.length >= 1, 'hata bekleniyordu');
    assert.match(hatalar[0], beklenen, hatalar.join('\n'));
  });
}

test('açıklama karşılaştırması yalnızca boşlukları normalleştirir', () => {
  const g = gercek();
  const z = JSON.parse(g.zenodoMetni);
  z.description = `  ${z.description.replaceAll(' ', '  ')}  `;
  assert.deepEqual(atifDenetle({ ...g, zenodoMetni: JSON.stringify(z) }), []);
});

test('geçersiz JSON ve desteklenmeyen YAML durur', () => {
  const g = gercek();
  assert.throws(() => atifDenetle({ ...g, zenodoMetni: g.zenodoMetni.slice(0, -3) }), /geçerli JSON değil/);
  assert.throws(() => atifDenetle({ ...g, cffMetni: `${g.cffMetni}\nfoo: {a: 1}\n` }), /desteklenmeyen YAML/);
  assert.throws(() => atifDenetle({ ...g, cffMetni: `${g.cffMetni}\n  stray: girinti\n` }), /liste öğesi bekleniyordu/);
  assert.throws(() => atifDenetle({ ...g, cffMetni: `${g.cffMetni}\ntitle: Yine\n` }), /yinelenen anahtar title/);
});

test('cffOku: katlanmış blok, tırnaklar ve listeler', () => {
  const c = cffOku(
    [
      'a: >-',
      '  bir',
      '  iki',
      '',
      '  üç',
      'b: "x: y"',
      "c: 'it''s'",
      'd:',
      '  - p',
      '  - q',
      'e:',
      '  - k: 1',
      '    l: m',
      '',
    ].join('\n'),
  );
  assert.deepEqual(c, { a: 'bir iki\nüç', b: 'x: y', c: "it's", d: ['p', 'q'], e: [{ k: '1', l: 'm' }] });
});

test('CI: cffconvert adımı sabit dosyadan --require-hashes ve --no-build-isolation ile kurar, doğrular ve devre dışı değil', () => {
  const yml = oku('.github/workflows/ci.yml');
  const i = yml.indexOf('- name: cffconvert ile CITATION.cff doğrulaması');
  assert.ok(i >= 0, 'adım yok');
  const adim = yml.slice(i, yml.indexOf('\n\n', i));
  assert.match(adim, /gereksinim=\.github\/cffconvert-requirements\.txt/);
  // Derleme aracı (setuptools) önce kurulur: girdisi hash satırlarıyla geçici bir gereksinim dosyasına
  // alınır. Kısıt dosyası (-c) kullanılmaz; venv'in pip'i 25.0.1 kısıttaki hash'i okumaz (CI a0c3794).
  assert.match(adim, /awk '\/\^setuptools==\/\{p=1\} p\{print; if \(\$0 !~ \/\\\\\$\/\) exit\}' "\$gereksinim" > "\$derleme_araci"/);
  assert.match(adim, /grep -q -- '--hash=sha256:' "\$derleme_araci"/);
  assert.match(adim, /pip install [^\n]*--require-hashes --no-deps -r "\$derleme_araci"/);
  assert.doesNotMatch(adim, /pip install [^\n]* -c /);
  assert.match(adim, /pip install [^\n]*--require-hashes --no-build-isolation -r "\$gereksinim"/);
  assert.doesNotMatch(adim, /pip install(?![^\n]*--require-hashes)/);
  assert.match(adim, /paket, hepsi dosyadaki sha256 ile kuruldu/);
  assert.match(adim, /cffconvert" --validate -i CITATION\.cff/);
  assert.doesNotMatch(adim, /\bif:|continue-on-error|\|\| *true/);
  assert.match(yml, /actions\/setup-python@v\d+\n\s+with:\n\s+python-version: \$\{\{ env\.PYTHON_VERSION \}\}/);
  assert.match(oku('tools.env'), /^PYTHON_VERSION=\d+\.\d+\.\d+$/m);
  // Gereksinim dosyasındaki her paket == ile sabit ve en az bir sha256 taşır.
  const gereksinim = oku('.github/cffconvert-requirements.txt').replace(/\\\n\s*/g, ' ');
  const paketler = gereksinim.split('\n').filter((s) => s.trim() && !s.startsWith('#'));
  assert.ok(paketler.some((s) => s.startsWith('cffconvert==')), 'cffconvert yok');
  assert.ok(paketler.some((s) => s.startsWith('setuptools==')), 'derleme aracı setuptools yok');
  for (const s of paketler) assert.match(s, /^[A-Za-z0-9._-]+==\S+(\s+--hash=sha256:[0-9a-f]{64})+\s*$/, s);
});

test('cargoSurumu: yalnızca [package] bölümünü okur', () => {
  assert.equal(cargoSurumu('[dependencies]\nversion = "9"\n[package]\nname = "x"\nversion = "1.2.3"\n'), '1.2.3');
  assert.throws(() => cargoSurumu('[package]\nversion.workspace = true\n'), /version = "…" yok/);
});
