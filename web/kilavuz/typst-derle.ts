// Typst komut satırını ağsız ve yalnız depodaki yazı tipleriyle çağıran yardımcılar.
// Typst sürümü sabittir; kurulum: README.md, "Typst kurulumu" (arşivin SHA-256'sı tools.env ile doğrulanır).
import { spawnSync } from 'node:child_process';
import { readFileSync, renameSync, rmSync } from 'node:fs';
import path from 'node:path';
import { DEPO_KOKU } from './html.ts';

export const TYPST_SURUMU = '0.15.1';
export const KURULUM = 'README.md, "Typst kurulumu" bölümü (SHA-256 ile doğrulanan resmî arşiv)';
export const SABLON = path.join(DEPO_KOKU, 'web', 'kilavuz', 'sablon', 'kilavuz.typ');
export const YAZITIPLERI = path.join(DEPO_KOKU, 'docs', 'kullanim-kilavuzu', 'yazitipleri');

/** `TYPST` ortam değişkeni verilmişse o, yoksa PATH'teki `typst`. */
function typstKomutu(): string {
  const ortam = process.env.TYPST;
  return ortam && ortam.trim() !== '' ? ortam : 'typst';
}

function cagir(argumanlar: string[]): { status: number | null; stdout: string; stderr: string } {
  const komut = typstKomutu();
  const sonuc = spawnSync(komut, argumanlar, { encoding: 'utf8', cwd: DEPO_KOKU });
  if (sonuc.error) {
    const kod = (sonuc.error as NodeJS.ErrnoException).code;
    if (kod === 'ENOENT') {
      throw new Error(`typst bulunamadı (${komut}). Kurulum: ${KURULUM}`);
    }
    throw sonuc.error;
  }
  return { status: sonuc.status, stdout: sonuc.stdout, stderr: sonuc.stderr };
}

/**
 * `giris`: derlenen ya da sorgulanan belge; yerleşim durulmazsa iletideki yer bu belgede ölçülür.
 * `kaynak`: iletide düzeltilecek dosya olarak anılan Markdown.
 */
function calistir(argumanlar: string[], giris?: string, kaynak?: string): { stdout: string; stderr: string } {
  const sonuc = cagir(argumanlar);
  if (sonuc.status !== 0) {
    throw new Error(
      `typst ${argumanlar.join(' ')} başarısız (çıkış ${String(sonuc.status)}):\n${sonuc.stderr}`,
    );
  }
  // Typst bunu yalnız uyarı sayar; ama ölçüme bağlı yerleşim durulmadıysa sayfa numaraları yanlış olabilir.
  if (sonuc.stderr.includes('did not converge')) {
    throw new Error(kararsizlikIletisi(giris === undefined ? undefined : yerlesimTanisi(giris), sonuc.stderr, kaynak));
  }
  return { stdout: sonuc.stdout, stderr: sonuc.stderr };
}

// ---- "Sayfa düzeni kararlı değil" iletisi (spec §9) ----
// Şablonda sayfadaki yere bağlı tek yerleşim kararı şekillerinkidir (kilavuz.typ, `_sekil-kayar`: şekil sayfada mı
// kalır, sonraki sayfanın üstüne mi kayar?). Her şekil kararını ve dayandığı ölçüleri <sekil-karar> olarak bırakır.
// Typst durulmazsa son yerleşimdeki karar bir önceki denemenin konumlarıyla verilmiştir; tanı aynı kararı son
// yerleşimin konumlarıyla yeniden verir. Kararı değişen şekil, yerleşimin gidip geldiği yerdir. Ölçüm yalnız
// durulmayan belgede yapılır; durulan belgenin derlemesi ve PDF'i değişmez.
// Kararı değişen şekil kararsızlığın kaynağı olmayabilir (başka bir öğe gidip gelir, şekil yalnız etkilenir). Bu
// yüzden tek yer, ancak o şeklin kararı sabitlenince (`--input sekil-sabit=…`) belge durulursa söylenir.

export type Bolum = { no: string | null; ad: string };
/** `kayar`: son yerleşimde verilen karar. */
export type SekilTanisi = { no: string; kayar: boolean; degisti: boolean; sayfa: number; pdf: number; bolum: Bolum | null };
export type BolumYeri = Bolum & { sayfa: number; pdf: number };
/** `dogrulandi`: kararı değişen tek şekil sabitlenince belge durulduysa `true`. */
export type YerlesimTanisi = { sekiller: SekilTanisi[]; bolumler: BolumYeri[]; dogrulandi?: boolean };

