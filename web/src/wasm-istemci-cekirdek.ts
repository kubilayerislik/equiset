// WasmIstemcisi çekirdeği: Vite'a özgü içe aktarma yoktur (yalnız tip içe aktarımları),
// böylece sahte bir kanal ile Node'un yerleşik test koşucusunda sınanabilir.
import type { InspectResult } from './generated/wasm-pkg/equiset_wasm';
import type { Istek, Yanit } from './protocol';

export type WasmIstemciHatasi = { kod: string; ayrinti: string };

/** İstemcinin kendisinin ürettiği hata kodları (wasm kodlarına ek olarak). */
export const ISTEMCI_HATA_KODLARI = {
  /** Worker oluşturulamadı (yapıcı istisna attı). */
  WORKER_ACILAMADI: 'WORKER_ACILAMADI',
  /** Worker'da `error` ya da `messageerror` olayı (başlatmada ya da sonra). */
  WORKER_HATASI: 'WORKER_HATASI',
  /** Worker süresi içinde `hazir` göndermedi. */
  BASLATMA_ZAMAN_ASIMI: 'BASLATMA_ZAMAN_ASIMI',
  /** İstemci daha önce çöktü; yeni istek gönderilmez. */
  ISTEMCI_KAPALI: 'ISTEMCI_KAPALI',
  /** `postMessage` istisna attı (ör. ayrılmış ArrayBuffer → DataCloneError). */
  ILETI_GONDERILEMEDI: 'ILETI_GONDERILEMEDI',
} as const;

export const BASLATMA_ZAMAN_ASIMI_MS = 10_000;

/** Worker'ın istemciye görünen yüzü; gerçek Worker wasm-client.ts'te bağlanır. */
export interface IsciKanali {
  gonder(m: Istek, aktar: Transferable[]): void;
  kapat(): void;
  /** Dinleyicileri kurar; yeniden çağrılırsa öncekilerin yerine geçer. */
  dinle(d: { ileti(y: Yanit): void; hata(ayrinti: string): void }): void;
}

export type KanalAcici = () => { kanal: IsciKanali; wasm: ArrayBuffer };

type Bekleyen = {
  coz: (v: InspectResult | Uint8Array) => void;
  reddet: (h: WasmIstemciHatasi) => void;
};

let varsayilanAcici: KanalAcici | null = null;

/** wasm-client.ts gerçek Blob Worker açıcısını burada kaydeder. */
export function varsayilanKanalAciciniAyarla(ac: KanalAcici): void {
  varsayilanAcici = ac;
}

export function hataMetni(h: unknown): string {
  return h instanceof Error ? `${h.name}: ${h.message}` : String(h);
}

function cspIhlaliKaydet(yonerge: string, engellenen: string): void {
  (globalThis as { window?: Window }).window?.__cspIhlalleri?.push({ yonerge, engellenen });
}

export class WasmIstemcisi {
  readonly surum: string;
  private readonly kanal: IsciKanali;
  private sonrakiId = 1;
  private readonly bekleyenler = new Map<number, Bekleyen>();
  private kapanmaNedeni: WasmIstemciHatasi | null = null;
  private kapanmaDinleyicileri: ((neden: WasmIstemciHatasi) => void)[] = [];

  private constructor(kanal: IsciKanali, surum: string) {
    this.kanal = kanal;
    this.surum = surum;
    kanal.dinle({
      ileti: (y) => this.yanitIsle(y),
      hata: (ayrinti) => this.coktu(ayrinti),
    });
  }

  /**
   * Worker'ı açar, WASM baytlarını transfer eder, 'hazir'ı bekler.
   * Başarısızlıkta Worker kapatılır ve `WasmIstemciHatasi` ile reddedilir.
   */
  static baslat(
    ac: KanalAcici | null = varsayilanAcici,
    zamanAsimiMs: number = BASLATMA_ZAMAN_ASIMI_MS,
  ): Promise<WasmIstemcisi> {
    return new Promise((coz, reddet) => {
      let acilan: { kanal: IsciKanali; wasm: ArrayBuffer };
      try {
        if (!ac) throw new Error('Worker açıcısı kayıtlı değil');
        acilan = ac();
      } catch (h) {
        reddet({ kod: ISTEMCI_HATA_KODLARI.WORKER_ACILAMADI, ayrinti: hataMetni(h) } satisfies WasmIstemciHatasi);
        return;
      }
      const { kanal, wasm } = acilan;
      let bitti = false;
      const basarisiz = (h: WasmIstemciHatasi) => {
        if (bitti) return;
        bitti = true;
        clearTimeout(sayac);
        kanal.kapat();
        reddet(h);
      };
      const sayac = setTimeout(
        () =>
          basarisiz({
            kod: ISTEMCI_HATA_KODLARI.BASLATMA_ZAMAN_ASIMI,
            ayrinti: `Worker ${zamanAsimiMs} ms içinde hazır olmadı`,
          }),
        zamanAsimiMs,
      );
      kanal.dinle({
        ileti: (y) => {
          if (y.tur === 'cspIhlali') {
            cspIhlaliKaydet(y.yonerge, y.engellenen);
            return;
          }
          if (bitti) return;
          if (y.tur === 'hazir') {
            bitti = true;
            clearTimeout(sayac);
            coz(new WasmIstemcisi(kanal, y.surum));
          } else if (y.tur === 'hata') {
            basarisiz({ kod: y.kod, ayrinti: y.ayrinti });
          }
        },
        hata: (ayrinti) => basarisiz({ kod: ISTEMCI_HATA_KODLARI.WORKER_HATASI, ayrinti }),
      });
      try {
        kanal.gonder({ tur: 'baslat', wasm }, [wasm]);
      } catch (h) {
        basarisiz({ kod: ISTEMCI_HATA_KODLARI.ILETI_GONDERILEMEDI, ayrinti: hataMetni(h) });
      }
    });
  }

