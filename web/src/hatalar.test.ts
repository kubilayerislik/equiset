import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import {
  HATA_METINLERI,
  HATA_TABLOSU,
  UYARI_METINLERI,
  TABAKALAMA_KAPALI_METNI,
  tabakalamaKapaliMetni,
  birlestirmeMetni,
  bosAlanlar,
  hataGosterimi,
  hataNesnesi,
  uyariMetni,
} from './hatalar.ts';
import { ISTEMCI_HATA_KODLARI, type CekirdekHatasi, type IstemciHatasi } from './wasm-istemci-cekirdek.ts';
import type { HataAlanlari } from './tipler/cekirdek/HataAlanlari';
import type { HataKodu } from './tipler/cekirdek/HataKodu';
import type { Duzey } from './tipler/cekirdek/Duzey';
import type { TabakaEtiketi } from './tipler/cekirdek/TabakaEtiketi';
import type { Uyari } from './tipler/cekirdek/Uyari';
import { en } from './metin/en.ts';
import { tr } from './metin/tr.ts';

/** Çekirdeğin yapılı hatası: alanlar ve iki dilde ayrıntı (spec §6). */
const ch = (kod: HataKodu, alanlar: Partial<HataAlanlari> = {}, tr = '', en = tr): CekirdekHatasi => ({
  kod,
  alanlar: { ...bosAlanlar(), ...alanlar },
  ayrinti: { tr, en },
});

/** Web tarafının ürettiği hata: tek metin ayrıntı. */
const ih = (kod: string, ayrinti = ''): IstemciHatasi => ({ kod, ayrinti });

/** Üretilen TS dosyasındaki dize değişmezleri (kod listesi). */
function uretilenKodlar(dosya: string, desen: RegExp): string[] {
  const metin = readFileSync(new URL(`./tipler/cekirdek/${dosya}`, import.meta.url), 'utf8');
  return [...metin.matchAll(desen)].map((m) => m[1]!);
}

const YASAK = ['SMD', 'p-değeri', 'M ', 'tohum', 'Tohum'];

function yasakYok(metin: string, nerede: string) {
  for (const y of YASAK) assert.ok(!metin.includes(y), `${nerede}: “${y}” geçmemeli: ${metin}`);
}

/** Her uyarı varyantına bir örnek; yeni varyant eklenince derleme kırılır. */
const ORNEK_UYARILAR = {
  YINELENEN_KIMLIK: {
    kod: 'YINELENEN_KIMLIK',
    sutun: 'No',
    degerler: [
      { deger: '012', satirlar: [2, 5] },
      { deger: '7', satirlar: [3, 9] },
    ],
  },
  SABIT_SUTUN: { kod: 'SABIT_SUTUN', sutun: 'Okul' },
  BOS_SUTUN: { kod: 'BOS_SUTUN', sutun: 'Not' },
  COK_DUZEYLI: { kod: 'COK_DUZEYLI', sutun: 'Şehir', duzey_sayisi: 40 },
  NADIR_DUZEY: { kod: 'NADIR_DUZEY', sutun: 'Şehir', duzeyler: ['Kars', 'Muş'] },
  BIRLESIK_HUCRE: { kod: 'BIRLESIK_HUCRE', bolge_sayisi: 2 },
  HATALI_HUCRE: { kod: 'HATALI_HUCRE', sutun: 'Yaş', satirlar: [4, 8] },
  BOS_SATIR: { kod: 'BOS_SATIR', sayi: 3 },
  YINELENEN_BASLIK: { kod: 'YINELENEN_BASLIK', baslik: 'Yaş', yeni_ad: 'Yaş (2)' },
  HATALI_BASLIK: { kod: 'HATALI_BASLIK', sutun: 3, yeni_ad: 'Sütun C' },
  SAYI_OLMAYAN_DEGER: { kod: 'SAYI_OLMAYAN_DEGER', sutun: 'Maaş', satirlar: [6] },
  EKSIK_NEDENIYLE_DISARIDA: { kod: 'EKSIK_NEDENIYLE_DISARIDA', sayi: 4 },
  TABAKA_BIRLESTIRILDI: { kod: 'TABAKA_BIRLESTIRILDI', ozgun: [{ degerler: ['Kars'] }, { degerler: ['Muş'] }], hedef: 'kucuk' },
  TABAKALAMA_KAPALI: { kod: 'TABAKALAMA_KAPALI' },
  OLCUT_YOK: { kod: 'OLCUT_YOK' },
  RANK_DUSUK: { kod: 'RANK_DUSUK', k_etkin_denge: 5, r_denge: 4 },
  SONLU_OLMAYAN_ISTATISTIK: { kod: 'SONLU_OLMAYAN_ISTATISTIK', degisken: 'Yaş', gosterge: false, alan: 'smd' },
  KULLANILMAYAN_SUTUN_UYARILARI: { kod: 'KULLANILMAYAN_SUTUN_UYARILARI', uyari_sayisi: 7, sutun_sayisi: 2 },
  KAPALI_SUTUN_ATLANDI: { kod: 'KAPALI_SUTUN_ATLANDI', sutun: 'Kilo' },
} satisfies { [K in Uyari['kod']]: Extract<Uyari, { kod: K }> };

test('HataKodu.ts\'teki ve ISTEMCI_HATA_KODLARI\'ndaki her kodun boş olmayan metni var', () => {
  const cekirdek = uretilenKodlar('HataKodu.ts', /"([A-Z_]+)"/g);
  assert.ok(cekirdek.length >= 23, 'kod listesi okunamadı');
  const web = [
    ...Object.values(ISTEMCI_HATA_KODLARI),
    'ANALIZ_YOK',
    'WASM_BASLATILAMADI',
    'BILINMEYEN',
    'OKUMA_IPTAL_EDILDI',
  ];
  const metinler: Record<string, string> = HATA_METINLERI;
  for (const kod of [...cekirdek, ...web]) {
    assert.ok(metinler[kod]?.trim(), `${kod} metni yok`);
    yasakYok(metinler[kod]!, kod);
    // Bilinen her kod kendi metnini gösterir (BILINMEYEN'e düşmez).
    if (kod !== 'BILINMEYEN') assert.notEqual(hataGosterimi(ih(kod)).metin, HATA_METINLERI.BILINMEYEN, kod);
  }
  // Fazladan (artık var olmayan) kod yok.
  assert.deepEqual(Object.keys(metinler).sort(), [...new Set([...cekirdek, ...web])].sort());
});

test('okuma iptali ve atama iptali ayrı metinler', () => {
  assert.equal(hataGosterimi(ih('OKUMA_IPTAL_EDILDI')).metin, 'İptal edildi.');
  assert.equal(
    hataGosterimi(ih('IPTAL_EDILDI')).metin,
    'İptal edildi. Ayarları değiştirip yeniden deneyebilirsiniz.',
  );
});

