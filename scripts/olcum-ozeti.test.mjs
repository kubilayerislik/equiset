import assert from 'node:assert/strict';
import test from 'node:test';
import { butceDurumu, ozetMarkdown } from './olcum-ozeti.mjs';

const MiB = 1024 * 1024;

test('butceDurumu: sınırlar', () => {
  assert.equal(butceDurumu(4 * MiB - 1), 'tamam');
  assert.equal(butceDurumu(4 * MiB), 'tamam');
  assert.equal(butceDurumu(4 * MiB + 1), 'uyari');
  assert.equal(butceDurumu(5 * MiB), 'uyari');
  assert.equal(butceDurumu(5 * MiB + 1), 'hata');
});

test('ozetMarkdown: boyut, hazır süreleri ve test sayıları', () => {
  const md = ozetMarkdown({
    boyut: { dosya: 'equiset-v0.1.0.html', bayt: 2 * MiB, mib: 2, uyari_mib: 4, sinir_mib: 5 },
    hazir: { chromium: { hazir_ms: 120 }, firefox: { hazir_ms: 250 }, webkit: { hazir_ms: 180 } },
    e2e: { chromium: 60, firefox: 60, webkit: 60 },
  });
  assert.match(md, /\| equiset-v0\.1\.0\.html \| 2\.00 MiB \| 4 MiB \| 5 MiB \|/);
  assert.match(md, /\| chromium \| 120 ms \| 60 \|/);
  assert.match(md, /\| firefox \| 250 ms \| 60 \|/);
  assert.match(md, /\| webkit \| 180 ms \| 60 \|/);
});

test('ozetMarkdown: eksik dosyalar "—" olur', () => {
  const md = ozetMarkdown({});
  assert.match(md, /\| — \| — \| 4 MiB \| 5 MiB \|/);
  assert.match(md, /\| chromium \| — \| — \|/);
  assert.match(md, /\| webkit \| — \| — \|/);
});
