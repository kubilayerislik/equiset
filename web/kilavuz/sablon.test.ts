// Typst şablonu (web/kilavuz/sablon/kilavuz.typ) ve Typst kurulumu denetimleri.
// Typst kurulu değilse bu testler atlanmaz; README'deki kurulum bölümünü gösteren bir iletiyle düşer.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { DEPO_KOKU } from './html.ts';
import {
  SABLON,
  TYPST_SURUMU,
  kararsizlikIletisi,
  sekilBaskiGenisligi,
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
  assert.match(satirlar[0]?.s ?? '', /^#let buyuk\(s, dil: "tr"\) = upper\(/);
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
        '#kunye("KPKUNYE", "KPKUNYE", "KPKUNYE", "https://example.org", "https://example.org/y", "KPKUNYE")',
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
        '#sozluk((("KPTERIM", "KPTANIM"),))',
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
      'NOT', 'KPALT', 'KPSSS', 'KPSORU', 'KPTERIM', 'KPTANIM', 'KPGIRIS', 'KPHIZLI', 'KPTABLO', 'KPTABLOB'];
    const acik = ['ACPARAGRAF', 'ACMADDE', 'ACISARETLI', 'ACKUTU', 'ACCEVAP', 'ACSAYFA',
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

/** `satirlar`ı geçici bir belgede derleyip `<prob>` metadata değerlerini döndürür. */
function problar(ad: string, satirlar: string[]): { ad: string; deger: string }[] {
  const ust = path.join(DEPO_KOKU, 'web', 'dist-kilavuz');
  mkdirSync(ust, { recursive: true });
  const dizin = mkdtempSync(path.join(ust, 'sablon-test-'));
  try {
    const giris = path.join(dizin, `${ad}.typ`);
    writeFileSync(giris, satirlar.join('\n'));
    return typstSorgula(giris, '<prob>') as { ad: string; deger: string }[];
  } finally {
    rmSync(dizin, { recursive: true, force: true });
  }
}

test('sozluk_sola_yasli: sözlük tanımları iki yana yaslanmaz ve hecelenmez; gövde yaslanır', () => {
  const sonuc = problar('sozluk', [
    '#import "/web/kilavuz/sablon/kilavuz.typ": *',
    '#show regex("(KP|AC)[A-Z]+"): it => context [#metadata((ad: it.text, deger: repr((par.justify, text.hyphenate)))) <prob>]',
    '#show: kilavuz',
    '#bolum(1, "Baslik")',
    'ACGOVDE gövde.',
    '',
    '#sozluk((("Terim", "KPTANIM tanım"), ("İkinci", [KPICERIK #strong[kalın] tanım])))',
    '',
  ]);
  const bul = (ad: string): string[] => sonuc.filter((p) => p.ad === ad).map((p) => p.deger);
  assert.deepEqual(bul('ACGOVDE'), ['(true, true)']);
  assert.deepEqual(bul('KPTANIM'), ['(false, false)']);
  assert.deepEqual(bul('KPICERIK'), ['(false, false)']);
});

test('kisim_tanitim_kesme: kısım tanıtımında düz kesme işareti tipografik kesmeye döner', () => {
  const sonuc = problar('kesme', [
    '#import "/web/kilavuz/sablon/kilavuz.typ": *',
    '#show regex("Equiset.in"): it => [#metadata((ad: "kesme", deger: it.text)) <prob>#it]',
    '#show: kilavuz',
    '#kisim("I", "Başlarken", "Equiset\'in ne yaptığı.")',
    '',
  ]);
  assert.deepEqual(sonuc.map((p) => p.deger), ['Equiset’in']);
});

test('durulmayan_yerlesim_hata: Typst\'in "did not converge" uyarısı derlemeyi durdurur', () => {
  assert.throws(() => problar('durulmaz', [
    '#context { let n = query(<prob>).len(); for i in range(n + 1) [#metadata((ad: "a", deger: str(i))) <prob>] }',
    '',
  ]), (h: Error) => {
    // Şekil yok: yer bir şekle indirilemez; ileti bunu söyler, Typst'in uyarısı sonda kalır.
    assert.match(h.message, /^Sayfa düzeni kararlı değil/);
    assert.match(h.message, /Yer: tek bir yere indirilemedi/);
    assert.match(h.message, /Typst'in özgün uyarısı:\nwarning: document did not converge within five attempts/);
    return true;
  });
});

// ---- "Sayfa düzeni kararlı değil" iletisi (spec §9) ----
// Her bölüm: bölüm açılışı, 60 sözcüklük paragraf, üç satırdan uzun girişli bir şekil ve ardından metin.
// Yinelenebilir kararsız örnek ('salinim'): şeklin önündeki bir `#context`, şeklin kendi kararını okur; şekil
// yerinde kalmışsa 120 sözcük ekler (kart artık sığmaz, altta üçte birden büyük boşluk kalır, şekil kayar),
// kaymışsa eklemez (kart sığar, yerinde kalır)… Kararsızlığın kaynağı şeklin kararıdır: şekil sabitlenince belge
// durulur. (Eski örnek %91 genişlikti; kartın üst aralığı iki kez sayıldığı için kararsızdı, artık kararlı:
// kart_boyu_ust_aralik.) %60'ta, `#context` olmadan, kart rahatça sığar ve belge durulur.

const SOZCUKLER = 'dolgu sözcük metin satır deneme yerleşim sayfa paragraf'.split(' ');
const sozcukler = (n: number): string => Array.from({ length: n }, (_, i) => SOZCUKLER[i % SOZCUKLER.length]).join(' ') + '.';
const KARARSIZ = 'salinim';
const KARARLI = 60;

/** Her bölüm için şeklin genişliği (%) ya da kararsız örnek; bölümler 1'den numaralanır. */
function bolumluBelge(bolumler: (number | typeof KARARSIZ)[]): string[] {
  return [
    '#import "/web/kilavuz/sablon/kilavuz.typ": *',
    '#show: kilavuz',
    ...bolumler.flatMap((b, i) => {
      const no = `${i + 1}.1`;
      const salinim = b === KARARSIZ
        ? [`#context if query(<sekil-kayan>).filter(m => m.value == "${no}").len() == 0 [${sozcukler(120)}] else []`, '']
        : [];
      return [
        `#bolum(${i + 1}, "Bölüm adı ${i + 1}")`, '', sozcukler(60), '', ...salinim,
        `#sekil("/docs/kullanim-kilavuzu/gorseller/dosya-ekrani.png", "${no}", "Ekran", genis: ${b === KARARSIZ ? 70 : b}%, giris: [${sozcukler(60)}])`,
        '', sozcukler(80), '',
      ];
    }),
  ];
}

/** Belgeyi derler; Typst durulmazsa iletiyi döndürür, durulursa `undefined`. */
function derlemeIletisi(ad: string, satirlar: string[], kaynak?: string): string | undefined {
  const ust = path.join(DEPO_KOKU, 'web', 'dist-kilavuz');
  mkdirSync(ust, { recursive: true });
  const dizin = mkdtempSync(path.join(ust, 'sablon-test-'));
  try {
    const giris = path.join(dizin, `${ad}.typ`);
    writeFileSync(giris, satirlar.join('\n'));
    typstDerle(giris, path.join(dizin, `${ad}.pdf`), kaynak);
    return undefined;
  } catch (hata: unknown) {
    return hata instanceof Error ? hata.message : String(hata);
  } finally {
    rmSync(dizin, { recursive: true, force: true });
  }
}

/** İletinin "Yer:" satırı. */
const yerSatiri = (ileti: string): string => /^Yer: .*$/m.exec(ileti)?.[0] ?? '';

test('kararsiz_yerlesim_yeri: ileti kararsız şeklin bölümünü, sayfasını, yapılacak işi ve Typst\'in uyarısını verir', () => {
  const ileti = derlemeIletisi('kararsiz2', bolumluBelge([KARARLI, KARARSIZ, KARARLI]), 'docs/deneme-kilavuz.md');
  assert.ok(ileti !== undefined, 'kararsız örnek durulmamalıydı');
  assert.match(ileti, /^Sayfa düzeni kararlı değil/);
  assert.equal(yerSatiri(ileti), 'Yer: Bölüm 2 "Bölüm adı 2", s. 2, Şekil 2.1.');
  assert.match(ileti, /^Yer: .*\nSayfa numarası son denemedekidir/m);
  // Kaynak, pdf.ts'e verilen Markdown'dur; yapılacak iş satır sayısının değişmesini ister.
  assert.match(
    ileti,
    /^Yapılacak: docs\/deneme-kilavuz\.md'de şeklin \(Şekil 2\.1\) hemen önündeki paragrafı, satır sayısı en az bir değişecek kadar kısaltın ya da uzatın; olmazsa görselin genişliğini değiştirin/m,
  );
  assert.doesNotMatch(ileti, /kullanim-kilavuzu\.md/);
  // Typst'in özgün uyarısı iletinin sonunda, değişmeden.
  const bas = ileti.indexOf("Typst'in özgün uyarısı:\n");
  assert.ok(bas > 0, 'Typst\'in uyarısı yok');
  assert.match(ileti.slice(bas), /^Typst'in özgün uyarısı:\nwarning: document did not converge within five attempts/);
  assert.ok(ileti.indexOf('Yer:') < bas && ileti.indexOf('Yapılacak:') < bas);
});

test('kararsiz_yerlesim_yeri_tasinir: kararsızlık başka bölüme taşınınca iletideki yer de değişir', () => {
  const ileti = derlemeIletisi('kararsiz3', bolumluBelge([KARARLI, KARARLI, KARARSIZ]));
  assert.ok(ileti !== undefined, 'kararsız örnek durulmamalıydı');
  assert.equal(yerSatiri(ileti), 'Yer: Bölüm 3 "Bölüm adı 3", s. 3, Şekil 3.1.');
});

test('kararsiz_yerlesim_aralik: iki ayrı yerde kararsızlık tek yere indirilemez; ileti en dar aralığı verir', () => {
  const ileti = derlemeIletisi('kararsiz13', bolumluBelge([KARARSIZ, KARARLI, KARARSIZ, KARARLI]));
  assert.ok(ileti !== undefined, 'kararsız örnek durulmamalıydı');
  // Sayfalar son yerleşimdendir: orada Şekil 1.1 kaymış, 1. bölüm iki sayfa sürmüştür; 3. bölüm s. 4'te açılır.
  assert.equal(
    yerSatiri(ileti),
    'Yer: tek bir yere indirilemedi; bulunan en dar aralık (bir aralıktır): Bölüm 1 "Bölüm adı 1", s. 1, Şekil 1.1 ile Bölüm 3 "Bölüm adı 3", s. 4, Şekil 3.1 arası.',
  );
  assert.match(ileti, /Bu aralıkta 2 şeklin .*: Şekil 1\.1, Şekil 3\.1\./);
});

test('kararsiz_yerlesim_sekilsiz: şekil kararı değişmiyorsa aralık Typst\'in uyarısındaki sayfalardan, bölümüyle verilir', () => {
  const uyari = [
    'warning: document did not converge within five attempts',
    '',
    'warning: page number of the metadata did not stabilize',
    '    = hint: the following page numbers were observed:',
    '      - run 1: page 1',
    '      - run 4: page 9',
    '      - run 5: page 10',
    '      - final: page 9',
    '      - final: page 12 at (91pt, 300pt)',
    '',
  ].join('\n');
  const ileti = kararsizlikIletisi({
    sekiller: [{ no: '3.1', kayar: false, degisti: false, sayfa: 6, pdf: 9, bolum: { no: '3', ad: 'Dosya' } }],
    bolumler: [{ no: '3', ad: 'Dosya', sayfa: 6, pdf: 9 }, { no: 'A', ad: 'SSS', sayfa: 8, pdf: 11 }],
  }, uyari);
  assert.equal(
    yerSatiri(ileti),
    "Yer: tek bir yere indirilemedi; hiçbir şeklin yerleşim kararı değişmiyor. Typst'in uyarısında değişen değerlere göre en dar aralık (bir aralıktır): s. 6 (Bölüm 3 \"Dosya\") ile s. 9 (Ek A \"SSS\") arası.",
  );
  assert.ok(ileti.endsWith(`Typst'in özgün uyarısı:\n${uyari}`));
});

/**
 * Şekilden gelmeyen kararsızlık (gözden geçirmenin örneği): 1. bölümde bir `#context`, sonraki bir etiket eşiğin
 * üstündeyse 40 sözcük ekler; ekleyince etiket aşağı iner ve sözcükler kalkar, etiket yukarı çıkar… Ardındaki
 * %78'lik şeklin kararı da bu yüzden gidip gelir, ama kararsızlığın kaynağı yalnız şekil değildir: şekil sabitlense
 * de belge durulmaz. (Kartın üst aralığı bir kez sayıldığından beri şeklin kararı bu salınımla yalnızca %76–80
 * arasında değişir; dışında ileti "hiçbir şeklin yerleşim kararı değişmiyor" der.)
 */
function salinimliBelge(): string[] {
  return [
    '#import "/web/kilavuz/sablon/kilavuz.typ": *',
    '#show: kilavuz',
    '#bolum(1, "Bölüm adı 1")', '', sozcukler(60), '',
    `#context { let p = query(<hedef>).first().location().position().y; if p < 330pt { [${sozcukler(40)}] } else { [] } }`,
    '', sozcukler(20), '', '#metadata(0) <hedef>', '', '.', '',
    `#sekil("/docs/kullanim-kilavuzu/gorseller/dosya-ekrani.png", "1.1", "Ekran", genis: 78%, giris: [${sozcukler(60)}])`,
    '', sozcukler(200), '',
  ];
}

test('kararsiz_yerlesim_dogrulanir: şekil sabitlenince de durulmuyorsa tek yer söylenmez, aralık verilir', () => {
  const ileti = derlemeIletisi('salinim', salinimliBelge());
  assert.ok(ileti !== undefined, 'salınımlı örnek durulmamalıydı');
  assert.equal(
    yerSatiri(ileti),
    'Yer: tek bir yere indirilemedi; Şekil 1.1 sabitlenince de yerleşim durulmuyor, kararsızlık başka bir öğeden de geliyor. ' +
      'Bulunan en dar aralık (bir aralıktır): s. 1 (Bölüm 1 "Bölüm adı 1").',
  );
});

test('durulmayan_pdf_kalmaz: durulmayan derleme çıktıyı yazmaz; önceki iyi PDF yerinde kalır, geçici dosya kalmaz', () => {
  const ust = path.join(DEPO_KOKU, 'web', 'dist-kilavuz');
  mkdirSync(ust, { recursive: true });
  const dizin = mkdtempSync(path.join(ust, 'sablon-test-'));
  try {
    const giris = path.join(dizin, 'k.typ');
    writeFileSync(giris, bolumluBelge([KARARSIZ]).join('\n'));
    const yeni = path.join(dizin, 'yeni.pdf');
    const eski = path.join(dizin, 'eski.pdf');
    writeFileSync(eski, 'önceki iyi PDF');
    assert.throws(() => typstDerle(giris, yeni), /Sayfa düzeni kararlı değil/);
    assert.throws(() => typstDerle(giris, eski), /Sayfa düzeni kararlı değil/);
    assert.ok(readFileSync(eski, 'utf8') === 'önceki iyi PDF', 'önceki PDF değişti');
    assert.deepEqual(readdirSync(dizin).sort(), ['eski.pdf', 'k.typ']);
    // Durulan belge aynı yola yazılır.
    writeFileSync(giris, bolumluBelge([KARARLI]).join('\n'));
    typstDerle(giris, eski);
    assert.equal(readFileSync(eski).subarray(0, 5).toString('latin1'), '%PDF-');
    assert.deepEqual(readdirSync(dizin).sort(), ['eski.pdf', 'k.typ']);
  } finally {
    rmSync(dizin, { recursive: true, force: true });
  }
});

/**
 * Kartın üst aralığı (1,2em) bir kez sayılır: şeklin önündeki işaret her durumda aralığın altındadır. Eskiden
 * `kart-boyu` işaret aralığın altındayken de 1,2em ekliyordu; kartın sayfanın kalanına sığıp sığmadığı yerinde
 * kalınca başka, kayınca başka ölçülüyordu ve aradaki 13 puntoluk pencerede yerleşim gidip geliyordu (ör. %91).
 * Şeklin genişliği taranır: her belge durulur ve yerinde kalan kart metin alanının altını aşmaz.
 */
test('kart_boyu_ust_aralik: kartın üst aralığı bir kez sayılır; genişlik taranınca her belge durulur', () => {
  const kararsiz: number[] = [];
  for (let g = 80; g <= 100; g++) {
    if (derlemeIletisi(`tarama${g}`, bolumluBelge([g])) !== undefined) kararsiz.push(g);
  }
  assert.deepEqual(kararsiz, [], `durulmayan genişlikler (%): ${kararsiz.join(', ')}`);
});

test('kararli_belge_iletisiz: aynı belge kararlı genişliklerle hatasız derlenir', () => {
  assert.equal(derlemeIletisi('kararli', bolumluBelge([KARARLI, KARARLI, KARARLI])), undefined);
});

test('sekil_gorsel_genisligi: hesaplanan baskı genişliği, görselin şekil kartında dizildiği genişliktir', () => {
  const genisler = ['true', 'false', '90%', '52%'];
  const sonuc = problar('genislik', [
    '#import "/web/kilavuz/sablon/kilavuz.typ": *',
    '#show image: it => layout(s => [#metadata((ad: "gorsel", deger: repr(s.width.pt()))) <prob>#it])',
    '#show: kilavuz',
    ...genisler.map((g) =>
      `#_sekil-karti("/docs/kullanim-kilavuzu/gorseller/varyant-tur-once.png", "1.1", "A", ${g}, false, none)`),
    '',
  ]).map((p) => Number(p.deger));
  assert.equal(sonuc.length, genisler.length);
  genisler.forEach((g, i) => {
    const beklenen = sekilBaskiGenisligi(g);
    assert.ok(Math.abs((sonuc[i] as number) - beklenen) < 0.01, `genis: ${g}: dizilen ${sonuc[i]} pt, hesaplanan ${beklenen} pt`);
  });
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
        // İngilizcede düz büyük harf (Görev 16): "Tip" → "TIP", "TİP" değil.
        '#assert(buyuk("tip", dil: "en") == "TIP")',
        '#assert(ilk-buyuk("in each group", dil: "en") == "In each group")',
        '',
      ].join('\n'),
    );
    typstDerle(giris, path.join(dizin, 'buyuk.pdf'));
  } finally {
    rmSync(dizin, { recursive: true, force: true });
  }
});
