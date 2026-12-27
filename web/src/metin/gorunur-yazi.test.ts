// Görünür yazı denetimi (Görev 15; proje sahibi, 27 Aralık 2026): ekran dosyalarında
// (`web/src/ekranlar`, `web/src/ui`, alt klasörler dahil) metin kümesinin dışında yazılmış görünür yazı
// kalmaz. Kalıntı testi (`kalinti.test.ts`) yalnız Türkçe harflere bakar; "APA tablosu" gibi Türkçe
// harfsiz bir metni yakalayamadı. Burada harf içeren her JSX metni, JSX çocuğu olarak yazılan dize
// sabitleri (`{'…'}`, koşul dalları, şablon parçaları) ve kullanıcıya görünen özniteliklerin
// (`aria-label`, `title`, `placeholder`, `alt`) dize sabitleri sayılır.
//
// İzin listesinin ölçütü (proje sahibi, 27 Aralık 2026): Yalnızca her dilde aynı yazılan simgeler ve
// özel adlar. İki dilde aynı yazılan sözcükler de metin kümesine girer (ör. `sonuc.tabloTest`, "Test").
import { test } from "node:test";
import assert from "node:assert/strict";
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { parseSync } from "vite";

/**
 * İzin listesi: yalnızca her dilde aynı yazılan simgeler ve özel adlar. `dosya` `web/src`'ye göre;
 * `metinler` tam metinler (kırpılmış).
 */
const IZINLI: readonly { dosya: string; metinler: readonly string[]; neden: string }[] = [
  {
    dosya: "ekranlar/Sonuc.tsx",
    metinler: ["SMD", "p", "a"],
    neden: "istatistik simgeleri: ayrıntılı tablonun SMD ve p sütun başlıkları, teknik özetteki pₐ'nın alt simgesi",
  },
  {
    dosya: "ui/Kabuk.tsx",
    metinler: ["Equiset"],
    neden: "ürün adı",
  },
];

const DIZINLER = ["ekranlar", "ui"];
const OZNITELIKLER = new Set(["aria-label", "title", "placeholder", "alt"]);
const HARF = /\p{L}/u;
const SRC = fileURLToPath(new URL("..", import.meta.url));

type Bulgu = { dosya: string; satir: number; metin: string };
type Dugum = Record<string, unknown> & { type?: string; start?: number };

/** Öznitelik değerindeki dize sabitleri: tırnaklı dize ya da `{'…'}` / `{`…`}`'nin sabit parçaları. */
function degerSabitleri(deger: unknown, v: { metin: string; konum: number }[]): void {
  if (deger === null || typeof deger !== "object") return;
  const d = deger as Dugum;
  if (d.type === "Literal" && typeof d.value === "string") v.push({ metin: d.value, konum: d.start ?? 0 });
  else if (d.type === "JSXExpressionContainer") degerSabitleri(d.expression, v);
  else if (d.type === "TemplateLiteral")
    for (const q of d.quasis as Dugum[]) {
      const deger = q.value as { raw: string; cooked?: string | null };
      v.push({ metin: deger.cooked ?? deger.raw, konum: q.start ?? 0 });
    }
  else if (d.type === "ConditionalExpression") {
    degerSabitleri(d.consequent, v);
    degerSabitleri(d.alternate, v);
  } else if (d.type === "LogicalExpression") {
    // `x && 'metin'`, `x || 'metin'`, `x ?? 'metin'`: görünen dal sağdakidir; soldaki sabit de görünebilir.
    degerSabitleri(d.left, v);
    degerSabitleri(d.right, v);
  } else if (d.type === "ParenthesizedExpression") degerSabitleri(d.expression, v);
}

function gez(dugum: unknown, v: { metin: string; konum: number }[]): void {
  if (Array.isArray(dugum)) {
    for (const d of dugum) gez(d, v);
    return;
  }
  if (dugum === null || typeof dugum !== "object") return;
  const d = dugum as Dugum;
  if (d.type === "JSXText") v.push({ metin: String(d.value), konum: d.start ?? 0 });
  // JSX çocuğu olarak yazılan dize sabitleri de metin düğümü olur: `{'…'}`, koşul dalları, şablon parçaları.
  if (d.type === "JSXElement" || d.type === "JSXFragment")
    for (const c of (d.children as Dugum[] | undefined) ?? [])
      if (c.type === "JSXExpressionContainer") degerSabitleri(c.expression, v);
  if (d.type === "JSXAttribute") {
    const ad = d.name as { type?: string; name?: string };
    if (ad.type === "JSXIdentifier" && OZNITELIKLER.has(ad.name ?? "")) degerSabitleri(d.value, v);
  }
  for (const o of Object.values(d)) gez(o, v);
}

