import { useEffect, useId, useRef, useState } from 'react';
import { useDil, useMetinler } from '../metin/baglam';
import { DILLER } from '../metin/dil';
import type { Dil } from '../metin/tipler';
import { sistemKoyuMu, tarayiciDeposu, temaOku, temaUygula, temaYaz, type Tema } from '../tema';
import { Bolumlu } from './Bolumlu';

function CarkSimgesi() {
  return (
    <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
      <circle cx="12" cy="12" r="3" />
      <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06A1.65 1.65 0 0 0 4.68 15a1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06A1.65 1.65 0 0 0 9 4.68a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06A1.65 1.65 0 0 0 19.4 9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1Z" />
    </svg>
  );
}

function DunyaSimgesi() {
  return (
    <svg data-testid="dunya-simgesi" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" aria-hidden="true">
      <circle cx="12" cy="12" r="9.5" />
      <path d="M2.5 12h19M12 2.5c2.6 2.6 3.9 5.8 3.9 9.5s-1.3 6.9-3.9 9.5c-2.6-2.6-3.9-5.8-3.9-9.5S9.4 5.1 12 2.5Z" />
    </svg>
  );
}

function GunesSimgesi() {
  return (
    <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" aria-hidden="true">
      <circle cx="12" cy="12" r="4.5" />
      <path d="M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4" />
    </svg>
  );
}

function AySimgesi() {
  return (
    <svg width="14" height="14" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
      <path d="M20.5 14.6A8.5 8.5 0 0 1 9.4 3.5a.6.6 0 0 0-.8-.7A9.5 9.5 0 1 0 21.2 15.4a.6.6 0 0 0-.7-.8Z" />
    </svg>
  );
}

/** Paneldeki iki denetimin (tema düğmeleri, dil listesi) ortak genişliği; dar pencerede küçülebilir. */
const DENETIM_GENISLIGI = 'w-[180px] max-w-full';

/** Başlangıç: `index.html`'deki betiğin uyguladığı tema; öznitelik yoksa aynı kural. */
function ilkTema(): Tema {
  const t = document.documentElement.getAttribute('data-tema');
  if (t === 'acik' || t === 'koyu') return t;
  return temaOku(tarayiciDeposu(), sistemKoyuMu());
}

/**
 * Tema ve dil (çark) düğmesi (Görev 19c; proje sahibi, 30 Aralık 2026): üst çubuğun sağında, beş ekranda da aynı
 * yerde tek bir çark düğmesi. Basınca küçük bir panel açılır: tema (Açık / Koyu; seçim
 * `equiset-tema`'da hatırlanır, tasarım §7.2) ve dil (açılır liste; diller dil tablosundan, kendi
 * adlarıyla ve kendi `lang`'larıyla; satırın yanında dünya simgesi). Düğmenin adı ve `title`'ı
 * arayüzün dilinde; `aria-expanded`, `aria-controls`. Enter ya da Boşluk açar (düğmenin kendi
 * davranışı); Escape kapatır ve odağı düğmeye verir; panelin dışına tıklamak kapatır; odak panelden
 * başka bir öğeye geçince (Tab ile çıkış) kapanır (düzeltme turu kararı 2, 30 Aralık 2026). Panel DOM'da
 * kalır, kapalıyken `hidden`dır; Tab sırası düğmeden panelin içine geçer. Dil ya da tema değişince
 * panel açık kalır, odak aynı denetimde kalır. Dil listesi ve tema düğmeleri aynı genişliktedir.
 */
