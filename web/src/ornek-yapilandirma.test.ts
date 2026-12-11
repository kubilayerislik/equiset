import { test } from 'node:test';
import assert from 'node:assert/strict';
import { ornekYapilandirma } from './ornek-yapilandirma.ts';
import type { AllocationConfig } from './tipler/cekirdek/AllocationConfig';
import type { SheetSchema } from './tipler/cekirdek/SheetSchema';
import type { ColumnSchema } from './tipler/cekirdek/ColumnSchema';

function sutun(index: number, header: string, suggested: ColumnSchema['suggested']): ColumnSchema {
  return {
    index,
    header,
    suggested,
    missing: 0,
    distinct: 25,
    levels: [],
    rare_merge: null,
    ondalik: 'Gereksiz',
  };
}

function analiz(n: number, sutunlar: ColumnSchema[]): string {
  const s: SheetSchema = {
    headers: sutunlar.map((c) => c.header),
    n_rows: n,
    columns: sutunlar,
    warnings: [],
  };
  return JSON.stringify(s);
}

const GIRDI = { ad: 'ornek.xlsx', sayfa: 'Veri', baslikSatiri: 1 };

test('ornekYapilandirma: tohum metin, n_t = n_c = ⌊N/2⌋, etiketler, zaman', () => {
  const j = analiz(25, [sutun(0, 'Kimlik', 'id'), sutun(1, 'Yaş', 'numeric')]);
  const c = JSON.parse(ornekYapilandirma(j, GIRDI, 1_700_000_000_123)) as AllocationConfig;
  assert.equal(c.seed, '1');
  assert.equal(typeof c.seed, 'string');
  assert.equal(c.n_t, 12);
  assert.equal(c.n_c, 12);
  assert.deepEqual(c.group_labels, ['Deney', 'Kontrol']);
  assert.equal(c.created_at_unix_ms, 1_700_000_000_123);
  assert.equal(c.p_a, '0.01');
  assert.equal(c.missing, 'mean_indicator');
  assert.equal(c.input_name, 'ornek.xlsx');
  assert.equal(c.sheet, 'Veri');
  assert.equal(c.header_row, 1);
});

test('ornekYapilandirma: önerilen roller, birleştirme yok, yalnız çekirdeğin alanları', () => {
  const j = analiz(10, [
    sutun(0, 'Kimlik', 'id'),
    sutun(1, 'Yaş', 'numeric'),
    sutun(2, 'İl', 'categorical'),
    sutun(3, 'Not', 'unused'),
  ]);
  const c = JSON.parse(ornekYapilandirma(j, GIRDI, 0)) as AllocationConfig;
  assert.deepEqual(
    c.columns.map((s) => [s.index, s.header, s.role, s.merges.length, s.ondalik_ayirici]),
    [
      [0, 'Kimlik', 'id', 0, 'otomatik'],
      [1, 'Yaş', 'numeric', 0, 'otomatik'],
      [2, 'İl', 'categorical', 0, 'otomatik'],
      [3, 'Not', 'unused', 0, 'otomatik'],
    ],
  );
  assert.deepEqual(Object.keys(c).sort(), [
    'columns', 'created_at_unix_ms', 'group_labels', 'header_row', 'input_name', 'missing',
    'n_c', 'n_t', 'p_a', 'seed', 'sheet',
  ]);
  assert.deepEqual(Object.keys(c.columns[0]).sort(), [
    'header', 'index', 'merges', 'ondalik_ayirici', 'role',
  ]);
  assert.equal(c.n_t, 5);
});

test('ornekYapilandirma: belirsiz ondalık sütunu "nokta" olur; kesin ve çelişkili otomatik kalır', () => {
  const belirsiz = { ...sutun(1, 'A', 'numeric'), ondalik: { Belirsiz: { ornekler: ['1,5'] } } };
  const kesin = { ...sutun(2, 'B', 'numeric'), ondalik: { Kesin: 'Virgul' } } as ColumnSchema;
  const j = analiz(4, [sutun(0, 'Kimlik', 'id'), belirsiz as ColumnSchema, kesin]);
  const c = JSON.parse(ornekYapilandirma(j, GIRDI, 0)) as AllocationConfig;
  assert.deepEqual(c.columns.map((s) => s.ondalik_ayirici), ['otomatik', 'nokta', 'otomatik']);
});

test('ornekYapilandirma: p_a ve tohum seçenekle değişir; tek sayıda N aşağı yuvarlanır', () => {
  const j = analiz(7, [sutun(0, 'Kimlik', 'id')]);
  const c = JSON.parse(
    ornekYapilandirma(j, GIRDI, 5, { p_a: '0.001', seed: '18446744073709551615' }),
  ) as AllocationConfig;
  assert.equal(c.p_a, '0.001');
  assert.equal(c.seed, '18446744073709551615');
  assert.equal(c.n_t, 3);
});
