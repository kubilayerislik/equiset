// v0.3.1'in pilot sonrası kesinleşen arayüz metinleri (tasarım §10; metin tablosu
// 2026-12-20-v031-metin-tablosu.md, "Kararlar", proje sahibi 20 Aralık 2026). Çekirdek tarafındaki
// karşılığı crates/core/src/apa/metinler.rs.
import type { Alfa } from './tipler/cekirdek/Alfa.ts';

/** Bilgiler adımında başlığın altındaki satır (metin tablosu a). */
export const BILGILER_ALT_SATIRI =
  'Açık bilgiler iki grupta benzer olacak şekilde dağıtılır. Kapalı bilgiler gruplar oluşturulurken kullanılmaz; “APA tablosunda göster” işaretliyse tabloda yine yer alır.';

/**
 * Bilgi satırındaki anahtarın yanında görünür durum yazısı (metin tablosu a). 900 pikselin altında
 * gizlenir; ekran okuyucu durumu anahtarın kendisinden duyar.
 */
export const ANAHTAR_DURUMU = (acik: boolean): string => (acik ? 'dengelenir' : 'dengelenmez');

/** Kapalı ve önerisi kullanılamaz olan sütunun tür yazısı (metin tablosu bölüm 4, 1. gözlem). */
export const KULLANILAMAZ_TURU = 'kullanılamaz';

/** Bilgiler adımında başlığın altındaki ikinci satır: "türü değiştir"in açıklaması (metin tablosu b). */
export const TUR_YARDIMI =
  '“türü değiştir”, bilginin sayı mı seçenek mi sayılacağını belirler: Sayıda iki grubun ortalaması, seçenekte her seçeneğin oranı karşılaştırılır. Puan ve yaş gibi miktarlar sayı; okul ya da il kodu gibi adlar seçenek olmalıdır.';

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
