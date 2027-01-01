// Ana sayfa tarafı: gömülü WASM'ı çözer ve gerçek Blob Worker'ı çekirdeğe bağlar.
import Isci from './worker?worker&inline';
import { WASM_BASE64 } from './generated/wasm-base64';
import { base64Coz } from './wasm-baytlari';
import { en } from './metin/en';
import { tr } from './metin/tr';
import { varsayilanKanalAciciniAyarla, type IsciKanali } from './wasm-istemci-cekirdek';

export {
  WasmIstemcisi,
  ISTEMCI_HATA_KODLARI,
  ikiDilde,
  type WasmIstemciHatasi,
} from './wasm-istemci-cekirdek';

declare global {
  interface Window {
    __cspIhlalleri?: { yonerge: string; engellenen: string }[];
  }
}

/** Gömülü base64'ü her çağrıda yeni bir Uint8Array'e çözer. */
export function wasmBaytlari(): Uint8Array<ArrayBuffer> {
  return base64Coz(WASM_BASE64);
}

function workerKanali(w: Worker): IsciKanali {
  return {
    gonder: (m, aktar) => w.postMessage(m, aktar),
    kapat: () => w.terminate(),
    dinle: (d) => {
      w.onmessage = (e) => d.ileti(e.data);
      w.onerror = (e) => {
        e.preventDefault();
        if (e.message) d.hata(e.message);
        else d.hata(tr.teknik.workerHatasi, en.teknik.workerHatasi);
      };
      w.onmessageerror = () => d.hata(tr.teknik.yanitCozulemedi, en.teknik.yanitCozulemedi);
    },
  };
}

varsayilanKanalAciciniAyarla(() => ({
  kanal: workerKanali(new Isci()),
  wasm: wasmBaytlari().buffer,
}));
