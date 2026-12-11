// Worker'dan bağımsız, sınanabilir dilimli atama döngüsü.
// Vite'a özgü içe aktarma ve wasm-pkg çalışma zamanı yoktur (yalnız tip içe aktarımı).
import type { IlerlemeView, SonucView } from './generated/wasm-pkg/equiset_wasm';

/** Dilim başına hedef süre (ms); dilimler 50–100 ms bandına oturur. */
export const HEDEF_MS = 75;
const MUTLAK_UST = 1_000_000;

export type AtayiciBenzeri = {
  step(n: number): IlerlemeView;
  finish(): SonucView;
  free(): void;
};

/** Ölçülen süreden sonraki dilim boyu (çekim sayısı). */
export function sonrakiDilim(n: number, gecenMs: number): number {
  if (!(gecenMs > 0)) return Math.min(4 * n, MUTLAK_UST);
  const ham = Math.round((n * HEDEF_MS) / gecenMs);
  const alt = Math.max(1, Math.floor(n / 4));
  return Math.min(Math.max(alt, Math.min(ham, 4 * n)), MUTLAK_UST);
}

/**
 * Atamayı dilim dilim yürütür. Her dilimden önce `iptalMi` bakılır; her dilimden sonra
 * `ilerle` çağrılır (kabul eden dilim dahil), sonra kabulse `finish`, değilse `ertele` ile
 * olay döngüsüne dönülür. `free()` her çıkışta bir kez çağrılır.
 */
export async function atamaDongusu(
  a: AtayiciBenzeri,
  ilerle: (p: IlerlemeView) => void,
  iptalMi: () => boolean,
  ertele: (f: () => void) => void,
  saat: () => number,
): Promise<SonucView | 'iptal'> {
  try {
    let n = 1;
    for (;;) {
      if (iptalMi()) return 'iptal';
      const t0 = saat();
      const p = a.step(n);
      const gecen = saat() - t0;
      ilerle(p);
      if (p.kabul) return a.finish();
      n = sonrakiDilim(n, gecen);
      await new Promise<void>((coz) => ertele(coz));
    }
  } finally {
    a.free();
  }
}

/** `ertele` ile `kapat`; `kapat` kanalın iki ucunu kapatır (her atama döngüsünden sonra). */
export type Erteleyici = { ertele: (f: () => void) => void; kapat: () => void };

/** Tek bir MessageChannel'ı yeniden kullanan erteleyici (setTimeout'un 4 ms kıstırması yok). */
export function mesajKanaliErtele(): Erteleyici {
  const kanal = new MessageChannel();
  let bekleyen: (() => void) | null = null;
  kanal.port1.onmessage = () => {
    const f = bekleyen;
    bekleyen = null;
    f?.();
  };
  return {
    ertele: (f) => {
      bekleyen = f;
      kanal.port2.postMessage(0);
    },
    kapat: () => {
      bekleyen = null;
      kanal.port1.onmessage = null;
      kanal.port1.close();
      kanal.port2.close();
    },
  };
}
