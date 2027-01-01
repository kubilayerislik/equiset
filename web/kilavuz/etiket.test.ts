// Kılavuz sürümünün etiketi kuralı (Görev 31): üç durum hem CI adımında (etiketiGetir) hem yontemKilavuzu'nda.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { DEPO_KOKU } from './html.ts';
import { devsiz, etiketKarari, etiketiGetir } from './etiket.ts';
import { yontemKilavuzu } from './typst.ts';

test('etiket_karari: etiket varsa alınır; yoksa sürüm -dev\'siz pakete eşitse çalışma ağacı; değilse düşer', () => {
  assert.equal(devsiz('0.3.1-dev'), '0.3.1');
  assert.equal(devsiz('0.3.1'), '0.3.1');
  assert.equal(etiketKarari(true, '0.3.0', '0.3.1-dev'), 'etiket');
  assert.equal(etiketKarari(false, '0.3.1', '0.3.1-dev'), 'calisma-agaci');
  assert.equal(etiketKarari(false, '0.3.1', '0.3.1'), 'calisma-agaci');
  assert.equal(etiketKarari(false, '0.3.0', '0.3.1-dev'), 'dus');
  assert.equal(etiketKarari(false, '0.3.2', '0.3.1-dev'), 'dus');
});

/** Sahte git: ls-remote'un çıkış kodu verilir; çağrılar kaydedilir. */
function sahteGit(lsRemote: number, fetch = 0) {
  const cagrilar: string[][] = [];
  const komut = (args: string[]) => {
    cagrilar.push(args);
    if (args[0] === 'ls-remote') return { kod: lsRemote, cikti: lsRemote === 128 ? 'fatal: unable to access' : '' };
    if (args[0] === 'fetch') return { kod: fetch, cikti: fetch === 0 ? '' : 'fatal: x' };
    throw new Error(`beklenmeyen git çağrısı: ${args.join(' ')}`);
  };
  return { komut, cagrilar };
}

test('ci_adimi_etiket_var: etiket getirilir, adım geçer', () => {
  const g = sahteGit(0);
  const s = etiketiGetir('0.3.0', '0.3.1-dev', g.komut);
  assert.equal(s.kod, 0);
  assert.deepEqual(g.cagrilar, [
    ['ls-remote', '--exit-code', '--tags', 'origin', 'refs/tags/v0.3.0'],
    ['fetch', '--no-tags', '--depth=1', 'origin', 'refs/tags/v0.3.0:refs/tags/v0.3.0'],
  ]);
  assert.ok(!s.satirlar.some((x) => x.startsWith('::')), s.satirlar.join('\n'));
});

test('ci_adimi_etiket_yok_surum_esit: uyarı satırı yazılır, getirilmez, adım geçer', () => {
  const g = sahteGit(2);
  const s = etiketiGetir('0.3.1', '0.3.1-dev', g.komut);
  assert.equal(s.kod, 0);
  assert.equal(g.cagrilar.length, 1);
  assert.equal(s.satirlar.length, 1);
  assert.match(s.satirlar[0] ?? '', /^::warning::v0\.3\.1 etiketi yok; yöntem kılavuzu çalışma ağacından/);
});

test('ci_adimi_etiket_yok_surum_farkli: adım düşer', () => {
  const g = sahteGit(2);
  const s = etiketiGetir('0.3.2', '0.3.1-dev', g.komut);
  assert.equal(s.kod, 1);
  assert.match(s.satirlar[0] ?? '', /^::error::v0\.3\.2 etiketi yok ve KILAVUZ_SURUMU \(0\.3\.2\).*\(0\.3\.1\) eşit değil/);
});

test('ci_adimi_hatalar: ls-remote hatası, getirme hatası ve bozuk sürüm adımı düşürür (etiket yok sayılmaz)', () => {
  assert.equal(etiketiGetir('0.3.1', '0.3.1-dev', sahteGit(128).komut).kod, 1);
  assert.equal(etiketiGetir('0.3.0', '0.3.1-dev', sahteGit(0, 128).komut).kod, 1);
  const bozuk = sahteGit(0);
  assert.equal(etiketiGetir('0.3', '0.3.1-dev', bozuk.komut).kod, 1);
  assert.equal(bozuk.cagrilar.length, 0);
});

test('ci_yml_adimi_etiket_ts_i_calistirir ve devre dışı değil', () => {
  const yml = readFileSync(path.join(DEPO_KOKU, '.github', 'workflows', 'ci.yml'), 'utf8');
  const i = yml.indexOf('- name: Kılavuz sürümünün etiketi');
  assert.ok(i >= 0, 'adım yok');
  const adim = yml.slice(i, yml.indexOf('\n\n', i));
  assert.match(adim, /run: node web\/kilavuz\/etiket\.ts/);
  assert.doesNotMatch(adim, /\bif:|continue-on-error/);
});

/** Geçici depo: web/package.json (0.3.1-dev), v0.3.0 etiketinde "ETİKET", çalışma ağacında "AĞAÇ". */
function geciciDepo() {
  const kok = mkdtempSync(path.join(tmpdir(), 'kilavuz-etiket-'));
  const git = (...a: string[]) => execFileSync('git', ['-C', kok, ...a], { stdio: 'ignore' });
  mkdirSync(path.join(kok, 'web'));
  mkdirSync(path.join(kok, 'docs'));
  writeFileSync(path.join(kok, 'web', 'package.json'), JSON.stringify({ version: '0.3.1-dev' }));
  writeFileSync(path.join(kok, 'docs', 'kilavuz.md'), '# ETİKET\n');
  git('init', '-q');
  git('add', '.');
  git('-c', 'user.name=t', '-c', 'user.email=t@t', '-c', 'commit.gpgsign=false', 'commit', '-q', '-m', 'x');
  git('-c', 'tag.gpgsign=false', 'tag', 'v0.3.0');
  writeFileSync(path.join(kok, 'docs', 'kilavuz.md'), '# AĞAÇ\n');
  return { kok, temizle: () => rmSync(kok, { recursive: true, force: true }) };
}

test('yontem_kilavuzu_uc_durum: etiketten, uyarıyla çalışma ağacından, ya da hata', () => {
  const d = geciciDepo();
  try {
    const uyarilar: string[] = [];
    const uyar = (s: string) => uyarilar.push(s);
    assert.equal(yontemKilavuzu(d.kok, '0.3.0', uyar), '# ETİKET\n');
    assert.deepEqual(uyarilar, []);
    assert.equal(yontemKilavuzu(d.kok, '0.3.1', uyar), '# AĞAÇ\n');
    assert.equal(uyarilar.length, 1);
    assert.match(uyarilar[0] ?? '', /v0\.3\.1 etiketi yok; yöntem kılavuzu çalışma ağacından/);
    assert.throws(() => yontemKilavuzu(d.kok, '0.3.2', uyar), /v0\.3\.2 etiketi yok ve KILAVUZ_SURUMU.*git fetch --no-tags origin/);
    assert.equal(uyarilar.length, 1);
  } finally {
    d.temizle();
  }
});
