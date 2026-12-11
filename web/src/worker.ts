/// <reference lib="webworker" />
// WASM Worker'ı: baytları ana sayfadan alır (transfer), initSync ile başlar.
import {
  initSync,
  inspect,
  analyzeSheet,
  Atayici,
  SayfaAnalizi,
  girdiOzeti,
  sablonOku,
  sablonYaz,
  sablonYapilandirmadan,
  version,
} from './generated/wasm-pkg/equiset_wasm';
import type { InspectResult } from './generated/wasm-pkg/equiset_wasm';
import type { Istek, Yanit } from './protocol';
import { atamaDongusu, mesajKanaliErtele } from './atama-dongusu';
import { hataMetni, isciHataYaniti } from './wasm-istemci-cekirdek';

const kapsam = self as unknown as DedicatedWorkerGlobalScope;

function gonder(y: Yanit, aktar: Transferable[] = []): void {
  kapsam.postMessage(y, aktar);
}

kapsam.addEventListener('securitypolicyviolation', (olay) => {
  const e = olay as SecurityPolicyViolationEvent;
  gonder({ tur: 'cspIhlali', yonerge: e.violatedDirective, engellenen: e.blockedURI });
});

/** Hata yanıtını gönderir; WASM tuzağı gibi biçimsiz bir istisnadan sonra Worker kapanır. */
function hataGonder(id: number, h: unknown): void {
  const y = isciHataYaniti(id, h);
  gonder(y);
  if (y.tur === 'isciBozuldu') kapsam.close();
}

// Tek geçerli iş: iptal mesajı bayrağı kurar, döngü sonraki dilim sınırında durur.
let is: { id: number; iptal: boolean } | null = null;

async function atamaYurut(id: number, dosya: ArrayBuffer, yapilandirma: string): Promise<void> {
  const bu = { id, iptal: false };
  is = bu;
  const erteleyici = mesajKanaliErtele();
  try {
    const atayici = new Atayici(new Uint8Array(dosya), yapilandirma);
    gonder({ tur: 'kurulumBitti', id });
    const sonuc = await atamaDongusu(
      atayici,
      (p) => gonder({ tur: 'ilerleme', id, cekim: p.cekim, enIyiM: p.enIyiM, kabul: p.kabul }),
      () => bu.iptal,
      erteleyici.ertele,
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
    hataGonder(id, h);
  } finally {
    erteleyici.kapat();
    if (is === bu) is = null;
  }
}

// Tek geçerli sayfa analizi; yenisi kurulurken eskisi serbest bırakılır.
let analiz: SayfaAnalizi | null = null;

const ANALIZ_YOK = { kod: 'ANALIZ_YOK', ayrinti: 'Önce analizKur ile bir sayfa kurulmalı' };

/** Yanıt gönderen, hatayı `hataGonder`e yönlendiren istek sarmalayıcısı. */
function yanitla(id: number, f: () => InspectResult | string | { sema: string; girdiOzeti: string }): void {
  try {
    gonder({ tur: 'sonuc', id, veri: f() });
  } catch (h) {
    hataGonder(id, h);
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
        hataGonder(m.id, h);
      }
      return;
    case 'analiz':
      try {
        gonder({ tur: 'sonuc', id: m.id, veri: analyzeSheet(new Uint8Array(m.dosya), m.sayfa, m.baslikSatiri) });
      } catch (h) {
        hataGonder(m.id, h);
      }
      return;
    case 'analizKur':
      yanitla(m.id, () => {
        analiz?.free();
        analiz = null;
        const bayt = new Uint8Array(m.dosya);
        const yeni = new SayfaAnalizi(bayt, m.sayfa, m.baslikSatiri);
        analiz = yeni;
        return { sema: yeni.sema(), girdiOzeti: girdiOzeti(bayt) };
      });
      return;
    case 'kalanKisi':
      yanitla(m.id, () => {
        if (!analiz) throw ANALIZ_YOK;
        return analiz.kalanKisi(m.istek);
      });
      return;
    case 'sablonEslestir':
      yanitla(m.id, () => {
        if (!analiz) throw ANALIZ_YOK;
        return analiz.sablonEslestir(m.sablon);
      });
      return;
    case 'sablonOku':
      yanitla(m.id, () => sablonOku(new Uint8Array(m.dosya)));
      return;
    case 'sablonYaz':
      yanitla(m.id, () => sablonYaz(m.sablon));
      return;
    case 'sablonYapilandirmadan':
      yanitla(m.id, () => sablonYapilandirmadan(m.yapilandirma));
      return;
    case 'atamaBaslat':
      void atamaYurut(m.id, m.dosya, m.yapilandirma);
      return;
    case 'iptal':
      if (is && is.id === m.id) is.iptal = true;
      return;
  }
});
