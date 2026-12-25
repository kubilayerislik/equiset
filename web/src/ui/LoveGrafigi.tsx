// Denge (Love) grafiği (v0.3.0 tasarım §6; Görev 25, seçenek C): başlık cümlesi; altında küçük farklı
// satırların özet cümleleri; grafik kapalı "Ayrıntılı grafik" bölümünde, yönerge ve ▲ açıklamasıyla.
// Grafikte bilgi/seçenek başına satır;
// ±0,1 aralığında bütün satırları kesen TEK gölgeli şerit (`surface-2`) ve tek sıfır çizgisi;
// noktalar `accent`, |SMD| ≥ 0,1 `warning` ▲. Grafik aynalıdır (v0.3.0; Görev 27'de geri geldi): SMD
// deney − kontrol, ama pozitif fark sıfırın SOLUNA (deney), negatif SAĞINA (kontrol) çizilir; eksen
// etiketleri işaretsiz. Sağda değer sütunları Fark, deney, kontrol (APA tablosuyla aynı sıra); değerler
// çekirdeğin `grafik` dizisinden yazılır (burada sayı biçimlenmez); Fark sütunu çekirdeğin metninin
// mutlak değeridir (baştaki eksi kalkar), işaretli SMD APA tablosundadır. 900 px altında
// deney/kontrol sütunları gizlenir.
//
// Hizalama: gövde, satırlarla aynı sütun şablonlu bir ızgaradır; şerit ve sıfır çizgisi bu ızgaranın
// 2. sütununa yerleşen mutlak konumlu tek öğelerdir (yükseklikleri gövdenin tamamı). Mutlak konumlu
// ızgara öğesinde `auto` çizgi kenar demektir; bu yüzden sütun iki ucuyla verilir (`2 / 3`). Şablonda
// içeriğe bağlı (auto) iz yok; her satır ızgarası aynı genişlikte aynı sütunları kurar.
import { useId, useLayoutEffect, useRef, useState, type MouseEvent } from 'react';
import { useDil, useMetinler } from '../metin/baglam';
import {
  eksenEtiketleri,
  eksenEtiketi,
  eksenSiniri,
  farkMutlak,
  grafikOkunan,
  type GrafikOzeti,
  type LoveGrup,
  type LoveSatiri,
} from '../model/sonuc';
import type { GrafikDegeri } from '../tipler/cekirdek/GrafikDegeri';

const BAND = 0.1;
const IZGARA =
  'grid grid-cols-[minmax(72px,220px)_minmax(120px,320px)_64px] min-[900px]:grid-cols-[minmax(72px,220px)_minmax(120px,320px)_64px_96px_96px] items-center gap-x-2.5 text-[13px]';
const DEGER = 'hidden min-[900px]:block text-right tabular-nums [overflow-wrap:anywhere]';

/** Aynalı konum: pozitif SMD solda. */
const konum = (smd: number, r: number) => `${((-smd + r) / (2 * r)) * 100}%`;

type Ortak = { r: number; grafik: GrafikDegeri[]; adlar: [string, string] };

function Isaret({ smd, isaret, r }: { smd: number | null; isaret: boolean; r: number }) {
  const tanimli = smd !== null && Number.isFinite(smd);
  return (
    <div className="relative h-[18px]" aria-hidden="true">
      {tanimli &&
        (isaret ? (
          <span
            data-testid="love-isaret"
            data-smd={smd}
            className="absolute top-1/2 -translate-x-1/2 -translate-y-1/2 text-[12px] leading-none text-warning"
            style={{ left: konum(smd, r) }}
          >
            ▲
          </span>
        ) : (
          <span
            data-testid="love-isaret"
            data-smd={smd}
            className="absolute top-1/2 size-2 -translate-x-1/2 -translate-y-1/2 rounded-full bg-current text-accent"
            style={{ left: konum(smd, r) }}
          />
        ))}
    </div>
  );
}

function Fark({ metin, isaret }: { metin: string; isaret: boolean }) {
  return (
    <span data-testid="love-fark" className={`text-right tabular-nums ${isaret ? 'text-warning' : ''}`}>
      {isaret ? `▲ ${farkMutlak(metin)}` : farkMutlak(metin)}
    </span>
  );
}

