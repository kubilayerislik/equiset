// Kılavuz görsellerinin kalıcı yerleşim denetimi: dar pencerede alınan her görsel, aynı ekranın 1280 px'teki
// yerleşimiyle karşılaştırılır. "Aynı yerleşim" = öğe kümesi, öğelerin sırası, satır ve sütun yerleri aynı;
// satır kırılmaları da varsayılan olarak aynı olmalı. Saf modül: ölçümleri üretici (gorseller.gorsel.ts) verir.
import { isDeepStrictEqual } from 'node:util';

export type Kutu = { x1: number; y1: number; x2: number; y2: number };

/**
 * Ölçülen öğe (belge sırasıyla). Metinde kutunun kendisi ilk satırın kutusudur (rozet başlığın hizasında
 * kalıyor mu?), `tam` ise bütün satırların kutusudur (düğme paragrafın yanında mı, altında mı?); ikisi de
 * karşılaştırılır. Denetim ve resimde ikisi aynıdır. `satirlar`: metnin ekrandaki satırları.
 */
export type Oge = Kutu & {
  tur: string;
  satirlar: string[];
  /** `<p>` içindeki, denetim (düğme, alan) barındırmayan metin. */
  paragraf: boolean;
  tam: Kutu;
};

/** Bir penceredeki ölçüm: kırpılan bölgenin yatay sınırları ve içindeki öğeler (aynı koordinatlarda). */
export type Olcum = { bolge: { x1: number; x2: number }; ogeler: Oge[] };

/**
 * Öğenin yatay merkezi (kırpılan bölge genişliğinin oranı) bundan çok kayarsa sütunu değişmiş sayılır. Sola
 * yaslı, genişliği değişmeyen öğeler bölge daraldıkça kendiliğinden kayar: en çoğu sonuc-grafik'teki
 * "Kontrol" (0,133). %15'lik kayma ise yakalanmalı.
 */
const SUTUN_KAYMASI = 0.14;

/** Hata iletisindeki ad. */
const kimlik = (o: Oge): string => `${o.tur} "${o.satirlar.join(' ').replace(/\s+/g, ' ').trim()}"`;
/** Satırların nereden bölündüğünden bağımsız metin: tirede ("a-" | "b") ya da sözcük içinde bölünme boşluk eklemez. */
const metin = (o: Oge): string => o.satirlar.join('').replace(/[\s\u00ad]+/g, '');

/** `a`nın `b`ye göre yeri: aynı satırda (dikeyde yarıdan çok örtüşen) solunda/sağında/üst üste; yoksa üstünde/altında. */
function yer(a: Kutu, b: Kutu): string {
  const ortusme = Math.min(a.y2, b.y2) - Math.max(a.y1, b.y1);
  if (ortusme > Math.min(a.y2 - a.y1, b.y2 - b.y1) / 2) {
    if (a.x2 <= b.x1 + 1) return 'yan yana, solunda';
    if (b.x2 <= a.x1 + 1) return 'yan yana, sağında';
    return 'aynı satırda, üst üste';
  }
  return a.y1 + a.y2 < b.y1 + b.y2 ? 'üstünde' : 'altında';
}

/** Öğelerin yatay merkezleri, kırpılan bölgenin genişliğine oranla; ölçülemeyen değer hatadır (NaN karşılaştırmadan geçmez). */
function merkezler(ad: string, { bolge, ogeler }: Olcum): number[] {
  const genislik = bolge.x2 - bolge.x1;
  if (!(genislik > 0)) throw new Error(`${ad}: kırpılan bölgenin genişliği ölçülemedi (${genislik})`);
  return ogeler.map((o) => {
    if (![o, o.tam].every((k) => [k.x1, k.y1, k.x2, k.y2].every(Number.isFinite))) {
      throw new Error(`${ad}: ${kimlik(o)} öğesinin kutusu ölçülemedi`);
    }
    return ((o.x1 + o.x2) / 2 - bolge.x1) / genislik;
  });
}

/**
 * `genis` (1280 px) ile `dar` (görselin penceresi) ölçümlerini karşılaştırır; fark varsa görseli, metni ve
 * iki hâli yazan hatayla durur. `izin` ("paragraf içi satır kırılması serbest") yalnızca genişte zaten çok
 * satırlı olan paragrafların kırılmasını serbest bırakır; kullanılmayan izin de hatadır.
 * `komsuIzni` (yalnız izinli görseller; Görev 31 A, düzeltme turu 3): satır kırılması izinle değişen bir
 * paragrafın komşusu, o paragrafın yanından üstüne ya da altına geçebilir (ve tersi). Başka göreli konum
 * farkları ve paragrafla ilgisi olmayan öğe çiftleri yine durdurur.
 */
