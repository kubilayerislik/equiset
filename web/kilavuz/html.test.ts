import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { kilavuzHtml, KILAVUZ_SURUMU, SHA_YER_TUTUCU, YAYIMLANAN_SHA256 } from './html.ts';

const sha = (b: Buffer | string) => createHash('sha256').update(b).digest('hex');
const X_SHA = sha('x');

function geciciDosya(icerik: string) {
  const dizin = mkdtempSync(path.join(tmpdir(), 'kilavuz-html-'));
  const yol = path.join(dizin, 'equiset.html');
  writeFileSync(yol, icerik);
  return { yol, temizle: () => rmSync(dizin, { recursive: true, force: true }) };
}

test('sabitler', () => {
  // YER TUTUCU (Görev 16): yerel aday derlemenin SHA'sı; Görev 19'da CI yapıtındaki equiset-v0.4.0.html'inki yazılır
  // ve SHA_YER_TUTUCU false olur (html.ts).
  assert.equal(YAYIMLANAN_SHA256, '26aae7d32e767f886ee1e116fda5307c1570f618c30e8cbdaf9c884dfeb72f8b');
  assert.equal(SHA_YER_TUTUCU, true);
  assert.equal(KILAVUZ_SURUMU, '0.4.0');
});

test('doğru SHA kabul edilir', () => {
  const g = geciciDosya('x');
  try {
    const s = kilavuzHtml(g.yol, X_SHA);
    assert.equal(s.sha256, X_SHA);
    assert.ok(s.url.startsWith('file://'), s.url);
    assert.equal(fileURLToPath(s.url), g.yol);
  } finally {
    g.temizle();
  }
});

test('yanlış SHA iki özeti de içeren hatayla durur', () => {
  const g = geciciDosya('x');
  try {
    assert.throws(
      () => kilavuzHtml(g.yol),
      (e: Error) => e.message.includes(YAYIMLANAN_SHA256) && e.message.includes(X_SHA),
    );
  } finally {
    g.temizle();
  }
});

test('dosya yoksa yol iletide', () => {
  const g = geciciDosya('x');
  g.temizle();
  assert.throws(
    () => kilavuzHtml(g.yol, X_SHA),
    (e: Error) => e.message.includes(g.yol),
  );
});

test('yol bir dizinse yol iletide, EISDIR değil', () => {
  const dizin = mkdtempSync(path.join(tmpdir(), 'kilavuz-html-dizin-'));
  try {
    assert.throws(
      () => kilavuzHtml(dizin, X_SHA),
      (e: Error) => e.message.includes(dizin) && e.message.includes('dizin') && !e.message.includes('EISDIR'),
    );
  } finally {
    rmSync(dizin, { recursive: true, force: true });
  }
});

test('göreli yol depo köküne göre çözülür', () => {
  const goreli = 'testdata/equiset-ornek.xlsx';
  const kok = fileURLToPath(new URL('../../', import.meta.url));
  const mutlak = path.join(kok, goreli);
  const beklenen = sha(readFileSync(mutlak));
  const s = kilavuzHtml(goreli, beklenen);
  assert.equal(s.sha256, beklenen);
  assert.equal(fileURLToPath(s.url), mutlak);
});
