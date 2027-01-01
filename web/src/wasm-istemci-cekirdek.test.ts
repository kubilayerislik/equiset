// Node'un yerleşik test koşucusu (node --test); ek test çatısı yok.
// Gerçek Worker'ı Node'da çökertmek mümkün olmadığından sahte bir IsciKanali kullanılır.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  WasmIstemcisi,
  ISTEMCI_HATA_KODLARI as K,
  atamaBittiYaniti,
  isciHataYaniti,
  type IsciKanali,
  type WasmIstemciHatasi,
} from './wasm-istemci-cekirdek.ts';
import { base64Coz } from './wasm-baytlari.ts';
import type { Istek, Yanit } from './protocol';
import type { AllocationConfig } from './tipler/cekirdek/AllocationConfig';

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
      queueMicrotask(() => this.ilet({ tur: 'hazir', surum: '0.1.0' }));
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
  assert.equal(i.surum, '0.1.0');
  const s1 = i.incele(new ArrayBuffer(1));
  const s2 = i.analizKur(new ArrayBuffer(1), 'S', 1);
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

test('çekirdeğin yapılı hatası alanları ve iki dildeki ayrıntısıyla reddedilir', { timeout: 2000 }, async () => {
  const k = new SahteKanal();
  const i = await WasmIstemcisi.baslat(ac(k));
  const s = i.incele(new ArrayBuffer(1));
  const { id } = k.gonderilenler[1] as { id: number };
  const alanlar = {
    satir: 12,
    sutun: 'C',
    ornekler: [],
    n_t: null,
    n_c: null,
    n: null,
    sayfa: null,
    denenen: [],
    sayfalar: [],
    ayrinti_anahtari: null,
    gosterge: null,
    sinir: null,
    a: null,
    p05_yeter: null,
    diger_sutunlar: [],
    nokta: [],
    virgul: [],
  };
  const ayrinti = { tr: 'satır: 12, sütun: C, uzunluk: 40000', en: 'row: 12, column: C, length: 40000' };
  k.ilet({ tur: 'hata', id, kod: 'HUCRE_COK_UZUN', alanlar, ayrinti });
  assert.deepEqual(await reddedilir(s), { kod: 'HUCRE_COK_UZUN', alanlar, ayrinti });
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

test('hazir_oncesi_istek_kuyruga_girer', { timeout: 2000 }, async () => {
  const k = new SahteKanal();
  k.kendiligindenHazir = false;
  const i = WasmIstemcisi.olustur(ac(k));
  assert.equal(i.durum, 'baslatiliyor');
  const s1 = i.incele(new ArrayBuffer(1));
  const s2 = i.incele(new ArrayBuffer(1));
  assert.deepEqual(k.gonderilenler.map((m) => m.tur), ['baslat']);
  k.ilet({ tur: 'hazir', surum: '0.1.0' });
  assert.equal(await i.hazir, '0.1.0');
  assert.equal(i.durum, 'hazir');
  assert.deepEqual(k.gonderilenler.map((m) => m.tur), ['baslat', 'incele', 'incele']);
  assert.deepEqual(
    k.gonderilenler.slice(1).map((m) => (m as { id: number }).id),
    [1, 2],
  );
  k.ilet({ tur: 'sonuc', id: 1, veri: { sheets: [] } });
  k.ilet({ tur: 'sonuc', id: 2, veri: { sheets: [] } });
  await Promise.all([s1, s2]);
});

test('baslatma_hatasi_kuyrugu_reddeder', { timeout: 2000 }, async () => {
  const k = new SahteKanal();
  k.kendiligindenHazir = false;
  const i = WasmIstemcisi.olustur(ac(k));
  const s1 = i.incele(new ArrayBuffer(1));
  const s2 = i.analizKur(new ArrayBuffer(1), 'S', 1);
  k.ilet({ tur: 'baslatmaHatasi', kod: 'WASM_BASLATILAMADI', ayrinti: 'x' });
  const beklenen = { kod: 'WASM_BASLATILAMADI', ayrinti: 'x' };
  assert.deepEqual(await reddedilir(i.hazir), beklenen);
  assert.deepEqual(await reddedilir(s1), beklenen);
  assert.deepEqual(await reddedilir(s2), beklenen);
  assert.equal(k.kapatildi, true);
  assert.equal(i.durum, 'kapali');
  // Başlatma başarısızken sonradan gelen istek de başlatma hatasıyla reddedilir.
  assert.deepEqual(await reddedilir(i.incele(new ArrayBuffer(1))), beklenen);
});

test('zaman_asimi_kuyrugu_reddeder', { timeout: 2000 }, async () => {
  const k = new SahteKanal();
  k.kendiligindenHazir = false;
  const i = WasmIstemcisi.olustur(ac(k), 10);
  const s = i.incele(new ArrayBuffer(1));
  assert.equal((await reddedilir(s)).kod, K.BASLATMA_ZAMAN_ASIMI);
  assert.equal((await reddedilir(i.hazir)).kod, K.BASLATMA_ZAMAN_ASIMI);
  assert.equal(i.durum, 'kapali');
});

test('hazir_sonrasi_dogrudan_gonderilir', { timeout: 2000 }, async () => {
  const k = new SahteKanal();
  const i = WasmIstemcisi.olustur(ac(k));
  await i.hazir;
  void i.incele(new ArrayBuffer(1));
  assert.deepEqual(k.gonderilenler.map((m) => m.tur), ['baslat', 'incele']);
});

test('ikinci_acilis_yeni_tampon', () => {
  const b64 = Buffer.from([0, 97, 115, 109, 1, 0, 0, 0]).toString('base64');
  const a = base64Coz(b64);
  const b = base64Coz(b64);
  assert.deepEqual([...a], [0, 97, 115, 109, 1, 0, 0, 0]);
  assert.notEqual(a.buffer, b.buffer);
  structuredClone(a.buffer, { transfer: [a.buffer] });
  assert.equal(a.buffer.byteLength, 0);
  assert.equal(b.buffer.byteLength, 8);
  assert.deepEqual([...b], [0, 97, 115, 109, 1, 0, 0, 0]);
});

test('kuyruk_bosaltmada_gonderim_hatasi_digerlerini_etkilemez', { timeout: 2000 }, async () => {
  const k = new SahteKanal();
  k.kendiligindenHazir = false;
  const i = WasmIstemcisi.olustur(ac(k));
  const s1 = i.incele(new ArrayBuffer(1));
  const s2 = i.incele(new ArrayBuffer(1));
  const s3 = i.incele(new ArrayBuffer(1));
  // Yalnızca ikinci kuyruk gönderimi başarısız olsun.
  let n = 0;
  const asil = k.gonder.bind(k);
  k.gonder = (m) => {
    if (m.tur === 'incele' && ++n === 2) throw new Error('ayrılmış tampon');
    asil(m);
  };
  k.ilet({ tur: 'hazir', surum: '0.1.0' });
  const h = await reddedilir(s2);
  assert.equal(h.kod, K.ILETI_GONDERILEMEDI);
  assert.match(h.ayrinti, /ayrılmış tampon/);
  assert.deepEqual(k.gonderilenler.map((m) => m.tur), ['baslat', 'incele', 'incele']);
  const ids = k.gonderilenler.slice(1).map((m) => (m as { id: number }).id);
  k.ilet({ tur: 'sonuc', id: ids[0], veri: { sheets: [] } });
  k.ilet({ tur: 'sonuc', id: ids[1], veri: { sheets: [] } });
  await Promise.all([s1, s3]);
  assert.equal(i.durum, 'hazir');
  const s4 = i.incele(new ArrayBuffer(1));
  const id4 = (k.gonderilenler.at(-1) as { id: number }).id;
  k.ilet({ tur: 'sonuc', id: id4, veri: { sheets: [] } });
  await s4;
});

// --- Görev 3: atama, ilerleme, iptal ---

const SONUC = () => ({
  rapor: 'r',
  uyarilar: 'u',
  kriter: 'k',
  grafik_tr: 'g',
  grafik_en: 'ge',
  sonuclar: [
    { alfa: '0.05' as const, xlsx_tr: new Uint8Array([1, 2]), xlsx_en: new Uint8Array([7]), apa_tr: 'a05', apa_en: 'e05' },
    { alfa: '0.01' as const, xlsx_tr: new Uint8Array([3]), xlsx_en: new Uint8Array([8, 9]), apa_tr: 'a01', apa_en: 'e01' },
    { alfa: '0.001' as const, xlsx_tr: new Uint8Array([4, 5, 6]), xlsx_en: new Uint8Array([10]), apa_tr: 'a001', apa_en: 'e001' },
  ],
  // Görev 32: sütun başına eksik sayıları Worker'dan istemciye olduğu gibi geçer.
  eksik_sayilari: [
    { bilgi: 'Yaş', sayi: 3 },
    { bilgi: 'Burs', sayi: 24 },
  ],
});

test('atamaBittiYaniti: her α için iki dilin xlsx tamponu aktarılır, sıra korunur', () => {
  const s = SONUC();
  const tamponlar = s.sonuclar.flatMap((o) => [o.xlsx_tr.buffer, o.xlsx_en.buffer]);
  const [y, aktar] = atamaBittiYaniti(7, s);
  assert.deepEqual(y, { tur: 'atamaBitti', id: 7, ...SONUC() });
  assert.equal(aktar.length, 6);
  tamponlar.forEach((t, i) => assert.equal(aktar[i], t));
  assert.equal(new Set(aktar).size, 6);
  // Aktarım listesi gerçekten geçerli: structuredClone tamponları ayırır.
  const kopya = structuredClone(y, { transfer: aktar });
  assert.deepEqual(
    kopya.tur === 'atamaBitti' && kopya.sonuclar.map((o) => [[...o.xlsx_tr], [...o.xlsx_en]]),
    [
      [[1, 2], [7]],
      [[3], [8, 9]],
      [[4, 5, 6], [10]],
    ],
  );
  assert.ok(tamponlar.every((t) => t.byteLength === 0));
});

test('sablonYapilandirmadan: alfa istekte gider', { timeout: 2000 }, async () => {
  const k = new SahteKanal();
  const i = await WasmIstemcisi.baslat(ac(k));
  const s = i.sablonYapilandirmadan({ x: 1 } as unknown as AllocationConfig, '0.01');
  const m = k.gonderilenler.at(-1) as Extract<Istek, { tur: 'sablonYapilandirmadan' }>;
  assert.deepEqual(m, { tur: 'sablonYapilandirmadan', id: m.id, yapilandirma: '{"x":1}', alfa: '0.01' });
  k.ilet({ tur: 'sonuc', id: m.id, veri: '{"alfa":"0.01"}' });
  assert.deepEqual(await s, { alfa: '0.01' });
});
const atamaMesajlari = (k: SahteKanal) => k.gonderilenler.filter((m) => m.tur === 'atamaBaslat');

test('ilerleme_cagrilir_ve_sonuc_cozulur', { timeout: 2000 }, async () => {
  const k = new SahteKanal();
  const i = await WasmIstemcisi.baslat(ac(k));
  const gelen: unknown[] = [];
  const s = i.atamaBaslat(new ArrayBuffer(1), '{}', (p) => gelen.push(p));
  assert.equal(i.atamaSuruyor, true);
  const { id } = k.gonderilenler.at(-1) as { id: number };
  k.ilet({ tur: 'ilerleme', id, cekim: 1, enIyiM: 5, kabul: false });
  k.ilet({ tur: 'ilerleme', id, cekim: 4, enIyiM: 2, kabul: true });
  assert.equal(gelen.length, 2);
  assert.deepEqual(gelen[1], { cekim: 4, enIyiM: 2, kabul: true });
  const r = SONUC();
  k.ilet({ tur: 'atamaBitti', id, ...r });
  assert.deepEqual(await s, r);
  assert.equal(i.atamaSuruyor, false);
});

test('ikinci_atama_is_suruyor', { timeout: 2000 }, async () => {
  const k = new SahteKanal();
  const i = await WasmIstemcisi.baslat(ac(k));
  void i.atamaBaslat(new ArrayBuffer(1), '{}', () => {});
  const h = await reddedilir(i.atamaBaslat(new ArrayBuffer(1), '{}', () => {}));
  assert.equal(h.kod, K.IS_SURUYOR);
  assert.equal(atamaMesajlari(k).length, 1);
});

test('hazir_oncesi_ikinci_atama_is_suruyor', { timeout: 2000 }, async () => {
  const k = new SahteKanal();
  k.kendiligindenHazir = false;
  const i = WasmIstemcisi.olustur(ac(k));
  void i.atamaBaslat(new ArrayBuffer(1), '{}', () => {});
  const h = await reddedilir(i.atamaBaslat(new ArrayBuffer(1), '{}', () => {}));
  assert.equal(h.kod, K.IS_SURUYOR);
  k.ilet({ tur: 'hazir', surum: '0.1.0' });
  assert.equal(atamaMesajlari(k).length, 1);
});

test('iptal_mesaji_ve_red', { timeout: 2000 }, async () => {
  const k = new SahteKanal();
  const i = await WasmIstemcisi.baslat(ac(k));
  const s = i.atamaBaslat(new ArrayBuffer(1), '{}', () => {});
  const { id } = k.gonderilenler.at(-1) as { id: number };
  k.ilet({ tur: 'kurulumBitti', id });
  i.iptal();
  assert.deepEqual(k.gonderilenler.at(-1), { tur: 'iptal', id });
  assert.equal(i.atamaSuruyor, true);
  k.ilet({ tur: 'iptalEdildi', id });
  assert.equal((await reddedilir(s)).kod, K.IPTAL_EDILDI);
  assert.equal(i.atamaSuruyor, false);
  void i.atamaBaslat(new ArrayBuffer(1), '{}', () => {});
  assert.equal(atamaMesajlari(k).length, 2);
});

test('is_yokken_iptal_sessiz', { timeout: 2000 }, async () => {
  const k = new SahteKanal();
  const i = await WasmIstemcisi.baslat(ac(k));
  const once = k.gonderilenler.length;
  i.iptal();
  assert.equal(k.gonderilenler.length, once);
});

test('kabul_sonrasi_gelen_iptal', { timeout: 2000 }, async () => {
  const k = new SahteKanal();
  const i = await WasmIstemcisi.baslat(ac(k));
  const s = i.atamaBaslat(new ArrayBuffer(1), '{}', () => {});
  const { id } = k.gonderilenler.at(-1) as { id: number };
  k.ilet({ tur: 'kurulumBitti', id });
  i.iptal();
  const r = SONUC();
  k.ilet({ tur: 'atamaBitti', id, ...r });
  k.ilet({ tur: 'iptalEdildi', id });
  assert.deepEqual(await s, r);
  assert.equal(i.atamaSuruyor, false);
});

test('worker_coker_atama_reddedilir', { timeout: 2000 }, async () => {
  const k = new SahteKanal();
  const i = await WasmIstemcisi.baslat(ac(k));
  const s = i.atamaBaslat(new ArrayBuffer(1), '{}', () => {});
  k.cok('x');
  assert.equal((await reddedilir(s)).kod, K.WORKER_HATASI);
  assert.equal(i.atamaSuruyor, false);
});

test('atama_hata_yaniti_atamayi_temizler', { timeout: 2000 }, async () => {
  const k = new SahteKanal();
  const i = await WasmIstemcisi.baslat(ac(k));
  const s = i.atamaBaslat(new ArrayBuffer(1), '{}', () => {});
  const { id } = k.gonderilenler.at(-1) as { id: number };
  k.ilet({ tur: 'hata', id, kod: 'AZAMI_CEKIM_ASILDI', ayrinti: 'a' });
  assert.equal((await reddedilir(s)).kod, 'AZAMI_CEKIM_ASILDI');
  assert.equal(i.atamaSuruyor, false);
});

test('isci_bozuldu_istemciyi_kapatir', { timeout: 2000 }, async () => {
  const k = new SahteKanal();
  const i = await WasmIstemcisi.baslat(ac(k));
  const kapanma: WasmIstemciHatasi[] = [];
  i.onKapandi((n) => kapanma.push(n));
  const s = i.atamaBaslat(new ArrayBuffer(1), '{}', () => {});
  const diger = i.incele(new ArrayBuffer(1));
  k.ilet({ tur: 'isciBozuldu', ayrinti: 'RuntimeError: unreachable' });
  const beklenen = { kod: K.WORKER_HATASI, ayrinti: 'RuntimeError: unreachable' };
  assert.deepEqual(await reddedilir(s), beklenen);
  assert.deepEqual(await reddedilir(diger), beklenen);
  assert.deepEqual(kapanma, [beklenen]);
  assert.equal(k.kapatildi, true);
  assert.equal(i.kapali, true);
  assert.equal(i.atamaSuruyor, false);
  const once = k.gonderilenler.length;
  assert.equal((await reddedilir(i.atamaBaslat(new ArrayBuffer(1), '{}', () => {}))).kod, K.ISTEMCI_KAPALI);
  assert.equal(k.gonderilenler.length, once);
});

test('isci_hata_yaniti_tipli_ve_olumcul', () => {
  // Web tarafının tipli hatası (ör. ANALIZ_YOK): olağan hata yanıtı.
  assert.deepEqual(isciHataYaniti(3, { kod: 'KABUL_YOK', ayrinti: 'a' }), {
    tur: 'hata',
    id: 3,
    kod: 'KABUL_YOK',
    ayrinti: 'a',
  });
  // WASM'ın attığı yapılı hata `{ kod, alanlar, ayrinti_tr, ayrinti_en }`: ayrıntı iki dilde taşınır.
  const alanlar = {
    satir: null,
    sutun: null,
    ornekler: [],
    n_t: 1,
    n_c: 5,
    n: null,
    sayfa: null,
    denenen: [],
    sayfalar: [],
    ayrinti_anahtari: null,
    gosterge: null,
    sinir: null,
    a: null,
    p05_yeter: null,
    diger_sutunlar: [],
    nokta: [],
    virgul: [],
  };
  assert.deepEqual(
    isciHataYaniti(4, { kod: 'GRUP_COK_KUCUK', alanlar, ayrinti_tr: 'n_t: 1, n_c: 5', ayrinti_en: 'n_t: 1, n_c: 5 (en)' }),
    { tur: 'hata', id: 4, kod: 'GRUP_COK_KUCUK', alanlar, ayrinti: { tr: 'n_t: 1, n_c: 5', en: 'n_t: 1, n_c: 5 (en)' } },
  );
  // Görev 4 gözden geçirmesi M1: eksik (undefined) alanlar boş sayılır.
  assert.deepEqual(
    isciHataYaniti(5, { kod: 'GRUP_COK_KUCUK', alanlar: { n_t: 1, n_c: 5 }, ayrinti_tr: '', ayrinti_en: '' }),
    { tur: 'hata', id: 5, kod: 'GRUP_COK_KUCUK', alanlar, ayrinti: { tr: '', en: '' } },
  );
  // WASM tuzağı ve diğer biçimsiz istisnalar: Worker bozuk sayılır.
  const tuzak = new Error('unreachable');
  tuzak.name = 'RuntimeError';
  assert.deepEqual(isciHataYaniti(3, tuzak), { tur: 'isciBozuldu', ayrinti: 'RuntimeError: unreachable' });
  assert.deepEqual(isciHataYaniti(3, 'x'), { tur: 'isciBozuldu', ayrinti: 'x' });
  assert.deepEqual(isciHataYaniti(3, { kod: 5 }), { tur: 'isciBozuldu', ayrinti: '[object Object]' });
});

// --- Faz 2b-2 Görev 2: analizKur, kalanKisi, şablon, kurulum iptali ---

const SEMA = { headers: ['A'], n_rows: 3, columns: [], warnings: [] };
const sonMesaj = (k: SahteKanal) => k.gonderilenler.at(-1) as unknown as { id: number; tur: string };
const analizYanit = (k: SahteKanal, id: number) =>
  k.ilet({ tur: 'sonuc', id, veri: { sema: JSON.stringify(SEMA), girdiOzeti: 'ozet' } });

/** Birden çok kanal açan açıcı: her çağrı yeni bir SahteKanal üretir. */
function cokKanalli(yenidenAcilanlarHazirOlmaz = false): {
  acici: () => { kanal: IsciKanali; wasm: ArrayBuffer };
  kanallar: SahteKanal[];
} {
  const kanallar: SahteKanal[] = [];
  return {
    kanallar,
    acici: () => {
      const k = new SahteKanal();
      if (yenidenAcilanlarHazirOlmaz && kanallar.length > 0) k.kendiligindenHazir = false;
      kanallar.push(k);
      return { kanal: k, wasm: new ArrayBuffer(8) };
    },
  };
}

test('analizKur sema ve girdiOzeti döndürür; ikinci analizKur ilkini değiştirir', { timeout: 2000 }, async () => {
  const k = new SahteKanal();
  const i = await WasmIstemcisi.baslat(ac(k));
  const s1 = i.analizKur(new ArrayBuffer(4), 'A', 1);
  const m1 = sonMesaj(k) as unknown as { tur: string; sayfa: string; baslikSatiri: number; id: number };
  assert.equal(m1.tur, 'analizKur');
  assert.equal(m1.sayfa, 'A');
  analizYanit(k, m1.id);
  assert.deepEqual(await s1, { sema: SEMA, girdiOzeti: 'ozet' });
  const s2 = i.analizKur(new ArrayBuffer(4), 'B', 2);
  const m2 = sonMesaj(k) as unknown as { sayfa: string; baslikSatiri: number; id: number };
  assert.equal(m2.sayfa, 'B');
  assert.equal(m2.baslikSatiri, 2);
  analizYanit(k, m2.id);
  assert.equal((await s2).girdiOzeti, 'ozet');
});

test('kalanKisi ANALIZ_YOK alınca hatırlanan girdiyle analizKur yapıp yeniden dener (tek kez)', { timeout: 2000 }, async () => {
  const k = new SahteKanal();
  const i = await WasmIstemcisi.baslat(ac(k));
  const a = i.analizKur(new Uint8Array([1, 2, 3]).buffer, 'A', 5);
  analizYanit(k, sonMesaj(k).id);
  await a;
  const { sonuc } = i.kalanKisi({ columns: [], missing: 'mean_indicator' });
  k.ilet({ tur: 'hata', id: sonMesaj(k).id, kod: 'ANALIZ_YOK', ayrinti: 'yok' });
  await new Promise((r) => setImmediate(r));
  const kur = sonMesaj(k) as unknown as { tur: string; sayfa: string; baslikSatiri: number; dosya: ArrayBuffer; id: number };
  assert.equal(kur.tur, 'analizKur');
  assert.equal(kur.sayfa, 'A');
  assert.equal(kur.baslikSatiri, 5);
  assert.deepEqual([...new Uint8Array(kur.dosya)], [1, 2, 3]);
  analizYanit(k, kur.id);
  await new Promise((r) => setImmediate(r));
  assert.equal(sonMesaj(k).tur, 'kalanKisi');
  k.ilet({ tur: 'sonuc', id: sonMesaj(k).id, veri: '{"kalan":7,"eksik_nedeniyle":1}' });
  assert.deepEqual(await sonuc, { kalan: 7, eksik_nedeniyle: 1 });
  // İkinci ANALIZ_YOK yeniden denenmez: hata iletilir.
  const { sonuc: s2 } = i.kalanKisi({ columns: [], missing: 'mean_indicator' });
  k.ilet({ tur: 'hata', id: sonMesaj(k).id, kod: 'ANALIZ_YOK', ayrinti: 'yok' });
  await new Promise((r) => setImmediate(r));
  analizYanit(k, sonMesaj(k).id);
  await new Promise((r) => setImmediate(r));
  k.ilet({ tur: 'hata', id: sonMesaj(k).id, kod: 'ANALIZ_YOK', ayrinti: 'yine' });
  assert.equal((await reddedilir(s2)).kod, 'ANALIZ_YOK');
});

test('analizKur sürerken iptal: kanal kapatılır, yeni kanal açılır ve baslat gönderilir; istek IPTAL_EDILDI ile reddedilir', { timeout: 2000 }, async () => {
  const { acici, kanallar } = cokKanalli();
  const i = await WasmIstemcisi.baslat(acici);
  const s = i.analizKur(new ArrayBuffer(4), 'A', 1);
  assert.equal(i.yenidenBaslatiliyor, false);
  i.iptal();
  assert.equal(kanallar.length, 2);
  assert.equal(kanallar[0].kapatildi, true);
  assert.equal(kanallar[1].gonderilenler[0].tur, 'baslat');
  assert.equal(i.yenidenBaslatiliyor, true);
  assert.equal((await reddedilir(s)).kod, K.IPTAL_EDILDI);
  await new Promise((r) => setImmediate(r));
  assert.equal(i.yenidenBaslatiliyor, false);
  assert.equal(i.durum, 'hazir');
  // Hatırlanan girdi silindi: kalanKisi ANALIZ_YOK'u olduğu gibi iletir.
  const { sonuc } = i.kalanKisi({ columns: [], missing: 'mean_indicator' });
  kanallar[1].ilet({ tur: 'hata', id: sonMesaj(kanallar[1]).id, kod: 'ANALIZ_YOK', ayrinti: 'yok' });
  assert.equal((await reddedilir(sonuc)).kod, 'ANALIZ_YOK');
  // Eski kanaldan geç gelen ileti yok sayılır.
  kanallar[0].ilet({ tur: 'isciBozuldu', ayrinti: 'eski' });
  assert.equal(i.kapali, false);
});

test('incele sürerken iptal: Worker yeniden açılır, istek IPTAL_EDILDI ile reddedilir, hatırlanan analiz korunur', { timeout: 2000 }, async () => {
  const { acici, kanallar } = cokKanalli();
  const i = await WasmIstemcisi.baslat(acici);
  const a = i.analizKur(new ArrayBuffer(4), 'A', 1);
  kanallar[0].ilet({ tur: 'sonuc', id: sonMesaj(kanallar[0]).id, veri: { sema: '{}', girdiOzeti: 'x' } });
  await a;
  const s = i.incele(new ArrayBuffer(4));
  i.iptal();
  assert.equal(kanallar.length, 2);
  assert.equal(kanallar[0].kapatildi, true);
  assert.equal((await reddedilir(s)).kod, K.IPTAL_EDILDI);
  await new Promise((r) => setImmediate(r));
  assert.equal(i.durum, 'hazir');
  // Önceki analiz silinmedi: ANALIZ_YOK gelince hatırlanan girdiyle örtük analizKur yapılır.
  const { sonuc } = i.kalanKisi({ columns: [], missing: 'mean_indicator' });
  kanallar[1].ilet({ tur: 'hata', id: sonMesaj(kanallar[1]).id, kod: 'ANALIZ_YOK', ayrinti: 'yok' });
  await new Promise((r) => setImmediate(r));
  assert.equal(sonMesaj(kanallar[1]).tur, 'analizKur');
  kanallar[1].ilet({ tur: 'sonuc', id: sonMesaj(kanallar[1]).id, veri: { sema: '{}', girdiOzeti: 'x' } });
  await new Promise((r) => setImmediate(r));
  kanallar[1].ilet({ tur: 'sonuc', id: sonMesaj(kanallar[1]).id, veri: '{"kalan":1}' });
  assert.deepEqual(await sonuc, { kalan: 1 });
});

test('atamaBaslat kurulumBitti gelmeden iptal: Worker yeniden açılır; geldikten sonra iptal: iptal mesajı gönderilir, kanal kapanmaz', { timeout: 2000 }, async () => {
  const { acici, kanallar } = cokKanalli();
  const i = await WasmIstemcisi.baslat(acici);
  const s = i.atamaBaslat(new ArrayBuffer(1), '{}', { ilerleme: () => {} });
  i.iptal();
  assert.equal(kanallar.length, 2);
  assert.equal(kanallar[0].kapatildi, true);
  assert.equal((await reddedilir(s)).kod, K.IPTAL_EDILDI);
  assert.equal(i.atamaSuruyor, false);

  await new Promise((r) => setImmediate(r));
  const k = kanallar[1];
  let bitti = 0;
  const s2 = i.atamaBaslat(new ArrayBuffer(1), '{}', { ilerleme: () => {}, kurulumBitti: () => bitti++ });
  const { id } = sonMesaj(k);
  k.ilet({ tur: 'kurulumBitti', id });
  assert.equal(bitti, 1);
  i.iptal();
  assert.deepEqual(k.gonderilenler.at(-1), { tur: 'iptal', id });
  assert.equal(k.kapatildi, false);
  assert.equal(kanallar.length, 2);
  k.ilet({ tur: 'iptalEdildi', id });
  assert.equal((await reddedilir(s2)).kod, K.IPTAL_EDILDI);
});

test('yeniden açılma sırasında gelen istek hazir sonrasına kuyruklanır', { timeout: 2000 }, async () => {
  const { acici, kanallar } = cokKanalli(true);
  const i = await WasmIstemcisi.baslat(acici);
  const s = i.analizKur(new ArrayBuffer(4), 'A', 1);
  i.iptal();
  await reddedilir(s);
  const bekleyen = i.analizKur(new ArrayBuffer(4), 'B', 1);
  const yeni = kanallar[1];
  assert.equal(i.yenidenBaslatiliyor, true);
  assert.deepEqual(yeni.gonderilenler.map((m) => m.tur), ['baslat']);
  yeni.ilet({ tur: 'hazir', surum: '0.1.0' });
  assert.deepEqual(yeni.gonderilenler.map((m) => m.tur), ['baslat', 'analizKur']);
  analizYanit(yeni, sonMesaj(yeni).id);
  assert.equal((await bekleyen).girdiOzeti, 'ozet');
});

test('son istek kazanır: aynı anda iki kalanKisi, ilk yanıt geç gelse de çağıran yalnız sonuncuyu kullanır', { timeout: 2000 }, async () => {
  const k = new SahteKanal();
  const i = await WasmIstemcisi.baslat(ac(k));
  const a = i.kalanKisi({ columns: [], missing: 'mean_indicator' });
  const idA = sonMesaj(k).id;
  const b = i.kalanKisi({ columns: [], missing: 'exclude_rows' });
  const idB = sonMesaj(k).id;
  assert.ok(b.istekNo > a.istekNo);
  assert.equal(i.sonKalanIstekNo, b.istekNo);
  k.ilet({ tur: 'sonuc', id: idB, veri: '{"kalan":2,"eksik_nedeniyle":0}' });
  k.ilet({ tur: 'sonuc', id: idA, veri: '{"kalan":9,"eksik_nedeniyle":0}' });
  const kullanilan: number[] = [];
  for (const c of [a, b]) {
    const v = await c.sonuc;
    if (c.istekNo === i.sonKalanIstekNo) kullanilan.push(v.kalan);
  }
  assert.deepEqual(kullanilan, [2]);
});

test('şablon istekleri JSON gidiş-dönüşü yapar', { timeout: 2000 }, async () => {
  const k = new SahteKanal();
  const i = await WasmIstemcisi.baslat(ac(k));
  const sablon = {
    sablon_surumu: 2,
    kimlik_sutunu: null,
    sutunlar: [],
    p_a: '0.01',
    alfa: '0.05',
    eksik: 'mean_indicator',
    grup_etiketleri: ['A', 'B'],
  } as never;
  const y = i.sablonYaz(sablon);
  const m = sonMesaj(k) as unknown as { tur: string; sablon: string; id: number };
  assert.equal(m.tur, 'sablonYaz');
  assert.deepEqual(JSON.parse(m.sablon), sablon);
  k.ilet({ tur: 'sonuc', id: m.id, veri: 'metin' });
  assert.equal(await y, 'metin');
  const o = i.sablonOku(new ArrayBuffer(2));
  k.ilet({ tur: 'sonuc', id: sonMesaj(k).id, veri: JSON.stringify(sablon) });
  assert.deepEqual(await o, sablon);
});

// --- Düzeltme turu 1: analiz nesli, örtük yeniden deneme, durum bildirimi ---

const tik = () => new Promise((r) => setImmediate(r));
const sonAnalizi = (i: WasmIstemcisi) =>
  (i as unknown as { sonAnaliz: { sayfa: string; dosya: ArrayBuffer } | null }).sonAnaliz;
const analizKurlar = (k: SahteKanal) =>
  k.gonderilenler.filter((m) => m.tur === 'analizKur') as unknown as { sayfa: string; id: number }[];

test('yarış: yeniden açılış, kalanKisi, analizKur(X), ANALIZ_YOK -> Worker X ile biter, eski dosya kurulmaz', { timeout: 2000 }, async () => {
  const { acici, kanallar } = cokKanalli();
  const i = await WasmIstemcisi.baslat(acici);
  const w = i.analizKur(new Uint8Array([1]).buffer, 'W', 1);
  analizYanit(kanallar[0], sonMesaj(kanallar[0]).id);
  await w;
  // Atama kurulumu iptal edilir: Worker yeniden açılır, W girdisi hatırlanır.
  const at = i.atamaBaslat(new ArrayBuffer(1), '{}', () => {});
  i.iptal();
  await reddedilir(at);
  await tik();
  const k = kanallar[1];
  const kalan = i.kalanKisi({ columns: [], missing: 'mean_indicator' });
  const kalanId = sonMesaj(k).id;
  const x = i.analizKur(new Uint8Array([2]).buffer, 'X', 1);
  assert.deepEqual(analizKurlar(k).map((m) => m.sayfa), ['X']);
  k.ilet({ tur: 'hata', id: kalanId, kod: 'ANALIZ_YOK', ayrinti: 'yok' });
  await tik();
  analizYanit(k, analizKurlar(k)[0].id);
  await x;
  await tik();
  assert.equal(sonMesaj(k).tur, 'kalanKisi');
  k.ilet({ tur: 'sonuc', id: sonMesaj(k).id, veri: '{"kalan":3,"eksik_nedeniyle":0}' });
  assert.deepEqual(await kalan.sonuc, { kalan: 3, eksik_nedeniyle: 0 });
  assert.deepEqual(analizKurlar(k).map((m) => m.sayfa), ['X']);
  assert.equal(sonAnalizi(i)?.sayfa, 'X');
});

test('başarısız yeni analizKur sonrası kalanKisi eski dosyayı yeniden kurmaz', { timeout: 2000 }, async () => {
  const k = new SahteKanal();
  const i = await WasmIstemcisi.baslat(ac(k));
  const w = i.analizKur(new ArrayBuffer(2), 'W', 1);
  analizYanit(k, sonMesaj(k).id);
  await w;
  const x = i.analizKur(new ArrayBuffer(2), 'X', 1);
  k.ilet({ tur: 'hata', id: sonMesaj(k).id, kod: 'SAYFA_YOK', ayrinti: 'x' });
  assert.equal((await reddedilir(x)).kod, 'SAYFA_YOK');
  assert.equal(sonAnalizi(i), null);
  const { sonuc } = i.kalanKisi({ columns: [], missing: 'mean_indicator' });
  k.ilet({ tur: 'hata', id: sonMesaj(k).id, kod: 'ANALIZ_YOK', ayrinti: 'yok' });
  assert.equal((await reddedilir(sonuc)).kod, 'ANALIZ_YOK');
  assert.equal(analizKurlar(k).length, 2);
});

test('örtük yeniden deneme sırasında iptal: kabul edilmiş sonAnaliz korunur', { timeout: 2000 }, async () => {
  const { acici, kanallar } = cokKanalli();
  const i = await WasmIstemcisi.baslat(acici);
  const w = i.analizKur(new ArrayBuffer(2), 'W', 1);
  analizYanit(kanallar[0], sonMesaj(kanallar[0]).id);
  await w;
  const { sonuc } = i.kalanKisi({ columns: [], missing: 'mean_indicator' });
  kanallar[0].ilet({ tur: 'hata', id: sonMesaj(kanallar[0]).id, kod: 'ANALIZ_YOK', ayrinti: 'yok' });
  await tik();
  assert.equal(sonMesaj(kanallar[0]).tur, 'analizKur');
  i.iptal();
  assert.equal(kanallar.length, 2);
  assert.equal((await reddedilir(sonuc)).kod, K.IPTAL_EDILDI);
  assert.equal(sonAnalizi(i)?.sayfa, 'W');
});

test('onDurumDegisti: yeniden açılış, hazır, çökme sırası', { timeout: 2000 }, async () => {
  const { acici, kanallar } = cokKanalli(true);
  const i = await WasmIstemcisi.baslat(acici);
  const gelen: { durum: string; yenidenBaslatiliyor: boolean }[] = [];
  const kaldir = i.onDurumDegisti((d) => gelen.push(d));
  const s = i.analizKur(new ArrayBuffer(2), 'A', 1);
  i.iptal();
  await reddedilir(s);
  assert.deepEqual(gelen, [{ durum: 'baslatiliyor', yenidenBaslatiliyor: true }]);
  kanallar[1].ilet({ tur: 'hazir', surum: '0.1.0' });
  assert.deepEqual(gelen.at(-1), { durum: 'hazir', yenidenBaslatiliyor: false });
  assert.equal(gelen.length, 2);
  kanallar[1].cok('çöktü');
  assert.deepEqual(gelen.at(-1), { durum: 'kapali', yenidenBaslatiliyor: false });
  assert.equal(gelen.length, 3);
  kaldir();
  assert.equal(i.yenidenBaslatiliyor, false);
});
