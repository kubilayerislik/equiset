// Dil seçimi (v040 istekleri §1; spec §2.2). Kayıtlı geçerli seçim varsa o; yoksa, geçersizse ya da
// depolama okunamıyorsa tarayıcı dili. Depolamaya her erişim try/catch içindedir (tema.ts gibi):
// dil seçimi sayfanın açılmasını hiçbir zaman engellemez.
import type { Dil } from './tipler.ts';

export const DIL_ANAHTARI = 'equiset.dil';

/**
 * Dil tablosu (Görev 19c; proje sahibi, 30 Aralık 2026): arayüzün dilleri, sırayla, kodu ve kendi
 * dilindeki adıyla. Ad arayüzün diline bağlı değildir: ayarlar panelindeki dil listesi bu adları
 * gösterir, okuyan kendi dilini bulur. `Dil` tipi bu tablodan çıkar (`tipler.ts`). Yeni bir dil:
 * buraya bir satır ve o dilin metin kümesi (`<kod>.ts`; `baglam.tsx`'teki `METINLER`'e eklenir,
 * eksikse `tsc` durur). Görünür yazı denetimi (`gorunur-yazi.test.ts`) dil adlarını buradan tanır.
 */
export const DILLER = [
  { kod: 'tr', ad: 'Türkçe' },
  { kod: 'en', ad: 'English' },
] as const;

function dilMi(x: unknown): x is Dil {
  return DILLER.some((d) => d.kod === x);
}

/**
 * Tarayıcının dil listesinde birincil alt etiketi `tr` ya da `en` olan ilk dil; ikisi de yoksa
 * İngilizce (Türkçe bilmeyen kullanıcı için anlaşılır olan).
 */
export function tarayiciDili(diller: readonly string[]): Dil {
  for (const d of diller) {
    const birincil = d.toLowerCase().split('-')[0];
    if (dilMi(birincil)) return birincil;
  }
  return 'en';
}

/** Kayıtlı geçerli seçim; yoksa, geçersizse ya da okunamıyorsa tarayıcı dili. */
export function dilOku(depo: Pick<Storage, 'getItem'> | null, diller: readonly string[]): Dil {
  let kayit: string | null = null;
  try {
    kayit = depo?.getItem(DIL_ANAHTARI) ?? null;
  } catch {
    kayit = null;
  }
  return dilMi(kayit) ? kayit : tarayiciDili(diller);
}

/** Seçimi kaydeder; depolama yoksa ya da yazılamıyorsa seçim yalnız bu oturumda geçerli kalır. */
export function dilYaz(depo: Pick<Storage, 'setItem'> | null, d: Dil): void {
  try {
    depo?.setItem(DIL_ANAHTARI, d);
  } catch {
    // Safari özel pencere, kota, engelli depolama: yut.
  }
}

/** Tarayıcının dil listesi (`navigator.languages`, yoksa `navigator.language`). */
export function tarayiciDilleri(): readonly string[] {
  try {
    if (navigator.languages && navigator.languages.length > 0) return navigator.languages;
    return navigator.language ? [navigator.language] : [];
  } catch {
    return [];
  }
}
