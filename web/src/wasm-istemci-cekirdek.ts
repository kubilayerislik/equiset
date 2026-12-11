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
  /** Bir atama çalışırken yeni atama komutu verildi (Görev 3). */
  IS_SURUYOR: 'IS_SURUYOR',
  /** Çalışan iş kullanıcı tarafından iptal edildi (Görev 3). */
  IPTAL_EDILDI: 'IPTAL_EDILDI',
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

type Kuyrukta = {
  kur: (id: number) => Istek;
  aktar: Transferable[];
  coz: (v: InspectResult | Uint8Array) => void;
  reddet: (h: WasmIstemciHatasi) => void;
};

export type IstemciDurumu = 'baslatiliyor' | 'hazir' | 'kapali';

export class WasmIstemcisi {
  /** Worker `hazir` dediğinde sürümle çözülür; başlatma hatasında reddedilir. */
  readonly hazir: Promise<string>;
  private surumMetni = '';
  private durumDegeri: IstemciDurumu = 'baslatiliyor';
  private readonly kanal: IsciKanali;
  private sonrakiId = 1;
  private readonly bekleyenler = new Map<number, Bekleyen>();
  private bekleyenKuyruk: Kuyrukta[] = [];
  private baslatmaNedeni: WasmIstemciHatasi | null = null;
  private kapanmaNedeni: WasmIstemciHatasi | null = null;
  private kapanmaDinleyicileri: ((neden: WasmIstemciHatasi) => void)[] = [];
  private hazirCoz!: (surum: string) => void;
  private hazirReddet!: (h: WasmIstemciHatasi) => void;
  private sayac: ReturnType<typeof setTimeout> | undefined;

  private constructor(kanal: IsciKanali, wasm: ArrayBuffer, zamanAsimiMs: number) {
    this.kanal = kanal;
    this.hazir = new Promise((coz, reddet) => {
      this.hazirCoz = coz;
      this.hazirReddet = reddet;
    });
    // Kimse beklemese bile yakalanmamış ret olmasın.
    this.hazir.catch(() => {});
    this.sayac = setTimeout(
      () =>
        this.coktu({
          kod: ISTEMCI_HATA_KODLARI.BASLATMA_ZAMAN_ASIMI,
          ayrinti: `Worker ${zamanAsimiMs} ms içinde hazır olmadı`,
        }),
      zamanAsimiMs,
    );
    kanal.dinle({
      ileti: (y) => this.yanitIsle(y),
      hata: (ayrinti) => this.coktu({ kod: ISTEMCI_HATA_KODLARI.WORKER_HATASI, ayrinti }),
    });
    try {
      kanal.gonder({ tur: 'baslat', wasm }, [wasm]);
    } catch (h) {
      this.coktu({ kod: ISTEMCI_HATA_KODLARI.ILETI_GONDERILEMEDI, ayrinti: hataMetni(h) });
    }
  }

  /** Worker'ı açar ve hemen döner; hazır olma `hazir` sözüyle izlenir. */
  static olustur(
    ac: KanalAcici | null = varsayilanAcici,
    zamanAsimiMs: number = BASLATMA_ZAMAN_ASIMI_MS,
  ): WasmIstemcisi {
    let acilan: { kanal: IsciKanali; wasm: ArrayBuffer };
    try {
      if (!ac) throw new Error('Worker açıcısı kayıtlı değil');
      acilan = ac();
    } catch (h) {
      return WasmIstemcisi.basarisiz({ kod: ISTEMCI_HATA_KODLARI.WORKER_ACILAMADI, ayrinti: hataMetni(h) });
    }
    return new WasmIstemcisi(acilan.kanal, acilan.wasm, zamanAsimiMs);
  }

