#!/usr/bin/env node
// Görev 28: Claude Code PreToolUse kancası (matcher: Bash).
// Depo içindeki bir dosyaya kabukla yazan komutları reddeder (proje kuralı: dosyalar yalnızca
// düzenleme aracıyla değiştirilir). Girdi: kancanın JSON'u stdin'den. Çıkış kodları:
//   0 → izin, 2 → ret (ileti stderr'e), 1 → betik çöktü; komut engellenmez, uyarı görünür.
// Bilinen sınır: bir betiğin kendi içinde yaptığı yazmaları göremez. Bir korkuluktur, kum havuzu değildir.
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

export const METIN_UZANTILARI = new Set([
  '.rs', '.ts', '.tsx', '.js', '.mjs', '.md', '.json', '.typ', '.R',
  '.yml', '.yaml', '.toml', '.css', '.html', '.txt', '.csv',
]);

export function ileti(yol) {
  return (
    `Depo içindeki \`${yol}\` dosyasına kabukla yazılamaz (proje kuralı: dosyalar yalnızca düzenleme ` +
    'aracıyla değiştirilir). Edit ya da Write aracını kullanın. Geçici dosyalar için scratchpad klasörünü ' +
    "ya da /tmp'yi kullanabilirsiniz."
  );
}

// ---------------------------------------------------------------------------------------------
// Kabuk ayrıştırıcısı. Tırnaklı dizgiler ve heredoc gövdeleri yönlendirme taramasına girmez:
// tırnak içindeki metin yalnızca kelimenin değerine katılır, heredoc gövdesi atlanır.
// Kelime: { deger, ikame } — ikame: değer komut/süreç ikamesi içerir (yol çözülemez).
// Basit komut: { kelimeler, yonler: [{ op, fd, hedef }], altlar: [tırnaksız $( ), `…`, <( ) listeleri] }.
// Liste öğesi: basit komut ya da { altkabuk: liste }.

const AYIRICI = ' \t\n;|&()<>';
const YONLENDIRME = /^(\d*)(&>>|&>|>>|>\||>&|<<<|<<-|<<|<&|<>|>|<)/;

class Ayristirici {
  constructor(s) {
    this.s = s;
    this.i = 0;
    this.heredoclar = [];
  }

  liste(kapanis) {
    const s = this.s;
    const ogeler = [];
    let komut = yeniKomut();
    const bitir = () => {
      if (komut.kelimeler.length || komut.yonler.length || komut.altlar.length) ogeler.push(komut);
      komut = yeniKomut();
    };
    while (this.i < s.length) {
      const c = s[this.i];
      if (c === ' ' || c === '\t') { this.i++; continue; }
      if (c === '\\' && s[this.i + 1] === '\n') { this.i += 2; continue; }
      if (c === '\n') { this.i++; this.heredocGovdeleri(); bitir(); continue; }
      if (c === '#') {
        while (this.i < s.length && s[this.i] !== '\n') this.i++;
        continue;
      }
      if (c === ')') {
        this.i++;
        if (kapanis === ')') { bitir(); return ogeler; }
        continue;
      }
      if (c === ';' || c === '|' || (c === '&' && s[this.i + 1] !== '>')) {
        this.i++;
        if (';|&'.includes(s[this.i]) && !(s[this.i] === '&' && s[this.i + 1] === '>')) this.i++;
        bitir();
        continue;
      }
      if (c === '(') {
        this.i++;
        bitir();
        ogeler.push({ altkabuk: this.liste(')') });
        continue;
      }
      if ((c === '<' || c === '>') && s[this.i + 1] === '(') {
        komut.kelimeler.push(this.surecIkamesi(komut));
        continue;
      }
      if (this.yonlendirme(komut)) continue;
      komut.kelimeler.push(this.kelime(komut));
    }
    bitir();
    return ogeler;
  }

  surecIkamesi(komut) {
    this.i += 2;
    komut.altlar.push(this.liste(')'));
    return { deger: '', ikame: true };
  }

