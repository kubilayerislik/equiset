import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import type { AllocationConfig } from "../tipler/cekirdek/AllocationConfig.ts";
import type { Duzey } from "../tipler/cekirdek/Duzey.ts";
import type { BalanceReport } from "../tipler/cekirdek/BalanceReport.ts";
import type { KriterOzeti } from "../tipler/cekirdek/KriterOzeti.ts";
import type { RaporSatiri } from "../tipler/cekirdek/RaporSatiri.ts";
import type { Uyari } from "../tipler/cekirdek/Uyari.ts";
import {
  bilgiDurumlari,
  ekranUyarilari,
  eksikDokumu,
  yuzdeEki,
  yuzdeMetni,
  sabitAtananlar,
  sabitSutunlar,
  eksenSiniri,
  eksenEtiketleri,
  eksenEtiketMetni,
  farkMutlak,
  grafikOkunan,
  farkAyrintilari,
  grafikBasligi,
  grafikOzeti,
  hukum,
  loveSatirlari,
  sayiBicim,
  COK_SECENEK_ESIGI,
  type BilgiDurumu,
} from "./sonuc.ts";
import { tr } from "../metin/tr.ts";
import { en } from "../metin/en.ts";

// metinler-v031.ts kalktı (Görev 7b); metinler Türkçe metin kümesinde, adlar aynı.
const AYRINTILI_GRAFIK = tr.grafik.ayrintiliGrafik;
const GRAFIK_ISARET_ACIKLAMASI = tr.grafik.isaretAciklamasi;
const OZET_DEGERLERI = (adlar: [string, string], deney: string, kontrol: string) =>
  tr.grafik.ozetDegerleri(adlar[0], deney, adlar[1], kontrol);
const OZET_GOSTERGE_ETIKETI = tr.grafik.ozetGostergeEtiketi;
const OZET_KALAN = tr.grafik.ozetKalan;
const OZET_ORANTILI = tr.grafik.ozetOrantili;
const OZET_YAKIN = tr.grafik.ozetYakin;

/** Testlerin sütun kısaltması (v0.3.0 rol adları; çekirdekte artık serileştirilmiyor). */
type Role = "id" | "unused" | "numeric" | "categorical" | "stratum";

const ADLAR: [string, string] = ["Deney", "Kontrol"];
const SABIT =
  "Bu küçük fark çoğu çalışma için sorun değildir. Bu bilgi sizin için çok önemliyse, sonraki çalışmada “Her seçeneği gruplara orantılı dağıt” seçeneğini kullanın.";

/** Rol kısaltmasıyla yapılandırma: kimlik ve kapalı bilgi kullanılamaz + kapalı; tabaka orantılı dağıtılır. */
function yapilandirma(sutunlar: [string, Role][]): AllocationConfig {
  const kimlik = sutunlar.findIndex(([, rol]) => rol === "id");
  return {
    input_name: "deneme.xlsx",
    sheet: "Sayfa1",
    header_row: 1,
    kimlik_sutunu: kimlik === -1 ? null : kimlik,
    columns: sutunlar.map(([header, rol], index) => ({
      index,
      header,
      tur: rol === "numeric" ? "sayi" : rol === "categorical" || rol === "stratum" ? "secenek" : "kullanilamaz",
      dengelensin: rol === "numeric" || rol === "categorical" || rol === "stratum",
      esit_dagit: rol === "stratum",
      merges: [],
      ondalik_ayirici: "otomatik",
      apa_goster: true,
    })),
    n_t: 10,
    n_c: 10,
    group_labels: ADLAR,
    p_a: "0.01",
    alfa: "0.05",
    missing: "mean_indicator",
    seed: "1",
    created_at_unix_ms: 0,
    dil: "tr",
  };
}

function sayisal(degisken: string, smd: number | null, isaret = false): RaporSatiri {
  return {
    degisken,
    duzey: null,
    gosterge: null,
    tur: "Sayisal",
    deney: { Sayisal: { n: 10, ortalama: 1, ss: 1 } },
    kontrol: { Sayisal: { n: 10, ortalama: 1, ss: 1 } },
    smd,
    smd_isareti: isaret,
    test: null,
    eksik_t: 0,
    eksik_c: 0,
  };
}

function oranli(
  degisken: string,
  duzey: Duzey | null,
  tur: "Duzey" | "Gosterge",
  smd: number | null,
  pt = 0.5,
  pc = 0.5,
): RaporSatiri {
  return {
    degisken,
    duzey,
    // Gösterge satırında `degisken` bilginin adıdır; sütun dizini burada önemsiz.
    gosterge: tur === "Gosterge" ? { sutun: 0 } : null,
    tur,
    deney: { Oran: { n: 100, sayi: Math.round(pt * 100), oran: pt } },
    kontrol: { Oran: { n: 100, sayi: Math.round(pc * 100), oran: pc } },
    smd,
    smd_isareti: smd !== null && Math.abs(smd) >= 0.1,
    test: null,
    eksik_t: 0,
    eksik_c: 0,
  };
}

function rapor(satirlar: RaporSatiri[]): BalanceReport {
  return {
    genel: { m: 1000, a: 1, r: 2, k: 2, p_a: 0.01, cekim: 1, n_t: 10, n_c: 10 },
    satirlar,
  };
}

const KRITER: KriterOzeti = {
  k: 3,
  k_etkin: 3,
  r: 3,
  k_etkin_denge: 3,
  r_denge: 3,
  sabit_sutunlar: [],
  a: 7.8,
  p_a: 0.01,
};

function durum(
  degisken: string,
  d: BilgiDurumu["durum"],
  tabaka: BilgiDurumu["tabaka"] = "yok",
): BilgiDurumu {
  return { degisken, durum: d, tabaka, aciklama: null, birlestirme: null };
}

test("gösterge satırı hükme katılır (Eksik: <ad>)", () => {
  const c = yapilandirma([
    ["Yaş", "numeric"],
    ["Kimlik", "id"],
  ]);
  const r = rapor([sayisal("Yaş", 0.02), oranli("Yaş", null, "Gosterge", 0.15, 0.2, 0.14)]);
  const d = bilgiDurumlari(r, c, [], ADLAR);
  assert.equal(d.length, 1);
  assert.equal(d[0].degisken, "Yaş");
  assert.equal(d[0].durum, "kucuk_fark");
  assert.equal(d[0].tabaka, "yok");
  assert.ok(d[0].aciklama?.endsWith(SABIT));
  // Metin tablosu 7d-1: bilginin adı tırnak içinde ("Eksik: " öneki olmadan).
  assert.equal(d[0].aciklama, `“Yaş” bilgisi boş olan kişiler Deney grubunda biraz daha fazla (%20 / %14). ${SABIT}`);
});

// Görev 15 (e2e İngilizce akışında bulundu): açıklamadaki yüzdeler arayüzün dilinde yazılır;
// İngilizce ekranda "%20" değil "20%".
test("küçük fark açıklamasındaki yüzdeler arayüzün dilinde", () => {
  const c = yapilandirma([
    ["Yaş", "numeric"],
    ["Bölüm", "categorical"],
  ]);
  const r = rapor([
    sayisal("Yaş", 0.02),
    oranli("Yaş", null, "Gosterge", 0.15, 0.2, 0.14),
    oranli("Bölüm", "Tıp", "Duzey", 0.13, 0.14, 0.1),
  ]);
  const adlar: [string, string] = ["Treatment", "Control"];
  const d = bilgiDurumlari(r, c, [], adlar, new Set(), en, "en");
  assert.deepEqual(
    d.map((x) => x.aciklama),
    [
      `People with an empty “Yaş” value are slightly more common in the Treatment group (20% / 14%). ${en.sonuc.oneri}`,
      `The category “Tıp” is slightly more common in the Treatment group (14% / 10%). ${en.sonuc.oneri}`,
    ],
  );
  const dTr = bilgiDurumlari(r, c, [], ADLAR, new Set(), tr, "tr");
  assert.match(dTr[0].aciklama ?? "", /\(%20 \/ %14\)/);
});

