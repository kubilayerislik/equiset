import { test } from "node:test";
import assert from "node:assert/strict";
import {
  TEKRAR_UYARISI,
  YENI_DOSYA_SORUSU,
  baslangicDurumu,
  calismaSuruyor,
  devamNedeni,
  grupHatalari,
  indirge,
  indirilmemisSonucVar,
  izinliEnIleri,
  cokSecenekBilgisi,
  apaKutusuVar,
  kimlikBenzeriNedeni,
  kilitNedeni,
  tekDegerBosIletisi,
  tekrarUyarisiMetni,
  bilgiUyarilari,
  sonucGrupAdlari,
  varsayilanCiftMi,
  yeniDosyaSorusu,
  type AlfaSonucu,
  type Durum,
  type Eylem,
} from "./durum.ts";
import { yapilandirmaKur } from "./yapilandirma.ts";
import { en } from "../metin/en.ts";
import { tr } from "../metin/tr.ts";
import { hataGosterimi } from "../hatalar.ts";

// metinler-v031.ts kalktı (Görev 7b); metinler Türkçe metin kümesinde, adlar aynı.
const COK_SECENEK_BILGISI = tr.bilgiler.cokSecenekBilgisi;
const KIMLIK_BENZERI_NEDENI = tr.bilgiler.kimlikBenzeriNedeni;
const TEK_DEGER_BOS_ILETISI = tr.bilgiler.tekDegerBos;
const YENI_DOSYA_SORUSU_ALFA = tr.sonuc.yeniDosyaSorusuAlfa;
import type { ColumnSchema } from "../tipler/cekirdek/ColumnSchema.ts";
import type { SheetSchema } from "../tipler/cekirdek/SheetSchema.ts";
import type { SablonEslesmesi } from "../tipler/cekirdek/SablonEslesmesi.ts";
import type { EslesenSutun } from "../tipler/cekirdek/EslesenSutun.ts";
import type { Tur } from "../tipler/cekirdek/Tur.ts";
import type { AllocationConfig } from "../tipler/cekirdek/AllocationConfig.ts";
import type { ApaTablosu } from "../tipler/cekirdek/ApaTablosu.ts";
import type { GrafikDegeri } from "../tipler/cekirdek/GrafikDegeri.ts";

// Sentetik şema: Kimlik (id), Yaş (sayı), Cinsiyet (2 düzey), Not (tarih benzeri, kullanılmaz),
// Maaş (sayı, ondalık belirsiz), Gelir (sayı, ondalık çelişkili), Meslek (nadir birleştirme önerisi).
function sutun(index: number, header: string, s: Partial<ColumnSchema> = {}): ColumnSchema {
  return {
    index,
    header,
    tur: "secenek",
    kimlik_adayi: false,
    kimlik_benzeri: false,
    missing: 0,
    distinct: 2,
    levels: [],
    rare_merge: null,
    ondalik: "Gereksiz",
    sayi_olmayan_sayisi: 0,
    sayi_olmayan_satirlar: [],
    sayi_olmayan_ornek: null,
    sayi_olmayan_tek_deger: true,
    ...s,
  };
}

function sema(sutunlar: ColumnSchema[], n_rows = 25): SheetSchema {
  return {
    headers: sutunlar.map((c) => c.header),
    n_rows,
    kimlik_onerisi: sutunlar.find((c) => c.kimlik_adayi)?.index ?? null,
    columns: sutunlar,
    warnings: [],
  };
}

const TEMEL = sema([
  sutun(0, "Kimlik", { kimlik_adayi: true }),
  sutun(1, "Yaş", { tur: "sayi" }),
  sutun(2, "Cinsiyet", { levels: [["K", 13], ["E", 12]] }),
  sutun(3, "Not", { tur: "kullanilamaz" }),
  sutun(4, "Meslek", {
    levels: [["Öğretmen", 20], ["Pilot", 1], ["Avukat", 1]],
    rare_merge: { from: ["Pilot", "Avukat"], to: { ozel: "diger" } },
  }),
]);

const ONDALIKLI = sema([
  sutun(0, "Kimlik", { kimlik_adayi: true }),
  sutun(1, "Maaş", { tur: "sayi", ondalik: { Belirsiz: { ornekler: ["12.500"] } } }),
  sutun(2, "Gelir", {
    tur: "sayi",
    ondalik: { Celiski: { nokta: ["3.5"], virgul: ["1.234,5"] } },
  }),
]);

function oku(s: SheetSchema = TEMEL, ozet = "a".repeat(64), d: Durum = baslangicDurumu("7")): Durum {
  return indirge(d, {
    tur: "dosyaOkundu",
    dosya: {
      ad: "liste.xlsx",
      baytlar: new ArrayBuffer(0),
      sayfa: "Sayfa1",
      baslikSatiri: 1,
      sema: s,
      girdiOzeti: ozet,
    },
  });
}

const uygula = (d: Durum, ...eylemler: Eylem[]): Durum => eylemler.reduce(indirge, d);
const kalan = (n: number): Eylem => ({ tur: "kalanGeldi", kalan: { kalan: n, eksik_nedeniyle: 0 } });

/** α başına ayırt edilebilir sahte sonuç (dosya baytı ve tablo). */
function alfaSonucu(n: number): AlfaSonucu {
  const tablo = { satirlar: [], sira: n } as unknown as ApaTablosu;
  const uc = { tr_virgul: tablo, tr_nokta: tablo, en: tablo };
  return {
    apa: { tr: uc, en: uc },
    xlsx: { tr: new Uint8Array([n]), en: new Uint8Array([n + 100]) },
  };
}
const SONUCLAR = { "0.05": alfaSonucu(1), "0.01": alfaSonucu(2), "0.001": alfaSonucu(3) };
const GRAFIK: GrafikDegeri[] = [
  { fark: "0,100", kontrol: "1,00", deney: "1,10", p: ",049", deney_ozet: "1,10 (0,50)", kontrol_ozet: "1,00 (0,40)" },
];

/** Görev 32: sütun başına eksik sayıları ("gruplara alma"). */
const EKSIK_SAYILARI = [
  { bilgi: "Yaş", sayi: 3 },
  { bilgi: "Burs", sayi: 24 },
];

function bitti(d: Durum): Durum {
  return indirge(d, {
    tur: "calismaBitti",
    rapor: { genel: { m: 0, a: null, r: 0, k: 0, p_a: 0.01, cekim: 1, n_t: 2, n_c: 2 }, satirlar: [] },
    uyarilar: [],
    kriter: { k: 0, k_etkin: 0, r: 0, k_etkin_denge: 0, r_denge: 0, sabit_sutunlar: [], a: null, p_a: 0.01 },
    sonuclar: SONUCLAR,
    grafik: { tr: GRAFIK, en: GRAFIK },
    eksikSayilari: EKSIK_SAYILARI,
    yapilandirma: {} as AllocationConfig,
  });
}

test("calismaBitti: üç α'nın sonuçları, grafik ve eksik sayıları sonuca geçer", () => {
  const d = bitti(oku());
  assert.equal(d.sonuc?.sonuclar, SONUCLAR);
  assert.equal(d.sonuc?.grafik.tr, GRAFIK);
  assert.equal(d.sonuc?.grafik.en, GRAFIK);
  assert.equal(d.sonuc?.eksikSayilari, EKSIK_SAYILARI);
});

// --- Varsayılanlar ---

test("varsayılanlar şemadan", () => {
  const d = oku();
  assert.equal(d.kimlik, 0);
  assert.deepEqual(
    d.bilgiler.map((b) => [
      b.baslik,
      b.acik,
      b.tur,
      b.onerilenTur,
      b.digerBirlestir,
      b.digerKullanici,
      b.ayirici,
      b.durum,
      b.onaylandi,
    ]),
    [
      ["Kimlik", false, "secenek", "secenek", false, false, "otomatik", "normal", true],
      ["Yaş", true, "sayi", "sayi", false, false, "otomatik", "normal", true],
      ["Cinsiyet", true, "secenek", "secenek", false, false, "otomatik", "normal", true],
      ["Not", false, "secenek", "kullanilamaz", false, false, "otomatik", "normal", true],
      ["Meslek", true, "secenek", "secenek", true, false, "otomatik", "normal", true],
    ],
  );
  assert.ok(d.bilgiler.every((b) => !("rol" in b)));
  assert.deepEqual(d.gruplar.adlar, ["Deney", "Kontrol"]);
  assert.equal(d.gruplar.n_t, 12);
  assert.equal(d.gruplar.n_c, 12);
  assert.equal(d.gelismis.p_a, "0.01");
  assert.equal(d.gelismis.eksik, "mean_indicator");
  assert.equal(d.gelismis.tohum, "7");
  assert.equal(d.kalan, null);
});

test("kalan gelince n_t = n_c = ⌊N/2⌋ (elle değiştirilmediyse)", () => {
  let d = uygula(oku(), kalan(21));
  assert.deepEqual([d.gruplar.n_t, d.gruplar.n_c], [10, 10]);
  d = uygula(d, { tur: "grupSayisi", grup: 0, sayi: 4 }, kalan(19));
  assert.deepEqual([d.gruplar.n_t, d.gruplar.n_c], [4, 10]);
  d = uygula(d, { tur: "esitBol" });
  assert.deepEqual([d.gruplar.n_t, d.gruplar.n_c], [9, 9]);
});

test("canlı sayım isteğini değiştiren eylem eski kalan sayısını siler", () => {
  let d = uygula(oku(), kalan(25));
  d = indirge(d, { tur: "grupAdi", grup: 0, ad: "A" });
  assert.notEqual(d.kalan, null);
  d = indirge(d, { tur: "eksikYontemi", eksik: "exclude_rows" });
  assert.equal(d.kalan, null);
  d = uygula(d, kalan(20), { tur: "bilgiKapa", index: 1 });
  assert.equal(d.kalan, null);
});

test("tumunuAcKapa iki yönlü; kimlik sütununa dokunmaz", () => {
  let d = indirge(oku(), { tur: "tumunuAcKapa" }); // Not kapalı → hepsini aç
  assert.deepEqual(d.bilgiler.map((b) => b.acik), [false, true, true, true, true]);
  d = indirge(d, { tur: "tumunuAcKapa" }); // hepsi açık → hepsini kapat
  assert.deepEqual(d.bilgiler.map((b) => b.acik), [false, false, false, false, false]);
  d = indirge(d, { tur: "tumunuAcKapa" });
  assert.deepEqual(d.bilgiler.map((b) => b.acik), [false, true, true, true, true]);
  assert.equal(d.kimlik, 0);
});