  yonlendirme(komut) {
    const m = YONLENDIRME.exec(this.s.slice(this.i, this.i + 16));
    if (!m) return false;
    this.i += m[0].length;
    while (this.s[this.i] === ' ' || this.s[this.i] === '\t') this.i++;
    const op = m[2];
    let hedef;
    if ((this.s[this.i] === '<' || this.s[this.i] === '>') && this.s[this.i + 1] === '(') {
      hedef = this.surecIkamesi(komut);
    } else {
      hedef = this.kelime(komut);
    }
    if (op === '<<' || op === '<<-') this.heredoclar.push({ sinir: hedef.deger, sekme: op === '<<-' });
    komut.yonler.push({ op, fd: m[1], hedef });
    return true;
  }

  heredocGovdeleri() {
    const s = this.s;
    while (this.heredoclar.length) {
      const { sinir, sekme } = this.heredoclar.shift();
      while (this.i < s.length) {
        let j = s.indexOf('\n', this.i);
        if (j < 0) j = s.length;
        let satir = s.slice(this.i, j);
        this.i = Math.min(j + 1, s.length);
        if (sekme) satir = satir.replace(/^\t+/, '');
        if (satir === sinir) break;
      }
    }
  }

  // `$((…))` ya da `${…}`: eşleşen kapanışa kadar atlanır; ham metin döner.
  dengeliAtla(ac, kapa) {
    const bas = this.i;
    let derinlik = 0;
    for (this.i++; this.i < this.s.length; this.i++) {
      const c = this.s[this.i];
      if (c === ac) derinlik++;
      else if (c === kapa && --derinlik === 0) { this.i++; break; }
    }
    return this.s.slice(bas, this.i);
  }

  tersTirnak() {
    const s = this.s;
    let icerik = '';
    for (this.i++; this.i < s.length; this.i++) {
      const c = s[this.i];
      if (c === '\\' && this.i + 1 < s.length) { icerik += s[++this.i]; continue; }
      if (c === '`') { this.i++; break; }
      icerik += c;
    }
    return icerik;
  }

  komutIkamesi(komut) {
    const bas = this.i;
    if (this.s[this.i + 2] === '(') {
      this.i++;
      return '$' + this.dengeliAtla('(', ')');
    }
    this.i += 2;
    const ic = this.liste(')');
    if (komut) komut.altlar.push(ic);
    return this.s.slice(bas, this.i);
  }

  ciftTirnak() {
    const s = this.s;
    let deger = '';
    let ikame = false;
    this.i++;
    while (this.i < s.length) {
      const c = s[this.i];
      if (c === '"') { this.i++; break; }
      if (c === '\\') {
        const d = s[this.i + 1];
        if (d !== undefined && '$`"\\\n'.includes(d)) {
          if (d !== '\n') deger += d;
          this.i += 2;
        } else {
          deger += c;
          this.i++;
        }
        continue;
      }
      if (c === '$' && s[this.i + 1] === '(') {
        // Tırnak içindeki ikame atılır (taranmaz); yalnızca sonunu bulmak için ayrıştırılır.
        if (s[this.i + 2] !== '(') ikame = true;
        deger += this.komutIkamesi(null);
        continue;
      }
      if (c === '$' && s[this.i + 1] === '{') {
        this.i++;
        deger += '$' + this.dengeliAtla('{', '}');
        continue;
      }
      if (c === '`') {
        ikame = true;
        deger += '`' + this.tersTirnak() + '`';
        continue;
      }
      deger += c;
      this.i++;
    }
    return { deger, ikame };
  }

  kelime(komut) {
    const s = this.s;
    let deger = '';
    let ikame = false;
    while (this.i < s.length) {
      const c = s[this.i];
      if (AYIRICI.includes(c)) break;
      if (c === '\\') {
        if (s[this.i + 1] !== '\n') deger += s[this.i + 1] ?? '';
        this.i += 2;
        continue;
      }
      if (c === "'") {
        let j = s.indexOf("'", this.i + 1);
        if (j < 0) j = s.length;
        deger += s.slice(this.i + 1, j);
        this.i = j + 1;
        continue;
      }
      if (c === '"') {
        const t = this.ciftTirnak();
        deger += t.deger;
        ikame ||= t.ikame;
        continue;
      }
      if (c === '$' && s[this.i + 1] === "'") {
        for (this.i += 2; this.i < s.length; this.i++) {
          if (s[this.i] === '\\') { deger += s[++this.i] ?? ''; continue; }
          if (s[this.i] === "'") { this.i++; break; }
          deger += s[this.i];
        }
        continue;
      }
      if (c === '$' && s[this.i + 1] === '(') {
        if (s[this.i + 2] !== '(') ikame = true;
        deger += this.komutIkamesi(komut);
        continue;
      }
      if (c === '$' && s[this.i + 1] === '{') {
        this.i++;
        deger += '$' + this.dengeliAtla('{', '}');
        continue;
      }
      if (c === '`') {
        const icerik = this.tersTirnak();
        komut.altlar.push(new Ayristirici(icerik).liste(null));
        ikame = true;
        deger += '`' + icerik + '`';
        continue;
      }
      deger += c;
      this.i++;
    }
    return { deger, ikame };
  }
}

