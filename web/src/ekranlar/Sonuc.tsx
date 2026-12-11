// Sonuç ekranı (tasarım §5.5): hüküm, grup sayıları, "Excel'i indir", şablon kaydetme, bilgi
// durum listesi, tekrar uyarısı, katlı "Ayrıntılı denge raporu" (Love grafiği, tablo, p-notu,
// teknik özet, uyarılar), "Ayarlara dön" ve onaylı "Yeni dosyayla başla". İstatistik terimleri
// (M, a, r, SMD, p) yalnız katlı raporun içindedir.
import { useRef, useState } from 'react';
import type { EkranOzellikleri } from '../App';
import { hataGosterimi, uyariMetni } from '../hatalar';
import { indir } from '../indir';
import { sablonDosyaAdi, sonucDosyaAdi } from '../model/dosya-adi';
import { tekrarUyarisiMetni } from '../model/durum';
import { bilgiDurumlari, hukum, loveSatirlari, sayiBicim, type BilgiDurumu, type Hukum } from '../model/sonuc';
import { yeniTohum } from '../model/tohum';
import type { Ozet } from '../tipler/cekirdek/Ozet';
import type { RaporSatiri } from '../tipler/cekirdek/RaporSatiri';
import type { TestTuru } from '../tipler/cekirdek/TestTuru';
import { HataKutusu } from '../ui/HataKutusu';
import { LoveGrafigi } from '../ui/LoveGrafigi';
import type { WasmIstemciHatasi } from '../wasm-client';

const P_NOTU =
  "p-değerleri yalnızca betimleyicidir: bu yöntem dengeli atamaları seçtiği için büyük çıkma eğilimindedir ve tabakalamayı hesaba katmaz. Dengeyi SMD'ye bakarak değerlendirin.";
const COKMUS_ACIKLAMA = 'Seçeneklerde gruplara bölünecek kadar kişi yok; bu bilgi diğer bilgilerle birlikte dengelendi.';
const YENI_DOSYA_SORUSU = "Excel'i indirmediniz. Yine de yeni dosyaya geçilsin mi?";

const KART = 'rounded-[18px] bg-surface px-[clamp(14px,3vw,22px)] py-5';
const BAG = 'cursor-pointer border-0 bg-transparent p-0 text-link hover:underline';
const IKINCIL_DUGME = 'rounded-full bg-surface-2 px-[22px] py-[11px] font-medium text-ink';
const KUCUK = 'text-sm text-ink-2';

const TEST_ADLARI: Record<TestTuru, string> = {
  WelchT: 'Welch t',
  KiKare: 'Ki-kare',
  FisherKesin: 'Fisher kesin',
  Permutasyon: 'Permütasyon',
};

const HUKUM_RENGI: Record<Hukum['tur'], string> = { iyi: 'text-success', dikkat: 'text-warning', notr: 'text-ink' };

const sayi = (n: number) => n.toLocaleString('tr-TR');

function hataNesnesi(h: unknown): WasmIstemciHatasi {
  if (h && typeof h === 'object' && 'kod' in h) {
    const { kod, ayrinti } = h as { kod: unknown; ayrinti?: unknown };
    return { kod: String(kod), ayrinti: String(ayrinti ?? '') };
  }
  return { kod: 'BILINMEYEN', ayrinti: String(h) };
}

/** Grubun özeti: sayısalda "ortalama (SS)", oranda yüzde; tanımsız "—". */
function ozetMetni(o: Ozet): string {
  if ('Sayisal' in o) {
    const { ortalama, ss } = o.Sayisal;
    return ortalama === null ? '—' : `${sayiBicim(ortalama, 2)} (${sayiBicim(ss, 2)})`;
  }
  const oran = o.Oran.oran;
  return oran === null || !Number.isFinite(oran) ? '—' : `%${sayiBicim(oran * 100, 1)}`;
}

function pMetni(p: number | null): string {
  if (p === null || !Number.isFinite(p)) return '—';
  return p < 0.001 ? '< 0,001' : sayiBicim(p, 3);
}

const GOSTERGE_ONEKI = 'Eksik: ';

