# Özel test fikstürleri

Bu klasördeki dosyalar `equiset-testdata-gen` tarafından üretilmez; elle yamalanarak hazırlanmıştır. Üretici bu klasöre yazmaz ve bu dosyalar yeniden üretilmemelidir.

## `sonlu-olmayan-hucre.xlsx`

- Sayfa: `S`; sütunlar: `Kimlik`, `Yaş`, `Not`; 20 veri satırı.
- `Not` sütununun 3. veri satırındaki hücre XML'de `<v>1E+309</v>` olarak yazılmıştır; bu değer sonlu olmayan bir sayıdır ve Excel bunu sayı olarak saklayamaz.
- Amaç: kullanılmayan bir sütundaki sonlu olmayan hücrenin sonuç yazımını bozmadığını sınamak. Ayrıştırma `HATALI_HUCRE` uyarısı verir, hücre metne çevrilir ve atama tamamlanır.
- Kullanan test: `crates/core/tests/sonuc.rs` (`sonlu_olmayan_kullanilmayan_hucre_metin_olarak_yazilir`).
- Girdi sentetiktir; gerçek katılımcı verisi içermez.
