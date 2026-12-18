// v0.3.1'in pilot sonrası kesinleşecek arayüz metinleri (tasarım §10). Hepsi yer tutucudur;
// kesin metin geldiğinde yalnızca burası değişir. Çekirdek tarafındaki karşılığı
// crates/core/src/apa/metinler.rs.
import type { Alfa } from './tipler/cekirdek/Alfa.ts';

/** Sonuç ekranında APA tablosunun üstündeki α seçiminin etiketi (§6.1). */
export const ALFA_ETIKETI = 'Anlamlılık düzeyi (α)';

/** α'nın ekrandaki yazımı: "0,01". */
export const alfaMetni = (alfa: Alfa): string => alfa.replace('.', ',');

/** Seçili α 0,05 değilken "Excel'i indir" düğmesinin altındaki not. */
export const ALFA_INDIRME_NOTU = (alfa: Alfa): string => `APA sayfaları α = ${alfaMetni(alfa)} ile yazılır.`;

/** Yeni dosyaya geçme sorusu: başka bir α'nın dosyası indirildi, seçili olanınki indirilmedi. */
export const YENI_DOSYA_SORUSU_ALFA = (alfa: Alfa): string =>
  `α = ${alfaMetni(alfa)} ile yazılan Excel'i indirmediniz. Yine de yeni dosyaya geçilsin mi?`;

/**
 * Kimlik benzeri sütunun (bütün dolu hücreler ondalıksız, farklı, en az 9 basamak; §13) satırında,
 * sütun kapalı ve "APA tablosunda göster" kutusu kapalıyken görünen neden (§10/10). Sütunun neden
 * kapalı başladığını da açıklar (proje sahibi, 18 Aralık 2026: aynı metin olabilir).
 */
export const KIMLIK_BENZERI_NEDENI = 'Kimlik numarasına benzediği için tabloya alınmadı.';

/** Kapalı satırlardaki "APA tablosunda göster" kutusunun etiketi (§13). */
export const APA_GOSTER_ETIKETI = 'APA tablosunda göster';

/**
 * Önerisi "kullanılamaz" olan (tarih ya da 20'den fazla farklı değerli) bir sütun açıkken satırın
 * altındaki bilgi satırı (§7.1, §10/9). `n`: birleştirmelerden sonra kalan seçenek sayısı.
 */
export const COK_SECENEK_BILGISI = (sutun: string, n: number): string =>
  `“${sutun}” ${n.toLocaleString('tr-TR')} farklı seçenek içeriyor. Bu kadar çok seçenek, öteki bilgilerin dengesini zayıflatabilir; az kişili seçenekleri birleştirmeyi düşünün.`;
