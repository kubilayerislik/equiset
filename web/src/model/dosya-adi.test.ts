import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { adTemizle, sonucDosyaAdi, sablonDosyaAdi } from "./dosya-adi.ts";
import type { Alfa } from "../tipler/cekirdek/Alfa.ts";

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
    sonucDosyaAdi("Liste.xlsx", ms, "0.05"),
    "equiset-sonuc-Liste-2027-01-01.xlsx",
  );
});

// Spec §6.1 "Dosya adı": α 0,05'te ad değişmez; başka α'da ek konur, ekte nokta kullanılır.
const GUN = new Date(2026, 11, 11, 12, 0, 0).getTime();

// K11 (proje sahibi, 27 Aralık 2026): dosya adları arayüzün dilinde.
test("İngilizce arayüzde dosya adları İngilizce", () => {
  assert.equal(sonucDosyaAdi("Liste 1.xlsx", GUN, "0.05", "en"), "equiset-result-Liste 1-2026-12-11.xlsx");
  assert.equal(sonucDosyaAdi("Liste 1.xlsx", GUN, "0.01", "en"), "equiset-result-Liste 1-2026-12-11-alpha-0.01.xlsx");
  assert.equal(sonucDosyaAdi("???.xlsx", GUN, "0.001", "en"), "equiset-result-list-2026-12-11-alpha-0.001.xlsx");
  assert.equal(sablonDosyaAdi("Liste 1.xlsx", "en"), "equiset-settings-Liste 1.json");
  assert.equal(sablonDosyaAdi("???.xlsx", "en"), "equiset-settings-list.json");
  assert.equal(adTemizle("", "en"), "list");
  // Türkçe (varsayılan) değişmez.
  assert.equal(sonucDosyaAdi("Liste 1.xlsx", GUN, "0.01", "tr"), "equiset-sonuc-Liste 1-2026-12-11-alfa-0.01.xlsx");
  assert.equal(sablonDosyaAdi("???.xlsx", "tr"), "equiset-ayarlar-liste.json");
});

test("sonucDosyaAdi α eki: 0.05 eksiz, 0.01 ve 0.001 noktalı ek", () => {
  assert.equal(sonucDosyaAdi("Liste 1.xlsx", GUN, "0.05"), "equiset-sonuc-Liste 1-2026-12-11.xlsx");
  assert.equal(sonucDosyaAdi("Liste 1.xlsx", GUN, "0.01"), "equiset-sonuc-Liste 1-2026-12-11-alfa-0.01.xlsx");
  assert.equal(sonucDosyaAdi("Liste 1.xlsx", GUN, "0.001"), "equiset-sonuc-Liste 1-2026-12-11-alfa-0.001.xlsx");
  for (const alfa of ["0.05", "0.01", "0.001"] as const) assert.ok(!sonucDosyaAdi("Liste.xlsx", GUN, alfa).includes(","));
});

test("sonucDosyaAdi α eki temizlenen ve kısaltılan adlarda da korunur", () => {
  assert.equal(sonucDosyaAdi("a/b:c*?.xlsx", GUN, "0.01"), "equiset-sonuc-a_b_c_-2026-12-11-alfa-0.01.xlsx");
  assert.equal(sonucDosyaAdi("???.xlsx", GUN, "0.001"), "equiset-sonuc-liste-2026-12-11-alfa-0.001.xlsx");
  assert.equal(sonucDosyaAdi("CON.xlsx", GUN, "0.01"), "equiset-sonuc-CON_-2026-12-11-alfa-0.01.xlsx");
  const uzun = sonucDosyaAdi("a".repeat(300) + ".xlsx", GUN, "0.001");
  assert.equal(uzun, `equiset-sonuc-${"a".repeat(100)}-2026-12-11-alfa-0.001.xlsx`);
  const vekil = sonucDosyaAdi("a".repeat(99) + "😀b.xlsx", GUN, "0.01");
  assert.equal(vekil, `equiset-sonuc-${"a".repeat(99)}-2026-12-11-alfa-0.01.xlsx`);
});

test("ekli adla inen sonuç dosyası girdi olunca yalnızca uzantısı atılır; şablon adı α'ya bağlı değil", () => {
  const ekli = "equiset-sonuc-Liste-2026-12-11-alfa-0.01.xlsx";
  assert.equal(adTemizle(ekli), "equiset-sonuc-Liste-2026-12-11-alfa-0.01");
  assert.equal(
    sonucDosyaAdi(ekli, GUN, "0.05"),
    "equiset-sonuc-equiset-sonuc-Liste-2026-12-11-alfa-0.01-2026-12-11.xlsx",
  );
  assert.equal(
    sonucDosyaAdi(ekli, GUN, "0.001"),
    "equiset-sonuc-equiset-sonuc-Liste-2026-12-11-alfa-0.01-2026-12-11-alfa-0.001.xlsx",
  );
  assert.equal(sablonDosyaAdi(ekli), "equiset-ayarlar-equiset-sonuc-Liste-2026-12-11-alfa-0.01.json");
  assert.equal(sablonDosyaAdi("Liste 1.xlsx"), "equiset-ayarlar-Liste 1.json");
});

// Görev 16: `kapali_bilgiler` altın senaryosu (α = 0,01). Girdi adı, α ve oluşturma zamanı
// altının Parametreler sayfasındaki yapılandırma JSON'undan okunur.
test("kapali_bilgiler altın senaryosunun sonuç dosyası adı -alfa-0.01 ile biter", () => {
  const altin = JSON.parse(
    readFileSync(new URL("../../../testdata/altin/1c-kapali_bilgiler.json", import.meta.url), "utf8"),
  ) as { sayfalar: { Parametreler: string[][] } };
  const metin = altin.sayfalar.Parametreler.filter((s) => s[0]?.startsWith("s:yapilandirma_json_"))
    .map((s) => (s[2] ?? "").slice(2))
    .join("");
  const { config } = JSON.parse(metin) as {
    config: { input_name: string; alfa: Alfa; created_at_unix_ms: number };
  };
  assert.equal(config.alfa, "0.01");
  const ad = sonucDosyaAdi(config.input_name, config.created_at_unix_ms, config.alfa);
  assert.ok(ad.endsWith("-alfa-0.01.xlsx"), ad);
  assert.match(ad, /^equiset-sonuc-altin-\d{4}-\d{2}-\d{2}-alfa-0\.01\.xlsx$/);
});

test("sablonDosyaAdi", () => {
  assert.equal(sablonDosyaAdi("Liste 1.xlsx"), "equiset-ayarlar-Liste 1.json");
});
