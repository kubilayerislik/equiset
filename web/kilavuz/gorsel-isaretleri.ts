// Kılavuz görsellerindeki numaralı işaretlerin tek listesi: görsel üreticisi (gorseller.gorsel.ts) her görselin
// işaretlerini buradan alır; kılavuz denetimi (kilavuz.test.ts) metindeki işaret sırasını buna göre denetler.
// Tarayıcı gerektirmez.
import type { Isaret } from './isaret.ts';

/** turVaryanti()'nin eklediği sütun (varyantlar.ts). */
export const TUR_BASLIGI = 'Ön test';

export const tid = (ad: string): string => `[data-testid="${ad}"]`;
export const satirSecici = (baslik: string): string => `[data-testid="bilgi-satiri"][data-baslik="${baslik}"]`;

const turuDegistir = `${satirSecici(TUR_BASLIGI)} button:has-text("türü değiştir")`;

/**
 * Görselin adı (`<ad>.png`) → işaretleri. Kural (proje sahibi, 17 Aralık 2026): her görselin işaretleri metinde
 * ilk geçtikleri sırayla artar (①, ②, ③…); numara değişirse görselde ve metinde birlikte değişir.
 */
export const GORSEL_ISARETLERI: Readonly<Record<string, readonly Isaret[]>> = {
  'dosya-ekrani': [
    { secici: tid('birakma-alani'), numara: 1, yer: 'sol' },
    { secici: tid('ornek-karti'), numara: 2, yer: 'sol' },
    { secici: 'role=button[name="Önceki bir çalışmanın ayarlarını kullan"]', numara: 3, yer: 'sol' },
    { secici: tid('devam-nedeni'), numara: 4, yer: 'sol' },
  ],
  'dosya-ornek-karti': [
    { secici: `${tid('ornek-karti')} table`, numara: 1, yer: 'sol' },
    { secici: `${tid('ornek-karti')} ul`, numara: 2, yer: 'sol' },
    { secici: 'role=button[name="Örnek dosyayı indir"]', numara: 3, yer: 'sol' },
  ],
  'dosya-yuklendi': [
    { secici: tid('dosya-karti'), numara: 1, yer: 'sol' },
    { secici: 'role=button[name="Başlık satırı değiştir"]', numara: 2, yer: 'sag' },
    { secici: 'role=button[name="Başka dosya"]', numara: 3, yer: 'sol' },
    { secici: tid('devam'), numara: 4, yer: 'sol' },
  ],
  'bilgiler-liste': [
    { secici: tid('kimlik-satiri'), numara: 1, yer: 'sol' },
    // v0.3.1: anahtarın solunda durum yazısı ("dengelenir") var; işaret yazının soluna konur (anahtarın sağı
    // komşu sütunun başlığına yakın düşer).
    { secici: `${satirSecici('Yaş')} ${tid('anahtar-durumu')}`, numara: 2, yer: 'sol' },
    { secici: `${satirSecici('Yaş')} button:has-text("türü değiştir")`, numara: 3, yer: 'sag' },
    // Görev 31 A kararları, madde 8 (e): görsel yalnız sol sütunu alır; ④ Öğrenim'in kutusunda. "Açık: 4 / 4"
    // sayacı görselin dışında kalır (metinde numarasız anlatılır).
    { secici: `${satirSecici('Öğrenim')} label`, numara: 4, yer: 'sol' },
  ],
  'bilgiler-esit-dagit': [{ secici: `${satirSecici('Cinsiyet')} label`, numara: 1, yer: 'sol' }],
  'gruplar-ekrani': [
    { secici: 'role=textbox[name="Birinci grubun adı"]', numara: 1, yer: 'sol' },
    { secici: 'role=spinbutton[name="Birinci grubun kişi sayısı"]', numara: 2, yer: 'sol' },
    { secici: 'role=button[name="Eşit böl"]', numara: 3, yer: 'sol' },
    { secici: 'summary:has-text("Gelişmiş")', numara: 4, yer: 'sol' },
    { secici: tid('devam'), numara: 5, yer: 'sol' },
  ],
  'gruplar-gelismis': [
    // v0.3.1: görsel %74 basılır (5. bölüm kısa son sayfa); işaret CSS pikselinde büyür ve kartın 22 px'lik sol
    // dolgusuna sığmaz. İşaretler seçim öğelerinin sağına konur (① başlığın altındaki seçim düğmelerinde).
    { secici: 'role=group[name="Denge hassasiyeti"]', numara: 1, yer: 'sag' },
    { secici: 'role=group[name="Bilgisi eksik kişiler"]', numara: 2, yer: 'sag' },
    // Alanın sağında Kopyala ve Yeni sayı var: işaret satırın sonuna, Yeni sayı'nın sağına.
    { secici: 'role=button[name="Yeni sayı"]', numara: 3, yer: 'sag' },
  ],
  'sonuc-karti': [
    { secici: 'h1', numara: 1, yer: 'sol' },
    { secici: tid('grup-sayilari'), numara: 2, yer: 'sol' },
    { secici: 'role=button[name="Excel\'i indir"]', numara: 3, yer: 'sol' },
    { secici: 'role=button[name="Bu ayarları sonraki çalışma için kaydet"]', numara: 4, yer: 'sol' },
    { secici: `${tid('durum-satiri')} >> nth=0`, numara: 5, yer: 'sol' },
    { secici: 'summary:has-text("Ayrıntılı denge raporu")', numara: 6, yer: 'sol' },
  ],
  // v0.3.1 (Görev 25): kapalı durum (başlık cümlesi, özet listesi, "Ayrıntılı grafik") ve açık durum (grafik).
  'sonuc-grafik-ozeti': [
    { secici: tid('grafik-basligi'), numara: 1, yer: 'sol' },
    { secici: `${tid('ozet-satiri')} >> nth=0`, numara: 2, yer: 'sol' },
    // Satırın kendisi (başındaki ● dahil).
    { secici: `${tid('ozet-yakin')} >> xpath=..`, numara: 3, yer: 'sol' },
    { secici: `${tid('ayrintili-grafik')} > summary`, numara: 4, yer: 'sol' },
  ],
  'sonuc-grafik': [
    { secici: tid('grafik-yonergesi'), numara: 1, yer: 'sol' },
    { secici: `${tid('love-satiri')} >> nth=0`, numara: 2, yer: 'sol' },
    // Etiket tam genişlikte bir kutu (metin ortada); işaret gölgeli şeridin kendisine konur.
    { secici: tid('love-serit'), numara: 3, yer: 'sol' },
    { secici: tid('love-yon-sol'), numara: 4, yer: 'sol' },
    { secici: `${tid('love-sutun-basligi')}:has-text("Fark")`, numara: 5, yer: 'sag' },
  ],
  'sonuc-apa': [
    // v0.3.1: tablonun üstünde önce α seçimi, sonra dil seçimi.
    { secici: '#apa-tablosu [role="group"][aria-label="Anlamlılık düzeyi (α)"]', numara: 1, yer: 'sag' },
    { secici: '#apa-tablosu [role="group"][aria-label="Tablo dili ve ondalık ayırıcı"]', numara: 2, yer: 'sol' },
    { secici: '#apa-tablosu button:has-text("Tabloyu kopyala")', numara: 3, yer: 'sag' },
    { secici: tid('apa-tablo'), numara: 4, yer: 'sol' },
  ],
  'sonuc-teknik-ozet': [{ secici: `${tid('teknik-ozet')} .font-mono`, numara: 1, yer: 'sag' }],
  // Görev 31 A kararları, madde 8 (f): bant ve yeni bilginin satırı iki ayrı görsel; işaretler ortak sırayla
  // (① bantta, ② ve ③ satırda).
  'sablon-bandi': [{ secici: tid('sablon-bandi'), numara: 1, yer: 'sol' }],
  'sablon-satiri': [
    { secici: `${satirSecici(TUR_BASLIGI)} ${tid('rozet')}`, numara: 2, yer: 'sag' },
    // v0.3.1: düğmenin solunda orantılı dağıtma yardım satırı, sağında durum yazısı var; işaret üste konur.
    { secici: `role=button[name="Onayla: ${TUR_BASLIGI}"]`, numara: 3, yer: 'ust' },
  ],
  'varyant-kimlik': [
    { secici: tid('kimlik-sorusu'), numara: 1, yer: 'sol' },
    { secici: `${tid('kimlik-sorusu')} button:has-text("Öğrenci No")`, numara: 2, yer: 'sag' },
  ],
  'varyant-tur-once': [{ secici: turuDegistir, numara: 1, yer: 'sag' }],
  'varyant-tur-sonra': [{ secici: turuDegistir, numara: 1, yer: 'sag' }],
  'varyant-ondalik': [{ secici: tid('ayirici-sorusu'), numara: 1, yer: 'sol' }],
  'varyant-diger': [
    { secici: tid('diger-onerisi'), numara: 1, yer: 'sol' },
    { secici: `${tid('diger-onerisi')} button`, numara: 2, yer: 'sag' },
  ],
  'varyant-sabit': [
    { secici: tid('sabit-aciklama'), numara: 1, yer: 'ust' },
    // v0.3.1: anahtarın üstünde tür yazısı ("kullanılamaz") var; işaret sağa konur.
    { secici: `${satirSecici('Şube')} [role="switch"]`, numara: 2, yer: 'sag' },
    { secici: `${satirSecici('Şube')} ${tid('sutun-uyarisi')}`, numara: 3, yer: 'sol' },
  ],
};

/** Görselin işaretleri; listede olmayan görsel hatadır (üretici sessizce işaretsiz görüntü almasın). */
export function gorselIsaretleri(ad: string): Isaret[] {
  const liste = GORSEL_ISARETLERI[ad];
  if (liste === undefined) throw new Error(`${ad}: GORSEL_ISARETLERI'nde yok (web/kilavuz/gorsel-isaretleri.ts)`);
  return [...liste];
}
