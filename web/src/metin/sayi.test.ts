// Dile göre sayı biçimi (spec §3).
import { test } from "node:test";
import assert from "node:assert/strict";
import { sayiBicimle } from "./sayi.ts";
import { en } from "./en.ts";
import { tr } from "./tr.ts";
import { eksenEtiketi, eksenEtiketMetni, sayiBicim } from "../model/sonuc.ts";

test("binlik, ondalık ve eksi (U+2212)", () => {
  assert.equal(sayiBicimle("tr", -1234.5, { ondalik: 1 }), "\u22121.234,5");
  assert.equal(sayiBicimle("en", -1234.5, { ondalik: 1 }), "\u22121,234.5");
  assert.equal(sayiBicimle("tr", 1234), "1.234");
  assert.equal(sayiBicimle("en", 1234), "1,234");
  assert.equal(sayiBicimle("tr", 0.001), "0,001");
  assert.equal(sayiBicimle("en", 0.001), "0.001");
});

test("yüzde: sayı zaten yüzde cinsindendir", () => {
  assert.equal(sayiBicimle("tr", 12.5, { yuzde: true }), "%12,5");
  assert.equal(sayiBicimle("en", 12.5, { yuzde: true }), "12.5%");
  assert.equal(sayiBicimle("tr", -12.5, { yuzde: true, ondalik: 1 }), "\u2212%12,5");
  assert.equal(sayiBicimle("en", -12.5, { yuzde: true, ondalik: 1 }), "\u221212.5%");
});

test("sıfıra yuvarlanan eksi sayı işaretsiz; sonlu olmayan —", () => {
  assert.equal(sayiBicimle("tr", -0.0001, { ondalik: 2 }), "0,00");
  assert.equal(sayiBicimle("en", -0.0001, { ondalik: 2 }), "0.00");
  for (const x of [NaN, Infinity, -Infinity]) assert.equal(sayiBicimle("en", x), "\u2014");
});

// v0.3.1'in `sayiBicim` algoritması: Türkçe çıktı (yuvarlama dahil) harfiyen aynı kalmalı.
function eskiBicim(x: number, basamak: number): string {
  const [tam, ondalik] = Math.abs(x).toFixed(basamak).split(".");
  const gruplu = tam.replace(/\B(?=(\d{3})+(?!\d))/g, ".");
  const govde = ondalik === undefined ? gruplu : `${gruplu},${ondalik}`;
  return x < 0 && !/^[0.,]*$/.test(govde) ? "\u2212" + govde : govde;
}

test("Türkçe: eski sayiBicim ile aynı (yarım değerler dahil)", () => {
  const degerler = [0, 1.005, 2.675, -1.015, 0.125, 0.0005, 999.9995, -999999.995, 1e9 + 0.5];
  for (let i = -3000; i <= 3000; i++) degerler.push(i / 8, i / 1000 + 0.0005, i * 997.0049);
  for (const x of degerler)
    for (let b = 0; b <= 4; b++) assert.equal(sayiBicim(x, b), eskiBicim(x, b), `${x} @ ${b}`);
});

test("sayiBicim ve eksen etiketi dile göre", () => {
  assert.equal(sayiBicim(1234567.891, 2, "en"), "1,234,567.89");
  assert.equal(sayiBicim(null, 2, "en"), "\u2014");
  assert.equal(eksenEtiketMetni(-0.45), "0,45");
  assert.equal(eksenEtiketi(-0.45, "en"), "0.45");
  assert.equal(eksenEtiketi(0, "en"), "0");
});

test("metin kümeleri: tam sayı ve α kendi dilinde", () => {
  assert.equal(tr.ortak.sayi(12500), "12.500");
  assert.equal(en.ortak.sayi(12500), "12,500");
  assert.deepEqual(["0.05", "0.01", "0.001"].map((a) => tr.sonuc.alfa(a as "0.05")), ["0,05", "0,01", "0,001"]);
  assert.deepEqual(["0.05", "0.01", "0.001"].map((a) => en.sonuc.alfa(a as "0.05")), ["0.05", "0.01", "0.001"]);
});
