// Adım geçmişi (tasarım §5.0): geçmiş her zaman adım sırasını izler. İleri gitmek kayıt ekler,
// geri gitmek geçmişte geri sarar (kayıt eklemez); Oluşturuluyor → Sonuç yer değiştirir.
// `AdimGecmisi` tarayıcıya dokunmaz, komut üretir; `tarayiciGecmisiKur` komutları uygular.
import type { Adim } from "./durum.ts";

export type GecmisKomutu =
  | { tur: "push"; adim: Adim; konum: number }
  | { tur: "replace"; adim: Adim; konum: number }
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
      this.uygula({ tur: "replace", adim: n, konum: this.konum });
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
    this.uygula({ tur: "push", adim: n, konum: this.konum });
  }

  /**
   * Geçerli kayıt açılamayan bir adımı gösteriyor (elle yazılan adres ya da tarayıcı
   * ileri): izin verilen `hedef`e yönlendirir. Önceki kayıt zaten `hedef` ise oraya geri
   * sarar (`go(-1)`; geçmişte yinelenen kayıt kalmaz, açılamayan kayıt ileride kalır);
   * değilse geçerli kaydın yerine `hedef` yazılır.
   */
  yonlendir(hedef: Adim): void {
    if (this.konum > 0 && this.yigin[this.konum - 1] === hedef) {
      this.konum -= 1;
      this.uygula({ tur: "go", delta: -1 });
      return;
    }
    this.git(hedef, true);
  }

  /** Ekrandaki Geri: bir önceki kayda geri sarar. */
  geri(): void {
    if (this.konum === 0) return;
    this.konum -= 1;
    this.uygula({ tur: "go", delta: -1 });
  }

  /**
   * Tarayıcı adresi `#adim-n` oldu (geri/ileri ya da elle yazılan adres). Komut üretmez.
   * `konum`: kaydın `history.state`'teki yığın dizini (bağlayıcı her push/replace'te yazar);
   * kendi `go` komutumuzun olayında konum zaten doğrudur. Dizin yoksa (elle yazılan adres)
   * tarayıcı yeni kayıt eklemiştir: geçerli kaydın ardına eklenir, ilerideki kayıtlar atılır.
   */
  hashDegisti(n: Adim, konum: number | null = null): void {
    if (konum !== null && Number.isInteger(konum) && konum >= 0 && konum <= this.yigin.length) {
      this.yigin = [...this.yigin.slice(0, konum), n, ...this.yigin.slice(konum + 1)];
      this.konum = konum;
      return;
    }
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

/** Bağlayıcının `history.state`'e yazdığı kayıt. */
export type GecmisKaydi = { equisetAdim: Adim; konum: number };

/** `history.state`'ten yığın dizini; başka biçimde ya da yoksa `null`. */
export function kayitKonumu(state: unknown): number | null {
  if (typeof state !== "object" || state === null) return null;
  const k = (state as Partial<GecmisKaydi>).konum;
  return typeof k === "number" && Number.isInteger(k) && k >= 0 ? k : null;
}

/**
 * Tarayıcı bağlayıcısı: geçerli kaydı `#adim-1` yapar, komutları `history`'ye uygular (her
 * kayda yığın dizinini `history.state` olarak yazar) ve tarayıcının geri/ileri olaylarını
 * `hashDegisti`'ye iletir. `bildir` adres bir adıma değişince çağrılır (izin denetimi ve
 * yönlendirme çağıranındır).
 */
export function tarayiciGecmisiKur(
  bildir: (n: Adim) => void,
  w: Window = window,
): { gecmis: AdimGecmisi; birak: () => void } {
  const kayit = (adim: Adim, konum: number): GecmisKaydi => ({ equisetAdim: adim, konum });
  const gecmis = new AdimGecmisi((k) => {
    if (k.tur === "push") w.history.pushState(kayit(k.adim, k.konum), "", adres(k.adim));
    else if (k.tur === "replace") w.history.replaceState(kayit(k.adim, k.konum), "", adres(k.adim));
    else w.history.go(k.delta);
  });
  w.history.replaceState(kayit(1, 0), "", adres(1));
  const dinle = () => {
    const n = hashAdim(w.location.hash);
    if (n === null) return;
    const konum = kayitKonumu(w.history.state);
    gecmis.hashDegisti(n, konum);
    // Elle yazılan adresin kaydı da dizin taşısın (sonraki geri/ileri kesin konumlansın).
    if (konum === null) w.history.replaceState(kayit(n, gecmis.konum), "", adres(n));
    bildir(n);
  };
  w.addEventListener("popstate", dinle);
  return { gecmis, birak: () => w.removeEventListener("popstate", dinle) };
}
