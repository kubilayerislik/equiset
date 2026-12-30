// Ana sayfa <-> Worker mesaj protokolü (ayrılmış birleşim).
import type { EksikSayisiView, InspectResult, SonucAlfaView } from './generated/wasm-pkg/equiset_wasm';
import type { Alfa } from './tipler/cekirdek/Alfa';
import type { WasmIstemciHatasi } from './wasm-istemci-cekirdek';

export type Istek =
  | { tur: 'baslat'; wasm: ArrayBuffer }
  | { tur: 'incele'; id: number; dosya: ArrayBuffer }
  | { tur: 'analizKur'; id: number; dosya: ArrayBuffer; sayfa: string; baslikSatiri: number }
  | { tur: 'kalanKisi'; id: number; istek: string }
  | { tur: 'sablonEslestir'; id: number; sablon: string }
  | { tur: 'sablonOku'; id: number; dosya: ArrayBuffer }
  | { tur: 'sablonYaz'; id: number; sablon: string }
  /** `alfa`: şablona yazılacak α (Sonuç ekranında seçili α). */
  | { tur: 'sablonYapilandirmadan'; id: number; yapilandirma: string; alfa: Alfa }
  | { tur: 'atamaBaslat'; id: number; dosya: ArrayBuffer; yapilandirma: string }
  | { tur: 'iptal'; id: number };

export type Yanit =
  | { tur: 'hazir'; surum: string }
  | { tur: 'baslatmaHatasi'; kod: string; ayrinti: string }
  | { tur: 'sonuc'; id: number; veri: InspectResult | Uint8Array | string | { sema: string; girdiOzeti: string } }
  /** `atamaBaslat`ta `new Atayici` döndükten sonra, ilk dilimden önce. */
  | { tur: 'kurulumBitti'; id: number }
  | { tur: 'ilerleme'; id: number; cekim: number; enIyiM: number | null; kabul: boolean }
  /**
   * `sonuclar`: her α için sonuç dosyası (iki dilde) ve APA tabloları (0.05, 0.01, 0.001); altı xlsx
   * tamponu aktarılır.
   * `eksik_sayilari`: eksik bilgi yüzünden gruplara alınmayanların sütun başına sayısı (Görev 32).
   */
  | {
      tur: 'atamaBitti';
      id: number;
      rapor: string;
      uyarilar: string;
      kriter: string;
      grafik_tr: string;
      grafik_en: string;
      sonuclar: SonucAlfaView[];
      eksik_sayilari: EksikSayisiView[];
    }
  | { tur: 'iptalEdildi'; id: number }
  /** Tipli hata: çekirdeğin yapılı hatası ya da Worker'ın kendi hatası (`WasmIstemciHatasi`). */
  | ({ tur: 'hata'; id: number | null } & WasmIstemciHatasi)
  /** WASM tuzağı ya da biçimsiz istisna: Worker kendini kapatır; istemci WORKER_HATASI ile çöker. */
  | { tur: 'isciBozuldu'; ayrinti: string }
  | { tur: 'cspIhlali'; yonerge: string; engellenen: string };
