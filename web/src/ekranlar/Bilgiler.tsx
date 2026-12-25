// Bilgiler ekranı (tasarım §5.2, §6.3): kişileri tanıtan sütun, dengelenecek bilgilerin seçimi,
// tür, tabaka, ondalık ayırıcı sorusu, "Diğer" birleştirmesi, şablon eşleştirmesi ve kimlik sorusu.
import { Fragment, useLayoutEffect, useRef, useState, type KeyboardEvent, type MouseEvent, type RefObject } from 'react';
import type { EkranOzellikleri } from '../App';
import { bosAlanlar, hataGosterimi, uyariMetni, veListesi } from '../hatalar';
import { useDil, useMetinler } from '../metin/baglam';
import type { Metinler, Parca } from '../metin/tipler';
import {
  apaKutusuVar,
  cokSecenekBilgisi,
  devamNedeni,
  kilitNedeni,
  kimlikBenzeriNedeni,
  ondalikDenetimi,
  tekDegerBosIletisi,
  type BilgiAyari,
  type Durum,
  type Eylem,
} from '../model/durum';
import { baslikSoruEki, ondalikSorusu, sayiOkunusu } from '../model/sayi-okunusu';
import { sayiOlmayanUyarisi } from '../model/sayi-olmayan';
import { duzeyAdi } from '../model/duzey';
import { digerBirlestirmeleri, sutunTuru } from '../model/yapilandirma';
import type { ColumnSchema } from '../tipler/cekirdek/ColumnSchema';
import type { OndalikAyirici } from '../tipler/cekirdek/OndalikAyirici';
import type { Uyari } from '../tipler/cekirdek/Uyari';
import { Anahtar } from '../ui/Anahtar';
import { AltCubuk } from '../ui/AltCubuk';
import { HataKutusu } from '../ui/HataKutusu';

type Gonder = (e: Eylem) => void;

const BAG = 'cursor-pointer border-0 bg-transparent p-0 text-link hover:underline';
const IKINCIL_DUGME = 'rounded-full bg-surface-2 px-3.5 py-1.5 text-sm font-medium text-ink';
const BILGI_KUTUSU = 'rounded-[10px] bg-info-bg px-3 py-2 text-sm text-info';

/** Seçenek düğmesi (ayırıcı ve kimlik soruları); seçili olan `aria-pressed`. */
function secenekSinifi(secili: boolean): string {
  return [
    'rounded-xl border px-3.5 py-2 text-[15px]',
    secili ? 'border-accent bg-info-bg font-semibold text-info' : 'border-line-strong bg-surface text-ink',
  ].join(' ');
}

/** Sütuna bağlı uyarının sütun adı (yalnız `sutun` metni taşıyan uyarılar). */
function uyariSutunu(u: Uyari): string | null {
  return 'sutun' in u && typeof u.sutun === 'string' ? u.sutun : null;
}

/** Düz ve kalın parçalardan metin. */
function Parcalar({ parcalar }: { parcalar: Parca[] }) {
  return (
    <>
      {parcalar.map((p, i) => (typeof p === 'string' ? <Fragment key={i}>{p}</Fragment> : <b key={i}>{p.kalin}</b>))}
    </>
  );
}

function Rozet({ durum }: { durum: BilgiAyari['durum'] }) {
  const m = useMetinler().bilgiler;
  if (durum === 'normal') return null;
  return (
    <span data-testid="rozet" className="ml-1.5 inline-block rounded-full bg-info-bg px-2 py-0.5 align-[1px] text-xs font-normal text-info">
      {durum === 'yeni' ? m.rozetYeni : m.rozetGozden}
    </span>
  );
}

type Secenek = { ayirici: OndalikAyirici; metin: string };

/**
 * Belirsiz ayırıcı sorusu ve iki seçenek. Metin ve düğmeler örneğin iki okunuşudur; okunuş
 * üretilemezse (beklenmeyen örnek) genel soru ve "Nokta"/"Virgül" düğmeleri.
 */
