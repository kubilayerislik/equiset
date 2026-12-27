// WasmIstemcisi çekirdeği: Vite'a özgü içe aktarma yoktur (yalnız tip içe aktarımları),
// böylece sahte bir kanal ile Node'un yerleşik test koşucusunda sınanabilir.
import type { EksikSayisiView, InspectResult, SonucAlfaView, SonucView } from './generated/wasm-pkg/equiset_wasm';
import type { Istek, Yanit } from './protocol';
import type { Alfa } from './tipler/cekirdek/Alfa';
import type { AllocationConfig } from './tipler/cekirdek/AllocationConfig';
import type { HataAlanlari } from './tipler/cekirdek/HataAlanlari';
import type { HataKodu } from './tipler/cekirdek/HataKodu';
import type { KalanKisi } from './tipler/cekirdek/KalanKisi';
import type { KalanKisiIstegi } from './tipler/cekirdek/KalanKisiIstegi';
import type { Sablon } from './tipler/cekirdek/Sablon';
import type { SablonEslesmesi } from './tipler/cekirdek/SablonEslesmesi';
import type { SheetSchema } from './tipler/cekirdek/SheetSchema';
import { en } from './metin/en.ts';
import type { Metinler } from './metin/tipler.ts';
import { tr } from './metin/tr.ts';

/** Çekirdekte iki dilde kurulmuş teknik ayrıntı; arayüz kendi diline göre seçer. */
export type HataAyrintisi = { tr: string; en: string };

/** Boş hata alanları (alanı olmayan hata; arayüzün kendisinin kurduğu çekirdek hatası). */
export function bosAlanlar(): HataAlanlari {
  return {
    satir: null,
    sutun: null,
    ornekler: [],
    n_t: null,
    n_c: null,
    n: null,
    sayfa: null,
    denenen: [],
    sayfalar: [],
    ayrinti_anahtari: null,
    gosterge: null,
    sinir: null,
    a: null,
    p05_yeter: null,
    diger_sutunlar: [],
    nokta: [],
    virgul: [],
  };
}

/**
 * Dışarıdan gelen alanlar: eksik (`undefined`) alan boş sayılır (Görev 4 gözden geçirmesi M1).
 * Bilinmeyen alanlar olduğu gibi kalır.
 */
export function alanlariTamamla(alanlar: unknown): HataAlanlari {
  const bos = bosAlanlar();
  if (!alanlar || typeof alanlar !== 'object') return bos;
  const a = alanlar as Record<string, unknown>;
  const sonuc: Record<string, unknown> = { ...a };
  for (const [anahtar, deger] of Object.entries(bos)) {
    if (a[anahtar] === undefined) sonuc[anahtar] = deger;
  }
  return sonuc as HataAlanlari;
}

/**
 * Çekirdeğin (WASM'ın) yapılı hatası (spec §6): kod, iletinin kurulduğu alanlar ve iki dilde
 * ayrıntı. WASM `{ kod, alanlar, ayrinti_tr, ayrinti_en }` atar; `isciHataYaniti` bu biçime çevirir.
 */
export type CekirdekHatasi = { kod: HataKodu; alanlar: HataAlanlari; ayrinti: HataAyrintisi };

/**
 * Web tarafının ürettiği hata (Worker, istemci, ekranlar): tek metin ayrıntı. Ayrıntıyı web
 * katmanı kendi metin kümesinden kurduysa İngilizcesi `ayrintiEn`'dedir (`ayrinti` Türkçe);
 * alttaki iletiyi (ör. `Error`) taşıyan ayrıntı iki dilde aynıdır.
 */
export type IstemciHatasi = { kod: string; ayrinti: string; ayrintiEn?: string };

/** Web katmanının metin kümesinden kurduğu teknik ayrıntı, iki dilde (`IstemciHatasi`). */
export function ikiDilde(f: (m: Metinler) => string): { ayrinti: string; ayrintiEn: string } {
  return { ayrinti: f(tr), ayrintiEn: f(en) };
}

export type WasmIstemciHatasi = CekirdekHatasi | IstemciHatasi;

/** Çekirdeğin yapılı hatası mı (ayrıntısı iki dilde). */
export function cekirdekHatasiMi(h: WasmIstemciHatasi): h is CekirdekHatasi {
  return typeof h.ayrinti === 'object';
}

