// Markdown → Typst çevirici (typst.ts) testleri. Derleme testleri Typst 0.15.1 ister (sablon.test.ts gibi).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { DEPO_KOKU, KILAVUZ_SURUMU } from './html.ts';
import { YAPI_IFADESI, boslukDenetle, pdfAkisi, sayfaBosluklari, type SayfaBoslugu, type Yapi } from './sayfa-bosluk.ts';
import { typstDegerlendir, typstDerle } from './typst-derle.ts';
import { BASKI_TARIHI, githubCapasi, kilavuzBasliklari, mdTypst } from './typst.ts';

const DOCS = path.join(DEPO_KOKU, 'docs');
// Sürüm KILAVUZ_SURUMU'dur: CI yalnız bu sürümün etiketini getirir (etiket.ts); eski bir sürümde kalan test CI'da
// yöntem kılavuzunu okuyamaz (docs/surum-yayimlama.md).
// Etiketsiz okumanın uyarısı (yayım adayında her çeviride bir satır) testlerde susturulur; uyarının kendisini
// etiket.test.ts denetler.
const sessiz = (): void => {};
const SECENEK = { docsDizini: DOCS, surum: KILAVUZ_SURUMU, depoKoku: DEPO_KOKU, uyar: sessiz };
const G = 'kullanim-kilavuzu/gorseller/';
const YONTEM = `https://github.com/kubilayerislik/equiset/blob/v${KILAVUZ_SURUMU}/docs/kilavuz.md`;

const cevir = (md: string): string => mdTypst(md, SECENEK);

/** `is`i geçici bir dizindeki `typ` dosyasıyla çalıştırır; dizin sonra silinir. */
function gecici<T>(typ: string, is: (giris: string, dizin: string) => T): T {
  const ust = path.join(DEPO_KOKU, 'web', 'dist-kilavuz');
  mkdirSync(ust, { recursive: true });
  const dizin = mkdtempSync(path.join(ust, 'typst-test-'));
  try {
    const giris = path.join(dizin, 'govde.typ');
    writeFileSync(giris, typ);
    return is(giris, dizin);
  } finally {
    rmSync(dizin, { recursive: true, force: true });
  }
}

/** `typ`i PDF'e derler ve PDF'in baytlarını döndürür. */
const pdfDerle = (typ: string): Buffer =>
  gecici(typ, (giris, dizin) => {
    const pdf = path.join(dizin, 'govde.pdf');
    typstDerle(giris, pdf);
    return readFileSync(pdf);
  });

