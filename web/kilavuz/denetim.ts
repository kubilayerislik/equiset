// Kılavuzdaki [[etiket]] ve {{alıntı}} işaretlerini metinler.json'a karşı denetleyen saf işlevler.

export type Isaret = { tur: 'etiket' | 'alinti'; metin: string };

/**
 * `yerTutucu`: başlıkta ` yer_tutucu` işareti var; SHA yayımlanacak HTML'in değil, yerel bir aday derlemenin SHA'sıdır
 * (Görev 16, proje sahibi 28 Aralık 2026). Yayımda (Görev 19) SHA zinciri baştan kurulur ve işaret kalkar.
 */
export type KilavuzBasligi = { surum: string; htmlSha256: string; yerTutucu?: true };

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

/** Kısaltılmış alıntıda ("…" ile) kalan metnin en az uzunluğu (karakter). */
export const KISALTMA_EN_AZ = 12;

export function bosluklariBirlestir(s: string): string {
  return s.replace(/\s+/g, ' ').trim();
}

export function eksikIsaretler(
  isaretler: Isaret[],
  ekranlar: { ad: string; metin: string }[],
): Isaret[] {
  const ekranMetinleri = ekranlar.map((e) => bosluklariBirlestir(e.metin));
  return isaretler.filter((i) => {
    // Kısaltılmış alıntı (Görev 31 A kararları, madde 3 ve 7): "…" yalnızca alıntının başında ya da sonunda
    // olabilir ve atlanan metni gösterir; kalan en az KISALTMA_EN_AZ karakter olmalı ve ekranda aranır.
    // Ortada "…" ya da çok kısa kalan alıntı bulunmamış sayılır (denetim düşer).
    const tam = bosluklariBirlestir(i.metin);
    const aranan = bosluklariBirlestir(tam.replace(/^…\s*/, '').replace(/\s*…$/, ''));
    if (aranan.includes('…')) return true;
    if (aranan !== tam && [...aranan].length < KISALTMA_EN_AZ) return true;
    return !ekranMetinleri.some((e) => e.includes(aranan));
  });
}

export function kilavuzBasligiOku(md: string): KilavuzBasligi {
  const ilkSatir = md.split('\n', 1)[0]?.replace(/\r$/, '') ?? '';
  const m = /^<!-- kilavuz: surum=(\S+) html_sha256=([0-9a-f]{64})( yer_tutucu)? -->$/.exec(ilkSatir);
  if (!m) {
    throw new Error(
      'kılavuzun ilk satırı "<!-- kilavuz: surum=… html_sha256=<64 küçük hex>[ yer_tutucu] -->" olmalı',
    );
  }
  const baslik: KilavuzBasligi = { surum: m[1] as string, htmlSha256: m[2] as string };
  if (m[3] !== undefined) baslik.yerTutucu = true;
  return baslik;
}
