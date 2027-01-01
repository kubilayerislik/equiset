// HTML'e giren üçüncü taraf bileşenleri kurulu bağımlılıklardan toplar (tasarım §12); ağa çıkmaz.
// Crate'ler cargo'nun kaynak dizininden, Rust standart kitaplığı araç zincirinin belgesinden, npm
// paketleri node_modules'tan okunur. Bildirim metnini `bildirim.ts` üretir.
import { execFileSync } from 'node:child_process';
import { existsSync, readdirSync, readFileSync, realpathSync } from 'node:fs';
import { createRequire } from 'node:module';
import os from 'node:os';
import path from 'node:path';
import { lisansSec, type Bilesen, type Dosya } from './bildirim.ts';
import { tr } from '../src/metin/tr.ts';

/** Rust standart kitaplığı bölümlerinin kimlik adları (Türkçe metin kümesinden). */
const STD_ADI = tr.lisansCercevesi;

type Crate = { ad: string; surum: string; beyan: string };

/**
 * Kural: WASM'a derlenen her crate kapsamdadır. Makro (proc-macro) crate'i derlemede çalışır, ama
 * şablonlarındaki kod çıktıya yazılır; o da kapsamdadır. Makronun kendi bağımlılıkları burada tek tek
 * sınıflandırılır: yalnızca çıktıya giren kod şablonu taşıyan kapsamdadır. Derleme betiklerinin
 * (build-dependencies) yalnız orada görünen bağımlılıkları da aynı listeyle sınıflandırılır; bugün yoktur.
 * Listede olmayan üretimi durdurur.
 */
const SINIFLANDIRMA: Record<string, 'sablon' | 'arac'> = {
  // wasm-bindgen-macro'nun ürettiği kodun şablonları bu crate'tedir.
  'wasm-bindgen-macro-support': 'sablon',
  // Rust kodunu çözümleyen ve yazan araçlar; kendi kodlarını çıktıya koymazlar.
  'proc-macro2': 'arac',
  quote: 'arac',
  serde_derive_internals: 'arac',
  syn: 'arac',
};

/**
 * Standart kitaplığın dış bağımlılıklarından kodu WASM'a girenler ve depo içi bölümlerinden girmeyenler.
 * Liste araç zinciri sürümüne bağlıdır; sürüm değişince üretim durur ve liste yeniden çıkarılır: aşağıdaki
 * derlemenin haritasında, araç zincirinin `lib<ad>-*.rlib` dosyalarından kendi işlevi ya da verisi bulunanlar
 * (yalnızca o crate için açılmış `core` şablonu bulunanlar değil).
 *   RUSTFLAGS="-C link-arg=-Map=<harita>" CARGO_TARGET_DIR=<geçici klasör> \
 *     cargo build --release --locked -p equiset-wasm --target wasm32-unknown-unknown
 * Aynı haritada depo içi bölümlere de bakılır: kendi lisans dosyası olan bir alt bölümün (1.100.1'de
 * `compiler_builtins` içindeki `libm_math`: log2, round; musl kökenli) kodu varsa ve bildirimi
 * COPYRIGHT-library.html'de yoksa, metni `web/lisanslar/rust/` altında tutulur ve `elle.ts`'te kaydı olur.
 * O dosyalar standart kitaplık bileşeninin dosyaları sayılır; dosya ya da kayıt eksikse üretim durur.
 */
const STD = {
  surum: '1.100.1',
  bagimliliklar: ['dlmalloc-0.2.14', 'hashbrown-0.17.1'],
  // Yalnız Fuchsia'da derlenir.
  derlenmeyenler: ['library/std/src/sys/sync/mutex/fuchsia.rs'],
};

const LISANS_DOSYASI = /licen[cs]e|^(?:copying|copyright|notice)|third[-_ ]?party/i;

const lisansDosyalari = (dizin: string): Dosya[] =>
  readdirSync(dizin, { withFileTypes: true })
    .filter((d) => d.isFile() && LISANS_DOSYASI.test(d.name))
    .map((d) => ({ ad: d.name, metin: readFileSync(path.join(dizin, d.name), 'utf8') }));

