import { test } from "node:test";
import assert from "node:assert/strict";
import { AdimGecmisi, hashAdim, kayitKonumu, type GecmisKomutu } from "./gecmis.ts";
import type { Adim } from "./durum.ts";

function kur(): { g: AdimGecmisi; komutlar: GecmisKomutu[] } {
  const komutlar: GecmisKomutu[] = [];
  const g = new AdimGecmisi((k) => komutlar.push(k));
  return { g, komutlar };
}

const simdiki = (g: AdimGecmisi): Adim => g.yigin[g.konum];

test("1→2→3→4, 4 yerine 5 (replace); geri() go(-1) ile 3", () => {
  const { g, komutlar } = kur();
  g.git(2);
  g.git(3);
  g.git(4);
  g.git(5, true);
  assert.deepEqual(komutlar, [
    { tur: "push", adim: 2, konum: 1 },
    { tur: "push", adim: 3, konum: 2 },
    { tur: "push", adim: 4, konum: 3 },
    { tur: "replace", adim: 5, konum: 3 },
  ]);
  assert.deepEqual(g.yigin, [1, 2, 3, 5]);
  komutlar.length = 0;
  g.geri();
  assert.deepEqual(komutlar, [{ tur: "go", delta: -1 }]);
  assert.equal(simdiki(g), 3);
});

test("3'te git(2) geri sarar (go(-1)), kayıt eklemez", () => {
  const { g, komutlar } = kur();
  g.git(2);
  g.git(3);
  komutlar.length = 0;
  g.git(2);
  assert.deepEqual(komutlar, [{ tur: "go", delta: -1 }]);
  assert.equal(simdiki(g), 2);
  assert.deepEqual(g.yigin, [1, 2, 3]);
});

test("2'de ileri git(3) yeni kayıt ekler, ileri kayıtları atar", () => {
  const { g, komutlar } = kur();
  g.git(2);
  g.git(3);
  g.git(5);
  g.git(2); // go(-2)
  komutlar.length = 0;
  g.git(3);
  assert.deepEqual(komutlar, [{ tur: "push", adim: 3, konum: 2 }]);
  assert.deepEqual(g.yigin, [1, 2, 3]);
  assert.equal(g.konum, 2);
});

test("Sonuç'tan Dosya'ya geri sarma tek go(-3)", () => {
  const { g, komutlar } = kur();
  g.git(2);
  g.git(3);
  g.git(4);
  g.git(5, true);
  komutlar.length = 0;
  g.git(1);
  assert.deepEqual(komutlar, [{ tur: "go", delta: -3 }]);
  assert.equal(simdiki(g), 1);
});

test("aynı adıma git ve ilk kayıtta geri komut üretmez", () => {
  const { g, komutlar } = kur();
  g.git(1);
  g.geri();
  assert.deepEqual(komutlar, []);
  assert.equal(g.konum, 0);
});

test("tarayıcı geri/ileri: hashDegisti kayıttaki dizinle konumlanır, komut üretmez", () => {
  const { g, komutlar } = kur();
  g.git(2);
  g.git(3);
  komutlar.length = 0;
  g.hashDegisti(2, 1); // tarayıcı geri
  assert.equal(g.konum, 1);
  g.hashDegisti(1, 0); // tarayıcı geri
  assert.equal(g.konum, 0);
  g.hashDegisti(2, 1); // tarayıcı ileri
  assert.equal(g.konum, 1);
  g.hashDegisti(3, 2); // tarayıcı ileri
  assert.equal(g.konum, 2);
  assert.deepEqual(komutlar, []);
  // Ekrandaki Geri sonrası tarayıcının kendi go(-1) olayı: konum zaten doğru, değişmez.
  g.geri();
  assert.equal(g.konum, 1);
  g.hashDegisti(2, 1);
  assert.equal(g.konum, 1);
  assert.deepEqual(g.yigin, [1, 2, 3]);
});