/** Kaynaktaki harf içeren görünür yazı sabitleri. */
export function gorunurYazilar(kaynak: string, dosya: string): Bulgu[] {
  const sonuc = parseSync(dosya, kaynak);
  assert.equal(sonuc.errors.length, 0, `${dosya}: çözümlenemedi`);
  const v: { metin: string; konum: number }[] = [];
  gez(sonuc.program, v);
  return v
    .filter(({ metin }) => HARF.test(metin))
    .sort((a, b) => a.konum - b.konum)
    .map(({ metin, konum }) => ({
      dosya,
      // JSX metni önceki satırın sonundan başlayabilir: satır, ilk boşluk olmayan karakterinki.
      satir: kaynak.slice(0, konum + metin.length - metin.trimStart().length).split("\n").length,
      metin: metin.trim(),
    }));
}

/** `kok` altındaki `dizinler`in `.tsx` dosyaları, alt klasörler dahil (test dosyaları hariç); `kok`'e göre yollar. */
function ekranDosyalari(kok: string = SRC, dizinler: readonly string[] = DIZINLER): string[] {
  return dizinler.flatMap((dizin) => {
    if (!existsSync(join(kok, dizin))) return [];
    return readdirSync(join(kok, dizin), { recursive: true, encoding: "utf8" })
      .map((ad) => ad.split("\\").join("/"))
      .filter((ad) => ad.endsWith(".tsx") && !/\.test\.tsx$/.test(ad))
      .sort()
      .map((ad) => `${dizin}/${ad}`);
  });
}

test("görünür yazı: denetim JSX metnini ve görünür öznitelikleri yakalar, ifadeleri ve başka öznitelikleri saymaz", () => {
  const kaynak = [
    "export const A = ({ m }) => (",
    '  <div className="flex" data-testid="kutu" aria-label="Kapat">',
    "    APA tablosu",
    "    <span title={`Seç ${m.x}`} placeholder={'ad'}>{m.baslik}</span>",
    '    <img alt="logo" aria-hidden="true" />',
    "    <i> · </i>",
    "    <h2>{'Başlık'}</h2>",
    "    {m.acik ? 'Evet' : `Hayır ${m.n}`}",
    "    {m.goster && 'Uyarı'}",
    "    {m.liste.map((x) => <b key={x}>{x}</b>)}",
    "  </div>",
    ");",
  ].join("\n");
  assert.deepEqual(
    gorunurYazilar(kaynak, "ornek.tsx").map((b) => [b.satir, b.metin]),
    [
      [2, "Kapat"],
      [3, "APA tablosu"],
      [4, "Seç"],
      [4, "ad"],
      [5, "logo"],
      [7, "Başlık"],
      [8, "Evet"],
      [8, "Hayır"],
      [9, "Uyarı"],
    ],
  );
});

test("görünür yazı: alt klasörlerdeki ekran dosyaları da taranır", () => {
  const dosyalar = ekranDosyalari(join(tmpdir(), "yok"), ["ekranlar", "ui"]);
  assert.deepEqual(dosyalar, []);
  const kok = mkdtempSync(join(tmpdir(), "gorunur-yazi-"));
  try {
    mkdirSync(join(kok, "ui", "alt", "derin"), { recursive: true });
    mkdirSync(join(kok, "ekranlar"), { recursive: true });
    for (const yol of ["ui/A.tsx", "ui/alt/B.tsx", "ui/alt/derin/C.tsx", "ui/alt/C.test.tsx", "ui/alt/d.ts", "ekranlar/E.tsx"])
      writeFileSync(join(kok, yol), "export {};\n");
    assert.deepEqual(ekranDosyalari(kok, ["ekranlar", "ui"]), [
      "ekranlar/E.tsx",
      "ui/A.tsx",
      "ui/alt/B.tsx",
      "ui/alt/derin/C.tsx",
    ]);
  } finally {
    rmSync(kok, { recursive: true, force: true });
  }
});

test("görünür yazı: ekran dosyalarında metin kümesi dışında yazılmış görünür yazı yok (izin listesi hariç)", () => {
  const dosyalar = ekranDosyalari();
  assert.ok(dosyalar.length > 10, `taranan dosya sayısı: ${dosyalar.length}`);
  const bulgular = dosyalar.flatMap((dosya) => gorunurYazilar(readFileSync(join(SRC, dosya), "utf8"), dosya));
  const izinsiz = bulgular.filter(
    (b) => !IZINLI.some((i) => i.dosya === b.dosya && i.metinler.includes(b.metin)),
  );
  assert.deepEqual(
    izinsiz.map((b) => `${b.dosya}:${b.satir}: ${b.metin}`),
    [],
    "metin kümesine taşıyın ya da (dile bağlı değilse) izin listesine gerekçesiyle ekleyin",
  );
  // İzin listesinde artık bulunmayan metin kalmaz.
  for (const i of IZINLI)
    for (const metin of i.metinler)
      assert.ok(
        bulgular.some((b) => b.dosya === i.dosya && b.metin === metin),
        `izin listesinde eskimiş öğe: ${i.dosya}: ${metin}`,
      );
});