function yeniKomut() {
  return { kelimeler: [], yonler: [], altlar: [] };
}

export function ayristir(komutMetni) {
  return new Ayristirici(komutMetni).liste(null);
}

// ---------------------------------------------------------------------------------------------
// Adaylar: { tur: 'yaz' | 'kopya', yol: kelime, cwd } ya da { tur: 'kod', yol: dizgi }.

const SARMALAYICILAR = new Set(['command', 'env', 'exec', 'nohup', 'sudo', 'time']);
const KOPYA_ARGLI = {
  cp: new Set(['-t', '-S']),
  mv: new Set(['-t', '-S']),
  install: new Set(['-m', '-o', '-g', '-t', '-S']),
  rsync: new Set(['-e', '-f', '-T', '-B']),
};
const RSYNC_UZUN_ARGLI = new Set([
  '--exclude', '--include', '--filter', '--rsh', '--files-from', '--exclude-from', '--include-from',
  '--temp-dir', '--backup-dir', '--suffix', '--chmod', '--chown', '--compare-dest', '--copy-dest',
  '--link-dest', '--partial-dir', '--log-file',
]);
const KOD_YAZMA = /\b(writeFileSync|appendFileSync|createWriteStream|write_text|write_bytes)\b/;
const YAZMA_KIPI = /^(?=.*[wax+])[rwxabt+]{1,3}$/;
const SATIR_ICI = '(satır içi kod)';

export function adaylariBul(komutMetni, cwd) {
  const adaylar = [];
  yuru(ayristir(komutMetni), cwd, adaylar);
  return adaylar;
}

function yuru(ogeler, cwd, adaylar) {
  let c = cwd;
  for (const o of ogeler) {
    if (o.altkabuk) { yuru(o.altkabuk, c, adaylar); continue; }
    for (const alt of o.altlar) yuru(alt, c, adaylar);
    komutuIncele(o, c, adaylar);
    const yeni = cdHedefi(o, c);
    if (yeni !== null) c = yeni;
  }
}

function argumanlar(komut) {
  const a = [...komut.kelimeler];
  const atama = (k) => /^[A-Za-z_][A-Za-z0-9_]*=/.test(k.deger);
  while (a.length && atama(a[0])) a.shift();
  while (a.length && SARMALAYICILAR.has(a[0].deger)) {
    const ad = a.shift().deger;
    if (ad === 'env') while (a.length && (atama(a[0]) || a[0].deger.startsWith('-'))) a.shift();
  }
  return a;
}

function cdHedefi(komut, cwd) {
  const a = argumanlar(komut);
  if (!a.length || a[0].deger !== 'cd') return null;
  const hedef = a.slice(1).find((k) => !/^-[LPe@]+$/.test(k.deger));
  if (!hedef) return process.env.HOME ?? null;
  if (hedef.ikame || hedef.deger === '-') return null;
  return path.resolve(cwd, genislet(hedef.deger));
}