function ayiriciSorusu(
  baslik: string,
  ornek: string | undefined,
  m: Metinler,
): { metin: string; secenekler: Secenek[] } {
  if (ornek !== undefined) {
    try {
      const metin = ondalikSorusu(baslik, ornek, m);
      const noktali = ornek.includes('.');
      const binlik = sayiOkunusu(ornek, noktali ? 'virgul' : 'nokta');
      const ondalik = sayiOkunusu(ornek, noktali ? 'nokta' : 'virgul');
      if (binlik && ondalik)
        return {
          metin,
          secenekler: [
            { ayirici: noktali ? 'virgul' : 'nokta', metin: binlik.okunus },
            { ayirici: noktali ? 'nokta' : 'virgul', metin: ondalik.okunus },
          ],
        };
    } catch {
      // Aşağıdaki genel soruya düşülür.
    }
  }
  return {
    metin: m.bilgiler.ondalikGenel(baslik, ornek),
    secenekler: [
      { ayirici: 'nokta', metin: m.bilgiler.nokta },
      { ayirici: 'virgul', metin: m.bilgiler.virgul },
    ],
  };
}

function AyiriciSorusu({ b, ornek, gonder }: { b: BilgiAyari; ornek: string | undefined; gonder: Gonder }) {
  const { metin, secenekler } = ayiriciSorusu(b.baslik, ornek, useMetinler());
  return (
    <div data-testid="ayirici-sorusu" className="rounded-[14px] bg-warning-bg px-4 py-3.5 text-[15px] text-warning">
      <p className="m-0">{metin}</p>
      <div className="mt-2.5 flex flex-wrap gap-2">
        {secenekler.map((s) => (
          <button
            key={s.ayirici}
            type="button"
            aria-pressed={b.ayirici === s.ayirici}
            className={secenekSinifi(b.ayirici === s.ayirici)}
            onClick={() => gonder({ tur: 'ayiriciSec', index: b.index, ayirici: s.ayirici })}
          >
            {s.metin}
          </button>
        ))}
      </div>
    </div>
  );
}

/**
 * Kapalı sayı sütununda ondalık ayırıcı çelişkisi: uyarı ve ayırıcı seçimi. Devam'ı kilitlemez;
 * seçilirse sütun APA tablosuna girer, seçime uymayan sayılar boş sayılır (tasarım §7.1).
 */
function KapaliCeliski({ b, gonder }: { b: BilgiAyari; gonder: Gonder }) {
  const m = useMetinler().bilgiler;
  const secenekler: Secenek[] = [
    { ayirici: 'nokta', metin: m.nokta },
    { ayirici: 'virgul', metin: m.virgul },
  ];
  return (
    <div data-testid="kapali-celiski" className="rounded-[14px] bg-warning-bg px-4 py-3.5 text-[15px] text-warning">
      <p className="m-0">{m.kapaliCeliski(b.baslik)}</p>
      <code data-testid="hata-kodu" className="mt-1 block select-text font-mono text-xs">
        ONDALIK_AYIRICI_CELISKI
      </code>
      <div role="group" aria-label={m.ayiriciGrubu(b.baslik)} className="mt-2.5 flex flex-wrap gap-2">
        {secenekler.map((s) => (
          <button
            key={s.ayirici}
            type="button"
            aria-pressed={b.ayirici === s.ayirici}
            className={secenekSinifi(b.ayirici === s.ayirici)}
            onClick={() => gonder({ tur: 'ayiriciSec', index: b.index, ayirici: s.ayirici })}
          >
            {s.metin}
          </button>
        ))}
      </div>
    </div>
  );
}

function DigerOnerisi({ durum, b, gonder }: { durum: Durum; b: BilgiAyari; gonder: Gonder }) {
  const mt = useMetinler();
  const birlestirmeler = digerBirlestirmeleri(durum, b.index);
  if (birlestirmeler.length === 0) return null;
  const ad = (d: Parameters<typeof duzeyAdi>[0]) => duzeyAdi(d, mt);
  const cumleler = birlestirmeler.map((m) =>
    mt.bilgiler.digerOnerisi(m.from.length, m.from.map(ad).join(', '), b.digerBirlestir ? ad(m.to) : null),
  );
  return (
    <p data-testid="diger-onerisi" className="m-0 text-sm text-ink-2">
      {cumleler.join(' ')}
      {' · '}
      <button
        type="button"
        className={`${BAG} text-sm`}
        onClick={() => gonder({ tur: 'digerDegistir', index: b.index, birlestir: !b.digerBirlestir })}
      >
        {b.digerBirlestir ? mt.bilgiler.ayriTut : mt.bilgiler.birlestir}
      </button>
    </p>
  );
}

