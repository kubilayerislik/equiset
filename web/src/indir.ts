export function indirmeAdi(girdiAdi: string): string {
  const nokta = girdiAdi.lastIndexOf('.');
  const ad = nokta > 0 ? girdiAdi.slice(0, nokta) : girdiAdi;
  return `equiset-onizleme-${ad}.xlsx`;
}

export function indir(baytlar: Uint8Array, ad: string): void {
  const blob = new Blob([baytlar as BlobPart], {
    type: 'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet',
  });
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = ad;
  document.body.appendChild(a);
  a.click();
  a.remove();
  // Bazı tarayıcılar indirmeyi click() döndükten sonra eşzamansız başlatır; adres hemen
  // bırakılırsa indirme başarısız olabilir. FileSaver.js gibi 40 s sonra bırakılır.
  setTimeout(() => URL.revokeObjectURL(url), 40_000);
}
