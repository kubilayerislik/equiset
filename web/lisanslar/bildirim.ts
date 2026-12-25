// Üçüncü taraf bildirim metninin üreticisi (tasarım §12). Saf işlevlerdir: dosya okumaz; saate, makineye ve
// yerel ayara bakmaz. Bileşenleri `bilesenler.ts` toplar, elle kayıtlar `elle.ts`'tedir.

import type { LisansCercevesi } from '../src/metin/tipler.ts';
import { tr } from '../src/metin/tr.ts';

export type Dosya = { ad: string; metin: string };

/** HTML'e kodu ya da çıktısı giren bir paket. */
export type Bilesen = {
  ad: string;
  surum: string;
  kaynak: 'crates.io' | 'npm' | 'Rust';
  /** Paketin beyan ettiği SPDX ifadesi. */
  beyan: string | null;
  /** Paketin lisans ve bildirim dosyaları. */
  dosyalar: Dosya[];
  /** Lisans dosyasının dışında verilen telif satırları (Rust standart kitaplığı). */
  telif?: string[];
};

/**
 * Elle eklenen bildirim. Metin burada yazılmaz; kapsamdaki bir paketin dosyasından alınır.
 * - `eksik`: lisans dosyası yayımlanmamış paketin metnini kardeş bir paketten alır.
 * - `bolum`: paketin birden çok lisans taşıyan kendi dosyasından ilgili bölümü seçer.
 * - `gomulu`: bir paketin içine alınmış başka bir projeyi ayrı bileşen olarak ekler (`surum` bilinmez).
 */
export type ElleKayit = {
  tur: 'eksik' | 'bolum' | 'gomulu';
  ad: string;
  surum: string | null;
  lisans: string;
  gerekce: string;
  /** `bas` (dahil) ile `son` (hariç) dosyanın bir bölümünü seçer. */
  kaynak: { paket: string; surum: string; dosya: string; bas?: string; son?: string };
};

/** `etiket` metne yazılır (çerçevenin dilinde); `sira` sıralama anahtarıdır (Türkçe etiket; dilden bağımsız sıra). */
type GrupBileseni = { ad: string; etiket: string; sira: string; telif: string[]; ekler: Dosya[] };

/**
 * Bileşen adının çerçevenin dilindeki biçimi: Equiset'in kendi verdiği Türkçe kimlik adları
 * (Rust standart kitaplığı ve bölümleri) çevrilir; paket adları olduğu gibi kalır.
 */
function gorunenAd(ad: string, cerceve: LisansCercevesi): string {
  const k = tr.lisansCercevesi;
  if (ad === k.rustStd) return cerceve.rustStd;
  const onek = k.rustStdBolum('');
  if (!ad.startsWith(onek)) return ad;
  const yol = ad.slice(onek.length);
  return cerceve.rustStdBolum(yol === k.yolsuzBolum ? cerceve.yolsuzBolum : yol);
}
export type Grup = { lisans: string; govde: string; bilesenler: GrupBileseni[] };

/** Metin, boşlukları teke indirilince parçaların hepsini (`yok` dışında) taşıyorsa o lisanstır. */
const TANIMA: Record<string, { var: string[]; yok?: string }> = {
  MIT: { var: ['Permission is hereby granted, free of charge', 'The above copyright notice and this permission notice'] },
  'MIT-0': { var: ['Permission is hereby granted, free of charge'], yok: 'The above copyright notice' },
  'BSD-2-Clause': { var: ['Redistribution and use in source and binary forms'], yok: 'Neither the name of' },
  'BSD-3-Clause': { var: ['Redistribution and use in source and binary forms', 'Neither the name of'] },
  Zlib: { var: ["provided 'as-is'", 'must be plainly marked as such'] },
  'Unicode-3.0': { var: ['UNICODE LICENSE V3', 'NOTICE TO USER'] },
  'Apache-2.0': { var: ['Version 2.0, January 2004', 'TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION'] },
  'LLVM-exception': { var: ['LLVM Exceptions to the Apache 2.0 License'] },
  Unlicense: { var: ['This is free and unencumbered software released into the public domain'] },
  'CC0-1.0': { var: ['CC0 1.0 Universal'] },
};

/** İzinli lisanslar, tercih sırasıyla: seçenekli ifadede öndeki seçilir. */
const IZINLI = ['MIT', 'MIT-0', 'BSD-3-Clause', 'Zlib', 'Unicode-3.0', 'Apache-2.0', 'LLVM-exception'];

