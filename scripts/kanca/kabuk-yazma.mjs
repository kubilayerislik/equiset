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

// Karşılaştırma büyük/küçük harfe duyarsızdır (düzeltme turu 1): küme küçük harfle tutulur.
export const METIN_UZANTILARI = new Set([
  '.rs', '.ts', '.tsx', '.js', '.mjs', '.md', '.json', '.typ', '.r',
  '.yml', '.yaml', '.toml', '.css', '.html', '.txt', '.csv',
]);

const KURAL =
  '(proje kuralı: dosyalar yalnızca düzenleme aracıyla değiştirilir). Edit ya da Write aracını kullanın. ' +
  "Geçici dosyalar için scratchpad klasörünü ya da /tmp'yi kullanabilirsiniz.";

export function ileti(yol) {
  return `Depo içindeki \`${yol}\` dosyasına kabukla yazılamaz ${KURAL}`;
}

// Satır içi kod (node -e / python -c) iletileri. Düzeltme turu 1; metinler yer tutucu.
export function iletiKod(yol) {
  return `Satır içi kodla (node -e / python -c) depo içindeki \`${yol}\` dosyasına yazılamaz ${KURAL}`;
}

export function iletiHesaplanmis(cagri) {
  return (
    `Satır içi kodun \`${cagri}\` ile yazdığı hedef doğrudan yazılmış bir yol değil; kanca hedefin depo dışında ` +
    'olduğunu doğrulayamaz. Yolu doğrudan yazın (örneğin /tmp ya da scratchpad altında) ya da Edit veya Write ' +
    'aracını kullanın.'
  );
}

