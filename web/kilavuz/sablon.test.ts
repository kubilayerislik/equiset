// Typst şablonu (web/kilavuz/sablon/kilavuz.typ) ve Typst kurulumu denetimleri.
// Typst kurulu değilse bu testler atlanmaz; kurulum komutunu yazan bir iletiyle düşer.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { DEPO_KOKU } from './html.ts';
import { SABLON, TYPST_SURUMU, typstDerle, typstSurumu } from './typst-derle.ts';

const sablon = (): string => readFileSync(SABLON, 'utf8');

test('sablonda_duz_upper_yok: upper( yalnızca buyuk tanımında geçer', () => {
  const satirlar = sablon()
    .split('\n')
    .map((s, i) => ({ s, no: i + 1 }))
    .filter(({ s }) => s.replace(/\/\/.*$/, '').includes('upper('));
  assert.equal(satirlar.length, 1, `upper( geçen satırlar: ${JSON.stringify(satirlar)}`);
  assert.match(satirlar[0]?.s ?? '', /^#let buyuk\(s\) = upper\(/);
});

test('sablonda_paket_yok: #import "@ (Typst Universe paketi) yok', () => {
  assert.equal(sablon().includes('#import "@'), false);
});

test('typst_surumu: typst --version "typst 0.15.1" ile başlar', () => {
  const surum = typstSurumu();
  assert.ok(
    surum.startsWith(`typst ${TYPST_SURUMU}`),
    `typst ${TYPST_SURUMU} gerekli, bulunan: ${surum}`,
  );
});

test('buyuk_turkce: buyuk ve ilk-buyuk Türkçe büyük harf verir', () => {
  const ust = path.join(DEPO_KOKU, 'web', 'dist-kilavuz');
  mkdirSync(ust, { recursive: true });
  const dizin = mkdtempSync(path.join(ust, 'sablon-test-'));
  try {
    const giris = path.join(dizin, 'buyuk.typ');
    writeFileSync(
      giris,
      [
        '#import "/web/kilavuz/sablon/kilavuz.typ": buyuk, ilk-buyuk',
        '#assert(buyuk("önemli") == "ÖNEMLİ")',
        '#assert(buyuk("dikkat ılık") == "DİKKAT ILIK")',
        '#assert(ilk-buyuk("iki grubu") == "İki grubu")',
        '',
      ].join('\n'),
    );
    typstDerle(giris, path.join(dizin, 'buyuk.pdf'));
  } finally {
    rmSync(dizin, { recursive: true, force: true });
  }
});
