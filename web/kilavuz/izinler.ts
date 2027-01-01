// Kılavuz görsellerinin yerleşim karşılaştırmasındaki izinler, dile göre (Görev 16 gözden geçirmesi; proje sahibi,
// 28 Aralık 2026). İzinler dil başınadır: bir dil için verilen izin öbür dilin görsellerine uygulanmaz. Görsel
// üreticisi (gorseller.gorsel.ts) listeleri buradan alır; izinler.test.ts dile göre ayrıldıklarını denetler.
import type { KilavuzDili } from './dil.ts';

/**
 * Paragraf içi satır kırılması izni (öğeler, sıra, satır ve sütunlar yine aynı kalır). Her izin onayıyla ve nedeniyle
 * yazılır.
 */
const KIRILMA_IZINLERI: Record<KilavuzDili, readonly string[]> = {
  tr: [
    // Proje sahibinin onayladığı izin: "paragraf içi satır kırılması serbest".
    'sonuc-karti',
    // Görev 31 A kararları (proje sahibi, 20 Aralık 2026): 1280 px'te baskıda en küçük yazı 6 puntonun altına
    // iniyordu.
    'bilgiler-liste',
    'sablon-satiri',
  ],
  en: [
    // Proje sahibi, 28 Aralık 2026 (Görev 16), yalnız bu görsel: 1280 px'te İngilizce yardım satırları baskıda 4,3
    // punto; 900 px'te 6 puntonun üstünde, ama bir yardım paragrafı yeniden kırılıyor.
    'gruplar-gelismis',
    // Proje sahibi, 28 Aralık 2026 (Görev 16 gözden geçirmesi): İngilizce metin satırları farklı kırıyor; başka
    // genişlikten almak ya da yeniden kırpmak 6.2'deki boşluk sorununu geri getiriyor.
    'sonuc-karti',
  ],
};

/**
 * Kırılma izninin genişletilmiş hâli (proje sahibi, 21 Aralık 2026; yalnız Türkçe bilgiler-liste ve sablon-satiri):
 * izinle yeniden kırılan yardım satırının komşusu (dikeyde ortalı "dengelenir" yazısı, anahtar, Onayla) yanından
 * üstüne ya da altına geçebilir. Öteki görsellerde denetim aynen kalır.
 */
const KOMSU_IZINLERI: Record<KilavuzDili, readonly string[]> = {
  tr: ['bilgiler-liste', 'sablon-satiri'],
  en: [],
};

export function kirilmaIzinleri(dil: KilavuzDili): string[] {
  return [...KIRILMA_IZINLERI[dil]];
}

export function komsuIzinleri(dil: KilavuzDili): string[] {
  return [...KOMSU_IZINLERI[dil]];
}
