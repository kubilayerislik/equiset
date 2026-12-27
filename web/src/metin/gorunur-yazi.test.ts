// Görünür yazı denetimi (Görev 15; proje sahibi, 27 Aralık 2026): ekran dosyalarında
// (`web/src/ekranlar`, `web/src/ui`) metin kümesinin dışında yazılmış görünür yazı kalmaz. Kalıntı
// testi (`kalinti.test.ts`) yalnız Türkçe harflere bakar; "APA tablosu" gibi Türkçe harfsiz bir metni
// yakalayamadı. Burada harf içeren her JSX metni ve kullanıcıya görünen özniteliklerin (`aria-label`,
// `title`, `placeholder`, `alt`) dize sabitleri sayılır; dile bağlı olmayanlar izin listesindedir.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { parseSync } from "vite";

/**
 * İzin listesi: dile bağlı olmayan görünür yazılar. `dosya` `web/src`'ye göre; `metinler` tam
 * metinler (kırpılmış). Liste kısa kalır.
 */
const IZINLI: readonly { dosya: string; metinler: readonly string[]; neden: string }[] = [
  {
    dosya: "ekranlar/Sonuc.tsx",
    metinler: ["SMD", "p", "Test", "a"],
    neden: "istatistik simgeleri, iki dilde aynı: ayrıntılı tablonun SMD / p / Test sütun başlıkları ve teknik özetteki pₐ'nın alt simgesi",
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
  }
}

function gez(dugum: unknown, v: { metin: string; konum: number }[]): void {
  if (Array.isArray(dugum)) {
    for (const d of dugum) gez(d, v);
    return;
  }
  if (dugum === null || typeof dugum !== "object") return;
  const d = dugum as Dugum;
  if (d.type === "JSXText") v.push({ metin: String(d.value), konum: d.start ?? 0 });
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
    .map(({ metin, konum }) => ({
      dosya,
      // JSX metni önceki satırın sonundan başlayabilir: satır, ilk boşluk olmayan karakterinki.
      satir: kaynak.slice(0, konum + metin.length - metin.trimStart().length).split("\n").length,
      metin: metin.trim(),
    }));
}

function ekranDosyalari(): string[] {
  return DIZINLER.flatMap((dizin) =>
    readdirSync(join(SRC, dizin))
      .filter((ad) => ad.endsWith(".tsx") && !/\.test\.tsx$/.test(ad))
      .sort()
      .map((ad) => `${dizin}/${ad}`),
  );
}

test("görünür yazı: denetim JSX metnini ve görünür öznitelikleri yakalar, ifadeleri ve başka öznitelikleri saymaz", () => {
  const kaynak = [
    "export const A = ({ m }) => (",
    '  <div className="flex" data-testid="kutu" aria-label="Kapat">',
    "    APA tablosu",
    "    <span title={`Seç ${m.x}`} placeholder={'ad'}>{m.baslik}</span>",
    '    <img alt="logo" aria-hidden="true" />',
    "    <i> · </i>",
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
    ],
  );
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