  /** Çöktükten sonra true; yeni istekler hemen ISTEMCI_KAPALI ile reddedilir. */
  get kapali(): boolean {
    return this.kapanmaNedeni !== null;
  }

  /**
   * İstemci el sıkışmadan sonra çökünce bir kez çağrılır (arayüz durumu güncellesin diye).
   * Zaten kapalıysa hemen çağrılır. Dinleyiciyi kaldıran bir işlev döner.
   */
  onKapandi(dinleyici: (neden: WasmIstemciHatasi) => void): () => void {
    if (this.kapanmaNedeni) {
      dinleyici(this.kapanmaNedeni);
      return () => {};
    }
    this.kapanmaDinleyicileri.push(dinleyici);
    return () => {
      this.kapanmaDinleyicileri = this.kapanmaDinleyicileri.filter((d) => d !== dinleyici);
    };
  }

  incele(dosya: ArrayBuffer): Promise<InspectResult> {
    return this.istekGonder((id) => ({ tur: 'incele', id, dosya }), [dosya]) as Promise<InspectResult>;
  }

  disaAktar(dosya: ArrayBuffer, dosyaAdi: string, olusturma: number): Promise<Uint8Array> {
    return this.istekGonder(
      (id) => ({ tur: 'disaAktar', id, dosya, dosyaAdi, olusturma }),
      [dosya],
    ) as Promise<Uint8Array>;
  }

  private istekGonder(kur: (id: number) => Istek, aktar: Transferable[]): Promise<InspectResult | Uint8Array> {
    if (this.kapanmaNedeni) {
      const { kod, ayrinti } = this.kapanmaNedeni;
      return Promise.reject({
        kod: ISTEMCI_HATA_KODLARI.ISTEMCI_KAPALI,
        ayrinti: `Worker kullanılamaz (${kod}): ${ayrinti}`,
      } satisfies WasmIstemciHatasi);
    }
    const id = this.sonrakiId++;
    return new Promise((coz, reddet) => {
      this.bekleyenler.set(id, { coz, reddet });
      try {
        this.kanal.gonder(kur(id), aktar);
      } catch (h) {
        this.bekleyenler.delete(id);
        reddet({ kod: ISTEMCI_HATA_KODLARI.ILETI_GONDERILEMEDI, ayrinti: hataMetni(h) });
      }
    });
  }

  /** Worker çöktü: bekleyen her istek reddedilir, Worker kapatılır, istemci kullanılamaz olur. */
  private coktu(ayrinti: string): void {
    if (this.kapanmaNedeni) return;
    const neden: WasmIstemciHatasi = { kod: ISTEMCI_HATA_KODLARI.WORKER_HATASI, ayrinti };
    this.kapanmaNedeni = neden;
    const bekleyenler = [...this.bekleyenler.values()];
    this.bekleyenler.clear();
    this.kanal.kapat();
    for (const b of bekleyenler) b.reddet(neden);
    const dinleyiciler = this.kapanmaDinleyicileri;
    this.kapanmaDinleyicileri = [];
    for (const d of dinleyiciler) d(neden);
  }

  private yanitIsle(y: Yanit): void {
    switch (y.tur) {
      case 'cspIhlali':
        cspIhlaliKaydet(y.yonerge, y.engellenen);
        return;
      case 'sonuc': {
        const b = this.bekleyenler.get(y.id);
        this.bekleyenler.delete(y.id);
        b?.coz(y.veri);
        return;
      }
      case 'hata': {
        if (y.id === null) return;
        const b = this.bekleyenler.get(y.id);
        this.bekleyenler.delete(y.id);
        b?.reddet({ kod: y.kod, ayrinti: y.ayrinti });
        return;
      }
      case 'hazir':
        return;
    }
  }
}