test("herkeste aynı sütun kapalı başlar; bilgiAc ve Tümü onu açmaz", () => {
  const ayni = sema([
    sutun(0, "Kimlik", { kimlik_adayi: true }),
    sutun(1, "Yaş", { tur: "sayi" }),
    sutun(2, "Şube", { tur: "kullanilamaz", distinct: 1 }),
  ]);
  let d = oku(ayni);
  assert.deepEqual(d.bilgiler.map((b) => b.acik), [false, true, false]);
  assert.equal(kilitNedeni(d, 2), "sabit");
  assert.equal(kilitNedeni(d, 1), null);
  d = indirge(d, { tur: "bilgiAc", index: 2 });
  assert.equal(d.bilgiler[2].acik, false);
  d = uygula(d, { tur: "tumunuAcKapa" }, { tur: "tumunuAcKapa" });
  assert.equal(d.bilgiler[2].acik, false);
  assert.equal(d.bilgiler[1].acik, true);
});

test("bilgiAc/Kapa, tabaka, diğer, ayırıcı, tür", () => {
  let d = uygula(
    oku(),
    { tur: "bilgiKapa", index: 2 },
    { tur: "tabakaDegistir", index: 4, tabaka: true },
    { tur: "digerDegistir", index: 4, birlestir: false },
    { tur: "turDegistir", index: 1, yeniTur: "secenek" },
  );
  assert.equal(d.bilgiler[2].acik, false);
  assert.equal(d.bilgiler[4].tabaka, true);
  assert.equal(d.bilgiler[4].digerBirlestir, false);
  assert.equal(d.bilgiler[4].digerKullanici, true);
  assert.equal(d.bilgiler[1].tur, "secenek");
  d = indirge(d, { tur: "bilgiAc", index: 2 });
  assert.equal(d.bilgiler[2].acik, true);
});

// --- Tür ve dengelensin (v0.3.1) ---

const SIMDI = 1_700_000_000_000;
const sutunAyari = (d: Durum, i: number) => {
  const c = yapilandirmaKur(d, SIMDI).columns[i];
  return [c.tur, c.dengelensin, c.esit_dagit];
};

test("kapali_bilgi_turunu_korur", () => {
  // Sayı → kapat → aç → sayı; yapılandırmada kapalıyken de tür "sayi".
  let d = indirge(oku(), { tur: "bilgiKapa", index: 1 });
  assert.equal(d.bilgiler[1].tur, "sayi");
  assert.deepEqual(sutunAyari(d, 1), ["sayi", false, false]);
  d = indirge(d, { tur: "bilgiAc", index: 1 });
  assert.equal(d.bilgiler[1].tur, "sayi");
  assert.deepEqual(sutunAyari(d, 1), ["sayi", true, false]);
  // Seçenek yapılan sayı da kapatılıp açılınca seçenek kalır.
  d = uygula(d, { tur: "turDegistir", index: 1, yeniTur: "secenek" }, { tur: "bilgiKapa", index: 1 });
  assert.deepEqual(sutunAyari(d, 1), ["secenek", false, false]);
  d = indirge(d, { tur: "bilgiAc", index: 1 });
  assert.deepEqual(sutunAyari(d, 1), ["secenek", true, false]);
});

test("kullanilamaz_onerilen_acilinca_secenek_kapatilinca_kullanilamaz", () => {
  // Not: tarih ya da 20'den fazla farklı değer (önerilen kullanılamaz), kilitli değil.
  let d = oku();
  assert.equal(d.bilgiler[3].acik, false);
  assert.deepEqual(sutunAyari(d, 3), ["kullanilamaz", false, false]);
  d = indirge(d, { tur: "bilgiAc", index: 3 });
  assert.equal(d.bilgiler[3].acik, true);
  assert.equal(d.bilgiler[3].tur, "secenek");
  assert.deepEqual(sutunAyari(d, 3), ["secenek", true, false]);
  d = indirge(d, { tur: "tabakaDegistir", index: 3, tabaka: true });
  assert.deepEqual(sutunAyari(d, 3), ["secenek", true, true]);
  d = indirge(d, { tur: "bilgiKapa", index: 3 });
  assert.deepEqual(sutunAyari(d, 3), ["kullanilamaz", false, false]);
  // Tümü de açar ve kapatır.
  d = indirge(d, { tur: "tumunuAcKapa" });
  assert.deepEqual(sutunAyari(d, 3), ["secenek", true, true]);
  d = indirge(d, { tur: "tumunuAcKapa" });
  assert.deepEqual(sutunAyari(d, 3), ["kullanilamaz", false, false]);
});

const KILITLI = sema(
  [
    sutun(0, "Kimlik", { kimlik_adayi: true }),
    sutun(1, "Yaş", { tur: "sayi" }),
    sutun(2, "Boş", { tur: "kullanilamaz", distinct: 0, missing: 25 }),
    sutun(3, "Şube", { tur: "kullanilamaz", distinct: 1 }),
    // Tek dolu seçenek + boş hücreler: herkeste aynı sayılmaz (önerisi seçenek), açılabilir.
    sutun(4, "Gönüllü", { tur: "secenek", distinct: 1, missing: 5 }),
  ],
  25,
);

test("bos_ve_sabit_sutun_kilitli", () => {
  let d = oku(KILITLI);
  assert.deepEqual(
    d.bilgiler.map((b) => kilitNedeni(d, b.index)),
    [null, null, "bos", "sabit", null],
  );
  assert.deepEqual(d.bilgiler.map((b) => b.acik), [false, true, false, false, false]);
  // Tek dolu + boş sütun kapalı başlar ama seçenek yazılır: APA tablosuna girer (Review Focus 3).
  assert.deepEqual(sutunAyari(d, 4), ["secenek", false, false]);
  d = uygula(d, { tur: "bilgiAc", index: 2 }, { tur: "bilgiAc", index: 3 });
  assert.deepEqual(d.bilgiler.map((b) => b.acik), [false, true, false, false, false]);
  d = uygula(d, { tur: "tumunuAcKapa" });
  assert.deepEqual(d.bilgiler.map((b) => b.acik), [false, true, false, false, true]);
  d = uygula(d, { tur: "tumunuAcKapa" }, { tur: "tumunuAcKapa" });
  assert.deepEqual(d.bilgiler.map((b) => b.acik), [false, true, false, false, true]);
  // Kilitli sütunlar yapılandırmada kullanılamaz, kapalı.
  assert.deepEqual(sutunAyari(d, 2), ["kullanilamaz", false, false]);
  assert.deepEqual(sutunAyari(d, 3), ["kullanilamaz", false, false]);
  assert.deepEqual(sutunAyari(d, 4), ["secenek", true, false]);
  d = indirge(d, { tur: "bilgiKapa", index: 4 });
  assert.deepEqual(sutunAyari(d, 4), ["secenek", false, false]);
});

// Görev 31a: tek değerli ve boş hücreli sütunun satırının altında ileti; sütun adı ve değer dosyadan.
test("tek değer + boş hücreli sütunda ileti; iki değer + boş ve boşsuz tek değerde yok", () => {
  const s = sema(
    [
      sutun(0, "Kimlik", { kimlik_adayi: true }),
      sutun(1, "Burs", { distinct: 1, missing: 5, levels: [["Evet", 20]] }),
      sutun(2, "Kulüp", { distinct: 2, missing: 5, levels: [["A", 12], ["B", 8]] }),
      sutun(3, "Şube", { tur: "kullanilamaz", distinct: 1, levels: [["A", 25]] }),
      sutun(4, "Boş", { tur: "kullanilamaz", distinct: 0, missing: 25 }),
    ],
    25,
  );
  let d = oku(s);
  const ileti = (index: number) => tekDegerBosIletisi(d, d.bilgiler[index]);
  assert.equal(
    ileti(1),
    // K8 (kesin metin, proje sahibi 27 Aralık 2026).
    "“Burs” sütununda tek bir değer (“Evet”) ve boş hücreler var. Boş hücreler eksik sayılır. Boşlar başka bir değer anlamına geliyorsa (örneğin “Hayır” ya da 0) bunu dosyaya açıkça yazın.",
  );
  assert.equal(ileti(1), TEK_DEGER_BOS_ILETISI("Burs", "Evet"));
  assert.equal(ileti(2), null);
  assert.equal(ileti(3), null);
  assert.equal(ileti(4), null);
  // Boşsuz tek değer: Görev 17'nin "herkeste aynı" kilidi sürer; tek değer + boş kilitli değil.
  assert.equal(kilitNedeni(d, 3), "sabit");
  assert.equal(kilitNedeni(d, 1), null);
  // İleti sütunun açık ya da kapalı olmasına bağlı değildir.
  d = indirge(d, { tur: "bilgiAc", index: 1 });
  assert.equal(d.bilgiler[1].acik, true);
  assert.equal(ileti(1), TEK_DEGER_BOS_ILETISI("Burs", "Evet"));
});

test("şablonda kapalı seçenek olan tek dolu + boş sütun kapalı seçenek kalır", () => {
  const e = eslesme({
    sutunlar: [
      { index: 0, baslik: "Kimlik", durum: "eslesen", ...alan("secenek", false), birlestirmeler: [], ondalik_ayirici: "otomatik" },
      { index: 1, baslik: "Yaş", durum: "eslesen", ...alan("sayi", true), birlestirmeler: [], ondalik_ayirici: "otomatik" },
      { index: 2, baslik: "Boş", durum: "eslesen", ...alan("kullanilamaz", false), birlestirmeler: [], ondalik_ayirici: "otomatik" },
      { index: 3, baslik: "Şube", durum: "eslesen", ...alan("kullanilamaz", false), birlestirmeler: [], ondalik_ayirici: "otomatik" },
      { index: 4, baslik: "Gönüllü", durum: "eslesen", ...alan("secenek", false), birlestirmeler: [], ondalik_ayirici: "otomatik" },
    ],
  });
  const d = indirge(oku(KILITLI), { tur: "sablonYuklendi", ad: "s.json", metin: "{}", eslesme: e });
  assert.equal(d.bilgiler[4].acik, false);
  assert.equal(kilitNedeni(d, 4), null);
  assert.deepEqual(sutunAyari(d, 4), ["secenek", false, false]);
  assert.equal(devamNedeni(d, 2), null);
});

test("kapali_secenek_varsayilan_birlestirme_yok", () => {
  // Meslek: dosyanın "Diğer" önerisi açılışta seçili, ama kullanıcının seçimi değil.
  let d = oku();
  const merges = (x: Durum) => yapilandirmaKur(x, SIMDI).columns[4].merges;
  assert.deepEqual(merges(d), [{ from: ["Pilot", "Avukat"], to: { ozel: "diger" } }]);
  d = indirge(d, { tur: "bilgiKapa", index: 4 });
  assert.equal(d.bilgiler[4].digerBirlestir, true);
  assert.equal(d.bilgiler[4].digerKullanici, false);
  assert.deepEqual(sutunAyari(d, 4), ["secenek", false, false]);
  assert.deepEqual(merges(d), []);
  // Yeniden açılınca öneri yine uygulanır.
  d = indirge(d, { tur: "bilgiAc", index: 4 });
  assert.deepEqual(merges(d), [{ from: ["Pilot", "Avukat"], to: { ozel: "diger" } }]);
});

