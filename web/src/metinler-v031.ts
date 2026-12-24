// v0.3.1'in pilot sonrası kesinleşen arayüz metinleri (tasarım §10; metin tablosu
// 2026-12-20-v031-metin-tablosu.md, "Kararlar", proje sahibi 20 Aralık 2026). Çekirdek tarafındaki
// karşılığı crates/core/src/metin/ (Metinler::apa).
import type { Alfa } from './tipler/cekirdek/Alfa.ts';

/** Bilgiler adımında başlığın altındaki satır (metin tablosu a). */
export const BILGILER_ALT_SATIRI =
  'Açık bilgiler iki grupta benzer olacak şekilde dağıtılır. Kapalı bilgiler gruplar oluşturulurken kullanılmaz; “APA tablosunda göster” işaretliyse tabloda yine yer alır.';

/**
 * Bilgi satırındaki anahtarın yanında görünür durum yazısı (metin tablosu a). 900 pikselin altında
 * gizlenir; ekran okuyucu durumu anahtarın kendisinden duyar.
 */
export const ANAHTAR_DURUMU = (acik: boolean): string => (acik ? 'dengelenir' : 'dengelenmez');

/** Açık ve seçenekli satırdaki orantılı dağıtma kutusunun etiketi (metin tablosu c). */
export const ESIT_DAGIT_ETIKETI = 'Her seçeneği gruplara orantılı dağıt';

/** Orantılı dağıtma kutusunun altındaki yardım satırı (metin tablosu c). */
export const ESIT_DAGIT_YARDIMI =
  'İşaretlenirse bu bilginin her seçeneğindeki kişiler iki gruba, grup büyüklükleriyle orantılı dağıtılır (gruplar eşitse eşit sayıda; tam bölünmüyorsa bir kişi fark olabilir). İşaretlenmezse bilgi yine dengelenir, ama oranlar arasında küçük farklar kalabilir.';

/**
 * "Tümü" anahtarının yanındaki yazı (metin tablosu 7d-2): üç durumda tek kalıp, "Açık: 3 / 4";
 * hepsi açıkken "Açık: 4 / 4", hepsi kapalıyken "Açık: 0 / 4".
 */
export const TUMU_DURUMU = (acik: number, toplam: number): string => `Açık: ${acik} / ${toplam}`;

/** Kapalı ve önerisi kullanılamaz olan sütunun tür yazısı (metin tablosu bölüm 4, 1. gözlem). */
export const KULLANILAMAZ_TURU = 'kullanılamaz';

/** Bilgiler adımında başlığın altındaki ikinci satır: "türü değiştir"in açıklaması (metin tablosu b). */
export const TUR_YARDIMI =
  '“türü değiştir”, bilginin sayı mı seçenek mi sayılacağını belirler: Sayıda iki grubun ortalaması, seçenekte her seçeneğin oranı karşılaştırılır. Puan ve yaş gibi miktarlar sayı; okul ya da il kodu gibi adlar seçenek olmalıdır.';

/**
 * Denge grafiğinin özeti (Görev 25, seçenek C): grafiğin yerinde yalnızca küçük farklı satırlar düz
 * cümlelerle yazılır, ör. "İl · İstanbul: Kontrol grubunda daha fazla (Deney %22,2 · Kontrol %29,6)".
 * Yön yazısı grafiğinkiyle aynıdır (`GRAFIK_METINLERI.yon`); değerler çekirdeğin `grafik` metinleri.
 */
export const OZET_DEGERLERI = (adlar: [string, string], deney: string, kontrol: string): string =>
  `(${adlar[0]} ${deney} · ${adlar[1]} ${kontrol})`;

/** Özette eksik göstergesi satırının adı (metin tablosu 7d-1 kalıbı): "“Yaş” bilgisi boş olanlar". */
export const OZET_GOSTERGE_ETIKETI = (bilgi: string): string => `“${bilgi}” bilgisi boş olanlar`;

/** Özette küçük farklı satırlardan sonra: grafiğin öteki satırları. */
export const OZET_YAKIN = (n: number): string =>
  `Grafikteki diğer ${n.toLocaleString('tr-TR')} satırda iki grup birbirine çok yakın.`;

/** Özet en çok 10 satır yazar; kalan küçük farklı satırların sayısı. */
export const OZET_KALAN = (n: number): string => `ve ${n.toLocaleString('tr-TR')} satır daha (ayrıntılı grafikte)`;

/**
 * Özetin sonunda tek gri satır (Görev 24c; metin tablosu, Kararlar): orantılı dağıtılan bilgilerin ▲
 * satırları özete girmez, ayrıntılı grafikte kendi başlıkları altında kalır; bu bilgilerde ▲ varsa
 * özet listesi dolu da boş da olsa yazılır.
 */
export const OZET_ORANTILI =
  'Orantılı dağıtılan bilgilerde, kişiler tam bölünemediği için kaçınılmaz küçük farklar kaldı; ayrıntılı grafikte görebilirsiniz.';

/** Grafiği saran kapalı bölümün başlığı. */
export const AYRINTILI_GRAFIK = 'Ayrıntılı grafik';

/** Kapalı bölümün içinde ▲'nın tek satırlık açıklaması. */
export const GRAFIK_ISARET_ACIKLAMASI = '▲ küçük fark (|fark| ≥ 0,1)';

