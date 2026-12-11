import { test } from 'node:test';
import assert from 'node:assert/strict';
import { indirmeAdi } from './indir.ts';

test('indirmeAdi Türkçe ve boşluklu adı olduğu gibi korur', () => {
  assert.equal(
    indirmeAdi('Öğrenci listesi ş.xlsx'),
    'equiset-sonuc-Öğrenci listesi ş.xlsx',
  );
});

test('indirmeAdi uzantıyı atar ve .xlsx ekler', () => {
  assert.equal(indirmeAdi('ornek-kucuk.xlsx'), 'equiset-sonuc-ornek-kucuk.xlsx');
});

test('indirmeAdi uzantısız adı korur', () => {
  assert.equal(indirmeAdi('liste'), 'equiset-sonuc-liste.xlsx');
});