test("kapali_secenek_kullanici_secimi_korunur", () => {
  const merges = (x: Durum) => yapilandirmaKur(x, SIMDI).columns[4].merges;
  // Kullanıcı açıkken "Ayrı tut" deyip yeniden "Birleştir" seçti: kendi seçimi, kapalıyken de yazılır.
  let d = uygula(
    oku(),
    { tur: "digerDegistir", index: 4, birlestir: false },
    { tur: "digerDegistir", index: 4, birlestir: true },
    { tur: "bilgiKapa", index: 4 },
  );
  assert.equal(d.bilgiler[4].digerKullanici, true);
  assert.deepEqual(merges(d), [{ from: ["Pilot", "Avukat"], to: { ozel: "diger" } }]);
  // "Ayrı tut" seçimi de korunur.
  d = uygula(oku(), { tur: "digerDegistir", index: 4, birlestir: false }, { tur: "bilgiKapa", index: 4 });
  assert.deepEqual(merges(d), []);
});

test("sablondan_gelen_birlestirme_kapali_sutunda_korunur", () => {
  const s = sema([
    sutun(0, "Kimlik", { kimlik_adayi: true }),
    sutun(1, "Meslek", {
      levels: [["Öğretmen", 20], ["Pilot", 3], ["Avukat", 2]],
      rare_merge: { from: ["Pilot", "Avukat"], to: { ozel: "diger" } },
    }),
  ]);
  const birlesme = [{ from: ["Pilot", "Avukat"], to: "Serbest" }];
  const e = eslesme({
    sutunlar: [
      { index: 0, baslik: "Kimlik", durum: "eslesen", ...alan("secenek", false), birlestirmeler: [], ondalik_ayirici: "otomatik" },
      { index: 1, baslik: "Meslek", durum: "eslesen", ...alan("secenek", false), birlestirmeler: birlesme, ondalik_ayirici: "otomatik" },
    ],
  });
  const d = indirge(oku(s), { tur: "sablonYuklendi", ad: "s.json", metin: "{}", eslesme: e });
  assert.equal(d.bilgiler[1].acik, false);
  assert.equal(d.bilgiler[1].digerKullanici, true);
  const c = yapilandirmaKur(d, SIMDI).columns[1];
  assert.deepEqual([c.tur, c.dengelensin, c.merges], ["secenek", false, birlesme]);
});

test("kimlik_dengelenmez_esit_dagitilmaz", () => {
  // Açık, orantılı dağıtılan bir seçenek kimlik yapılır: yapılandırmada kapalı ve orantılı dağıtılmaz.
  const d = uygula(
    oku(),
    { tur: "tabakaDegistir", index: 2, tabaka: true },
    { tur: "kimlikSec", index: 2 },
  );
  const c = yapilandirmaKur(d, SIMDI);
  assert.equal(c.kimlik_sutunu, 2);
  assert.deepEqual(sutunAyari(d, 2), ["secenek", false, false]);
  // Eski kimlik kapalı bilgi olarak türünü taşır.
  assert.deepEqual(sutunAyari(d, 0), ["secenek", false, false]);
  // Kimlik sütunu Bilgiler'den açılamaz.
  const d2 = indirge(d, { tur: "bilgiAc", index: 2 });
  assert.deepEqual(sutunAyari(d2, 2), ["secenek", false, false]);
});

test("çok seçenek bilgi satırı: kullanılamaz önerilen sütun açıkken, birleştirmelerden sonraki sayıyla", () => {
  const s = sema([
    sutun(0, "Kimlik", { kimlik_adayi: true }),
    sutun(1, "Meslek", { tur: "kullanilamaz", distinct: 40 }),
    sutun(2, "Şube", { tur: "kullanilamaz", distinct: 1 }),
    sutun(3, "Cinsiyet"),
    sutun(4, "Gönüllü", { tur: "secenek", distinct: 1, missing: 5 }),
  ]);
  let d = oku(s);
  assert.equal(cokSecenekBilgisi(d, d.bilgiler[1]), null);
  d = indirge(d, { tur: "bilgiAc", index: 1 });
  assert.equal(cokSecenekBilgisi(d, d.bilgiler[1]), COK_SECENEK_BILGISI("Meslek", 40));
  assert.equal(
    COK_SECENEK_BILGISI("Meslek", 40),
    "“Meslek” 40 farklı seçenek içeriyor. Bu kadar çok seçenek, öteki bilgilerin dengesini zayıflatabilir; az kişili seçenekleri birleştirmeyi düşünün.",
  );
  // Önerisi seçenek olan sütunda ve tek değerli (boşlu) sütunda yok.
  d = indirge(d, { tur: "bilgiAc", index: 4 });
  assert.equal(cokSecenekBilgisi(d, d.bilgiler[3]), null);
  assert.equal(cokSecenekBilgisi(d, d.bilgiler[4]), null);
  // Şablondan gelen birleştirme sayıyı düşürür (40 − 3 + 1).
  const e = eslesme({
    sutunlar: s.columns.map((c) => ({
      index: c.index,
      baslik: c.header,
      durum: "eslesen" as const,
      ...alan(c.index === 1 ? "secenek" : c.tur, c.index === 1),
      birlestirmeler: c.index === 1 ? [{ from: ["A", "B", "C"], to: { ozel: "diger" } }] : [],
      ondalik_ayirici: "otomatik" as const,
    })),
  });
  const d2 = indirge(oku(s), { tur: "sablonYuklendi", ad: "s.json", metin: "{}", eslesme: e });
  assert.equal(cokSecenekBilgisi(d2, d2.bilgiler[1]), COK_SECENEK_BILGISI("Meslek", 38));
});

// B2(a) (Görev 11 düzeltmesi; proje sahibinin kararları 2 ve 3, 26 Aralık): 20'den fazla seçenekli
// her seçenek sütununda, Meslek'teki gibi açıkken açık hâlin bilgisi, kapalıyken `COK_DUZEYLI`;
// aynı uyarı iki kez görünmez, kimlik sütununda yok.
const COK_DUZEYLI_MESLEK = { kod: "COK_DUZEYLI" as const, sutun: "Meslek", duzey_sayisi: 40 };
const B2_SEMA = sema([
  sutun(0, "Kimlik", { kimlik_adayi: true, tur: "kullanilamaz", distinct: 25 }),
  sutun(1, "Yaş", { tur: "sayi", distinct: 21 }),
  sutun(2, "Puan", { tur: "sayi", distinct: 20 }),
  sutun(3, "Meslek", { tur: "kullanilamaz", distinct: 40 }),
]);
/** Satırın çok seçenek iletileri: açık hâlin bilgisi ve gösterilen `COK_DUZEYLI` uyarıları. */
function cokSecenekIletileri(d: Durum, i: number) {
  const b = d.bilgiler[i];
  // Çekirdek şeması `COK_DUZEYLI`'yi yalnızca önerisi kullanılamaz olan metin sütununa yazar.
  const cekirdek = b.baslik === "Meslek" ? [COK_DUZEYLI_MESLEK] : [];
  return {
    bilgi: cokSecenekBilgisi(d, b),
    uyarilar: bilgiUyarilari(d, b, cekirdek).filter((u) => u.kod === "COK_DUZEYLI"),
  };
}

test("B2(a): sayıdan seçeneğe çevrilen sütun açıkken bilgi, kapalıyken uyarı; durum değişince ileti değişir", () => {
  let d = oku(B2_SEMA);
  assert.deepEqual(cokSecenekIletileri(d, 1), { bilgi: null, uyarilar: [] });
  d = uygula(d, { tur: "turDegistir", index: 1, yeniTur: "secenek" }, { tur: "turDegistir", index: 2, yeniTur: "secenek" });
  // Açık: Meslek'teki gibi açık hâlin bilgisi; uyarı yok.
  assert.deepEqual(cokSecenekIletileri(d, 1), { bilgi: COK_SECENEK_BILGISI("Yaş", 21), uyarilar: [] });
  // 20 seçenek eşiği aşmaz.
  assert.deepEqual(cokSecenekIletileri(d, 2), { bilgi: null, uyarilar: [] });
  // Kapalı: kapalı hâlin uyarısı, bir kez.
  d = indirge(d, { tur: "bilgiKapa", index: 1 });
  assert.deepEqual(cokSecenekIletileri(d, 1), {
    bilgi: null,
    uyarilar: [{ kod: "COK_DUZEYLI", sutun: "Yaş", duzey_sayisi: 21 }],
  });
  d = indirge(d, { tur: "bilgiAc", index: 1 });
  assert.deepEqual(cokSecenekIletileri(d, 1), { bilgi: COK_SECENEK_BILGISI("Yaş", 21), uyarilar: [] });
  // Sayıya dönünce ileti yok.
  d = indirge(d, { tur: "turDegistir", index: 1, yeniTur: "sayi" });
  assert.deepEqual(cokSecenekIletileri(d, 1), { bilgi: null, uyarilar: [] });
});

test("B2(a): önerisi kullanılamaz olan sütun (sayı kökenli değil) aynı kuralla; çekirdeğin uyarısı yinelenmez", () => {
  let d = oku(B2_SEMA);
  // Kapalı Meslek: çekirdeğin uyarısı tek başına.
  assert.deepEqual(cokSecenekIletileri(d, 3), { bilgi: null, uyarilar: [COK_DUZEYLI_MESLEK] });
  d = indirge(d, { tur: "bilgiAc", index: 3 });
  assert.deepEqual(cokSecenekIletileri(d, 3), { bilgi: COK_SECENEK_BILGISI("Meslek", 40), uyarilar: [] });
  d = indirge(d, { tur: "bilgiKapa", index: 3 });
  assert.deepEqual(cokSecenekIletileri(d, 3), { bilgi: null, uyarilar: [COK_DUZEYLI_MESLEK] });
  // Kimlik sütununda hiçbiri.
  assert.equal(d.kimlik, 0);
  assert.deepEqual(cokSecenekIletileri(d, 0), { bilgi: null, uyarilar: [] });
});

