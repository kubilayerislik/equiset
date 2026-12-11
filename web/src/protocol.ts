// Ana sayfa <-> Worker mesaj protokolü (ayrılmış birleşim).
import type { InspectResult } from './generated/wasm-pkg/equiset_wasm';

export type Istek =
  | { tur: 'baslat'; wasm: ArrayBuffer }
  | { tur: 'incele'; id: number; dosya: ArrayBuffer }
  | { tur: 'analiz'; id: number; dosya: ArrayBuffer; sayfa: string; baslikSatiri: number }
  | { tur: 'analizKur'; id: number; dosya: ArrayBuffer; sayfa: string; baslikSatiri: number }
  | { tur: 'kalanKisi'; id: number; istek: string }
  | { tur: 'sablonEslestir'; id: number; sablon: string }
  | { tur: 'sablonOku'; id: number; dosya: ArrayBuffer }
  | { tur: 'sablonYaz'; id: number; sablon: string }
  | { tur: 'sablonYapilandirmadan'; id: number; yapilandirma: string }
  | { tur: 'atamaBaslat'; id: number; dosya: ArrayBuffer; yapilandirma: string }
  | { tur: 'iptal'; id: number };

export type Yanit =
  | { tur: 'hazir'; surum: string }
  | { tur: 'baslatmaHatasi'; kod: string; ayrinti: string }
  | { tur: 'sonuc'; id: number; veri: InspectResult | Uint8Array | string | { sema: string; girdiOzeti: string } }
  /** `atamaBaslat`ta `new Atayici` döndükten sonra, ilk dilimden önce. */
  | { tur: 'kurulumBitti'; id: number }
  | { tur: 'ilerleme'; id: number; cekim: number; enIyiM: number | null; kabul: boolean }
  | { tur: 'atamaBitti'; id: number; xlsx: Uint8Array; rapor: string; uyarilar: string; kriter: string }
  | { tur: 'iptalEdildi'; id: number }
  | { tur: 'hata'; id: number | null; kod: string; ayrinti: string }
  /** WASM tuzağı ya da biçimsiz istisna: Worker kendini kapatır; istemci WORKER_HATASI ile çöker. */
  | { tur: 'isciBozuldu'; ayrinti: string }
  | { tur: 'cspIhlali'; yonerge: string; engellenen: string };