const tekBosluk = (s: string) => s.replace(/\s+/g, ' ').trim();
/** BOM, satır sonu türü, satır sonu boşlukları ve baştaki/sondaki boş satırlar. */
const sadelestir = (s: string) =>
  s.replace(/^\uFEFF/, '').replace(/\r\n?/g, '\n').replace(/[ \t]+$/gm, '').replace(/^\n+|\n+$/g, '');
/** Kod birimi sırası; `localeCompare` makinenin diline bağlıdır. */
const karsilastir = (a: string, b: string) => (a < b ? -1 : a > b ? 1 : 0);
const kimlik = (p: { ad: string; surum: string | null }) => (p.surum === null ? p.ad : `${p.ad} ${p.surum}`);

function metniTanir(lisans: string, metin: string): boolean {
  const duz = tekBosluk(metin);
  const t = TANIMA[lisans];
  return t.var.every((p) => duz.includes(p)) && !(t.yok && duz.includes(t.yok));
}

const ifadeParcalari = (ifade: string): string[] => ifade.match(/[()/]|[^\s()/]+/g) ?? [];

/** SPDX ifadesine göre birlikte uyulacak lisanslar. Seçim her OR'da ayrı yapılır; `/` eski biçimde OR'dur. */
export function lisansSec(ifade: string): string[] {
  const parcalar = ifadeParcalari(ifade);
  let i = 0;
  const bozuk = () => new Error(`lisans ifadesi çözülemedi: "${ifade}"`);
  const ad = () => {
    const p = parcalar[i++];
    if (p === undefined || /^(?:AND|OR|WITH|[()/])$/.test(p)) throw bozuk();
    return p;
  };
  // Her kural uyulacak lisansları ya da (izinli seçenek yoksa) `null` verir.
  const tekil = (): string[] | null => {
    if (parcalar[i] === '(') {
      i += 1;
      const ic = veya();
      if (parcalar[i++] !== ')') throw bozuk();
      return ic;
    }
    const lisans = [ad()];
    if (parcalar[i] === 'WITH') {
      i += 1;
      lisans.push(ad());
    }
    return lisans.every((l) => IZINLI.includes(l)) ? lisans : null;
  };
  const ve = (): string[] | null => {
    let hepsi = tekil();
    while (parcalar[i] === 'AND') {
      i += 1;
      const sag = tekil();
      hepsi = hepsi && sag && [...new Set([...hepsi, ...sag])];
    }
    return hepsi;
  };
  /** Seçeneklerden, en geride kalan lisansı tercih sırasında en önde olanı. */
  const veya = (): string[] | null => {
    const sira = (s: string[]) => Math.max(...s.map((l) => IZINLI.indexOf(l)));
    let secilen = ve();
    while (parcalar[i] === 'OR' || parcalar[i] === '/') {
      i += 1;
      const oteki = ve();
      if (oteki && (!secilen || sira(oteki) < sira(secilen))) secilen = oteki;
    }
    return secilen;
  };
  const sonuc = veya();
  if (i !== parcalar.length) throw bozuk();
  if (!sonuc) throw new Error(`lisansı izinli listede değil: ${ifade}`);
  return sonuc;
}

const TELIF_SATIRI = /^\s*(?:copyright\b|©|\(c\)\s)(?!\s+and\s+permission\b).*[^,;]$/i;
/** Cümle olmayan tek kısa satır: "MIT License", "COPYRIGHT AND PERMISSION NOTICE". */
const baslikMi = (paragraf: string) => paragraf.length <= 80 && !/\n|[.,:;]$/.test(paragraf);

/**
 * Pakete özgü telif satırlarını lisans metninden ayırır. Yalnızca metnin başındaki, bütünüyle telif satırı
 * olan paragraflar ayrılır. Başka her şey metinde kalır: emin olunamayan fark ayrı grup olur, kaybolmaz.
 */
function telifiAyir(ham: string): { telif: string[]; govde: string } {
  const paragraflar = sadelestir(ham).split(/\n{2,}/);
  const telif: string[] = [];
  const govde: string[] = [];
  let i = 0;
  for (; i < paragraflar.length; i += 1) {
    const satirlar = paragraflar[i].split('\n');
    if (satirlar.every((s) => TELIF_SATIRI.test(s))) telif.push(...satirlar.map((s) => s.trim()));
    else if (baslikMi(paragraflar[i])) govde.push(paragraflar[i]);
    else break;
  }
  return { telif, govde: [...govde, ...paragraflar.slice(i)].join('\n\n') };
}

/** İki telif satırı yalnız yazımda ayrılıyorsa aynı anahtarı verir: "Copyright", ©, "(c)", nokta, virgül ve boşluk. */
const telifAnahtari = (satir: string) =>
  satir
    .toLowerCase()
    .replace(/copyright|©|\(c\)|[.,]/g, ' ')
    .replace(/\s+/g, ' ')
    .trim();