/** `cargo tree --prefix none -f '{p}|{l}'` çıktısı; Equiset'in kendi crate'leri (yerel yol yazar) atlanır. */
function agaciOku(agac: string): Map<string, Crate & { makro: boolean }> {
  const crateler = new Map<string, Crate & { makro: boolean }>();
  for (const satir of agac.trim().split('\n')) {
    const m = /^(\S+) v(\S+)(.*)\|(.*?)(?: \(\*\))?$/.exec(satir);
    if (!m) throw new Error(`beklenmeyen cargo tree satırı: ${satir}`);
    const [, ad, surum, ek, beyan] = m;
    if (ad.startsWith('equiset-') && /\(.*[\\/].*\)/.test(ek)) continue;
    crateler.set(`${ad} ${surum}`, { ad, surum, beyan, makro: ek.includes('(proc-macro)') });
  }
  return crateler;
}

/**
 * `derlenen`: makrosuz ağaç (yalnız WASM hedefine bağlıdır); `tam`: makrolar ve bağımlılıklarıyla ağaç;
 * `derlemeli`: `tam`'a derleme bağımlılıkları da eklenmiş ağaç.
 */
export function crateleriAyikla(derlenen: string, tam: string, derlemeli: string): Crate[] {
  const wasm = agaciOku(derlenen);
  const makrolu = agaciOku(tam);
  const disarida = (agac: Map<string, Crate & { makro: boolean }>, haric: Map<string, unknown>) =>
    [...agac].filter(([kimlik]) => !haric.has(kimlik));
  const makroda = disarida(makrolu, wasm);
  const yalnizDerlemede = disarida(agaciOku(derlemeli), makrolu);
  const bilinmeyen = (liste: typeof makroda) =>
    liste.filter(([, c]) => !c.makro && !(c.ad in SINIFLANDIRMA)).map(([kimlik]) => kimlik);
  const sorunlar = [
    ...bilinmeyen(makroda).map((k) => `sınıflandırılmamış makro bağımlılığı: ${k}`),
    ...bilinmeyen(yalnizDerlemede).map((k) => `sınıflandırılmamış derleme bağımlılığı: ${k}`),
  ];
  if (sorunlar.length > 0) throw new Error(`${sorunlar.join('; ')} (web/lisanslar/bilesenler.ts, SINIFLANDIRMA)`);
  const sablonlar = [...makroda, ...yalnizDerlemede].filter(([, c]) => c.makro || SINIFLANDIRMA[c.ad] === 'sablon');
  return [...wasm, ...sablonlar].map(([, { ad, surum, beyan }]) => ({ ad, surum, beyan }));
}

function crateBilesenleri(kok: string): Bilesen[] {
  // cargo tree, gereken paketlerin kaynaklarının açılmış olmasını da sağlar.
  const agac = (kenarlar: string) =>
    execFileSync(
      'cargo',
      ['tree', '--offline', '--locked', '-p', 'equiset-wasm', '--target', 'wasm32-unknown-unknown', '-e', kenarlar, '--prefix', 'none', '-f', '{p}|{l}'],
      { cwd: kok, encoding: 'utf8', env: { ...process.env, CARGO_TERM_COLOR: 'never' } },
    );
  const kayitlar = path.join(process.env.CARGO_HOME || path.join(os.homedir(), '.cargo'), 'registry', 'src');
  const dizinler = readdirSync(kayitlar).sort();
  return crateleriAyikla(agac('normal,no-proc-macro'), agac('normal'), agac('normal,build')).map((c) => {
    const dizin = dizinler.map((d) => path.join(kayitlar, d, `${c.ad}-${c.surum}`)).find((d) => existsSync(d));
    if (!dizin) throw new Error(`${c.ad} ${c.surum}: kaynağı cargo kayıt dizininde yok`);
    return { ...c, beyan: c.beyan || null, kaynak: 'crates.io', dosyalar: lisansDosyalari(dizin) };
  });
}