test('Uyari.ts\'teki her kod için uyarı metni var', () => {
  const kodlar = uretilenKodlar('Uyari.ts', /"kod": "([A-Z_]+)"/g);
  assert.ok(kodlar.length >= 18, 'uyarı listesi okunamadı');
  assert.deepEqual(Object.keys(ORNEK_UYARILAR).sort(), [...kodlar].sort());
  assert.deepEqual(Object.keys(UYARI_METINLERI).sort(), [...kodlar].sort());
  for (const u of Object.values(ORNEK_UYARILAR) as Uyari[]) {
    for (const metin of [uyariMetni(u), uyariMetni(u, ['Deney', 'Kontrol'])]) {
      assert.ok(metin.trim(), `${u.kod} metni boş`);
      assert.ok(!metin.includes('undefined'), `${u.kod}: ${metin}`);
      assert.ok(!metin.includes('[object'), `${u.kod}: ${metin}`);
      yasakYok(metin, u.kod);
    }
  }
});

test('yeni hata kodlarının metinleri birebir', () => {
  assert.equal(
    HATA_METINLERI.SABLON_SURUMU_YENI,
    "Bu ayar dosyası Equiset'in daha yeni bir sürümüyle oluşturulmuş. Equiset'in güncel sürümünü kullanın.",
  );
  assert.equal(HATA_METINLERI.SABLON_OKUNAMADI, 'Bu dosya bir Equiset ayar dosyası ya da sonuç dosyası olarak okunamadı.');
  assert.equal(HATA_METINLERI.PARAMETRELER_OKUNAMADI, 'Bu Excel dosyasında Equiset ayarları bulunamadı.');
  assert.equal(
    HATA_METINLERI.BICIM_SURUMU_YENI,
    "Bu sonuç dosyası Equiset'in daha yeni bir sürümüyle oluşturulmuş. Equiset'in güncel sürümünü kullanın.",
  );
});

test('SABLON_OKUNAMADI teknik ayrıntıyı ayrı döndürür', () => {
  const ayrinti = 'missing field `sablon_surumu` at line 1 column 2';
  assert.deepEqual(hataGosterimi(ch('SABLON_OKUNAMADI', {}, ayrinti)), {
    metin: 'Bu dosya bir Equiset ayar dosyası ya da sonuç dosyası olarak okunamadı.',
    kod: 'SABLON_OKUNAMADI',
    sinif: 'yonlendirme',
    teknik: ayrinti,
  });
});

test('teknik ayrıntı arayüzün diline göre seçilir (aynı girdi, iki dil)', () => {
  const h = ch('SABLON_OKUNAMADI', { ayrinti_anahtari: 'baslik_yinelenmis' }, 'başlık yinelenmiş: Yaş', 'duplicate header: Yaş');
  assert.equal(hataGosterimi(h).teknik, 'başlık yinelenmiş: Yaş', 'varsayılan dil Türkçe');
  assert.equal(hataGosterimi(h, 'tr').teknik, 'başlık yinelenmiş: Yaş');
  assert.equal(hataGosterimi(h, 'en').teknik, 'duplicate header: Yaş');
  assert.equal(hataGosterimi(h, 'en').kod, 'SABLON_OKUNAMADI');
  // Web tarafının hatasında tek ayrıntı vardır; iki dilde aynıdır.
  assert.equal(hataGosterimi(ih('WORKER_HATASI', 'RuntimeError: x'), 'en').teknik, 'RuntimeError: x');
  // Biçimli iletide sayılar ve adlar iki dilde de alanlardan gelir.
  const k = ch('GRUP_COK_KUCUK', { n_t: 1, n_c: 5 }, 'n_t: 1, n_c: 5');
  for (const dil of ['tr', 'en'] as const) {
    const g = hataGosterimi(k, dil);
    assert.ok(g.metin.includes('1') && g.metin.includes('5'), g.metin);
    assert.equal(g.teknik, null);
  }
});

test('boş ayrıntıda teknik null; bilinmeyen kod BILINMEYEN metnini alır ama kendi kodunu korur', () => {
  assert.equal(hataGosterimi(ih('BOS_DOSYA')).teknik, null);
  assert.equal(hataGosterimi(ch('BOS_DOSYA')).teknik, null);
  const g = hataGosterimi(ih('YOK_BOYLE', 'x'));
  assert.equal(g.metin, HATA_METINLERI.BILINMEYEN);
  assert.equal(g.kod, 'YOK_BOYLE');
  assert.equal(g.teknik, 'x');
});

test('HUCRE_COK_UZUN satır ve sütunu alanlardan alır; yoksa genel metin', () => {
  const g = hataGosterimi(ch('HUCRE_COK_UZUN', { satir: 12, sutun: 'C' }, 'satır: 12, sütun: C, uzunluk: 40000'));
  assert.match(g.metin, /^12\. satırın C sütunundaki hücre /);
  assert.match(hataGosterimi(ch('HUCRE_COK_UZUN', { satir: 7 })).metin, /^7\. satırdaki bir hücre /);
  assert.equal(g.teknik, null, 'cümleye çevrilen ayrıntı ayrıca gösterilmez');
  assert.equal(hataGosterimi(ch('HUCRE_COK_UZUN')).metin, HATA_METINLERI.HUCRE_COK_UZUN);
  // Ayrıntı metni ayrıştırılmaz (düzenli ifade yok): alan yoksa genel metin.
  const metinden = hataGosterimi(ch('HUCRE_COK_UZUN', {}, 'satır: 12, sütun: C, uzunluk: 40000'));
  assert.equal(metinden.metin, HATA_METINLERI.HUCRE_COK_UZUN);
});

test('ONDALIK_AYIRICI_CELISKI sütun adını alanlardan alır (adda “;” olsa da)', () => {
  const g = hataGosterimi(
    ch(
      'ONDALIK_AYIRICI_CELISKI',
      { sutun: 'Maaş; Ek', ornekler: ['12.5', '3,5'] },
      'sütun: Maaş; Ek; nokta örnekleri: 12.5; virgül örnekleri: 3,5',
    ),
  );
  assert.match(g.metin, /^“Maaş; Ek” sütununda /);
  // Tasarım §5.2: kutu da Devam nedeni gibi bilgiyi kapatmayı önerir.
  assert.match(g.metin, /; bu bilgiyi kapatın ya da dosyayı düzeltin\.$/);
  assert.match(HATA_METINLERI.ONDALIK_AYIRICI_CELISKI, /; bu bilgiyi kapatın ya da dosyayı düzeltin\.$/);
  assert.equal(g.teknik, null);
  // Ad ayrıntı metninden değil alanlardan gelir.
  const alandan = hataGosterimi(ch('ONDALIK_AYIRICI_CELISKI', { sutun: 'Boy' }, 'sütun: Maaş; nokta örnekleri: 1.5; virgül örnekleri: 2,5'));
  assert.match(alandan.metin, /^“Boy” sütununda /);
  const bozuk = hataGosterimi(ch('ONDALIK_AYIRICI_CELISKI', {}, 'bozuk'));
  assert.equal(bozuk.teknik, 'bozuk');
  assert.equal(bozuk.metin, HATA_METINLERI.ONDALIK_AYIRICI_CELISKI);
});

