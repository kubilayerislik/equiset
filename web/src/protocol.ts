// Ana sayfa <-> Worker mesaj protokolü (ayrılmış birleşim).
import type { InspectResult } from './generated/wasm-pkg/equiset_wasm';

export type Istek =
  | { tur: 'baslat'; wasm: ArrayBuffer }
  | { tur: 'incele'; id: number; dosya: ArrayBuffer }
  | { tur: 'disaAktar'; id: number; dosya: ArrayBuffer; dosyaAdi: string; olusturma: number };

export type Yanit =
  | { tur: 'hazir'; surum: string }
  | { tur: 'baslatmaHatasi'; kod: string; ayrinti: string }
  | { tur: 'sonuc'; id: number; veri: InspectResult | Uint8Array }
  | { tur: 'hata'; id: number | null; kod: string; ayrinti: string }
  | { tur: 'cspIhlali'; yonerge: string; engellenen: string };