function BilgiSatiri({
  durum,
  b,
  sutun,
  uyarilar,
  gonder,
  onOnayla,
}: {
  durum: Durum;
  b: BilgiAyari;
  sutun: ColumnSchema | undefined;
  uyarilar: Uyari[];
  gonder: Gonder;
  /** Onay düğmesi kalkınca odak satırın anahtarına taşınır. */
  onOnayla: (index: number) => void;
}) {
  const mt = useMetinler();
  const m = mt.bilgiler;
  const [dil] = useDil();
  const kategorik = b.tur === 'secenek';
  const kilit = kilitNedeni(durum, b.index);
  // Kimlik sorusundaki iki sütun soruyla onaylanır; o sürede ayrıca onay istenmez.
  const soru = durum.kimlikSorusu;
  const onayBekliyor = !b.onaylandi && !(soru && (b.index === soru.sablondakiIndex || b.index === soru.yeniIndex));
  // Ondalık denetimi sayı türündeki her sütunda (kapalıda da: APA tablosuna girer); yalnız
  // açıkken Devam'ı kilitler.
  const denetim = ondalikDenetimi(durum, b);
  const ondalik = sutun?.ondalik;
  const belirsiz = typeof ondalik === 'object' && 'Belirsiz' in ondalik ? ondalik.Belirsiz : null;
  const celiski = typeof ondalik === 'object' && 'Celiski' in ondalik ? ondalik.Celiski : null;
  // Kapalı ve önerisi kullanılamaz olan sütun yapılandırmaya `kullanilamaz` gider; tür yazısı da
  // bunu söyler (metin tablosu bölüm 4, 1. gözlem).
  const kullanilamaz = sutunTuru(b) === 'kullanilamaz';
  const tur = kullanilamaz ? m.kullanilamazTuru : kategorik ? m.secenekSayisi(sutun?.distinct ?? 0) : m.sayi;
  const diger = digerBirlestirmeleri(durum, b.index).length > 0;
  const cokSecenek = cokSecenekBilgisi(durum, b, mt);
  // "APA tablosunda göster" yalnız kapalı satırda (§13); kimlik benzeri sütunda neden satırı.
  const apaKutusu = apaKutusuVar(durum, b);
  const apaNedeni = kimlikBenzeriNedeni(durum, b, mt);
  // Tek değer + boş hücreli sütun (Görev 31a): boşların eksik sayıldığını söyleyen ileti.
  const tekDegerBos = tekDegerBosIletisi(durum, b, mt);
  // "Diğer" önerisi varken aynı seçenekleri anan nadir düzey uyarısı yinelenmez; çok seçenek
  // bilgisi görünürken aynı sütunun çok düzeyli uyarısı da yinelenmez.
  // Sayı olmayan değer uyarısı sütunun şimdiki türüne göre sütun verisinden kurulur; şemadaki
  // kopyası (yalnız önerilen tür sayıysa gelir) yinelenmesin diye burada elenir. Metin o anki
  // eksik veri yöntemiyle kurulur (Görev 33).
  const sayiOlmayan = sayiOlmayanUyarisi(sutun, b, durum.gelismis.eksik);
  const gosterilenUyarilar = uyarilar.filter(
    (u) =>
      !(diger && u.kod === 'NADIR_DUZEY') &&
      !(cokSecenek && u.kod === 'COK_DUZEYLI') &&
      u.kod !== 'SAYI_OLMAYAN_DEGER',
  );

  const altlar = [
    apaNedeni && (
      <p key="apa-nedeni" data-testid="apa-nedeni" className={`m-0 ${BILGI_KUTUSU}`}>
        {apaNedeni}
      </p>
    ),
    denetim && belirsiz && <AyiriciSorusu key="ayirici" b={b} ornek={belirsiz.ornekler[0]} gonder={gonder} />,
    denetim && !b.acik && celiski && <KapaliCeliski key="celiski" b={b} gonder={gonder} />,
    denetim && b.acik && celiski && (
      <HataKutusu
        key="celiski"
        tur="hata"
        {...hataGosterimi({
          kod: 'ONDALIK_AYIRICI_CELISKI',
          // Çekirdeğin bu hatadaki alanları (spec §6): sütun ve önce nokta, sonra virgül örnekleri.
          alanlar: { ...bosAlanlar(), sutun: b.baslik, ornekler: [...celiski.nokta, ...celiski.virgul] },
          // İleti alanlardan kurulur; ayrıntı ayrıca gösterilmez.
          ayrinti: { tr: '', en: '' },
        }, dil)}
      />
    ),
    b.acik && kategorik && <DigerOnerisi key="diger" durum={durum} b={b} gonder={gonder} />,
    tekDegerBos && (
      <p key="tek-deger-bos" data-testid="tek-deger-bos-iletisi" className={`m-0 ${BILGI_KUTUSU}`}>
        {tekDegerBos}
      </p>
    ),
    cokSecenek && (
      <p key="cok-secenek" data-testid="cok-secenek-bilgisi" className={`m-0 ${BILGI_KUTUSU}`}>
        {cokSecenek}
      </p>
    ),
    sayiOlmayan && (
      <p key="sayi-olmayan" data-testid="sutun-uyarisi" className={`m-0 ${BILGI_KUTUSU}`}>
        {uyariMetni(sayiOlmayan.uyari, undefined, sayiOlmayan.ayrinti, undefined, mt)}
      </p>
    ),
    ...gosterilenUyarilar.map((u, i) => (
      <p key={`uyari-${i}`} data-testid="sutun-uyarisi" className={`m-0 ${BILGI_KUTUSU}`}>
        {uyariMetni(u, undefined, undefined, undefined, mt)}
      </p>
    )),
  ].filter(Boolean);

  return (
    <div
      data-testid="bilgi-satiri"
      data-baslik={b.baslik}
      data-index={b.index}
      className="flex flex-wrap items-center gap-x-3.5 gap-y-2.5 border-b border-line py-3.5"
    >
      <div className="min-w-0 flex-1">
        <div className="font-medium break-words">
          {b.baslik}
          {onayBekliyor && <Rozet durum={b.durum} />}
        </div>
        <div className="text-sm text-ink-2">
          {tur}
          {/* "türü değiştir" yalnızca türü "kullanılamaz" olan satırda gizlenir (Görev 24c); kapalı ama
              kullanılabilir satırda kalır, çünkü tür APA tablosundaki gösterimi belirler. */}
          {!kullanilamaz && (
            <>
              {' · '}
              <button
                type="button"
                aria-label={m.turuDegistirEtiketi(b.baslik)}
                className={`${BAG} text-sm`}
                onClick={() => gonder({ tur: 'turDegistir', index: b.index, yeniTur: kategorik ? 'sayi' : 'secenek' })}
              >
                {m.turuDegistir}
              </button>
            </>
          )}
          {kategorik && b.acik && (
            <>
              <br />
              <label className="mt-1 inline-flex cursor-pointer items-center gap-1.5">
                <input
                  type="checkbox"
                  className="accent-accent"
                  checked={b.tabaka}
                  aria-describedby={`esit-dagit-yardimi-${b.index}`}
                  onChange={(e) => gonder({ tur: 'tabakaDegistir', index: b.index, tabaka: e.currentTarget.checked })}
                />
                {m.esitDagitEtiketi}
              </label>
              <span id={`esit-dagit-yardimi-${b.index}`} data-testid="esit-dagit-yardimi" className="mt-0.5 block">
                {m.esitDagitYardimi}
              </span>
            </>
          )}
          {apaKutusu && (
            <>
              <br />
              <label className="mt-1 inline-flex cursor-pointer items-center gap-1.5">
                <input
                  type="checkbox"
                  data-testid="apa-goster"
                  className="accent-accent"
                  checked={b.apaGoster}
                  onChange={(e) =>
                    gonder({ tur: 'apaGosterDegistir', index: b.index, goster: e.currentTarget.checked })
                  }
                />
                {m.apaGosterEtiketi}
              </label>
            </>
          )}
        </div>
      </div>
      {onayBekliyor && (
        <button
          type="button"
          aria-label={m.onaylaEtiketi(b.baslik)}
          className={IKINCIL_DUGME}
          onClick={() => onOnayla(b.index)}
        >
          {m.onayla}
        </button>
      )}
      {kilit && (
        <span id={`sabit-${b.index}`} data-testid="sabit-aciklama" className="min-w-0 flex-1 text-right text-sm text-ink-2">
          {kilit === 'bos' ? m.bosSutunAciklamasi : m.sabitSutunAciklamasi}
        </span>
      )}
      {/* Görünür durum yazısı (metin tablosu a); 900 pikselin altında gizli. Ekran okuyucu durumu
          anahtarın aria-checked'inden duyar, yazı yinelenmesin diye aria-hidden. */}
      <span data-testid="anahtar-durumu" aria-hidden="true" className="hidden text-sm text-ink-2 min-[900px]:inline">

        {m.anahtarDurumu(b.acik)}
      </span>
      <Anahtar
        acik={b.acik}
        etiket={m.dengelensinEtiketi(b.baslik)}
        disabled={kilit !== null && !b.acik}
        aciklamaKimligi={kilit ? `sabit-${b.index}` : undefined}
        onDegis={(acik) => gonder({ tur: acik ? 'bilgiAc' : 'bilgiKapa', index: b.index })}
      />
      {altlar.length > 0 && <div className="flex basis-full flex-col gap-2">{altlar}</div>}
    </div>
  );
}