/** İstemcinin kendisinin ürettiği hata kodları (wasm kodlarına ek olarak). */
export const ISTEMCI_HATA_KODLARI = {
  /** Worker oluşturulamadı (yapıcı istisna attı). */
  WORKER_ACILAMADI: 'WORKER_ACILAMADI',
  /** Worker'da `error` ya da `messageerror` olayı ya da WASM tuzağı (`isciBozuldu`). */
  WORKER_HATASI: 'WORKER_HATASI',
  /** Worker süresi içinde `hazir` göndermedi. */
  BASLATMA_ZAMAN_ASIMI: 'BASLATMA_ZAMAN_ASIMI',
  /** İstemci daha önce çöktü; yeni istek gönderilmez. */
  ISTEMCI_KAPALI: 'ISTEMCI_KAPALI',
  /** `postMessage` istisna attı (ör. ayrılmış ArrayBuffer → DataCloneError). */
  ILETI_GONDERILEMEDI: 'ILETI_GONDERILEMEDI',
  /** Bir atama çalışırken yeni atama komutu verildi (Görev 3). */
  IS_SURUYOR: 'IS_SURUYOR',
  /** Çalışan iş kullanıcı tarafından iptal edildi (Görev 3). */
  IPTAL_EDILDI: 'IPTAL_EDILDI',
} as const;

export const BASLATMA_ZAMAN_ASIMI_MS = 10_000;

/** Worker'ın istemciye görünen yüzü; gerçek Worker wasm-client.ts'te bağlanır. */
export interface IsciKanali {
  gonder(m: Istek, aktar: Transferable[]): void;
  kapat(): void;
  /**
   * Dinleyicileri kurar; yeniden çağrılırsa öncekilerin yerine geçer. `hata`nın ayrıntısını
   * kanal kendi metin kümesinden kurduysa İngilizcesi `ayrintiEn`'dedir (`IstemciHatasi`).
   */
  dinle(d: { ileti(y: Yanit): void; hata(ayrinti: string, ayrintiEn?: string): void }): void;
}

export type KanalAcici = () => { kanal: IsciKanali; wasm: ArrayBuffer };

type Bekleyen = {
  coz: (v: never) => void;
  reddet: (h: WasmIstemciHatasi) => void;
  ilerleme?: (p: AtamaIlerlemesi) => void;
  /** Worker'da kurulum aşamasındaki iş (analizKur ya da `kurulumBitti` gelmemiş atama). */
  kurulum?: boolean;
  analizKur?: boolean;
  kurulumBitti?: () => void;
};

export type AtamaIlerlemesi = { cekim: number; enIyiM: number | null; kabul: boolean };

/**
 * Atama sonucu; üç metin alanı çekirdeğin `serde_json` çıktısıdır ve burada ayrıştırılmaz
 * (çağıran ayrıştırır).
 */
export type AtamaGeriCagrilari = {
  ilerleme: (p: AtamaIlerlemesi) => void;
  /** Worker `new Atayici`yı bitirdi; ilk dilimden önce çağrılır (bundan sonra iptal mesajla yapılır). */
  kurulumBitti?: () => void;
};

/** Hatırlanan son analiz girdisi (ANALIZ_YOK'ta yeniden kurmak için). */
type AnalizGirdisi = { dosya: ArrayBuffer; sayfa: string; baslikSatiri: number };

export type AtamaSonucu = {
  /** JSON metni: `BalanceReport` (tipler/cekirdek/BalanceReport.ts); yalnızca dengelenen bilgiler. */
  rapor: string;
  /** JSON metni: `Uyari[]` (tipler/cekirdek/Uyari.ts). */
  uyarilar: string;
  /** JSON metni: `KriterOzeti` (tipler/cekirdek/KriterOzeti.ts). */
  kriter: string;
  /** JSON metni: `GrafikDegeri[]` (tipler/cekirdek/GrafikDegeri.ts), Türkçe ekranın biçiminde. */
  grafik_tr: string;
  /** Aynısı İngilizce ekranın biçiminde (İngilizce APA: "33.3%", "0.250", ".457"; Görev 15a). */
  grafik_en: string;
  /**
   * Her α için (0.05, 0.01, 0.001) sonuç çalışma kitabı (`xlsx`) ve APA tabloları (`apa`,
   * JSON metni: `{ tr_virgul, tr_nokta, en }`, her biri tipler/cekirdek/ApaTablosu.ts).
   */
  sonuclar: SonucAlfaView[];
  /**
   * Eksik bilgi yüzünden gruplara alınmayanların sütun başına sayısı (Görev 32): yalnızca "gruplara
   * alma" yönteminde dolar; dosya sırasıyla, yalnızca eksiği olan sütunlar.
   */
  eksik_sayilari: EksikSayisiView[];
};

/** Ölçüm işareti (yalnız ilk başlatma için); performance yoksa ya da işaret zaten varsa hiçbir şey yapmaz. */
function olcumIsaretle(ad: string): void {
  try {
    const p = (globalThis as { performance?: Performance }).performance;
    if (typeof p?.mark === 'function' && p.getEntriesByName(ad).length === 0) p.mark(ad);
  } catch {
    // Ölçüm davranışı asla değiştirmez.
  }
}

let varsayilanAcici: KanalAcici | null = null;

/** wasm-client.ts gerçek Blob Worker açıcısını burada kaydeder. */
export function varsayilanKanalAciciniAyarla(ac: KanalAcici): void {
  varsayilanAcici = ac;
}

export function hataMetni(h: unknown): string {
  return h instanceof Error ? `${h.name}: ${h.message}` : String(h);
}

