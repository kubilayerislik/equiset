// Derlenmiş WASM paketini (pnpm wasm) gerçekten yükler: sınırdan geçen değerlerin çalışma
// zamanı biçimini denetler. Paket yoksa (wasm henüz derlenmemiş) test başarısız olur.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import {
  initSync,
  Atayici,
  SayfaAnalizi,
  analyzeSheet,
  girdiOzeti,
  sablonOku,
  sablonYaz,
  sablonYapilandirmadan,
} from './generated/wasm-pkg/equiset_wasm.js';
import type { IlerlemeView } from './generated/wasm-pkg/equiset_wasm';

const PAKET = new URL('./generated/wasm-pkg/equiset_wasm_bg.wasm', import.meta.url);
const KUCUK = new URL('../../testdata/ornek-kucuk.xlsx', import.meta.url);

const YAPILANDIRMA = JSON.stringify({
  input_name: 'ornek.xlsx',
  sheet: 'Katılımcılar',
  header_row: 1,
  kimlik_sutunu: 0,
  columns: [
    ['Kimlik', 'kullanilamaz', false],
    ['Yaş', 'sayi', true],
    ['Cinsiyet', 'secenek', true],
    ['Öğrenim düzeyi', 'kullanilamaz', false],
    ['İl', 'kullanilamaz', false],
    ['Şube', 'kullanilamaz', false],
  ].map(([header, tur, dengelensin], index) => ({ index, header, tur, dengelensin, esit_dagit: false, merges: [] })),
  n_t: 10,
  n_c: 10,
  group_labels: ['Deney', 'Kontrol'],
  p_a: '0.05',
  alfa: '0.05',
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

test('finish: üç α (0.05, 0.01, 0.001) için xlsx ve üç biçim apa; grafik rapor satırı sayısında (WASM sınırı)', () => {
  initSync({ module: readFileSync(PAKET) });
  const a = new Atayici(new Uint8Array(readFileSync(KUCUK)), YAPILANDIRMA);
  try {
    assert.equal(a.step(1_000_000).kabul, true);
    const s = a.finish();
    assert.deepEqual(s.sonuclar.map((o) => o.alfa), ['0.05', '0.01', '0.001']);
    for (const o of s.sonuclar) {
      assert.ok(o.xlsx instanceof Uint8Array && o.xlsx.length > 0);
      const apa = JSON.parse(o.apa) as Record<string, { satirlar: unknown[] }>;
      assert.deepEqual(Object.keys(apa).sort(), ['en', 'tr_nokta', 'tr_virgul']);
      for (const t of Object.values(apa)) assert.ok(t.satirlar.length > 0);
    }
    // Üç ayrı tampon (worker üçünü de aktarır) ve farklı içerik.
    assert.equal(new Set(s.sonuclar.map((o) => o.xlsx.buffer)).size, 3);
    assert.notDeepEqual(s.sonuclar[0].xlsx, s.sonuclar[1].xlsx);
    const rapor = JSON.parse(s.rapor) as { satirlar: unknown[] };
    const grafik = JSON.parse(s.grafik) as unknown[];
    assert.equal(grafik.length, rapor.satirlar.length);
  } finally {
    a.free();
  }
});

test('SayfaAnalizi: sema analyzeSheet ile aynı, kalanKisi null yok (WASM sınırı)', () => {
  initSync({ module: readFileSync(PAKET) });
  const bayt = new Uint8Array(readFileSync(KUCUK));
  const s = new SayfaAnalizi(bayt, 'Katılımcılar', 1);
  try {
    assert.equal(s.sema(), analyzeSheet(bayt, 'Katılımcılar', 1));
    const c = JSON.parse(YAPILANDIRMA);
    const k = JSON.parse(s.kalanKisi(JSON.stringify({ columns: c.columns, missing: c.missing })));
    assert.deepEqual(k, { kalan: 25, eksik_nedeniyle: 0 });
  } finally {
    s.free();
  }
  assert.match(girdiOzeti(bayt), /^[0-9a-f]{64}$/);
});

test('sablonYapilandirmadan -> sablonYaz -> sablonOku gidiş-dönüşü; sablonEslestir (WASM sınırı)', () => {
  initSync({ module: readFileSync(PAKET) });
  const sablon = sablonYapilandirmadan(YAPILANDIRMA, '0.05');
  const metin = sablonYaz(sablon);
  const okunan = sablonOku(new TextEncoder().encode(metin));
  assert.deepEqual(JSON.parse(okunan), JSON.parse(sablon));
  // Şablona parametre olarak verilen α yazılır; geçersiz α GECERSIZ_YAPILANDIRMA atar.
  assert.equal(JSON.parse(sablonYapilandirmadan(YAPILANDIRMA, '0.001')).alfa, '0.001');
  assert.throws(() => sablonYapilandirmadan(YAPILANDIRMA, '0.02'), { kod: 'GECERSIZ_YAPILANDIRMA' });
  const s = new SayfaAnalizi(new Uint8Array(readFileSync(KUCUK)), 'Katılımcılar', 1);
  try {
    const e = JSON.parse(s.sablonEslestir(sablon));
    assert.equal(e.sutunlar.length, 6);
    assert.deepEqual(e.dosyada_olmayan, []);
  } finally {
    s.free();
  }
});
