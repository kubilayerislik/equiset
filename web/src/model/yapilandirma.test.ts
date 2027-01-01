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
  sablonOku,
  sablonYapilandirmadan,
  sablonYaz,
} from "../generated/wasm-pkg/equiset_wasm.js";
import { baslangicDurumu, indirge, type Durum, type Eylem } from "./durum.ts";
import { kalanIstegi, sablondanUygula, yapilandirmaKur } from "./yapilandirma.ts";
import type { SheetSchema } from "../tipler/cekirdek/SheetSchema.ts";
import type { SablonEslesmesi } from "../tipler/cekirdek/SablonEslesmesi.ts";
import type { ApaTablosu } from "../tipler/cekirdek/ApaTablosu.ts";
import { xlsxUret, type Hucre } from "../../e2e/xlsx-uret.ts";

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
      apa_goster: true,
    })),
    n_t: 12,
    n_c: 12,
    group_labels: ["Deney", "Kontrol"],
    p_a: "0.01",
    alfa: "0.05",
    missing: "mean_indicator",
    seed: "42",
    created_at_unix_ms: SIMDI,
    dil: "tr",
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
      // Kapalı bilgi türünü korur (APA tablosuna girer).
      ["secenek", false, false],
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
      tur: c.tur,
      dengelensin: !c.kimlik_adayi && c.tur !== "kullanilamaz",
      esit_dagit: false,
      birlestirmeler: c.index === 4 ? [{ from: ["Ankara", "İstanbul"], to: "Büyük" }] : [],
      ondalik_ayirici: "otomatik",
      apa_goster: true,
    })),
    dosyada_olmayan: [],
    bulunamayan_duzeyler: [],
    kimlik_cakismasi: null,
    kimlik_sutunu: sema.kimlik_onerisi,
    p_a: "0.001",
    alfa: "0.05",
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

/** Atayıcı kurulumu `AllocationConfig::dogrula`'yı çalıştırır; ihlal GECERSIZ_YAPILANDIRMA atar. */
function cekirdekDogrular(bayt: Uint8Array, d: Durum, ad: string) {
  const c = yapilandirmaKur(d, SIMDI);
  let a: Atayici | undefined;
  try {
    a = new Atayici(bayt, JSON.stringify(c));
  } catch (e) {
    const kod = (e as { kod?: string }).kod;
    assert.notEqual(kod, "GECERSIZ_YAPILANDIRMA", `${ad}: ${JSON.stringify(e)}`);
  } finally {
    a?.free();
  }
}

test("yapilandirma_dogrulama_kurallarina_uyar", () => {
  initSync({ module: readFileSync(PAKET) });
  // eksik-veri: kimlik, sayılar, seçenekler ve önerisi kullanılamaz olan bir tarih sütunu.
  const bayt = new Uint8Array(readFileSync(new URL("../../../testdata/eksik-veri.xlsx", import.meta.url)));
  const sema = JSON.parse(analyzeSheet(bayt, "Sheet1", 1)) as SheetSchema;
  assert.ok(sema.columns.some((c) => c.tur === "kullanilamaz" && !c.kimlik_adayi));
  const d = indirge(baslangicDurumu("42"), {
    tur: "dosyaOkundu",
    dosya: {
      ad: "eksik-veri.xlsx",
      baytlar: bayt.buffer as ArrayBuffer,
      sayfa: "Sheet1",
      baslikSatiri: 1,
      sema,
      girdiOzeti: girdiOzeti(bayt),
    },
  });
  const n = d.bilgiler.length;
  // Her sütunda her eylem dizisi: aç, kapat, tür değiştir, orantılı dağıt, kimlik yap; birlikte ve
  // ayrı ayrı. Her durumun yapılandırması çekirdek doğrulamasından geçmeli.
  const diziler = (i: number): Eylem[][] => [
    [{ tur: "bilgiAc", index: i }],
    [{ tur: "bilgiKapa", index: i }],
    [{ tur: "bilgiAc", index: i }, { tur: "tabakaDegistir", index: i, tabaka: true }],
    [
      { tur: "bilgiAc", index: i },
      { tur: "tabakaDegistir", index: i, tabaka: true },
      { tur: "turDegistir", index: i, yeniTur: "sayi" },
    ],
    [
      { tur: "bilgiAc", index: i },
      { tur: "tabakaDegistir", index: i, tabaka: true },
      { tur: "bilgiKapa", index: i },
    ],
    [{ tur: "turDegistir", index: i, yeniTur: "secenek" }, { tur: "bilgiAc", index: i }],
    [
      { tur: "bilgiAc", index: i },
      { tur: "tabakaDegistir", index: i, tabaka: true },
      { tur: "kimlikSec", index: i },
    ],
    [{ tur: "kimlikSec", index: null }, { tur: "bilgiAc", index: i }, { tur: "tabakaDegistir", index: i, tabaka: true }],
  ];
  let sayi = 0;
  for (let i = 0; i < n; i++)
    for (const [k, dizi] of diziler(i).entries()) {
      cekirdekDogrular(bayt, uygula(d, ...dizi), `sütun ${i}, dizi ${k}`);
      // Hepsi açık ve orantılı dağıtılan bir durumun üstüne de.
      const hepsi = uygula(
        d,
        { tur: "tumunuAcKapa" },
        ...d.bilgiler.map((b): Eylem => ({ tur: "tabakaDegistir", index: b.index, tabaka: true })),
      );
      cekirdekDogrular(bayt, uygula(hepsi, ...dizi), `hepsi açık; sütun ${i}, dizi ${k}`);
      sayi += 2;
    }
  assert.ok(sayi >= 8 * n * 2);
});

