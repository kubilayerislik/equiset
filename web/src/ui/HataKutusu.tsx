import { useMetinler } from '../metin/baglam';

export type HataTuru = 'hata' | 'uyari' | 'bilgi';

const RENKLER: Record<HataTuru, string> = {
  hata: 'bg-danger-bg text-danger',
  uyari: 'bg-warning-bg text-warning',
  bilgi: 'bg-info-bg text-info',
};

/**
 * Yerleşim B (tasarım §8): düz Türkçe metin, hemen altında küçük, tek aralıklı, seçilebilir kod
 * (kutunun kendi metin renginde; ayrımı yalnızca yazı tipi ve boyut sağlar) ve en altta katlı "Ayrıntı"
 * (varsa teknik ayrıntı). Renkli kutu her zaman eşli zemin + metin rengiyle; `text-ink-2` renkli zeminde kullanılmaz.
 */
export function HataKutusu({
  kod,
  metin,
  tur,
  teknik = null,
}: {
  kod: string;
  metin: string;
  tur: HataTuru;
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
      <code data-testid="hata-kodu" className="mt-1 block select-text font-mono text-xs">
        {kod}
      </code>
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