/**
 * Grafik satırının ekran okuyucu metni (Görev 27 ve düzeltmesi; proje sahibi kararı; kesin, 22 Aralık 2026):
 * işaretsiz Fark, yön sözle ve değerler, özet listesiyle aynı dil ve sıra. `fark` işaretsiz metin ya da
 * tanımsızsa `null` ("fark hesaplanamadı"; yön söylenmez). `yon`: "{grup} grubunda daha fazla"
 * (`GRAFIK_METINLERI.yon`), Fark 0 ise `GRAFIK_OKUNAN_AYNI`. `degerler`: [deney adı, değer, kontrol adı,
 * değer] (eksik değer `GRAFIK_DEGER_YOK`); katlı bilginin başlık satırında değer sütunu olmadığından `null`.
 * ▲ satırlarda adın ardından "küçük fark".
 * Ör. "İl, İstanbul: küçük fark; fark 0,170; Kontrol grubunda daha fazla (Deney %22,2, Kontrol %29,6)."
 * Ör. "Yaş: fark hesaplanamadı (Deney 44,08, Kontrol değer yok)."
 */
export const GRAFIK_OKUNAN = (
  ad: string,
  fark: string | null,
  yon: string | null,
  kucukFark: boolean,
  degerler: [string, string, string, string] | null,
): string => {
  const govde = fark === null ? 'fark hesaplanamadı' : `fark ${fark}${yon === null ? '' : `; ${yon}`}`;
  const parantez = degerler === null ? '' : ` (${degerler[0]} ${degerler[1]}, ${degerler[2]} ${degerler[3]})`;
  return `${ad}: ${kucukFark ? 'küçük fark; ' : ''}${govde}${parantez}.`;
};

/** Fark 0 olan satırın yön yerine yazılan metni. */
export const GRAFIK_OKUNAN_AYNI = 'iki grupta aynı';

/** Ekran okuyucu metninde eksik değerin ("—") okunuşu. */
export const GRAFIK_DEGER_YOK = 'değer yok';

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
 * Kimlik benzeri sütunun (§13) satırında, sütun kapalı ve "APA tablosunda göster" kutusu kapalıyken
 * görünen neden (§10/10; metin tablosu 10). Sütunun neden kapalı başladığını da açıklar.
 */
export const KIMLIK_BENZERI_NEDENI =
  'Bu sütundaki her değer yalnızca bir kişide geçiyor; tabloda gösterilirse kişiler tanınabilir. Bu yüzden kapalı başladı.';

/**
 * Tek değerli ve boş hücreli sütunun satırının altındaki ileti (Görev 31a; proje sahibi, 20 Aralık
 * 2026; kesin, 22 Aralık 2026). Sütun adı ve değer dosyadakilerdir.
 */
export const TEK_DEGER_BOS_ILETISI = (sutun: string, deger: string): string =>
  `“${sutun}” sütununda tek bir değer (“${deger}”) ve boş hücreler var. Boş hücreler eksik sayılır. Boşlar “Hayır” anlamına geliyorsa dosyada “Hayır” diye açıkça yazın.`;

/** Kapalı satırlardaki "APA tablosunda göster" kutusunun etiketi (§13). */
export const APA_GOSTER_ETIKETI = 'APA tablosunda göster';

/**
 * Önerisi "kullanılamaz" olan (tarih ya da 20'den fazla farklı değerli) bir sütun açıkken satırın
 * altındaki bilgi satırı (§7.1, §10/9). `n`: birleştirmelerden sonra kalan seçenek sayısı.
 */
export const COK_SECENEK_BILGISI = (sutun: string, n: number): string =>
  `“${sutun}” ${n.toLocaleString('tr-TR')} farklı seçenek içeriyor. Bu kadar çok seçenek, öteki bilgilerin dengesini zayıflatabilir; az kişili seçenekleri birleştirmeyi düşünün.`;

/**
 * Sonuç kartında "gruba alınmayan N" satırının altındaki döküm (Görev 32; proje sahibi, 20 Aralık 2026;
 * kesin, 22 Aralık 2026). `kisi` biçimlenmiş sayı, `yuzde` "%43'ü" gibi ekli yüzde, `liste` "Burs 24, Yaş 3" gibi
 * sütun listesi (gerekirse "ve N bilgi daha" ile).
 */
export const EKSIK_DOKUMU = (kisi: string, yuzde: string, liste: string): string =>
  `Eksik bilgi yüzünden ${kisi} kişi (listenin ${yuzde}) gruplara alınmadı: ${liste}.`;

/** Dökümde en çok 5 sütun yazılır; kalan sütunların sayısı. */
export const EKSIK_DOKUMU_KALAN = (n: string): string => `ve ${n} bilgi daha`;

/** Yalnızca sütun sayılarının toplamı dışarıda kalan kişi sayısından büyükse. */
export const EKSIK_DOKUMU_CAKISMA = 'Bir kişi birden fazla bilgide eksik olabilir.';

/** Aynı satırın sonunda; yalnızca eksik veri ve rastgele seçim yüzünden dışarıda kalan kişi birlikte varsa. */
export const EKSIK_DOKUMU_RASTGELE = (n: string): string =>
  `Öteki ${n} kişi, grup sayıları listeden az olduğu için rastgele seçimle dışarıda kaldı.`;

/** Sıfıra yuvarlanan (ama sıfır olmayan) yüzde. */
export const YUZDE_BIRDEN_AZ = "%1'inden azı";

/** 100'e yuvarlanan, ama herkesi kapsamayan yüzde. */
export const YUZDE_DOKSAN_DOKUZDAN_FAZLA = "%99'undan fazlası";
