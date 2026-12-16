// Kılavuz Markdown'unu HTML'e çeviren saf işlev (marked). Ağ yok; görseller yerel file:// yolundan yüklenir.
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { Marked, type Tokens } from 'marked';

export type IcindekilerOgesi = { duzey: 2 | 3; metin: string; kimlik: string };

const TR: Record<string, string> = { ç: 'c', ğ: 'g', ı: 'i', İ: 'i', ö: 'o', ş: 's', ü: 'u' };

export function kimlikUret(metin: string): string {
  const sade = metin
    .replace(/[çğıİöşüÇĞÖŞÜ]/g, (h) => TR[h] ?? TR[h.toLowerCase()] ?? h)
    .toLowerCase();
  return sade.replace(/[^a-z0-9]+/g, '-').replace(/^-+|-+$/g, '');
}

function kacis(s: string): string {
  return s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
}

type IsaretJetonu = Tokens.Generic & { raw: string; metin: string };

function isaretUzantisi(ad: 'etiket' | 'alinti', ac: string, kes: RegExp) {
  return {
    name: ad,
    level: 'inline' as const,
    start(src: string): number | undefined {
      const i = src.indexOf(ac);
      return i < 0 ? undefined : i;
    },
    tokenizer(src: string): IsaretJetonu | undefined {
      const m = kes.exec(src);
      if (!m) return undefined;
      return { type: ad, raw: m[0], metin: m[1] ?? '' };
    },
    renderer(jeton: Tokens.Generic): string {
      const metin = kacis((jeton as IsaretJetonu).metin);
      return ad === 'etiket'
        ? `<strong class="etiket">${metin}</strong>`
        : `<q class="alinti"><em>${metin}</em></q>`;
    },
  };
}

const BASLIK_YORUMU = /^<!-- kilavuz:[^\n]*-->[ \t]*\r?\n?/;

/**
 * Göreli bağlantılar (docs/ dizinine göre) PDF'te çalışmaz; depodaki `v<surum>` etiketinin
 * GitHub adresine çevrilir (#parça korunur). Mutlak (şemalı) bağlantılar ve #çapalar aynen kalır.
 */
export function baglantiHedefi(href: string, surum: string): string {
  if (href.startsWith('#') || /^[a-z][a-z0-9+.-]*:/i.test(href)) return href;
  const i = href.indexOf('#');
  const yol = i < 0 ? href : href.slice(0, i);
  const parca = i < 0 ? '' : href.slice(i);
  const depoYolu = path.posix.normalize(path.posix.join('docs', yol));
  return `https://github.com/kubilayerislik/equiset/blob/v${surum}/${depoYolu}${parca}`;
}

export function mdHtml(
  md: string,
  docsDizini: string,
  surum: string,
): { govde: string; icindekiler: IcindekilerOgesi[] } {
  const icindekiler: IcindekilerOgesi[] = [];
  const kullanilan = new Map<string, number>();

  const m = new Marked({
    gfm: true,
    extensions: [
      isaretUzantisi('etiket', '[[', /^\[\[([\s\S]+?)\]\]/),
      isaretUzantisi('alinti', '{{', /^\{\{([\s\S]+?)\}\}/),
    ],
    renderer: {
      heading(this, jeton: Tokens.Heading): string {
        const ic = this.parser.parseInline(jeton.tokens);
        if (jeton.depth !== 2 && jeton.depth !== 3) {
          return `<h${jeton.depth}>${ic}</h${jeton.depth}>\n`;
        }
        const temel = kimlikUret(jeton.text) || 'baslik';
        const n = kullanilan.get(temel) ?? 0;
        kullanilan.set(temel, n + 1);
        const kimlik = n === 0 ? temel : `${temel}-${n + 1}`;
        icindekiler.push({ duzey: jeton.depth, metin: jeton.text, kimlik });
        return `<h${jeton.depth} id="${kimlik}">${ic}</h${jeton.depth}>\n`;
      },
      link(this, jeton: Tokens.Link): string {
        const ic = this.parser.parseInline(jeton.tokens);
        const baslik = jeton.title ? ` title="${kacis(jeton.title)}"` : '';
        return `<a href="${kacis(baglantiHedefi(jeton.href, surum))}"${baslik}>${ic}</a>`;
      },
      image(jeton: Tokens.Image): string {
        const href = /^[a-z][a-z0-9+.-]*:/i.test(jeton.href)
          ? jeton.href
          : pathToFileURL(path.resolve(docsDizini, decodeURI(jeton.href))).href;
        const baslik = jeton.title ? ` title="${kacis(jeton.title)}"` : '';
        return `<img src="${kacis(href)}" alt="${kacis(jeton.text)}"${baslik}>`;
      },
    },
  });

  const govde = m.parse(md.replace(BASLIK_YORUMU, '')) as string;
  return { govde, icindekiler };
}
