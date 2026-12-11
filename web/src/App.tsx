import { useCallback, useEffect, useReducer, useRef, useState, type Dispatch } from 'react';
import { DenemeEkrani } from './deneme/DenemeEkrani';
import { Bilgiler } from './ekranlar/Bilgiler';
import { Dosya } from './ekranlar/Dosya';
import { Gruplar } from './ekranlar/Gruplar';
import { hataGosterimi } from './hatalar';
import { baslangicDurumu, devamNedeni, indirge, izinliEnIleri, type Adim, type Durum, type Eylem } from './model/durum';
import { tarayiciGecmisiKur, type AdimGecmisi } from './model/gecmis';
import { yeniTohum } from './model/tohum';
import { yapilandirmaKur } from './model/yapilandirma';
import type { BalanceReport } from './tipler/cekirdek/BalanceReport';
import type { KriterOzeti } from './tipler/cekirdek/KriterOzeti';
import type { Uyari } from './tipler/cekirdek/Uyari';
import { ISTEMCI_HATA_KODLARI, WasmIstemcisi, type WasmIstemciHatasi } from './wasm-client';
import { AltCubuk } from './ui/AltCubuk';
import { HataKutusu } from './ui/HataKutusu';
import { Kabuk } from './ui/Kabuk';

/** 2a geliştirici deneme ekranının adresi (Task 12'de silinir); adım geçmişine karışmaz. */
const DENEME_ADRESI = '#deneme';

export function App() {
  const [deneme] = useState(() => window.location.hash === DENEME_ADRESI);
  return deneme ? <DenemeEkrani /> : <Uygulama />;
}

// StrictMode etkileri iki kez çalıştırdığı için Worker bir kez açılır.
let istemciKaydi: WasmIstemcisi | null = null;
function istemci(): WasmIstemcisi {
  istemciKaydi ??= WasmIstemcisi.olustur();
  return istemciKaydi;
}

function hataNesnesi(h: unknown): WasmIstemciHatasi {
  if (h && typeof h === 'object' && 'kod' in h) {
    const { kod, ayrinti } = h as { kod: unknown; ayrinti?: unknown };
    return { kod: String(kod), ayrinti: String(ayrinti ?? '') };
  }
  return { kod: 'BILINMEYEN', ayrinti: String(h) };
}

/** Adresle gidilen adım açılabilir mi: Oluşturuluyor yalnız iş sürerken, diğerleri izin verilen en ileriye kadar. */
function adimAcik(d: Durum, n: Adim): boolean {
  if (n === 4) return d.calisma.tur === 'kurulum' || d.calisma.tur === 'cekim';
  return n <= izinliEnIleri(d);
}

/** Ekranlara verilen ortak bağlam (Task 7–11 ekranları bunu kullanır). */
export type EkranOzellikleri = {
  durum: Durum;
  gonder: Dispatch<Eylem>;
  istemci: WasmIstemcisi;
  /** İleri gitmek kayıt ekler; geride kalmış adıma gitmek geçmişte geri sarar. `degistir`: yer değiştir. */
  git: (n: Adim, degistir?: boolean) => void;
  geri: () => void;
  /**
   * Geçerli ayarlarla atamayı başlatır ve Oluşturuluyor'a geçer. Bitince Sonuç Oluşturuluyor'un
   * yerini alır; hata ya da iptalde (Oluşturuluyor hâlâ açıksa) Gruplar'a geri sarılır.
   */
  atamaBaslat: () => void;
};

const BASLIKLAR: Record<Adim, string> = {
  1: 'Katılımcı listenizi seçin',
  2: 'Hangi bilgiler dengelensin?',
  3: 'Gruplar',
  4: 'Gruplar oluşturuluyor',
  5: 'Sonuç',
};

const DEVAM_METINLERI: Record<Adim, string> = {
  1: 'Devam',
  2: 'Devam',
  3: 'Grupları oluştur',
  4: 'Devam',
  5: 'Devam',
};

/** Yer tutucu ekran (Task 10–11 gerçek ekranlarla değiştirir). */
function YerTutucu({ adim, ozellikler }: { adim: Adim; ozellikler: EkranOzellikleri }) {
  const { durum, git, geri } = ozellikler;
  return (
    <>
      <h1 className="mb-2 text-[clamp(26px,3.2vw,38px)] leading-[1.15] font-bold tracking-[-0.02em]">{BASLIKLAR[adim]}</h1>
      <p className="mb-7 text-[17px] text-ink-2">Bu ekran hazırlanıyor.</p>
      {adim < 4 && (
        <AltCubuk
          geri={adim > 1 ? geri : undefined}
          devamMetni={DEVAM_METINLERI[adim]}
          devamNedeni={devamNedeni(durum, adim)}
          onDevam={() => git((adim + 1) as Adim)}
        />
      )}
    </>
  );
}

