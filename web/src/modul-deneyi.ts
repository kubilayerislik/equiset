// Yan deney (C): WebAssembly.Module nesnesini geçici bir Blob Worker'a gönderir.
// Hiçbir başarısızlığı uygulamayı etkilemez.
import DeneyIscisi from './modul-deneyi-isci?worker&inline';
import { wasmBaytlari } from './wasm-client';

export type ModulDeneyiSonucu = { destekleniyor: true } | { destekleniyor: false; hata: string };

const ZAMAN_ASIMI_MS = 5000;

function hataMetni(h: unknown): string {
  return h instanceof Error ? `${h.name}: ${h.message}` : String(h);
}

export async function modulAktarimiDene(): Promise<ModulDeneyiSonucu> {
  let modul: WebAssembly.Module;
  try {
    modul = await WebAssembly.compile(wasmBaytlari());
  } catch (h) {
    return { destekleniyor: false, hata: hataMetni(h) };
  }
  let isci: Worker | undefined;
  try {
    isci = new DeneyIscisi();
  } catch (h) {
    return { destekleniyor: false, hata: hataMetni(h) };
  }
  const w = isci;
  return new Promise<ModulDeneyiSonucu>((coz) => {
    // Sonuç ne olursa olsun Worker kapatılır; ilk sonuç geçerlidir.
    const bitir = (sonuc: ModulDeneyiSonucu) => {
      clearTimeout(sayac);
      w.terminate();
      coz(sonuc);
    };
    const sayac = setTimeout(() => bitir({ destekleniyor: false, hata: 'zaman aşımı' }), ZAMAN_ASIMI_MS);
    w.onmessage = (olay: MessageEvent<ModulDeneyiSonucu>) => bitir(olay.data);
    w.onmessageerror = () =>
      bitir({ destekleniyor: false, hata: 'messageerror (Module seri hale getirilemedi)' });
    w.onerror = (e) => {
      e.preventDefault();
      bitir({ destekleniyor: false, hata: e.message || 'Worker hatası' });
    };
    try {
      w.postMessage(modul);
    } catch (h) {
      bitir({ destekleniyor: false, hata: hataMetni(h) });
    }
  });
}
