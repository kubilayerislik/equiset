# v1.0.0 yol haritası

Kayıt tarihi: 18 Aralık 2026 · Durum: **proje sahibi kararı**

## Karar

Analiz modu ve İngilizce arayüz v1.0.0'a girer. v1.0.0, her şeyin tamamlandığı sürümdür. Önceki planda
analiz modu v1.1'e bırakılmıştı (`docs/plan.md`, "Yol haritası"); bu karar onun yerini alır.

Sıra:

```
v0.3.1 → v0.4.0 (İngilizce) → v0.5.0 (analiz modu) → v1.0.0
```

Önceki planın faz adlarıyla ilişkisi:
- "Faz 4" diye anılan analiz modu v0.5.0'dır.
- `docs/v040-istekler.md`'de "Faz 3 kapısına" yazılan İngilizce ölçütü, v1.0.0 kapısına taşındı.

## Aşamalar

### v0.3.1 — Tür, dengeleme ve α; bütün değişkenler APA tablosunda

- **Kapsam:**
  - Spec: `docs/superpowers/specs/2026-12-16-v031-tur-dengelensin-alfa-design.md`.
  - Plan: `docs/superpowers/plans/2026-12-16-v031-tur-dengelensin-alfa.md`.
  - İçerik:
    - sütun türü, "dengelensin" ve "eşit dağıt" seçimleri;
    - α ve Karar sütunu;
    - kapalı bilgilerin APA tablosuna girmesi;
    - "APA tablosunda göster" kutusu ve kimlik benzeri sütunlar;
    - üçüncü taraf lisansları;
    - kullanım kılavuzunun yeniden üretilmesi.
- **Kapı:**
  - Pilot bitmiştir. Pilot sonrası metinler (spec §10) kesinleşmiştir.
  - Altın dosyalar bu metinlerle tek seferde, proje sahibinin onayıyla yenilenmiştir.
  - Kullanım kılavuzu yeniden üretilmiştir.
  - Bütün dalın son incelemesi temizdir ve CI yeşildir (`conclusion = success`).
  - Pilot bitmeden yayım yapılmaz.

### v0.4.0 — Türkçe ve İngilizce arayüz

- **Durum (31 Aralık 2026):** yayımlandı. Etiket `v0.4.0` (`32d79b6`), GitHub Release ve Zenodo kaydı (sürüm DOI
  10.5281/zenodo.25814225, kavram DOI 10.5281/zenodo.25814224). Kapı sınavı 28 Aralık'ta geçti (sınav adayı
  `0.4.0-rc.1`, commit `0c1ee4e`).
- **Kapsam:** `docs/v040-istekler.md` §1–2.
  - İki dilde arayüz, ekrandaki sayılar, varsayılan grup adları, dosya adları, örnek dosya.
  - Kullanım kılavuzu da iki dilde. ("Katılımcı rehberi" kapsamdan çıkarıldı; proje sahibi, 24 Aralık 2026.)
  - Excel'de makine için yazılan her şey dilden bağımsız kalır. Okuyucu sayfaları adıyla değil,
    Parametreler'deki işaretle bulur.
  - §3'teki "birebir eşit dağıt" ifadesi v0.3.1'in pilot sonrası metinlerine çekildi (v0.3.1 spec §10/8).
  - `CLAUDE.md`'deki "Arayüz metinleri Türkçe" kuralı bu sürümde "Türkçe ve İngilizce" olarak güncellenir.
- **Kapı:**
  - Her metin anahtarının iki dilde karşılığı olduğunu bir test gösterir.
  - Ana akış ve kontrast denetimi iki dilde, üç tarayıcıda geçer.
  - Türkçe ve İngilizce sonuç dosyaları birbirinin şablonu olarak okunur.
  - Eski (v0.2.0, v0.3.x) dosyalar okunmaya devam eder.
  - Dil alanı yüzünden yenilenen altın dosyalar proje sahibinin onayıyla yenilenmiştir.

### v0.5.0 — Analiz modu (deney sonrası randomizasyon testi)

