import { test } from "node:test";
import assert from "node:assert/strict";
import type { ApaTablosu } from "../tipler/cekirdek/ApaTablosu.ts";
import type { Parca } from "../tipler/cekirdek/Parca.ts";
import { kopyalaKisayolu, tabloHtml, tabloMetni } from "./kopyala.ts";

const d = (metin: string): Parca => ({ metin, italik: false, ust_simge: false });
const i = (metin: string): Parca => ({ metin, italik: true, ust_simge: false });
const u = (metin: string): Parca => ({ metin, italik: false, ust_simge: true });

/** Sentetik tablo: sayısal, kategorik (+ seçenekler), tabaka işaretli değişken, boş hücreler. */
const TABLO: ApaTablosu = {
  numara: [d("Tablo 1")],
  baslik: [i("Deney <A> ve Kontrol & B Gruplarının Başlangıç Özellikleri")],
  ust_baslik: [[], [d("Deney <A>")], [d("Kontrol & B")], [], [], [], []],
  alt_baslik: [
    [d("Değişken")],
    [d("("), i("n"), d(" = 300)")],
    [d("("), i("n"), d(" = 300)")],
    [d("Test")],
    [d("Karar ("), i("α"), d(" = ,05)")],
    [i("p")],
    [d("SMD")],
  ],
  satirlar: [
    {
      girinti: false,
      hucreler: [
        [d("Yaş, "), i("M"), d(" ("), i("SD"), d(")")],
        [d("34,12 (5,01)")],
        [d("34,20 (4,98)")],
        [i("t"), d("(597,32) = 0,35")],
        [d("Fark anlamlı değil")],
        [d(",735")],
        [d("−0,020")],
      ],
    },
    {
      girinti: false,
      hucreler: [
        [d("İl"), u("a")],
        [],
        [],
        [d("χ²(3, "), i("N"), d(" = 600) = 2,98")],
        [d("Fark anlamlı değil")],
        [d(",390")],
        [],
      ],
    },
    {
      girinti: true,
      hucreler: [[d("Ankara, "), i("n"), d(" (%)")], [d("100 (33,3)")], [d("100 (33,3)")], [], [], [], [d("0,000")]],
    },
  ],
  not: [i("Not."), d(" SMD = standartlaştırılmış ortalama farkı.")],
  dipnotlar: [[u("a"), d(" Bu değişkenin her seçeneği gruplara birebir eşit dağıtılmıştır.")]],
};

test("tabloHtml: yalnız yatay kenarlıklar; sol ve sağ kenarlık yok", () => {
  const h = tabloHtml(TABLO);
  assert.match(h, /border-top:1px solid/);
  assert.match(h, /border-bottom:1px solid/);
  assert.doesNotMatch(h, /border-left/);
  assert.doesNotMatch(h, /border-right/);
  assert.doesNotMatch(h, /border:/);
  assert.match(h, /border-collapse:collapse/);
  // Üç yatay çizgi: üst başlığın üstü, sütun başlıklarının altı, son satırın altı.
  const ust = h.match(/border-top:1px solid/g) ?? [];
  const alt = h.match(/border-bottom:1px solid/g) ?? [];
  assert.equal(ust.length, 7, "üst başlık satırının yedi hücresi");
  assert.equal(alt.length, 14, "sütun başlıkları ve son satırın yedişer hücresi");
});

test("tabloHtml: italik parçalar <i>, üst simge <sup>, numara <b>, Times New Roman 12pt", () => {
  const h = tabloHtml(TABLO);
  assert.match(h, /<b>Tablo 1<\/b>/);
  assert.match(h, /<i>M<\/i>/);
  assert.match(h, /<i>SD<\/i>/);
  assert.match(h, /<i>p<\/i>/);
  assert.match(h, /Karar \(<i>α<\/i> = ,05\)/);
  assert.match(h, /<i>Not\.<\/i>/);
  assert.match(h, /İl<sup>a<\/sup>/);
  assert.match(h, /font-family:'Times New Roman',serif/);
  assert.match(h, /font-size:12pt/);
  assert.doesNotMatch(h, /<b>Değişken<\/b>/, "yalnız numara kalın");
  assert.equal((h.match(/<b>/g) ?? []).length, 1);
  // Sayılar olduğu gibi.
  assert.ok(h.includes("−0,020"));
  assert.ok(h.includes("χ²(3, <i>N</i> = 600) = 2,98"));
  assert.doesNotMatch(h, /class=|<style/, "dışarıdan stil yok");
});

