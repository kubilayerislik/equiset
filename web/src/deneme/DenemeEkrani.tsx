import { useEffect, useRef, useState } from 'react';
import type { CellView, InspectResult } from '../generated/wasm-pkg/equiset_wasm';
import { hataGosterimi } from '../hatalar';
import { indir, indirmeAdi } from '../indir';
import { WasmIstemcisi, ISTEMCI_HATA_KODLARI, type WasmIstemciHatasi } from '../wasm-client';
import { ornekYapilandirma } from '../ornek-yapilandirma';
import type { AcceptanceProb } from '../tipler/cekirdek/AcceptanceProb';
import { modulAktarimiDene, type ModulDeneyiSonucu } from '../modul-deneyi';

type WasmDurumu =
  | { tur: 'yukleniyor' }
  | { tur: 'hazir'; istemci: WasmIstemcisi }
  | { tur: 'hata'; kod: string; ayrinti: string };

// StrictMode etkileri iki kez çalıştırdığı için başlatma bir kez yapılır.
let istemciKaydi: { istemci: WasmIstemcisi; sure: Promise<number> } | null = null;

function istemciOlustur() {
  const t0 = performance.now();
  const istemci = WasmIstemcisi.olustur();
  return { istemci, sure: istemci.hazir.then(() => Math.round(performance.now() - t0)) };
}
let deneySozu: Promise<ModulDeneyiSonucu> | null = null;

/** 2a ekranının tek satırlık hata alanı: metin, kod ve (varsa) teknik ayrıntı. */
function hataMetni(kod: string, ayrinti: string): string {
  const g = hataGosterimi(kod, ayrinti);
  return g.teknik ? `${g.metin} (${g.kod}): ${g.teknik}` : `${g.metin} (${g.kod})`;
}

function hataNesnesi(h: unknown): WasmIstemciHatasi {
  if (h && typeof h === 'object' && 'kod' in h) {
    const { kod, ayrinti } = h as { kod: unknown; ayrinti?: unknown };
    return { kod: String(kod), ayrinti: String(ayrinti ?? '') };
  }
  return { kod: 'BILINMEYEN', ayrinti: String(h) };
}

function wasmMetni(d: WasmDurumu): string {
  switch (d.tur) {
    case 'yukleniyor':
      return 'WASM: yükleniyor…';
    case 'hazir':
      return 'WASM: hazır';
    case 'hata':
      return `WASM: hata (${d.kod})`;
  }
}

function deneyMetni(d: ModulDeneyiSonucu | null): string {
  if (d === null) return 'Modül aktarımı (deney): sınanıyor…';
  return d.destekleniyor
    ? 'Modül aktarımı (deney): destekleniyor'
    : `Modül aktarımı (deney): desteklenmiyor (${d.hata})`;
}

const SIMGELER: Record<CellView['tur'], [string, string]> = {
  Empty: ['∅', 'boş'],
  String: ['Aa', 'metin'],
  Float: ['#', 'ondalıklı sayı'],
  Int: ['#', 'tam sayı'],
  Bool: ['◐', 'mantıksal'],
  DateTime: ['📅', 'tarih'],
  DateTimeIso: ['📅', 'tarih'],
  DurationIso: ['⏱', 'süre'],
  Error: ['⚠', 'hata'],
};

function hucreMetni(h: CellView): string {
  return h.tur === 'Empty' ? '' : String(h.deger);
}

const P_A_SECENEKLERI: { deger: AcceptanceProb; etiket: string }[] = [
  { deger: '0.05', etiket: '0,05' },
  { deger: '0.01', etiket: '0,01' },
  { deger: '0.001', etiket: '0,001' },
];

type Dosya = { ad: string; tampon: ArrayBuffer; sonuc: InspectResult };