/**
 * Worker'da yakalanan istisnanın yanıtı. Tipli hata olağan `hata` yanıtıdır: WASM'ın yapılı
 * hatası (`{ kod, alanlar, ayrinti_tr, ayrinti_en }`) `CekirdekHatasi`'na, Worker'ın kendi
 * hatası (`{ kod, ayrinti }`, ör. ANALIZ_YOK) `IstemciHatasi`'na çevrilir. Başka her istisna
 * (ör. WASM tuzağında `RuntimeError`) WASM örneğinin bozulmuş olabileceği anlamına gelir:
 * `isciBozuldu` döner ve Worker kapanır.
 */
export function isciHataYaniti(id: number | null, h: unknown): Yanit {
  if (h && typeof h === 'object' && 'kod' in h && typeof (h as { kod: unknown }).kod === 'string') {
    if ('alanlar' in h) {
      const w = h as { kod: HataKodu; alanlar: unknown; ayrinti_tr?: unknown; ayrinti_en?: unknown };
      const ayrinti = { tr: String(w.ayrinti_tr ?? ''), en: String(w.ayrinti_en ?? '') };
      return { tur: 'hata', id, kod: w.kod, alanlar: alanlariTamamla(w.alanlar), ayrinti };
    }
    const { kod, ayrinti, ayrintiEn } = h as { kod: string; ayrinti?: unknown; ayrintiEn?: unknown };
    return {
      tur: 'hata',
      id,
      kod,
      ayrinti: String(ayrinti ?? ''),
      ...(typeof ayrintiEn === 'string' ? { ayrintiEn } : {}),
    };
  }
  return { tur: 'isciBozuldu', ayrinti: hataMetni(h) };
}

/** `hata` yanıtının hata nesnesi (yanıtın `tur` ve `id` alanları olmadan). */
function yanittakiHata(y: Extract<Yanit, { tur: 'hata' }>): WasmIstemciHatasi {
  const { tur: _tur, id: _id, ...hata } = y;
  return hata;
}

/**
 * Worker'ın `atamaBitti` yanıtı ve aktarım listesi: her α'nın iki dildeki xlsx tamponu (altı
 * ayrı tampon) kopyalanmadan aktarılır.
 */
export function atamaBittiYaniti(id: number, s: SonucView): [Yanit, Transferable[]] {
  return [
    {
      tur: 'atamaBitti',
      id,
      rapor: s.rapor,
      uyarilar: s.uyarilar,
      kriter: s.kriter,
      grafik_tr: s.grafik_tr,
      grafik_en: s.grafik_en,
      sonuclar: s.sonuclar,
      eksik_sayilari: s.eksik_sayilari,
    },
    s.sonuclar.flatMap((o) => [o.xlsx_tr.buffer as ArrayBuffer, o.xlsx_en.buffer as ArrayBuffer]),
  ];
}

function cspIhlaliKaydet(yonerge: string, engellenen: string): void {
  (globalThis as { window?: Window }).window?.__cspIhlalleri?.push({ yonerge, engellenen });
}

type Kuyrukta = {
  kur: (id: number) => Istek;
  aktar: Transferable[];
  coz: (v: never) => void;
  reddet: (h: WasmIstemciHatasi) => void;
  ilerleme?: (p: AtamaIlerlemesi) => void;
  /** Kimlik atandığında (kuyruktan çıkınca) çağrılır. */
  idAta?: (id: number) => void;
  kurulum?: boolean;
  analizKur?: boolean;
  kurulumBitti?: () => void;
};

type IstekSecenekleri = {
  /** Atama isteği: tek geçerli iş olarak izlenir. */
  atama?: AtamaGeriCagrilari;
  /** Worker'da kurulum aşaması vardır; iptal Worker'ı yeniden açar. */
  kurulum?: boolean;
  analizKur?: boolean;
};

export type DurumBilgisi = { durum: IstemciDurumu; yenidenBaslatiliyor: boolean };

export type IstemciDurumu = 'baslatiliyor' | 'hazir' | 'kapali';