/** Elle kaydın gösterdiği metin. */
function elleMetin({ kaynak, lisans }: ElleKayit, bilesenler: Bilesen[]): string {
  const yer = `${kaynak.paket} ${kaynak.surum} ${kaynak.dosya}`;
  const dosya = bilesenler
    .find((b) => b.ad === kaynak.paket && b.surum === kaynak.surum)
    ?.dosyalar.find((d) => d.ad === kaynak.dosya);
  if (!dosya) throw new Error(`elle kaydın kaynağı yok: ${yer}`);
  const metin = sadelestir(dosya.metin);
  const bul = (isaret: string, baslangic: number) => {
    const yeri = metin.indexOf(isaret, baslangic);
    if (yeri < 0) throw new Error(`işaret ${yer} içinde yok: ${isaret.trim()}`);
    return yeri;
  };
  const bas = kaynak.bas === undefined ? 0 : bul(kaynak.bas, 0);
  const bolum = metin.slice(bas, kaynak.son === undefined ? undefined : bul(kaynak.son, bas));
  if (!metniTanir(lisans, bolum)) throw new Error(`elle kaydın seçtiği bölüm ${lisans} metni değil: ${yer}`);
  return bolum;
}

/**
 * Bildirim metni. Çerçeve (giriş, bölüm başlıkları, telif yer tutucuları, gömülü bileşenin
 * etiketi) `cerceve`nin dilindedir (verilmezse Türkçe; `web/src/metin/`); lisans metinleri özgün
 * dilinde kalır. Sıra çerçeveden bağımsızdır: etiket bileşenin kimliğiyle başlar.
 */
