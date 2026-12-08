import { useEffect, useState } from 'react';
import { WasmIstemcisi, type WasmIstemciHatasi } from './wasm-client';
import { modulAktarimiDene, type ModulDeneyiSonucu } from './modul-deneyi';

type WasmDurumu =
  | { tur: 'yukleniyor' }
  | { tur: 'hazir'; istemci: WasmIstemcisi }
  | { tur: 'hata'; kod: string; ayrinti: string };

// StrictMode etkileri iki kez çalıştırdığı için başlatma bir kez yapılır.
let istemciSozu: Promise<WasmIstemcisi> | null = null;
let deneySozu: Promise<ModulDeneyiSonucu> | null = null;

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

export function App() {
  const [wasm, setWasm] = useState<WasmDurumu>({ tur: 'yukleniyor' });
  const [deney, setDeney] = useState<ModulDeneyiSonucu | null>(null);

  useEffect(() => {
    let etkin = true;
    istemciSozu ??= WasmIstemcisi.baslat();
    istemciSozu.then(
      (istemci) => etkin && setWasm({ tur: 'hazir', istemci }),
      (h: unknown) => {
        const { kod, ayrinti } = hataNesnesi(h);
        console.error('WASM başlatılamadı', kod, ayrinti);
        if (etkin) setWasm({ tur: 'hata', kod, ayrinti });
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
    };
  }, []);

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
        <span data-testid="modul-deneyi">{deneyMetni(deney)}</span>
      </p>
    </main>
  );
}
