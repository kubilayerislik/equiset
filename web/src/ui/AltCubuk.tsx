import { useId } from 'react';
import { useMetinler } from '../metin/baglam';

type Ozellikler = {
  /** Verilirse "Geri" düğmesi gösterilir. */
  geri?: () => void;
  devamMetni: string;
  /** Devam'ı engelleyen neden; `null` ise Devam etkin. */
  devamNedeni: string | null;
  onDevam: () => void;
};

/**
 * Ekranın alt çubuğu: "Geri" ve tek belirgin Devam. Devam pasifken nedeni yanında kısa bir
 * cümleyle yazar; dar ekranda neden alt satıra iner.
 */
export function AltCubuk({ geri, devamMetni, devamNedeni, onDevam }: Ozellikler) {
  const m = useMetinler().ortak;
  const nedenKimligi = useId();
  const pasif = devamNedeni !== null;
  return (
    <div className="mt-7 flex flex-wrap items-center gap-3.5 border-t border-line-strong pt-5">
      {geri && (
        <button
          type="button"
          onClick={geri}
          className="rounded-full bg-surface-2 px-[22px] py-[11px] font-medium text-ink"
        >
          {m.geri}
        </button>
      )}
      <span className="flex-1" />
      {pasif && (
        <span
          id={nedenKimligi}
          data-testid="devam-nedeni"
          className="order-3 basis-full text-sm text-ink-2 sm:order-none sm:basis-auto sm:text-right"
        >
          {devamNedeni}
        </span>
      )}
      <button
        type="button"
        data-testid="devam"
        disabled={pasif}
        aria-describedby={pasif ? nedenKimligi : undefined}
        onClick={onDevam}
        className="rounded-full bg-accent px-[22px] py-[11px] font-medium text-on-accent disabled:cursor-not-allowed disabled:opacity-35"
      >
        {devamMetni}
      </button>
    </div>
  );
}