export class WasmIstemcisi {
  /** Worker `hazir` dediğinde sürümle çözülür; başlatma hatasında reddedilir. */
  readonly hazir: Promise<string>;
  private surumMetni = '';
  private durumDegeri: IstemciDurumu = 'baslatiliyor';
  private kanal: IsciKanali;
  private readonly acici: KanalAcici | null;
  private readonly zamanAsimiMs: number;
  private yenidenAciliyor = false;
  /** Son başarılı analizKur girdisi (bayt kopyası); ANALIZ_YOK'ta yeniden kurulur. */
  private sonAnaliz: AnalizGirdisi | null = null;
  /** Her kullanıcı `analizKur` çağrısında artar; ANALIZ_YOK yeniden denemesi eski dosyayı kurmasın diye. */
  private analizNesli = 0;
  private surenKullaniciAnalizi: Promise<void> | null = null;
  private ortukKurulum: { nesil: number; p: Promise<void> } | null = null;
  private durumDinleyicileri: ((d: DurumBilgisi) => void)[] = [];
  private kalanSayaci = 0;
  private sonKalanNo = 0;
  private sonrakiId = 1;
  private readonly bekleyenler = new Map<number, Bekleyen>();
  private bekleyenKuyruk: Kuyrukta[] = [];
  private baslatmaNedeni: WasmIstemciHatasi | null = null;
  private kapanmaNedeni: WasmIstemciHatasi | null = null;
  private kapanmaDinleyicileri: ((neden: WasmIstemciHatasi) => void)[] = [];
  private hazirCoz!: (surum: string) => void;
  private hazirReddet!: (h: WasmIstemciHatasi) => void;
  /** Çalışan (ya da hazır öncesi kuyruktaki) tek atama. */
  private atama: { id: number | null; kuyruk: Kuyrukta } | null = null;
  private sayac: ReturnType<typeof setTimeout> | undefined;

  private constructor(kanal: IsciKanali, wasm: ArrayBuffer, zamanAsimiMs: number, acici: KanalAcici | null) {
    olcumIsaretle('equiset-baslangic');
    this.kanal = kanal;
    this.acici = acici;
    this.zamanAsimiMs = zamanAsimiMs;
    this.hazir = new Promise((coz, reddet) => {
      this.hazirCoz = coz;
      this.hazirReddet = reddet;
    });
    // Kimse beklemese bile yakalanmamış ret olmasın.
    this.hazir.catch(() => {});
    this.kanalBaslat(kanal, wasm);
  }

  /** Kanalı dinlemeye alır, başlatma sayacını kurar ve `baslat` gönderir (ilk açılış ve yeniden açılış). */
  private kanalBaslat(kanal: IsciKanali, wasm: ArrayBuffer): void {
    clearTimeout(this.sayac);
    this.sayac = setTimeout(
      () =>
        this.coktu({
          kod: ISTEMCI_HATA_KODLARI.BASLATMA_ZAMAN_ASIMI,
          ...ikiDilde((m) => m.teknik.zamanAsimi(this.zamanAsimiMs)),
        }),
      this.zamanAsimiMs,
    );
    // Eski (kapatılmış) kanaldan geç kalan iletiler yok sayılır.
    kanal.dinle({
      ileti: (y) => {
        if (kanal === this.kanal) this.yanitIsle(y);
      },
      hata: (ayrinti, ayrintiEn) => {
        if (kanal === this.kanal)
          this.coktu({
            kod: ISTEMCI_HATA_KODLARI.WORKER_HATASI,
            ayrinti,
            ...(ayrintiEn === undefined ? {} : { ayrintiEn }),
          });
      },
    });
    try {
      kanal.gonder({ tur: 'baslat', wasm }, [wasm]);
    } catch (h) {
      this.coktu({ kod: ISTEMCI_HATA_KODLARI.ILETI_GONDERILEMEDI, ayrinti: hataMetni(h) });
    }
  }

  /** Worker'ı açar ve hemen döner; hazır olma `hazir` sözüyle izlenir. */
  static olustur(
    ac: KanalAcici | null = varsayilanAcici,
    zamanAsimiMs: number = BASLATMA_ZAMAN_ASIMI_MS,
  ): WasmIstemcisi {
    let acilan: { kanal: IsciKanali; wasm: ArrayBuffer };
    try {
      if (!ac) throw new Error('Worker açıcısı kayıtlı değil');
      acilan = ac();
    } catch (h) {
      return WasmIstemcisi.basarisiz({ kod: ISTEMCI_HATA_KODLARI.WORKER_ACILAMADI, ayrinti: hataMetni(h) });
    }
    return new WasmIstemcisi(acilan.kanal, acilan.wasm, zamanAsimiMs, ac);
  }

  /** Worker hiç açılamadıysa: baştan kapalı, başlatma hatalı istemci. */
  private static basarisiz(neden: WasmIstemciHatasi): WasmIstemcisi {
    const bos: IsciKanali = { gonder() {}, kapat() {}, dinle() {} };
    const i = new WasmIstemcisi(bos, new ArrayBuffer(0), 0x7fffffff, null);
    i.coktu(neden);
    return i;
  }

  /** Faz 0 sarmalayıcısı: `olustur` + `hazir`ı bekler. */
  static async baslat(
    ac: KanalAcici | null = varsayilanAcici,
    zamanAsimiMs: number = BASLATMA_ZAMAN_ASIMI_MS,
  ): Promise<WasmIstemcisi> {
    const i = WasmIstemcisi.olustur(ac, zamanAsimiMs);
    await i.hazir;
    return i;
  }

  get surum(): string {
    return this.surumMetni;
  }

  get durum(): IstemciDurumu {
    return this.durumDegeri;
  }

