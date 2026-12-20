// Kılavuzdaki [[etiket]] ve {{alıntı}} işaretlerini metinler.json'a karşı denetleyen saf işlevler.

export type Isaret = { tur: 'etiket' | 'alinti'; metin: string };

export type KilavuzBasligi = { surum: string; htmlSha256: string };

export type Metinler = {
  surum: string;
  html_sha256: string;
  ekranlar: { ad: string; metin: string }[];
};

/** Kod bloklarını (```) ve satır içi kodu (`…`) çıkarır; içlerindeki işaretler sayılmaz. */
function kodunuAyikla(md: string): string {
  return md.replace(/```[\s\S]*?```/g, ' ').replace(/`[^`\n]*`/g, ' ');
}

export function isaretleriCikar(md: string): Isaret[] {
  const duz = kodunuAyikla(md);
  const sonuc: Isaret[] = [];
  for (const m of duz.matchAll(/\[\[([\s\S]*?)\]\]|\{\{([\s\S]*?)\}\}/g)) {
    const etiket = m[1] !== undefined;
    const metin = (etiket ? m[1] : m[2]) ?? '';
    if (metin.trim() === '') {
      throw new Error(`boş işaret: ${m[0]}`);
    }
    sonuc.push({ tur: etiket ? 'etiket' : 'alinti', metin });
  }
  return sonuc;
}

export function bosluklariBirlestir(s: string): string {
  return s.replace(/\s+/g, ' ').trim();
}

export function eksikIsaretler(
  isaretler: Isaret[],
  ekranlar: { ad: string; metin: string }[],
): Isaret[] {
  const ekranMetinleri = ekranlar.map((e) => bosluklariBirlestir(e.metin));
  return isaretler.filter((i) => {
    // Kısaltılmış alıntı: baştaki ya da sondaki "…" atlanan metni gösterir; kalanı aranır
    // (SSS: {{… farklı seçenek var}}, Görev 31 A kararları madde 3).
    const aranan = bosluklariBirlestir(bosluklariBirlestir(i.metin).replace(/^…\s*/, '').replace(/\s*…$/, ''));
    return !ekranMetinleri.some((e) => e.includes(aranan));
  });
}

export function kilavuzBasligiOku(md: string): KilavuzBasligi {
  const ilkSatir = md.split('\n', 1)[0]?.replace(/\r$/, '') ?? '';
  const m = /^<!-- kilavuz: surum=(\S+) html_sha256=([0-9a-f]{64}) -->$/.exec(ilkSatir);
  if (!m) {
    throw new Error(
      'kılavuzun ilk satırı "<!-- kilavuz: surum=… html_sha256=<64 küçük hex> -->" olmalı',
    );
  }
  return { surum: m[1] as string, htmlSha256: m[2] as string };
}
