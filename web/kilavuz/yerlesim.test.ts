// Yerleşim karşılaştırması (yerlesim.ts): tarayıcısız, elle kurulan ölçümlerle.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { kullanilmayanIzinler, yerlesimKarsilastir, type Oge } from './yerlesim.ts';

/** Tek satırlık öğe: sol üst köşesi (x, y), 100 × 20 px. */
const oge = (ad: string, x: number, y: number, ek: Partial<Oge> = {}): Oge => ({
  tur: 'metin', satirlar: [ad], paragraf: false, x1: x, y1: y, x2: x + 100, y2: y + 20, ...ek,
});
const paragraf = (satirlar: string[], x: number, y: number): Oge => oge('', x, y, { satirlar, paragraf: true });
const dugme = (ad: string, x: number, y: number): Oge => oge(ad, x, y, { tur: 'dugme' });

/** Küçük bir kart: ad ve rozet aynı satırda, altında paragraf, en altta düğme. */
const genis = (): Oge[] => [
  oge('Yaş', 0, 0), oge('Küçük fark', 400, 0),
  paragraf(['Bu küçük fark çoğu çalışma', 'için sorun değildir.'], 0, 30),
  dugme('Ayarlara dön', 0, 100), dugme('Yeni dosya', 400, 100),
];
const dar = (): Oge[] => [
  oge('Yaş', 0, 0), oge('Küçük fark', 250, 0),
  paragraf(['Bu küçük fark', 'çoğu çalışma için', 'sorun değildir.'], 0, 30),
  dugme('Ayarlara dön', 0, 120), dugme('Yeni dosya', 250, 120),
];
/** Dar yerleşimde paragraf genişteki gibi bölünür; yalnızca x'ler ve y'ler değişir. */
const ayniKirilan = (): Oge[] => {
  const d = dar();
  d[2] = paragraf(['Bu küçük fark çoğu çalışma', 'için sorun değildir.'], 0, 30);
  return d;
};

test('yerlesim_ayni: satır kırılmaları ve yerler aynıysa fark yok; mutlak konum fark sayılmaz', () => {
  assert.deepEqual(yerlesimKarsilastir('kart', genis(), ayniKirilan(), false), { paragrafFarki: 0 });
});

test('yerlesim_izinsiz_kirilma: izin yoksa paragraf içi farklı satır kırılması durdurur (görsel, metin, iki kırılma)', () => {
  assert.throws(() => yerlesimKarsilastir('kart', genis(), dar(), false), (h: Error) =>
    /^kart: /.test(h.message) &&
    h.message.includes('Bu küçük fark çoğu çalışma | için sorun değildir.') &&
    h.message.includes('Bu küçük fark | çoğu çalışma için | sorun değildir.'));
});

test('yerlesim_izinli_kirilma: izinle geçer ve sayılır', () => {
  assert.deepEqual(yerlesimKarsilastir('kart', genis(), dar(), true), { paragrafFarki: 1 });
});

test('yerlesim_izin_yalniz_paragraf: izinle de alta inen düğme, bölünen etiket, eksik öğe ve sıra farkı durdurur', () => {
  const degis = (is: (d: Oge[]) => void): (() => unknown) => {
    const d = dar();
    is(d);
    return () => yerlesimKarsilastir('kart', genis(), d, true);
  };
  assert.throws(degis((d) => { d[4] = dugme('Yeni dosya', 0, 150); }), /"Yeni dosya" öğesinin 1280 px'te yan yana, solunda, dar pencerede üstünde/);
  assert.throws(degis((d) => { d[1] = oge('Küçük fark', 0, 22); }), /Küçük fark/);
  assert.throws(degis((d) => { d[1] = oge('', 250, 0, { satirlar: ['Küçük', 'fark'] }); }), /Küçük \| fark/);
  // Genişte tek satır olan <p> etikettir: izin onun bölünmesini kapsamaz.
  const tekSatir = genis();
  tekSatir[2] = paragraf(['Bu küçük fark çoğu çalışma için sorun değildir.'], 0, 30);
  assert.throws(() => yerlesimKarsilastir('kart', tekSatir, dar(), true), /satır kırılması/);
  assert.throws(degis((d) => { d.pop(); }), /öğe/);
  assert.throws(degis((d) => { [d[3], d[4]] = [d[4] as Oge, d[3] as Oge]; }), /öğe/);
  // İki sütunun yer değiştirmesi (aynı satırda soldaki sağa geçer).
  assert.throws(degis((d) => { d[3] = dugme('Ayarlara dön', 250, 120); d[4] = dugme('Yeni dosya', 0, 120); }), /Ayarlara dön/);
  // Satırında tek başına duran düğme sağdan sola geçer.
  assert.throws(() => yerlesimKarsilastir('kart', [...genis(), dugme('Kaydet', 400, 200)], [...dar(), dugme('Kaydet', 0, 220)], true),
    /sütunu değişti: dugme "Kaydet"/);
});

test('yerlesim_kullanilmayan_izin: fark yoksa ya da görsel karşılaştırılmadıysa izin hata olur', () => {
  assert.throws(() => yerlesimKarsilastir('kart', genis(), ayniKirilan(), true), /kart: .*izni kullanılmadı/);
  assert.deepEqual(kullanilmayanIzinler(['kart', 'eski'], ['kart', 'liste']), ['eski']);
  assert.throws(() => yerlesimKarsilastir('bos', [], [], false), /bos: .*öğe ölçülmedi/);
});
