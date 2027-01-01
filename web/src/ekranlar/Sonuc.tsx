// Sonuç ekranı (tasarım §5.5): hüküm, grup sayıları, "Excel'i indir", şablon kaydetme, bilgi
// durum listesi, tekrar uyarısı, katlı "Ayrıntılı denge raporu" (Love grafiği, APA tablosu ve
// kopyalama, tablo, p-notu,
// teknik özet, uyarılar), "Ayarlara dön" ve onaylı "Yeni dosyayla başla". İstatistik terimleri
// (M, a, r, SMD, p) yalnız katlı raporun içindedir; tek istisna, seçili α 0,05 değilken indirme
// düğmesinin altındaki nottur (seçim katlı raporun içinde kaldığı için).
import { useId, useRef, useState } from 'react';
import type { EkranOzellikleri } from '../App';
import { tabakalamaKapaliMetni, hataGosterimi, hataNesnesi, uyariMetni } from '../hatalar';
import { indir } from '../indir';
import { useDil, useMetinler } from '../metin/baglam';
import { sayiBicimle } from '../metin/sayi';
import { sablonDosyaAdi, sonucDosyaAdi } from '../model/dosya-adi';
import { duzeyAdi } from '../model/duzey';
import {
  indirilmemisSonucVar,
  seciliIndirildi,
  sonucGrupAdlari,
  tekrarUyarisiMetni,
  yeniDosyaSorusu,
} from '../model/durum';
import { bilgiDurumlari, ekranUyarilari, eksikDokumu, farkAyrintilari, grafikBasligi, grafikOzeti, hukum, loveSatirlari, sabitAtananlar, sayiBicim, type BilgiDurumu, type Hukum } from '../model/sonuc';
import { yeniTohum } from '../model/tohum';
import type { Alfa } from '../tipler/cekirdek/Alfa';
import type { GrafikDegeri } from '../tipler/cekirdek/GrafikDegeri';
import type { RaporSatiri } from '../tipler/cekirdek/RaporSatiri';
import { ApaTablosu } from '../ui/ApaTablosu';
import { HataKutusu } from '../ui/HataKutusu';
import { LoveGrafigi } from '../ui/LoveGrafigi';
import { YeniDosyaOnayi } from '../ui/YeniDosyaOnayi';
import type { WasmIstemciHatasi } from '../wasm-client';

const KART = 'rounded-[18px] bg-surface px-[clamp(14px,3vw,22px)] py-5';
const BAG = 'cursor-pointer border-0 bg-transparent p-0 text-link hover:underline';
const IKINCIL_DUGME = 'rounded-full bg-surface-2 px-[22px] py-[11px] font-medium text-ink';
const KUCUK = 'text-sm text-ink-2';

const HUKUM_RENGI: Record<Hukum['tur'], string> = { iyi: 'text-success', dikkat: 'text-warning', notr: 'text-ink' };

const TANIMSIZ_DEGER: GrafikDegeri = { fark: '—', deney: '—', kontrol: '—', p: '—', deney_ozet: '—', kontrol_ozet: '—' };

function DurumSatiri({ d }: { d: BilgiDurumu }) {
  const mt = useMetinler();
  const m = mt.sonuc;
  const etiket =
    d.durum === 'herkeste_ayni' ? (
      <span className="rounded-full bg-surface-2 px-2.5 py-[3px] text-sm whitespace-nowrap text-ink-2">{m.herkesteAyni}</span>
    ) : d.durum === 'kucuk_fark' ? (
      <span className="rounded-full bg-warning-bg px-2.5 py-[3px] text-sm whitespace-nowrap text-warning">{m.kucukFark}</span>
    ) : (
      <span className="rounded-full bg-success-bg px-2.5 py-[3px] text-sm whitespace-nowrap text-success">{m.dengeli}</span>
    );
  return (
    <div
      data-testid="durum-satiri"
      data-baslik={d.degisken}
      className="flex items-start justify-between gap-4 border-b border-line py-3"
    >
      <div className="min-w-0">
        <div className="break-words">
          {d.degisken}
          {d.tabaka === 'etkin' && <span className={KUCUK}>{m.orantiliDagitildi}</span>}
          {d.tabaka === 'cokmus' && (
            <>
              {' '}
              <span className="rounded-full bg-warning-bg px-2 py-[2px] text-sm text-warning">{m.orantiliDagitilamadi}</span>
            </>
          )}
        </div>
        {d.aciklama && <p className={`m-0 mt-1 ${KUCUK}`}>{d.aciklama}</p>}
        {d.tabaka === 'cokmus' && <p className={`m-0 mt-1 ${KUCUK}`}>{tabakalamaKapaliMetni([d.degisken], mt)}</p>}
        {d.birlestirme && (
          <p data-testid="birlestirme" className="m-0 mt-1.5 rounded-[10px] bg-info-bg px-3 py-2 text-sm text-info">
            {d.birlestirme}
          </p>
        )}
      </div>
      {d.tabaka === 'yok' && etiket}
    </div>
  );
}

