// Kılavuzu (docs/kullanim-kilavuzu.md) Typst ile belirlenimci, ağsız bir PDF'e dizer.
// Kullanım: node kilavuz/pdf.ts [kilavuz.md yolu]   (yol verilmezse docs/kullanim-kilavuzu.md)
// Sıra: Typst sürümü denetlenir → Markdown typst.ts ile Typst'e çevrilir → gövde
// web/dist-kilavuz/kilavuz-govde.typ'ye yazılır → iki kez derlenir; iki PDF'in SHA-256'sı aynı değilse
// çıkış 1. Yazı tipleri yalnız docs/kullanim-kilavuzu/yazitipleri'den.
import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { kilavuzBasligiOku } from './denetim.ts';
import { DEPO_KOKU } from './html.ts';
import { typstDerle, typstSurumunuDenetle } from './typst-derle.ts';
import { mdTypst } from './typst.ts';

/** Ağ isteğine ya da yerel dosya bağlantısına yol açabilecek kaynakları reddeder. */
function kaynakDenetle(kaynak: string): string | undefined {
  if (/#import\s+"@/.test(kaynak)) return 'gövdede Typst paketi (#import "@…") var; ağ isteği gerektirir.';
  if (/"file:/i.test(kaynak)) return 'gövdede file: ile başlayan bağlantı var.';
  return undefined;
}

const sha256 = (yol: string): string => createHash('sha256').update(readFileSync(yol)).digest('hex');

function main(): number {
  const arg = process.argv[2];
  const mdYolu = arg
    ? path.resolve(process.cwd(), arg)
    : path.join(DEPO_KOKU, 'docs', 'kullanim-kilavuzu.md');
  if (!existsSync(mdYolu)) {
    console.error(`kılavuz bulunamadı: ${mdYolu}`);
    return 1;
  }
  const md = readFileSync(mdYolu, 'utf8');
  const { surum } = kilavuzBasligiOku(md);
  typstSurumunuDenetle();

  let govde: string;
  try {
    govde = mdTypst(md, { docsDizini: path.dirname(mdYolu), surum, depoKoku: DEPO_KOKU });
  } catch (hata: unknown) {
    const ileti = hata instanceof Error ? hata.message : String(hata);
    console.error(`${path.relative(DEPO_KOKU, mdYolu)} Typst'e çevrilemedi: ${ileti}\nPDF üretilmedi.`);
    return 1;
  }
  const sorun = kaynakDenetle(govde);
  if (sorun) {
    console.error(`${sorun} PDF üretilmedi.`);
    return 1;
  }

  const cikti = path.join(DEPO_KOKU, 'web', 'dist-kilavuz');
  mkdirSync(cikti, { recursive: true });
  const govdeYolu = path.join(cikti, 'kilavuz-govde.typ');
  const pdfYolu = path.join(cikti, `equiset-kullanim-kilavuzu-v${surum}.pdf`);
  const ikinciYol = path.join(cikti, `equiset-kullanim-kilavuzu-v${surum}.ikinci.pdf`);
  writeFileSync(govdeYolu, govde);

  const kaynak = path.relative(DEPO_KOKU, mdYolu);
  typstDerle(govdeYolu, pdfYolu, kaynak);
  typstDerle(govdeYolu, ikinciYol, kaynak);
  const birinci = sha256(pdfYolu);
  const ikinci = sha256(ikinciYol);
  rmSync(ikinciYol);
  if (birinci !== ikinci) {
    // Belirlenimci olmayan bir PDF yayın yolunda kalmasın.
    rmSync(pdfYolu);
    console.error(`iki derleme farklı PDF verdi (belirlenimci değil): ${birinci} / ${ikinci}`);
    return 1;
  }
  console.log(`${pdfYolu}\nSHA-256: ${birinci}`);
  return 0;
}

try {
  process.exit(main());
} catch (hata: unknown) {
  console.error(hata instanceof Error ? hata.message : String(hata));
  process.exit(1);
}