test("B2(a): şablondan seçenek olarak gelen sütunda da aynı kural", () => {
  const e = eslesme({
    sutunlar: B2_SEMA.columns.map((c) => ({
      index: c.index,
      baslik: c.header,
      durum: "eslesen" as const,
      ...alan(c.index === 1 || c.index === 3 ? "secenek" : c.tur, c.index === 1 || c.index === 3),
      birlestirmeler: [],
      ondalik_ayirici: "otomatik" as const,
    })),
    kimlik_sutunu: 0,
  });
  let d = indirge(oku(B2_SEMA), { tur: "sablonYuklendi", ad: "s.json", metin: "{}", eslesme: e });
  assert.equal(d.bilgiler[1].tur, "secenek");
  assert.deepEqual(cokSecenekIletileri(d, 1), { bilgi: COK_SECENEK_BILGISI("Yaş", 21), uyarilar: [] });
  assert.deepEqual(cokSecenekIletileri(d, 3), { bilgi: COK_SECENEK_BILGISI("Meslek", 40), uyarilar: [] });
  d = uygula(d, { tur: "bilgiKapa", index: 1 }, { tur: "bilgiKapa", index: 3 });
  assert.deepEqual(cokSecenekIletileri(d, 1), {
    bilgi: null,
    uyarilar: [{ kod: "COK_DUZEYLI", sutun: "Yaş", duzey_sayisi: 21 }],
  });
  assert.deepEqual(cokSecenekIletileri(d, 3), { bilgi: null, uyarilar: [COK_DUZEYLI_MESLEK] });
});

test("kapalı sayı sütununda ondalık belirsizliği ya da çelişkisi Devam'ı kilitlemez", () => {
  let d = uygula(oku(ONDALIKLI), { tur: "bilgiKapa", index: 1 }, { tur: "bilgiKapa", index: 2 });
  assert.equal(devamNedeni(d, 2), "En az bir bilgi seçin.");
  d = uygula(d, { tur: "bilgiKapa", index: 0 }, { tur: "kimlikSec", index: null });
  // Kimlik yok; kapalı sütunlarda ayırıcı seçilebilir ve yapılandırmaya yazılır.
  d = uygula(
    d,
    { tur: "ayiriciSec", index: 1, ayirici: "virgul" },
    { tur: "ayiriciSec", index: 2, ayirici: "nokta" },
  );
  const c = yapilandirmaKur(d, SIMDI).columns;
  assert.deepEqual(
    c.map((s) => [s.tur, s.dengelensin, s.ondalik_ayirici]),
    [
      ["secenek", false, "otomatik"],
      ["sayi", false, "virgul"],
      ["sayi", false, "nokta"],
    ],
  );
});

// --- Tekrar uyarısı ---

test("TEKRAR_UYARISI metni birebir", () => {
  assert.equal(
    TEKRAR_UYARISI,
    "Bu dosya için bu oturumda daha önce de gruplar oluşturdunuz. Her çalışma için tek bir sonuç kullanın; beğenileni seçmek sonuçları yanıltabilir.",
  );
});

test("yeniTohum: önce atama yoksa uyarı yok, tohum eylemden gelir", () => {
  const d = indirge(oku(), { tur: "yeniTohum", tohum: "99" });
  assert.equal(d.gelismis.tohum, "99");
  assert.equal(d.tekrarUyarisi, false);
  assert.equal(tekrarUyarisiMetni(d), null);
});

test("yeniTohum: bu oturumda atanmış dosyada uyarı (aynı metin)", () => {
  let d = bitti(oku());
  assert.equal(d.tekrarUyarisi, false);
  assert.equal(tekrarUyarisiMetni(d), null);
  d = indirge(d, { tur: "yeniTohum", tohum: "100" });
  assert.equal(d.tekrarUyarisi, true);
  assert.equal(tekrarUyarisiMetni(d), TEKRAR_UYARISI);
});

test("calismaBitti: aynı özet ikinci kez → tekrar uyarısı (aynı metin); başka dosya → yok", () => {
  let d = bitti(oku());
  assert.ok(d.oturumOzetleri.has("a".repeat(64)));
  assert.equal(d.tekrarUyarisi, false);
  d = bitti(d);
  assert.equal(d.tekrarUyarisi, true);
  assert.equal(tekrarUyarisiMetni(d), TEKRAR_UYARISI);
  // "Yeni dosyayla başla" oturum özetlerini korur.
  d = indirge(d, { tur: "sifirla", tohum: "5" });
  assert.equal(d.tekrarUyarisi, false);
  assert.equal(d.dosya, null);
  assert.equal(d.gelismis.tohum, "5");
  const baska = bitti(oku(TEMEL, "b".repeat(64), d));
  assert.equal(baska.tekrarUyarisi, false);
  const ayni = bitti(oku(TEMEL, "a".repeat(64), d));
  assert.equal(ayni.tekrarUyarisi, true);
});

// --- Çalışma ve sonuç ---

// Görev 12b/12c (proje sahibi, 27 Aralık 2026): `AZAMI_CEKIM_ASILDI` iletisi hatayı üreten
// atamanın kendi hassasiyetine göre seçilir; ekrandaki o anki hassasiyet (atama sürerken ya da
// hatadan sonra değiştirilmiş olsa da) iletiyi değiştirmez.
for (const [atama, ekran] of [["0.05", "0.001"], ["0.001", "0.05"]] as const) {
  test(`çalışma hatası atamanın hassasiyetini (${atama}) saklar; sürerken ${ekran} seçmek onu değiştirmez`, () => {
    let d = uygula(oku(), { tur: "hassasiyet", p_a: atama }, { tur: "calismaBasladi" });
    d = uygula(
      d,
      { tur: "hassasiyet", p_a: ekran },
      { tur: "calismaHata", kod: "AZAMI_CEKIM_ASILDI", ayrinti: "", hassasiyet: atama },
    );
    const h = d.calisma.tur === "hata" ? d.calisma : null;
    assert.equal(h?.hassasiyet, atama);
    assert.equal(
      hataGosterimi(h!, "tr", { hassasiyet: h!.hassasiyet }).metin,
      atama === "0.05" ? tr.hata.azamiCekim05 : tr.hata.metinler.AZAMI_CEKIM_ASILDI,
    );
    d = indirge(d, { tur: "hassasiyet", p_a: ekran });
    assert.equal(d.calisma.tur === "hata" ? d.calisma.hassasiyet : null, atama);
  });
}

test("çalışma geçişleri ve indirildi", () => {
  let d = uygula(oku(), { tur: "calismaBasladi" });
  assert.equal(d.calisma.tur, "kurulum");
  d = uygula(d, { tur: "calismaKurulumBitti" }, { tur: "calismaIlerleme", cekim: 3, enIyiM: 1.5 });
  assert.deepEqual(d.calisma, { tur: "cekim", cekim: 3, enIyiM: 1.5 });
  d = indirge(d, { tur: "calismaIptal" });
  assert.deepEqual(d.calisma, { tur: "iptal" });
  d = uygula(d, { tur: "calismaBasladi" }, { tur: "calismaHata", kod: "KABUL_YOK", ayrinti: "", hassasiyet: "0.01" });
  // Görev 12b: hatayla birlikte atamanın hassasiyeti saklanır (`AZAMI_CEKIM_ASILDI`'nın biçimi).
  assert.deepEqual(d.calisma, { tur: "hata", kod: "KABUL_YOK", ayrinti: "", hassasiyet: "0.01" });
  d = bitti(d);
  assert.equal(d.calisma.tur, "bitti");
  assert.deepEqual(d.sonuc?.indirilenler, []);
  d = indirge(d, { tur: "indirildi" });
  assert.deepEqual(d.sonuc?.indirilenler, ["0.05"]);
  // Aynı α'nın yeniden indirilmesi listeyi uzatmaz.
  assert.deepEqual(indirge(d, { tur: "indirildi" }).sonuc?.indirilenler, ["0.05"]);
});

// --- α seçimi (v0.3.1 §6.1) ---

test("alfa_degisince_indirme_uyarisi_yeniden_cikar", () => {
  let d = uygula(bitti(oku()), { tur: "indirildi" });
  assert.equal(indirilmemisSonucVar(d), false);
  d = indirge(d, { tur: "alfaSec", alfa: "0.01" });
  assert.equal(indirilmemisSonucVar(d), true, "0,01'in dosyası indirilmedi");
  // İndirilmiş α'ya dönünce uyarı yok; öteki α indirilince onda da yok.
  assert.equal(indirilmemisSonucVar(indirge(d, { tur: "alfaSec", alfa: "0.05" })), false);
  d = indirge(d, { tur: "indirildi" });
  assert.deepEqual(d.sonuc?.indirilenler, ["0.05", "0.01"]);
  assert.equal(indirilmemisSonucVar(d), false);
  assert.equal(indirilmemisSonucVar(indirge(d, { tur: "alfaSec", alfa: "0.001" })), true);
  // Yeni atamanın hiçbir dosyası indirilmiş sayılmaz.
  assert.deepEqual(bitti(d).sonuc?.indirilenler, []);
  assert.equal(indirilmemisSonucVar(bitti(d)), true);
});

test("alfa_varsayilan_sablondan", () => {
  assert.equal(bitti(oku()).sonuc?.alfa, "0.05");
  assert.equal(bitti(sablonla(eslesme({ alfa: "0.001" }))).sonuc?.alfa, "0.001");
  const kaldirildi = indirge(sablonla(eslesme({ alfa: "0.001" })), { tur: "sablonKaldir" });
  assert.equal(bitti(kaldirildi).sonuc?.alfa, "0.05");
});

test("alfaSec: yalnızca seçili α değişir; tekrar uyarısı çıkmaz, sonuç yokken etkisiz", () => {
  const d = uygula(oku(), kalan(25));
  assert.equal(indirge(d, { tur: "alfaSec", alfa: "0.01" }), d);
  const s = bitti(d);
  const y = indirge(s, { tur: "alfaSec", alfa: "0.01" });
  assert.equal(y.tekrarUyarisi, false);
  assert.deepEqual(y, { ...s, sonAlfa: "0.01", sonuc: { ...s.sonuc, alfa: "0.01" } });
});

// `sonAlfa`: Gruplar'ın şablona yazdığı ve yeni atamanın başladığı α; sonuçtan bağımsızdır.

test("sonAlfa: sonuç yokken şablonun α'sı, şablonsuz 0,05", () => {
  assert.equal(baslangicDurumu("1").sonAlfa, "0.05");
  assert.equal(oku().sonAlfa, "0.05");
  assert.equal(sablonla(eslesme({ alfa: "0.01" })).sonAlfa, "0.01");
  // Eşleşme dosyayla birlikte gelirse de (şablon önce yüklendi).
  const bekleyen = indirge(baslangicDurumu("1"), { tur: "sablonYuklendi", ad: "s.json", metin: "{}", eslesme: null });
  assert.equal(bekleyen.sonAlfa, "0.05");
  const okunan = indirge(bekleyen, { tur: "dosyaOkundu", dosya: oku(SABLONLU).dosya!, eslesme: eslesme({ alfa: "0.001" }) });
  assert.equal(okunan.sonAlfa, "0.001");
});