test('GRUP_COK_KUCUK ve GRUP_BUYUKLUGU_ASIMI sayıları alanlardan gösterir', () => {
  const k = hataGosterimi(ch('GRUP_COK_KUCUK', { n_t: 1, n_c: 5 })).metin;
  assert.ok(k.includes('1') && k.includes('5') && k.includes('en az 2'), k);
  const a = hataGosterimi(ch('GRUP_BUYUKLUGU_ASIMI', { n_t: 30, n_c: 25, n: 50 })).metin;
  assert.ok(a.includes('30') && a.includes('25') && a.includes('55') && a.includes('50'), a);
  for (const m of [k, a]) yasakYok(m, 'grup');
  assert.equal(hataGosterimi(ch('GRUP_COK_KUCUK')).metin, HATA_METINLERI.GRUP_COK_KUCUK);
  // Ayrıntı metni ayrıştırılmaz.
  assert.equal(hataGosterimi(ch('GRUP_COK_KUCUK', {}, 'n_t: 1, n_c: 5')).metin, HATA_METINLERI.GRUP_COK_KUCUK);
});

test('uyarı örnek metinleri', () => {
  assert.equal(uyariMetni(ORNEK_UYARILAR.HATALI_BASLIK), '3. sütunun başlığı okunamadı; “Sütun C” adı verildi.');
  assert.equal(
    uyariMetni(ORNEK_UYARILAR.KULLANILMAYAN_SUTUN_UYARILARI),
    'Kullanılmayan 2 sütunda 7 okuma uyarısı var.',
  );
  assert.equal(
    uyariMetni(ORNEK_UYARILAR.SONLU_OLMAYAN_ISTATISTIK),
    '“Yaş” için bir istatistik hesaplanamadı ve “—” gösterildi.',
  );
  assert.ok(uyariMetni(ORNEK_UYARILAR.EKSIK_NEDENIYLE_DISARIDA, ['Deney', 'Kontrol']).includes('“Deney”'));
  assert.equal(
    uyariMetni(ORNEK_UYARILAR.KAPALI_SUTUN_ATLANDI),
    '“Kilo” sütununun ondalık ayırıcısı belirlenemediği için bu sütun APA tablosuna alınmadı. Bilgiler adımında ayırıcıyı seçerseniz tabloya girer.',
  );
});

test('sonlu olmayan istatistik uyarısında gösterge adı ekranın dilindedir', () => {
  const u = { kod: 'SONLU_OLMAYAN_ISTATISTIK', degisken: 'Age', gosterge: true, alan: 'smd' } as const;
  const metin = (m?: typeof en) => uyariMetni(u, undefined, undefined, undefined, m);
  assert.equal(metin(en), 'A statistic for “Missing: Age” could not be computed and “—” was shown.');
  assert.equal(metin(), '“Eksik: Age” için bir istatistik hesaplanamadı ve “—” gösterildi.');
});

// Genel İngilizce kuralı (proje sahibi, 27 Aralık 2026): "(rows …)" kalıplarında tek satırda
// "row", birden çokta "rows".
test('İngilizce satır listesi: tek satırda "row", birden çokta "rows"', () => {
  const e = (u: Uyari) => uyariMetni(u, undefined, undefined, undefined, en);
  assert.ok(e({ kod: 'HATALI_HUCRE', sutun: 'Age', satirlar: [4] }).includes('(row 4)'));
  assert.ok(e({ kod: 'HATALI_HUCRE', sutun: 'Age', satirlar: [4, 7] }).includes('(rows 4, 7)'));
  assert.ok(e({ kod: 'SAYI_OLMAYAN_DEGER', sutun: 'Age', satirlar: [9] }).includes('(row 9)'));
  assert.ok(e({ kod: 'SAYI_OLMAYAN_DEGER', sutun: 'Age', satirlar: [9, 10] }).includes('(rows 9, 10)'));
  assert.equal(en.uyari.kimlikOrnegi('x', '3', 1), '“x” (row 3)');
  assert.equal(en.uyari.kimlikOrnegi('x', '3, 5', 2), '“x” (rows 3, 5)');
  // Türkçe değişmez.
  assert.ok(uyariMetni({ kod: 'HATALI_HUCRE', sutun: 'Yaş', satirlar: [4] }).includes('(satır 4)'));
});

test('uzun satır listeleri kısaltılır', () => {
  const satirlar = Array.from({ length: 30 }, (_, i) => i + 2);
  const m = uyariMetni({ kod: 'HATALI_HUCRE', sutun: 'Yaş', satirlar });
  assert.ok(m.includes('2, 3, 4'), m);
  assert.ok(!m.includes('31'), m);
  assert.ok(m.includes('20 satır daha'), m);
});

test('ONDALIK_AYIRICI_BELIRSIZ sütun adını gösterir; biçim tutmazsa genel metin', () => {
  const g = hataGosterimi(
    ch(
      'ONDALIK_AYIRICI_BELIRSIZ',
      { sutun: 'Maaş', ornekler: ['12.500', '9.800'] },
      'sütun: Maaş; örnekler: 12.500, 9.800',
    ),
  );
  assert.equal(
    g.metin,
    '“Maaş” sütunundaki sayıların nasıl okunacağı belirsiz; Bilgiler ekranında bu sütun için bir seçim yapın.',
  );
  assert.equal(g.teknik, null);
  assert.equal(hataGosterimi(ch('ONDALIK_AYIRICI_BELIRSIZ', {}, 'x')).metin, HATA_METINLERI.ONDALIK_AYIRICI_BELIRSIZ);
});

test('denge hassasiyeti önerisi seçeneğin sayısal adıyla (“0,05”) yazılır (proje sahibi)', () => {
  for (const kod of ['AZAMI_CEKIM_ASILDI', 'KABUL_YOK'] as const) {
    assert.ok(HATA_METINLERI[kod].includes('Denge hassasiyetini “0,05”'), kod);
    assert.ok(!HATA_METINLERI[kod].includes('Normal'), kod);
  }
});

