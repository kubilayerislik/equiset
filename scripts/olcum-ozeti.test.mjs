import assert from 'node:assert/strict';
import test from 'node:test';
import { butceDurumu, ozetMarkdown } from './olcum-ozeti.mjs';

const MiB = 1024 * 1024;
const boyut = (bayt) => ({ dosya: 'equiset-v0.1.0.html', bayt, mib: bayt / MiB, uyari_mib: 4, sinir_mib: 5 });
const hazir = (motor, ms, ortanca_ms) => ({ motor, ms, olcum_sayisi: 5, ortanca_ms });

test('butceDurumu: sınırlar', () => {
  assert.equal(butceDurumu(4 * MiB - 1), 'tamam');
  assert.equal(butceDurumu(4 * MiB), 'tamam');
  assert.equal(butceDurumu(4 * MiB + 1), 'uyari');
  assert.equal(butceDurumu(5 * MiB), 'uyari');
  assert.equal(butceDurumu(5 * MiB + 1), 'hata');
});

test('ozetMarkdown: boyut, durum ve Task 2 biçimindeki hazır süreleri', () => {
  const md = ozetMarkdown({
    boyut: boyut(2 * MiB),
    hazir: {
      chromium: hazir('chromium', 130, 120),
      firefox: hazir('firefox', 260, 250),
      webkit: hazir('webkit', 190, 180),
    },
  });
  assert.match(md, /\| equiset-v0\.1\.0\.html \| 2\.00 MiB \| tamam \| 4 MiB \| 5 MiB \|/);
  assert.match(md, /\| chromium \| 120 ms ortanca \(5 ölçüm\) \|/);
  assert.match(md, /\| firefox \| 250 ms ortanca \(5 ölçüm\) \|/);
  assert.match(md, /\| webkit \| 180 ms ortanca \(5 ölçüm\) \|/);
});

test('ozetMarkdown: ortanca_ms yoksa ms kullanılır', () => {
  const md = ozetMarkdown({ hazir: { chromium: { motor: 'chromium', ms: 99 } } });
  assert.match(md, /\| chromium \| 99 ms ortanca \|/);
});

test('ozetMarkdown: bütçe aşımı gösterilir', () => {
  assert.match(ozetMarkdown({ boyut: boyut(4 * MiB + 1) }), /\| uyarı \|/);
  assert.match(ozetMarkdown({ boyut: boyut(5 * MiB + 1) }), /5\.00 MiB \| hata \|/);
});

test('ozetMarkdown: eksik dosyalar "—" olur', () => {
  const md = ozetMarkdown({});
  assert.match(md, /\| — \| — \| — \| 4 MiB \| 5 MiB \|/);
  assert.match(md, /\| chromium \| — \|/);
  assert.match(md, /\| webkit \| — \|/);
});

test('ozetMarkdown: null ve yanlış tipli alanlar "—" olur', () => {
  const md = ozetMarkdown({
    boyut: { dosya: 5, bayt: 'x', mib: null },
    hazir: { chromium: null, firefox: { ms: 'hızlı', ortanca_ms: {} }, webkit: 7 },
  });
  assert.match(md, /\| — \| — \| — \| 4 MiB \| 5 MiB \|/);
  assert.match(md, /\| chromium \| — \|/);
  assert.match(md, /\| firefox \| — \|/);
  assert.match(md, /\| webkit \| — \|/);
  assert.doesNotThrow(() => ozetMarkdown({ boyut: null, hazir: null }));
  assert.doesNotThrow(() => ozetMarkdown(null));
});

const kontrastKaydi = (motor, durumlar) => ({
  motor,
  durumlar: durumlar.map(([ihlal, belirsiz]) => ({ ekran: 'x', tema: 'acik', ihlal, belirsiz, belirsiz_dugumler: [] })),
});

test('ozetMarkdown: kontrast durum sayısı, toplam ihlal ve belirsiz', () => {
  const md = ozetMarkdown({
    kontrast: {
      chromium: kontrastKaydi('chromium', [[0, 2], [0, 1], [0, 0]]),
      webkit: kontrastKaydi('webkit', [[1, 0], [0, 4]]),
    },
  });
  assert.match(md, /### Kontrast/);
  assert.match(md, /\| chromium \| 3 \| 0 \| 3 \|/);
  assert.match(md, /\| firefox \| — \| — \| — \|/);
  assert.match(md, /\| webkit \| 2 \| 1 \| 4 \|/);
});

test('ozetMarkdown: kontrast verisi yoksa her motor için "—"', () => {
  const md = ozetMarkdown({});
  for (const m of ['chromium', 'firefox', 'webkit']) assert.match(md, new RegExp(`\\| ${m} \\| — \\| — \\| — \\|`));
  assert.match(ozetMarkdown({ kontrast: { chromium: { motor: 'chromium' } } }), /\| chromium \| — \| — \| — \|/);
});
