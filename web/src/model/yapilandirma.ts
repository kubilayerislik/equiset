// Durum → çekirdeğin `AllocationConfig` ve `KalanKisiIstegi` biçimleri; şablon ön değerleri.
import type { AllocationConfig } from "../tipler/cekirdek/AllocationConfig.ts";
import type { ColumnSpec } from "../tipler/cekirdek/ColumnSpec.ts";
import type { KalanKisiIstegi } from "../tipler/cekirdek/KalanKisiIstegi.ts";
import type { LevelMerge } from "../tipler/cekirdek/LevelMerge.ts";
import type { Role } from "../tipler/cekirdek/Role.ts";
import type { SablonEslesmesi } from "../tipler/cekirdek/SablonEslesmesi.ts";
import type { BilgiAyari, Durum } from "./durum.ts";

function rol(d: Durum, b: BilgiAyari): Role {
  if (b.index === d.kimlik) return "id";
  if (!b.acik) return "unused";
  if (b.rol === "categorical" && b.tabaka) return "stratum";
  return b.rol;
}

/**
 * "Diğer" birleştirilince uygulanacak birleştirmeler: şablondakiler, yoksa (kullanıcı "Diğer"i
 * yeniden açtıysa) dosyanın önerisi. Öneri yoksa boş.
 */
export function digerBirlestirmeleri(d: Durum, index: number): LevelMerge[] {
  const sablondaki = d.sablon?.eslesme?.sutunlar.find((s) => s.index === index);
  if (sablondaki && sablondaki.birlestirmeler.length > 0) return sablondaki.birlestirmeler;
  const oneri = d.dosya?.sema.columns.find((c) => c.index === index)?.rare_merge;
  return oneri ? [oneri] : [];
}

function birlestirmeler(d: Durum, b: BilgiAyari, r: Role): LevelMerge[] {
  if (!b.digerBirlestir || (r !== "categorical" && r !== "stratum")) return [];
  return digerBirlestirmeleri(d, b.index);
}

/**
 * Rolün çekirdek alanları: kimlik ve kapalı bilgi kullanılamaz + kapalı; açık bilgi rolünün
 * türüyle dengelenir, tabaka eşit dağıtılır.
 */
function alanlar(r: Role): Pick<ColumnSpec, "tur" | "dengelensin" | "esit_dagit"> {
  switch (r) {
    case "numeric":
      return { tur: "sayi", dengelensin: true, esit_dagit: false };
    case "categorical":
      return { tur: "secenek", dengelensin: true, esit_dagit: false };
    case "stratum":
      return { tur: "secenek", dengelensin: true, esit_dagit: true };
    case "id":
    case "unused":
      return { tur: "kullanilamaz", dengelensin: false, esit_dagit: false };
  }
}

/** Sayfanın bütün sütunları, sayfa sırasıyla. */
function sutunlar(d: Durum): ColumnSpec[] {
  return d.bilgiler.map((b) => {
    const r = rol(d, b);
    return {
      index: b.index,
      header: b.baslik,
      ...alanlar(r),
      merges: birlestirmeler(d, b, r),
      ondalik_ayirici: b.ayirici,
    };
  });
}

/** Atama yapılandırması; dosya okunmuş olmalıdır. */
export function yapilandirmaKur(d: Durum, simdiMs: number): AllocationConfig {
  if (!d.dosya) throw new Error("yapilandirmaKur: dosya okunmadı");
  return {
    input_name: d.dosya.ad,
    sheet: d.dosya.sayfa,
    header_row: d.dosya.baslikSatiri,
    kimlik_sutunu: d.kimlik,
    columns: sutunlar(d),
    n_t: d.gruplar.n_t,
    n_c: d.gruplar.n_c,
    group_labels: [d.gruplar.adlar[0], d.gruplar.adlar[1]],
    p_a: d.gelismis.p_a,
    alfa: "0.05",
    missing: d.gelismis.eksik,
    seed: d.gelismis.tohum,
    created_at_unix_ms: simdiMs,
  };
}

/** Canlı sayım isteği: yapılandırmayla aynı sütunlar ve eksik veri yöntemi. */
export function kalanIstegi(d: Durum): KalanKisiIstegi {
  return { columns: sutunlar(d), missing: d.gelismis.eksik };
}

/** Şablondaki p_a, eksik veri yöntemi ve grup adları Gruplar ekranına ön değer olur. */
export function sablondanUygula(e: SablonEslesmesi, d: Durum): Durum {
  return {
    ...d,
    gruplar: { ...d.gruplar, adlar: [e.grup_etiketleri[0], e.grup_etiketleri[1]] },
    gelismis: { ...d.gelismis, p_a: e.p_a, eksik: e.eksik },
  };
}
