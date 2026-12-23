// Kılavuz sürümünün etiketi kuralı (Görev 31, proje sahibi kararı, 20 Aralık 2026). CI'daki "Kılavuz sürümünün
// etiketi" adımı (`node web/kilavuz/etiket.ts`) ve `yontemKilavuzu` (typst.ts) aynı kuralı kullanır:
// - `v<KILAVUZ_SURUMU>` etiketi varsa alınır;
// - etiket yoksa ve KILAVUZ_SURUMU, web/package.json sürümünün `-dev`'siz hâline eşitse yöntem kılavuzu
//   çalışma ağacından okunur ve bir uyarı satırı yazılır;
// - öteki durumlarda adım düşer.
import { spawnSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

export type EtiketKarari = 'etiket' | 'calisma-agaci' | 'dus';

/** `0.3.1-dev` → `0.3.1`. */
export const devsiz = (surum: string): string => surum.replace(/-dev$/, '');

export function etiketKarari(etiketVar: boolean, kilavuzSurumu: string, paketSurumu: string): EtiketKarari {
  if (etiketVar) return 'etiket';
  return kilavuzSurumu === devsiz(paketSurumu) ? 'calisma-agaci' : 'dus';
}

/** web/package.json'daki sürüm. */
export function paketSurumu(depoKoku: string): string {
  const paket = JSON.parse(readFileSync(path.join(depoKoku, 'web', 'package.json'), 'utf8')) as { version?: unknown };
  if (typeof paket.version !== 'string') throw new Error('web/package.json: version alanı yok');
  return paket.version;
}

/** Etiket yokken çalışma ağacından okunduğunu söyleyen uyarı satırı. */
export const calismaAgaciUyarisi = (surum: string): string =>
  `v${surum} etiketi yok; yöntem kılavuzu çalışma ağacından (docs/kilavuz.md) okunuyor. ` +
  `KILAVUZ_SURUMU (${surum}) web/package.json sürümünün -dev'siz hâline eşit (yayım adayı).`;

/** Etiket yokken ve sürümler tutmazken verilen hata. */
export const dusmeIletisi = (surum: string, paket: string): string =>
  `v${surum} etiketi yok ve KILAVUZ_SURUMU (${surum}) web/package.json sürümünün -dev'siz hâline ` +
  `(${devsiz(paket)}) eşit değil; yöntem kılavuzu okunamaz.`;

type Komut = (args: string[]) => { kod: number | null; cikti: string };

const git: Komut = (args) => {
  const r = spawnSync('git', args, { encoding: 'utf8' });
  return { kod: r.status, cikti: `${r.stdout ?? ''}${r.stderr ?? ''}`.trim() };
};

/**
 * CI adımı: uzak depoda etiketi arar (`git ls-remote --exit-code`: 0 var, 2 yok, öteki kodlar hata), varsa
 * getirir. Dönüş: çıkış kodu ve yazılacak satırlar (GitHub Actions biçiminde).
 */
export function etiketiGetir(surum: string, paket: string, komut: Komut = git): { kod: number; satirlar: string[] } {
  if (!/^[0-9]+\.[0-9]+\.[0-9]+$/.test(surum)) {
    return { kod: 1, satirlar: [`::error::KILAVUZ_SURUMU sürüm biçiminde değil: '${surum}'`] };
  }
  const ref = `refs/tags/v${surum}`;
  const ara = komut(['ls-remote', '--exit-code', '--tags', 'origin', ref]);
  if (ara.kod !== 0 && ara.kod !== 2) {
    return { kod: 1, satirlar: [`::error::git ls-remote başarısız (kod ${ara.kod}): ${ara.cikti}`] };
  }
  switch (etiketKarari(ara.kod === 0, surum, paket)) {
    case 'etiket': {
      const getir = komut(['fetch', '--no-tags', '--depth=1', 'origin', `${ref}:${ref}`]);
      if (getir.kod !== 0) return { kod: 1, satirlar: [`::error::v${surum} etiketi getirilemedi: ${getir.cikti}`] };
      return { kod: 0, satirlar: [`v${surum} etiketi getirildi.`] };
    }
    case 'calisma-agaci':
      return { kod: 0, satirlar: [`::warning::${calismaAgaciUyarisi(surum)}`] };
    case 'dus':
      return { kod: 1, satirlar: [`::error::${dusmeIletisi(surum, paket)}`] };
  }
}

// CI'da doğrudan çalıştırılır: `node web/kilavuz/etiket.ts`.
if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const { DEPO_KOKU, KILAVUZ_SURUMU } = await import('./html.ts');
  const { kod, satirlar } = etiketiGetir(KILAVUZ_SURUMU, paketSurumu(DEPO_KOKU));
  for (const s of satirlar) console.log(s);
  process.exitCode = kod;
}
