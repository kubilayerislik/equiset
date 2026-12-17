// Dosya ekranı (tasarım §5.1): dosya seçme, okuma (iptal edilebilir), sayfa ve başlık satırı
// seçimi, önceki çalışmanın ayarlarını (şablon) içe aktarma.
import { useEffect, useRef, useState, type DragEvent, type KeyboardEvent } from 'react';
import type { EkranOzellikleri } from '../App';
import { hataGosterimi, hataNesnesi } from '../hatalar';
import { devamNedeni, indirilmemisSonucVar, yeniDosyaSorusu } from '../model/durum';
import { yeniTohum } from '../model/tohum';
import type { Sablon } from '../tipler/cekirdek/Sablon';
import { AltCubuk } from '../ui/AltCubuk';
import { HataKutusu } from '../ui/HataKutusu';
import { OrnekKarti } from '../ui/OrnekKarti';
import { YeniDosyaOnayi } from '../ui/YeniDosyaOnayi';
import { ISTEMCI_HATA_KODLARI, type WasmIstemciHatasi } from '../wasm-client';

/** Okunan dosyanın baytları ve veri içeren sayfaları (dosya durumu silinse de seçim sürsün diye). */
type Kaynak = { ad: string; baytlar: ArrayBuffer; sayfalar: string[] };

/**
 * Dosya baytlarından veri sayfaları; ekran yeniden açıldığında (Geri) sayfa listesi yeniden
 * okunmadan gösterilir. Durumdaki `DosyaBilgisi.baytlar` anahtardır.
 */
const veriSayfalari = new WeakMap<ArrayBuffer, string[]>();

/** En son başlatılan okumanın numarası; eski (iptal edilmiş ya da yerine yenisi seçilmiş) okumalar sonucunu atar. */
let okumaNo = 0;

const sayi = (n: number) => n.toLocaleString('tr-TR');

const BAG = 'cursor-pointer border-0 bg-transparent p-0 text-link hover:underline';

