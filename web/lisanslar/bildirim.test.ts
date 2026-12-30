// Bildirim üreticisinin kuralları (tasarım §12), uydurma paketlerle.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { betikDizesi, bildirimUret, lisansSec, type Bilesen, type ElleKayit } from './bildirim.ts';
import { en } from '../src/metin/en.ts';
import { tr } from '../src/metin/tr.ts';

const MIT_GOVDE = `Permission is hereby granted, free of charge, to any person obtaining a copy
of this software, to deal in the Software without restriction.

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND.`;
const mit = (telif: string) => `MIT License\n\n${telif}\n\n${MIT_GOVDE}\n`;
const APACHE = `                                 Apache License
                           Version 2.0, January 2004

   TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

   1. Definitions.

   Copyright [yyyy] [name of copyright owner]
`;
const BSD3 = `Copyright © Örnek Kurul.

Redistribution and use in source and binary forms are permitted.

Neither the name of the copyright holder may be used to endorse products.
`;

const paket = (ad: string, ek: Partial<Bilesen> = {}): Bilesen => ({
  ad,
  surum: '1.0.0',
  kaynak: 'npm',
  beyan: 'MIT',
  dosyalar: [{ ad: 'LICENSE', metin: mit(`Copyright (c) 2020 ${ad} yazarları`) }],
  ...ek,
});
const uret = (bilesenler: Bilesen[], elle: ElleKayit[] = []) => bildirimUret(bilesenler, elle, '9.9.9');
const kez = (metin: string, parca: string) => metin.split(parca).length - 1;

test('lisans dosyası olmayan paket üretimi adıyla durdurur', () => {
  assert.throws(() => uret([paket('iyi'), paket('dosyasiz', { dosyalar: [] })]), /dosyasiz 1\.0\.0: MIT metnini taşıyan dosya yok/);
  // Dosya var ama beyan edilen lisansın metni değil.
  assert.throws(() => uret([paket('yanlis', { dosyalar: [{ ad: 'LICENSE', metin: APACHE }] })]), /yanlis 1\.0\.0: MIT metnini/);
});

test('izinli listede olmayan ya da beyan edilmeyen lisans üretimi paketin adıyla durdurur', () => {
  assert.throws(() => uret([paket('kopyasol', { beyan: 'GPL-3.0-only' })]), /kopyasol 1\.0\.0: .*izinli listede değil: GPL-3\.0-only/);
  assert.throws(() => uret([paket('birlikte', { beyan: 'MIT AND GPL-3.0-only' })]), /birlikte 1\.0\.0: .*izinli listede değil/);
  assert.throws(() => uret([paket('beyansiz', { beyan: null })]), /beyansiz 1\.0\.0: lisans beyanı yok/);
  assert.throws(() => uret([paket('bozuk', { beyan: 'MIT OR' })]), /bozuk 1\.0\.0: lisans ifadesi çözülemedi/);
});

test('bütün sorunlar tek iletide yazılır', () => {
  assert.throws(
    () => uret([paket('bir', { dosyalar: [] }), paket('iki', { beyan: 'SSPL-1.0' })]),
    (h: Error) => h.message.includes('bir 1.0.0') && h.message.includes('iki 1.0.0'),
  );
});

