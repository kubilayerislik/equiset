// Kılavuz görsellerinin kalıcı yerleşim denetimi: dar pencerede alınan her görsel, aynı ekranın 1280 px'teki
// yerleşimiyle karşılaştırılır. "Aynı yerleşim" = öğe kümesi, öğelerin sırası, satır ve sütun yerleri aynı;
// satır kırılmaları da varsayılan olarak aynı olmalı. Saf modül: ölçümleri üretici (gorseller.gorsel.ts) verir.

/**
 * Ölçülen öğe (belge sırasıyla). Metinde kutu, metnin ilk satırının kutusudur: izinli bir paragraf uzasa
 * da öğelerin birbirine göre yeri değişmiş sayılmaz. `satirlar`: metnin ekrandaki satırları.
 */
export type Oge = {
  tur: string;
  satirlar: string[];
  /** `<p>` içindeki, denetim (düğme, alan) barındırmayan metin. */
  paragraf: boolean;
  x1: number;
  y1: number;
  x2: number;
  y2: number;
};

/** Öğenin yatay merkezi (bölge genişliğinin oranı) bundan çok kayarsa sütunu değişmiş sayılır. */
const SUTUN_KAYMASI = 0.2;

const metin = (o: Oge): string => o.satirlar.join(' ').replace(/\s+/g, ' ').trim();
const kimlik = (o: Oge): string => `${o.tur} "${metin(o)}"`;

/** `a`nın `b`ye göre yeri: aynı satırda (dikeyde yarıdan çok örtüşen) solunda/sağında/üst üste; yoksa üstünde/altında. */
function yer(a: Oge, b: Oge): string {
  const ortusme = Math.min(a.y2, b.y2) - Math.max(a.y1, b.y1);
  if (ortusme > Math.min(a.y2 - a.y1, b.y2 - b.y1) / 2) {
    if (a.x2 <= b.x1 + 1) return 'yan yana, solunda';
    if (b.x2 <= a.x1 + 1) return 'yan yana, sağında';
    return 'aynı satırda, üst üste';
  }
  return a.y1 + a.y2 < b.y1 + b.y2 ? 'üstünde' : 'altında';
}

/** Öğelerin yatay merkezleri, bütün öğelerin kapladığı genişliğe oranla. */
function merkezler(ogeler: Oge[]): number[] {
  const sol = Math.min(...ogeler.map((o) => o.x1));
  const sag = Math.max(...ogeler.map((o) => o.x2));
  return ogeler.map((o) => ((o.x1 + o.x2) / 2 - sol) / (sag - sol));
}

/**
 * `genis` (1280 px) ile `dar` (görselin penceresi) ölçümlerini karşılaştırır; fark varsa görseli, metni ve
 * iki hâli yazan hatayla durur. `izin` ("paragraf içi satır kırılması serbest") yalnızca genişte zaten çok
 * satırlı olan paragrafların kırılmasını serbest bırakır; kullanılmayan izin de hatadır.
 */
export function yerlesimKarsilastir(ad: string, genis: Oge[], dar: Oge[], izin: boolean): { paragrafFarki: number } {
  if (genis.length === 0) throw new Error(`${ad}: hiç öğe ölçülmedi`);
  for (let i = 0; i < Math.max(genis.length, dar.length); i++) {
    const [g, d] = [genis[i], dar[i]];
    if (!g || !d || kimlik(g) !== kimlik(d)) {
      throw new Error(`${ad}: ${i + 1}. öğe farklı: 1280 px ${g ? kimlik(g) : 'yok'}, dar ${d ? kimlik(d) : 'yok'}`);
    }
  }
  const farklar: string[] = [];
  let paragrafFarki = 0;
  genis.forEach((g, i) => {
    const d = dar[i] as Oge;
    if (g.satirlar.join('\n') === d.satirlar.join('\n')) return;
    if (izin && g.paragraf && d.paragraf && g.satirlar.length > 1 && d.satirlar.length > 1) paragrafFarki++;
    else farklar.push(`satır kırılması: 1280 px "${g.satirlar.join(' | ')}", dar "${d.satirlar.join(' | ')}"`);
  });
  const [mg, md] = [merkezler(genis), merkezler(dar)];
  genis.forEach((g, i) => {
    if (Math.abs((mg[i] as number) - (md[i] as number)) > SUTUN_KAYMASI) farklar.push(`sütunu değişti: ${kimlik(g)}`);
    for (let k = i + 1; k < genis.length; k++) {
      const once = yer(g, genis[k] as Oge);
      const sonra = yer(dar[i] as Oge, dar[k] as Oge);
      if (once !== sonra) farklar.push(`${kimlik(g)}, ${kimlik(genis[k] as Oge)} öğesinin 1280 px'te ${once}, dar pencerede ${sonra}`);
    }
  });
  if (farklar.length > 0) {
    const kalan = farklar.length > 6 ? `\n  … ve ${farklar.length - 6} fark daha` : '';
    throw new Error(`${ad}: yerleşim 1280 px ile aynı değil\n  ${farklar.slice(0, 6).join('\n  ')}${kalan}`);
  }
  if (izin && paragrafFarki === 0) throw new Error(`${ad}: satır kırılması izni kullanılmadı; izin listesinden çıkarın`);
  return { paragrafFarki };
}

/** Hiç karşılaştırılmayan görsellere verilmiş (bayat) izinler. */
export function kullanilmayanIzinler(izinler: string[], karsilastirilan: string[]): string[] {
  return izinler.filter((ad) => !karsilastirilan.includes(ad));
}