/** Şablon eşleşmesinin özeti: yeni bilgi sayısı, dosyada olmayanlar, bulunamayan düzeyler. */
function SablonBandi({ durum }: { durum: Durum }) {
  const mt = useMetinler();
  const m = mt.bilgiler;
  const e = durum.sablon?.eslesme;
  if (!e) return null;
  // Çakışma sorusunun yeni kimlik sütunu soruyla onaylanır; sayıma girmez.
  const k = e.kimlik_cakismasi;
  const soruda = (baslik: string) => k !== null && k.geri_cekildi && baslik === k.yeni;
  const yeni = e.sutunlar.filter((s) => s.durum === 'yeni').length;
  const gozden = e.sutunlar.filter((s) => s.durum === 'gozden_gecir' && !soruda(s.baslik)).length;
  return (
    <div data-testid="sablon-bandi" className="mb-3.5 rounded-[14px] bg-info-bg px-4 py-3 text-[15px] text-info">
      {m.sablonUygulandi}
      {(yeni > 0 || gozden > 0) && ' '}
      {yeni > 0 && gozden === 0 && <Parcalar parcalar={m.sablonYeni(yeni)} />}
      {yeni === 0 && gozden > 0 && <Parcalar parcalar={m.sablonGozden(gozden)} />}
      {yeni > 0 && gozden > 0 && <Parcalar parcalar={m.sablonYeniVeGozden(yeni, gozden)} />}
      {e.dosyada_olmayan.length > 0 && m.sablonDosyadaYok(veListesi(e.dosyada_olmayan, mt))}
      {e.bulunamayan_duzeyler
        .filter((d) => d.duzeyler.length > 0)
        .map((d) =>
          m.sablonDuzeyYok(
            d.sutun,
            veListesi(
              d.duzeyler.map((x) => duzeyAdi(x, mt)),
              mt,
            ),
          ),
        )
        .join('')}
    </div>
  );
}

