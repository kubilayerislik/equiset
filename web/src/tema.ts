// Tema seçimi (tasarım §7.2): açık ya da koyu; "Otomatik" yok. Kayıtlı seçim yoksa ya da
// okunamıyorsa sistem ayarı (`prefers-color-scheme`) kullanılır. Depolamaya her erişim
// try/catch içindedir: tema sayfanın çalışmasını hiçbir zaman engellemez.
//
// Aynı kuralın küçük bir kopyası `web/index.html`'deki satır içi betikte React'ten önce
// çalışır (ilk boyamada yanlış tema yanıp sönmesin diye). Biri değişirse öbürü de değişmeli.

export type Tema = "acik" | "koyu";

export const TEMA_ANAHTARI = "equiset-tema";

function temaMi(x: unknown): x is Tema {
  return x === "acik" || x === "koyu";
}

/** Kayıtlı geçerli seçim; yoksa, geçersizse ya da okunamıyorsa sistem ayarı. */
export function temaOku(depo: Pick<Storage, "getItem"> | null, sistemKoyu: boolean): Tema {
  let kayit: string | null = null;
  try {
    kayit = depo?.getItem(TEMA_ANAHTARI) ?? null;
  } catch {
    kayit = null;
  }
  if (temaMi(kayit)) return kayit;
  return sistemKoyu ? "koyu" : "acik";
}

/** Seçimi kaydeder; depolama yoksa ya da yazılamıyorsa seçim yalnız bu oturumda geçerli kalır. */
export function temaYaz(depo: Pick<Storage, "setItem"> | null, t: Tema): void {
  try {
    depo?.setItem(TEMA_ANAHTARI, t);
  } catch {
    // Safari özel pencere, kota, engelli depolama: yut.
  }
}

/** `<html data-tema>`'yı ayarlar (koyu tema değişkenleri `:root[data-tema="koyu"]`'da). */
export function temaUygula(t: Tema, kok: HTMLElement = document.documentElement): void {
  kok.setAttribute("data-tema", t);
}

/** Tarayıcıda depolama; `localStorage` erişimi bile istisna atabilir. */
export function tarayiciDeposu(): Storage | null {
  try {
    return window.localStorage;
  } catch {
    return null;
  }
}

export function sistemKoyuMu(): boolean {
  try {
    return window.matchMedia("(prefers-color-scheme: dark)").matches;
  } catch {
    return false;
  }
}
