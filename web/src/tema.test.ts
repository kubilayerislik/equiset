import { test } from "node:test";
import assert from "node:assert/strict";
import { TEMA_ANAHTARI, temaOku, temaYaz, type Tema } from "./tema.ts";

function depo(kayit: Record<string, string>): Pick<Storage, "getItem"> {
  return { getItem: (k) => (k in kayit ? kayit[k] : null) };
}

test("anahtar equiset-tema", () => {
  assert.equal(TEMA_ANAHTARI, "equiset-tema");
});

test("kayıt yoksa sistem ayarı", () => {
  assert.equal(temaOku(depo({}), true), "koyu");
  assert.equal(temaOku(depo({}), false), "acik");
});

test("geçerli kayıt sistem ayarını geçersiz kılar", () => {
  assert.equal(temaOku(depo({ "equiset-tema": "acik" }), true), "acik");
  assert.equal(temaOku(depo({ "equiset-tema": "koyu" }), false), "koyu");
});

test("geçersiz kayıt → sistem ayarı", () => {
  for (const deger of ["", "dark", "Koyu", "otomatik", " koyu"]) {
    assert.equal(temaOku(depo({ "equiset-tema": deger }), true), "koyu", deger);
    assert.equal(temaOku(depo({ "equiset-tema": deger }), false), "acik", deger);
  }
});

test("depo yoksa sistem ayarı", () => {
  assert.equal(temaOku(null, true), "koyu");
  assert.equal(temaOku(null, false), "acik");
});

test("getItem istisna atarsa sistem ayarı, istisna dışarı çıkmaz", () => {
  const bozuk: Pick<Storage, "getItem"> = {
    getItem: () => {
      throw new DOMException("erişim engellendi", "SecurityError");
    },
  };
  assert.doesNotThrow(() => temaOku(bozuk, true));
  assert.equal(temaOku(bozuk, true), "koyu");
  assert.equal(temaOku(bozuk, false), "acik");
});

test("temaYaz kaydeder", () => {
  const yazilan: [string, string][] = [];
  const d: Pick<Storage, "setItem"> = { setItem: (k, v) => void yazilan.push([k, v]) };
  temaYaz(d, "koyu");
  temaYaz(d, "acik");
  assert.deepEqual(yazilan, [
    ["equiset-tema", "koyu"],
    ["equiset-tema", "acik"],
  ]);
});

test("temaYaz istisnayı yutar; depo yoksa bir şey yapmaz", () => {
  const bozuk: Pick<Storage, "setItem"> = {
    setItem: () => {
      throw new DOMException("kota", "QuotaExceededError");
    },
  };
  const t: Tema = "koyu";
  assert.doesNotThrow(() => temaYaz(bozuk, t));
  assert.doesNotThrow(() => temaYaz(null, t));
});
