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
const EKSIK = new URL('../../testdata/eksik-veri.xlsx', import.meta.url);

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
      for (const x of [o.xlsx_tr, o.xlsx_en]) assert.ok(x instanceof Uint8Array && x.length > 0);
      // Aynı atamanın iki dildeki dosyası (Görev 11): içerik farklı.
      assert.notDeepEqual(o.xlsx_tr, o.xlsx_en);
      const apa = JSON.parse(o.apa_tr) as Record<string, { satirlar: unknown[] }>;
      assert.equal(typeof o.apa_en, 'string');
      assert.deepEqual(Object.keys(apa).sort(), ['en', 'tr_nokta', 'tr_virgul']);
      for (const t of Object.values(apa)) assert.ok(t.satirlar.length > 0);
    }
    // Altı ayrı tampon (worker hepsini aktarır) ve α'lar arasında farklı içerik.
    assert.equal(new Set(s.sonuclar.flatMap((o) => [o.xlsx_tr.buffer, o.xlsx_en.buffer])).size, 6);
    assert.notDeepEqual(s.sonuclar[0].xlsx_tr, s.sonuclar[1].xlsx_tr);
    const rapor = JSON.parse(s.rapor) as { satirlar: unknown[] };
    // Ekran değerleri iki dilin biçiminde (Görev 15a).
    const grafikTr = JSON.parse(s.grafik_tr) as { fark: string }[];
    const grafikEn = JSON.parse(s.grafik_en) as { fark: string }[];
    assert.equal(grafikTr.length, rapor.satirlar.length);
    assert.equal(grafikEn.length, rapor.satirlar.length);
    assert.deepEqual(
      grafikEn.map((g) => g.fark),
      grafikTr.map((g) => g.fark.replace(',', '.')),
    );
  } finally {
    a.free();
  }
});

test('finish: eksik_sayilari düz nesne dizisi; yalnızca "gruplara alma"da dolar, dosya sırasıyla (WASM sınırı, Görev 32)', () => {
  initSync({ module: readFileSync(PAKET) });
  // eksik-veri.xlsx: Yaş 4, Gelir 5, Cinsiyet 3 boş; en az birinde boş olan 11 satır.
  const bayt = new Uint8Array(readFileSync(EKSIK));
  const sema = JSON.parse(analyzeSheet(bayt, 'Sheet1', 1)) as { headers: string[] };
  const turler = ['kullanilamaz', 'sayi', 'sayi', 'secenek', 'kullanilamaz', 'kullanilamaz', 'kullanilamaz'];
  const yapilandirma = (missing: string) =>
    JSON.stringify({
      ...JSON.parse(YAPILANDIRMA),
      input_name: 'eksik-veri.xlsx',
      sheet: 'Sheet1',
      columns: sema.headers.map((header, index) => ({
        index,
        header,
        tur: turler[index],
        dengelensin: turler[index] !== 'kullanilamaz',
        esit_dagit: false,
        merges: [],
      })),
      n_t: 8,
      n_c: 8,
      missing,
    });
  const sonuc = (missing: string) => {
    const a = new Atayici(bayt, yapilandirma(missing));
    try {
      assert.equal(a.step(1_000_000).kabul, true);
      return a.finish();
    } finally {
      a.free();
    }
  };
  const s = sonuc('exclude_rows');
  assert.ok(Array.isArray(s.eksik_sayilari));
  assert.deepEqual(s.eksik_sayilari, [
    { bilgi: sema.headers[1], sayi: 4 },
    { bilgi: sema.headers[2], sayi: 5 },
    { bilgi: sema.headers[3], sayi: 3 },
  ]);
  assert.deepEqual(
    (JSON.parse(s.uyarilar) as { kod: string; sayi?: number }[]).find((u) => u.kod === 'EKSIK_NEDENIYLE_DISARIDA')?.sayi,
    11,
  );
  assert.deepEqual(sonuc('mean_indicator').eksik_sayilari, []);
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
  // Atılan hata yapıdır: kod, alanlar (boş alan `null`) ve iki dilde ayrıntı (spec §6).
  const ayniEtiket = JSON.stringify({ ...JSON.parse(sablon), grup_etiketleri: ['A', 'A'] });
  let atilan: unknown;
  try {
    sablonYaz(ayniEtiket);
  } catch (h) {
    atilan = h;
  }
  assert.deepEqual(atilan, {
    kod: 'SABLON_OKUNAMADI',
    alanlar: {
      satir: null,
      sutun: null,
      ornekler: [],
      n_t: null,
      n_c: null,
      n: null,
      sayfa: null,
      denenen: [],
      sayfalar: [],
      ayrinti_anahtari: 'etiketler_ayni',
      gosterge: null,
      sinir: null,
      a: null,
      p05_yeter: null,
      diger_sutunlar: [],
      nokta: [],
      virgul: [],
    },
    ayrinti_tr: 'Grup etiketleri aynı olamaz',
    ayrinti_en: 'Group labels cannot be the same',
  });
  const s = new SayfaAnalizi(new Uint8Array(readFileSync(KUCUK)), 'Katılımcılar', 1);
  try {
    const e = JSON.parse(s.sablonEslestir(sablon));
    assert.equal(e.sutunlar.length, 6);
    assert.deepEqual(e.dosyada_olmayan, []);
  } finally {
    s.free();
  }
});
