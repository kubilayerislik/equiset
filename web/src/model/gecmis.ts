// Adım geçmişi (tasarım §5.0): geçmiş her zaman adım sırasını izler. İleri gitmek kayıt ekler,
// geri gitmek geçmişte geri sarar (kayıt eklemez); Oluşturuluyor → Sonuç yer değiştirir.
// `AdimGecmisi` tarayıcıya dokunmaz, komut üretir; `tarayiciGecmisiKur` komutları uygular.
import type { Adim } from "./durum.ts";

export type GecmisKomutu =
  | { tur: "push"; adim: Adim }
  | { tur: "replace"; adim: Adim }
  | { tur: "go"; delta: number };

export class AdimGecmisi {
  /** Bu sekmede uygulamanın geçmiş kayıtları (ilki Dosya). */
  yigin: Adim[];
  /** `yigin` içindeki geçerli kayıt. */
  konum: number;
  private readonly uygula: (k: GecmisKomutu) => void;

  constructor(uygula: (k: GecmisKomutu) => void, baslangic: Adim = 1) {
    this.uygula = uygula;
    this.yigin = [baslangic];
    this.konum = 0;
  }

  get adim(): Adim {
    return this.yigin[this.konum];
  }

  /**
   * `n` adımına geçer. `degistir`: geçerli kaydın yerine (Oluşturuluyor → Sonuç, yönlendirme).
   * Geride kalmış bir adıma gitmek geçmişte geri sarar.
   */
  git(n: Adim, degistir = false): void {
    if (degistir) {
      this.yigin = [...this.yigin.slice(0, this.konum), n, ...this.yigin.slice(this.konum + 1)];
      this.uygula({ tur: "replace", adim: n });
      return;
    }
    if (n === this.adim) return;
    if (n < this.adim && this.konum > 0) {
      const j = this.yigin.lastIndexOf(n, this.konum - 1);
      if (j >= 0) {
        const delta = j - this.konum;
        this.konum = j;
        this.uygula({ tur: "go", delta });
        return;
      }
    }
    this.yigin = [...this.yigin.slice(0, this.konum + 1), n];
    this.konum += 1;
    this.uygula({ tur: "push", adim: n });
  }

  /** Ekrandaki Geri: bir önceki kayda geri sarar. */
  geri(): void {
    if (this.konum === 0) return;
    this.konum -= 1;
    this.uygula({ tur: "go", delta: -1 });
  }

  /**
   * Tarayıcı adresi `#adim-n` oldu (geri/ileri ya da elle yazılan adres). Komut üretmez.
   * Kendi `go` komutumuzun olayında konum zaten doğrudur.
   */
  hashDegisti(n: Adim): void {
    if (this.adim === n) return;
    if (this.yigin[this.konum - 1] === n) {
      this.konum -= 1;
      return;
    }
    if (this.yigin[this.konum + 1] === n) {
      this.konum += 1;
      return;
    }
    let enYakin = -1;
    this.yigin.forEach((a, i) => {
      if (a === n && (enYakin < 0 || Math.abs(i - this.konum) < Math.abs(enYakin - this.konum)))
        enYakin = i;
    });
    if (enYakin >= 0) {
      this.konum = enYakin;
      return;
    }
    // Elle yazılan adres: tarayıcı yeni kayıt ekledi.
    this.yigin = [...this.yigin.slice(0, this.konum + 1), n];
    this.konum += 1;
  }
}

/** `#adim-N` → N; başka adresler `null`. */
export function hashAdim(hash: string): Adim | null {
  const m = /^#adim-([1-5])$/.exec(hash);
  return m ? (Number(m[1]) as Adim) : null;
}

const adres = (n: Adim): string => `#adim-${n}`;

/**
 * Tarayıcı bağlayıcısı: geçerli kaydı `#adim-1` yapar, komutları `history`'ye uygular ve
 * tarayıcının geri/ileri olaylarını `hashDegisti`'ye iletir. `bildir` adres bir adıma
 * değişince çağrılır (izin denetimi ve yönlendirme çağıranındır).
 */
export function tarayiciGecmisiKur(
  bildir: (n: Adim) => void,
  w: Window = window,
): { gecmis: AdimGecmisi; birak: () => void } {
  const gecmis = new AdimGecmisi((k) => {
    if (k.tur === "push") w.history.pushState(null, "", adres(k.adim));
    else if (k.tur === "replace") w.history.replaceState(null, "", adres(k.adim));
    else w.history.go(k.delta);
  });
  w.history.replaceState(null, "", adres(1));
  const dinle = () => {
    const n = hashAdim(w.location.hash);
    if (n === null) return;
    gecmis.hashDegisti(n);
    bildir(n);
  };
  w.addEventListener("popstate", dinle);
  return { gecmis, birak: () => w.removeEventListener("popstate", dinle) };
}
