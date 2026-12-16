import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { ilkSayfayiOku } from './xlsx-oku.ts';
import { ORNEK_YOLU } from './varyantlar.ts';
import { xlsxUret } from '../e2e/xlsx-uret.ts';

test('örnek dosya okunur', () => {
  const tablo = ilkSayfayiOku(readFileSync(ORNEK_YOLU));
  const json = JSON.parse(
    readFileSync(ORNEK_YOLU.replace('equiset-ornek.xlsx', 'equiset-ornek-satirlar.json'), 'utf8'),
  ) as { basliklar: string[]; satirlar: string[][] };
  assert.deepEqual(tablo[0], json.basliklar);
  json.satirlar.forEach((satir, i) => {
    assert.deepEqual(tablo[i + 1]!.map((h) => String(h)), satir);
  });
  const veriSatiri = tablo.length - 1;
  assert.ok(veriSatiri >= 50 && veriSatiri <= 60, `veri satırı: ${veriSatiri}`);
  assert.ok(tablo.some((s) => s.some((h) => h === null)), 'en az bir boş hücre');
});

test('xlsxUret çıktısı geri okunur; boş hücre ve sayı korunur', () => {
  const girdi = [
    ['A', 'B', 'C'],
    ['x', null, 3],
    [null, 'y & <z>', 4.5],
  ];
  assert.deepEqual(ilkSayfayiOku(xlsxUret(girdi)), girdi);
});
