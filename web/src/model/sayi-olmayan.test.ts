import { test } from 'node:test';
import assert from 'node:assert/strict';
import { sayiOlmayanUyarisi } from './sayi-olmayan.ts';
import type { ColumnSchema } from '../tipler/cekirdek/ColumnSchema';

const sutun: ColumnSchema = {
  index: 1,
  header: 'gelir',
  tur: 'secenek',
  kimlik_adayi: false,
  kimlik_benzeri: false,
  missing: 0,
  distinct: 5,
  levels: [],
  rare_merge: null,
  ondalik: 'Gereksiz',
  sayi_olmayan_sayisi: 3,
  sayi_olmayan_satirlar: [3, 5, 9],
  sayi_olmayan_ornek: 'bilinmiyor',
  sayi_olmayan_tek_deger: true,
};

test('sayısal ve açık sütunda uyarı kurulur (öneri ne olursa olsun)', () => {
  const r = sayiOlmayanUyarisi(sutun, { tur: 'sayi', acik: true });
  assert.deepEqual(r, {
    uyari: { kod: 'SAYI_OLMAYAN_DEGER', sutun: 'gelir', satirlar: [3, 5, 9] },
    ayrinti: { sayi: 3, ornek: 'bilinmiyor', tekDeger: true },
  });
});

test('kategorik, kapalı, listesi boş ya da sütunsuz: uyarı yok', () => {
  assert.equal(sayiOlmayanUyarisi(sutun, { tur: 'secenek', acik: true }), null);
  assert.equal(sayiOlmayanUyarisi(sutun, { tur: 'sayi', acik: false }), null);
  assert.equal(sayiOlmayanUyarisi({ ...sutun, sayi_olmayan_sayisi: 0, sayi_olmayan_satirlar: [] }, { tur: 'sayi', acik: true }), null);
  assert.equal(sayiOlmayanUyarisi(undefined, { tur: 'sayi', acik: true }), null);
});