// K1 (proje sahibi, 27 Aralık 2026): ileti göstergenin türüne göre seçilir; R3'te "0,05"
// önerisi yalnızca 0,05'teki eşik yetiyorsa (`p05_yeter`) yazılır.
test('ESIK_ULASILAMAZ: R0–R3b gösterge türüne ve p05_yeter alanına göre, iki dilde', () => {
  const esik = (alanlar: Partial<HataAlanlari>, dil: 'tr' | 'en') =>
    hataGosterimi(ch('ESIK_ULASILAMAZ', { sinir: 0.3, a: 0.02, ...alanlar }, 'x'), dil);
  const evet: Duzey = 'Evet';
  for (const [dil, m] of [['tr', tr], ['en', en]] as const) {
    const r0 = esik({}, dil);
    assert.equal(r0.metin, m.hata.metinler.ESIK_ULASILAMAZ);
    assert.equal(r0.teknik, null);
    assert.equal(r0.sinif, 'yonlendirme');
    assert.equal(esik({ sutun: 'Yaş', gosterge: 'eksik', p05_yeter: true }, dil).metin, m.hata.esikEksik('Yaş'));
    assert.equal(
      esik({ sutun: 'Durum', gosterge: { secenek: { ozel: 'eksik' } }, p05_yeter: true }, dil).metin,
      m.hata.esikEksikSecenek('Durum'),
    );
    assert.equal(
      esik({ sutun: 'Durum', gosterge: { secenek: evet }, p05_yeter: true }, dil).metin,
      m.hata.esikSecenekHassasiyet('Durum', 'Evet'),
    );
    assert.equal(
      esik({ sutun: 'Durum', gosterge: { secenek: evet }, p05_yeter: false }, dil).metin,
      m.hata.esikSecenek('Durum', 'Evet'),
    );
    // Alan gelmezse öneri yazılmaz (R3b).
    assert.equal(
      esik({ sutun: 'Durum', gosterge: { secenek: evet } }, dil).metin,
      m.hata.esikSecenek('Durum', 'Evet'),
    );
    // İşaretli düzey arayüzün dilindeki adıyla.
    assert.equal(
      esik({ sutun: 'Durum', gosterge: { secenek: { ozel: 'diger' } }, p05_yeter: false }, dil).metin,
      m.hata.esikSecenek('Durum', m.deger.diger),
    );
  }
  // R1/R2'de üç çözüm; R3'te «Gruplara alma» ve boş hücre önerisi yok; R3b'de "0,05" yok.
  const r1 = esik({ sutun: 'Yaş', gosterge: 'eksik' }, 'tr').metin;
  for (const cozum of ['Boş hücreleri doldurun', '«Gruplara alma»', 'bu bilgiyi kapatın']) assert.ok(r1.includes(cozum), cozum);
  const r3a = esik({ sutun: 'D', gosterge: { secenek: evet }, p05_yeter: true }, 'tr').metin;
  const r3b = esik({ sutun: 'D', gosterge: { secenek: evet }, p05_yeter: false }, 'tr').metin;
  for (const r3 of [r3a, r3b]) assert.ok(!r3.includes('Gruplara alma') && !r3.includes('Boş hücre'), r3);
  assert.ok(r3a.includes('“0,05”') && !r3b.includes('0,05'), r3b);
  // İngilizcede arayüz öğeleri “…” içinde.
  for (const m of [en.hata.esikEksik('A'), en.hata.esikEksikSecenek('A'), en.hata.esikSecenekHassasiyet('A', 'B'), en.hata.esikSecenek('A', 'B'), en.hata.metinler.ESIK_ULASILAMAZ]) {
    assert.ok(!m.includes('«'), m);
  }
});

// Görev 12b (proje sahibi, 27 Aralık 2026): engelleyen başka bilgiler de varsa iletinin sonuna
// liste cümlesi eklenir; uzun liste "ve {n} tane daha" ile kısalır.
test('ESIK_ULASILAMAZ: öteki engelleyen bilgiler iletinin sonundaki cümlede, iki dilde', () => {
  const esik = (alanlar: Partial<HataAlanlari>, dil: 'tr' | 'en') =>
    hataGosterimi(ch('ESIK_ULASILAMAZ', { sinir: 0.3, a: 0.02, ...alanlar }, 'x'), dil).metin;
  const evet: Duzey = 'Evet';
  for (const [dil, m] of [['tr', tr], ['en', en]] as const) {
    // İki engelleyen bilgi: ilk bilginin satırı ve liste cümlesi.
    assert.equal(
      esik({ sutun: 'A', gosterge: { secenek: evet }, p05_yeter: true, diger_sutunlar: ['B'] }, dil),
      `${m.hata.esikSecenekHassasiyet('A', 'Evet')} ${m.hata.esikDiger(m.uyari.tirnak('B'))}`,
    );
    // Biri 0,05'te çözülen, öbürü çözülmeyen iki bilgi: çekirdek p05_yeter'i yanlış verir → R3b.
    assert.equal(
      esik({ sutun: 'A', gosterge: { secenek: evet }, p05_yeter: false, diger_sutunlar: ['B'] }, dil),
      `${m.hata.esikSecenek('A', 'Evet')} ${m.hata.esikDiger(m.uyari.tirnak('B'))}`,
    );
    // R1 ve R2'ye de eklenir; liste sütun sırasıyla.
    assert.equal(
      esik({ sutun: 'Yaş', gosterge: 'eksik', diger_sutunlar: ['B', 'C'] }, dil),
      `${m.hata.esikEksik('Yaş')} ${m.hata.esikDiger(`${m.uyari.tirnak('B')}, ${m.uyari.tirnak('C')}`)}`,
    );
    // Tek engelleyen bilgi: cümle yok.
    assert.equal(esik({ sutun: 'Yaş', gosterge: 'eksik', diger_sutunlar: [] }, dil), m.hata.esikEksik('Yaş'));
    // Uzun liste: ilk 10 bilgi ve "ve {n} tane daha".
    const adlar = Array.from({ length: 12 }, (_, i) => `S${i + 1}`);
    const uzun = esik({ sutun: 'Yaş', gosterge: 'eksik', diger_sutunlar: adlar }, dil);
    const ilk10 = adlar.slice(0, 10).map(m.uyari.tirnak).join(', ');
    assert.equal(uzun, `${m.hata.esikEksik('Yaş')} ${m.hata.esikDiger(m.uyari.listeKalan(ilk10, 2))}`);
  }
  assert.ok(
    esik({ sutun: 'A', gosterge: 'eksik', diger_sutunlar: ['B'] }, 'tr').endsWith(
      ' Aynı sorun şu bilgilerde de var: “B”.',
    ),
  );
  assert.ok(
    esik({ sutun: 'A', gosterge: 'eksik', diger_sutunlar: ['B'] }, 'en').endsWith(' The same problem also affects: “B”.'),
  );
});

