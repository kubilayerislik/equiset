// Metin kümelerinin eksiksizlik denetimi (spec §2.3): iki dilde aynı anahtarlar (derleyici de
// denetler), hiçbir metin boş değil, İngilizce metinlerde Türkçeye özgü harf yok. Kalıp işlevleri
// örnek değerlerle çağrılıp sonuçları denetlenir.
import { test } from "node:test";
import assert from "node:assert/strict";
import { en } from "./en.ts";
import { tr } from "./tr.ts";

const TURKCE_HARF = /[çğıöşüÇĞİÖŞÜ]/u;

type Yaprak = { yol: string; metin: string };

/** Her yaprağın metni; işlevler 0, 1 ve 2 ile çağrılır (tekil–çoğul ve sıra kollarının ikisi de). */
function yapraklar(x: unknown, yol = ""): Yaprak[] {
  if (typeof x === "string") return [{ yol, metin: x }];
  if (typeof x === "function") {
    const f = x as (...a: unknown[]) => unknown;
    return [0, 1, 2].flatMap((n) => yapraklar(f(...Array.from({ length: f.length }, () => n)), `${yol}(${n})`));
  }
  if (Array.isArray(x)) return x.flatMap((o, i) => yapraklar(o, `${yol}[${i}]`));
  if (x !== null && typeof x === "object")
    return Object.entries(x).flatMap(([k, o]) => yapraklar(o, yol ? `${yol}.${k}` : k));
  throw new Error(`${yol}: beklenmeyen değer ${String(x)}`);
}

/** Anahtar yapısı (işlevlerin sayısal parametre sayısı dahil). */
function yapi(x: unknown): unknown {
  if (typeof x === "function") return `işlev/${x.length}`;
  if (Array.isArray(x)) return x.map(yapi);
  if (x !== null && typeof x === "object")
    return Object.fromEntries(Object.entries(x).map(([k, o]) => [k, yapi(o)]).sort(([a], [b]) => String(a).localeCompare(String(b))));
  return typeof x;
}

test("iki dilde anahtarlar ve işlev imzaları aynı", () => {
  assert.deepEqual(yapi(en), yapi(tr));
});

for (const [ad, kume] of [["tr", tr], ["en", en]] as const) {
  test(`${ad}: hiçbir metin boş değil`, () => {
    const y = yapraklar(kume);
    assert.ok(y.length > 50, `beklenenden az metin: ${y.length}`);
    for (const { yol, metin } of y) assert.ok(metin.trim().length > 0, `${ad}.${yol} boş`);
  });
}

test("en: Türkçeye özgü harf yok", () => {
  for (const { yol, metin } of yapraklar(en)) assert.doesNotMatch(metin, TURKCE_HARF, `en.${yol}: ${metin}`);
});

test("tr: v0.3.1 metinleri harfiyen (örnekler)", () => {
  assert.equal(tr.kabuk.adim(1, 5), "Adım 1 / 5");
  assert.equal(tr.dosya.ozet(1234, 6), "1.234 kişi · 6 bilgi");
  assert.equal(tr.gruplar.kisiSayisi(25, null), "25 kişi gruplara ayrılabilir.");
  assert.equal(
    tr.gruplar.kisiSayisi(20, 5),
    "20 kişi gruplara ayrılabilir. (Bilgisi eksik 5 kişi gruplara alınmayacak.)",
  );
  assert.equal(tr.gruplar.grupAdiEtiketi(1), "İkinci grubun adı");
  assert.equal(tr.olusturuluyor.denemeler(1500, "0,12"), "1.500 deneme yapıldı · en iyi değer 0,12");
});

// Görev 12 kesin metinleri (proje sahibi, 27 Aralık 2026).
test("en: kesin metinlerde tekil–çoğul ve grup adı kuralı", () => {
  assert.equal(en.bilgiler.sablonDuzeyYok("Major", "“Law”", 1), " Major: category not in this file: “Law”.");
  assert.equal(en.bilgiler.sablonDuzeyYok("Major", "“Law” and “Art”", 2), " Major: categories not in this file: “Law” and “Art”.");
  assert.equal(tr.bilgiler.sablonDuzeyYok("Bölüm", "“Hukuk”", 1), " Bölüm: “Hukuk” bu dosyada yok.");
  assert.equal(
    en.sonuc.eksikDokumuRastgele(1),
    "The other person was left out by random selection because the two groups together are smaller than the number of people who could be assigned.",
  );
  assert.equal(en.sonuc.farkSayisal("Control"), "Slightly higher in the Control group.");
  assert.equal(en.grafik.yon("Control"), "Higher in the Control group");
  assert.equal(en.sonuc.disarida(3), " · 3 not assigned");
  assert.equal(en.uyari.eksikNedeniyleDisarida(1, "A", "B"), "1 person with some missing information was not assigned to the “A” or “B” group.");
});

test("en: tekil ve çoğul", () => {
  assert.equal(en.dosya.ozet(1, 1), "1 person · 1 variable");
  assert.equal(en.dosya.ozet(1234, 6), "1,234 people · 6 variables");
  assert.equal(en.gruplar.kisiSayisi(1, null), "1 person can be assigned to groups.");
  assert.equal(en.olusturuluyor.denemeler(1, "0.12"), "1 attempt made · best value 0.12");
});
