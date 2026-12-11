/// <reference lib="webworker" />
// WASM Worker'ı: baytları ana sayfadan alır (transfer), initSync ile başlar.
import { initSync, inspect, exportXlsx, analyzeSheet, Atayici, version } from './generated/wasm-pkg/equiset_wasm';
import type { Istek, Yanit } from './protocol';
import { atamaDongusu, mesajKanaliErtele } from './atama-dongusu';
import { hataMetni } from './wasm-istemci-cekirdek';

const kapsam = self as unknown as DedicatedWorkerGlobalScope;

function gonder(y: Yanit, aktar: Transferable[] = []): void {
  kapsam.postMessage(y, aktar);
}

kapsam.addEventListener('securitypolicyviolation', (olay) => {
  const e = olay as SecurityPolicyViolationEvent;
  gonder({ tur: 'cspIhlali', yonerge: e.violatedDirective, engellenen: e.blockedURI });
});

function hataYaniti(id: number | null, h: unknown): Yanit {
  if (h && typeof h === 'object' && 'kod' in h && typeof (h as { kod: unknown }).kod === 'string') {
    const { kod, ayrinti } = h as { kod: string; ayrinti?: unknown };
    return { tur: 'hata', id, kod, ayrinti: String(ayrinti ?? '') };
  }
  return { tur: 'hata', id, kod: 'BILINMEYEN', ayrinti: String(h) };
}

// Tek geçerli iş: iptal mesajı bayrağı kurar, döngü sonraki dilim sınırında durur.
let is: { id: number; iptal: boolean } | null = null;

async function atamaYurut(id: number, dosya: ArrayBuffer, yapilandirma: string): Promise<void> {
  const bu = { id, iptal: false };
  is = bu;
  try {
    const sonuc = await atamaDongusu(
      new Atayici(new Uint8Array(dosya), yapilandirma),
      (p) => gonder({ tur: 'ilerleme', id, cekim: p.cekim, enIyiM: p.enIyiM, kabul: p.kabul }),
      () => bu.iptal,
      mesajKanaliErtele(),
      () => performance.now(),
    );
    if (sonuc === 'iptal') {
      gonder({ tur: 'iptalEdildi', id });
    } else {
      gonder(
        { tur: 'atamaBitti', id, xlsx: sonuc.xlsx, rapor: sonuc.rapor, uyarilar: sonuc.uyarilar, kriter: sonuc.kriter },
        [sonuc.xlsx.buffer as ArrayBuffer],
      );
    }
  } catch (h) {
    gonder(hataYaniti(id, h));
  } finally {
    if (is === bu) is = null;
  }
}

kapsam.addEventListener('message', (olay: MessageEvent<Istek>) => {
  const m = olay.data;
  switch (m.tur) {
    case 'baslat':
      try {
        initSync({ module: new Uint8Array(m.wasm) });
        gonder({ tur: 'hazir', surum: version() });
      } catch (h) {
        gonder({ tur: 'baslatmaHatasi', kod: 'WASM_BASLATILAMADI', ayrinti: hataMetni(h) });
      }
      return;
    case 'incele':
      try {
        gonder({ tur: 'sonuc', id: m.id, veri: inspect(new Uint8Array(m.dosya)) });
      } catch (h) {
        gonder(hataYaniti(m.id, h));
      }
      return;
    case 'disaAktar':
      try {
        const veri = exportXlsx(new Uint8Array(m.dosya), m.dosyaAdi, m.olusturma);
        gonder({ tur: 'sonuc', id: m.id, veri }, [veri.buffer]);
      } catch (h) {
        gonder(hataYaniti(m.id, h));
      }
      return;
    case 'analiz':
      try {
        gonder({ tur: 'sonuc', id: m.id, veri: analyzeSheet(new Uint8Array(m.dosya), m.sayfa, m.baslikSatiri) });
      } catch (h) {
        gonder(hataYaniti(m.id, h));
      }
      return;
    case 'atamaBaslat':
      void atamaYurut(m.id, m.dosya, m.yapilandirma);
      return;
    case 'iptal':
      if (is && is.id === m.id) is.iptal = true;
      return;
  }
});