export function Dosya({ durum, gonder, istemci, git }: EkranOzellikleri) {
  const durumRef = useRef(durum);
  durumRef.current = durum;
  const dosyaGirdisi = useRef<HTMLInputElement>(null);
  const sablonGirdisi = useRef<HTMLInputElement>(null);
  const birakmaAlani = useRef<HTMLButtonElement>(null);
  const baskaDosyaDugmesi = useRef<HTMLButtonElement>(null);
  const sayfaDugmesi = useRef<HTMLButtonElement>(null);
  const satirDugmesi = useRef<HTMLButtonElement>(null);
  /** Okuma iptal edildi: İptal düğmesi kalkınca odak bırakma alanına geçer. */
  const birakmaAlaninaOdak = useRef(false);

  const [kaynak, setKaynak] = useState<Kaynak | null>(() =>
    durum.dosya
      ? {
          ad: durum.dosya.ad,
          baytlar: durum.dosya.baytlar,
          sayfalar: veriSayfalari.get(durum.dosya.baytlar) ?? [durum.dosya.sayfa],
        }
      : null,
  );
  const [secim, setSecim] = useState(() => ({
    sayfa: durum.dosya?.sayfa ?? '',
    satir: durum.dosya?.baslikSatiri ?? 1,
  }));
  const [okunanAd, setOkunanAd] = useState<string | null>(null);
  const [hata, setHata] = useState<WasmIstemciHatasi | null>(null);
  const [sablonHatasi, setSablonHatasi] = useState<WasmIstemciHatasi | null>(null);
  const [iptalBildirimi, setIptalBildirimi] = useState(false);
  const [sayfaAcik, setSayfaAcik] = useState(false);
  const [satirAcik, setSatirAcik] = useState(false);
  const [surukleniyor, setSurukleniyor] = useState(false);
  const [gecen, setGecen] = useState(0);
  const [yenidenBaslatiliyor, setYenidenBaslatiliyor] = useState(istemci.yenidenBaslatiliyor);
  /** İndirilmemiş sonuç varken onay bekleyen dosya değişikliği ve Vazgeç'te odağın döneceği öğe. */
  const [bekleyen, setBekleyen] = useState<{ islem: () => void; odak: HTMLElement | null } | null>(null);

  // İlk değer çizimde okunur, dinleyici etkide bağlanır: arada gelen bir durum değişikliği
  // kaçmasın diye bağlandıktan hemen sonra güncel değer yeniden okunur (Gruplar ile aynı).
  useEffect(() => {
    const birak = istemci.onDurumDegisti((d) => setYenidenBaslatiliyor(d.yenidenBaslatiliyor));
    setYenidenBaslatiliyor(istemci.yenidenBaslatiliyor);
    return birak;
  }, [istemci]);

  useEffect(() => {
    if (!birakmaAlaninaOdak.current || !birakmaAlani.current) return;
    birakmaAlaninaOdak.current = false;
    birakmaAlani.current.focus();
  });

  // Okuma sürerken geçen süre (sn).
  useEffect(() => {
    if (!durum.okunuyor) return;
    const t0 = performance.now();
    setGecen(0);
    const sayac = setInterval(() => setGecen(Math.floor((performance.now() - t0) / 1000)), 250);
    return () => clearInterval(sayac);
  }, [durum.okunuyor]);

  // Okunmuş dosya ile henüz eşleştirilmemiş şablon (dosyadan sonra yüklendi ya da okuma sırasında
  // geldi): bir kez eşleştirilir; o sürede Devam pasiftir ("Ayarlar eşleştiriliyor…"). Eşleşme
  // hatasında şablon kaldırılır. Her şablon/dosya çifti için yalnız bir deneme yapılır.
  const denenenEslesme = useRef<{ sablon: object; dosya: object } | null>(null);
  useEffect(() => {
    const s = durum.sablon;
    const d = durum.dosya;
    if (!s || !d || durum.okunuyor || s.eslesme) return;
    const onceki = denenenEslesme.current;
    if (onceki && onceki.sablon === s && onceki.dosya === d) return;
    denenenEslesme.current = { sablon: s, dosya: d };
    const no = okumaNo;
    istemci.sablonEslestir(JSON.parse(s.metin) as Sablon).then(
      (eslesme) => {
        const g = durumRef.current;
        if (no !== okumaNo || g.dosya !== d || g.sablon?.metin !== s.metin) return;
        gonder({ tur: 'sablonYuklendi', ad: s.ad, metin: s.metin, eslesme });
      },
      (h: unknown) => {
        const g = durumRef.current;
        if (no !== okumaNo || g.dosya !== d || g.sablon?.metin !== s.metin) return;
        setSablonHatasi(hataNesnesi(h));
        gonder({ tur: 'sablonKaldir' });
      },
    );
  }, [durum.sablon, durum.dosya, durum.okunuyor, gonder, istemci]);

  /**
   * Dosya değişikliği (başka dosya, bırakılan dosya, sayfa ya da başlık satırı) sonucu siler:
   * indirilmemiş sonuç varsa önce sorulur (tasarım §5.5), yoksa hemen yapılır. `odak`: Vazgeç'te
   * odağın döneceği öğe.
   */
  function sonucuSilerek(islem: () => void, odak: HTMLElement | null) {
    if (indirilmemisSonucVar(durumRef.current)) setBekleyen({ islem, odak });
    else islem();
  }

  function onayVazgec() {
    const odak = bekleyen?.odak;
    setBekleyen(null);
    (odak?.isConnected ? odak : baskaDosyaDugmesi.current)?.focus();
  }

  function onayGec() {
    const b = bekleyen;
    setBekleyen(null);
    if (!b) return;
    b.odak?.focus();
    b.islem();
  }

  /** Durumu baştan kurar; yüklenmiş şablon korunur (yeni dosyada yeniden eşleştirilir). */
  function sifirla() {
    const s = durumRef.current.sablon;
    gonder({ tur: 'sifirla', tohum: yeniTohum() });
    if (s) gonder({ tur: 'sablonYuklendi', ad: s.ad, metin: s.metin, eslesme: null });
  }

  function okumaHatasi(no: number, h: unknown) {
    if (no !== okumaNo) return;
    const e = hataNesnesi(h);
    if (e.kod === ISTEMCI_HATA_KODLARI.IPTAL_EDILDI) return;
    setHata(e);
    // Başarısız kurulumda Worker'da analiz kalmaz: eski dosya durumu da bırakılır.
    if (durumRef.current.dosya) sifirla();
    else gonder({ tur: 'dosyaOkunamadi' });
  }

  /** Sayfayı Worker'da kurar; şablon yüklüyse eşleştirir ve dosyayı duruma yazar. */
  async function kur(k: Kaynak, sayfa: string, satir: number, no: number) {
    const { sema, girdiOzeti } = await istemci.analizKur(k.baytlar.slice(0), sayfa, satir);
    if (no !== okumaNo) return;
    let eslesme;
    const s = durumRef.current.sablon;
    if (s) {
      try {
        eslesme = await istemci.sablonEslestir(JSON.parse(s.metin) as Sablon);
      } catch (h) {
        if (no !== okumaNo) return;
        // Eşleştirilemeyen şablon uygulanmaz: hata gösterilir ve şablon bırakılır.
        setSablonHatasi(hataNesnesi(h));
        gonder({ tur: 'sablonKaldir' });
      }
      if (no !== okumaNo) return;
    }
    gonder({
      tur: 'dosyaOkundu',
      dosya: { ad: k.ad, baytlar: k.baytlar, sayfa, baslikSatiri: satir, sema, girdiOzeti },
      eslesme,
    });
  }

  async function dosyaSecildi(f: File) {
    const no = ++okumaNo;
    setHata(null);
    setIptalBildirimi(false);
    setSayfaAcik(false);
    setSatirAcik(false);
    setKaynak(null);
    setOkunanAd(f.name);
    // Yeni dosya durumu değiştirir; eski analiz tutulmaz.
    sifirla();
    gonder({ tur: 'dosyaOkunuyor' });
    try {
      const baytlar = await f.arrayBuffer();
      if (no !== okumaNo) return;
      const inceleme = await istemci.incele(baytlar.slice(0));
      if (no !== okumaNo) return;
      // 2a kuralı: veri içeren ilk sayfa, başlık satırı 1.
      const sayfalar = inceleme.sheets.filter((s) => s.preview.length > 0).map((s) => s.name);
      if (sayfalar.length === 0) throw { kod: 'BOS_DOSYA', ayrinti: '' };
      const k = { ad: f.name, baytlar, sayfalar };
      veriSayfalari.set(baytlar, sayfalar);
      setKaynak(k);
      setSecim({ sayfa: sayfalar[0], satir: 1 });
      await kur(k, sayfalar[0], 1, no);
    } catch (h) {
      okumaHatasi(no, h);
    }
  }

  async function yenidenKur(sayfa: string, satir: number) {
    if (!kaynak) return;
    const no = ++okumaNo;
    setHata(null);
    setIptalBildirimi(false);
    setSecim({ sayfa, satir });
    gonder({ tur: 'dosyaOkunuyor' });
    try {
      await kur(kaynak, sayfa, satir, no);
    } catch (h) {
      okumaHatasi(no, h);
    }
  }

  function iptalEt() {
    okumaNo++;
    istemci.iptal();
    setKaynak(null);
    setOkunanAd(null);
    setHata(null);
    setSayfaAcik(false);
    setSatirAcik(false);
    setIptalBildirimi(true);
    birakmaAlaninaOdak.current = true;
    sifirla();
  }

  async function sablonSecildi(f: File) {
    setSablonHatasi(null);
    try {
      const sablon = await istemci.sablonOku(await f.arrayBuffer());
      // Dosya okunduysa eşleştirmeyi aşağıdaki etki yapar.
      gonder({ tur: 'sablonYuklendi', ad: f.name, metin: JSON.stringify(sablon), eslesme: null });
    } catch (h) {
      setSablonHatasi(hataNesnesi(h));
    }
  }

  function dosyaGirdiDegisti(e: React.ChangeEvent<HTMLInputElement>) {
    const f = e.currentTarget.files?.[0];
    e.currentTarget.value = '';
    if (f) void dosyaSecildi(f);
  }

  function sablonGirdiDegisti(e: React.ChangeEvent<HTMLInputElement>) {
    const f = e.currentTarget.files?.[0];
    e.currentTarget.value = '';
    if (f) void sablonSecildi(f);
  }

  function birakildi(e: DragEvent<HTMLElement>) {
    e.preventDefault();
    setSurukleniyor(false);
    const f = e.dataTransfer.files[0];
    if (f) sonucuSilerek(() => void dosyaSecildi(f), baskaDosyaDugmesi.current);
  }

  function satirOnayla(metin: string) {
    setSatirAcik(false);
    const n = Number(metin);
    if (!Number.isInteger(n) || n < 1 || n === secim.satir) return;
    sonucuSilerek(() => void yenidenKur(secim.sayfa, n), satirDugmesi.current);
  }

  function satirTusu(e: KeyboardEvent<HTMLInputElement>) {
    if (e.key === 'Enter') {
      // Aynı basışın `keypress`'i, açılan sorunun odağı alan "Vazgeç" düğmesine gidip onu tıklamasın.
      e.preventDefault();
      satirOnayla(e.currentTarget.value);
    } else if (e.key === 'Escape') setSatirAcik(false);
  }

  const dosya = durum.dosya;
  const okunuyor = durum.okunuyor;
  const neden = devamNedeni(durum, 1) ?? (yenidenBaslatiliyor ? 'Dosya okunuyor…' : null);
  const sablon = durum.sablon;

  let alan;
  if (okunuyor) {
    alan = (
      <div data-testid="okuma-karti" className="flex items-center gap-4 rounded-[18px] bg-surface px-[22px] py-5">
        <span
          role="progressbar"
          aria-label="Dosya okunuyor"
          className="inline-block size-7 shrink-0 animate-spin rounded-full border-[3px] border-line-strong border-t-accent"
        />
        <div className="min-w-0 flex-1">
          <div className="font-semibold break-words">{okunanAd ?? kaynak?.ad ?? dosya?.ad}</div>
          {/* Yalnız aşama metni duyurulur; her saniye değişen sayaç canlı bölgenin dışında. */}
          <div className="text-sm text-ink-2">
            <span aria-live="polite">Dosya okunuyor…</span> <span className="tabular-nums">{gecen} sn</span>
          </div>
        </div>
        <button
          type="button"
          onClick={iptalEt}
          className="rounded-full bg-surface-2 px-[18px] py-2 font-medium text-ink"
        >
          İptal
        </button>
      </div>
    );
  } else if (kaynak) {
    alan = (
      <div
        data-testid="dosya-karti"
        onDragOver={(e) => e.preventDefault()}
        onDrop={birakildi}
        className="flex flex-wrap items-start gap-4 rounded-[18px] bg-surface px-[22px] py-5"
      >
        <div aria-hidden="true" className="text-[34px] leading-none">
          📄
        </div>
        <div className="min-w-0 flex-1 text-sm text-ink-2">
          <div className="text-base font-semibold break-words text-ink">{kaynak.ad}</div>
          {dosya && (
            <div>
              {sayi(dosya.sema.n_rows)} kişi · {sayi(dosya.sema.columns.length)} bilgi
            </div>
          )}
          <div>
            Sayfa: {secim.sayfa}
            {kaynak.sayfalar.length > 1 && (
              <>
                {' · '}
                <button
                  ref={sayfaDugmesi}
                  type="button"
                  aria-label="Sayfa değiştir"
                  className={BAG}
                  onClick={() => setSayfaAcik((a) => !a)}
                >
                  değiştir
                </button>
              </>
            )}
          </div>
          {sayfaAcik && kaynak.sayfalar.length > 1 && (
            <select
              data-testid="sayfa-secimi"
              aria-label="Sayfa"
              value={secim.sayfa}
              onChange={(e) => {
                const sayfa = e.currentTarget.value;
                setSayfaAcik(false);
                sonucuSilerek(() => void yenidenKur(sayfa, secim.satir), sayfaDugmesi.current);
              }}
              className="my-1 rounded-lg border border-line-strong bg-surface px-2 py-1 text-ink"
            >
              {kaynak.sayfalar.map((s) => (
                <option key={s} value={s}>
                  {s}
                </option>
              ))}
            </select>
          )}
          <div>
            Başlık satırı: {secim.satir}
            {' · '}
            <button
              ref={satirDugmesi}
              type="button"
              aria-label="Başlık satırı değiştir"
              className={BAG}
              onClick={() => setSatirAcik((a) => !a)}
            >
              değiştir
            </button>
          </div>
          {satirAcik && (
            <input
              data-testid="baslik-satiri"
              type="number"
              min={1}
              step={1}
              aria-label="Başlık satırı"
              defaultValue={secim.satir}
              autoFocus
              onKeyDown={satirTusu}
              onBlur={(e) => satirOnayla(e.currentTarget.value)}
              className="my-1 w-24 rounded-lg border border-line-strong bg-surface px-2 py-1 text-ink"
            />
          )}
        </div>
        <button
          ref={baskaDosyaDugmesi}
          type="button"
          className={`${BAG} text-[15px]`}
          onClick={(e) => sonucuSilerek(() => dosyaGirdisi.current?.click(), e.currentTarget)}
        >
          Başka dosya
        </button>
      </div>
    );
  } else {
    alan = (
      <button
        ref={birakmaAlani}
        type="button"
        data-testid="birakma-alani"
        onClick={() => dosyaGirdisi.current?.click()}
        onDragOver={(e) => {
          e.preventDefault();
          setSurukleniyor(true);
        }}
        onDragLeave={() => setSurukleniyor(false)}
        onDrop={birakildi}
        className={`w-full cursor-pointer rounded-[22px] border-2 border-dashed bg-surface px-5 py-14 text-center text-ink hover:border-accent ${
          surukleniyor ? 'border-accent' : 'border-line-strong'
        }`}
      >
        <div aria-hidden="true" className="mb-2.5 text-[40px] leading-none">
          ⬆︎
        </div>
        <b className="text-[19px] font-semibold">Dosyayı buraya bırakın</b>
        <div className="mt-1.5 text-sm text-ink-2">ya da tıklayıp seçin</div>
      </button>
    );
  }

  return (
    <>
      {iptalBildirimi && (
        <div data-testid="bildirim" className="mb-4">
          <HataKutusu tur="bilgi" {...hataGosterimi('OKUMA_IPTAL_EDILDI', '')} />
        </div>
      )}
      <h1 className="mb-2 text-[clamp(26px,3.2vw,38px)] leading-[1.15] font-bold tracking-[-0.02em]">
        Katılımcı listenizi seçin
      </h1>
      <p className="mb-7 text-[17px] text-ink-2">Excel dosyası (xlsx, xls, xlsb, ods).</p>
      <input
        ref={dosyaGirdisi}
        data-testid="dosya-girdi"
        type="file"
        accept=".xlsx,.xls,.xlsb,.ods"
        hidden
        onChange={dosyaGirdiDegisti}
      />
      {alan}
      {bekleyen && <YeniDosyaOnayi className="mt-4" soru={yeniDosyaSorusu(durum)} onVazgec={onayVazgec} onGec={onayGec} />}
      <p className="mt-2.5 text-sm text-ink-2">Dosya bilgisayarınızdan çıkmaz.</p>
      {hata && (
        <div data-testid="dosya-hatasi" className="mt-2.5">
          <HataKutusu tur="hata" {...hataGosterimi(hata.kod, hata.ayrinti)} />
        </div>
      )}
      {!okunuyor && !kaynak && <OrnekKarti className="mt-5" />}
      <input
        ref={sablonGirdisi}
        data-testid="sablon-girdi"
        type="file"
        accept=".json,.xlsx"
        hidden
        onChange={sablonGirdiDegisti}
      />
      <div className="mt-5 text-[15px]">
        {sablon ? (
          <p data-testid="sablon-durumu" className="m-0">
            <span className="text-sm text-ink-2">✓ Önceki çalışmanın ayarları kullanılacak ({sablon.ad}).</span>{' '}
            <button
              type="button"
              className={BAG}
              onClick={() => {
                setSablonHatasi(null);
                gonder({ tur: 'sablonKaldir' });
              }}
            >
              Vazgeç
            </button>
          </p>
        ) : (
          <button type="button" className={BAG} onClick={() => sablonGirdisi.current?.click()}>
            Önceki bir çalışmanın ayarlarını kullan
          </button>
        )}
        {sablonHatasi && (
          <div data-testid="sablon-hatasi" className="mt-2.5">
            <HataKutusu tur="hata" {...hataGosterimi(sablonHatasi.kod, sablonHatasi.ayrinti)} />
          </div>
        )}
      </div>
      <AltCubuk devamMetni="Devam" devamNedeni={neden} onDevam={() => git(2)} />
    </>
  );
}
