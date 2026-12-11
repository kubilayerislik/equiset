export type HataTuru = 'hata' | 'uyari' | 'bilgi';

const RENKLER: Record<HataTuru, string> = {
  hata: 'bg-danger-bg text-danger',
  uyari: 'bg-warning-bg text-warning',
  bilgi: 'bg-info-bg text-info',
};

/**
 * Yerleşim B (tasarım §8): düz Türkçe metin ve hemen altında küçük, gri, tek aralıklı,
 * seçilebilir kod. Renkli kutu her zaman eşli zemin + metin rengiyle.
 */
export function HataKutusu({ kod, metin, tur }: { kod: string; metin: string; tur: HataTuru }) {
  return (
    <div
      role={tur === 'hata' ? 'alert' : 'status'}
      data-testid="hata-kutusu"
      className={`rounded-[14px] px-4 py-3 text-[15px] ${RENKLER[tur]}`}
    >
      <p className="m-0">{metin}</p>
      <code className="mt-1 block select-text font-mono text-xs text-ink-2">{kod}</code>
    </div>
  );
}