function komutuIncele(komut, cwd, adaylar) {
  for (const { op, fd, hedef } of komut.yonler) {
    if (op === '>' || op === '>>' || op === '>|' || op === '&>' || op === '&>>') {
      adaylar.push({ tur: 'yaz', yol: hedef, cwd });
    } else if (op === '>&' && fd === '' && !/^(\d+-?|-)$/.test(hedef.deger)) {
      adaylar.push({ tur: 'yaz', yol: hedef, cwd });
    }
  }
  const a = argumanlar(komut);
  if (!a.length) return;
  const ad = path.basename(a[0].deger);
  const arg = a.slice(1);
  if (ad === 'sed' || ad === 'gsed') return sed(arg, cwd, adaylar);
  if (ad === 'perl') return perl(arg, cwd, adaylar);
  if (ad === 'tee') return tee(arg, cwd, adaylar);
  if (ad in KOPYA_ARGLI) return kopya(ad, arg, cwd, adaylar);
  if (ad === 'node' || ad === 'nodejs') return satirIci(arg, new Set(['-e', '--eval', '-p', '--print']), new Set(['-r', '--require', '--import', '--loader', '-C']), adaylar);
  if (/^python(3(\.\d+)*)?$/.test(ad)) return satirIci(arg, new Set(['-c']), new Set(['-W', '-X']), adaylar);
}

function sed(arg, cwd, adaylar) {
  let yerinde = false;
  let betikVar = false;
  const islenen = [];
  for (let k = 0; k < arg.length; k++) {
    const a = arg[k].deger;
    if (a === '--') { islenen.push(...arg.slice(k + 1)); break; }
    if (a.startsWith('--')) {
      if (a.startsWith('--in-place')) yerinde = true;
      else if (a === '--expression' || a === '--file') { betikVar = true; k++; }
      else if (a.startsWith('--expression=') || a.startsWith('--file=')) betikVar = true;
      continue;
    }
    if (a.startsWith('-') && a.length > 1) {
      for (let p = 1; p < a.length; p++) {
        const h = a[p];
        if (h === 'i') {
          yerinde = true;
          // BSD/macOS biçimi: `sed -i '' …` — boş sonek ayrı bir argümandır.
          if (a === '-i' && arg[k + 1]?.deger === '') k++;
          break;
        }
        if (h === 'e' || h === 'f') { betikVar = true; if (p === a.length - 1) k++; break; }
        if (h === 'l') { if (p === a.length - 1) k++; break; }
      }
      continue;
    }
    islenen.push(arg[k]);
  }
  if (!yerinde) return;
  for (const d of betikVar ? islenen : islenen.slice(1)) adaylar.push({ tur: 'yaz', yol: d, cwd });
}

function perl(arg, cwd, adaylar) {
  let yerinde = false;
  let kodVar = false;
  const islenen = [];
  for (let k = 0; k < arg.length; k++) {
    const a = arg[k].deger;
    if (a === '--') { islenen.push(...arg.slice(k + 1)); break; }
    if (a.startsWith('-') && a.length > 1 && !a.startsWith('--')) {
      for (let p = 1; p < a.length; p++) {
        const h = a[p];
        if (h === 'i') { yerinde = true; break; }
        if (h === 'e' || h === 'E') { kodVar = true; if (p === a.length - 1) k++; break; }
        if (h === 'I' || h === 'M' || h === 'm' || h === 'x') { if (p === a.length - 1 && h === 'I') k++; break; }
      }
      continue;
    }
    islenen.push(arg[k]);
  }
  if (!yerinde) return;
  for (const d of kodVar ? islenen : islenen.slice(1)) adaylar.push({ tur: 'yaz', yol: d, cwd });
}

function tee(arg, cwd, adaylar) {
  let secenekBitti = false;
  for (const k of arg) {
    if (!secenekBitti && k.deger === '--') { secenekBitti = true; continue; }
    if (!secenekBitti && k.deger.startsWith('-') && k.deger.length > 1) continue;
    adaylar.push({ tur: 'yaz', yol: k, cwd });
  }
}

