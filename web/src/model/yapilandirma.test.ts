// yapilandirmaKur çıktısını derlenmiş WASM paketine (pnpm wasm) gerçekten verir; paket yoksa
// test başarısız olur (bkz. wasm-baglama.test.ts).
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import {
  initSync,
  Atayici,
  SayfaAnalizi,
  analyzeSheet,
  girdiOzeti,
} from "../generated/wasm-pkg/equiset_wasm.js";
import { baslangicDurumu, indirge, type Durum, type Eylem } from "./durum.ts";
import { kalanIstegi, sablondanUygula, yapilandirmaKur } from "./yapilandirma.ts";
import type { SheetSchema } from "../tipler/cekirdek/SheetSchema.ts";
import type { SablonEslesmesi } from "../tipler/cekirdek/SablonEslesmesi.ts";

const PAKET = new URL("../generated/wasm-pkg/equiset_wasm_bg.wasm", import.meta.url);
const KUCUK = new URL("../../../testdata/ornek-kucuk.xlsx", import.meta.url);
const SIMDI = 1_700_000_000_000;

function kucukDurum(): { d: Durum; bayt: Uint8Array } {
  initSync({ module: readFileSync(PAKET) });
  const bayt = new Uint8Array(readFileSync(KUCUK));
  const sema = JSON.parse(analyzeSheet(bayt, "Katılımcılar", 1)) as SheetSchema;
  const d = indirge(baslangicDurumu("42"), {
    tur: "dosyaOkundu",
    dosya: {
      ad: "ornek-kucuk.xlsx",
      baytlar: bayt.buffer as ArrayBuffer,
      sayfa: "Katılımcılar",
      baslikSatiri: 1,
      sema,
      girdiOzeti: girdiOzeti(bayt),
    },
  });
  return { d, bayt };
}

const uygula = (d: Durum, ...e: Eylem[]): Durum => e.reduce(indirge, d);

test("yapilandirmaKur: ornek-kucuk varsayılanları", () => {
  const { d } = kucukDurum();
  const c = yapilandirmaKur(d, SIMDI);
  assert.deepEqual(c, {
    input_name: "ornek-kucuk.xlsx",
    sheet: "Katılımcılar",
    header_row: 1,
    kimlik_sutunu: 0,
    columns: [
      ["Kimlik", "kullanilamaz", false],
      ["Yaş", "sayi", true],
      ["Cinsiyet", "secenek", true],
      ["Öğrenim düzeyi", "secenek", true],
      ["İl", "secenek", true],
      ["Şube", "secenek", true],
    ].map(([header, tur, dengelensin], index) => ({
      index,
      header,
      tur,
      dengelensin,
      esit_dagit: false,
      merges: [],
      ondalik_ayirici: "otomatik",
    })),
    n_t: 12,
    n_c: 12,
    group_labels: ["Deney", "Kontrol"],
    p_a: "0.01",
    alfa: "0.05",
    missing: "mean_indicator",
    seed: "42",
    created_at_unix_ms: SIMDI,
  });
});

test("yapilandirmaKur: çekirdek kabul eder (new Atayici) ve atama ilerler", () => {
  const { d, bayt } = kucukDurum();
  const d2 = uygula(
    d,
    { tur: "bilgiKapa", index: 3 },
    { tur: "tabakaDegistir", index: 5, tabaka: true },
    { tur: "grupAdi", grup: 0, ad: "Uygulama" },
  );
  const c = yapilandirmaKur(d2, SIMDI);
  assert.equal(c.kimlik_sutunu, 0);
  assert.deepEqual(
    c.columns.map((s) => [s.tur, s.dengelensin, s.esit_dagit]),
    [
      ["kullanilamaz", false, false],
      ["sayi", true, false],
      ["secenek", true, false],
      ["kullanilamaz", false, false],
      ["secenek", true, false],
      ["secenek", true, true],
    ],
  );
  const a = new Atayici(bayt, JSON.stringify(c));
  try {
    const p = a.step(5);
    assert.equal(p.cekim, 5);
  } finally {
    a.free();
  }
});

test("kalanIstegi: aynı sütunlar ve eksik yöntemi; çekirdek kabul eder", () => {
  const { d, bayt } = kucukDurum();
  const d2 = indirge(d, { tur: "eksikYontemi", eksik: "exclude_rows" });
  const istek = kalanIstegi(d2);
  assert.deepEqual(istek.columns, yapilandirmaKur(d2, SIMDI).columns);
  assert.equal(istek.missing, "exclude_rows");
  const s = new SayfaAnalizi(bayt, "Katılımcılar", 1);
  try {
    assert.deepEqual(JSON.parse(s.kalanKisi(JSON.stringify(istek))), { kalan: 25, eksik_nedeniyle: 0 });
  } finally {
    s.free();
  }
});

