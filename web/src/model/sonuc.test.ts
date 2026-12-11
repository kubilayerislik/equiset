import { test } from "node:test";
import assert from "node:assert/strict";
import type { AllocationConfig } from "../tipler/cekirdek/AllocationConfig.ts";
import type { BalanceReport } from "../tipler/cekirdek/BalanceReport.ts";
import type { KriterOzeti } from "../tipler/cekirdek/KriterOzeti.ts";
import type { RaporSatiri } from "../tipler/cekirdek/RaporSatiri.ts";
import type { Role } from "../tipler/cekirdek/Role.ts";
import type { Uyari } from "../tipler/cekirdek/Uyari.ts";
import {
  bilgiDurumlari,
  birlestirmeMetni,
  hukum,
  loveSatirlari,
  sayiBicim,
  type BilgiDurumu,
} from "./sonuc.ts";

const ADLAR: [string, string] = ["Deney", "Kontrol"];
const SABIT =
  "Bu küçük fark çoğu çalışma için sorun değildir. Bu bilgi sizin için çok önemliyse, sonraki çalışmada “Her seçeneği gruplara birebir eşit dağıt” seçeneğini kullanın.";

function yapilandirma(sutunlar: [string, Role][]): AllocationConfig {
  return {
    input_name: "deneme.xlsx",
    sheet: "Sayfa1",
    header_row: 1,
    columns: sutunlar.map(([header, role], index) => ({
      index,
      header,
      role,
      merges: [],
      ondalik_ayirici: "otomatik",
    })),
    n_t: 10,
    n_c: 10,
    group_labels: ADLAR,
    p_a: "0.01",
    missing: "mean_indicator",
    seed: "1",
    created_at_unix_ms: 0,
  };
}

function sayisal(degisken: string, smd: number | null, isaret = false): RaporSatiri {
  return {
    degisken,
    duzey: null,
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
  duzey: string | null,
  tur: "Duzey" | "Gosterge",
  smd: number | null,
  pt = 0.5,
  pc = 0.5,
): RaporSatiri {
  return {
    degisken,
    duzey,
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
  const r = rapor([sayisal("Yaş", 0.02), oranli("Eksik: Yaş", null, "Gosterge", 0.15, 0.2, 0.14)]);
  const d = bilgiDurumlari(r, c, [], ADLAR);
  assert.equal(d.length, 1);
  assert.equal(d[0].degisken, "Yaş");
  assert.equal(d[0].durum, "kucuk_fark");
  assert.equal(d[0].tabaka, "yok");
  assert.ok(d[0].aciklama?.endsWith(SABIT));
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
    { kod: "TABAKA_BIRLESTIRILDI", ozgun: ["Bursa", "Trabzon"], hedef: "Küçük tabakalar" },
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
    { kod: "TABAKA_BIRLESTIRILDI", ozgun: ["Bursa", "Trabzon", "Rize"], hedef: "Küçük tabakalar" },
  ];
  const d = bilgiDurumlari(r, c, u, ADLAR);
  assert.equal(d[0].tabaka, "etkin");
  assert.equal(
    d[0].birlestirme,
    "“Bursa”, “Trabzon” ve “Rize” seçeneklerinde az kişi olduğu için bu seçenekler birlikte eşit dağıtıldı.",
  );
});

