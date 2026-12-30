// APA 7 tablosu (v0.3.0 tasarım §5.5): α (v0.3.1 §6.1) ve dil seçimi, "Tabloyu kopyala" ve serif tablo. Hücreler
// çekirdeğin parçalarından olduğu gibi çizilir (italik <i>, üst simge <sup>, yalnız numara kalın);
// sayılar burada biçimlenmez.
import { useRef, useState, type ReactNode } from 'react';
import { useDil, useMetinler } from '../metin/baglam';
import type { Dil as ArayuzDili } from '../metin/tipler';
import { kopyalaKisayolu, tabloHtml, tabloMetni } from '../model/kopyala';
import type { ApaUcBicim } from '../model/durum';
import type { Alfa } from '../tipler/cekirdek/Alfa';
import type { Parca } from '../tipler/cekirdek/Parca';
import { Bolumlu } from './Bolumlu';

type Dil = keyof ApaUcBicim;

const ALFA_DEGERLERI: Alfa[] = ['0.05', '0.01', '0.001'];

/**
 * Kullanıcının oturumda seçtiği tablo biçimi (sayfa yenilenene kadar); yapılandırmaya ve dosyaya
 * girmez. Seçim yoksa önizleme arayüzün diliyle açılır ve dil değişince onunla değişir (Görev 15,
 * proje sahibi, 27 Aralık 2026): İngilizce arayüzde "English", Türkçe arayüzde "Türkçe, virgül".
 */
let sonSecim: Dil | null = null;

const arayuzBicimi = (arayuz: ArayuzDili): Dil => (arayuz === 'en' ? 'en' : 'tr_virgul');

function Hucre({ parcalar }: { parcalar: Parca[] }) {
  return (
    <>
      {parcalar.map((p, i) => {
        let ic: ReactNode = p.metin;
        if (p.italik) ic = <i>{ic}</i>;
        if (p.ust_simge) ic = <sup>{ic}</sup>;
        return <span key={i}>{ic}</span>;
      })}
    </>
  );
}

const TD = 'px-2 py-1 align-top';
const CIZGI = 'border-ink';

/** (1) Pano API'si; (2) Range seçimi + execCommand; (3) seçili bırakılır. Başarıysa true. */
async function panoyaYaz(html: string, metin: string, kaynak: HTMLElement | null): Promise<boolean> {
  try {
    if (!navigator.clipboard?.write || typeof ClipboardItem === 'undefined') throw new Error('pano yok');
    await navigator.clipboard.write([
      new ClipboardItem({
        'text/html': new Blob([html], { type: 'text/html' }),
        'text/plain': new Blob([metin], { type: 'text/plain' }),
      }),
    ]);
    return true;
  } catch {
    // Yedek yola geçilir.
  }
  const secim = window.getSelection();
  if (!kaynak || !secim) return false;
  const aralik = document.createRange();
  aralik.selectNodeContents(kaynak);
  secim.removeAllRanges();
  secim.addRange(aralik);
  let kopyalandi = false;
  try {
    kopyalandi = document.execCommand('copy');
  } catch {
    kopyalandi = false;
  }
  if (kopyalandi) secim.removeAllRanges();
  return kopyalandi;
}