test("smd: null satır hükme katılmaz; smd_isareti kullanılmaz", () => {
  const c = yapilandirma([
    ["Gelir", "numeric"],
    ["Bölüm", "categorical"],
  ]);
  const r = rapor([
    sayisal("Gelir", null, true),
    oranli("Bölüm", "A", "Duzey", null),
    oranli("Bölüm", "B", "Duzey", 0.05),
  ]);
  const d = bilgiDurumlari(r, c, [], ADLAR);
  assert.deepEqual(
    d.map((x) => [x.degisken, x.durum, x.aciklama]),
    [
      ["Bölüm", "dengeli", null],
      ["Gelir", "dengeli", null],
    ],
  );
});

test("sıralama |SMD| azalan, tabakalar sonda; tabaka hükme katılmaz", () => {
  const c = yapilandirma([
    ["İl", "stratum"],
    ["Yaş", "numeric"],
    ["Not", "unused"],
    ["Bölüm", "categorical"],
  ]);
  const r = rapor([
    sayisal("Yaş", -0.12),
    oranli("Bölüm", "Tıp", "Duzey", 0.13, 0.14, 0.1),
    oranli("Bölüm", "Hukuk", "Duzey", -0.13, 0.86, 0.9),
    oranli("İl", "Bursa", "Duzey", 0.5),
    oranli("İl", "Ankara", "Duzey", -0.5),
  ]);
  const d = bilgiDurumlari(r, c, [], ADLAR);
  assert.deepEqual(
    d.map((x) => [x.degisken, x.durum, x.tabaka]),
    [
      ["Bölüm", "kucuk_fark", "yok"],
      ["Yaş", "kucuk_fark", "yok"],
      ["İl", "dengeli", "etkin"],
    ],
  );
  assert.equal(
    d[0].aciklama,
    "“Tıp” seçeneği Deney grubunda biraz daha fazla (%14 / %10). " + SABIT,
  );
  assert.equal(d[1].aciklama, "Kontrol grubunda biraz daha yüksek. " + SABIT);
  assert.equal(d[2].aciklama, null);
  assert.equal(d[2].birlestirme, null);
  assert.deepEqual(hukum(d, [], KRITER), {
    baslik: "▲ 2 bilgide küçük fark var",
    tur: "dikkat",
    alt: null,
  });
});

test("TABAKALAMA_KAPALI → cokmus, birleştirme metni yok", () => {
  const c = yapilandirma([["İl", "stratum"]]);
  const r = rapor([oranli("İl", "Bursa", "Duzey", 0.3)]);
  const u: Uyari[] = [
    { kod: "TABAKA_BIRLESTIRILDI", ozgun: [{ degerler: ["Bursa"] }, { degerler: ["Trabzon"] }], hedef: "kucuk" },
    { kod: "TABAKALAMA_KAPALI" },
  ];
  const d = bilgiDurumlari(r, c, u, ADLAR);
  assert.equal(d[0].tabaka, "cokmus");
  assert.equal(d[0].durum, "dengeli");
  assert.equal(d[0].birlestirme, null);
});

test("TABAKA_BIRLESTIRILDI → birleştirme metni", () => {
  const c = yapilandirma([["İl", "stratum"]]);
  const r = rapor([oranli("İl", "Bursa", "Duzey", 0)]);
  const u: Uyari[] = [
    {
      kod: "TABAKA_BIRLESTIRILDI",
      ozgun: [{ degerler: ["Bursa"] }, { degerler: ["Trabzon"] }, { degerler: ["Rize"] }],
      hedef: "kucuk",
    },
  ];
  const d = bilgiDurumlari(r, c, u, ADLAR);
  assert.equal(d[0].tabaka, "etkin");
  assert.equal(
    d[0].birlestirme,
    "“Bursa”, “Trabzon” ve “Rize” seçeneklerinde az kişi olduğu için bu seçenekler “Az kişili seçenekler” adıyla birlikte orantılı dağıtıldı.",
  );
});

test("başka uyarılar birleştirme metnini etkilemez", () => {
  const c = yapilandirma([["İl", "stratum"]]);
  const r = rapor([oranli("İl", "Bursa", "Duzey", 0)]);
  const u: Uyari[] = [
    { kod: "SABIT_SUTUN", sutun: "Şube" },
    { kod: "TABAKA_BIRLESTIRILDI", ozgun: [{ degerler: ["Bursa"] }, { degerler: ["İzmir"] }], hedef: { kucuk_arti: ["İzmir"] } },
  ];
  assert.equal(
    bilgiDurumlari(r, c, u, ADLAR)[0].birlestirme,
    "“Bursa” seçeneğinde az kişi olduğu için “İzmir” ile birlikte orantılı dağıtıldı.",
  );
});

test("OLCUT_YOK ya da r = 0 → nötr başlık, iki alt cümle", () => {
  const tabakali = [durum("İl", "dengeli", "etkin")];
  assert.deepEqual(hukum(tabakali, [{ kod: "OLCUT_YOK" }], KRITER), {
    baslik: "● Gruplar oluşturuldu",
    tur: "notr",
    alt: "Seçilen bilgiler orantılı dağıtıldı; ek denge araması yapılmadı.",
  });
  const rastgele = "Gruplar rastgele oluşturuldu; dengelenecek bilgi bulunmadı.";
  assert.deepEqual(hukum([durum("Yaş", "kucuk_fark")], [], { ...KRITER, r: 0 }), {
    baslik: "● Gruplar oluşturuldu",
    tur: "notr",
    alt: rastgele,
  });
  assert.deepEqual(hukum([durum("İl", "dengeli", "cokmus")], [{ kod: "OLCUT_YOK" }], KRITER), {
    baslik: "● Gruplar oluşturuldu",
    tur: "notr",
    alt: rastgele,
  });
});

test("k = 0 / 1 / 3 başlıkları", () => {
  assert.deepEqual(hukum([durum("A", "dengeli"), durum("İl", "dengeli", "etkin")], [], KRITER), {
    baslik: "● Gruplar dengeli",
    tur: "iyi",
    alt: null,
  });
  assert.deepEqual(hukum([durum("A", "kucuk_fark"), durum("B", "dengeli")], [], KRITER), {
    baslik: "▲ Bir bilgide küçük fark var",
    tur: "dikkat",
    alt: null,
  });
  assert.equal(
    hukum([durum("A", "kucuk_fark"), durum("B", "kucuk_fark"), durum("C", "kucuk_fark")], [], KRITER)
      .baslik,
    "▲ 3 bilgide küçük fark var",
  );
});

function dokuzDuzey(degisken: string, buyuk: number | null): RaporSatiri[] {
  return Array.from({ length: 9 }, (_, i) =>
    oranli(degisken, `D${i + 1}`, "Duzey", i === 4 ? buyuk : 0.01 * (i % 3)),
  );
}

test("Love: katlama, 2 düzey, gösterge, sıralama, tabaka sonda", () => {
  const c = yapilandirma([
    ["İl", "stratum"],
    ["Meslek", "categorical"],
    ["Bölüm", "categorical"],
    ["Cinsiyet", "categorical"],
    ["Yaş", "numeric"],
    ["Kimlik", "id"],
  ]);
  const r = rapor([
    oranli("İl", "Bursa", "Duzey", 0.9),
    oranli("İl", "Ankara", "Duzey", -0.9),
    oranli("İl", "Rize", "Duzey", 0),
    ...dokuzDuzey("Meslek", 0.05),
    ...dokuzDuzey("Bölüm", -0.13),
    oranli("Cinsiyet", "Erkek", "Duzey", 0.08),
    oranli("Cinsiyet", "Kadın", "Duzey", -0.08),
    sayisal("Yaş", 0.01),
    oranli("Yaş", null, "Gosterge", 0.02),
  ]);
  const g = loveSatirlari(r, c);
  assert.deepEqual(
    g.map((x) => [x.degisken, x.tabaka, x.katli, x.maxSmd, x.duzeySayisi]),
    [
      ["Bölüm", false, false, -0.13, 9],
      ["Cinsiyet", false, false, 0.08, 2],
      ["Meslek", false, true, 0.05, 9],
      ["Yaş", false, false, 0.02, 0],
      ["İl", true, false, 0.9, 3],
    ],
  );
  // `sira`: raporun (ve `grafik` dizisinin) satır dizini.
  assert.deepEqual(g[1].satirlar, [{ etiket: "Cinsiyet · Erkek", smd: 0.08, isaret: false, sira: 21 }]);
  assert.deepEqual(
    g[0].satirlar.map((s) => s.etiket),
    ["D1", "D2", "D3", "D4", "D5", "D6", "D7", "D8", "D9"],
  );
  assert.deepEqual(g[0].satirlar[4], { etiket: "D5", smd: -0.13, isaret: true, sira: 16 });
  assert.equal(g[0].maxSira, 16);
  assert.equal(g[2].maxSira, 7);
  assert.deepEqual(g[3].satirlar, [
    { etiket: "Yaş", smd: 0.01, isaret: false, sira: 23 },
    { etiket: "Yaş · eksik", smd: 0.02, isaret: false, sira: 24 },
  ]);
  assert.deepEqual(
    g[4].satirlar.map((s) => s.etiket),
    ["Bursa", "Ankara", "Rize"],
  );
});

