import { test } from "node:test";
import assert from "node:assert/strict";
import { baslikSoruEki, sayiOkunusu, ondalikSorusu, soruEki } from "./sayi-okunusu.ts";
import { en } from "../metin/en.ts";

test('12.500: binlik → "12 bin 500" ek "mü"; ondalık → "12,5" ek "mi"', () => {
  assert.deepEqual(sayiOkunusu("12.500", "virgul"), {
    okunus: "12 bin 500",
    ek: "mü",
  });
  assert.deepEqual(sayiOkunusu("12.500", "nokta"), {
    okunus: "12,5",
    ek: "mi",
  });
});

test("ondalikSorusu noktalı ve virgüllü örnek", () => {
  assert.equal(
    ondalikSorusu("Maaş", "12.500"),
    "Maaş sütununda 12.500 yazıyor. Bu 12 bin 500 mü, yoksa 12,5 mi?",
  );
  assert.equal(
    ondalikSorusu("Maaş", "12,500"),
    "Maaş sütununda 12,500 yazıyor. Bu 12 bin 500 mü, yoksa 12,5 mi?",
  );
});

test("sıfırlı gruplar", () => {
  assert.deepEqual(sayiOkunusu("1.000.050", "virgul"), {
    okunus: "1 milyon 50",
    ek: "mi",
  });
  assert.deepEqual(sayiOkunusu("2.000.000", "virgul"), {
    okunus: "2 milyon",
    ek: "mu",
  });
  assert.deepEqual(sayiOkunusu("1.500", "virgul"), {
    okunus: "bin 500",
    ek: "mü",
  });
  assert.deepEqual(sayiOkunusu("1.000", "virgul"), { okunus: "bin", ek: "mi" });
  assert.deepEqual(sayiOkunusu("3.000", "nokta"), { okunus: "3", ek: "mü" });
});

test("büyük sayılar", () => {
  assert.equal(
    sayiOkunusu("999.999.999.999", "virgul")?.okunus,
    "999 milyar 999 milyon 999 bin 999",
  );
  assert.equal(
    sayiOkunusu("1.000.000.000.000", "virgul")?.okunus,
    "1.000.000.000.000",
  );
  assert.equal(sayiOkunusu("1.000.000.000.000", "virgul")?.ek, "mu");
});

test("küçük ondalıklar ve tamsayılar", () => {
  assert.deepEqual(sayiOkunusu("0,075", "virgul"), {
    okunus: "0,075",
    ek: "mi",
  });
  assert.deepEqual(sayiOkunusu("0.075", "nokta"), {
    okunus: "0,075",
    ek: "mi",
  });
  assert.deepEqual(sayiOkunusu("2,9", "virgul"), { okunus: "2,9", ek: "mu" });
  assert.deepEqual(sayiOkunusu("60", "nokta"), { okunus: "60", ek: "mı" });
  assert.deepEqual(sayiOkunusu("0", "nokta"), { okunus: "0", ek: "mı" });
});

test("geçersiz metin → null", () => {
  for (const m of [
    "",
    "abc",
    "1..000",
    "012",
    "-5",
    "12 5",
    "1,5,5",
    ".5",
    "5.",
  ]) {
    assert.equal(sayiOkunusu(m, "virgul"), null, m);
    assert.equal(sayiOkunusu(m, "nokta"), null, m);
  }
  assert.equal(sayiOkunusu("12.5", "virgul"), null); // nokta binlik: grup 3 haneli değil
  assert.equal(sayiOkunusu("1.000.000", "nokta"), null); // iki ondalık noktası
  assert.equal(sayiOkunusu("12,5", "nokta"), null);
  assert.equal(sayiOkunusu("1,000.5", "nokta")?.okunus, "bin,5");
});

test("soruEki", () => {
  assert.equal(soruEki("Kimlik"), "mi");
  assert.equal(soruEki("Öğrenci No"), "mu");
  assert.equal(soruEki("Sıra"), "mı");
  assert.equal(soruEki("Grup"), "mu");
  assert.equal(soruEki("Gün"), "mü");
  assert.equal(soruEki("Işık"), "mı");
  assert.equal(soruEki("İş"), "mi");
  assert.equal(soruEki(""), "mi");
  assert.equal(soruEki("123"), "mi");
});

test("baslikSoruEki: NFC, sondaki sayı okunuşuyla, ayraçlar atlanır", () => {
  assert.equal(baslikSoruEki("Kimlik"), "mi");
  assert.equal(baslikSoruEki("Öğrenci No"), "mu");
  // Ayrışık (NFD) "Öğrenci Nö" gibi: ö birleşik yazılmazsa da ünlü uyumu bozulmaz.
  assert.equal(baslikSoruEki("Ögrenci Kodu Nö".normalize("NFD")), "mü");
  assert.equal(baslikSoruEki("Okul".normalize("NFD")), "mu");
  // Sondaki sayı okunuşuna göre: 2 → iki (mi), 6 → altı (mı), 10 → on (mu), 3 → üç (mü).
  assert.equal(baslikSoruEki("Kod 2"), "mi");
  assert.equal(baslikSoruEki("Sınav 6"), "mı");
  assert.equal(baslikSoruEki("Ölçüm 10"), "mu");
  assert.equal(baslikSoruEki("Kimlik (3)"), "mü");
  assert.equal(baslikSoruEki("No 007"), "mi");
  assert.equal(baslikSoruEki("Puan [40]"), "mı");
  assert.equal(baslikSoruEki("Yaş (yıl)"), "mı");
  assert.equal(baslikSoruEki("1000"), "mi");
  assert.equal(baslikSoruEki(""), "mi");
});

test("en: sayı sözcüklerle okunur", () => {
  assert.equal(sayiOkunusu("en", -0.25), "minus zero point two five");
  assert.equal(sayiOkunusu("en", 0), "zero");
  assert.equal(sayiOkunusu("en", 12.5), "twelve point five");
  assert.equal(sayiOkunusu("en", 12500), "twelve thousand five hundred");
  assert.equal(sayiOkunusu("en", 1000050), "one million fifty");
  assert.equal(sayiOkunusu("en", 215), "two hundred fifteen");
  assert.equal(sayiOkunusu("en", 0.075), "zero point zero seven five");
  assert.equal(sayiOkunusu("en", 2000000000000), "two trillion");
  assert.equal(sayiOkunusu("en", 1e15), "1,000,000,000,000,000");
  assert.equal(sayiOkunusu("en", NaN), "\u2014");
});

test("tr: sayıdan okunuş bugünkü okunuşla aynı", () => {
  assert.equal(sayiOkunusu("tr", 12500), "12 bin 500");
  assert.equal(sayiOkunusu("tr", 12.5), "12,5");
  assert.equal(sayiOkunusu("tr", -0.25), "eksi 0,25");
});

test("ondalikSorusu İngilizcede İngilizce okunuşla", () => {
  for (const ornek of ["12.500", "12,500"])
    assert.equal(
      ondalikSorusu("Salary", ornek, en, "en"),
      `The Salary column contains ${ornek}. Is this twelve thousand five hundred or twelve point five?`,
    );
});
