// Derlenmiş WASM paketini (pnpm wasm) gerçekten yükler: sınırdan geçen değerlerin çalışma
// zamanı biçimini denetler. Paket yoksa (wasm henüz derlenmemiş) test başarısız olur.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { initSync, Atayici } from './generated/wasm-pkg/equiset_wasm.js';
import type { IlerlemeView } from './generated/wasm-pkg/equiset_wasm';

const PAKET = new URL('./generated/wasm-pkg/equiset_wasm_bg.wasm', import.meta.url);
const KUCUK = new URL('../../testdata/ornek-kucuk.xlsx', import.meta.url);

const YAPILANDIRMA = JSON.stringify({
  input_name: 'ornek.xlsx',
  sheet: 'Katılımcılar',
  header_row: 1,
  columns: [
    ['Kimlik', 'id'],
    ['Yaş', 'numeric'],
    ['Cinsiyet', 'categorical'],
    ['Öğrenim düzeyi', 'unused'],
    ['İl', 'unused'],
    ['Şube', 'unused'],
  ].map(([header, role], index) => ({ index, header, role, merges: [] })),
  n_t: 10,
  n_c: 10,
  group_labels: ['Deney', 'Kontrol'],
  p_a: '0.05',
  missing: 'mean_indicator',
  seed: '1',
  created_at_unix_ms: 1_700_000_000_000,
});

test('step(0) enIyiM null, sonra sonlu sayı (WASM sınırı)', () => {
  initSync({ module: readFileSync(PAKET) });
  const a = new Atayici(new Uint8Array(readFileSync(KUCUK)), YAPILANDIRMA);
  try {
    const p0: IlerlemeView = a.step(0);
    assert.equal(p0.enIyiM, null);
    assert.equal(p0.cekim, 0);
    const p1: IlerlemeView = a.step(5);
    assert.equal(typeof p1.enIyiM, 'number');
    assert.ok(Number.isFinite(p1.enIyiM));
  } finally {
    a.free();
  }
});