test('lisans ifadesinden uyulacak lisanslar seçilir', () => {
  const ornekler: [string, string[]][] = [
    ['Zlib', ['Zlib']],
    ['Apache-2.0 / MIT', ['MIT']],
    ['MIT/Apache-2.0', ['MIT']],
    ['Unlicense OR MIT', ['MIT']],
    ['CC0-1.0 OR MIT-0 OR Apache-2.0', ['MIT-0']],
    ['(Apache-2.0 OR MIT) AND BSD-3-Clause', ['MIT', 'BSD-3-Clause']],
    // AND, OR'dan önce bağlanır; izinli olmayan seçenek atlanır.
    ['Apache-2.0 OR MIT AND ISC', ['Apache-2.0']],
    ['Zlib AND MIT OR Apache-2.0', ['Zlib', 'MIT']],
    // Her OR kendi içinde seçilir: ayraçtaki MIT de yazılır.
    ['Apache-2.0 WITH LLVM-exception AND (Apache-2.0 OR MIT)', ['Apache-2.0', 'LLVM-exception', 'MIT']],
  ];
  for (const [ifade, beklenen] of ornekler) assert.deepEqual(lisansSec(ifade), beklenen, ifade);
  for (const ifade of ['GPL-3.0-only', 'MIT AND ISC', 'Apache-2.0 WITH Bilinmeyen-exception']) assert.throws(() => lisansSec(ifade), /izinli listede değil/);
  for (const bozuk of ['', 'MIT OR', '(MIT', 'MIT)', 'MIT Zlib', 'AND MIT']) assert.throws(() => lisansSec(bozuk), /çözülemedi/);
});

test('seçenekli lisansta MIT seçilir; birlikte istenen lisansların ikisi de yazılır', () => {
  const iki = paket('secenekli', {
    beyan: 'Apache-2.0 OR MIT',
    dosyalar: [
      { ad: 'LICENSE-APACHE', metin: APACHE },
      { ad: 'LICENSE-MIT', metin: mit('Copyright (c) 2020 A') },
    ],
  });
  const { metin, gruplar } = uret([iki]);
  assert.deepEqual(gruplar.map((g) => g.lisans), ['MIT']);
  // Seçilmeyen seçeneğin metni eklenmez.
  assert.ok(!metin.includes('TERMS AND CONDITIONS'));

  const birlikte = paket('birlikte', {
    beyan: '(Apache-2.0 OR MIT) AND BSD-3-Clause',
    dosyalar: [...iki.dosyalar, { ad: 'LICENSE-WHATWG', metin: BSD3 }],
  });
  const g = uret([birlikte]).gruplar;
  assert.deepEqual(g.map((x) => x.lisans), ['BSD-3-Clause', 'MIT']);
  assert.deepEqual(g[0].bilesenler[0].telif, ['Copyright © Örnek Kurul.']);
});

test('aynı metinli iki paket tek grupta, kendi telif satırlarıyla yer alır', () => {
  const { metin, gruplar } = uret([
    paket('a', { dosyalar: [{ ad: 'LICENSE', metin: mit('Copyright (c) 2014 Ayşe\nCopyright (c) 2017 Ali') }] }),
    // Yalnız satır sonu, satır kırılımı ve boşluk farklı.
    paket('b', { dosyalar: [{ ad: 'LICENSE', metin: `MIT License\r\n\r\nCopyright (c) 2019 Veli\r\n\r\n${MIT_GOVDE.replaceAll('copy\nof', 'copy of').replaceAll('\n', '  \r\n')}` }] }),
  ]);
  assert.equal(gruplar.length, 1);
  assert.deepEqual(gruplar[0].bilesenler.map((b) => b.telif), [['Copyright (c) 2014 Ayşe', 'Copyright (c) 2017 Ali'], ['Copyright (c) 2019 Veli']]);
  assert.equal(kez(metin, 'Permission is hereby granted'), 1);
  for (const t of ['2014 Ayşe', '2017 Ali', '2019 Veli']) assert.equal(kez(metin, t), 1);
  assert.ok(!metin.includes('\r'));
});

test('bir sözcüğü farklı metin ayrı gruptur ve iki metin de eksiksiz yazılır', () => {
  const farkli = mit('Copyright (c) 2020 b').replace('WITHOUT WARRANTY', 'WITHOUT ANY WARRANTY');
  const { metin, gruplar } = uret([paket('a'), paket('b', { dosyalar: [{ ad: 'LICENSE', metin: farkli }] })]);
  assert.equal(gruplar.length, 2);
  assert.ok(metin.includes('WITHOUT WARRANTY OF') && metin.includes('WITHOUT ANY WARRANTY OF'));
  // Başlık farkı da metin farkıdır.
  assert.equal(uret([paket('a'), paket('b', { dosyalar: [{ ad: 'L', metin: mit('Copyright 1 b').replace('MIT License\n\n', '') }] })]).gruplar.length, 2);
});