/** Şablonla dosyanın farklı kimlik önerdiği durumda tek düz soru ve iki düğme. */
function KimlikSorusu({ durum, onSec }: { durum: Durum; onSec: (index: number) => void }) {
  const m = useMetinler().bilgiler;
  const s = durum.kimlikSorusu;
  if (!s) return null;
  return (
    <div data-testid="kimlik-sorusu" className="mb-3.5 rounded-[14px] bg-warning-bg px-4 py-3.5 text-[15px] text-warning">
      <p className="m-0">{m.kimlikSorusu(s.sablondaki, baslikSoruEki(s.sablondaki), s.yeni, baslikSoruEki(s.yeni))}</p>
      <div className="mt-2.5 flex flex-wrap gap-2">
        {[
          { ad: s.sablondaki, index: s.sablondakiIndex },
          { ad: s.yeni, index: s.yeniIndex },
        ].map((c) => (
          <button
            key={c.index}
            type="button"
            className={secenekSinifi(false)}
            onClick={() => onSec(c.index)}
          >
            {c.ad}
          </button>
        ))}
      </div>
    </div>
  );
}

const YOK = '';

/** Üst satırın sol yanı: kişileri tanıtan sütun, değiştirme listesi ve (gerekirse) onayı. */
function KimlikSatiri({
  durum,
  gonder,
  uyarilar,
  degistirRef,
  onOnayla,
}: {
  durum: Durum;
  gonder: Gonder;
  uyarilar: Uyari[];
  /** "değiştir" ya da "seç" düğmesi: kalkan denetimlerden sonra odağın döndüğü yer. */
  degistirRef: RefObject<HTMLButtonElement | null>;
  onOnayla: (index: number) => void;
}) {
  const mt = useMetinler();
  const m = mt.bilgiler;
  const [secimAcik, setSecimAcik] = useState(false);
  const kimlik = durum.bilgiler.find((b) => b.index === durum.kimlik) ?? null;

  // Seçim her değişiklikte uygulanır, liste açık kalır (klavyeyle oklarla gezilebilsin);
  // odaktan çıkınca ya da Escape ile kapanır.
  function secildi(deger: string) {
    gonder({ tur: 'kimlikSec', index: deger === YOK ? null : Number(deger) });
  }

  // Liste açıkken "değiştir"e basmak odağı listeden almasın (kapanıp yeniden açılmasın).
  function tutAcik(e: MouseEvent) {
    if (secimAcik) e.preventDefault();
  }

  function tus(e: KeyboardEvent<HTMLSelectElement>) {
    if (e.key !== 'Escape') return;
    e.preventDefault();
    setSecimAcik(false);
    degistirRef.current?.focus();
  }

  let metin = null;
  if (!durum.kimlikSorusu) {
    metin = kimlik ? (
      <>
        {m.kimlikEtiketi} <b className="font-semibold break-words text-ink">{kimlik.baslik}</b>
        {!kimlik.onaylandi && <Rozet durum={kimlik.durum} />}
        {' · '}
        <button
          type="button"
          ref={degistirRef}
          aria-label={m.kimlikDegistirEtiketi}
          className={`${BAG} text-sm`}
          onMouseDown={tutAcik}
          onClick={() => setSecimAcik(true)}
        >
          {m.degistir}
        </button>
        {!kimlik.onaylandi && (
          <>
            {' '}
            <button
              type="button"
              aria-label={m.onaylaEtiketi(kimlik.baslik)}
              className={`${IKINCIL_DUGME} ml-1`}
              onClick={() => onOnayla(kimlik.index)}
            >
              {m.onayla}
            </button>
          </>
        )}
      </>
    ) : (
      <>
        {m.kimlikYok}
        {' · '}
        <button
          type="button"
          ref={degistirRef}
          aria-label={m.kimlikSecEtiketi}
          className={`${BAG} text-sm`}
          onMouseDown={tutAcik}
          onClick={() => setSecimAcik(true)}
        >
          {m.sec}
        </button>
      </>
    );
  }

  return (
    <div data-testid="kimlik-satiri" className="min-w-0 flex-1 text-sm text-ink-2">
      {metin}
      {secimAcik && !durum.kimlikSorusu && (
        <div className="mt-1.5">
          <select
            data-testid="kimlik-secimi"
            aria-label={m.kimlikSecimi}
            autoFocus
            value={durum.kimlik === null ? YOK : String(durum.kimlik)}
            onChange={(e) => secildi(e.currentTarget.value)}
            onKeyDown={tus}
            onBlur={() => setSecimAcik(false)}
            className="max-w-full rounded-lg border border-line-strong bg-surface px-2 py-1 text-ink"
          >
            <option value={YOK}>{m.kimlikYokSecenegi}</option>
            {durum.bilgiler.map((b) => (
              <option key={b.index} value={String(b.index)}>
                {b.baslik}
              </option>
            ))}
          </select>
        </div>
      )}
      {kimlik &&
        uyarilar.map((u, i) => (
          <p key={i} data-testid="sutun-uyarisi" className={`m-0 mt-1.5 ${BILGI_KUTUSU}`}>
            {uyariMetni(u, undefined, undefined, undefined, mt)}
          </p>
        ))}
    </div>
  );
}

