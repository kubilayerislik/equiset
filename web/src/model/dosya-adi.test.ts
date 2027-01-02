import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { adTemizle, analizDosyaAdi, sonucDosyaAdi, sablonDosyaAdi } from "./dosya-adi.ts";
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

// Spec §4.1 madde 7 (proje sahibi, 19 Aralık 2026): aracın `-alfa-X` eki kökün sonundaysa atılır,
// `-analiz-<sütun>` eklenir, analiz α'sı 0,01 ise `-alfa-0.01` eklenir.
test("analizDosyaAdi: spec örneği (ek var, analiz α'sı 0,01)", () => {
  assert.equal(
    analizDosyaAdi("calisma-alfa-0.001.xlsx", "kaygi", "0.01", "tr"),
    "calisma-analiz-kaygi-alfa-0.01.xlsx",
  );
});

test("analizDosyaAdi: ek var (sonda) → atılır", () => {
  assert.equal(
    analizDosyaAdi("equiset-sonuc-liste-2026-12-18-alfa-0.01.xlsx", "Son test", "0.05", "tr"),
    "equiset-sonuc-liste-2026-12-18-analiz-Son test.xlsx",
  );
  assert.equal(
    analizDosyaAdi("calisma-alfa-0.001.xlsx", "kaygi", "0.05", "tr"),
    "calisma-analiz-kaygi.xlsx",
  );
});

test("analizDosyaAdi: İngilizce sonuç dosyasının -alpha- eki de atılır (Görev 20b)", () => {
  assert.equal(
    analizDosyaAdi("equiset-result-list-2026-12-18-alpha-0.01.xlsx", "Post test", "0.05", "tr"),
    "equiset-result-list-2026-12-18-analiz-Post test.xlsx",
  );
  assert.equal(
    analizDosyaAdi(sonucDosyaAdi("Liste 1.xlsx", GUN, "0.001", "en"), "kaygi", "0.05", "tr"),
    "equiset-result-Liste 1-2026-12-11-analiz-kaygi.xlsx",
  );
  // Ortadaki ve aracın yazmadığı (0,05) ek atılmaz.
  assert.equal(
    analizDosyaAdi("study-alpha-0.01-final.xlsx", "kaygi", "0.05", "tr"),
    "study-alpha-0.01-final-analiz-kaygi.xlsx",
  );
  assert.equal(
    analizDosyaAdi("study-alpha-0.05.xlsx", "kaygi", "0.05", "tr"),
    "study-alpha-0.05-analiz-kaygi.xlsx",
  );
});

test("analizDosyaAdi: ek yok → kök aynen kalır", () => {
  assert.equal(
    analizDosyaAdi("equiset-sonuc-liste-2026-12-18.xlsx", "kaygi", "0.05", "tr"),
    "equiset-sonuc-liste-2026-12-18-analiz-kaygi.xlsx",
  );
  assert.equal(analizDosyaAdi("calisma.xlsx", "kaygi", "0.01", "tr"), "calisma-analiz-kaygi-alfa-0.01.xlsx");
});

test("analizDosyaAdi: ek ortada (yeniden adlandırılmış) → ada dokunulmaz", () => {
  assert.equal(
    analizDosyaAdi("calisma-alfa-0.01-son.xlsx", "kaygi", "0.05", "tr"),
    "calisma-alfa-0.01-son-analiz-kaygi.xlsx",
  );
  // Aracın yazmadığı bir α eki (0,05) atılmaz.
  assert.equal(
    analizDosyaAdi("calisma-alfa-0.05.xlsx", "kaygi", "0.05", "tr"),
    "calisma-alfa-0.05-analiz-kaygi.xlsx",
  );
});

test("analizDosyaAdi: sütun adı güvenli karakterlere çevrilir; uzantı ayıklanmaz", () => {
  assert.equal(analizDosyaAdi("calisma.xlsx", "a/b:c*?", "0.05", "tr"), "calisma-analiz-a_b_c_.xlsx");
  assert.equal(analizDosyaAdi("calisma.xlsx", "Kaygı puanı", "0.05", "tr"), "calisma-analiz-Kaygı puanı.xlsx");
  // Görev 11 kararı 6: sütun adındaki nokta uzantı sayılmaz.
  assert.equal(analizDosyaAdi("calisma.xlsx", "Puan 1.5", "0.05", "tr"), "calisma-analiz-Puan 1.5.xlsx");
});

// Görev 20d (proje sahibi, 2 Ocak 2027): analiz dosyasının adı indirme anındaki arayüz dilinde
// kurulur. TR `{kök}-analiz-{sütun}[-alfa-0.01].xlsx`, EN `{kök}-analysis-{sütun}[-alpha-0.01].xlsx`.
test("analizDosyaAdi: İngilizce arayüzde -analysis- ve -alpha-", () => {
  assert.equal(
    analizDosyaAdi("equiset-result-list-2026-12-18-alpha-0.001.xlsx", "Final test", "0.01", "en"),
    "equiset-result-list-2026-12-18-analysis-Final test-alpha-0.01.xlsx",
  );
  assert.equal(
    analizDosyaAdi("equiset-result-list-2026-12-18.xlsx", "Final test", "0.05", "en"),
    "equiset-result-list-2026-12-18-analysis-Final test.xlsx",
  );
  // Türkçe sonuç dosyası İngilizce arayüzde: ad arayüzün dilinde.
  assert.equal(
    analizDosyaAdi("equiset-sonuc-liste-2026-12-18-alfa-0.01.xlsx", "kaygi", "0.01", "en"),
    "equiset-sonuc-liste-2026-12-18-analysis-kaygi-alpha-0.01.xlsx",
  );
  // Sütun adı temizlenince boş kalırsa dilin yedek adı.
  assert.equal(analizDosyaAdi("study.xlsx", "???", "0.05", "en"), "study-analysis-list.xlsx");
  assert.equal(analizDosyaAdi("calisma.xlsx", "???", "0.05", "tr"), "calisma-analiz-liste.xlsx");
});

test("sablonDosyaAdi", () => {
  assert.equal(sablonDosyaAdi("Liste 1.xlsx"), "equiset-ayarlar-Liste 1.json");
});
