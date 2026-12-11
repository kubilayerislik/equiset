// Playwright globalSetup: iptal testinin uzun girdisini (depoya girmez) üretir.
// Yol, tohum ve beklenen çekim sayısı çalışan test süreçlerine ortam değişkeniyle iletilir;
// tek kaynakları `equiset-testdata-gen` içindeki `T_IPTAL` ve `IPTAL_CEKIM` sabitleridir
// (ikisini de yerel çekirdekte `tests/iptal.rs` sabitler).
import { execFileSync } from 'node:child_process';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

export default function genelKurulum() {
  const buDizin = path.dirname(fileURLToPath(import.meta.url));
  const depoKoku = path.resolve(buDizin, '..', '..');
  const yol = path.resolve(depoKoku, 'web', 'test-results', 'girdi', 'iptal-uzun.xlsx');
  const cikti = execFileSync(
    'cargo',
    ['run', '-q', '--locked', '-p', 'equiset-testdata-gen', '--', '--iptal-girdisi', yol],
    { cwd: depoKoku, encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] },
  );
  // Çıktı: "<T_IPTAL> <IPTAL_CEKIM>" (tohum ve yerel çekirdekte kabul edilen çekim sayısı).
  const m = /^(\d+) (\d+)$/.exec(cikti.trim());
  if (!m) throw new Error(`beklenmeyen iptal girdisi çıktısı: ${cikti}`);
  process.env.EQUISET_IPTAL_YOL = yol;
  process.env.EQUISET_IPTAL_TOHUM = m[1];
  process.env.EQUISET_IPTAL_CEKIM = m[2];
}
