declare const __EQUISET_SURUM__: string;

/** Üçüncü taraf bildirim metni; derlemede üretilir (web/lisanslar/eklenti.ts). */
declare module 'virtual:ucuncu-taraf-lisanslari' {
  const metin: string;
  export default metin;
}

/** Aynı metin, İngilizce çerçeveyle (lisans metinleri özgün dilinde). */
declare module 'virtual:ucuncu-taraf-lisanslari-en' {
  const metin: string;
  export default metin;
}
