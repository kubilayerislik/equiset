// Typst şablonu (web/kilavuz/sablon/kilavuz.typ) ve Typst kurulumu denetimleri.
// Typst kurulu değilse bu testler atlanmaz; kurulum komutunu yazan bir iletiyle düşer.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { DEPO_KOKU } from './html.ts';
import {
  SABLON,
  TYPST_SURUMU,
  surumUygun,
  typstDerle,
  typstSorgula,
  typstSurumu,
} from './typst-derle.ts';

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
  assert.ok(surumUygun(surum), `typst ${TYPST_SURUMU} gerekli, bulunan: ${surum}`);
});

test('surum_eslesmesi_kati: 0.15.1 kabul, 0.15.10 ve 0.15.1-rc reddedilir', () => {
  assert.equal(surumUygun('typst 0.15.1 (unknown commit)'), true);
  assert.equal(surumUygun('typst 0.15.1'), true);
  assert.equal(surumUygun('typst 0.15.10 (abc)'), false);
  assert.equal(surumUygun('typst 0.15.1-rc1'), false);
  assert.equal(surumUygun('typst 0.15.2'), false);
});

/**
 * Heceleme kuralı öğe türüne göre: gövde paragrafı ve madde metninde açık; başlık, kısım tanıtımı,
 * şekil alt yazısı, kutu başlığı, içindekiler, üst bilgi, kapak ve künyede kapalı.
 * Yöntem: belgede işaret sözcükleri (KP… kapalı beklenen, AC… açık beklenen) şablon işlevlerine verilir.
 * Bir show kuralı her işaretin yerine, o noktadaki `text.hyphenate` değerini kaydeden bir metadata koyar.
 * `typst eval 'query(<prob>)…' --in` bu değerleri okur. İşaret, işlevin metni dizdiği yerde bulunduğu için içindekiler, kısım
 * içindekileri ve üst bilgideki kopyaları da ölçülür.
 */
test('heceleme_ogeye_gore: başlık, alt yazı, tanıtım, içindekiler, kutu başlığı hecelenmez; gövde hecelenir', () => {
  const ust = path.join(DEPO_KOKU, 'web', 'dist-kilavuz');
  mkdirSync(ust, { recursive: true });
  const dizin = mkdtempSync(path.join(ust, 'sablon-test-'));
  try {
    const giris = path.join(dizin, 'heceleme.typ');
    writeFileSync(
      giris,
      [
        '#import "/web/kilavuz/sablon/kilavuz.typ": *',
        '#show regex("(KP|AC)[A-Z]+|NOT"): it => context [#metadata((ad: it.text, deger: repr(text.hyphenate))) <prob>]',
        '#show: kilavuz',
        '#kapak("KPKAPAK", "KPKAPAK")',
        '#kunye("KPKUNYE", "KPKUNYE", "https://example.org", "https://example.org/y")',
        '#icindekiler()',
        '#giris("KPGIRIS")[ACGIRIS gövde]',
        '#bolum(none, "KPHIZLI")',
        '#kisim("I", "KPKISIM", "KPTANITIM")',
        '#bolum(1, "KPBOLUM", ust: "KPUST")',
        'ACPARAGRAF gövde.',
        '',
        '- ACMADDE madde',
        '',
        '#isaretli-madde(1)[ACISARETLI madde]',
        '#madde[ACDUZMADDE madde]',
        '#tablo((auto, 1fr), ([KPTABLO], [KPTABLOB]), [ACHUCRE], [ACHUCREB])',
        '#sekil("/docs/kullanim-kilavuzu/gorseller/varyant-tur-once.png", "1.1", "KPSEKIL")',
        '#kutu("not", baslik: "KPKUTU")[ACKUTU gövde]',
        '#altbolum("1.1", "KPALT")',
        '#sss-grup("KPSSS")',
        '#soru("KPSORU")[ACCEVAP]',
        '#sozluk((("KPTERIM", "ACTANIM"),))',
        '#pagebreak()',
        'ACSAYFA ikinci sayfa.',
        '',
      ].join('\n'),
    );
    const problar = typstSorgula(giris, '<prob>') as { ad: string; deger: string }[];
    const sayim = new Map<string, string[]>();
    for (const value of problar) {
      sayim.set(value.ad, [...(sayim.get(value.ad) ?? []), value.deger]);
    }
    const kapali = ['KPKAPAK', 'KPKUNYE', 'KPKISIM', 'KPTANITIM', 'KPBOLUM', 'KPUST', 'KPSEKIL', 'KPKUTU',
      'NOT', 'KPALT', 'KPSSS', 'KPSORU', 'KPTERIM', 'KPGIRIS', 'KPHIZLI', 'KPTABLO', 'KPTABLOB'];
    const acik = ['ACPARAGRAF', 'ACMADDE', 'ACISARETLI', 'ACKUTU', 'ACCEVAP', 'ACTANIM', 'ACSAYFA',
      'ACGIRIS', 'ACDUZMADDE', 'ACHUCRE', 'ACHUCREB'];
    for (const ad of kapali) {
      const degerler = sayim.get(ad) ?? [];
      assert.ok(degerler.length > 0, `${ad} ölçülmedi`);
      assert.deepEqual([...new Set(degerler)], ['false'], `${ad} hecelenmemeli: ${degerler.join(',')}`);
    }
    for (const ad of acik) {
      assert.deepEqual(sayim.get(ad), ['true'], `${ad} hecelenmeli`);
    }
    // Bölüm ve alt bölüm adları içindekilerde, kısım içindekilerinde ve üst bilgide de geçer.
    assert.ok((sayim.get('KPBOLUM') ?? []).length >= 3, `KPBOLUM: ${String(sayim.get('KPBOLUM'))}`);
    assert.ok((sayim.get('KPALT') ?? []).length >= 4, `KPALT: ${String(sayim.get('KPALT'))}`);
  } finally {
    rmSync(dizin, { recursive: true, force: true });
  }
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
