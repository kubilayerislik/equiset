// Typst komut satırını ağsız ve yalnız depodaki yazı tipleriyle çağıran yardımcılar.
// Typst sürümü sabittir; kurulum: cargo install typst-cli --locked --version 0.15.1
import { spawnSync } from 'node:child_process';
import path from 'node:path';
import { DEPO_KOKU } from './html.ts';

export const TYPST_SURUMU = '0.15.1';
export const KURULUM = `cargo install typst-cli --locked --version ${TYPST_SURUMU}`;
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
  return { stdout: sonuc.stdout, stderr: sonuc.stderr };
}

/** `typst --version` çıktısı (ör. "typst 0.15.1 (…)"). */
export function typstSurumu(): string {
  return calistir(['--version']).stdout.trim();
}

/** Sürüm `typst 0.15.1` ile başlamıyorsa durur. */
export function typstSurumunuDenetle(): void {
  const surum = typstSurumu();
  if (!surum.startsWith(`typst ${TYPST_SURUMU}`)) {
    throw new Error(`typst ${TYPST_SURUMU} gerekli, bulunan: ${surum}. Kurulum: ${KURULUM}`);
  }
}

/**
 * `giris`i depo kökü `--root` olarak, sistem yazı tipleri kapalı ve yalnız
 * docs/kullanim-kilavuzu/yazitipleri ile PDF'e derler. Hata olursa Typst iletisiyle durur.
 */
export function typstDerle(giris: string, cikis: string): void {
  calistir([
    'compile',
    '--root',
    DEPO_KOKU,
    '--ignore-system-fonts',
    '--font-path',
    YAZITIPLERI,
    giris,
    cikis,
  ]);
}