test("aynı adım iki kayıtta ([1,2,3,3]): dizin hangisi olduğunu belirler", () => {
  const { g } = kur();
  g.git(2);
  g.git(3);
  g.git(4);
  g.git(3, true); // Oluşturuluyor iptal → Gruplar yer değiştirerek
  assert.deepEqual(g.yigin, [1, 2, 3, 3]);
  g.hashDegisti(3, 2); // tarayıcı geri: önceki "3" kaydı
  assert.equal(g.konum, 2);
  g.hashDegisti(2, 1);
  assert.equal(g.konum, 1);
  g.hashDegisti(3, 2); // ileri
  g.hashDegisti(3, 3); // ileri: ikinci "3"
  assert.equal(g.konum, 3);
  g.geri();
  assert.equal(g.konum, 2);
  assert.equal(g.adim, 3);
});

test("adres çubuğuna yazılan adım (dizinsiz) geçerli kaydın ardına eklenir", () => {
  const { g, komutlar } = kur();
  g.git(2);
  g.git(3);
  g.hashDegisti(2, 1); // tarayıcı geri, 3 ileride kalır
  komutlar.length = 0;
  g.hashDegisti(1); // elle yazılan "#adim-1": geride bir 1 olsa da yeni kayıttır
  assert.deepEqual(g.yigin, [1, 2, 1]);
  assert.equal(g.konum, 2);
  assert.deepEqual(komutlar, []);
  g.geri();
  assert.equal(g.adim, 2);
  g.hashDegisti(1, 2); // ileri: bağlayıcının sonradan damgaladığı dizin
  assert.equal(g.konum, 2);
});

test("elle yazılan ileri adım sonrası yönlendirme yer değiştirir", () => {
  const { g, komutlar } = kur();
  g.git(2);
  komutlar.length = 0;
  g.hashDegisti(5);
  assert.deepEqual(g.yigin, [1, 2, 5]);
  assert.equal(g.konum, 2);
  assert.deepEqual(komutlar, []);
  // Uygulama izin verilen en ileri adıma yönlendirir (yer değiştirerek).
  g.git(3, true);
  assert.deepEqual(komutlar, [{ tur: "replace", adim: 3, konum: 2 }]);
  assert.deepEqual(g.yigin, [1, 2, 3]);
});

test("kayitKonumu", () => {
  assert.equal(kayitKonumu({ equisetAdim: 3, konum: 2 }), 2);
  for (const s of [null, undefined, 3, {}, { konum: -1 }, { konum: 1.5 }, { konum: "2" }])
    assert.equal(kayitKonumu(s), null);
});

test("hashAdim", () => {
  assert.equal(hashAdim("#adim-1"), 1);
  assert.equal(hashAdim("#adim-5"), 5);
  for (const h of ["", "#", "#adim-0", "#adim-6", "#adim-12", "#deneme", "#adim-2x"])
    assert.equal(hashAdim(h), null, h);
});

test("yonlendir: elle yazılan adres, önceki kayıt hedefse geri sarar (yinelenen kayıt kalmaz)", () => {
  const { g, komutlar } = kur();
  g.git(2);
  g.git(3);
  g.hashDegisti(5); // Gruplar'dayken elle yazılan "#adim-5"
  assert.deepEqual(g.yigin, [1, 2, 3, 5]);
  komutlar.length = 0;
  g.yonlendir(3);
  assert.deepEqual(komutlar, [{ tur: "go", delta: -1 }]);
  assert.equal(g.konum, 2);
  assert.equal(g.adim, 3);
  // Ekrandaki Geri ve tarayıcı geri Bilgiler'e gider.
  g.geri();
  assert.equal(g.adim, 2);
});

test("yonlendir: önceki kayıt hedef değilse geçerli kaydın yerine yazar", () => {
  const { g, komutlar } = kur();
  g.git(2);
  g.hashDegisti(5);
  komutlar.length = 0;
  g.yonlendir(3);
  assert.deepEqual(komutlar, [{ tur: "replace", adim: 3, konum: 2 }]);
  assert.deepEqual(g.yigin, [1, 2, 3]);
  assert.equal(g.konum, 2);
});

test("yonlendir: ilk kayıtta yer değiştirir", () => {
  const { g, komutlar } = kur();
  g.yonlendir(1);
  assert.deepEqual(komutlar, [{ tur: "replace", adim: 1, konum: 0 }]);
  assert.deepEqual(g.yigin, [1]);
});