test('aynı telif satırının iki yazımı tek satır olur; bilgi kaybolmaz', () => {
  const unicode = `UNICODE LICENSE V3\n\nCOPYRIGHT AND PERMISSION NOTICE\n\nCopyright © 1991-2024 Unicode, Inc.\n\nNOTICE TO USER: Carefully read.`;
  const b = paket('std', {
    beyan: 'Unicode-3.0',
    telif: ['Copyright 1991-2024 Unicode, Inc', 'Copyright The Rust Project Developers'],
    dosyalar: [{ ad: 'Unicode-3.0.txt', metin: unicode }],
  });
  assert.deepEqual(uret([b]).gruplar[0].bilesenler[0].telif, ['Copyright The Rust Project Developers', 'Copyright © 1991-2024 Unicode, Inc.']);
  // Yılı ya da adı farklı satır ayrı kalır.
  const farkli = { ...b, telif: ['Copyright 1991-2023 Unicode, Inc'] };
  assert.equal(uret([farkli]).gruplar[0].bilesenler[0].telif.length, 2);
});

test('telif yalnızca metnin başından ayrılır; emin olunamayan satır metinde kalır', () => {
  const ortada = `${MIT_GOVDE}\n\nCopyright (c) 1999 Ek Yazar\n\nEk koşul.`;
  const kirik = `Copyright (c) 2020 Birinci,\nİkinci ve Üçüncü\n\n${MIT_GOVDE}`;
  const { gruplar } = uret([
    paket('ortada', { dosyalar: [{ ad: 'LICENSE', metin: ortada }] }),
    paket('kirik', { dosyalar: [{ ad: 'LICENSE', metin: kirik }] }),
  ]);
  const grup = (ad: string) => gruplar.find((g) => g.bilesenler[0].ad === ad)!;
  assert.deepEqual(grup('ortada').bilesenler[0].telif, []);
  assert.ok(grup('ortada').govde.includes('Copyright (c) 1999 Ek Yazar'));
  assert.ok(grup('kirik').govde.startsWith('Copyright (c) 2020 Birinci,\nİkinci ve Üçüncü'));
});

test('NOTICE, COPYRIGHT ve tanınmayan lisans dosyaları sessizce atılmaz', () => {
  const { metin } = uret([
    paket('apache', {
      beyan: 'Apache-2.0',
      dosyalar: [
        { ad: 'COPYING', metin: APACHE },
        { ad: 'NOTICE', metin: 'Bu ürün Örnek Vakfı yazılımı içerir.' },
        { ad: 'LICENSE-EK', metin: 'Tanınmayan özel koşul.' },
      ],
    }),
    // Beyanda seçenek olarak geçmeyen bilinen bir lisansın metni de eklenir.
    paket('fazladan', { dosyalar: [...paket('fazladan').dosyalar, { ad: 'LICENSE-BSD', metin: BSD3 }] }),
  ]);
  for (const parca of ['NOTICE:', 'Örnek Vakfı', 'LICENSE-EK:', 'Tanınmayan özel koşul.', 'LICENSE-BSD:', 'Neither the name of']) {
    assert.ok(metin.includes(parca), parca);
  }
});

test('aynı lisansı taşıyan iki dosya belirsizdir ve üretimi durdurur', () => {
  const iki = [
    { ad: 'LICENSE', metin: mit('Copyright 1 a') },
    { ad: 'LICENSE-2', metin: mit('Copyright 1 b') },
  ];
  assert.throws(() => uret([paket('cift', { dosyalar: iki })]), /cift 1\.0\.0: MIT metni birden çok dosyada: LICENSE, LICENSE-2/);
});

