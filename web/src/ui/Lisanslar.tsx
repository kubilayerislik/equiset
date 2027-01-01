import { useId, useLayoutEffect, useRef, useState } from 'react';
import LISANS_METNI_TR from 'virtual:ucuncu-taraf-lisanslari';
import LISANS_METNI_EN from 'virtual:ucuncu-taraf-lisanslari-en';
import { useDil, useMetinler } from '../metin/baglam';

/**
 * Her ekranın altındaki "Lisanslar" bağlantısı ve penceresi (tasarım §12). Pencere ekranın üstünde
 * açılır; adım ve seçimler olduğu gibi kalır.
 */
export function Lisanslar() {
  const m = useMetinler().lisanslar;
  const [acik, setAcik] = useState(false);
  const baglanti = useRef<HTMLButtonElement>(null);
  const kapandi = () => {
    setAcik(false);
    // WebKit tıklanan düğmeye odak vermediği için tarayıcının odağı geri vermesi yetmez.
    baglanti.current?.focus();
  };
  return (
    <>
      <button
        ref={baglanti}
        type="button"
        aria-haspopup="dialog"
        className="border-0 bg-transparent p-0 text-[13px] text-link underline-offset-2 hover:underline"
        onClick={() => setAcik(true)}
      >
        {m.baglanti}
      </button>
      {acik && <LisansPenceresi onKapandi={kapandi} />}
    </>
  );
}

function LisansPenceresi({ onKapandi }: { onKapandi: () => void }) {
  const m = useMetinler().lisanslar;
  const [dil] = useDil();
  // Çerçeve arayüzün dilinde; lisans metinleri özgün dilinde (Görev 7b).
  const LISANS_METNI = dil === 'en' ? LISANS_METNI_EN : LISANS_METNI_TR;
  const pencere = useRef<HTMLDialogElement>(null);
  const baslik = useId();
  const aciklama = useId();
  useLayoutEffect(() => {
    if (!pencere.current?.open) pencere.current?.showModal();
  }, []);
  return (
    <dialog
      ref={pencere}
      aria-labelledby={baslik}
      aria-describedby={aciklama}
      onClose={onKapandi}
      className="m-auto flex max-h-[85vh] w-[min(860px,calc(100vw-32px))] max-w-none flex-col rounded-[18px] border-0 bg-surface p-[clamp(16px,4vw,28px)] text-ink backdrop:bg-black/50"
    >
      <h2 id={baslik} className="m-0 text-xl font-semibold">
        {m.baslik}
      </h2>
      <p id={aciklama} className="mt-2 mb-4 text-[15px] text-ink-2">
        {m.aciklama}
      </p>
      {/* Tek metin düğümü: içindeki adresler bağlantıya, etiketler öğeye dönüşmez. Pencere açılınca
          tarayıcı odağı buraya, ilk odaklanabilir öğeye verir; metin klavyeyle hemen kaydırılır. */}
      <pre
        data-testid="lisans-metni"
        role="region"
        aria-label={m.bolge}
        tabIndex={0}
        className="m-0 min-h-0 flex-1 overflow-auto rounded-[10px] bg-bg p-3 font-mono text-xs break-words whitespace-pre-wrap"
      >
        {LISANS_METNI}
      </pre>
      <div className="mt-4 flex justify-end">
        <button
          type="button"
          className="rounded-full bg-surface-2 px-[22px] py-[11px] font-medium text-ink"
          onClick={() => pencere.current?.close()}
        >
          {m.kapat}
        </button>
      </div>
    </dialog>
  );
}
