// Kalıntı testi (spec §2.3): `web/src` ve `web/lisanslar` (Lisanslar penceresinin metnini üreten
// derleme kodu; yolu `../lisanslar/…`) altında metin modüllerinin (`web/src/metin/`) dışında Türkçe
// harf içeren dize sabiti kalmaz. Dize sabiti: tırnaklı dize, şablon dizesinin sabit parçaları,
// JSX metni ve düzenli ifade kalıbı. Yorumlar ve test dosyaları sayılmaz; üretilen dosyalar
// (`generated/`) taranmaz. Kaynak, Vite'ın çözümleyicisiyle (oxc) okunur.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join, relative } from "node:path";
import { fileURLToPath } from "node:url";
import { parseSync } from "vite";

/**
 * İzin listesi: kullanıcıya gösterilmeyen ya da dile bağlanamayan sabitler. `dosya` `web/src`'ye
 * göre, `metinler` sabitlerin tam metinleri (kırpılmış). Liste kısa kalır: uzun bir liste
 * metinlerin taşınmadığını gösterir.
 */
const IZINLI: readonly { dosya: string; metinler: readonly string[]; neden: string }[] = [
  {
    dosya: "model/sayi-okunusu.ts",
    metinler: [
      "üç", "dört", "beş", "altı", "kırk", "altmış", "yetmiş", "[aıoueiöü]",
      "ı", "mı", "ö", "ü", "mü", "yüz", "sıfır", "belirsiz sayı değil:",
    ],
    neden: "Türkçe dilbilgisi verisi (sayı sözcükleri, ünlü uyumu) ve programcı hatası; yalnız Türkçe kalıplara ek üretir",
  },
  {
    dosya: "wasm-istemci-cekirdek.ts",
    metinler: ["Worker açıcısı kayıtlı değil"],
    neden: "programcı hatası: açıcı yalnız testte eksik olabilir (wasm-client.ts her zaman kaydeder)",
  },
  {
    dosya: "model/yapilandirma.ts",
    metinler: ["yapilandirmaKur: dosya okunmadı"],
    neden: "programcı hatası (ön koşul); arayüz bu çağrıyı dosya okunmadan yapmaz",
  },
  {
    dosya: "../lisanslar/bilesenler.ts",
    metinler: ["sınıflandırılmamış makro bağımlılığı:", "sınıflandırılmamış derleme bağımlılığı:"],
    neden: "derleme hatasının parçaları (sorunlar listesi atılan hataya yazılır); derleme durur, pencereye girmez",
  },
  {
    dosya: "../lisanslar/bildirim.ts",
    metinler: [": kullanılmayan elle kayıt"],
    neden: "derleme hatasının parçası (sorunlar listesi atılan hataya yazılır); derleme durur, pencereye girmez",
  },
  {
    dosya: "main.tsx",
    metinler: ["#kok bulunamadı"],
    neden: "programcı hatası: kök öğe yoksa arayüz hiç kurulamaz",
  },
];

const TURKCE_HARF = /[çğıöşüÇĞİÖŞÜ]/u;
const SRC = fileURLToPath(new URL("..", import.meta.url));

type Bulgu = { dosya: string; satir: number; metin: string };

function dosyalar(dizin: string): string[] {
  return readdirSync(dizin)
    .sort()
    .flatMap((ad) => {
      const yol = join(dizin, ad);
      if (statSync(yol).isDirectory()) return dosyalar(yol);
      return /\.tsx?$/.test(ad) ? [yol] : [];
    });
}

function taranir(goreli: string): boolean {
  if (goreli.startsWith("metin/") || goreli.startsWith("generated/")) return false;
  if (/\.test\.tsx?$/.test(goreli) || goreli.endsWith(".d.ts")) return false;
  return true;
}

/**
 * Derleme kodunda (`web/lisanslar/`, Lisanslar penceresinin metnini üretir) taranmayan alt ağaçlar:
 * atılan hatalar (`throw`, `new …Error(…)`; derleme durur, ileti yalnız geliştiricinin terminalinde
 * görünür) ve elle kayıtların `gerekce` alanı (kod içi gerekçe; metne yazılmaz). Yalnız bu klasöre
 * uygulanır: `web/src`'de hata iletisi arayüzün "Ayrıntı" bölmesine çıkabilir.
 */
function derlemeKoduAtlar(d: Record<string, unknown> & { type?: string }): boolean {
  if (d.type === "ThrowStatement") return true;
  if (d.type === "NewExpression") {
    const c = d.callee as { type?: string; name?: string } | undefined;
    return c?.type === "Identifier" && /Error$/.test(c.name ?? "");
  }
  if (d.type === "Property") {
    const k = d.key as { type?: string; name?: string } | undefined;
    return k?.type === "Identifier" && k.name === "gerekce";
  }
  return false;
}