test("Love: 20'den fazla seçenekli bilgi küçük farkı olsa da katlı (B2(b)); 20 seçenekli, farklıysa açık", () => {
  const c = yapilandirma([
    ["Yirmi", "categorical"],
    ["Yirmibir", "categorical"],
  ]);
  const duzeyler = (degisken: string, n: number) =>
    Array.from({ length: n }, (_, i) => oranli(degisken, `D${i + 1}`, "Duzey", i === 0 ? 0.3 : 0.01));
  const g = loveSatirlari(rapor([...duzeyler("Yirmi", 20), ...duzeyler("Yirmibir", 21)]), c);
  assert.deepEqual(
    g.map((x) => [x.degisken, x.duzeySayisi, x.katli]).sort(),
    [
      ["Yirmi", 20, false],
      ["Yirmibir", 21, true],
    ],
  );
});

test("Love: 20'lik sayıma eksik seçeneği girmez; sayım şemadaki farklı değer sayısı (karar 1)", () => {
  const c = yapilandirma([
    ["Yirmi", "categorical"],
    ["Yirmibir", "categorical"],
  ]);
  // Yirmi: 20 değer + eksik seçeneği (21 satır); Yirmibir: 21 değer. İkisinde de ilk satır ▲.
  const satir = (degisken: string, d: Duzey, i: number) => oranli(degisken, d, "Duzey", i === 0 ? 0.3 : 0.01);
  const yirmi = [...Array.from({ length: 20 }, (_, i) => satir("Yirmi", `D${i + 1}`, i)), satir("Yirmi", { ozel: "eksik" }, 20)];
  const yirmibir = Array.from({ length: 21 }, (_, i) => satir("Yirmibir", `D${i + 1}`, i));
  const r = rapor([...yirmi, ...yirmibir]);
  const katli = (g: ReturnType<typeof loveSatirlari>) => g.map((x) => [x.degisken, x.katli]).sort();
  // Şemasız: eksik seçeneği sayılmaz.
  assert.deepEqual(katli(loveSatirlari(r, c)), [
    ["Yirmi", false],
    ["Yirmibir", true],
  ]);
  // Şemadaki `distinct` (boş hücreler hariç) kullanılır; birleştirmeden önceki sayı.
  const sema = (yirmiDistinct: number) =>
    ({
      columns: [
        { index: 0, distinct: yirmiDistinct },
        { index: 1, distinct: 21 },
      ],
    }) as unknown as Parameters<typeof loveSatirlari>[4];
  assert.deepEqual(katli(loveSatirlari(r, c, new Set(), tr, sema(20))), [
    ["Yirmi", false],
    ["Yirmibir", true],
  ]);
  assert.deepEqual(katli(loveSatirlari(r, c, new Set(), tr, sema(25))), [
    ["Yirmi", true],
    ["Yirmibir", true],
  ]);
});

// TS eşiği çekirdeğin sabitiyle aynı kalır.
test("çok seçenek eşiği çekirdekteki COK_SECENEK_ESIGI ile aynı", () => {
  const kaynak = readFileSync(new URL("../../../crates/core/src/schema/suggest.rs", import.meta.url), "utf8");
  assert.equal(Number(kaynak.match(/pub const COK_SECENEK_ESIGI: u32 = (\d+);/)?.[1]), COK_SECENEK_ESIGI);
});

test("grafikOzeti: yalnız küçük farklı satırlar, grafik sırasıyla; etiketler; en çok 10; yakın satır sayısı", () => {
  const c = yapilandirma([
    ["İl", "stratum"],
    ["Bölüm", "categorical"],
    ["Cinsiyet", "categorical"],
    ["Yaş", "numeric"],
    ["Not", "numeric"],
  ]);
  const r = rapor([
    oranli("İl", "Bursa", "Duzey", 0.12),
    oranli("İl", "Rize", "Duzey", -0.12),
    oranli("Bölüm", "A", "Duzey", -0.13),
    oranli("Bölüm", "B", "Duzey", 0.05),
    oranli("Bölüm", "C", "Duzey", 0.13),
    oranli("Cinsiyet", "Erkek", "Duzey", 0.2),
    oranli("Cinsiyet", "Kadın", "Duzey", -0.2),
    sayisal("Yaş", -0.15),
    oranli("Yaş", null, "Gosterge", 0.11),
    sayisal("Not", null),
  ]);
  const g = loveSatirlari(r, c);
  const o = grafikOzeti(g, r);
  // Grafik sırası: Cinsiyet (0,2), Yaş (0,15), Bölüm (0,13), Not; tabaka İl'in ▲ satırı özete
  // girmez (Görev 24c), yerine gri satır.
  assert.deepEqual(o.satirlar, [
    { etiket: "Cinsiyet · Erkek", deneyFazla: true, sira: 5 },
    { etiket: "Yaş", deneyFazla: false, sira: 7 },
    { etiket: "“Yaş” bilgisi boş olanlar", deneyFazla: true, sira: 8 },
    { etiket: "Bölüm · A", deneyFazla: false, sira: 2 },
    { etiket: "Bölüm · C", deneyFazla: true, sira: 4 },
  ]);
  const sira = g.filter((x) => !x.tabaka).flatMap((x) => x.satirlar.filter((s) => s.isaret).map((s) => s.sira));
  assert.deepEqual(
    o.satirlar.map((s) => s.sira),
    sira,
  );
  assert.equal(o.orantiliFark, true);
  // Bölüm · B yakın; Not'un SMD'si tanımsız, sayılmaz.
  assert.equal(o.yakin, 1);
  assert.equal(o.kalan, 0);

  // 10'dan fazla: ilk 10 yazılır, kalanı sayılır.
  const cok = rapor(Array.from({ length: 13 }, (_, i) => oranli("Kod", `K${i + 1}`, "Duzey", i % 2 === 0 ? 0.2 : 0.01)));
  const ck = yapilandirma([["Kod", "categorical"]]);
  const ok = grafikOzeti(loveSatirlari(cok, ck), cok);
  assert.equal(ok.satirlar.length, 7);
  assert.equal(ok.kalan, 0);
  const cok2 = rapor(Array.from({ length: 13 }, (_, i) => oranli("Kod", `K${i + 1}`, "Duzey", i === 5 ? 0.01 : 0.2)));
  const ok2 = grafikOzeti(loveSatirlari(cok2, ck), cok2);
  assert.equal(ok2.satirlar.length, 10);
  assert.deepEqual(ok2.satirlar.map((s) => s.etiket).slice(0, 6), ["Kod · K1", "Kod · K2", "Kod · K3", "Kod · K4", "Kod · K5", "Kod · K7"]);
  assert.equal(ok2.kalan, 2);
  assert.equal(ok2.yakin, 1);

  // Küçük fark yok: liste boş.
  const yakin = rapor([sayisal("Yaş", 0.02)]);
  assert.deepEqual(grafikOzeti(loveSatirlari(yakin, yapilandirma([["Yaş", "numeric"]])), yakin), {
    satirlar: [],
    kalan: 0,
    yakin: 1,
    orantiliFark: false,
  });
});