test("sonAlfa: sonuç 0,01 iken yüklenen 0,001'lik şablon geçerli olur; eldeki sonucun α'sı değişmez", () => {
  const s = indirge(bitti(oku(SABLONLU)), { tur: "alfaSec", alfa: "0.01" });
  assert.equal(s.sonAlfa, "0.01");
  const d = indirge(s, { tur: "sablonYuklendi", ad: "s.json", metin: "{}", eslesme: eslesme({ alfa: "0.001" }) });
  assert.equal(d.sonAlfa, "0.001");
  assert.equal(d.sonuc?.alfa, "0.01");
  assert.equal(bitti(d).sonuc?.alfa, "0.001");
});

test("sonAlfa: yeniden atama son seçilen α ile başlar; dosyası indirilmemiş sayılır", () => {
  const s = uygula(bitti(oku()), { tur: "alfaSec", alfa: "0.01" }, { tur: "indirildi" });
  const y = bitti(s);
  assert.equal(y.sonuc?.alfa, "0.01");
  assert.equal(indirilmemisSonucVar(y), true);
});

test("sonAlfa: şablon kaldırılınca, sıfırlamada ve yeni dosyada 0,05", () => {
  const s = indirge(bitti(sablonla(eslesme({ alfa: "0.001" }))), { tur: "alfaSec", alfa: "0.01" });
  assert.equal(indirge(s, { tur: "sablonKaldir" }).sonAlfa, "0.05");
  assert.equal(indirge(s, { tur: "sifirla", tohum: "2" }).sonAlfa, "0.05");
  // Yeni dosya, Dosya ekranının eylem sırasıyla: önce sıfırlanır, sonra okunur.
  const sablonsuz = indirge(bitti(oku()), { tur: "alfaSec", alfa: "0.01" });
  const sifir = uygula(sablonsuz, { tur: "sifirla", tohum: "2" }, { tur: "dosyaOkunuyor" });
  assert.equal(oku(TEMEL, "b".repeat(64), sifir).sonAlfa, "0.05");
});

test("sonAlfa: aynı dosyanın başlık satırı ya da sayfası değişince korunur (pₐ ve tohum gibi)", () => {
  const s = uygula(bitti(oku()), { tur: "alfaSec", alfa: "0.01" }, { tur: "hassasiyet", p_a: "0.001" });
  for (const degisiklik of [{ baslikSatiri: 2 }, { sayfa: "Sayfa2" }]) {
    const y = uygula(s, { tur: "dosyaOkunuyor" }, { tur: "dosyaOkundu", dosya: { ...s.dosya!, ...degisiklik } });
    assert.equal(y.sonuc, null);
    assert.deepEqual([y.sonAlfa, y.gelismis], ["0.01", s.gelismis]);
    assert.equal(bitti(y).sonuc?.alfa, "0.01");
  }
});

test("yeniDosyaSorusu: hiç indirilmediyse genel soru; başka α'nın dosyası indirildiyse seçili α'yı anar", () => {
  const s = bitti(oku());
  assert.equal(yeniDosyaSorusu(s), YENI_DOSYA_SORUSU);
  assert.equal(yeniDosyaSorusu(indirge(s, { tur: "alfaSec", alfa: "0.01" })), YENI_DOSYA_SORUSU);
  const y = uygula(s, { tur: "indirildi" }, { tur: "alfaSec", alfa: "0.001" });
  assert.equal(yeniDosyaSorusu(y), YENI_DOSYA_SORUSU_ALFA("0.001"));
  assert.match(yeniDosyaSorusu(y), /α = 0,001/);
});

test("izinliEnIleri", () => {
  const bos = baslangicDurumu("1");
  assert.equal(izinliEnIleri(bos), 1);
  const d = oku();
  assert.equal(izinliEnIleri(d), 3);
  assert.equal(izinliEnIleri(bitti(d)), 5);
});

// --- devamNedeni: Adım 1 ---

test("Adım 1: dosya yok", () => {
  assert.equal(devamNedeni(baslangicDurumu("1"), 1), "Önce bir dosya seçin.");
});

test("Adım 1: okunuyor", () => {
  const d = indirge(baslangicDurumu("1"), { tur: "dosyaOkunuyor" });
  assert.equal(devamNedeni(d, 1), "Dosya okunuyor…");
  const iptal = indirge(d, { tur: "dosyaOkunamadi" });
  assert.equal(devamNedeni(iptal, 1), "Önce bir dosya seçin.");
  assert.equal(devamNedeni(oku(), 1), null);
});

test("Adım 1: şablon eşleştirilirken Devam pasif; eşleşince ya da şablon kaldırılınca etkin", () => {
  let d = indirge(baslangicDurumu("1"), { tur: "sablonYuklendi", ad: "s.json", metin: "{}", eslesme: null });
  assert.equal(devamNedeni(d, 1), "Önce bir dosya seçin.");
  // Dosya eşleşmesiz okundu (şablon sonradan eşleştirilecek).
  d = oku(TEMEL, "a".repeat(64), d);
  assert.equal(d.sablon?.eslesme, null);
  assert.equal(devamNedeni(d, 1), "Ayarlar eşleştiriliyor…");
  assert.equal(izinliEnIleri(d), 1);
  // Eşleşme hatası: şablon kaldırılır, Devam etkinleşir.
  const kaldirildi = indirge(d, { tur: "sablonKaldir" });
  assert.equal(kaldirildi.sablon, null);
  assert.equal(devamNedeni(kaldirildi, 1), null);
  assert.equal(izinliEnIleri(kaldirildi), 3);
  // Eşleşme geldi.
  const e = eslesme();
  const eslesti = indirge(d, { tur: "sablonYuklendi", ad: "s.json", metin: "{}", eslesme: e });
  assert.equal(devamNedeni(eslesti, 1), null);
});

// --- devamNedeni: Adım 2 ---

test("Adım 2: ayırıcı seçimi bekleyen açık sütun; seçim sonrası sıradaki neden", () => {
  let d = oku(ONDALIKLI);
  assert.equal(devamNedeni(d, 2), "Maaş sütunu için bir seçim yapın.");
  d = indirge(d, { tur: "ayiriciSec", index: 1, ayirici: "virgul" });
  assert.notEqual(devamNedeni(d, 2), "Maaş sütunu için bir seçim yapın.");
});

test("Adım 2: çelişkili açık sütun; kapatınca geçer", () => {
  let d = indirge(oku(ONDALIKLI), { tur: "ayiriciSec", index: 1, ayirici: "nokta" });
  assert.equal(
    devamNedeni(d, 2),
    "Gelir sütunundaki sayılar okunamıyor; bu bilgiyi kapatın ya da dosyayı düzeltin.",
  );
  d = indirge(d, { tur: "bilgiKapa", index: 2 });
  assert.equal(devamNedeni(d, 2), null);
});

test("Adım 2: belirsiz sütun kategorik açıksa engellemez", () => {
  const d = uygula(
    oku(ONDALIKLI),
    { tur: "turDegistir", index: 1, yeniTur: "secenek" },
    { tur: "bilgiKapa", index: 2 },
  );
  assert.equal(devamNedeni(d, 2), null);
});

// Şablon: Kimlik eşleşir, Yaş gözden geçir, Bölüm yeni.
const SABLONLU = sema([
  sutun(0, "Kimlik", { kimlik_adayi: true }),
  sutun(1, "Yaş", { tur: "secenek" }),
  sutun(2, "Bölüm"),
  sutun(3, "Öğrenci No", { kimlik_adayi: true }),
]);

/** Eşleşen sütunun tür ve dengeleme alanları (orantılı dağıtım yok). */
function alan(
  tur: Tur,
  dengelensin: boolean,
  apa_goster = true,
): Pick<EslesenSutun, "tur" | "dengelensin" | "esit_dagit" | "apa_goster"> {
  return { tur, dengelensin, esit_dagit: false, apa_goster };
}

function eslesme(s: Partial<SablonEslesmesi> = {}): SablonEslesmesi {
  return {
    sutunlar: [
      { index: 0, baslik: "Kimlik", durum: "eslesen", ...alan("secenek", false), birlestirmeler: [], ondalik_ayirici: "otomatik" },
      { index: 1, baslik: "Yaş", durum: "gozden_gecir", ...alan("sayi", true), birlestirmeler: [], ondalik_ayirici: "otomatik" },
      { index: 2, baslik: "Bölüm", durum: "yeni", ...alan("secenek", true), birlestirmeler: [], ondalik_ayirici: "otomatik" },
      { index: 3, baslik: "Öğrenci No", durum: "gozden_gecir", ...alan("kullanilamaz", false), birlestirmeler: [], ondalik_ayirici: "otomatik" },
    ],
    dosyada_olmayan: [],
    bulunamayan_duzeyler: [],
    kimlik_cakismasi: null,
    kimlik_sutunu: 0,
    p_a: "0.05",
    alfa: "0.05",
    eksik: "exclude_rows",
    grup_etiketleri: ["Uygulama", "Karşılaştırma"],
    ...s,
  };
}

function sablonla(e: SablonEslesmesi): Durum {
  return indirge(oku(SABLONLU), { tur: "sablonYuklendi", ad: "eski.json", metin: "{}", eslesme: e });
}

test("şablon varsayılanları: durum, onay, ön değerler", () => {
  const d = sablonla(eslesme());
  assert.equal(d.kimlik, 0);
  assert.deepEqual(
    d.bilgiler.map((b) => [b.baslik, b.durum, b.onaylandi, b.acik, b.tur, b.tabaka]),
    [
      ["Kimlik", "normal", true, false, "secenek", false],
      ["Yaş", "gozden_gecir", false, true, "sayi", false],
      ["Bölüm", "yeni", false, true, "secenek", false],
      ["Öğrenci No", "gozden_gecir", false, false, "secenek", false],
    ],
  );
  const c = yapilandirmaKur(d, SIMDI);
  assert.equal(c.kimlik_sutunu, 0);
  assert.deepEqual(
    c.columns.map((s) => [s.tur, s.dengelensin, s.esit_dagit]),
    [
      ["secenek", false, false],
      ["sayi", true, false],
      ["secenek", true, false],
      ["secenek", false, false],
    ],
  );
  assert.equal(d.gelismis.p_a, "0.05");
  assert.equal(d.gelismis.eksik, "exclude_rows");
  assert.deepEqual(d.gruplar.adlar, ["Uygulama", "Karşılaştırma"]);
  assert.equal(d.kimlikSorusu, null);
  const geri = indirge(d, { tur: "sablonKaldir" });
  assert.equal(geri.sablon, null);
  assert.deepEqual(geri.bilgiler.map((b) => b.durum), ["normal", "normal", "normal", "normal"]);
  assert.equal(geri.gelismis.p_a, "0.01");
});