function Uygulama() {
  const [durum, gonder] = useReducer(indirge, undefined, () => baslangicDurumu(yeniTohum()));
  const [adim, setAdim] = useState<Adim>(1);
  const [wasmHatasi, setWasmHatasi] = useState<WasmIstemciHatasi | null>(null);
  const gecmis = useRef<AdimGecmisi | null>(null);
  const durumRef = useRef(durum);
  durumRef.current = durum;
  const adimRef = useRef(adim);
  adimRef.current = adim;

  useEffect(() => {
    const i = istemci();
    let etkin = true;
    i.hazir.catch((h: unknown) => {
      if (etkin) setWasmHatasi(hataNesnesi(h));
    });
    const kaldir = i.onKapandi((neden) => {
      if (etkin) setWasmHatasi(neden);
    });
    return () => {
      etkin = false;
      kaldir();
    };
  }, []);

  // Bırakma alanı dışına bırakılan dosyayı tarayıcı açmasın (file:// sayfası terk edilir, durum kaybolur).
  useEffect(() => {
    const engelle = (e: DragEvent) => e.preventDefault();
    window.addEventListener('dragover', engelle);
    window.addEventListener('drop', engelle);
    return () => {
      window.removeEventListener('dragover', engelle);
      window.removeEventListener('drop', engelle);
    };
  }, []);

  useEffect(() => {
    const { gecmis: g, birak } = tarayiciGecmisiKur((n) => {
      const d = durumRef.current;
      if (adimAcik(d, n)) {
        setAdim(n);
        return;
      }
      // Henüz açılmamış adım: izin verilen en ileri adıma, geçmişte yer değiştirerek.
      const hedef = izinliEnIleri(d);
      g.git(hedef, true);
      setAdim(hedef);
    });
    gecmis.current = g;
    setAdim(g.adim);
    return () => {
      birak();
      if (gecmis.current === g) gecmis.current = null;
    };
  }, []);

  const git = useCallback((n: Adim, degistir = false) => {
    const g = gecmis.current;
    if (!g) return;
    g.git(n, degistir);
    setAdim(g.adim);
  }, []);

  const geri = useCallback(() => {
    const g = gecmis.current;
    if (!g) return;
    g.geri();
    setAdim(g.adim);
  }, []);

  const atamaBaslat = useCallback(() => {
    const d = durumRef.current;
    if (!d.dosya || d.calisma.tur === 'kurulum' || d.calisma.tur === 'cekim') return;
    const yapilandirma = yapilandirmaKur(d, Date.now());
    /** İptal ya da hata: durum işlenir, Oluşturuluyor hâlâ açıksa Gruplar'a geri sarılır. */
    const bitmedi = (e: WasmIstemciHatasi) => {
      gonder(
        e.kod === ISTEMCI_HATA_KODLARI.IPTAL_EDILDI
          ? { tur: 'calismaIptal' }
          : { tur: 'calismaHata', kod: e.kod, ayrinti: e.ayrinti },
      );
      if (adimRef.current === 4) geri();
    };
    gonder({ tur: 'calismaBasladi' });
    git(4);
    istemci()
      .atamaBaslat(d.dosya.baytlar.slice(0), JSON.stringify(yapilandirma), {
        ilerleme: (p) => gonder({ tur: 'calismaIlerleme', cekim: p.cekim, enIyiM: p.enIyiM }),
        kurulumBitti: () => gonder({ tur: 'calismaKurulumBitti' }),
      })
      .then(
        (s) => {
          // Worker yanıtı çözülemezse iş hata olarak biter (Oluşturuluyor'da takılı kalınmasın).
          let cozulmus;
          try {
            cozulmus = {
              rapor: JSON.parse(s.rapor) as BalanceReport,
              uyarilar: JSON.parse(s.uyarilar) as Uyari[],
              kriter: JSON.parse(s.kriter) as KriterOzeti,
            };
          } catch (h) {
            bitmedi({ kod: 'IC_HATA', ayrinti: `Atama sonucu çözülemedi: ${String(h)}` });
            return;
          }
          gonder({ tur: 'calismaBitti', ...cozulmus, xlsx: s.xlsx, yapilandirma });
          if (adimRef.current === 4) git(5, true);
        },
        (h: unknown) => bitmedi(hataNesnesi(h)),
      );
  }, [git, geri]);

  const ozellikler: EkranOzellikleri = { durum, gonder, istemci: istemci(), git, geri, atamaBaslat };

  const ust = wasmHatasi && (
    <div className="mb-4">
      <HataKutusu tur="hata" {...hataGosterimi(wasmHatasi.kod, wasmHatasi.ayrinti)} />
    </div>
  );

  return (
    <Kabuk adim={adim} ust={ust}>
      {adim === 1 ? (
        <Dosya {...ozellikler} />
      ) : adim === 2 ? (
        <Bilgiler {...ozellikler} />
      ) : adim === 3 ? (
        <Gruplar {...ozellikler} />
      ) : (
        <YerTutucu adim={adim} ozellikler={ozellikler} />
      )}
    </Kabuk>
  );
}