test("grafikOzeti: orantılı dağıtılanların ▲ satırları özete girmez; başlık “Bütün bilgilerde…” derken özette ▲ satırı yok", () => {
  // Görev 24c: orantılı dağıtılan bilgilerin ▲ satırları özete girmez; grafikte kendi başlıkları
  // altında kalır. Başlık cümlesi zaten onları saymaz.
  const c = yapilandirma([
    ["İl", "stratum"],
    ["Sigara", "stratum"],
    ["Yaş", "numeric"],
    ["Bölüm", "categorical"],
  ]);
  const r = rapor([
    oranli("İl", "Bursa", "Duzey", 0.14),
    oranli("İl", "Rize", "Duzey", -0.02),
    oranli("İl", "Van", "Duzey", -0.12),
    oranli("Sigara", "Evet", "Duzey", -0.23),
    oranli("Sigara", "Hayır", "Duzey", 0.23),
    sayisal("Yaş", 0.03),
    oranli("Bölüm", "A", "Duzey", 0.04),
    oranli("Bölüm", "B", "Duzey", -0.04),
  ]);
  const durumlar = bilgiDurumlari(r, c, [], ADLAR);
  const baslik = grafikBasligi(durumlar, farkAyrintilari(r, durumlar), hukum(durumlar, [], KRITER).tur);
  assert.equal(baslik, "Bütün bilgilerde iki grup birbirine çok yakın.");
  const g = loveSatirlari(r, c);
  // Ayrıntılı grafikte tabaka satırları ▲ ile kalır.
  assert.deepEqual(
    g.filter((x) => x.tabaka).flatMap((x) => x.satirlar.filter((s) => s.isaret).map((s) => s.etiket)),
    ["Sigara · Evet", "Bursa", "Van"],
  );
  const o = grafikOzeti(g, r);
  assert.deepEqual(o.satirlar, []);
  assert.equal(o.kalan, 0);
  assert.equal(o.orantiliFark, true);
  // "diğer N": |fark| < 0,1 olan satırlar (tabakanın yakın satırı İl · Rize dahil); tabakanın ▲
  // satırları "çok yakın" sayılmaz.
  assert.equal(o.yakin, 3);

  // Tabaka ▲'sız: gri satır yok.
  const r2 = rapor([
    oranli("İl", "Bursa", "Duzey", 0.02),
    oranli("İl", "Rize", "Duzey", -0.02),
    oranli("Sigara", "Evet", "Duzey", -0.05),
    oranli("Sigara", "Hayır", "Duzey", 0.05),
    sayisal("Yaş", 0.15),
    oranli("Bölüm", "A", "Duzey", 0.04),
    oranli("Bölüm", "B", "Duzey", -0.04),
  ]);
  const o2 = grafikOzeti(loveSatirlari(r2, c), r2);
  assert.deepEqual(o2.satirlar, [{ etiket: "Yaş", deneyFazla: true, sira: 4 }]);
  assert.equal(o2.orantiliFark, false);
  assert.equal(o2.yakin, 3);
});

test("özet metinleri", () => {
  assert.equal(OZET_DEGERLERI(ADLAR, "%22,2", "%29,6"), "(Deney %22,2 · Kontrol %29,6)");
  assert.equal(OZET_GOSTERGE_ETIKETI("Yaş"), "“Yaş” bilgisi boş olanlar");
  assert.equal(OZET_YAKIN(5), "Grafikteki diğer 5 satırda iki grup birbirine çok yakın.");
  assert.equal(OZET_KALAN(1234), "ve 1.234 satır daha (ayrıntılı grafikte)");
  assert.equal(
    OZET_ORANTILI,
    "Orantılı dağıtılan bilgilerde, kişiler tam bölünemediği için kaçınılmaz küçük farklar kaldı; ayrıntılı grafikte görebilirsiniz.",
  );
  assert.equal(AYRINTILI_GRAFIK, "Ayrıntılı grafik");
  assert.equal(GRAFIK_ISARET_ACIKLAMASI, "▲ küçük fark (|fark| ≥ 0,1)");
});

test("sayiBicim", () => {
  assert.equal(sayiBicim(-0.0743, 3), "−0,074");
  assert.equal(sayiBicim(null, 2), "—");
  assert.equal(sayiBicim(Infinity, 2), "—");
  assert.equal(sayiBicim(NaN, 2), "—");
  assert.equal(sayiBicim(1234567.891, 2), "1.234.567,89");
  assert.equal(sayiBicim(-0.0001, 2), "0,00");
  assert.equal(sayiBicim(12, 0), "12");
});

test("eksenSiniri: en az 0,2; aşan |SMD| 0,05 katına; negatif, null ve sonlu olmayan", () => {
  const g = (...smd: (number | null)[]) =>
    eksenSiniri([
      { degisken: "A", tabaka: false, katli: false, duzeySayisi: 0, maxSmd: null, maxSira: null, satirlar: smd.map((x, sira) => ({ etiket: "A", smd: x, isaret: false, sira })) },
    ]);
  assert.equal(eksenSiniri([]), 0.2);
  assert.equal(g(0.2), 0.2);
  assert.equal(g(0.05, -0.12), 0.2);
  assert.ok(Math.abs(g(0.23) - 0.25) < 1e-12);
  assert.ok(Math.abs(g(-0.23) - 0.25) < 1e-12);
  assert.ok(Math.abs(g(0.25) - 0.25) < 1e-12);
  assert.ok(Math.abs(g(-0.31, 0.1) - 0.35) < 1e-12);
  assert.equal(g(null, Infinity, NaN, -Infinity, 0.1), 0.2);
});

test("ekranUyarilari: TABAKALAMA_KAPALI varsa TABAKA_BIRLESTIRILDI gizlenir, ötekiler kalır", () => {
  const birlesti: Uyari = { kod: "TABAKA_BIRLESTIRILDI", ozgun: [{ degerler: ["A"] }, { degerler: ["B"] }], hedef: "tum" };
  const kapali: Uyari = { kod: "TABAKALAMA_KAPALI" };
  const rank: Uyari = { kod: "RANK_DUSUK", k_etkin_denge: 3, r_denge: 2 };
  assert.deepEqual(ekranUyarilari([birlesti, kapali, rank]), [kapali, rank]);
  // Çökme yoksa birleştirme uyarısı kalır; girdi değişmez.
  const girdi = [birlesti, rank];
  assert.deepEqual(ekranUyarilari(girdi), girdi);
  assert.equal(girdi.length, 2);
});

test("sabitSutunlar: yalnız tek değer ve hiç boş yok; tek değer + boş sabit sayılmaz", () => {
  const sutun = (index: number, header: string, distinct: number, missing: number) =>
    ({ index, header, distinct, missing }) as never;
  const sema = {
    headers: [],
    n_rows: 10,
    columns: [sutun(0, "A", 2, 0), sutun(1, "B", 1, 0), sutun(2, "C", 1, 3)],
    warnings: [{ kod: "SABIT_SUTUN", sutun: "A" }],
  } as never;
  assert.deepEqual([...sabitSutunlar(sema)], ["B"]);
  assert.equal(sabitSutunlar(null).size, 0);
});

test("herkeste aynı bilgi: '— Herkeste aynı', küçük fark sayılmaz, Love satırı yok", () => {
  const c = yapilandirma([
    ["Yaş", "numeric"],
    ["Şube", "categorical"],
  ]);
  const r = rapor([sayisal("Yaş", 0.02), oranli("Şube", "A", "Duzey", 0.4, 0.9, 0.5)]);
  const sabit = new Set(["Şube"]);
  const d = bilgiDurumlari(r, c, [], ADLAR, sabit);
  assert.deepEqual(d.map((x) => [x.degisken, x.durum, x.aciklama]), [
    ["Yaş", "dengeli", null],
    ["Şube", "herkeste_ayni", null],
  ]);
  assert.equal(hukum(d, [], KRITER).baslik, "● Gruplar dengeli");
  // Sabit bilgi verilmezse aynı satır küçük fark sayılırdı.
  assert.equal(bilgiDurumlari(r, c, [], ADLAR).find((x) => x.degisken === "Şube")?.durum, "kucuk_fark");
  assert.deepEqual(loveSatirlari(r, c, sabit).map((g) => g.degisken), ["Yaş"]);
  const baska = [durum("Yaş", "kucuk_fark"), durum("Şube", "herkeste_ayni")];
  assert.equal(hukum(baska, [], KRITER).baslik, "▲ Bir bilgide küçük fark var");
});