test("Adım 2: onaylanmamış yeni/gözden geçir sütun", () => {
  let d = sablonla(eslesme());
  // Gözden geçirilecek sütun varken sayım "yeni" demez (şablon bandının sözüyle).
  assert.equal(devamNedeni(d, 2), "3 bilgiyi gözden geçirip onaylayın.");
  d = uygula(d, { tur: "yeniOnayla", index: 1 }, { tur: "yeniOnayla", index: 3 });
  assert.equal(devamNedeni(d, 2), "Yeni 1 bilgiyi onaylayın.");
  d = indirge(d, { tur: "yeniOnayla", index: 2 });
  assert.equal(devamNedeni(d, 2), null);
});

test("şablon: dosyanın kullanılamaz önerdiği, gözden geçir işaretli kapalı sütun yeni sayılmaz", () => {
  // Şablonda açık seçenek; dosyada herkeste aynı → çekirdek kullanılamaz + kapalı + gözden geçir.
  const s = sema([
    sutun(0, "Kimlik", { kimlik_adayi: true }),
    sutun(1, "Yaş", { tur: "sayi" }),
    sutun(2, "Şube", { tur: "kullanilamaz", distinct: 1 }),
  ]);
  const e = eslesme({
    sutunlar: [
      { index: 0, baslik: "Kimlik", durum: "eslesen", ...alan("secenek", false), birlestirmeler: [], ondalik_ayirici: "otomatik" },
      { index: 1, baslik: "Yaş", durum: "eslesen", ...alan("sayi", true), birlestirmeler: [], ondalik_ayirici: "otomatik" },
      { index: 2, baslik: "Şube", durum: "gozden_gecir", ...alan("kullanilamaz", false), birlestirmeler: [], ondalik_ayirici: "otomatik" },
    ],
  });
  let d = indirge(oku(s), { tur: "sablonYuklendi", ad: "s.json", metin: "{}", eslesme: e });
  assert.equal(d.bilgiler[2].acik, false);
  assert.equal(kilitNedeni(d, 2), "sabit");
  assert.equal(devamNedeni(d, 2), "1 bilgiyi gözden geçirip onaylayın.");
  assert.deepEqual(sutunAyari(d, 2), ["kullanilamaz", false, false]);
  d = indirge(d, { tur: "yeniOnayla", index: 2 });
  assert.equal(devamNedeni(d, 2), null);
});

const CAKISMALI = eslesme({
  kimlik_cakismasi: { sablondaki: "Kimlik", yeni: "Öğrenci No", geri_cekildi: true },
});

function onayli(d: Durum): Durum {
  return uygula(d, { tur: "yeniOnayla", index: 1 }, { tur: "yeniOnayla", index: 2 });
}

test("Adım 2: kimlik sorusu açık, ön seçim yok; yanıtsız Devam pasif", () => {
  const d = onayli(sablonla(CAKISMALI));
  assert.deepEqual(d.kimlikSorusu, {
    sablondaki: "Kimlik",
    yeni: "Öğrenci No",
    sablondakiIndex: 0,
    yeniIndex: 3,
  });
  assert.equal(d.kimlik, null);
  assert.equal(devamNedeni(d, 2), "Kişileri tanıtan sütunu seçin.");
  // Başka eylemler soruyu kapatmaz.
  const d2 = uygula(d, { tur: "tumunuAcKapa" }, { tur: "tumunuAcKapa" });
  assert.notEqual(d2.kimlikSorusu, null);
});

for (const [secilen, diger] of [
  [0, 3],
  [3, 0],
] as const) {
  test(`kimlik sorusu: ${secilen} seçilir → tek kimlik, diğeri kapalı, soru kapanır`, () => {
    const d = indirge(onayli(sablonla(CAKISMALI)), { tur: "kimlikSec", index: secilen });
    assert.equal(d.kimlik, secilen);
    assert.equal(d.kimlikSorusu, null);
    assert.equal(d.bilgiler[diger].acik, false);
    assert.equal(d.bilgiler[secilen].acik, false);
    assert.equal(devamNedeni(d, 2), null);
  });
}

test("kimlik çakışması geri çekilmediyse (şablonun kimliği dosyada yok) soru açılmaz", () => {
  const e = eslesme({
    kimlik_cakismasi: { sablondaki: "Numara", yeni: "Öğrenci No", geri_cekildi: false },
  });
  e.sutunlar[0] = { ...e.sutunlar[0], ...alan("secenek", true) };
  e.kimlik_sutunu = 3;
  const d = sablonla(e);
  assert.equal(d.kimlikSorusu, null);
  assert.equal(d.kimlik, 3);
});

test("Adım 2: açık bilgi yok", () => {
  const d = uygula(oku(), { tur: "tumunuAcKapa" }, { tur: "tumunuAcKapa" });
  assert.equal(devamNedeni(d, 2), "En az bir bilgi seçin.");
});

test("Adım 2: kimlik yoksa engellemez", () => {
  const d = indirge(oku(), { tur: "kimlikSec", index: null });
  assert.equal(d.kimlik, null);
  assert.equal(devamNedeni(d, 2), null);
});

test("Adım 2: öncelik sırası (ayırıcı → çelişki → onay)", () => {
  const s = sema([
    sutun(0, "Gelir", { tur: "sayi", ondalik: { Celiski: { nokta: ["3.5"], virgul: ["1.234,5"] } } }),
    sutun(1, "Maaş", { tur: "sayi", ondalik: { Belirsiz: { ornekler: ["12.500"] } } }),
  ]);
  const e = eslesme({
    sutunlar: [
      { index: 0, baslik: "Gelir", durum: "yeni", ...alan("sayi", true), birlestirmeler: [], ondalik_ayirici: "otomatik" },
      { index: 1, baslik: "Maaş", durum: "eslesen", ...alan("sayi", true), birlestirmeler: [], ondalik_ayirici: "otomatik" },
    ],
    kimlik_sutunu: null,
  });
  let d = indirge(oku(s), { tur: "sablonYuklendi", ad: "s.json", metin: "{}", eslesme: e });
  assert.equal(devamNedeni(d, 2), "Maaş sütunu için bir seçim yapın.");
  d = indirge(d, { tur: "ayiriciSec", index: 1, ayirici: "nokta" });
  assert.equal(
    devamNedeni(d, 2),
    "Gelir sütunundaki sayılar okunamıyor; bu bilgiyi kapatın ya da dosyayı düzeltin.",
  );
  d = indirge(d, { tur: "bilgiKapa", index: 0 });
  assert.equal(devamNedeni(d, 2), "Yeni 1 bilgiyi onaylayın.");
});

// --- devamNedeni: Adım 3 ---

const hazir = (): Durum => uygula(oku(), kalan(25));

test("Adım 3: geçerli ayarlar", () => {
  assert.equal(devamNedeni(hazir(), 3), null);
});

test("Adım 3: grup adı kuralları", () => {
  const ad = (grup: 0 | 1, a: string) => devamNedeni(indirge(hazir(), { tur: "grupAdi", grup, ad: a }), 3);
  assert.equal(ad(0, "  "), "Grup adı boş olamaz.");
  assert.equal(ad(1, "Atanmadı"), "Grup adı “Atanmadı” olamaz.");
  // İngilizce karşılığı da yasaktır (spec §4.3; çekirdek `YASAK_GRUP_ADLARI`).
  assert.equal(ad(0, "Not assigned"), "Grup adı “Not assigned” olamaz.");
  assert.equal(ad(1, " Not assigned "), "Grup adı “Not assigned” olamaz.");
  assert.equal(ad(1, " Deney "), "İki grubun adı aynı olamaz.");
  assert.equal(ad(0, "x".repeat(256)), "Grup adı en çok 255 karakter olabilir.");
  assert.equal(ad(0, "x".repeat(255)), null);
  assert.equal(ad(0, "😀".repeat(128)), "Grup adı en çok 255 karakter olabilir."); // 256 UTF-16 birimi
});

test("Adım 3: her grupta en az 2 kişi", () => {
  const d = indirge(hazir(), { tur: "grupSayisi", grup: 1, sayi: 1 });
  assert.equal(devamNedeni(d, 3), "Her grupta en az 2 kişi olmalı.");
  const kesirli = indirge(hazir(), { tur: "grupSayisi", grup: 0, sayi: 2.5 });
  assert.equal(devamNedeni(kesirli, 3), "Her grupta en az 2 kişi olmalı.");
});

test("Adım 3: toplam N'yi geçemez", () => {
  const d = indirge(hazir(), { tur: "grupSayisi", grup: 0, sayi: 14 });
  assert.equal(devamNedeni(d, 3), "Toplam 25 kişiyi geçemez.");
});

test("Adım 3: başlangıç sayısı geçersiz", () => {
  const d = indirge(hazir(), { tur: "tohumYaz", tohum: "01" });
  assert.equal(devamNedeni(d, 3), "Başlangıç sayısı geçersiz.");
});

test("grupHatalari: her alanın hatası ayrı; birden çok alan aynı anda hatalı olabilir", () => {
  assert.deepEqual(grupHatalari(hazir()), {
    ad: null,
    sayi: null,
    tohum: null,
    hataliAd: [false, false],
    hataliSayi: [false, false],
  });
  const d = uygula(
    hazir(),
    { tur: "grupAdi", grup: 0, ad: "Atanmadı" },
    { tur: "grupSayisi", grup: 0, sayi: 30 },
    { tur: "tohumYaz", tohum: "abc" },
  );
  assert.deepEqual(grupHatalari(d), {
    ad: "Grup adı “Atanmadı” olamaz.",
    sayi: "Toplam 25 kişiyi geçemez.",
    tohum: "Başlangıç sayısı geçersiz.",
    hataliAd: [true, false],
    hataliSayi: [true, true],
  });
  assert.equal(devamNedeni(d, 3), "Grup adı “Atanmadı” olamaz.");
  const nan = grupHatalari(indirge(hazir(), { tur: "grupSayisi", grup: 1, sayi: Number.NaN }));
  assert.equal(nan.sayi, "Her grupta en az 2 kişi olmalı.");
  assert.deepEqual(nan.hataliSayi, [false, true]);
});

test("grupHatalari: yalnız hatalı alan işaretlenir; aynı ad iki alanı da işaretler", () => {
  const ad = (grup: 0 | 1, a: string) => grupHatalari(indirge(hazir(), { tur: "grupAdi", grup, ad: a })).hataliAd;
  assert.deepEqual(ad(0, "Atanmadı"), [true, false]);
  assert.deepEqual(ad(1, " "), [false, true]);
  assert.deepEqual(ad(0, "Kontrol"), [true, true]);
  assert.deepEqual(ad(1, "x".repeat(256)), [false, true]);
});

test("Adım 3: kalan henüz yok", () => {
  assert.equal(devamNedeni(oku(), 3), "Kişi sayısı hesaplanıyor…");
});

