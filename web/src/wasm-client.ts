// Ana sayfa tarafı: gömülü WASM'ı çözer ve gerçek Blob Worker'ı çekirdeğe bağlar.
import Isci from './worker?worker&inline';
import { WASM_BASE64 } from './generated/wasm-base64';
import { varsayilanKanalAciciniAyarla, type IsciKanali } from './wasm-istemci-cekirdek';

export {
  WasmIstemcisi,
  ISTEMCI_HATA_KODLARI,
  type WasmIstemciHatasi,
} from './wasm-istemci-cekirdek';

declare global {
  interface Window {
    __cspIhlalleri?: { yonerge: string; engellenen: string }[];
  }
}

/** Gömülü base64'ü her çağrıda yeni bir Uint8Array'e çözer. */
export function wasmBaytlari(): Uint8Array<ArrayBuffer> {
  const ikili = atob(WASM_BASE64);
  const b = new Uint8Array(ikili.length);
  for (let i = 0; i < ikili.length; i++) b[i] = ikili.charCodeAt(i);
  return b;
}

function workerKanali(w: Worker): IsciKanali {
  return {
    gonder: (m, aktar) => w.postMessage(m, aktar),
    kapat: () => w.terminate(),
    dinle: (d) => {
      w.onmessage = (e) => d.ileti(e.data);
      w.onerror = (e) => {
        e.preventDefault();
        d.hata(e.message || 'Worker hatası');
      };
      w.onmessageerror = () => d.hata('messageerror: Worker yanıtı çözülemedi');
    },
  };
}

varsayilanKanalAciciniAyarla(() => ({
  kanal: workerKanali(new Isci()),
  wasm: wasmBaytlari().buffer,
}));
