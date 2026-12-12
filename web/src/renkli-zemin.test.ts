// Statik koruma: renkli (danger/warning/info/success) zemin üzerinde `text-ink-2` kullanılmaz.
// Sınırlar: yalnızca aynı className dizgesi (tek tırnak, çift tırnak ya da şablon sabiti) içinde
// yan yana yazılmış sınıfları yakalar. Zemin ile gri metin ayrı öğelerde (ör. renkli kutunun içindeki
// çocukta) ya da değişkenlerle birleştirilerek kurulursa görmez; o durumlar incelemeyle denetlenir.
import assert from 'node:assert/strict';
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';

const KOK = join(import.meta.dirname, '.');

function tsxDosyalari(dizin: string): string[] {
  return readdirSync(dizin).flatMap((ad) => {
    const yol = join(dizin, ad);
    return statSync(yol).isDirectory() ? tsxDosyalari(yol) : yol.endsWith('.tsx') ? [yol] : [];
  });
}

const DIZGE = /"[^"\n]*"|'[^'\n]*'|`[^`]*`/g;
const ZEMIN = /\bbg-(danger|warning|info|success)-bg\b/;
const GRI = /\btext-ink-2\b/;

export function ihlaller(kaynak: string): string[] {
  return (kaynak.match(DIZGE) ?? []).filter((d) => ZEMIN.test(d) && GRI.test(d));
}

test('renkli zeminli className dizgelerinde text-ink-2 yok', () => {
  const bulunan = tsxDosyalari(KOK).flatMap((d) => ihlaller(readFileSync(d, 'utf8')).map((i) => `${d}: ${i}`));
  assert.deepEqual(bulunan, []);
});

test('koruma kendi ihlalini yakalar', () => {
  assert.equal(ihlaller('<p className="bg-danger-bg text-ink-2">').length, 1);
  assert.equal(ihlaller("<p className={`x text-ink-2 bg-info-bg`}>").length, 1);
  assert.equal(ihlaller('<p className="bg-danger-bg text-danger">').length, 0);
});
