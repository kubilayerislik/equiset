// Yerleşim karşılaştırması (yerlesim.ts): tarayıcısız, elle kurulan ölçümlerle.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { duraganOlc, kullanilmayanIzinler, pencereDenetle, yerlesimKarsilastir, type Oge } from './yerlesim.ts';

/** 100 px genişliğinde, satır başına 20 px yüksekliğinde öğe; sol üst köşesi (x, y). */
const oge = (ad: string, x: number, y: number, ek: Partial<Oge> = {}): Oge => ({
  tur: 'metin', satirlar: [ad], paragraf: false, x1: x, y1: y, x2: x + 100, y2: y + 20,
  tam: { x1: x, y1: y, x2: x + 100, y2: y + 20 * (ek.satirlar?.length ?? 1) }, ...ek,
});
const paragraf = (satirlar: string[], x: number, y: number): Oge => oge('', x, y, { satirlar, paragraf: true });
const dugme = (ad: string, x: number, y: number): Oge => oge(ad, x, y, { tur: 'dugme' });

/** Bölge genişte 500, darda 350 px. */
const GENIS_BOLGE = { x1: 0, x2: 500 };
const DAR_BOLGE = { x1: 0, x2: 350 };
const karsilastir = (g: Oge[], d: Oge[], izin: boolean, ad = 'kart') =>
  yerlesimKarsilastir(ad, { bolge: GENIS_BOLGE, ogeler: g }, { bolge: DAR_BOLGE, ogeler: d }, izin);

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
  assert.deepEqual(karsilastir(genis(), ayniKirilan(), false), { paragrafFarki: 0 });
});

test('yerlesim_izinsiz_kirilma: izin yoksa paragraf içi farklı satır kırılması durdurur (görsel, metin, iki kırılma)', () => {
  assert.throws(() => karsilastir(genis(), dar(), false), (h: Error) =>
    /^kart: /.test(h.message) &&
    h.message.includes('Bu küçük fark çoğu çalışma | için sorun değildir.') &&
    h.message.includes('Bu küçük fark | çoğu çalışma için | sorun değildir.'));
});

test('yerlesim_izinli_kirilma: izinle geçer ve sayılır', () => {
  assert.deepEqual(karsilastir(genis(), dar(), true), { paragrafFarki: 1 });
});

