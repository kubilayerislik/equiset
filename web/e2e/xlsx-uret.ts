// Testlerde bellekte küçük, sentetik xlsx üretir (sıkıştırmasız zip, satır içi metinler).
// Depoya dosya eklemeden belirsiz ondalık, çelişkili ayırıcı ya da adı değişmiş kimlik
// sütunu gibi durumları kurmak için. Gerçek katılımcı verisi içermez.

export type Hucre = string | number | null;

const CRC_TABLOSU = (() => {
  const t = new Uint32Array(256);
  for (let n = 0; n < 256; n++) {
    let c = n;
    for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    t[n] = c >>> 0;
  }
  return t;
})();

function crc32(b: Uint8Array): number {
  let c = 0xffffffff;
  for (const x of b) c = CRC_TABLOSU[(c ^ x) & 0xff]! ^ (c >>> 8);
  return (c ^ 0xffffffff) >>> 0;
}

/** Sıkıştırmasız (stored) zip; adlar UTF-8. */
function zip(dosyalar: [string, string][]): Buffer {
  const yerel: Buffer[] = [];
  const merkez: Buffer[] = [];
  let konum = 0;
  for (const [ad, metin] of dosyalar) {
    const adB = Buffer.from(ad, 'utf8');
    const veri = Buffer.from(metin, 'utf8');
    const crc = crc32(veri);
    const b = Buffer.alloc(30);
    b.writeUInt32LE(0x04034b50, 0);
    b.writeUInt16LE(20, 4);
    b.writeUInt16LE(0x0800, 6);
    b.writeUInt16LE(0, 8);
    b.writeUInt16LE(0, 10);
    b.writeUInt16LE(0x21, 12);
    b.writeUInt32LE(crc, 14);
    b.writeUInt32LE(veri.length, 18);
    b.writeUInt32LE(veri.length, 22);
    b.writeUInt16LE(adB.length, 26);
    b.writeUInt16LE(0, 28);
    yerel.push(b, adB, veri);
    const m = Buffer.alloc(46);
    m.writeUInt32LE(0x02014b50, 0);
    m.writeUInt16LE(20, 4);
    m.writeUInt16LE(20, 6);
    m.writeUInt16LE(0x0800, 8);
    m.writeUInt16LE(0, 10);
    m.writeUInt16LE(0, 12);
    m.writeUInt16LE(0x21, 14);
    m.writeUInt32LE(crc, 16);
    m.writeUInt32LE(veri.length, 20);
    m.writeUInt32LE(veri.length, 24);
    m.writeUInt16LE(adB.length, 28);
    m.writeUInt32LE(konum, 42);
    merkez.push(m, adB);
    konum += 30 + adB.length + veri.length;
  }
  const merkezB = Buffer.concat(merkez);
  const son = Buffer.alloc(22);
  son.writeUInt32LE(0x06054b50, 0);
  son.writeUInt16LE(dosyalar.length, 8);
  son.writeUInt16LE(dosyalar.length, 10);
  son.writeUInt32LE(merkezB.length, 12);
  son.writeUInt32LE(konum, 16);
  return Buffer.concat([...yerel, merkezB, son]);
}

const kacir = (s: string) =>
  s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');

function sutunAdi(i: number): string {
  let s = '';
  for (let n = i + 1; n > 0; n = Math.floor((n - 1) / 26)) s = String.fromCharCode(65 + ((n - 1) % 26)) + s;
  return s;
}

const ANA = 'http://schemas.openxmlformats.org/spreadsheetml/2006/main';
const ILISKI = 'http://schemas.openxmlformats.org/officeDocument/2006/relationships';
const PAKET = 'http://schemas.openxmlformats.org/package/2006/relationships';

/** Tek sayfalı xlsx: ilk satır başlıklar. Metinler satır içi metin, sayılar sayı hücresi. */
export function xlsxUret(satirlar: Hucre[][], sayfa = 'Veri', birlesik: string[] = []): Buffer {
  return xlsxSayfalarUret([{ ad: sayfa, satirlar, birlesik }]);
}

function sayfaXml(satirlar: Hucre[][], birlesik: string[]): string {
  const govde = satirlar
    .map((satir, r) => {
      const hucreler = satir
        .map((h, c) => {
          const ref = `${sutunAdi(c)}${r + 1}`;
          if (h === null) return '';
          if (typeof h === 'number') return `<c r="${ref}"><v>${h}</v></c>`;
          return `<c r="${ref}" t="inlineStr"><is><t xml:space="preserve">${kacir(h)}</t></is></c>`;
        })
        .join('');
      return `<row r="${r + 1}">${hucreler}</row>`;
    })
    .join('');
  const birlesikXml = birlesik.length
    ? `<mergeCells count="${birlesik.length}">${birlesik.map((r) => `<mergeCell ref="${r}"/>`).join('')}</mergeCells>`
    : '';
  return `${XML}<worksheet xmlns="${ANA}"><sheetData>${govde}</sheetData>${birlesikXml}</worksheet>`;
}

const XML = '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>';

/** Çok sayfalı xlsx; sayfalar verilen sırayla (tek sayfada `xlsxUret` ile aynı baytlar). */
export function xlsxSayfalarUret(sayfalar: { ad: string; satirlar: Hucre[][]; birlesik?: string[] }[]): Buffer {
  const no = sayfalar.map((_, i) => i + 1);
  return zip([
    [
      '[Content_Types].xml',
      `${XML}<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">` +
        '<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>' +
        '<Default Extension="xml" ContentType="application/xml"/>' +
        '<Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/>' +
        no
          .map(
            (i) =>
              `<Override PartName="/xl/worksheets/sheet${i}.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>`,
          )
          .join('') +
        '</Types>',
    ],
    [
      '_rels/.rels',
      `${XML}<Relationships xmlns="${PAKET}"><Relationship Id="rId1" Type="${ILISKI}/officeDocument" Target="xl/workbook.xml"/></Relationships>`,
    ],
    [
      'xl/workbook.xml',
      `${XML}<workbook xmlns="${ANA}" xmlns:r="${ILISKI}"><sheets>${sayfalar
        .map((s, i) => `<sheet name="${kacir(s.ad)}" sheetId="${i + 1}" r:id="rId${i + 1}"/>`)
        .join('')}</sheets></workbook>`,
    ],
    [
      'xl/_rels/workbook.xml.rels',
      `${XML}<Relationships xmlns="${PAKET}">${no
        .map((i) => `<Relationship Id="rId${i}" Type="${ILISKI}/worksheet" Target="worksheets/sheet${i}.xml"/>`)
        .join('')}</Relationships>`,
    ],
    ...sayfalar.map((s, i): [string, string] => [`xl/worksheets/sheet${i + 1}.xml`, sayfaXml(s.satirlar, s.birlesik ?? [])]),
  ]);
}

/** Playwright `setInputFiles` için bellekte xlsx. */
export function xlsxDosyasi(ad: string, satirlar: Hucre[][], birlesik: string[] = []) {
  return {
    name: ad,
    mimeType: 'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet',
    buffer: xlsxUret(satirlar, 'Veri', birlesik),
  };
}
