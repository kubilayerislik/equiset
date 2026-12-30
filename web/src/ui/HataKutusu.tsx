import type { HataSinifi } from '../hatalar';
import { useMetinler } from '../metin/baglam';

export type HataTuru = 'hata' | 'uyari' | 'bilgi';

const RENKLER: Record<HataTuru, string> = {
  hata: 'bg-danger-bg text-danger',
  uyari: 'bg-warning-bg text-warning',
  bilgi: 'bg-info-bg text-info',
};

/**
 * Yerleşim B (tasarım §8): düz metin, hemen altında küçük, tek aralıklı, seçilebilir kod satırı
 * (kutunun kendi metin renginde; ayrımı yalnızca yazı tipi ve boyut sağlar) ve en altta katlı "Ayrıntı"
 * (varsa teknik ayrıntı). Kod satırı ("Hata kodu: X") yalnızca hata sınıfında vardır; yönlendirmede
 * DOM'da yoktur (spec §7). Renkli kutu her zaman eşli zemin + metin rengiyle; `text-ink-2` renkli
 * zeminde kullanılmaz.
 */
export function HataKutusu({
  kod,
  metin,
  tur,
  sinif,
  teknik = null,
}: {
  kod: string;
  metin: string;
  tur: HataTuru;
  /** Kodun sınıfı (`hataGosterimi`, `HATA_TABLOSU`). */
  sinif: HataSinifi;
  /** Ham teknik ayrıntı (ör. İngilizce serde iletisi); varsa katlı "Ayrıntı" bölümü. */
  teknik?: string | null;
}) {
  const m = useMetinler().hataKutusu;
  return (
    <div
      role={tur === 'hata' ? 'alert' : 'status'}
      data-testid="hata-kutusu"
      className={`rounded-[14px] px-4 py-3 text-[15px] ${RENKLER[tur]}`}
    >
      <p className="m-0">{metin}</p>
      {sinif === 'hata' && (
        <code data-testid="hata-kodu" className="mt-1 block select-text font-mono text-xs">
          {m.hataKodu(kod)}
        </code>
      )}
      {teknik && (
        <details data-testid="hata-ayrinti" className="mt-2 text-xs">
          <summary className="cursor-pointer">{m.ayrinti}</summary>
          <p data-testid="hata-teknik" className="m-0 mt-1 select-text break-words">
            {teknik}
          </p>
        </details>
      )}
    </div>
  );
}