- **Kapsam:**
  - Kaynaklar: tasarım belgesi `docs/superpowers/specs/2026-12-18-v050-analiz-modu-design.md` (main'de);
    ayrıca `docs/kilavuz.md` §2.11 ve `docs/plan.md` "Deney sonrası analiz: randomizasyon testi". §2.11 v0.5.0'da
    güncellenene kadar çelişkide tasarım belgesi geçerlidir.
  - Kullanıcı sonuç dosyasına bir sonuç sütunu ekler ve dosyayı analiz modunda açar.
  - Araç atamayı yeniden üretir ve sürümü denetler. Aynı ölçütle (aynı tabakalar, aynı a) B kabul edilebilir
    atama üretir.
  - Etkiyi, *p* değerini, güven aralığını ve randomizasyon dağılımını gösterir.
  - İki dilde çalışır.
  - Yöntem kararları tasarım belgesinde verildi (19 Aralık 2026):
    - ayrılan katılımcılar ve eksik sonuçlar;
    - test istatistiği;
    - atanmayan kişiler;
    - güven aralığı;
    - B'nin varsayılanı ve süre.
- **Kapı:**
  - *p* ve güven aralığı R'daki bağımsız bir uygulamayla doğrulanır (CI'daki R doğrulaması gibi).
  - Sabit etki altında güven aralığının kapsama oranı benzetimle ölçülür.
  - Sürüm denetimi (tasarım belgesi 4.1, madde 3): v0.2.0 ve sonraki sürümlerin dosyaları açılır; daha eski bir
    sürümle üretilmiş dosya "desteklenmiyor" iletisiyle durur.
  - pₐ = 0,001'de B = 10.000 ile süre ölçülür ve Karar 5'teki süre tablosuyla karşılaştırılır; 10 dakikayı aşan
    tahminde onay istenir.
  - Altın dosyalar ve üç tarayıcıda e2e yeşildir.

### v1.0.0 — Tamamlanmış sürüm

- **Kapsam:**
  - Yeni özellik yok. v0.3.1–v0.5.0'ın birleşimi, kapı ölçütlerinin kanıtlarıyla.
- **Kapı (proje sahibi):**
  1. Pilot onayı.
  2. Türkçe bilmeyen bir akademisyen İngilizce arayüzü yardımsız kullandı.
  3. **Biçim dondurma taahhüdü:** sonuç dosyası ve şablon biçimi (Parametreler anahtarları, yapılandırma
     JSON'u, `bicim_surumu`) v1.x boyunca geriye uyumlu kalır. v1.0.0'ın dosyalarını sonraki her v1.x okur.
  4. Zenodo DOI ve depoda `CITATION.cff`.
  5. Doğrulama raporu. Kapsamı:
     - R doğrulaması;
     - kabul oranının p_a'ya göre ölçümü;
     - randomizasyon testinin geçerliliği ve güven aralığının kapsama oranı;
     - aynı girdi, tohum ve sürümde bit düzeyinde aynılık.
  6. Türkçe ve İngilizce yöntem paragrafı şablonu: makalenin yöntem bölümüne konacak, Parametreler'deki
     değerlerle doldurulan metin.

## `docs/kilavuz.md`'deki "Faz 1'de doldurulacak" yerleri

Faz 1'den kalan bu on yer şu aşamalarda doldurulur:

| # | Yer | Ne yazılacak | Aşama |
|---|---|---|---|
| 1 | §6.4 Yeniden üretim için gereken sürüm | Atamanın kendisini yeniden çalıştırmak için o sürümün HTML'i; arşivden doğru sürümü bulma. Analiz modu eski dosyaları kendisi açar (v0.2.0 ve sonrası; tasarım belgesi 4.4, Ö7); bu cümle v0.5.0'da eklenir | v0.3.1 (analiz cümlesi v0.5.0) |
| 2 | §6.5 SHA-256 ile doğrulama | `.sha256` özetiyle kopyayı doğrulama (Windows, macOS); girdi özetini Parametreler'le karşılaştırma | v0.3.1 |
| 3 | §7 giriş ("Kullanım adımları") | Sihirbazın beş adımının özeti; ayrıntı için kullanım kılavuzu | v0.3.1 (Görev 18'den sonra) |
| 4 | §7, adım 1 "Dosya" | Adımın davranışı ve kuralları | v0.3.1 |
| 5 | §7, adım 2 "Bilgiler" | Tür, dengelensin, eşit dağıt, kimlik; "APA tablosunda göster" kutusu | v0.3.1 |
| 6 | §7, adım 3 "Gruplar" | Grup adları ve sayıları; Gelişmiş ayarlar | v0.3.1 |
| 7 | §7, adım 4 "Oluşturuluyor" | İlerleme, iptal, süre | v0.3.1 |
| 8 | §7, adım 5 "Sonuç" | Hüküm, α, indirme, şablon | v0.3.1 |
| 9 | §7, "Analiz modu" | Analiz modunun kullanımı ve yöntemi | v0.5.0 |
| 10 | §7, "Açılış sorunları ve geçici çözümler" | Pilotta görülen açılış sorunları (ağ paylaşımı, e-posta eki vb.) | v0.3.1 (pilot bulgularıyla) |

v0.4.0'da `docs/kilavuz.md` İngilizceye çevrilirken bu bölümler de çevrilir.
