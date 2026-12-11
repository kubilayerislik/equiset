import { test } from 'node:test';
import assert from 'node:assert/strict';
import { hataMetni } from './hatalar.ts';

test('ayrıntı başlığı yinelemez; boş ayrıntıda iki nokta yazılmaz', () => {
  assert.equal(hataMetni('OKUNAMADI', 'zip hatası'), 'Dosya okunamadı (OKUNAMADI): zip hatası');
  assert.equal(hataMetni('BOS_DOSYA', ''), 'Dosya boş (BOS_DOSYA)');
  assert.equal(hataMetni('YOK_BOYLE', 'x'), 'Beklenmeyen bir hata oluştu (YOK_BOYLE): x');
});

test('HUCRE_COK_UZUN satırı ayrıntıdan alır; satır yoksa satırsız biçim', () => {
  assert.equal(
    hataMetni('HUCRE_COK_UZUN', 'satır: 12, sütun: C, uzunluk: 40000'),
    "12. satırdaki bir hücre Excel'in hücre sınırını (32.767 karakter) aşıyor. Hücreyi kısaltıp dosyayı yeniden seçin. (HUCRE_COK_UZUN): satır: 12, sütun: C, uzunluk: 40000",
  );
  assert.equal(
    hataMetni('HUCRE_COK_UZUN', ''),
    "Bir hücre Excel'in hücre sınırını (32.767 karakter) aşıyor. Hücreyi kısaltıp dosyayı yeniden seçin. (HUCRE_COK_UZUN)",
  );
});

test('GECERSIZ_DURUM Türkçe metin', () => {
  assert.equal(
    hataMetni('GECERSIZ_DURUM', ''),
    'Atama durumu geçersiz; lütfen atamayı yeniden başlatın. (GECERSIZ_DURUM)',
  );
});

test('atama hataları Türkçe metin taşır', () => {
  assert.equal(
    hataMetni('GECERSIZ_YAPILANDIRMA', 'x'),
    'Atama ayarları geçersiz. Başlangıç sayısını ve diğer ayarları denetleyin. (GECERSIZ_YAPILANDIRMA): x',
  );
});