function kopya(ad, arg, cwd, adaylar) {
  const argli = KOPYA_ARGLI[ad];
  let hedefKlasor = null;
  const islenen = [];
  for (let k = 0; k < arg.length; k++) {
    const a = arg[k].deger;
    if (a === '--') { islenen.push(...arg.slice(k + 1)); break; }
    if (a.startsWith('--target-directory=')) {
      hedefKlasor = { ...arg[k], deger: a.slice('--target-directory='.length) };
      continue;
    }
    if (a === '--target-directory') { hedefKlasor = arg[++k] ?? null; continue; }
    if (a.startsWith('--')) {
      if (ad === 'rsync' && RSYNC_UZUN_ARGLI.has(a)) k++;
      continue;
    }
    if (a.startsWith('-') && a.length > 1) {
      if (ad === 'install' && a.includes('d') && !a.startsWith('-m')) return; // `install -d`: klasör oluşturur
      if (ad !== 'rsync' && a.startsWith('-t')) {
        hedefKlasor = a.length > 2 ? { ...arg[k], deger: a.slice(2) } : arg[++k] ?? null;
        continue;
      }
      if (argli.has(a)) k++;
      continue;
    }
    islenen.push(arg[k]);
  }
  let hedef;
  let kaynaklar;
  let klasor;
  if (hedefKlasor) {
    hedef = hedefKlasor;
    kaynaklar = islenen;
    klasor = true;
  } else {
    if (islenen.length < 2) return;
    hedef = islenen.at(-1);
    kaynaklar = islenen.slice(0, -1);
    klasor =
      kaynaklar.length > 1 || hedef.deger.endsWith('/') || klasorMu(path.resolve(cwd, genislet(hedef.deger)));
  }
  if (ad === 'rsync' && /^[^/]*:/.test(hedef.deger)) return; // uzak hedef
  for (const kaynak of kaynaklar) {
    const yol = klasor ? path.join(hedef.deger, path.basename(kaynak.deger)) : hedef.deger;
    adaylar.push({ tur: 'kopya', yol: { deger: yol, ikame: hedef.ikame }, cwd });
  }
}

function satirIci(arg, kodSecenekleri, argliSecenekler, adaylar) {
  for (let k = 0; k < arg.length; k++) {
    const a = arg[k].deger;
    let kod = null;
    if (kodSecenekleri.has(a)) kod = arg[k + 1]?.deger ?? '';
    else if (a.startsWith('--eval=') && kodSecenekleri.has('--eval')) kod = a.slice('--eval='.length);
    else if (argliSecenekler.has(a)) { k++; continue; }
    else if (a.startsWith('-')) continue;
    else return; // betik dosyası: sonraki argümanlar betiğindir
    if (kod !== null) {
      const yol = kodYazmasi(kod);
      if (yol !== null) adaylar.push({ tur: 'kod', yol });
      return;
    }
  }
}

