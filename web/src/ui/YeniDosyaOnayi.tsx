// İndirilmemiş sonuç varken yeni dosyaya geçme onayı (tasarım §5.5). Sonuç ekranındaki "Yeni
// dosyayla başla" ve Dosya ekranındaki dosya değiştirme (Başka dosya, bırakma, sayfa ya da başlık
// satırı) aynı soruyu sorar (`yeniDosyaSorusu`).

const IKINCIL_DUGME = 'rounded-full bg-surface-2 px-[22px] py-[11px] font-medium text-ink';

/** Açılınca odak "Vazgeç"tedir; odağı geri vermek çağıranın işidir. */
export function YeniDosyaOnayi({
  soru,
  onVazgec,
  onGec,
  className = '',
}: {
  soru: string;
  onVazgec: () => void;
  onGec: () => void;
  className?: string;
}) {
  return (
    <div
      data-testid="yeni-dosya-onayi"
      role="alertdialog"
      aria-label="Yeni dosyaya geç"
      className={`rounded-[14px] bg-warning-bg px-4 py-3 text-[15px] text-warning ${className}`}
    >
      <p className="m-0">{soru}</p>
      <div className="mt-3 flex flex-wrap gap-3">
        <button type="button" autoFocus className={IKINCIL_DUGME} onClick={onVazgec}>
          Vazgeç
        </button>
        <button type="button" className={IKINCIL_DUGME} onClick={onGec}>
          Yeni dosyaya geç
        </button>
      </div>
    </div>
  );
}
