import type { Adim } from '../model/durum';

export const ADIM_ADLARI = ['Dosya', 'Bilgiler', 'Gruplar', 'Oluşturuluyor', 'Sonuç'] as const;

/** Noktalar + "Adım N / 5" (adım metinle de söylenir; noktalar yalnız görsel). */
export function AdimGostergesi({ adim }: { adim: Adim }) {
  return (
    <div data-testid="adim-gostergesi" className="flex items-center gap-2 text-[13px] text-ink-2">
      <span className="flex items-center gap-2" aria-hidden="true">
        {ADIM_ADLARI.map((ad, i) => {
          const n = i + 1;
          const durum = n === adim ? 'w-[22px] rounded bg-accent' : n < adim ? 'w-2 rounded-full bg-ink-2' : 'w-2 rounded-full bg-line-strong';
          return <span key={ad} title={ad} className={`h-2 ${durum}`} />;
        })}
      </span>
      <span className="ml-1.5">
        Adım {adim} / {ADIM_ADLARI.length}
      </span>
    </div>
  );
}
