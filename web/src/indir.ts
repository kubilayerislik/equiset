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
  // İndirme başlatıldıktan sonra bırakılır.
  setTimeout(() => URL.revokeObjectURL(url), 0);
}
