// WasmIstemcisi çekirdeği: Vite'a özgü içe aktarma yoktur (yalnız tip içe aktarımları),
// böylece sahte bir kanal ile Node'un yerleşik test koşucusunda sınanabilir.
import type { InspectResult } from './generated/wasm-pkg/equiset_wasm';
import type { Istek, Yanit } from './protocol';

export type WasmIstemciHatasi = { kod: string; ayrinti: string };

/** İstemcinin kendisinin ürettiği hata kodları (wasm kodlarına ek olarak). */
export const ISTEMCI_HATA_KODLARI = {
  /** Worker oluşturulamadı (yapıcı istisna attı). */
  WORKER_ACILAMADI: 'WORKER_ACILAMADI',
  /** Worker'da `error` ya da `messageerror` olayı ya da WASM tuzağı (`isciBozuldu`). */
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
  coz: (v: never) => void;
  reddet: (h: WasmIstemciHatasi) => void;
  ilerleme?: (p: AtamaIlerlemesi) => void;
};

export type AtamaIlerlemesi = { cekim: number; enIyiM: number | null; kabul: boolean };

/**
 * Atama sonucu; üç metin alanı çekirdeğin `serde_json` çıktısıdır ve burada ayrıştırılmaz
 * (çağıran ayrıştırır).
 */
export type AtamaSonucu = {
  /** Sonuç çalışma kitabı. */
  xlsx: Uint8Array;
  /** JSON metni: `BalanceReport` (tipler/cekirdek/BalanceReport.ts). */
  rapor: string;
  /** JSON metni: `Uyari[]` (tipler/cekirdek/Uyari.ts). */
  uyarilar: string;
  /** JSON metni: `KriterOzeti` (tipler/cekirdek/KriterOzeti.ts). */
  kriter: string;
};

let varsayilanAcici: KanalAcici | null = null;

/** wasm-client.ts gerçek Blob Worker açıcısını burada kaydeder. */
export function varsayilanKanalAciciniAyarla(ac: KanalAcici): void {
  varsayilanAcici = ac;
}

export function hataMetni(h: unknown): string {
  return h instanceof Error ? `${h.name}: ${h.message}` : String(h);
}

/**
 * Worker'da yakalanan istisnanın yanıtı. Çekirdeğin tipli hatası (`{ kod: string, ayrinti }`)
 * olağan `hata` yanıtıdır. Başka her istisna (ör. WASM tuzağında `RuntimeError`) WASM
 * örneğinin bozulmuş olabileceği anlamına gelir: `isciBozuldu` döner ve Worker kapanır.
 */
export function isciHataYaniti(id: number | null, h: unknown): Yanit {
  if (h && typeof h === 'object' && 'kod' in h && typeof (h as { kod: unknown }).kod === 'string') {
    const { kod, ayrinti } = h as { kod: string; ayrinti?: unknown };
    return { tur: 'hata', id, kod, ayrinti: String(ayrinti ?? '') };
  }
  return { tur: 'isciBozuldu', ayrinti: hataMetni(h) };
}

function cspIhlaliKaydet(yonerge: string, engellenen: string): void {
  (globalThis as { window?: Window }).window?.__cspIhlalleri?.push({ yonerge, engellenen });
}