function sayisalOzetli(degisken: string, t: [number, number], c: [number, number]): RaporSatiri {
  return {
    ...sayisal(degisken, 0),
    deney: { Sayisal: { n: 10, ortalama: t[0], ss: t[1] } },
    kontrol: { Sayisal: { n: 10, ortalama: c[0], ss: c[1] } },
  };
}

function duzeySayili(degisken: string, duzey: string, t: number, c: number): RaporSatiri {
  return {
    ...oranli(degisken, duzey, "Duzey", 0),
    deney: { Oran: { n: 10, sayi: t, oran: t / 10 } },
    kontrol: { Oran: { n: 10, sayi: c, oran: c / 10 } },
  };
}

function gostergeSayili(degisken: string, t: number, c: number): RaporSatiri {
  return {
    ...oranli(degisken, null, "Gosterge", 0),
    deney: { Oran: { n: 10, sayi: t, oran: t / 10 } },
    kontrol: { Oran: { n: 10, sayi: c, oran: c / 10 } },
  };
}

test("sabitAtananlar: kategorik; atananlarda tek düzey sabit, eksik düzeyi görülürse değil", () => {
  const c = yapilandirma([["Şube", "categorical"]]);
  // exclude_rows: boşlu satırlar atanmadı; atananlarda yalnız "A" görülüyor.
  const disla = rapor([duzeySayili("Şube", "A", 5, 5), duzeySayili("Şube", "B", 0, 0)]);
  assert.deepEqual([...sabitAtananlar(disla, c)], ["Şube"]);
  // mean_indicator: boş kişiler "Eksik" düzeyi olarak atananlarda; sabit değil.
  const gosterge = rapor([duzeySayili("Şube", "Eksik", 1, 2), duzeySayili("Şube", "A", 4, 3)]);
  assert.equal(sabitAtananlar(gosterge, c).size, 0);
  const iki = rapor([duzeySayili("Şube", "A", 5, 4), duzeySayili("Şube", "B", 0, 1)]);
  assert.equal(sabitAtananlar(iki, c).size, 0);
});

test("sabitAtananlar: sayısal; SS = 0 ve eşit ortalama; eksik göstergesi değişirse değil", () => {
  const c = yapilandirma([["Puan", "numeric"]]);
  assert.deepEqual([...sabitAtananlar(rapor([sayisalOzetli("Puan", [5, 0], [5, 0])]), c)], ["Puan"]);
  // exclude_rows: gösterge satırı yok, atananlar aynı değer.
  assert.deepEqual(
    [...sabitAtananlar(rapor([sayisalOzetli("Puan", [5, 0], [5, 0]), gostergeSayili("Puan", 0, 0)]), c)],
    ["Puan"],
  );
  // mean_indicator: tek değer + boşlar; gösterge değişir.
  assert.equal(
    sabitAtananlar(rapor([sayisalOzetli("Puan", [5, 0], [5, 0]), gostergeSayili("Puan", 2, 1)]), c).size,
    0,
  );
  assert.equal(sabitAtananlar(rapor([sayisalOzetli("Puan", [5, 0], [6, 0])]), c).size, 0);
  assert.equal(sabitAtananlar(rapor([sayisalOzetli("Puan", [5, 0.5], [5, 0])]), c).size, 0);
});

// Çekirdeğin `sayisal_ozet` hesabının taklidi: ortalama x0 + Σ(x − x0)/n (dizi sırası, tek döngü),
// ss iki geçişli, aynı ortalamayla, bölen n − 1.
function kaydirilmisOzet(v: number[]): { n: number; ortalama: number; ss: number } {
  const x0 = v[0];
  let fark = 0;
  for (const x of v) fark += x - x0;
  const ortalama = x0 + fark / v.length;
  let kk = 0;
  for (const x of v) kk += (x - ortalama) * (x - ortalama);
  return { n: v.length, ortalama, ss: Math.sqrt(kk / (v.length - 1)) };
}

function ozetten(degisken: string, t: number[], c: number[]): RaporSatiri {
  return {
    ...sayisal(degisken, 0),
    deney: { Sayisal: kaydirilmisOzet(t) },
    kontrol: { Sayisal: kaydirilmisOzet(c) },
  };
}

test("sabitAtananlar: çekirdeğin kaydırılmış ortalamasıyla sabit sütun tam eşit çıkar", () => {
  const c = yapilandirma([["Ateş", "numeric"]]);
  const dizi = (x: number, n: number) => Array.from({ length: n }, () => x);
  for (const x of [36.6, 0.1]) {
    // Eski toplam/n hesabı 36,6 × 13'te son bitte saparak sütunu "sabit değil" gösteriyordu.
    assert.deepEqual([...sabitAtananlar(rapor([ozetten("Ateş", dizi(x, 7), dizi(x, 13))]), c)], ["Ateş"]);
    assert.deepEqual([...sabitAtananlar(rapor([ozetten("Ateş", dizi(x, 13), dizi(x, 7))]), c)], ["Ateş"]);
  }
  // Karışık değerler sabit değil.
  assert.equal(
    sabitAtananlar(rapor([ozetten("Ateş", [36.6, 36.600001, 36.6], dizi(36.6, 7))]), c).size,
    0,
  );
  // Bir grupta SS = 1e-3: sabit değil (tolerans yok).
  assert.equal(sabitAtananlar(rapor([sayisalOzetli("Ateş", [36.6, 1e-3], [36.6, 0])]), c).size, 0);
});

test("eksenEtiketleri: adım eksen aralığına ve genişliğe göre; en az mesafe; 0 her zaman var", () => {
  assert.deepEqual(eksenEtiketleri(0.2, 320), [-0.2, -0.1, 0, 0.1, 0.2]);
  assert.deepEqual(eksenEtiketleri(0.75, 320), [-0.6, -0.4, -0.2, 0, 0.2, 0.4, 0.6]);
  const aralik = (e: number[], sinir: number, w: number) => (w * (e[1] - e[0])) / (2 * sinir);
  const buyuk = eksenEtiketleri(2.3, 320);
  assert.ok(aralik(buyuk, 2.3, 320) >= 40);
  assert.ok(buyuk.includes(0));
  for (let i = 1; i < buyuk.length; i++) assert.ok(Math.abs(buyuk[i] - buyuk[i - 1] - (buyuk[1] - buyuk[0])) < 1e-12);
  // Dar genişlik adımı büyütür.
  const dar = eksenEtiketleri(0.3, 160);
  assert.deepEqual(dar, [-0.2, 0, 0.2]);
  // Kayan nokta artığı yok.
  assert.ok(eksenEtiketleri(0.75, 320).every((v) => v === Math.round(v * 10) / 10));
  for (const w of [100, 160, 320, 600, 1200])
    for (const r of [0.2, 0.25, 0.35, 0.5, 0.75, 1, 1.5, 2.3, 4]) assert.ok(eksenEtiketleri(r, w).includes(0));
});

test("eksenEtiketleri: üst kademeler 2 ve 5; aralık kuralı geniş eksende de tutar; '<' sınırı", () => {
  const aralik = (e: number[], sinir: number, w: number) => (w * (e[1] - e[0])) / (2 * sinir);
  for (const [sinir, w] of [[4, 120], [4.5, 320], [10, 320]] as const) {
    const e = eksenEtiketleri(sinir, w);
    if (e.length > 1) assert.ok(aralik(e, sinir, w) >= 40 - 1e-9, `${sinir}@${w}`);
    assert.ok(e.includes(0));
  }
  assert.deepEqual(eksenEtiketleri(4, 120), [-4, 0, 4]);
  assert.deepEqual(eksenEtiketleri(4, 60), [0]);
  assert.deepEqual(eksenEtiketleri(4.5, 320), [-4, -2, 0, 2, 4]);
  // Tam 40 px: adım büyümez; 159 px: büyür.
  assert.deepEqual(eksenEtiketleri(0.2, 160), [-0.2, -0.1, 0, 0.1, 0.2]);
  assert.deepEqual(eksenEtiketleri(0.2, 159), [-0.2, 0, 0.2]);
});