/** `typstDegerlendir(giris, TANI_IFADESI)` → YerlesimTanisi. Sayfalar: `sayfa` basılan numara, `pdf` PDF sayfası. */
export const TANI_IFADESI = `{
  import "/web/kilavuz/sablon/kilavuz.typ": _sekil-kayar
  let bolum(konum) = {
    let b = query(selector(<baslik>).before(konum)).filter(m => m.value.tur == "bolum")
    if b.len() == 0 { none } else { (no: b.last().value.no, ad: b.last().value.ad) }
  }
  (
    sekiller: query(<sekil-karar>).map(m => {
      let once = query(selector(<sekil-oncesi>).before(m.location())).last().location()
      let bekleyen = query(selector(<sekil-kayan>).before(m.location()))
      let onceki-bekliyor = bekleyen.len() > 0 and bekleyen.last().location().page() > once.page()
      let simdi = _sekil-kayar(once.position(), m.value.kart-boyu, m.value.birim-boyu, onceki-bekliyor)
      (no: m.value.no, kayar: m.value.kayar, degisti: simdi != m.value.kayar, sayfa: counter(page).at(once).first(), pdf: once.page(),
        bolum: bolum(once))
    }),
    bolumler: query(<baslik>).filter(m => m.value.tur == "bolum").map(m => (no: m.value.no, ad: m.value.ad,
      sayfa: counter(page).at(m.location()).first(), pdf: m.location().page())),
  )
}`;

/** Durulmayan belgede tanı; ölçülemezse (ör. tanı sorgusu da hata verirse) `undefined`. */
export function yerlesimTanisi(giris: string): YerlesimTanisi | undefined {
  const sonuc = cagir(['eval', ...ortakArgumanlar(giris), '--in', giris, TANI_IFADESI]);
  if (sonuc.status !== 0) return undefined;
  let tani: YerlesimTanisi;
  try {
    tani = JSON.parse(sonuc.stdout) as YerlesimTanisi;
  } catch {
    return undefined;
  }
  const degisen = tani.sekiller.filter((s) => s.degisti);
  const tek = degisen[0];
  if (degisen.length === 1 && tek !== undefined) {
    // Doğrulama: şeklin son kararı sabitlenip belge bir kez daha yerleştirilir (PDF yazılmaz).
    const sabit = cagir(['eval', ...ortakArgumanlar(giris), '--input', `sekil-sabit=${tek.no}:${String(tek.kayar)}`,
      '--in', giris, '0']);
    tani.dogrulandi = sonuc.status === 0 && sabit.status === 0 && !sabit.stderr.includes('did not converge');
  }
  return tani;
}

/** "Bölüm 3 "Dosya"", "Ek A "…"" ya da numarasız bölümde ""Hızlı başlangıç" bölümü". */
function bolumAdi(b: Bolum): string {
  if (b.no === null) return `"${b.ad}" bölümü`;
  return `${/^[A-Z]$/.test(b.no) ? 'Ek' : 'Bölüm'} ${b.no} "${b.ad}"`;
}

function sekilYeri(s: SekilTanisi): string {
  return [s.bolum === null ? undefined : bolumAdi(s.bolum), `s. ${s.sayfa}`, `Şekil ${s.no}`]
    .filter((p) => p !== undefined)
    .join(', ');
}

/** Typst'in uyarısında son iki denemede ve son yerleşimde değişen değerlerin PDF sayfaları. */
function uyaridakiSayfalar(uyari: string): number[] {
  return [...uyari.matchAll(/^\s*- (?:run [45]|final): page (\d+)\b/gm)].map((m) => Number(m[1]));
}

/** PDF sayfası `pdf`in basılan numarası ve bölümü (bölümün açılışından sayılır). */
function sayfaYeri(pdf: number, bolumler: BolumYeri[]): string {
  const b = bolumler.filter((x) => x.pdf <= pdf).at(-1);
  return b === undefined ? `PDF s. ${pdf}` : `s. ${b.sayfa + pdf - b.pdf} (${bolumAdi(b)})`;
}

/** PDF sayfalarının kapsadığı aralık; tek sayfaysa o sayfa bir kez yazılır (yine de aralık olarak anılır). */
function sayfaAraligi(pdfler: number[], bolumler: BolumYeri[]): string {
  const bas = Math.min(...pdfler);
  const son = Math.max(...pdfler);
  return bas === son ? sayfaYeri(bas, bolumler) : `${sayfaYeri(bas, bolumler)} ile ${sayfaYeri(son, bolumler)} arası`;
}

