import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';
import tailwindcss from '@tailwindcss/vite';
import { viteSingleFile } from 'vite-plugin-singlefile';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { bilesenleriTopla } from './lisanslar/bilesenler.ts';
import { bildirimUret } from './lisanslar/bildirim.ts';
import { lisansEklentileri } from './lisanslar/eklenti.ts';
import { ELLE } from './lisanslar/elle.ts';
import { en } from './src/metin/en.ts';

// Sürüm tek kaynaktan: crates/core/Cargo.toml [package] version.
function cekirdekSurumu(): string {
  const yol = fileURLToPath(new URL('../crates/core/Cargo.toml', import.meta.url));
  const metin = readFileSync(yol, 'utf8');
  const paket = metin.split(/^\[/m).find((b) => b.startsWith('package]'));
  const eslesme = paket?.match(/^version\s*=\s*"([^"]+)"/m);
  if (!eslesme) throw new Error('crates/core/Cargo.toml içinde [package] version bulunamadı');
  return eslesme[1];
}

const kok = fileURLToPath(new URL('..', import.meta.url));
const surum = cekirdekSurumu();
// Üçüncü taraf bildirimleri: eksik ya da izinsiz lisans derlemeyi durdurur.
// İngilizce arayüzün metni aynı bileşenlerle, İngilizce çerçeveyle üretilir (Görev 7b).
const lisanslar = lisansEklentileri(
  surum,
  (moduller) => {
    const { metin, gruplar, bilesenSayisi } = bildirimUret(bilesenleriTopla(kok, moduller), ELLE, surum);
    console.log(`\nüçüncü taraf lisansları: ${bilesenSayisi} bileşen, ${gruplar.length} lisans metni, ${Buffer.byteLength(metin)} bayt`);
    return metin;
  },
  (moduller) => bildirimUret(bilesenleriTopla(kok, moduller), ELLE, surum, en.lisansCercevesi).metin,
);

export default defineConfig({
  plugins: [react(), tailwindcss(), lisanslar.ana, viteSingleFile()],
  // Dosya adımındaki örnek dosyalar (testdata/equiset-ornek.xlsx, equiset-sample.xlsx) `?inline` ile data:
  // adresi olarak gömülür.
  assetsInclude: ['**/*.xlsx'],
  define: {
    __EQUISET_SURUM__: JSON.stringify(surum),
  },
  worker: {
    format: 'iife',
    plugins: () => [lisanslar.isci],
  },
  build: {
    target: 'es2022',
    // Önyükleme çoklu dolgusu kullanılmayan bir fetch içerir; tek dosyada gerekmez.
    modulePreload: { polyfill: false },
  },
});