test("eksenEtiketMetni: işaretsiz mutlak değer (aynalı grafik, Görev 27); 0,1'in katı değilse 2 ondalık", () => {
  const metinler = (sinir: number, w: number) => eksenEtiketleri(sinir, w).map(eksenEtiketMetni);
  assert.deepEqual(metinler(0.2, 320), ["0,2", "0,1", "0", "0,1", "0,2"]);
  // Uç etiket yedeği (−r, 0, r) de işaretsiz.
  assert.deepEqual(metinler(0.45, 150), ["0,45", "0", "0,45"]);
  assert.deepEqual(metinler(1.95, 150), ["1,95", "0", "1,95"]);
  // 0,35 @ 140 px: adım 0,2 yeter, uçlar etiketlenmez.
  assert.deepEqual(metinler(0.35, 140), ["0,2", "0", "0,2"]);
  assert.equal(eksenEtiketMetni(0.3), "0,3");
  assert.equal(eksenEtiketMetni(-0.1), "0,1");
  assert.equal(eksenEtiketMetni(2), "2,0");
  assert.equal(eksenEtiketMetni(0), "0");
  for (const r of [0.2, 0.35, 0.75, 2.3, 4.5])
    for (const w of [60, 140, 320, 1200])
      for (const m of metinler(r, w)) assert.ok(!m.includes("−") && !m.includes("-"), `${r}@${w}: ${m}`);
});

test("farkMutlak: çekirdeğin SMD metninden baştaki eksi kalkar; yeniden yuvarlanmaz (Görev 27)", () => {
  assert.equal(farkMutlak("−0,170"), "0,170");
  assert.equal(farkMutlak("-0,170"), "0,170");
  assert.equal(farkMutlak("0,170"), "0,170");
  assert.equal(farkMutlak("−1,234"), "1,234");
  assert.equal(farkMutlak("0,000"), "0,000");
  assert.equal(farkMutlak("—"), "—");
});

test("grafikOkunan: işaretsiz Fark, yön sözle ve değerler; deneyde fazla, kontrolde fazla, eşit, tanımsız (Görev 27)", () => {
  const adlar: [string, string] = ["Müdahale", "Bekleme"];
  // Deneyde fazla (SMD pozitif).
  assert.equal(
    grafikOkunan("İl, Bursa", "0,210", adlar, true, ["%18,5", "%11,1"]),
    "İl, Bursa: küçük fark; fark 0,210; Müdahale grubunda daha fazla (Müdahale %18,5, Bekleme %11,1).",
  );
  // Kontrolde fazla (SMD negatif; U+2212 ya da ASCII eksi).
  assert.equal(
    grafikOkunan("İl, İstanbul", "−0,170", ["Deney", "Kontrol"], true, ["%22,2", "%29,6"]),
    "İl, İstanbul: küçük fark; fark 0,170; Kontrol grubunda daha fazla (Deney %22,2, Kontrol %29,6).",
  );
  assert.equal(
    grafikOkunan("Yaş", "-0,050", adlar, false, ["41,20", "41,90"]),
    "Yaş: fark 0,050; Bekleme grubunda daha fazla (Müdahale 41,20, Bekleme 41,90).",
  );
  // Eşit.
  assert.equal(
    grafikOkunan("Öğrenim, Lisans", "0,000", adlar, false, ["%25,9", "%25,9"]),
    "Öğrenim, Lisans: fark 0,000; iki grupta aynı (Müdahale %25,9, Bekleme %25,9).",
  );
  assert.equal(
    grafikOkunan("Öğrenim, Lisans", "−0,000", adlar, false, ["%25,9", "%25,9"]),
    "Öğrenim, Lisans: fark 0,000; iki grupta aynı (Müdahale %25,9, Bekleme %25,9).",
  );
  // Tanımsız: yön yok; olan değer okunur, "—" yerine "değer yok".
  assert.equal(
    grafikOkunan("Yaş", "—", ["Deney", "Kontrol"], false, ["44,08", "—"]),
    "Yaş: fark hesaplanamadı (Deney 44,08, Kontrol değer yok).",
  );
  assert.equal(grafikOkunan("Sabit", "—", adlar, false, ["—", "—"]), "Sabit: fark hesaplanamadı (Müdahale değer yok, Bekleme değer yok).");
  // ▲ olmayan satırda "küçük fark" yok.
  assert.equal(
    grafikOkunan("Ankara", "0,092", ["Deney", "Kontrol"], false, ["%22,2", "%18,5"]),
    "Ankara: fark 0,092; Deney grubunda daha fazla (Deney %22,2, Kontrol %18,5).",
  );
  // Katlı bilginin başlık satırı (değer sütunu yok): değerler okunmaz.
  assert.equal(grafikOkunan("Bölüm", "−0,120", adlar, true, null), "Bölüm: küçük fark; fark 0,120; Bekleme grubunda daha fazla.");
  assert.equal(grafikOkunan("Bölüm", "—", adlar, false, null), "Bölüm: fark hesaplanamadı.");
});

const HEPSI = "Bütün bilgilerde iki grup birbirine çok yakın.";
const KARSILASTIRMA_YOK = "Dengelenecek bilgi olmadığı için grafikte karşılaştırma yok.";

test("grafikBasligi: beş metin ve öğe yazımı", () => {
  const fark = (d: string) => durum(d, "kucuk_fark");
  const a = (degisken: string, secenekler: string[] = [], gosterge = false) => ({ degisken, secenekler, gosterge });
  assert.equal(grafikBasligi([durum("Yaş", "dengeli"), durum("İl", "dengeli", "etkin")], [], "iyi"), HEPSI);
  assert.equal(
    grafikBasligi([fark("Eğitim"), durum("Yaş", "dengeli")], [a("Eğitim", ["Lisans"])], "dikkat"),
    "Eğitim (Lisans) dışında bütün bilgilerde iki grup birbirine çok yakın.",
  );
  assert.equal(
    grafikBasligi([fark("Eğitim"), fark("Yaş")], [a("Eğitim", ["Lisans", "Doktora"]), a("Yaş")], "dikkat"),
    "Eğitim (Lisans, Doktora) ve Yaş dışında bütün bilgilerde iki grup birbirine çok yakın.",
  );
  assert.equal(
    grafikBasligi([fark("Eğitim"), fark("Yaş")], [a("Eğitim", ["A", "B", "C"]), a("Yaş", [], true)], "dikkat"),
    "Eğitim (3 seçenek) ve Yaş (eksik) dışında bütün bilgilerde iki grup birbirine çok yakın.",
  );
  assert.equal(
    grafikBasligi([fark("A"), fark("B"), fark("C"), durum("D", "dengeli")], [a("A"), a("B"), a("C")], "dikkat"),
    "3 bilgide gruplar arasında küçük fark var; ayrıntı aşağıda.",
  );
  // Kategorik seçenek ve eksik göstergesi birlikte.
  assert.equal(
    grafikBasligi([fark("Eğitim")], [a("Eğitim", ["Lisans"], true)], "dikkat"),
    "Eğitim (Lisans, eksik) dışında bütün bilgilerde iki grup birbirine çok yakın.",
  );
  // Ölçüt yok ya da r = 0: yalnız kartın nötr hükmü karar verir.
  assert.equal(grafikBasligi([durum("İl", "dengeli", "etkin")], [], "notr"), KARSILASTIRMA_YOK);
  assert.equal(grafikBasligi([fark("Yaş")], [a("Yaş")], "notr"), KARSILASTIRMA_YOK);
  assert.equal(grafikBasligi([], [], "notr"), KARSILASTIRMA_YOK);
  // Çok uzun ve Türkçe karakterli adlar kısaltılmaz.
  const uzun = "İleri Düzey Müdahale Öncesi Ölçüm (ığüşöç)";
  assert.equal(
    grafikBasligi([fark(uzun)], [a(uzun, ["Çok yüksek"])], "dikkat"),
    `${uzun} (Çok yüksek) dışında bütün bilgilerde iki grup birbirine çok yakın.`,
  );
});

