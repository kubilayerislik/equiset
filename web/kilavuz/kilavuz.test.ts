// Gerçek dosyalar üzerinde kılavuz denetimleri: docs/kullanim-kilavuzu.md, metinler.json ve görseller.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import path from 'node:path';
import {
  bosluklariBirlestir,
  eksikIsaretler,
  isaretleriCikar,
  kilavuzBasligiOku,
  type Metinler,
} from './denetim.ts';
import { DEPO_KOKU, YAYIMLANAN_SHA256 } from './html.ts';

const DOCS = path.join(DEPO_KOKU, 'docs');
const KILAVUZ = path.join(DOCS, 'kullanim-kilavuzu.md');
const GORSELLER = path.join(DOCS, 'kullanim-kilavuzu', 'gorseller');
const SHA = YAYIMLANAN_SHA256;
const VARYANT_NOTU = '*Örnek dosyanın bu durumu göstermek için değiştirilmiş bir kopyası.*';

const md = (): string => readFileSync(KILAVUZ, 'utf8');
const metinler = (): Metinler =>
  JSON.parse(readFileSync(path.join(GORSELLER, 'metinler.json'), 'utf8')) as Metinler;

type Gorsel = { alt: string; yol: string; satir: number };

function gorseller(metin: string): Gorsel[] {
  const sonuc: Gorsel[] = [];
  metin.split('\n').forEach((s, satir) => {
    for (const m of s.matchAll(/!\[([^\]]*)\]\(([^)\s]+)(?:\s+"[^"]*")?\)/g)) {
      sonuc.push({ alt: m[1] ?? '', yol: m[2] ?? '', satir });
    }
  });
  return sonuc;
}

test('kılavuzdaki her işaret metinler.json\'da var', () => {
  const eksik = eksikIsaretler(isaretleriCikar(md()), metinler().ekranlar);
  assert.deepEqual(
    eksik,
    [],
    `metinler.json'da bulunmayan işaretler:\n${eksik.map((i) => `  ${i.tur}: ${i.metin}`).join('\n')}`,
  );
});

test('SHA ve sürüm kılavuzla aynı', () => {
  const m = metinler();
  const baslik = kilavuzBasligiOku(md());
  assert.deepEqual(baslik, { surum: m.surum, htmlSha256: m.html_sha256 });
  assert.equal(baslik.htmlSha256, SHA);
});

test('görseller var, alt metinli ve artık görsel yok', () => {
  const liste = gorseller(md());
  assert.ok(liste.length > 0, 'kılavuzda görsel yok');
  for (const g of liste) {
    const tam = path.resolve(DOCS, decodeURI(g.yol));
    assert.ok(existsSync(tam), `görsel diskte yok: ${g.yol}`);
    assert.ok(g.alt.trim().length >= 10, `alt metni kısa ya da boş: ${g.yol}`);
  }
  const kullanilan = new Set(liste.map((g) => path.resolve(DOCS, decodeURI(g.yol))));
  const diskteki = new Set(
    readdirSync(GORSELLER)
      .filter((d) => d.endsWith('.png'))
      .map((d) => path.join(GORSELLER, d)),
  );
  const artik = [...diskteki].filter((d) => !kullanilan.has(d)).map((d) => path.basename(d));
  const disarida = [...kullanilan].filter((d) => !diskteki.has(d)).map((d) => path.relative(DOCS, d));
  assert.deepEqual(artik, [], `kılavuzda kullanılmayan görseller: ${artik.join(', ')}`);
  assert.deepEqual(disarida, [], `görsel klasörü dışındaki görseller: ${disarida.join(', ')}`);
});

test('varyant görsellerinin altında birebir not var', () => {
  const metin = md();
  const satirlar = metin.split('\n');
  const notlu = gorseller(metin).filter((g) => {
    const ad = path.basename(g.yol);
    return ad.startsWith('varyant-') || ad === 'sablon-bandi.png';
  });
  assert.equal(notlu.length, 7, 'altı varyant görseli ve sablon-bandi bekleniyordu');
  for (const g of notlu) {
    const sonraki = satirlar.slice(g.satir + 1).find((s) => s.trim() !== '');
    assert.equal(sonraki?.trim(), VARYANT_NOTU, `${g.yol} görselinin altında not yok ya da farklı`);
  }
});

test('türü değiştir iki yönüyle anlatılır', () => {
  const satirlar = md().split('\n');
  const bas = satirlar.findIndex((s) => /^#{2,4} .*türü değiştir/.test(s));
  assert.ok(bas >= 0, '"türü değiştir" başlıklı bölüm yok');
  const duzey = (satirlar[bas] ?? '').match(/^#+/)?.[0].length ?? 0;
  const son = satirlar.findIndex((s, i) => {
    if (i <= bas) return false;
    const m = /^(#+) /.exec(s);
    return m !== null && (m[1] ?? '').length <= duzey;
  });
  const bolum = bosluklariBirlestir(satirlar.slice(bas, son < 0 ? undefined : son).join('\n'));
  for (const parca of [
    'Ön test',
    'okul kodu',
    'varyant-tur-once.png',
    'varyant-tur-sonra.png',
    'Kısa bir ön testin 0–8 arası puanları az sayıda farklı değer olduğu için program bu sütunu seçenek sanabilir. Puan bir miktardır; türünü Sayı yapın. Böylece gruplar arasında ortalaması dengelenir.',
    "Tersi de olabilir: okul kodu gibi 10'dan fazla farklı sayı içeren bir sütunu program Sayı sanar. Bu sayılar bir miktar değil, ad olduğu için türünü seçeneğe çevirin.",
  ]) {
    assert.ok(bolum.includes(parca), `"türü değiştir" bölümünde yok: ${parca}`);
  }
  // v0.3.0'ın yöntem kılavuzu tür önerisi kuralını anlatmadığı için kural kılavuzda verilir (proje
  // sahibinin onaylı metni, suggest.rs ile doğrulandı); yöntem kılavuzuna bağlantı yok.
  assert.ok(
    bolum.includes(
      "Program, yalnızca sayı içeren ve 10'dan fazla farklı değeri olan sütunları Sayı, daha az farklı değeri olanları seçenek olarak tahmin eder. Listede 20'den az dolu hücre varsa sınır, dolu hücre sayısının yarısıdır. Başında sıfır olan sayılar (ör. 007) seçenek sayılır.",
    ),
    '"türü değiştir" bölümünde onaylı tür önerisi kuralı yok',
  );
  assert.doesNotMatch(md(), /türü nasıl tahmin ettiği/);
});

test('ekran okuyucu etiketi kılavuzda geçmez', () => {
  const temiz = md().split('Hangi bilgiler dengelensin?').join('');
  assert.doesNotMatch(temiz, /dengelensin/);
});
