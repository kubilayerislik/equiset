import { test } from "node:test";
import assert from "node:assert/strict";
import { adTemizle, sonucDosyaAdi, sablonDosyaAdi } from "./dosya-adi.ts";

test("adTemizle uzantıyı atar, Türkçe korur", () => {
  assert.equal(adTemizle("Öğrenci Listesi 2026.xlsx"), "Öğrenci Listesi 2026");
  // e2e (WebKit) indirme adını normalleştirerek karşılaştırır; uygulamanın ürettiği ad burada birebir.
  assert.equal(adTemizle("Öğrenci listesi ş.xlsx"), "Öğrenci listesi ş");
});

test("adTemizle yasak karakter, boş ad, ayrılmış ad, baştaki nokta", () => {
  assert.equal(adTemizle("a/b:c*?.xlsx"), "a_b_c_");
  assert.equal(adTemizle("???.xlsx"), "liste");
  assert.equal(adTemizle("CON.xlsx"), "CON_");
  assert.equal(adTemizle("com1.csv"), "com1_");
  assert.equal(adTemizle("LPT9"), "LPT9_");
  assert.equal(adTemizle("COM10"), "COM10");
  assert.equal(adTemizle("  .gizli. .xlsx"), "gizli");
  assert.equal(adTemizle('a\u0001b\u007fc"d<e>f|g\\h'), "a_b_c_d_e_f_g_h");
  assert.equal(adTemizle(""), "liste");
});

test("adTemizle 100 birime kısaltır, vekil çiftini bölmez", () => {
  assert.equal(adTemizle("a".repeat(300) + ".xlsx").length, 100);
  const ad = "a".repeat(99) + "😀" + "b";
  const sonuc = adTemizle(ad);
  assert.equal(sonuc, "a".repeat(99));
  assert.equal(adTemizle("a".repeat(98) + "😀").length, 100);
});

test("sonucDosyaAdi yerel tarihi kullanır (TZ=Europe/Istanbul)", () => {
  process.env.TZ = "Europe/Istanbul";
  const ms = Date.parse("2026-12-31T22:30:00Z");
  assert.equal(new Date(ms).getFullYear(), 2027, "TZ ayarı etkili olmalı");
  assert.equal(
    sonucDosyaAdi("Liste.xlsx", ms),
    "equiset-sonuc-Liste-2027-01-01.xlsx",
  );
});

test("sablonDosyaAdi", () => {
  assert.equal(sablonDosyaAdi("Liste 1.xlsx"), "equiset-ayarlar-Liste 1.json");
});
