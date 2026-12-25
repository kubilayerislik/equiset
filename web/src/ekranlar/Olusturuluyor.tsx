// Oluşturuluyor ekranı (tasarım §5.4): iki aşama ("Dosya hazırlanıyor…" → "Dengeli gruplar
// oluşturuluyor…"), dönen gösterge (hareketi azalt: durağan), geçen süre, katlı "Ayrıntılar"
// ve İptal. Bitince Sonuç bu ekranın yerini alır; iptal ve hata Gruplar'a döner (App).
import { useEffect, useState } from 'react';
import type { EkranOzellikleri } from '../App';
import { useMetinler } from '../metin/baglam';
import { sayiBicim } from '../model/sonuc';

const sayi = (n: number) => n.toLocaleString('tr-TR');

/** Ekran açıldığından beri geçen tam saniye. */
function useGecenSaniye(): number {
  const [saniye, setSaniye] = useState(0);
  useEffect(() => {
    const baslangic = performance.now();
    const z = setInterval(() => setSaniye(Math.floor((performance.now() - baslangic) / 1000)), 250);
    return () => clearInterval(z);
  }, []);
  return saniye;
}

export function Olusturuluyor({ durum, atamaIptal }: EkranOzellikleri) {
  const m = useMetinler();
  const saniye = useGecenSaniye();
  const c = durum.calisma;
  const cekimde = c.tur === 'cekim';
  const asama = cekimde ? m.olusturuluyor.olusturuluyor : m.olusturuluyor.hazirlaniyor;
  const cekim = cekimde ? c.cekim : 0;
  const enIyi = cekimde ? c.enIyiM : null;

  return (
    <div className="flex flex-col items-center py-[clamp(24px,6vw,60px)] text-center">
      <div
        aria-hidden="true"
        data-testid="donen-gosterge"
        className="mb-6 h-11 w-11 animate-spin rounded-full border-4 border-line-strong border-t-accent motion-reduce:animate-none motion-reduce:border-t-line-strong motion-reduce:border-r-accent"
      />
      <h1
        data-testid="asama"
        aria-live="polite"
        className="m-0 mb-2 text-[clamp(22px,2.6vw,28px)] leading-[1.2] font-bold tracking-[-0.02em]"
      >
        {asama}
      </h1>
      <p data-testid="gecen-sure" className="m-0 mb-6 text-[17px] text-ink-2 tabular-nums">
        {m.ortak.saniye(sayi(saniye))}
      </p>
      <button
        type="button"
        onClick={atamaIptal}
        className="rounded-full bg-surface-2 px-[22px] py-[11px] font-medium text-ink"
      >
        {m.ortak.iptal}
      </button>
      <details className="group mt-8 text-sm text-ink-2">
        <summary className="cursor-pointer list-none text-link [&::-webkit-details-marker]:hidden">
          <span
            aria-hidden="true"
            className="mr-1.5 inline-block transition-transform duration-150 group-open:rotate-90 motion-reduce:transition-none"
          >
            ›
          </span>
          {m.olusturuluyor.ayrintilar}
        </summary>
        <p data-testid="ayrintilar" className="m-0 mt-2 tabular-nums">
          {m.olusturuluyor.denemeler(cekim, sayiBicim(enIyi, 2))}
        </p>
      </details>
    </div>
  );
}
