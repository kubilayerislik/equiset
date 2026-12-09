// Node'un yerleşik test koşucusu (node --test); ek test çatısı yok.
// Gerçek Worker'ı Node'da çökertmek mümkün olmadığından sahte bir IsciKanali kullanılır.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  WasmIstemcisi,
  ISTEMCI_HATA_KODLARI as K,
  type IsciKanali,
  type WasmIstemciHatasi,
} from './wasm-istemci-cekirdek.ts';
import type { Istek, Yanit } from './protocol';

class SahteKanal implements IsciKanali {
  gonderilenler: Istek[] = [];
  kapatildi = false;
  gonderHatasi: Error | null = null;
  kendiligindenHazir = true;
  private d: { ileti(y: Yanit): void; hata(ayrinti: string): void } | null = null;

  gonder(m: Istek): void {
    if (this.gonderHatasi) throw this.gonderHatasi;
    this.gonderilenler.push(m);
    if (m.tur === 'baslat' && this.kendiligindenHazir) {
      queueMicrotask(() => this.ilet({ tur: 'hazir', surum: '0.0.1' }));
    }
  }
  kapat(): void {
    this.kapatildi = true;
  }
  dinle(d: { ileti(y: Yanit): void; hata(ayrinti: string): void }): void {
    this.d = d;
  }
  ilet(y: Yanit): void {
    this.d!.ileti(y);
  }
  cok(ayrinti: string): void {
    this.d!.hata(ayrinti);
  }
}

const ac = (k: SahteKanal) => () => ({ kanal: k, wasm: new ArrayBuffer(8) });

async function reddedilir(s: Promise<unknown>): Promise<WasmIstemciHatasi> {
  try {
    await s;
  } catch (h) {
    return h as WasmIstemciHatasi;
  }
  throw new Error('söz reddedilmedi');
}

test('el sıkışmadan sonra Worker çökerse bekleyen tüm istekler reddedilir', { timeout: 2000 }, async () => {
  const k = new SahteKanal();
  const i = await WasmIstemcisi.baslat(ac(k));
  assert.equal(i.surum, '0.0.1');
  const s1 = i.incele(new ArrayBuffer(1));
  const s2 = i.disaAktar(new ArrayBuffer(1), 'a.xlsx', 0);
  k.cok('çöktü');
  assert.deepEqual(await reddedilir(s1), { kod: K.WORKER_HATASI, ayrinti: 'çöktü' });
  assert.deepEqual(await reddedilir(s2), { kod: K.WORKER_HATASI, ayrinti: 'çöktü' });
  assert.equal(k.kapatildi, true);
  assert.equal(i.kapali, true);
  // Sonraki istekler Worker'a gitmeden hemen reddedilir.
  const once = k.gonderilenler.length;
  const h = await reddedilir(i.incele(new ArrayBuffer(1)));
  assert.equal(h.kod, K.ISTEMCI_KAPALI);
  assert.equal(k.gonderilenler.length, once);
});

test('sonuç ve hata yanıtları kimliğe göre eşlenir', { timeout: 2000 }, async () => {
  const k = new SahteKanal();
  const i = await WasmIstemcisi.baslat(ac(k));
  const s1 = i.incele(new ArrayBuffer(1));
  const s2 = i.incele(new ArrayBuffer(1));
  const [r1, r2] = k.gonderilenler.slice(1) as { id: number }[];
  k.ilet({ tur: 'hata', id: r2.id, kod: 'OKUNAMADI', ayrinti: 'bozuk' });
  k.ilet({ tur: 'sonuc', id: r1.id, veri: { sheets: [] } });
  assert.deepEqual(await s1, { sheets: [] });
  assert.deepEqual(await reddedilir(s2), { kod: 'OKUNAMADI', ayrinti: 'bozuk' });
});

test('postMessage istisnası biçimli retle sonuçlanır, bekleyen kayıt sızmaz', { timeout: 2000 }, async () => {
  const k = new SahteKanal();
  const i = await WasmIstemcisi.baslat(ac(k));
  k.gonderHatasi = new Error('DataCloneError benzeri');
  const h = await reddedilir(i.incele(new ArrayBuffer(1)));
  assert.equal(h.kod, K.ILETI_GONDERILEMEDI);
  assert.match(h.ayrinti, /DataCloneError benzeri/);
  // Kayıt sızmadıysa sonraki çökme yalnızca yeni isteği reddeder.
  k.gonderHatasi = null;
  const s = i.incele(new ArrayBuffer(1));
  k.cok('x');
  assert.equal((await reddedilir(s)).kod, K.WORKER_HATASI);
});

test('başlatmada Worker hatası: ret ve Worker kapatılır', { timeout: 2000 }, async () => {
  const k = new SahteKanal();
  k.kendiligindenHazir = false;
  const s = WasmIstemcisi.baslat(ac(k));
  k.cok('açılamadı');
  assert.deepEqual(await reddedilir(s), { kod: K.WORKER_HATASI, ayrinti: 'açılamadı' });
  assert.equal(k.kapatildi, true);
});

test('başlatma zaman aşımı: ret ve Worker kapatılır', { timeout: 2000 }, async () => {
  const k = new SahteKanal();
  k.kendiligindenHazir = false;
  const h = await reddedilir(WasmIstemcisi.baslat(ac(k), 20));
  assert.equal(h.kod, K.BASLATMA_ZAMAN_ASIMI);
  assert.equal(k.kapatildi, true);
});

test('Worker açılamazsa WORKER_ACILAMADI', { timeout: 2000 }, async () => {
  const h = await reddedilir(
    WasmIstemcisi.baslat(() => {
      throw new Error('yok');
    }),
  );
  assert.equal(h.kod, K.WORKER_ACILAMADI);
});

test('çökmede onKapandi bir kez çağrılır; kapalıyken eklenen dinleyici hemen çağrılır', { timeout: 2000 }, async () => {
  const k = new SahteKanal();
  const i = await WasmIstemcisi.baslat(ac(k));
  const gelenler: WasmIstemciHatasi[] = [];
  const kaldirilan: WasmIstemciHatasi[] = [];
  i.onKapandi((n) => gelenler.push(n));
  const kaldir = i.onKapandi((n) => kaldirilan.push(n));
  kaldir();
  k.cok('çöktü');
  k.cok('yine');
  assert.deepEqual(gelenler, [{ kod: K.WORKER_HATASI, ayrinti: 'çöktü' }]);
  assert.deepEqual(kaldirilan, []);
  const sonra: WasmIstemciHatasi[] = [];
  i.onKapandi((n) => sonra.push(n));
  assert.deepEqual(sonra, [{ kod: K.WORKER_HATASI, ayrinti: 'çöktü' }]);
});