export function Bilgiler({ durum, gonder, git, geri }: EkranOzellikleri) {
  const mt = useMetinler();
  const m = mt.bilgiler;
  const sema = durum.dosya?.sema;
  const liste = durum.bilgiler.filter((b) => b.index !== durum.kimlik);
  // Kilitli (boş ya da herkeste aynı) sütunlar "Tümü"ne sayılmaz (açılamazlar).
  const adaylar = liste.filter((b) => kilitNedeni(durum, b.index) === null);
  const acikSayisi = adaylar.filter((b) => b.acik).length;
  const hepsiAcik = adaylar.length > 0 && acikSayisi === adaylar.length;
  const tumuMetni = m.tumuDurumu(acikSayisi, adaylar.length);

  // Uyarılar sütunlarına dağıtılır; sütunsuz (ya da listede olmayan sütunu anan) uyarılar üstte.
  const sutunUyarilari = new Map<string, Uyari[]>();
  const genel: Uyari[] = [];
  const basliklar = new Set(durum.bilgiler.map((b) => b.baslik));
  for (const u of sema?.warnings ?? []) {
    const s = uyariSutunu(u);
    if (s !== null && basliklar.has(s)) sutunUyarilari.set(s, [...(sutunUyarilari.get(s) ?? []), u]);
    else genel.push(u);
  }
  const kimlikBasligi = durum.bilgiler.find((b) => b.index === durum.kimlik)?.baslik;

  // Etkinleştirilen denetim kalkınca (Onayla, kimlik sorusu) odak yakındaki kalıcı denetime taşınır.
  const listeRef = useRef<HTMLDivElement>(null);
  const degistirRef = useRef<HTMLButtonElement>(null);
  const [odak, setOdak] = useState<{ tur: 'degistir' } | { tur: 'anahtar'; index: number } | null>(null);
  useLayoutEffect(() => {
    if (!odak) return;
    setOdak(null);
    if (odak.tur === 'degistir') degistirRef.current?.focus();
    else
      listeRef.current
        ?.querySelector<HTMLElement>(`[data-index="${odak.index}"] [role="switch"]`)
        ?.focus();
  }, [odak]);

  function satirOnayla(index: number) {
    gonder({ tur: 'yeniOnayla', index });
    setOdak({ tur: 'anahtar', index });
  }
  function kimlikOnayla(index: number) {
    gonder({ tur: 'yeniOnayla', index });
    setOdak({ tur: 'degistir' });
  }
  function soruYanitla(index: number) {
    gonder({ tur: 'kimlikSec', index });
    setOdak({ tur: 'degistir' });
  }

  return (
    <>
      <h1 className="mb-2 text-[clamp(26px,3.2vw,38px)] leading-[1.15] font-bold tracking-[-0.02em]">
        {m.baslik}
      </h1>
      <p data-testid="bilgiler-alt-satiri" className="mb-2 text-[17px] text-ink-2">
        {m.altSatir}
      </p>
      <p data-testid="tur-yardimi" className="mb-7 text-[15px] text-ink-2">
        {m.turYardimi}
      </p>
      <SablonBandi durum={durum} />
      {genel.length > 0 && (
        <div data-testid="genel-uyarilar" className="mb-3.5 rounded-[14px] bg-info-bg px-4 py-3 text-[15px] text-info">
          {genel.map((u, i) => (
            <p key={i} className="m-0">
              {uyariMetni(u, undefined, undefined, undefined, mt)}
            </p>
          ))}
        </div>
      )}
      <div className="rounded-[18px] bg-surface px-[22px] py-5">
        <KimlikSorusu durum={durum} onSec={soruYanitla} />
        <div className="flex flex-wrap items-center justify-between gap-3 border-b border-line pb-2.5">
          <KimlikSatiri
            durum={durum}
            gonder={gonder}
            uyarilar={kimlikBasligi !== undefined ? (sutunUyarilari.get(kimlikBasligi) ?? []) : []}
            degistirRef={degistirRef}
            onOnayla={kimlikOnayla}
          />
          <div className="flex items-center gap-2.5 text-[15px]">
            <span data-testid="tumu-durumu">{tumuMetni}</span>
            <Anahtar
              acik={hepsiAcik}
              etiket={m.tumunuAcKapa}
              disabled={adaylar.length === 0}
              onDegis={() => gonder({ tur: 'tumunuAcKapa' })}
            />
          </div>
        </div>
        <div ref={listeRef} data-testid="bilgi-listesi" className="grid grid-cols-1 items-start gap-x-8 min-[900px]:grid-cols-2">
          {liste.map((b) => (
            <BilgiSatiri
              key={b.index}
              durum={durum}
              b={b}
              sutun={sema?.columns.find((c) => c.index === b.index)}
              uyarilar={sutunUyarilari.get(b.baslik) ?? []}
              gonder={gonder}
              onOnayla={satirOnayla}
            />
          ))}
        </div>
      </div>
      <AltCubuk geri={geri} devamMetni={mt.ortak.devam} devamNedeni={devamNedeni(durum, 2, mt)} onDevam={() => git(3)} />
    </>
  );
}