export function Ayarlar() {
  const m = useMetinler().kabuk;
  const [dil, setDil] = useDil();
  const [tema, setTema] = useState<Tema>(ilkTema);
  const [acik, setAcik] = useState(false);
  const kap = useRef<HTMLDivElement>(null);
  const dugme = useRef<HTMLButtonElement>(null);
  const panelKimligi = useId();
  const dilKimligi = useId();

  useEffect(() => {
    if (!acik) return;
    const disariBasildi = (e: PointerEvent) => {
      if (kap.current && e.target instanceof Node && !kap.current.contains(e.target)) setAcik(false);
    };
    const tus = (e: KeyboardEvent) => {
      if (e.key !== 'Escape') return;
      setAcik(false);
      dugme.current?.focus();
    };
    document.addEventListener('pointerdown', disariBasildi);
    document.addEventListener('keydown', tus);
    return () => {
      document.removeEventListener('pointerdown', disariBasildi);
      document.removeEventListener('keydown', tus);
    };
  }, [acik]);

  function temaSec(t: Tema) {
    temaUygula(t);
    temaYaz(tarayiciDeposu(), t);
    setTema(t);
  }

  return (
    <div
      ref={kap}
      className="relative"
      onBlur={(e) => {
        // Odak panelden (ve çark düğmesinden) başka bir öğeye geçince kapanır (Tab ile çıkış). Odak bir
        // öğeye geçmiyorsa (`relatedTarget` yok: pencere değişti, Safari'de düğmeye tıklama odak vermedi)
        // kapanmaz; dışarı tıklamayı `pointerdown` karşılar. Dil ya da tema değişince odak yerinde kalır.
        const sonraki = e.relatedTarget;
        if (acik && sonraki instanceof Node && !e.currentTarget.contains(sonraki)) setAcik(false);
      }}
    >
      <button
        ref={dugme}
        type="button"
        data-testid="ayarlar-dugmesi"
        aria-label={m.temaVeDil}
        title={m.temaVeDil}
        aria-expanded={acik}
        aria-controls={panelKimligi}
        onClick={() => setAcik((a) => !a)}
        className={[
          'flex h-9 w-9 items-center justify-center rounded-lg border-0 text-ink',
          acik ? 'bg-surface-2' : 'bg-transparent hover:bg-surface-2',
        ].join(' ')}
      >
        <CarkSimgesi />
      </button>
      <div
        id={panelKimligi}
        data-testid="ayarlar-paneli"
        hidden={!acik}
        className="absolute top-full right-0 z-20 mt-2 w-[336px] max-w-[calc(100vw-32px)] rounded-xl border border-line bg-surface p-4 text-[15px] text-ink shadow-[0_8px_24px_rgba(0,0,0,0.18)]"
      >
        {/* Dil listesi ve tema düğmeleri aynı genişlikte (düzeltme turu kararı 4, 30 Aralık 2026). */}
        <div className="flex flex-wrap items-center justify-between gap-x-3 gap-y-2">
          <span>{m.tema}</span>
          <div className={DENETIM_GENISLIGI}>
            <Bolumlu
              tamGenislik
              etiket={m.tema}
              deger={tema}
              onSec={temaSec}
              secenekler={[
                {
                  deger: 'acik',
                  icerik: (
                    <span className="flex items-center justify-center gap-1.5">
                      <GunesSimgesi />
                      {m.acik}
                    </span>
                  ),
                },
                {
                  deger: 'koyu',
                  icerik: (
                    <span className="flex items-center justify-center gap-1.5">
                      <AySimgesi />
                      {m.koyu}
                    </span>
                  ),
                },
              ]}
            />
          </div>
        </div>
        <div className="mt-4 flex flex-wrap items-center justify-between gap-x-3 gap-y-2">
          <label htmlFor={dilKimligi} className="flex items-center gap-2">
            <DunyaSimgesi />
            {m.dil}
          </label>
          <select
            id={dilKimligi}
            value={dil}
            onChange={(e) => setDil(e.currentTarget.value as Dil)}
            className={`${DENETIM_GENISLIGI} rounded-lg border border-line-strong bg-surface px-2 py-1.5 text-ink`}
          >
            {DILLER.map((d) => (
              <option key={d.kod} value={d.kod} lang={d.kod}>
                {d.ad}
              </option>
            ))}
          </select>
        </div>
      </div>
    </div>
  );
}
