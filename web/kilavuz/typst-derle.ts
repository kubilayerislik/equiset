// Typst komut satırını ağsız ve yalnız depodaki yazı tipleriyle çağıran yardımcılar.
// Typst sürümü sabittir; kurulum: README.md, "Typst kurulumu" (arşivin SHA-256'sı tools.env ile doğrulanır).
import { spawnSync } from 'node:child_process';
import path from 'node:path';
import { DEPO_KOKU } from './html.ts';

export const TYPST_SURUMU = '0.15.1';
export const KURULUM = 'README.md, "Typst kurulumu" bölümü (SHA-256 ile doğrulanan resmî arşiv)';
export const SABLON = path.join(DEPO_KOKU, 'web', 'kilavuz', 'sablon', 'kilavuz.typ');
export const YAZITIPLERI = path.join(DEPO_KOKU, 'docs', 'kullanim-kilavuzu', 'yazitipleri');

/** `TYPST` ortam değişkeni verilmişse o, yoksa PATH'teki `typst`. */
function typstKomutu(): string {
  const ortam = process.env.TYPST;
  return ortam && ortam.trim() !== '' ? ortam : 'typst';
}

function calistir(argumanlar: string[]): { stdout: string; stderr: string } {
  const komut = typstKomutu();
  const sonuc = spawnSync(komut, argumanlar, { encoding: 'utf8', cwd: DEPO_KOKU });
  if (sonuc.error) {
    const kod = (sonuc.error as NodeJS.ErrnoException).code;
    if (kod === 'ENOENT') {
      throw new Error(`typst bulunamadı (${komut}). Kurulum: ${KURULUM}`);
    }
    throw sonuc.error;
  }
  if (sonuc.status !== 0) {
    throw new Error(
      `typst ${argumanlar.join(' ')} başarısız (çıkış ${String(sonuc.status)}):\n${sonuc.stderr}`,
    );
  }
  // Typst bunu yalnız uyarı sayar; ama ölçüme bağlı yerleşim durulmadıysa sayfa numaraları yanlış olabilir.
  if (sonuc.stderr.includes('did not converge')) {
    throw new Error(`typst: yerleşim durulmadı:\n${sonuc.stderr}`);
  }
  return { stdout: sonuc.stdout, stderr: sonuc.stderr };
}

/** `typst --version` çıktısı (ör. "typst 0.15.1 (…)"). */
export function typstSurumu(): string {
  return calistir(['--version']).stdout.trim();
}

/** `typst --version` çıktısı tam olarak 0.15.1 mi? (0.15.10 ya da 0.15.1-rc1 değil.) */
export function surumUygun(cikti: string): boolean {
  const kacisli = TYPST_SURUMU.replace(/\./g, '\\.');
  return new RegExp(`^typst ${kacisli}(\\s|$)`).test(cikti);
}

/** Sürüm tam olarak 0.15.1 değilse durur. */
export function typstSurumunuDenetle(): void {
  const surum = typstSurumu();
  if (!surumUygun(surum)) {
    throw new Error(`typst ${TYPST_SURUMU} gerekli, bulunan: ${surum}. Kurulum: ${KURULUM}`);
  }
}

/**
 * `giris`i depo kökü `--root` olarak, sistem yazı tipleri kapalı ve yalnız
 * docs/kullanim-kilavuzu/yazitipleri ile PDF'e derler. Hata olursa Typst iletisiyle durur.
 */
export function typstDerle(giris: string, cikis: string): void {
  calistir(['compile', ...ortakArgumanlar(), giris, cikis]);
}

/**
 * `giris` belgesinde `etiket`li metadata'ların değerlerini JSON olarak döndürür (aynı kök ve yazı tipi
 * ayarlarıyla). 0.15'te `typst query` eskidiği için `typst eval … --in` kullanılır.
 */
export function typstSorgula(giris: string, etiket: string): unknown[] {
  return typstDegerlendir(giris, `query(${etiket}).map(it => it.value)`) as unknown[];
}

/** `giris` belgesinin bağlamında Typst `ifade`sini değerlendirir; sonucu JSON olarak döndürür. */
export function typstDegerlendir(giris: string, ifade: string): unknown {
  const { stdout } = calistir(['eval', ...ortakArgumanlar(), '--in', giris, ifade]);
  return JSON.parse(stdout) as unknown;
}

/**
 * Bir görselin baskıdaki genişliği (pt); şablondaki `sekil-gorsel-genisligi`nden okunur.
 * `genis`: `#sekil`in Typst değeri ("true", "false" ya da "90%"; typst.ts, sekilGenisi).
 */
export function sekilBaskiGenisligi(genis: string): number {
  const ifade = `{ import "/${path.relative(DEPO_KOKU, SABLON).split(path.sep).join('/')}": sekil-gorsel-genisligi; sekil-gorsel-genisligi(${genis}).pt() }`;
  return typstDegerlendir(SABLON, ifade) as number;
}

function ortakArgumanlar(): string[] {
  return ['--root', DEPO_KOKU, '--ignore-system-fonts', '--font-path', YAZITIPLERI];
}
