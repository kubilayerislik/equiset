# Görev 32: önce rapor (eksik veri yüzünden dışarıda kalanlar satırı)

Kayıt: 20 Aralık 2026. Durum: **rapor; uygulama yok.** Depoda hiçbir dosya değişmedi. Yoklama v031 `877760f`
üzerinde, kökte `pnpm build` ile derlenen HTML'le yapıldı (yalnız Chromium).

## Sentetik dosya ve iki senaryo

- **Dosya:** 60 satır, dört sütun:
  - Kimlik;
  - Cinsiyet: boş hücre yok;
  - Yaş: sayı, 3 boş;
  - Burs: Evet/Hayır, 24 boş.

  Bir kişide (K034) hem Yaş hem Burs boş.
- **Ayarlar:** Üç bilgi açık; "Bilgisi eksik kişiler: Gruplara alma".
- **Dışarıda kalan:** 26 kişi (24 + 3 − 1).
- **tam:** Gruplar 17/17. Dışarıda kalanların hepsi eksik veri yüzünden.
- **kucuk:** Gruplar 12/12. 26 kişi eksik veri yüzünden, 10 kişi rastgele dışarıda.

| Görüntü | İçerik |
|---|---|
| `t32-0-bilgiler.png` | Bilgiler adımı, üç bilgi açık |
| `t32-1-gruplar.png` | Gruplar: "34 kişi gruplara ayrılabilir. (Bilgisi eksik 26 kişi gruplara alınmayacak.)" |
| `t32-tam-2-sonuc-ust.png` | Sonuç ekranının üstü, 17/17 |
| `t32-tam-3-sonuc-kart-rapor-kapali.png` | Sonuç ekranının tamamı, rapor kapalı |
| `t32-tam-4-uyari-listesi-acik.png` | Rapor açık: APA Not'u ve uyarı listesi |
| `t32-tam-5-sonuc-rapor-acik-tam.png` | Rapor açık, sayfanın tamamı |
| `t32-kucuk-2…5-*.png` | Aynı dört görüntü, 12/12 |

## 1. Kullanıcı bugün ne görüyor

**Sonuç ekranı (görünür alan).**
- Başlık "● Gruplar dengeli"; durum kartında Yaş, Cinsiyet ve Burs "● Dengeli".
- tam: "Deney 17 kişi · Kontrol 17 kişi · gruba alınmayan 26".
- kucuk: "… gruba alınmayan 36". Bunun 26'sı eksik veri yüzünden, 10'u rastgele. Ekranda bu ayrım görünmüyor.

**Kapalı "Ayrıntılı denge raporu".**
- Uyarı: "26 kişinin bazı bilgileri eksik olduğu için “Deney” ya da “Kontrol” grubuna alınmadı." Rapor kapalıyken
  görünmüyor.
- Ekrandaki APA Not'u: "Gruplara alınmayan 26 kişi tabloya dahil değildir." (kucuk'ta 36).
- Hiçbir metin, kişilerin hangi bilgi yüzünden dışarıda kaldığını ya da listenin yüzde kaçı olduğunu söylemiyor.

**Excel.**
- Parametreler:
  - `n_toplam` 60, `n_uygun` 34;
  - uyarı tablosunda `{"kod":"EKSIK_NEDENIYLE_DISARIDA","sayi":26}`;
  - sütun başına eksik sayısı Excel'in hiçbir yerinde yok.
- APA Tablo Not'u: "… Gruplara alınmayan 26 kişi tabloya dahil değildir." (kucuk'ta 36; iki neden karışık).
- Atama: "Atanmama nedeni" sütunu iki nedeni ayırıyor: "Eksik veri" ve "Rastgele seçilmedi".

## 2. Veri: arayüzde ne var

- **Toplam dışarıda kalan sayısı arayüzde var.** Sonuçtaki `EKSIK_NEDENIYLE_DISARIDA` uyarısının `sayi` alanında
  geliyor.
