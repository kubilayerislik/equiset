/// <reference lib="webworker" />
// Yan deney (C): ana sayfadan gelen WebAssembly.Module'ü örneklemeyi dener.
const kapsam = self as unknown as DedicatedWorkerGlobalScope;

kapsam.addEventListener('message', async (olay: MessageEvent<unknown>) => {
  try {
    const modul = olay.data;
    if (!(modul instanceof WebAssembly.Module)) {
      throw new TypeError(`WebAssembly.Module bekleniyordu, gelen: ${Object.prototype.toString.call(modul)}`);
    }
    // İçe aktarımlar sahte işlevlerle doldurulur; yalnızca örnekleme sınanır.
    const iceAktarimlar: WebAssembly.Imports = {};
    for (const g of WebAssembly.Module.imports(modul)) {
      const ad = (iceAktarimlar[g.module] ??= {}) as Record<string, WebAssembly.ImportValue>;
      if (g.kind === 'function') ad[g.name] = () => undefined;
      else if (g.kind === 'table') ad[g.name] = new WebAssembly.Table({ initial: 0, element: 'externref' });
      else if (g.kind === 'memory') ad[g.name] = new WebAssembly.Memory({ initial: 1 });
      else if (g.kind === 'global') ad[g.name] = new WebAssembly.Global({ value: 'i32', mutable: false }, 0);
    }
    await WebAssembly.instantiate(modul, iceAktarimlar);
    kapsam.postMessage({ destekleniyor: true });
  } catch (h) {
    const ad = h instanceof Error ? `${h.name}: ${h.message}` : String(h);
    kapsam.postMessage({ destekleniyor: false, hata: ad });
  }
});
