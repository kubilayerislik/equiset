// Vite'a özgü içe aktarma yok: node --test ile sınanabilir.
/** base64 metnini her çağrıda yeni bir Uint8Array'e (yeni ArrayBuffer) çözer. */
export function base64Coz(b64: string): Uint8Array<ArrayBuffer> {
  const ikili = atob(b64);
  const b = new Uint8Array(ikili.length);
  for (let i = 0; i < ikili.length; i++) b[i] = ikili.charCodeAt(i);
  return b;
}
