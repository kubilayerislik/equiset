import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  isaretleriCikar,
  eksikIsaretler,
  bosluklariBirlestir,
  kilavuzBasligiOku,
} from './denetim.ts';

test('isaretleriCikar iki türü sırayla döner', () => {
  assert.deepEqual(isaretleriCikar('[[Devam]] ve {{Bu 12 bin 500 mü?}}'), [
    { tur: 'etiket', metin: 'Devam' },
    { tur: 'alinti', metin: 'Bu 12 bin 500 mü?' },
  ]);
});

test('kod içindeki işaretler sayılmaz', () => {
  assert.deepEqual(isaretleriCikar('`[[x]]` ve\n```\n{{y}}\n```\n[[z]]'), [
    { tur: 'etiket', metin: 'z' },
  ]);
});

test('boş işaret hata verir', () => {
  assert.throws(() => isaretleriCikar('[[]]'));
  assert.throws(() => isaretleriCikar('{{  }}'));
});

test('bosluklariBirlestir boşlukları tekler ve kırpar', () => {
  assert.equal(bosluklariBirlestir('  a \n\t b  '), 'a b');
});

test('normalize ile satır sonu farkı eşleşir', () => {
  assert.deepEqual(
    eksikIsaretler(
      [{ tur: 'etiket', metin: "Excel'i  indir" }],
      [{ ad: 'sonuc', metin: "… Excel'i\nindir …" }],
    ),
    [],
  );
});

test('bulunmayan işaret döner', () => {
  const yok = { tur: 'alinti' as const, metin: 'Yok böyle bir şey' };
  assert.deepEqual(
    eksikIsaretler(
      [{ tur: 'etiket', metin: 'Devam' }, yok],
      [{ ad: 'a', metin: 'Devam et' }],
    ),
    [yok],
  );
});

test('kısaltılmış alıntı: baştaki ve sondaki … atlanan metindir; ortadaki … ve kalan metin aranır', () => {
  const ekran = [{ ad: 'a', metin: '“Okul” sütununda 23 farklı seçenek var. Bu kadar çok…' }];
  const alinti = (metin: string) => ({ tur: 'alinti' as const, metin });
  assert.deepEqual(eksikIsaretler([alinti('… farklı seçenek var'), alinti('“Okul” sütununda …')], ekran), []);
  const yok = [alinti('… farklı seçenek yok'), alinti('Okul … var')];
  assert.deepEqual(eksikIsaretler(yok, ekran), yok);
});

test('başlık okunur', () => {
  assert.deepEqual(
    kilavuzBasligiOku('<!-- kilavuz: surum=0.3.0 html_sha256=' + 'a'.repeat(64) + ' -->\n# X'),
    { surum: '0.3.0', htmlSha256: 'a'.repeat(64) },
  );
});

test('başlık ilk satırda değilse hata', () => {
  assert.throws(() =>
    kilavuzBasligiOku('# X\n<!-- kilavuz: surum=0.3.0 html_sha256=' + 'a'.repeat(64) + ' -->'),
  );
});

test('kısa SHA hata', () => {
  assert.throws(() =>
    kilavuzBasligiOku('<!-- kilavuz: surum=0.3.0 html_sha256=' + 'a'.repeat(63) + ' -->\n'),
  );
  assert.throws(() =>
    kilavuzBasligiOku('<!-- kilavuz: surum=0.3.0 html_sha256=' + 'A'.repeat(64) + ' -->\n'),
  );
});