- **Sütun başına eksik sayısı çekirdekte kesin olarak hesaplanıyor, ama arayüze gelmiyor**
  (`VariableEncoding.missing`, `encode/matrix.rs:336`).
  - "Gruplara alma" yönteminde bu sayı, dışarıda kalanlar arasında o bilgide eksik olanların sayısına tam eşittir.
  - WASM `finish` (`crates/wasm/src/ic.rs:145–164`) bu değeri sonuca koymuyor.
- **Arayüzde şemadan hesaplamak** (`ColumnSchema.missing`) çoğunlukla aynı sonucu verir, ama kuralın ikinci
  kopyası olur.
  - Sayı türündeki sütunda metin hücreleri de eksik sayıldığı için `sayi_olmayan_sayisi` de eklenmelidir.
  - Ondalık ayırıcı belirsizken eşitlik kanıtlanmadı.
- **Kişi başına "hangi sütun" arayüzde hesaplanamaz,** ama istenen satır için gerekmiyor.

## 3. Yerleşim seçenekleri

- **(a), önerilen: Sonuç kartında, "gruba alınmayan N" satırının hemen altında.**
  - Görünür alanda kalır; kullanıcı Excel'i indirmeden görür.
  - Dosyalar: `web/src/metinler-v031.ts` (metin ve "%35'i" eki), `web/src/model/sonuc.ts` (saf işlev: azalan sıra,
    en çok 5, "ve N bilgi daha"), `web/src/ekranlar/Sonuc.tsx`, testler.
- **(b) Görünür bir uyarı kutusu.** Uyarı metni zenginleşir ve kapalı raporun dışına taşınır. Aynı uyarı iki kez
  görünür. Sütun bilgisini uyarıya koymak çekirdeği ve altın dosyaları değiştirir.
- **(c) Durum kartının en üstü ya da başlığın altı.** Ancak hüküm metniyle birlikte düşünülürse.

**"gruba alınmayan N" ayrılmalı mı?** Öneri: üst satır kalsın, yeni satır eksik veriyi açıklasın. İsterseniz
yeni satırın sonuna "Öteki 10 kişi rastgele seçilmedi." eklenir; bu, Excel Atama'daki ifadeyle aynıdır.

## 4. Çekirdek ve altın etkisi

| Yol | crates/core | ts-rs tipleri | Excel | testdata/altin | crates/wasm |
|---|---|---|---|---|---|
| **W**: sütun sayıları WASM sonucuna (kesin) | hayır | hayır | hayır | hayır | **evet** (`types.rs`, `ic.rs`) |
| **U**: arayüzde şemadan (kuralın kopyası) | hayır | hayır | hayır | hayır | hayır |
| (b) uyarıya sütun alanı | **evet** | **evet** | **evet** | **evet** | — |
| APA Not'unda eksik ile rastgelenin ayrılması | **evet** | hayır | **evet** | **evet** | — |

- Önerilen (a) + W yolu çekirdeğe, tiplere, Excel'e ve altın dosyalara dokunmaz.
- Yalnız WASM sınırına bir alan girer; bu yüzden HTML'in baytları değişir.
- Kesin sayı tek yerde (çekirdekte) kalır.

## 5. Yüzde tabanı

- **Öneri: payda bütün satır sayısıdır** (`n_toplam`, örnekte 60).
- **Gerekçe:**
  - Eksik veriden önce başka bir uygunluk süzgeci yok.
  - Gruplar adımıyla tutarlı: 34 + 26 = 60.
  - Excel'deki `n_toplam` ile aynı.
- **Örnek:** "Eksik bilgi yüzünden 26 kişi (listenin %43'ü) gruplara alınmadı: Burs 24, Yaş 3. Bir kişi birden
  fazla bilgide eksik olabilir."
- **Uygulama notları:**
  - Yüzde tam sayıya yuvarlanır.
  - Oran 0 ile 0,5 arasındaysa "%1'den az" denebilir.
  - Ek sayıya göre değişir (%35'i, %43'ü, %50'si…). Bunun için küçük bir yardımcı işlev gerekir.

## Kılavuz notu

Satır eklenince Sonuç ekranı görüntüleri değişir. A aşamasındaki 6.2 notu geçerlidir. Görseller B aşamasında bu
satırla yeniden üretilir.
