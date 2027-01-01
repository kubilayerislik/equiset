// Kılavuz Markdown'unun ortak okuma parçaları (marked): [[etiket]] / {{alıntı}} satır içi uzantıları,
// ilk satırdaki başlık yorumu ve göreli bağlantıların GitHub adresine çevrilmesi. Typst çevirici
// (typst.ts) bunları kullanır.
import path from 'node:path';
import type { Tokens, TokenizerExtension } from 'marked';

/** `[[x]]` → `{ type: 'etiket', metin: 'x' }`, `{{x}}` → `{ type: 'alinti', metin: 'x' }`. */
export type IsaretJetonu = Tokens.Generic & { type: 'etiket' | 'alinti'; raw: string; metin: string };

function isaretUzantisi(ad: 'etiket' | 'alinti', ac: string, kes: RegExp): TokenizerExtension {
  return {
    name: ad,
    level: 'inline',
    start(src: string): number | undefined {
      const i = src.indexOf(ac);
      return i < 0 ? undefined : i;
    },
    tokenizer(src: string): IsaretJetonu | undefined {
      const m = kes.exec(src);
      if (!m) return undefined;
      return { type: ad, raw: m[0], metin: m[1] ?? '' };
    },
  };
}

/** Kılavuzun `[[…]]` (arayüz etiketi) ve `{{…}}` (ekran iletisi) satır içi uzantıları. */
export function isaretUzantilari(): TokenizerExtension[] {
  return [
    isaretUzantisi('etiket', '[[', /^\[\[([\s\S]+?)\]\]/),
    isaretUzantisi('alinti', '{{', /^\{\{([\s\S]+?)\}\}/),
  ];
}

/** Kılavuzun ilk satırındaki `<!-- kilavuz: … -->` yorumu (çıktıya girmez). */
export const BASLIK_YORUMU = /^<!-- kilavuz:[^\n]*-->[ \t]*\r?\n?/;

/**
 * Görünmez çapa yorumu: `<!-- çapa: sonucu-indirin -->`. Hedef bloğun hemen önünde kendi satırında
 * (maddede ilk satır) durur ya da göndermenin numarasına bitişik yazılır: `bkz. 6.2<!-- çapa: … -->`.
 * GitHub yorumu göstermez. 1. grup çapanın adıdır.
 */
export const CAPA_YORUMU = /^<!-- çapa: ([\p{L}\p{N}]+(?:-[\p{L}\p{N}]+)*) -->/u;

/**
 * Görünmez sayfa sonu yorumu (Görev 19c; proje sahibi, 30 Aralık 2026): kendi satırında (blok olarak) durur, PDF'te
 * o yerde zayıf bir sayfa sonu olur; GitHub göstermez. İlk kullanımı: "3.1 Tema ve dil" yeni sayfadan başlasın diye.
 */
export const SAYFA_SONU_YORUMU = '<!-- sayfa-sonu -->';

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