// Görev 30: kabukla yazılan hedef çözülemiyor (değişken, komut ikamesi, bilinmeyen klasör). Metin yer tutucu.
export function iletiDegisken(hedef) {
  return (
    `Kabukla yazılan \`${hedef}\` hedefi doğrudan yazılmış bir yol değil (değişken, komut ikamesi ya da bilinmeyen ` +
    'klasör); kanca hedefin depo dışında olduğunu doğrulayamaz. Yolu doğrudan yazın (örneğin ' +
    '/tmp/equiset-log.txt) ya da Edit veya Write aracını kullanın.'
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
// zsh: >! / >>! / >>| / &>| / &>! / >&| / >>& … (düzeltme turu 2).
const YONLENDIRME_ZSH = /^(\d*)(&>>[|!]?|&>[|!]?|>>&[|!]?|>&[|!]?|>>[|!]?|>[|!]?|<<<|<<-|<<|<&|<>|<)/;

// kip: 'bash' ya da 'zsh' (düzeltme turu 2). Farklar: zsh yönlendirme biçimleri, `&!` arka plan ayırıcısı, çift
// tırnaklı `${…}` içinde `'` düz karakterdir.
class Ayristirici {
  constructor(s, kip = 'bash') {
    this.s = s;
    this.i = 0;
    this.heredoclar = [];
    this.kip = kip;
    // Düzeltme turu 4: heredoc gövdelerinin [baş, son) aralıkları (ham anahtar sözcük taramasından çıkarılır).
    this.heredocAraliklari = [];
  }

  // Öğelere ayırıcıları da yazar (düzeltme turu): onceki = öğeden önceki işleç, sonraki = sonraki öğeye kadarki işleç
  // (';', '&&', '||', '|', '|&', '&'; satır sonu ve ';;' → ';').
  liste(kapanis) {
    const s = this.s;
    const ogeler = [];
    let komut = yeniKomut();
    let bekleyenOp = null;
    const ekle = (oge) => {
      oge.onceki = bekleyenOp ?? ';';
      if (ogeler.length) ogeler.at(-1).sonraki = oge.onceki;
      bekleyenOp = null;
      ogeler.push(oge);
    };
    const bitir = () => {
      if (komut.kelimeler.length || komut.yonler.length || komut.altlar.length) ekle(komut);
      komut = yeniKomut();
    };
    const islec = (op) => {
      bitir();
      if (op === ';' && bekleyenOp) return; // `a &&⏎ b`: satır sonu işleci değiştirmez
      bekleyenOp = op;
    };
    while (this.i < s.length) {
      const c = s[this.i];
      if (c === ' ' || c === '\t') { this.i++; continue; }
      if (c === '\\' && s[this.i + 1] === '\n') { this.i += 2; continue; }
      if (c === '\n') { this.i++; this.heredocGovdeleri(); islec(';'); continue; }
      if (c === '#') {
        while (this.i < s.length && s[this.i] !== '\n') this.i++;
        continue;
      }
      if (c === ')') {
        this.i++;
        if (kapanis === ')') { bitir(); return ogeler; }
        // Düzeltme turu: eşi olmayan `)` bir case kalıbını bitirir; ardından gelen komut ayrı bir komuttur.
        islec(';');
        continue;
      }
      if (c === ';' || c === '|' || (c === '&' && s[this.i + 1] !== '>')) {
        const bas = this.i;
        this.i++;
        if (';|&'.includes(s[this.i]) && !(s[this.i] === '&' && s[this.i + 1] === '>')) this.i++;
        else if (this.kip === 'zsh' && c === '&' && s[this.i] === '!') this.i++;
        const op = s.slice(bas, this.i);
        // `;;`/`;&` case dalı sonu; zsh `&|` ve `&!` arka plan.
        islec(op === ';;' || op === ';&' ? ';' : op === '&|' || op === '&!' ? '&' : op);
        continue;
      }
      if (c === '(') {
        this.i++;
        bitir();
        ekle({ altkabuk: this.liste(')') });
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

  // Süreç ikamesi bir dosya değildir (Görev 30): yazma yerinde olsa da hedef sayılmaz; içi ayrıca taranır.
  surecIkamesi(komut) {
    this.i += 2;
    komut.altlar.push(this.liste(')'));
    return { deger: '', ikame: true, surec: true };
  }

  yonlendirme(komut) {
    const m = (this.kip === 'zsh' ? YONLENDIRME_ZSH : YONLENDIRME).exec(this.s.slice(this.i, this.i + 16));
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
      const bas = this.i;
      while (this.i < s.length) {
        let j = s.indexOf('\n', this.i);
        if (j < 0) j = s.length;
        let satir = s.slice(this.i, j);
        this.i = Math.min(j + 1, s.length);
        if (sekme) satir = satir.replace(/^\t+/, '');
        if (satir === sinir) break;
      }
      this.heredocAraliklari.push([bas, this.i]);
    }
  }

  // `$((…))` ya da `${…}`: eşleşen kapanışa kadar atlanır; ham metin döner. this.i açılıştadır.
  // Görev 30: açılış sayılır (derinlik 1'den başlar). Önceden sayılmıyordu: `${X}` dizgi sonuna kadar yutuluyor,
  // ardındaki yönlendirme görünmüyordu (`echo "${HOME}" > docs/a.md` izinli geçiyordu); `$((1+1))` de ilk `)`'de
  // bitiyordu.
  // Düzeltme turu: ters eğik çizgi, tek ve çift tırnak ile ters tırnak atlanır (içlerindeki ayraç sayılmaz). `${…}`
  // içinde bash gibi yalnızca `${` derinliği artırır (`${x:-{}` tek `}` ile kapanır); `$(` dengeli atlanır.
  // Kapanmayan tırnak düz karakter sayılır: dizginin geri kalanı yutulmaz.
  // Düzeltme turu 2: zsh'de çift tırnaklı `${…}` içindeki `'` düz karakterdir (tirnakIci); bash'te tırnaktır.
  dengeliAtla(ac, kapa, tirnakIci = false) {
    const s = this.s;
    const bas = this.i;
    let derinlik = 1;
    for (this.i++; this.i < s.length; this.i++) {
      const c = s[this.i];
      if (c === '\\') { this.i++; continue; }
      if (c === "'" && tirnakIci && this.kip === 'zsh') continue;
      if (c === "'" || c === '"' || c === '`') {
        const j = tirnakSonu(s, this.i);
        if (j >= 0) this.i = j;
        continue;
      }
      if (ac === '{') {
        if (c === '$' && s[this.i + 1] === '{') { this.i++; derinlik++; continue; }
        if (c === '$' && s[this.i + 1] === '(') { this.i++; this.dengeliAtla('(', ')'); this.i--; continue; }
        if (c === '}' && --derinlik === 0) { this.i++; break; }
      } else if (c === ac) {
        derinlik++;
      } else if (c === kapa && --derinlik === 0) {
        this.i++;
        break;
      }
    }
    return s.slice(bas, this.i);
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

  // Düzeltme turu 4: içindeki `$(…)` de taranır (komut verilirse alt liste komuta eklenir).
  ciftTirnak(komut = null) {
    const s = this.s;
    let deger = '';
    let ikame = false;
    const sabitDolar = [];
    this.i++;
    while (this.i < s.length) {
      const c = s[this.i];
      if (c === '"') { this.i++; break; }
      if (c === '\\') {
        const d = s[this.i + 1];
        if (d !== undefined && '$`"\\\n'.includes(d)) {
          if (d === '$') sabitDolar.push(deger.length);
          if (d !== '\n') deger += d;
          this.i += 2;
        } else {
          deger += c;
          this.i++;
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
        deger += '$' + this.dengeliAtla('{', '}', true);
        continue;
      }
      if (c === '`') {
        // Düzeltme turu 4: ters tırnak `$(…)`'ün eski biçimidir; içi de taranır.
        ikame = true;
        const icerik = this.tersTirnak();
        if (komut) komut.altlar.push(new Ayristirici(icerik, this.kip).liste(null));
        deger += '`' + icerik + '`';
        continue;
      }
      deger += c;
      this.i++;
    }
    return { deger, ikame, sabitDolar };
  }

  // Kelime: { deger, ikame, sabitDolar, duz }. sabitDolar (düzeltme turu): degerdeki tırnaklı ya da kaçışlı `$`
  // karakterlerinin konumları; bunlar değişken başlatmaz (`'$TMPDIR'` düz bir addır). duz (düzeltme turu 2): kelimede
  // hiç tırnak ya da kaçış yok; anahtar sözcükler yalnızca böyleyse sayılır.
  kelime(komut) {
    const s = this.s;
    let deger = '';
    let ikame = false;
    let duz = true;
    const sabitDolar = [];
    // Düzeltme turu 4: degerdeki tırnaksız `~` konumları (yalnızca bunlar genişletilir).
    const tirnaksizTilde = [];
    const sabitEkle = (metin) => {
      for (let k = 0; k < metin.length; k++) if (metin[k] === '$') sabitDolar.push(deger.length + k);
      deger += metin;
    };
    const bas = this.i;
    while (this.i < s.length) {
      const c = s[this.i];
      // Dizi ataması `ad=(…)` tek kelimedir (Görev 30); değeri çözülemez. Düzeltme turu: içerik tam ayrıştırıcıyla
      // okunur (tırnaklı `)` diziyi kapatmaz); içindeki komut ikameleri taranmak üzere komuta eklenir.
      if (c === '(' && /^[A-Za-z_][A-Za-z0-9_]*\+?=$/.test(s.slice(bas, this.i))) {
        const ac = this.i;
        this.i++;
        const ic = this.liste(')');
        if (komut) for (const o of ic) {
          if (o.altkabuk) komut.altlar.push(o.altkabuk);
          else komut.altlar.push(...o.altlar);
        }
        deger += s.slice(ac, this.i);
        ikame = true;
        continue;
      }
      if (AYIRICI.includes(c)) break;
      if (c === '\\' || c === "'" || c === '"') duz = false;
      if (c === '\\') {
        if (s[this.i + 1] !== '\n') sabitEkle(s[this.i + 1] ?? '');
        this.i += 2;
        continue;
      }
      if (c === "'") {
        let j = s.indexOf("'", this.i + 1);
        if (j < 0) j = s.length;
        sabitEkle(s.slice(this.i + 1, j));
        this.i = j + 1;
        continue;
      }
      if (c === '"') {
        const t = this.ciftTirnak(komut);
        for (const k of t.sabitDolar) sabitDolar.push(deger.length + k);
        deger += t.deger;
        ikame ||= t.ikame;
        continue;
      }
      if (c === '$' && s[this.i + 1] === "'") {
        duz = false;
        for (this.i += 2; this.i < s.length; this.i++) {
          if (s[this.i] === '\\') { sabitEkle(s[++this.i] ?? ''); continue; }
          if (s[this.i] === "'") { this.i++; break; }
          sabitEkle(s[this.i]);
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
        komut.altlar.push(new Ayristirici(icerik, this.kip).liste(null));
        ikame = true;
        deger += '`' + icerik + '`';
        continue;
      }
      if (c === '~') tirnaksizTilde.push(deger.length);
      deger += c;
      this.i++;
    }
    return { deger, ikame, sabitDolar, duz, tirnaksizTilde };
  }
}

// s[i]'deki tırnağın kapanış konumu; kapanmıyorsa -1. Tek tırnakta kaçış yoktur.
function tirnakSonu(s, i) {
  const q = s[i];
  for (let j = i + 1; j < s.length; j++) {
    if (s[j] === '\\' && q !== "'") { j++; continue; }
    if (s[j] === q) return j;
  }
  return -1;
}

function yeniKomut() {
  return { kelimeler: [], yonler: [], altlar: [] };
}

export function ayristir(komutMetni) {
  return new Ayristirici(komutMetni).liste(null);
}

// ---------------------------------------------------------------------------------------------
// Adaylar: { tur: 'yaz' | 'kopya', ham, gosterim, cwd, adBilinmez? } ya da { tur: 'kod', cagri, yol, cwd }.
//   ham: hedefin çözülmüş değeri; çözülemezse (değişken, ikame) null. gosterim: kelimenin yazıldığı biçim.
//   cwd: çalışma klasörü; `cd` hedefi çözülemezse null (göreli hedef doğrulanamaz).
//   adBilinmez: kopyada hedef klasördür ama kaynağın adı çözülemedi; ham klasördeki bir yer tutucu addır.

// Görev 30, düzeltme turu 2 (proje sahibi kararı: yaklaşım tersine çevrilir). Kanca yalnızca açıkça tanıdığı
// biçimlerde durum izler; geri kalan her şey bilinmez sayılır.
// - cd izlenmez. Komutun herhangi bir yerinde cd, pushd, popd, chdir, builtin, eval, source ya da `.` varsa (`cdVar`)
//   göreli ve değişkenli bütün yazma hedefleri reddedilir. Öteki komutlarda göreli hedef oturumun cwd'sine göre
//   çözülür.
// - Değişkenler yalnızca şu üç kaynaktan çözülür: en üst düzeyde koşulsuz düz atama, kancanın kendi ortamı ve
//   `$(mktemp)` istisnası.
//   - En üst düzeyde koşulsuz düz atama: en dış listede, öncesinde `;`/satır başı, ardında boru ya da `&` yok, `!`
//     yok ve listede daha önce hiçbir blok (if, while, until, for, select, `{`) açılmamış.
//   - Bir ad komutun herhangi bir yerinde başka bir biçimde atanıyorsa her yerde bilinmezdir (`kirli`). Bu biçimler:
//     koşullu, blok içinde, alt kabukta, export/read/for/printf -v …
//   - case, function / `ad()`, coproc, select, foreach, repeat, alias, eval, source, `.` ya da nameref varsa bütün
//     değişkenler bilinmez olur (`hepsiBilinmez`).
// - Komut hem bash hem zsh tırnak kurallarıyla ayrıştırılır. İkisinden birinin bulduğu her hedef denetlenir.
const AD = /^[A-Za-z_][A-Za-z0-9_]*$/;
const ATAMA = /^([A-Za-z_][A-Za-z0-9_]*)(\+?)=/;
const ANAHTAR_SOZCUKLER = new Set(['!', '{', '}', 'do', 'done', 'then', 'else', 'elif', 'fi', 'if', 'while', 'until']);
const BLOK_ACAN = new Set(['!', '{', 'if', 'while', 'until', 'for', 'select', 'case', 'function', 'coproc', 'foreach', 'repeat']);
const ADLARI_BILINMEZ_YAPAN = new Set([
  'export', 'declare', 'typeset', 'local', 'readonly', 'read', 'mapfile', 'readarray', 'getopts', 'unset', 'integer',
  'float', 'vared',
]);
const CD_BENZERI = new Set(['cd', 'pushd', 'popd', 'chdir', 'builtin', 'eval', 'source', '.']);
// Ham metinde de aranır (ayrıştırıcının yanılabileceği biçimlere karşı). `.` yalnızca komut konumunda aranır.
const CD_HAM = /(?<![A-Za-z0-9_-])(?:cd|pushd|popd|chdir|builtin|eval|source)(?![A-Za-z0-9_-])/;
const HEPSI_BILINMEZ_HAM =
  /(?<![A-Za-z0-9_-])(?:case|esac|function|coproc|select|foreach|repeat|alias|eval|source)(?![A-Za-z0-9_-])/;
// Kabuğun o anki durumu ya da atamayı tutmayan özel değişkenler: hiçbir zaman çözülmez.
const HEP_BILINMEZ = new Set([
  '_', 'OLDPWD', 'RANDOM', 'SRANDOM', 'SECONDS', 'LINENO', 'BASHPID', 'EPOCHSECONDS', 'EPOCHREALTIME', 'HISTCMD',
  'BASH_COMMAND', 'BASH_SUBSHELL', 'REPLY', 'OPTARG', 'OPTIND',
]);
const BILINMEYEN_AD = '.kanca-bilinmeyen-ad';
// Seçeneksiz ya da yalnızca -d ile çağrılan mktemp geçici klasörde yeni bir yol verir. Yalnızca boşluk ve sekme.
const MKTEMP = /^\$\([ \t]*mktemp(?:[ \t]+-d)?[ \t]*\)$/;
const MKTEMP_AD = 'tmp.kanca-mktemp';
const BORU = new Set(['|', '|&']);
// Düz sözcük döngü değeri (düzeltme turu 4): eğik çizgi, glob, $, tırnak ve ayraç içermez.
const DONGU_DEGERI = /^[A-Za-z0-9_.,:@%+=-]+$/;
const KOMBINASYON_SINIRI = 256;

// Ortam: { degiskenler: Map<ad, değer | null>, kirli: Set<ad>, mutlakAdlari: Set<ad>, atamaSayisi: Map<ad, n>,
// donguDegerleri: Map<ad, değer[]>, secili: Map<ad, değer> | null, hepsiBilinmez, cdVar }.
// Düzeltme turu 3 ve 4: cd'li komutta yalnızca şu değerler çözülür: kancanın ortamı, çıplak `$(mktemp)` ataması ve
// değeri düz yazılmış mutlak bir yol olan atama (`mutlakAdlari`). Aynı komutta birden çok kez atanan ad, göreli
// değerli atama ve PWD bilinmezdir.
// Düzeltme turu 4: düz sözcük listeli döngünün değişkeni, adaylar her değer için ayrı toplanırken o anki değerle
// (`secili`) çözülür; döngü dışında bilinmezdir.
function degiskenDegeri(ad, ortam) {
  if (HEP_BILINMEZ.has(ad) || ortam.hepsiBilinmez || ortam.kirli.has(ad)) return null;
  if (ortam.donguDegerleri.has(ad)) {
    if (ortam.atamaSayisi.get(ad)) return null;
    return ortam.secili?.get(ad) ?? null;
  }
  if (ortam.cdVar && (ortam.atamaSayisi.get(ad) ?? 0) > 1) return null;
  if (ortam.degiskenler.has(ad)) {
    if (ortam.cdVar && !ortam.mutlakAdlari.has(ad)) return null;
    return ortam.degiskenler.get(ad);
  }
  if (process.env[ad] !== undefined) return process.env[ad];
  return null;
}

// Düzeltme turu 3: ham metin taramasından önce düz metin olduğu kesin tırnaklı bölgeler ayıklanır. Ayıklananlar:
// tek tırnak, `$'…'` ve içinde `$` ya da ters tırnak geçmeyen çift tırnak. Tırnak kapanmıyorsa geri kalan olduğu
// gibi bırakılır. Komut konumundaki tırnaklı sözcükler (`"cd" x`) ayrıştırılmış kelimelerden ayrıca yakalanır.
// Düzeltme turu 4: heredoc gövdeleri bu işlevden önce çıkarılır (heredocsuzMetin); gövdedeki kesme işareti artık
// tırnak eşleşmesini bozamaz.
export function tirnaklariAyikla(s) {
  let sonuc = '';
  let i = 0;
  while (i < s.length) {
    const c = s[i];
    if (c === '\\') { sonuc += s.slice(i, i + 2); i += 2; continue; }
    if (c === "'" || c === '"' || (c === '$' && s[i + 1] === "'")) {
      const bas = c === '$' ? i + 1 : i;
      let j;
      if (c === '$') {
        j = -1;
        for (let k = bas + 1; k < s.length; k++) {
          if (s[k] === '\\') { k++; continue; }
          if (s[k] === "'") { j = k; break; }
        }
      } else {
        j = tirnakSonu(s, bas);
      }
      if (j < 0) return sonuc + s.slice(i);
      const ic = s.slice(bas + 1, j);
      sonuc += c === '"' && /[$`]/.test(ic) ? s.slice(i, j + 1) : ' ';
      i = j + 1;
      continue;
    }
    sonuc += c;
    i++;
  }
  return sonuc;
}

// `$(mktemp)` / `$(mktemp -d)`: kancanın ortamındaki TMPDIR (yoksa /tmp) altında bir yer tutucu yol. Şablon, -p,
// --tmpdir ya da başka bir seçenek varsa, TMPDIR aynı komutta atanmışsa ya da bütün değişkenler bilinmezse null.
function mktempYolu(deger, ortam) {
  if (!MKTEMP.test(deger) || ortam.hepsiBilinmez || ortam.kirli.has('TMPDIR') || ortam.degiskenler.has('TMPDIR')) {
    return null;
  }
  return path.join(process.env.TMPDIR || '/tmp', MKTEMP_AD);
}

// Değeri genişletir: baştaki ~, $AD ve ${AD}. Başka her genişletme (${AD:-…}, $1, $@, $$, $(…), `…`, $((…)),
// zsh'nin $=AD, $^AD, $~AD, $+AD, $AD:değiştirici, $AD[…]; ~-, ~+, ~kullanıcı) ya da bilinmeyen değişken null
// döndürür. sabit: tırnaklı ya da kaçışlı `$` konumları (düz karakter).
// Düzeltme turu 4: `~` yalnızca tırnaksızsa (tilde: tırnaksız `~` konumları) genişletilir; `$$` bir sayıdır.
function genisletDeger(deger, ortam, sabit = [], tilde = []) {
  const sabitler = new Set(sabit);
  const d = deger;
  let sonuc = '';
  let bas = 0;
  if (d.startsWith('~') && tilde.includes(0)) {
    if (d !== '~' && !d.startsWith('~/')) return null;
    const ev = degiskenDegeri('HOME', ortam);
    if (ev === null) return null;
    sonuc = ev;
    bas = 1;
  }
  for (let i = bas; i < d.length; i++) {
    const c = d[i];
    if (c === '`') return null;
    if (c !== '$' || sabitler.has(i)) { sonuc += c; continue; }
    const s = d[i + 1] ?? '';
    let ad;
    if (s === '{') {
      const j = d.indexOf('}', i + 2);
      if (j < 0) return null;
      ad = d.slice(i + 2, j);
      if (!AD.test(ad)) return null;
      i = j;
    } else if (/[A-Za-z_]/.test(s)) {
      ad = /^[A-Za-z_][A-Za-z0-9_]*/.exec(d.slice(i + 1))[0];
      i += ad.length;
      if (d[i + 1] === ':' || d[i + 1] === '[') return null; // zsh: $ad:değiştirici, $ad[alt simge]
    } else if (s === '$') {
      sonuc += '1'; // `$$`: süreç numarası, her zaman bir sayı
      i++;
      continue;
    } else if (/[0-9@*#?!\-([=^~+]/.test(s)) {
      return null;
    } else {
      sonuc += c;
      continue;
    }
    const v = degiskenDegeri(ad, ortam);
    if (v === null) return null;
    sonuc += v;
  }
  return sonuc;
}

function degiskenliMi(kelime) {
  if (kelime.ikame) return true;
  const sabit = new Set(kelime.sabitDolar ?? []);
  for (let i = 0; i < kelime.deger.length; i++) if (kelime.deger[i] === '$' && !sabit.has(i)) return true;
  return false;
}

// cd'li komutta değişkenli (ya da ikameli) hedef yalnızca mutlak bir yola çözülürse geçerlidir (düzeltme turu 3).
function coz(kelime, ortam) {
  const sonuc = kelime.ikame
    ? mktempYolu(kelime.deger, ortam)
    : genisletDeger(kelime.deger, ortam, kelime.sabitDolar, kelime.tirnaksizTilde);
  if (ortam.cdVar && sonuc !== null && degiskenliMi(kelime) && !path.isAbsolute(sonuc)) return null;
  return sonuc;
}

// Kelimenin başından n karakter atılmış kopyası (sabit `$` konumları kaydırılır).
function kirp(kelime, n) {
  const kaydir = (dizi) => (dizi ?? []).map((k) => k - n).filter((k) => k >= 0);
  return {
    ...kelime,
    deger: kelime.deger.slice(n),
    sabitDolar: kaydir(kelime.sabitDolar),
    tirnaksizTilde: kaydir(kelime.tirnaksizTilde),
  };
}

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
// Satır içi yazma çağrıları. Ek kararlar: node fs.writeFile (fs.promises / fsp / promises biçimleri dahil),
// copyFileSync, renameSync, cpSync; python shutil.copy/copy2/copyfile/copytree/move, os.rename/replace.
const KOD_YAZMA =
  /\b(writeFileSync|appendFileSync|createWriteStream|writeFile|copyFileSync|renameSync|cpSync|shutil\.(?:copy2|copyfile|copytree|copy|move)|os\.(?:rename|replace)|write_text|write_bytes)\b/;
const HEDEF_IKINCI = /^(copyFileSync|renameSync|cpSync|shutil\.|os\.)/;
const YAZMA_KIPI = /^(?=.*[wax+])[rwxabt+]{1,3}$/;

// Komut hem bash hem zsh kurallarıyla ayrıştırılır; iki ayrıştırmanın adayları birleştirilir.
// Heredoc gövdeleri satır sonu olarak bırakılır, geri kalanı aynen kalır.
function heredocsuzMetin(s, araliklar) {
  let sonuc = '';
  let i = 0;
  for (const [bas, son] of [...araliklar].sort((a, b) => a[0] - b[0])) {
    if (bas < i) continue;
    sonuc += s.slice(i, bas) + '\n';
    i = son;
  }
  return sonuc + s.slice(i);
}

export function adaylariBul(komutMetni, cwd) {
  const adaylar = [];
  for (const kip of ['bash', 'zsh']) {
    const ayristirici = new Ayristirici(komutMetni, kip);
    const agac = ayristirici.liste(null);
    const ayiklanmis = tirnaklariAyikla(heredocsuzMetin(komutMetni, ayristirici.heredocAraliklari));
    const ortam = {
      degiskenler: new Map([['PWD', cwd]]),
      kirli: new Set(),
      mutlakAdlari: new Set(),
      atamaSayisi: new Map(),
      donguDegerleri: new Map(),
      secili: null,
      hepsiBilinmez: HEPSI_BILINMEZ_HAM.test(ayiklanmis),
      cdVar: CD_HAM.test(ayiklanmis),
    };
    siniflandir(agac, true, ortam);
    yuru(agac, ortam.cdVar ? null : cwd, adaylar, ortam, true);
  }
  return adaylar;
}

// Birinci geçiş: cd benzeri komutlar, kirli adlar, bütün değişkenleri bilinmez yapan yapılar. En üst düzeyde
// koşulsuz düz atamalar `ustDuzAtama` ile işaretlenir.
function siniflandir(ogeler, ustDuzey, ortam) {
  let blokGoruldu = false;
  for (let i = 0; i < ogeler.length; i++) {
    const o = ogeler[i];
    if (o.altkabuk) {
      // `ad() …`: tek kelimelik komut + boş ayraç = fonksiyon tanımı.
      if (o.altkabuk.length === 0) ortam.hepsiBilinmez = true;
      else siniflandir(o.altkabuk, false, ortam);
      continue;
    }
    for (const alt of o.altlar) siniflandir(alt, false, ortam);
    // Tırnaksız her kelime ve (aşağıda) komut konumundaki her kelime aranır.
    for (const w of o.kelimeler) if (w.duz && CD_BENZERI.has(w.deger) && w.deger !== '.') ortam.cdVar = true;
    let unlem = false;
    let j = 0;
    for (; j < o.kelimeler.length; j++) {
      const w = o.kelimeler[j];
      if (!w.duz || !(ANAHTAR_SOZCUKLER.has(w.deger) || BLOK_ACAN.has(w.deger))) break;
      if (BLOK_ACAN.has(w.deger)) blokGoruldu = true;
      if (w.deger === '!') unlem = true;
      if (['for', 'select', 'case', 'function', 'coproc', 'foreach', 'repeat'].includes(w.deger)) break;
    }
    const k = o.kelimeler.slice(j);
    const ilk = k[0];
    if (ilk && ilk.duz && (ilk.deger === 'for' || ilk.deger === 'select' || ilk.deger === 'foreach')) {
      // Düzeltme turu 4: `for ad in d1 d2 …` listesi yalnızca düz sözcüklerden oluşuyorsa (eğik çizgi, glob, $, tırnak,
      // ikame yok) değişken her değerle ayrı denetlenir. Öteki her biçimde (select, foreach, çok değişkenli for,
      // listesiz for, ikinci bir aynı adlı döngü) adlar bilinmezdir.
      const inYeri = k.findIndex((w, n) => n > 0 && w.duz && w.deger === 'in');
      const adlar = (inYeri > 0 ? k.slice(1, inYeri) : k.slice(1, 2)).map((w) => w.deger);
      const degerler = inYeri > 0 ? k.slice(inYeri + 1) : [];
      const duzListe =
        ilk.deger === 'for' &&
        adlar.length === 1 &&
        AD.test(adlar[0]) &&
        degerler.length > 0 &&
        degerler.every((w) => w.duz && DONGU_DEGERI.test(w.deger) && w.deger !== '.' && w.deger !== '..');
      if (duzListe && !ortam.donguDegerleri.has(adlar[0])) {
        ortam.donguDegerleri.set(adlar[0], degerler.map((w) => w.deger));
      } else {
        for (const ad of adlar) ortam.kirli.add(ad);
      }
      continue;
    }
    if (ilk && ilk.duz && ['case', 'function', 'coproc', 'repeat'].includes(ilk.deger)) {
      ortam.hepsiBilinmez = true;
      continue;
    }
    if (k.length && k.every((w) => ATAMA.test(w.deger))) {
      const ustte =
        ustDuzey && !blokGoruldu && !unlem && o.onceki === ';' && !BORU.has(o.sonraki) && o.sonraki !== '&';
      for (const w of k) {
        const [, ad, ekle] = ATAMA.exec(w.deger);
        if (!ustte || ekle) ortam.kirli.add(ad);
        ortam.atamaSayisi.set(ad, (ortam.atamaSayisi.get(ad) ?? 0) + 1);
      }
      o.ustDuzAtama = ustte;
      continue;
    }
    const a = argumanlar(o);
    if (!a.length) continue;
    const ad = a[0].deger;
    if (CD_BENZERI.has(ad)) ortam.cdVar = true;
    if (ad === 'eval' || ad === 'source' || ad === '.' || ad === 'alias') ortam.hepsiBilinmez = true;
    if (ADLARI_BILINMEZ_YAPAN.has(ad)) {
      for (const w of a.slice(1)) {
        if (/^[-+]\w*n/.test(w.deger) && ad !== 'read') ortam.hepsiBilinmez = true; // nameref (declare -n …)
        const m = /^([A-Za-z_][A-Za-z0-9_]*)(\+?=.*)?$/s.exec(w.deger);
        if (m) ortam.kirli.add(m[1]);
      }
    }
    if (ad === 'printf') {
      for (let n = 1; n < a.length; n++) {
        const w = a[n].deger;
        if (w === '-v' && a[n + 1]) ortam.kirli.add(a[n + 1].deger);
        else if (w.startsWith('-v')) ortam.kirli.add(w.slice(2));
      }
    }
  }
}

// İkinci geçiş: adaylar. cwd, cd'li komutta null (göreli hedef doğrulanamaz). Yalnızca en dış listedeki
// `ustDuzAtama` komutları değişken kurar; alt listeler aynı ortamla yürür ama değişken kurmaz.
function yuru(ogeler, cwd, adaylar, ortam, ustDuzey) {
  for (const o of ogeler) {
    if (o.altkabuk) { yuru(o.altkabuk, cwd, adaylar, ortam, false); continue; }
    for (const alt of o.altlar) yuru(alt, cwd, adaylar, ortam, false);
    // Düzeltme turu 4: komutun andığı her düz listeli döngü değişkeni için her değer birleşimiyle ayrı denetlenir.
    for (const secili of donguBirlesimleri(o, ortam)) {
      ortam.secili = secili;
      komutuIncele(o, cwd, adaylar, ortam);
    }
    ortam.secili = null;
    if (!ustDuzey || !o.ustDuzAtama) continue;
    for (const w of anahtarSozcukleriAt(o.kelimeler)) {
      const [tum, ad] = ATAMA.exec(w.deger);
      const deger = kirp(w, tum.length);
      const sonuc = ortam.kirli.has(ad) ? null : coz(deger, ortam);
      ortam.degiskenler.set(ad, sonuc);
      // cd'li komutta da çözülenler: çıplak `$(mktemp)` (düzeltme turu 3) ve değeri düz yazılmış mutlak yol
      // (düzeltme turu 4; değişken, ikame ya da glob karakteri yok, `~` yalnızca tırnaksızsa genişlemiş).
      const mktemp = deger.ikame && MKTEMP.test(deger.deger);
      const duzMutlak =
        !deger.ikame && !degiskenliMi(deger) && !/[*?[]/.test(deger.deger) && sonuc !== null && path.isAbsolute(sonuc);
      if (mktemp || duzMutlak) ortam.mutlakAdlari.add(ad);
      else ortam.mutlakAdlari.delete(ad);
    }
  }
}

// Komutun kelimelerinde ve yönlendirme hedeflerinde anılan döngü değişkenlerinin değer birleşimleri. Döngü değişkeni
// anılmıyorsa tek bir boş seçim; birleşim sayısı sınırı aşarsa seçimsiz (değişkenler bilinmez).
function donguBirlesimleri(o, ortam) {
  if (!ortam.donguDegerleri.size) return [null];
  const metin = [...o.kelimeler, ...o.yonler.map((y) => y.hedef)].map((w) => w.deger).join(' ');
  const adlar = new Set();
  for (const m of metin.matchAll(/\$\{?([A-Za-z_][A-Za-z0-9_]*)/g)) if (ortam.donguDegerleri.has(m[1])) adlar.add(m[1]);
  if (!adlar.size) return [null];
  let birlesimler = [new Map()];
  for (const ad of adlar) {
    const yeni = [];
    for (const b of birlesimler) for (const d of ortam.donguDegerleri.get(ad)) yeni.push(new Map([...b, [ad, d]]));
    birlesimler = yeni;
    if (birlesimler.length > KOMBINASYON_SINIRI) return [null];
  }
  return birlesimler;
}

// Anahtar sözcükler yalnızca tırnaksız ve kaçışsız yazıldıklarında sayılır (`"fi"` bir komut adıdır).
function anahtarSozcukleriAt(kelimeler) {
  let i = 0;
  for (; i < kelimeler.length; i++) {
    const w = kelimeler[i];
    if (!w.duz) break;
    if (w.deger === 'function') i++; // `function ad`
    else if (!ANAHTAR_SOZCUKLER.has(w.deger)) break;
  }
  return kelimeler.slice(i);
}

function argumanlar(komut) {
  const a = anahtarSozcukleriAt(komut.kelimeler);
  const atama = (k) => ATAMA.test(k.deger);
  while (a.length && atama(a[0])) a.shift();
  while (a.length && SARMALAYICILAR.has(a[0].deger)) {
    const ad = a.shift().deger;
    if (ad === 'env') while (a.length && (atama(a[0]) || a[0].deger.startsWith('-'))) a.shift();
  }
  return a;
}

function komutuIncele(komut, cwd, adaylar, ortam) {
  const yaz = (k) => {
    if (!k.surec) adaylar.push({ tur: 'yaz', ham: coz(k, ortam), gosterim: k.deger, cwd });
  };
  // Düzeltme turu 2: yazan her yönlendirme (zsh'nin >|, >>|, >!, &>|, >&|, >>& … biçimleri ve <> dahil) ayrı ayrı
  // denetlenir (zsh MULTIOS: bir komuttaki bütün hedeflere yazılır). Yalnızca `>&n`, `>&-` tanımlayıcı kopyasıdır.
  for (const { op, fd, hedef } of komut.yonler) {
    const yazan = op.startsWith('>') || op.startsWith('&>') || op === '<>';
    if (!yazan) continue;
    if (op === '>&' && (fd !== '' || /^(\d+-?|-)$/.test(hedef.deger))) continue;
    yaz(hedef);
  }
  const a = argumanlar(komut);
  if (!a.length) return;
  const ad = path.basename(a[0].deger);
  const arg = a.slice(1);
  if (ad === 'sed' || ad === 'gsed') return sed(arg, yaz);
  if (ad === 'perl') return perl(arg, yaz);
  if (ad === 'tee') return tee(arg, yaz);
  if (ad in KOPYA_ARGLI) return kopya(ad, arg, cwd, adaylar, ortam);
  if (ad === 'node' || ad === 'nodejs') return satirIci(arg, new Set(['-e', '--eval', '-p', '--print']), new Set(['-r', '--require', '--import', '--loader', '-C']), cwd, adaylar);
  if (/^python(3(\.\d+)*)?$/.test(ad)) return satirIci(arg, new Set(['-c']), new Set(['-W', '-X']), cwd, adaylar);
}

function sed(arg, yaz) {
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
  for (const d of betikVar ? islenen : islenen.slice(1)) yaz(d);
}

function perl(arg, yaz) {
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
  for (const d of kodVar ? islenen : islenen.slice(1)) yaz(d);
}

function tee(arg, yaz) {
  let secenekBitti = false;
  for (const k of arg) {
    if (!secenekBitti && k.deger === '--') { secenekBitti = true; continue; }
    if (!secenekBitti && k.deger.startsWith('-') && k.deger.length > 1) continue;
    yaz(k);
  }
}

function kopya(ad, arg, cwd, adaylar, ortam) {
  const argli = KOPYA_ARGLI[ad];
  let hedefKlasor = null;
  const islenen = [];
  for (let k = 0; k < arg.length; k++) {
    const a = arg[k].deger;
    if (a === '--') { islenen.push(...arg.slice(k + 1)); break; }
    if (a.startsWith('--target-directory=')) {
      hedefKlasor = kirp(arg[k], '--target-directory='.length);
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
        hedefKlasor = a.length > 2 ? kirp(arg[k], 2) : arg[++k] ?? null;
        continue;
      }
      if (argli.has(a)) k++;
      continue;
    }
    islenen.push(arg[k]);
  }
  let hedef;
  let kaynaklar;
  if (hedefKlasor) {
    hedef = hedefKlasor;
    kaynaklar = islenen;
  } else {
    if (islenen.length < 2) return;
    hedef = islenen.at(-1);
    kaynaklar = islenen.slice(0, -1);
  }
  const hedefYol = coz(hedef, ortam);
  if (hedefYol === null) {
    adaylar.push({ tur: 'kopya', ham: null, gosterim: hedef.deger, cwd });
    return;
  }
  if (ad === 'rsync' && /^[^/]*:/.test(hedefYol)) return; // uzak hedef
  const klasor =
    hedefKlasor !== null ||
    kaynaklar.length > 1 ||
    hedefYol.endsWith('/') ||
    ((cwd !== null || path.isAbsolute(hedefYol)) && klasorMu(path.resolve(cwd ?? '/', hedefYol)));
  for (const kaynak of kaynaklar) {
    if (!klasor) {
      adaylar.push({ tur: 'kopya', ham: hedefYol, gosterim: hedef.deger, cwd });
      continue;
    }
    // Hedef klasörse dosya adı kaynaktan gelir; kaynağın adı çözülemezse yalnızca klasör denetlenir.
    const gosterim = path.join(hedef.deger, path.basename(kaynak.deger));
    const kaynakYol = coz(kaynak, ortam);
    if (kaynakYol === null) {
      adaylar.push({ tur: 'kopya', ham: path.join(hedefYol, BILINMEYEN_AD), gosterim, cwd, adBilinmez: true });
    } else {
      adaylar.push({ tur: 'kopya', ham: path.join(hedefYol, path.basename(kaynakYol)), gosterim, cwd });
    }
  }
}

function satirIci(arg, kodSecenekleri, argliSecenekler, cwd, adaylar) {
  for (let k = 0; k < arg.length; k++) {
    const a = arg[k].deger;
    let kod = null;
    if (kodSecenekleri.has(a)) kod = arg[k + 1]?.deger ?? '';
    else if (a.startsWith('--eval=') && kodSecenekleri.has('--eval')) kod = a.slice('--eval='.length);
    else if (argliSecenekler.has(a)) { k++; continue; }
    else if (a.startsWith('-')) continue;
    else return; // betik dosyası: sonraki argümanlar betiğindir
    if (kod !== null) {
      for (const { cagri, yol } of kodYazmalari(kod)) adaylar.push({ tur: 'kod', cagri, yol, cwd });
      return;
    }
  }
}

// Görev 30 (bulgu 1 ve 3): eşleşen dizgide ters eğik çizgi (kaçış dizisi) varsa yol hesaplanmış sayılır (null).
// Kabuk değişkeni ya da ikamesi ($, `) içeren yol da öyle (bulgu 5): satır içi kod çift tırnaktaysa kabuk onu
// komut çalışmadan genişletir; kanca tırnak bağlamını tutmadığından değeri bilemez.
function duzYol(p) {
  if (!p || /[\\$`]/.test(p[2])) return null;
  return p[2];
}

// Satır içi koddaki her yazma için { cagri, yol } döndürür. yol, hedef doğrudan yazılmış bir dizgiyse o
// dizgidir; değişken ya da hesaplanmış bir ifadeyse null (düzeltme turu 1: null hedef reddedilir).
export function kodYazmalari(kod) {
  const sonuc = [];
  const yazmaRe = new RegExp(KOD_YAZMA.source, 'g');
  let m;
  while ((m = yazmaRe.exec(kod)) !== null) {
    let p = null;
    if (m[1].startsWith('write_')) {
      p = /Path\s*\(\s*(['"])([^'"]*)\1\s*\)\s*\.\s*$/.exec(kod.slice(0, m.index));
    } else {
      // Kopyalama/taşımada hedef ikinci argümandır (ek kararlar); öteki çağrılarda ilk argüman.
      const sonra = kod.slice(m.index + m[1].length);
      const ac = /^\s*\(/.exec(sonra);
      if (ac) {
        const arg = virgulleBol(parantezIci(sonra, ac[0].length))[HEDEF_IKINCI.test(m[1]) ? 1 : 0];
        p = arg === undefined ? null : /^\s*(['"`])([^'"`]*)\1\s*$/.exec(arg);
        if (p && p[1] === '`' && p[2].includes('${')) p = null;
      }
    }
    sonuc.push({ cagri: m[1], yol: duzYol(p) });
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
    let p;
    if (yontem) p = /Path\s*\(\s*(['"])([^'"]*)\1\s*\)\s*\.$/.exec(kod.slice(0, o.index + 1));
    else p = /^\s*(['"])([^'"]*)\1\s*$/.exec(parcalar[0] ?? '');
    sonuc.push({ cagri: 'open', yol: duzYol(p) });
  }
  return sonuc;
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

// Var olan en yakın klasörün gerçek yolu; bulunamazsa null.
function enYakinKlasor(p) {
  let ust = p;
  for (;;) {
    try {
      const g = fs.realpathSync.native(ust);
      if (fs.statSync(g).isDirectory()) return g;
    } catch {
      // yok: bir üste çık
    }
    const yukari = path.dirname(ust);
    if (yukari === ust) return null;
    ust = yukari;
  }
}

// "Depo içi" = kancanın cwd'sindeki deponun `git worktree list`'teki bütün çalışma klasörleri
// (düzeltme turu 1). Depo değilse ya da git yanıt vermezse null.
function calismaKlasorleri(cwd) {
  const r = git(cwd, 'worktree', 'list', '--porcelain');
  if (r.status !== 0) return null;
  const kokler = new Set(
    r.stdout.split('\n').filter((s) => s.startsWith('worktree ')).map((s) => gercekYol(s.slice('worktree '.length))),
  );
  return kokler.size ? kokler : null;
}

// Reddedilecekse ileti metnini, değilse null döndürür.
export function denetle(girdi) {
  const komut = girdi?.tool_input?.command;
  if (girdi?.tool_name !== 'Bash' || typeof komut !== 'string') return null;
  const cwd = girdi.tool_input.cwd ?? girdi.cwd ?? process.cwd();
  const adaylar = adaylariBul(komut, cwd);
  if (!adaylar.length) return null;
  const kokler = calismaKlasorleri(cwd);
  if (kokler === null) return null;

  // Her hedefin çalışma klasörü kendi var olan en yakın klasöründen bulunur (klasör başına bir git çağrısı).
  const kokOnbellek = new Map();
  const kokBul = (klasor) => {
    if (!kokOnbellek.has(klasor)) {
      const r = git(klasor, 'rev-parse', '--show-toplevel');
      kokOnbellek.set(klasor, r.status === 0 && r.stdout.trim() ? gercekYol(r.stdout.trim()) : null);
    }
    return kokOnbellek.get(klasor);
  };
  const cwdKlasoru = enYakinKlasor(path.resolve(cwd));
  const anaKok = cwdKlasoru && kokBul(cwdKlasoru);
  const yoksayilan = new Map();

  // Depo içinde ve yoksayılmayan bir hedefse iletide gösterilecek yolu döndürür; değilse null.
  // hedefCwd null ise ham mutlak yoldur (çağıran denetler).
  const depoIciYol = (ham, hedefCwd, kopya = false) => {
    const mutlak = gercekYol(path.resolve(hedefCwd ?? '/', ham));
    // Ek kararlar: herhangi bir çalışma klasörünün .git ya da .claude alanı, git yoksaysa da reddedilir.
    // Bu iki alanda kopyalamada uzantı süzgeci de uygulanmaz.
    for (const kok of kokler) {
      const goreli = path.relative(kok, mutlak);
      const ilk = goreli.split(path.sep)[0];
      if (ilk === '.git' || ilk === '.claude') return kok === anaKok ? goreli : mutlak;
    }
    if (kopya && !METIN_UZANTILARI.has(path.extname(mutlak).toLowerCase())) return null;
    // Görev 30, bulgu 2: bir çalışma klasörünün altındaki her yol depo içidir; arada iç içe bir .git (alt modül,
    // iç içe depo) olsa da. rev-parse yalnızca yolu içeren birden çok çalışma klasöründen hangisinin olduğunu
    // seçmek için kullanılır, bir yolu depo dışı saymak için değil. Seçemezse en derindeki seçilir.
    const kapsayanlar = [...kokler].filter((kok) => altinda(kok, mutlak));
    if (!kapsayanlar.length) return null;
    let kok = kapsayanlar[0];
    if (kapsayanlar.length > 1) {
      const klasor = enYakinKlasor(path.dirname(mutlak));
      const secilen = klasor && kokBul(klasor);
      kok = secilen && kapsayanlar.includes(secilen)
        ? secilen
        : kapsayanlar.reduce((a, b) => (b.length > a.length ? b : a));
    }
    const goreli = path.relative(kok, mutlak);
    if (!yoksayilan.has(mutlak)) {
      // Görev 30, bulgu 4 (karar): yalnızca 0 "yoksayılıyor" demektir. 1, hata, zaman aşımı ya da başka her
      // sonuçta yol yoksayılmamış sayılır ve depo içi kuralları uygulanır.
      const durum = git(kok, 'check-ignore', '-q', '--', mutlak).status;
      yoksayilan.set(mutlak, durum === 0);
    }
    if (yoksayilan.get(mutlak)) return null;
    return kok === anaKok ? goreli : mutlak;
  };

  for (const a of adaylar) {
    if (a.tur === 'kod') {
      if (a.yol === null) return iletiHesaplanmis(a.cagri);
      if (a.cwd === null && !path.isAbsolute(a.yol)) return iletiDegisken(a.yol);
      const yol = depoIciYol(a.yol, a.cwd);
      if (yol !== null) return iletiKod(yol);
      continue;
    }
    // Görev 30, bulgu 5: çözülemeyen hedef (değişken, $( ), `…`) ya da bilinmeyen klasöre göreli hedef reddedilir.
    if (a.ham === null) return iletiDegisken(a.gosterim);
    if (a.ham === '' || a.ham === '/dev/null') continue;
    if (a.cwd === null && !path.isAbsolute(a.ham)) return iletiDegisken(a.gosterim);
    if (a.adBilinmez) {
      if (depoIciYol(a.ham, a.cwd) !== null) return iletiDegisken(a.gosterim);
      continue;
    }
    const yol = depoIciYol(a.ham, a.cwd, a.tur === 'kopya');
    if (yol !== null) return ileti(yol);
  }
  return null;
}

function altinda(kok, p) {
  const g = path.relative(kok, p);
  return g !== '' && g !== '..' && !g.startsWith('..' + path.sep) && !path.isAbsolute(g);
}

function ana() {
  try {
    const girdi = JSON.parse(fs.readFileSync(0, 'utf8'));
    const mesaj = denetle(girdi);
    if (mesaj !== null) {
      process.stderr.write(mesaj + '\n');
      process.exitCode = 2;
    }
  } catch (hata) {
    process.stderr.write(`Uyarı: kabuk-yazma kancası çöktü; komut engellenmedi. (${hata?.message ?? hata})\n`);
    process.exitCode = 1;
  }
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) ana();