function Satir({ etiket, ad, s, girinti, o }: { etiket: string; ad: string; s: LoveSatiri; girinti: boolean; o: Ortak }) {
  const mt = useMetinler();
  const g = o.grafik[s.sira] ?? { fark: '—', deney: '—', kontrol: '—' };
  return (
    <div data-testid="love-satiri" className={`${IZGARA} col-span-full min-h-[24px]`}>
      <span data-testid="love-okunan" className="sr-only">
        {grafikOkunan(ad, g.fark, o.adlar, s.isaret, [g.deney, g.kontrol], mt)}
      </span>
      <div aria-hidden="true" className={`min-w-0 break-words ${girinti ? 'pl-4 text-ink-2' : ''}`}>
        {etiket}
      </div>
      <Isaret smd={s.smd} isaret={s.isaret} r={o.r} />
      <div aria-hidden="true" className="contents">
        <Fark metin={g.fark} isaret={s.isaret} />
        <span data-testid="love-deney" className={DEGER}>
          {g.deney}
        </span>
        <span data-testid="love-kontrol" className={DEGER}>
          {g.kontrol}
        </span>
      </div>
    </div>
  );
}

function Grup({ g, o, acik, onDegistir }: { g: LoveGrup; o: Ortak; acik: boolean; onDegistir: () => void }) {
  const satirlarKimligi = useId();
  const mt = useMetinler();
  const katlanabilir = g.duzeySayisi > 8;
  // Sayısal ve iki düzeyli bilgide satır etiketi bilginin adını zaten taşır; çok düzeylide başlık satırı.
  if (g.duzeySayisi <= 2)
    return (
      <>
        {g.satirlar.map((s, i) => (
          <Satir key={i} etiket={s.etiket} ad={s.etiket} s={s} girinti={i > 0} o={o} />
        ))}
      </>
    );
  const katli = katlanabilir && !acik;
  const isaret = g.maxSmd !== null && Math.abs(g.maxSmd) >= BAND;
  const fark = g.maxSira === null ? '—' : (o.grafik[g.maxSira]?.fark ?? '—');
  return (
    <>
      <div data-testid={katli ? 'love-satiri' : undefined} className={`${IZGARA} col-span-full min-h-[24px]`}>
        {katli && (
          <span data-testid="love-okunan" className="sr-only">
            {grafikOkunan(g.degisken, fark, o.adlar, isaret, null, mt)}
          </span>
        )}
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
              {g.degisken} · {mt.grafik.secenekSayisi(g.duzeySayisi)}
            </button>
          ) : (
            g.degisken
          )}
        </div>
        {katli && (
          <>
            <Isaret smd={g.maxSmd} isaret={isaret} r={o.r} />
            <div aria-hidden="true" className="contents">
              <Fark metin={fark} isaret={isaret} />
            </div>
          </>
        )}
      </div>
      {/* Katlı bilgide satırlar DOM'da kalır, gizlenir (düğmenin aria-controls hedefi). */}
      <div id={satirlarKimligi} hidden={katli} className="col-span-full">
        {g.satirlar.map((s, i) => (
          <Satir
            key={i}
            etiket={s.etiket}
            ad={s.etiket.startsWith(`${g.degisken} · `) ? s.etiket : `${g.degisken}, ${s.etiket}`}
            s={s}
            girinti
            o={o}
          />
        ))}
      </div>
    </>
  );
}

/** Bağlantı adresi değiştirmez (adres adımları taşır): tabloya kaydırır ve odağı başlığa verir. */
function tabloyaGit(e: MouseEvent<HTMLAnchorElement>) {
  e.preventDefault();
  const hedef = document.getElementById('apa-tablosu');
  if (!hedef) return;
  hedef.scrollIntoView({ block: 'start' });
  // Tablo başlığı `tabIndex={-1}` taşır (ApaTablosu).
  document.getElementById('apa-tablosu-baslik')?.focus({ preventScroll: true });
}

