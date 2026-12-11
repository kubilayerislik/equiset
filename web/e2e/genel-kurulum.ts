// Playwright globalSetup: iptal testinin uzun girdisini (depoya girmez) üretir.
// Yol ve tohum, çalışan Worker süreçlerine ortam değişkeniyle iletilir; tohumun tek kaynağı
// `equiset-testdata-gen` içindeki `T_IPTAL` sabitidir.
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
  const tohum = cikti.trim();
  if (!/^\d+$/.test(tohum)) throw new Error(`beklenmeyen tohum çıktısı: ${cikti}`);
  process.env.EQUISET_IPTAL_YOL = yol;
  process.env.EQUISET_IPTAL_TOHUM = tohum;
}
