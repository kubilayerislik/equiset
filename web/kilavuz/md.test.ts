import assert from 'node:assert/strict';
import { test } from 'node:test';
import { mdHtml } from './md.ts';

test('etiket kalın, alıntı tırnaklı italik', () => {
  const { govde } = mdHtml('[[Devam]] {{Bu ne?}}', '/d', '0.3.0');
  assert.ok(govde.includes('<strong class="etiket">Devam</strong>'), govde);
  assert.ok(govde.includes('<q class="alinti"><em>Bu ne?</em></q>'), govde);
  assert.ok(!govde.includes('[['));
  assert.ok(!govde.includes('{{'));
});

test('başlık kimliği Türkçe harfleri sadeleştirir', () => {
  const { govde, icindekiler } = mdHtml('## Adım 2 · Bilgiler', '/d', '0.3.0');
  assert.deepEqual(icindekiler[0], {
    duzey: 2,
    metin: 'Adım 2 · Bilgiler',
    kimlik: 'adim-2-bilgiler',
  });
  assert.ok(govde.includes('id="adim-2-bilgiler"'), govde);
});

test('görsel yolu file:// olur', () => {
  const { govde } = mdHtml('![a](kullanim-kilavuzu/gorseller/x.png)', '/d', '0.3.0');
  assert.ok(govde.includes('src="file:///d/kullanim-kilavuzu/gorseller/x.png"'), govde);
});

test('başlık yorumu çıktıya girmez', () => {
  const md = `<!-- kilavuz: surum=0.3.0 html_sha256=${'a'.repeat(64)} -->\n# Başlık\n\nMetin`;
  const { govde } = mdHtml(md, '/d', '0.3.0');
  assert.ok(!govde.includes('kilavuz:'), govde);
  assert.ok(!govde.includes('<!--'), govde);
  assert.ok(govde.includes('Başlık'));
});

const GH = 'https://github.com/kubilayerislik/equiset/blob/v0.3.0/docs/';

test('göreli .md bağlantısı GitHub etiket adresine döner, parça korunur', () => {
  const { govde } = mdHtml('[a](kilavuz.md) [b](kilavuz.md#x-y)', '/d', '0.3.0');
  assert.ok(govde.includes(`href="${GH}kilavuz.md"`), govde);
  assert.ok(govde.includes(`href="${GH}kilavuz.md#x-y"`), govde);
});

test('http bağlantısı ve #çapa aynen kalır', () => {
  const { govde } = mdHtml('[a](https://example.org/y) [b](#bolum)', '/d', '0.3.0');
  assert.ok(govde.includes('href="https://example.org/y"'), govde);
  assert.ok(govde.includes('href="#bolum"'), govde);
});

test('hiçbir href file:// ile başlamaz', () => {
  const { govde } = mdHtml('[a](kilavuz.md) ![g](r/x.png) [b](#c)', '/d', '0.3.0');
  assert.ok(!/href="file:/i.test(govde), govde);
});
