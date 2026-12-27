import { test } from 'node:test';
import assert from 'node:assert/strict';
import { atamaDongusu, mesajKanaliErtele, sonrakiDilim, type AtayiciBenzeri } from './atama-dongusu.ts';
import type { IlerlemeView, SonucView } from './generated/wasm-pkg/equiset_wasm';

const SONUC = {
  rapor: 'r',
  uyarilar: 'u',
  kriter: 'k',
  grafik_tr: 'g',
  grafik_en: 'ge',
  sonuclar: [{ alfa: '0.05', xlsx_tr: new Uint8Array([1]), xlsx_en: new Uint8Array([2]), apa_tr: 'a', apa_en: 'b' }],
} as SonucView;

function sahte(kabulDilimi: number, hata?: unknown) {
  const s = { stepArgs: [] as number[], finish: 0, free: 0 };
  const a: AtayiciBenzeri = {
    step(n) {
      s.stepArgs.push(n);
      if (hata !== undefined) throw hata;
      const k = s.stepArgs.length;
      return { cekim: k, enIyiM: 1, kabul: k >= kabulDilimi } as IlerlemeView;
    },
    finish() {
      s.finish++;
      return SONUC;
    },
    free() {
      s.free++;
    },
  };
  return { a, s };
}

test('kabulde_finish_ve_free', async () => {
  const { a, s } = sahte(3);
  let ilerle = 0;
  const r = await atamaDongusu(a, () => ilerle++, () => false, queueMicrotask, () => 0);
  assert.equal(ilerle, 3);
  assert.equal(s.finish, 1);
  assert.equal(s.free, 1);
  assert.equal(r, SONUC);
});

test('iptal_dilim_sinirinda', async () => {
  const { a, s } = sahte(10);
  const r = await atamaDongusu(a, () => {}, () => s.stepArgs.length >= 2, queueMicrotask, () => 0);
  assert.equal(r, 'iptal');
  assert.equal(s.finish, 0);
  assert.equal(s.free, 1);
  assert.equal(s.stepArgs.length, 2);
});

test('step_hatasi_free_ve_red', async () => {
  const h = { kod: 'AZAMI_CEKIM_ASILDI', ayrinti: 'x' };
  const { a, s } = sahte(1, h);
  await assert.rejects(atamaDongusu(a, () => {}, () => false, queueMicrotask, () => 0), (e) => e === h);
  assert.equal(s.free, 1);
});

test('ilk_dilim_bir', async () => {
  const { a, s } = sahte(1);
  await atamaDongusu(a, () => {}, () => false, queueMicrotask, () => 0);
  assert.equal(s.stepArgs[0], 1);
});

test('sonraki_dilim_formulu', () => {
  assert.equal(sonrakiDilim(1, 0), 4);
  assert.equal(sonrakiDilim(1000, 75), 1000);
  assert.equal(sonrakiDilim(1000, 7.5), 4000);
  assert.equal(sonrakiDilim(1000, 750), 250);
  assert.equal(sonrakiDilim(1000, 150), 500);
  assert.equal(sonrakiDilim(400_000, 1), 1_000_000);
  assert.equal(sonrakiDilim(1, 1000), 1);
});

test('dilim_hedefe_oturur', async () => {
  let t = 0;
  const sureler: number[] = [];
  let k = 0;
  const a: AtayiciBenzeri = {
    step(n) {
      t += n * 0.05;
      sureler.push(n * 0.05);
      k++;
      return { cekim: k, enIyiM: 1, kabul: k >= 20 } as IlerlemeView;
    },
    finish: () => SONUC,
    free() {},
  };
  await atamaDongusu(a, () => {}, () => false, queueMicrotask, () => t);
  assert.equal(sureler.length, 20);
  for (const s of sureler.slice(-5)) assert.ok(s >= 50 && s <= 100, `süre ${s}`);
});

test('mesaj_kanali_ertele_ve_kapat', async () => {
  const e = mesajKanaliErtele();
  let n = 0;
  await new Promise<void>((coz) =>
    e.ertele(() => {
      n++;
      coz();
    }),
  );
  assert.equal(n, 1);
  e.kapat();
  // Kapalı kanalda erteleme çağrılmaz; açık bir port Node'u da canlı tutardı.
  e.ertele(() => n++);
  await new Promise((coz) => setTimeout(coz, 30));
  assert.equal(n, 1);
});