/**
 * Özet (Görev 25, seçenek C): küçük farklı satırlar düz cümlelerle, grafikle aynı sırada; en çok 10,
 * kalanı "ve N satır daha"; ardından öteki satırlar için tek cümle. Küçük farklı satır yoksa liste ve
 * o cümle yazılmaz (başlık cümlesi yeter). Orantılı dağıtılan bilgilerin ▲ satırları listeye girmez;
 * bu bilgilerde ▲ varsa sonda tek gri satır yazılır (Görev 24c). `role="list"`: `list-none` listesi
 * WebKit/VoiceOver'da liste anlamını yitirmesin.
 */
function Ozet({ ozet, grafik, adlar }: { ozet: GrafikOzeti; grafik: GrafikDegeri[]; adlar: [string, string] }) {
  const M = useMetinler().grafik;
  if (ozet.satirlar.length === 0 && !ozet.orantiliFark) return null;
  return (
    <div className="flex flex-col gap-2 text-[15px]">
      {ozet.satirlar.length > 0 && (
        <>
          <ul data-testid="grafik-ozeti" role="list" className="m-0 flex list-none flex-col gap-1.5 p-0">
            {ozet.satirlar.map((o) => {
              const g = grafik[o.sira] ?? { deney: '—', kontrol: '—' };
              return (
                <li key={o.sira} data-testid="ozet-satiri" className="flex gap-2">
                  <span aria-hidden="true" className="text-warning">
                    ▲
                  </span>
                  <span data-testid="ozet-cumlesi" className="min-w-0 break-words">
                    <span className="font-medium text-ink">{o.etiket}</span>: {M.yon(o.deneyFazla ? adlar[0] : adlar[1])}{' '}
                    <span className="text-ink-2">{M.ozetDegerleri(adlar[0], g.deney, adlar[1], g.kontrol)}</span>
                  </span>
                </li>
              );
            })}
            {ozet.kalan > 0 && (
              <li data-testid="ozet-kalan" className="pl-6 text-ink-2">
                {M.ozetKalan(ozet.kalan)}
              </li>
            )}
          </ul>
          {ozet.yakin > 0 && (
            <p className="m-0 flex gap-2 text-ink-2">
              <span aria-hidden="true" className="text-success">
                ●
              </span>
              <span data-testid="ozet-yakin">{M.ozetYakin(ozet.yakin)}</span>
            </p>
          )}
        </>
      )}
      {ozet.orantiliFark && (
        <p data-testid="ozet-orantili" className="m-0 text-ink-2">
          {M.ozetOrantili}
        </p>
      )}
    </div>
  );
}

