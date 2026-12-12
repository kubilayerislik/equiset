// Bilgiler ekranında sütunun altında gösterilen "sayı olmayan değer" uyarısının kuralı.
import type { SayiOlmayanAyrinti } from '../hatalar';
import type { ColumnSchema } from '../tipler/cekirdek/ColumnSchema';
import type { Role } from '../tipler/cekirdek/Role';
import type { Uyari } from '../tipler/cekirdek/Uyari';

/**
 * Yalnız sütunun ŞİMDİKİ rolü sayısalsa ve bilgi açıksa; kategorik ya da kapalı sütunda gösterilmez.
 * Uyarı sütunun okuma sırasındaki özetinden kurulur (satırlar yalnız ilk 10'dur; sayı ayrıdır).
 */
export function sayiOlmayanUyarisi(
  sutun: ColumnSchema | undefined,
  b: { rol: Role; acik: boolean },
): { uyari: Uyari; ayrinti: SayiOlmayanAyrinti } | null {
  if (!sutun || !b.acik || b.rol !== 'numeric' || sutun.sayi_olmayan_sayisi === 0) return null;
  return {
    uyari: { kod: 'SAYI_OLMAYAN_DEGER', sutun: sutun.header, satirlar: sutun.sayi_olmayan_satirlar },
    ayrinti: {
      sayi: sutun.sayi_olmayan_sayisi,
      ornek: sutun.sayi_olmayan_ornek ?? '',
      tekDeger: sutun.sayi_olmayan_tek_deger,
    },
  };
}