test('yerlesim_izin_yalniz_paragraf: izinle de alta inen düğme, bölünen etiket, eksik öğe ve sıra farkı durdurur', () => {
  const degis = (is: (d: Oge[]) => void): (() => unknown) => {
    const d = dar();
    is(d);
    return () => karsilastir(genis(), d, true);
  };
  assert.throws(degis((d) => { d[4] = dugme('Yeni dosya', 0, 150); }), /"Yeni dosya" öğesinin 1280 px'te yan yana, solunda, dar pencerede üstünde/);
  assert.throws(degis((d) => { d[1] = oge('Küçük fark', 0, 22); }), /Küçük fark/);
  assert.throws(degis((d) => { d[1] = oge('', 250, 0, { satirlar: ['Küçük', 'fark'] }); }), /Küçük \| fark/);
  // Genişte tek satır olan <p> etikettir: izin onun bölünmesini kapsamaz.
  const tekSatir = genis();
  tekSatir[2] = paragraf(['Bu küçük fark çoğu çalışma için sorun değildir.'], 0, 30);
  assert.throws(() => karsilastir(tekSatir, dar(), true), /satır kırılması/);
  assert.throws(degis((d) => { d.pop(); }), /öğe/);
  assert.throws(degis((d) => { [d[3], d[4]] = [d[4] as Oge, d[3] as Oge]; }), /öğe/);
  // İki sütunun yer değiştirmesi (aynı satırda soldaki sağa geçer).
  assert.throws(degis((d) => { d[3] = dugme('Ayarlara dön', 250, 120); d[4] = dugme('Yeni dosya', 0, 120); }), /Ayarlara dön/);
  // Satırında tek başına duran düğme sağdan sola geçer.
  assert.throws(() => karsilastir([...genis(), dugme('Kaydet', 400, 200)], [...dar(), dugme('Kaydet', 0, 220)], true),
    /sütunu değişti: dugme "Kaydet"/);
});

test('yerlesim_paragraf_yanindaki_dugme: sonraki satırın yanındaki düğme paragrafın altına inerse izinle de izinsiz de durur', () => {
  const iki = paragraf(['Bu küçük fark çoğu çalışma', 'için sorun değildir.'], 0, 30);
  const uc = paragraf(['Bu küçük fark', 'çoğu çalışma için', 'sorun değildir.'], 0, 30);
  const yaninda = [iki, dugme('Ayarla', 250, 50)];
  const fark = /"Ayarla" öğesinin 1280 px'te yan yana, solunda, dar pencerede üstünde \(bütün satırlarıyla\)/;
  assert.throws(() => karsilastir(yaninda, [uc, dugme('Ayarla', 200, 95)], true), fark);
  assert.throws(() => karsilastir(yaninda, [iki, dugme('Ayarla', 200, 75)], false), fark);
  // Ters yön: alttaki düğme paragrafın yanına çıkar.
  assert.throws(() => karsilastir([iki, dugme('Ayarla', 250, 75)], [iki, dugme('Ayarla', 200, 50)], false), /bütün satırlarıyla/);
  // Paragraf uzar, düğme yanında kalır: fark yok.
  assert.deepEqual(karsilastir(yaninda, [uc, dugme('Ayarla', 200, 50)], true), { paragrafFarki: 1 });
  assert.deepEqual(karsilastir(yaninda, [uc, dugme('Ayarla', 200, 70)], true), { paragrafFarki: 1 });
});

test('yerlesim_komsu_izni: yalnız izinli görselde, kırılan paragrafın komşusu yanından üstüne/altına geçebilir', () => {
  const iki = paragraf(['Bu küçük fark çoğu çalışma', 'için sorun değildir.'], 0, 30);
  const uc = paragraf(['Bu küçük fark', 'çoğu çalışma için', 'sorun değildir.'], 0, 30);
  const genisK = [iki, dugme('Ayarla', 250, 30)];
  // Paragraf uzar; dikeyde ortalı düğme aşağı kayar: ilk satırla yan yana değil, altında.
  const darK = [uc, dugme('Ayarla', 200, 60)];
  const karsilastirK = (g: Oge[], d: Oge[], izin: boolean, komsu: boolean, ad: string) =>
    yerlesimKarsilastir(ad, { bolge: GENIS_BOLGE, ogeler: g }, { bolge: DAR_BOLGE, ogeler: d }, izin, komsu);
  assert.deepEqual(karsilastirK(genisK, darK, true, true, 'bilgiler-liste'), { paragrafFarki: 1 });
  // Öteki görsellerde (kırılma izni olsa da komşu izni yok) aynı fark durdurur.
  assert.throws(() => karsilastirK(genisK, darK, true, false, 'sonuc-karti'),
    /sonuc-karti: .*"Ayarla" öğesinin 1280 px'te yan yana, solunda, dar pencerede (üstünde|altında)/s);
  // Komşu izni, paragrafla ilgisi olmayan iki öğenin göreli konum değişikliğini kapsamaz.
  const d = dar();
  d[4] = dugme('Yeni dosya', 0, 150);
  assert.throws(() => karsilastirK(genis(), d, true, true, 'bilgiler-liste'), /"Yeni dosya" öğesinin 1280 px'te yan yana, solunda, dar pencerede üstünde/);
  // Komşu izni tek başına verilemez.
  assert.throws(() => karsilastirK(genisK, darK, false, true, 'x'), /komşu izni yalnız kırılma izniyle/);
});

test('yerlesim_sutun_bolgeye_gore: satırında yalnız öğenin bölge genişliğinin %15 kadar kayması durdurur', () => {
  // Merkez: genişte 150/500 = 0,30; darda 0,45 ve 0,15.
  const yalniz = [dugme('Kaydet', 100, 0)];
  for (const oran of [0.45, 0.15]) {
    const kayan = dugme('Kaydet', oran * 350 - 50, 0);
    assert.throws(() => karsilastir(yalniz, [kayan], false), /sütunu değişti: dugme "Kaydet"/, `merkez ${oran}`);
    // Merkezleri eşit iki öğe birlikte kayar: birbirlerine göre yerleri değişmez.
    assert.throws(() => karsilastir([...yalniz, dugme('Sil', 100, 40)], [kayan, dugme('Sil', oran * 350 - 50, 40)], false),
      /sütunu değişti: dugme "Kaydet"[^]*sütunu değişti: dugme "Sil"/, `merkez ${oran}`);
  }
  // Sola yaslı, genişliği değişmeyen öğe: daralan bölgede merkezin oranı biraz değişir, sütunu değişmez.
  assert.deepEqual(karsilastir([dugme('Kaydet', 0, 0)], [dugme('Kaydet', 0, 0)], false), { paragrafFarki: 0 });
});

test('yerlesim_olculemeyen: genişliği sıfır olan bölge ya da sayı olmayan ölçüm geçmez', () => {
  const o = [dugme('Kaydet', 0, 0)];
  const sifir = { bolge: { x1: 10, x2: 10 }, ogeler: o };
  const iyi = { bolge: GENIS_BOLGE, ogeler: o };
  assert.throws(() => yerlesimKarsilastir('kart', sifir, iyi, false), /kart: .*ölçülemedi/);
  assert.throws(() => yerlesimKarsilastir('kart', iyi, sifir, false), /kart: .*ölçülemedi/);
  assert.throws(() => karsilastir(o, [oge('Kaydet', NaN, 0, { tur: 'dugme' })], false), /kart: .*ölçülemedi/);
});

test('yerlesim_tireden_bolunme: tireden ya da sözcük içinden bölünen metin aynı öğedir, farkı satır kırılmasıdır', () => {
  const tek = paragraf(['Ön-test puanı', 've yaş'], 0, 0);
  const bolunen = paragraf(['Ön-', 'test puanı ve yaş'], 0, 0);
  assert.throws(() => karsilastir([tek], [bolunen], false), /satır kırılması: 1280 px "Ön-test puanı \| ve yaş", dar "Ön- \| test puanı ve yaş"/);
  assert.deepEqual(karsilastir([tek], [bolunen], true), { paragrafFarki: 1 });
  // Metnin kendisi farklıysa yine başka öğedir.
  assert.throws(() => karsilastir([tek], [paragraf(['Son-', 'test puanı ve yaş'], 0, 0)], true), /1\. öğe farklı/);
});

test('yerlesim_pencere: pencere beklenen genişlikte değilse ölçüm başlamaz', () => {
  pencereDenetle('kart', 1280, 1280);
  assert.throws(() => pencereDenetle('kart', 900, 1280), /kart: pencere 900 px, 1280 px bekleniyordu/);
});

test('yerlesim_duragan_olcum: art arda iki ölçüm aynı olana kadar bekler; durulmazsa hata verir', async () => {
  const olcumler = [1, 2, 3, 3, 4];
  let bekleme = 0;
  const bekle = async (): Promise<void> => { bekleme++; };
  assert.deepEqual(await duraganOlc('kart', async () => ({ y: olcumler.shift() }), bekle), { y: 3 });
  assert.equal(bekleme, 3);
  let n = 0;
  await assert.rejects(duraganOlc('kart', async () => n++, bekle, 5), /kart: yerleşim 5 ölçümde durulmadı/);
  assert.equal(n, 5);
});

test('yerlesim_kullanilmayan_izin: fark yoksa ya da görsel karşılaştırılmadıysa izin hata olur', () => {
  assert.throws(() => karsilastir(genis(), ayniKirilan(), true), /kart: .*izni kullanılmadı/);
  assert.deepEqual(kullanilmayanIzinler(['kart', 'eski'], ['kart', 'liste']), ['eski']);
  assert.throws(() => karsilastir([], [], false, 'bos'), /bos: .*öğe ölçülmedi/);
});
