// Vite eklentisi (tasarım §12): bildirim metnini derlemenin gerçek modül listesinden ürettirir, betiğe düz
// dize olarak gömer ve aynı baytları ayrı dosya olarak yazar. Üretici hata verirse derleme durur.
import type { Plugin } from 'vite';
import { betikDizesi } from './bildirim.ts';

const SANAL = 'virtual:ucuncu-taraf-lisanslari';
/** Modül listesi paketleme bitince bilinir; metin yerleşene kadar betikte bu dize durur. */
const YER_TUTUCU = '__EQUISET_UCUNCU_TARAF_LISANSLARI__';

/** `isci` Worker paketinin modüllerini toplar; `ana` sayfanınkilerle birleştirip metni yerleştirir. */
export function lisansEklentileri(surum: string, uret: (moduller: string[]) => string): { ana: Plugin; isci: Plugin } {
  const moduller = new Set<string>();
  type Paket = Parameters<Extract<NonNullable<Plugin['generateBundle']>, (...a: never[]) => unknown>>[1];
  const topla = (paket: Paket) => {
    for (const parca of Object.values(paket)) {
      if (parca.type === 'chunk') for (const id of Object.keys(parca.modules)) moduller.add(id);
    }
  };

  return {
    isci: {
      name: 'equiset:lisanslar-isci',
      generateBundle(_secenekler, paket) {
        topla(paket);
      },
    },
    ana: {
      name: 'equiset:lisanslar',
      // Küçültmeden sonra, betiği HTML'e taşıyan vite-plugin-singlefile'dan önce çalışır.
      enforce: 'post',
      // Aynı eklentiyle yapılan önceki derlemenin modülleri yeni listeye karışmasın. Worker paketi ana
      // derlemenin içinde, bu adımdan sonra kurulur.
      buildStart() {
        moduller.clear();
      },
      resolveId: (id) => (id === SANAL ? `\0${SANAL}` : undefined),
      load: (id) => (id === `\0${SANAL}` ? `export default ${JSON.stringify(YER_TUTUCU)};` : undefined),
      generateBundle(_secenekler, paket) {
        topla(paket);
        moduller.delete(`\0${SANAL}`);
        const metin = uret([...moduller]);
        let yerlesen = 0;
        for (const parca of Object.values(paket)) {
          if (parca.type !== 'chunk') continue;
          parca.code = parca.code.replace(new RegExp(`(["'\`])${YER_TUTUCU}\\1`, 'g'), () => {
            yerlesen += 1;
            return betikDizesi(metin);
          });
        }
        if (yerlesen !== 1) throw new Error(`lisans metni betikte ${yerlesen} yere yerleşti, beklenen 1`);
        this.emitFile({ type: 'asset', fileName: `equiset-v${surum}-ucuncu-taraf-lisanslari.txt`, source: metin });
      },
    },
  };
}