export function DenemeEkrani() {
  const [wasm, setWasm] = useState<WasmDurumu>({ tur: 'yukleniyor' });
  const [dosya, setDosya] = useState<Dosya | null>(null);
  const [hata, setHata] = useState<string | null>(null);
  const [mesgul, setMesgul] = useState(false);
  const [calisiyor, setCalisiyor] = useState(false);
  const [cekim, setCekim] = useState<number | null>(null);
  const [atamaDurumu, setAtamaDurumu] = useState<string | null>(null);
  const [pA, setPA] = useState<AcceptanceProb>('0.01');
  const [tohum, setTohum] = useState('1');
  const iptalIstendi = useRef(false);
  const sira = useRef(0);
  const [hazirSuresi, setHazirSuresi] = useState<number | null>(null);
  const [deney, setDeney] = useState<ModulDeneyiSonucu | null>(null);

  useEffect(() => {
    let etkin = true;
    istemciKaydi ??= istemciOlustur();
    const { istemci, sure } = istemciKaydi;
    let kaldir = () => {};
    sure.then(
      (ms) => {
        if (!etkin) return;
        setHazirSuresi(ms);
        setWasm({ tur: 'hazir', istemci });
        // El sıkışmadan sonra Worker çökerse durum "hazır" kalmamalı.
        kaldir = istemci.onKapandi(({ kod, ayrinti }) => {
          console.error('WASM Worker durdu', kod, ayrinti);
          if (!etkin) return;
          setWasm({ tur: 'hata', kod, ayrinti });
          setHata(hataMetni(kod, ayrinti));
          setMesgul(false);
        });
      },
      (h: unknown) => {
        const { kod, ayrinti } = hataNesnesi(h);
        console.error('WASM başlatılamadı', kod, ayrinti);
        if (etkin) {
          setWasm({ tur: 'hata', kod, ayrinti });
          setHata(hataMetni(kod, ayrinti));
        }
      },
    );
    deneySozu ??= modulAktarimiDene().catch((h: unknown) => ({
      destekleniyor: false as const,
      hata: String(h),
    }));
    deneySozu.then((s) => {
      console.info(deneyMetni(s));
      if (etkin) setDeney(s);
    });
    return () => {
      etkin = false;
      kaldir();
    };
  }, []);

  async function dosyaSecildi(e: React.ChangeEvent<HTMLInputElement>) {
    const girdi = e.currentTarget;
    const secilen = girdi.files?.[0];
    girdi.value = '';
    if (!secilen || wasm.tur !== 'hazir') return;
    const no = ++sira.current;
    setDosya(null);
    setHata(null);
    setMesgul(true);
    try {
      const tampon = await secilen.arrayBuffer();
      const sonuc = await wasm.istemci.incele(tampon.slice(0));
      if (no === sira.current) setDosya({ ad: secilen.name, tampon, sonuc });
    } catch (h) {
      const { kod, ayrinti } = hataNesnesi(h);
      if (no === sira.current) setHata(hataMetni(kod, ayrinti));
    } finally {
      if (no === sira.current) setMesgul(false);
    }
  }

  async function ornekAtama() {
    if (!dosya || wasm.tur !== 'hazir' || calisiyor) return;
    const { istemci } = wasm;
    const tabloSayfa = dosya.sonuc.sheets.find((x) => x.preview.length > 0);
    if (!tabloSayfa) {
      setHata('Dosyada veri içeren bir sayfa bulunamadı.');
      return;
    }
    iptalIstendi.current = false;
    setHata(null);
    setAtamaDurumu(null);
    setCekim(null);
    setCalisiyor(true);
    let sonCekim = 0;
    try {
      const girdi = { ad: dosya.ad, sayfa: tabloSayfa.name, baslikSatiri: 1 };
      const analizJson = await istemci.analiz(dosya.tampon.slice(0), girdi.sayfa, girdi.baslikSatiri);
      if (iptalIstendi.current) throw { kod: ISTEMCI_HATA_KODLARI.IPTAL_EDILDI, ayrinti: '' };
      const yapilandirma = ornekYapilandirma(analizJson, girdi, Date.now(), { p_a: pA, seed: tohum });
      const sonuc = await istemci.atamaBaslat(dosya.tampon.slice(0), yapilandirma, (p) => {
        sonCekim = p.cekim;
        setCekim(p.cekim);
      });
      indir(sonuc.xlsx, indirmeAdi(dosya.ad));
      setAtamaDurumu(`Atama tamamlandı (${sonCekim} çekim)`);
    } catch (h) {
      const { kod, ayrinti } = hataNesnesi(h);
      if (kod === ISTEMCI_HATA_KODLARI.IPTAL_EDILDI) setAtamaDurumu('Atama iptal edildi');
      else setHata(hataMetni(kod, ayrinti));
    } finally {
      setCalisiyor(false);
    }
  }

  function iptalTikla() {
    iptalIstendi.current = true;
    if (wasm.tur === 'hazir') wasm.istemci.iptal();
  }

  const tabloSayfasi = dosya?.sonuc.sheets.find((s) => s.preview.length > 0);

  return (
    <main>
      <header>
        <h1>Equiset — Faz 0 prototipi</h1>
        <span data-testid="surum">sürüm {__EQUISET_SURUM__}</span>
      </header>
      <p>
        <span data-testid="wasm-durum" title={wasm.tur === 'hata' ? wasm.ayrinti : undefined}>
          {wasmMetni(wasm)}
        </span>
        {'   '}
        {hazirSuresi !== null && (
          <>
            <span data-testid="hazir-suresi">Hazır olma süresi: {hazirSuresi} ms</span>
            {'   '}
          </>
        )}
        <span data-testid="modul-deneyi">{deneyMetni(deney)}</span>
      </p>
      <p>
        <input
          type="file"
          data-testid="dosya-girdi"
          accept=".xlsx,.xls,.xlsb,.ods"
          disabled={wasm.tur !== 'hazir' || calisiyor}
          onChange={dosyaSecildi}
        />
        {dosya && <span> {dosya.ad}</span>}
      </p>
      <div data-testid="hata-alani" role="alert" hidden={hata === null}>
        {hata}
      </div>
      {dosya?.sonuc.sheets.map((s, i) => (
        <h2 key={i} data-testid="sayfa-baslik">
          Sayfa: {s.name} ({s.rows} satır × {s.cols} sütun)
        </h2>
      ))}
      {tabloSayfasi && (
        <table data-testid="tablo">
          <caption data-testid="tablo-baslik">Sayfa: {tabloSayfasi.name}</caption>
          <thead>
            <tr>
              {tabloSayfasi.preview[0].map((h, i) => (
                <th key={i}>{hucreMetni(h)}</th>
              ))}
            </tr>
          </thead>
          <tbody>
            {tabloSayfasi.preview.slice(1).map((satir, r) => (
              <tr key={r}>
                {satir.map((h, c) => (
                  <td key={c}>
                    <span title={SIMGELER[h.tur][1]} aria-label={SIMGELER[h.tur][1]}>
                      {SIMGELER[h.tur][0]}
                    </span>{' '}
                    {hucreMetni(h)}
                  </td>
                ))}
              </tr>
            ))}
          </tbody>
        </table>
      )}
      <p>
        <label>
          Kabul olasılığı (p_a){' '}
          <select
            data-testid="p-a"
            value={pA}
            disabled={calisiyor}
            onChange={(e) => setPA(e.currentTarget.value as AcceptanceProb)}
          >
            {P_A_SECENEKLERI.map((o) => (
              <option key={o.deger} value={o.deger}>
                {o.etiket}
              </option>
            ))}
          </select>
        </label>{' '}
        <label>
          Başlangıç sayısı{' '}
          <input
            data-testid="tohum"
            type="text"
            inputMode="numeric"
            value={tohum}
            disabled={calisiyor}
            onChange={(e) => setTohum(e.currentTarget.value)}
          />
        </label>{' '}
        <button
          data-testid="ornek-atama"
          disabled={!dosya || mesgul || calisiyor}
          onClick={ornekAtama}
        >
          Örnek atama
        </button>{' '}
        {calisiyor && (
          <>
            <span data-testid="ilerleme">Çekim: {cekim ?? 0}</span>{' '}
            <button data-testid="iptal" onClick={iptalTikla}>
              İptal
            </button>
          </>
        )}
      </p>
      <p>
        <span data-testid="atama-durum" role="status">
          {atamaDurumu}
        </span>
        <br />
        <small>
          Geçici örnek ekran: seçili dosyanın ilk veri sayfası, önerilen sütun rolleriyle ve iki eşit
          grupla atanır; sonuç Excel olarak indirilir.
        </small>
      </p>
    </main>
  );
}
