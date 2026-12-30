import { useMetinler } from '../metin/baglam';
import type { Adim } from '../model/durum';

/** Noktalar + "Adım N / 5" (adım metinle de söylenir; noktalar yalnız görsel). */
export function AdimGostergesi({ adim }: { adim: Adim }) {
  const m = useMetinler().kabuk;
  const adlar = m.adimAdlari;
  return (
    <div data-testid="adim-gostergesi" className="flex items-center gap-2 text-[13px] text-ink-2">
      <span className="flex items-center gap-2" aria-hidden="true">
        {adlar.map((ad, i) => {
          const n = i + 1;
          const durum = n === adim ? 'w-[22px] rounded bg-accent' : n < adim ? 'w-2 rounded-full bg-ink-2' : 'w-2 rounded-full bg-line-strong';
          return <span key={n} title={ad} className={`h-2 ${durum}`} />;
        })}
      </span>
      <span className="ml-1.5">{m.adim(adim, adlar.length)}</span>
    </div>
  );
}