const kayit = (ek: Partial<ElleKayit>): ElleKayit => ({
  tur: 'eksik',
  ad: 'dosyasiz',
  surum: '1.0.0',
  lisans: 'MIT',
  gerekce: 'Sınama.',
  kaynak: { paket: 'kardes', surum: '1.0.0', dosya: 'LICENSE' },
  ...ek,
});

test('elle kayıt eksik metni kardeş paketten alır; kullanılmayan kayıt üretimi durdurur', () => {
  const dosyasiz = paket('dosyasiz', { dosyalar: [] });
  const { gruplar } = uret([dosyasiz, paket('kardes')], [kayit({})]);
  assert.deepEqual(gruplar[0].bilesenler.map((b) => [b.ad, b.telif]), [
    ['dosyasiz', ['Copyright (c) 2020 kardes yazarları']],
    ['kardes', ['Copyright (c) 2020 kardes yazarları']],
  ]);

  const kullanilmayan = /dosyasiz 1\.0\.0: kullanılmayan elle kayıt/;
  // Paket yok; paketin kendi dosyası var; sürüm değişti.
  assert.throws(() => uret([paket('kardes')], [kayit({})]), kullanilmayan);
  assert.throws(() => uret([paket('dosyasiz'), paket('kardes')], [kayit({})]), kullanilmayan);
  assert.throws(
    () => uret([{ ...dosyasiz, surum: '1.0.1' }, paket('kardes')], [kayit({})]),
    (h: Error) => kullanilmayan.test(h.message) && h.message.includes('dosyasiz 1.0.1: MIT metnini taşıyan dosya yok'),
  );
  // Kaynak yok ya da kaynağın metni o lisans değil.
  assert.throws(() => uret([dosyasiz], [kayit({})]), /dosyasiz 1\.0\.0: elle kaydın kaynağı yok: kardes 1\.0\.0 LICENSE/);
  assert.throws(() => uret([dosyasiz, paket('kardes')], [kayit({ kaynak: { paket: 'kardes', surum: '1.0.0', dosya: 'LICENSE', bas: 'THE SOFTWARE' } })]), /dosyasiz 1\.0\.0: .*MIT metni değil/);
});

test('elle kayıt karışık dosyanın bir bölümünü seçer ve gömülü bileşeni ekler', () => {
  const karisik = `# Kendi lisansı\n${mit('Copyright (c) 2020 Derleyici')}\n# Paketlenmiş araçlar\n${mit('Copyright (c) 2001 Gömülü')}\n---\nÖbür araç`;
  const derleyici = paket('derleyici', { dosyalar: [{ ad: 'LICENSE.md', metin: karisik }] });
  const yer = { paket: 'derleyici', surum: '1.0.0', dosya: 'LICENSE.md' };
  const bolum = kayit({ tur: 'bolum', ad: 'derleyici', kaynak: { ...yer, bas: 'MIT License\n', son: '# Paketlenmiş araçlar' } });
  const gomulu = kayit({ tur: 'gomulu', ad: 'gomulu', surum: null, kaynak: { ...yer, bas: 'MIT License\n\nCopyright (c) 2001', son: '---' } });

  const { metin, gruplar, bilesenSayisi } = uret([derleyici], [bolum, gomulu]);
  assert.equal(bilesenSayisi, 2);
  assert.equal(gruplar.length, 1);
  assert.deepEqual(gruplar[0].bilesenler.map((b) => b.telif), [['Copyright (c) 2020 Derleyici'], ['Copyright (c) 2001 Gömülü']]);
  assert.ok(!metin.includes('Öbür araç') && !metin.includes('# '));

  assert.throws(() => uret([derleyici], [{ ...bolum, kaynak: { ...bolum.kaynak, son: 'YOK' } }]), /derleyici 1\.0\.0: işaret derleyici 1\.0\.0 LICENSE\.md içinde yok: YOK/);
  assert.throws(() => uret([paket('a')], [gomulu]), /gomulu: kullanılmayan elle kayıt/);
});