test("tek dolu + boş seçenek sütunu kapalıyken APA tablosuna girer (Review Focus 3)", () => {
  initSync({ module: readFileSync(PAKET) });
  const satirlar: Hucre[][] = [["Kimlik", "Yaş", "Gönüllü"]];
  for (let i = 0; i < 24; i++) satirlar.push([`K${i + 1}`, 18 + ((i * 7) % 40), i % 3 === 0 ? null : "Evet"]);
  const bayt = new Uint8Array(xlsxUret(satirlar));
  const sema = JSON.parse(analyzeSheet(bayt, "Veri", 1)) as SheetSchema;
  const d = indirge(baslangicDurumu("42"), {
    tur: "dosyaOkundu",
    dosya: { ad: "g.xlsx", baytlar: bayt.buffer as ArrayBuffer, sayfa: "Veri", baslikSatiri: 1, sema, girdiOzeti: girdiOzeti(bayt) },
  });
  assert.equal(d.bilgiler[2].acik, false);
  const c = yapilandirmaKur(d, SIMDI);
  assert.deepEqual([c.columns[2].tur, c.columns[2].dengelensin], ["secenek", false]);
  const a = new Atayici(bayt, JSON.stringify(c));
  try {
    assert.equal(a.step(1_000_000).kabul, true);
    const s = a.finish();
    const apa = JSON.parse(s.sonuclar[0].apa_tr) as { tr_virgul: ApaTablosu };
    const degiskenler = apa.tr_virgul.satirlar.map((r) => r.hucreler[0].map((p) => p.metin).join(""));
    assert.ok(degiskenler.some((m) => m.startsWith("Gönüllü")), degiskenler.join(" | "));
    // Dengelenmediği için denge raporunda yok.
    const rapor = JSON.parse(s.rapor) as { satirlar: { degisken: string }[] };
    assert.ok(rapor.satirlar.every((r) => !r.degisken.includes("Gönüllü")));
  } finally {
    a.free();
  }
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

/**
 * Görev 18 (spec §13), gerçek çekirdekle: kimlik benzeri sütunlar (sahte TC ve telefon) kapalı
 * ve gizli başlar; kullanıcı seçimleri atamada APA tablosuna ve şablon gidiş-dönüşüne geçer.
 */
function kimlikliDurum(): { d: Durum; bayt: Uint8Array } {
  initSync({ module: readFileSync(PAKET) });
  const satirlar: Hucre[][] = [["Kimlik", "Yaş", "TC", "Telefon", "Gelir"]];
  for (let i = 0; i < 30; i++)
    satirlar.push([
      `K${i + 1}`,
      18 + ((i * 7) % 40),
      10_000_000_000 + i * 7_919,
      5_320_000_000 + i * 53,
      100_000 + ((i * 1_013) % 9_000),
    ]);
  const bayt = new Uint8Array(xlsxUret(satirlar));
  const sema = JSON.parse(analyzeSheet(bayt, "Veri", 1)) as SheetSchema;
  const d = indirge(baslangicDurumu("42"), {
    tur: "dosyaOkundu",
    dosya: { ad: "k.xlsx", baytlar: bayt.buffer as ArrayBuffer, sayfa: "Veri", baslikSatiri: 1, sema, girdiOzeti: girdiOzeti(bayt) },
  });
  return { d, bayt };
}

const ozet = (d: Durum) => d.bilgiler.map((b) => [b.baslik, b.acik, b.apaGoster]);

test("kimlik benzeri sütunlar kapalı ve gizli başlar; seçimler APA tablosuna geçer (gerçek çekirdek)", () => {
  const { d, bayt } = kimlikliDurum();
  assert.deepEqual(ozet(d), [
    ["Kimlik", false, true],
    ["Yaş", true, true],
    ["TC", false, false],
    ["Telefon", false, false],
    ["Gelir", true, true],
  ]);
  // Kullanıcı: Telefon'u gösterir, Gelir'i kapatıp gizler. (Tam sayı yaşlarla 30 kişide 0,01
  // eşiğine ulaşılamıyor; 0,05 yeterli.)
  const d2 = uygula(
    d,
    { tur: "hassasiyet", p_a: "0.05" },
    { tur: "apaGosterDegistir", index: 3, goster: true },
    { tur: "bilgiKapa", index: 4 },
    { tur: "apaGosterDegistir", index: 4, goster: false },
  );
  const c = yapilandirmaKur(d2, SIMDI);
  assert.deepEqual(
    c.columns.map((s) => [s.header, s.tur, s.dengelensin, s.apa_goster]),
    [
      ["Kimlik", "kullanilamaz", false, true],
      ["Yaş", "sayi", true, true],
      ["TC", "sayi", false, false],
      ["Telefon", "sayi", false, true],
      ["Gelir", "sayi", false, false],
    ],
  );
  const a = new Atayici(bayt, JSON.stringify(c));
  try {
    assert.equal(a.step(1_000_000).kabul, true);
    const s = a.finish();
    const apa = JSON.parse(s.sonuclar[0].apa_tr) as { tr_virgul: ApaTablosu };
    const ilk = apa.tr_virgul.satirlar.map((r) => r.hucreler[0].map((p) => p.metin).join(""));
    assert.ok(ilk.some((m) => m.startsWith("Yaş")), ilk.join(" | "));
    assert.ok(ilk.some((m) => m.startsWith("Telefon")), ilk.join(" | "));
    assert.ok(!ilk.some((m) => m.startsWith("TC") || m.startsWith("Gelir")), ilk.join(" | "));
  } finally {
    a.free();
  }
});

test("şablon gidiş-dönüşü seçimi iki yönde korur; sürüm 1 şablonu 'göster' açar (gerçek çekirdek)", () => {
  const { d, bayt } = kimlikliDurum();
  const d2 = uygula(
    d,
    { tur: "apaGosterDegistir", index: 3, goster: true },
    { tur: "bilgiAc", index: 2 },
    { tur: "bilgiKapa", index: 4 },
    { tur: "apaGosterDegistir", index: 4, goster: false },
  );
  const metin = sablonYaz(sablonYapilandirmadan(JSON.stringify(yapilandirmaKur(d2, SIMDI)), "0.05"));
  const okunan = sablonOku(new TextEncoder().encode(metin));
  const analiz = new SayfaAnalizi(bayt, "Veri", 1);
  try {
    const e = JSON.parse(analiz.sablonEslestir(okunan)) as SablonEslesmesi;
    const d3 = indirge(d, { tur: "sablonYuklendi", ad: "s.json", metin, eslesme: e });
    // TC açık kaydedildi → açık; Telefon gösterildi; Gelir gizlendi.
    assert.deepEqual(ozet(d3), ozet(d2));
    assert.deepEqual(ozet(d3), [
      ["Kimlik", false, true],
      ["Yaş", true, true],
      ["TC", true, false],
      ["Telefon", false, true],
      ["Gelir", false, false],
    ]);

    // Sürüm 1 şablonu: TC ve Telefon kapalı (`unused`), kural gizlemez.
    const v1 = JSON.stringify({
      sablon_surumu: 1,
      sutunlar: [
        { baslik: "Kimlik", rol: "id", birlestirmeler: [], ondalik_ayirici: "otomatik" },
        { baslik: "Yaş", rol: "numeric", birlestirmeler: [], ondalik_ayirici: "otomatik" },
        { baslik: "TC", rol: "unused", birlestirmeler: [], ondalik_ayirici: "otomatik" },
        { baslik: "Telefon", rol: "unused", birlestirmeler: [], ondalik_ayirici: "otomatik" },
        { baslik: "Gelir", rol: "numeric", birlestirmeler: [], ondalik_ayirici: "otomatik" },
      ],
      p_a: "0.05",
      eksik: "mean_indicator",
      grup_etiketleri: ["Deney", "Kontrol"],
    });
    const e1 = JSON.parse(analiz.sablonEslestir(sablonOku(new TextEncoder().encode(v1)))) as SablonEslesmesi;
    const d4 = indirge(d, { tur: "sablonYuklendi", ad: "eski.json", metin: v1, eslesme: e1 });
    assert.deepEqual(ozet(d4), [
      ["Kimlik", false, true],
      ["Yaş", true, true],
      ["TC", false, true],
      ["Telefon", false, true],
      ["Gelir", true, true],
    ]);
    assert.deepEqual(
      yapilandirmaKur(d4, SIMDI).columns.map((s) => s.apa_goster),
      [true, true, true, true, true],
    );
  } finally {
    analiz.free();
  }
});
