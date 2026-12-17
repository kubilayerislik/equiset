// v0.3.1'in pilot sonrası kesinleşecek arayüz metinleri (tasarım §10). Hepsi yer tutucudur;
// kesin metin geldiğinde yalnızca burası değişir. Çekirdek tarafındaki karşılığı
// crates/core/src/apa/metinler.rs.

/** Sonuç ekranında APA tablosunun üstündeki α seçiminin etiketi (§6.1). */
export const ALFA_ETIKETI = 'Anlamlılık düzeyi (α)';

/**
 * Önerisi "kullanılamaz" olan (tarih ya da 20'den fazla farklı değerli) bir sütun açıkken satırın
 * altındaki bilgi satırı (§7.1, §10/9). `n`: birleştirmelerden sonra kalan seçenek sayısı.
 */
export const COK_SECENEK_BILGISI = (sutun: string, n: number): string =>
  `“${sutun}” ${n.toLocaleString('tr-TR')} farklı seçenek içeriyor. Bu kadar çok seçenek, öteki bilgilerin dengesini zayıflatabilir; az kişili seçenekleri birleştirmeyi düşünün.`;
