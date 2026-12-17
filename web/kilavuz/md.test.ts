import assert from 'node:assert/strict';
import { test } from 'node:test';
import { Marked } from 'marked';
import { BASLIK_YORUMU, baglantiHedefi, isaretUzantilari } from './md.ts';

const satirIci = (md: string) => {
  const m = new Marked({ gfm: true, extensions: isaretUzantilari() });
  const [p] = m.lexer(md);
  return (p as unknown as { tokens: { type: string; metin?: string; text?: string }[] }).tokens;
};

test('[[…]] etiket, {{…}} alıntı jetonu olur; köşeli ve süslü parantez metne kalmaz', () => {
  const j = satirIci('[[Devam]] ve {{Bu ne?}}');
  assert.deepEqual(
    j.map((t) => [t.type, t.metin ?? t.text]),
    [['etiket', 'Devam'], ['text', ' ve '], ['alinti', 'Bu ne?']],
  );
});

test('başlık yorumu ayıklanır', () => {
  const md = `<!-- kilavuz: surum=0.3.0 html_sha256=${'a'.repeat(64)} -->\n# Başlık\n`;
  assert.equal(md.replace(BASLIK_YORUMU, ''), '# Başlık\n');
});

const GH = 'https://github.com/kubilayerislik/equiset/blob/v0.3.0/docs/';

test('göreli .md bağlantısı GitHub etiket adresine döner, parça korunur', () => {
  assert.equal(baglantiHedefi('kilavuz.md', '0.3.0'), `${GH}kilavuz.md`);
  assert.equal(baglantiHedefi('kilavuz.md#x-y', '0.3.0'), `${GH}kilavuz.md#x-y`);
});

test('http bağlantısı ve #çapa aynen kalır', () => {
  assert.equal(baglantiHedefi('https://example.org/y', '0.3.0'), 'https://example.org/y');
  assert.equal(baglantiHedefi('#bolum', '0.3.0'), '#bolum');
});