/**
 * Ayrıntılı tablo. Sayılar burada biçimlenmez: grup değerleri, SMD ve p çekirdeğin
 * `grafik` dizisinden (rapor satırıyla aynı sıra) olduğu gibi yazılır; APA tablosuyla aynı metin.
 */
function RaporTablosu({ satirlar, grafik, adlar }: { satirlar: RaporSatiri[]; grafik: GrafikDegeri[]; adlar: [string, string] }) {
  const mt = useMetinler();
  const m = mt.sonuc;
  const TH = 'border-b border-line px-2 py-1.5 text-left font-medium text-ink-2';
  const TD = 'border-b border-line px-2 py-1.5 align-top';
  return (
    <div className="overflow-x-auto">
      <table data-testid="rapor-tablosu" className="w-full border-collapse text-[13px]">
        <thead>
          <tr>
            <th className={TH}>{m.tabloBilgi}</th>
            <th className={TH}>{m.tabloSecenek}</th>
            <th className={TH}>{adlar[0]}</th>
            <th className={TH}>{adlar[1]}</th>
            <th className={TH}>SMD</th>
            <th className={TH}>p</th>
            <th className={TH}>{m.tabloTest}</th>
          </tr>
        </thead>
        <tbody>
          {satirlar.map((s, i) => {
            const gosterge = s.tur === 'Gosterge';
            // Gösterge satırında da `degisken` bilginin adıdır (spec §4.3; "Eksik: " öneki yok).
            const bilgi = s.degisken;
            const secenek = gosterge ? m.tabloEksik : s.tur === 'Duzey' ? (s.duzey === null ? '—' : duzeyAdi(s.duzey, mt)) : '';
            const isaret = s.smd !== null && Number.isFinite(s.smd) && Math.abs(s.smd) >= 0.1;
            const g = grafik[i] ?? TANIMSIZ_DEGER;
            return (
              <tr key={i}>
                <td className={TD}>{bilgi}</td>
                <td className={TD}>{secenek}</td>
                <td className={`${TD} tabular-nums`}>{g.deney_ozet}</td>
                <td className={`${TD} tabular-nums`}>{g.kontrol_ozet}</td>
                <td className={`${TD} tabular-nums ${isaret ? 'text-warning' : ''}`}>
                  {isaret ? `▲ ${g.fark}` : g.fark}
                </td>
                <td className={`${TD} tabular-nums`}>{g.p}</td>
                <td className={TD}>{s.test ? m.testAdlari[s.test.tur] : '—'}</td>
              </tr>
            );
          })}
        </tbody>
      </table>
    </div>
  );
}

