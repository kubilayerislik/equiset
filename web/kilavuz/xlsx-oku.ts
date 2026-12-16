// Asgari xlsx okuyucu: yalnızca kılavuz görsellerinin örnek dosyasını varyantlamak için.
// Zip merkez dizinini ayrıştırır, `node:zlib` ile açar; ilk sayfayı hücre konumlarını koruyarak okur.
import { inflateRawSync } from 'node:zlib';
import type { Hucre } from '../e2e/xlsx-uret.ts';

/** Zip merkez dizininden `ad → açılmış metin` döner. */
function zipOku(zip: Buffer): Map<string, string> {
  let son = -1;
  for (let i = zip.length - 22; i >= 0; i--) {
    if (zip.readUInt32LE(i) === 0x06054b50) {
      son = i;
      break;
    }
  }
  if (son < 0) throw new Error('Zip merkez dizini bulunamadı');
  const adet = zip.readUInt16LE(son + 10);
  let konum = zip.readUInt32LE(son + 16);
  const dosyalar = new Map<string, string>();
  for (let n = 0; n < adet; n++) {
    if (zip.readUInt32LE(konum) !== 0x02014b50) throw new Error('Bozuk zip merkez kaydı');
    const yontem = zip.readUInt16LE(konum + 10);
    const sikisik = zip.readUInt32LE(konum + 20);
    const adU = zip.readUInt16LE(konum + 28);
    const ekU = zip.readUInt16LE(konum + 30);
    const yorumU = zip.readUInt16LE(konum + 32);
    const yerel = zip.readUInt32LE(konum + 42);
    const ad = zip.toString('utf8', konum + 46, konum + 46 + adU);
    const veriBasi = yerel + 30 + zip.readUInt16LE(yerel + 26) + zip.readUInt16LE(yerel + 28);
    const ham = zip.subarray(veriBasi, veriBasi + sikisik);
    if (yontem !== 0 && yontem !== 8) throw new Error(`Desteklenmeyen sıkıştırma: ${yontem}`);
    dosyalar.set(ad, (yontem === 8 ? inflateRawSync(ham) : ham).toString('utf8'));
    konum += 46 + adU + ekU + yorumU;
  }
  return dosyalar;
}

const coz = (s: string) =>
  s
    .replace(/&#x([0-9a-fA-F]+);/g, (_, h: string) => String.fromCodePoint(parseInt(h, 16)))
    .replace(/&#(\d+);/g, (_, d: string) => String.fromCodePoint(parseInt(d, 10)))
    .replace(/&lt;/g, '<')
    .replace(/&gt;/g, '>')
    .replace(/&quot;/g, '"')
    .replace(/&apos;/g, "'")
    .replace(/&amp;/g, '&');

/** Bir öğenin altındaki `<t>` metinlerini birleştirir (zengin metin parçaları dahil, fonetik hariç). */
function metinler(xml: string): string {
  const temiz = xml.replace(/<rPh\b[\s\S]*?<\/rPh>/g, '');
  let s = '';
  for (const m of temiz.matchAll(/<t(?:\s[^>]*)?>([\s\S]*?)<\/t>/g)) s += coz(m[1]!);
  return s;
}

const oznitelik = (etiket: string, ad: string) =>
  new RegExp(`\\s${ad}="([^"]*)"`).exec(etiket)?.[1];

function sutunNo(ref: string): number {
  let n = 0;
  for (const h of /^[A-Z]+/.exec(ref)![0]) n = n * 26 + (h.charCodeAt(0) - 64);
  return n - 1;
}

/** İlk sayfayı satır × sütun tablosu olarak okur (başlık satırı dahil). Boş hücre `null`, sayı `number`. */
export function ilkSayfayiOku(xlsx: Buffer): Hucre[][] {
  const dosyalar = zipOku(xlsx);
  const al = (ad: string) => {
    const v = dosyalar.get(ad);
    if (v === undefined) throw new Error(`xlsx içinde yok: ${ad}`);
    return v;
  };

  // İlk sayfa: workbook.xml'deki ilk <sheet>, ilişkiler dosyası üzerinden.
  const sayfaEtiketi = /<sheet\s[^>]*>/.exec(al('xl/workbook.xml'));
  if (!sayfaEtiketi) throw new Error('Çalışma kitabında sayfa yok');
  const kimlik = /\sr:id="([^"]*)"/.exec(sayfaEtiketi[0])?.[1];
  let yol = 'xl/worksheets/sheet1.xml';
  if (kimlik) {
    for (const m of al('xl/_rels/workbook.xml.rels').matchAll(/<Relationship\s[^>]*>/g)) {
      if (oznitelik(m[0], 'Id') === kimlik) {
        const hedef = oznitelik(m[0], 'Target')!;
        yol = hedef.startsWith('/') ? hedef.slice(1) : `xl/${hedef}`;
      }
    }
  }

  const ortak: string[] = [];
  const ortakXml = dosyalar.get('xl/sharedStrings.xml');
  if (ortakXml) for (const m of ortakXml.matchAll(/<si\b[^>]*>([\s\S]*?)<\/si>/g)) ortak.push(metinler(m[1]!));

  const satirlar: Hucre[][] = [];
  for (const m of al(yol).matchAll(/<c\s([^>]*?)(?:\/>|>([\s\S]*?)<\/c>)/g)) {
    const oz = ` ${m[1]}`;
    const ref = oznitelik(oz, 'r');
    if (!ref) continue;
    const tur = oznitelik(oz, 't');
    const ic = m[2] ?? '';
    let deger: Hucre = null;
    if (tur === 'inlineStr') {
      deger = metinler(ic);
    } else {
      const v = /<v>([\s\S]*?)<\/v>/.exec(ic)?.[1];
      if (v !== undefined) {
        if (tur === 's') deger = ortak[Number(v)] ?? null;
        else if (tur === 'str') deger = coz(v);
        else if (tur === 'b' || tur === 'e') deger = coz(v);
        else deger = Number(v);
      }
    }
    if (deger === '') deger = null;
    const r = Number(/\d+$/.exec(ref)![0]) - 1;
    const c = sutunNo(ref);
    (satirlar[r] ??= [])[c] = deger;
  }

  const genislik = Math.max(0, ...satirlar.map((s) => s?.length ?? 0));
  const sonuc: Hucre[][] = [];
  for (let r = 0; r < satirlar.length; r++) {
    const s = satirlar[r] ?? [];
    sonuc.push(Array.from({ length: genislik }, (_, c) => s[c] ?? null));
  }
  return sonuc;
}
