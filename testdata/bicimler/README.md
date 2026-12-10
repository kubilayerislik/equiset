# Biçim fikstürleri (xls, xlsb, ods)

Bu dosyalar `testdata-gen` ile üretilmez; CI yeniden üretip karşılaştırmaz. rust_xlsxwriter yalnızca xlsx yazabildiği için bir kez elle üretildiler.

| Kaynak | Üretilen dosyalar |
| --- | --- |
| `../ornek-kucuk.xlsx` | `ornek-kucuk.xls`, `ornek-kucuk.xlsb`, `ornek-kucuk.ods` |
| `../turkce-basliklar.xlsx` | `turkce-basliklar.xls`, `turkce-basliklar.xlsb`, `turkce-basliklar.ods` |
| `../metin-sayilar.xlsx` | `metin-sayilar.xls`, `metin-sayilar.xlsb`, `metin-sayilar.ods` |
| `../ondalik-virgul.xlsx` | `ondalik-virgul.xls`, `ondalik-virgul.xlsb`, `ondalik-virgul.ods` |

**Üretim (10 Aralık 2026):** Microsoft Excel for Mac'te kaynak dosya açıldı, Dosya → Farklı Kaydet ile sırayla "Excel 97-2004 Çalışma Kitabı (.xls)", "Excel İkili Çalışma Kitabı (.xlsb)" ve "OpenDocument Elektronik Tablosu (.ods)" biçimlerinde kaydedildi.

**Üst veri temizliği:** Excel'in belge özelliklerine yazdığı kullanıcı adı kaldırıldı. xlsb'de `docProps/core.xml` (`cp:lastModifiedBy`) ve ods'de `meta.xml` (`dc:creator`) alanları boşaltıldı, arşivdeki diğer girdiler değiştirilmeden yeniden paketlendi. xls'de özet bilgisindeki ad, aynı uzunlukta boşlukla değiştirildi (yapı bozulmaz). Hücre içeriğine dokunulmadı.

**Doğrulama:** Her dosya `equiset_core::inspect` ile okunup kaynak xlsx ile karşılaştırıldı: sayfa adı, boyut, başlık ve önizleme hücreleri metin olarak aynı. Hücre türü düzeyindeki karşılaştırma Faz 1a testlerindedir.

Kaynak xlsx dosyalarından biri değişirse bu dosyalar aynı yolla yeniden üretilmeli ve kullanıcı adı yeniden temizlenmelidir.
