// Vite eklentisi (tasarım §12): bildirim metnini derlemenin gerçek modül listesinden ürettirir, betiğe düz
// dize olarak gömer ve aynı baytları ayrı dosya olarak yazar. Üretici hata verirse derleme durur.
// İngilizce arayüzün metni (çerçevesi İngilizce; Görev 7b) `uretEn` verilirse ikinci sanal modüle
// gömülür ve ikinci bir ayrı dosyaya yazılır.
import type { Plugin } from 'vite';
import { betikDizesi } from './bildirim.ts';

const SANAL = 'virtual:ucuncu-taraf-lisanslari';
const SANAL_EN = 'virtual:ucuncu-taraf-lisanslari-en';
/** Modül listesi paketleme bitince bilinir; metin yerleşene kadar betikte bu dize durur. */
const YER_TUTUCU = '__EQUISET_UCUNCU_TARAF_LISANSLARI__';
const YER_TUTUCU_EN = '__EQUISET_UCUNCU_TARAF_LISANSLARI_EN__';

/** `isci` Worker paketinin modüllerini toplar; `ana` sayfanınkilerle birleştirip metni yerleştirir. */
export function lisansEklentileri(
  surum: string,
  uret: (moduller: string[]) => string,
  uretEn?: (moduller: string[]) => string,
): { ana: Plugin; isci: Plugin } {
  const moduller = new Set<string>();
  type Paket = Parameters<Extract<NonNullable<Plugin['generateBundle']>, (...a: never[]) => unknown>>[1];
  const topla = (paket: Paket) => {
    for (const parca of Object.values(paket)) {
      if (parca.type === 'chunk') for (const id of Object.keys(parca.modules)) moduller.add(id);
    }
  };
  const sanallar: Record<string, string> = { [SANAL]: YER_TUTUCU, [SANAL_EN]: YER_TUTUCU_EN };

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
      resolveId: (id) => (id in sanallar ? `\0${id}` : undefined),
      load: (id) => {
        const ad = id.startsWith('\0') ? id.slice(1) : null;
        return ad !== null && ad in sanallar ? `export default ${JSON.stringify(sanallar[ad])};` : undefined;
      },
      generateBundle(_secenekler, paket) {
        topla(paket);
        moduller.delete(`\0${SANAL}`);
        moduller.delete(`\0${SANAL_EN}`);
        const liste = [...moduller];
        const metin = uret(liste);
        const yerlestir = (yerTutucu: string, m: string): number => {
          let yerlesen = 0;
          for (const parca of Object.values(paket)) {
            if (parca.type !== 'chunk') continue;
            parca.code = parca.code.replace(new RegExp(`(["'\`])${yerTutucu}\\1`, 'g'), () => {
              yerlesen += 1;
              return betikDizesi(m);
            });
          }
          return yerlesen;
        };
        const yerlesen = yerlestir(YER_TUTUCU, metin);
        if (yerlesen !== 1) throw new Error(`lisans metni betikte ${yerlesen} yere yerleşti, beklenen 1`);
        if (uretEn) {
          const metinEn = uretEn(liste);
          const yerlesenEn = yerlestir(YER_TUTUCU_EN, metinEn);
          if (yerlesenEn !== 1) throw new Error(`İngilizce lisans metni betikte ${yerlesenEn} yere yerleşti, beklenen 1`);
          this.emitFile({ type: 'asset', fileName: `equiset-v${surum}-third-party-licenses.txt`, source: metinEn });
        }
        this.emitFile({ type: 'asset', fileName: `equiset-v${surum}-ucuncu-taraf-lisanslari.txt`, source: metin });
      },
    },
  };
}