  /**
   * `durum`/`yenidenBaslatiliyor` her değiştiğinde çağrılır (ilk hazır, yeniden açılış başlangıcı,
   * yeniden açılış sonrası hazır, çökme). Dinleyiciyi kaldıran bir işlev döner.
   */
  onDurumDegisti(dinleyici: (d: DurumBilgisi) => void): () => void {
    this.durumDinleyicileri.push(dinleyici);
    return () => {
      this.durumDinleyicileri = this.durumDinleyicileri.filter((d) => d !== dinleyici);
    };
  }

  private durumBildir(): void {
    const d = { durum: this.durumDegeri, yenidenBaslatiliyor: this.yenidenAciliyor };
    for (const l of [...this.durumDinleyicileri]) l(d);
  }

  /** Kurulum iptali Worker'ı yeniden açarken, `hazir` gelene kadar true. */
  get yenidenBaslatiliyor(): boolean {
    return this.yenidenAciliyor;
  }

  /** Çöktükten sonra true; yeni istekler hemen ISTEMCI_KAPALI ile reddedilir. */
  get kapali(): boolean {
    return this.kapanmaNedeni !== null;
  }

  /**
   * İstemci el sıkışmadan sonra çökünce bir kez çağrılır (arayüz durumu güncellesin diye).
   * Zaten kapalıysa hemen çağrılır. Dinleyiciyi kaldıran bir işlev döner.
   */
  onKapandi(dinleyici: (neden: WasmIstemciHatasi) => void): () => void {
    if (this.kapanmaNedeni) {
      dinleyici(this.kapanmaNedeni);
      return () => {};
    }
    this.kapanmaDinleyicileri.push(dinleyici);
    return () => {
      this.kapanmaDinleyicileri = this.kapanmaDinleyicileri.filter((d) => d !== dinleyici);
    };
  }

  /**
   * Çalışma kitabının sayfa özetleri. Büyük dosyada saniyeler sürebildiği için kurulum gibi
   * iptal edilebilir: `iptal()` Worker'ı yeniden açar (hatırlanan analiz girdisine dokunmaz).
   */
  incele(dosya: ArrayBuffer): Promise<InspectResult> {
    return this.istekGonder((id) => ({ tur: 'incele', id, dosya }), [dosya], {
      kurulum: true,
    }) as Promise<InspectResult>;
  }

  /**
   * Sayfayı Worker'da kurar (eskisi serbest bırakılır) ve sütun önerileriyle girdi özetini döndürür.
   * `dosya` Worker'a AKTARILIR (çağıranın tamponu boşalır/ayrılır); aynı baytları yeniden kullanacak
   * çağıran önce `slice(0)` almalıdır. Girdinin bir kopyası hatırlanır; kurulum sırasında `iptal()`
   * Worker'ı yeniden açar. Başarısız kurulumda (Worker'da çözümleme hatası) hatırlanan girdi silinir.
   */
  analizKur(
    dosya: ArrayBuffer,
    sayfa: string,
    baslikSatiri: number,
  ): Promise<{ sema: SheetSchema; girdiOzeti: string }> {
    const nesil = ++this.analizNesli;
    const s = this.analizKurIc(dosya, sayfa, baslikSatiri, false, nesil);
    // Sürmekte olan kullanıcı analizi: ANALIZ_YOK yeniden denemesi bunu bekler.
    const iz = s.then(
      () => {},
      () => {},
    );
    this.surenKullaniciAnalizi = iz;
    void iz.then(() => {
      if (this.surenKullaniciAnalizi === iz) this.surenKullaniciAnalizi = null;
    });
    return s;
  }

  /** `ortuk`: ANALIZ_YOK yeniden denemesinin kendi kurulumu; iptal defterinde kullanıcı analizi sayılmaz. */
  private async analizKurIc(
    dosya: ArrayBuffer,
    sayfa: string,
    baslikSatiri: number,
    ortuk: boolean,
    nesil: number,
  ): Promise<{ sema: SheetSchema; girdiOzeti: string }> {
    const kopya = dosya.slice(0);
    let v: { sema: string; girdiOzeti: string };
    try {
      v = (await this.istekGonder((id) => ({ tur: 'analizKur', id, dosya, sayfa, baslikSatiri }), [dosya], {
        kurulum: true,
        analizKur: !ortuk,
      })) as { sema: string; girdiOzeti: string };
    } catch (h) {
      // Worker'da kurulum başarısız ya da iptal: Worker'da analiz yok, eski girdiyi sessizce yeniden kurma.
      if (nesil === this.analizNesli && (h as WasmIstemciHatasi).kod !== ISTEMCI_HATA_KODLARI.IPTAL_EDILDI) {
        this.sonAnaliz = null;
      }
      throw h;
    }
    if (nesil === this.analizNesli) this.sonAnaliz = { dosya: kopya, sayfa, baslikSatiri };
    return { sema: JSON.parse(v.sema) as SheetSchema, girdiOzeti: v.girdiOzeti };
  }

