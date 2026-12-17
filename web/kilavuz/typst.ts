// Kılavuz Markdown'unu (docs/kullanim-kilavuzu.md) Typst kaynağına çeviren saf modül. Çıktı
// web/kilavuz/sablon/kilavuz.typ şablonunun işlevlerini çağırır; metin değişmez, yalnızca dizilir.
// Tanınmayan yapı (gönderme, başlık düzeyi, uyarı türü, başlıksız görsel…) sessizce geçmez: hata verir.
import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { Marked, type Token, type Tokens, type TokenizerExtension } from 'marked';
import { BASLIK_YORUMU, baglantiHedefi, isaretUzantilari, type IsaretJetonu } from './md.ts';

export type Secenek = { docsDizini: string; surum: string; depoKoku: string };
export type YontemBasligi = { numara: string | null; metin: string };

const DEPO_URL = 'https://github.com/kubilayerislik/equiset';
/** Kapak ve künyedeki tarih (şablondaki `set document(date: 2026-12-16)` ile aynı ay). */
const TARIH = 'Aralık 2026';
const VARYANT_NOTU = 'Örnek dosyanın bu durumu göstermek için değiştirilmiş bir kopyası.';
/** Bu piksel genişliğinden dar görseller (tek satırlık görüntüler) dar şekil olur. */
const GENIS_ESIGI = 1400;
/**
 * Baskı genişliği (metin genişliğinin yüzdesi) elle seçilen görseller. Gelişmiş bölümü: 5.1 ile
 * ardından gelen kontrol listesinin aynı sayfaya sığdığı en büyük genişlik.
 */
const SEKIL_ORANLARI = new Map([['gruplar-gelismis.png', 52]]);

type Kisim = { no: string; ad: string; tanitim: string | null; bolumler: number[] };
const KISIMLAR: Kisim[] = [
  { no: 'I', ad: 'Başlarken', tanitim: "Equiset'in ne yaptığı ve katılımcı listenizin nasıl hazırlanacağı.", bolumler: [1, 2] },
  { no: 'II', ad: 'Adım adım', tanitim: 'Dosyayı seçmekten sonucu okumaya kadar programın beş ekranı.', bolumler: [3, 4, 5, 6] },
  {
    no: 'III',
    ad: 'Sonuçlar ve sonrası',
    tanitim: 'Excel çıktısını okumak, atamayı yeniden üretmek ve ayarları yeniden kullanmak.',
    bolumler: [7, 8],
  },
  { no: 'Ek', ad: 'Ekler', tanitim: null, bolumler: [9, 10] },
];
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
type BkzParcasi = { ayirici: string; metin: string; bolum: string; alt: string | null; konu: string | null };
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

// "bkz." ile numara arasında satır sonu da olabilir (Markdown'da yumuşak satır sonu); büyük B de tanınır.
// Alt bölüm numarası cümle sonu noktasıyla bitebilir ("bkz. 4.2."), ama "4.2.1" ya da "4.21" değil.
const BKZ_BAS = /^[Bb]kz\.\s+(\d+)(?:\.(\d+)(?!\d|\.\d)|\.\s+bölüm(?![\p{L}\p{N}]))/u;
/** "bkz. 4.2 ve 4.3", "bkz. 4.2, 4.3": sonraki her alt bölüm numarası da ayrı bir göndermedir. */
const BKZ_DEVAM = /^(\s*,\s*|\s+ve\s+)(\d+)\.(\d+)(?!\d|\.\d)/u;
const BKZ_TIRNAK = /^,\s+(?:"([^"]+)"|“([^”]+)”)/u;
/**
 * Rakamla devam etmeyen izinli biçimler: düz metin "bkz. yöntem kılavuzu" ve ardından yöntem kılavuzu
 * bağlantısı gelen "bkz. [docs/kilavuz.md](kilavuz.md#…)" ("bkz. Yöntem kılavuzu, §N" olarak dizilir).
 */