test("merges: öneri ya da şablondaki birleştirmeler; Ayrı tut → boş", () => {
  const { d } = kucukDurum();
  const sema = structuredClone(d.dosya!.sema);
  sema.columns[4].rare_merge = { from: ["Bursa", "Trabzon"], to: "Diğer" };
  let d2 = indirge(d, { tur: "dosyaOkundu", dosya: { ...d.dosya!, sema } });
  assert.deepEqual(yapilandirmaKur(d2, SIMDI).columns[4].merges, [
    { from: ["Bursa", "Trabzon"], to: "Diğer" },
  ]);
  d2 = indirge(d2, { tur: "digerDegistir", index: 4, birlestir: false });
  assert.deepEqual(yapilandirmaKur(d2, SIMDI).columns[4].merges, []);

  const e: SablonEslesmesi = {
    sutunlar: sema.columns.map((c) => ({
      index: c.index,
      baslik: c.header,
      durum: "eslesen",
      rol: c.kimlik_adayi
        ? "id"
        : c.tur === "sayi"
          ? "numeric"
          : c.tur === "secenek"
            ? "categorical"
            : "unused",
      birlestirmeler: c.index === 4 ? [{ from: ["Ankara", "İstanbul"], to: "Büyük" }] : [],
      ondalik_ayirici: "otomatik",
    })),
    dosyada_olmayan: [],
    bulunamayan_duzeyler: [],
    kimlik_cakismasi: null,
    p_a: "0.001",
    eksik: "exclude_rows",
    grup_etiketleri: ["A", "B"],
  };
  const d3 = indirge(d2, { tur: "sablonYuklendi", ad: "s.json", metin: "{}", eslesme: e });
  const c = yapilandirmaKur(d3, SIMDI);
  assert.deepEqual(c.columns[4].merges, [{ from: ["Ankara", "İstanbul"], to: "Büyük" }]);
  assert.deepEqual(c.columns[2].merges, []);
  // Şablonda birleştirmesi olmayan sütunda "Diğer" yeniden açılırsa dosyanın önerisi kullanılır.
  const semali = structuredClone(sema);
  semali.columns[3].rare_merge = { from: ["Önlisans", "Yüksek lisans"], to: "Diğer" };
  let d4 = indirge(d3, { tur: "dosyaOkundu", dosya: { ...d3.dosya!, sema: semali }, eslesme: e });
  assert.equal(d4.bilgiler[3].digerBirlestir, false);
  assert.deepEqual(yapilandirmaKur(d4, SIMDI).columns[3].merges, []);
  d4 = indirge(d4, { tur: "digerDegistir", index: 3, birlestir: true });
  assert.deepEqual(yapilandirmaKur(d4, SIMDI).columns[3].merges, [
    { from: ["Önlisans", "Yüksek lisans"], to: "Diğer" },
  ]);
  assert.equal(c.p_a, "0.001");
  assert.equal(c.missing, "exclude_rows");
  assert.deepEqual(c.group_labels, ["A", "B"]);
});

test("ondalık ayırıcı seçimi yapılandırmaya geçer", () => {
  const { d } = kucukDurum();
  const d2 = indirge(d, { tur: "ayiriciSec", index: 1, ayirici: "virgul" });
  assert.equal(yapilandirmaKur(d2, SIMDI).columns[1].ondalik_ayirici, "virgul");
});

test("sablondanUygula: p_a, eksik ve grup adları ön değer; geri kalanı değişmez", () => {
  const { d } = kucukDurum();
  const e = {
    p_a: "0.05",
    eksik: "exclude_rows",
    grup_etiketleri: ["Yeni", "Eski"],
  } as SablonEslesmesi;
  const d2 = sablondanUygula(e, d);
  assert.equal(d2.gelismis.p_a, "0.05");
  assert.equal(d2.gelismis.eksik, "exclude_rows");
  assert.equal(d2.gelismis.tohum, "42");
  assert.deepEqual(d2.gruplar.adlar, ["Yeni", "Eski"]);
  assert.equal(d2.bilgiler, d.bilgiler);
  assert.equal(d.gelismis.p_a, "0.01");
});
