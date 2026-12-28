// Kılavuzun iki dili (spec §9; plan Görev 16): her dilin kaynak Markdown'u, görsel klasörü, metin dosyası, PDF adı,
// yöntem kılavuzu ve dizginin sabit metinleri. Görsel üreticisi, PDF derlemesi ve kılavuz testleri dili buradan alır.
// Arayüzün ekran metinleri burada değil, uygulamanın metin kümelerindedir (web/src/metin/{tr,en}.ts).
import path from 'node:path';

export type KilavuzDili = 'tr' | 'en';
export const KILAVUZ_DILLERI: readonly KilavuzDili[] = ['tr', 'en'];

/** Kısım: Roma rakamı (ya da "Ek"), adı, tanıtım cümlesi ve kapsadığı bölüm numaraları. */
export type Kisim = { no: string; ad: string; tanitim: string | null; bolumler: number[] };

export type DilAyari = {
  dil: KilavuzDili;
  /** Depo köküne göre kaynak Markdown. */
  md: string;
  /** Depo köküne göre görsel klasörü (Markdown'daki görsel yolları buna göredir). */
  gorselDizini: string;
  /** Görsel klasöründe, ziyaret edilen ekranların görünür metni (kılavuzdaki alıntılar buna karşı denetlenir). */
  metinDosyasi: string;
  /** PDF'in dosya adı. */
  pdfAdi: (surum: string) => string;
  /** docs/ altındaki yöntem kılavuzu: Markdown'daki bağlantı `[docs/<dosya>](<dosya>#…)`. */
  yontemDosyasi: string;
  /** Typst `text(lang: …)`; şablonun sabit etiketleri de bu dile göre seçilir. */
  typstDili: string;
  kisimlar: Kisim[];
  aylar: readonly string[];
  /** Künyedeki telif ve lisans cümlesi (LICENSE, docs/LICENSE); yılı telif yılıdır. */
  lisansCumlesi: string;
  /** Değiştirilmiş örnek dosyadan alınan görselin altındaki eğik not (birebir). */
  varyantNotu: string;
  /** Bölüm başlığında ekran adımı: "Adım 2 · Bilgiler" / "Step 2 · Variables". */
  adimBasligi: RegExp;
};

const DILLER: Record<KilavuzDili, DilAyari> = {
  tr: {
    dil: 'tr',
    md: 'docs/kullanim-kilavuzu.md',
    gorselDizini: 'docs/kullanim-kilavuzu/gorseller',
    metinDosyasi: 'metinler.json',
    pdfAdi: (surum) => `equiset-kullanim-kilavuzu-v${surum}.pdf`,
    yontemDosyasi: 'kilavuz.md',
    typstDili: 'tr',
    kisimlar: [
      { no: 'I', ad: 'Başlarken', tanitim: "Equiset'in ne yaptığı ve katılımcı listenizin nasıl hazırlanacağı.", bolumler: [1, 2] },
      { no: 'II', ad: 'Adım adım', tanitim: 'Dosyayı seçmekten sonucu okumaya kadar programın beş ekranı.', bolumler: [3, 4, 5, 6] },
      {
        no: 'III',
        ad: 'Sonuçlar ve sonrası',
        tanitim: 'Excel çıktısını okumak, atamayı yeniden üretmek ve ayarları yeniden kullanmak.',
        bolumler: [7, 8],
      },
      { no: 'Ek', ad: 'Ekler', tanitim: null, bolumler: [9, 10] },
    ],
    aylar: ['Ocak', 'Şubat', 'Mart', 'Nisan', 'Mayıs', 'Haziran', 'Temmuz', 'Ağustos', 'Eylül', 'Ekim', 'Kasım', 'Aralık'],
    lisansCumlesi: '© 2026 Kubilay Erişlik. Bu kılavuz CC BY 4.0 lisansıyla paylaşılmıştır. Equiset MIT lisanslıdır.',
    varyantNotu: 'Örnek dosyanın bu durumu göstermek için değiştirilmiş bir kopyası.',
    adimBasligi: /^(Adım [^·]+?)\s*·\s*(.+)$/,
  },
  en: {
    dil: 'en',
    md: 'docs/user-guide.md',
    gorselDizini: 'docs/user-guide/images',
    metinDosyasi: 'texts.json',
    pdfAdi: (surum) => `equiset-user-guide-v${surum}.pdf`,
    yontemDosyasi: 'guide.md',
    typstDili: 'en',
    kisimlar: [
      { no: 'I', ad: 'Getting started', tanitim: 'What Equiset does and how to prepare your participant list.', bolumler: [1, 2] },
      { no: 'II', ad: 'Step by step', tanitim: 'The five screens of the program, from choosing the file to reading the result.', bolumler: [3, 4, 5, 6] },
      {
        no: 'III',
        ad: 'Results and after',
        tanitim: 'Reading the Excel output, reproducing the assignment and reusing the settings.',
        bolumler: [7, 8],
      },
      { no: 'App.', ad: 'Appendices', tanitim: null, bolumler: [9, 10] },
    ],
    aylar: ['January', 'February', 'March', 'April', 'May', 'June', 'July', 'August', 'September', 'October', 'November', 'December'],
    lisansCumlesi: '© 2026 Kubilay Erişlik. This guide is licensed under CC BY 4.0. Equiset is licensed under MIT.',
    varyantNotu: 'A copy of the sample file, changed to show this situation.',
    adimBasligi: /^(Steps? [^·]+?)\s*·\s*(.+)$/,
  },
};

export function dilAyari(dil: KilavuzDili = 'tr'): DilAyari {
  return DILLER[dil];
}

/** `tr`/`en` değilse hata. */
export function dilOku(deger: string | undefined, kaynak: string): KilavuzDili {
  const d = deger === undefined || deger.trim() === '' ? 'tr' : deger.trim();
  if (d !== 'tr' && d !== 'en') throw new Error(`${kaynak}: kılavuz dili "tr" ya da "en" olmalı, bulunan: "${d}"`);
  return d;
}

/** Markdown yolunun (mutlak) dili; tablodaki iki dosyadan biri değilse `undefined`. */
export function mdDili(mdYolu: string, depoKoku: string): KilavuzDili | undefined {
  const goreli = path.relative(depoKoku, mdYolu).split(path.sep).join('/');
  return KILAVUZ_DILLERI.find((d) => DILLER[d].md === goreli);
}
