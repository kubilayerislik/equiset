import assert from 'node:assert/strict';
import { test } from 'node:test';
import { mdHtml } from './md.ts';

test('etiket kalın, alıntı tırnaklı italik', () => {
  const { govde } = mdHtml('[[Devam]] {{Bu ne?}}', '/d');
  assert.ok(govde.includes('<strong class="etiket">Devam</strong>'), govde);
  assert.ok(govde.includes('<q class="alinti"><em>Bu ne?</em></q>'), govde);
  assert.ok(!govde.includes('[['));
  assert.ok(!govde.includes('{{'));
});

test('başlık kimliği Türkçe harfleri sadeleştirir', () => {
  const { govde, icindekiler } = mdHtml('## Adım 2 · Bilgiler', '/d');
  assert.deepEqual(icindekiler[0], {
    duzey: 2,
    metin: 'Adım 2 · Bilgiler',
    kimlik: 'adim-2-bilgiler',
  });
  assert.ok(govde.includes('id="adim-2-bilgiler"'), govde);
});

test('görsel yolu file:// olur', () => {
  const { govde } = mdHtml('![a](kullanim-kilavuzu/gorseller/x.png)', '/d');
  assert.ok(govde.includes('src="file:///d/kullanim-kilavuzu/gorseller/x.png"'), govde);
});

test('başlık yorumu çıktıya girmez', () => {
  const md = `<!-- kilavuz: surum=0.3.0 html_sha256=${'a'.repeat(64)} -->\n# Başlık\n\nMetin`;
  const { govde } = mdHtml(md, '/d');
  assert.ok(!govde.includes('kilavuz:'), govde);
  assert.ok(!govde.includes('<!--'), govde);
  assert.ok(govde.includes('Başlık'));
});