  /**
   * Worker'da analiz gerektiren istek. `ANALIZ_YOK` gelirse: çağrı anındaki analiz nesli
   * değişmediyse çağrı anında hatırlanan girdiyle bir kez örtük `analizKur` yapılıp yeniden denenir;
   * değiştiyse (araya kullanıcı `analizKur`ı girdi) sürmekteki kullanıcı analizi beklenip bir kez
   * yeniden denenir, sürmüyorsa `ANALIZ_YOK` iletilir (eski dosya asla yeniden kurulmaz).
   */
  private async analizliIstek(gonder: () => Promise<string>): Promise<string> {
    const nesil = this.analizNesli;
    const girdi = this.sonAnaliz;
    try {
      return await gonder();
    } catch (h) {
      if ((h as WasmIstemciHatasi).kod !== 'ANALIZ_YOK') throw h;
      if (this.analizNesli !== nesil) {
        const suren = this.surenKullaniciAnalizi;
        if (!suren) throw h;
        await suren;
        if (!this.sonAnaliz) throw h;
        return gonder();
      }
      if (!girdi || this.sonAnaliz !== girdi) throw h;
      if (!this.ortukKurulum || this.ortukKurulum.nesil !== nesil) {
        const p = this.analizKurIc(girdi.dosya.slice(0), girdi.sayfa, girdi.baslikSatiri, true, nesil);
        const kayit = { nesil, p: p.then(() => {}) };
        this.ortukKurulum = kayit;
        const temizle = () => {
          if (this.ortukKurulum === kayit) this.ortukKurulum = null;
        };
        kayit.p.then(temizle, temizle);
      }
      await this.ortukKurulum.p;
      if (this.analizNesli !== nesil) throw h;
      return gonder();
    }
  }

  /**
   * Seçili sütunlarla atamaya girecek kişi sayısı. "Son istek kazanır": her çağrıya artan bir
   * `istekNo` verilir; çağıran sonucu `await` ettikten sonra `istekNo !== sonKalanIstekNo` ise
   * (daha yeni bir istek verilmiştir) sonucu atar. `ANALIZ_YOK` davranışı için `analizliIstek`.
   */
  kalanKisi(istek: KalanKisiIstegi): { istekNo: number; sonuc: Promise<KalanKisi> } {
    const istekNo = ++this.kalanSayaci;
    this.sonKalanNo = istekNo;
    const sonuc = this.analizliIstek(
      () => this.istekGonder((id) => ({ tur: 'kalanKisi', id, istek: JSON.stringify(istek) }), []) as Promise<string>,
    ).then((m) => JSON.parse(m) as KalanKisi);
    return { istekNo, sonuc };
  }

  /** En son verilen `kalanKisi` isteğinin numarası. */
  get sonKalanIstekNo(): number {
    return this.sonKalanNo;
  }

  async sablonEslestir(s: Sablon): Promise<SablonEslesmesi> {
    const v = await this.analizliIstek(
      () => this.istekGonder((id) => ({ tur: 'sablonEslestir', id, sablon: JSON.stringify(s) }), []) as Promise<string>,
    );
    return JSON.parse(v) as SablonEslesmesi;
  }

  async sablonOku(dosya: ArrayBuffer): Promise<Sablon> {
    const v = await this.istekGonder((id) => ({ tur: 'sablonOku', id, dosya }), [dosya]);
    return JSON.parse(v as string) as Sablon;
  }

  /** Şablonu indirilecek dosya metnine çevirir. */
  async sablonYaz(s: Sablon): Promise<string> {
    return (await this.istekGonder((id) => ({ tur: 'sablonYaz', id, sablon: JSON.stringify(s) }), [])) as string;
  }

  /** `alfa`: şablona yazılacak α (Sonuç ekranında seçili α). */
  async sablonYapilandirmadan(c: AllocationConfig, alfa: Alfa): Promise<Sablon> {
    const v = await this.istekGonder(
      (id) => ({ tur: 'sablonYapilandirmadan', id, yapilandirma: JSON.stringify(c), alfa }),
      [],
    );
    return JSON.parse(v as string) as Sablon;
  }

  get atamaSuruyor(): boolean {
    return this.atama !== null;
  }

  /** `ilerleme` bir işlev ya da `{ ilerleme, kurulumBitti }` olabilir. */
  atamaBaslat(
    dosya: ArrayBuffer,
    yapilandirma: string,
    geriCagrilar: ((p: AtamaIlerlemesi) => void) | AtamaGeriCagrilari,
  ): Promise<AtamaSonucu> {
    if (this.atama) {
      return Promise.reject({
        kod: ISTEMCI_HATA_KODLARI.IS_SURUYOR,
        ...ikiDilde((m) => m.teknik.atamaSuruyor),
      } satisfies WasmIstemciHatasi);
    }
    const g = typeof geriCagrilar === 'function' ? { ilerleme: geriCagrilar } : geriCagrilar;
    return this.istekGonder((id) => ({ tur: 'atamaBaslat', id, dosya, yapilandirma }), [dosya], {
      atama: g,
      kurulum: true,
    }) as Promise<AtamaSonucu>;
  }

