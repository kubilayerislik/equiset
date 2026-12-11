// Love grafiği (tasarım §5.5.1): satır başına küçük bir SVG; eksen −0,2…0,2 (daha büyük |SMD|
// varsa genişler), 0 çizgisi, ±0,1 bandı `surface-2`; noktalar `accent`, |SMD| ≥ 0,1 `warning` ▲.
// Bütün satırlar tek ızgarada: grafik sütunu her satırda aynı genişliktedir (eksenler hizalı).
import { useState } from 'react';
import { sayiBicim, type LoveGrup, type LoveSatiri } from '../model/sonuc';

const BAND = 0.1;
const TABAN_EKSEN = 0.2;
const IZGARA = 'grid grid-cols-[minmax(72px,220px)_minmax(120px,320px)_64px] items-center gap-x-2.5 text-[13px]';

/** Eksenin yarı genişliği: en az 0,2; daha büyük |SMD| varsa 0,05'in katına yuvarlanarak genişler. */
export function eksenSiniri(gruplar: LoveGrup[]): number {
  let en = 0;
  for (const g of gruplar)
    for (const s of g.satirlar) if (s.smd !== null && Number.isFinite(s.smd)) en = Math.max(en, Math.abs(s.smd));
  return en <= TABAN_EKSEN ? TABAN_EKSEN : Math.ceil(en / 0.05 - 1e-9) * 0.05;
}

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
  const dugme = katlanabilir && (
    <button
      type="button"
      aria-expanded={acik}
      onClick={onDegistir}
      className="cursor-pointer border-0 bg-transparent p-0 text-left text-[13px] text-link hover:underline"
    >
      <span aria-hidden="true">{acik ? '▾' : '▸'} </span>
      {g.degisken} · {g.duzeySayisi} seçenek
    </button>
  );
  if (katlanabilir && !acik) {
    const en = { smd: g.maxSmd, isaret: g.maxSmd !== null && Math.abs(g.maxSmd) >= BAND };
    return (
      <div data-testid="love-satiri" className={`${IZGARA} min-h-[24px]`}>
        <div className="min-w-0 break-words">{dugme}</div>
        <Cubuk smd={en.smd} isaret={en.isaret} r={r} ad={`${g.degisken}: SMD ${sayiBicim(en.smd, 3)}`} />
        <Deger s={en} />
      </div>
    );
  }
  return (
    <>
      <div className={`${IZGARA} min-h-[24px]`}>
        <div className="min-w-0 break-words font-medium">{dugme || g.degisken}</div>
      </div>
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
  // Dar ekranda ±0,1 etiketleri sınır etiketleriyle çakışır (r < 0,3); orada yalnız −r, 0, r kalır.
  const isaretler = [-r, -BAND, 0, BAND, r];
  // Sınır 0,1'in katıysa tek, değilse (0,25 gibi) iki ondalık.
  const basamak = Math.abs(Math.round(r * 10) - r * 10) < 1e-9 ? 1 : 2;
  return (
    <div data-testid="love-grafigi" className="flex flex-col gap-0.5">
      <div className={`${IZGARA} text-xs text-ink-2`} aria-hidden="true">
        <div />
        <div className="relative h-4">
          {isaretler.map((v, i) => (
            <span
              key={i}
              className={`absolute top-0 tabular-nums ${Math.abs(v) === BAND && r < 0.3 ? 'max-sm:hidden' : ''}`}
              style={{
                left: yuzde(v, r),
                transform: i === 0 ? 'none' : i === isaretler.length - 1 ? 'translateX(-100%)' : 'translateX(-50%)',
              }}
            >
              {v === 0 ? '0' : sayiBicim(v, Math.abs(v) === BAND ? 1 : basamak)}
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
