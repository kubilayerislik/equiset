// Yerleşim izinleri dil başınadır (Görev 16 gözden geçirmesi; proje sahibi, 28 Aralık 2026).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { kirilmaIzinleri, komsuIzinleri } from './izinler.ts';

test('turkce_izin_ingilizceye_uygulanmaz: yalnız Türkçe verilen izinler İngilizce görsellerde yok', () => {
  for (const ad of ['bilgiler-liste', 'sablon-satiri']) {
    assert.ok(kirilmaIzinleri('tr').includes(ad), `${ad} Türkçede izinli olmalı`);
    assert.equal(kirilmaIzinleri('en').includes(ad), false, `${ad} İngilizcede izinli olmamalı`);
    assert.ok(komsuIzinleri('tr').includes(ad));
    assert.equal(komsuIzinleri('en').includes(ad), false);
  }
});

test('ingilizce_izinler_onaylananlar: İngilizcede yalnız onaylanan iki görsel; Türkçede gruplar-gelismis yok', () => {
  assert.deepEqual([...kirilmaIzinleri('en')].sort(), ['gruplar-gelismis', 'sonuc-karti']);
  assert.deepEqual([...kirilmaIzinleri('tr')].sort(), ['bilgiler-liste', 'sablon-satiri', 'sonuc-karti']);
});

test('izin_listeleri_kopyadir: dönen listeyi değiştirmek tabloyu değiştirmez', () => {
  kirilmaIzinleri('en').push('bilgiler-liste');
  assert.equal(kirilmaIzinleri('en').includes('bilgiler-liste'), false);
});
