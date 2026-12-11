// Geçici "Örnek atama" ekranının yapılandırması (2b'de tam arayüzle değiştirilecek).
// Çıktı, çekirdeğin `AllocationConfig` serde biçimindedir; tipler Rust'tan üretilir.
import type { AcceptanceProb } from './tipler/cekirdek/AcceptanceProb';
import type { AllocationConfig } from './tipler/cekirdek/AllocationConfig';
import type { ColumnSpec } from './tipler/cekirdek/ColumnSpec';
import type { OndalikAyirici } from './tipler/cekirdek/OndalikAyirici';
import type { SheetSchema } from './tipler/cekirdek/SheetSchema';

export type OrnekGirdi = { ad: string; sayfa: string; baslikSatiri: number };
export type OrnekSecenek = { p_a?: AcceptanceProb; seed?: string };

/**
 * `analizJson`: `analiz` çağrısının döndürdüğü `SheetSchema` metni.
 * Önerilen roller aynen kullanılır; `n_t = n_c = ⌊N/2⌋`; eksik veri yöntemi varsayılan.
 */
export function ornekYapilandirma(
  analizJson: string,
  girdi: OrnekGirdi,
  simdiMs: number,
  secenek: OrnekSecenek = {},
): string {
  const sema = JSON.parse(analizJson) as SheetSchema;
  const sutunlar: ColumnSpec[] = sema.columns.map((c) => {
    // Çıkarım belirsizse (yalnız tamsayı benzeri metinler) nokta; diğer durumlarda çekirdek çözer.
    const ayirici: OndalikAyirici =
      typeof c.ondalik === 'object' && 'Belirsiz' in c.ondalik ? 'nokta' : 'otomatik';
    return {
      index: c.index,
      header: c.header,
      role: c.suggested,
      merges: [],
      ondalik_ayirici: ayirici,
    };
  });
  const yarim = Math.floor(sema.n_rows / 2);
  const yapilandirma: AllocationConfig = {
    input_name: girdi.ad,
    sheet: girdi.sayfa,
    header_row: girdi.baslikSatiri,
    columns: sutunlar,
    n_t: yarim,
    n_c: yarim,
    group_labels: ['Deney', 'Kontrol'],
    p_a: secenek.p_a ?? '0.01',
    missing: 'mean_indicator',
    seed: secenek.seed ?? '1',
    created_at_unix_ms: simdiMs,
  };
  return JSON.stringify(yapilandirma);
}
