import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { ilkSayfayiOku } from './xlsx-oku.ts';
import {
  ORNEK_YOLU,
  ondalikVaryanti,
  turVaryanti,
  digerVaryanti,
  sabitVaryanti,
  kimlikVaryanti,
  ekVaryanti,
  turBastaVaryanti,
} from './varyantlar.ts';

const VARYANTLAR = [
  ['equiset-ornek-tur-basta.xlsx', turBastaVaryanti],
  ['equiset-ornek-ek.xlsx', ekVaryanti],
  ['equiset-ornek-ondalik.xlsx', ondalikVaryanti],
  ['equiset-ornek-tur.xlsx', turVaryanti],
  ['equiset-ornek-diger.xlsx', digerVaryanti],
  ['equiset-ornek-sabit.xlsx', sabitVaryanti],
  ['equiset-ornek-kimlik.xlsx', kimlikVaryanti],
] as const;

const ornek = ilkSayfayiOku(readFileSync(ORNEK_YOLU));
const veri = ornek.length - 1;

test('varyantlar belirlenimci', () => {
  for (const [ad, f] of VARYANTLAR) {
    const a = f();
    const b = f();
    assert.equal(a.name, ad);
    assert.match(a.mimeType, /spreadsheetml\.sheet$/);
    assert.deepEqual(a.buffer, b.buffer);
  }
});

test('varyantlar yalnız tanımlı değişikliği yapar', () => {
  const ilkBes = (t: ReturnType<typeof ilkSayfayiOku>) => t.map((s) => s.slice(0, 5));

  const ond = ilkSayfayiOku(ondalikVaryanti().buffer);
  assert.deepEqual(ilkBes(ond), ornek);
  assert.equal(ond[0]![5], 'Gelir');
  for (let i = 0; i < veri; i++) {
    assert.equal(ond[i + 1]![5], `${12 + (i % 9)}.${String((i * 125) % 1000).padStart(3, '0')}`);
    assert.equal(ond[i + 1]!.length, 6);
  }

  const tur = ilkSayfayiOku(turVaryanti().buffer);
  assert.deepEqual(ilkBes(tur), ornek);
  assert.equal(tur[0]![5], 'Ön test');
  for (let i = 0; i < veri; i++) assert.strictEqual(tur[i + 1]![5], i % 9);
  // 9 farklı değer: çekirdeğin "Sayı" eşiğinin (farklı değer > min(10, n/2)) altında → "9 seçenek".
  assert.equal(new Set(tur.slice(1).map((s) => s[5])).size, 9);

  const diger = ilkSayfayiOku(digerVaryanti().buffer);
  assert.equal(diger.length, ornek.length);
  const farklar: string[] = [];
  ornek.forEach((s, r) =>
    s.forEach((h, c) => {
      if (diger[r]![c] !== h) farklar.push(`${r},${c}`);
    }),
  );
  assert.deepEqual(farklar, ['2,4', '3,4']);
  assert.equal(diger[2]![4], 'Kars');
  assert.equal(diger[3]![4], 'Artvin');

  const sabit = ilkSayfayiOku(sabitVaryanti().buffer);
  assert.deepEqual(ilkBes(sabit), ornek);
  assert.equal(sabit[0]![5], 'Şube');
  for (let i = 1; i <= veri; i++) assert.equal(sabit[i]![5], 'Merkez');

  const kimlik = ilkSayfayiOku(kimlikVaryanti().buffer);
  assert.equal(kimlik[0]![0], 'Öğrenci No');
  assert.deepEqual(kimlik.map((s) => s.slice(1)), ornek);
  for (let i = 0; i < veri; i++) assert.strictEqual(kimlik[i + 1]![0], 1001 + i);
  assert.equal(kimlik[0]![1], 'Kimlik');

  const basta = ilkSayfayiOku(turBastaVaryanti().buffer);
  assert.deepEqual(basta.map((s) => [s[0], ...s.slice(2)]), ornek);
  assert.equal(basta[0]![1], 'Ön test');
  for (let i = 0; i < veri; i++) assert.strictEqual(basta[i + 1]![1], i % 9);

  const ek = ilkSayfayiOku(ekVaryanti().buffer);
  assert.deepEqual(ilkBes(ek), ornek);
  assert.deepEqual(ek[0]!.slice(5), ['Telefon', 'Burs', 'Okul']);
  for (let i = 0; i < veri; i++) {
    assert.strictEqual(ek[i + 1]![5], 5320000000 + 7 * i);
    assert.strictEqual(ek[i + 1]![6] ?? null, i % 2 === 0 ? 'Evet' : null);
    assert.strictEqual(ek[i + 1]![7], `Okul ${(i % 23) + 1}`);
  }
  assert.equal(new Set(ek.slice(1).map((s) => s[7])).size, 23);
});
