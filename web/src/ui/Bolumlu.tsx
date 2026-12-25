import type { ReactNode } from 'react';

export type BolumluSecenek<T extends string> = {
  deger: T;
  /** Görünen içerik (metin ya da simge). */
  icerik: ReactNode;
  /** İçerik yalnız simgeyse erişilebilir ad. */
  ad?: string;
  /** İçerik sayfanın dilinden başka bir dildeyse (ör. dil düğmesindeki "English") `lang`. */
  dil?: string;
};

type Ozellikler<T extends string> = {
  /** Grubun erişilebilir adı. */
  etiket: string;
  secenekler: BolumluSecenek<T>[];
  deger: T;
  onSec: (deger: T) => void;
  kucuk?: boolean;
  disabled?: boolean;
};

/** Bölümlü düğme: her parça `aria-pressed`; seçili parça `--segment-selected` zeminli. */
export function Bolumlu<T extends string>({ etiket, secenekler, deger, onSec, kucuk, disabled }: Ozellikler<T>) {
  return (
    <div role="group" aria-label={etiket} className="inline-flex max-w-full flex-wrap rounded-[10px] bg-surface-2 p-[3px]">
      {secenekler.map((s) => {
        const secili = s.deger === deger;
        return (
          <button
            key={s.deger}
            type="button"
            aria-pressed={secili}
            aria-label={s.ad}
            title={s.ad}
            lang={s.dil}
            disabled={disabled}
            onClick={() => onSec(s.deger)}
            className={[
              'whitespace-nowrap rounded-lg border-0 disabled:cursor-not-allowed disabled:opacity-50',
              kucuk ? 'px-2.5 py-[5px] leading-none' : 'px-4 py-[7px] text-[15px]',
              secili
                ? 'bg-segment-selected font-semibold text-ink shadow-[0_1px_3px_rgba(0,0,0,0.15)]'
                : 'bg-transparent ' + (kucuk ? 'text-ink-2' : 'text-ink'),
            ].join(' ')}
          >
            {s.icerik}
          </button>
        );
      })}
    </div>
  );
}
