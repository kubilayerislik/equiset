// Gruplar ekranı (tasarım §5.3): canlı kişi sayısı, iki grup kartı ve doğrulama, "Gelişmiş"
// (denge hassasiyeti, bilgisi eksik kişiler, başlangıç sayısı, tekrar uyarısı, şablon kaydetme).
import { useEffect, useId, useRef, useState } from 'react';
import type { EkranOzellikleri } from '../App';
import { hataGosterimi, hataNesnesi } from '../hatalar';
import { indir } from '../indir';
import { calismaSuruyor, devamNedeni, grupHatalari, sablonAlfasi, tekrarUyarisiMetni } from '../model/durum';
import { sablonDosyaAdi } from '../model/dosya-adi';
import { yeniTohum } from '../model/tohum';
import { kalanIstegi, yapilandirmaKur } from '../model/yapilandirma';
import type { AcceptanceProb } from '../tipler/cekirdek/AcceptanceProb';
import type { KalanKisiIstegi } from '../tipler/cekirdek/KalanKisiIstegi';
import type { MissingMethod } from '../tipler/cekirdek/MissingMethod';
import { AltCubuk } from '../ui/AltCubuk';
import { Bolumlu } from '../ui/Bolumlu';
import { HataKutusu } from '../ui/HataKutusu';
import { ISTEMCI_HATA_KODLARI, type WasmIstemciHatasi } from '../wasm-client';

/** Canlı sayım isteği, son değişiklikten bu kadar sonra gönderilir (ms). */
const SAYIM_GECIKMESI_MS = 150;

const HASSASIYETLER: { deger: AcceptanceProb; ad: string; aciklama: string }[] = [
  // Proje sahibi, 14 Aralık 2026: seçenek adı yalnızca sayısal değer (ondalık virgüllü);
  // açıklama seçilen değere göre.
  { deger: '0.05', ad: '0,05', aciklama: "Rastgele atamaların en dengeli %5'i kadar dengeli bir atama aranır." },
  { deger: '0.01', ad: '0,01', aciklama: "Rastgele atamaların en dengeli %1'i kadar dengeli bir atama aranır." },
  { deger: '0.001', ad: '0,001', aciklama: "Rastgele atamaların en dengeli %0,1'i kadar dengeli bir atama aranır." },
];

const EKSIK_YONTEMLERI: { deger: MissingMethod; ad: string; aciklama: string }[] = [
  {
    deger: 'mean_indicator',
    ad: 'Gruplara al',
    aciklama: 'Eksik sayılar ortalamayla tamamlanır; eksik seçenekler “Eksik” olarak ayrı tutulur. Herkes gruplara alınabilir.',
  },
  {
    deger: 'exclude_rows',
    ad: 'Gruplara alma',
    aciklama: 'Bilgisi eksik kişiler gruplara alınmaz; Excel\'de “Atanmadı” olarak işaretlenir.',
  },
];

const TOHUM_ACIKLAMASI =
  'Aynı dosya, aynı ayarlar ve aynı sayı her zaman aynı grupları verir. Bu sayı Excel dosyasına yazılır.';

const BAG = 'cursor-pointer border-0 bg-transparent p-0 text-link hover:underline';
const IKINCIL_DUGME = 'rounded-full bg-surface-2 px-4 py-[7px] text-[15px] font-medium text-ink';
const GIRDI = 'rounded-lg border bg-surface px-2 py-1 text-ink';
const HATA_METNI = 'm-0 mt-2 rounded-[10px] bg-danger-bg px-3 py-2 text-sm text-danger';
const KART = 'rounded-[18px] bg-surface px-[22px] py-5';
const ACIKLAMA = 'm-0 mt-1.5 text-sm text-ink-2';

const sayi = (n: number) => n.toLocaleString('tr-TR');

/** Sayı alanının metni → kişi sayısı; boş ya da sayı olmayan metin `NaN` (doğrulama yakalar). */
function sayiOku(metin: string): number {
  return metin.trim() === '' ? Number.NaN : Number(metin);
}

