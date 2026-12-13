// Love grafiği (tasarım §5.5.1): satır başına küçük bir SVG; eksen −0,2…0,2 (daha büyük |SMD|
// varsa genişler), 0 çizgisi, ±0,1 bandı `surface-2`; noktalar `accent`, |SMD| ≥ 0,1 `warning` ▲.
// Bütün satırlar tek ızgarada: grafik sütunu her satırda aynı genişliktedir (eksenler hizalı).
import { useId, useLayoutEffect, useRef, useState } from 'react';
import { eksenEtiketleri, eksenEtiketMetni, eksenSiniri, sayiBicim, type LoveGrup, type LoveSatiri } from '../model/sonuc';

const BAND = 0.1;
const IZGARA = 'grid grid-cols-[minmax(72px,220px)_minmax(120px,320px)_64px] items-center gap-x-2.5 text-[13px]';

const yuzde = (v: number, r: number) => `${((v + r) / (2 * r)) * 100}%`;

function Cubuk({ smd, isaret, r, ad }: { smd: number | null; isaret: boolean; r: number; ad: string }) {
  const tanimli = smd !== null && Number.isFinite(smd);
  return (
    <svg role="img" aria-label={ad} width="100%" height="18" className="block overflow-visible">
      <rect x={yuzde(-BAND, r)} y="0" width={`${(BAND / r) * 100}%`} height="18" className="fill-surface-2" />
      <line x1={yuzde(0, r)} x2={yuzde(0, r)} y1="0" y2="18" strokeWidth="1" className="stroke-ink-2" />
      {tanimli &&
        (isaret ? (
          <text x={yuzde(smd, r)} y="14" textAnchor="middle" fontSize="12" className="fill-warning">
            ▲
          </text>
        ) : (
          <circle cx={yuzde(smd, r)} cy="9" r="4" className="fill-accent" />
        ))}
    </svg>
  );
}

function Deger({ s }: { s: Pick<LoveSatiri, 'smd' | 'isaret'> }) {
  const metin = sayiBicim(s.smd, 3);
  return (
    <span className={`tabular-nums ${s.isaret ? 'text-warning' : ''}`}>{s.isaret ? `▲ ${metin}` : metin}</span>
  );
}

function Satir({ etiket, ad, s, r, girinti }: { etiket: string; ad: string; s: LoveSatiri; r: number; girinti: boolean }) {
  return (
    <div data-testid="love-satiri" className={`${IZGARA} min-h-[24px]`}>
      <div className={`min-w-0 break-words ${girinti ? 'pl-4 text-ink-2' : ''}`}>{etiket}</div>
      <Cubuk smd={s.smd} isaret={s.isaret} r={r} ad={`${ad}: SMD ${sayiBicim(s.smd, 3)}`} />
      <Deger s={s} />
    </div>
  );
}

function Grup({ g, r, acik, onDegistir }: { g: LoveGrup; r: number; acik: boolean; onDegistir: () => void }) {
  const satirlarKimligi = useId();
  const katlanabilir = g.duzeySayisi > 8;
  // Sayısal ve iki düzeyli bilgide satır etiketi bilginin adını zaten taşır; çok düzeylide başlık satırı.
  if (g.duzeySayisi <= 2)
    return (
      <>
        {g.satirlar.map((s, i) => (
          <Satir key={i} etiket={s.etiket} ad={s.etiket} s={s} r={r} girinti={i > 0} />
        ))}
      </>
    );
  const katli = katlanabilir && !acik;
  const en = { smd: g.maxSmd, isaret: g.maxSmd !== null && Math.abs(g.maxSmd) >= BAND };
  return (
    <>
      <div data-testid={katli ? 'love-satiri' : undefined} className={`${IZGARA} min-h-[24px]`}>
        <div className="min-w-0 break-words font-medium">
          {katlanabilir ? (
            <button
              type="button"
              aria-expanded={acik}
              aria-controls={satirlarKimligi}
              onClick={onDegistir}
              className="cursor-pointer border-0 bg-transparent p-0 text-left text-[13px] font-normal text-link hover:underline"
            >
              <span aria-hidden="true">{acik ? '▾' : '▸'} </span>
              {g.degisken} · {g.duzeySayisi} seçenek
            </button>
          ) : (
            g.degisken
          )}
        </div>
        {katli && (
          <>
            <Cubuk smd={en.smd} isaret={en.isaret} r={r} ad={`${g.degisken}: SMD ${sayiBicim(en.smd, 3)}`} />
            <Deger s={en} />
          </>
        )}
      </div>
      {/* Katlı bilgide satırlar DOM'da kalır, gizlenir (düğmenin aria-controls hedefi). */}
      <div id={satirlarKimligi} hidden={katli} className="flex flex-col gap-0.5">
        {g.satirlar.map((s, i) => (
          <Satir
            key={i}
            etiket={s.etiket}
            ad={s.etiket.startsWith(`${g.degisken} · `) ? s.etiket : `${g.degisken}, ${s.etiket}`}
            s={s}
            r={r}
            girinti
          />
        ))}
      </div>
    </>
  );
}

export function LoveGrafigi({ gruplar }: { gruplar: LoveGrup[] }) {
  const [acik, setAcik] = useState<Record<string, boolean>>({});
  const r = eksenSiniri(gruplar);
  const denge = gruplar.filter((g) => !g.tabaka);
  const tabaka = gruplar.filter((g) => g.tabaka);
  const ciz = (g: LoveGrup) => (
    <Grup
      key={g.degisken}
      g={g}
      r={r}
      acik={acik[g.degisken] ?? !g.katli}
      onDegistir={() => setAcik((a) => ({ ...a, [g.degisken]: !(a[g.degisken] ?? !g.katli) }))}
    />
  );
  const eksenRef = useRef<HTMLDivElement>(null);
  const [genislik, setGenislik] = useState(320);
  useLayoutEffect(() => {
    const el = eksenRef.current;
    if (!el || typeof ResizeObserver === 'undefined') return;
    const gozle = () => {
      const w = el.getBoundingClientRect().width;
      if (w > 0) setGenislik(w);
    };
    gozle();
    const ro = new ResizeObserver(gozle);
    ro.observe(el);
    return () => ro.disconnect();
  }, []);
  const isaretler = eksenEtiketleri(r, genislik);
  return (
    <div data-testid="love-grafigi" className="flex flex-col gap-0.5">
      <div className={`${IZGARA} text-xs text-ink-2`} aria-hidden="true">
        <div />
        <div ref={eksenRef} className="relative h-4" data-testid="love-ekseni">
          {isaretler.map((v) => (
            <span
              key={v}
              data-testid="love-etiketi"
              className="absolute top-0 tabular-nums"
              style={{ left: yuzde(v, r), transform: 'translateX(-50%)' }}
            >
              {eksenEtiketMetni(v)}
            </span>
          ))}
        </div>
        <div />
      </div>
      {denge.map(ciz)}
      {tabaka.length > 0 && (
        <>
          <div className="mt-3.5 mb-1 text-xs tracking-[0.04em] text-ink-2 uppercase">Birebir eşit dağıtılan bilgiler</div>
          {tabaka.map(ciz)}
        </>
      )}
    </div>
  );
}
