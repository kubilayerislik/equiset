// Kılavuz Markdown'unu (docs/kullanim-kilavuzu.md) Typst kaynağına çeviren saf modül. Çıktı
// web/kilavuz/sablon/kilavuz.typ şablonunun işlevlerini çağırır; metin değişmez, yalnızca dizilir.
// Tanınmayan yapı (gönderme, başlık düzeyi, uyarı türü, başlıksız görsel…) sessizce geçmez: hata verir.
import { execFileSync, spawnSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { Marked, type Token, type Tokens, type TokenizerExtension } from 'marked';
import { dilAyari, type DilAyari, type KilavuzDili, type Kisim } from './dil.ts';
import { calismaAgaciUyarisi, dusmeIletisi, etiketKarari, paketSurumu } from './etiket.ts';
import { BASLIK_YORUMU, CAPA_YORUMU, SAYFA_SONU_YORUMU, baglantiHedefi, isaretUzantilari, type IsaretJetonu } from './md.ts';

export type Tarih = { yil: number; ay: number; gun: number };
/** `baskiTarihi` verilmezse BASKI_TARIHI; `dil` verilmezse Türkçe (dil.ts). */
export type Secenek = {
  docsDizini: string;
  surum: string;
  depoKoku: string;
  baskiTarihi?: Tarih | undefined;
  dil?: KilavuzDili | undefined;
  /** Yöntem kılavuzu etiketsiz okununca yazılan uyarı (yontemKilavuzu); verilmezse console.warn. Testler susturur. */
  uyar?: ((satir: string) => void) | undefined;
};
export type YontemBasligi = { numara: string | null; metin: string };

const DEPO_URL = 'https://github.com/kubilayerislik/equiset';
/**
 * Kılavuzun baskı tarihi; tarihin tek kaynağı (saat okunmaz). Kapak ve künyedeki ay, künyedeki "Bu baskı"
 * satırı ve PDF'in belge tarihi bundan türer. Kılavuz yeniden basılınca güncellenir (docs/surum-yayimlama.md).
 */
export const BASKI_TARIHI: Tarih = { yil: 2026, ay: 12, gun: 29 };
// Ay adları, künyedeki telif ve lisans cümlesi (yılı telif yılıdır, baskı tarihinden türemez), değiştirilmiş kopya
// notu ve kısımlar dile göre dil.ts'tedir.
/** Bu piksel genişliğinden dar görseller (tek satırlık görüntüler) dar şekil olur. */
const GENIS_ESIGI = 1400;
/**
 * Baskı genişliği (metin genişliğinin yüzdesi) elle seçilen görseller. Gelişmiş bölümü: 5. bölüm kısa son
 * sayfayla bitmez (v0.3.0'da %90: sayfa sonu ②'nin listesiyle ③'ün arasına geliyordu). Sonuç kartı: 6.2'nin girişiyle aynı sayfaya
 * sığar ve 14 px'lik yazı 6 puntodur.
 */
const SEKIL_ORANLARI = new Map([
  // v0.3.1 (Görev 31 A kararları, madde 7): 5. bölüm kısa son sayfayla bitmesin diye %74; 14 px'lik yazı
  // baskıda 6 puntonun üstünde kalır.
  ['gruplar-gelismis.png', 74],
  ['sonuc-karti.png', 91],
]);

/**
 * İngilizce kılavuzda farklı elle seçilen oranlar (Görev 16). Gelişmiş bölümü: İngilizce yardım satırları uzun, görsel
 * Türkçedekinden geniş (900 px pencerede ~810 px); %74'te 14 px'lik yazı 5,4 punto olur, %90'da 6 puntonun üstündedir.
 */
const DIL_SEKIL_ORANLARI: Record<KilavuzDili, Map<string, number>> = {
  tr: new Map(),
  en: new Map([['gruplar-gelismis.png', 90]]),
};

/** Şablondaki `#sekil`in `genis` değeri: elle seçilen oran ("90%") ya da piksel genişliğine göre "true"/"false". */
export function sekilGenisi(dosya: string, piksel: number, dil: KilavuzDili = 'tr'): string {
  const oran = DIL_SEKIL_ORANLARI[dil].get(dosya) ?? SEKIL_ORANLARI.get(dosya);
  return oran === undefined ? String(piksel >= GENIS_ESIGI) : `${oran}%`;
}

/** Ek bölümler: 9 → Ek A (SSS), 10 → Ek B (sözlük). */
const EKLER: Record<number, string> = { 9: 'A', 10: 'B' };
const SSS_BOLUMU = 'A';
const SOZLUK_BOLUMU = 'B';

const KUTU_TURLERI: Record<string, string> = {
  NOTE: 'not',
  TIP: 'ipucu',
  IMPORTANT: 'onemli',
  WARNING: 'dikkat',
};

// ---- GitHub başlık kimlikleri ----

/**
 * GitHub'ın başlık kimliği: küçük harf (`toLowerCase()`, Türkçe harfler korunur); harf, rakam, boşluk,
 * `-` ve `_` dışındaki karakterler silinir; her boşluk `-` olur.
 */
export function githubCapasi(baslik: string): string {
  return baslik
    .toLowerCase()
    .replace(/[^\p{L}\p{M}\p{N}\p{Pc} -]/gu, '')
    .replace(/ /g, '-');
}

/** Markdown başlıklarının (her düzey; kod blokları hariç) GitHub çapası → numara ve metin eşlemesi. */
export function kilavuzBasliklari(md: string): Map<string, YontemBasligi> {
  const sonuc = new Map<string, YontemBasligi>();
  const sayac = new Map<string, number>();
  const gez = (jetonlar: Token[]): void => {
    for (const j of jetonlar) {
      if (j.type === 'heading') {
        const metin = duzMetin((j as Tokens.Heading).tokens).trim();
        const temel = githubCapasi(metin);
        const n = sayac.get(temel) ?? 0;
        sayac.set(temel, n + 1);
        const capa = n === 0 ? temel : `${temel}-${n}`;
        const numara = /^(\d+(?:\.\d+)*)\.?\s/.exec(metin)?.[1] ?? null;
        sonuc.set(capa, { numara, metin });
      } else if (j.type === 'blockquote' || j.type === 'list_item') {
        gez((j as Tokens.Blockquote).tokens);
      } else if (j.type === 'list') {
        for (const madde of (j as Tokens.List).items) gez(madde.tokens);
      }
    }
  };
  gez(new Marked({ gfm: true }).lexer(md));
  return sonuc;
}

// ---- Satır içi uzantılar: ①–⑳ ve "bkz." göndermeleri ----

type IsaretNoJetonu = Tokens.Generic & { type: 'isaret'; raw: string; n: number };
/** Bir göndermenin tek hedefi: `ayirici` önceki hedeften ayıran metin (" ve ", ", "), `metin` bağlantı metni. */
// `konu`: numaranın ardındaki tırnaklı başlık; gönderme o kalın girişli paragrafa gider.
// `capa`: numaraya bitişik `<!-- çapa: ad -->`; gönderme o çapanın bloğuna gider. Görünen metne girmez.
type BkzParcasi = {
  ayirici: string;
  metin: string;
  bolum: string;
  alt: string | null;
  konu: string | null;
  capa: string | null;
};
type BkzJetonu = Tokens.Generic & { type: 'bkz'; raw: string; parcalar: BkzParcasi[] };

const isaretUzantisi: TokenizerExtension = {
  name: 'isaret',
  level: 'inline',
  start(src: string): number | undefined {
    const i = src.search(/[①-⑳]/);
    return i < 0 ? undefined : i;
  },
  tokenizer(src: string): IsaretNoJetonu | undefined {
    const m = /^[①-⑳]/.exec(src);
    if (!m) return undefined;
    return { type: 'isaret', raw: m[0], n: m[0].charCodeAt(0) - 0x2460 + 1 };
  },
};

/**
 * Bir dilin gönderme dilbilgisi. `bas`: ilk hedef (1. grup bölüm, 2. grup alt bölüm, ya da 3. grup bütün bölüm);
 * `devam`: sonraki alt bölüm numarası (1. grup ayırıcı); `yontem`: gönderme sayılmayan izinli biçimler;
 * `aday`: tokenizer'ın baktığı yer (`start`), `zorunlu`: bu yerde gönderme olmalı, tanınmazsa hata.
 */
type GondermeDilbilgisi = {
  aday: RegExp;
  zorunlu: RegExp;
  bas: RegExp;
  devam: RegExp;
  sonrakiNumara: RegExp;
  yontem: RegExp;
  bicim: string;
};

const BKZ_TIRNAK = /^,\s+(?:"([^"]+)"|“([^”]+)”)/u;

