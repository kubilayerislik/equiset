// Görev 28: kabukla depo içindeki dosyalara yazmayı engelleyen PreToolUse kancasının testleri.
// Kanca gerçek bir süreç olarak çalıştırılır: JSON stdin'den verilir, çıkış kodu ve stderr denetlenir.
import assert from 'node:assert/strict';
import test from 'node:test';
import { spawnSync } from 'node:child_process';
import { chmodSync, existsSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from 'node:fs';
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

function reddedilirIleti(command, ileti, cwd) {
  const r = bash(command, cwd);
  assert.equal(r.status, 2, `reddedilmeliydi (çıkış ${r.status}): ${command}\nstderr: ${r.stderr}`);
  assert.equal(r.stderr.trim(), ileti, command);
}

function reddedilir(command, yol, cwd) {
  reddedilirIleti(command, `Depo içindeki \`${yol}\` ${ILETI_SONU}`, cwd);
}

// Satır içi kod (node -e / python -c) iletileri (Görev 28 düzeltme turu 1; metinler yer tutucu).
function reddedilirKod(command, yol, cwd) {
  reddedilirIleti(
    command,
    `Satır içi kodla (node -e / python -c) depo içindeki \`${yol}\` dosyasına yazılamaz ` +
      ILETI_SONU.slice('dosyasına kabukla yazılamaz '.length),
    cwd,
  );
}

function reddedilirHesaplanmis(command, cagri, cwd) {
  reddedilirIleti(
    command,
    `Satır içi kodun \`${cagri}\` ile yazdığı hedef doğrudan yazılmış bir yol değil; kanca hedefin depo dışında ` +
      "olduğunu doğrulayamaz. Yolu doğrudan yazın (örneğin /tmp ya da scratchpad altında) ya da Edit veya Write " +
      'aracını kullanın.',
    cwd,
  );
}

function git(cwd, ...arg) {
  const r = spawnSync('git', ['-C', cwd, '-c', 'user.name=t', '-c', 'user.email=t@t', ...arg], { encoding: 'utf8' });
  assert.equal(r.status, 0, `git ${arg.join(' ')}: ${r.stderr}`);
  return r.stdout;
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

test('reddedilir: uzantı karşılaştırması büyük/küçük harfe duyarsız (düzeltme turu 1)', () => {
  reddedilir('cp /tmp/a.MD docs/a.MD', 'docs/a.MD');
  reddedilir('cp /tmp/a.r docs/a.r', 'docs/a.r');
  reddedilir('mv /tmp/a.Json docs/', 'docs/a.Json');
  reddedilir('cp /tmp/a.TS web/src/', 'web/src/a.TS');
  izinli('cp /tmp/a.PNG docs/a.PNG');
});

test('reddedilir: node -e, python -c, python3 -c ile satır içi yazma', () => {
  reddedilirKod(`node -e "require('fs').writeFileSync('docs/a.md', 'x')"`, 'docs/a.md');
  reddedilirKod(`node -e "require('fs').appendFileSync('README.md', 'x')"`, 'README.md');
  reddedilirKod(`node --input-type=module -e "import fs from 'node:fs'; fs.createWriteStream('a.txt').end('x')"`, 'a.txt');
  reddedilirKod(`python3 -c "open('docs/a.md', 'w').write('x')"`, 'docs/a.md');
  reddedilirKod(`python3 -c "open('docs/a.md', mode='ab').write(b'x')"`, 'docs/a.md');
  reddedilirKod(`python3 -c "open('docs/a.md', 'r+').write('x')"`, 'docs/a.md');
  reddedilirKod(`python -c "from pathlib import Path; Path('a.md').write_text('x')"`, 'a.md');
  reddedilirKod(`python3 -c "import pathlib; pathlib.Path('a.png').write_bytes(b'x')"`, 'a.png');
  reddedilirKod(`node -e "require('fs').writeFileSync('a.md', 'x')"`, 'docs/a.md', path.join(KOK, 'docs'));
});

test('satır içi yazma: depo dışındaki doğrudan yol serbest, hesaplanmış hedef reddedilir (düzeltme turu 1)', () => {
  izinli(`node -e "require('fs').writeFileSync('/tmp/a.md', 'x')"`);
  izinli(`node -e "require('fs').appendFileSync('${path.join(GECICI, 'scratchpad', 'a.json')}', 'x')"`);
  izinli(`python3 -c "open('/tmp/a.md', 'w').write('x')"`);
  izinli(`python3 -c "from pathlib import Path; Path('/private/tmp/a.md').write_text('x')"`);
  izinli(`node -e "require('fs').writeFileSync('target/a.txt', 'x')"`);
  reddedilirHesaplanmis(`node -e "const p = 'docs/a.md'; require('fs').writeFileSync(p, 'x')"`, 'writeFileSync');
  reddedilirHesaplanmis(`node -e "require('fs').writeFileSync('docs/' + 'a.md', 'x')"`, 'writeFileSync');
  reddedilirHesaplanmis('node -e "require(\'fs\').writeFileSync(`/tmp/${n}.md`, \'x\')"', 'writeFileSync');
  reddedilirHesaplanmis(`python3 -c "import sys; open(sys.argv[1], 'w').write('x')"`, 'open');
  reddedilirHesaplanmis(`python3 -c "from pathlib import Path; Path(d) / 'a.md'; Path(d).write_text('x')"`, 'write_text');
  // Birden çok yazma: hepsi denetlenir.
  reddedilirKod(
    `node -e "const fs = require('fs'); fs.writeFileSync('/tmp/a.md', 'x'); fs.writeFileSync('docs/a.md', 'x')"`,
    'docs/a.md',
  );
});

test('kaçak denemeleri: /tmp\'de yazıp cp ile depoya koymak; satır içi writeFileSync', () => {
  reddedilir("printf 'x' > /tmp/k.md && cp /tmp/k.md docs/kilavuz.md", 'docs/kilavuz.md');
  reddedilir("cat <<'EOF' > /tmp/k.ts\nexport {};\nEOF\nmv /tmp/k.ts web/src/k.ts", 'web/src/k.ts');
  reddedilirKod(`node -e 'const fs = require("fs"); fs.writeFileSync("web/src/k.ts", "x")'`, 'web/src/k.ts');
});

test('depo içi = git worktree list\'teki bütün çalışma klasörleri (düzeltme turu 1)', () => {
  const kap = mkdtempSync(path.join(GECICI, 'kanca-wt-'));
  try {
    const ana = path.join(kap, 'ana');
    const diger = path.join(kap, 'diger');
    const yabanci = path.join(kap, 'yabanci');
    for (const k of [ana, yabanci]) {
      spawnSync('git', ['init', '-q', k]);
      git(k, 'commit', '-q', '--allow-empty', '-m', 'ilk');
    }
    git(ana, 'worktree', 'add', '-q', '--detach', diger);
    const d = realpathSync.native(diger);
    // Ana çalışma klasöründen öteki worktree'ye: cd ile ve göreli yolla.
    reddedilir('cd ../diger && echo x > f.md', path.join(d, 'f.md'), ana);
    reddedilir(`cd ${diger} && echo x > f.md`, path.join(d, 'f.md'), ana);
    reddedilir('echo x > ../diger/f.md', path.join(d, 'f.md'), ana);
    reddedilir('cp /tmp/a.md ../diger/', path.join(d, 'a.md'), ana);
    reddedilirKod(`node -e "require('fs').writeFileSync('../diger/f.md', 'x')"`, path.join(d, 'f.md'), ana);
    // Öteki worktree'nin içinden: yol kendi köküne göre.
    reddedilir('echo x > f.md', 'f.md', diger);
    reddedilir('echo x > ../ana/f.md', path.join(realpathSync.native(ana), 'f.md'), diger);
    // Aynı deponun worktree'si olmayan başka bir git deposu depo dışıdır.
    izinli('echo x > ../yabanci/f.md', ana);
    izinli(`node -e "require('fs').writeFileSync('../yabanci/f.md', 'x')"`, ana);
  } finally {
    rmSync(kap, { recursive: true, force: true });
  }
});

test('ek karar: .git/** altına yazma reddedilir (worktree gitdir dosyası dahil)', () => {
  reddedilir('echo x > .git/hooks/pre-commit', '.git/hooks/pre-commit');
  reddedilir('echo x >> .git/config', '.git/config');
  reddedilir('cp /tmp/x.sh .git/hooks/x', '.git/hooks/x');
  reddedilir("sed -i 's/a/b/' .git/config", '.git/config');
  reddedilirKod(`node -e "require('fs').writeFileSync('.git/config', 'x')"`, '.git/config');
  izinli('cat .git/config > /tmp/config');
  izinli('echo x > /tmp/.git/config');
  const kap = mkdtempSync(path.join(GECICI, 'kanca-git-'));
  try {
    const ana = path.join(kap, 'ana');
    const diger = path.join(kap, 'diger');
    spawnSync('git', ['init', '-q', ana]);
    git(ana, 'commit', '-q', '--allow-empty', '-m', 'ilk');
    git(ana, 'worktree', 'add', '-q', '--detach', diger);
    reddedilir('echo x > .git', '.git', diger);
    reddedilir('echo x > ../diger/.git', path.join(realpathSync.native(diger), '.git'), ana);
    reddedilir('echo x > .git/worktrees/diger/HEAD', '.git/worktrees/diger/HEAD', ana);
    reddedilir('echo x > ../ana/.git/config', path.join(realpathSync.native(ana), '.git', 'config'), diger);
  } finally {
    rmSync(kap, { recursive: true, force: true });
  }
});

test('ek karar: yoksayılan yollar serbest, ama .claude/** ve .git/** yoksayılsa da reddedilir', () => {
  const kap = mkdtempSync(path.join(GECICI, 'kanca-yoksay-'));
  try {
    const depo = path.join(kap, 'depo');
    spawnSync('git', ['init', '-q', depo]);
    writeFileSync(path.join(depo, '.gitignore'), '.claude/\nyok/\n.git/\n');
    izinli('echo x > yok/a.md', depo);
    izinli(`node -e "require('fs').writeFileSync('yok/a.md', 'x')"`, depo);
    reddedilir('echo x > .claude/settings.local.json', '.claude/settings.local.json', depo);
    reddedilir('cp /tmp/a.json .claude/settings.json', '.claude/settings.json', depo);
    reddedilirKod(`node -e "require('fs').writeFileSync('.claude/settings.local.json', 'x')"`, '.claude/settings.local.json', depo);
    reddedilirKod(`python3 -c "open('.claude/x.json', 'w').write('x')"`, '.claude/x.json', depo);
    reddedilir('echo x > .git/info/exclude', '.git/info/exclude', depo);
  } finally {
    rmSync(kap, { recursive: true, force: true });
  }
});

test('ek karar: .claude/** içine kopyalamada uzantı süzgeci yok (ikili ve uzantısız dosya da reddedilir)', () => {
  reddedilir('cp /tmp/a.png .claude/a.png', '.claude/a.png');
  reddedilir('mv /tmp/a.png .claude/', '.claude/a.png');
  reddedilir('cp /tmp/a.sh .claude/hooks/a.sh', '.claude/hooks/a.sh');
  reddedilir('install -m 755 /tmp/kanca .claude/kanca', '.claude/kanca');
  reddedilir('rsync /tmp/a.xlsx .claude/', '.claude/a.xlsx');
  // Süzgeç yalnızca .claude/** ve .git/** için kalkar; öteki yerlerde ikili dosya serbest kalır.
  izinli('cp /tmp/a.png scripts/kanca/a.png');
  izinli('cp /tmp/a.sh docs/a.sh');
});

test('ek karar: satır içi yazma türevleri (node)', () => {
  const n = (kod) => `node -e "const fs = require('fs'); ${kod}"`;
  reddedilirKod(n("fs.writeFile('docs/a.md', 'x', () => {})"), 'docs/a.md');
  izinli(n("fs.writeFile('/tmp/a.md', 'x', () => {})"));
  reddedilirKod(n("fs.promises.writeFile('docs/a.md', 'x')"), 'docs/a.md');
  izinli(n("fs.promises.writeFile('/tmp/a.md', 'x')"));
  reddedilirKod(`node -e "const fsp = require('fs/promises'); fsp.writeFile('docs/a.md', 'x')"`, 'docs/a.md');
  izinli(`node -e "const { promises } = require('fs'); promises.writeFile('/tmp/a.md', 'x')"`);
  reddedilirKod(n("fs.copyFileSync('/tmp/a.md', 'docs/a.md')"), 'docs/a.md');
  izinli(n("fs.copyFileSync('docs/kilavuz.md', '/tmp/a.md')"));
  reddedilirKod(n("fs.renameSync('/tmp/a.md', 'docs/a.md')"), 'docs/a.md');
  izinli(n("fs.renameSync('/tmp/a.md', '/tmp/b.md')"));
  reddedilirKod(n("fs.cpSync('/tmp/d', 'docs/d', { recursive: true })"), 'docs/d');
  izinli(n("fs.cpSync('docs', '/tmp/d', { recursive: true })"));
  reddedilirHesaplanmis(n("fs.copyFileSync('/tmp/a.md', hedef)"), 'copyFileSync');
  reddedilirHesaplanmis(n("fs.writeFile(p, 'x', () => {})"), 'writeFile');
});

test('ek karar: satır içi yazma türevleri (python)', () => {
  const p = (kod) => `python3 -c "import os, shutil; from pathlib import Path; ${kod}"`;
  for (const ad of ['copy', 'copy2', 'copyfile', 'copytree', 'move']) {
    reddedilirKod(p(`shutil.${ad}('/tmp/a.md', 'docs/a.md')`), 'docs/a.md');
    izinli(p(`shutil.${ad}('docs/kilavuz.md', '/tmp/a.md')`));
  }
  for (const ad of ['rename', 'replace']) {
    reddedilirKod(p(`os.${ad}('/tmp/a.md', 'docs/a.md')`), 'docs/a.md');
    izinli(p(`os.${ad}('/tmp/a.md', '/tmp/b.md')`));
  }
  reddedilirKod(p("Path('docs/a.md').write_text('x')"), 'docs/a.md');
  izinli(p("Path('/tmp/a.md').write_text('x')"));
  reddedilirKod(p("Path('docs/a.png').write_bytes(b'x')"), 'docs/a.png');
  izinli(p("Path('/tmp/a.png').write_bytes(b'x')"));
  reddedilirHesaplanmis(p("shutil.copy('/tmp/a.md', hedef)"), 'shutil.copy');
  reddedilirHesaplanmis(p("os.replace(kaynak, hedef)"), 'os.replace');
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

test('çökmede engellemez: iç hata (çok derin iç içe ayrıştırma) → çıkış 1, uyarı görünür (düzeltme turu 1)', () => {
  const r = bash('('.repeat(200_000) + 'echo x > docs/a.md');
  assert.equal(r.status, 1, r.stderr);
  assert.match(r.stderr, /Uyarı: kabuk-yazma kancası çöktü; komut engellenmedi/);
});

test('git check-ignore yarıda kalırsa (zaman aşımı gibi) komut engellenmez (düzeltme turu 1)', () => {
  const gercekGit = spawnSync('sh', ['-c', 'command -v git'], { encoding: 'utf8' }).stdout.trim();
  const klasor = mkdtempSync(path.join(GECICI, 'kanca-git-'));
  try {
    // check-ignore çağrısında kendini öldüren sahte git: spawnSync'in zaman aşımındaki gibi status null olur.
    writeFileSync(
      path.join(klasor, 'git'),
      `#!/bin/sh\nfor a in "$@"; do [ "$a" = check-ignore ] && kill -9 $$; done\nexec "${gercekGit}" "$@"\n`,
    );
    chmodSync(path.join(klasor, 'git'), 0o755);
    const r = bash('echo x > docs/a.md', KOK, { PATH: `${klasor}${path.delimiter}${process.env.PATH}` });
    assert.equal(r.status, 0, r.stderr);
  } finally {
    rmSync(klasor, { recursive: true, force: true });
  }
});

test('.claude/settings.json kancayı Bash için tanımlar', () => {
  const ayar = JSON.parse(readFileSync(path.join(KOK, '.claude', 'settings.json'), 'utf8'));
  const kancalar = ayar.hooks.PreToolUse.filter((k) => k.matcher === 'Bash').flatMap((k) => k.hooks);
  assert.deepEqual(kancalar, [
    { type: 'command', command: 'node "$CLAUDE_PROJECT_DIR"/scripts/kanca/kabuk-yazma.mjs' },
  ]);
});
