// Ana sayfa tarafı: gömülü WASM'ı çözer, Worker'a devreder, istekleri eşler.
import Isci from './worker?worker&inline';
import { WASM_BASE64 } from './generated/wasm-base64';
import type { InspectResult } from './generated/wasm-pkg/equiset_wasm';
import type { Istek, Yanit } from './protocol';

declare global {
  interface Window {
    __cspIhlalleri?: { yonerge: string; engellenen: string }[];
  }
}

export type WasmIstemciHatasi = { kod: string; ayrinti: string };

/** Gömülü base64'ü her çağrıda yeni bir Uint8Array'e çözer. */
export function wasmBaytlari(): Uint8Array<ArrayBuffer> {
  const ikili = atob(WASM_BASE64);
  const b = new Uint8Array(ikili.length);
  for (let i = 0; i < ikili.length; i++) b[i] = ikili.charCodeAt(i);
  return b;
}

type Bekleyen = { coz: (v: InspectResult | Uint8Array) => void; reddet: (h: WasmIstemciHatasi) => void };

function cspIhlaliKaydet(yonerge: string, engellenen: string): void {
  window.__cspIhlalleri?.push({ yonerge, engellenen });
}

export class WasmIstemcisi {
  readonly surum: string;
  private readonly isci: Worker;
  private sonrakiId = 1;
  private readonly bekleyenler = new Map<number, Bekleyen>();

  private constructor(isci: Worker, surum: string) {
    this.isci = isci;
    this.surum = surum;
    isci.onmessage = (olay: MessageEvent<Yanit>) => this.yanitIsle(olay.data);
  }

  /** Worker'ı açar, WASM baytlarını transfer eder, 'hazir'ı bekler. */
  static baslat(): Promise<WasmIstemcisi> {
    return new Promise((coz, reddet) => {
      let isci: Worker;
      try {
        isci = new Isci();
      } catch (h) {
        reddet({ kod: 'WORKER_ACILAMADI', ayrinti: String(h) } satisfies WasmIstemciHatasi);
        return;
      }
      isci.onerror = (e) => {
        e.preventDefault();
        reddet({ kod: 'WORKER_HATASI', ayrinti: e.message || 'Worker başlatılamadı' } satisfies WasmIstemciHatasi);
      };
      isci.onmessage = (olay: MessageEvent<Yanit>) => {
        const y = olay.data;
        if (y.tur === 'hazir') {
          coz(new WasmIstemcisi(isci, y.surum));
        } else if (y.tur === 'hata') {
          reddet({ kod: y.kod, ayrinti: y.ayrinti } satisfies WasmIstemciHatasi);
        } else if (y.tur === 'cspIhlali') {
          cspIhlaliKaydet(y.yonerge, y.engellenen);
        }
      };
      const b = wasmBaytlari();
      const istek: Istek = { tur: 'baslat', wasm: b.buffer };
      isci.postMessage(istek, [b.buffer]);
    });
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
    const id = this.sonrakiId++;
    return new Promise((coz, reddet) => {
      this.bekleyenler.set(id, { coz, reddet });
      this.isci.postMessage(kur(id), aktar);
    });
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