  /**
   * İptal. Kurulum aşamasında (kuyrukta ya da Worker'da bekleyen `incele` ya da `analizKur`; `kurulumBitti`
   * gelmemiş atama) Worker kapatılıp yeniden açılır (`yenidenBaslatiliyor`) ve bekleyen istekler
   * IPTAL_EDILDI ile reddedilir; iptal edilen bir `analizKur`ın hatırlanan girdisi silinir
   * (atama iptalinde önceki analiz girdisi korunur, `kalanKisi` onu yeniden kurar).
   * Çekim aşamasında `iptal` mesajı gider. İş yoksa hiçbir şey yapmaz.
   */
  iptal(): void {
    const iptalHatasi = { kod: ISTEMCI_HATA_KODLARI.IPTAL_EDILDI, ...ikiDilde((m) => m.teknik.isIptal) };
    // Hazır öncesi ya da yeniden açılırken kuyrukta: Worker'a hiç gitmedi, doğrudan reddet.
    const kuyrukta = this.bekleyenKuyruk.filter((k) => k.kurulum);
    if (kuyrukta.length > 0) {
      this.bekleyenKuyruk = this.bekleyenKuyruk.filter((k) => !k.kurulum);
      if (kuyrukta.some((k) => k.analizKur)) this.sonAnaliz = null;
      for (const k of kuyrukta) k.reddet(iptalHatasi);
      return;
    }
    const kurulumdakiler = [...this.bekleyenler.values()].filter((b) => b.kurulum);
    if (kurulumdakiler.length > 0) {
      if (kurulumdakiler.some((b) => b.analizKur)) this.sonAnaliz = null;
      this.yenidenAc(iptalHatasi);
      return;
    }
    const a = this.atama;
    if (!a || a.id === null) return;
    try {
      this.kanal.gonder({ tur: 'iptal', id: a.id }, []);
    } catch (h) {
      this.coktu({ kod: ISTEMCI_HATA_KODLARI.ILETI_GONDERILEMEDI, ayrinti: hataMetni(h) });
    }
  }

  /** Worker'ı kapatır, bekleyen her isteği reddeder ve gömülü WASM'ı yeniden çözen açıcıyla yeni kanal açar. */
  private yenidenAc(neden: WasmIstemciHatasi): void {
    const bekleyenler = [...this.bekleyenler.values()];
    this.bekleyenler.clear();
    this.kanal.kapat();
    let acilan: { kanal: IsciKanali; wasm: ArrayBuffer };
    try {
      if (!this.acici) throw new Error('Worker açıcısı kayıtlı değil');
      acilan = this.acici();
    } catch (h) {
      for (const b of bekleyenler) b.reddet(neden);
      this.coktu({ kod: ISTEMCI_HATA_KODLARI.WORKER_ACILAMADI, ayrinti: hataMetni(h) });
      return;
    }
    this.kanal = acilan.kanal;
    this.durumDegeri = 'baslatiliyor';
    this.yenidenAciliyor = true;
    this.durumBildir();
    for (const b of bekleyenler) b.reddet(neden);
    this.kanalBaslat(acilan.kanal, acilan.wasm);
  }

  private istekGonder(kur: (id: number) => Istek, aktar: Transferable[], sec: IstekSecenekleri = {}): Promise<unknown> {
    if (this.kapanmaNedeni) {
      if (this.baslatmaNedeni) return Promise.reject(this.baslatmaNedeni);
      const neden = this.kapanmaNedeni;
      const { kod } = neden;
      // Kapanma nedeninin ayrıntısı her dilde kendi metniyle.
      const ic = (m: Metinler) =>
        cekirdekHatasiMi(neden)
          ? m === en
            ? neden.ayrinti.en
            : neden.ayrinti.tr
          : m === en
            ? (neden.ayrintiEn ?? neden.ayrinti)
            : neden.ayrinti;
      return Promise.reject({
        kod: ISTEMCI_HATA_KODLARI.ISTEMCI_KAPALI,
        ...ikiDilde((m) => m.teknik.kullanilamaz(kod, ic(m))),
      } satisfies WasmIstemciHatasi);
    }
    return new Promise((coz, reddet) => {
      const k: Kuyrukta = { kur, aktar, coz, reddet, kurulum: sec.kurulum, analizKur: sec.analizKur };
      if (sec.atama) {
        // Atama: söz çözülür/reddedilirken `atama` durumu temizlenir.
        const kayit = { id: null as number | null, kuyruk: k };
        this.atama = kayit;
        const temizle = () => {
          if (this.atama === kayit) this.atama = null;
        };
        k.ilerleme = sec.atama.ilerleme;
        k.kurulumBitti = sec.atama.kurulumBitti;
        k.idAta = (id) => (kayit.id = id);
        k.coz = (v) => {
          temizle();
          coz(v);
        };
        k.reddet = (h) => {
          temizle();
          reddet(h);
        };
      }
      if (this.durumDegeri === 'baslatiliyor') {
        this.bekleyenKuyruk.push(k);
      } else {
        this.dogrudanGonder(k);
      }
    });
  }