test("farkAyrintilari: |SMD| ≥ 0,1 olan seçenekler ve gösterge; iki düzeyde yalnız grafikteki ilk düzey", () => {
  const c = yapilandirma([
    ["Eğitim", "categorical"],
    ["Sigara", "categorical"],
    ["Yaş", "numeric"],
    ["Gelir", "numeric"],
    ["Boy", "numeric"],
  ]);
  const r = rapor([
    oranli("Eğitim", "Lise", "Duzey", 0.02),
    oranli("Eğitim", "Lisans", "Duzey", 0.12),
    oranli("Eğitim", "Doktora", "Duzey", -0.11),
    oranli("Eğitim", null, "Gosterge", 0.15),
    oranli("Sigara", "Evet", "Duzey", -0.2),
    oranli("Sigara", "Hayır", "Duzey", 0.2),
    sayisal("Yaş", 0.01),
    oranli("Yaş", null, "Gosterge", 0.13),
    sayisal("Gelir", -0.3),
    oranli("Gelir", null, "Gosterge", 0.13),
    sayisal("Boy", 0.01),
  ]);
  const d = bilgiDurumlari(r, c, [], ADLAR);
  assert.deepEqual(farkAyrintilari(r, d), [
    { degisken: "Gelir", secenekler: [], gosterge: false },
    { degisken: "Sigara", secenekler: ["Evet"], gosterge: false },
    { degisken: "Eğitim", secenekler: ["Lisans", "Doktora"], gosterge: true },
    { degisken: "Yaş", secenekler: [], gosterge: true },
  ]);
  assert.equal(grafikBasligi(d, farkAyrintilari(r, d), hukum(d, [], KRITER).tur), "4 bilgide gruplar arasında küçük fark var; ayrıntı aşağıda.");
});

test("grafikBasligi ve Sonuç kartı aynı bilgi kümesine dayanır: kart 'iyi' ⇔ başlık 'Bütün bilgilerde…'", () => {
  type Senaryo = { ad: string; sutunlar: [string, Role][]; satirlar: RaporSatiri[]; uyarilar?: Uyari[]; kriter?: KriterOzeti; sabit?: string[] };
  const senaryolar: Senaryo[] = [
    { ad: "dengeli", sutunlar: [["Yaş", "numeric"], ["Bölüm", "categorical"]], satirlar: [sayisal("Yaş", 0.02), oranli("Bölüm", "A", "Duzey", 0.05), oranli("Bölüm", "B", "Duzey", -0.05)] },
    { ad: "bir sayısal fark", sutunlar: [["Yaş", "numeric"]], satirlar: [sayisal("Yaş", -0.12)] },
    { ad: "gösterge farkı", sutunlar: [["Yaş", "numeric"]], satirlar: [sayisal("Yaş", 0.02), oranli("Yaş", null, "Gosterge", 0.15)] },
    { ad: "eşikte (0,1)", sutunlar: [["Yaş", "numeric"]], satirlar: [sayisal("Yaş", 0.1)] },
    { ad: "eşiğin altında (0,0999)", sutunlar: [["Yaş", "numeric"]], satirlar: [sayisal("Yaş", -0.0999)] },
    { ad: "tabakada büyük SMD sayılmaz", sutunlar: [["İl", "stratum"], ["Yaş", "numeric"]], satirlar: [oranli("İl", "A", "Duzey", 0.5), oranli("İl", "B", "Duzey", -0.5), sayisal("Yaş", 0.03)] },
    { ad: "çökmüş tabaka", sutunlar: [["İl", "stratum"], ["Yaş", "numeric"]], satirlar: [oranli("İl", "A", "Duzey", 0.5), sayisal("Yaş", 0.03)], uyarilar: [{ kod: "TABAKALAMA_KAPALI" }] },
    { ad: "herkeste aynı büyük SMD sayılmaz", sutunlar: [["Yaş", "numeric"], ["Şube", "categorical"]], satirlar: [sayisal("Yaş", 0.02), oranli("Şube", "A", "Duzey", 0.4)], sabit: ["Şube"] },
    { ad: "iki bilgi", sutunlar: [["Yaş", "numeric"], ["Bölüm", "categorical"]], satirlar: [sayisal("Yaş", 0.2), oranli("Bölüm", "A", "Duzey", 0.11), oranli("Bölüm", "B", "Duzey", -0.11)] },
    { ad: "üç bilgi", sutunlar: [["A", "numeric"], ["B", "numeric"], ["C", "numeric"]], satirlar: [sayisal("A", 0.2), sayisal("B", -0.2), sayisal("C", 0.15)] },
    { ad: "ölçüt yok", sutunlar: [["İl", "stratum"]], satirlar: [oranli("İl", "A", "Duzey", 0)], uyarilar: [{ kod: "OLCUT_YOK" }] },
    { ad: "r = 0", sutunlar: [["Şube", "categorical"]], satirlar: [oranli("Şube", "A", "Duzey", 0)], kriter: { ...KRITER, r: 0 }, sabit: ["Şube"] },
    { ad: "SMD tanımsız", sutunlar: [["Yaş", "numeric"]], satirlar: [sayisal("Yaş", null)] },
  ];
  let iyi = 0;
  let iyiDegil = 0;
  for (const s of senaryolar) {
    const c = yapilandirma(s.sutunlar);
    const r = rapor(s.satirlar);
    const u = s.uyarilar ?? [];
    const d = bilgiDurumlari(r, c, u, ADLAR, new Set(s.sabit ?? []));
    const h = hukum(d, u, s.kriter ?? KRITER);
    const baslik = grafikBasligi(d, farkAyrintilari(r, d), h.tur);
    assert.equal(h.tur === "iyi", baslik === HEPSI, `${s.ad}: kart ${h.tur}, başlık "${baslik}"`);
    assert.equal(h.tur === "notr", baslik === KARSILASTIRMA_YOK, `${s.ad}: kart ${h.tur}, başlık "${baslik}"`);
    // Farklı bilgi sayısı kartla aynı.
    const k = d.filter((x) => x.durum === "kucuk_fark").length;
    if (h.tur === "dikkat" && k >= 3) assert.equal(baslik, `${k} bilgide gruplar arasında küçük fark var; ayrıntı aşağıda.`);
    if (h.tur === "dikkat" && k < 3)
      for (const x of d.filter((y) => y.durum === "kucuk_fark")) assert.ok(baslik.includes(x.degisken), `${s.ad}: ${x.degisken}`);
    if (h.tur === "iyi") iyi++;
    else iyiDegil++;
  }
  assert.ok(iyi >= 3 && iyiDegil >= 3);
});

// --- Görev 32: eksik veri yüzünden dışarıda kalanlar satırı ---

/**
 * 1'den 99'a her tam yüzdenin ekli yazımı, elle yazılmış tablo (proje sahibi kararı, 20 Aralık 2026):
 * ek üreten işlevden ya da bir kuraldan türetilmez.
 */
