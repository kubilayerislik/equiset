// Playwright globalSetup: iptal testinin uzun girdisini (depoya girmez) üretir; anahtar tutuyorsa
// (`onbellek.ts`) önceki üretim yeniden kullanılır ve cargo çalıştırılmaz.
// Yol, tohum ve beklenen çekim sayısı çalışan test süreçlerine ortam değişkeniyle iletilir;
// tek kaynakları `equiset-testdata-gen` içindeki `T_IPTAL` ve `IPTAL_CEKIM` sabitleridir
// (ikisini de yerel çekirdekte `tests/iptal.rs` sabitler).
import { rmSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { onbellekAnahtari, onbellekGecerli, onbellekOku, onbellekYaz } from './onbellek.ts';

export default function genelKurulum() {
  const buDizin = path.dirname(fileURLToPath(import.meta.url));
  const depoKoku = path.resolve(buDizin, '..', '..');
  const yol = path.resolve(depoKoku, 'web', 'test-results', 'girdi', 'iptal-uzun.xlsx');
  // Önceki koşunun ölçümleri özete karışmasın (girdi/ önbelleği korunur).
  rmSync(path.resolve(depoKoku, 'web', 'test-results', 'olcumler'), { recursive: true, force: true });
  const anahtar = onbellekAnahtari(depoKoku);
  let tohum: string;
  let cekim: string;
  if (onbellekGecerli(yol, anahtar)) {
    ({ tohum, cekim } = onbellekOku(yol));
  } else {
    const cikti = execFileSync(
      'cargo',
      ['run', '-q', '--locked', '-p', 'equiset-testdata-gen', '--', '--iptal-girdisi', yol],
      { cwd: depoKoku, encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] },
    );
    // Çıktı: "<T_IPTAL> <IPTAL_CEKIM>" (tohum ve yerel çekirdekte kabul edilen çekim sayısı).
    const m = /^(\d+) (\d+)$/.exec(cikti.trim());
    if (!m) throw new Error(`beklenmeyen iptal girdisi çıktısı: ${cikti}`);
    [, tohum, cekim] = m;
    onbellekYaz(yol, anahtar, tohum, cekim);
  }
  process.env.EQUISET_IPTAL_YOL = yol;
  process.env.EQUISET_IPTAL_TOHUM = tohum;
  process.env.EQUISET_IPTAL_CEKIM = cekim;
}