export function LoveGrafigi({
  gruplar,
  grafik,
  adlar,
  baslik,
  ozet,
}: {
  gruplar: LoveGrup[];
  grafik: GrafikDegeri[];
  /** [deney, kontrol] etiketleri. */
  adlar: [string, string];
  baslik: string;
  /** Başlığın altındaki özet; karşılaştırma yoksa (`null`) yazılmaz. */
  ozet: GrafikOzeti | null;
}) {
  const baslikKimligi = useId();
  const M = useMetinler().grafik;
  const [dil] = useDil();
  const [acik, setAcik] = useState<Record<string, boolean>>({});
  const r = eksenSiniri(gruplar);
  const o: Ortak = { r, grafik, adlar };
  const denge = gruplar.filter((g) => !g.tabaka);
  const tabaka = gruplar.filter((g) => g.tabaka);
  const ciz = (g: LoveGrup) => (
    <Grup
      key={g.degisken}
      g={g}
      o={o}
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
  // Aynalı eksende pozitif değerler solda: DOM sırası soldan sağa olsun diye ters çevrilir.
  const isaretler = eksenEtiketleri(r, genislik).reverse();
  const bandSol = `${((r - BAND) / (2 * r)) * 100}%`;
  const bandGenislik = `${(BAND / r) * 100}%`;
  // Kapalı "Ayrıntılı grafik" bölümünün içi: yönerge, ▲ açıklaması ve grafiğin kendisi.
  const cizim = (
    <>
      <div className="flex flex-col gap-1">
        <p data-testid="grafik-yonergesi" className="m-0 text-sm text-ink-2">
          {M.yonerge}
        </p>
        <p data-testid="grafik-isaret-aciklamasi" className="m-0 text-sm text-ink-2">
          <span className="text-warning">▲</span>
          {M.isaretAciklamasi.slice(1)}
        </p>
      </div>
      <div
        data-testid="love-grafigi"
        role="figure"
        aria-label={M.grafikAdi}
        aria-describedby={baslikKimligi}
        className="flex flex-col"
      >
        {/* Üst satır: şerit etiketi ve sütun başlıkları. */}
        <div className={`${IZGARA} items-end pb-1 text-xs text-ink-2`}>
          <div />
          <div data-testid="love-serit-etiketi" className="text-center">
            {M.serit}
          </div>
          <div data-testid="love-sutun-basligi" className="text-right font-medium">
            {M.fark}
          </div>
          <div data-testid="love-sutun-basligi" className={`${DEGER} font-medium`}>
            {adlar[0]}
          </div>
          <div data-testid="love-sutun-basligi" className={`${DEGER} font-medium`}>
            {adlar[1]}
          </div>
        </div>
        {/* Gövde: satırlar; şerit ve sıfır çizgisi tek öğe olarak 2. sütunda, gövde boyunca. */}
        <div data-testid="love-govde" className={`${IZGARA} relative isolate gap-y-0.5`}>
          <div aria-hidden="true" className="pointer-events-none absolute inset-0 col-[2/3] -z-10">
            <div data-testid="love-serit" className="absolute inset-y-0 bg-surface-2" style={{ left: bandSol, width: bandGenislik }} />
            <div data-testid="love-sifir" className="absolute inset-y-0 left-1/2 w-px -translate-x-1/2 bg-ink-2" />
          </div>
          {denge.map(ciz)}
          {tabaka.length > 0 && (
            <>
              <div className="col-start-1 mt-3.5 mb-1 text-xs tracking-[0.04em] break-words text-ink-2 uppercase">
                {M.orantiliBilgiler}
              </div>
              {tabaka.map(ciz)}
            </>
          )}
        </div>
        {/* Eksen: işaretsiz etiketler, yön yazıları (solda deney, sağda kontrol), eksen adı. */}
        <div className={`${IZGARA} mt-1 text-xs text-ink-2`} aria-hidden="true">
          <div />
          <div ref={eksenRef} className="relative h-4" data-testid="love-ekseni">
            {isaretler.map((v) => (
              <span
                key={v}
                data-testid="love-etiketi"
                className="absolute top-0 tabular-nums"
                style={{ left: konum(v, r), transform: 'translateX(-50%)' }}
              >
                {eksenEtiketi(v, dil)}
              </span>
            ))}
          </div>
        </div>
        <div className={`${IZGARA} mt-1 items-start text-xs text-ink-2`}>
          <div />
          <div className="flex">
            <span data-testid="love-yon-sol" className="w-1/2 pr-1.5 text-center break-words">
              {M.yon(adlar[0])}
            </span>
            <span data-testid="love-yon-sag" className="w-1/2 pl-1.5 text-center break-words">
              {M.yon(adlar[1])}
            </span>
          </div>
        </div>
        <div className={`${IZGARA} mt-1 text-xs text-ink-2`}>
          <div />
          <div data-testid="love-eksen-adi" className="text-center">
            {M.eksenAdi}
          </div>
        </div>
      </div>
    </>
  );
  return (
    <div className="flex flex-col gap-3">
      <p id={baslikKimligi} data-testid="grafik-basligi" className="m-0 text-[15px] font-medium text-ink">
        {baslik}
      </p>
      {ozet && <Ozet ozet={ozet} grafik={grafik} adlar={adlar} />}
      <details data-testid="ayrintili-grafik" className="group/grafik">
        <summary className="cursor-pointer list-none py-1.5 text-[15px] text-link [&::-webkit-details-marker]:hidden">
          <span
            aria-hidden="true"
            className="mr-2 inline-block transition-transform duration-150 group-open/grafik:rotate-90 motion-reduce:transition-none"
          >
            ›
          </span>
          {M.ayrintiliGrafik}
        </summary>
        <div className="mt-2 flex flex-col gap-3">{cizim}</div>
      </details>
      <a href="#apa-tablosu" onClick={tabloyaGit} className="self-start text-sm text-link hover:underline">
        {M.tabloBaglantisi}
      </a>
    </div>
  );
}
