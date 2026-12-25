// Dosya ekranındaki örnek kart (v0.3.0): beklenen dosya biçimi, üç kural ve gömülü örnek dosya.
// Tablodaki başlıklar ve üç satır, testdata-gen'in örnek dosyayla birlikte yazdığı JSON'dan
// derlemede okunur (örnek dosyanın ilk üç veri satırı; testdata-gen testi eşitliği denetler).
// Örnek dosya HTML'e data: adresi olarak gömülür; indirme ağ isteği yapmaz.
import ornek from '../../../testdata/equiset-ornek-satirlar.json';
import ornekAdresi from '../../../testdata/equiset-ornek.xlsx?inline';
import { indir } from '../indir';
import { useMetinler } from '../metin/baglam';

/** Gömülü örnek dosyanın adı (İngilizce örnek dosya plan Görev 14'te). */
const ORNEK_DOSYA_ADI = 'equiset-ornek.xlsx';

/** Gömülü örnek dosyanın baytları (`data:…;base64,` adresinden). */
function ornekBaytlari(): Uint8Array {
  const ikili = atob(ornekAdresi.slice(ornekAdresi.indexOf(',') + 1));
  const b = new Uint8Array(ikili.length);
  for (let i = 0; i < ikili.length; i++) b[i] = ikili.charCodeAt(i);
  return b;
}

const HUCRE = 'border-b px-3 py-1.5 whitespace-nowrap';
/** Yaş (sayısal) sütunu sağa yaslı. */
const hiza = (i: number) => (i === 1 ? 'text-right tabular-nums' : 'text-left');

export function OrnekKarti({ className = '' }: { className?: string }) {
  const ORNEK_METINLERI = useMetinler().ornek;
  return (
    <section
      data-testid="ornek-karti"
      aria-labelledby="ornek-karti-baslik"
      className={`rounded-[18px] bg-surface px-[22px] py-5 ${className}`}
    >
      <h2 id="ornek-karti-baslik" className="m-0 mb-3 text-base font-semibold">
        {ORNEK_METINLERI.baslik}
      </h2>
      <div className="max-w-full overflow-x-auto">
        <table className="border-collapse text-sm text-ink">
          <thead>
            <tr>
              {ornek.basliklar.map((b, i) => (
                <th key={b} scope="col" className={`${HUCRE} ${hiza(i)} border-line-strong font-semibold`}>
                  {b}
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {ornek.satirlar.map((s) => (
              <tr key={s[0]}>
                {s.map((h, i) => (
                  <td key={i} className={`${HUCRE} ${hiza(i)} border-line`}>
                    {h}
                  </td>
                ))}
              </tr>
            ))}
            <tr>
              <td colSpan={ornek.basliklar.length} className="px-3 py-1.5 text-ink-2">
                {ORNEK_METINLERI.devami}
              </td>
            </tr>
          </tbody>
        </table>
      </div>
      <ul className="mt-3 mb-0 list-disc pl-5 text-sm text-ink-2">
        {ORNEK_METINLERI.kurallar.map((k) => (
          <li key={k}>{k}</li>
        ))}
      </ul>
      <button
        type="button"
        className="mt-3 cursor-pointer border-0 bg-transparent p-0 text-[15px] text-link hover:underline"
        onClick={() => indir(ornekBaytlari(), ORNEK_DOSYA_ADI)}
      >
        {ORNEK_METINLERI.indir}
      </button>
    </section>
  );
}
