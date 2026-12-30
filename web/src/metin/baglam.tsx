// Etkin dilin React bağlamı (spec §2.2). Başlangıç dili `dilOku` ile (kayıtlı seçim, yoksa tarayıcı
// dili); seçim değişince kaydedilir ve `<html lang>` güncellenir. Dil değişmesi ekranı yeniden
// kurmaz: durum, adım ve seçimler olduğu gibi kalır, yalnızca metinler değişir.
import { createContext, useCallback, useContext, useLayoutEffect, useMemo, useState, type ReactNode } from 'react';
import { tarayiciDeposu } from '../tema';
import { dilOku, dilYaz, tarayiciDilleri } from './dil';
import { en } from './en';
import type { Dil, Metinler } from './tipler';
import { tr } from './tr';

export type { Dil, Metinler } from './tipler';

const METINLER: Record<Dil, Metinler> = { tr, en };

type DilDurumu = [Dil, (d: Dil) => void];

const DilBaglami = createContext<DilDurumu | null>(null);

export function DilSaglayici({ children }: { children: ReactNode }) {
  const [dil, setDilDurumu] = useState<Dil>(() => dilOku(tarayiciDeposu(), tarayiciDilleri()));
  useLayoutEffect(() => {
    document.documentElement.lang = dil;
  }, [dil]);
  const sec = useCallback((d: Dil) => {
    dilYaz(tarayiciDeposu(), d);
    setDilDurumu(d);
  }, []);
  const deger = useMemo<DilDurumu>(() => [dil, sec], [dil, sec]);
  return <DilBaglami.Provider value={deger}>{children}</DilBaglami.Provider>;
}

/** Etkin dil ve onu değiştiren işlev (seçim kaydedilir). */
export function useDil(): DilDurumu {
  const d = useContext(DilBaglami);
  if (!d) throw new Error('useDil: DilSaglayici yok');
  return d;
}

/** Etkin dilin metinleri. */
export function useMetinler(): Metinler {
  return METINLER[useDil()[0]];
}
