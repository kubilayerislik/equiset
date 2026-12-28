// Gerçek kılavuz (docs/kullanim-kilavuzu.md) üzerinde yöntem kılavuzu göndermeleri, GitHub adresi,
// görsel alt yazıları ve "Önemli" kutuları denetimleri.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { Marked, type Token, type Tokens } from 'marked';
import { DEPO_KOKU, KILAVUZ_SURUMU } from './html.ts';
import { kilavuzBasliklari, mdTypst, yontemKilavuzu } from './typst.ts';

const DOCS = path.join(DEPO_KOKU, 'docs');
const md = (): string => readFileSync(path.join(DOCS, 'kullanim-kilavuzu.md'), 'utf8');
const GITHUB = 'https://github.com';

/** Bütün jetonları (iç içe olanlar dahil) sırayla gezer. */
function gez(jetonlar: Token[], ziyaret: (j: Token) => void): void {
  for (const j of jetonlar) {
    ziyaret(j);
    if (j.type === 'list') {
      for (const madde of (j as Tokens.List).items) gez(madde.tokens, ziyaret);
    } else if ('tokens' in j && Array.isArray(j.tokens)) {
      gez(j.tokens as Token[], ziyaret);
    }
  }
}

const jetonlar = (): Token[] => new Marked({ gfm: true }).lexer(md());

test('yontem_capalari_surum_basliklarinda_var: her kilavuz.md#… çapası KILAVUZ_SURUMU başlıklarından üretilir', () => {
  // Etiketsiz okumanın uyarısı burada susturulur (etiket.test.ts denetler).
  const capalar = kilavuzBasliklari(yontemKilavuzu(DEPO_KOKU, KILAVUZ_SURUMU, () => {}));
  const bulunan: string[] = [];
  const capasiz: string[] = [];
  gez(jetonlar(), (j) => {
    if (j.type !== 'link') return;
    const m = /^kilavuz\.md(?:#(.+))?$/.exec((j as Tokens.Link).href);
    if (!m) return;
    if (m[1] === undefined) capasiz.push(j.raw);
    else bulunan.push(decodeURIComponent(m[1]));
  });
  assert.ok(bulunan.length >= 8, `çapalı yöntem kılavuzu göndermesi az: ${bulunan.length}`);
  const yok = bulunan.filter((c) => !capalar.has(c));
  assert.deepEqual(yok, [], `v${KILAVUZ_SURUMU}:docs/kilavuz.md başlıklarında olmayan çapalar`);
  // Çapasız tek gönderme girişteki genel "yöntem kılavuzuna bakın" bağlantısıdır.
  assert.equal(capasiz.length, 1, `çapasız yöntem kılavuzu bağlantıları: ${capasiz.join(', ')}`);
});

test('github_adresi_yalnizca_kunyede: Markdown\'da yok; Typst çıktısında görünür metin olarak yalnızca künyede', () => {
  const metin = md();
  assert.ok(!metin.includes(GITHUB), 'kılavuz Markdown\'unda GitHub adresi geçiyor');
  const typ = mdTypst(metin, { docsDizini: DOCS, surum: KILAVUZ_SURUMU, depoKoku: DEPO_KOKU, uyar: () => {} });
  const kunye = typ.split('\n').filter((s) => s.startsWith('#kunye('));
  assert.equal(kunye.length, 1);
  assert.ok(kunye[0]?.includes(GITHUB), 'künyede GitHub adresi yok');
  // Bağlantı hedefleri (#yontem ve #link'in adresi) görünmez; geri kalan her yerde adres geçmemeli.
  const govde = typ
    .split('\n')
    .filter((s) => !s.startsWith('#kunye('))
    .join('\n')
    .replace(/#yontem\((?:none|"[^"]*"), "[^"]*"\);/g, '')
    .replace(/#link\("[^"]*"\)/g, '#link()');
  assert.ok(!govde.includes('github.com'), 'GitHub adresi künye dışında görünür metinde geçiyor');
});

test('gorsellerin_hepsi_basliklı: her görselin alt yazısı (title) var', () => {
  const gorseller: Tokens.Image[] = [];
  gez(jetonlar(), (j) => {
    if (j.type === 'image') gorseller.push(j as Tokens.Image);
  });
  assert.ok(gorseller.length > 0, 'kılavuzda görsel yok');
  const basliksiz = gorseller.filter((g) => !g.title || g.title.trim().length < 5).map((g) => g.href);
  assert.deepEqual(basliksiz, [], 'alt yazısı olmayan görseller');
});

test('onemli_on_eki_kutuda_yok: [!IMPORTANT] kutularında ve kontrol listesinde "**Önemli:**" ön eki yok', () => {
  const kutular = jetonlar().filter(
    (j): j is Tokens.Blockquote => j.type === 'blockquote' &&
      (/^\[!IMPORTANT\]/.test((j as Tokens.Blockquote).text) || /^> - \[ \] /m.test(j.raw)),
  );
  assert.ok(kutular.length >= 2, `en az iki kutu bekleniyordu (5. bölüm Önemli kutusu ve kontrol listesi): ${kutular.length}`);
  for (const k of kutular) {
    assert.ok(!/\*\*Önemli:?\*\*/.test(k.raw), `kutuda ön ek kaldı: ${k.raw.slice(0, 80)}`);
  }
});