export function bildirimUret(
  bilesenler: Bilesen[],
  elle: ElleKayit[],
  surum: string,
  cerceve: LisansCercevesi = tr.lisansCercevesi,
): { metin: string; gruplar: Grup[]; bilesenSayisi: number } {
  const sorunlar: string[] = [];
  const kullanilan = new Set<ElleKayit>();
  const gruplar = new Map<string, Grup>();

  const ekle = (lisans: string, ham: string, b: GrupBileseni) => {
    const { telif, govde } = telifiAyir(ham);
    const anahtar = `${lisans}\n${tekBosluk(govde)}`;
    const grup = gruplar.get(anahtar) ?? { lisans, govde, bilesenler: [] };
    gruplar.set(anahtar, grup);
    // Dosyadaki satırla aynı bilgiyi taşıyan dış satır (yalnız ©, "(c)", nokta ya da virgülü farklı) yazılmaz;
    // dosyadaki yazım kalır.
    const dosyada = new Set(telif.map(telifAnahtari));
    const disaridan = b.telif.filter((s) => !dosyada.has(telifAnahtari(s)));
    const tekil = new Map([...disaridan, ...telif].map((s) => [telifAnahtari(s), s]));
    grup.bilesenler.push({ ...b, telif: [...tekil.values()] });
  };
  const dene = (kim: string, is: () => void) => {
    try {
      is();
    } catch (h) {
      sorunlar.push(`${kim}: ${(h as Error).message}`);
    }
  };

  // Sabit sıra; grubun yazılan metni de böylece hep aynı bileşeninkidir.
  const sirali = [...bilesenler].sort(
    (a, b) => karsilastir(a.ad, b.ad) || karsilastir(a.surum, b.surum) || karsilastir(a.kaynak, b.kaynak),
  );

  const bilesenEkle = (b: Bilesen) => {
    if (!b.beyan) throw new Error('lisans beyanı yok');
    const secilen = lisansSec(b.beyan);
    // Elle kaydın bölüm seçtiği dosya bir bütün olarak kullanılmaz.
    const karisik = new Set(
      elle.filter((k) => k.tur !== 'eksik' && k.kaynak.paket === b.ad && k.kaynak.surum === b.surum).map((k) => k.kaynak.dosya),
    );
    const dosyalar = b.dosyalar.filter((d) => !karisik.has(d.ad)).sort((x, y) => karsilastir(x.ad, y.ad));

    const metinler = secilen.map((lisans) => {
      const uyan = dosyalar.filter((d) => metniTanir(lisans, d.metin));
      if (uyan.length > 1) throw new Error(`${lisans} metni birden çok dosyada: ${uyan.map((d) => d.ad).join(', ')}`);
      if (uyan.length === 1) return { lisans, ham: uyan[0].metin };
      const k = elle.find((e) => e.tur !== 'gomulu' && e.ad === b.ad && e.surum === b.surum && e.lisans === lisans);
      if (!k) throw new Error(`${lisans} metnini taşıyan dosya yok`);
      kullanilan.add(k);
      return { lisans, ham: elleMetin(k, sirali) };
    });

    // Seçilen lisansın ve beyandaki öbür seçeneklerin metni dışında kalan her dosya (NOTICE, COPYRIGHT,
    // tanınmayan metin) bileşenin altına aynen yazılır.
    const beyandakiler = ifadeParcalari(b.beyan).filter((l) => l in TANIMA);
    const ekler = dosyalar.filter((d) => !beyandakiler.some((l) => metniTanir(l, d.metin)));
    metinler.forEach(({ lisans, ham }, i) =>
      ekle(lisans, ham, {
        ad: b.ad,
        etiket: `${kimlik({ ad: gorunenAd(b.ad, cerceve), surum: b.surum })} [${b.kaynak}; ${b.beyan}]`,
        sira: `${kimlik(b)} [${b.kaynak}; ${b.beyan}]`,
        telif: b.telif ?? [],
        ekler: i === 0 ? ekler : [],
      }),
    );
  };
  for (const b of sirali) dene(kimlik(b), () => bilesenEkle(b));

  const gomulu = elle.filter(
    (k) => k.tur === 'gomulu' && sirali.some((b) => b.ad === k.kaynak.paket && b.surum === k.kaynak.surum),
  );
  for (const k of gomulu) {
    kullanilan.add(k);
    dene(kimlik(k), () =>
      ekle(k.lisans, elleMetin(k, sirali), {
        ad: k.ad,
        etiket: cerceve.gomuluEtiket(
          kimlik({ ad: gorunenAd(k.ad, cerceve), surum: k.surum }),
          gorunenAd(k.kaynak.paket, cerceve),
          k.kaynak.surum,
          k.lisans,
        ),
        sira: tr.lisansCercevesi.gomuluEtiket(kimlik(k), k.kaynak.paket, k.kaynak.surum, k.lisans),
        telif: [],
        ekler: [],
      }),
    );
  }
  for (const k of elle) if (!kullanilan.has(k)) sorunlar.push(`${kimlik(k)}: kullanılmayan elle kayıt`);
  if (sorunlar.length > 0) {
    throw new Error(`Üçüncü taraf bildirimleri üretilemedi (elle kayıtlar: web/lisanslar/elle.ts):\n  ${sorunlar.join('\n  ')}`);
  }

  const liste = [...gruplar.values()];
  for (const g of liste) g.bilesenler.sort((a, b) => karsilastir(a.sira, b.sira));
  liste.sort((a, b) => karsilastir(a.lisans, b.lisans) || karsilastir(a.bilesenler[0].sira, b.bilesenler[0].sira));
  const bilesenSayisi = sirali.length + gomulu.length;
  return { metin: yaz(liste, bilesenSayisi, surum, cerceve), gruplar: liste, bilesenSayisi };
}

const girintile = (metin: string, bosluk: string) => metin.replace(/^(?=.)/gm, bosluk);

function bilesenYaz(b: GrupBileseni, govde: string, cerceve: LisansCercevesi): string {
  const telif =
    b.telif.length > 0
      ? b.telif.join('\n')
      : /copyright[^\n]*\d{4}/i.test(govde)
        ? cerceve.telifMetinde
        : cerceve.telifYok;
  const ekler = b.ekler.map((d) => `\n    ${d.ad}:\n${girintile(sadelestir(d.metin), '      ')}`);
  return `- ${b.etiket}\n${girintile(telif, '    ')}${ekler.join('')}\n`;
}

function yaz(gruplar: Grup[], bilesenSayisi: number, surum: string, cerceve: LisansCercevesi): string {
  const cizgi = '='.repeat(78);
  const bolumler = gruplar.map(
    (g, i) =>
      `${cizgi}\n${cerceve.bolum(i + 1, g.lisans, g.bilesenler.length)}\n${cizgi}\n\n` +
      `${g.bilesenler.map((b) => bilesenYaz(b, g.govde, cerceve)).join('')}\n${cerceve.lisansMetni}\n\n${g.govde}\n`,
  );
  return `${cerceve.giris(surum, bilesenSayisi)}\n\n${bolumler.join('\n')}`;
}

/** Metni betiğe konacak dizeye çevirir. `<` kalmadığı için HTML ayrıştırıcısı ve check-dist içinde etiket görmez. */
export const betikDizesi = (metin: string) => JSON.stringify(metin).replaceAll('<', '\\u003c');