export function Sonuc({ durum, gonder, istemci, git }: EkranOzellikleri) {
  const [sablonHatasi, setSablonHatasi] = useState<WasmIstemciHatasi | null>(null);
  const notKimligi = useId();
  const [onaySoruluyor, setOnaySoruluyor] = useState(false);
  const yeniDugmesi = useRef<HTMLButtonElement>(null);
  const mt = useMetinler();
  const m = mt.sonuc;
  const [dil] = useDil();
  const sonuc = durum.sonuc;
  if (!sonuc) return null;

  const { rapor, uyarilar, kriter, yapilandirma } = sonuc;
  /** Seçili α'nın tablosu ve dosyası. */
  const secili = sonuc.sonuclar[sonuc.alfa];
  const alfaNotu = sonuc.alfa === '0.05' ? null : m.alfaIndirmeNotu(sonuc.alfa);
  // Varsayılan grup adları atamadan sonra da arayüzün diline uyar (karar 4); dosya ve APA da öyle.
  const adlar = sonucGrupAdlari(sonuc, dil);
  const baglam = {
    tabakaSutunlari: yapilandirma.columns.filter((c) => c.esit_dagit).map((c) => c.header),
    tabakalamaEtkin: !uyarilar.some((u) => u.kod === 'TABAKALAMA_KAPALI'),
  };
  const sabit = sabitAtananlar(rapor, yapilandirma);
  const gosterilenUyarilar = ekranUyarilari(uyarilar);
  const durumlar = bilgiDurumlari(rapor, yapilandirma, uyarilar, adlar, sabit, mt, dil);
  const h = hukum(durumlar, uyarilar, kriter, mt);
  const loveGruplari = loveSatirlari(rapor, yapilandirma, sabit, mt, durum.dosya?.sema ?? null);
  const tekrar = tekrarUyarisiMetni(durum, mt);
  const { n_t, n_c, m: mOlcut, a, r, cekim } = rapor.genel;
  const toplam = durum.dosya?.sema.n_rows ?? n_t + n_c;
  const disarida = Math.max(0, toplam - n_t - n_c);
  /** "gruba alınmayan N"nın dökümü (Görev 32): eksik bilgi yüzünden dışarıda kalan yoksa `null`. */
  const dokum = eksikDokumu({ eksikSayilari: sonuc.eksikSayilari, uyarilar, toplam, disarida }, mt);

  /** İndirme anındaki arayüz dilinin dosyası (spec §4.1, §12/4); iki dilde atama aynı. */
  function excelIndir() {
    indir(secili.xlsx[dil], sonucDosyaAdi(yapilandirma.input_name, yapilandirma.created_at_unix_ms, sonuc!.alfa, dil));
    gonder({ tur: 'indirildi' });
    setOnaySoruluyor(false);
  }

  /** Açık yeni dosya onayı kapanır: sorusu önceki α'nın indirilmediğini söylüyordu. */
  function alfaSec(alfa: Alfa) {
    gonder({ tur: 'alfaSec', alfa });
    setOnaySoruluyor(false);
  }

  async function sablonKaydet() {
    setSablonHatasi(null);
    try {
      const sablon = await istemci.sablonYapilandirmadan(yapilandirma, sonuc!.alfa);
      const metin = await istemci.sablonYaz(sablon);
      indir(new TextEncoder().encode(metin), sablonDosyaAdi(yapilandirma.input_name, dil), 'application/json');
    } catch (e) {
      setSablonHatasi(hataNesnesi(e));
    }
  }

  /** Onaydan vazgeçilince odak onayı açan düğmeye döner. */
  function vazgec() {
    setOnaySoruluyor(false);
    yeniDugmesi.current?.focus();
  }

  function yeniDosya() {
    gonder({ tur: 'sifirla', tohum: yeniTohum() });
    git(1);
  }

  return (
    <>
      {tekrar && (
        <p
          data-testid="tekrar-uyarisi"
          role="status"
          className="m-0 mb-4 rounded-[14px] bg-warning-bg px-4 py-3 text-[15px] text-warning"
        >
          {tekrar}
        </p>
      )}

      <div className="flex flex-col items-center pt-5 pb-2 text-center">
        <h1
          className={`m-0 mb-1.5 text-[clamp(28px,3.6vw,40px)] leading-[1.15] font-bold tracking-[-0.02em] ${HUKUM_RENGI[h.tur]}`}
        >
          {h.baslik}
        </h1>
        {h.alt && <p className="m-0 mb-1 text-[17px] text-ink-2">{h.alt}</p>}
        <p data-testid="grup-sayilari" className={`m-0 ${dokum ? 'mb-1.5' : 'mb-6'} text-[17px] text-ink-2`}>
          {m.grupSayilari(adlar[0], n_t, adlar[1], n_c)}
          {disarida > 0 && m.disarida(disarida)}
        </p>
        {dokum && (
          <p data-testid="eksik-dokumu" className={`m-0 mb-6 max-w-[60ch] ${KUCUK}`}>
            {dokum}
          </p>
        )}
        <button
          type="button"
          onClick={excelIndir}
          aria-describedby={alfaNotu ? notKimligi : undefined}
          className="w-full rounded-full bg-accent px-8 py-3.5 text-[17px] font-semibold text-on-accent sm:w-auto"
        >
          {m.excelIndir}
        </button>
        {alfaNotu && (
          <p id={notKimligi} data-testid="alfa-indirme-notu" className={`m-0 mt-2 ${KUCUK}`}>
            {alfaNotu}
          </p>
        )}
        <p className={`m-0 mt-2 min-h-5 ${KUCUK}`} aria-live="polite">
          {seciliIndirildi(sonuc) ? m.indirildi : ''}
        </p>
        <button type="button" className={`${BAG} mt-1 text-sm`} onClick={() => void sablonKaydet()}>
          {m.sablonKaydet}
        </button>
        {sablonHatasi && (
          <div data-testid="sablon-hatasi" className="mt-2.5 w-full text-left">
            <HataKutusu tur="hata" {...hataGosterimi(sablonHatasi, dil)} />
          </div>
        )}
      </div>

      {durumlar.length > 0 && (
        <div className={`mt-6 ${KART}`}>
          <div data-testid="durum-listesi" className="grid grid-cols-1 items-start gap-x-8 min-[900px]:grid-cols-2">
            {durumlar.map((d) => (
              <DurumSatiri key={d.degisken} d={d} />
            ))}
          </div>
        </div>
      )}

      <details className={`group mt-3.5 ${KART}`}>
        <summary className="cursor-pointer list-none py-1.5 text-base text-link [&::-webkit-details-marker]:hidden">
          <span
            aria-hidden="true"
            className="mr-2 inline-block transition-transform duration-150 group-open:rotate-90 motion-reduce:transition-none"
          >
            ›
          </span>
          {m.ayrintiliRapor}
        </summary>
        <div className="mt-3 flex flex-col gap-4">
          <LoveGrafigi
            gruplar={loveGruplari}
            grafik={sonuc.grafik[dil]}
            adlar={adlar}
            baslik={grafikBasligi(durumlar, farkAyrintilari(rapor, durumlar, mt), h.tur, mt)}
            ozet={h.tur === 'notr' ? null : grafikOzeti(loveGruplari, rapor, mt)}
          />
          <ApaTablosu apa={secili.apa[dil]} alfa={sonuc.alfa} onAlfa={alfaSec} />
          <h2 className="m-0 mt-2 text-base font-semibold">{m.tablo}</h2>
          <RaporTablosu satirlar={rapor.satirlar} grafik={sonuc.grafik[dil]} adlar={adlar} />
          <p data-testid="p-notu" className={`m-0 ${KUCUK}`}>
            {m.pNotu}
          </p>
          <h2 className="m-0 mt-2 text-base font-semibold">{m.teknikOzet}</h2>
          <p data-testid="teknik-ozet" className={`m-0 ${KUCUK} tabular-nums`}>
            {m.teknikOzetBas(sayiBicim(mOlcut, 2, dil), sayiBicim(a, 2, dil), r)}
            <sub>a</sub>
            {m.teknikOzetSon(sayiBicimle(dil, Number(yapilandirma.p_a)), cekim)}
            <span className="font-mono select-text">{yapilandirma.seed}</span>
          </p>
          {gosterilenUyarilar.length > 0 && (
            <>
              <h2 className="m-0 mt-2 text-base font-semibold">{m.uyarilar}</h2>
              <ul data-testid="uyari-listesi" className="m-0 flex list-none flex-col gap-2.5 p-0">
                {gosterilenUyarilar.map((u, i) => (
                  <li key={i} className="text-sm">
                    <p className="m-0">{uyariMetni(u, adlar, undefined, baglam, mt)}</p>
                    <code className="mt-0.5 block font-mono text-xs text-ink-2 select-text">{u.kod}</code>
                  </li>
                ))}
              </ul>
            </>
          )}
        </div>
      </details>

      {onaySoruluyor && <YeniDosyaOnayi className="mt-7" soru={yeniDosyaSorusu(durum, mt)} onVazgec={vazgec} onGec={yeniDosya} />}

      <div className="mt-7 flex flex-wrap items-center gap-3.5 border-t border-line-strong pt-5">
        <button type="button" onClick={() => git(3)} className={IKINCIL_DUGME}>
          {m.ayarlaraDon}
        </button>
        <span className="flex-1" />
        <button
          ref={yeniDugmesi}
          type="button"
          className={`${BAG} text-[15px]`}
          onClick={() => (indirilmemisSonucVar(durum) ? setOnaySoruluyor(true) : yeniDosya())}
        >
          {m.yeniDosya}
        </button>
      </div>
    </>
  );
}
