import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { test } from 'node:test';
import { onbellekAnahtari, onbellekGecerli, onbellekOku, onbellekYaz } from './onbellek.ts';

function sahteDepo(): string {
  const kok = mkdtempSync(path.join(tmpdir(), 'equiset-onbellek-'));
  mkdirSync(path.join(kok, 'crates', 'testdata-gen', 'src', 'alt'), { recursive: true });
  writeFileSync(path.join(kok, 'crates', 'testdata-gen', 'Cargo.toml'), '[package]\nname = "x"\nversion = "0.1.0"\n');
  writeFileSync(path.join(kok, 'crates', 'testdata-gen', 'src', 'main.rs'), 'fn main() {}\n');
  writeFileSync(path.join(kok, 'crates', 'testdata-gen', 'src', 'alt', 'a.rs'), '// a\n');
  writeFileSync(path.join(kok, 'Cargo.lock'), 'kilit 1\n');
  return kok;
}

test('anahtar belirleyicidir; kaynak, sürüm veya kilit değişince değişir', () => {
  const kok = sahteDepo();
  try {
    const a = onbellekAnahtari(kok);
    assert.equal(onbellekAnahtari(kok), a);
    writeFileSync(path.join(kok, 'crates', 'testdata-gen', 'src', 'alt', 'a.rs'), '// b\n');
    const b = onbellekAnahtari(kok);
    assert.notEqual(b, a);
    writeFileSync(path.join(kok, 'Cargo.lock'), 'kilit 2\n');
    const c = onbellekAnahtari(kok);
    assert.notEqual(c, b);
    writeFileSync(path.join(kok, 'crates', 'testdata-gen', 'Cargo.toml'), '[package]\nversion = "0.2.0"\n');
    assert.notEqual(onbellekAnahtari(kok), c);
  } finally {
    rmSync(kok, { recursive: true, force: true });
  }
});

test('önbellek: anahtar tutunca geçerli, değişince ya da dosya eksikse geçersiz', () => {
  const kok = sahteDepo();
  try {
    const yol = path.join(kok, 'girdi', 'iptal-uzun.xlsx');
    mkdirSync(path.dirname(yol));
    const anahtar = onbellekAnahtari(kok);
    assert.equal(onbellekGecerli(yol, anahtar), false);
    writeFileSync(yol, 'xlsx');
    assert.equal(onbellekGecerli(yol, anahtar), false, 'anahtar dosyası yok');
    onbellekYaz(yol, anahtar, '12345', '678');
    assert.equal(onbellekGecerli(yol, anahtar), true);
    assert.deepEqual(onbellekOku(yol), { tohum: '12345', cekim: '678' });
    assert.equal(onbellekGecerli(yol, `${anahtar}x`), false);
    rmSync(yol);
    assert.equal(onbellekGecerli(yol, anahtar), false, 'xlsx yok');
  } finally {
    rmSync(kok, { recursive: true, force: true });
  }
});
