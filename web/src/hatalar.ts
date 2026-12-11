export const HATA_MESAJLARI: Record<string, string> = {
  OKUNAMADI: 'Dosya okunamadı',
  BOS_DOSYA: 'Dosya boş',
  YAZILAMADI: 'Excel dosyası yazılamadı',
  BILINMEYEN: 'Beklenmeyen bir hata oluştu',
  WASM_BASLATILAMADI:
    'Hesaplama modülü bu tarayıcıda başlatılamadı. Tarayıcınızı güncelleyip sayfayı yeniden açın.',
  WORKER_ACILAMADI: 'Hesap motoru başlatılamadı',
  WORKER_HATASI: 'Hesap motoru beklenmedik biçimde durdu',
  BASLATMA_ZAMAN_ASIMI: 'Hesap motoru zamanında başlamadı',
  ISTEMCI_KAPALI: 'Hesap motoru kapalı; sayfayı yenileyin',
  ILETI_GONDERILEMEDI: 'Dosya hesap motoruna gönderilemedi',
};

export function hataMetni(kod: string, ayrinti: string): string {
  const mesaj = HATA_MESAJLARI[kod] ?? HATA_MESAJLARI.BILINMEYEN;
  // `ayrinti` yalnız alttaki ayrıntıdır (Rust tarafı önek eklemez); boşsa iki nokta yazılmaz.
  return ayrinti ? `${mesaj} (${kod}): ${ayrinti}` : `${mesaj} (${kod})`;
}