// Görev 12b (proje sahibi, 27 Aralık 2026): hassasiyet zaten 0,05 iken "0,05 yapın" önerisi yok.
test('AZAMI_CEKIM_ASILDI: hassasiyet 0,05 iken ayrı biçim, öteki hassasiyetlerde genel metin; iki dilde', () => {
  const h = ch('AZAMI_CEKIM_ASILDI', { n: 200 }, 'çekim: 1000000, r: 3, K: 4, N: 200');
  for (const [dil, m] of [['tr', tr], ['en', en]] as const) {
    const g05 = hataGosterimi(h, dil, { hassasiyet: '0.05' });
    assert.equal(g05.metin, m.hata.azamiCekim05);
    assert.equal(g05.teknik, null);
    assert.equal(g05.sinif, 'yonlendirme');
    for (const hassasiyet of ['0.01', '0.001'] as const) {
      assert.equal(hataGosterimi(h, dil, { hassasiyet }).metin, m.hata.metinler.AZAMI_CEKIM_ASILDI);
    }
    // Hassasiyet bilinmiyorsa genel metin.
    assert.equal(hataGosterimi(h, dil).metin, m.hata.metinler.AZAMI_CEKIM_ASILDI);
  }
  assert.equal(
    tr.hata.azamiCekim05,
    'Yeterince dengeli gruplar bulunamadı. Az kişili seçeneği ya da boş hücresi olan bilgileri kapatmayı deneyin.',
  );
  assert.equal(
    en.hata.azamiCekim05,
    'No sufficiently balanced groups were found. Try turning off variables that have small categories or empty cells.',
  );
  // Öteki kodlar hassasiyete bakmaz.
  assert.equal(
    hataGosterimi(ch('KABUL_YOK'), 'tr', { hassasiyet: '0.05' }).metin,
    HATA_METINLERI.KABUL_YOK,
  );
});

test('grup sayıları cümleye çevrilince teknik null; AZAMI_CEKIM_ASILDI ayrıntısı hiç gösterilmez', () => {
  assert.equal(hataGosterimi(ch('GRUP_COK_KUCUK', { n_t: 1, n_c: 5 }, 'n_t: 1, n_c: 5')).teknik, null);
  assert.equal(
    hataGosterimi(ch('GRUP_BUYUKLUGU_ASIMI', { n_t: 30, n_c: 25, n: 50 }, 'n_t: 30, n_c: 25, n: 50')).teknik,
    null,
  );
  const a = hataGosterimi(ch('AZAMI_CEKIM_ASILDI', { n: 200 }, 'çekim: 1000000, r: 3, K: 4, N: 200'));
  assert.equal(a.teknik, null);
  assert.equal(a.metin, HATA_METINLERI.AZAMI_CEKIM_ASILDI);
  // Biçimlenmemiş kodlar ayrıntıyı korur.
  assert.equal(hataGosterimi(ch('OKUNAMADI', {}, 'zip hatası')).teknik, 'zip hatası');
});

const TK_SON =
  'Orantılı dağıtım gerekiyorsa az kişili seçenekleri birleştirmeyi ya da “orantılı dağıt” kutusunu daha az bilgide işaretlemeyi deneyin.';
const OLCUT_SON =
  'Seçtiğiniz bilgiler ya herkeste aynı ya da orantılı dağıtılan bilgilerle zaten belirleniyor. Başka bilgilerin de dengelenmesini istiyorsanız Bilgiler adımından ekleyin.';

test('tasarımda sabitlenen metinler birebir', () => {
  assert.equal(HATA_METINLERI.IPTAL_EDILDI, 'İptal edildi. Ayarları değiştirip yeniden deneyebilirsiniz.');
  const olcut = { kod: 'OLCUT_YOK' } as const;
  assert.equal(
    uyariMetni(olcut),
    `Dengelenecek ek bir bilgi kalmadığı için gruplar ek bir denge araması yapılmadan oluşturuldu. ${OLCUT_SON}`,
  );
  assert.equal(
    uyariMetni(olcut, undefined, undefined, { tabakaSutunlari: [] }),
    `Dengelenecek bir bilgi kalmadığı için gruplar yalnızca rastgele oluşturuldu. ${OLCUT_SON}`,
  );
  assert.equal(
    uyariMetni(olcut, undefined, undefined, { tabakaSutunlari: ['İl'] }),
    `Dengelenecek ek bir bilgi kalmadı. Gruplar seçtiğiniz bilgilere göre orantılı dağıtıldı; geri kalanı rastgele belirlendi. ${OLCUT_SON}`,
  );
});

test('OLCUT_YOK: tabakalama çöktüyse "orantılı dağıtıldı" denmez', () => {
  const m = uyariMetni({ kod: 'OLCUT_YOK' }, undefined, undefined, { tabakaSutunlari: ['İl'], tabakalamaEtkin: false });
  assert.equal(m, `Dengelenecek bir bilgi kalmadığı için gruplar yalnızca rastgele oluşturuldu. ${OLCUT_SON}`);
  assert.ok(!m.includes('orantılı dağıtıldı'));
});

test('TABAKALAMA_KAPALI metni: bağlamsız, tek ve çok sütun', () => {
  const u = { kod: 'TABAKALAMA_KAPALI' } as const;
  const ortak = 'bazı seçenekler çok az kişide olduğu için gruplar';
  assert.equal(
    uyariMetni(u),
    `Orantılı dağıtım yapılamadı: ${ortak} bu bilgiye göre bölünemedi. Bu bilgi yine de diğerleriyle birlikte dengelendi. ${TK_SON}`,
  );
  assert.equal(TABAKALAMA_KAPALI_METNI, uyariMetni(u));
  const tek = `“İl” bilgisine göre orantılı dağıtım yapılamadı: ${ortak} bu bilgiye göre bölünemedi. Bu bilgi yine de diğerleriyle birlikte dengelendi. ${TK_SON}`;
  assert.equal(uyariMetni(u, undefined, undefined, { tabakaSutunlari: ['İl'] }), tek);
  assert.equal(tabakalamaKapaliMetni(['İl']), tek);
  assert.equal(
    uyariMetni(u, undefined, undefined, { tabakaSutunlari: ['İl', 'Cinsiyet'] }),
    `“İl” ve “Cinsiyet” bilgilerine göre orantılı dağıtım yapılamadı: ${ortak} bu bilgilere göre bölünemedi. Bu bilgiler yine de diğerleriyle birlikte dengelendi. ${TK_SON}`,
  );
  // Bağlam var ama tabaka sütunu yok: bağlamsız biçim.
  assert.equal(uyariMetni(u, undefined, undefined, { tabakaSutunlari: [] }), uyariMetni(u));
});

test('COK_DUZEYLI metni (kesin metin K5, proje sahibi 27 Aralık 2026)', () => {
  assert.equal(
    uyariMetni({ kod: 'COK_DUZEYLI', sutun: 'Okul', duzey_sayisi: 37 }),
    '“Okul” sütununda 37 farklı seçenek var. Bu kadar çok seçenek öteki bilgilerin dengesini zayıflatabilir; bu bilgiyi açmadan önce az kişili seçenekleri birleştirmeyi düşünün.',
  );
});

