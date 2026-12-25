import { useDil, useMetinler } from '../metin/baglam';
import { DIL_ADLARI } from '../metin/dil';
import type { Dil } from '../metin/tipler';
import { Bolumlu } from './Bolumlu';

const DILLER: Dil[] = ['tr', 'en'];

/**
 * İki parçalı dil düğmesi (tema düğmesinin yanında). Her dil kendi dilinde yazılır ("Türkçe",
 * "English"); arayüz hangi dilde olursa olsun okuyan kendi dilini bulur.
 */
export function DilDugmesi() {
  const [dil, setDil] = useDil();
  const m = useMetinler();
  return (
    <Bolumlu
      etiket={m.kabuk.dil}
      kucuk
      deger={dil}
      onSec={setDil}
      secenekler={DILLER.map((d) => ({
        deger: d,
        dil: d,
        // Yükseklik tema düğmesinin simgeleriyle aynı (16 px satır). Metin seçili olmayan parçada da
        // `ink` renginde: küçük bölümlü düğmenin `ink-2`'si `surface-2` üstünde 13 px metne yetmez
        // (4,15:1 < 4,5:1; kontrast.spec). Seçili parça zemin, gölge ve kalın yazıyla ayrılır.
        icerik: <span className="block text-[13px] leading-4 text-ink">{DIL_ADLARI[d]}</span>,
      }))}
    />
  );
}