const YUZDE_TABLOSU: Record<number, string> = {
  1: "%1'i", 2: "%2'si", 3: "%3'ü", 4: "%4'ü", 5: "%5'i", 6: "%6'sı", 7: "%7'si", 8: "%8'i", 9: "%9'u",
  10: "%10'u", 11: "%11'i", 12: "%12'si", 13: "%13'ü", 14: "%14'ü", 15: "%15'i", 16: "%16'sı", 17: "%17'si",
  18: "%18'i", 19: "%19'u", 20: "%20'si", 21: "%21'i", 22: "%22'si", 23: "%23'ü", 24: "%24'ü", 25: "%25'i",
  26: "%26'sı", 27: "%27'si", 28: "%28'i", 29: "%29'u", 30: "%30'u", 31: "%31'i", 32: "%32'si", 33: "%33'ü",
  34: "%34'ü", 35: "%35'i", 36: "%36'sı", 37: "%37'si", 38: "%38'i", 39: "%39'u", 40: "%40'ı", 41: "%41'i",
  42: "%42'si", 43: "%43'ü", 44: "%44'ü", 45: "%45'i", 46: "%46'sı", 47: "%47'si", 48: "%48'i", 49: "%49'u",
  50: "%50'si", 51: "%51'i", 52: "%52'si", 53: "%53'ü", 54: "%54'ü", 55: "%55'i", 56: "%56'sı", 57: "%57'si",
  58: "%58'i", 59: "%59'u", 60: "%60'ı", 61: "%61'i", 62: "%62'si", 63: "%63'ü", 64: "%64'ü", 65: "%65'i",
  66: "%66'sı", 67: "%67'si", 68: "%68'i", 69: "%69'u", 70: "%70'i", 71: "%71'i", 72: "%72'si", 73: "%73'ü",
  74: "%74'ü", 75: "%75'i", 76: "%76'sı", 77: "%77'si", 78: "%78'i", 79: "%79'u", 80: "%80'i", 81: "%81'i",
  82: "%82'si", 83: "%83'ü", 84: "%84'ü", 85: "%85'i", 86: "%86'sı", 87: "%87'si", 88: "%88'i", 89: "%89'u",
  90: "%90'ı", 91: "%91'i", 92: "%92'si", 93: "%93'ü", 94: "%94'ü", 95: "%95'i", 96: "%96'sı", 97: "%97'si",
  98: "%98'i", 99: "%99'u",
};

test("yuzdeMetni: 1'den 99'a her tam yüzde elle yazılmış tablodaki ekle", () => {
  assert.equal(Object.keys(YUZDE_TABLOSU).length, 99);
  for (let n = 1; n <= 99; n++) assert.equal(yuzdeMetni(n, 100), YUZDE_TABLOSU[n], String(n));
  assert.equal(yuzdeEki(100), "ü");
});

test("yuzdeMetni: tam sayıya yuvarlanır; sıfıra yuvarlanan %1'inden azı, 100'e yuvarlanan (herkes değilse) %99'undan fazlası", () => {
  assert.equal(yuzdeMetni(26, 60), "%43'ü");
  assert.equal(yuzdeMetni(42, 120), "%35'i");
  assert.equal(yuzdeMetni(24, 60), "%40'ı");
  assert.equal(yuzdeMetni(30, 60), "%50'si");
  assert.equal(yuzdeMetni(6, 100), "%6'sı");
  assert.equal(yuzdeMetni(1, 200), "%1'i");
  assert.equal(yuzdeMetni(4, 1000), "%1'inden azı");
  assert.equal(yuzdeMetni(996, 1000), "%99'undan fazlası");
  assert.equal(yuzdeMetni(60, 60), "%100'ü");
});

const eksikUyarisi = (sayi: number): Uyari => ({ kod: "EKSIK_NEDENIYLE_DISARIDA", sayi });

test("eksikDokumu: Burs 24, Yaş 3, bir kişi ikisinde eksik; 17/17 → rastgele cümlesi yok", () => {
  assert.equal(
    eksikDokumu({
      eksikSayilari: [{ bilgi: "Yaş", sayi: 3 }, { bilgi: "Burs", sayi: 24 }],
      uyarilar: [eksikUyarisi(26)],
      toplam: 60,
      disarida: 26,
    }),
    "Eksik bilgi yüzünden 26 kişi (listenin %43'ü) gruplara alınmadı: Burs 24, Yaş 3. Bir kişi birden fazla bilgide eksik olabilir.",
  );
});

test("eksikDokumu: 12/12 → iki neden birlikte, rastgele cümlesi aynı satırın sonunda", () => {
  assert.equal(
    eksikDokumu({
      eksikSayilari: [{ bilgi: "Yaş", sayi: 3 }, { bilgi: "Burs", sayi: 24 }],
      uyarilar: [eksikUyarisi(26)],
      toplam: 60,
      disarida: 36,
    }),
    "Eksik bilgi yüzünden 26 kişi (listenin %43'ü) gruplara alınmadı: Burs 24, Yaş 3. Bir kişi birden fazla bilgide eksik olabilir. Öteki 10 kişi, grupların toplamı gruplara alınabilecek kişi sayısından az olduğu için rastgele seçimle dışarıda kaldı.",
  );
});

test("eksikDokumu: eksik yüzünden kimse dışarıda değilse ya da başka yöntemde satır yok", () => {
  // Kimse dışarıda değil.
  assert.equal(eksikDokumu({ eksikSayilari: [], uyarilar: [], toplam: 60, disarida: 0 }), null);
  // Yalnızca rastgele dışarıda kalanlar (başka yöntem: sayılar boş, uyarı yok).
  assert.equal(eksikDokumu({ eksikSayilari: [], uyarilar: [], toplam: 60, disarida: 20 }), null);
});

test("eksikDokumu: tek sütun, çakışma yok → ek cümle yok", () => {
  assert.equal(
    eksikDokumu({ eksikSayilari: [{ bilgi: "Burs", sayi: 24 }], uyarilar: [eksikUyarisi(24)], toplam: 60, disarida: 24 }),
    "Eksik bilgi yüzünden 24 kişi (listenin %40'ı) gruplara alınmadı: Burs 24.",
  );
});

test("eksikDokumu: çakışmasız eksikler (toplam = dışarıda kalan) → ek cümle yok", () => {
  assert.equal(
    eksikDokumu({
      eksikSayilari: [{ bilgi: "Yaş", sayi: 3 }, { bilgi: "Burs", sayi: 23 }],
      uyarilar: [eksikUyarisi(26)],
      toplam: 60,
      disarida: 26,
    }),
    "Eksik bilgi yüzünden 26 kişi (listenin %43'ü) gruplara alınmadı: Burs 23, Yaş 3.",
  );
});

test("eksikDokumu: altıdan fazla sütun → azalan sıra (eşitlikte dosya sırası), en çok 5, \"ve N bilgi daha\"", () => {
  const eksikSayilari = [
    { bilgi: "A", sayi: 1 },
    { bilgi: "B", sayi: 5 },
    { bilgi: "C", sayi: 2 },
    { bilgi: "D", sayi: 5 },
    { bilgi: "E", sayi: 1 },
    { bilgi: "F", sayi: 3 },
    { bilgi: "G", sayi: 1 },
  ];
  assert.equal(
    eksikDokumu({ eksikSayilari, uyarilar: [eksikUyarisi(10)], toplam: 60, disarida: 10 }),
    "Eksik bilgi yüzünden 10 kişi (listenin %17'si) gruplara alınmadı: B 5, D 5, F 3, C 2, A 1 ve 2 bilgi daha. Bir kişi birden fazla bilgide eksik olabilir.",
  );
  // Girdi değişmez.
  assert.deepEqual(eksikSayilari.map((e) => e.bilgi), ["A", "B", "C", "D", "E", "F", "G"]);
});

test("eksikDokumu: %1'inden azı, %99'undan fazlası ve binlik ayırıcı", () => {
  assert.equal(
    eksikDokumu({ eksikSayilari: [{ bilgi: "Yaş", sayi: 4 }], uyarilar: [eksikUyarisi(4)], toplam: 1000, disarida: 4 }),
    "Eksik bilgi yüzünden 4 kişi (listenin %1'inden azı) gruplara alınmadı: Yaş 4.",
  );
  assert.equal(
    eksikDokumu({ eksikSayilari: [{ bilgi: "Yaş", sayi: 996 }], uyarilar: [eksikUyarisi(996)], toplam: 1000, disarida: 996 }),
    "Eksik bilgi yüzünden 996 kişi (listenin %99'undan fazlası) gruplara alınmadı: Yaş 996.",
  );
  assert.equal(
    eksikDokumu({ eksikSayilari: [{ bilgi: "Gelir", sayi: 1500 }], uyarilar: [eksikUyarisi(1500)], toplam: 2000, disarida: 1500 }),
    "Eksik bilgi yüzünden 1.500 kişi (listenin %75'i) gruplara alınmadı: Gelir 1.500.",
  );
});
