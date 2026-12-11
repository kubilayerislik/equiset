const U64_ENCOK = 18446744073709551615n;

/** 64 bitlik rastgele başlangıç sayısı, ondalık metin. */
export function yeniTohum(
  rastgele: (dizi: Uint32Array) => void = (d) => {
    crypto.getRandomValues(d as Uint32Array<ArrayBuffer>);
  },
): string {
  const d = new Uint32Array(2);
  rastgele(d);
  return ((BigInt(d[0]) << 32n) | BigInt(d[1])).toString();
}

/** Çekirdeğin `tohum_coz` kuralı: yalnız ASCII rakam, "0" dışında baştaki sıfır yok, u64 sınırı. */
export function tohumDenetle(metin: string): boolean {
  return /^(0|[1-9][0-9]*)$/.test(metin) && BigInt(metin) <= U64_ENCOK;
}
