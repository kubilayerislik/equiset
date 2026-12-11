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
  HUCRE_COK_UZUN:
    "Bir hücre Excel'in hücre sınırını (32.767 karakter) aşıyor. Hücreyi kısaltıp dosyayı yeniden seçin.",
  GECERSIZ_YAPILANDIRMA: 'Atama ayarları geçersiz. Başlangıç sayısını ve diğer ayarları denetleyin.',
  KABUL_YOK: 'Atama sonuçlandırılamadı: kabul edilen bir çekim yok.',
  AZAMI_CEKIM_ASILDI: 'Azami çekim sayısına ulaşıldı; kabul edilen bir atama bulunamadı.',
  IS_SURUYOR: 'Bir atama zaten çalışıyor.',
  GECERSIZ_DURUM: 'Atama durumu geçersiz; lütfen atamayı yeniden başlatın.',
};

/** Ayrıntıdaki satıra göre biçimlenen iletiler (çekirdek ayrıntısı: "satır: N, ..."). */
function satirliMesaj(kod: string, ayrinti: string): string | undefined {
  if (kod !== 'HUCRE_COK_UZUN') return undefined;
  const m = /satır: (\d+)/.exec(ayrinti);
  return m
    ? `${m[1]}. satırdaki bir hücre Excel'in hücre sınırını (32.767 karakter) aşıyor. Hücreyi kısaltıp dosyayı yeniden seçin.`
    : undefined;
}

export function hataMetni(kod: string, ayrinti: string): string {
  const mesaj = satirliMesaj(kod, ayrinti) ?? HATA_MESAJLARI[kod] ?? HATA_MESAJLARI.BILINMEYEN;
  // `ayrinti` yalnız alttaki ayrıntıdır (Rust tarafı önek eklemez); boşsa iki nokta yazılmaz.
  return ayrinti ? `${mesaj} (${kod}): ${ayrinti}` : `${mesaj} (${kod})`;
}
