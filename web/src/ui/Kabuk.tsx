import { useLayoutEffect, useRef, useState, type ReactNode } from 'react';
import type { Adim } from '../model/durum';
import { AdimGostergesi } from './AdimGostergesi';
import { DilDugmesi } from './DilDugmesi';
import { Lisanslar } from './Lisanslar';
import { TemaDugmesi } from './TemaDugmesi';

type Gecis = 'ileri' | 'geri' | null;

function hareketAzaltildi(): boolean {
  try {
    return window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  } catch {
    return false;
  }
}

/**
 * Uygulama kabuğu (tasarım §5.0): üst çubuk (sol "Equiset", sağda adım göstergesi, dil ve tema
 * düğmeleri; dar ekranda ikisi birlikte alt satıra iner), en çok 1.120 px içerik, altta
 * "Lisanslar" bağlantısı (§12). Adım değişince yönlü kayma + solma (≈200 ms; hareketi azalt
 * açıksa yok), sayfa başa kayar ve odak ekranın `h1`'ine taşınır. Aynı adımda yeniden
 * çizimde efekt, kaydırma ya da odak değişikliği olmaz.
 */
export function Kabuk({ adim, ust, children }: { adim: Adim; ust?: ReactNode; children: ReactNode }) {
  const ekran = useRef<HTMLDivElement>(null);
  const onceki = useRef(adim);
  const [gecis, setGecis] = useState<Gecis>(null);

  useLayoutEffect(() => {
    if (onceki.current === adim) return;
    const yon: Gecis = adim > onceki.current ? 'ileri' : 'geri';
    onceki.current = adim;
    setGecis(hareketAzaltildi() ? null : yon);
    window.scrollTo(0, 0);
    const h1 = ekran.current?.querySelector('h1');
    if (h1) {
      if (!h1.hasAttribute('tabindex')) h1.setAttribute('tabindex', '-1');
      h1.focus({ preventScroll: true });
    }
  }, [adim]);

  const gecisSinifi = gecis === 'ileri' ? 'ekran-gecis-ileri' : gecis === 'geri' ? 'ekran-gecis-geri' : '';

  return (
    <div className="mx-auto flex min-h-screen max-w-[1120px] flex-col px-[clamp(16px,4vw,48px)] pt-[clamp(20px,4vw,48px)] pb-20">
      <header className="mb-9 flex flex-wrap items-center justify-between gap-3">
        <div className="font-semibold tracking-[-0.01em]">Equiset</div>
        <div className="flex flex-wrap items-center justify-end gap-[18px]">
          <AdimGostergesi adim={adim} />
          <div className="flex items-center gap-2">
            <DilDugmesi />
            <TemaDugmesi />
          </div>
        </div>
      </header>
      {ust}
      <main
        key={adim}
        ref={ekran}
        data-testid="ekran"
        data-adim={adim}
        className={`flex-1 ${gecisSinifi}`}
        onAnimationEnd={(e) => {
          if (e.target === e.currentTarget) setGecis(null);
        }}
      >
        {children}
      </main>
      <footer className="mt-10 flex justify-center">
        <Lisanslar />
      </footer>
    </div>
  );
}
