// Durum → çekirdeğin `AllocationConfig` ve `KalanKisiIstegi` biçimleri; şablon ön değerleri.
import type { AllocationConfig } from "../tipler/cekirdek/AllocationConfig.ts";
import type { ColumnSpec } from "../tipler/cekirdek/ColumnSpec.ts";
import type { KalanKisiIstegi } from "../tipler/cekirdek/KalanKisiIstegi.ts";
import type { LevelMerge } from "../tipler/cekirdek/LevelMerge.ts";
import type { SablonEslesmesi } from "../tipler/cekirdek/SablonEslesmesi.ts";
import type { Tur } from "../tipler/cekirdek/Tur.ts";
import { dileUyar, type BilgiAyari, type Durum } from "./durum.ts";

/**
 * Sütunun yapılandırmadaki türü: açıksa bilginin türü; kapalıysa önerisi "kullanılamaz" olan
 * sütun (boş, herkeste aynı, tarih, 20'den fazla farklı değer) kullanılamaz, öteki sütunlar
 * türünü korur (kapalı bilgi APA tablosuna girer).
 */
export function sutunTuru(b: BilgiAyari): Tur {
  if (!b.acik && b.onerilenTur === "kullanilamaz") return "kullanilamaz";
  return b.tur;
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

/**
 * Seçenek sütununun birleştirmeleri. Dengelenen sütunda "Diğer" seçiliyse uygulanır. Kapalı
 * sütunda varsayılan birleştirme yoktur (APA tablosu bütün seçenekleri gösterir); yalnızca
 * kullanıcının açıkken kendi seçtiği ya da şablondan gelen birleştirme korunur (tasarım §7.2).
 */
export function birlestirmeler(d: Durum, b: BilgiAyari): LevelMerge[] {
  if (sutunTuru(b) !== "secenek" || !b.digerBirlestir) return [];
  if (!dengelenir(d, b) && !b.digerKullanici) return [];
  return digerBirlestirmeleri(d, b.index);
}

/** Kimlik sütunu dengelenmez (yapı gereği tek kimlik; doğrulama kuralı). */
function dengelenir(d: Durum, b: BilgiAyari): boolean {
  return b.acik && b.index !== d.kimlik;
}

/** Sayfanın bütün sütunları, sayfa sırasıyla. */
function sutunlar(d: Durum): ColumnSpec[] {
  return d.bilgiler.map((b) => {
    const tur = sutunTuru(b);
    const dengelensin = dengelenir(d, b);
    return {
      index: b.index,
      header: b.baslik,
      tur,
      dengelensin,
      esit_dagit: dengelensin && b.tabaka && tur === "secenek",
      merges: birlestirmeler(d, b),
      ondalik_ayirici: b.ayirici,
      // "APA tablosunda göster" yalnızca kapalı, kimlik olmayan sütunda etkilidir; açık
      // sütunda ve kimlikte true yazılır (§13).
      apa_goster: dengelensin || b.index === d.kimlik ? true : b.apaGoster,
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
    // α atamayı etkilemez; sonuç dosyaları α başına üretilir, Sonuç ekranındaki seçim dosyayı seçer.
    alfa: "0.05",
    missing: d.gelismis.eksik,
    seed: d.gelismis.tohum,
    created_at_unix_ms: simdiMs,
    // Sonuç dosyasının dili (spec §4.1): arayüzün o anki dili. İndirmede ise indirme anındaki
    // dilin dosyası seçilir (iki dilin dosyası atamayla birlikte üretilir; Sonuç ekranı).
    dil: d.dil,
  };
}

/** Canlı sayım isteği: yapılandırmayla aynı sütunlar ve eksik veri yöntemi. */
export function kalanIstegi(d: Durum): KalanKisiIstegi {
  return { columns: sutunlar(d), missing: d.gelismis.eksik };
}

/**
 * Şablondaki p_a, eksik veri yöntemi ve grup adları Gruplar ekranına ön değer olur. Bir dilin
 * varsayılan çiftine eşit adlar arayüzün diline uyar; öteki adlar olduğu gibi kalır (spec §12/4).
 */
export function sablondanUygula(e: SablonEslesmesi, d: Durum): Durum {
  return {
    ...d,
    gruplar: { ...d.gruplar, adlar: dileUyar([e.grup_etiketleri[0], e.grup_etiketleri[1]], d.dil) },
    gelismis: { ...d.gelismis, p_a: e.p_a, eksik: e.eksik },
  };
}
