// Elle eklenen bildirimler (tasarım §12). Metin burada yazılmaz, kurulu bir paketin dosyasından alınır.
// Ad ve sürüm birebir eşleşmelidir: paket güncellenince kayıt kullanılmaz kalır ve derleme durur. O zaman
// gerekçe yeni sürümde yeniden denetlenir, sonra sürüm değiştirilir.
import type { ElleKayit } from './bildirim.ts';
import { tr } from '../src/metin/tr.ts';

/** Rust standart kitaplığı bölümlerinin kimlik adları (Türkçe metin kümesinden; `bilesenler.ts` ile aynı). */
const STD_ADI = tr.lisansCercevesi;

export const ELLE: ElleKayit[] = [
  {
    tur: 'eksik',
    ad: 'tsify-macros',
    surum: '0.5.8',
    lisans: 'MIT',
    gerekce:
      "Yayımlanan pakette lisans dosyası yok; beyanı MIT OR Apache-2.0. tsify 0.5.8 ile aynı deponun aynı commit'inden " +
      'yayımlandı (iki paketin .cargo_vcs_info.json dosyası: c16d520b784080809c20d004149cbbeb1d117dfc); deponun lisans ' +
      'dosyası tsify paketindedir.',
    kaynak: { paket: 'tsify', surum: '0.5.8', dosya: 'LICENSE_MIT' },
  },
  {
    tur: 'gomulu',
    ad: STD_ADI.rustStdBolum('library/compiler-builtins/libm'),
    surum: '1.100.1',
    lisans: 'MIT',
    gerekce:
      "compiler_builtins'in libm_math bölümü (log2, round) WASM'a girer (bağlayıcı haritası); bu kod musl libc kökenlidir ve " +
      "kendi LICENSE.txt'i vardır, ama araç zincirinin COPYRIGHT-library.html'inde yer almaz; rust-src de kurulu değildir. " +
      "Metin, rust-lang/compiler-builtins deposunun libm/LICENSE.txt'idir: libm 0.2.16 crate'iyle yayımlanan kopya " +
      '(SHA-256 3823dda7cf046602f4b4e77ec8e227863dc4736037cc85bb33d9f19febe16bb7), web/lisanslar/rust/ altında. ' +
      'Araç zinciri değişince STD listesiyle birlikte yeniden denetlenir.',
    kaynak: { paket: STD_ADI.rustStd, surum: '1.100.1', dosya: 'compiler-builtins-libm-LICENSE.txt' },
  },
  {
    tur: 'bolum',
    ad: 'vite',
    surum: '8.4.1',
    lisans: 'MIT',
    gerekce:
      "HTML'e Vite'tan yalnızca kendi yazdığı Worker sarmalayıcısı girer. LICENSE.md, Vite'ın kendi lisansından sonra yalnız " +
      'derlemede çalışan paketlenmiş araçların lisanslarını da taşır; dosyanın ilk bölümü alınır.',
    kaynak: { paket: 'vite', surum: '8.4.1', dosya: 'LICENSE.md', bas: 'MIT License\n', son: '# Licenses of bundled dependencies' },
  },
  {
    tur: 'gomulu',
    ad: 'esbuild',
    surum: null,
    lisans: 'MIT',
    gerekce:
      "Rolldown'ın HTML'e eklediği CommonJS yardımcısı (rolldown/runtime.js, __commonJSMin) esbuild'in çalışma zamanı " +
      "kodundan türemiştir; Rolldown bu bildirimi THIRD-PARTY-LICENSE dosyasında taşır. Dosyadaki öbür projeler Rolldown'ın " +
      "derlemede çalışan kodu içindir, HTML'e girmez.",
    kaynak: {
      paket: 'rolldown',
      surum: '1.3.4',
      dosya: 'THIRD-PARTY-LICENSE',
      bas: 'MIT License\n\nCopyright (c) 2020 Evan Wallace',
      son: '\n---\n',
    },
  },
];