  private dogrudanGonder({ kur, aktar, coz, reddet, ilerleme, idAta, kurulum, analizKur, kurulumBitti }: Kuyrukta): void {
    const id = this.sonrakiId++;
    idAta?.(id);
    this.bekleyenler.set(id, { coz, reddet, ilerleme, kurulum, analizKur, kurulumBitti });
    try {
      this.kanal.gonder(kur(id), aktar);
    } catch (h) {
      this.bekleyenler.delete(id);
      reddet({ kod: ISTEMCI_HATA_KODLARI.ILETI_GONDERILEMEDI, ayrinti: hataMetni(h) });
    }
  }

  /**
   * Başlatma hatası, zaman aşımı ya da Worker hatası: kuyruktaki ve bekleyen her istek
   * reddedilir, Worker kapatılır, istemci kullanılamaz olur.
   */
  private coktu(neden: WasmIstemciHatasi): void {
    if (this.kapanmaNedeni) return;
    clearTimeout(this.sayac);
    const baslatmadaydi = this.durumDegeri === 'baslatiliyor';
    this.yenidenAciliyor = false;
    this.kapanmaNedeni = neden;
    this.durumDegeri = 'kapali';
    this.durumBildir();
    this.kanal.kapat();
    if (baslatmadaydi) {
      this.baslatmaNedeni = neden;
      this.hazirReddet(neden);
    }
    const kuyruk = this.bekleyenKuyruk;
    this.bekleyenKuyruk = [];
    for (const k of kuyruk) k.reddet(neden);
    const bekleyenler = [...this.bekleyenler.values()];
    this.bekleyenler.clear();
    for (const b of bekleyenler) b.reddet(neden);
    const dinleyiciler = this.kapanmaDinleyicileri;
    this.kapanmaDinleyicileri = [];
    for (const d of dinleyiciler) d(neden);
  }

  private yanitIsle(y: Yanit): void {
    switch (y.tur) {
      case 'cspIhlali':
        cspIhlaliKaydet(y.yonerge, y.engellenen);
        return;
      case 'sonuc': {
        const b = this.bekleyenler.get(y.id);
        this.bekleyenler.delete(y.id);
        b?.coz(y.veri as never);
        return;
      }
      case 'kurulumBitti': {
        const b = this.bekleyenler.get(y.id);
        if (b) {
          b.kurulum = false;
          b.kurulumBitti?.();
        }
        return;
      }
      case 'ilerleme':
        this.bekleyenler.get(y.id)?.ilerleme?.({ cekim: y.cekim, enIyiM: y.enIyiM, kabul: y.kabul });
        return;
      case 'atamaBitti': {
        const b = this.bekleyenler.get(y.id);
        this.bekleyenler.delete(y.id);
        b?.coz({
          rapor: y.rapor,
          uyarilar: y.uyarilar,
          kriter: y.kriter,
          grafik_tr: y.grafik_tr,
          grafik_en: y.grafik_en,
          sonuclar: y.sonuclar,
          eksik_sayilari: y.eksik_sayilari,
        } as never);
        return;
      }
      case 'iptalEdildi': {
        // Eşleşen iş yoksa (kabul sonrası gelen iptal) yok sayılır.
        const b = this.bekleyenler.get(y.id);
        this.bekleyenler.delete(y.id);
        b?.reddet({ kod: ISTEMCI_HATA_KODLARI.IPTAL_EDILDI, ayrinti: 'Atama iptal edildi' });
        return;
      }
      case 'hata': {
        if (y.id === null) {
          if (this.durumDegeri === 'baslatiliyor') this.coktu(yanittakiHata(y));
          return;
        }
        const b = this.bekleyenler.get(y.id);
        this.bekleyenler.delete(y.id);
        b?.reddet(yanittakiHata(y));
        return;
      }
      case 'isciBozuldu':
        this.coktu({ kod: ISTEMCI_HATA_KODLARI.WORKER_HATASI, ayrinti: y.ayrinti });
        return;
      case 'baslatmaHatasi':
        if (this.durumDegeri === 'baslatiliyor') this.coktu({ kod: y.kod, ayrinti: y.ayrinti });
        return;
      case 'hazir': {
        if (this.durumDegeri !== 'baslatiliyor') return;
        clearTimeout(this.sayac);
        this.durumDegeri = 'hazir';
        this.yenidenAciliyor = false;
        this.surumMetni = y.surum;
        olcumIsaretle('equiset-wasm-hazir');
        this.durumBildir();
        this.hazirCoz(y.surum);
        const kuyruk = this.bekleyenKuyruk;
        this.bekleyenKuyruk = [];
        for (const k of kuyruk) this.dogrudanGonder(k);
        return;
      }
    }
  }
}
