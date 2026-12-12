// Bilgiler ekranında sütunun altında gösterilen "sayı olmayan değer" uyarısının kuralı.
import type { ColumnSchema } from '../tipler/cekirdek/ColumnSchema';
import type { Uyari } from '../tipler/cekirdek/Uyari';
import type { Role } from '../tipler/cekirdek/Role';

/**
 * Yalnız sütunun ŞİMDİKİ rolü sayısalsa ve bilgi açıksa; kategorik ya da kapalı sütunda gösterilmez.
 * Uyarı sütunun okuma sırasındaki listesinden kurulur (`sema.warnings`teki kopya ayrıca gösterilmez).
 */
export function sayiOlmayanUyarisi(
  sutun: ColumnSchema | undefined,
  b: { rol: Role; acik: boolean },
): { uyari: Uyari; ornek: string | undefined } | null {
  if (!sutun || !b.acik || b.rol !== 'numeric' || sutun.sayi_olmayan_satirlar.length === 0) return null;
  return {
    uyari: { kod: 'SAYI_OLMAYAN_DEGER', sutun: sutun.header, satirlar: sutun.sayi_olmayan_satirlar },
    ornek: sutun.sayi_olmayan_ornek ?? undefined,
  };
}
