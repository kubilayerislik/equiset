import { useState } from 'react';
import { useMetinler } from '../metin/baglam';
import { sistemKoyuMu, tarayiciDeposu, temaOku, temaUygula, temaYaz, type Tema } from '../tema';
import { Bolumlu } from './Bolumlu';

function GunesSimgesi() {
  return (
    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" aria-hidden="true">
      <circle cx="12" cy="12" r="4.5" />
      <path d="M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4" />
    </svg>
  );
}

function AySimgesi() {
  return (
    <svg width="16" height="16" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
      <path d="M20.5 14.6A8.5 8.5 0 0 1 9.4 3.5a.6.6 0 0 0-.8-.7A9.5 9.5 0 1 0 21.2 15.4a.6.6 0 0 0-.7-.8Z" />
    </svg>
  );
}

/** Başlangıç: `index.html`'deki betiğin uyguladığı tema; öznitelik yoksa aynı kural. */
function ilkTema(): Tema {
  const t = document.documentElement.getAttribute('data-tema');
  if (t === 'acik' || t === 'koyu') return t;
  return temaOku(tarayiciDeposu(), sistemKoyuMu());
}

/** Güneş/ay simgeli iki parçalı tema düğmesi ("Otomatik" yok). */
export function TemaDugmesi() {
  const m = useMetinler().kabuk;
  const [tema, setTema] = useState<Tema>(ilkTema);
  function sec(t: Tema) {
    temaUygula(t);
    temaYaz(tarayiciDeposu(), t);
    setTema(t);
  }
  return (
    <Bolumlu
      etiket={m.gorunum}
      kucuk
      deger={tema}
      onSec={sec}
      secenekler={[
        { deger: 'acik', icerik: <GunesSimgesi />, ad: m.acikTema },
        { deger: 'koyu', icerik: <AySimgesi />, ad: m.koyuTema },
      ]}
    />
  );
}