test("Adım 3: sayılar ve ön değerler değişince hassasiyet ve eksik yöntemi", () => {
  const d = uygula(hazir(), { tur: "hassasiyet", p_a: "0.001" }, { tur: "eksikYontemi", eksik: "exclude_rows" });
  assert.equal(d.gelismis.p_a, "0.001");
  assert.equal(d.gelismis.eksik, "exclude_rows");
});

test("indirge saf: girdi durumu değişmez", () => {
  const d = hazir();
  const kopya = JSON.stringify({ ...d, oturumOzetleri: [...d.oturumOzetleri] });
  uygula(
    d,
    { tur: "bilgiKapa", index: 1 },
    { tur: "tumunuAcKapa" },
    { tur: "grupAdi", grup: 0, ad: "X" },
    { tur: "yeniTohum", tohum: "3" },
  );
  bitti(d);
  assert.equal(JSON.stringify({ ...d, oturumOzetleri: [...d.oturumOzetleri] }), kopya);
});

// --- Bilgiler engelleri Gruplar'a taşınmaz ---

test("izinliEnIleri: Bilgiler'de engel varsa 2 (onay, kimlik sorusu, ayırıcı); sonuç varsa 5", () => {
  const onaysiz = sablonla(eslesme());
  assert.equal(izinliEnIleri(onaysiz), 2);
  const soru = onayli(sablonla(CAKISMALI));
  assert.equal(izinliEnIleri(soru), 2);
  assert.equal(izinliEnIleri(indirge(soru, { tur: "kimlikSec", index: 0 })), 3);
  const ayirici = oku(ONDALIKLI);
  assert.equal(izinliEnIleri(ayirici), 2);
  assert.equal(izinliEnIleri(bitti(onaysiz)), 5);
});

test("devamNedeni(3): Bilgiler engeli önce gelir", () => {
  const d = uygula(sablonla(eslesme()), kalan(25));
  assert.equal(devamNedeni(d, 3), "3 bilgiyi gözden geçirip onaylayın.");
  const s = uygula(onayli(sablonla(CAKISMALI)), kalan(25));
  assert.equal(devamNedeni(s, 3), "Kişileri tanıtan sütunu seçin.");
  // Kimlik değişince canlı sayım yenilenir.
  assert.equal(devamNedeni(uygula(s, { tur: "kimlikSec", index: 3 }, kalan(25)), 3), null);
});

test("calismaSuruyor: yalnız kurulum ve çekimde", () => {
  const d = hazir();
  assert.equal(calismaSuruyor(d), false);
  const kurulum = indirge(d, { tur: "calismaBasladi" });
  assert.equal(calismaSuruyor(kurulum), true);
  const cekim = indirge(kurulum, { tur: "calismaKurulumBitti" });
  assert.equal(calismaSuruyor(cekim), true);
  assert.equal(calismaSuruyor(indirge(cekim, { tur: "calismaIptal" })), false);
  assert.equal(calismaSuruyor(indirge(cekim, { tur: "calismaHata", kod: "X", ayrinti: "", hassasiyet: "0.01" })), false);
  assert.equal(calismaSuruyor(bitti(cekim)), false);
});

test("indirilmemisSonucVar: sonuç var ve indirilmediyse; indirilince ya da yeni dosyada yok", () => {
  const d = hazir();
  assert.equal(indirilmemisSonucVar(d), false);
  const s = bitti(d);
  assert.equal(indirilmemisSonucVar(s), true);
  assert.equal(indirilmemisSonucVar(indirge(s, { tur: "indirildi" })), false);
  assert.equal(indirilmemisSonucVar(oku(TEMEL, "b".repeat(64), s)), false);
});

// --- "APA tablosunda göster" ve kimlik benzeri sütunlar (Görev 18, spec §13) ---

// Kimlik, Yaş (sayı), TC (sayı, kimlik benzeri), Gelir (sayı), Not (kullanılamaz önerilir).
const KIMLIKLI = sema([
  sutun(0, "Kimlik", { kimlik_adayi: true }),
  sutun(1, "Yaş", { tur: "sayi" }),
  sutun(2, "TC", { tur: "sayi", kimlik_benzeri: true, distinct: 25 }),
  sutun(3, "Gelir", { tur: "sayi", distinct: 25 }),
  sutun(4, "Not", { tur: "kullanilamaz" }),
]);

const apaAlani = (d: Durum, i: number) => {
  const c = yapilandirmaKur(d, SIMDI).columns[i];
  return [c.tur, c.dengelensin, c.apa_goster];
};
const bilgi = (d: Durum, i: number) => d.bilgiler.find((b) => b.index === i)!;

test("kimlik benzeri sütun kapalı başlar; kutu kapalı, neden satırı var; yapılandırmada apa_goster = false, tür korunur", () => {
  const d = oku(KIMLIKLI);
  const tc = bilgi(d, 2);
  assert.deepEqual([tc.acik, tc.apaGoster, tc.tur], [false, false, "sayi"]);
  assert.equal(apaKutusuVar(d, tc), true);
  assert.equal(kimlikBenzeriNedeni(d, tc), KIMLIK_BENZERI_NEDENI);
  assert.deepEqual(apaAlani(d, 2), ["sayi", false, false]);
  // Kimlik benzeri olmayan açık sütun: kutu yok, neden yok, alan true.
  const gelir = bilgi(d, 3);
  assert.equal(gelir.acik, true);
  assert.equal(apaKutusuVar(d, gelir), false);
  assert.equal(kimlikBenzeriNedeni(d, gelir), null);
  assert.deepEqual(apaAlani(d, 3), ["sayi", true, true]);
  // Önerisi kullanılamaz olan kapalı sütunda ve kimlikte kutu yok; kimlikte alan true.
  assert.equal(apaKutusuVar(d, bilgi(d, 4)), false);
  assert.equal(apaKutusuVar(d, bilgi(d, 0)), false);
  assert.equal(yapilandirmaKur(d, SIMDI).columns[0].apa_goster, true);
});

test("kullanıcının seçimi öneriyi iki yönde geçersiz kılar", () => {
  let d = indirge(oku(KIMLIKLI), { tur: "apaGosterDegistir", index: 2, goster: true });
  assert.equal(bilgi(d, 2).apaGoster, true);
  assert.equal(kimlikBenzeriNedeni(d, bilgi(d, 2)), null);
  assert.deepEqual(apaAlani(d, 2), ["sayi", false, true]);
  // Sıradan sütun kapatılır: kutu açık gelir; kullanıcı gizler.
  d = indirge(d, { tur: "bilgiKapa", index: 3 });
  assert.equal(apaKutusuVar(d, bilgi(d, 3)), true);
  assert.deepEqual(apaAlani(d, 3), ["sayi", false, true]);
  d = indirge(d, { tur: "apaGosterDegistir", index: 3, goster: false });
  assert.deepEqual(apaAlani(d, 3), ["sayi", false, false]);
  assert.equal(kimlikBenzeriNedeni(d, bilgi(d, 3)), null);
});

test("açılan kimlik benzeri sütun dengelenir, kutu kalkar; kapatınca kutu önceki seçimiyle döner", () => {
  let d = indirge(oku(KIMLIKLI), { tur: "bilgiAc", index: 2 });
  assert.equal(apaKutusuVar(d, bilgi(d, 2)), false);
  assert.equal(kimlikBenzeriNedeni(d, bilgi(d, 2)), null);
  assert.deepEqual(apaAlani(d, 2), ["sayi", true, true]);
  d = indirge(d, { tur: "bilgiKapa", index: 2 });
  assert.equal(bilgi(d, 2).apaGoster, false);
  assert.deepEqual(apaAlani(d, 2), ["sayi", false, false]);
  // Kullanıcı kutuyu açtıysa aç–kapa sonrası açık kalır.
  d = uygula(
    d,
    { tur: "apaGosterDegistir", index: 2, goster: true },
    { tur: "bilgiAc", index: 2 },
    { tur: "bilgiKapa", index: 2 },
  );
  assert.deepEqual(apaAlani(d, 2), ["sayi", false, true]);
});

test("kimlik seçilen kimlik benzeri sütunda kutu yok ve alan true; kimlik değişince kutu önerisiyle döner", () => {
  let d = indirge(oku(KIMLIKLI), { tur: "kimlikSec", index: 2 });
  assert.equal(apaKutusuVar(d, bilgi(d, 2)), false);
  assert.equal(kimlikBenzeriNedeni(d, bilgi(d, 2)), null);
  assert.equal(yapilandirmaKur(d, SIMDI).columns[2].apa_goster, true);
  d = indirge(d, { tur: "kimlikSec", index: 0 });
  assert.equal(apaKutusuVar(d, bilgi(d, 2)), true);
  assert.deepEqual(apaAlani(d, 2), ["sayi", false, false]);
});

test("şablon ve sonuç dosyası kendi kaydettiği seçimle açılır; eski dosyalar 'göster'", () => {
  const sutunlar = (tc: Pick<EslesenSutun, "durum" | "dengelensin" | "apa_goster">): EslesenSutun[] => [
    { index: 0, baslik: "Kimlik", durum: "eslesen", ...alan("secenek", false), birlestirmeler: [], ondalik_ayirici: "otomatik" },
    { index: 1, baslik: "Yaş", durum: "eslesen", ...alan("sayi", true), birlestirmeler: [], ondalik_ayirici: "otomatik" },
    { index: 2, baslik: "TC", ...alan("sayi", tc.dengelensin, tc.apa_goster), durum: tc.durum, birlestirmeler: [], ondalik_ayirici: "otomatik" },
    { index: 3, baslik: "Gelir", durum: "eslesen", ...alan("sayi", false, false), birlestirmeler: [], ondalik_ayirici: "otomatik" },
    { index: 4, baslik: "Not", durum: "eslesen", ...alan("kullanilamaz", false), birlestirmeler: [], ondalik_ayirici: "otomatik" },
  ];
  const yukle = (tc: Pick<EslesenSutun, "durum" | "dengelensin" | "apa_goster">) =>
    indirge(oku(KIMLIKLI), {
      tur: "sablonYuklendi",
      ad: "s.json",
      metin: "{}",
      eslesme: eslesme({ sutunlar: sutunlar(tc), kimlik_sutunu: 0 }),
    });
  // Açık kaydedilmiş kimlik benzeri sütun açık gelir.
  let d = yukle({ durum: "eslesen", dengelensin: true, apa_goster: true });
  assert.deepEqual([bilgi(d, 2).acik, apaKutusuVar(d, bilgi(d, 2))], [true, false]);
  assert.deepEqual(apaAlani(d, 2), ["sayi", true, true]);
  // Gizlenmiş sıradan sütun gizli gelir.
  assert.deepEqual([bilgi(d, 3).acik, bilgi(d, 3).apaGoster], [false, false]);
  assert.deepEqual(apaAlani(d, 3), ["sayi", false, false]);
  // Kapalı ve gösterilen kaydedilmiş (ya da sürüm 1 / v0.3.0 dosyasından, `apa_goster` = true gelen)
  // kimlik benzeri sütun: kural kendiliğinden gizlemez.
  d = yukle({ durum: "eslesen", dengelensin: false, apa_goster: true });
  assert.deepEqual([bilgi(d, 2).acik, bilgi(d, 2).apaGoster], [false, true]);
  assert.deepEqual(apaAlani(d, 2), ["sayi", false, true]);
  assert.equal(kimlikBenzeriNedeni(d, bilgi(d, 2)), null);
  // Şablonda olmayan (yeni) kimlik benzeri sütun: çekirdeğin önerisi (kapalı, gizli).
  d = yukle({ durum: "yeni", dengelensin: false, apa_goster: false });
  assert.deepEqual([bilgi(d, 2).acik, bilgi(d, 2).apaGoster], [false, false]);
  assert.equal(kimlikBenzeriNedeni(d, bilgi(d, 2)), KIMLIK_BENZERI_NEDENI);
});