const htmlCoz = (s: string) =>
  s
    .replace(/&#(\d+);/g, (_, n: string) => String.fromCodePoint(Number(n)))
    .replaceAll('&lt;', '<')
    .replaceAll('&gt;', '>')
    .replaceAll('&quot;', '"')
    .replaceAll('&amp;', '&');

/** `<p><b>Ad:</b> değer</p>` satırlarının düz metin değerleri. */
const alanlar = (html: string, ad: string): string[] =>
  [...html.matchAll(new RegExp(`<b>${ad}:</b>([^]*?)</p>`, 'g'))].map((m) => htmlCoz(m[1].replace(/<[^>]*>/g, '')).trim());

/** COPYRIGHT-library.html'in "In-tree files" bölümündeki kutular. */
export function stdBolumleri(html: string): { yol: string; beyan: string; telif: string[] }[] {
  const bolum = /id="in-tree-files">([^]*)id="out-of-tree-dependencies">/.exec(html)?.[1] ?? '';
  const kutular = bolum.split(/(?=<b>File\/Directory:<\/b>)/).slice(1);
  const okunan = kutular.map((kutu) => ({
    yol: alanlar(kutu, 'File/Directory')[0],
    beyan: alanlar(kutu, 'License')[0],
    telif: alanlar(kutu, 'Copyright').map((t) => `Copyright ${t}`),
  }));
  if (okunan.length === 0 || okunan.some((k) => k.yol === undefined || !k.beyan || k.telif.length === 0)) {
    throw new Error('COPYRIGHT-library.html beklenen biçimde değil');
  }
  return okunan;
}

function stdBilesenleri(kok: string): Bilesen[] {
  const kanal = /^channel\s*=\s*"([^"]+)"/m.exec(readFileSync(path.join(kok, 'rust-toolchain.toml'), 'utf8'))?.[1];
  if (kanal !== STD.surum) {
    throw new Error(`Rust standart kitaplığı: araç zinciri ${kanal}, bağımlılık listesi ${STD.surum} için (web/lisanslar/bilesenler.ts, STD)`);
  }
  // Bu belgeler `rustc` bileşenindedir: rustup'ın en küçük profilinde, dolayısıyla CI'da da vardır.
  const sysroot = execFileSync('rustc', ['--print', 'sysroot'], { cwd: kok, encoding: 'utf8' }).trim();
  const belgeler = path.join(sysroot, 'share', 'doc', 'rust');
  const html = readFileSync(path.join(belgeler, 'COPYRIGHT-library.html'), 'utf8');
  // Genel lisans metinleri; telif satırları belgenin kutularından gelir, MIT.txt'teki boş şablon satırı atılır.
  const lisansDosyasi = (lisans: string): Dosya => ({
    ad: `${lisans}.txt`,
    metin: readFileSync(path.join(belgeler, 'licenses', `${lisans}.txt`), 'utf8').replace('Copyright (c) <year> <copyright holders>\n', ''),
  });

  const bolumler = new Map<string, Bilesen>();
  for (const { yol, beyan, telif } of stdBolumleri(html)) {
    const anahtar = [beyan, ...telif].join('\n');
    // Lisansı ve telifi önceki bir bölümle aynı olan alt bölüm yeni bir bildirim taşımaz.
    if (STD.derlenmeyenler.includes(yol) || bolumler.has(anahtar)) continue;
    // Ad bileşenin kimliğidir (Türkçe); metne pencerenin dilindeki ad yazılır (`bildirim.ts` `gorunenAd`).
    const ad = yol === '.' ? STD_ADI.rustStd : STD_ADI.rustStdBolum(yol || STD_ADI.yolsuzBolum);
    bolumler.set(anahtar, { ad, surum: STD.surum, kaynak: 'Rust', beyan, telif, dosyalar: lisansSec(beyan).map(lisansDosyasi) });
  }
  // Araç zincirinin belgesinde bulunmayan alt bölüm bildirimleri (bkz. STD); elle kayıtlar buradan okur.
  const anaBolum = [...bolumler.values()].find((b) => b.ad === STD_ADI.rustStd);
  if (!anaBolum) throw new Error('COPYRIGHT-library.html içinde "." bölümü yok');
  const depodakiler = path.join(kok, 'web', 'lisanslar', 'rust');
  anaBolum.dosyalar.push(
    ...readdirSync(depodakiler)
      .sort()
      .map((ad) => ({ ad, metin: readFileSync(path.join(depodakiler, ad), 'utf8') })),
  );

  const kutular = html.split('<h3>');
  const bagimliliklar = STD.bagimliliklar.map((kimlik): Bilesen => {
    const kutu = kutular.find((k) => k.startsWith(`📦 ${kimlik}</h3>`));
    if (!kutu) throw new Error(`${kimlik}: COPYRIGHT-library.html içinde yok`);
    const ayrac = kimlik.lastIndexOf('-');
    return {
      ad: kimlik.slice(0, ayrac),
      surum: kimlik.slice(ayrac + 1),
      kaynak: 'Rust',
      beyan: alanlar(kutu, 'License')[0] ?? null,
      dosyalar: [...kutu.matchAll(/<summary><code>(.*?)<\/code><\/summary>\s*<pre>([^]*?)<\/pre>/g)].map((m) => ({
        ad: htmlCoz(m[1]),
        metin: htmlCoz(m[2]),
      })),
    };
  });
  return [...bolumler.values(), ...bagimliliklar];
}