type Kuyrukta = {
  kur: (id: number) => Istek;
  aktar: Transferable[];
  coz: (v: never) => void;
  reddet: (h: WasmIstemciHatasi) => void;
  ilerleme?: (p: AtamaIlerlemesi) => void;
  /** Kimlik atandığında (kuyruktan çıkınca) çağrılır. */
  idAta?: (id: number) => void;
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
  /** Çalışan (ya da hazır öncesi kuyruktaki) tek atama. */
  private atama: { id: number | null; kuyruk: Kuyrukta } | null = null;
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

  analiz(dosya: ArrayBuffer, sayfa: string, baslikSatiri: number): Promise<string> {
    return this.istekGonder(
      (id) => ({ tur: 'analiz', id, dosya, sayfa, baslikSatiri }),
      [dosya],
    ) as Promise<string>;
  }

  get atamaSuruyor(): boolean {
    return this.atama !== null;
  }

  atamaBaslat(
    dosya: ArrayBuffer,
    yapilandirma: string,
    ilerleme: (p: AtamaIlerlemesi) => void,
  ): Promise<AtamaSonucu> {
    if (this.atama) {
      return Promise.reject({
        kod: ISTEMCI_HATA_KODLARI.IS_SURUYOR,
        ayrinti: 'Bir atama zaten çalışıyor',
      } satisfies WasmIstemciHatasi);
    }
    const s = this.istekGonder(
      (id) => ({ tur: 'atamaBaslat', id, dosya, yapilandirma }),
      [dosya],
      ilerleme,
    ) as Promise<AtamaSonucu>;
    return s;
  }

  /** Çalışan atamayı iptal eder; iş yoksa hiçbir şey yapmaz. */
  iptal(): void {
    const a = this.atama;
    if (!a) return;
    if (a.id === null) {
      // Hazır öncesi kuyrukta: Worker'a hiç gitmedi, doğrudan reddet.
      this.bekleyenKuyruk = this.bekleyenKuyruk.filter((k) => k !== a.kuyruk);
      a.kuyruk.reddet({ kod: ISTEMCI_HATA_KODLARI.IPTAL_EDILDI, ayrinti: 'Atama iptal edildi' });
      return;
    }
    try {
      this.kanal.gonder({ tur: 'iptal', id: a.id }, []);
    } catch (h) {
      this.coktu({ kod: ISTEMCI_HATA_KODLARI.ILETI_GONDERILEMEDI, ayrinti: hataMetni(h) });
    }
  }

  private istekGonder(
    kur: (id: number) => Istek,
    aktar: Transferable[],
    ilerleme?: (p: AtamaIlerlemesi) => void,
  ): Promise<unknown> {
    if (this.kapanmaNedeni) {
      if (this.baslatmaNedeni) return Promise.reject(this.baslatmaNedeni);
      const { kod, ayrinti } = this.kapanmaNedeni;
      return Promise.reject({
        kod: ISTEMCI_HATA_KODLARI.ISTEMCI_KAPALI,
        ayrinti: `Worker kullanılamaz (${kod}): ${ayrinti}`,
      } satisfies WasmIstemciHatasi);
    }
    return new Promise((coz, reddet) => {
      const k: Kuyrukta = { kur, aktar, coz, reddet };
      if (ilerleme) {
        // Atama: söz çözülür/reddedilirken `atama` durumu temizlenir.
        const kayit = { id: null as number | null, kuyruk: k };
        this.atama = kayit;
        const temizle = () => {
          if (this.atama === kayit) this.atama = null;
        };
        k.ilerleme = ilerleme;
        k.idAta = (id) => (kayit.id = id);
        k.coz = (v) => {
          temizle();
          coz(v);
        };
        k.reddet = (h) => {
          temizle();
          reddet(h);
        };
      }
      if (this.durumDegeri === 'baslatiliyor') {
        this.bekleyenKuyruk.push(k);
      } else {
        this.dogrudanGonder(k);
      }
    });
  }

  private dogrudanGonder({ kur, aktar, coz, reddet, ilerleme, idAta }: Kuyrukta): void {
    const id = this.sonrakiId++;
    idAta?.(id);
    this.bekleyenler.set(id, { coz, reddet, ilerleme });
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
        b?.coz(y.veri as never);
        return;
      }
      case 'ilerleme':
        this.bekleyenler.get(y.id)?.ilerleme?.({ cekim: y.cekim, enIyiM: y.enIyiM, kabul: y.kabul });
        return;
      case 'atamaBitti': {
        const b = this.bekleyenler.get(y.id);
        this.bekleyenler.delete(y.id);
        b?.coz({ xlsx: y.xlsx, rapor: y.rapor, uyarilar: y.uyarilar, kriter: y.kriter } as never);
        return;
      }
      case 'iptalEdildi': {
        // Eşleşen iş yoksa (kabul sonrası gelen iptal) yok sayılır.
        const b = this.bekleyenler.get(y.id);
        this.bekleyenler.delete(y.id);
        b?.reddet({ kod: ISTEMCI_HATA_KODLARI.IPTAL_EDILDI, ayrinti: 'Atama iptal edildi' });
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
      case 'isciBozuldu':
        this.coktu({ kod: ISTEMCI_HATA_KODLARI.WORKER_HATASI, ayrinti: y.ayrinti });
        return;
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