const GONDERMELER: Record<KilavuzDili, GondermeDilbilgisi> = {
  // "bkz." ile numara arasında satır sonu da olabilir (Markdown'da yumuşak satır sonu); büyük B de tanınır.
  // Alt bölüm numarası cümle sonu noktasıyla bitebilir ("bkz. 4.2."), ama "4.2.1" ya da "4.21" değil.
  // "bkz. 4.2 ve 4.3", "bkz. 4.2, 4.3": sonraki her alt bölüm numarası da ayrı bir göndermedir. Rakamla devam
  // etmeyen izinli biçimler: düz metin "bkz. yöntem kılavuzu" ve ardından yöntem kılavuzu bağlantısı gelen
  // "bkz. [docs/kilavuz.md](kilavuz.md#…)" ("bkz. Yöntem kılavuzu, §N" olarak dizilir).
  tr: {
    aday: /[Bb]kz\./,
    zorunlu: /^[Bb]kz\./,
    bas: /^[Bb]kz\.\s+(\d+)(?:\.(\d+)(?!\d|\.\d)|\.\s+bölüm(?![\p{L}\p{N}]))/u,
    devam: /^(\s*,\s*|\s+ve\s+)(\d+)\.(\d+)(?!\d|\.\d)/u,
    sonrakiNumara: /^(?:\s*,\s*|\s+ve\s+)\d/u,
    yontem: /^[Bb]kz\.\s+(?:yöntem kılavuzu|\[docs\/kilavuz\.md\]\(kilavuz\.md[#)])/u,
    bicim:
      '"bkz. 4.2", "bkz. 4.2 ve 4.3", "bkz. 2. bölüm", "bkz. 4.4, "…"", "bkz. yöntem kılavuzu" ya da "bkz. [docs/kilavuz.md](kilavuz.md#…)"',
  },
  // İngilizcede "see" sıradan bir sözcüktür: yalnızca ardından rakam, "Section N" ya da yöntem kılavuzu bağlantısı
  // gelen "see" gönderme sayılır. "see 4.2", "see 4.2 and 4.3", "see Section 2", "see 4.4, "…"".
  en: {
    aday: /(?<![\p{L}\p{N}])[Ss]ee\s+(?=\d|[Ss]ection\s+\d)/u,
    zorunlu: /^[Ss]ee\s+(?=\d|[Ss]ection\s+\d)/u,
    bas: /^[Ss]ee\s+(?:(\d+)\.(\d+)(?!\d|\.\d)|[Ss]ection\s+(\d+)(?![\d]|\.\d))/u,
    devam: /^(\s*,\s*|\s+and\s+)(\d+)\.(\d+)(?!\d|\.\d)/u,
    sonrakiNumara: /^(?:\s*,\s*|\s+and\s+)(?:\d|[Ss]ection\s+\d)/u,
    yontem: /^[Ss]ee\s+(?:the method guide|\[docs\/guide\.md\]\(guide\.md[#)])/u,
    bicim: '"see 4.2", "see 4.2 and 4.3", "see Section 2", "see 4.4, "…"" or "see [docs/guide.md](guide.md#…)"',
  },
};

function bkzUzantisi(g: GondermeDilbilgisi): TokenizerExtension {
  return {
    name: 'bkz',
    level: 'inline',
    start(src: string): number | undefined {
      const i = src.search(g.aday);
      return i < 0 ? undefined : i;
    },
    tokenizer(src: string): BkzJetonu | undefined {
      if (!g.zorunlu.test(src) || g.yontem.test(src)) return undefined;
      const m = g.bas.exec(src);
      if (!m) throw new Error(`tanınmayan gönderme: "${src.slice(0, 24)}…" (biçim: ${g.bicim})`);
      const parcalar: BkzParcasi[] = [];
      let uzunluk = 0;
      const ekle = (ham: string, ayirici: string, bolum: string, alt: string | null): void => {
        uzunluk += ham.length;
        const capa = CAPA_YORUMU.exec(src.slice(uzunluk));
        uzunluk += capa?.[0].length ?? 0;
        parcalar.push({ ayirici, metin: ham.slice(ayirici.length), bolum, alt, konu: null, capa: capa?.[1] ?? null });
      };
      ekle(m[0], '', (m[1] ?? m[3]) as string, m[2] ?? null);
      if (m[2] !== undefined) {
        for (let d = g.devam.exec(src.slice(uzunluk)); d; d = g.devam.exec(src.slice(uzunluk))) {
          ekle(d[0], d[1] as string, d[2] as string, d[3] as string);
        }
      }
      const tirnak = BKZ_TIRNAK.exec(src.slice(uzunluk));
      if (tirnak) {
        const son = parcalar.at(-1) as BkzParcasi;
        if (son.capa !== null) throw new Error(`göndermede hem çapa hem tırnaklı başlık olamaz: "${src.slice(0, uzunluk)}…"`);
        son.metin += tirnak[0];
        son.konu = (tirnak[1] ?? tirnak[2]) as string;
        uzunluk += tirnak[0].length;
      }
      // Tanınan biçimin ardından bir numara daha geliyorsa ("bkz. 2. bölüm ve 3. bölüm") sessizce düz
      // metin kalmasın.
      if (g.sonrakiNumara.test(src.slice(uzunluk))) {
        throw new Error(`tanınmayan gönderme: "${src.slice(0, 40)}…" (biçim: ${g.bicim})`);
      }
      return { type: 'bkz', raw: src.slice(0, uzunluk), parcalar };
    },
  };
}

function lexerOlustur(dil: KilavuzDili): Marked {
  return new Marked({ gfm: true, extensions: [...isaretUzantilari(), isaretUzantisi, bkzUzantisi(GONDERMELER[dil])] });
}

// ---- Kaçışlar ----

/** Typst dizgisi: "…" içinde \ ve " kaçar; satır sonları boşluk olur. */
function dizgi(s: string): string {
  return `"${s.replace(/\\/g, '\\\\').replace(/"/g, '\\"').replace(/\r?\n/g, ' ')}"`;
}

/**
 * Rakam ile harf arasındaki düz kesme işareti ("10'dan") tipografik kesme (’, U+2019) olur; Typst'e
 * bırakılsa rakamdan sonra dakika işareti (′) dizerdi.
 */
function rakamKesmesi(s: string): string {
  return s.replace(/(\d)'(?=\p{L})/gu, '$1’');
}

/**
 * Typst biçimlemesinde düz metin: işaret karakterleri ters bölüyle kaçar (`/` de: `//` yorum ve
 * kendiliğinden bağlantı olmasın). Tırnaklar kaçmaz: Typst onları dile göre akıllı tırnağa çevirir
 * (rakamdan sonraki kesme işareti dışında: rakamKesmesi). "bkz."ten sonraki boşluk bölünmez (`~`).
 */
function metinKacis(s: string): string {
  return (
    rakamKesmesi(s)
      .replace(/\r?\n/g, ' ')
      .replace(/[\\#*_`$@<>[\]~=\-+/]/g, '\\$&')
      .replace(/(?<!\p{L})([Bb]kz\.) +/gu, '$1~')
      // İngilizce gönderme: "see 4.2", "see Section 2" bölünmez.
      .replace(/(?<![\p{L}\p{N}])([Ss]ee) +(?=\d|[Ss]ection +\d)/gu, '$1~')
      .replace(/(?<![\p{L}\p{N}])([Ss]ection) +(?=\d)/gu, '$1~')
      // Rakamdan sonraki nokta her yerde kaçar: kalın, eğik ya da bağlantı içeriği "1. adım" ile
      // başlasa da Typst onu numaralı liste sanmaz.
      .replace(/(\d)\./g, '$1\\.')
  );
}

/** Satır başındaki "1." numaralı liste sanılmasın (metinKacis'ten geçmeyen parçalar için de). */
function basKacis(s: string): string {
  return s.replace(/^(\d+)\./, '$1\\.');
}

/** Başlık gibi düz metin isteyen yerler için satır içi jetonların metni. */
function duzMetin(jetonlar: Token[] | undefined): string {
  let s = '';
  for (const j of jetonlar ?? []) {
    switch (j.type) {
      case 'text':
        s += 'tokens' in j && j.tokens ? duzMetin(j.tokens) : (j as Tokens.Text).text;
        break;
      case 'escape':
      case 'codespan':
        s += (j as Tokens.Escape).text;
        break;
      case 'strong':
      case 'em':
      case 'link':
        s += duzMetin((j as Tokens.Strong).tokens);
        break;
      case 'etiket':
      case 'alinti':
        s += (j as IsaretJetonu).metin;
        break;
      case 'isaret':
        s += j.raw;
        break;
      case 'bkz':
        s += (j as BkzJetonu).parcalar.map((p) => p.ayirici + p.metin).join('');
        break;
      default:
        throw new Error(`başlıkta desteklenmeyen öğe (${j.type}): ${j.raw}`);
    }
  }
  return s;
}

// ---- Çevirici ----

type Bolum = { sayi: number | null; gorunen: string | null; sekil: number };
type Yer = { bolum: string | null; alt: string | null };

class Cevirici {
  private readonly lexer: Marked;
  private readonly ayar: DilAyari;
  /** "4" → "4", "9" → "A", "4.2" → "4.2": gönderme anahtarı → şablon etiketi soneki. */
  private readonly hedefler = new Map<string, string>();
  /** "4.4" (ve bütün bölüm için "4") → o bölümde kalın girişle başlayan paragraflar. */
  private readonly konular = new Map<string, { baslik: string; paragraf: Token }[]>();
  /** Başlığıyla gönderilen paragraf → şablon etiketi ("konu-1"). */
  private readonly konuEtiketleri = new Map<Token, string>();
  /** Çapa adı → bulunduğu bölüm ("6") ve alt bölüm ("6.2"). */
  private readonly capalar = new Map<string, Yer>();
  /** Önüne çapa konan blok → çapanın adı; `dizilenCapalar`: çıktıya giren çapalar. */
  private readonly capaBloklari = new Map<Token, string>();
  private readonly dizilenCapalar = new Set<string>();
  private yontemBasliklari: Map<string, YontemBasligi> | undefined;
  private bolum: Bolum | null = null;
  private readonly secenek: Secenek;

  constructor(secenek: Secenek) {
    this.secenek = secenek;
    this.ayar = dilAyari(secenek.dil ?? 'tr');
    this.lexer = lexerOlustur(this.ayar.dil);
  }

  /** `v<sürüm>` etiketindeki yöntem kılavuzunun GitHub adresi (Türkçede docs/kilavuz.md, İngilizcede docs/guide.md). */
  private yontemUrl(): string {
    return `${DEPO_URL}/blob/v${this.secenek.surum}/docs/${this.ayar.yontemDosyasi}`;
  }

  cevir(md: string): string {
    const jetonlar = this.lexer.lexer(md.replace(BASLIK_YORUMU, ''));
    this.capalariAyikla(jetonlar, { bolum: null, alt: null });
    this.hedefleriTopla(jetonlar);
    this.konulariEtiketle(jetonlar);
    this.capalariDenetle(jetonlar);

    let girisBasligi: string | null = null;
    const giris: string[] = [];
    const govde: string[] = [];
    let kisim: Kisim | null = null;
    let numaraliGoruldu = false;
    // Bölüm sonu: bölümün son iki çıktısı düz paragrafsa birlikte `#bolum-sonu` bloğuna girer (kilavuz.typ).
    const duzParagraflar = new Set<number>();
    const bolumuKapat = (): void => {
      const n = govde.length;
      if (n >= 2 && duzParagraflar.has(n - 1) && duzParagraflar.has(n - 2)) {
        govde.splice(n - 2, 2, `#bolum-sonu[\n${govde[n - 2]}\n${govde[n - 1]}]\n`);
      }
      duzParagraflar.clear();
    };

    for (let i = 0; i < jetonlar.length; i++) {
      const j = jetonlar[i] as Token;
      if (j.type === 'heading' && (j as Tokens.Heading).depth === 2) bolumuKapat();
      if (j.type === 'heading') {
        const h = j as Tokens.Heading;
        const metin = duzMetin(h.tokens).trim();
        if (h.depth === 1) {
          if (this.bolum !== null || girisBasligi !== null) throw new Error(`ikinci ya da yersiz # başlık: ${metin}`);
          girisBasligi = metin;
        } else if (h.depth === 2) {
          const m = /^(\d+)\.\s+(.+)$/.exec(metin);
          if (!m) {
            if (numaraliGoruldu) {
              throw new Error(`numarasız ## başlık yalnızca 1. bölümden önce olabilir: ${metin}`);
            }
            this.bolum = { sayi: null, gorunen: null, sekil: 0 };
            govde.push(`#bolum(none, ${dizgi(metin)})\n`);
            continue;
          }
          numaraliGoruldu = true;
          const sayi = Number(m[1]);
          const yeniKisim = this.ayar.kisimlar.find((k) => k.bolumler.includes(sayi));
          if (!yeniKisim) throw new Error(`${sayi}. bölüm hiçbir kısma ait değil: ${metin}`);
          if (yeniKisim !== kisim) {
            kisim = yeniKisim;
            const tanitim = kisim.tanitim === null ? 'none' : dizgi(kisim.tanitim);
            govde.push(`#kisim(${dizgi(kisim.no)}, ${dizgi(kisim.ad)}, ${tanitim})\n`);
          }
          const ek = EKLER[sayi];
          this.bolum = { sayi, gorunen: ek ?? String(sayi), sekil: 0 };
          const adim = this.ayar.adimBasligi.exec(m[2] as string);
          const ad = adim ? (adim[2] as string) : (m[2] as string);
          const no = ek ? dizgi(ek) : String(sayi);
          const ust = adim ? `, ust: ${dizgi(adim[1] as string)}` : '';
          govde.push(`#bolum(${no}, ${dizgi(ad)}${ust})\n`);
        } else if (h.depth === 3) {
          const m = /^(\d+)\.(\d+)\s+(.+)$/.exec(metin);
          if (!m) {
            govde.push(`#sss-grup(${dizgi(metin)})\n`);
            continue;
          }
          if (this.bolum?.sayi !== Number(m[1])) {
            throw new Error(`alt bölüm ${m[1]}.${m[2]} kendi bölümünde değil: ${metin}`);
          }
          govde.push(`#altbolum(${dizgi(`${m[1]}.${m[2]}`)}, ${dizgi(m[3] as string)})\n`);
        } else {
          throw new Error(`desteklenmeyen başlık düzeyi (${h.depth}): ${metin}`);
        }
        continue;
      }

      const hedef = this.bolum === null ? giris : govde;
      if (this.bolum?.gorunen === SSS_BOLUMU && soruMu(j)) {
        let son = i + 1;
        while (son < jetonlar.length && !soruMu(jetonlar[son] as Token) && jetonlar[son]?.type !== 'heading') son++;
        hedef.push(this.soru(j as Tokens.Paragraph, jetonlar.slice(i + 1, son)));
        i = son - 1;
        continue;
      }
      if (this.bolum?.gorunen === SOZLUK_BOLUMU && j.type === 'list' && sozlukMu(j as Tokens.List)) {
        hedef.push(this.sozluk(j as Tokens.List));
        continue;
      }
      const { cikti, atla } = this.blok(jetonlar, i);
      if (cikti !== null) {
        hedef.push(cikti);
        const duz = j.type === 'paragraph' && atla === 0 && !cikti.startsWith('#sekil(') && !cikti.startsWith('#on-cumle[');
        if (duz && hedef === govde && this.bolum?.sayi != null) duzParagraflar.add(govde.length - 1);
      }
      i += atla;
    }
    bolumuKapat();
    for (const ad of this.capalar.keys()) {
      if (!this.dizilenCapalar.has(ad)) {
        throw new Error(`bu öğeye çapa konamaz (paragraf, madde ya da uyarı kutusu olmalı): ${ad}`);
      }
    }

    const surum = dizgi(this.secenek.surum);
    const { yil, ay, gun } = this.secenek.baskiTarihi ?? BASKI_TARIHI;
    if (new Date(Date.UTC(yil, ay - 1, gun)).getUTCMonth() !== ay - 1) {
      throw new Error(`geçersiz baskı tarihi: ${yil}-${ay}-${gun}`);
    }
    const ayYil = `${this.ayar.aylar[ay - 1]} ${yil}`;
    // Türkçe gövde dilini yazmaz (şablonun varsayılanı); öbür diller `dil:` ile söyler (typst-derle.ts okur).
    const dilEki = this.ayar.dil === 'tr' ? '' : `, dil: ${dizgi(this.ayar.typstDili)}`;
    const bas = [
      '#import "/web/kilavuz/sablon/kilavuz.typ": *',
      `#show: kilavuz.with(tarih: datetime(year: ${yil}, month: ${ay}, day: ${gun})${dilEki})`,
      '',
      `#kapak(${surum}, ${dizgi(ayYil)})`,
      `#kunye(${surum}, ${dizgi(ayYil)}, ${dizgi(`${gun} ${ayYil}`)}, ${dizgi(DEPO_URL)}, ${dizgi(this.yontemUrl())}, ${dizgi(this.ayar.lisansCumlesi)})`,
    ];
    // Giriş içindekilerden sonra ilk gövde sayfasını açar; Hızlı başlangıç aynı sayfada sürer.
    bas.push('#icindekiler()');
    if (giris.length > 0) {
      if (girisBasligi === null) throw new Error('ilk bölümden önce metin var ama # başlık yok');
      bas.push(`#giris(${dizgi(girisBasligi)})[\n${giris.join('\n')}]`);
    }
    bas.push('');
    return `${bas.join('\n')}\n${govde.join('\n')}`;
  }

  /**
   * Kendi satırındaki çapa yorumlarını jetonlardan çıkarıp hemen ardındaki bloğa bağlar (maddelerin
   * içinde de); sonraki adımlar yorumu hiç görmez. `yer`: geçilen başlıklara göre bulunulan bölüm.
   */
  private capalariAyikla(jetonlar: Token[], yer: Yer): void {
    for (let i = 0; i < jetonlar.length; i++) {
      const j = jetonlar[i] as Token;
      if (j.type === 'list') {
        for (const madde of (j as Tokens.List).items) this.capalariAyikla(madde.tokens, yer);
      } else if (j.type === 'heading') {
        const h = j as Tokens.Heading;
        const no = /^(\d+(?:\.\d+)?)\.?\s/.exec(duzMetin(h.tokens).trim())?.[1] ?? null;
        if (h.depth === 2) Object.assign(yer, { bolum: no, alt: null });
        else if (h.depth === 3) yer.alt = no;
      } else if (j.type === 'html') {
        const m = CAPA_YORUMU.exec(j.raw);
        if (!m || j.raw.trim() !== m[0]) continue;
        const ad = m[1] as string;
        const hedef = sonrakiBlok(jetonlar, i);
        if (!hedef || hedef.type === 'heading' || hedef.type === 'html') {
          throw new Error(`çapanın ardından paragraf, madde ya da uyarı kutusu gelmeli: ${ad}`);
        }
        if (this.capalar.has(ad)) throw new Error(`çapa iki kez tanımlı: ${ad}`);
        this.capalar.set(ad, { ...yer });
        this.capaBloklari.set(hedef, ad);
        jetonlar.splice(i--, 1);
      }
    }
  }

  /** Çapalı her gönderme, adı geçen bölümdeki bir çapaya gitmeli; her çapaya en az bir gönderme olmalı. */
  private capalariDenetle(jetonlar: Token[]): void {
    const kullanilan = new Set<string>();
    this.lexer.walkTokens(jetonlar, (j) => {
      if (j.type !== 'bkz') return;
      for (const p of (j as BkzJetonu).parcalar) {
        if (p.capa === null) continue;
        const yer = this.capalar.get(p.capa);
        if (!yer) throw new Error(`gönderilen çapa tanımlı değil: ${p.capa} ("${j.raw}")`);
        const anahtar = bkzAnahtari(p);
        if ((p.alt === null ? yer.bolum : yer.alt) !== anahtar) {
          const ad = p.alt === null ? `${p.bolum}. bölüm` : anahtar;
          throw new Error(`gönderilen çapa ${ad} içinde değil (yeri: ${yer.alt ?? yer.bolum ?? 'giriş'}): ${p.capa}`);
        }
        kullanilan.add(p.capa);
      }
    });
    const bos = [...this.capalar.keys()].filter((ad) => !kullanilan.has(ad));
    if (bos.length > 0) throw new Error(`kullanılmayan çapa: ${bos.join(', ')}`);
  }

  /** Gönderilebilecek bölüm ve alt bölüm numaraları ile bunlardaki kalın girişli paragraflar. */
  private hedefleriTopla(jetonlar: Token[]): void {
    let bolum: number | null = null;
    let alt: string | null = null;
    for (const j of jetonlar) {
      if (soruMu(j) && bolum !== null) {
        const baslik = konuBasligi(duzMetin(((j as Tokens.Paragraph).tokens[0] as Tokens.Strong).tokens));
        for (const anahtar of [String(bolum), alt]) {
          if (anahtar === null) continue;
          this.konular.set(anahtar, [...(this.konular.get(anahtar) ?? []), { baslik, paragraf: j }]);
        }
      }
      if (j.type !== 'heading') continue;
      alt = null;
      const h = j as Tokens.Heading;
      const metin = duzMetin(h.tokens).trim();
      if (h.depth === 2) {
        const m = /^(\d+)\.\s/.exec(metin);
        bolum = m ? Number(m[1]) : null;
        if (m) this.hedefler.set(m[1] as string, EKLER[Number(m[1])] ?? (m[1] as string));
      } else if (h.depth === 3) {
        const m = /^(\d+\.\d+)\s/.exec(metin);
        if (m && bolum !== null) {
          alt = m[1] as string;
          this.hedefler.set(alt, alt);
        }
      }
    }
  }

  /** Başlığıyla gönderilen ("bkz. 4.4, "…"") her paragrafa bir etiket verir. */
  private konulariEtiketle(jetonlar: Token[]): void {
    this.lexer.walkTokens(jetonlar, (j) => {
      if (j.type !== 'bkz') return;
      for (const p of (j as BkzJetonu).parcalar) {
        if (p.konu === null || !this.hedefler.has(bkzAnahtari(p))) continue;
        const paragraf = this.konuParagrafi(p, j.raw);
        if (!this.konuEtiketleri.has(paragraf)) {
          this.konuEtiketleri.set(paragraf, `konu-${this.konuEtiketleri.size + 1}`);
        }
      }
    });
  }

  /** Göndermenin bölümünde kalın girişi `konu` olan tek paragraf; yoksa ya da birden çoksa hata verir. */
  private konuParagrafi(p: BkzParcasi, ham: string): Token {
    const konu = konuBasligi(p.konu as string);
    const uyan = (this.konular.get(bkzAnahtari(p)) ?? []).filter((k) => k.baslik === konu);
    if (uyan.length !== 1) {
      throw new Error(
        `gönderilen başlık ${uyan.length === 0 ? 'yok' : 'birden çok'}: "${ham}" ` +
          `(${bkzAnahtari(p)} içinde kalın "${konu}" ile başlayan paragraf sayısı: ${uyan.length})`,
      );
    }
    return (uyan[0] as { paragraf: Token }).paragraf;
  }

  /** Başlığıyla ya da çapayla gönderilen bloğun başına konan görünmez hedef; diğerlerinde boş. */
  private konuIsareti(j: Token): string {
    const etiketler: string[] = [];
    const konu = this.konuEtiketleri.get(j);
    if (konu !== undefined) etiketler.push(konu);
    const capa = this.capaBloklari.get(j);
    if (capa !== undefined) {
      this.dizilenCapalar.add(capa);
      etiketler.push(`capa-${capa}`);
    }
    return etiketler.map((e) => `#konu(${dizgi(e)});`).join('');
  }

  // ---- Bloklar ----

  /** Bir blok ve (görsel notu gibi) tükettiği sonraki jetonlar. Her çıktı "\n" ile biter. */
  private blok(jetonlar: Token[], i: number): { cikti: string | null; atla: number } {
    const j = jetonlar[i] as Token;
    switch (j.type) {
      case 'space':
      case 'def':
        return { cikti: null, atla: 0 };
      case 'paragraph': {
        const p = j as Tokens.Paragraph;
        const gorsel = tekGorsel(p);
        if (gorsel) return this.sekil(gorsel, jetonlar, i);
        const metin = this.konuIsareti(p) + basKacis(this.satirIci(p.tokens));
        // Hemen ardından görsel gelen paragraf şekle `giris` olarak verilir: gerçek dizgide en çok iki
        // satır tutuyorsa şablon onu görselle bölünmez bir blok yapar (sekil, kilavuz.typ).
        const s = sonrakiIndis(jetonlar, i);
        const sonrakiGorsel = gorselMi(jetonlar[s]);
        if (sonrakiGorsel) {
          const { cikti, atla } = this.sekil(sonrakiGorsel, jetonlar, s, { metin, ikiNokta: onCumleMi(p, jetonlar, i) });
          return { cikti, atla: s + atla - i };
        }
        // "…:" ile biten ve ardından liste ya da şekil gelen paragraf sayfa sonunda tek kalmasın.
        if (onCumleMi(p, jetonlar, i)) return { cikti: `#on-cumle[${metin}]\n`, atla: 0 };
        return { cikti: `${metin}\n`, atla: 0 };
      }
      case 'text': {
        const t = j as Tokens.Text;
        const metin = basKacis(t.tokens ? this.satirIci(t.tokens) : metinKacis(t.text));
        return { cikti: `${this.konuIsareti(t)}${metin}\n`, atla: 0 };
      }
      case 'list':
        return { cikti: this.liste(j as Tokens.List), atla: 0 };
      case 'blockquote':
        return { cikti: this.alinti(j as Tokens.Blockquote), atla: 0 };
      case 'table':
        return { cikti: this.tablo(j as Tokens.Table), atla: 0 };
      case 'code':
        throw new Error(`kod bloğu desteklenmez: ${j.raw.slice(0, 60)}`);
      case 'html':
        // Kendi satırındaki sayfa sonu yorumu (md.ts); başka HTML ve yorumlar desteklenmez.
        if (j.raw.trim() === SAYFA_SONU_YORUMU) return { cikti: '#pagebreak(weak: true)\n', atla: 0 };
        throw new Error(`desteklenmeyen Markdown öğesi (${j.type}): ${j.raw.slice(0, 60)}`);
      default:
        throw new Error(`desteklenmeyen Markdown öğesi (${j.type}): ${j.raw.slice(0, 60)}`);
    }
  }

  private bloklar(jetonlar: Token[]): string {
    const parcalar: string[] = [];
    for (let i = 0; i < jetonlar.length; i++) {
      const { cikti, atla } = this.blok(jetonlar, i);
      if (cikti !== null) parcalar.push(cikti);
      i += atla;
    }
    return parcalar.join('\n');
  }

  /** `i`: görselin jetonu; `giris`: görselden hemen önceki paragraf (varsa). `atla` görselden sayılır. */
  private sekil(
    g: Tokens.Image,
    jetonlar: Token[],
    i: number,
    giris?: { metin: string; ikiNokta: boolean },
  ): { cikti: string; atla: number } {
    if (!g.title || g.title.trim() === '') throw new Error(`görsel başlığı (alt yazı) yok: ${g.href}`);
    if (!this.bolum || this.bolum.gorunen === null) throw new Error(`numaralı bölüm dışında görsel: ${g.href}`);
    const mutlak = path.resolve(this.secenek.docsDizini, decodeURI(g.href));
    const goreli = path.relative(this.secenek.depoKoku, mutlak);
    if (goreli.startsWith('..') || path.isAbsolute(goreli)) throw new Error(`görsel depo dışında: ${g.href}`);
    this.bolum.sekil += 1;
    const no = `${this.bolum.gorunen}.${this.bolum.sekil}`;

    // Hemen ardından gelen "değiştirilmiş kopya" notu şekil etiketine dönüşür.
    let atla = 0;
    let k = i + 1;
    while (jetonlar[k]?.type === 'space') k++;
    const sonraki = jetonlar[k];
    let degistirilmis = false;
    if (sonraki?.type === 'paragraph') {
      const icerik = (sonraki as Tokens.Paragraph).tokens;
      if (icerik.length === 1 && icerik[0]?.type === 'em' && (icerik[0] as Tokens.Em).text.trim() === this.ayar.varyantNotu) {
        degistirilmis = true;
        atla = k - i;
      }
    }
    // Şeklin hemen ardından gelen işaret açıklamaları (① … paragrafları, işaretli maddeler ve "…:"
    // paragrafının listesi) şekille bir birim olur: şekil sonraki sayfaya kayarsa onlar da kayar.
    const aciklama: string[] = [];
    for (let k = i + atla; ; ) {
      const s = sonrakiIndis(jetonlar, k);
      const sonrakiJeton = jetonlar[s];
      const onceki = jetonlar[k];
      const listeOnCumleden =
        aciklama.length > 0 && sonrakiJeton?.type === 'list' && onceki?.type === 'paragraph' &&
        (onceki as Tokens.Paragraph).text.trimEnd().endsWith(':');
      if (!sonrakiJeton || !(isaretAciklamasiMi(sonrakiJeton) || listeOnCumleden)) break;
      // Ardından yeni bir görsel gelen paragraf o görselin girişidir.
      if (sonrakiJeton.type === 'paragraph' && gorselMi(sonrakiBlok(jetonlar, s))) break;
      const { cikti, atla: ic } = this.blok(jetonlar, s);
      if (cikti !== null) aciklama.push(cikti);
      k = s + ic;
      atla = k - i;
    }

    const yol = `/${goreli.split(path.sep).join('/')}`;
    const ekler = [`genis: ${sekilGenisi(path.basename(mutlak), pngGenisligi(mutlak), this.ayar.dil)}`];
    if (degistirilmis) ekler.push('degistirilmis: true');
    ekler.push(`alt-metni: ${dizgi(g.text)}`);
    if (giris) ekler.push(`giris: [${giris.metin}]`);
    if (giris?.ikiNokta) ekler.push('iki-nokta: true');
    if (aciklama.length > 0) ekler.push(`aciklama: [\n${aciklama.join('\n')}]`);
    return { cikti: `#sekil(${dizgi(yol)}, ${dizgi(no)}, ${dizgi(g.title)}, ${ekler.join(', ')})\n`, atla };
  }

  private liste(l: Tokens.List): string {
    if (l.items.some((m) => m.task)) {
      throw new Error(`görev maddesi ("- [ ]") yalnızca kontrol listesinde (uyarı türü olmayan alıntıda) olabilir: ${l.raw.trim().slice(0, 60)}`);
    }
    const maddeler = l.items.map((m) => {
      const n = isaretiAyikla(m.tokens);
      return { n, icerik: this.maddeIcerigi(m.tokens) };
    });
    if (!l.ordered && maddeler.some((m) => m.n !== null)) {
      // Maddeler tek bir liste bloğunda: ardından gelen paragrafın üstünde paragraf aralığı olur (isaretli-liste).
      const ic = maddeler
        .map((m) => (m.n === null ? `#madde[${m.icerik}]\n` : `#isaretli-madde(${m.n})[${m.icerik}]\n`))
        .join('');
      return `#isaretli-liste[\n${ic}]\n`;
    }
    const ogeler = maddeler.map((m) => `[${m.n === null ? m.icerik : `#isaret(${m.n}); ${m.icerik}`}]`).join(', ');
    if (l.ordered) {
      const bas = typeof l.start === 'number' ? l.start : 1;
      return `#enum(tight: ${!l.loose}, start: ${bas}, ${ogeler})\n`;
    }
    return `#list(tight: ${!l.loose}, ${ogeler})\n`;
  }

  private maddeIcerigi(jetonlar: Token[]): string {
    const ilk = jetonlar[0];
    if (jetonlar.length === 1 && ilk?.type === 'text') {
      const t = ilk as Tokens.Text;
      return this.konuIsareti(t) + basKacis(t.tokens ? this.satirIci(t.tokens) : metinKacis(t.text));
    }
    return this.bloklar(jetonlar);
  }

  private alinti(b: Tokens.Blockquote): string {
    const m = /^\[!([A-Za-z]+)\][ \t]*(?:\r?\n|$)/.exec(b.text);
    const isaret = this.konuIsareti(b);
    if (!m) {
      if (b.tokens.some((t) => t.type === 'list' && (t as Tokens.List).items.some((i) => i.task))) {
        return this.kontrolListesi([...b.tokens], isaret);
      }
      return `#quote(block: true)[${isaret}${this.bloklar(b.tokens)}]\n`;
    }
    const tur = KUTU_TURLERI[(m[1] as string).toUpperCase()];
    if (!tur) throw new Error(`bilinmeyen uyarı türü [!${m[1]}] (NOTE, TIP, IMPORTANT, WARNING)`);
    const ic = this.lexer.lexer(b.text.slice(m[0].length));
    const baslik = this.kutuBasligi(ic);
    return `#kutu(${dizgi(tur)}${baslik})[${isaret}${this.bloklar(ic)}]\n`;
  }

  /** Kutunun ilk bloğu tamamen kalın bir paragrafsa onu jetonlardan çıkarır ve `, baslik: […]` döndürür. */
  private kutuBasligi(ic: Token[]): string {
    const ilk = ic.find((t) => t.type !== 'space');
    if (ilk?.type !== 'paragraph') return '';
    const dolu = (ilk as Tokens.Paragraph).tokens.filter((t) => !(t.type === 'text' && t.raw.trim() === ''));
    if (dolu.length !== 1 || dolu[0]?.type !== 'strong') return '';
    ic.splice(ic.indexOf(ilk), 1);
    return `, baslik: [${basKacis(this.satirIci((dolu[0] as Tokens.Strong).tokens))}]`;
  }

  /**
   * Kontrol listesi: uyarı türü olmayan alıntıda (isteğe bağlı kalın başlık ve) yalnızca işaretsiz görev
   * maddeleri ("- [ ] …"). GitHub'da işaretlenebilir kutucuklarla görünür; PDF'te "KONTROL LİSTESİ" kutusu olur,
   * her madde basılı bir kutucukla başlar. Başka bir blok ya da işaretli madde ("- [x]") hata verir.
   */
  private kontrolListesi(ic: Token[], isaret: string): string {
    const baslik = this.kutuBasligi(ic);
    const bloklar = ic.filter((t) => t.type !== 'space');
    const liste = bloklar[0] as Tokens.List | undefined;
    if (bloklar.length !== 1 || liste?.type !== 'list' || liste.ordered || !liste.items.every((i) => i.task)) {
      throw new Error('kontrol listesi: alıntıda kalın başlıktan sonra yalnızca görev maddeli ("- [ ]") tek bir liste olmalı');
    }
    const maddeler = liste.items.map((madde) => {
      if (madde.checked) throw new Error(`kontrol listesi: madde işaretli olmamalı ("- [ ]"): ${madde.raw.trim().slice(0, 60)}`);
      const icerik = madde.tokens.filter((t) => t.type !== 'checkbox');
      return `#kontrol-maddesi[${this.maddeIcerigi(icerik)}]\n`;
    });
    return `#kutu("kontrol"${baslik})[${isaret}${maddeler.join('')}]\n`;
  }

  private tablo(t: Tokens.Table): string {
    const genislikler = t.header.map((_, i) => (i === 0 ? 'auto' : '1fr'));
    const kolon = genislikler.length === 1 ? '(1fr,)' : `(${genislikler.join(', ')})`;
    const hucre = (h: Tokens.TableCell): string => `[${basKacis(this.satirIci(h.tokens))}]`;
    const basliklar = t.header.length === 1 ? `(${hucre(t.header[0] as Tokens.TableCell)},)` : `(${t.header.map(hucre).join(', ')})`;
    const hucreler = t.rows.flat().map(hucre);
    return `#tablo(${kolon}, ${basliklar}, ${hucreler.join(', ')})\n`;
  }

  private soru(p: Tokens.Paragraph, sonrakiler: Token[]): string {
    const [kalin, ...kalan] = p.tokens;
    const soru = this.konuIsareti(p) + basKacis(this.satirIci((kalin as Tokens.Strong).tokens));
    const ilkCevap = basKacis(this.satirIci(solBosluguAt(kalan)));
    const cevap = [ilkCevap === '' ? null : `${ilkCevap}\n`, this.bloklar(sonrakiler) || null]
      .filter((s): s is string => s !== null)
      .join('\n');
    return `#soru[${soru}][${cevap}]\n`;
  }

  private sozluk(l: Tokens.List): string {
    const satirlar = l.items.map((m) => {
      // sozluk() her terime tek bir tanım satırı ayırır; ikinci paragraf ya da iç liste kaybolmasın.
      const bloklar = m.tokens.filter((t) => t.type !== 'space');
      if (bloklar.length > 1) {
        throw new Error(`sözlük maddesinde tek paragraf olmalı (ikinci blok kaybolurdu): ${m.raw.trim().slice(0, 60)}`);
      }
      const ic = satirIciJetonlari(m.tokens) as Token[];
      const [kalin, ...kalan] = ic;
      const terim = duzMetin((kalin as Tokens.Strong).tokens).replace(/:\s*$/, '');
      const tanim = solBosluguAt(kalan);
      const ilk = tanim[0];
      let metin: string;
      if (ilk?.type === 'text' && !('tokens' in ilk && ilk.tokens) && (ilk as Tokens.Text).text.length > 0) {
        // Kesme, ilk harf ayrılmadan çevrilir ("5'ten": rakam ile kesme ayrı parçalara düşer).
        const [harf = '', ...geri] = Array.from(rakamKesmesi((ilk as Tokens.Text).text));
        metin = `#ilk-buyuk(${dizgi(harf)});${metinKacis(geri.join(''))}${this.satirIci(tanim.slice(1))}`;
      } else {
        metin = basKacis(this.satirIci(tanim));
      }
      return `  (${dizgi(terim)}, [${metin}]),`;
    });
    return `#sozluk((\n${satirlar.join('\n')}\n))\n`;
  }

  // ---- Satır içi ----

  private satirIci(jetonlar: Token[]): string {
    let s = '';
    for (const j of jetonlar) {
      switch (j.type) {
        case 'text': {
          const t = j as Tokens.Text;
          s += t.tokens ? this.satirIci(t.tokens) : metinKacis(t.text);
          break;
        }
        case 'escape':
          s += metinKacis((j as Tokens.Escape).text);
          break;
        case 'strong':
          s += `#strong[${this.satirIci((j as Tokens.Strong).tokens)}];`;
          break;
        case 'em':
          s += `#emph[${this.satirIci((j as Tokens.Em).tokens)}];`;
          break;
        case 'del':
          s += `#strike[${this.satirIci((j as Tokens.Del).tokens)}];`;
          break;
        case 'codespan':
          s += `#kod(${dizgi((j as Tokens.Codespan).text)});`;
          break;
        case 'br':
          s += '#linebreak();';
          break;
        case 'link':
          s += this.baglanti(j as Tokens.Link);
          break;
        case 'etiket':
          s += `#etiket(${dizgi((j as IsaretJetonu).metin)});`;
          break;
        case 'alinti':
          s += `#ileti(${dizgi((j as IsaretJetonu).metin)});`;
          break;
        case 'isaret':
          s += `#isaret(${(j as IsaretNoJetonu).n});`;
          break;
        case 'bkz':
          s += this.bkz(j as BkzJetonu);
          break;
        case 'image':
          throw new Error(`görsel kendi paragrafında olmalı: ${j.raw}`);
        default:
          throw new Error(`desteklenmeyen satır içi öğe (${j.type}): ${j.raw.slice(0, 60)}`);
      }
    }
    return s;
  }

  /** Her hedef ayrı bağlantı olur ("bkz. 4.2 ve 4.3" → iki bağlantı); aradaki metin aynen kalır. */
  private bkz(j: BkzJetonu): string {
    return j.parcalar
      .map((p) => {
        const anahtar = bkzAnahtari(p);
        const hedef = this.hedefler.get(anahtar);
        if (hedef === undefined) {
          const ad = p.alt === null ? `${p.bolum}. bölüm` : anahtar;
          throw new Error(`gönderilen bölüm yok: "${j.raw}" (${ad} kılavuzda bulunamadı)`);
        }
        let etiket = `bolum-${hedef}`;
        if (p.capa !== null) etiket = `capa-${p.capa}`;
        else if (p.konu !== null) etiket = this.konuEtiketleri.get(this.konuParagrafi(p, j.raw)) as string;
        // Metin aynı kalır; tırnaklar Typst'te akıllı tırnağa döner, şablon ", s. N" ekler. "bkz. N" ve
        // "N. bölüm" satır sonunda bölünmez; tırnaklı uzun başlık bölünebilir.
        const metin = metinKacis(p.metin).replace(/^((?:[Bb]kz\.~)?\d+\\\.) +(?=bölüm)/u, '$1~');
        return `${metinKacis(p.ayirici)}#bkz(label(${dizgi(etiket)}))[${metin}];`;
      })
      .join('');
  }

  private baglanti(l: Tokens.Link): string {
    const dosya = this.ayar.yontemDosyasi;
    const yontem = l.href.startsWith(dosya) ? /^[^#]+(?:#(.+))?$/.exec(l.href) : null;
    const temel = this.yontemUrl();
    if (yontem && l.href.split('#')[0] !== dosya) throw new Error(`tanınmayan bağlantı: ${l.raw}`);
    if (yontem) {
      // Bağlantı metni yerine "Yöntem kılavuzu, §N" yazılır; başka bir metin sessizce kaybolmasın.
      const metin = duzMetin(l.tokens);
      if (metin !== `docs/${dosya}`) {
        throw new Error(`yöntem kılavuzu bağlantısı "[docs/${dosya}](${dosya}#<çapa>)" biçiminde olmalı: ${l.raw}`);
      }
    }
    if (yontem) {
      if (yontem[1] === undefined) return `#yontem(none, ${dizgi(temel)});`;
      const capa = decodeURIComponent(yontem[1]);
      const baslik = this.yontemBaslik().get(capa);
      if (!baslik) {
        throw new Error(`yöntem kılavuzu çapası v${this.secenek.surum}:docs/${dosya} başlıklarında yok: #${capa}`);
      }
      const numara = baslik.numara === null ? 'none' : dizgi(baslik.numara);
      return `#yontem(${numara}, ${dizgi(`${temel}#${encodeURIComponent(capa)}`)});`;
    }
    if (l.href.startsWith('#')) throw new Error(`belge içi çapa bağlantısı desteklenmez: ${l.raw}`);
    return `#link(${dizgi(baglantiHedefi(l.href, this.secenek.surum))})[${this.satirIci(l.tokens)}];`;
  }

  private yontemBaslik(): Map<string, YontemBasligi> {
    if (!this.yontemBasliklari) {
      this.yontemBasliklari = kilavuzBasliklari(
        yontemKilavuzu(this.secenek.depoKoku, this.secenek.surum, this.secenek.uyar, this.ayar.yontemDosyasi),
      );
    }
    return this.yontemBasliklari;
  }
}

// ---- Yardımcılar ----

/**
 * `v<surum>` etiketindeki docs/kilavuz.md (İngilizce kılavuzda `dosya` = guide.md; etiket kuralı: etiket.ts). Etiket
 * bu kopyada yoksa ve `surum` web/package.json sürümünün `-dev`'siz hâline eşitse (yayım adayı) çalışma ağacındaki
 * dosya okunur ve `uyar` ile bir uyarı satırı yazılır. Öteki durumlarda etiketi ve onu getiren komutu yazan bir
 * hata verir.
 */
export function yontemKilavuzu(
  depoKoku: string,
  surum: string,
  uyar: (satir: string) => void = (s) => console.warn(`uyarı: ${s}`),
  dosya = 'kilavuz.md',
): string {
  const etiket = `v${surum}`;
  const etiketVar =
    spawnSync('git', ['-C', depoKoku, 'rev-parse', '-q', '--verify', `refs/tags/${etiket}`], { stdio: 'ignore' })
      .status === 0;
  const karar = etiketKarari(etiketVar, surum, paketSurumu(depoKoku));
  if (karar === 'calisma-agaci') {
    uyar(calismaAgaciUyarisi(surum).replace('docs/kilavuz.md', `docs/${dosya}`));
    return readFileSync(path.join(depoKoku, 'docs', dosya), 'utf8');
  }
  if (karar === 'dus') {
    throw new Error(
      `${dusmeIletisi(surum, paketSurumu(depoKoku))} Etiketi getirin: ` +
        `git fetch --no-tags origin "refs/tags/${etiket}:refs/tags/${etiket}"`,
    );
  }
  try {
    return execFileSync('git', ['-C', depoKoku, 'show', `${etiket}:docs/${dosya}`], {
      encoding: 'utf8',
      stdio: ['ignore', 'pipe', 'pipe'],
    });
  } catch (hata: unknown) {
    const ayrinti = String((hata as { stderr?: unknown }).stderr || (hata as Error).message).trim();
    throw new Error(
      `${etiket} etiketindeki docs/${dosya} okunamadı; ${etiket} etiketi bu kopyada olmayabilir. ` +
        `Etiketi getirin: git fetch --no-tags origin "refs/tags/${etiket}:refs/tags/${etiket}" (git: ${ayrinti})`,
    );
  }
}

/** Göndermenin hedef anahtarı: "4.4" ya da bütün bölüm için "4". */
function bkzAnahtari(p: BkzParcasi): string {
  return p.alt === null ? p.bolum : `${p.bolum}.${p.alt}`;
}

/** Karşılaştırılan konu başlığı: boşluklar teke iner, sondaki nokta atılır. */
function konuBasligi(s: string): string {
  return s.replace(/\s+/g, ' ').trim().replace(/\.$/, '');
}

function tekGorsel(p: Tokens.Paragraph): Tokens.Image | undefined {
  const dolu = p.tokens.filter((t) => !(t.type === 'text' && t.raw.trim() === ''));
  return dolu.length === 1 && dolu[0]?.type === 'image' ? (dolu[0] as Tokens.Image) : undefined;
}

/** Jeton tek görselli bir paragrafsa görseli. */
function gorselMi(j: Token | undefined): Tokens.Image | undefined {
  return j?.type === 'paragraph' ? tekGorsel(j as Tokens.Paragraph) : undefined;
}

/** Bir madde ya da paragrafın satır içi jetonları (sıkı listede `text`, gevşekte `paragraph`). */
function satirIciJetonlari(jetonlar: Token[]): Token[] | undefined {
  const ilk = jetonlar[0];
  if (ilk?.type === 'text' || ilk?.type === 'paragraph') return (ilk as Tokens.Text).tokens;
  return undefined;
}

/** Madde ①–⑳ ile başlıyorsa işareti jetonlardan çıkarır (sonraki boşluk da gider) ve numarasını verir. */
function isaretiAyikla(jetonlar: Token[]): number | null {
  const ic = satirIciJetonlari(jetonlar);
  const ilk = ic?.[0];
  if (!ic || ilk?.type !== 'isaret') return null;
  ic.shift();
  const yeni = solBosluguAt(ic);
  ic.splice(0, ic.length, ...yeni);
  return (ilk as IsaretNoJetonu).n;
}

function solBosluguAt(jetonlar: Token[]): Token[] {
  const [ilk, ...kalan] = jetonlar;
  if (ilk?.type !== 'text' || ('tokens' in ilk && ilk.tokens)) return jetonlar;
  const metin = (ilk as Tokens.Text).text.replace(/^\s+/, '');
  return metin === '' ? kalan : [{ ...ilk, text: metin, raw: metin } as Token, ...kalan];
}

/** Boşluk jetonlarını atlayarak `i`'den sonraki ilk jetonun indisi. */
function sonrakiIndis(jetonlar: Token[], i: number): number {
  let k = i + 1;
  while (jetonlar[k]?.type === 'space') k++;
  return k;
}

function sonrakiBlok(jetonlar: Token[], i: number): Token | undefined {
  return jetonlar[sonrakiIndis(jetonlar, i)];
}

/** ① ile başlayan paragraf ya da en az bir maddesi ① ile başlayan madde işaretli liste. */
function isaretAciklamasiMi(j: Token): boolean {
  const ilkIsaret = (jetonlar: Token[] | undefined): boolean =>
    (jetonlar ?? []).find((t) => !(t.type === 'text' && t.raw.trim() === ''))?.type === 'isaret';
  if (j.type === 'paragraph') return ilkIsaret((j as Tokens.Paragraph).tokens);
  if (j.type === 'list' && !(j as Tokens.List).ordered) {
    return (j as Tokens.List).items.some((m) => ilkIsaret(satirIciJetonlari(m.tokens)));
  }
  return false;
}

/** İki noktayla biten paragraf ve hemen ardından liste ya da (tek görselli paragraf) şekil. */
function onCumleMi(p: Tokens.Paragraph, jetonlar: Token[], i: number): boolean {
  if (!p.text.trimEnd().endsWith(':')) return false;
  const sonraki = sonrakiBlok(jetonlar, i);
  return sonraki?.type === 'list' || gorselMi(sonraki) !== undefined;
}

/** Kalın girişle başlayan paragraf (SSS sorusu ya da "**Konu.** …"). */
function soruMu(j: Token): boolean {
  return j.type === 'paragraph' && (j as Tokens.Paragraph).tokens[0]?.type === 'strong';
}

function sozlukMu(l: Tokens.List): boolean {
  return (
    !l.ordered &&
    l.items.every((m) => {
      const ic = satirIciJetonlari(m.tokens);
      const ilk = ic?.[0];
      return ilk?.type === 'strong' && /:\s*$/.test(duzMetin((ilk as Tokens.Strong).tokens));
    })
  );
}

function pngGenisligi(yol: string): number {
  const b = readFileSync(yol);
  if (b.length < 24 || b.toString('latin1', 1, 4) !== 'PNG') throw new Error(`görsel PNG değil: ${yol}`);
  return b.readUInt32BE(16);
}

/**
 * Kılavuz Markdown'unu şablonu kullanan bir Typst belgesine çevirir: içe aktarma ve `#show: kilavuz`,
 * kapak, künye, içindekiler, giriş (ilk bölümden önceki metin) ve aynı sayfada hızlı başlangıç
 * (1. bölümden önceki numarasız ##), kısımlar ve bölümler.
 */
export function mdTypst(md: string, secenek: Secenek): string {
  return new Cevirici(secenek).cevir(md);
}
