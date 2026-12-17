// Kılavuz görsellerinin kenar denetimi: kart sınırından kırpılan görüntünün dört kenarında sayfa zemini
// (`--bg`) renginde piksel kalmamalı. Saf Node: PNG (8 bit, RGB/RGBA, ardışık) `zlib` ile çözülür.
import { inflateSync } from 'node:zlib';

export type Png = { genislik: number; yukseklik: number; kanal: number; veri: Uint8Array };
export type Renk = [number, number, number];
export type KenarSayilari = { ust: number; alt: number; sol: number; sag: number };

/** `#rgb`, `#rrggbb` ve `rgb(r, g, b)` / `rgba(...)` biçimlerini okur. */
export function renkOku(metin: string): Renk {
  const m = metin.trim().toLowerCase();
  const hex = /^#([0-9a-f]{3}|[0-9a-f]{6})$/.exec(m);
  if (hex) {
    const h = hex[1].length === 3 ? [...hex[1]].map((c) => c + c).join('') : hex[1];
    return [parseInt(h.slice(0, 2), 16), parseInt(h.slice(2, 4), 16), parseInt(h.slice(4, 6), 16)];
  }
  const rgb = /^rgba?\(\s*(\d+)[\s,]+(\d+)[\s,]+(\d+)/.exec(m);
  if (rgb) return [Number(rgb[1]), Number(rgb[2]), Number(rgb[3])];
  throw new Error(`renk okunamadı: ${metin}`);
}

export function pngCoz(tampon: Uint8Array): Png {
  const b = Buffer.from(tampon);
  if (b.subarray(0, 8).toString('hex') !== '89504e470d0a1a0a') throw new Error('PNG değil');
  let konum = 8;
  let genislik = 0;
  let yukseklik = 0;
  let kanal = 0;
  const parcalar: Buffer[] = [];
  while (konum < b.length) {
    const uzunluk = b.readUInt32BE(konum);
    const tur = b.toString('latin1', konum + 4, konum + 8);
    const govde = b.subarray(konum + 8, konum + 8 + uzunluk);
    if (tur === 'IHDR') {
      genislik = govde.readUInt32BE(0);
      yukseklik = govde.readUInt32BE(4);
      const derinlik = govde[8];
      const renkTuru = govde[9];
      if (derinlik !== 8 || (renkTuru !== 2 && renkTuru !== 6) || govde[12] !== 0) {
        throw new Error(`desteklenmeyen PNG: derinlik ${derinlik}, renk türü ${renkTuru}, ardışık ${govde[12] === 0}`);
      }
      kanal = renkTuru === 2 ? 3 : 4;
    } else if (tur === 'IDAT') {
      parcalar.push(Buffer.from(govde));
    }
    konum += 12 + uzunluk;
  }
  const ham = inflateSync(Buffer.concat(parcalar));
  const satirBayt = genislik * kanal;
  const veri = new Uint8Array(satirBayt * yukseklik);
  for (let y = 0; y < yukseklik; y++) {
    const filtre = ham[y * (satirBayt + 1)];
    const kaynak = y * (satirBayt + 1) + 1;
    for (let i = 0; i < satirBayt; i++) {
      const sol = i >= kanal ? veri[y * satirBayt + i - kanal] : 0;
      const ust = y > 0 ? veri[(y - 1) * satirBayt + i] : 0;
      const solUst = y > 0 && i >= kanal ? veri[(y - 1) * satirBayt + i - kanal] : 0;
      let tahmin = 0;
      if (filtre === 1) tahmin = sol;
      else if (filtre === 2) tahmin = ust;
      else if (filtre === 3) tahmin = (sol + ust) >> 1;
      else if (filtre === 4) {
        const p = sol + ust - solUst;
        const ps = Math.abs(p - sol);
        const pu = Math.abs(p - ust);
        const psu = Math.abs(p - solUst);
        tahmin = ps <= pu && ps <= psu ? sol : pu <= psu ? ust : solUst;
      } else if (filtre !== 0) throw new Error(`bilinmeyen PNG süzgeci ${filtre}`);
      veri[y * satirBayt + i] = (ham[kaynak + i] + tahmin) & 255;
    }
  }
  return { genislik, yukseklik, kanal, veri };
}

/**
 * Her kenarda `zemin` rengine (her kanalda ±`tolerans`) yakın piksel sayısı. `koseDisi` piksellik köşe
 * bölgeleri sayılmaz (yuvarlak kart köşelerinde zemin görünmesi gerçek görünümdür).
 */
export function kenarZeminSayilari(png: Png, zemin: Renk, tolerans = 3, koseDisi = 0): KenarSayilari {
  const { genislik: g, yukseklik: h, kanal, veri } = png;
  const yakin = (x: number, y: number) => {
    const i = (y * g + x) * kanal;
    return (
      Math.abs(veri[i] - zemin[0]) <= tolerans &&
      Math.abs(veri[i + 1] - zemin[1]) <= tolerans &&
      Math.abs(veri[i + 2] - zemin[2]) <= tolerans
    );
  };
  const s: KenarSayilari = { ust: 0, alt: 0, sol: 0, sag: 0 };
  for (let x = koseDisi; x < g - koseDisi; x++) {
    if (yakin(x, 0)) s.ust++;
    if (yakin(x, h - 1)) s.alt++;
  }
  for (let y = koseDisi; y < h - koseDisi; y++) {
    if (yakin(0, y)) s.sol++;
    if (yakin(g - 1, y)) s.sag++;
  }
  return s;
}

/** Kenarlarda en fazla `en` piksel zemin rengi kabul edilir; aşılırsa hata fırlatır. */
export function kenarDenetle(ad: string, png: Png, zemin: Renk, koseDisi: number, en = 2): KenarSayilari {
  const s = kenarZeminSayilari(png, zemin, 3, koseDisi);
  const kotu = (Object.entries(s) as [string, number][]).filter(([, n]) => n > en);
  if (kotu.length > 0) {
    throw new Error(`${ad}: kenarda sayfa zemini görünüyor (${kotu.map(([k, n]) => `${k}: ${n} px`).join(', ')})`);
  }
  return s;
}