// Satır içi kodda yazma varsa hedef yolunu (bulunamazsa SATIR_ICI) döndürür; yoksa null.
export function kodYazmasi(kod) {
  const m = KOD_YAZMA.exec(kod);
  if (m) {
    if (m[1].startsWith('write_')) {
      const p = /Path\s*\(\s*(['"])([^'"]*)\1\s*\)\s*\.\s*$/.exec(kod.slice(0, m.index));
      return p ? p[2] : SATIR_ICI;
    }
    const p = /^\s*\(\s*(['"`])([^'"`]*)\1/.exec(kod.slice(m.index + m[1].length));
    return p ? p[2] : SATIR_ICI;
  }
  const acRe = /(\.?)\bopen\s*\(/g;
  let o;
  while ((o = acRe.exec(kod)) !== null) {
    const yontem = o[1] === '.' && !/\bos\.$|\bio\.$|\bcodecs\.$|\bfs\.$/.test(kod.slice(0, o.index + 1));
    const ic = parantezIci(kod, o.index + o[0].length);
    const parcalar = virgulleBol(ic);
    let yazma = false;
    parcalar.forEach((parca, sira) => {
      const anahtar = /^\s*mode\s*=\s*/.exec(parca);
      if (sira === 0 && !yontem && !anahtar) return;
      const l = /^\s*(['"])([^'"]*)\1\s*$/.exec(anahtar ? parca.slice(anahtar[0].length) : parca);
      if (l && YAZMA_KIPI.test(l[2])) yazma = true;
    });
    if (!yazma) continue;
    if (yontem) {
      const p = /Path\s*\(\s*(['"])([^'"]*)\1\s*\)\s*\.$/.exec(kod.slice(0, o.index + 1));
      return p ? p[2] : SATIR_ICI;
    }
    const l = /^\s*(['"])([^'"]*)\1\s*$/.exec(parcalar[0] ?? '');
    return l ? l[2] : SATIR_ICI;
  }
  return null;
}

function parantezIci(s, bas) {
  let derinlik = 1;
  let tirnak = null;
  for (let i = bas; i < s.length; i++) {
    const c = s[i];
    if (tirnak) { if (c === tirnak) tirnak = null; continue; }
    if (c === '"' || c === "'") tirnak = c;
    else if (c === '(') derinlik++;
    else if (c === ')' && --derinlik === 0) return s.slice(bas, i);
  }
  return s.slice(bas);
}

function virgulleBol(s) {
  const parcalar = [];
  let derinlik = 0;
  let tirnak = null;
  let bas = 0;
  for (let i = 0; i < s.length; i++) {
    const c = s[i];
    if (tirnak) { if (c === tirnak) tirnak = null; continue; }
    if (c === '"' || c === "'") tirnak = c;
    else if ('([{'.includes(c)) derinlik++;
    else if (')]}'.includes(c)) derinlik--;
    else if (c === ',' && derinlik === 0) { parcalar.push(s.slice(bas, i)); bas = i + 1; }
  }
  parcalar.push(s.slice(bas));
  return parcalar;
}

// ---------------------------------------------------------------------------------------------
// Yol denetimi.

function genislet(deger) {
  let d = deger;
  if (d === '~' || d.startsWith('~/')) d = (process.env.HOME ?? '~') + d.slice(1);
  return d.replace(/\$\{(\w+)\}|\$(\w+)/g, (_, a, b) => process.env[a ?? b] ?? '');
}

function klasorMu(p) {
  try {
    return fs.statSync(p).isDirectory();
  } catch {
    return false;
  }
}

// Var olan en yakın üst klasörün gerçek yolu (macOS'ta harf büyüklüğü ve /tmp → /private/tmp
// düzeltilir) ve kalan kısım.
function gercekYol(p) {
  let ust = p;
  const kalan = [];
  for (;;) {
    try {
      return path.join(fs.realpathSync.native(ust), ...kalan);
    } catch {
      const yukari = path.dirname(ust);
      if (yukari === ust) return p;
      kalan.unshift(path.basename(ust));
      ust = yukari;
    }
  }
}

function git(cwd, ...arg) {
  return spawnSync('git', ['-C', cwd, ...arg], { encoding: 'utf8', timeout: 5000 });
}

function depoKoku(cwd) {
  const r = git(cwd, 'rev-parse', '--show-toplevel');
  if (r.status !== 0 || !r.stdout.trim()) return null;
  return gercekYol(r.stdout.trim());
}

// Reddedilecek ilk yolu (depo köküne göre) döndürür; yoksa null.
export function denetle(girdi) {
  const komut = girdi?.tool_input?.command;
  if (girdi?.tool_name !== 'Bash' || typeof komut !== 'string') return null;
  const cwd = girdi.tool_input.cwd ?? girdi.cwd ?? process.cwd();
  const adaylar = adaylariBul(komut, cwd);
  if (!adaylar.length) return null;
  const kok = depoKoku(cwd);
  if (kok === null) return null;
  const yoksayilan = new Map();
  for (const a of adaylar) {
    if (a.tur === 'kod') return a.yol;
    if (a.yol.ikame) continue;
    const ham = genislet(a.yol.deger);
    if (ham === '' || ham === '/dev/null') continue;
    if (a.tur === 'kopya' && !METIN_UZANTILARI.has(path.extname(ham))) continue;
    const mutlak = gercekYol(path.resolve(a.cwd, ham));
    const goreli = path.relative(kok, mutlak);
    if (goreli === '' || goreli.startsWith('..') || path.isAbsolute(goreli)) continue;
    if (!yoksayilan.has(mutlak)) yoksayilan.set(mutlak, git(kok, 'check-ignore', '-q', '--', mutlak).status === 0);
    if (yoksayilan.get(mutlak)) continue;
    return goreli;
  }
  return null;
}

function ana() {
  try {
    const girdi = JSON.parse(fs.readFileSync(0, 'utf8'));
    const yol = denetle(girdi);
    if (yol !== null) {
      process.stderr.write(ileti(yol) + '\n');
      process.exitCode = 2;
    }
  } catch (hata) {
    process.stderr.write(`Uyarı: kabuk-yazma kancası çöktü; komut engellenmedi. (${hata?.message ?? hata})\n`);
    process.exitCode = 1;
  }
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) ana();