/** CSS'in `@import` ettiği npm paketleri; derleyicinin modül listesinde görünmezler (Tailwind). */
export function temelStilPaketleri(css: string): string[] {
  const yorumsuz = css.replace(/\/\*[^]*?\*\//g, '');
  return [...yorumsuz.matchAll(/@import\s+["']((?:@[\w.-]+\/)?\w[\w.-]*)(?:\/[^"']*)?["']/g)].map((m) => m[1]);
}

/** Depo içinden derlemeye girebilecek modüllerin yerleri (`/` ile biten klasördür). */
const DEPODAKI_MODULLER = ['web/src/', 'testdata/', 'web/index.html'];

/**
 * HTML'e giren npm paketlerinin dizinleri. Liste derleyicinin paketlere koyduğu modüllerden çıkar,
 * `package.json`'dan değil. `\0` ile başlayan modül derleyicinin eklediği yardımcı koddur; `?worker`
 * modülünün kendisi Vite'ın yazdığı sarmalayıcıdır. Tanınmayan modül üretimi durdurur.
 */
export function npmDizinleri(kok: string, moduller: Iterable<string>): string[] {
  const kurulu = (ad: string) => realpathSync(path.join(kok, 'web', 'node_modules', ad));
  const dizinler = new Set<string>();
  for (const id of moduller) {
    if (id.startsWith('\0')) {
      if (!id.startsWith('\0rolldown/')) throw new Error(`derleyicinin eklediği modülün paketi bilinmiyor: ${id.slice(1)}`);
      const vitedenBul = createRequire(path.join(kurulu('vite'), 'package.json'));
      dizinler.add(path.dirname(vitedenBul.resolve('rolldown/package.json')));
      continue;
    }
    const [dosya, sorgu = ''] = id.split('?');
    const paket = /^.*\/node_modules\/(?:@[^/]+\/)?[^/]+(?=\/)/.exec(dosya)?.[0];
    if (paket) {
      dizinler.add(paket);
      continue;
    }
    const goreli = path.relative(kok, dosya).split(path.sep).join('/');
    if (goreli.startsWith('..')) throw new Error(`modül depo dışında: ${dosya}`);
    // Depoda yalnızca arayüz kaynağı (üretilen WASM paketi dahil), örnek dosya ve sayfa beklenir.
    if (!DEPODAKI_MODULLER.some((yer) => (yer.endsWith('/') ? goreli.startsWith(yer) : goreli === yer))) {
      throw new Error(`modül beklenmeyen yerde: ${goreli} (web/lisanslar/bilesenler.ts, DEPODAKI_MODULLER)`);
    }
    if (/\bworker\b/.test(sorgu)) dizinler.add(kurulu('vite'));
    if (dosya.endsWith('.css')) for (const ad of temelStilPaketleri(readFileSync(dosya, 'utf8'))) dizinler.add(kurulu(ad));
  }
  return [...dizinler];
}

function npmBileseni(dizin: string): Bilesen {
  const p = JSON.parse(readFileSync(path.join(dizin, 'package.json'), 'utf8')) as { name: string; version: string; license?: unknown };
  const beyan = typeof p.license === 'string' ? p.license : null;
  return { ad: p.name, surum: p.version, kaynak: 'npm', beyan, dosyalar: lisansDosyalari(dizin) };
}

/** `moduller`: derleyicinin ana sayfa ve Worker paketlerine koyduğu modüllerin kimlikleri. */
export function bilesenleriTopla(kok: string, moduller: Iterable<string>): Bilesen[] {
  return [...crateBilesenleri(kok), ...stdBilesenleri(kok), ...npmDizinleri(kok, moduller).map(npmBileseni)];
}