function GrupKarti({
  sira,
  ad,
  kisi,
  hataliAd,
  hataliSayi,
  hataKimlikleri,
  onAd,
  onSayi,
}: {
  sira: 0 | 1;
  ad: string;
  kisi: number;
  hataliAd: boolean;
  hataliSayi: boolean;
  hataKimlikleri: { ad: string | undefined; sayi: string | undefined };
  onAd: (ad: string) => void;
  onSayi: (n: number) => void;
}) {
  const ek = sira === 0 ? 'Birinci' : 'İkinci';
  return (
    <div data-testid="grup-karti" className={`${KART} flex flex-col gap-2`}>
      <input
        type="text"
        aria-label={`${ek} grubun adı`}
        aria-invalid={hataliAd}
        aria-describedby={hataKimlikleri.ad}
        value={ad}
        onChange={(e) => onAd(e.currentTarget.value)}
        className={`${GIRDI} text-[15px] ${hataliAd ? 'border-danger' : 'border-line-strong'}`}
      />
      <input
        type="number"
        min={2}
        step={1}
        inputMode="numeric"
        aria-label={`${ek} grubun kişi sayısı`}
        aria-invalid={hataliSayi}
        aria-describedby={hataKimlikleri.sayi}
        value={Number.isFinite(kisi) ? kisi : ''}
        onChange={(e) => onSayi(sayiOku(e.currentTarget.value))}
        className={`${GIRDI} w-full text-[40px] leading-tight font-bold tabular-nums ${hataliSayi ? 'border-danger' : 'border-line-strong'}`}
      />
    </div>
  );
}