test('düzeltilen uyarı metinleri', () => {
  assert.equal(
    uyariMetni({ kod: 'BIRLESIK_HUCRE', bolge_sayisi: 2 }),
    "Dosyada 2 birleştirilmiş alan var. Birleştirilen alandaki değer, alanın kapsadığı bütün hücrelere yazıldı. Bu doğru değilse birleştirmeyi Excel'de kaldırıp her satıra kendi değerini yazın.",
  );
  assert.equal(
    uyariMetni({ kod: 'BIRLESIK_HUCRE', bolge_sayisi: 1 }),
    "Dosyada bir birleştirilmiş alan var. Birleştirilen alandaki değer, alanın kapsadığı bütün hücrelere yazıldı. Bu doğru değilse birleştirmeyi Excel'de kaldırıp her satıra kendi değerini yazın.",
  );
  assert.ok(uyariMetni({ kod: 'BIRLESIK_HUCRE', bolge_sayisi: 1200 }).startsWith('Dosyada 1.200 birleştirilmiş alan var.'));
  assert.equal(
    uyariMetni({ kod: 'RANK_DUSUK', k_etkin_denge: 5, r_denge: 4 }),
    'Seçtiğiniz bilgilerden bazıları birbirini tekrarlıyor: biri bilinince diğeri de biliniyor. Bunlar dengelemeye bir kez katıldı; bu sonucu etkilemez. İsterseniz tekrarlayan bilgilerden birini kapatabilirsiniz.',
  );
});

// Çekirdeğin hedef etiketleri (crates/core/src/strata.rs `TabakaEtiketi`; spec §4.3): havuz kendi
// tabakası olursa `kucuk`; havuz en küçük normal tabakaya katılırsa `kucuk_arti` (o tabakanın
// düzeyleri) ve `ozgun` sonunda o normal tabaka; çökmede `tum`. Çok sütunlu etiketler " × " ile yazılır.
const d = (...duzeyler: Duzey[]): TabakaEtiketi => ({ degerler: duzeyler });
const BIRLESTIRME_ORNEKLERI: { ozgun: TabakaEtiketi[]; hedef: TabakaEtiketi; normal: string | null; beklenen: string }[] = [
  {
    ozgun: [d('Bursa'), d('Trabzon')],
    hedef: 'kucuk',
    normal: null,
    beklenen: '“Bursa” ve “Trabzon” seçeneklerinde az kişi olduğu için bu seçenekler “Az kişili seçenekler” adıyla birlikte orantılı dağıtıldı.',
  },
  {
    ozgun: [d('Bursa')],
    hedef: 'kucuk',
    normal: null,
    beklenen: '“Bursa” seçeneğinde az kişi olduğu için bu seçenek “Az kişili seçenekler” adıyla ayrı olarak orantılı dağıtıldı.',
  },
  {
    ozgun: [d('Trabzon'), d('İzmir')],
    hedef: { kucuk_arti: ['İzmir'] },
    normal: 'İzmir',
    beklenen: '“Trabzon” seçeneğinde az kişi olduğu için “İzmir” ile birlikte orantılı dağıtıldı.',
  },
  {
    ozgun: [d('Bursa'), d('Rize'), d('Trabzon'), d('İzmir')],
    hedef: { kucuk_arti: ['İzmir'] },
    normal: 'İzmir',
    beklenen: '“Bursa”, “Rize” ve “Trabzon” seçeneklerinde az kişi olduğu için “İzmir” ile birlikte orantılı dağıtıldı.',
  },
  {
    ozgun: [d('Bursa', 'Erkek'), d('Bursa', 'Kadın'), d('İzmir', 'Kadın')],
    hedef: { kucuk_arti: ['İzmir', 'Kadın'] },
    normal: 'İzmir × Kadın',
    beklenen:
      '“Bursa × Erkek” ve “Bursa × Kadın” seçeneklerinde az kişi olduğu için “İzmir × Kadın” ile birlikte orantılı dağıtıldı.',
  },
  {
    // İşaretli düzeyler arayüzün metniyle yazılır.
    ozgun: [d({ ozel: 'eksik' }), d({ ozel: 'dogru' }), d('İzmir')],
    hedef: { kucuk_arti: ['İzmir'] },
    normal: 'İzmir',
    beklenen: '“Eksik” ve “DOĞRU” seçeneklerinde az kişi olduğu için “İzmir” ile birlikte orantılı dağıtıldı.',
  },
  {
    ozgun: [d('Bursa'), d('Trabzon'), d('İzmir')],
    hedef: 'tum',
    normal: 'İzmir',
    beklenen: 'Seçeneklerde gruplara bölünecek kadar kişi olmadığı için bu bilgi orantılı dağıtılamadı.',
  },
];

test('TABAKA_BIRLESTIRILDI: çekirdeğin her etiket biçiminde düz Türkçe, “tabaka” yok, normal seçenek “az kişi” sayılmaz', () => {
  for (const o of BIRLESTIRME_ORNEKLERI) {
    const m = uyariMetni({ kod: 'TABAKA_BIRLESTIRILDI', ozgun: o.ozgun, hedef: o.hedef });
    assert.equal(m, o.beklenen);
    assert.doesNotMatch(m, /tabaka/i, m);
    if (o.normal !== null) {
      const azKisi = m.split('az kişi')[0];
      assert.ok(!azKisi.includes(`“${o.normal}”`), `normal seçenek az kişili sayılmamalı: ${m}`);
    }
  }
  // Ekranın cümlesi aynı işlevden gelir (çökmede ekranda cümle yok: TABAKALAMA_KAPALI anlatır).
  assert.equal(birlestirmeMetni({ ozgun: [d('Bursa')], hedef: 'tum' }), null);
});

test('TABAKA_BIRLESTIRILDI: verideki "Az kişili seçenekler" değeri hedef sanılmaz', () => {
  // Bugünkü yapıda düz değer bir özgün tabakadır; metni ayrıştırılmaz.
  assert.equal(birlestirmeMetni({ ozgun: [d('Bursa')], hedef: d('Az kişili seçenekler') }), null);
});

test('NADIR_DUZEY: işaretli düzeyler arayüzün metniyle', () => {
  const m = uyariMetni({ kod: 'NADIR_DUZEY', sutun: 'Onay', duzeyler: [{ ozel: 'dogru' }, 'x'] });
  assert.match(m, /“DOĞRU”, “x”/);
});

test('DEGISKEN_SAYISI_COK_FAZLA ayrıntısı (çekirdeğin sayıları) ekranda gösterilmez', () => {
  const g = hataGosterimi(ch('DEGISKEN_SAYISI_COK_FAZLA', {}, 'K: 120, N: 80'));
  assert.equal(g.metin, HATA_METINLERI.DEGISKEN_SAYISI_COK_FAZLA);
  assert.equal(g.teknik, null);
});

