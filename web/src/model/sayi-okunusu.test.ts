import { test } from "node:test";
import assert from "node:assert/strict";
import { sayiOkunusu, ondalikSorusu, soruEki } from "./sayi-okunusu.ts";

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
