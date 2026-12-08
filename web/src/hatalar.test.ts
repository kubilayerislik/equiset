import { test } from 'node:test';
import assert from 'node:assert/strict';
import { hataMetni } from './hatalar.ts';

test('ayrıntı başlığı yinelemez; boş ayrıntıda iki nokta yazılmaz', () => {
  assert.equal(hataMetni('OKUNAMADI', 'zip hatası'), 'Dosya okunamadı (OKUNAMADI): zip hatası');
  assert.equal(hataMetni('BOS_DOSYA', ''), 'Dosya boş (BOS_DOSYA)');
  assert.equal(hataMetni('YOK_BOYLE', 'x'), 'Beklenmeyen bir hata oluştu (YOK_BOYLE): x');
});