/** Çıktıyı geçici bir dizinde derler; `ek` show kuralları `#show: kilavuz…`dan önce eklenir. */
function derle<T>(typ: string, ek = '', ifade?: string): T | undefined {
  const tam = typ.replace(/^#show: kilavuz/m, (m) => `${ek}\n${m}`);
  if (ifade) return gecici(tam, (giris) => typstDegerlendir(giris, ifade) as T);
  pdfDerle(tam);
  return undefined;
}

/** Her paragrafın düz metnini <duz> metadata'sı olarak bırakan show kuralı (akıllı tırnak → "). */
const DUZ = [
  '#let duz(c) = if type(c) == str { c } else if type(c) != content { "" } else if c.func() == smartquote { "\\"" } ' +
    'else if c.func() == [ ].func() { " " } else if c.has("text") { c.text } ' +
    'else if c.has("children") { c.children.map(duz).join() } else if c.has("body") { duz(c.body) } ' +
    'else if c.has("child") { duz(c.child) } else { "" }',
  '#show par: it => [#metadata(duz(it.body)) <duz>#it]',
  // Göndermeler bağlamda (context) dizildiği için paragraf gövdesinde görünmez; bağlantılar ayrıca ölçülür.
  // Etiketten önce boşluk yok: "#metadata(…) <baglanti>" araya bir sözcük boşluğu koyar.
  '#show link: it => [#metadata(duz(it.body))<baglanti>#it]',
  // Izgara hücrelerindeki (sözlük) satır içi metin paragraf sayılmaz; bloklar ayrıca ölçülür.
  '#show block: it => [#metadata(duz(it.body)) <blok>#it]',
].join('\n');
const duzMetinler = (typ: string): string[] =>
  derle<string[]>(typ, DUZ, 'query(<duz>).map(m => m.value)') ?? [];
const baglantiMetinleri = (typ: string): string[] =>
  derle<string[]>(typ, DUZ, 'query(<baglanti>).map(m => m.value)') ?? [];

// ---- GitHub çapaları ----

test('githubCapasi: GitHub başlık kimliği kuralı (Türkçe harfler korunur)', () => {
  assert.equal(githubCapasi('3. p_a seçimi'), '3-p_a-seçimi');
  assert.equal(
    githubCapasi('2.7 Standartlaştırılmış ortalama farkı (SMD) ve 0,1 eşiği'),
    '27-standartlaştırılmış-ortalama-farkı-smd-ve-01-eşiği',
  );
  assert.equal(
    githubCapasi('5. "Her çalışma için bir kez çalıştır" kuralı'),
    '5-her-çalışma-için-bir-kez-çalıştır-kuralı',
  );
});

test('kilavuzBasliklari: çapa → numara ve metin; yinelenen başlık -1 eki alır; kod bloğu sayılmaz', () => {
  const b = kilavuzBasliklari(
    '# Kılavuz\n\n## 2. Temel kavramlar\n\n### 2.6 Tabakalama ve `orantılı` paylaştırma\n\n```\n# kod\n```\n\n## Notlar\n\n## Notlar\n',
  );
  assert.deepEqual(b.get('2-temel-kavramlar'), { numara: '2', metin: '2. Temel kavramlar' });
  assert.deepEqual(b.get('26-tabakalama-ve-orantılı-paylaştırma'), {
    numara: '2.6',
    metin: '2.6 Tabakalama ve orantılı paylaştırma',
  });
  assert.deepEqual(b.get('notlar'), { numara: null, metin: 'Notlar' });
  assert.deepEqual(b.get('notlar-1'), { numara: null, metin: 'Notlar' });
  assert.equal(b.has('kod'), false);
});

// ---- Satır içi ----

test('isaret_paragraf_madde_kutu: üç konumda da aynı daire (Review Focus 2)', () => {
  const md = [
    '## 3. Adım 1 · Dosya',
    '',
    '① Paragraf başında, ortada ② da var.',
    '',
    '- ③ [[Devam]]: madde başında.',
    '- Düz madde.',
    '',
    '> [!NOTE]',
    '> Kutuda ④ işaret.',
    '>',
    '> - ⑤ kutudaki madde',
    '',
    '- yalnızca düz',
    '- maddeler',
    '',
  ].join('\n');
  const typ = cevir(md);
  assert.match(typ, /^#isaret\(1\); Paragraf başında, ortada #isaret\(2\); da var\.$/m);
  assert.match(typ, /#isaretli-madde\(3\)\[#etiket\("Devam"\);: madde başında\.\]/);
  assert.match(typ, /#madde\[Düz madde\.\]/, 'işaretli maddeyle aynı listedeki düz madde aynı hizada');
  assert.match(typ, /#kutu\("not"\)\[[\s\S]*Kutuda #isaret\(4\); işaret\.[\s\S]*#isaretli-madde\(5\)\[kutudaki madde\]/);
  assert.match(typ, /#list\(tight: true, \[yalnızca düz\], \[maddeler\]\)/, 'işaretsiz liste düz Typst listesi');
  assert.doesNotMatch(typ, /[①-⑳]/);
  derle(typ);
});

test('etiket_ileti_kacis: [[…]], {{…}} ve Typst özel karakterleri doğru kaçar', () => {
  const md = [
    '## 1. Deneme',
    '',
    "[[Excel'i indir]] ve {{“Bursa” seçeneği Deney grubunda biraz daha fazla (%19 / %11).}} yazar.",
    '',
    'Özel: # * $ @ < > _ [x] \\\\ ~ = + - // `kod #1` https://example.org/a "tırnak" ve sonra 1. değil.',
    '',
    '1\\. satır başında rakam ve nokta.',
    '',
    '[[a "b" \\ c]] {{x}}(parantez)',
    '',
  ].join('\n');
  const typ = cevir(md);
  assert.ok(typ.includes(`#etiket("Excel'i indir");`), typ);
  assert.ok(typ.includes('#ileti("“Bursa” seçeneği Deney grubunda biraz daha fazla (%19 / %11).");'), typ);
  assert.ok(typ.includes('#etiket("a \\"b\\" \\\\ c");'), typ);
  const metinler = duzMetinler(typ);
  assert.ok(
    metinler.includes(
      'Özel: # * $ @ < > _ [x] \\ ~ = + - // kod #1 https://example.org/a "tırnak" ve sonra 1. değil.',
    ),
    JSON.stringify(metinler),
  );
  assert.ok(metinler.includes('1. satır başında rakam ve nokta.'), JSON.stringify(metinler));
});

// ---- Göndermeler ----

const GONDERME_MD = [
  '## 2. Başlamadan önce',
  '',
  'Metin (bkz. 5.1) ve (bkz. 4.4, "Önceki ayarlarla gelen yeni bilgi ve Onayla"). Ayrıca bkz. 2. bölüm ve (bkz. 9. bölüm).',
  '',
  '## 4. Adım 2 · Bilgiler',
  '',
  '### 4.4 Diğer durumlar',
  '',
  '**Önceki ayarlarla gelen yeni bilgi ve Onayla.** x',
  '',
  '## 5. Adım 3 · Gruplar',
  '',
  '### 5.1 Gelişmiş',
  '',
  'y',
  '',
  '## 9. Sık sorulan sorular',
  '',
  'z',
  '',
].join('\n');

test('bkz_bicimleri: alt bölüm, "N. bölüm", tırnaklı ek ve ek bölüm tıklanabilir (Review Focus 3)', () => {
  const typ = cevir(GONDERME_MD);
  // Rakamdan sonraki nokta Typst'te kaçar (metinKacis); dizgide görünen metin aynıdır.
  assert.ok(typ.includes('#bkz(label("bolum-5.1"))[bkz.~5\\.1];'), typ);
  // Tırnaklı başlık o kalın girişli paragrafa gider.
  assert.ok(typ.includes('#bkz(label("konu-1"))[bkz.~4\\.4, "Önceki ayarlarla gelen yeni bilgi ve Onayla"];'), typ);
  assert.ok(typ.includes('#konu("konu-1");#strong[Önceki ayarlarla gelen yeni bilgi ve Onayla.]; x'), typ);
  assert.ok(typ.includes('#bkz(label("bolum-2"))[bkz.~2\\.~bölüm];'), typ);
  assert.ok(typ.includes('#bkz(label("bolum-A"))[bkz.~9\\.~bölüm];'), typ);
  // Şablon hedefi doğrular: derleme hedefleri bulur ve sayfa numarasını ekler.
  const baglantilar = baglantiMetinleri(typ).filter((m) => m.startsWith('bkz.'));
  assert.equal(baglantilar.length, 4, JSON.stringify(baglantilar));
  assert.match(baglantilar[0] ?? '', /^bkz\.\s5\.1, s\.\s\d+$/);
  assert.match(baglantilar[1] ?? '', /^bkz\.\s4\.4, "Önceki ayarlarla gelen yeni bilgi ve Onayla", s\.\s\d+$/);
  assert.match(baglantilar[2] ?? '', /^bkz\.\s2\.\sbölüm, s\.\s\d+$/);
  assert.match(baglantilar[3] ?? '', /^bkz\.\s9\.\sbölüm, s\.\s\d+$/);
});

test('bkz_cumle_sonu_ve_coklu: "bkz. 4.4." çalışır; "bkz. 4.4 ve 5.1" ile "bkz. 4.4, 5.1" her numarayı bağlar', () => {
  const typ = cevir(`${GONDERME_MD}\nCümle sonu bkz. 4.4. Çoklu (bkz. 4.4 ve 5.1) ve (bkz. 5.1, 4.4).\n`);
  assert.ok(
    typ.includes(
      'Cümle sonu #bkz(label("bolum-4.4"))[bkz.~4\\.4];. Çoklu (#bkz(label("bolum-4.4"))[bkz.~4\\.4]; ve #bkz(label("bolum-5.1"))[5\\.1];)',
    ),
    typ,
  );
  assert.ok(typ.includes('(#bkz(label("bolum-5.1"))[bkz.~5\\.1];, #bkz(label("bolum-4.4"))[4\\.4];).'), typ);
  // Son beş bağlantı yeni paragraftakiler (öncekiler içindekiler ve GONDERME_MD'nin göndermeleri).
  const baglantilar = baglantiMetinleri(typ);
  assert.deepEqual(
    baglantilar.slice(-5).map((m) => m.replace(/, s\.\s\d+$/, '').replace(/\s/g, ' ')),
    ['bkz. 4.4', 'bkz. 4.4', '5.1', 'bkz. 5.1', '4.4'],
  );
});

test('bilinmeyen_bkz_hata: hedefi olmayan ya da tanınmayan gönderme çeviriyi durdurur', () => {
  assert.throws(() => cevir(`${GONDERME_MD}\nSonra (bkz. 4.9).\n`), /4\.9/);
  assert.throws(() => cevir(`${GONDERME_MD}\nSonra (bkz. 3. bölüm).\n`), /3\. bölüm/);
  assert.throws(() => cevir(`${GONDERME_MD}\nSonra (bkz. 4).\n`), /tanınmayan gönderme.*bkz\. 4/);
  // Satır sonuyla bölünmüş ya da büyük harfle başlayan gönderme de denetlenir.
  assert.throws(() => cevir(`${GONDERME_MD}\nSonra (bkz.\n4.9).\n`), /4\.9/);
  assert.throws(() => cevir(`${GONDERME_MD}\nBkz. 4.9.\n`), /4\.9/);
  // Çoklu göndermedeki her hedef denetlenir; bağlanamayan çoklu biçim hata verir.
  assert.throws(() => cevir(`${GONDERME_MD}\n(bkz. 4.4 ve 4.9)\n`), /4\.9/);
  assert.throws(() => cevir(`${GONDERME_MD}\n(bkz. 2. bölüm ve 9. bölüm)\n`), /tanınmayan gönderme/);
  // Rakamsız "bkz." yalnızca "bkz. yöntem kılavuzu" biçiminde düz metin kalabilir.
  assert.throws(() => cevir(`${GONDERME_MD}\n(bkz. Gelişmiş bölümü)\n`), /tanınmayan gönderme.*Gelişmiş/);
  assert.throws(() => cevir(`${GONDERME_MD}\n(bkz. yukarıda)\n`), /tanınmayan gönderme/);
  assert.ok(cevir(`${GONDERME_MD}\nAyrıntı için bkz. yöntem kılavuzu, bölüm 2.6.\n`).includes('bkz.~yöntem kılavuzu, bölüm 2\\.6\\.'));
});

// ---- Uyarı kutuları ----

test('uyari_kutulari_dort_tur: NOTE/TIP/IMPORTANT/WARNING → kutu; diğer alıntı düz kalır', () => {
  const md = [
    '## 1. Deneme',
    '',
    '> [!NOTE]',
    '> Not metni.',
    '',
    '> [!TIP]',
    '> İpucu metni.',
    '',
    '> [!IMPORTANT]',
    '> Önemli metni.',
    '',
    '> [!WARNING]',
    '> Dikkat metni.',
    '',
    '> Sıradan bir alıntı.',
    '',
  ].join('\n');
  const typ = cevir(md);
  assert.ok(typ.includes('#kutu("not")[Not metni.\n]'), typ);
  assert.ok(typ.includes('#kutu("ipucu")[İpucu metni.\n]'), typ);
  assert.ok(typ.includes('#kutu("onemli")[Önemli metni.\n]'), typ);
  assert.ok(typ.includes('#kutu("dikkat")[Dikkat metni.\n]'), typ);
  assert.ok(typ.includes('#quote(block: true)[Sıradan bir alıntı.\n]'), typ);
  assert.doesNotMatch(typ, /\[!/);
  derle(typ);
  assert.throws(() => cevir('> [!CAUTION]\n> x\n'), /CAUTION/);
});

test('kutu_kalin_ilk_paragraf_baslik: tamamen kalın ilk paragraf başlık olur; liste ve etiket kutuda kalır', () => {
  const md = [
    '## 5. Adım 3 · Gruplar',
    '',
    '> [!IMPORTANT]',
    '> **Grupları oluşturmadan önce kontrol edin**',
    '>',
    '> - Açık bilgiler doğru mu? [[Tümü açık]]',
    '> - Türler doğru mu?',
    '',
    '> [!NOTE]',
    '> **Kalın** ama tamamı değil.',
    '',
  ].join('\n');
  const typ = cevir(md);
  assert.ok(typ.includes('#kutu("onemli", baslik: [Grupları oluşturmadan önce kontrol edin])['), typ);
  assert.ok(typ.includes('#etiket("Tümü açık");'), typ);
  assert.ok(typ.includes('#kutu("not")[#strong[Kalın]; ama tamamı değil.\n]'), typ);
  derle(typ);
});

test('kontrol_listesi_kutusu: görev maddeli alıntı KONTROL LİSTESİ kutusu olur; her maddede basılı bir kutucuk', () => {
  const md = [
    '## 5. Adım 3 · Gruplar',
    '',
    '> **Grupları oluşturmadan önce kontrol edin**',
    '>',
    '> - [ ] **Açık bilgiler:** Maddea yalnızca gerekenler (bkz. 5.1).',
    '> - [ ] **Türler:** Maddeb [[türü değiştir]] ile düzeltin.',
    '> - [ ] Maddec düz madde.',
    '',
    '### 5.1 Gelişmiş',
    '',
    'Metin.',
    '',
  ].join('\n');
  const typ = cevir(md);
  assert.ok(typ.includes(
    '#kutu("kontrol", baslik: [Grupları oluşturmadan önce kontrol edin])[' +
      '#kontrol-maddesi[#strong[Açık bilgiler:]; Maddea yalnızca gerekenler (#bkz(label("bolum-5.1"))[bkz.~5\\.1];).]\n' +
      '#kontrol-maddesi[#strong[Türler:]; Maddeb #etiket("türü değiştir"); ile düzeltin.]\n' +
      '#kontrol-maddesi[Maddec düz madde.]\n]',
  ), typ);
  assert.doesNotMatch(typ, /\[ \]|#quote/);
  // Görev maddesi yalnızca kontrol listesinde olur; işaretli madde ve listenin dışında kalan blok sessizce geçmez.
  assert.throws(() => cevir('## 1. A\n\n- [ ] Liste dışında.\n'), /görev maddesi/);
  assert.throws(() => cevir('## 1. A\n\n> [!IMPORTANT]\n> - [ ] Uyarı kutusunda.\n'), /görev maddesi/);
  assert.throws(() => cevir('## 1. A\n\n> - [x] İşaretli.\n'), /kontrol listesi.*işaretli/);
  assert.throws(() => cevir('## 1. A\n\n> - [ ] Bir.\n\n> Ek paragraf.\n>\n> - [ ] İki.\n'), /kontrol listesi/);
  // Dizgi: bant etiketi "KONTROL LİSTESİ"; her maddenin ilk satırında bir kutucuk.
  const [etiket, kutucuklar, maddeler] = derle<[number, [number, number][], [number, number][]]>(typ,
    '#show "KONTROL LİSTESİ": it => [#metadata(none)<kl-etiket>#it]\n' +
      '#show regex("Madde[a-c]"): it => [#metadata(none)<kl-madde>#it]',
    '(query(<kl-etiket>).len(), ' +
      '..(<kontrol-kutucugu>, <kl-madde>).map(e => query(e).map(m => (m.location().page(), m.location().position().y.pt()))))',
  ) as [number, [number, number][], [number, number][]];
  assert.equal(etiket, 1, 'kutunun bandında KONTROL LİSTESİ yazmalı');
  assert.equal(kutucuklar.length, 3, `kutucuk sayısı: ${kutucuklar.length}`);
  kutucuklar.forEach(([sayfa, y], i) => {
    const [mSayfa, mY] = maddeler[i] as [number, number];
    assert.equal(sayfa, mSayfa);
    assert.ok(Math.abs(y - mY) < 8, `madde ${i + 1}: kutucuk y ${y}, metin y ${mY}`);
  });
});

// ---- Bölüm başlıkları ----

test('bolum_basligi_dengeli: iki satıra kırılan bölüm başlığı dengeli kırılır, satır "ve" ile bitmez; içindekiler, kısım sayfası ve üst bilgi tek satır', () => {
  const typ = mdTypst(readFileSync(path.join(DOCS, 'kullanim-kilavuzu.md'), 'utf8'), SECENEK);
  type Soz = [string, number, number];
  const [sozler, acilis, acilis8] = derle<[Soz[], number, number]>(typ,
    // Görünmez PDF yer imi başlıkları (place(hide(heading))) yerleşimi etkilemez; ölçüme girmesinler.
    '#show heading: none\n' +
      '#show regex("\\\\b(Sık|sorular|ve|giderme|Aynı|üretmek|ayarları|kullanmak)\\\\b"): it => [#it#metadata(it.text)<bsoz>]',
    '(query(<bsoz>).map(m => (m.value, m.location().page(), m.location().position().y.pt())),' +
      ' ..("A", "8").map(n => query(<baslik>).filter(m => m.value.tur == "bolum" and m.value.no == n).first().location().page()))',
  ) as [Soz[], number, number];
  // Yalnızca başlıktaki sözcükler: aynı sayfada "Sık" ile "giderme" birlikte geçen yerler (başlık kopyaları).
  const yerler = (bas: string, son: string): { sayfa: number; bas: number; son: number }[] => {
    const sonuc: { sayfa: number; bas: number; son: number }[] = [];
    for (const [ad, sayfa, y] of sozler) {
      if (ad !== bas) continue;
      const sonraki = sozler.find(([a, s, y2]) => a === son && s === sayfa && y2 >= y - 1 && y2 - y < 100);
      if (sonraki) sonuc.push({ sayfa, bas: y, son: sonraki[2] });
    }
    return sonuc;
  };
  const sss = yerler('Sık', 'giderme');
  assert.ok(sss.length >= 4, `başlık kopyaları (içindekiler, kısım, açılış, üst bilgi): ${JSON.stringify(sss)}`);
  const iri = sss.filter((k) => k.sayfa === acilis);
  assert.equal(iri.length, 1, `açılışta iki satırlı başlık: ${JSON.stringify(sss)}`);
  const k = iri[0] as { bas: number; son: number };
  const satir = (ad: string): number => (sozler.find(([a, s, y]) => a === ad && s === acilis && y >= k.bas - 1 && y <= k.son + 1) as Soz)[2];
  assert.equal(satir('sorular'), k.bas, 'açılışta "Sık sorulan sorular" ilk satırda');
  assert.equal(satir('ve'), k.son, 'açılışta "ve sorun giderme" ikinci satırda');
  assert.ok(k.son > k.bas, 'açılışta başlık iki satır');
  // İçindekiler, kısım sayfası ve üst bilgi: tek satır.
  const digerleri = sss.filter((x) => x.sayfa !== acilis);
  assert.ok(digerleri.length >= 3, `içindekiler, kısım sayfası, üst bilgi: ${JSON.stringify(digerleri)}`);
  for (const x of digerleri) assert.equal(x.son, x.bas, `s. ${x.sayfa}: başlık tek satır olmalı`);
  // 8. bölüm açılışı: "…üretmek ve / ayarları…" değil, "…üretmek / ve ayarları…" (başlık sayfanın ilk sözcükleri).
  const ilkGecis = (ad: string): number => (sozler.find(([a, s]) => a === ad && s === acilis8) as Soz)[2];
  assert.ok(ilkGecis('ve') > ilkGecis('üretmek'), '8. bölüm: "ve" ikinci satırda olmalı');
  assert.equal(ilkGecis('ve'), ilkGecis('ayarları'));
  assert.equal(ilkGecis('Aynı'), ilkGecis('üretmek'));
});

const BAGLACLAR = ['ve', 'ile', 'veya', 'ya'];

/** Her başlık bir bölüm açılışında dizilir; başlığın satırları (her satır sözcük listesi) döner. */
function baslikSatirlari(basliklar: string[]): string[][][] {
  const typ = [
    '#import "/web/kilavuz/sablon/kilavuz.typ": *',
    '#show heading: none',
    '#show regex("\\\\p{L}+"): it => [#it#metadata(it.text)<bk>]',
    '#show: kilavuz',
    ...basliklar.map((b, i) => `#bolum(${i + 1}, "${b}")\n\nMetin.\n`),
  ].join('\n');
  const sozler = derle<[string, number, number][]>(typ, '',
    'query(<bk>).map(m => (m.value, m.location().page(), m.location().position().y.pt()))') ?? [];
  return basliklar.map((baslik) => {
    // Açılış sayfasındaki ilk geçiş: başlığın sözcükleri sırayla (bölümler sırayla dizilir).
    const bas = sozler.findIndex(([s]) => s === baslik.split(' ')[0]);
    const olculen = sozler.splice(bas, baslik.split(' ').length);
    assert.deepEqual(olculen.map(([s]) => s), baslik.split(' '), `${baslik}: ölçülemedi`);
    const satirlar: string[][] = [];
    olculen.forEach(([s, , y], i) => {
      if (i === 0 || y !== olculen[i - 1]?.[2]) satirlar.push([]);
      satirlar.at(-1)?.push(s);
    });
    return satirlar;
  });
}

test('bolum_basligi_baglac: dengeli bölünebilen başlık tam iki satır; satır "ve", "ile", "veya" ile bitmez', () => {
  // Kural olmasa en dengeli kırılma bağlaçtan sonradır ("ile" ve "veya"da 367 pt'ye karşı 403 ve 434 pt).
  const basliklar = ['ve', 'ile', 'veya'].map((b) => `Ayarların kaydedilmesi ${b} yeniden kullanılması kolaydır`);
  baslikSatirlari(basliklar).forEach((satirlar, i) => {
    assert.deepEqual(satirlar, [['Ayarların', 'kaydedilmesi'], [['ve', 'ile', 'veya'][i] as string, 'yeniden', 'kullanılması', 'kolaydır']],
      `${basliklar[i]}: ${JSON.stringify(satirlar)}`);
  });
});

test('bolum_basligi_baglac_dengesiz: iki satıra dengeli sığmayan başlıkta satır sayısı serbest, hiçbir satır bağlaçla bitmez', () => {
  // İkisi de iki satıra dengeli bölünemez: ilkinde "…ayrılması ya da" metin genişliğini (442 pt) aşar, ikincisi
  // iki satırdan uzundur. Olağan kırılmada bağlaç sonraki sözcüğe bölünmez boşlukla bağlıdır.
  const basliklar = [
    'Katılımcıların gruplara ayrılması ya da sonuçların yeniden üretilmesi',
    'Katılımcı listesinin hazırlanması ve okunması ile grupların oluşturulması veya sonuçların indirilmesi ya da ayarların yeniden kullanılması',
  ];
  baslikSatirlari(basliklar).forEach((satirlar, i) => {
    assert.ok(satirlar.length >= 2, `${basliklar[i]}: başlık kırılmalı`);
    for (const satir of satirlar.slice(0, -1)) {
      assert.ok(!BAGLACLAR.includes(satir.at(-1) as string), `${basliklar[i]}: satır "${satir.at(-1)}" ile bitiyor: ${JSON.stringify(satirlar)}`);
    }
  });
});

// ---- Görseller ----

test('gorsel_basliksiz_hata: başlıksız görsel yolu yazan hatayla durur', () => {
  assert.throws(
    () => cevir(`## 3. Dosya\n\n![Uzun bir alt metin](${G}dosya-ekrani.png)\n`),
    /görsel başlığı \(alt yazı\) yok: kullanim-kilavuzu\/gorseller\/dosya-ekrani\.png/,
  );
});

test('degistirilmis_kopya_satiri_tuketilir: eğik not çıktıda yok, degistirilmis: true var', () => {
  const md = [
    '## 4. Adım 2 · Bilgiler',
    '',
    `![Ön test satırı: tür olarak 9 seçenek](${G}varyant-tur-once.png "Adım 2: Ön test satırı")`,
    '',
    '*Örnek dosyanın bu durumu göstermek için değiştirilmiş bir kopyası.*',
    '',
    'Sonraki paragraf.',
    '',
  ].join('\n');
  const typ = cevir(md);
  assert.ok(typ.includes('degistirilmis: true'), typ);
  assert.doesNotMatch(typ, /değiştirilmiş bir kopyası/);
  assert.ok(typ.includes('Sonraki paragraf.'));
  derle(typ);
});

test('sekil_numaralari_bolum_basina: numara bölüm başına; dar görsel genis: false; alt metin korunur', () => {
  const md = [
    '## 3. Adım 1 · Dosya',
    '',
    `![Dosya ekranı alt metni](${G}dosya-ekrani.png "Adım 1: Dosya ekranı")`,
    '',
    `![Dosya yüklendi alt metni](${G}dosya-yuklendi.png "Adım 1: Dosya yüklendi")`,
    '',
    '## 4. Adım 2 · Bilgiler',
    '',
    `![Orantılı dağıt kutusu alt metni](${G}bilgiler-esit-dagit.png "Adım 2: Orantılı dağıt")`,
    '',
  ].join('\n');
  const typ = cevir(md);
  assert.ok(
    typ.includes(
      `#sekil("/docs/${G}dosya-ekrani.png", "3.1", "Adım 1: Dosya ekranı", genis: true, alt-metni: "Dosya ekranı alt metni")`,
    ),
    typ,
  );
  assert.ok(typ.includes(`#sekil("/docs/${G}dosya-yuklendi.png", "3.2", `), typ);
  assert.ok(
    typ.includes(
      `#sekil("/docs/${G}bilgiler-esit-dagit.png", "4.1", "Adım 2: Orantılı dağıt", genis: false, alt-metni: "Orantılı dağıt kutusu alt metni")`,
    ),
    typ,
  );
  const altlar = derle<(string | null)[]>(typ, '', 'query(image).map(i => i.alt)');
  assert.deepEqual(altlar, ['Dosya ekranı alt metni', 'Dosya yüklendi alt metni', 'Orantılı dağıt kutusu alt metni']);
});

// ---- Kısımlar, başlıklar, SSS ve sözlük ----

test('kisim_esleme: 1–2 → I, 3–6 → II, 7–8 → III, 9–10 → Ek A ve B; başlık biçimleri', () => {
  const md = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]
    .map((n) => {
      const ad =
        n === 4 ? '4. Adım 2 · Bilgiler' : n === 6 ? '6. Adım 4–5 · Oluşturuluyor ve Sonuç' : `${n}. Bölüm ${n}`;
      return `## ${ad}\n\nMetin ${n}.\n`;
    })
    .join('\n');
  const typ = cevir(md);
  const kisimlar = [...typ.matchAll(/^#kisim\(.*$/gm)].map((m) => m[0]);
  assert.deepEqual(kisimlar, [
    '#kisim("I", "Başlarken", "Equiset\'in ne yaptığı ve katılımcı listenizin nasıl hazırlanacağı.")',
    '#kisim("II", "Adım adım", "Dosyayı seçmekten sonucu okumaya kadar programın beş ekranı.")',
    '#kisim("III", "Sonuçlar ve sonrası", "Excel çıktısını okumak, atamayı yeniden üretmek ve ayarları yeniden kullanmak.")',
    '#kisim("Ek", "Ekler", none)',
  ]);
  const sira = [...typ.matchAll(/^#(kisim|bolum)\((\S+?),/gm)].map((m) => `${m[1]}:${m[2]}`);
  assert.deepEqual(sira, [
    'kisim:"I"', 'bolum:1', 'bolum:2', 'kisim:"II"', 'bolum:3', 'bolum:4', 'bolum:5', 'bolum:6',
    'kisim:"III"', 'bolum:7', 'bolum:8', 'kisim:"Ek"', 'bolum:"A"', 'bolum:"B"',
  ]);
  assert.ok(typ.includes('#bolum(4, "Bilgiler", ust: "Adım 2")'), typ);
  assert.ok(typ.includes('#bolum(6, "Oluşturuluyor ve Sonuç", ust: "Adım 4–5")'), typ);
  assert.ok(typ.includes('#bolum(1, "Bölüm 1")'), typ);
  assert.ok(typ.includes('#bolum("A", "Bölüm 9")'), typ);
  derle(typ);
});

test('basliklar: H3 numaralı → altbolum, numarasız → sss-grup; yanlış bölümdeki numara hata', () => {
  const typ = cevir('## 4. Adım 2 · Bilgiler\n\n### 4.2 türü değiştir: Sayı mı, seçenek mi?\n\n### Dosya\n');
  assert.ok(typ.includes('#altbolum("4.2", "türü değiştir: Sayı mı, seçenek mi?")'), typ);
  assert.ok(typ.includes('#sss-grup("Dosya")'), typ);
  assert.throws(() => cevir('## 4. Bilgiler\n\n### 5.1 Yanlış\n'), /5\.1/);
  assert.throws(() => cevir('## 4. Bilgiler\n\n#### Dördüncü düzey\n'), /başlık düzeyi/);
});

test('sss_sorulari: Ek A\'da kalın başlayan paragraf soru olur, sonraki bloklar cevaba girer', () => {
  const md = [
    '## 9. Sık sorulan sorular ve sorun giderme',
    '',
    '### Dosya',
    '',
    '**Dosya okunamadı diyor.** Dosya bozuk olabilir. [[Devam]] düğmesi.',
    '',
    '- ek madde',
    '',
    '**Dosyam internete gidiyor mu?** Hayır.',
    '',
  ].join('\n');
  const typ = cevir(md);
  assert.ok(typ.includes('#soru[Dosya okunamadı diyor.][Dosya bozuk olabilir. #etiket("Devam"); düğmesi.\n\n#list(tight: true, [ek madde])\n]'), typ);
  assert.ok(typ.includes('#soru[Dosyam internete gidiyor mu?][Hayır.\n]'), typ);
  derle(typ);
});

test('sozluk_tek_paragraf: ikinci paragrafı ya da iç listesi olan sözlük maddesi hata verir', () => {
  const bas = '## 10. Kısa sözlük\n\n- **Bilgi:** bir sütun.\n';
  assert.throws(() => cevir(`${bas}- **Sayı:** bir miktar.\n\n  İkinci paragraf.\n`), /sözlük maddesinde tek paragraf/);
  assert.throws(() => cevir(`${bas}- **Sayı:** bir miktar.\n  - iç madde\n`), /sözlük maddesinde tek paragraf/);
});

test('rakam_nokta_liste_olmaz: kalın, eğik, üstü çizili ve bağlantı "N." ile başlasa da numaralı liste çıkmaz', () => {
  const md = '## 1. Deneme\n\n**1. adım** metin ve *2. eğik* sonra ~~3. çizik~~ ve [4. bağlantı](https://example.org) son.\n';
  const typ = cevir(md);
  const enumlar = derle<number>(typ, '#show enum: it => [#metadata(none) <enum>#it]', 'query(<enum>).len()');
  assert.equal(enumlar, 0, typ);
  const metinler = duzMetinler(typ);
  assert.ok(
    metinler.includes('1. adım metin ve 2. eğik sonra 3. çizik ve 4. bağlantı son.'),
    JSON.stringify(metinler),
  );
});

test('sozluk_iki_sutun_terimleri: Ek B listesi sozluk olur; tanımın ilk harfi dizgide büyür', () => {
  const md = [
    '## 10. Kısa sözlük',
    '',
    '- **Bilgi:** Excel dosyanızdaki bir sütun (Yaş, Cinsiyet gibi).',
    '- **Dengelemek:** iki grubu bir bilgide birbirine benzetmek.',
    '- **Sonuç dosyası:** [[Excel\'i indir]] ile indirilen dosya.',
    '',
  ].join('\n');
  const typ = cevir(md);
  assert.ok(typ.includes('#sozluk(('), typ);
  assert.ok(typ.includes('("Bilgi", [#ilk-buyuk("E");xcel dosyanızdaki bir sütun (Yaş, Cinsiyet gibi).]),'), typ);
  assert.ok(typ.includes('("Dengelemek", [#ilk-buyuk("i");ki grubu bir bilgide birbirine benzetmek.]),'), typ);
  assert.ok(typ.includes('("Sonuç dosyası", [#etiket("Excel\'i indir"); ile indirilen dosya.]),'), typ);
  const bloklar = derle<string[]>(typ, DUZ, 'query(<blok>).map(m => m.value)') ?? [];
  assert.ok(bloklar.some((m) => m.includes('İki grubu bir bilgide')), JSON.stringify(bloklar));
  assert.ok(bloklar.some((m) => m.includes('Excel dosyanızdaki bir sütun')), JSON.stringify(bloklar));
});

test('tablo: GFM tablosu tablo() olur, hücrelerde kalın korunur', () => {
  const typ = cevir('## 7. Excel çıktısı\n\n| Sayfa | Ne için? |\n| --- | --- |\n| **Atama** | Sizin dosyanız. |\n');
  assert.ok(typ.includes('#tablo((auto, 1fr), ([Sayfa], [Ne için?]), [#strong[Atama];], [Sizin dosyanız.])'), typ);
  derle(typ);
});

// ---- Yöntem kılavuzu ----

test('yontem_capali_ve_capasiz: çapa KILAVUZ_SURUMU başlığından numara alır; çapasız yalnız "Yöntem kılavuzu"', () => {
  const md = [
    '## 4. Adım 2 · Bilgiler',
    '',
    'Ayrıntı: [docs/kilavuz.md](kilavuz.md#26-tabakalama-ve-orantılı-paylaştırma). Bölüm: [docs/kilavuz.md](kilavuz.md#3-p_a-seçimi). Genel: [docs/kilavuz.md](kilavuz.md).',
    '',
  ].join('\n');
  const typ = cevir(md);
  assert.ok(
    typ.includes(`#yontem("2.6", "${YONTEM}#26-tabakalama-ve-orant%C4%B1l%C4%B1-payla%C5%9Ft%C4%B1rma");`),
    typ,
  );
  assert.ok(typ.includes(`#yontem("3", "${YONTEM}#3-p_a-se%C3%A7imi");`), typ);
  assert.ok(typ.includes(`#yontem(none, "${YONTEM}");`), typ);
  const metinler = duzMetinler(typ);
  assert.ok(
    metinler.some((m) => m.includes('Ayrıntı: Yöntem kılavuzu, §2.6. Bölüm: Yöntem kılavuzu, §3. Genel: Yöntem kılavuzu.')),
    JSON.stringify(metinler),
  );
  assert.throws(() => cevir('## 4. B\n\n[docs/kilavuz.md](kilavuz.md#yok-boyle-bir-baslik)\n'), /yok-boyle-bir-baslik/);
  // Bağlantı metni yerine "Yöntem kılavuzu, §N" yazıldığından başka bir metin kabul edilmez.
  assert.throws(() => cevir('## 4. B\n\n[tabakalama](kilavuz.md#26-tabakalama-ve-orantılı-paylaştırma)\n'), /\[docs\/kilavuz\.md\]/);
  assert.throws(() => cevir('## 4. B\n\n[yöntem kılavuzu](kilavuz.md)\n'), /\[docs\/kilavuz\.md\]/);
});

test('bkz_yontem_baglantisi: "bkz." ardından gelen yöntem kılavuzu bağlantısı "bkz. Yöntem kılavuzu, §N" olur', () => {
  const md = '## 4. B\n\nAyrıntısı için bkz. [docs/kilavuz.md](kilavuz.md#26-tabakalama-ve-orantılı-paylaştırma).\n';
  const typ = cevir(md);
  assert.ok(typ.includes(`bkz.~#yontem("2.6", "${YONTEM}#26-tabakalama-ve-orant%C4%B1l%C4%B1-payla%C5%9Ft%C4%B1rma");`), typ);
  const metinler = duzMetinler(typ);
  assert.ok(metinler.some((m) => m.includes('Ayrıntısı için bkz.\u00a0Yöntem kılavuzu, §2.6.')), JSON.stringify(metinler));
  // Başka bir bağlantı "bkz."ten sonra gönderme sayılmaz.
  assert.throws(() => cevir('## 4. B\n\nbkz. [şuraya](https://example.org).\n'), /tanınmayan gönderme/);
});

// ---- Belge düzeni ----

test('belge_duzeni: içe aktarma, kapak, künye, içindekiler, giriş, hızlı başlangıç, kısım I sırası', () => {
  const md = [
    `<!-- kilavuz: surum=${KILAVUZ_SURUMU} html_sha256=${'a'.repeat(64)} -->`,
    `Bu kılavuz Equiset v${KILAVUZ_SURUMU} (\`equiset-v${KILAVUZ_SURUMU}.html\`) içindir.`,
    '',
    '# Equiset kullanım kılavuzu',
    '',
    'Giriş paragrafı.',
    '',
    '## Hızlı başlangıç',
    '',
    '1. Dosyayı seçin: [[Devam]].',
    '2. Bilgileri seçin.',
    '',
    '## 1. Equiset ne yapar?',
    '',
    'Metin.',
    '',
  ].join('\n');
  const typ = cevir(md);
  const satirlar = typ.split('\n');
  assert.equal(satirlar[0], '#import "/web/kilavuz/sablon/kilavuz.typ": *');
  assert.equal(satirlar[1], '#show: kilavuz.with(tarih: datetime(year: 2026, month: 12, day: 31))');
  const sira = [`#kapak("${KILAVUZ_SURUMU}", "Aralık 2026")`, `#kunye("${KILAVUZ_SURUMU}", "Aralık 2026", "31 Aralık 2026", "https://github.com/kubilayerislik/equiset", "${YONTEM}", "© 2026 `,
    '#icindekiler()', '#giris("Equiset kullanım kılavuzu")[', '#bolum(none, "Hızlı başlangıç")', '#kisim("I", ', '#bolum(1, '];
  let onceki = -1;
  for (const parca of sira) {
    const i = typ.indexOf(parca);
    assert.ok(i > onceki, `sıra bozuk ya da yok: ${parca}\n${typ}`);
    onceki = i;
  }
  assert.ok(typ.includes('#enum(tight: true, start: 1, [Dosyayı seçin: #etiket("Devam");.], [Bilgileri seçin.])'), typ);
  assert.doesNotMatch(typ, /kilavuz: surum/);
  assert.ok(
    typ.includes(`Bu kılavuz Equiset v${KILAVUZ_SURUMU.replace(/\./g, '\\.')} (#kod("equiset-v${KILAVUZ_SURUMU}.html");) içindir.`),
    typ,
  );
  assert.throws(() => cevir('## 1. A\n\n## Numarasız sonra\n'), /numarasız/);
  derle(typ);
});

test('baski_tarihi_tek_sabit: kapaktaki ay, künyedeki baskı tarihi ve PDF tarihi aynı sabitten gelir', () => {
  const md = '## 1. A\n\nx\n';
  assert.deepEqual(BASKI_TARIHI, { yil: 2026, ay: 12, gun: 31 });
  const durumlar = [
    { tarih: undefined, ayYil: 'Aralık 2026', tam: '31 Aralık 2026', pdf: '20261231' },
    { tarih: { yil: 2027, ay: 2, gun: 5 }, ayYil: 'Şubat 2027', tam: '5 Şubat 2027', pdf: '20270205' },
  ];
  for (const { tarih, ayYil, tam, pdf } of durumlar) {
    const typ = mdTypst(md, { ...SECENEK, baskiTarihi: tarih });
    // Dizilen metinler: kapak 1. sayfa, künye 2. sayfa.
    const metinler = derle<[string, number][]>(typ, '#show regex("([0-9]+ )?\\p{L}+ 20[0-9]{2}"): it => [#metadata(it.text)<tarih>#it]',
      'query(<tarih>).map(m => (m.value, m.location().page()))');
    assert.deepEqual(metinler, [[ayYil, 1], [ayYil, 2], [tam, 2]]);
    const bayt = pdfDerle(typ).toString('latin1');
    assert.deepEqual([...bayt.matchAll(/\/(?:ModDate|CreationDate)\(D:(\d{8})/g)].map((m) => m[1]), [pdf, pdf]);
  }
  for (const tarih of [{ yil: 2026, ay: 13, gun: 1 }, { yil: 2026, ay: 2, gun: 30 }]) {
    assert.throws(() => mdTypst(md, { ...SECENEK, baskiTarihi: tarih }), /geçersiz baskı tarihi/);
  }
  // Şablonda tarihin ikinci bir kopyası yok.
  assert.doesNotMatch(readFileSync(path.join(DEPO_KOKU, 'web/kilavuz/sablon/kilavuz.typ'), 'utf8'), /datetime\(|20\d\d/);
});

// ---- Uçtan uca ----

/** Görev 3'ün biçimini taşıyan küçük örnek: başlıklı görseller, kutular, çapalar, hızlı başlangıç, SSS grupları. */
const ORNEK_MD = `<!-- kilavuz: surum=${KILAVUZ_SURUMU} html_sha256=${'a'.repeat(64)} -->
Bu kılavuz Equiset v${KILAVUZ_SURUMU} (\`equiset-v${KILAVUZ_SURUMU}.html\`) içindir.

# Equiset kullanım kılavuzu

Bu kılavuz Equiset'i adım adım anlatır. Görüntülerdeki mavi numaralar (① ② ③ …) metinde aynı numarayla anılır.

## Hızlı başlangıç

1. Dosyanızı seçin ve [[Devam]] düğmesine basın.
2. Bilgileri gözden geçirin.
3. [[Grupları oluştur]] düğmesine basın.

## 1. Equiset ne yapar?

Equiset, bir katılımcı listesini iki gruba rastgele ayırır.

## 2. Başlamadan önce: Excel dosyanız

Programın boş hücreleri nasıl ele aldığını [[Bilgisi eksik kişiler]] ayarı belirler (bkz. 5.1).

> [!TIP]
> Bu normaldir, bir şeyin yanlış gittiği anlamına gelmez.

![Dosya ekranındaki örnek kart: başlıklı örnek tablo](kullanim-kilavuzu/gorseller/dosya-ornek-karti.png "Dosya ekranındaki örnek kart")

① Örnek tablo. ② Üç kural. ③ [[Örnek dosyayı indir]].

## 3. Adım 1 · Dosya

![Dosya ekranı: dosya bırakma alanı ve Devam düğmesi](kullanim-kilavuzu/gorseller/dosya-ekrani.png "Adım 1: Dosya ekranı")

- ① Dosyanızı sürükleyip bırakın.
- ② [[Dosyanız şöyle görünmeli]] kartı.
- Düz bir madde.

## 4. Adım 2 · Bilgiler

- ① [[Kişileri tanıtan sütun: Kimlik · değiştir]]: program kişileri tanıtan sütunu kendisi bulur. Bu sütun dengelenmez; listede ayrı bir satır olarak görünmez.

### 4.2 türü değiştir: Sayı mı, seçenek mi?

![Ön test satırı: tür olarak 9 seçenek görünüyor](kullanim-kilavuzu/gorseller/varyant-tur-once.png "Adım 2: Ön test satırı, tür olarak 9 seçenek")

*Örnek dosyanın bu durumu göstermek için değiştirilmiş bir kopyası.*

> [!WARNING]
> Yaş, puan ya da gelir gibi gerçek bir miktarı seçeneğe çevirmeyin.

Ayrıntı: [docs/kilavuz.md](kilavuz.md#26-tabakalama-ve-orantılı-paylaştırma).

### 4.4 Bu adımda çıkabilecek diğer durumlar

Metin.

## 5. Adım 3 · Gruplar

> [!IMPORTANT]
> Grupları oluşturmadan önce ayarlarınızdan emin olun (bkz. 6.3).

### 5.1 Gelişmiş

① [[Denge hassasiyeti (pₐ)]]: grupların ne kadar benzer olacağını seçer.

> [!IMPORTANT]
> **Grupları oluşturmadan önce kontrol edin**
>
> - Açık bilgiler (bkz. 4.4).
> - Türler (bkz. 4.2).

## 6. Adım 4–5 · Oluşturuluyor ve Sonuç

### 6.3 ▲ Küçük fark ne demek, ne yapmalı?

Sonucu olduğu gibi kullanın.

## 7. Excel çıktısı

| Sayfa | Ne için? |
| --- | --- |
| **Atama** | Sizin dosyanız. |

## 8. Aynı atamayı yeniden üretmek

Yeniden denemek yapılmamalıdır (bkz. 6.3).

## 9. Sık sorulan sorular ve sorun giderme

### Dosya

**Dosya okunamadı diyor.** Dosya bozuk olabilir (bkz. 3. bölüm).

### Kayıt ve gizlilik

**Dosyam internete gidiyor mu?** Hayır.

## 10. Kısa sözlük

- **Bilgi:** Excel dosyanızdaki bir sütun.
- **Dengelemek:** iki grubu bir bilgide birbirine benzetmek.
`;

test('gercek_kilavuz_derlenir: docs/kullanim-kilavuzu.md ve örnek md çevrilip derlenir', () => {
  const gercek = readFileSync(path.join(DOCS, 'kullanim-kilavuzu.md'), 'utf8');
  derle(mdTypst(gercek, SECENEK));
  derle(mdTypst(ORNEK_MD, SECENEK));
});

test('elle_secilen_genislikler: 5.2 (%74) ve 6.1 (%91) içindeki 14 px yazı en az 6 punto basılır', () => {
  const typ = mdTypst(readFileSync(path.join(DOCS, 'kullanim-kilavuzu.md'), 'utf8'), SECENEK);
  for (const [dosya, no, oran] of [['gruplar-gelismis', '5.2', 74], ['sonuc-karti', '6.1', 91]] as const) {
    assert.ok(typ.includes(`${dosya}.png", "${no}", `), `Şekil ${no} ${dosya} değil`);
    assert.equal(new RegExp(`${dosya}\\.png", "[^"]+", "[^"]+", genis: (\\d+)%,`).exec(typ)?.[1], String(oran));
    // PNG'nin gerçek genişliği (IHDR), aygıt ölçeği 2 ile CSS pikseline çevrilir; karttaki iç pay iki yanda 7 pt.
    const cssGenislik = readFileSync(path.join(DOCS, 'kullanim-kilavuzu', 'gorseller', `${dosya}.png`)).readUInt32BE(16) / 2;
    const punto = (14 / cssGenislik) * ((oran / 100) * 156 * (72 / 25.4) - 14);
    assert.ok(punto >= 6, `Şekil ${no}: 14 px yazı ${punto} punto (görsel ${cssGenislik} css px)`);
  }
});

test('kontrol_listesi_yeri: kutu, 5. bölümün girişindeki Önemli kutusunun hemen ardında, 5.1\'den önce, ayrı bir kontrol listesi kutusu', () => {
  const typ = mdTypst(readFileSync(path.join(DOCS, 'kullanim-kilavuzu.md'), 'utf8'), SECENEK);
  const bas = typ.indexOf('#kutu("onemli")[Grupları oluşturmadan önce ayarlarınızdan emin olun');
  assert.ok(bas > 0, 'Önemli kutusu bulunamadı');
  const kutular = typ.slice(bas, typ.indexOf('#altbolum("5.1"'));
  assert.deepEqual(kutular.match(/^#(?:kutu|on-cumle|isaretli-liste).*$/gm)?.map((s) => s.slice(0, 62)), [
    '#kutu("onemli")[Grupları oluşturmadan önce ayarlarınızdan emin',
    '#kutu("kontrol", baslik: [Grupları oluşturmadan önce kontrol e',
  ]);
  // Maddelerin metni değişmez: beş madde, her biri bir kutucukla.
  assert.deepEqual([...kutular.matchAll(/#kontrol-maddesi\[#strong\[([^\]]+)\]/g)].map((m) => m[1]),
    ['Açık bilgiler:', 'Türler:', 'Orantılı dağıtma kutuları:', 'Grup büyüklükleri:', 'Denge hassasiyeti:']);
});

test('bolum_sonu_yalniz_kalmaz: 4. bölümün son paragrafı tek başına değil; 5.1\'de ②\'nin listesi ve ③ bölünmez', () => {
  const typ = mdTypst(readFileSync(path.join(DOCS, 'kullanim-kilavuzu.md'), 'utf8'), SECENEK);
  let isaretli = typ;
  const isaretle = (metin: string, ad: string): void => {
    assert.equal(isaretli.split(metin).length, 2, `kılavuzda tam bir kez geçmeli: ${metin}`);
    isaretli = isaretli.replace(metin, `#metadata(none)<${ad}>;${metin}`);
  };
  isaretle('Bilgileri seçtikten sonra #etiket', 'son4');
  isaretle('Bu kopyada önceki çalışmada olmayan', 'onceki4');
  isaretle('#etiket("Gruplara al"); (varsayılan)', 'liste-bas');
  isaretle('Bu seçenekte ekranın üstündeki', 'liste-son');
  isaretle('#etiket("Başlangıç sayısı");: rastgele seçimin', 'uc-bas');
  isaretle('Sayıyı yalnızca bir atamayı yeniden', 'uc-son');
  isaretle('Bölümün altındaki #etiket', 'kapanis');
  const [son4, onceki4, listeBas, listeSon, ucBas, ucSon, kapanis] = derle<number[]>(isaretli, '',
    '(<son4>, <onceki4>, <liste-bas>, <liste-son>, <uc-bas>, <uc-son>, <kapanis>).map(e => query(e).first().location().page())') ?? [];
  assert.equal(son4, onceki4, '4. bölümün son paragrafı kendi sayfasında yalnız kaldı');
  assert.equal(listeBas, listeSon, '5.1 ②: iki maddelik liste sayfa sonunda bölündü');
  assert.deepEqual([ucBas, ucSon], [kapanis, kapanis], '5.1 ③ sayfa sonunda bölündü');
  // Kayan şekil, ardından gelen açıklamaları (ör. 6.1'in ④–⑥'sı) şeklin önüne geçirebilir.
  assert.deepEqual(derle(typ, '', 'query(<sekil-kayan>).map(m => m.value)'), [], 'kılavuzda kayan şekil var');
});

// ---- Satır yüksekliği ----

test('etiket_satir_yuksekligi: uzun etiket satır sonuna gelse de satır aralığı değişmez (Review Focus 1)', () => {
  const ETIKET = '[[Kişileri tanıtan sütun: Kimlik · değiştir]]';
  const harfler = 'abcdefghijklmnopqrstuvwxyz';
  const paragraflar = [Array.from({ length: 40 }, () => 'ölçX').join(' ')];
  for (let k = 4; k < 30; k++) {
    const h = harfler[k - 4] as string;
    const sozcukler = Array.from({ length: 40 }, () => `ölç${h}`);
    sozcukler.splice(k, 0, ETIKET);
    paragraflar.push(sozcukler.join(' '));
  }
  // Paragraf sonundaki metadata'nın konumu satırın dışında ölçülebiliyor; her paragraf ölçülmeyen
  // bir sözcükle biter.
  const typ = cevir(`## 1. Deneme\n\n${paragraflar.map((p) => `${p} son.`).join('\n\n')}\n`);
  const olcum = derle<[string, number, number][]>(
    typ,
    '#show regex("ölç[a-zX]"): it => [#it#metadata(it.text) <olcu>]',
    'query(<olcu>).map(m => (m.value, m.location().page(), m.location().position().y.pt()))',
  ) ?? [];
  // Paragraf (sözcük) → belge sırasıyla ölçümler; sayfa+y'ye göre satırlar.
  const gruplar = new Map<string, { sayfa: number; y: number }[]>();
  for (const [ad, sayfa, y] of olcum) {
    gruplar.set(ad, [...(gruplar.get(ad) ?? []), { sayfa, y }]);
  }
  const araliklar = (liste: { sayfa: number; y: number }[]): number[] => {
    const satirlar: { sayfa: number; y: number }[] = [];
    for (const n of liste) {
      const son = satirlar.at(-1);
      if (!son || son.sayfa !== n.sayfa || Math.abs(son.y - n.y) > 0.01) satirlar.push(n);
    }
    const sonuc: number[] = [];
    for (let i = 1; i < satirlar.length; i++) {
      const a = satirlar[i - 1] as { sayfa: number; y: number };
      const b = satirlar[i] as { sayfa: number; y: number };
      if (a.sayfa === b.sayfa) sonuc.push(b.y - a.y);
    }
    return sonuc;
  };
  const duz = araliklar(gruplar.get('ölçX') ?? []);
  assert.ok(duz.length >= 2, `düz paragraf en az üç satır olmalı: ${JSON.stringify(duz)}`);
  const temel = duz[0] as number;
  for (const a of duz) assert.ok(Math.abs(a - temel) <= 0.1, `düz paragrafta satır aralığı değişken: ${duz.join(', ')}`);
  let satirSonunda = 0;
  for (let k = 4; k < 30; k++) {
    const h = harfler[k - 4] as string;
    const liste = gruplar.get(`ölç${h}`) ?? [];
    assert.equal(liste.length, 40, `ölç${h}: ölçüm eksik`);
    for (const a of araliklar(liste)) {
      assert.ok(Math.abs(a - temel) <= 0.1, `etiket ${k}. sözcükten sonra: satır aralığı ${a} ≠ ${temel}`);
    }
    // Etiketten önceki ve sonraki sözcük ayrı satırlarda: etiket satır sınırında.
    const once = liste[k - 1];
    const sonra = liste[k];
    if (once && sonra && (once.y !== sonra.y || once.sayfa !== sonra.sayfa)) satirSonunda++;
  }
  assert.ok(satirSonunda > 0, 'hiçbir varyantta etiket satır sonuna denk gelmedi; test bir şey ölçmedi');
});

// ---- Yerleşim kuralları (sayfa denetimi) ----

/** `show regex` ile her işaret sözcüğünün (ad, sayfa, y) konumu; `kesme` paragrafları sayfa sonu olur. */
function konumlar(md: string, desen: string): { ad: string; sayfa: number; y: number }[] {
  const typ = cevir(md).replace(/^SAYFAKES\n/gm, '#pagebreak()\n');
  const olcum = derle<[string, number, number][]>(
    typ,
    `#show regex("${desen}"): it => [#it#metadata(it.text)<olcu>]`,
    'query(<olcu>).map(m => (m.value, m.location().page(), m.location().position().y.pt()))',
  ) ?? [];
  return olcum.map(([ad, sayfa, y]) => ({ ad, sayfa, y }));
}

test('listeden_sonra_paragraf_araligi: her tür listeden sonra gelen paragrafın üstünde paragraf aralığı var', () => {
  const md = [
    '## 1. Deneme', '',
    'Ilkpar bir paragraf.', '', 'Ikincipar ikinci paragraf.', '',
    '- ① İşaretli madde.', '- Sonmadde düz madde.', '',
    'Sonrapara işaretli listeden sonra.', '',
    '- Düz madde.', '- Sonmaddeb son madde.', '',
    'Sonraparb düz listeden sonra.', '',
    '1. Numaralı.', '2. Sonmaddec son.', '',
    'Sonraparc numaralı listeden sonra.', '',
  ].join('\n');
  const typ = cevir(md);
  const y = new Map((derle<[string, number][]>(typ,
    '#show regex("(Ilkpar|Ikincipar|Sonmadde[bc]?|Sonrapar[abc])\\\\b"): it => [#it#metadata(it.text)<lp>]',
    'query(<lp>).map(m => (m.value, m.location().position().y.pt()))') ?? []));
  const aralik = (y.get('Ikincipar') as number) - (y.get('Ilkpar') as number);
  for (const [liste, par] of [['Sonmadde', 'Sonrapara'], ['Sonmaddeb', 'Sonraparb'], ['Sonmaddec', 'Sonraparc']]) {
    const fark = (y.get(par as string) as number) - (y.get(liste as string) as number);
    assert.ok(Math.abs(fark - aralik) < 0.05, `${liste} → ${par}: ${fark.toFixed(2)} pt; paragraf aralığı ${aralik.toFixed(2)} pt`);
  }
  // İşaretli maddeler (#isaretli-madde, #madde) tek bir liste bloğunda; aralık bu bloğun altındadır.
  assert.match(typ, /#isaretli-liste\[\n#isaretli-madde\(1\)\[İşaretli madde\.\]\n#madde\[Sonmadde düz madde\.\]\n\]/);
});

test('bolum_sonu_iki_paragraf: bölümün son iki düz paragrafı bolum-sonu bloğunda; başka bloklar sarılmaz', () => {
  const typ = cevir([
    '## 1. A', '', 'Bir.', '', 'Iki.', '', 'Uc.', '',
    '## 2. B', '', 'Tek.', '', '- madde', '',
    '## 3. C', '', 'Once.', '', '> [!NOTE]', '> Kutu.', '', 'Son.', '',
  ].join('\n'));
  assert.ok(typ.includes('Bir.\n\n#bolum-sonu[\nIki.\n\nUc.\n]\n'), typ);
  assert.equal(typ.match(/#bolum-sonu\[/g)?.length, 1, typ);
});

test('on_cumle_yapiskan: "…:" ile biten paragraf ardından gelen liste ya da şekille aynı sayfada kalır', () => {
  // Çevirici: yalnızca iki noktayla biten ve ardından liste ya da şekil gelen paragraf.
  assert.ok(cevir('## 1. A\n\nŞunları söyler:\n\n- bir\n- iki\n').includes('#on-cumle[Şunları söyler:]'));
  assert.ok(cevir(`## 1. A\n\nŞöyle görünür:\n\n![a](${G}dosya-ekrani.png "Ekran")\n`).includes('giris: [Şöyle görünür:], iki-nokta: true'));
  assert.ok(!cevir('## 1. A\n\nŞunları söyler:\n\nBir paragraf.\n').includes('#on-cumle'));
  assert.ok(!cevir('## 1. A\n\nBir cümle.\n\n- bir\n').includes('#on-cumle'));
  // Derleme: dolgu satırı sayısı değişen varyantlarda giriş cümlesi bir yerde sayfa sonuna denk gelir.
  const harfler = 'abcdefghijklmnopqrstuvwxyz';
  const parcalar: string[] = ['## 1. Deneme', ''];
  for (let v = 0; v < 26; v++) {
    const h = harfler[v] as string;
    for (let k = 0; k < 20 + v; k++) parcalar.push(`Dolgu${h} satırı.`, '');
    parcalar.push(`Girisi${h} şöyle söyler:`, '', `- Maddesi${h} bir.`, `- İkinci madde.`, '', 'SAYFAKES', '');
  }
  const olcum = konumlar(parcalar.join('\n'), '(Girisi|Maddesi)[a-z]');
  let sayfaBasinda = 0;
  for (const h of harfler) {
    const giris = olcum.find((o) => o.ad === `Girisi${h}`);
    const madde = olcum.find((o) => o.ad === `Maddesi${h}`);
    assert.ok(giris && madde, `${h}: ölçüm eksik`);
    assert.equal(giris.sayfa, madde.sayfa, `${h}: giriş cümlesi s. ${giris.sayfa}, ilk madde s. ${madde.sayfa}`);
    if (giris.y < 120) sayfaBasinda++;
  }
  assert.ok(sayfaBasinda > 0, 'hiçbir varyantta giriş cümlesi sayfa sonuna denk gelmedi; test bir şey ölçmedi');
});

test('sekil_kayan: sığmayan şekil üçte birden büyük boşluk bırakmaz; açıklama şeklin ardında, sıra korunur', () => {
  const METIN_ALTI = (297 - 22) * (72 / 25.4);
  const METIN_YUKSEKLIGI = (297 - 26 - 22) * (72 / 25.4);
  const harfler = 'abcdefghijklmnopqrst';
  const parcalar: string[] = ['## 1. Deneme', ''];
  for (let v = 0; v < harfler.length; v++) {
    const h = harfler[v] as string;
    for (let k = 0; k < 1 + v * 2; k++) parcalar.push(`Dolgu${h} satırı.`, '');
    // Görselden hemen önceki blok paragraf olsaydı girişi sayılır, görselle birlikte taşınırdı.
    parcalar.push(`- Dolgu${h} maddesi.`, '', `![Büyük](${G}dosya-ekrani.png "Büyük ${h}")`, '', `① Acikla${h} işaret.`, '');
    for (let k = 0; k < 13; k++) parcalar.push(`Sonra${h} metin satırı.`, '');
    parcalar.push(`- Sonra${h} maddesi.`, '', `![Küçük](${G}varyant-tur-sonra.png "Küçük ${h}")`, '', 'SAYFAKES', '');
  }
  const md = parcalar.join('\n');
  const typ = cevir(md);
  // Çevirici: ① açıklaması şeklin birimine girer.
  assert.match(typ, /#sekil\("[^"]+dosya-ekrani\.png", "1\.1", "Büyük a",[^\n]*aciklama: \[\n#isaret\(1\); Acikla/);
  const olcum = konumlar(md, '(Dolgu|Acikla|Sonra)[a-t]');
  const gorseller = (derle<[number, number][]>(
    typ.replace(/^SAYFAKES\n/gm, '#pagebreak()\n'), '',
    'query(image).map(i => (i.location().page(), i.location().position().y.pt()))',
  ) ?? []).map(([sayfa, y]) => ({ sayfa, y }));
  const kayan = derle<string[]>(typ.replace(/^SAYFAKES\n/gm, '#pagebreak()\n'), '', 'query(<sekil-kayan>).map(m => m.value)') ?? [];
  assert.equal(gorseller.length, harfler.length * 2);
  let tasindi = 0;
  for (let v = 0; v < harfler.length; v++) {
    const h = harfler[v] as string;
    const buyuk = gorseller[2 * v] as { sayfa: number; y: number };
    const kucuk = gorseller[2 * v + 1] as { sayfa: number; y: number };
    const aciklama = olcum.find((o) => o.ad === `Acikla${h}`);
    assert.ok(aciklama, `${h}: açıklama ölçülmedi`);
    // Açıklama kendi şeklinin ardında; küçük şekil büyükten sonra.
    assert.ok(aciklama.sayfa > buyuk.sayfa || (aciklama.sayfa === buyuk.sayfa && aciklama.y > buyuk.y),
      `${h}: açıklama şekilden önce`);
    assert.ok(kucuk.sayfa > buyuk.sayfa || (kucuk.sayfa === buyuk.sayfa && kucuk.y > buyuk.y), `${h}: şekil sırası bozuk`);
    // Şekil sonraki sayfaya geçtiyse önceki sayfada üçte birden büyük boşluk kalmaz.
    const dolguSayfasi = Math.max(...olcum.filter((o) => o.ad === `Dolgu${h}`).map((o) => o.sayfa));
    if (buyuk.sayfa > dolguSayfasi) {
      tasindi++;
      const enAlt = Math.max(...olcum.filter((o) => o.sayfa === dolguSayfasi).map((o) => o.y));
      assert.ok(METIN_ALTI - enAlt <= METIN_YUKSEKLIGI / 3 + 15,
        `${h}: s. ${dolguSayfasi} altında ${(METIN_ALTI - enAlt).toFixed(0)}pt boşluk`);
    }
  }
  // Hem kayan öğe olan hem de (boşluk küçük olduğundan) yalnızca sonraki sayfaya geçen şekil ölçülmeli.
  const kayanBuyuk = kayan.filter((no) => Number(no.split('.')[1]) % 2 === 1).length;
  assert.ok(kayanBuyuk > 0 && tasindi > kayanBuyuk, `test iki durumu da ölçmeli: taşınan ${tasindi}, kayan ${kayanBuyuk}`);
});

/**
 * Her varyant: üst sınıra kadar dolgu, alt bölüm başlığı, `giris`in verdiği satırlar ve kalan yere sığmayan
 * görsel. Başlığın, girişin ilk ve son sözcüğünün (Kisagiris…, Sonsoz…) ve görselin sayfası; dolgunun son sayfası.
 */
function girisliSekiller(giris: string, adet = 12): { dolgu: number; baslik: number; bas: number; son: number; sekil: number }[] {
  const harfler = Array.from('abcdefghijklmnopqrst').slice(0, adet);
  const md = ['## 1. Deneme', ''];
  harfler.forEach((h, v) => {
    // Sayfaya yaklaşık 40 dolgu satırı sığar: ilk sekiz varyantta başlık ve üç satırlık giriş de ilk sayfaya
    // sığar, görsel hiçbirinde sığmaz; kalan yer üçte birden az olduğundan kayan öğe de olmaz.
    for (let k = 0; k < 26 + v; k++) md.push(`Dolgu${h} satırı.`, '');
    md.push(`### 1.${v + 1} Basligi${h}`, '', giris.replaceAll('@', h), '', `![a](${G}dosya-yuklendi.png "Resim")`, '', 'SAYFAKES', '');
  });
  const olcum = konumlar(md.join('\n'), '(Dolgu|Basligi|Kisagiris|Sonsoz)[a-t]');
  const sekiller = derle<number[]>(cevir(md.join('\n')).replace(/^SAYFAKES\n/gm, '#pagebreak()\n'), '',
    'query(image).map(i => i.location().page())') ?? [];
  const UST_KENAR = 26 * (72 / 25.4);
  return harfler.map((h, v) => {
    // İçindekiler (3. sayfa), kısım açılışı (4. sayfa) ve üst bilgideki başlık kopyaları sayılmaz.
    const sayfalar = (ad: string): number[] =>
      olcum.filter((o) => o.ad === ad + h && o.sayfa > 4 && o.y > UST_KENAR).map((o) => o.sayfa);
    const tek = (ad: string): number => {
      const s = new Set(sayfalar(ad));
      assert.equal(s.size, 1, `${ad}${h}: ${[...s].join(', ')}`);
      return [...s][0] as number;
    };
    return { dolgu: Math.max(...sayfalar('Dolgu')), baslik: tek('Basligi'), bas: tek('Kisagiris'), son: tek('Sonsoz'), sekil: sekiller[v] as number };
  });
}

const IKI_SATIR = 'Kisagiris@ görselden hemen önce gelir ve metin genişliğinde dizildiğinde bir satırdan uzun sürer, ikinci satırda biter Sonsoz@.';

test('gorsele_yapisik_giris: bir ve iki satırlık giriş sığmayan görselle, başlık da girişle sonraki sayfaya geçer', () => {
  for (const giris of ['Kisagiris@ görünür Sonsoz@.', 'Kisagiris@ şöyle görünür Sonsoz@:', IKI_SATIR]) {
    const olcum = girisliSekiller(giris);
    for (const o of olcum) {
      assert.deepEqual([o.baslik, o.bas, o.son], [o.sekil, o.sekil, o.sekil], `${giris}: ${JSON.stringify(o)}`);
    }
    assert.ok(olcum.filter((o) => o.sekil > o.dolgu).length >= 8, `görsel sonraki sayfaya geçmedi: ${JSON.stringify(olcum)}`);
  }
});

test('gorsele_yapisik_giris_siniri: üç satırlık paragraf ve araya liste giren cümle görsele bağlanmaz', () => {
  const uc = `${IKI_SATIR.replace(' Sonsoz@.', ';')} bu paragraf ise sürer, sürer ve metin genişliğinde dizildiğinde ikinci satıra da sığmaz, ancak üçüncü satırda biter Sonsoz@.`;
  for (const giris of [uc, 'Kisagiris@ görünür Sonsoz@.\n\n- madde', 'Kisagiris@ görünür Sonsoz@.\n\n> [!NOTE]\n> Kutu.']) {
    const ayri = girisliSekiller(giris, 8).filter((o) => o.sekil > o.dolgu);
    assert.ok(ayri.length >= 4, `görsel sonraki sayfaya geçmedi: ${giris}`);
    for (const o of ayri) assert.deepEqual([o.baslik, o.bas], [o.dolgu, o.dolgu], `${giris}: ${JSON.stringify(o)}`);
  }
});

test('gorsele_yapisik_giris_uc_satir_iki_nokta: iki noktayla biten üç satırlık giriş görsele bağlanmaz ama ondan ve başlığından ayrılmaz', () => {
  const uc = `${IKI_SATIR.replace(' Sonsoz@.', ';')} bu paragraf ise sürer, sürer ve metin genişliğinde dizildiğinde ikinci satıra da sığmaz, ancak üçüncü satırda şöyle biter Sonsoz@:`;
  // Çevirici: giriş iki noktayla bitiyor (on-cumle); şablon üç satırı bağlamaz, sayfa sonunda yapışık tutar.
  assert.match(cevir(`## 1. A\n\n${uc.replaceAll('@', 'a')}\n\n![a](${G}dosya-yuklendi.png "Resim")\n`), /, iki-nokta: true\)/);
  const olcum = girisliSekiller(uc, 8);
  const tasinan = olcum.filter((o) => o.sekil > o.dolgu);
  assert.ok(tasinan.length >= 4, `görsel sonraki sayfaya geçmedi: ${JSON.stringify(olcum)}`);
  for (const o of olcum) assert.deepEqual([o.baslik, o.bas, o.son], [o.sekil, o.sekil, o.sekil], JSON.stringify(o));
});

/** Yüksekliği genişliğinin 1,6 katı olan yer tutucu SVG ile bölüm: dolgu, alt bölüm başlığı, iki satırlık giriş, görsel. */
function uzunGorselliBelge(dizin: string, dolgu: number): string {
  writeFileSync(path.join(dizin, 'uzun.svg'),
    '<svg xmlns="http://www.w3.org/2000/svg" width="100" height="160"><rect width="100" height="160" fill="#ddd"/></svg>');
  const svg = `/${path.relative(DEPO_KOKU, path.join(dizin, 'uzun.svg')).split(path.sep).join('/')}`;
  return [
    '#import "/web/kilavuz/sablon/kilavuz.typ": *',
    '#show heading: none',
    '#show regex("Basligi|Kisagiris|Sonsoz"): it => [#it#metadata(it.text)<uz>]',
    '#show: kilavuz',
    '#bolum(1, "Bölüm")',
    '', ...Array.from({ length: dolgu }, () => ['Dolgu satırı.', '']).flat(),
    '#altbolum("1.1", "Basligi")', '',
    `#sekil("${svg}", "1.1", "Uzun", giris: [${IKI_SATIR.replaceAll('@', '')}])`, '',
    'Sonra gelen metin.', '',
  ].join('\n');
}

test('gorsele_yapisik_giris_sayfadan_uzun: başlık, giriş ve görsel birlikte bir sayfadan uzunsa başlık girişle kalır, yalnız kalmaz', () => {
  const ust = path.join(DEPO_KOKU, 'web', 'dist-kilavuz');
  mkdirSync(ust, { recursive: true });
  const UST_KENAR = 26 * (72 / 25.4);
  for (const dolgu of [3, 12, 24]) {
    const dizin = mkdtempSync(path.join(ust, 'uzun-'));
    try {
      const giris = path.join(dizin, 'b.typ');
      writeFileSync(giris, uzunGorselliBelge(dizin, dolgu));
      const yerler = typstDegerlendir(giris,
        'query(<uz>).filter(m => m.location().position().y > ' + `${UST_KENAR}pt).map(m => (m.value, m.location().page()))`) as [string, number][];
      const sayfa = (ad: string): number[] => yerler.filter(([a]) => a === ad).map(([, s]) => s);
      assert.deepEqual(sayfa('Basligi').length, 1, `dolgu ${dolgu}: ${JSON.stringify(yerler)}`);
      assert.deepEqual([...sayfa('Basligi'), ...sayfa('Sonsoz')], [sayfa('Kisagiris')[0], sayfa('Kisagiris')[0]],
        `dolgu ${dolgu}: başlık girişten ayrıldı: ${JSON.stringify(yerler)}`);
    } finally {
      rmSync(dizin, { recursive: true, force: true });
    }
  }
});

test('gorsele_yapisik_giris_liste_icinde: liste içindeki görselin girişi maddenin genişliğinde ölçülür', () => {
  // 27 sözcük: metin genişliğinde (442 pt) iki satır, işaretli maddenin içinde (424 pt) üç satır.
  const SOZ = ['görselden', 'önce', 'gelen', 'giriş', 'cümlesi', 'satır', 'sayar'];
  const giris = `Kisagiris ${Array.from({ length: 27 }, (_, i) => SOZ[i % SOZ.length]).join(' ')} Sonsoz.`;
  const sekil = `#sekil("/docs/${G}varyant-tur-once.png", "1.1", "R", giris: [${giris}])`;
  const bas = ['#import "/web/kilavuz/sablon/kilavuz.typ": *', '#show: kilavuz', '#bolum(1, "A")', ''];
  // Bağlanmayan giriş ayrı dizilir; şeklin önüne <sekil-oncesi> işareti konur.
  const ayriMi = (typ: string): boolean => (derle<number>(typ, '', 'query(<sekil-oncesi>).len()') ?? 0) === 1;
  assert.equal(ayriMi([...bas, sekil, ''].join('\n')), false, 'metin genişliğinde iki satırlık giriş bağlanmalı');
  assert.equal(ayriMi([...bas, '#isaretli-liste[', '#isaretli-madde(1)[Madde.', '', sekil, ']', ']', ''].join('\n')), true,
    'maddenin içinde üç satır tutan giriş bağlanmamalı');
});

test('gorsele_yapisik_giris_olculur: sınır karakter sayısı değil, gerçek yazı tipinde ölçülen satırdır', () => {
  // İkisi de 170 karakterden uzun; dar harflisi iki, geniş harflisi üç satır tutar.
  const paragraf = (soz: string): string => `Kisagiris@ ${`${soz} `.repeat(30)}Sonsoz@.`;
  const [dar, genis] = [paragraf('ilili'), paragraf('mumum')];
  assert.equal(dar.length, genis.length);
  assert.ok(girisliSekiller(dar, 8).every((o) => o.baslik === o.sekil && o.bas === o.sekil), 'iki satırlık giriş bağlanmadı');
  assert.ok(girisliSekiller(genis, 8).some((o) => o.baslik < o.sekil), 'üç satırlık giriş bağlandı');
});

test('gorsele_yapisik_giris_aralik: görsele bağlanan girişin önündeki ve ardındaki aralık değişmez; işaret ve numara korunur', () => {
  const md = '## 1. A\n\nÖnce.\n\nGiris bkz. 1.1<!-- çapa: g -->.\n\n### 1.1 Basligi\n\n<!-- çapa: g -->\nSonsoz cümlesi.\n\n' +
    `![a](${G}varyant-tur-once.png "R")\n\n- madde\n\nSonsoz şöyle:\n\n![b](${G}varyant-tur-once.png "S")\n`;
  const typ = cevir(md);
  // Aynı belge, paragraf görselden ayrı dizilmiş hâliyle: konumlar aynı olmalı.
  const ayri = typ.replace(/(#sekil\([^\n]*?), giris: \[([^\n]*)\](, iki-nokta: true)?(?=[,)])/g,
    (_, sekil: string, giris: string, ikiNokta?: string) => `${ikiNokta ? `#on-cumle[${giris}]` : giris}\n\n${sekil}`);
  assert.equal(ayri.match(/^#sekil\(/gm)?.length, 2);
  assert.doesNotMatch(ayri, /giris: \[/);
  assert.notEqual(ayri, typ);
  const ifade = '(query(image).map(i => i.location().position()) + query(<s>).map(m => m.location().position()))' +
    '.map(p => (p.page, p.x.pt(), p.y.pt()))';
  const olc = (t: string) => derle<number[][]>(t, '#show "Sonsoz": it => [#it#metadata(none)<s>]', ifade)?.map((k) => k.map((x) => x.toFixed(6)));
  assert.equal(olc(typ)?.length, 4);
  assert.deepEqual(olc(typ), olc(ayri));
  assert.ok(typ.includes('#konu("capa-g");Sonsoz cümlesi') && typ.includes('"1.1", "R"') && typ.includes('"1.2", "S"'), typ);
  for (const g of gondermeSayfalari(typ)) assert.equal(g.basilan, g.hedef);
  // İki görsel arasındaki ① açıklaması ilkinin açıklaması değil, ikincisinin girişidir.
  const arada = cevir(`## 1. A\n\n![a](${G}varyant-tur-once.png "R")\n\n① Basınca şöyle olur:\n\n![b](${G}varyant-tur-once.png "S")\n`);
  assert.match(arada, /"1\.2", "S", [^\n]*giris: \[#isaret\(1\); Basınca şöyle olur:\], iki-nokta: true/);
  assert.doesNotMatch(arada, /aciklama/);
});

test('gorsele_yapisik_giris_kayan_sonra: önceki görsel kayıp bekliyorsa bağlı görsel onun önüne geçmez, başlık ondan kopmaz', () => {
  const madde = (n: number, s: string): string => Array.from({ length: n }, () => `- ${s}`).join('\n');
  const md = `## 1. A\n\n${madde(14, 'Dolgu')}\n\n![a](${G}dosya-ekrani.png "Ilk")\n\nAra metin.\n\n### 1.1 Basligi\n\n` +
    `Kisa giriş.\n\n![b](${G}varyant-tur-once.png "Ikinci")\n\nSon.\n`;
  const typ = cevir(md);
  const [kayan, gorseller, baslik] = derle<[string[], [number, number][], number]>(typ, '',
    '(query(<sekil-kayan>).map(m => m.value), query(image).map(i => (i.location().page(), i.location().position().y.pt())),' +
      ' query(heading.where(level: 3)).first().location().page())') as [string[], [number, number][], number];
  assert.deepEqual(kayan, ['1.1'], 'ilk görsel kaymadı; test bir şey ölçmedi');
  const [a, b] = gorseller as [[number, number], [number, number]];
  assert.ok(b[0] > a[0] || (b[0] === a[0] && b[1] > a[1]), `sıra bozuk: ${JSON.stringify(gorseller)}`);
  assert.equal(baslik, b[0], 'başlık görselden koptu');
});

// Görev 19c (proje sahibi, 30 Aralık 2026): "3.1 Tema ve dil" yeni sayfadan başlar. Kendi satırındaki
// `<!-- sayfa-sonu -->` yorumu (GitHub'da görünmez) yalnızca o yerde zayıf bir sayfa sonu olur; başka hiçbir şey değişmez.
test('sayfa_sonu_isareti: kendi satırındaki <!-- sayfa-sonu --> #pagebreak(weak: true) olur; başka yorum yine hata', () => {
  const md = '## 1. A\n\nBir.\n\n### 1.1 B\n\nİki.\n';
  const isaretli = '## 1. A\n\nBir.\n\n<!-- sayfa-sonu -->\n\n### 1.1 B\n\nİki.\n';
  const duz = cevir(md);
  const sonlu = cevir(isaretli);
  assert.equal((sonlu.match(/#pagebreak\(weak: true\)/g) ?? []).length, 1);
  // Sayfa sonu altbölüm başlığından hemen önce; işaret dışında çıktı aynı.
  assert.match(sonlu, /#pagebreak\(weak: true\)\n+#altbolum\("1\.1", "B"\)/);
  assert.equal(sonlu.replace(/#pagebreak\(weak: true\)\n+/, ''), duz);
  assert.doesNotMatch(duz, /pagebreak/);
  // Satır içinde ya da başka biçimde yazılan yorum desteklenmez.
  assert.throws(() => cevir('## 1. A\n\nBir <!-- sayfa-sonu --> iki.\n'), /desteklenmeyen satır içi öğe \(html\)/);
  assert.throws(() => cevir('## 1. A\n\n<!-- sayfa sonu -->\n\nx\n'), /desteklenmeyen Markdown öğesi \(html\)/);
  // Derlenen PDF'te B yeni sayfada başlar.
  const sayfa = derle<Record<string, number>>(sonlu, '', 'query(heading.where(level: 3)).map(h => (h.body.text.split(" ").last(), h.location().page())).to-dict()');
  const onceki = derle<Record<string, number>>(duz, '', 'query(heading.where(level: 3)).map(h => (h.body.text.split(" ").last(), h.location().page())).to-dict()');
  assert.equal(sayfa?.B, (onceki?.B as number) + 1);
});

test('gercek_yapisik_giris: kılavuzda en çok iki satırlık girişi olan her görsel, girişi ve başlığıyla aynı sayfada', () => {
  const typ = mdTypst(readFileSync(path.join(DOCS, 'kullanim-kilavuzu.md'), 'utf8'), SECENEK);
  // v0.3.1: 6.4'te iki görsel (özet 6.2, ayrıntılı grafik 6.3); APA ve teknik özet 6.4 ve 6.5 oldu.
  // Görev 19c: tema ve dil paneli görseli §3'ün sonunda, 3.1'de (Şekil 3.3; girişi uzun paragraf, bağlanmaz);
  // dosya-yuklendi 3.2'de kalır.
  yapisikGirisDenetle(typ, ['3.2', '5.1', '6.2', '6.3', '6.4', '6.5']);
});

/** En çok iki satırlık girişi olan her görsel girişi ve başlığıyla aynı sayfada; `zorunlu`: bağlı olması beklenenler. */
function yapisikGirisDenetle(typ: string, zorunlu: string[]): string[] {
  // Görselden hemen önceki paragraf kaynakta ayrı bir blok ya da `giris` değeridir; ikisi de bulunur.
  const satirlar = typ.split('\n');
  const girisler: { no: string; basliktan: string | null }[] = [];
  const olcer = (no: string, metin: string): string =>
    `#[#show regex("\\\\p{L}+"): it => [#it#metadata("${no}")<soz>];${metin}]`;
  for (let i = 0; i < satirlar.length; i++) {
    const m = /^#sekil\("[^"]+", "([^"]+)"/.exec(satirlar[i] as string);
    if (!m) continue;
    const no = m[1] as string;
    const onceki = (k: number): number => {
      while (satirlar[k] === '') k--;
      return k;
    };
    const bagli = /, giris: \[(.*?)\](?=, iki-nokta|, aciklama|\)$)/.exec(satirlar[i] as string);
    let p = onceki(i - 1);
    if (bagli) {
      satirlar[i] = (satirlar[i] as string).replace(bagli[0], () => `, giris: [${olcer(no, bagli[1] as string)}]`);
      p++;
    } else {
      const duz = satirlar[p] as string;
      const onCumle = /^#on-cumle\[(.*)\]$/.exec(duz);
      if (/^#(?:kutu|list|madde|isaretli-madde|altbolum|bolum|sekil|tablo)\(/.test(duz) || duz === ']' || duz.startsWith('#madde[')) continue;
      satirlar[p] = onCumle ? `#on-cumle[${olcer(no, onCumle[1] as string)}]` : olcer(no, duz);
    }
    const baslik = /^#altbolum\("([^"]+)"/.exec(satirlar[onceki(p - 1)] as string);
    girisler.push({ no, basliktan: baslik?.[1] ?? null });
  }
  type Olcum = { sozler: [string, number, number][]; gorseller: number[]; basliklar: Record<string, number> };
  const olcum = derle<Olcum>(satirlar.join('\n'), '',
    '(sozler: query(<soz>).map(m => (m.value, m.location().page(), m.location().position().y.pt())),' +
      ' gorseller: query(image).map(i => i.location().page()),' +
      ' basliklar: query(heading.where(level: 3)).map(h => (h.body.text.split(" ").first(), h.location().page())).to-dict())') as Olcum;
  const numaralar = [...typ.matchAll(/^#sekil\("[^"]+", "([^"]+)"/gm)].map((m) => m[1] as string);
  // Görev 19c: §3'te tema ve dil paneli görseli (21).
  assert.equal(numaralar.length, 21);
  assert.equal(olcum.gorseller.length, 21);
  const bagli: string[] = [];
  for (const { no, basliktan } of girisler) {
    const sozler = olcum.sozler.filter((s) => s[0] === no);
    const satirSayisi = sozler.filter((s, i) => i === 0 || s[1] !== sozler[i - 1]?.[1] || Math.abs(s[2] - (sozler[i - 1]?.[2] ?? 0)) > 6).length;
    assert.ok(satirSayisi > 0, `Şekil ${no}: giriş ölçülmedi`);
    if (satirSayisi > 2) continue;
    bagli.push(no);
    const sekil = olcum.gorseller[numaralar.indexOf(no)];
    for (const s of sozler) assert.equal(s[1], sekil, `Şekil ${no} (PDF s. ${sekil}): giriş s. ${s[1]}`);
    if (basliktan !== null) assert.equal(olcum.basliklar[basliktan], sekil, `Şekil ${no} (PDF s. ${sekil}): başlık ${basliktan}`);
  }
  for (const no of zorunlu) assert.ok(bagli.includes(no), `${no} bağlı değil: ${bagli.join(' ')}`);
  return bagli;
}

/** Belgenin sayfa sayfa boşlukları ve sınıfları. */
const bosluklar = (typ: string): SayfaBoslugu[] => {
  const yapi = derle<Yapi>(typ, '', YAPI_IFADESI);
  assert.ok(yapi);
  return sayfaBosluklari(pdfDerle(typ), yapi);
};

test('bosluk_sinifi: bölüm, kısım ve ekten önceki sayfa ile son sayfa "bölüm sonu"; diğer büyük boşluk hatadır', () => {
  const dolu = Array.from({ length: 30 }, () => 'Dolgu satırı.').join('\n\n');
  // 1. bölüm liste maddesiyle biter: son iki düz paragraf bolum-sonu bloğuna girer, SAYFAKES (sayfa sonu) bloğa girmesin.
  const md = `# Baslik\n\nGiriş.\n\n## Hızlı başlangıç\n\nx\n\n## 1. Bir\n\n${dolu}\n\nSAYFAKES\n\n- Son.\n\n## 2. İki\n\nx\n\n## 9. Ek\n\nKısa.\n\nSAYFAKES\n\n### Grup\n\nSon.\n`;
  const b = bosluklar(cevir(md).replace(/^SAYFAKES\n/gm, '#pagebreak()\n'));
  // 1: giriş; 2: Kısım I açılışı; 3–4: 1. bölüm; 5: 2. bölüm; 6: Ekler açılışı; 7–8: Ek A.
  assert.deepEqual(b.map((x) => [x.sayfa, x.sinif, x.oran > 1 / 3]), [
    [1, 'bölüm sonu', true], [3, 'bölüm içi', false], [4, 'bölüm sonu', true], [5, 'bölüm sonu', true],
    [7, 'bölüm içi', true], [8, 'bölüm sonu', true],
  ]);
  assert.throws(() => boslukDenetle(b), /s\. 7 \(PDF 10\): %\d\d/);
  boslukDenetle(b.filter((x) => x.sayfa !== 7));
});

test('bosluk_olcusu: boşluk en alttaki metnin, çizginin ya da görselin altından ölçülür; sayfa numarası sayılmaz', () => {
  // Metin alanının üstünden 100 mm aşağıda biten öğe: boşluk (249 − 100) / 249.
  for (const oge of ['rect(width: 10mm, height: 40mm)', 'line(angle: 90deg, length: 40mm)',
    `image("/docs/${G}varyant-tur-once.png", width: 10mm, height: 40mm, fit: "stretch")`, 'move(dy: 40mm, text(bottom-edge: "baseline")[x])']) {
    const typ = cevir('## 1. A\n\nYER\n').replace(/^YER$/m, () => `#place(top + left, dy: 60mm, ${oge})`);
    const [b] = bosluklar(typ);
    assert.ok(b && Math.abs(b.oran - 149 / 249) < (oge.startsWith('move') ? 0.02 : 0.002), `${oge}: ${JSON.stringify(b)}`);
  }
});

test('gercek_bosluklar: kılavuzda bölüm içinde üçte birden büyük boşluk yok', () => {
  const b = bosluklar(mdTypst(readFileSync(path.join(DOCS, 'kullanim-kilavuzu.md'), 'utf8'), SECENEK));
  assert.ok(b.length > 20, `ölçülen sayfa: ${b.length}`);
  boslukDenetle(b);
});

test('ileti_ic_tirnak: tırnakla başlayan ya da biten iletiye dış tırnak eklenmez; diğerleri “…” içinde', () => {
  const metinler = duzMetinler(cevir(
    '## 1. A\n\n{{“Şube” sütununda değer var.}}\n\n{{Bitti “x”}}\n\n{{Düz ileti.}}\n\n{{"Bursa" seçeneği}}\n\n{{Son "y"}}\n',
  ));
  // Tırnakla başlayan ya da biten: dış tırnak hiç yok. Hiçbiri: “…”.
  for (const beklenen of ['“Şube” sütununda değer var.', 'Bitti “x”', '“Düz ileti.”', '"Bursa" seçeneği', 'Son "y"']) {
    assert.ok(metinler.includes(beklenen), `${beklenen} yok: ${JSON.stringify(metinler)}`);
  }
});

test('etiket_noktalama_bitisik: etiket kutusunun kenarı ile önceki "(" ve sonraki : , . ) arasında boşluk yok', () => {
  const typ = cevir(
    '## 1. A\n\nBasın [[Eşit böl]]: iki, [[Türkçe, virgül]], ve ([[ihmal edilebilir fark]]). Son [[kaydet]].\n',
  );
  // Kutunun başı/sonu ve kutu dışındaki noktalamanın başı/sonu metadata olarak işaretlenir.
  const ek = [
    // Etiketten önce boşluk olmamalı: "#metadata(…) <iz>" biçimi araya bir sözcük boşluğu koyar.
    '#show box: it => [#metadata("bas")<iz>#it#metadata("son")<iz>]',
    '#show regex("[:,.()]"): it => [#metadata("n" + it.text)<iz>#it#metadata("m" + it.text)<iz>]',
  ].join('\n');
  // Yalnızca gövde sayfası (son sayfa) ölçülür; içindekilerdeki nokta dizileri sayılmaz.
  const tumu = derle<[string, number, number][]>(typ, ek,
    'query(<iz>).map(m => (m.value, m.location().position().x.pt(), m.location().page()))') ?? [];
  const sonSayfa = Math.max(...tumu.map((t) => t[2]));
  const izler = tumu.filter((t) => t[2] === sonSayfa).map(([ad, x]) => [ad, x] as [string, number]);
  // Kutunun içindeki "," (Türkçe, virgül) kutu sınırları arasında kalır; yalnızca dış komşular ölçülür.
  let derinlik = 0;
  const olcumler: string[] = [];
  for (let i = 0; i < izler.length; i++) {
    const [ad, x] = izler[i] as [string, number];
    if (ad === 'bas') derinlik++;
    if (ad === 'son') {
      derinlik--;
      const sonraki = izler[i + 1];
      if (derinlik === 0 && sonraki && /^n[:,.)]$/.test(sonraki[0])) {
        const bosluk = sonraki[1] - x;
        olcumler.push(`${sonraki[0]}:${bosluk.toFixed(2)}`);
        assert.ok(Math.abs(bosluk) <= 0.5, `kutu sonu ile "${sonraki[0].slice(1)}" arası ${bosluk}pt`);
      }
    }
    if (ad === 'bas' && derinlik === 1) {
      const onceki = izler[i - 1];
      if (onceki?.[0] === 'm(') {
        const bosluk = x - onceki[1];
        olcumler.push(`(:${bosluk.toFixed(2)}`);
        assert.ok(Math.abs(bosluk) <= 0.5, `"(" ile kutu başı arası ${bosluk}pt`);
      }
    }
  }
  assert.equal(olcumler.length, 5, `beklenen 5 ölçüm (: , ) . ve "("): ${olcumler.join(' ')}`);
});

test('kod_bolunmez: satır içi kod satır sonunda bölünmez ve iki yana yaslamada genişlemez', () => {
  const KOD = '`equiset-sonuc-<dosya adı>-<tarih>.xlsx`';
  const paragraflar: string[] = [];
  for (let k = 0; k < 24; k++) {
    paragraflar.push(`${Array.from({ length: k + 6 }, () => 'sözcük').join(' ')} ${KOD} adında bir dosya ${'indirir ve '.repeat(6)}son.`);
  }
  const typ = cevir(`## 1. Deneme\n\n${paragraflar.join('\n\n')}\n`);
  assert.ok(typ.includes('#kod("equiset-sonuc-<dosya adı>-<tarih>.xlsx");'), 'satır içi kod #kod ile dizilmeli');
  // Kodun hemen önüne ve ardına (kutunun dışına) işaret konur; doğal genişlik ayrıca ölçülür.
  const isaretli = typ.replace(/#kod\(("[^"]*")\);/g,
    '#metadata("bas")<kod>#kod($1);#metadata("son")<kod>#context [#metadata(measure(raw($1)).width.pt())<kodboy>]');
  const ifade = 'query(<kod>).map(m => (m.location().page() * 10000 + m.location().position().y.pt(), m.location().position().x.pt()))';
  const izler = derle<[number, number][]>(isaretli, '', ifade) ?? [];
  const boylar = derle<number[]>(isaretli, '', 'query(<kodboy>).map(m => m.value)') ?? [];
  assert.equal(izler.length, 48);
  const METIN_SOLU = 32 * (72 / 25.4);
  let satirBasinda = 0;
  for (let k = 0; k < 24; k++) {
    const bas = izler[2 * k] as [number, number];
    const son = izler[2 * k + 1] as [number, number];
    // Kutudan önce satır kırılabilir (öndeki işaret önceki satırda kalır); o zaman kod sonraki satırın
    // başından tek parça başlar. Her iki durumda kodun başı = sonu − doğal genişlik ve bu satırdadır;
    // içindeki boşluklar iki yana yaslamayla genişlemez.
    const genislik = boylar[k] as number;
    const baslangic = Math.abs(bas[0] - son[0]) < 0.5 ? bas[1] : METIN_SOLU;
    if (baslangic === METIN_SOLU) satirBasinda++;
    assert.ok(Math.abs(son[1] - baslangic - genislik) < 0.3,
      `${k}: kod bölündü ya da genişledi: ${(son[1] - baslangic).toFixed(2)} ≠ doğal ${genislik.toFixed(2)}`);
  }
  assert.ok(satirBasinda > 0, 'hiçbir varyantta kod satır başına itilmedi; test satır sonunu ölçmedi');
});

// ---- Son düzeltmeler: kesme işareti, başlıklı gönderme, bölünmez boşluk, Ekler, etiket iletisi ----

test('rakam_kesme: rakamdan sonraki kesme işareti ’ (U+2019) olur, Typst onu ′ (dakika) yapmaz', () => {
  const ORNEK = /\d['’′]\p{L}/gu;
  // Dizgide rakam + işaret + harf eşleşmeleri; akıllı tırnak olarak kalan işaret burada düz ' görünür.
  const eslesen = (typ: string): string[] =>
    derle<string[]>(typ, '#show regex("[0-9][\'’′]\\p{L}+"): it => [#metadata(it.text) <kesme>#it]',
      'query(<kesme>).map(m => m.value)') ?? [];
  const md = "## 1. Deneme\n\nBurada 10'dan fazla, 0,1'in altı ve **4'ün** 2'si var; Excel'in.\n\n| A | B |\n| --- | --- |\n| 20'den | 0'a |\n";
  // Desen işaretten önceki tek rakamı alır: "10’dan" burada "0’dan".
  assert.deepEqual(eslesen(cevir(md)), ['0’dan', '1’in', '4’ün', '2’si', '0’den', '0’a']);
  const sozluk = cevir("## 10. Kısa sözlük\n\n- **Sınır:** 5'ten küçük.\n");
  assert.ok(sozluk.includes('#ilk-buyuk("5");’ten küçük'), sozluk);
  const gercekMd = readFileSync(path.join(DOCS, 'kullanim-kilavuzu.md'), 'utf8');
  const gercek = eslesen(mdTypst(gercekMd, SECENEK));
  // Arayüz etiketi ve iletiler ([[…]], {{…}}) uygulamadaki düz kesmeyi aynen taşır.
  const arayuz = gercekMd.match(/\[\[.*?\]\]|\{\{.*?\}\}/gs)?.join(' ').match(ORNEK)?.length ?? 0;
  assert.equal(gercek.length, gercekMd.match(ORNEK)?.length, JSON.stringify(gercek));
  assert.ok(gercek.includes('0’dan'), JSON.stringify(gercek));
  assert.equal(gercek.filter((s) => !s.includes('’')).length, arayuz, JSON.stringify(gercek));
});

const BASLIKLI_MD = (dolgu: number, gonderme = 'bkz. 4.4, "Yeni bilgi ve Onayla"'): string => [
  '## 2. Başlamadan önce', '', `Metin (${gonderme}).`, '',
  '## 4. Bilgiler', '', '### 4.4 Diğer durumlar', '',
  ...Array.from({ length: dolgu }, () => ['Dolgu satırı.', '']).flat(),
  '**Yeni bilgi ve Onayla.** Hedefsozcuk burada.', '',
  '### 4.5 Sonraki', '', '**Başka konu.** Metin.', '',
].join('\n');

test('bkz_baslikli_hedef: tırnaklı başlık, kalın girişi o başlık olan paragrafın sayfasını verir', () => {
  let bolumdenFarkli = 0;
  const sayfalar = new Set<number>();
  // Dolgu sayısı paragrafı sayfa sonunun iki yanına getirir; basılan sayfa paragrafın gerçek sayfasıdır.
  for (const dolgu of [0, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 60]) {
    const typ = cevir(BASLIKLI_MD(dolgu));
    const [baglanti, paragraf, bolum] = derle<[string, number, number]>(
      typ,
      `${DUZ}\n#show "Hedefsozcuk": it => [#it#metadata(none)<hedef-sozcuk>]`,
      '(query(<baglanti>).map(m => m.value).filter(v => v.starts-with("bkz.")).first(), ' +
        '..(query(<hedef-sozcuk>).first(), query(label("bolum-4.4")).first()).map(m => counter(page).at(m.location()).first()))',
    ) as [string, number, number];
    assert.match(baglanti, /^bkz\.\s4\.4, "Yeni bilgi ve Onayla", s\.\s\d+$/);
    assert.equal(Number(/\d+$/.exec(baglanti)?.[0]), paragraf, `dolgu ${dolgu}: ${baglanti}, paragraf s. ${paragraf}`);
    if (paragraf !== bolum) bolumdenFarkli++;
    sayfalar.add(paragraf);
  }
  assert.ok(bolumdenFarkli > 0 && sayfalar.size >= 2, 'paragraf hiçbir varyantta sonraki sayfaya geçmedi');
  // Başlık satır sonuyla bölünmüş olsa da bulunur; "N. bölüm" göndermesi bölümün tamamında arar.
  for (const g of ['bkz. 4.4, "Yeni bilgi\nve Onayla"', 'bkz. 4. bölüm, "Yeni bilgi ve Onayla"']) {
    assert.match(cevir(BASLIKLI_MD(1, g)), /#bkz\(label\("konu-1"\)\)/);
  }
});

test('bkz_baslikli_hedef_yok: o bölümde böyle başlayan paragraf yoksa ya da birden çoksa çeviri durur', () => {
  assert.throws(() => cevir(BASLIKLI_MD(1, 'bkz. 4.4, "Olmayan konu"')), /4\.4.*"Olmayan konu"/s);
  // Başka bölümdeki aynı başlık sayılmaz.
  assert.throws(() => cevir(BASLIKLI_MD(1, 'bkz. 4.4, "Başka konu"')), /"Başka konu"/);
  const iki = BASLIKLI_MD(1).replace('### 4.5', '**Yeni bilgi ve Onayla.** Yine.\n\n### 4.5');
  assert.throws(() => cevir(iki), /birden çok/);
});

test('bkz_bolunmez_bosluk: göndermede "bkz.", "N. bölüm" ve "s. N" bölünmez boşlukla; uzun başlık bölünebilir', () => {
  const typ = cevir(`${GONDERME_MD}\nAyrıca bkz. yöntem kılavuzu.\n`);
  const baglantilar = baglantiMetinleri(typ).filter((m) => m.startsWith('bkz.'));
  assert.match(baglantilar[0] ?? '', /^bkz\.\u00a05\.1, s\.\u00a0\d+$/);
  assert.match(baglantilar[1] ?? '', /^bkz\.\u00a04\.4, "Önceki ayarlarla gelen yeni bilgi ve Onayla", s\.\u00a0\d+$/);
  assert.match(baglantilar[2] ?? '', /^bkz\.\u00a02\.\u00a0bölüm, s\.\u00a0\d+$/);
  assert.ok(duzMetinler(typ).some((m) => m.includes('bkz.\u00a0yöntem')), 'düz metindeki bkz. de bölünmez');
});

test('bkz_bolunmez: "bkz." numaradan, "s." sayfa numarasından satır sonunda ayrılmaz', () => {
  // Gönderme satırın her yerine denk gelir; iki yarı hep aynı satırda.
  const paragraflar = Array.from({ length: 60 }, (_, k) => `${'a'.repeat(k % 12)} ${'söz '.repeat(12 + (k % 9))}(bkz. 7.7) ${'ek '.repeat(8)}.`);
  const olcum = konumlar(`## 7. Deneme\n\n### 7.7 Hedef\n\n${paragraflar.join('\n\n')}\n`, 'bkz\\\\.|7\\\\.7|s\\\\.|[0-9]+')
    .map((o) => ({ ...o, y: Math.round(o.y * 10) / 10 }));
  let olculen = 0;
  let kirilan = 0;
  olcum.forEach((o, i) => {
    if (o.ad !== 'bkz.') return;
    const [no, s, sayfaNo] = olcum.slice(i + 1, i + 4);
    assert.deepEqual([no?.ad, s?.ad], ['7.7', 's.']);
    assert.match(sayfaNo?.ad ?? '', /^\d+$/, 'sayfa numarası ölçülmedi');
    assert.deepEqual([no?.sayfa, no?.y], [o.sayfa, o.y], '"bkz." ile numara ayrı satırda');
    assert.deepEqual([sayfaNo?.sayfa, sayfaNo?.y], [s?.sayfa, s?.y], '"s." ile sayfa numarası ayrı satırda');
    olculen++;
    if (s?.y !== o.y) kirilan++;
  });
  assert.equal(olculen, 60);
  assert.ok(kirilan > 0, 'hiçbir gönderme satır sonuna denk gelmedi; test bir şey ölçmedi');
});

// ---- Görünmez çapalar: bir alt bölümün içindeki paragrafa, maddeye ya da kutuya gönderme ----

/** Her gönderme ("bkz." ya da çoklu göndermenin sonraki numarası) için [metin, basılan sayfa, hedefin sayfası]. */
function gondermeSayfalari(typ: string): { metin: string; basilan: number; hedef: number; etiket: string }[] {
  const ek = [
    DUZ.split('\n')[0] ?? '',
    '#show link: it => if type(it.dest) == label { context [#metadata((duz(it.body), str(it.dest), ' +
      'counter(page).at(query(it.dest).first().location()).first()))<gonderme>] + it } else { it }',
  ].join('\n');
  const ham = derle<[string, string, number][]>(typ, ek, 'query(<gonderme>).map(m => m.value)') ?? [];
  return ham.map(([metin, etiket, hedef]) => ({ metin, etiket, hedef, basilan: Number(/\d+$/.exec(metin)?.[0]) }));
}

const CAPA_MD = (dolgu = 0): string => [
  '## 2. Başlamadan önce', '',
  'Kutu (bkz. 4.1<!-- çapa: kutu-hedefi -->), madde (bkz. 4.1<!-- çapa: madde-hedefi --> ve 4.2), ' +
    'paragraf bkz. 4.2<!-- çapa: paragraf-hedefi -->. Bölüm (bkz. 4. bölüm<!-- çapa: madde-hedefi -->).', '',
  '> [!NOTE]', '> Kutudan (bkz. 4.2<!-- çapa: paragraf-hedefi -->).', '',
  '## 4. Bilgiler', '', '### 4.1 Birinci', '',
  ...Array.from({ length: dolgu }, () => ['Dolgu satırı.', '']).flat(),
  '<!-- çapa: kutu-hedefi -->', '> [!WARNING]', '> Kutuhedef metni.', '',
  '- düz madde', '- <!-- çapa: madde-hedefi -->', '  ③ Maddehedef metni.', '',
  '### 4.2 İkinci', '', 'Önce.', '', '<!-- çapa: paragraf-hedefi -->', '**Kalın.** Parhedef metni.', '',
].join('\n');

test('capa_gonderme: çapalı gönderme paragrafa, maddeye ve kutuya gider; yorum görünmez, metin aynı', () => {
  const typ = cevir(CAPA_MD());
  assert.ok(typ.includes('#bkz(label("capa-kutu-hedefi"))[bkz.~4\\.1];'), typ);
  assert.ok(typ.includes('#bkz(label("capa-madde-hedefi"))[bkz.~4\\.1]; ve #bkz(label("bolum-4.2"))[4\\.2];'), typ);
  assert.ok(typ.includes('#bkz(label("capa-madde-hedefi"))[bkz.~4\\.~bölüm];'), typ);
  assert.ok(typ.includes('#kutu("dikkat")[#konu("capa-kutu-hedefi");Kutuhedef metni.'), typ);
  assert.ok(typ.includes('#isaretli-madde(3)[#konu("capa-madde-hedefi");Maddehedef metni.]'), typ);
  assert.ok(typ.includes('#konu("capa-paragraf-hedefi");#strong[Kalın.]; Parhedef metni.'), typ);
  // Çapalar silinince yalnızca hedef etiketleri değişir; görünen metin aynı kalır.
  const capasiz = cevir(CAPA_MD().replace(/<!-- çapa: \S+ -->/g, '').replace('- \n  ③', '- ③'));
  const sade = (s: string): string => s.replace(/#konu\("[^"]+"\);/g, '').replace(/label\("[^"]+"\)/g, 'label()');
  assert.equal(sade(typ), sade(capasiz));
});

test('capa_sayfasi: basılan sayfa bölüm başının değil, hedefin gerçek sayfasıdır', () => {
  let farkli = 0;
  for (const dolgu of [0, 26, 30, 34, 38, 60]) {
    const typ = cevir(CAPA_MD(dolgu));
    const gercek = derle<Record<string, number>>(typ,
      '#show regex("(Kutu|Madde|Par)hedef"): it => [#it#metadata(it.text)<sozcuk>]',
      '(query(<sozcuk>).map(m => (m.value, counter(page).at(m.location()).first())) ' +
        '+ (("bolum", counter(page).at(query(label("bolum-4.1")).first().location()).first()),)).to-dict()') as Record<string, number>;
    const g = gondermeSayfalari(typ).filter((x) => x.etiket.startsWith('capa-'));
    assert.deepEqual(g.map((x) => x.basilan),
      ['Kutuhedef', 'Maddehedef', 'Parhedef', 'Maddehedef', 'Parhedef'].map((ad) => gercek[ad]), `dolgu ${dolgu}`);
    if (gercek.Kutuhedef !== gercek.bolum) farkli++;
  }
  assert.ok(farkli > 0, 'hedef hiçbir varyantta bölüm başından sonraki sayfaya geçmedi');
});

test('capa_hatalari: tanımsız, iki kez tanımlı, kullanılmayan, bölüm dışı ve yanlış yerdeki çapa çeviriyi durdurur', () => {
  const md = CAPA_MD();
  const degis = (eski: string, yeni: string): (() => string) => {
    assert.ok(md.includes(eski), eski);
    return () => cevir(md.replace(eski, yeni));
  };
  assert.throws(degis('4.1<!-- çapa: kutu-hedefi -->', '4.1<!-- çapa: yok-boyle -->'), /çapa tanımlı değil.*yok-boyle/);
  assert.throws(degis('Önce.\n', '<!-- çapa: kutu-hedefi -->\nÖnce.\n'), /iki kez tanımlı.*kutu-hedefi/);
  assert.throws(degis('Önce.\n', '<!-- çapa: bos-capa -->\nÖnce.\n'), /kullanılmayan çapa.*bos-capa/);
  // 4.1'deki çapaya 4.2 diye ya da başka bölümün numarasıyla gönderilemez.
  assert.throws(degis('bkz. 4.2<!-- çapa: paragraf-hedefi -->.', 'bkz. 4.1<!-- çapa: paragraf-hedefi -->.'), /4\.1 içinde değil.*paragraf-hedefi/);
  assert.throws(degis('bkz. 4. bölüm<', 'bkz. 2. bölüm<'), /2\. bölüm içinde değil.*madde-hedefi/);
  // Başlığın önünde, ardında blok olmadan ya da aynı blokta iki çapa.
  assert.throws(degis('### 4.2 İkinci', '<!-- çapa: x -->\n### 4.2 İkinci'), /çapanın ardından .*x/);
  assert.throws(() => cevir(`${md}\n<!-- çapa: son -->\n`), /çapanın ardından .*son/);
  assert.throws(degis('<!-- çapa: kutu-hedefi -->\n', '<!-- çapa: kutu-hedefi -->\n<!-- çapa: iki -->\n'), /çapanın ardından /);
  // Çapa konamayan öğe (tablo) sessizce geçmez.
  assert.throws(() => cevir('## 1. A\n\n(bkz. 1. bölüm<!-- çapa: t -->)\n\n<!-- çapa: t -->\n| a |\n| --- |\n| b |\n'), /bu öğeye çapa konamaz.*t/);
  // Başka HTML yorumu ve HTML bugünkü gibi hata verir; maddeyle aynı satırdaki yorum da (GitHub satırı HTML sayar).
  assert.throws(() => cevir('## 1. A\n\n<!-- not -->\n\nx\n'), /desteklenmeyen Markdown öğesi \(html\)/);
  assert.throws(() => cevir('## 1. A\n\nx <!-- çapa: bosta --> y\n'), /desteklenmeyen satır içi öğe \(html\)/);
  assert.throws(() => cevir('## 1. A\n\n- <!-- çapa: ayni --> **x**\n'), /desteklenmeyen Markdown öğesi \(html\)/);
});

test('gercek_gondermeler: kılavuzdaki her gönderme hedefinin gerçek sayfasını basar; tırnaklı gönderme çalışır', () => {
  const g = gondermeSayfalari(mdTypst(readFileSync(path.join(DOCS, 'kullanim-kilavuzu.md'), 'utf8'), SECENEK));
  assert.equal(g.length, 33);
  for (const x of g) assert.equal(x.basilan, x.hedef, JSON.stringify(x));
  assert.equal(g.filter((x) => x.etiket.startsWith('capa-')).length, 20);
  assert.equal(g.filter((x) => x.etiket.startsWith('konu-')).length, 1);
});

// ---- PDF metni ve dakika işareti (′) ----

/** Bir ToUnicode akışındaki glif kodu → metin eşlemesi (bfchar ve bfrange); başka akışta boş. */
function toUnicodeEslemesi(metin: string): Map<number, string> {
  const sonuc = new Map<number, string>();
  const utf16 = (hex: string): string => Buffer.from(hex, 'hex').swap16().toString('utf16le');
  for (const b of metin.matchAll(/beginbfchar([\s\S]*?)endbfchar/g)) {
    for (const [, kod, hedef] of (b[1] ?? '').matchAll(/<([0-9A-Fa-f]+)>\s*<([0-9A-Fa-f]+)>/g)) {
      sonuc.set(parseInt(kod as string, 16), utf16(hedef as string));
    }
  }
  for (const b of metin.matchAll(/beginbfrange([\s\S]*?)endbfrange/g)) {
    for (const [, ilk, son, tek, dizi] of (b[1] ?? '').matchAll(
      /<([0-9A-Fa-f]+)>\s*<([0-9A-Fa-f]+)>\s*(?:<([0-9A-Fa-f]+)>|\[([^\]]*)\])/g)) {
      const bas = parseInt(ilk as string, 16);
      if (dizi !== undefined) {
        [...dizi.matchAll(/<([0-9A-Fa-f]+)>/g)].forEach(([, h], i) => sonuc.set(bas + i, utf16(h as string)));
        continue;
      }
      const taban = utf16(tek as string);
      const sonKod = taban.codePointAt(taban.length - 1) ?? 0;
      for (let i = 0; i <= parseInt(son as string, 16) - bas; i++) {
        sonuc.set(bas + i, taban.slice(0, -1) + String.fromCodePoint(sonKod + i));
      }
    }
  }
  return sonuc;
}

/** PDF'in bütün ToUnicode eşlemelerindeki karakterler. */
function toUnicodeKarakterleri(pdf: Buffer): Set<string> {
  const sonuc = new Set<string>();
  for (const m of pdf.toString('latin1').matchAll(/(?<!end)stream\r?\n/g)) {
    for (const metin of toUnicodeEslemesi(pdfAkisi(pdf, m.index)).values()) for (const k of metin) sonuc.add(k);
  }
  return sonuc;
}

/** PDF'in `sayfa`. sayfasındaki metin (dizilen parçalar boşlukla birleşik; Typst'in yazdığı yapıya göre). */
function pdfSayfaMetni(pdf: Buffer, sayfa: number): string {
  const ham = pdf.toString('latin1');
  const nesneYeri = (no: string): number => {
    const m = new RegExp(`(?:^|\\n)${no} 0 obj\\b`).exec(ham);
    assert.ok(m, `PDF nesnesi yok: ${no}`);
    return m.index;
  };
  const nesne = (no: string): string => ham.slice(nesneYeri(no), ham.indexOf('endobj', nesneYeri(no)));
  const al = (metin: string, desen: RegExp): string => {
    const deger = desen.exec(metin)?.[1];
    assert.ok(deger !== undefined, `PDF'te bulunamadı: ${desen}`);
    return deger;
  };
  const sayfaNolari = [...al(ham, /\/Type\s*\/Pages\b[^>]*?\/Kids\s*\[([^\]]*)\]/).matchAll(/(\d+) 0 R/g)].map((m) => m[1] as string);
  const s = nesne(sayfaNolari[sayfa - 1] as string);
  const kaynak = nesne(al(s, /\/Resources (\d+) 0 R/));
  const yazilar = new Map([...al(kaynak, /\/Font\s*<<([^>]*)>>/).matchAll(/\/(\w+) (\d+) 0 R/g)].map(([, ad, no]) =>
    [ad, toUnicodeEslemesi(pdfAkisi(pdf, nesneYeri(al(nesne(no as string), /\/ToUnicode (\d+) 0 R/))))] as const));
  const KACIS: Record<string, string> = { n: '\n', r: '\r', t: '\t', b: '\b', f: '\f' };
  const parcalar: string[] = [];
  let esleme = new Map<number, string>();
  let bayt = '';
  const icerik = pdfAkisi(pdf, nesneYeri(al(s, /\/Contents (\d+) 0 R/)));
  // Yazı tipi seçimi (/f1 8 Tf) ve dizilen metin ([(…)-7.8(…)]TJ): kodlar iki baytlıktır. Dizgide eşli
  // ayraçlar kaçışsız yazılabilir; bu yüzden dizgi karakter karakter okunur.
  for (let i = 0; i < icerik.length; i++) {
    const yazi = icerik[i] === '/' ? /^\/(\w+) [\d.]+ Tf/.exec(icerik.slice(i, i + 40)) : null;
    if (yazi) {
      esleme = yazilar.get(yazi[1] as string) ?? new Map();
    } else if (icerik[i] === '(') {
      for (let derinlik = 1; ; ) {
        const k = icerik[++i] as string;
        if (k === '(') derinlik++;
        if (k === ')' && --derinlik === 0) break;
        if (k !== '\\') {
          bayt += k;
          continue;
        }
        const sekizli = /^[0-7]{1,3}/.exec(icerik.slice(i + 1, i + 4))?.[0];
        bayt += sekizli ? String.fromCharCode(parseInt(sekizli, 8)) : (KACIS[icerik[i + 1] as string] ?? icerik[i + 1]);
        i += sekizli?.length ?? 1;
      }
    } else if (icerik.startsWith('TJ', i)) {
      let cikan = '';
      for (let k = 0; k + 1 < bayt.length; k += 2) cikan += esleme.get(bayt.charCodeAt(k) * 256 + bayt.charCodeAt(k + 1)) ?? '';
      parcalar.push(cikan);
      bayt = '';
    }
  }
  return parcalar.join(' ').replace(/\s+/g, ' ');
}

test('kunye_lisans: künyede telif ve lisans cümlesi PDF metninde geçer, yazı tiplerinin OFL satırı kalır', () => {
  const metin = pdfSayfaMetni(pdfDerle(cevir('## 1. A\n\nx\n')), 2);
  assert.ok(metin.includes('SIL Open Font License 1.1'), metin);
  assert.ok(metin.includes('© 2026 Kubilay Erişlik. Bu kılavuz CC BY 4.0 lisansıyla paylaşılmıştır. Equiset MIT lisanslıdır.'), metin);
});

test('lisans_dosyalari: kökte MIT, docs/ altında CC BY 4.0 metni; README ikisine ve OFL dosyasına bağlantı verir', () => {
  const oku = (yol: string): string => readFileSync(path.join(DEPO_KOKU, yol), 'utf8');
  assert.match(oku('LICENSE'), /^MIT License\n\nCopyright \(c\) 2026 Kubilay Erişlik\n/);
  // creativecommons.org'daki resmî metin, bayt bayt.
  assert.equal(createHash('sha256').update(readFileSync(path.join(DOCS, 'LICENSE'))).digest('hex'),
    '9ba9550ad48438d0836ddab3da480b3b69ffa0aac7b7878b5a0039e7ab429411');
  // v0.4.0 README'si iki dilli: Türkçe bölümün "### Lisanslar" alt başlığı.
  const bolum = /\n### Lisanslar\n([\s\S]*?)(?=\n##+ |$)/.exec(oku('README.md'))?.[1] ?? '';
  for (const yol of ['LICENSE', 'docs/LICENSE', 'docs/kullanim-kilavuzu/yazitipleri/OFL.txt']) {
    assert.ok(bolum.includes(`](${yol})`), `README Lisans bölümünde bağlantı yok: ${yol}`);
    oku(yol);
  }
  assert.ok(bolum.includes('© 2026 Kubilay Erişlik'), bolum);
});

test('pdf_dakika_isareti_yok: gerçek kılavuzun PDF\'inde ′ (U+2032) yok; kuralsız 10\'dan yakalanır', () => {
  const gercek = toUnicodeKarakterleri(pdfDerle(mdTypst(readFileSync(path.join(DOCS, 'kullanim-kilavuzu.md'), 'utf8'), SECENEK)));
  // Okuyucu gerçekten karakter buluyor: Türkçe harfler ve tipografik kesme eşlemelerde var.
  for (const k of ['ğ', 'İ', '’', '0']) assert.ok(gercek.has(k), `${k} PDF eşlemelerinde bulunamadı`);
  assert.equal(gercek.has('′'), false, 'PDF\'te dakika işareti (U+2032) var');
  // Olumsuz denetim: çeviricinin kuralından geçmeyen 10'dan, Typst'te ′ olur ve yakalanır.
  const kuralsiz = '#import "/web/kilavuz/sablon/kilavuz.typ": *\n#show: kilavuz\n';
  assert.equal(toUnicodeKarakterleri(pdfDerle(`${kuralsiz}10'dan fazla.\n`)).has('′'), true, 'denetim ′ işaretini görmüyor');
  assert.equal(toUnicodeKarakterleri(pdfDerle(cevir("## 1. A\n\n10'dan fazla.\n"))).has('′'), false);
});

test('ekler_acilisi: Ekler sayfasında "KISIM" yazmaz, PDF yer imi "Ekler"; diğer kısımlar değişmez', () => {
  const typ = cevir('## 1. Bir\n\nx\n\n## 9. Sorular\n\ny\n');
  const yerImleri = derle<string[]>(typ, '', 'query(heading.where(level: 1)).map(h => h.body.text)');
  assert.deepEqual(yerImleri, ['Kısım I. Başlarken', 'Ekler']);
  const ustler = derle<string[]>(typ, '#show "KISIM": it => [#metadata(it.text) <ust>#it]', 'query(<ust>).map(m => m.value)');
  assert.deepEqual(ustler, ['KISIM'], 'yalnızca Kısım I sayfasında');
});

test('yontem_etiketi_yok: sürüm etiketi bu kopyada yoksa ileti etiketi ve git fetch komutunu yazar', () => {
  const md = '## 4. B\n\n[docs/kilavuz.md](kilavuz.md#x)\n';
  assert.throws(
    () => mdTypst(md, { ...SECENEK, surum: '9.9.9' }),
    (h: Error) => /v9\.9\.9 etiketi/.test(h.message) && h.message.includes('git fetch --no-tags origin "refs/tags/v9.9.9:refs/tags/v9.9.9"'),
  );
});

// ---- İngilizce kılavuz (Görev 16) ----
// Yöntem kılavuzu docs/guide.md, sürümün etiketinden; etiket yoksa ve sürüm web/package.json'ın -dev'siz hâliyse
// çalışma ağacından (etiket.ts).

const SECENEK_EN = { docsDizini: DOCS, surum: KILAVUZ_SURUMU, depoKoku: DEPO_KOKU, dil: 'en' as const, uyar: sessiz };
const cevirEn = (md: string): string => mdTypst(md, SECENEK_EN);
const gercekEn = (): string => cevirEn(readFileSync(path.join(DOCS, 'user-guide.md'), 'utf8'));

test('en_gonderme_bicimleri: "see 4.2", "see 4.2 and 4.3", "see Section 2" bağlanır; sıradan "see" gönderme değildir', () => {
  const md = '## 1. A\n\nx\n\n## 2. B\n\n### 2.1 C\n\nGo on (see 2.1 and 2.2), see Section 1. You will see the result.\n\n### 2.2 D\n\ny\n';
  const typ = cevirEn(md);
  assert.ok(typ.includes('#bkz(label("bolum-2.1"))[see~2\\.1];'), typ);
  assert.ok(typ.includes(' and #bkz(label("bolum-2.2"))[2\\.2];'), typ);
  assert.ok(typ.includes('#bkz(label("bolum-1"))[see~Section~1];'), typ);
  assert.ok(typ.includes('You will see the result.'), typ);
  assert.throws(() => cevirEn('## 1. A\n\nsee 9.9\n'), /gönderilen bölüm yok/);
  assert.throws(() => cevirEn('## 1. A\n\nsee Section 1 and Section 2\n'), /tanınmayan gönderme/);
});

test('en_sablon_etiketleri: İngilizce gövde dilini söyler; şablon etiketleri İngilizce, Türkçe gövde Türkçe', () => {
  const md = '## 1. A\n\n> [!TIP]\n> x\n\n## 9. Questions\n\n**Q?** A.\n';
  const typ = cevirEn(md);
  assert.match(typ.split('\n')[1] ?? '', /^#show: kilavuz\.with\(tarih: datetime\(year: 2026, month: 12, day: 31\), dil: "en"\)$/);
  assert.ok(typ.includes(`#kapak("${KILAVUZ_SURUMU}", "December 2026")`), typ);
  assert.ok(typ.includes('#kisim("App.", "Appendices", none)'), typ);
  const yerImleri = derle<string[]>(typ, '', 'query(heading.where(level: 1)).map(h => h.body.text)');
  assert.deepEqual(yerImleri, ['Part I. Getting started', 'Appendices']);
  const ustler = derle<string[]>(typ, '#show regex("TIP|İPUCU|CONTENTS|İÇİNDEKİLER|Contents"): it => [#metadata(it.text) <ust>#it]',
    'query(<ust>).map(m => m.value)');
  assert.deepEqual(ustler, ['Contents', 'TIP']);
  // Bilinmeyen dil derlemeyi durdurur (şablon, `--input dil=…`).
  assert.throws(() => derle(typ.replace(', dil: "en"', ', dil: "xx"')), /bilinmeyen dil: xx/);
});

test('en_gercek_kilavuz_derlenir: docs/user-guide.md çevrilip derlenir; 21 görsel', () => {
  const typ = gercekEn();
  assert.equal([...typ.matchAll(/^#sekil\(/gm)].length, 21);
  derle(typ);
});

test('en_elle_secilen_genislikler: Figure 5.2 (%90) ve 6.1 (%91) içindeki 14 px yazı en az 6 punto basılır', () => {
  const typ = gercekEn();
  for (const [dosya, no, oran] of [['gruplar-gelismis', '5.2', 90], ['sonuc-karti', '6.1', 91]] as const) {
    assert.ok(typ.includes(`${dosya}.png", "${no}", `), `Figure ${no} ${dosya} değil`);
    assert.equal(new RegExp(`${dosya}\\.png", "[^"]+", "[^"]+", genis: (\\d+)%,`).exec(typ)?.[1], String(oran));
    const cssGenislik = readFileSync(path.join(DOCS, 'user-guide', 'images', `${dosya}.png`)).readUInt32BE(16) / 2;
    const punto = (14 / cssGenislik) * ((oran / 100) * 156 * (72 / 25.4) - 14);
    assert.ok(punto >= 6, `Figure ${no}: 14 px yazı ${punto} punto (görsel ${cssGenislik} css px)`);
  }
});

test('en_gercek_yapisik_giris: en çok iki satırlık girişi olan her görsel, girişi ve başlığıyla aynı sayfada', () => {
  yapisikGirisDenetle(gercekEn(), []);
});

test('en_gercek_bosluklar: İngilizce kılavuzda bölüm içinde üçte birden büyük boşluk yok', () => {
  const b = bosluklar(gercekEn());
  assert.ok(b.length > 20, `ölçülen sayfa: ${b.length}`);
  boslukDenetle(b);
});

test('en_gercek_gondermeler: her gönderme hedefinin gerçek sayfasını basar', () => {
  const g = gondermeSayfalari(gercekEn());
  assert.equal(g.length, 33);
  for (const x of g) assert.equal(x.basilan, x.hedef, JSON.stringify(x));
  assert.equal(g.filter((x) => x.etiket.startsWith('capa-')).length, 20);
  assert.equal(g.filter((x) => x.etiket.startsWith('konu-')).length, 1);
});

test('en_pdf_dakika_isareti_yok: İngilizce kılavuzun PDF\'inde ′ (U+2032) yok', () => {
  const k = toUnicodeKarakterleri(pdfDerle(gercekEn()));
  for (const c of ['’', '0', 'F']) assert.ok(k.has(c), `${c} PDF eşlemelerinde bulunamadı`);
  assert.equal(k.has('′'), false);
});