const BKZ_YONTEM = /^[Bb]kz\.\s+(?:yöntem kılavuzu|\[docs\/kilavuz\.md\]\(kilavuz\.md[#)])/u;
const BICIM =
  '"bkz. 4.2", "bkz. 4.2 ve 4.3", "bkz. 2. bölüm", "bkz. 4.4, "…"", "bkz. yöntem kılavuzu" ya da "bkz. [docs/kilavuz.md](kilavuz.md#…)"';

const bkzUzantisi: TokenizerExtension = {
  name: 'bkz',
  level: 'inline',
  start(src: string): number | undefined {
    const i = src.search(/[Bb]kz\./);
    return i < 0 ? undefined : i;
  },
  tokenizer(src: string): BkzJetonu | undefined {
    if (!/^[Bb]kz\./.test(src) || BKZ_YONTEM.test(src)) return undefined;
    const m = BKZ_BAS.exec(src);
    if (!m) throw new Error(`tanınmayan gönderme: "${src.slice(0, 24)}…" (biçim: ${BICIM})`);
    const parcalar: BkzParcasi[] = [{ ayirici: '', metin: m[0], bolum: m[1] as string, alt: m[2] ?? null, konu: null }];
    let uzunluk = m[0].length;
    if (m[2] !== undefined) {
      for (let d = BKZ_DEVAM.exec(src.slice(uzunluk)); d; d = BKZ_DEVAM.exec(src.slice(uzunluk))) {
        parcalar.push({ ayirici: d[1] as string, metin: `${d[2]}.${d[3]}`, bolum: d[2] as string, alt: d[3] as string, konu: null });
        uzunluk += d[0].length;
      }
    }
    const tirnak = BKZ_TIRNAK.exec(src.slice(uzunluk));
    if (tirnak) {
      const son = parcalar.at(-1) as BkzParcasi;
      son.metin += tirnak[0];
      son.konu = (tirnak[1] ?? tirnak[2]) as string;
      uzunluk += tirnak[0].length;
    }
    // Tanınan biçimin ardından bir numara daha geliyorsa ("bkz. 2. bölüm ve 3. bölüm") sessizce düz
    // metin kalmasın.
    if (/^(?:\s*,\s*|\s+ve\s+)\d/u.test(src.slice(uzunluk))) {
      throw new Error(`tanınmayan gönderme: "${src.slice(0, 40)}…" (biçim: ${BICIM})`);
    }
    return { type: 'bkz', raw: src.slice(0, uzunluk), parcalar };
  },
};

function lexerOlustur(): Marked {
  return new Marked({ gfm: true, extensions: [...isaretUzantilari(), isaretUzantisi, bkzUzantisi] });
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
      case 'bkz':
        s += j.raw;
        break;
      default:
        throw new Error(`başlıkta desteklenmeyen öğe (${j.type}): ${j.raw}`);
    }
  }
  return s;
}

// ---- Çevirici ----

type Bolum = { sayi: number | null; gorunen: string | null; sekil: number };

class Cevirici {
  private readonly lexer = lexerOlustur();
  /** "4" → "4", "9" → "A", "4.2" → "4.2": gönderme anahtarı → şablon etiketi soneki. */
  private readonly hedefler = new Map<string, string>();
  /** "4.4" (ve bütün bölüm için "4") → o bölümde kalın girişle başlayan paragraflar. */
  private readonly konular = new Map<string, { baslik: string; paragraf: Token }[]>();
  /** Başlığıyla gönderilen paragraf → şablon etiketi ("konu-1"). */
  private readonly konuEtiketleri = new Map<Token, string>();
  private yontemBasliklari: Map<string, YontemBasligi> | undefined;
  private bolum: Bolum | null = null;
  private readonly secenek: Secenek;

  constructor(secenek: Secenek) {
    this.secenek = secenek;
  }

  cevir(md: string): string {
    const jetonlar = this.lexer.lexer(md.replace(BASLIK_YORUMU, ''));
    this.hedefleriTopla(jetonlar);
    this.konulariEtiketle(jetonlar);

    let girisBasligi: string | null = null;
    const giris: string[] = [];
    const govde: string[] = [];
    let kisim: Kisim | null = null;
    let numaraliGoruldu = false;

    for (let i = 0; i < jetonlar.length; i++) {
      const j = jetonlar[i] as Token;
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
          const yeniKisim = KISIMLAR.find((k) => k.bolumler.includes(sayi));
          if (!yeniKisim) throw new Error(`${sayi}. bölüm hiçbir kısma ait değil: ${metin}`);
          if (yeniKisim !== kisim) {
            kisim = yeniKisim;
            const tanitim = kisim.tanitim === null ? 'none' : dizgi(kisim.tanitim);
            govde.push(`#kisim(${dizgi(kisim.no)}, ${dizgi(kisim.ad)}, ${tanitim})\n`);
          }
          const ek = EKLER[sayi];
          this.bolum = { sayi, gorunen: ek ?? String(sayi), sekil: 0 };
          const adim = /^(Adım [^·]+?)\s*·\s*(.+)$/.exec(m[2] as string);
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
      if (cikti !== null) hedef.push(cikti);
      i += atla;
    }

    const yontemUrl = `${DEPO_URL}/blob/v${this.secenek.surum}/docs/kilavuz.md`;
    const surum = dizgi(this.secenek.surum);
    const bas = [
      '#import "/web/kilavuz/sablon/kilavuz.typ": *',
      '#show: kilavuz',
      '',
      `#kapak(${surum}, ${dizgi(TARIH)})`,
      `#kunye(${surum}, ${dizgi(TARIH)}, ${dizgi(DEPO_URL)}, ${dizgi(yontemUrl)})`,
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

  /** Başlığıyla gönderilen paragrafın başına konan işaret; diğerlerinde boş. */
  private konuIsareti(j: Token): string {
    const etiket = this.konuEtiketleri.get(j);
    return etiket === undefined ? '' : `#konu(${dizgi(etiket)});`;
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
        // "…:" ile biten ve ardından liste ya da şekil gelen paragraf sayfa sonunda tek kalmasın.
        if (onCumleMi(p, jetonlar, i)) return { cikti: `#on-cumle[${metin}]\n`, atla: 0 };
        return { cikti: `${metin}\n`, atla: 0 };
      }
      case 'text': {
        const t = j as Tokens.Text;
        return { cikti: `${basKacis(t.tokens ? this.satirIci(t.tokens) : metinKacis(t.text))}\n`, atla: 0 };
      }
      case 'list':
        return { cikti: this.liste(j as Tokens.List), atla: 0 };
      case 'blockquote':
        return { cikti: this.alinti(j as Tokens.Blockquote), atla: 0 };
      case 'table':
        return { cikti: this.tablo(j as Tokens.Table), atla: 0 };
      case 'code':
        throw new Error(`kod bloğu desteklenmez: ${j.raw.slice(0, 60)}`);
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

  private sekil(g: Tokens.Image, jetonlar: Token[], i: number): { cikti: string; atla: number } {
    if (!g.title || g.title.trim() === '') throw new Error(`görsel başlığı (alt yazı) yok: ${g.href}`);
    if (!this.bolum || this.bolum.gorunen === null) throw new Error(`numaralı bölüm dışında görsel: ${g.href}`);
    const mutlak = path.resolve(this.secenek.docsDizini, decodeURI(g.href));
    const goreli = path.relative(this.secenek.depoKoku, mutlak);
    if (goreli.startsWith('..') || path.isAbsolute(goreli)) throw new Error(`görsel depo dışında: ${g.href}`);
    const genis = pngGenisligi(mutlak) >= GENIS_ESIGI;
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
      if (icerik.length === 1 && icerik[0]?.type === 'em' && (icerik[0] as Tokens.Em).text.trim() === VARYANT_NOTU) {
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
      const { cikti, atla: ic } = this.blok(jetonlar, s);
      if (cikti !== null) aciklama.push(cikti);
      k = s + ic;
      atla = k - i;
    }

    const yol = `/${goreli.split(path.sep).join('/')}`;
    const oran = SEKIL_ORANLARI.get(path.basename(mutlak));
    const ekler = [`genis: ${oran === undefined ? genis : `${oran}%`}`];
    if (degistirilmis) ekler.push('degistirilmis: true');
    ekler.push(`alt-metni: ${dizgi(g.text)}`);
    if (aciklama.length > 0) ekler.push(`aciklama: [\n${aciklama.join('\n')}]`);
    return { cikti: `#sekil(${dizgi(yol)}, ${dizgi(no)}, ${dizgi(g.title)}, ${ekler.join(', ')})\n`, atla };
  }

  private liste(l: Tokens.List): string {
    const maddeler = l.items.map((m) => {
      const n = isaretiAyikla(m.tokens);
      return { n, icerik: this.maddeIcerigi(m.tokens) };
    });
    if (!l.ordered && maddeler.some((m) => m.n !== null)) {
      return maddeler
        .map((m) => (m.n === null ? `#madde[${m.icerik}]\n` : `#isaretli-madde(${m.n})[${m.icerik}]\n`))
        .join('');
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
      return basKacis(t.tokens ? this.satirIci(t.tokens) : metinKacis(t.text));
    }
    return this.bloklar(jetonlar);
  }

  private alinti(b: Tokens.Blockquote): string {
    const m = /^\[!([A-Za-z]+)\][ \t]*(?:\r?\n|$)/.exec(b.text);
    if (!m) return `#quote(block: true)[${this.bloklar(b.tokens)}]\n`;
    const tur = KUTU_TURLERI[(m[1] as string).toUpperCase()];
    if (!tur) throw new Error(`bilinmeyen uyarı türü [!${m[1]}] (NOTE, TIP, IMPORTANT, WARNING)`);
    const ic = this.lexer.lexer(b.text.slice(m[0].length));
    let baslik = '';
    const ilk = ic.find((t) => t.type !== 'space');
    if (ilk?.type === 'paragraph') {
      const dolu = (ilk as Tokens.Paragraph).tokens.filter((t) => !(t.type === 'text' && t.raw.trim() === ''));
      if (dolu.length === 1 && dolu[0]?.type === 'strong') {
        baslik = `, baslik: [${basKacis(this.satirIci((dolu[0] as Tokens.Strong).tokens))}]`;
        ic.splice(ic.indexOf(ilk), 1);
      }
    }
    return `#kutu(${dizgi(tur)}${baslik})[${this.bloklar(ic)}]\n`;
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
        const etiket =
          p.konu === null ? `bolum-${hedef}` : (this.konuEtiketleri.get(this.konuParagrafi(p, j.raw)) as string);
        // Metin aynı kalır; tırnaklar Typst'te akıllı tırnağa döner, şablon ", s. N" ekler. "bkz. N" ve
        // "N. bölüm" satır sonunda bölünmez; tırnaklı uzun başlık bölünebilir.
        const metin = metinKacis(p.metin).replace(/^((?:[Bb]kz\.~)?\d+\\\.) +(?=bölüm)/u, '$1~');
        return `${metinKacis(p.ayirici)}#bkz(label(${dizgi(etiket)}))[${metin}];`;
      })
      .join('');
  }

  private baglanti(l: Tokens.Link): string {
    const yontem = /^kilavuz\.md(?:#(.+))?$/.exec(l.href);
    const temel = `${DEPO_URL}/blob/v${this.secenek.surum}/docs/kilavuz.md`;
    if (l.href.startsWith('kilavuz.md')) {
      // Bağlantı metni yerine "Yöntem kılavuzu, §N" yazılır; başka bir metin sessizce kaybolmasın.
      const metin = duzMetin(l.tokens);
      if (!yontem || metin !== 'docs/kilavuz.md') {
        throw new Error(`yöntem kılavuzu bağlantısı "[docs/kilavuz.md](kilavuz.md#<çapa>)" biçiminde olmalı: ${l.raw}`);
      }
    }
    if (yontem) {
      if (yontem[1] === undefined) return `#yontem(none, ${dizgi(temel)});`;
      const capa = decodeURIComponent(yontem[1]);
      const baslik = this.yontemBaslik().get(capa);
      if (!baslik) {
        throw new Error(`yöntem kılavuzu çapası v${this.secenek.surum}:docs/kilavuz.md başlıklarında yok: #${capa}`);
      }
      const numara = baslik.numara === null ? 'none' : dizgi(baslik.numara);
      return `#yontem(${numara}, ${dizgi(`${temel}#${encodeURIComponent(capa)}`)});`;
    }
    if (l.href.startsWith('#')) throw new Error(`belge içi çapa bağlantısı desteklenmez: ${l.raw}`);
    return `#link(${dizgi(baglantiHedefi(l.href, this.secenek.surum))})[${this.satirIci(l.tokens)}];`;
  }

  private yontemBaslik(): Map<string, YontemBasligi> {
    if (!this.yontemBasliklari) {
      this.yontemBasliklari = kilavuzBasliklari(yontemKilavuzu(this.secenek.depoKoku, this.secenek.surum));
    }
    return this.yontemBasliklari;
  }
}

// ---- Yardımcılar ----

/**
 * `v<surum>` etiketindeki docs/kilavuz.md. Etiket bu kopyada yoksa (ör. CI'daki sığ ve etiketsiz
 * checkout) etiketi ve onu getiren komutu yazan bir hata verir.
 */
export function yontemKilavuzu(depoKoku: string, surum: string): string {
  const etiket = `v${surum}`;
  try {
    return execFileSync('git', ['-C', depoKoku, 'show', `${etiket}:docs/kilavuz.md`], {
      encoding: 'utf8',
      stdio: ['ignore', 'pipe', 'pipe'],
    });
  } catch (hata: unknown) {
    const ayrinti = String((hata as { stderr?: unknown }).stderr || (hata as Error).message).trim();
    throw new Error(
      `${etiket} etiketindeki docs/kilavuz.md okunamadı; ${etiket} etiketi bu kopyada olmayabilir. ` +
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
  return sonraki?.type === 'list' || (sonraki?.type === 'paragraph' && tekGorsel(sonraki as Tokens.Paragraph) !== undefined);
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