/** `apa`: seçili α'nın tabloları; α seçimi durumda tutulur (indirme ve şablon da onu kullanır). */
export function ApaTablosu({ apa, alfa, onAlfa }: { apa: ApaUcBicim; alfa: Alfa; onAlfa: (alfa: Alfa) => void }) {
  const mt = useMetinler();
  const M = mt.apaTablosu;
  const ALFA_ETIKETI = mt.sonuc.alfaEtiketi;
  const SECENEKLER: { deger: Dil; icerik: string }[] = [
    { deger: 'tr_virgul', icerik: M.trVirgul },
    { deger: 'tr_nokta', icerik: M.trNokta },
    { deger: 'en', icerik: M.en },
  ];
  const ALFALAR = ALFA_DEGERLERI.map((a) => ({ deger: a, icerik: mt.sonuc.alfa(a) }));
  const [arayuz] = useDil();
  const [secim, setSecim] = useState<Dil | null>(sonSecim);
  const dil = secim ?? arayuzBicimi(arayuz);
  const [ileti, setIleti] = useState('');
  const tabloRef = useRef<HTMLDivElement>(null);
  const t = apa[dil];

  function dilSec(d: Dil) {
    sonSecim = d;
    setSecim(d);
    setIleti('');
  }

  function alfaSec(a: Alfa) {
    onAlfa(a);
    setIleti('');
  }

  async function kopyala() {
    setIleti('');
    const tamam = await panoyaYaz(tabloHtml(t), tabloMetni(t), tabloRef.current);
    setIleti(tamam ? M.kopyalandi : M.secildi(kopyalaKisayolu(navigator.platform ?? '')));
  }

  const son = t.satirlar.length - 1;
  return (
    <section id="apa-tablosu" aria-labelledby="apa-tablosu-baslik" className="flex flex-col gap-3">
      <h2 id="apa-tablosu-baslik" tabIndex={-1} className="m-0 mt-2 text-base font-semibold">
        {M.baslik}
      </h2>
      <div className="flex flex-wrap items-center gap-x-3 gap-y-1.5">
        <span className="text-[15px] font-medium">{ALFA_ETIKETI}</span>
        <Bolumlu etiket={ALFA_ETIKETI} secenekler={ALFALAR} deger={alfa} onSec={alfaSec} />
      </div>
      <div className="flex flex-wrap items-center gap-3">
        <Bolumlu etiket={M.dilGrubu} secenekler={SECENEKLER} deger={dil} onSec={dilSec} />
        <button
          type="button"
          onClick={() => void kopyala()}
          className="rounded-full bg-surface-2 px-[18px] py-[8px] text-[15px] font-medium text-ink"
        >
          {M.kopyala}
        </button>
        <p data-testid="kopyala-iletisi" aria-live="polite" className="m-0 min-h-5 text-sm text-ink-2">
          {ileti}
        </p>
      </div>
      <div
        data-testid="apa-kaydirma"
        className="max-w-full overflow-x-auto rounded-[10px] border border-line bg-surface px-3 py-3"
      >
        <div
          ref={tabloRef}
          lang={dil === 'en' ? 'en' : 'tr'}
          className="font-['Times_New_Roman',Times,serif] text-[16px] leading-snug text-ink"
        >
          <p className="m-0 mb-1">
            <b>
              <Hucre parcalar={t.numara} />
            </b>
          </p>
          <p className="m-0 mb-2">
            <Hucre parcalar={t.baslik} />
          </p>
          <table data-testid="apa-tablo" className="border-collapse">
            <thead>
              <tr>
                {t.ust_baslik.map((h, i) => {
                  const sinif = `${TD} border-t ${CIZGI} font-normal ${i === 0 ? 'text-left' : 'text-center'}`;
                  // Boş sol üst köşe başlık değildir; ekran okuyucudan gizlenir.
                  if (i === 0 && h.length === 0) return <td key={i} aria-hidden="true" className={sinif} />;
                  return (
                    <th key={i} scope="col" className={sinif}>
                      <Hucre parcalar={h} />
                    </th>
                  );
                })}
              </tr>
              <tr>
                {t.alt_baslik.map((h, i) => (
                  <th
                    key={i}
                    scope="col"
                    className={`${TD} border-b ${CIZGI} font-normal whitespace-nowrap ${i === 0 ? 'text-left' : 'text-center'}`}
                  >
                    <Hucre parcalar={h} />
                  </th>
                ))}
              </tr>
            </thead>
            <tbody>
              {t.satirlar.map((s, k) => (
                <tr key={k}>
                  {s.hucreler.map((h, i) => {
                    const sinif = [
                      TD,
                      k === son ? `border-b ${CIZGI}` : '',
                      i === 0
                        ? `min-w-[12em] text-left font-normal ${s.girinti ? 'pl-8' : ''}`
                        : 'text-center whitespace-nowrap tabular-nums',
                    ].join(' ');
                    // Satır adı satır başlığıdır; görünüşü değişmez (font-normal, sola).
                    return i === 0 ? (
                      <th key={i} scope="row" className={sinif}>
                        <Hucre parcalar={h} />
                      </th>
                    ) : (
                      <td key={i} className={sinif}>
                        <Hucre parcalar={h} />
                      </td>
                    );
                  })}
                </tr>
              ))}
            </tbody>
          </table>
          <p className="m-0 mt-2">
            <Hucre parcalar={t.not} />
          </p>
          {t.dipnotlar.map((d, i) => (
            <p key={i} className="m-0 mt-1">
              <Hucre parcalar={d} />
            </p>
          ))}
        </div>
      </div>
    </section>
  );
}
