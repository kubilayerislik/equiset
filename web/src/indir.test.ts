import { test } from 'node:test';
import assert from 'node:assert/strict';
import { indirmeAdi } from './indir.ts';

test('indirmeAdi Türkçe ve boşluklu adı olduğu gibi korur', () => {
  assert.equal(
    indirmeAdi('Öğrenci listesi ş.xlsx'),
    'equiset-onizleme-Öğrenci listesi ş.xlsx',
  );
});

test('indirmeAdi uzantıyı atar ve .xlsx ekler', () => {
  assert.equal(indirmeAdi('ornek-kucuk.xlsx'), 'equiset-onizleme-ornek-kucuk.xlsx');
});