test('üretim belirlenimcidir: girdi sırası metni değiştirmez', () => {
  const p = [paket('a'), paket('b', { surum: '2.0.0' }), paket('b'), paket('Ç'), paket('z', { kaynak: 'crates.io' }), paket('z')];
  const bir = uret(p).metin;
  assert.equal(uret(p).metin, bir);
  assert.equal(uret([...p].reverse()).metin, bir);
  assert.ok(bir.includes('9.9.9') && bir.endsWith('\n'));
});

test("İngilizce çerçeve: Equiset'in verdiği adlar çevrilir, sıra ve lisans metinleri aynı kalır (Görev 7b)", () => {
  const std = tr.lisansCercevesi;
  const kitaplik = paket(std.rustStd, {
    kaynak: 'Rust',
    dosyalar: [
      { ad: 'LICENSE', metin: mit('Copyright (c) 2020 Rust') },
      { ad: 'EK.txt', metin: mit('Copyright (c) 2001 Ek') },
    ],
  });
  const bolumsuz = paket(std.rustStdBolum(std.yolsuzBolum), { kaynak: 'Rust', dosyalar: [{ ad: 'LICENSE', metin: mit('Copyright (c) 2021 R') }] });
  const gomulu = kayit({
    tur: 'gomulu',
    ad: std.rustStdBolum('library/x'),
    surum: '1.0.0',
    kaynak: { paket: std.rustStd, surum: '1.0.0', dosya: 'EK.txt', bas: 'MIT License' },
  });
  const girdi = [kitaplik, bolumsuz, paket('Çakıl'), paket('zeta')];
  const t = bildirimUret(girdi, [gomulu], '9.9.9');
  const e = bildirimUret(girdi, [gomulu], '9.9.9', en.lisansCercevesi);
  assert.equal(t.metin, bildirimUret(girdi, [gomulu], '9.9.9', tr.lisansCercevesi).metin);
  assert.ok(t.metin.includes(`- ${std.rustStd} 1.0.0 [Rust; MIT]`));
  assert.ok(e.metin.includes('- Rust standard library 1.0.0 [Rust; MIT]'));
  assert.ok(e.metin.includes('- Rust standard library, section without a path in the document 1.0.0 [Rust; MIT]'));
  assert.ok(e.metin.includes('- Rust standard library, library/x 1.0.0 [in Rust standard library 1.0.0; MIT]'));
  // Equiset'in yazdığı hiçbir şeyde Türkçe harf yok; paket adları ve lisans metinleri olduğu gibi.
  const kendi = e.metin.split('\n').filter((s) => s.startsWith('- ') && !s.includes('Çakıl'));
  for (const s of kendi) assert.doesNotMatch(s, /[çğıöşüÇĞİÖŞÜ]/u, s);
  assert.ok(e.metin.includes('- Çakıl 1.0.0 [npm; MIT]'));
  // Sıra dilden bağımsız.
  const sira = (g: typeof t.gruplar) => g.map((x) => x.bilesenler.map((b) => b.ad));
  assert.deepEqual(sira(e.gruplar), sira(t.gruplar));
});

test('betik dizesi HTML etiketi içermez ve metni aynen geri verir', () => {
  const zor = `</script><link href="https://ornek.invalid/a.css"><style>@import 'x'</style><!-- \u2028\\u003c "'\`\${1} $& ğ\n`;
  const dize = betikDizesi(zor);
  assert.ok(!dize.includes('<'));
  // ES2019'dan beri her JSON dizesi aynı değeri veren bir betik dizesidir.
  assert.equal(JSON.parse(dize), zor);
});