export function Gruplar({ durum, gonder, istemci, geri, atamaBaslat }: EkranOzellikleri) {
  const [kalanHatasi, setKalanHatasi] = useState<WasmIstemciHatasi | null>(null);
  const [yenidenBaslatiliyor, setYenidenBaslatiliyor] = useState(istemci.yenidenBaslatiliyor);
  const [yenidenIste, setYenidenIste] = useState(0);
  const [sablonHatasi, setSablonHatasi] = useState<WasmIstemciHatasi | null>(null);
  const [kopyalanan, setKopyalanan] = useState<string | null>(null);
  // Gelişmiş, ekran açılırken orada gösterilecek bir uyarı ya da hata varsa açık gelir.
  const [gelismisAcik, setGelismisAcik] = useState(
    () => durum.tekrarUyarisi || grupHatalari(durum).tohum !== null,
  );
  const tohumRef = useRef<HTMLInputElement>(null);
  const kimlik = useId();

  // İlk değer çizimde okunur, dinleyici etkide bağlanır: arada gelen bir durum değişikliği
  // kaçmasın diye bağlandıktan hemen sonra güncel değer yeniden okunur. Değer true → false
  // döndüyse aşağıdaki sayım etkisi bağımlılığı değiştiği için bekleyen isteği yeniden gönderir.
  useEffect(() => {
    const birak = istemci.onDurumDegisti((d) => setYenidenBaslatiliyor(d.yenidenBaslatiliyor));
    setYenidenBaslatiliyor(istemci.yenidenBaslatiliyor);
    return birak;
  }, [istemci]);

  // Canlı sayım: istek (açık bilgiler + eksik veri yöntemi) değişince indirgeyici `kalan`'ı siler;
  // son değişiklikten ≈150 ms sonra yeni sayı istenir. Yalnız en son isteğin sonucu yazılır
  // (Review Focus 2). Worker yeniden açılırken istenmez; açılış sırasında iptal edilen istek,
  // Worker hazır olunca (yenidenBaslatiliyor → false) yeniden gönderilir.
  const istekMetni = durum.dosya ? JSON.stringify(kalanIstegi(durum)) : null;
  const kalanYok = durum.kalan === null;
  useEffect(() => {
    if (istekMetni === null || !kalanYok || yenidenBaslatiliyor) return;
    let etkin = true;
    const zamanlayici = setTimeout(() => {
      setKalanHatasi(null);
      const { istekNo, sonuc } = istemci.kalanKisi(JSON.parse(istekMetni) as KalanKisiIstegi);
      const guncel = () => etkin && istekNo === istemci.sonKalanIstekNo;
      sonuc.then(
        (kalan) => {
          if (guncel()) gonder({ tur: 'kalanGeldi', kalan });
        },
        (h: unknown) => {
          if (!guncel()) return;
          const e = hataNesnesi(h);
          if (e.kod === ISTEMCI_HATA_KODLARI.IPTAL_EDILDI) {
            // Worker yeniden açıldı: hazırsa hemen, değilse hazır olunca yeniden istenir.
            if (!istemci.yenidenBaslatiliyor) setYenidenIste((n) => n + 1);
            return;
          }
          setKalanHatasi(e);
        },
      );
    }, SAYIM_GECIKMESI_MS);
    return () => {
      etkin = false;
      clearTimeout(zamanlayici);
    };
  }, [istekMetni, kalanYok, yenidenBaslatiliyor, yenidenIste, istemci, gonder]);

  const hatalar = grupHatalari(durum);
  const { adlar, n_t, n_c } = durum.gruplar;
  const kalan = durum.kalan;
  const hassasiyet = HASSASIYETLER.find((h) => h.deger === durum.gelismis.p_a) ?? HASSASIYETLER[1];
  const eksik = EKSIK_YONTEMLERI.find((y) => y.deger === durum.gelismis.eksik) ?? EKSIK_YONTEMLERI[0];
  const tekrarUyarisi = tekrarUyarisiMetni(durum);

  let kisiMetni = 'Kişi sayısı hesaplanıyor…';
  if (kalanHatasi) kisiMetni = 'Kişi sayısı hesaplanamadı.';
  else if (kalan) {
    kisiMetni = `${sayi(kalan.kalan)} kişi gruplara ayrılabilir.`;
    if (durum.gelismis.eksik === 'exclude_rows')
      kisiMetni += ` (Bilgisi eksik ${sayi(kalan.eksik_nedeniyle)} kişi gruplara alınmayacak.)`;
  }

  let kalanCumlesi: string | null = null;
  if (kalan && Number.isFinite(n_t) && Number.isFinite(n_c)) {
    const bos = kalan.kalan - n_t - n_c;
    if (bos > 0) kalanCumlesi = `${sayi(bos)} kişi hiçbir gruba alınmayacak (kim olacağı rastgele belirlenir).`;
    else if (bos === 0) kalanCumlesi = 'Herkes bir gruba alınacak.';
  }

  // İptal edilen iş Worker'da durana kadar (çekimde bir dilim sınırı) yeni atama başlatılmaz.
  const durduruluyor = calismaSuruyor(durum);
  const neden = kalanHatasi
    ? 'Kişi sayısı hesaplanamadı.'
    : (devamNedeni(durum, 3) ?? (yenidenBaslatiliyor || durduruluyor ? 'Hazırlanıyor…' : null));

  async function kopyala() {
    const metin = durum.gelismis.tohum;
    try {
      await navigator.clipboard.writeText(metin);
      setKopyalanan(metin);
    } catch {
      // Pano yok ya da izin verilmedi: kullanıcı kendisi kopyalayabilsin diye metin seçilir.
      setKopyalanan(null);
      tohumRef.current?.focus();
      tohumRef.current?.select();
    }
  }

  async function sablonKaydet() {
    const dosya = durum.dosya;
    if (!dosya) return;
    setSablonHatasi(null);
    try {
      // Şablon kişi sayılarını ve başlangıç sayısını taşımaz (tasarım §6.1); geçersiz olsalar
      // bile şablon kaydedilebilsin diye yerlerine yansız değerler konur.
      const yapilandirma = { ...yapilandirmaKur(durum, 0), n_t: 0, n_c: 0, seed: '0' };
      // Gruplar adımında α seçilmez (v0.3.1 §6.1); sonuç varsa orada seçili olan yazılır.
      const sablon = await istemci.sablonYapilandirmadan(yapilandirma, sablonAlfasi(durum));
      const metin = await istemci.sablonYaz(sablon);
      indir(new TextEncoder().encode(metin), sablonDosyaAdi(dosya.ad), 'application/json');
    } catch (h) {
      setSablonHatasi(hataNesnesi(h));
    }
  }

  const adHataKimligi = hatalar.ad ? `${kimlik}-ad` : undefined;
  const sayiHataKimligi = hatalar.sayi ? `${kimlik}-sayi` : undefined;
  const tohumHataKimligi = hatalar.tohum ? `${kimlik}-tohum` : undefined;
  const calismaHatasi = durum.calisma.tur === 'hata' ? durum.calisma : null;
  const iptalEdildi = durum.calisma.tur === 'iptal';

  return (
    <>
      {(kalanHatasi || calismaHatasi || iptalEdildi) && (
        <div data-testid="ust-hatalar" className="mb-4 flex flex-col gap-2.5">
          {iptalEdildi && <HataKutusu tur="bilgi" {...hataGosterimi(ISTEMCI_HATA_KODLARI.IPTAL_EDILDI, '')} />}
          {calismaHatasi && <HataKutusu tur="hata" {...hataGosterimi(calismaHatasi.kod, calismaHatasi.ayrinti)} />}
          {kalanHatasi && <HataKutusu tur="hata" {...hataGosterimi(kalanHatasi.kod, kalanHatasi.ayrinti)} />}
        </div>
      )}
      <h1 className="mb-2 text-[clamp(26px,3.2vw,38px)] leading-[1.15] font-bold tracking-[-0.02em]">Gruplar</h1>
      <p data-testid="kisi-sayisi" className="mb-7 text-[17px] text-ink-2" aria-live="polite">
        {kisiMetni}
      </p>

      <div className="grid grid-cols-1 gap-3.5 sm:grid-cols-2">
        {([0, 1] as const).map((i) => (
          <GrupKarti
            key={i}
            sira={i}
            ad={adlar[i]}
            kisi={i === 0 ? n_t : n_c}
            hataliAd={hatalar.hataliAd[i]}
            hataliSayi={hatalar.hataliSayi[i]}
            hataKimlikleri={{
              ad: hatalar.hataliAd[i] ? adHataKimligi : undefined,
              sayi: hatalar.hataliSayi[i] ? sayiHataKimligi : undefined,
            }}
            onAd={(ad) => gonder({ tur: 'grupAdi', grup: i, ad })}
            onSayi={(n) => gonder({ tur: 'grupSayisi', grup: i, sayi: n })}
          />
        ))}
      </div>
      {hatalar.ad && (
        <p id={adHataKimligi} data-testid="ad-hatasi" className={HATA_METNI}>
          {hatalar.ad}
        </p>
      )}
      {hatalar.sayi && (
        <p id={sayiHataKimligi} data-testid="sayi-hatasi" className={HATA_METNI}>
          {hatalar.sayi}
        </p>
      )}
      <div className="mt-3.5 flex flex-wrap items-center gap-3">
        <button type="button" className={IKINCIL_DUGME} onClick={() => gonder({ tur: 'esitBol' })}>
          Eşit böl
        </button>
        {kalanCumlesi && (
          <span data-testid="kalan-cumlesi" className="text-sm text-ink-2">
            {kalanCumlesi}
          </span>
        )}
      </div>

      <details
        open={gelismisAcik}
        onToggle={(e) => setGelismisAcik(e.currentTarget.open)}
        className={`group mt-3.5 ${KART}`}
      >
        <summary className="cursor-pointer list-none py-1.5 text-base text-link [&::-webkit-details-marker]:hidden">
          <span
            aria-hidden="true"
            className="mr-2 inline-block transition-transform duration-150 group-open:rotate-90 motion-reduce:transition-none"
          >
            ›
          </span>
          Gelişmiş
        </summary>

        <div className="mt-3 flex flex-col gap-5">
          <div>
            <div data-testid="hassasiyet-basligi" className="mb-2 font-medium">
              Denge hassasiyeti (p{'ₐ'})
            </div>
            <Bolumlu
              etiket="Denge hassasiyeti"
              secenekler={HASSASIYETLER.map((h) => ({ deger: h.deger, icerik: h.ad }))}
              deger={hassasiyet.deger}
              onSec={(p_a) => gonder({ tur: 'hassasiyet', p_a })}
            />
            <p data-testid="hassasiyet-aciklamasi" className={ACIKLAMA}>
              {hassasiyet.aciklama}
            </p>
          </div>

          <div>
            <div className="mb-2 font-medium">Bilgisi eksik kişiler</div>
            <Bolumlu
              etiket="Bilgisi eksik kişiler"
              secenekler={EKSIK_YONTEMLERI.map((y) => ({ deger: y.deger, icerik: y.ad }))}
              deger={eksik.deger}
              onSec={(e) => gonder({ tur: 'eksikYontemi', eksik: e })}
            />
            <p data-testid="eksik-aciklamasi" className={ACIKLAMA}>
              {eksik.aciklama}
            </p>
          </div>

          <div>
            <div className="mb-2 font-medium">Başlangıç sayısı</div>
            <div className="flex flex-wrap items-center gap-x-3.5 gap-y-2">
              <input
                ref={tohumRef}
                type="text"
                inputMode="numeric"
                spellCheck={false}
                autoComplete="off"
                aria-label="Başlangıç sayısı"
                aria-invalid={hatalar.tohum !== null}
                aria-describedby={tohumHataKimligi}
                value={durum.gelismis.tohum}
                onChange={(e) => gonder({ tur: 'tohumYaz', tohum: e.currentTarget.value })}
                className={`${GIRDI} w-[min(100%,250px)] font-mono text-[15px] ${hatalar.tohum ? 'border-danger' : 'border-line-strong'}`}
              />
              <button type="button" className={`${BAG} text-[15px]`} onClick={() => void kopyala()}>
                Kopyala
              </button>
              <button
                type="button"
                className={`${BAG} text-[15px]`}
                onClick={() => gonder({ tur: 'yeniTohum', tohum: yeniTohum() })}
              >
                Yeni sayı
              </button>
              <span className="text-sm text-ink-2" aria-live="polite">
                {kopyalanan !== null && kopyalanan === durum.gelismis.tohum ? 'Kopyalandı.' : ''}
              </span>
            </div>
            {hatalar.tohum && (
              <p id={tohumHataKimligi} data-testid="tohum-hatasi" className={HATA_METNI}>
                {hatalar.tohum}
              </p>
            )}
            {tekrarUyarisi && (
              <p
                data-testid="tekrar-uyarisi"
                role="status"
                className="m-0 mt-2 rounded-[10px] bg-warning-bg px-3 py-2 text-sm text-warning"
              >
                {tekrarUyarisi}
              </p>
            )}
            <p className={ACIKLAMA}>{TOHUM_ACIKLAMASI}</p>
          </div>

          <div>
            <button type="button" className={`${BAG} text-[15px]`} onClick={() => void sablonKaydet()}>
              Ayarları şablon olarak kaydet
            </button>
            {sablonHatasi && (
              <div data-testid="sablon-hatasi" className="mt-2.5">
                <HataKutusu tur="hata" {...hataGosterimi(sablonHatasi.kod, sablonHatasi.ayrinti)} />
              </div>
            )}
          </div>
        </div>
      </details>

      <AltCubuk geri={geri} devamMetni="Grupları oluştur" devamNedeni={neden} onDevam={atamaBaslat} />
    </>
  );
}
