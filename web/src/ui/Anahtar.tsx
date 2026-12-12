/** Erişilebilir ad zorunludur: ya ad metni (`etiket`) ya da görünür bir etiketin kimliği. */
type Ad =
  | {
      /** Erişilebilir ad (görünür etiket yoksa). */
      etiket: string;
      etiketKimligi?: undefined;
    }
  | {
      etiket?: undefined;
      /** Görünür bir etiketin kimliği. */
      etiketKimligi: string;
    };

type Ozellikler = Ad & {
  acik: boolean;
  onDegis: (acik: boolean) => void;
  disabled?: boolean;
  /** Açıklama metninin kimliği (`aria-describedby`). */
  aciklamaKimligi?: string;
};

/**
 * Açma/kapama anahtarı (`role="switch"`, `aria-checked`). Açık: `accent`; kapalı: `line-strong`
 * zemin + 1 px `ink-2` kenar (tasarım §7.2; WCAG 1.4.11).
 */
export function Anahtar({ acik, onDegis, etiket, etiketKimligi, disabled, aciklamaKimligi }: Ozellikler) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={acik}
      aria-label={etiketKimligi ? undefined : etiket}
      aria-labelledby={etiketKimligi}
      aria-describedby={aciklamaKimligi}
      disabled={disabled}
      onClick={() => onDegis(!acik)}
      className={[
        'relative h-7 w-[46px] flex-none rounded-full border transition-colors duration-150 motion-reduce:transition-none',
        'disabled:cursor-not-allowed disabled:opacity-50',
        acik ? 'border-accent bg-accent' : 'border-ink-2 bg-line-strong',
      ].join(' ')}
    >
      <span
        aria-hidden="true"
        className={[
          'absolute top-[2px] h-[22px] w-[22px] rounded-full bg-white shadow-[0_1px_3px_rgba(0,0,0,0.3)]',
          'transition-[left] duration-150 motion-reduce:transition-none',
          acik ? 'left-[20px]' : 'left-[2px]',
        ].join(' ')}
      />
    </button>
  );
}