// --- Her değeri farklı seçenek sütunları kimlik benzeridir (Görev 20, spec §13 ek karar) ---

// 15 kişilik liste: Kimlik, Ad soyad / E-posta / Telefon (seçenek, kimlik benzeri), Cinsiyet (3 seçenek),
// Ön test (0–8, sayı), Gönüllü (tek değer + boş hücreler).
const KUCUK_LISTE = sema(
  [
    sutun(0, "Kimlik", { kimlik_adayi: true, kimlik_benzeri: true, distinct: 15 }),
    sutun(1, "Ad soyad", { kimlik_benzeri: true, distinct: 15 }),
    sutun(2, "E-posta", { kimlik_benzeri: true, distinct: 15 }),
    sutun(3, "Telefon", { kimlik_benzeri: true, distinct: 15 }),
    sutun(4, "Cinsiyet", { distinct: 3 }),
    sutun(5, "Ön test", { tur: "sayi", distinct: 9 }),
    sutun(6, "Gönüllü", { distinct: 1, missing: 4 }),
  ],
  15,
);

test("her değeri farklı seçenek sütunları kapalı başlar, kutu kapalı, neden satırı var; tür seçenek kalır", () => {
  const d = oku(KUCUK_LISTE);
  for (const i of [1, 2, 3]) {
    const b = bilgi(d, i);
    assert.deepEqual([b.acik, b.apaGoster, b.tur], [false, false, "secenek"], b.baslik);
    assert.equal(apaKutusuVar(d, b), true);
    assert.equal(kimlikBenzeriNedeni(d, b), KIMLIK_BENZERI_NEDENI);
    assert.deepEqual(apaAlani(d, i), ["secenek", false, false]);
  }
  // Etkilenmeyenler: 3 seçenekli cinsiyet ve ön test açık, kutu yok; tek değer + boş kapalı ama gösterilir.
  for (const i of [4, 5]) {
    const b = bilgi(d, i);
    assert.deepEqual([b.acik, b.apaGoster], [true, true], b.baslik);
    assert.equal(kimlikBenzeriNedeni(d, b), null);
  }
  const gonullu = bilgi(d, 6);
  assert.deepEqual([gonullu.acik, gonullu.apaGoster], [false, true]);
  assert.equal(kimlikBenzeriNedeni(d, gonullu), null);
});

// Görev 11 (spec §4.1, §12/4): dosyanın dili ve varsayılan grup adları.
// Çiftlerin değeri çekirdekle tek denetimde bağlıdır (crates/core/tests/metin.rs,
// `varsayilan_grup_adlari_arayuzle_ayni`; K6, proje sahibi 27 Aralık 2026).
const TR_CIFT: [string, string] = [tr.grup.varsayilanDeney, tr.grup.varsayilanKontrol];
const EN_CIFT: [string, string] = [en.grup.varsayilanDeney, en.grup.varsayilanKontrol];

test("varsayilanCiftMi: yalnızca bir dilin çiftine birebir eşit adlar", () => {
  assert.equal(varsayilanCiftMi(TR_CIFT), "tr");
  assert.equal(varsayilanCiftMi(EN_CIFT), "en");
  assert.equal(varsayilanCiftMi(["Deney", "Grup B"]), null);
  assert.equal(varsayilanCiftMi(["Kontrol", "Deney"]), null);
  assert.equal(varsayilanCiftMi(["Deney", EN_CIFT[1]]), null);
  assert.equal(varsayilanCiftMi(["Deney ", "Kontrol"]), null);
  assert.equal(varsayilanCiftMi(["deney", "kontrol"]), null);
});

test("varsayılan grup adları arayüzün dilinde başlar; dosyanın dili arayüzün dilidir", () => {
  assert.deepEqual(baslangicDurumu("7").gruplar.adlar, TR_CIFT);
  assert.equal(yapilandirmaKur(oku(), 0).dil, "tr");
  const d = oku(TEMEL, "a".repeat(64), baslangicDurumu("7", "en"));
  assert.deepEqual(d.gruplar.adlar, EN_CIFT);
  assert.deepEqual(yapilandirmaKur(d, 0).group_labels, EN_CIFT);
  assert.equal(yapilandirmaKur(d, 0).dil, "en");
});

test("dil değişince varsayılan adlar dile uyar, kullanıcının adları kalır", () => {
  let d = indirge(oku(), { tur: "dilDegisti", dil: "en" });
  assert.deepEqual(d.gruplar.adlar, EN_CIFT);
  assert.equal(yapilandirmaKur(d, 0).dil, "en");
  d = indirge(d, { tur: "dilDegisti", dil: "tr" });
  assert.deepEqual(d.gruplar.adlar, TR_CIFT);
  assert.equal(yapilandirmaKur(d, 0).dil, "tr");
  // Özel ad (tek biri bile) çifti varsayılan olmaktan çıkarır: adlar olduğu gibi kalır.
  for (const adlar of [["Deney", "Grup B"], ["Uygulama", "Karşılaştırma"], ["Deney", EN_CIFT[1]]] as [string, string][]) {
    const ozel = uygula(oku(), { tur: "grupAdi", grup: 0, ad: adlar[0] }, { tur: "grupAdi", grup: 1, ad: adlar[1] });
    const sonra = indirge(ozel, { tur: "dilDegisti", dil: "en" });
    assert.deepEqual(sonra.gruplar.adlar, adlar);
    assert.equal(yapilandirmaKur(sonra, 0).dil, "en");
  }
  // İngilizce arayüzde elle yazılan Türkçe çift yazıldığı gibi kalır (yazarken değiştirilmez); bir
  // dilin çifti olduğu için sonraki dil değişiminde dile uyar (§12/4).
  const elle = uygula(
    oku(TEMEL, "a".repeat(64), baslangicDurumu("7", "en")),
    { tur: "grupAdi", grup: 0, ad: "Deney" },
    { tur: "grupAdi", grup: 1, ad: "Kontrol" },
  );
  assert.deepEqual(elle.gruplar.adlar, TR_CIFT);
  assert.equal(indirge(elle, { tur: "dilDegisti", dil: "en" }), elle);
  const ileri = indirge(elle, { tur: "dilDegisti", dil: "tr" });
  assert.deepEqual(ileri.gruplar.adlar, TR_CIFT);
  assert.deepEqual(indirge(ileri, { tur: "dilDegisti", dil: "en" }).gruplar.adlar, EN_CIFT);
});

test("Sonuç'ta grup adları: varsayılan çift atamadan sonra da arayüzün diline uyar (karar 4, seçenek (b))", () => {
  const sonuc = (adlar: [string, string]) =>
    ({ yapilandirma: { group_labels: adlar } }) as unknown as Parameters<typeof sonucGrupAdlari>[0];
  assert.deepEqual(sonucGrupAdlari(sonuc(TR_CIFT), "en"), EN_CIFT);
  assert.deepEqual(sonucGrupAdlari(sonuc(TR_CIFT), "tr"), TR_CIFT);
  assert.deepEqual(sonucGrupAdlari(sonuc(EN_CIFT), "tr"), TR_CIFT);
  for (const ozel of [["Uygulama", "Karşılaştırma"], ["Deney", "Grup B"]] as [string, string][]) {
    assert.deepEqual(sonucGrupAdlari(sonuc(ozel), "en"), ozel);
  }
  // İki dilin dosyası ve APA tabloları ayrı tutulur; indirilen ve gösterilen arayüzün dilinin.
  const a: AlfaSonucu = alfaSonucu(1);
  assert.notEqual(a.xlsx.tr, a.xlsx.en);
  assert.ok(a.apa.tr && a.apa.en);
});

test("Türkçe şablon İngilizce arayüzde: varsayılan çift İngilizceye döner, özel adlar değişmez", () => {
  const ingilizce = (e: SablonEslesmesi) =>
    indirge(oku(SABLONLU, "a".repeat(64), baslangicDurumu("7", "en")), {
      tur: "sablonYuklendi",
      ad: "eski.json",
      metin: "{}",
      eslesme: e,
    });
  assert.deepEqual(ingilizce(eslesme({ grup_etiketleri: ["Deney", "Kontrol"] })).gruplar.adlar, EN_CIFT);
  assert.deepEqual(ingilizce(eslesme()).gruplar.adlar, ["Uygulama", "Karşılaştırma"]);
  assert.deepEqual(ingilizce(eslesme({ grup_etiketleri: ["Deney", "Grup B"] })).gruplar.adlar, ["Deney", "Grup B"]);
  // İngilizce şablon Türkçe arayüzde Türkçe çifte döner.
  assert.deepEqual(sablonla(eslesme({ grup_etiketleri: EN_CIFT })).gruplar.adlar, TR_CIFT);
  // Şablon kaldırılınca ve yeni dosyaya geçince arayüzün dilindeki çift.
  const d = ingilizce(eslesme());
  assert.deepEqual(indirge(d, { tur: "sablonKaldir" }).gruplar.adlar, EN_CIFT);
  const sifir = indirge(d, { tur: "sifirla", tohum: "2" });
  assert.equal(sifir.dil, "en");
  assert.deepEqual(sifir.gruplar.adlar, EN_CIFT);
});

test("kullanıcı her değeri farklı seçenek sütununu iki yönde geçersiz kılar", () => {
  let d = indirge(oku(KUCUK_LISTE), { tur: "apaGosterDegistir", index: 1, goster: true });
  assert.deepEqual(apaAlani(d, 1), ["secenek", false, true]);
  assert.equal(kimlikBenzeriNedeni(d, bilgi(d, 1)), null);
  d = indirge(d, { tur: "bilgiAc", index: 2 });
  assert.deepEqual(apaAlani(d, 2), ["secenek", true, true]);
});