/** AST düğümündeki dize sabitleri (metin, başlangıç konumu); `atla` düğümün alt ağacını dışarıda bırakır. */
function sabitler(
  dugum: unknown,
  v: { metin: string; konum: number }[],
  atla: (d: Record<string, unknown> & { type?: string }) => boolean = () => false,
): void {
  if (Array.isArray(dugum)) {
    for (const d of dugum) sabitler(d, v, atla);
    return;
  }
  if (dugum === null || typeof dugum !== "object") return;
  const d = dugum as Record<string, unknown> & { type?: string; start?: number };
  if (atla(d)) return;
  const konum = d.start ?? 0;
  if (d.type === "Literal") {
    if (typeof d.value === "string") v.push({ metin: d.value, konum });
    const regex = d.regex as { pattern?: string } | undefined;
    if (regex?.pattern) v.push({ metin: regex.pattern, konum });
  } else if (d.type === "TemplateElement") {
    const deger = d.value as { raw: string; cooked?: string | null };
    v.push({ metin: deger.cooked ?? deger.raw, konum });
  } else if (d.type === "JSXText") {
    v.push({ metin: String(d.value), konum });
  }
  for (const o of Object.values(d)) sabitler(o, v, atla);
}

/** Kaynaktaki Türkçe dize sabitleri; `derlemeKodu` ise `derlemeKoduAtlar` uygulanır. */
export function kalintilar(kaynak: string, dosya: string, derlemeKodu = false): Bulgu[] {
  const sonuc = parseSync(dosya, kaynak);
  assert.equal(sonuc.errors.length, 0, `${dosya}: çözümlenemedi`);
  const v: { metin: string; konum: number }[] = [];
  sabitler(sonuc.program, v, derlemeKodu ? derlemeKoduAtlar : undefined);
  return v
    .filter(({ metin }) => TURKCE_HARF.test(metin))
    .map(({ metin, konum }) => ({
      dosya,
      satir: kaynak.slice(0, konum).split("\n").length,
      metin: metin.trim(),
    }));
}

/** Lisanslar penceresinin metnini üreten derleme kodu (Görev 7b düzeltme 1); yolu `../lisanslar/…`. */
const LISANSLAR = fileURLToPath(new URL("../../lisanslar", import.meta.url));

function butunKalintilar(): Bulgu[] {
  return [...dosyalar(SRC), ...dosyalar(LISANSLAR)]
    .map((yol) => relative(SRC, yol).replaceAll("\\", "/"))
    .filter(taranir)
    .flatMap((goreli) =>
      kalintilar(readFileSync(join(SRC, goreli), "utf8"), goreli, goreli.startsWith("../lisanslar/")),
    );
}

const izinli = (b: Bulgu) => IZINLI.some((i) => i.dosya === b.dosya && i.metinler.includes(b.metin));

test("metin modülleri dışında Türkçe dize sabiti yok", () => {
  const kalan = butunKalintilar().filter((b) => !izinli(b));
  assert.equal(
    kalan.length,
    0,
    `metin modülleri dışında ${kalan.length} Türkçe dize sabiti var (web/src/metin/'e taşıyın ya da ` +
      `nedeniyle IZINLI'ye yazın):\n${kalan.map((b) => `src/${b.dosya}:${b.satir}: ${b.metin}`).join("\n")}`,
  );
});

test("izin listesinde ölü girdi yok, her girdinin nedeni var", () => {
  const bulunan = butunKalintilar();
  for (const i of IZINLI) {
    assert.ok(i.neden.trim().length > 0, `${i.dosya}: neden yazılmamış`);
    for (const metin of i.metinler)
      assert.ok(
        bulunan.some((b) => b.dosya === i.dosya && b.metin === metin),
        `IZINLI'deki girdi artık kaynakta yok: src/${i.dosya}: ${metin}`,
      );
  }
});

test("çözümleyici yorumları atlar; dize, şablon, JSX metni ve düzenli ifadeyi bulur", () => {
  const kaynak = [
    "// 'yorumdaki ç'",
    "/* `blok ş` */",
    "const a = 'tırnak';",
    "const b = `şablon ${a} ğ`;",
    "const c = <p title=\"öznitelik\">JSX ü</p>;",
    "const d = /^sütun/;",
    "const e = { anahtar: 'değer' };",
    "const f = 'ascii';",
  ].join("\n");
  assert.deepEqual(
    kalintilar(kaynak, "ornek.tsx").map((b) => `${b.satir}:${b.metin}`),
    ["3:tırnak", "4:şablon", "4:ğ", "5:öznitelik", "5:JSX ü", "6:^sütun", "7:değer"],
  );
});

test("derleme kodunda atılan hata ve gerekçe atlanır, ad atlanmaz; web/src'de atlanmaz", () => {
  const kaynak = [
    "if (x) throw new Error(`hata ç ${x}`);",
    "const e = new RangeError('aralık ş');",
    "const k = { ad: 'görünen ad', gerekce: 'gerekçe ü' };",
  ].join("\n");
  assert.deepEqual(
    kalintilar(kaynak, "ornek.ts", true).map((b) => `${b.satir}:${b.metin}`),
    ["3:görünen ad"],
  );
  assert.equal(kalintilar(kaynak, "ornek.ts").length, 4);
});
