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

// Görev 30: kabukla yazılan hedef çözülemiyor (değişken, komut ikamesi, bilinmeyen klasör). Metin yer tutucu.
function reddedilirDegisken(command, hedef, cwd, env) {
  const r = bash(command, cwd, env);
  assert.equal(r.status, 2, `reddedilmeliydi (çıkış ${r.status}): ${command}\nstderr: ${r.stderr}`);
  assert.equal(
    r.stderr.trim(),
    `Kabukla yazılan \`${hedef}\` hedefi doğrudan yazılmış bir yol değil (değişken, komut ikamesi ya da bilinmeyen ` +
      'klasör); kanca hedefin depo dışında olduğunu doğrulayamaz. Yolu doğrudan yazın (örneğin ' +
      '/tmp/equiset-log.txt) ya da Edit veya Write aracını kullanın.',
    command,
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
  // Düzeltme turu 2: cd izlenmez; cd'li komutta göreli hedef doğrulanamaz (yine reddedilir).
  reddedilirDegisken('cd docs && echo x > a.md', 'a.md');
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
    // Düzeltme turu 2: cd'li komutta göreli hedef bilinmez klasöre göredir; yine reddedilir.
    reddedilirDegisken('cd ../diger && echo x > f.md', 'f.md', ana);
    reddedilirDegisken(`cd ${diger} && echo x > f.md`, 'f.md', ana);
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
  // Düzeltme turu 2: cd izlenmez; göreli hedef reddedilir (canlı kancadan daha sıkı). Mutlak hedef serbest.
  reddedilirDegisken('cd /tmp && echo x > a.md', 'a.md');
  izinli('cd /tmp && echo x > /tmp/a.md');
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

// Görev 30, bulgu 4 (karar): check-ignore yalnızca 0 döndürürse yol yoksayılmış sayılır. Hata ya da zaman aşımında
// yol yoksayılmamış sayılır ve depo içi kuralları uygulanır. Bu, düzeltme turu 1'deki "yarıda kalırsa engellenmez"
// testinin yerini alır. Betiğin kendi çöküşünde engellememe ilkesi ayrıdır ve yukarıdaki testlerde sürer.
function sahteGit(davranis) {
  const gercekGit = spawnSync('sh', ['-c', 'command -v git'], { encoding: 'utf8' }).stdout.trim();
  const klasor = mkdtempSync(path.join(GECICI, 'kanca-git-'));
  writeFileSync(
    path.join(klasor, 'git'),
    `#!/bin/sh\nfor a in "$@"; do [ "$a" = check-ignore ] && ${davranis}; done\nexec "${gercekGit}" "$@"\n`,
  );
  chmodSync(path.join(klasor, 'git'), 0o755);
  return { klasor, env: { PATH: `${klasor}${path.delimiter}${process.env.PATH}` } };
}

test('bulgu 4: git check-ignore hata verirse (çıkış 128) metin dosyasına yönlendirme reddedilir', () => {
  // target/ normalde yoksayılır (izinli testine bakın); check-ignore hata verince yoksayılmış sayılmaz.
  const { klasor, env } = sahteGit('{ echo "fatal: sahte hata" >&2; exit 128; }');
  try {
    const r = bash('echo x > target/a.txt', KOK, env);
    assert.equal(r.status, 2, r.stderr);
    assert.equal(r.stderr.trim(), `Depo içindeki \`target/a.txt\` ${ILETI_SONU}`);
  } finally {
    rmSync(klasor, { recursive: true, force: true });
  }
});

test('bulgu 4: git check-ignore yarıda kalırsa (zaman aşımı gibi) yol yoksayılmış sayılmaz, reddedilir', () => {
  // check-ignore çağrısında kendini öldüren sahte git: spawnSync'in zaman aşımındaki gibi status null olur.
  const { klasor, env } = sahteGit('kill -9 $$');
  try {
    for (const hedef of ['target/a.txt', 'docs/a.md']) {
      const r = bash(`echo x > ${hedef}`, KOK, env);
      assert.equal(r.status, 2, r.stderr);
      assert.equal(r.stderr.trim(), `Depo içindeki \`${hedef}\` ${ILETI_SONU}`);
    }
  } finally {
    rmSync(klasor, { recursive: true, force: true });
  }
});

// ---------------------------------------------------------------------------------------------
// Görev 30, bulgu 5: değişkenle verilen hedef.

test('bulgu 5: aynı komutta düz atamayla kurulan değişken çözülür; depo içiyse reddedilir', () => {
  reddedilir("f=docs/a.md && perl -0pi -e 's/a/b/' $f", 'docs/a.md');
  reddedilir("f=docs/a.md; perl -pi -e 's/a/b/' $f", 'docs/a.md');
  reddedilir("f=docs/a.md; sed -i '' s/a/b/ $f", 'docs/a.md');
  reddedilir('f=docs/a.md; echo x > $f', 'docs/a.md');
  reddedilir('f=docs/a.md; echo x > "${f}"', 'docs/a.md');
  reddedilir('f=docs/a.md; echo x | tee -a $f', 'docs/a.md');
  reddedilir('d=docs; cp /tmp/a.md $d/', 'docs/a.md');
  reddedilir('d=docs; f=$d/a.md; echo x >> $f', 'docs/a.md');
  // Düzeltme turu 2: && ardından gelen atama koşulludur; değer bilinmez (yine reddedilir).
  reddedilirDegisken('d=docs && f=$d/a.md && echo x >> $f', '$f');
  // Gerçek ihlalin biçimi (v050 Görev 9). Düzeltme turu 2: cd'li komutta değişkenli hedef reddedilir.
  reddedilirDegisken(
    `cd ${KOK} && f=crates/core/tests/analiz_senaryolar/mod.rs && perl -0pi -e 's/a/b/' $f`,
    '$f',
  );
  reddedilir(
    'f=crates/core/tests/analiz_senaryolar/mod.rs && perl -0pi -e \'s/a/b/\' $f',
    'crates/core/tests/analiz_senaryolar/mod.rs',
  );
  // Atama sırası: son atama geçerlidir.
  reddedilir('f=/tmp/a.md; f=docs/a.md; echo x > $f', 'docs/a.md');
  // Kancanın ortamındaki bir değişken aynı komutta yeniden atanırsa atanan değer geçerlidir.
  reddedilir('TMPDIR=docs; echo x > $TMPDIR/a.md', 'docs/a.md');
  // Düzeltme turu 2: cd izlenmez; cd'li komutta göreli ve değişkenli hedef reddedilir.
  reddedilirDegisken('d=docs; cd $d && echo x > a.md', 'a.md');
  reddedilirDegisken('cd docs && echo x > $PWD/a.md', '$PWD/a.md');
});

test('bulgu 5: çözülemeyen değişkenli hedef "hesaplanmış hedef" sayılır ve reddedilir', () => {
  // Düzeltme turu 4: düz sözcük listeli döngüde her değer ayrı denetlenir (yine reddedilir, ileti dosya adıyla).
  reddedilir("for f in a.md b.md; do sed -i '' s/a/b/ $f; done", 'a.md');
  reddedilirDegisken('for f in docs/*.md; do echo x >> "$f"; done', '$f');
  reddedilirDegisken('while read -r f; do echo x > $f; done < /tmp/liste', '$f');
  reddedilirDegisken("sed -i '' s/a/b/ $KANCA_TANIMSIZ_DEGISKEN", '$KANCA_TANIMSIZ_DEGISKEN');
  reddedilirDegisken('echo x > $(echo docs/a.md)', '$(echo docs/a.md)');
  reddedilirDegisken('echo x > `echo docs/a.md`', '`echo docs/a.md`');
  reddedilirDegisken('echo x > "$(git rev-parse --show-toplevel)/docs/a.md"', '$(git rev-parse --show-toplevel)/docs/a.md');
  reddedilirDegisken('f=$(echo docs/a.md); echo x > $f', '$f');
  reddedilirDegisken('echo x > ${KANCA_TANIMSIZ:-docs/a.md}', '${KANCA_TANIMSIZ:-docs/a.md}');
  reddedilirDegisken('echo x > ${TMPDIR:-docs}/a.md', '${TMPDIR:-docs}/a.md');
  reddedilirDegisken('echo x > $1', '$1');
  reddedilirDegisken('echo x > docs/$((1+1)).md', 'docs/$((1+1)).md');
  reddedilirDegisken('f=(docs/a.md); echo x > $f', '$f');
  reddedilirDegisken('export f=docs/a.md && echo x > $f', '$f');
  reddedilirDegisken('export TMPDIR=docs && echo x > $TMPDIR/a.md', '$TMPDIR/a.md');
  reddedilirDegisken('read f < /tmp/liste; cp /tmp/a.md $f', '$f');
  reddedilirDegisken('source /tmp/ortam.sh; echo x > $TMPDIR/a.md', '$TMPDIR/a.md');
  // Öneki olan atama yalnızca o komutun ortamına gider; kabuktaki $f tanımsız kalır.
  reddedilirDegisken('f=/tmp/a.md echo x > $f', '$f');
  // cd hedefi çözülemezse çalışma klasörü bilinmez; göreli hedef doğrulanamaz.
  reddedilirDegisken('cd $(git rev-parse --show-toplevel) && echo x > a.md', 'a.md');
  reddedilirDegisken('cd /tmp && cd "$KANCA_TANIMSIZ" && cp /tmp/a.md b.md', 'b.md');
  // cp: hedef klasördeyken kaynak adı çözülemezse.
  reddedilirDegisken('cp $KANCA_TANIMSIZ docs/', 'docs/$KANCA_TANIMSIZ');
});

test('bulgu 5: ${…} ve $((…)) ayrıştırması ardındaki yönlendirmeyi yutmaz', () => {
  // Eski ayrıştırıcıda `${…}` dizgi sonuna kadar yutuluyordu; yönlendirme görünmüyordu (çıkış 0).
  reddedilir('echo "${HOME}" > docs/a.md', 'docs/a.md');
  reddedilir('echo ${HOME} > docs/a.md', 'docs/a.md');
  reddedilir('echo $((1+2)) > docs/a.md', 'docs/a.md');
  izinli('echo "${HOME}" $((1+2)) > /tmp/a.md');
});

test('bulgu 5: anahtar sözcükten sonra gelen komut da denetlenir (if/then, do, {)', () => {
  reddedilir("for f in a; do sed -i '' s/a/b/ docs/a.md; done", 'docs/a.md');
  reddedilir("if true; then sed -i '' s/a/b/ docs/a.md; fi", 'docs/a.md');
  reddedilir('while false; do echo x | tee docs/a.md; done', 'docs/a.md');
  reddedilir("{ perl -pi -e 's/a/b/' docs/a.md; }", 'docs/a.md');
});

test('bulgu 5: satır içi kodda kabuk değişkeni ya da ikamesi olan yol hesaplanmış sayılır', () => {
  reddedilirHesaplanmis(`cd /tmp && node -e "require('fs').writeFileSync('$f', 'x')"`, 'writeFileSync');
  reddedilirHesaplanmis(`python3 -c "open('$(echo docs/a.md)', 'w').write('x')"`, 'open');
});

test('bulgu 5: çözülen değişken depo dışındaysa ve okuma komutlarında serbest', () => {
  const env = { TMPDIR: GECICI };
  izinli('echo x > $TMPDIR/a', KOK, env);
  izinli('echo x > ${TMPDIR}/a.md', KOK, env);
  izinli('echo x > "$TMPDIR/a.md"', KOK, env);
  izinli("sed -i '' s/a/b/ $TMPDIR/a.md", KOK, env);
  izinli('echo x > $HOME/kanca-deneme.txt');
  izinli('f=/tmp/a.md; echo x > $f');
  izinli("f=$TMPDIR/a.md && perl -0pi -e 's/a/b/' $f", KOK, env);
  izinli('d=/tmp; cp docs/kilavuz.md $d/', KOK);
  izinli('echo x > $PWD/../kanca-yok/a.md');
  // Düzeltme turu 2: cd'li komutta değişkenli hedef reddedilir.
  reddedilirDegisken('cd /tmp && echo x > $PWD/a.md', '$PWD/a.md');
  // Öneki olan atama kabuktaki değeri değiştirmez: $TMPDIR kancanın ortamındaki değerdir.
  izinli('TMPDIR=docs echo x > $TMPDIR/a.md', KOK, env);
  // Okuma: değişken yazma yerinde değil.
  izinli('cat $f');
  izinli('grep -n x $f');
  izinli('cp $f /tmp/x');
  izinli(`cp $f ${GECICI}/`);
  izinli('f=docs/kilavuz.md; cat $f; wc -l "$f"; grep -c a $f');
  izinli('for f in docs/*.md; do grep -l x $f; done');
  izinli('echo "$(cat docs/kilavuz.md)" > /tmp/a.md');
  izinli('diff <(cat $f) /tmp/a.md');
  izinli('cargo test 2>&1 > >(tee /tmp/log.txt)');
  izinli('ls docs > /dev/null');
});

// ---------------------------------------------------------------------------------------------
// Görev 30 düzeltme turu (bağımsız güvenlik gözden geçirmesi; proje sahibinin düzeltme kararları).

test('düzeltme turu: $_, OLDPWD ve cd - bilinmez; kancanın ortamından alınmaz', () => {
  const env = { _: GECICI, OLDPWD: GECICI };
  reddedilirDegisken('mkdir -p docs/new && cd $_ && echo x > a.md', 'a.md', KOK, env);
  reddedilirDegisken('mkdir -p docs/new && echo x > $_/a.md', '$_/a.md', KOK, env);
  reddedilirDegisken('cd - && echo x > a.md', 'a.md', KOK, env);
  reddedilirDegisken('cd /tmp && cd - && echo x > a.md', 'a.md', KOK, env);
  reddedilirDegisken('cd /tmp && echo x > $OLDPWD/a.md', '$OLDPWD/a.md', KOK, env);
});

test('düzeltme turu: dizi ataması ve ${…} içinde tırnak ve kaçış izlenir (iki gerileme)', () => {
  reddedilir("a=(1 ')' 2); echo x > docs/a.md", 'docs/a.md');
  reddedilir('a=( ")" ); echo x > docs/a.md', 'docs/a.md');
  reddedilir("exts=('*.md' 'a)b'); echo x > docs/a.md", 'docs/a.md');
  reddedilir('echo "${x#\\{}" > docs/a.md', 'docs/a.md');
  reddedilir('echo ${x:-{} > docs/a.md', 'docs/a.md');
  reddedilir("echo ${x:-'}'} > docs/a.md", 'docs/a.md');
  reddedilir('echo "${x:-"}"}" > docs/a.md', 'docs/a.md');
  // Dizi değerindeki komut ikamesi de taranır.
  reddedilir("a=($(sed -i '' s/a/b/ docs/a.md)); echo $a", 'docs/a.md');
  izinli("a=(1 ')' 2); echo x > /tmp/a.md");
});

test('düzeltme turu: koşullu ya da boru hattındaki atama değişkeni bilinmez yapar', () => {
  reddedilirDegisken('f=docs/a.md; false && f=/tmp/x; echo x > $f', '$f');
  // && ardından gelen atama yalnızca o && zinciri boyunca bilinir; zincir bitince bilinmez.
  reddedilirDegisken('f=docs/a.md; false && f=/tmp/x && echo a; echo x > $f', '$f');
  reddedilirDegisken('f=docs/a.md; false && f=/tmp/x || echo x > $f', '$f');
  // Düzeltme turu 2: && ardından gelen atama da koşulludur.
  reddedilirDegisken('false && f=/tmp/x && echo x > $f', '$f');
  reddedilirDegisken('f=docs/a.md; true || f=/tmp/x; echo x > $f', '$f');
  reddedilirDegisken('f=docs/a.md; f=/tmp/x | true; echo x > $f', '$f');
  reddedilirDegisken('f=docs/a.md; f=/tmp/x & echo x > $f', '$f');
  reddedilirDegisken('if test -d /yok; then f=docs/a.md; else f=/tmp/x; fi; echo x > $f', '$f');
  reddedilirDegisken('f=docs/a.md; while false; do f=/tmp/x; done; echo x > $f', '$f');
  reddedilirDegisken('case 1 in 1) TMPDIR=docs;; esac; echo x > $TMPDIR/a.md', '$TMPDIR/a.md', KOK, { TMPDIR: GECICI });
  reddedilirDegisken('g() { f=docs/a.md; }; f=/tmp/x; g; echo x > $f', '$f');
  // Koşulsuz atama çözülmeye devam eder.
  izinli('f=/tmp/a.md && echo x > $f');
  izinli('f=/tmp/a.md || true; echo x > $f');
});

test('düzeltme turu: koşullu, boru hattındaki ya da başarısız olabilecek cd çalışma klasörünü bilinmez yapar', () => {
  reddedilirDegisken('cd /tmp | cat; echo x > a.md', 'a.md');
  reddedilirDegisken('true && cd /tmp; echo x > a.md', 'a.md');
  reddedilirDegisken('if true; then cd /tmp; fi; echo x > a.md', 'a.md');
  reddedilirDegisken('cd /yok; echo x > docs/a.md', 'docs/a.md');
  reddedilirDegisken('cd /tmp; echo x > a.md', 'a.md');
  reddedilirDegisken('cd /tmp && echo a; echo x > a.md', 'a.md');
  reddedilirDegisken('cd /tmp || echo hata; echo x > a.md', 'a.md');
  // Düzeltme turu 2: cd hiç izlenmez; && zinciri ve `|| exit` de göreli hedefi doğrulamaz.
  reddedilirDegisken('cd /tmp && echo x > a.md && echo y > b.md', 'a.md');
  reddedilirDegisken('cd /tmp && echo x | tee a.md', 'a.md');
  reddedilirDegisken('cd /tmp || exit 1; echo x > a.md', 'a.md');
  reddedilirDegisken('cd /tmp || return; echo x > a.md', 'a.md');
  reddedilirDegisken('cd docs || exit 1; echo x > a.md', 'a.md');
  // Mutlak hedef cd'li komutta da serbest.
  izinli('cd web && pnpm test > /tmp/w.log 2>&1');
});

test('düzeltme turu: case dallarındaki ve function gövdelerindeki komutlar denetlenir', () => {
  reddedilir("case x in x) sed -i '' s/a/b/ docs/a.md;; esac", 'docs/a.md');
  reddedilir("case $1 in a|b) echo a;; *) perl -pi -e 's/a/b/' docs/a.md;; esac", 'docs/a.md');
  reddedilir("function g { sed -i '' s/a/b/ docs/a.md; }; g", 'docs/a.md');
  reddedilir("function g() { echo x > docs/a.md; }", 'docs/a.md');
  reddedilir("g() { tee docs/a.md; }; echo x | g", 'docs/a.md');
  izinli('case x in x) echo a > /tmp/a.md;; esac');
});

test('düzeltme turu: tek tırnaklı ya da kaçışlı $ değişken olarak çözülmez', () => {
  const env = { TMPDIR: GECICI };
  reddedilir("echo x > '$TMPDIR'", '$TMPDIR', KOK, env);
  reddedilir('echo x > "\\$TMPDIR"', '$TMPDIR', KOK, env);
  reddedilir('echo x > \\$TMPDIR', '$TMPDIR', KOK, env);
  reddedilir("f='$HOME'; echo x > $f", '$HOME');
  izinli("echo x > '/tmp/$x.md'");
  izinli("echo x > \"$TMPDIR\"'/$x.md'", KOK, env);
});

test('düzeltme turu: $(mktemp) ve $(mktemp -d) geçici yol sayılır; şablon, -p, --tmpdir ya da TMPDIR ataması varsa sayılmaz', () => {
  const env = { TMPDIR: GECICI };
  izinli('t=$(mktemp); git diff > "$t"; wc -l "$t"', KOK, env);
  izinli('t=$(mktemp -d); cp web/src/protocol.ts "$t"/', KOK, env);
  izinli('t="$(mktemp)" && cargo test > $t 2>&1', KOK, env);
  izinli('git diff > "$(mktemp)"', KOK, env);
  // Düzeltme turu 2: cd'li komutta göreli hedef reddedilir (canlı kanca da reddediyordu).
  reddedilirDegisken('d=$(mktemp -d) && cd "$d" && echo x > a.txt', 'a.txt', KOK, env);
  reddedilirDegisken('export TMPDIR=docs; t=$(mktemp); echo x > "$t"', '$t', KOK, env);
  reddedilirDegisken('TMPDIR=docs; t=$(mktemp); echo x > "$t"', '$t', KOK, env);
  reddedilirDegisken('echo x > $(mktemp docs/x.XXXX)', '$(mktemp docs/x.XXXX)', KOK, env);
  reddedilirDegisken('t=$(mktemp -p docs); echo x > "$t"', '$t', KOK, env);
  reddedilirDegisken('t=$(mktemp --tmpdir=docs); echo x > $t', '$t', KOK, env);
  reddedilirDegisken('t=$(mktemp -t x); echo x > $t', '$t', KOK, env);
  reddedilirDegisken('source /tmp/o.sh; t=$(mktemp); echo x > $t', '$t', KOK, env);
});

// ---------------------------------------------------------------------------------------------
// Görev 30 düzeltme turu 2 (ikinci güvenlik gözden geçirmesi; karar: yaklaşım tersine çevrilir). Gerçek kabuk zsh.

function reddedilirCikis(command, cwd = KOK, env) {
  const r = bash(command, cwd, env);
  assert.equal(r.status, 2, `reddedilmeliydi (çıkış ${r.status}): ${command}\nstderr: ${r.stderr}`);
}

test('düzeltme turu 2: zorunlu testler (|| return, MULTIOS)', () => {
  reddedilirDegisken('cd /tmp || return; echo x > a.md', 'a.md');
  reddedilir('echo x > /tmp/a > docs/b.md', 'docs/b.md');
  reddedilir('echo x >> /tmp/a > docs/b.md 2> /tmp/c', 'docs/b.md');
  izinli('echo x > /tmp/a >> /tmp/b');
});

test('düzeltme turu 2: cd izlenmez; cd, pushd, popd, chdir, builtin, eval ya da source varsa göreli ve değişkenli hedef reddedilir', () => {
  const R = KOK;
  for (const k of [
    'test -d /yok && { cd /yok || exit; }; echo x > a.md',
    'false && { true; cd /tmp || exit; }; echo x > a.md',
    '! cd /yok && echo x > a.md',
    '! cd /yok || exit; echo x > a.md',
    'cd /yok || exit | cat; echo x > a.md',
    'cd /yok || exit & echo x > a.md',
    'if false; then \\fi 2>/dev/null; cd /tmp || exit; fi; echo x > a.md',
    'x=$(case a in a) cd /tmp || exit;; esac); echo x > a.md',
    '(case a in a) cd /tmp || exit;; esac); echo x > a.md',
    `cd /tmp && cd -- ${R}/docs && echo x > a.md`,
    `cd /tmp && cd -q ${R}/docs && echo x > a.md`,
    `cd /tmp && cd tmp ${R.slice(1)}/docs && echo x > a.md`,
    `cd /tmp && pushd ${R}/docs && echo x > a.md`,
    `cd /tmp && popd && echo x > a.md`,
    `cd /tmp && builtin cd ${R}/docs && echo x > a.md`,
    `cd /tmp && eval cd ${R}/docs && echo x > a.md`,
    `cd /tmp && CDPATH=${R} && cd docs && echo x > a.md`,
    `cd /tmp && "cd" ${R}/docs && echo x > a.md`,
    `cd /tmp && c\\d ${R}/docs && echo x > a.md`,
    `chdir ${R}/docs && echo x > a.md`,
    `cd /tmp && function g { echo x > a.md; } && cd ${R}/docs && g`,
    `cd /tmp || exit; for i in 1 2; do echo x > a.md; cd ${R}/docs || exit; done`,
    `cd /tmp && node -e "require('fs').writeFileSync('a.md', 'x')"`,
  ]) reddedilirCikis(k);
  // Çözülemeyen değişkenli hedef de (düzeltme turu 3: ortamdan ya da $(mktemp)'ten mutlak yola çözülenler hariç).
  reddedilirDegisken(`f=${R}/docs/a.md; cd /tmp && echo x > $=f`, '$=f');
  // cd'siz komutta göreli hedef oturumun cwd'sine göre çözülür.
  reddedilir('echo x > docs/a.md', 'docs/a.md');
  izinli('echo x > target/a.txt');
  // Mutlak hedef cd'li komutta serbest.
  izinli('cd crates/core && cargo test 2>&1 | tee /tmp/c.log');
});

test('düzeltme turu 2: yalnızca en üst düzeyde koşulsuz düz atama çözülür', () => {
  reddedilirDegisken('f=/tmp/x.txt; g() { echo x > $f; }; f=docs/a.md; g', '$f');
  reddedilirDegisken('f=/tmp/x.txt; for i in 1 2; do echo x > $f; f=docs/a.md; done', '$f');
  reddedilirDegisken('f=/tmp/x.txt; while read -r l; do echo x > $f; f=docs/a.md; done < /tmp/l', '$f');
  reddedilirDegisken('f=docs/a.md; false && { true; f=/tmp/x; }; echo x > $f', '$f');
  reddedilirDegisken('f=docs/a.md; if false; then "fi" 2>/dev/null; f=/tmp/x; fi; echo x > $f', '$f');
  reddedilirDegisken('f=docs/a.md; x=$(case a in a) f=/tmp/x;; esac); echo x > $f', '$f');
  reddedilirDegisken('f=docs/a.md; (case a in a) f=/tmp/x;; esac); echo x > $f', '$f');
  reddedilirDegisken('f=docs/a.md; f=/tmp/x &| echo x > $f', '$f');
  reddedilirDegisken('f=docs/a.md; ! f=/tmp/x; echo x > $f', '$f');
  reddedilirDegisken('f=docs/a.md; (f=/tmp/x); echo x > $f', '$f');
  reddedilirDegisken('mktemp() { echo docs/a.md; }; t=$(mktemp); echo x > $t', '$t', KOK, { TMPDIR: GECICI });
  reddedilirDegisken('function mktemp { echo docs/a.md; }; t=$(mktemp); echo x > $t', '$t', KOK, { TMPDIR: GECICI });
  reddedilirDegisken('declare -n r=TMPDIR; r=docs; t=$(mktemp); echo x > $t', '$t', KOK, { TMPDIR: GECICI });
  reddedilirDegisken('declare -n r=f; f=/tmp/x; r=docs/a.md; echo x > $f', '$f');
  reddedilirDegisken('t=$(mktemp\u00a0); echo x > ${t}docs/a.md', '${t}docs/a.md', KOK, { TMPDIR: GECICI });
  reddedilirDegisken('RANDOM=/tmp/x.log; echo x > $RANDOM', '$RANDOM');
  reddedilirDegisken('alias mktemp="echo docs/a.md"\nt=$(mktemp); echo x > $t', '$t', KOK, { TMPDIR: GECICI });
  // Çözülenler: en üst düzeyde koşulsuz atama ve kancanın ortamı.
  izinli('f=/tmp/a.md; echo x > $f');
  izinli('f=/tmp/a.md && echo x > $f');
  izinli('t=$(mktemp); git diff > "$t"', KOK, { TMPDIR: GECICI });
});

test('düzeltme turu 2: zsh sözdizimi (yönlendirmeler, &|, $=f, $f:s, ~-, çift tırnaklı ${…} içinde \')', () => {
  for (const k of [
    'echo x >>| docs/a.md',
    'echo x &>| docs/a.md',
    'echo x &>! docs/a.md',
    'echo x >&| docs/a.md',
    'echo x >>&| docs/a.md',
    'echo x >>& docs/a.md',
    'echo x >! docs/a.md',
    'echo x >>! docs/a.md',
    'echo x 1<> docs/a.md',
    'exec 5<>docs/a.md',
    `echo x > ~-/docs/a.md`,
    `echo x > ~+/docs/a.md`,
    `echo x > ~${os.userInfo().username}/kanca-deneme.md`,
    `f=/tmp/a.md; echo x > $f:s@/tmp@${KOK}/docs@`,
    'f=/tmp/a.md; echo x > $f[1]',
    'f=/tmp/a.md; echo x > $^f',
    'f=/tmp/a.md; echo x > $~f',
    "x=a; echo \"${x:-'}\" > docs/a.md; echo \"'\"",
  ]) reddedilirCikis(k);
  izinli('echo x >| /tmp/a.txt');
  izinli('echo x >>| /tmp/a.txt');
  izinli('echo x &>| /tmp/a.txt');
  izinli('sleep 1 &| echo x > /tmp/a.txt');
  izinli('cat <> /tmp/a.txt');
});

// ---------------------------------------------------------------------------------------------
// Görev 30 düzeltme turu 3 (iki ek karar).

test('düzeltme turu 3: ortamdan ya da $(mktemp)\'ten mutlak yola çözülen değişken cd\'li komutta da mutlak yoldur', () => {
  const env = { TMPDIR: GECICI };
  // Zorunlu testler.
  izinli('cd web && pnpm test > "$TMPDIR/w.log"', KOK, env);
  izinli('t=$(mktemp); cd web && pnpm test > "$t"', KOK, env);
  reddedilirDegisken('cd /tmp && echo x > a.txt', 'a.txt');
  reddedilirDegisken('export TMPDIR=docs; cd web && echo x > "$TMPDIR/a"', '$TMPDIR/a', KOK, env);
  // Ek: ortamdan ve mktemp'ten başka biçimler.
  izinli('cd web && pnpm test 2>&1 | tee "${TMPDIR}w.log"', KOK, env);
  izinli('cd web && pnpm test > ~/kanca-w.log');
  izinli('d=$(mktemp -d); cd web && pnpm build > "$d/b.log"', KOK, env);
  // Aynı komutta yeniden atanan değişken bilinmez kalır.
  reddedilirDegisken('TMPDIR=docs; cd web && echo x > "$TMPDIR/a"', '$TMPDIR/a', KOK, env);
  reddedilirDegisken('t=$(mktemp); t=a.md; cd web && echo x > "$t"', '$t', KOK, env);
  reddedilirDegisken('t=$(mktemp); cd web && t=b.md && echo x > "$t"', '$t', KOK, env);
  // Düzeltme turu 4: değeri düz yazılmış mutlak yol olan atama cd'li komutta da mutlaktır; göreli değer ve PWD değil.
  izinli('f=/tmp/a.log; cd web && echo x > "$f"');
  reddedilirDegisken('f=a.log; cd web && echo x > "$f"', '$f');
  reddedilirDegisken('cd web && echo x > "$PWD/a.log"', '$PWD/a.log');
  // Ortamdaki değer göreliyse mutlak sayılmaz.
  reddedilirDegisken('cd web && echo x > "$KANCA_GORELI/a"', '$KANCA_GORELI/a', KOK, { KANCA_GORELI: 'docs' });
  reddedilirCikis('echo x > "$KANCA_GORELI/a.md"', KOK, { KANCA_GORELI: 'docs' });
});

test('düzeltme turu 3: tırnak içindeki sözcükler (commit iletisindeki "eval", "case", "cd") anahtar sözcük sayılmaz', () => {
  const env = { TMPDIR: GECICI };
  izinli('t=$(mktemp); git commit -m "fix case and eval" > "$t"', KOK, env);
  izinli("t=$(mktemp); git log --grep 'function' > \"$t\"", KOK, env);
  izinli('echo "cd docs" > target/a.txt');
  izinli("git commit -m 'source: cd ile değişti' && cargo test > target/t.log");
  // Komut konumundaki tırnaklı sözcük yine sayılır; tırnak dışı sözcük de.
  reddedilirDegisken('"cd" docs && echo x > a.md', 'a.md');
  reddedilirDegisken("'eval' cd docs; echo x > a.md", 'a.md');
  reddedilirDegisken('t=$(mktemp); eval "t=docs/a.md"; echo x > "$t"', '$t', KOK, env);
  // `$` içeren çift tırnak ayıklanmaz (içinde kod olabilir): case yine sayılır.
  reddedilirDegisken('t=$(mktemp); x="$(case a in a) echo;; esac)"; echo x > "$t"', '$t', KOK, env);
});

// ---------------------------------------------------------------------------------------------
// Görev 30 düzeltme turu 4 (üçüncü güvenlik gözden geçirmesi; düzeltme turu 4 kararları).

test('düzeltme turu 4: mutlak yollu düz atama cd\'li komutta da mutlak yoldur; .. çözülüp depoya karşı denetlenir', () => {
  // Zorunlu testler.
  izinli('f=/tmp/a.log; cd web && echo x > "$f"');
  reddedilirDegisken('f=docs/a.md; cd web && echo x > "$f"', '$f');
  reddedilir(`f=/tmp/../${KOK.slice(1)}/docs/a.md; echo x > "$f"`, 'docs/a.md');
  // Ek: aynı biçim cd'li komutta; gerçekçi kalıp.
  reddedilirCikis(`f=/tmp/../${KOK.slice(1)}/docs/a.md; cd web && echo x > "$f"`);
  izinli('LOG=/tmp/pw.log; cd web && pnpm exec playwright test > "$LOG" 2>&1');
  // ~ yalnızca tırnaksızsa genişletilir.
  izinli('f=~/kanca-x.log; cd web && echo x > "$f"');
  reddedilirDegisken('f="~/x.log"; cd web && echo x > "$f"', '$f');
  reddedilir('echo x > "~/a.md"', '~/a.md');
  reddedilir("echo x > '~'", '~');
  // Değerinde *, ? ya da [ olan atamaya kural uygulanmaz.
  reddedilirDegisken('f=/tmp/l*/a.md; cd web && echo x > "$f"', '$f');
  reddedilirDegisken('f=/tmp/a?.log; cd web && echo x > "$f"', '$f');
  reddedilirDegisken('f=/tmp/[ab].log; cd web && echo x > "$f"', '$f');
  // Birden çok kez atanan değişken bilinmez kalır.
  reddedilirDegisken('f=/tmp/a.log; f=/tmp/b.log; cd web && echo x > "$f"', '$f');
  reddedilirDegisken('f=/tmp/a.log; cd web && f=b.md && echo x > "$f"', '$f');
});

test('düzeltme turu 4: anahtar sözcük taraması heredoc gövdeleri çıkarılmış metinde yapılır', () => {
  const env = { TMPDIR: GECICI };
  // Zorunlu test.
  izinli("t=$(mktemp); cat > \"$t\" <<'EOF'\ncase function source\nEOF", KOK, env);
  izinli("t=$(mktemp); cat > \"$t\" <<'EOF'\nfunction f() { return 1 }\nEOF\nnode \"$t\"", KOK, env);
  izinli("cat > \"$TMPDIR/b.md\" <<'EOF'\nselect the right source; cd there, it's eval\nEOF", KOK, env);
  izinli("t=$(mktemp); git commit -m \"$(cat <<'EOF'\nfix case\nEOF\n)\" > \"$t\" 2>&1", KOK, env);
  // Gövdeden sonra gelen gerçek komut yine sayılır.
  reddedilirCikis("cat <<'EOF'\nx\nEOF\ncd docs && echo y > ../CLAUDE.md");
  reddedilirCikis("cat <<EOF\nit's\nEOF\ncd /tmp; echo x > a.md");
  reddedilirCikis("t=$(mktemp); cat <<'EOF'\nx\nEOF\neval \"t=docs/a.md\"; echo x > \"$t\"", KOK, env);
});

test('düzeltme turu 4: düz sözcük listeli döngüde her değer ayrı denetlenir; $$ sayıdır', () => {
  // Zorunlu testler.
  izinli('for i in 1 2 3; do cargo test > /tmp/run$i.log; done');
  izinli('cargo test > /tmp/run-$$.log');
  reddedilirCikis('for i in a ../docs/x; do echo x > /tmp/$i.md; done');
  reddedilirCikis('for f in *.md; do echo x > $f; done');
  // Ek.
  izinli('for p in chromium webkit; do pnpm exec playwright test > "/tmp/pw-$p.log" 2>&1; done');
  izinli('for i in 1 2; do cargo test > "$TMPDIR/run$i.log"; done', KOK, { TMPDIR: GECICI });
  reddedilir('for f in a.md b.md; do echo x > docs/$f; done', 'docs/a.md');
  reddedilir('for f in x.md a.md; do echo x | tee docs/$f; done', 'docs/x.md');
  reddedilirCikis('for i in $(seq 3); do echo x > /tmp/r$i; done');
  reddedilirCikis('for i in $X; do echo x > /tmp/r$i; done');
  reddedilirCikis('for i in "a b"; do echo x > /tmp/$i; done');
  reddedilirCikis('for i in 1; do :; done; echo x > docs/$i.md');
  reddedilirCikis('for i in 1 2; do echo; done; i=docs; for i in a; do :; done; echo x > $i/a.md');
});

test('düzeltme turu 4: çift tırnak içindeki $(…) de taranır', () => {
  reddedilir('r="$(cargo test | tee docs/a.md)"', 'docs/a.md');
  // Ters tırnak $(…)'ün eski biçimidir: çift tırnak içinde o da taranır.
  reddedilir('r="`cargo test | tee docs/a.md`"', 'docs/a.md');
  izinli('r="`git rev-parse HEAD`"; echo "$r" > /tmp/r.txt');
  reddedilir("x=\"$(sed -i '' s/a/b/ docs/a.md)\"", 'docs/a.md');
  izinli('r="$(cargo test 2>&1 | tail -3)"; echo "$r" > /tmp/r.txt');
  izinli("git commit -m \"$(cat <<'EOF'\nfeat: a -> b > c.md\nEOF\n)\"");
});

// ---------------------------------------------------------------------------------------------
// Görev 30, bulgu 1 ve 3: satır içi koddaki yolda ters eğik çizgi (kaçış dizisi) varsa yol hesaplanmış sayılır.

test('bulgu 1 ve 3: kaçış dizili düz yol hesaplanmış hedef sayılır (bütün kalıplar)', () => {
  // '\x2f' + mutlak yol: JS/Python'da '/' olur; eski betik yolu /tmp'ye göreli sanıyordu.
  const kacisli = '\\x2f' + path.join(KOK, 'docs', 'a.md').slice(1);
  reddedilirHesaplanmis(`cd /tmp && node -e "require('fs').writeFileSync('${kacisli}', 'x')"`, 'writeFileSync');
  reddedilirHesaplanmis(`cd /tmp && node -e 'require("fs").appendFileSync("${kacisli}", "x")'`, 'appendFileSync');
  reddedilirHesaplanmis("cd /tmp && node -e 'require(\"fs\").writeFileSync(`" + kacisli + "`, \"x\")'", 'writeFileSync');
  reddedilirHesaplanmis(`cd /tmp && node -e "require('fs').copyFileSync('/tmp/a', '${kacisli}')"`, 'copyFileSync');
  reddedilirHesaplanmis(`cd /tmp && node -e "require('fs').renameSync('/tmp/a', '${kacisli}')"`, 'renameSync');
  reddedilirHesaplanmis(`cd /tmp && python3 -c "open('${kacisli}', 'w').write('x')"`, 'open');
  reddedilirHesaplanmis(`cd /tmp && python3 -c "from pathlib import Path; Path('${kacisli}').write_text('x')"`, 'write_text');
  reddedilirHesaplanmis(`cd /tmp && python3 -c "import shutil; shutil.copy('/tmp/a', '${kacisli}')"`, 'shutil.copy');
  reddedilirHesaplanmis(`cd /tmp && python3 -c "import os; os.replace('/tmp/a', '${kacisli}')"`, 'os.replace');
  reddedilirHesaplanmis(`cd /tmp && python3 -c "from pathlib import Path; Path('${kacisli}').open('w').write('x')"`, 'open');
  // \u kaçışı ve yalnızca kaçışlı tek karakter.
  reddedilirHesaplanmis(`node -e "require('fs').writeFileSync('\\u0064ocs/a.md', 'x')"`, 'writeFileSync');
  reddedilirHesaplanmis(`node -e "require('fs').writeFileSync('/tmp/a\\\\b.md', 'x')"`, 'writeFileSync');
  // Kaçışsız depo dışı yol serbest kalır.
  izinli(`node -e "require('fs').writeFileSync('/tmp/a.md', 'x')"`);
});

// ---------------------------------------------------------------------------------------------
// Görev 30, bulgu 2: çalışma klasörünün altındaki her yol, arada iç içe .git olsa da depo içidir.

test('bulgu 2: iç içe depo ve alt modül çalışma klasörünün içinde sayılır', () => {
  const kap = mkdtempSync(path.join(GECICI, 'kanca-ic-'));
  try {
    const ana = path.join(kap, 'ana');
    const alt = path.join(kap, 'alt');
    const diger = path.join(kap, 'diger');
    for (const k of [ana, alt]) {
      spawnSync('git', ['init', '-q', k]);
      git(k, 'commit', '-q', '--allow-empty', '-m', 'ilk');
    }
    writeFileSync(path.join(ana, '.gitignore'), 'yok/\n');
    spawnSync('git', ['init', '-q', path.join(ana, 'ic')]);
    spawnSync('git', ['init', '-q', path.join(ana, 'yok', 'ic2')]);
    git(ana, '-c', 'protocol.file.allow=always', 'submodule', 'add', '-q', alt, 'altmodul');
    git(ana, 'commit', '-q', '-m', 'alt modül');
    git(ana, 'worktree', 'add', '-q', '--detach', diger);
    reddedilir('echo x > ic/a.md', 'ic/a.md', ana);
    reddedilir('cp /tmp/a.md ic/', 'ic/a.md', ana);
    reddedilir("sed -i '' s/a/b/ ic/a.md", 'ic/a.md', ana);
    reddedilirKod(`node -e "require('fs').writeFileSync('ic/a.md', 'x')"`, 'ic/a.md', ana);
    reddedilir('echo x > altmodul/a.md', 'altmodul/a.md', ana);
    reddedilirDegisken('cd ic && echo x > a.md', 'a.md', ana);
    reddedilir('echo x > ../ana/ic/a.md', path.join(realpathSync.native(ana), 'ic', 'a.md'), diger);
    // İç içe depo yoksayılan bir klasördeyse dış deponun check-ignore'u 0 döner: serbest.
    izinli('echo x > yok/ic2/a.md', ana);
  } finally {
    rmSync(kap, { recursive: true, force: true });
  }
});

test('.claude/settings.json kancayı Bash için tanımlar', () => {
  const ayar = JSON.parse(readFileSync(path.join(KOK, '.claude', 'settings.json'), 'utf8'));
  const kancalar = ayar.hooks.PreToolUse.filter((k) => k.matcher === 'Bash').flatMap((k) => k.hooks);
  assert.deepEqual(kancalar, [
    { type: 'command', command: 'node "$CLAUDE_PROJECT_DIR"/scripts/kanca/kabuk-yazma.mjs' },
  ]);
});