const YAPILACAK_SEKIL = (no: string): string =>
  `şeklin (Şekil ${no}) hemen önündeki paragrafı, satır sayısı en az bir değişecek kadar kısaltın ya da ` +
  'uzatın; olmazsa görselin genişliğini değiştirin (web/kilavuz/typst.ts, SEKIL_ORANLARI). Sonra PDF\'i yeniden üretin.';

/**
 * Türkçe ileti: kararsızlığın yeri (ölçülen; tek yere inmiyorsa en dar aralık ve bunun aralık olduğu), ne
 * yapılacağı ve sonda Typst'in özgün uyarısı. `kaynak`: belgenin üretildiği Markdown (ör. pdf.ts'e verilen yol).
 */
export function kararsizlikIletisi(tani: YerlesimTanisi | undefined, uyari: string, kaynak?: string): string {
  const yerinde = kaynak === undefined ? 'Markdown kaynağında' : `${kaynak}'de`;
  const satirlar = ['Sayfa düzeni kararlı değil: Typst sayfa yerleşimini beş denemede oturtamadı; sayfa numaraları ve şekillerin yeri güvenilir değil.'];
  const degisen = (tani?.sekiller ?? []).filter((s) => s.degisti);
  const ilk = degisen[0];
  const son = degisen.at(-1);
  if (ilk !== undefined && degisen.length === 1 && tani?.dogrulandi !== true) {
    const pdfler = [...uyaridakiSayfalar(uyari), ilk.pdf];
    satirlar.push(
      `Yer: tek bir yere indirilemedi; Şekil ${ilk.no} sabitlenince de yerleşim durulmuyor, kararsızlık başka bir ` +
        `öğeden de geliyor. Bulunan en dar aralık (bir aralıktır): ${sayfaAraligi(pdfler, tani?.bolumler ?? [])}.`,
      'Yapılacak: aralıktaki, sayfadaki yerine göre değişen öğeleri (sayfa numarası yazan göndermeler, bağlama ' +
        'bağlı bloklar) ve şekillerden hemen önceki paragrafları gözden geçirin; birini kısaltın ya da uzatın, ' +
        'sonra PDF\'i yeniden üretin.',
    );
  } else if (ilk !== undefined && son !== undefined && degisen.length === 1) {
    satirlar.push(
      `Yer: ${sekilYeri(ilk)}.`,
      'Şeklin sayfada kalıp kalmayacağı her denemede değişiyor: kart sayfanın kalanına bir sığıyor, bir sığmayıp ' +
        'sonraki sayfanın üstüne kayıyor; kaydıkça kararın dayandığı yer de değişiyor.',
      `Yapılacak: ${yerinde} ${YAPILACAK_SEKIL(ilk.no)}`,
    );
  } else if (ilk !== undefined && son !== undefined) {
    satirlar.push(
      `Yer: tek bir yere indirilemedi; bulunan en dar aralık (bir aralıktır): ${sekilYeri(ilk)} ile ${sekilYeri(son)} arası.`,
      `Bu aralıkta ${degisen.length} şeklin sayfada kalıp kalmayacağı her denemede değişiyor: ${
        degisen.map((s) => `Şekil ${s.no}`).join(', ')}. Sonrakiler öncekinin kaymasından etkilenmiş olabilir.`,
      `Yapılacak: aralığın başından başlayın; ${yerinde} ${YAPILACAK_SEKIL(ilk.no)} ` +
        'İleti başka bir şekli gösterirse onu da aynı yolla düzeltin.',
    );
  } else {
    const sayfalar = uyaridakiSayfalar(uyari);
    const aralik = sayfalar.length === 0
      ? "Typst'in uyarısı sayfa vermiyor; aralık bütün belgedir."
      : `Typst'in uyarısında değişen değerlere göre en dar aralık (bir aralıktır): ${
        sayfaAraligi(sayfalar, tani?.bolumler ?? [])}.`;
    satirlar.push(
      `Yer: tek bir yere indirilemedi; ${tani === undefined ? 'tanı ölçülemedi' : 'hiçbir şeklin yerleşim kararı değişmiyor'}. ${aralik}`,
      'Yapılacak: aralıktaki sayfa numarası yazan göndermeleri (bkz. …, s. …) ve şekillerden hemen önceki ' +
        'paragrafları gözden geçirin; birini kısaltın ya da uzatın, sonra PDF\'i yeniden üretin.',
    );
  }
  // Satır 0 başlık, satır 1 "Yer:"; sayfa numaraları durulmamış yerleşimden okunur.
  satirlar.splice(2, 0, 'Sayfa numarası son denemedekidir; yerleşim gidip geldiği için bir sonraki denemede değişebilir.');
  return `${satirlar.join('\n')}\n\nTypst'in özgün uyarısı:\n${uyari}`;
}