test("tabloHtml: grup adları HTML olarak kaçışlanır", () => {
  const h = tabloHtml(TABLO);
  assert.ok(h.includes("Deney &lt;A&gt;"));
  assert.ok(h.includes("Kontrol &amp; B"));
  assert.ok(!h.includes("<A>"));
});

test("tabloMetni: satır ve sekme sayısı modelle uyumlu; boş hücre boş; Not ve dipnot en altta", () => {
  const m = tabloMetni(TABLO);
  const satirlar = m.split("\n");
  // numara, başlık, iki başlık satırı, 3 gövde satırı, Not, 1 dipnot
  assert.equal(satirlar.length, 2 + 2 + TABLO.satirlar.length + 1 + TABLO.dipnotlar.length);
  assert.equal(satirlar[0], "Tablo 1");
  assert.equal(satirlar[1], "Deney <A> ve Kontrol & B Gruplarının Başlangıç Özellikleri");
  for (const s of satirlar.slice(2, 4 + TABLO.satirlar.length)) {
    assert.equal(s.split("\t").length, 7, `yedi sütun: ${s}`);
  }
  assert.equal(satirlar[2], "\tDeney <A>\tKontrol & B\t\t\t\t");
  assert.equal(satirlar[3], "Değişken\t(n = 300)\t(n = 300)\tTest\tKarar (α = ,05)\tp\tSMD");
  assert.equal(
    satirlar[4],
    "Yaş, M (SD)\t34,12 (5,01)\t34,20 (4,98)\tt(597,32) = 0,35\tFark anlamlı değil\t,735\t−0,020",
  );
  assert.equal(satirlar[5], "İlᵃ\t\t\tχ²(3, N = 600) = 2,98\tFark anlamlı değil\t,390\t");
  assert.equal(satirlar[6], "  Ankara, n (%)\t100 (33,3)\t100 (33,3)\t\t\t\t0,000");
  assert.equal(satirlar[7], "Not. SMD = standartlaştırılmış ortalama farkı.");
  assert.equal(satirlar[8], "ᵃ Bu değişkenin her seçeneği gruplara birebir eşit dağıtılmıştır.");
  assert.ok(!m.endsWith("\n"));
});

test("tabloMetni: hücre metnindeki sekme ve satır sonu tek boşluğa iner; satır hâlâ 7 alan", () => {
  const t: ApaTablosu = {
    ...TABLO,
    satirlar: [{ girinti: false, hucreler: [[d("Il\tAdı\r\nİkinci")], [d("1")], [d("2")], [], [], [], []] }],
  };
  const satirlar = tabloMetni(t).split("\n");
  assert.equal(satirlar.length, 2 + 2 + 1 + 1 + TABLO.dipnotlar.length);
  assert.equal(satirlar[4], "Il Adı İkinci\t1\t2\t\t\t\t");
  assert.equal(satirlar[4].split("\t").length, 7);
});

test("tabloMetni: eşlemesi olmayan üst simge düz yazılır", () => {
  const t: ApaTablosu = { ...TABLO, dipnotlar: [[u("q"), d(" x")]] };
  assert.equal(tabloMetni(t).split("\n").at(-1), "q x");
});

test("kopyalaKisayolu: Mac ve iOS ⌘C, diğerleri Ctrl+C", () => {
  assert.equal(kopyalaKisayolu("MacIntel"), "⌘C");
  assert.equal(kopyalaKisayolu("iPhone"), "⌘C");
  assert.equal(kopyalaKisayolu("iPad"), "⌘C");
  assert.equal(kopyalaKisayolu("Win32"), "Ctrl+C");
  assert.equal(kopyalaKisayolu("Linux x86_64"), "Ctrl+C");
  assert.equal(kopyalaKisayolu(""), "Ctrl+C");
});
