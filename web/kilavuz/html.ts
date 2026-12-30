// Kılavuzun anlattığı yayımlanan HTML: yolu çözer, okur ve SHA-256'sını Release'teki değerle karşılaştırır.
// Dosya ağdan indirilmez; yol `EQUISET_HTML` ortam değişkeninden gelir (göreli ise depo köküne göre).
import { createHash } from 'node:crypto';
import { existsSync, readFileSync, statSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

// v0.4.0: Görev 19c'nin (ayarlar düğmesi) commit'i 0611b65'in CI yapıtındaki (koşu 52768290886) equiset-v0.4.0.html'in
// SHA'sı. Zincirin sırası docs/surum-yayimlama.md'dedir. SHA_YER_TUTUCU yalnız yayımdan önceki taslaklarda true olur; o
// zaman kılavuzların ilk satırında ` yer_tutucu` işareti de bulunur.
export const YAYIMLANAN_SHA256 = '5e78a333a265dd9c716f1220d5b83d11868f755a4e5756dc296dbf002594c06d';
export const SHA_YER_TUTUCU: boolean = false;
export const KILAVUZ_SURUMU = '0.4.0';

export const DEPO_KOKU = fileURLToPath(new URL('../../', import.meta.url));
export const VARSAYILAN_HTML = `web/dist-kilavuz/equiset-v${KILAVUZ_SURUMU}.html`;

/**
 * `ortam` (varsayılan `EQUISET_HTML`, o da yoksa `web/dist-kilavuz/equiset-v<KILAVUZ_SURUMU>.html`) yolundaki
 * dosyayı okur; SHA-256'sı `beklenen` değilse iki özeti de yazan bir hatayla durur.
 */
export function kilavuzHtml(
  ortam: string | undefined = process.env.EQUISET_HTML,
  beklenen: string = YAYIMLANAN_SHA256,
): { url: string; sha256: string } {
  const ham = ortam && ortam.trim() !== '' ? ortam : VARSAYILAN_HTML;
  const yol = path.resolve(DEPO_KOKU, ham);
  if (!existsSync(yol)) {
    throw new Error(
      `Yayımlanan HTML bulunamadı: ${yol}. v${KILAVUZ_SURUMU} Release'indeki dosyayı bu yola koyun ya da EQUISET_HTML ile yolunu verin.`,
    );
  }
  if (!statSync(yol).isFile()) {
    throw new Error(
      `Yayımlanan HTML yolu bir dosya değil (dizin olabilir): ${yol}. EQUISET_HTML equiset-v${KILAVUZ_SURUMU}.html dosyasının kendisini göstermeli.`,
    );
  }
  const sha256 = createHash('sha256').update(readFileSync(yol)).digest('hex');
  if (sha256 !== beklenen) {
    throw new Error(
      `HTML'in SHA-256'sı tutmuyor (${yol}): beklenen ${beklenen}, bulunan ${sha256}. Görseller yalnız yayımlanan v${KILAVUZ_SURUMU} dosyasıyla üretilir.`,
    );
  }
  return { url: pathToFileURL(yol).href, sha256 };
}
