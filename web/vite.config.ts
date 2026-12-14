import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';
import tailwindcss from '@tailwindcss/vite';
import { viteSingleFile } from 'vite-plugin-singlefile';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

// Sürüm tek kaynaktan: crates/core/Cargo.toml [package] version.
function cekirdekSurumu(): string {
  const yol = fileURLToPath(new URL('../crates/core/Cargo.toml', import.meta.url));
  const metin = readFileSync(yol, 'utf8');
  const paket = metin.split(/^\[/m).find((b) => b.startsWith('package]'));
  const eslesme = paket?.match(/^version\s*=\s*"([^"]+)"/m);
  if (!eslesme) throw new Error('crates/core/Cargo.toml içinde [package] version bulunamadı');
  return eslesme[1];
}

export default defineConfig({
  plugins: [react(), tailwindcss(), viteSingleFile()],
  // Dosya adımındaki örnek dosya (testdata/equiset-ornek.xlsx) `?inline` ile data: adresi olarak gömülür.
  assetsInclude: ['**/*.xlsx'],
  define: {
    __EQUISET_SURUM__: JSON.stringify(cekirdekSurumu()),
  },
  worker: {
    format: 'iife',
  },
  build: {
    target: 'es2022',
    // Önyükleme çoklu dolgusu kullanılmayan bir fetch içerir; tek dosyada gerekmez.
    modulePreload: { polyfill: false },
  },
});