test('hataNesnesi: tipli hata korunur; başka değerler BILINMEYEN olur', () => {
  assert.deepEqual(hataNesnesi({ kod: 'OKUNAMADI', ayrinti: 'x' }), { kod: 'OKUNAMADI', ayrinti: 'x' });
  assert.deepEqual(hataNesnesi({ kod: 'IC_HATA' }), { kod: 'IC_HATA', ayrinti: '' });
  assert.deepEqual(hataNesnesi({ kod: 7, ayrinti: 3 }), { kod: '7', ayrinti: '3' });
  assert.deepEqual(hataNesnesi(new Error('bozuk')), { kod: 'BILINMEYEN', ayrinti: 'Error: bozuk' });
  assert.deepEqual(hataNesnesi(null), { kod: 'BILINMEYEN', ayrinti: 'null' });
  // Çekirdeğin yapılı hatası alanları ve iki dildeki ayrıntısıyla korunur.
  const c = ch('GRUP_COK_KUCUK', { n_t: 1, n_c: 5 }, 'n_t: 1, n_c: 5');
  assert.deepEqual(hataNesnesi(c), c);
});

test('SAYI_OLMAYAN_DEGER: okuma ayrıntısı varsa tasarım cümlesi, yoksa satır listesi', () => {
  const u: Uyari = { kod: 'SAYI_OLMAYAN_DEGER', sutun: 'Gelir', satirlar: [3, 5, 9] };
  assert.equal(
    uyariMetni(u, undefined, { sayi: 3, ornek: 'bilinmiyor', tekDeger: true, eksik: 'mean_indicator' }),
    '3 kişide “Gelir” yerine “bilinmiyor” yazıyor. Bu kişilerin “Gelir” bilgisi boş sayılacak.',
  );
  // Değerler birbirinden farklıysa tek değer yazılmaz.
  assert.equal(
    uyariMetni(u, undefined, { sayi: 3, ornek: 'bilinmiyor', tekDeger: false, eksik: 'mean_indicator' }),
    '3 kişide “Gelir” yerine sayı olmayan bir değer yazıyor (örneğin “bilinmiyor”). Bu kişilerin “Gelir” bilgisi boş sayılacak.',
  );
  // Sayı satır listesinden değil, okuma sayısından gelir (liste en çok 10 satırdır).
  assert.ok(
    uyariMetni(u, undefined, { sayi: 1200, ornek: 'x', tekDeger: true, eksik: 'mean_indicator' }).startsWith('1.200 kişide'),
  );
  // Uzun örnek kırpılır, vekil çiftler bölünmez.
  const uzun = '😀'.repeat(40);
  assert.ok(
    uyariMetni(u, undefined, { sayi: 2, ornek: uzun, tekDeger: true, eksik: 'mean_indicator' }).includes(
      `“${'😀'.repeat(30)}…”`,
    ),
  );
  assert.equal(uyariMetni(u), '“Gelir” sütununda sayı olmayan değerler eksik sayıldı (satır 3, 5, 9).');
});

// Görev 33 (proje sahibi, 20 Aralık 2026): eksik veri yöntemi "Gruplara alma" iken cümlenin sonuna ek;
// öteki yöntemde metin aynı kalır (yukarıdaki test).
test('SAYI_OLMAYAN_DEGER: "Gruplara alma" yönteminde dışarıda kalma cümlesi eklenir', () => {
  const u: Uyari = { kod: 'SAYI_OLMAYAN_DEGER', sutun: 'Gelir', satirlar: [3, 5, 9] };
  assert.equal(
    uyariMetni(u, undefined, { sayi: 3, ornek: 'bilinmiyor', tekDeger: true, eksik: 'exclude_rows' }),
    '3 kişide “Gelir” yerine “bilinmiyor” yazıyor. Bu kişilerin “Gelir” bilgisi boş sayılacak. Bilgisi eksik kişiler gruplara alınmayacağı için bu kişiler de dışarıda kalacak.',
  );
  assert.equal(
    uyariMetni(u, undefined, { sayi: 3, ornek: 'bilinmiyor', tekDeger: false, eksik: 'exclude_rows' }),
    '3 kişide “Gelir” yerine sayı olmayan bir değer yazıyor (örneğin “bilinmiyor”). Bu kişilerin “Gelir” bilgisi boş sayılacak. Bilgisi eksik kişiler gruplara alınmayacağı için bu kişiler de dışarıda kalacak.',
  );
  // Ayrıntısız (satır listeli) metin yöntemden bağımsızdır.
  assert.equal(uyariMetni(u), '“Gelir” sütununda sayı olmayan değerler eksik sayıldı (satır 3, 5, 9).');
});

// Görev 9 (spec §7): hata ve yönlendirme. Ölçüt (proje sahibi, 24 Aralık 2026): kullanıcının kendi
// dosyası ya da seçimiyle düzeltebileceği her durum yönlendirmedir; düzeltemeyeceği ya da hiç
// ulaşamayacağı durumlar hatadır.
const HATA_SINIFI = [
  'YAZILAMADI',
  'SAYFA_YOK',
  'SUTUN_YAPILANDIRMASI_UYUMSUZ',
  'BIRDEN_FAZLA_KIMLIK',
  'KABUL_YOK',
  'GECERSIZ_YAPILANDIRMA',
  'BICIM_SURUMU_YENI',
  'PARAMETRELER_OKUNAMADI',
  'IC_HATA',
  'GECERSIZ_DURUM',
  'WORKER_ACILAMADI',
  'WORKER_HATASI',
  'BASLATMA_ZAMAN_ASIMI',
  'ISTEMCI_KAPALI',
  'ILETI_GONDERILEMEDI',
  'WASM_BASLATILAMADI',
  'ANALIZ_YOK',
  'BILINMEYEN',
];
const YONLENDIRME_SINIFI = [
  'OKUNAMADI',
  'BOS_DOSYA',
  'BASLIK_SATIRI_GECERSIZ',
  'GRUP_BUYUKLUGU_ASIMI',
  'GRUP_COK_KUCUK',
  'AZAMI_CEKIM_ASILDI',
  'ONDALIK_AYIRICI_CELISKI',
  'ONDALIK_AYIRICI_BELIRSIZ',
  'DEGISKEN_SAYISI_COK_FAZLA',
  'MATRIS_COK_BUYUK',
  'HUCRE_COK_UZUN',
  'SABLON_SURUMU_YENI',
  'SABLON_OKUNAMADI',
  'IS_SURUYOR',
  'IPTAL_EDILDI',
  'OKUMA_IPTAL_EDILDI',
  'ESIK_ULASILAMAZ',
  // Proje sahibi, 25 Aralık 2026 (spec §4.2).
  'PARAMETRELER_BIRDEN_COK',
];