function DurumSatiri({ d }: { d: BilgiDurumu }) {
  const etiket =
    d.durum === 'kucuk_fark' ? (
      <span className="rounded-full bg-warning-bg px-2.5 py-[3px] text-sm whitespace-nowrap text-warning">▲ Küçük fark</span>
    ) : (
      <span className="rounded-full bg-success-bg px-2.5 py-[3px] text-sm whitespace-nowrap text-success">● Dengeli</span>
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
          {d.tabaka === 'etkin' && <span className={KUCUK}> · birebir eşit dağıtıldı</span>}
          {d.tabaka === 'cokmus' && (
            <>
              {' '}
              <span className="rounded-full bg-warning-bg px-2 py-[2px] text-sm text-warning">· birebir eşit dağıtılamadı</span>
            </>
          )}
        </div>
        {d.aciklama && <p className={`m-0 mt-1 ${KUCUK}`}>{d.aciklama}</p>}
        {d.tabaka === 'cokmus' && <p className={`m-0 mt-1 ${KUCUK}`}>{COKMUS_ACIKLAMA}</p>}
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

function RaporTablosu({ satirlar, adlar }: { satirlar: RaporSatiri[]; adlar: [string, string] }) {
  const TH = 'border-b border-line px-2 py-1.5 text-left font-medium text-ink-2';
  const TD = 'border-b border-line px-2 py-1.5 align-top';
  return (
    <div className="overflow-x-auto">
      <table data-testid="rapor-tablosu" className="w-full border-collapse text-[13px]">
        <thead>
          <tr>
            <th className={TH}>Bilgi</th>
            <th className={TH}>Seçenek</th>
            <th className={TH}>{adlar[0]}</th>
            <th className={TH}>{adlar[1]}</th>
            <th className={TH}>SMD</th>
            <th className={TH}>p</th>
            <th className={TH}>Test</th>
          </tr>
        </thead>
        <tbody>
          {satirlar.map((s, i) => {
            const gosterge = s.tur === 'Gosterge';
            const bilgi = gosterge && s.degisken.startsWith(GOSTERGE_ONEKI) ? s.degisken.slice(GOSTERGE_ONEKI.length) : s.degisken;
            const secenek = gosterge ? 'eksik' : s.tur === 'Duzey' ? (s.duzey ?? '—') : '';
            const isaret = s.smd !== null && Number.isFinite(s.smd) && Math.abs(s.smd) >= 0.1;
            return (
              <tr key={i}>
                <td className={TD}>{bilgi}</td>
                <td className={TD}>{secenek}</td>
                <td className={`${TD} tabular-nums`}>{ozetMetni(s.deney)}</td>
                <td className={`${TD} tabular-nums`}>{ozetMetni(s.kontrol)}</td>
                <td className={`${TD} tabular-nums ${isaret ? 'text-warning' : ''}`}>
                  {isaret ? `▲ ${sayiBicim(s.smd, 3)}` : sayiBicim(s.smd, 3)}
                </td>
                <td className={`${TD} tabular-nums`}>{pMetni(s.test?.p ?? null)}</td>
                <td className={TD}>{s.test ? TEST_ADLARI[s.test.tur] : '—'}</td>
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
  const [onaySoruluyor, setOnaySoruluyor] = useState(false);
  const yeniDugmesi = useRef<HTMLButtonElement>(null);
  const sonuc = durum.sonuc;
  if (!sonuc) return null;

  const { rapor, uyarilar, kriter, yapilandirma } = sonuc;
  const adlar = yapilandirma.group_labels;
  const durumlar = bilgiDurumlari(rapor, yapilandirma, uyarilar, adlar);
  const h = hukum(durumlar, uyarilar, kriter);
  const tekrar = tekrarUyarisiMetni(durum);
  const { n_t, n_c, m, a, r, cekim } = rapor.genel;
  const toplam = durum.dosya?.sema.n_rows ?? n_t + n_c;
  const disarida = Math.max(0, toplam - n_t - n_c);

  function excelIndir() {
    indir(sonuc!.xlsx, sonucDosyaAdi(yapilandirma.input_name, yapilandirma.created_at_unix_ms));
    gonder({ tur: 'indirildi' });
  }

  async function sablonKaydet() {
    setSablonHatasi(null);
    try {
      const sablon = await istemci.sablonYapilandirmadan(yapilandirma);
      const metin = await istemci.sablonYaz(sablon);
      indir(new TextEncoder().encode(metin), sablonDosyaAdi(yapilandirma.input_name), 'application/json');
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
        <p data-testid="grup-sayilari" className="m-0 mb-6 text-[17px] text-ink-2">
          {adlar[0]} {sayi(n_t)} kişi · {adlar[1]} {sayi(n_c)} kişi
          {disarida > 0 && ` · gruba alınmayan ${sayi(disarida)}`}
        </p>
        <button
          type="button"
          onClick={excelIndir}
          className="w-full rounded-full bg-accent px-8 py-3.5 text-[17px] font-semibold text-on-accent sm:w-auto"
        >
          Excel'i indir
        </button>
        <p className={`m-0 mt-2 min-h-5 ${KUCUK}`} aria-live="polite">
          {sonuc.indirildi ? 'İndirildi.' : ''}
        </p>
        <button type="button" className={`${BAG} mt-1 text-sm`} onClick={() => void sablonKaydet()}>
          Bu ayarları sonraki çalışma için kaydet
        </button>
        {sablonHatasi && (
          <div data-testid="sablon-hatasi" className="mt-2.5 w-full text-left">
            <HataKutusu tur="hata" {...hataGosterimi(sablonHatasi.kod, sablonHatasi.ayrinti)} />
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
          Ayrıntılı denge raporu
        </summary>
        <div className="mt-3 flex flex-col gap-4">
          <p className={`m-0 ${KUCUK}`}>
            Yatay eksen: iki grup arasındaki standart ortalama farkı (SMD). Gölgeli bant ±0,1. Bilgiler en büyük farka
            göre sıralı.
          </p>
          <LoveGrafigi gruplar={loveSatirlari(rapor, yapilandirma)} />
          <h2 className="m-0 mt-2 text-base font-semibold">Tablo</h2>
          <RaporTablosu satirlar={rapor.satirlar} adlar={adlar} />
          <p data-testid="p-notu" className={`m-0 ${KUCUK}`}>
            {P_NOTU}
          </p>
          <h2 className="m-0 mt-2 text-base font-semibold">Teknik özet</h2>
          <p data-testid="teknik-ozet" className={`m-0 ${KUCUK} tabular-nums`}>
            M = {sayiBicim(m, 2)} · eşik a = {sayiBicim(a, 2)} · r = {sayi(r)} · p<sub>a</sub> ={' '}
            {yapilandirma.p_a.replace('.', ',')} (nominal) · {sayi(cekim)} çekim · başlangıç sayısı{' '}
            <span className="font-mono select-text">{yapilandirma.seed}</span>
          </p>
          {uyarilar.length > 0 && (
            <>
              <h2 className="m-0 mt-2 text-base font-semibold">Uyarılar</h2>
              <ul data-testid="uyari-listesi" className="m-0 flex list-none flex-col gap-2.5 p-0">
                {uyarilar.map((u, i) => (
                  <li key={i} className="text-sm">
                    <p className="m-0">{uyariMetni(u, adlar)}</p>
                    <code className="mt-0.5 block font-mono text-xs text-ink-2 select-text">{u.kod}</code>
                  </li>
                ))}
              </ul>
            </>
          )}
        </div>
      </details>

      {onaySoruluyor && (
        <div
          data-testid="yeni-dosya-onayi"
          role="alertdialog"
          aria-label="Yeni dosyayla başla"
          className="mt-7 rounded-[14px] bg-warning-bg px-4 py-3 text-[15px] text-warning"
        >
          <p className="m-0">{YENI_DOSYA_SORUSU}</p>
          <div className="mt-3 flex flex-wrap gap-3">
            <button type="button" autoFocus className={IKINCIL_DUGME} onClick={vazgec}>
              Vazgeç
            </button>
            <button type="button" className={IKINCIL_DUGME} onClick={yeniDosya}>
              Yeni dosyaya geç
            </button>
          </div>
        </div>
      )}

      <div className="mt-7 flex flex-wrap items-center gap-3.5 border-t border-line-strong pt-5">
        <button type="button" onClick={() => git(3)} className={IKINCIL_DUGME}>
          Ayarlara dön
        </button>
        <span className="flex-1" />
        <button
          ref={yeniDugmesi}
          type="button"
          className={`${BAG} text-[15px]`}
          onClick={() => (sonuc.indirildi ? yeniDosya() : setOnaySoruluyor(true))}
        >
          Yeni dosyayla başla
        </button>
      </div>
    </>
  );
}