export function yerlesimKarsilastir(
  ad: string,
  genisOlcum: Olcum,
  darOlcum: Olcum,
  izin: boolean,
  komsuIzni = false,
): { paragrafFarki: number } {
  if (komsuIzni && !izin) throw new Error(`${ad}: komşu izni yalnız kırılma izniyle birlikte verilir`);
  const [genis, dar] = [genisOlcum.ogeler, darOlcum.ogeler];
  if (genis.length === 0) throw new Error(`${ad}: hiç öğe ölçülmedi`);
  for (let i = 0; i < Math.max(genis.length, dar.length); i++) {
    const [g, d] = [genis[i], dar[i]];
    if (!g || !d || g.tur !== d.tur || metin(g) !== metin(d)) {
      throw new Error(`${ad}: ${i + 1}. öğe farklı: 1280 px ${g ? kimlik(g) : 'yok'}, dar ${d ? kimlik(d) : 'yok'}`);
    }
  }
  const farklar: string[] = [];
  let paragrafFarki = 0;
  /** Satır kırılması izinle değişen paragrafların sırası. */
  const kirilan = new Set<number>();
  genis.forEach((g, i) => {
    const d = dar[i] as Oge;
    if (g.satirlar.join('\n') === d.satirlar.join('\n')) return;
    if (izin && g.paragraf && d.paragraf && g.satirlar.length > 1 && d.satirlar.length > 1) {
      paragrafFarki++;
      kirilan.add(i);
    } else farklar.push(`satır kırılması: 1280 px "${g.satirlar.join(' | ')}", dar "${d.satirlar.join(' | ')}"`);
  });
  /** Yan yana ↔ üstünde/altında geçişi (komşu izninin kapsadığı tek fark). */
  const yandanDikeye = (once: string, sonra: string): boolean => {
    const yan = (s: string) => s.startsWith('yan yana');
    const dikey = (s: string) => s === 'üstünde' || s === 'altında';
    return (yan(once) && dikey(sonra)) || (dikey(once) && yan(sonra));
  };
  const [mg, md] = [merkezler(ad, genisOlcum), merkezler(ad, darOlcum)];
  genis.forEach((g, i) => {
    const d = dar[i] as Oge;
    if (Math.abs((mg[i] as number) - (md[i] as number)) > SUTUN_KAYMASI) farklar.push(`sütunu değişti: ${kimlik(g)}`);
    for (let k = i + 1; k < genis.length; k++) {
      const [g2, d2] = [genis[k] as Oge, dar[k] as Oge];
      const fark = (once: string, sonra: string, not = ''): boolean => {
        if (once !== sonra && komsuIzni && (kirilan.has(i) || kirilan.has(k)) && yandanDikeye(once, sonra)) return true;
        if (once !== sonra) farklar.push(`${kimlik(g)}, ${kimlik(g2)} öğesinin 1280 px'te ${once}, dar pencerede ${sonra}${not}`);
        return once !== sonra;
      };
      // Önce ilk satırlar; aynıysa metnin tamamı (paragrafın sonraki satırının yanındaki düğme altına inmiş olabilir).
      if (!fark(yer(g, g2), yer(d, d2))) fark(yer(g.tam, g2.tam), yer(d.tam, d2.tam), ' (bütün satırlarıyla)');
    }
  });
  if (farklar.length > 0) {
    const kalan = farklar.length > 6 ? `\n  … ve ${farklar.length - 6} fark daha` : '';
    throw new Error(`${ad}: yerleşim 1280 px ile aynı değil\n  ${farklar.slice(0, 6).join('\n  ')}${kalan}`);
  }
  if (izin && paragrafFarki === 0) throw new Error(`${ad}: satır kırılması izni kullanılmadı; izin listesinden çıkarın`);
  return { paragrafFarki };
}

/** Ölçümden önce pencere gerçekten beklenen genişlikte olmalı; yoksa dar pencere kendisiyle karşılaştırılır. */
export function pencereDenetle(ad: string, olculen: number, beklenen: number): void {
  if (olculen !== beklenen) throw new Error(`${ad}: pencere ${olculen} px, ${beklenen} px bekleniyordu`);
}

/**
 * Yeniden dizilim (ör. genişliğine göre çizilen grafik) bitene kadar ölçer: art arda iki ölçüm aynı olunca
 * onu döndürür; `enCok` ölçümde durulmazsa hata verir. `bekle` iki ölçümün arasında çağrılır.
 */
export async function duraganOlc<T>(ad: string, olc: () => Promise<T>, bekle: () => Promise<void>, enCok = 50): Promise<T> {
  let onceki = await olc();
  for (let i = 1; i < enCok; i++) {
    await bekle();
    const simdi = await olc();
    if (isDeepStrictEqual(simdi, onceki)) return simdi;
    onceki = simdi;
  }
  throw new Error(`${ad}: yerleşim ${enCok} ölçümde durulmadı`);
}

/** Hiç karşılaştırılmayan görsellere verilmiş (bayat) izinler. */
export function kullanilmayanIzinler(izinler: string[], karsilastirilan: string[]): string[] {
  return izinler.filter((ad) => !karsilastirilan.includes(ad));
}
