import { test } from "node:test";
import assert from "node:assert/strict";
import { DILLER, DIL_ANAHTARI, dilOku, dilYaz, tarayiciDili } from "./dil.ts";

function depo(kayit: Record<string, string>): Pick<Storage, "getItem"> {
  return { getItem: (k) => (k in kayit ? kayit[k] : null) };
}

// Görev 19c (proje sahibi, 30 Aralık 2026): diller tek bir dil tablosundan gelir (kod + kendi dilindeki ad).
test("dil tablosu: her dil koduyla ve kendi dilindeki adıyla, sırayla", () => {
  assert.deepEqual(
    DILLER.map((d) => [d.kod, d.ad]),
    [
      ["tr", "Türkçe"],
      ["en", "English"],
    ],
  );
  assert.equal(new Set(DILLER.map((d) => d.kod)).size, DILLER.length, "kodlar benzersiz");
});

test("tablodaki her dil kayıtlı seçim olarak tanınır", () => {
  for (const d of DILLER) {
    assert.equal(dilOku(depo({ "equiset.dil": d.kod }), ["de-DE"]), d.kod);
    assert.equal(tarayiciDili([`${d.kod}-XX`]), d.kod);
  }
});

test("anahtar equiset.dil", () => {
  assert.equal(DIL_ANAHTARI, "equiset.dil");
});

test("tarayıcı dili: tr ya da en olan ilk dil; ikisi de yoksa en", () => {
  assert.equal(tarayiciDili(["en-US"]), "en");
  assert.equal(tarayiciDili(["tr-TR", "en-US"]), "tr");
  assert.equal(tarayiciDili(["tr"]), "tr");
  assert.equal(tarayiciDili(["TR-tr"]), "tr");
  assert.equal(tarayiciDili(["de-DE", "tr-TR"]), "tr");
  assert.equal(tarayiciDili(["de-DE", "en-GB", "tr"]), "en");
  assert.equal(tarayiciDili(["de-DE"]), "en");
  assert.equal(tarayiciDili([]), "en");
  // "tr" ile başlayan ama Türkçe olmayan bir alt etiket (ör. "trv") eşleşmez.
  assert.equal(tarayiciDili(["trv"]), "en");
});

test("kayıtlı geçerli seçim tarayıcı dilinden önce gelir", () => {
  assert.equal(dilOku(depo({ "equiset.dil": "tr" }), ["en-US"]), "tr");
  assert.equal(dilOku(depo({ "equiset.dil": "en" }), ["tr-TR"]), "en");
});

test("kayıt yoksa ya da geçersizse tarayıcı dili", () => {
  assert.equal(dilOku(depo({}), ["en-US"]), "en");
  assert.equal(dilOku(depo({}), ["tr-TR"]), "tr");
  for (const deger of ["", "TR", "en-US", "türkçe", " tr"]) {
    assert.equal(dilOku(depo({ "equiset.dil": deger }), ["tr-TR"]), "tr", deger);
    assert.equal(dilOku(depo({ "equiset.dil": deger }), ["en-US"]), "en", deger);
  }
});

test("depo yoksa ya da istisna atarsa tarayıcı dili", () => {
  assert.equal(dilOku(null, ["en-US"]), "en");
  const atan: Pick<Storage, "getItem"> = {
    getItem: () => {
      throw new Error("SecurityError");
    },
  };
  assert.equal(dilOku(atan, ["tr-TR"]), "tr");
  assert.equal(dilOku(atan, ["en-US"]), "en");
});

test("dilYaz kaydeder; depo yoksa ya da istisna atarsa yutar", () => {
  const kayit: Record<string, string> = {};
  dilYaz({ setItem: (k, v) => void (kayit[k] = v) }, "en");
  assert.deepEqual(kayit, { "equiset.dil": "en" });
  dilYaz(null, "tr");
  dilYaz(
    {
      setItem: () => {
        throw new Error("QuotaExceededError");
      },
    },
    "tr",
  );
});
