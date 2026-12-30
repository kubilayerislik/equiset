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
import { KILAVUZ_DILLERI, dilAyari, type KilavuzDili } from './dil.ts';
import { GORSEL_ISARETLERI, gorselIsaretleri } from './gorsel-isaretleri.ts';
import { DEPO_KOKU, SHA_YER_TUTUCU, YAYIMLANAN_SHA256 } from './html.ts';

const DOCS = path.join(DEPO_KOKU, 'docs');
const SHA = YAYIMLANAN_SHA256;

// İki dil (Görev 16): genel denetimler her dilin kılavuzunda, kendi metin dosyası ve görselleriyle koşar.
const kilavuzYolu = (dil: KilavuzDili): string => path.join(DEPO_KOKU, dilAyari(dil).md);
const gorselDizini = (dil: KilavuzDili): string => path.join(DEPO_KOKU, dilAyari(dil).gorselDizini);
const varyantNotu = (dil: KilavuzDili): string => `*${dilAyari(dil).varyantNotu}*`;
const mdDil = (dil: KilavuzDili): string => readFileSync(kilavuzYolu(dil), 'utf8');
const metinlerDil = (dil: KilavuzDili): Metinler =>
  JSON.parse(readFileSync(path.join(gorselDizini(dil), dilAyari(dil).metinDosyasi), 'utf8')) as Metinler;
const md = (): string => mdDil('tr');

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

for (const dil of KILAVUZ_DILLERI) {
  const dosya = dilAyari(dil).metinDosyasi;

  test(`[${dil}] kılavuzdaki her işaret ${dosya}'da var`, () => {
    const eksik = eksikIsaretler(isaretleriCikar(mdDil(dil)), metinlerDil(dil).ekranlar);
    assert.deepEqual(
      eksik,
      [],
      `${dosya}'da bulunmayan işaretler:\n${eksik.map((i) => `  ${i.tur}: ${i.metin}`).join('\n')}`,
    );
  });

  test(`[${dil}] SHA ve sürüm kılavuzla aynı; yer tutucu SHA başlıkta işaretli`, () => {
    const m = metinlerDil(dil);
    const { yerTutucu, ...baslik } = kilavuzBasligiOku(mdDil(dil));
    assert.deepEqual(baslik, { surum: m.surum, htmlSha256: m.html_sha256 });
    assert.equal(baslik.htmlSha256, SHA);
    // SHA yer tutucuysa (html.ts) kılavuzun ilk satırı bunu ` yer_tutucu` ile söyler; yayımda ikisi birlikte kalkar.
    assert.equal(yerTutucu === true, SHA_YER_TUTUCU, 'kılavuzun ilk satırındaki yer_tutucu işareti html.ts ile tutmuyor');
  });

  test(`[${dil}] görseller var, alt metinli ve artık görsel yok`, () => {
    const liste = gorseller(mdDil(dil));
    const klasor = gorselDizini(dil);
    assert.ok(liste.length > 0, 'kılavuzda görsel yok');
    for (const g of liste) {
      const tam = path.resolve(DOCS, decodeURI(g.yol));
      assert.ok(existsSync(tam), `görsel diskte yok: ${g.yol}`);
      assert.ok(g.alt.trim().length >= 10, `alt metni kısa ya da boş: ${g.yol}`);
    }
    const kullanilan = new Set(liste.map((g) => path.resolve(DOCS, decodeURI(g.yol))));
    const diskteki = new Set(
      readdirSync(klasor)
        .filter((d) => d.endsWith('.png'))
        .map((d) => path.join(klasor, d)),
    );
    const artik = [...diskteki].filter((d) => !kullanilan.has(d)).map((d) => path.basename(d));
    const disarida = [...kullanilan].filter((d) => !diskteki.has(d)).map((d) => path.relative(DOCS, d));
    assert.deepEqual(artik, [], `kılavuzda kullanılmayan görseller: ${artik.join(', ')}`);
    assert.deepEqual(disarida, [], `görsel klasörü dışındaki görseller: ${disarida.join(', ')}`);
  });

  test(`[${dil}] varyant görsellerinin altında birebir not var`, () => {
    const metin = mdDil(dil);
    const satirlar = metin.split('\n');
    const notlu = gorseller(metin).filter((g) => {
      const ad = path.basename(g.yol);
      return ad.startsWith('varyant-') || ad === 'sablon-bandi.png' || ad === 'sablon-satiri.png';
    });
    assert.equal(notlu.length, 8, 'altı varyant görseli, sablon-bandi ve sablon-satiri bekleniyordu');
    for (const g of notlu) {
      // Art arda görsellerde (sablon-bandi + sablon-satiri) not grubun sonundadır: aradaki görsel atlanır.
      const sonraki = satirlar
        .slice(g.satir + 1)
        .find((s) => s.trim() !== '' && !/^!\[[^\]]*\]\([^)]+\)\s*$/.test(s.trim()));
      assert.equal(sonraki?.trim(), varyantNotu(dil), `${g.yol} görselinin altında not yok ya da farklı`);
    }
  });
}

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