/** `typst --version` çıktısı (ör. "typst 0.15.1 (…)"). */
export function typstSurumu(): string {
  return calistir(['--version']).stdout.trim();
}

/** `typst --version` çıktısı tam olarak 0.15.1 mi? (0.15.10 ya da 0.15.1-rc1 değil.) */
export function surumUygun(cikti: string): boolean {
  const kacisli = TYPST_SURUMU.replace(/\./g, '\\.');
  return new RegExp(`^typst ${kacisli}(\\s|$)`).test(cikti);
}

/** Sürüm tam olarak 0.15.1 değilse durur. */
export function typstSurumunuDenetle(): void {
  const surum = typstSurumu();
  if (!surumUygun(surum)) {
    throw new Error(`typst ${TYPST_SURUMU} gerekli, bulunan: ${surum}. Kurulum: ${KURULUM}`);
  }
}

/**
 * `giris`i depo kökü `--root` olarak, sistem yazı tipleri kapalı ve yalnız
 * docs/kullanim-kilavuzu/yazitipleri ile PDF'e derler. Hata olursa Typst iletisiyle durur.
 * Typst önce yanındaki geçici dosyaya yazar; `cikis` yalnız derleme hatasız ve yerleşim durulmuşsa onunla
 * değiştirilir. Böylece durulmayan bir PDF yayın yolunda kalmaz, önceki iyi PDF de ezilmez.
 * `kaynak`: belgenin üretildiği Markdown; yerleşim durulmazsa iletide düzeltilecek dosya olarak anılır.
 */
export function typstDerle(giris: string, cikis: string, kaynak?: string): void {
  const gecici = path.join(path.dirname(cikis), `.${path.basename(cikis, '.pdf')}.derleniyor.pdf`);
  try {
    calistir(['compile', ...ortakArgumanlar(giris), giris, gecici], giris, kaynak);
    renameSync(gecici, cikis);
  } finally {
    rmSync(gecici, { force: true });
  }
}

/**
 * `giris` belgesinde `etiket`li metadata'ların değerlerini JSON olarak döndürür (aynı kök ve yazı tipi
 * ayarlarıyla). 0.15'te `typst query` eskidiği için `typst eval … --in` kullanılır.
 */
export function typstSorgula(giris: string, etiket: string): unknown[] {
  return typstDegerlendir(giris, `query(${etiket}).map(it => it.value)`) as unknown[];
}

/** `giris` belgesinin bağlamında Typst `ifade`sini değerlendirir; sonucu JSON olarak döndürür. */
export function typstDegerlendir(giris: string, ifade: string): unknown {
  const { stdout } = calistir(['eval', ...ortakArgumanlar(giris), '--in', giris, ifade], giris);
  return JSON.parse(stdout) as unknown;
}

/**
 * Bir görselin baskıdaki genişliği (pt); şablondaki `sekil-gorsel-genisligi`nden okunur.
 * `genis`: `#sekil`in Typst değeri ("true", "false" ya da "90%"; typst.ts, sekilGenisi).
 */
export function sekilBaskiGenisligi(genis: string): number {
  const ifade = `{ import "/${path.relative(DEPO_KOKU, SABLON).split(path.sep).join('/')}": sekil-gorsel-genisligi; sekil-gorsel-genisligi(${genis}).pt() }`;
  return typstDegerlendir(SABLON, ifade) as number;
}

/**
 * Gövdenin dili (Görev 16): typst.ts `#show: kilavuz.with(…, dil: "en")` yazar; yoksa Türkçe. Şablon sabit
 * etiketlerini derlemenin diline (`--input dil=…`) göre seçer ve gövdenin diliyle karşılaştırır.
 */
export function govdeDili(giris: string): string {
  let kaynak: string;
  try {
    kaynak = readFileSync(giris, 'utf8');
  } catch {
    return 'tr';
  }
  return /^#show: kilavuz\.with\([^\n]*\bdil: "([a-z]+)"/m.exec(kaynak)?.[1] ?? 'tr';
}

function ortakArgumanlar(giris?: string): string[] {
  const dil = giris === undefined ? 'tr' : govdeDili(giris);
  return ['--root', DEPO_KOKU, '--ignore-system-fonts', '--font-path', YAZITIPLERI, '--input', `dil=${dil}`];
}