test('HATA_TABLOSU: HataKodu birleşimindeki ve web tarafındaki her kod tabloda ve sınıflı', () => {
  const cekirdek = uretilenKodlar('HataKodu.ts', /"([A-Z_]+)"/g);
  const web = [
    ...Object.values(ISTEMCI_HATA_KODLARI),
    'ANALIZ_YOK',
    'WASM_BASLATILAMADI',
    'BILINMEYEN',
    'OKUMA_IPTAL_EDILDI',
  ];
  assert.ok(cekirdek.includes('PARAMETRELER_BIRDEN_COK'), 'kod listesi güncel değil');
  assert.deepEqual(Object.keys(HATA_TABLOSU).sort(), [...new Set([...cekirdek, ...web])].sort());
  assert.deepEqual([...HATA_SINIFI, ...YONLENDIRME_SINIFI].sort(), Object.keys(HATA_TABLOSU).sort());
  const tablo: Record<string, { tur: string }> = HATA_TABLOSU;
  for (const kod of HATA_SINIFI) assert.equal(tablo[kod]!.tur, 'hata', kod);
  for (const kod of YONLENDIRME_SINIFI) assert.equal(tablo[kod]!.tur, 'yonlendirme', kod);
});

test('hataGosterimi sınıfı tablodan alır; bilinmeyen kod hata sınıfındadır', () => {
  assert.equal(hataGosterimi(ch('SAYFA_YOK')).sinif, 'hata');
  assert.equal(hataGosterimi(ch('OKUNAMADI')).sinif, 'yonlendirme');
  assert.equal(hataGosterimi(ih('IPTAL_EDILDI')).sinif, 'yonlendirme');
  assert.equal(hataGosterimi(ih('WORKER_HATASI')).sinif, 'hata');
  assert.equal(hataGosterimi(ih('YOK_BOYLE')).sinif, 'hata');
  // Tablonun metni hataGosterimi'nin metniyle aynıdır.
  for (const dil of ['tr', 'en'] as const) {
    const m = dil === 'tr' ? tr : en;
    const a = { ...bosAlanlar(), n_t: 1, n_c: 5 };
    assert.equal(HATA_TABLOSU.GRUP_COK_KUCUK.metin(m, a), hataGosterimi(ch('GRUP_COK_KUCUK', a), dil).metin);
  }
});

test('SAYFA_YOK (spec §4.5): sonuç dosyasında iki dildeki varsayılan ad, arayüzün dili önce', () => {
  const h = ch('SAYFA_YOK', { sayfa: 'Atama', denenen: ['Atama', 'Assignment'] }, 'sayfa: Atama');
  assert.deepEqual(hataGosterimi(h, 'tr'), {
    metin: '“Atama” / “Assignment” sayfası yok',
    kod: 'SAYFA_YOK',
    sinif: 'hata',
    teknik: null,
  });
  assert.equal(hataGosterimi(h, 'en').metin, 'Sheet “Assignment” / “Atama” is missing');
  // Eşlemedeki ad (sayfa) iletiye girmez; varsayılan adlar söylenir.
  const e = ch('SAYFA_YOK', { sayfa: 'Benim', denenen: ['Atama', 'Assignment'] });
  assert.equal(hataGosterimi(e, 'tr').metin, '“Atama” / “Assignment” sayfası yok');
  // İki dilde aynı adlı sayfa tek ad.
  const apa = ch('SAYFA_YOK', { sayfa: 'APA Tablo', denenen: ['APA Tablo'] });
  assert.equal(hataGosterimi(apa, 'tr').metin, '“APA Tablo” sayfası yok');
  assert.equal(hataGosterimi(apa, 'en').metin, 'Sheet “APA Tablo” is missing');
  // Katılımcı dosyasında (denenen boş) bugünkü metin ve ayrıntı.
  const k = hataGosterimi(ch('SAYFA_YOK', { sayfa: 'Veri2' }, 'sayfa: Veri2'), 'tr');
  assert.equal(k.metin, 'Seçilen sayfa dosyada bulunamadı. Dosyayı yeniden seçip sayfayı listeden seçin.');
  assert.equal(k.teknik, 'sayfa: Veri2');
});

// K3 (proje sahibi, 27 Aralık 2026): sayfa adları ayrı `sayfalar` alanında; `denenen` yalnızca
// SAYFA_YOK'ta.
test('PARAMETRELER_BIRDEN_COK: sayfaların adı (sayfalar alanı) ve birini bırakma önerisi (yönlendirme)', () => {
  const h = ch('PARAMETRELER_BIRDEN_COK', { sayfalar: ['Veri', 'Ayarlar', 'Eski'] }, 'x');
  const t = hataGosterimi(h, 'tr');
  assert.equal(t.sinif, 'yonlendirme');
  assert.equal(t.teknik, null);
  assert.equal(t.metin, tr.hata.parametrelerBirdenCok('“Veri”, “Ayarlar” ve “Eski”'));
  assert.ok(t.metin.includes('Yalnızca birini bırakıp öbürlerini silin'), t.metin);
  const e = hataGosterimi(h, 'en').metin;
  assert.ok(e.includes('“Veri”, “Ayarlar” and “Eski”'), e);
  assert.ok(e.includes('Keep only one of them'), e);
  // `denenen` bu kodda okunmaz.
  assert.equal(
    hataGosterimi(ch('PARAMETRELER_BIRDEN_COK', { denenen: ['Veri', 'Ayarlar'] })).metin,
    HATA_METINLERI.PARAMETRELER_BIRDEN_COK,
  );
  // Ad yoksa genel metin.
  assert.equal(hataGosterimi(ch('PARAMETRELER_BIRDEN_COK')).metin, HATA_METINLERI.PARAMETRELER_BIRDEN_COK);
});

// Görev 4 gözden geçirmesi M1: WASM'dan eksik gelen alan (undefined) boş sayılır.
test('eksik alanlar boş sayılır: "undefined" iletiye girmez', () => {
  const eksik = hataNesnesi({ kod: 'HUCRE_COK_UZUN', alanlar: { satir: 12 }, ayrinti: { tr: '', en: '' } });
  for (const dil of ['tr', 'en'] as const) {
    const g = hataGosterimi(eksik, dil);
    assert.ok(!g.metin.includes('undefined'), g.metin);
    assert.ok(g.metin.includes('12'), g.metin);
    assert.notEqual(g.metin, (dil === 'tr' ? tr : en).hata.metinler.HUCRE_COK_UZUN);
  }
  // Doğrudan kurulmuş (normalleşmemiş) alanlarda da.
  const ham = {
    kod: 'ONDALIK_AYIRICI_CELISKI',
    alanlar: {} as HataAlanlari,
    ayrinti: { tr: '', en: '' },
  } satisfies CekirdekHatasi;
  assert.equal(hataGosterimi(ham).metin, HATA_METINLERI.ONDALIK_AYIRICI_CELISKI);
  const sayfa = { kod: 'SAYFA_YOK', alanlar: {} as HataAlanlari, ayrinti: { tr: '', en: '' } } satisfies CekirdekHatasi;
  assert.equal(hataGosterimi(sayfa).metin, HATA_METINLERI.SAYFA_YOK);
});

test('kutunun kod etiketi iki dilde', () => {
  assert.equal(tr.hataKutusu.hataKodu('SAYFA_YOK'), 'Hata kodu: SAYFA_YOK');
  assert.equal(en.hataKutusu.hataKodu('SAYFA_YOK'), 'Error code: SAYFA_YOK');
});