/**
 * Görselin açıklaması: görselden hemen önceki paragraf (girişi; ör. 4.2'de varyant-tur-sonra'nın işareti
 * "…① [[türü değiştir]] bağlantısına basınca tür [[Sayı]] olur:" cümlesindedir) ve görselden sonraki metin,
 * sonraki görsele ya da başlığa kadar. Kod içindeki işaretler sayılmaz.
 */
function gorselAciklamalari(metin: string): { ad: string; aciklama: string; grup: number }[] {
  const satirlar = metin.split('\n');
  const gorselMi = (s: string): boolean => /^!\[[^\]]*\]\([^)]+\)\s*$/.test(s.trim());
  const sonuc: { ad: string; aciklama: string; grup: number }[] = [];
  let grup = 0;
  satirlar.forEach((s, i) => {
    if (!gorselMi(s)) return;
    // Arka arkaya gelen görseller (aralarında yalnız boş satır; Görev 31 A, madde 8: sablon-bandi ve
    // sablon-satiri) tek grup: girişi ilkinin, açıklaması sonuncunun; işaretler grupta ortak sırayla artar.
    let o = i - 1;
    while (o >= 0 && (satirlar[o] ?? '').trim() === '') o--;
    const oncekiGorsel = o >= 0 && gorselMi(satirlar[o] as string);
    if (!oncekiGorsel) grup++;
    const yol = /\]\(([^)\s]+)/.exec(s)?.[1] ?? '';
    // Giriş: görselden önceki boş satırla ayrılmış blok (çapa yorumları hariç), paragrafsa.
    let k = i - 1;
    while (k >= 0 && (satirlar[k] ?? '').trim() === '') k--;
    const giris: string[] = [];
    for (; k >= 0 && (satirlar[k] ?? '').trim() !== ''; k--) giris.unshift(satirlar[k] as string);
    const paragraf = giris.filter((g) => !/^<!--.*-->$/.test(g.trim()));
    const girisMetni = paragraf.length > 0 && !/^(#|!\[|>|- |\d+\.|\|)/.test(paragraf[0]?.trim() ?? '') ? paragraf.join('\n') : '';
    const sonra: string[] = [];
    for (let j = i + 1; j < satirlar.length; j++) {
      const t = satirlar[j] as string;
      if (gorselMi(t) || /^#{2,3} /.test(t)) break;
      sonra.push(t);
    }
    const aciklama = `${girisMetni}\n${sonra.join('\n')}`.replace(/`[^`]*`/g, '');
    sonuc.push({ ad: path.basename(decodeURI(yol), '.png'), aciklama, grup });
  });
  return sonuc;
}

/** Açıklamada ilk geçiş sırasıyla işaret numaraları (①–⑳ → 1–20). */
const ilkGecisSirasi = (aciklama: string): number[] =>
  [...new Set([...aciklama.matchAll(/[①-⑳]/g)].map((m) => m[0].charCodeAt(0) - 0x2460 + 1))];

/** Görselin işaret sırası hatası; uygunsa `undefined`. `uretici`: görseldeki işaret numaraları. */
function isaretSirasiHatasi(ad: string, uretici: number[], aciklama: string): string | undefined {
  const sira = ilkGecisSirasi(aciklama);
  const beklenen = [...uretici].sort((a, b) => a - b);
  const kume = beklenen.join(',');
  if (kume !== beklenen.map((_, i) => i + 1).join(',')) return `${ad}: görseldeki işaretler 1'den ardışık değil (${kume})`;
  const eksik = beklenen.filter((n) => !sira.includes(n));
  const fazla = sira.filter((n) => !beklenen.includes(n));
  if (eksik.length > 0 || fazla.length > 0) {
    return `${ad}: metinde eksik işaret [${eksik.join(',')}], görselde olmayan işaret [${fazla.join(',')}]`;
  }
  if (sira.join(',') !== kume) return `${ad}: işaretler metinde ilk geçiş sırasıyla artmıyor (${sira.join(',')})`;
  return undefined;
}

test('isaret_sirasi_kurali: eksik, fazla ve sırasız işaret görselin adıyla hata verir; girişteki işaret sayılır', () => {
  assert.equal(isaretSirasiHatasi('a', [1, 2, 3], 'x ① y ② ③ ① tekrar.'), undefined);
  assert.match(isaretSirasiHatasi('a', [1, 2, 3], '① ③ ②') ?? '', /^a: .*sırasıyla artmıyor \(1,3,2\)/);
  assert.match(isaretSirasiHatasi('b', [1, 2], '①') ?? '', /^b: metinde eksik işaret \[2\]/);
  assert.match(isaretSirasiHatasi('c', [1], '① ②') ?? '', /^c: .*görselde olmayan işaret \[2\]/);
  const md = 'Giriş ① basınca:\n\n![a](g/x.png "X")\n\nSonra.\n\n### 1.1 B\n\n① başka bölüm.\n';
  assert.deepEqual(gorselAciklamalari(md), [{ ad: 'x', aciklama: 'Giriş ① basınca:\n\nSonra.\n', grup: 1 }]);
  // Arka arkaya iki görsel tek grup: girişi ilkinin, açıklaması sonuncunun.
  const ikili = 'Giriş:\n\n![a](g/x.png "X")\n\n![b](g/y.png "Y")\n\n① ve ② ③.\n';
  const g = gorselAciklamalari(ikili);
  assert.deepEqual(g.map((x) => [x.ad, x.grup]), [['x', 1], ['y', 1]]);
  assert.match(gruplar(g)[0]?.aciklama ?? '', /^Giriş:\s+① ve ② ③\.\s*$/);
  assert.equal(isaretSirasiHatasi('x + y', [1, 2, 3], gruplar(g)[0]?.aciklama ?? ''), undefined);
});

/** Görselleri gruplarına toplar: adlar sırayla "a + b", açıklamalar art arda. */
function gruplar(liste: { ad: string; aciklama: string; grup: number }[]): { adlar: string[]; aciklama: string }[] {
  const sonuc = new Map<number, { adlar: string[]; aciklama: string }>();
  for (const { ad, aciklama, grup } of liste) {
    const g = sonuc.get(grup) ?? { adlar: [], aciklama: '' };
    g.adlar.push(ad);
    g.aciklama += aciklama;
    sonuc.set(grup, g);
  }
  return [...sonuc.values()];
}

for (const dil of KILAVUZ_DILLERI) {
  test(`[${dil}] isaret_sirasi: her görselin (art arda görsellerde grubun) işaretleri metinde ilk geçtikleri sırayla artar (①, ②, ③…)`, () => {
    const aciklamalar = gorselAciklamalari(mdDil(dil));
    assert.equal(aciklamalar.length, Object.keys(GORSEL_ISARETLERI).length, 'her görselin işaret listesi olmalı');
    const hatalar = gruplar(aciklamalar)
      .map(({ adlar, aciklama }) =>
        isaretSirasiHatasi(adlar.join(' + '), adlar.flatMap((ad) => gorselIsaretleri(ad, dil).map((i) => i.numara)), aciklama))
      .filter((h): h is string => h !== undefined);
    assert.deepEqual(hatalar, []);
  });
}

test('ekran okuyucu etiketi kılavuzda geçmez', () => {
  const temiz = md().split('Hangi bilgiler dengelensin?').join('');
  assert.doesNotMatch(temiz, /dengelensin/);
});

// İngilizce karşılıklar (Görev 16 gözden geçirmesi, M7).

test('[en] ekran okuyucu etiketi kılavuzda geçmez: anahtarın erişilebilir adı ("Balance Age") yazılmaz', () => {
  // `bilgiler.dengelensinEtiketi`: "Balance {başlık}". "Balance report", "Balance strictness" gibi adlar başka şeydir.
  assert.doesNotMatch(mdDil('en'), /\bBalance (ID|Age|Gender|Education|City|Pretest|Income|Branch)\b/);
});

test('[en] change type iki yönüyle anlatılır', () => {
  const satirlar = mdDil('en').split('\n');
  const bas = satirlar.findIndex((s) => /^#{2,4} .*change type/.test(s));
  assert.ok(bas >= 0, '"change type" başlıklı bölüm yok');
  const duzey = (satirlar[bas] ?? '').match(/^#+/)?.[0].length ?? 0;
  const son = satirlar.findIndex((s, i) => {
    if (i <= bas) return false;
    const m = /^(#+) /.exec(s);
    return m !== null && (m[1] ?? '').length <= duzey;
  });
  const bolum = bosluklariBirlestir(satirlar.slice(bas, son < 0 ? undefined : son).join('\n'));
  for (const parca of [
    'Pretest',
    'school code',
    'varyant-tur-once.png',
    'varyant-tur-sonra.png',
    'The scores of a short pretest from 0 to 8 have only a few different values, so the program may take this column for categories. A score is an amount; make its type Number. This way its mean is balanced between the groups.',
    'It can also go the other way: the program takes a column with more than 10 different numbers, such as a school code, for a Number. These numbers are not an amount but names, so change its type to categories.',
    // Türkçedeki onaylı tür önerisi kuralının karşılığı (suggest.rs).
    'The program guesses Number for columns that contain only numbers and have more than 10 different values, and categories for those with fewer different values. If the list has fewer than 20 filled cells, the limit is half the number of filled cells. Numbers with a leading zero (e.g. 007) count as categories.',
  ]) {
    assert.ok(bolum.includes(parca), `"change type" bölümünde yok: ${parca}`);
  }
});