// Çekirdeğin etiket biçimleri (crates/core/src/strata.rs): havuz kendi tabakası olursa hedef
// "Küçük tabakalar"; havuz en küçük normal tabakaya katılırsa hedef "Küçük tabakalar + <etiket>"
// ve `ozgun` sonunda o normal tabakanın etiketini taşır. Çok sütunlu etiketler " × " ile birleşir.
test("birlestirmeMetni: çekirdeğin hedef etiketleri, “tabaka” kelimesi yok", () => {
  assert.equal(
    birlestirmeMetni({ ozgun: ["Bursa", "Trabzon"], hedef: "Küçük tabakalar" }),
    "“Bursa” ve “Trabzon” seçeneklerinde az kişi olduğu için bu seçenekler birlikte eşit dağıtıldı.",
  );
  assert.equal(
    birlestirmeMetni({ ozgun: ["Trabzon", "İzmir"], hedef: "Küçük tabakalar + İzmir" }),
    "“Trabzon” seçeneğinde az kişi olduğu için “İzmir” ile birlikte eşit dağıtıldı.",
  );
  assert.equal(
    birlestirmeMetni({ ozgun: ["Bursa", "Rize", "Trabzon", "İzmir"], hedef: "Küçük tabakalar + İzmir" }),
    "“Bursa”, “Rize” ve “Trabzon” seçeneklerinde az kişi olduğu için “İzmir” ile birlikte eşit dağıtıldı.",
  );
  assert.equal(
    birlestirmeMetni({
      ozgun: ["Bursa × Erkek", "Bursa × Kadın", "İzmir × Kadın"],
      hedef: "Küçük tabakalar + İzmir × Kadın",
    }),
    "“Bursa × Erkek” ve “Bursa × Kadın” seçeneklerinde az kişi olduğu için “İzmir × Kadın” ile birlikte eşit dağıtıldı.",
  );
  assert.equal(
    birlestirmeMetni({ ozgun: ["Bursa"], hedef: "Küçük tabakalar" }),
    "“Bursa” seçeneğinde az kişi olduğu için bu seçenek ayrı olarak eşit dağıtıldı.",
  );
  // Çökmede hedef "Tüm katılımcılar": birleştirme cümlesi yok (TABAKALAMA_KAPALI anlatır).
  assert.equal(birlestirmeMetni({ ozgun: ["Bursa", "Trabzon"], hedef: "Tüm katılımcılar" }), null);
  for (const m of [
    birlestirmeMetni({ ozgun: ["A", "B"], hedef: "Küçük tabakalar" }),
    birlestirmeMetni({ ozgun: ["A", "X"], hedef: "Küçük tabakalar + X" }),
  ])
    assert.doesNotMatch(m ?? "", /tabaka/i);
});

test("başka uyarılar birleştirme metnini etkilemez", () => {
  const c = yapilandirma([["İl", "stratum"]]);
  const r = rapor([oranli("İl", "Bursa", "Duzey", 0)]);
  const u: Uyari[] = [
    { kod: "SABIT_SUTUN", sutun: "Şube" },
    { kod: "TABAKA_BIRLESTIRILDI", ozgun: ["Bursa", "İzmir"], hedef: "Küçük tabakalar + İzmir" },
  ];
  assert.equal(
    bilgiDurumlari(r, c, u, ADLAR)[0].birlestirme,
    "“Bursa” seçeneğinde az kişi olduğu için “İzmir” ile birlikte eşit dağıtıldı.",
  );
});

test("OLCUT_YOK ya da r = 0 → nötr başlık, iki alt cümle", () => {
  const tabakali = [durum("İl", "dengeli", "etkin")];
  assert.deepEqual(hukum(tabakali, [{ kod: "OLCUT_YOK" }], KRITER), {
    baslik: "● Gruplar oluşturuldu",
    tur: "notr",
    alt: "Seçilen bilgiler birebir eşit dağıtıldı; ek denge araması yapılmadı.",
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
    oranli("Eksik: Yaş", null, "Gosterge", 0.02),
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
  assert.deepEqual(g[1].satirlar, [{ etiket: "Cinsiyet · Erkek", smd: 0.08, isaret: false }]);
  assert.deepEqual(
    g[0].satirlar.map((s) => s.etiket),
    ["D1", "D2", "D3", "D4", "D5", "D6", "D7", "D8", "D9"],
  );
  assert.deepEqual(g[0].satirlar[4], { etiket: "D5", smd: -0.13, isaret: true });
  assert.deepEqual(g[3].satirlar, [
    { etiket: "Yaş", smd: 0.01, isaret: false },
    { etiket: "Yaş · eksik", smd: 0.02, isaret: false },
  ]);
  assert.deepEqual(
    g[4].satirlar.map((s) => s.etiket),
    ["Bursa", "Ankara", "Rize"],
  );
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
