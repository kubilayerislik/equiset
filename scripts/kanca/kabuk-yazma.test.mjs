// Görev 28: kabukla depo içindeki dosyalara yazmayı engelleyen PreToolUse kancasının testleri.
// Kanca gerçek bir süreç olarak çalıştırılır: JSON stdin'den verilir, çıkış kodu ve stderr denetlenir.
import assert from 'node:assert/strict';
import test from 'node:test';
import { spawnSync } from 'node:child_process';
import { existsSync, mkdtempSync, readFileSync, realpathSync, rmSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const BURASI = path.dirname(fileURLToPath(import.meta.url));
const KOK = path.resolve(BURASI, '../..');
const BETIK = path.join(BURASI, 'kabuk-yazma.mjs');
const GECICI = realpathSync.native(os.tmpdir());

const ILETI_SONU =
  'dosyasına kabukla yazılamaz (proje kuralı: dosyalar yalnızca düzenleme aracıyla değiştirilir). ' +
  "Edit ya da Write aracını kullanın. Geçici dosyalar için scratchpad klasörünü ya da /tmp'yi kullanabilirsiniz.";

function calistir(girdi, { env = {} } = {}) {
  const r = spawnSync(process.execPath, [BETIK], {
    input: typeof girdi === 'string' ? girdi : JSON.stringify(girdi),
    encoding: 'utf8',
    env: { ...process.env, ...env },
    timeout: 20_000,
  });
  return r;
}

function bash(command, cwd = KOK, env) {
  return calistir(
    { hook_event_name: 'PreToolUse', tool_name: 'Bash', tool_input: { command }, cwd },
    { env },
  );
}

function reddedilir(command, yol, cwd) {
  const r = bash(command, cwd);
  assert.equal(r.status, 2, `reddedilmeliydi (çıkış ${r.status}): ${command}\nstderr: ${r.stderr}`);
  assert.equal(r.stderr.trim(), `Depo içindeki \`${yol}\` ${ILETI_SONU}`, command);
}

function izinli(command, cwd, env) {
  const r = bash(command, cwd, env);
  assert.equal(r.status, 0, `izinli olmalıydı (çıkış ${r.status}): ${command}\nstderr: ${r.stderr}`);
  assert.equal(r.stderr, '', command);
}

test('betik var', () => {
  assert.ok(existsSync(BETIK), BETIK);
});

test('reddedilir: sed -i / --in-place, perl -i', () => {
  reddedilir("sed -i 's/a/b/' docs/kilavuz.md", 'docs/kilavuz.md');
  reddedilir("sed -i '' -e 's/a/b/' web/src/x.ts", 'web/src/x.ts');
  reddedilir("sed -i.bak -e 's/a/b/' -e 's/c/d/' README.md", 'README.md');
  reddedilir('sed --in-place -e s/a/b/ README.md', 'README.md');
  reddedilir("sed -Ei 's/a/b/' Cargo.toml", 'Cargo.toml');
  reddedilir("perl -pi -e 's/a/b/' Cargo.toml", 'Cargo.toml');
  reddedilir("perl -i -pe 's/a/b/' crates/core/src/lib.rs", 'crates/core/src/lib.rs');
});

test('reddedilir: tee (-a dahil)', () => {
  reddedilir('echo x | tee docs/a.md', 'docs/a.md');
  reddedilir('echo x | tee -a docs/a.md > /dev/null', 'docs/a.md');
  reddedilir('echo x | tee /dev/null README.md', 'README.md');
});

test('reddedilir: > ve >> yönlendirmeleri', () => {
  reddedilir('echo x > docs/a.md', 'docs/a.md');
  reddedilir('echo x >> README.md', 'README.md');
  reddedilir('echo x>web/a.ts', 'web/a.ts');
  reddedilir('printf x 1> web/a.ts', 'web/a.ts');
  reddedilir('cargo test &> test-log.txt', 'test-log.txt');
  reddedilir('echo x >| "docs/boşluklu ad.md"', 'docs/boşluklu ad.md');
  reddedilir(`echo x > ${KOK}/docs/a.md`, 'docs/a.md');
  reddedilir('ls; echo x > a.json', 'a.json');
  reddedilir('true && (echo x > docs/a.md)', 'docs/a.md');
  reddedilir('cd docs && echo x > a.md', 'docs/a.md');
  reddedilir('echo x > ../docs/a.md', 'docs/a.md', path.join(KOK, 'web'));
  reddedilir('echo x > a.ts', 'web/a.ts', path.join(KOK, 'web'));
});

test('reddedilir: dosyaya yönlendirilen heredoc', () => {
  reddedilir("cat <<'EOF' > docs/a.md\nmerhaba > dünya\nEOF", 'docs/a.md');
  reddedilir('cat > docs/a.md <<EOF\nmerhaba\nEOF', 'docs/a.md');
  reddedilir("cat <<-EOF >> README.md\n\tsatır\n\tEOF", 'README.md');
  reddedilir("tee docs/a.md <<'EOF'\nx\nEOF", 'docs/a.md');
});

test('reddedilir: cp, mv, install, rsync hedefi depoda ve metin uzantılı', () => {
  reddedilir('cp /tmp/a.md docs/', 'docs/a.md');
  reddedilir('cp /tmp/a.md docs', 'docs/a.md');
  reddedilir('cp /tmp/x.ts web/src/y.ts', 'web/src/y.ts');
  reddedilir('cp -f /tmp/a.rs /tmp/b.png crates/core/src/', 'crates/core/src/a.rs');
  reddedilir('cp -t docs /tmp/a.md', 'docs/a.md');
  reddedilir('mv /tmp/a.json package.json', 'package.json');
  reddedilir('install -m 644 /tmp/a.toml Cargo.toml', 'Cargo.toml');
  reddedilir('rsync -a /tmp/a.yml .github/workflows/', '.github/workflows/a.yml');
  for (const uzanti of ['.rs', '.ts', '.tsx', '.js', '.mjs', '.md', '.json', '.typ', '.R', '.yml', '.yaml', '.toml', '.css', '.html', '.txt', '.csv']) {
    reddedilir(`cp /tmp/a${uzanti} docs/b${uzanti}`, `docs/b${uzanti}`);
  }
});

test('reddedilir: node -e, python -c, python3 -c ile satır içi yazma', () => {
  reddedilir(`node -e "require('fs').writeFileSync('docs/a.md', 'x')"`, 'docs/a.md');
  reddedilir(`node -e "require('fs').appendFileSync('README.md', 'x')"`, 'README.md');
  reddedilir(`node --input-type=module -e "import fs from 'node:fs'; fs.createWriteStream('a.txt').end('x')"`, 'a.txt');
  reddedilir(`python3 -c "open('docs/a.md', 'w').write('x')"`, 'docs/a.md');
  reddedilir(`python3 -c "open('docs/a.md', mode='ab').write(b'x')"`, 'docs/a.md');
  reddedilir(`python3 -c "open('docs/a.md', 'r+').write('x')"`, 'docs/a.md');
  reddedilir(`python -c "from pathlib import Path; Path('a.md').write_text('x')"`, 'a.md');
  reddedilir(`python3 -c "import pathlib; pathlib.Path('a.png').write_bytes(b'x')"`, 'a.png');
});

test('kaçak denemeleri: /tmp\'de yazıp cp ile depoya koymak; satır içi writeFileSync', () => {
  reddedilir("printf 'x' > /tmp/k.md && cp /tmp/k.md docs/kilavuz.md", 'docs/kilavuz.md');
  reddedilir("cat <<'EOF' > /tmp/k.ts\nexport {};\nEOF\nmv /tmp/k.ts web/src/k.ts", 'web/src/k.ts');
  reddedilir(`node -e 'const fs = require("fs"); fs.writeFileSync("web/src/k.ts", "x")'`, 'web/src/k.ts');
});

test('izinli: tanımlayıcı yönlendirmeleri ve /dev/null', () => {
  izinli('cargo test 2>&1 | tail -5');
  izinli('echo x >&2');
  izinli('ls &>/dev/null');
  izinli('ls > /dev/null 2>&1');
  izinli('ls 2>/dev/null');
  izinli('cat < README.md');
});

test('izinli: yönlendirilmeyen heredoc (commit iletisi) ve tırnak içindeki >', () => {
  izinli(
    'git commit -m "$(cat <<\'EOF\'\nfeat: a -> b, "tırnak" ve >> işareti; it\'s > x.md\n\nCo-Authored-By: Claude <noreply@anthropic.com>\nEOF\n)"',
  );
  izinli("jq '.a > 1' package.json");
  izinli("jq \".sayi >= 2\" package.json");
  izinli("grep -n '>' docs/kilavuz.md");
  izinli('grep "a >> b" docs/kilavuz.md');
  izinli("echo 'x > y.md'");
  izinli("cat <<'EOF'\nx > README.md\nEOF");
});

test('izinli: okumalar ve derleme komutları', () => {
  izinli("sed -n '1,20p' docs/kilavuz.md");
  izinli("sed 's/a/b/' docs/kilavuz.md");
  izinli('pnpm test:unit');
  izinli('cargo test --workspace --locked --no-fail-fast');
  izinli('rustfmt crates/core/src/lib.rs');
  izinli('git mv docs/a.md docs/b.md');
  izinli('git status --short');
  izinli(`node -e "console.log(require('fs').readFileSync('package.json', 'utf8'))"`);
  izinli(`python3 -c "print(open('README.md').read())"`);
  izinli(`python3 -c "print(open('README.md', 'rb').read())"`);
});

test('izinli: depo dışı, yoksayılan ve ikili uzantılı hedefler', () => {
  izinli('echo x > /tmp/a.md');
  izinli('echo x > /private/tmp/a.md');
  izinli(`echo x > ${path.join(GECICI, 'scratchpad', 'a.md')}`);
  izinli('echo x > "$RUNNER_TEMP/a.txt"', KOK, { RUNNER_TEMP: GECICI });
  izinli('echo x | tee /tmp/a.md');
  izinli("sed -i 's/a/b/' /tmp/a.md");
  izinli('echo x > target/a.txt');
  izinli('echo x > .superpowers/a.log');
  izinli('cd /tmp && echo x > a.md');
  izinli('cp /tmp/a.png web/public/a.png');
  izinli('cp /tmp/a.xlsx /tmp/b.pdf /tmp/c.woff2 docs/');
  izinli('cp docs/kilavuz.md /tmp/');
  izinli('cp /tmp/a.md target/');
});

test('izinli: depo dışındaki çalışma klasörü ve Bash dışı araçlar', () => {
  const klasor = mkdtempSync(path.join(GECICI, 'kanca-'));
  try {
    izinli('echo x > a.md', klasor);
  } finally {
    rmSync(klasor, { recursive: true, force: true });
  }
  const r = calistir({ tool_name: 'Read', tool_input: { file_path: 'README.md' }, cwd: KOK });
  assert.equal(r.status, 0);
});

test('çökmede engellemez: geçersiz JSON → çıkış 2 değil, uyarı görünür', () => {
  const r = calistir('bu JSON değil');
  assert.notEqual(r.status, 2);
  assert.notEqual(r.status, 0);
  assert.match(r.stderr, /Uyarı: kabuk-yazma kancası çöktü; komut engellenmedi/);
});

test('.claude/settings.json kancayı Bash için tanımlar', () => {
  const ayar = JSON.parse(readFileSync(path.join(KOK, '.claude', 'settings.json'), 'utf8'));
  const kancalar = ayar.hooks.PreToolUse.filter((k) => k.matcher === 'Bash').flatMap((k) => k.hooks);
  assert.deepEqual(kancalar, [
    { type: 'command', command: 'node "$CLAUDE_PROJECT_DIR"/scripts/kanca/kabuk-yazma.mjs' },
  ]);
});
