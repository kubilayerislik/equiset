import { test } from "node:test";
import assert from "node:assert/strict";
import { duzeyAdi, duzeyEsit, tabakaEtiketiAdi, tabakaEtiketiEsit } from "./duzey.ts";

test("duzeyAdi: değer olduğu gibi, işaretli düzey Türkçe adıyla (çekirdek Metinler::deger)", () => {
  assert.equal(duzeyAdi("Eksik"), "Eksik");
  assert.equal(duzeyAdi({ ozel: "diger" }), "Diğer");
  assert.equal(duzeyAdi({ ozel: "eksik" }), "Eksik");
  assert.equal(duzeyAdi({ ozel: "dogru" }), "DOĞRU");
  assert.equal(duzeyAdi({ ozel: "yanlis" }), "YANLIŞ");
});

test("duzeyEsit: verideki 'Eksik' işaretli Eksik düzeyine eşit değil", () => {
  assert.ok(duzeyEsit("a", "a"));
  assert.ok(duzeyEsit({ ozel: "eksik" }, { ozel: "eksik" }));
  assert.ok(!duzeyEsit("Eksik", { ozel: "eksik" }));
  assert.ok(!duzeyEsit({ ozel: "diger" }, { ozel: "eksik" }));
});

test("tabakaEtiketiAdi: çekirdeğin v0.3.1'de yazdığı Türkçe metinler", () => {
  assert.equal(tabakaEtiketiAdi("tum"), "Tüm katılımcılar");
  assert.equal(tabakaEtiketiAdi("kucuk"), "Az kişili seçenekler");
  assert.equal(tabakaEtiketiAdi({ kucuk_arti: ["İzmir", { ozel: "eksik" }] }), "Az kişili seçenekler + İzmir × Eksik");
  assert.equal(tabakaEtiketiAdi({ degerler: ["A", { ozel: "dogru" }] }), "A × DOĞRU");
});

test("tabakaEtiketiEsit: yapıca karşılaştırır", () => {
  assert.ok(tabakaEtiketiEsit({ degerler: ["A", "B"] }, { degerler: ["A", "B"] }));
  assert.ok(!tabakaEtiketiEsit({ degerler: ["A"] }, { kucuk_arti: ["A"] }));
  assert.ok(!tabakaEtiketiEsit({ degerler: ["A"] }, { degerler: ["A", "B"] }));
  assert.ok(!tabakaEtiketiEsit("tum", "kucuk"));
  assert.ok(tabakaEtiketiEsit("tum", "tum"));
});