  /** Worker hiç açılamadıysa: baştan kapalı, başlatma hatalı istemci. */
  private static basarisiz(neden: WasmIstemciHatasi): WasmIstemcisi {
    const bos: IsciKanali = { gonder() {}, kapat() {}, dinle() {} };
    const i = new WasmIstemcisi(bos, new ArrayBuffer(0), 0x7fffffff);
    i.coktu(neden);
    return i;
  }

  /** Faz 0 sarmalayıcısı: `olustur` + `hazir`ı bekler. */
  static async baslat(
    ac: KanalAcici | null = varsayilanAcici,
    zamanAsimiMs: number = BASLATMA_ZAMAN_ASIMI_MS,
  ): Promise<WasmIstemcisi> {
    const i = WasmIstemcisi.olustur(ac, zamanAsimiMs);
    await i.hazir;
    return i;
  }

  get surum(): string {
    return this.surumMetni;
  }

  get durum(): IstemciDurumu {
    return this.durumDegeri;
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
      if (this.baslatmaNedeni) return Promise.reject(this.baslatmaNedeni);
      const { kod, ayrinti } = this.kapanmaNedeni;
      return Promise.reject({
        kod: ISTEMCI_HATA_KODLARI.ISTEMCI_KAPALI,
        ayrinti: `Worker kullanılamaz (${kod}): ${ayrinti}`,
      } satisfies WasmIstemciHatasi);
    }
    return new Promise((coz, reddet) => {
      if (this.durumDegeri === 'baslatiliyor') {
        this.bekleyenKuyruk.push({ kur, aktar, coz, reddet });
      } else {
        this.dogrudanGonder({ kur, aktar, coz, reddet });
      }
    });
  }

  private dogrudanGonder({ kur, aktar, coz, reddet }: Kuyrukta): void {
    const id = this.sonrakiId++;
    this.bekleyenler.set(id, { coz, reddet });
    try {
      this.kanal.gonder(kur(id), aktar);
    } catch (h) {
      this.bekleyenler.delete(id);
      reddet({ kod: ISTEMCI_HATA_KODLARI.ILETI_GONDERILEMEDI, ayrinti: hataMetni(h) });
    }
  }

  /**
   * Başlatma hatası, zaman aşımı ya da Worker hatası: kuyruktaki ve bekleyen her istek
   * reddedilir, Worker kapatılır, istemci kullanılamaz olur.
   */
  private coktu(neden: WasmIstemciHatasi): void {
    if (this.kapanmaNedeni) return;
    clearTimeout(this.sayac);
    const baslatmadaydi = this.durumDegeri === 'baslatiliyor';
    this.kapanmaNedeni = neden;
    this.durumDegeri = 'kapali';
    this.kanal.kapat();
    if (baslatmadaydi) {
      this.baslatmaNedeni = neden;
      this.hazirReddet(neden);
    }
    const kuyruk = this.bekleyenKuyruk;
    this.bekleyenKuyruk = [];
    for (const k of kuyruk) k.reddet(neden);
    const bekleyenler = [...this.bekleyenler.values()];
    this.bekleyenler.clear();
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
        if (y.id === null) {
          if (this.durumDegeri === 'baslatiliyor') this.coktu({ kod: y.kod, ayrinti: y.ayrinti });
          return;
        }
        const b = this.bekleyenler.get(y.id);
        this.bekleyenler.delete(y.id);
        b?.reddet({ kod: y.kod, ayrinti: y.ayrinti });
        return;
      }
      case 'baslatmaHatasi':
        if (this.durumDegeri === 'baslatiliyor') this.coktu({ kod: y.kod, ayrinti: y.ayrinti });
        return;
      case 'hazir': {
        if (this.durumDegeri !== 'baslatiliyor') return;
        clearTimeout(this.sayac);
        this.durumDegeri = 'hazir';
        this.surumMetni = y.surum;
        this.hazirCoz(y.surum);
        const kuyruk = this.bekleyenKuyruk;
        this.bekleyenKuyruk = [];
        for (const k of kuyruk) this.dogrudanGonder(k);
        return;
      }
    }
  }
}
