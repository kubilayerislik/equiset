# v0.4.0 metin tablosu ve terim sözlüğü (Görev 12)

Kayıt: 27 Aralık 2026. Plan: `docs/superpowers/plans/2026-12-24-v040-ingilizce.md`, Görev 12. Spec:
`docs/superpowers/specs/2026-12-24-v040-ingilizce-design.md` (§2, §4.3, §4.5, §5.3, §9).

**Durum: kesin (proje sahibi, 27 Aralık 2026).** Proje sahibinin kesin metin dosyası (`v040-kesin-metinler.md`,
SHA-256 `1df53e8995d4eca44c8e5d2806e588ae051be660cc1e75eb8bafa9eb67c50502`; depoda değil) bu tablonun taslağına
(`0225c84`) uygulandı. Dosyada geçmeyen her satır taslağıyla kesinleşti: TR bugünkü metin, EN tablodaki taslak. Her
satır "Kesin (27 Aralık)" ya da "Kesin (28 Aralık)" (üç İngilizce metnin ABD yazımı, proje sahibi 28 Aralık). Tablodaki her TR metni koddakiyle harfiyen aynıdır (bölüm 10).

## Nasıl okunur

- **Anahtar.** `core:` çekirdeğin metin kümesi (`crates/core/src/metin/{tr,en}.rs`, `Metinler` yapısının alan yolu;
  örneğin `core:apa.karar_baslik` → `TR.apa.karar_baslik`). `web:` arayüzün metin kümesi
  (`web/src/metin/{tr,en}.ts`, nesnedeki yol; örneğin `web:dosya.baslik` → `tr.dosya.baslik`). `dis:` metin
  kümelerinin dışındaki metinler (bölüm 8); karşılaştırmaya girmez.
- **Yer.** Satırda ekran ya da dosyadaki yer; dosya yolları alt bölümün başındaki "Yer:" satırında.
- **TR (kesin, harfiyen).** Koddaki metnin kendisi:
  - sabit metin harfiyen;
  - TS kalıbı (işlev): her parametre yerine `{parametre adı}` yazılarak çağrılmış hâli; sayı biçimlemesi yer
    tutucuyu olduğu gibi bırakır. Dallı kalıplarda her dal `[dal] metin` olarak, `<br>` ile ayrılır.
    `sonuc.yuzde`, `sonuc.alfa*` ve `ortak.sayi` örnek değerle gösterilir (`[y = 35]` gibi);
  - Rust kalıbı (biçim işlevi): işlevin gövdesindeki dize sabitleri kaynaktaki sırayla, ` ‖ ` ile ayrılmış
    (`{x}` koddaki parametre ya da yerel değişkendir; `{x:.4}` Rust biçim belirtecidir);
  - TS listesi: öğeler ` ‖ ` ile ayrılır;
  - kalın parça `**…**`; baştaki ya da sondaki boşluk `␣`; tablodaki `\|` metindeki `|` işaretidir.
- **EN (kesin).** Koddaki İngilizce metin, aynı kuralla. EN kalıpları TR parametre adlarıyla çağrılmıştır.
  "EN tekil–çoğul" durumundaki satırlarda tablo çoğul biçimi gösterir (dallı olanlarda iki biçimi de); tekil biçim
  kalıbın içindedir.
- **Değişen yerler.** TR metnindeki yer tutucular.
- **Durum.** Her satır "Kesin (27 Aralık)", "Kesin (28 Aralık)" ya da "Kesin (30 Aralık)" (ayarlar düğmesi ve
  paneli, Görev 19c). Ekler: "TR = EN" (iki dilde aynı); "**donmuş ad**" (K7: yayımla
  donar, sonraki sürümlerde değişmez); "iç hata" (yalnızca yazılım hatasında görünür); **Kn**: ilgili karar.

## Sayım

| Bölüm | Satır |
|---|---|
| 1. Arayüz | 264 |
| 2. Hata ve yönlendirme | 130 |
| 3. Excel | 70 |
| 4. APA | 22 |
| 5. `ESIK_ULASILAMAZ` | 13 |
| 6. Varsayılan grup adları | 4 |
| 7. `docs/v040-istekler.md`'deki iki gözden geçirme notu | 2 |
| Toplam (kod anahtarı) | 505 (core 177, web 328) |
| 8. Metin kümelerinin dışındaki v0.3.1 metinleri (`dis:`) | 8 |

## 0. Kararlar (proje sahibi, 27 Aralık 2026)

Taslaktaki on bir karar maddesinin önerileri onaylandı; metinler ilgili satırlarda.

| | Konu | Karar | Bölüm |
|---|---|---|---|
| K1 | `ESIK_ULASILAMAZ` | Gösterge türüne göre R0, R1, R2, R3a, R3b; "0,05" önerisi yalnızca R3a'da | 5 |
| K2 | Başlığı boş sütunun adı "Sütun {harf}" | (a) Türkçe kalır | 8 |
| K3 | `PARAMETRELER_BIRDEN_COK` | "Yalnızca birini bırakıp öbürlerini silin…"; sayfa adları ayrı `sayfalar` alanında | 2 |
| K4 | Parametreler bulunamadı ayrıntısı | "Equiset ayar sayfası bulunamadı: …" (iki işaret de söylenir) | 2.5 |
| K5 | `COK_DUZEYLI` | (a) "… bu bilgiyi açmadan önce az kişili seçenekleri birleştirmeyi düşünün." | 1.10 |
| K6 | İngilizce varsayılan grup adları | "Treatment" / "Control"; Rust ve TS çifti tek testle bağlı | 6 |
| K7 | Donmuş adlar | (a) Görünen ad tanınan addır; liste aşağıda | aşağıda |
| K8 | `TEK_DEGER_BOS_ILETISI` | İstekler belgesindeki yön | 7 |
| K9 | `EKSIK_DOKUMU_RASTGELE` | İstekler belgesindeki yön | 7 |
| K10 | İngilizce terim tutarlılığı | "Exclude", "balance strictness", "license" (ABD yazımı), "category" (Excel ve Ayrıntı dahil) | 9 |
| K11 | Dosya adları ve "(atama)" eki | `equiset-result-…`, `-alpha-…`, `equiset-settings-….json`, `list`; " (assignment)" dile göre | 3.2, 8 |
| K12 | Görev 15 kararları (proje sahibi, 27 Aralık 2026) | (1) İngilizce ekranda denge raporu ve grafik sayıları İngilizce APA biçiminde: nokta ondalık ayırıcı, "33.3%", p başında sıfırsız (".457"), 1'i aşabilen değerler sıfırla ("0.250") — Görev 15a. (2) APA önizlemesinin başlığı metin kümesine girer: TR "APA tablosu", EN "APA table" — satırı uygulanınca 1. bölüme eklenir, durum "Kesin (27 Aralık)". (3) APA önizlemesi arayüzün diliyle açılır (EN "English", TR "Türkçe, virgül"); davranış, metin değil | 1, Görev 15/15a |

**Genel İngilizce kuralları** (proje sahibi, 27 Aralık 2026):
- Arayüz öğelerinin adları İngilizcede “…” içinde yazılır, «…» içinde değil (Türkçe «…» kullanmaya devam eder). Veri
  değerleri de “…” içindedir.
- "(rows {satirlar})" biçimli bütün kalıplarda (`uyari.kimlikOrnegi`, `uyari.hataliHucre`,
  `uyari.sayiOlmayanSatirlar`) tek satırda "row", birden çokta "rows". Kalıplar satır sayısını ayrı bir parametre
  olarak alır; `bilgiler.sablonDuzeyYok` de seçenek sayısını alır ("category"/"categories").
- Grup adı cümle içinde "the {grup} group" biçimindedir (`sonuc.fark*`, `grafik.yon`, `uyari.eksikNedeniyleDisarida`).

**K7: yayımla donan İngilizce adlar.** Görünen ad tanınan addır; bu adlar sonraki sürümlerde değişmez
(`crates/core/tests/metin.rs`, `donmus_adlar_degismedi`; Görev 19'un yayım listesinde "donmuş adlar değişmedi"
denetimi).
- Atamayı etkileyenler (sürüm 3 dosyalarının yeniden üretimi; `metin::TANINAN`): Missing · Other · TRUE · FALSE.
- Okuyucunun tanıdıkları (v0.5.0 analizi): Not assigned · Missing data · Left out at random · All participants ·
  Small categories · Small categories + {etiket} · Missing: {baslik}; Atama başlıkları Row number · Group · Stratum ·
  Reason not assigned; çakışma eki " (assignment)" / " (assignment {n})".

**İki ileti kararı (proje sahibi, 27 Aralık 2026; plan Görev 12b).** İki yeni cümle "Kesin (27 Aralık)":
- `AZAMI_CEKIM_ASILDI`: hatayı üreten çalışmanın hassasiyeti zaten 0,05 ise ileti "0,05 yapın" önerisi olmadan
  `hata.azamiCekim05` / `hata.azami_cekim_05` biçimini alır (bölüm 2.3). Öteki hassasiyetlerde metin bugünkü gibi
  kalır (`hata.metinler.AZAMI_CEKIM_ASILDI`). Hassasiyet hatayla birlikte saklanır (`model/durum.ts`,
  `calismaHata`); hatadan sonra hassasiyeti değiştirmek iletiyi değiştirmez.
- `ESIK_ULASILAMAZ`: denetim ilk engelleyen bilgide durmaz; engelleyen başka bilgiler de varsa iletinin sonuna liste
  cümlesi (`hata.esikDiger` / `hata.esik_diger`) eklenir (bölüm 5).

## 1. Arayüz

`bilgiler.tekDegerBos` ve `sonuc.eksikDokumuRastgele` bölüm 7'de, `grup.*` bölüm 6'da.

### 1.1 `ortak`

Yer: ortak (birçok ekran).

| Anahtar | Yer | TR (kesin, harfiyen) | EN (kesin) | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `web:ortak.iptal` | ortak | İptal | Cancel | — | Kesin (27 Aralık) |
| `web:ortak.vazgec` | ortak | Vazgeç | Cancel | — | Kesin (27 Aralık) |
| `web:ortak.geri` | ortak | Geri | Back | — | Kesin (27 Aralık) |
| `web:ortak.devam` | ortak | Devam | Continue | — | Kesin (27 Aralık) |
| `web:ortak.saniye` | ortak | {n} sn | {n} s | `{n}` | Kesin (27 Aralık) |
| `web:ortak.sayi` | ortak | [n = 1234.5] 1.234,5 | [n = 1234.5] 1,234.5 | — | Kesin (27 Aralık) |

### 1.2 `kabuk`

Yer: üst çubuk · App.tsx, ui/Ayarlar.tsx (ayarlar düğmesi ve paneli; Görev 19c, proje sahibi 30 Aralık 2026). Dil
adları ("Türkçe", "English") metin kümesinde değil, dil tablosundadır (`web/src/metin/dil.ts`, `DILLER`): her dil
kendi dilinde yazılır.

| Anahtar | Yer | TR (kesin, harfiyen) | EN (kesin) | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `web:kabuk.adimAdlari` | üst çubuk | Dosya ‖ Bilgiler ‖ Gruplar ‖ Oluşturuluyor ‖ Sonuç | File ‖ Variables ‖ Groups ‖ Creating ‖ Result | — | Kesin (27 Aralık) |
| `web:kabuk.adim` | üst çubuk | Adım {n} / {toplam} | Step {n} of {toplam} | `{n}`, `{toplam}` | Kesin (27 Aralık) |
| `web:kabuk.temaVeDil` | üst çubuk: çark düğmesi (erişilebilir ad ve title; "Ayarlar" çalışma ayarlarıyla karışmasın diye) | Tema ve dil | Theme and language | — | Kesin (30 Aralık) |
| `web:kabuk.tema` | ayarlar paneli | Tema | Theme | — | Kesin (30 Aralık) |
| `web:kabuk.acik` | ayarlar paneli: tema | Açık | Light | — | Kesin (30 Aralık) |
| `web:kabuk.koyu` | ayarlar paneli: tema | Koyu | Dark | — | Kesin (30 Aralık) |
| `web:kabuk.dil` | ayarlar paneli: dil listesi | Dil | Language | — | Kesin (30 Aralık) |

### 1.3 `lisanslar`

Yer: Lisanslar penceresi.

| Anahtar | Yer | TR (kesin, harfiyen) | EN (kesin) | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `web:lisanslar.baglanti` | Lisanslar | Lisanslar | Licenses | — | Kesin (27 Aralık) |
| `web:lisanslar.baslik` | Lisanslar | Üçüncü taraf lisansları | Third-party licenses | — | Kesin (27 Aralık) |
| `web:lisanslar.aciklama` | Lisanslar | Equiset’in içinde yer alan üçüncü taraf yazılımların telif bildirimleri ve lisans metinleri. Lisans metinleri özgün dilindedir. | Copyright notices and license texts of the third-party software included in Equiset. License texts are in their original language. | — | Kesin (27 Aralık) |
| `web:lisanslar.bolge` | Lisanslar | Lisans metinleri | License texts | — | Kesin (27 Aralık) |
| `web:lisanslar.kapat` | Lisanslar | Kapat | Close | — | Kesin (27 Aralık) |

### 1.4 `dosya`

Yer: Dosya · ekranlar/Dosya.tsx.

| Anahtar | Yer | TR (kesin, harfiyen) | EN (kesin) | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `web:dosya.baslik` | Dosya | Katılımcı listenizi seçin | Choose your participant list | — | Kesin (27 Aralık) |
| `web:dosya.altBaslik` | Dosya | Excel dosyası (xlsx, xls, xlsb, ods). | Excel file (xlsx, xls, xlsb, ods). | — | Kesin (27 Aralık) |
| `web:dosya.okunuyor` | Dosya | Dosya okunuyor… | Reading the file… | — | Kesin (27 Aralık) |
| `web:dosya.okunuyorEtiketi` | Dosya | Dosya okunuyor | Reading the file | — | Kesin (27 Aralık) |
| `web:dosya.ozet` | Dosya | {kisi} kişi · {bilgi} bilgi | {kisi} people · {bilgi} variables | `{kisi}`, `{bilgi}` | Kesin (27 Aralık) · EN tekil–çoğul |
| `web:dosya.sayfa` | Dosya | Sayfa: {ad} | Sheet: {ad} | `{ad}` | Kesin (27 Aralık) |
| `web:dosya.sayfaDegistir` | Dosya | Sayfa değiştir | Change sheet | — | Kesin (27 Aralık) |
| `web:dosya.degistir` | Dosya | değiştir | change | — | Kesin (27 Aralık) |
| `web:dosya.sayfaSecimi` | Dosya | Sayfa | Sheet | — | Kesin (27 Aralık) |
| `web:dosya.baslikSatiri` | Dosya | Başlık satırı: {n} | Header row: {n} | `{n}` | Kesin (27 Aralık) |
| `web:dosya.baslikSatiriDegistir` | Dosya | Başlık satırı değiştir | Change header row | — | Kesin (27 Aralık) |
| `web:dosya.baslikSatiriGirdisi` | Dosya | Başlık satırı | Header row | — | Kesin (27 Aralık) |
| `web:dosya.baskaDosya` | Dosya | Başka dosya | Another file | — | Kesin (27 Aralık) |
| `web:dosya.birak` | Dosya | Dosyayı buraya bırakın | Drop the file here | — | Kesin (27 Aralık) |
| `web:dosya.birakAlt` | Dosya | ya da tıklayıp seçin | or click to choose | — | Kesin (27 Aralık) |
| `web:dosya.yerelKalir` | Dosya | Dosya bilgisayarınızdan çıkmaz. | The file does not leave your computer. | — | Kesin (27 Aralık) |
| `web:dosya.sablonKullanilacak` | Dosya | ✓ Önceki çalışmanın ayarları kullanılacak ({ad}). | ✓ Settings from a previous study will be used ({ad}). | `{ad}` | Kesin (27 Aralık) |
| `web:dosya.sablonKullan` | Dosya | Önceki bir çalışmanın ayarlarını kullan | Use settings from a previous study | — | Kesin (27 Aralık) |

### 1.5 `ornek`

Yer: Dosya, örnek kart · ui/OrnekKarti.tsx.

| Anahtar | Yer | TR (kesin, harfiyen) | EN (kesin) | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `web:ornek.baslik` | Dosya | Dosyanız şöyle görünmeli | Your file should look like this | — | Kesin (27 Aralık) |
| `web:ornek.devami` | Dosya | … | … | — | Kesin (27 Aralık) · TR = EN |
| `web:ornek.kurallar` | Dosya | İlk satırda başlıklar ‖ Her satırda bir kişi ‖ Her sütunda bir bilgi | Headers in the first row ‖ One person per row ‖ One variable per column | — | Kesin (27 Aralık) |
| `web:ornek.indir` | Dosya | Örnek dosyayı indir | Download the sample file | — | Kesin (27 Aralık) |

### 1.6 `gruplar`

Yer: Gruplar · ekranlar/Gruplar.tsx.

| Anahtar | Yer | TR (kesin, harfiyen) | EN (kesin) | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `web:gruplar.baslik` | Gruplar | Gruplar | Groups | — | Kesin (27 Aralık) |
| `web:gruplar.kisiHesaplaniyor` | Gruplar | Kişi sayısı hesaplanıyor… | Counting people… | — | Kesin (27 Aralık) |
| `web:gruplar.kisiHesaplanamadi` | Gruplar | Kişi sayısı hesaplanamadı. | The number of people could not be counted. | — | Kesin (27 Aralık) |
| `web:gruplar.kisiSayisi` | Gruplar | [eksik yok] {kalan} kişi gruplara ayrılabilir.<br>[eksik var] {kalan} kişi gruplara ayrılabilir. (Bilgisi eksik {eksik} kişi gruplara alınmayacak.) | [eksik yok] {kalan} people can be assigned to groups.<br>[eksik var] {kalan} people can be assigned to groups. ({eksik} people with missing information will not be assigned.) | `{kalan}`, `{eksik}` | Kesin (27 Aralık) · EN tekil–çoğul |
| `web:gruplar.kalanKisi` | Gruplar | {n} kişi hiçbir gruba alınmayacak (kim olacağı rastgele belirlenir). | {n} people will not be assigned to any group (chosen at random). | `{n}` | Kesin (27 Aralık) · EN tekil–çoğul |
| `web:gruplar.herkesAlinacak` | Gruplar | Herkes bir gruba alınacak. | Everyone will be assigned to a group. | — | Kesin (27 Aralık) |
| `web:gruplar.hazirlaniyor` | Gruplar | Hazırlanıyor… | Preparing… | — | Kesin (27 Aralık) |
| `web:gruplar.grupAdiEtiketi` | Gruplar | [sira = 0] Birinci grubun adı<br>[sira = 1] İkinci grubun adı | [sira = 0] Name of the first group<br>[sira = 1] Name of the second group | — | Kesin (27 Aralık) |
| `web:gruplar.grupSayisiEtiketi` | Gruplar | [sira = 0] Birinci grubun kişi sayısı<br>[sira = 1] İkinci grubun kişi sayısı | [sira = 0] Number of people in the first group<br>[sira = 1] Number of people in the second group | — | Kesin (27 Aralık) |
| `web:gruplar.esitBol` | Gruplar | Eşit böl | Split equally | — | Kesin (27 Aralık) |
| `web:gruplar.gelismis` | Gruplar | Gelişmiş | Advanced | — | Kesin (27 Aralık) |
| `web:gruplar.hassasiyetBasligi` | Gruplar | Denge hassasiyeti (pₐ) | Balance strictness (pₐ) | — | Kesin (27 Aralık) |
| `web:gruplar.hassasiyetEtiketi` | Gruplar | Denge hassasiyeti | Balance strictness | — | Kesin (27 Aralık) |
| `web:gruplar.hassasiyetler['0.05'].ad` | Gruplar | 0,05 | 0.05 | — | Kesin (27 Aralık) |
| `web:gruplar.hassasiyetler['0.05'].aciklama` | Gruplar | Rastgele atamaların en dengeli %5'i kadar dengeli bir atama aranır. | Looks for an assignment as balanced as the most balanced 5% of random assignments. | — | Kesin (27 Aralık) |
| `web:gruplar.hassasiyetler['0.01'].ad` | Gruplar | 0,01 | 0.01 | — | Kesin (27 Aralık) |
| `web:gruplar.hassasiyetler['0.01'].aciklama` | Gruplar | Rastgele atamaların en dengeli %1'i kadar dengeli bir atama aranır. | Looks for an assignment as balanced as the most balanced 1% of random assignments. | — | Kesin (27 Aralık) |
| `web:gruplar.hassasiyetler['0.001'].ad` | Gruplar | 0,001 | 0.001 | — | Kesin (27 Aralık) |
| `web:gruplar.hassasiyetler['0.001'].aciklama` | Gruplar | Rastgele atamaların en dengeli %0,1'i kadar dengeli bir atama aranır. | Looks for an assignment as balanced as the most balanced 0.1% of random assignments. | — | Kesin (27 Aralık) |
| `web:gruplar.eksikBasligi` | Gruplar | Bilgisi eksik kişiler | People with missing information | — | Kesin (27 Aralık) |
| `web:gruplar.eksikYontemleri.mean_indicator.ad` | Gruplar | Gruplara al | Include | — | Kesin (27 Aralık) |
| `web:gruplar.eksikYontemleri.mean_indicator.aciklama` | Gruplar | Eksik sayılar ortalamayla tamamlanır; eksik seçenekler “Eksik” olarak ayrı tutulur. Herkes gruplara alınabilir. | Missing numbers are filled in with the mean; missing values in categorical variables form a separate “Missing” category. Everyone can be assigned to a group. | — | Kesin (27 Aralık) |
| `web:gruplar.eksikYontemleri.exclude_rows.ad` | Gruplar | Gruplara alma | Exclude | — | Kesin (27 Aralık) |
| `web:gruplar.eksikYontemleri.exclude_rows.aciklama` | Gruplar | Bilgisi eksik kişiler gruplara alınmaz; Excel'de “Atanmadı” olarak işaretlenir. | People with missing information are not assigned to groups; they are marked “Not assigned” in Excel. | — | Kesin (27 Aralık) |
| `web:gruplar.tohumBasligi` | Gruplar | Başlangıç sayısı | Seed | — | Kesin (27 Aralık) |
| `web:gruplar.kopyala` | Gruplar | Kopyala | Copy | — | Kesin (27 Aralık) |
| `web:gruplar.yeniSayi` | Gruplar | Yeni sayı | New seed | — | Kesin (27 Aralık) |
| `web:gruplar.kopyalandi` | Gruplar | Kopyalandı. | Copied. | — | Kesin (27 Aralık) |
| `web:gruplar.tohumAciklamasi` | Gruplar | Aynı dosya, aynı ayarlar ve aynı sayı her zaman aynı grupları verir. Bu sayı Excel dosyasına yazılır. | The same file, the same settings and the same seed always give the same groups. The seed is written to the Excel file. | — | Kesin (27 Aralık) |
| `web:gruplar.sablonKaydet` | Gruplar | Ayarları şablon olarak kaydet | Save settings as a template | — | Kesin (27 Aralık) |
| `web:gruplar.olustur` | Gruplar | Grupları oluştur | Create groups | — | Kesin (27 Aralık) |

### 1.7 `olusturuluyor`

Yer: Oluşturuluyor · ekranlar/Olusturuluyor.tsx.

| Anahtar | Yer | TR (kesin, harfiyen) | EN (kesin) | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `web:olusturuluyor.hazirlaniyor` | Oluşturuluyor | Dosya hazırlanıyor… | Preparing the file… | — | Kesin (27 Aralık) |
| `web:olusturuluyor.olusturuluyor` | Oluşturuluyor | Dengeli gruplar oluşturuluyor… | Creating balanced groups… | — | Kesin (27 Aralık) |
| `web:olusturuluyor.ayrintilar` | Oluşturuluyor | Ayrıntılar | Details | — | Kesin (27 Aralık) |
| `web:olusturuluyor.denemeler` | Oluşturuluyor | {n} deneme yapıldı · en iyi değer {enIyi} | {n} attempts made · best value {enIyi} | `{n}`, `{enIyi}` | Kesin (27 Aralık) · EN tekil–çoğul |

### 1.8 `bilgiler`

Yer: Bilgiler · ekranlar/Bilgiler.tsx.

| Anahtar | Yer | TR (kesin, harfiyen) | EN (kesin) | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `web:bilgiler.baslik` | Bilgiler | Hangi bilgiler dengelensin? | Which variables should be balanced? | — | Kesin (27 Aralık) |
| `web:bilgiler.altSatir` | Bilgiler | Açık bilgiler iki grupta benzer olacak şekilde dağıtılır. Kapalı bilgiler gruplar oluşturulurken kullanılmaz; “APA tablosunda göster” işaretliyse tabloda yine yer alır. | Variables that are on are distributed so that the two groups are similar. Variables that are off are not used when forming the groups; if “Show in APA table” is ticked, they still appear in the table. | — | Kesin (27 Aralık) |
| `web:bilgiler.turYardimi` | Bilgiler | “türü değiştir”, bilginin sayı mı seçenek mi sayılacağını belirler: Sayıda iki grubun ortalaması, seçenekte her seçeneğin oranı karşılaştırılır. Puan ve yaş gibi miktarlar sayı; okul ya da il kodu gibi adlar seçenek olmalıdır. | “change type” decides whether a variable counts as a number or as categories: for a number the two groups’ means are compared, for categories the share of each category. Amounts such as scores and ages should be numbers; names such as school or province codes should be categories. | — | Kesin (27 Aralık) |
| `web:bilgiler.anahtarDurumu` | Bilgiler | [açık] dengelenir<br>[kapalı] dengelenmez | [açık] balanced<br>[kapalı] not balanced | — | Kesin (27 Aralık) |
| `web:bilgiler.esitDagitEtiketi` | Bilgiler | Her seçeneği gruplara orantılı dağıt | Distribute each category proportionally between the groups | — | Kesin (27 Aralık) |
| `web:bilgiler.esitDagitYardimi` | Bilgiler | İşaretlenirse bu bilginin her seçeneğindeki kişiler iki gruba, grup büyüklükleriyle orantılı dağıtılır (gruplar eşitse eşit sayıda; tam bölünmüyorsa bir kişi fark olabilir). İşaretlenmezse bilgi yine dengelenir, ama oranlar arasında küçük farklar kalabilir. | If ticked, the people in each category of this variable are distributed between the two groups in proportion to the group sizes (equally if the groups are equal; if it does not divide exactly, there may be a difference of one person). If not ticked, the variable is still balanced, but small differences between the shares may remain. | — | Kesin (27 Aralık) |
| `web:bilgiler.tumuDurumu` | Bilgiler | Açık: {acik} / {toplam} | On: {acik} of {toplam} | `{acik}`, `{toplam}` | Kesin (27 Aralık) |
| `web:bilgiler.tumunuAcKapa` | Bilgiler | Tüm bilgileri aç ya da kapat | Turn all variables on or off | — | Kesin (27 Aralık) |
| `web:bilgiler.kullanilamazTuru` | Bilgiler | kullanılamaz | unusable | — | Kesin (27 Aralık) |
| `web:bilgiler.secenekSayisi` | Bilgiler | {n} seçenek | {n} categories | `{n}` | Kesin (27 Aralık) · EN tekil–çoğul |
| `web:bilgiler.sayi` | Bilgiler | Sayı | Number | — | Kesin (27 Aralık) |
| `web:bilgiler.turuDegistir` | Bilgiler | türü değiştir | change type | — | Kesin (27 Aralık) |
| `web:bilgiler.turuDegistirEtiketi` | Bilgiler | türü değiştir: {baslik} | change type: {baslik} | `{baslik}` | Kesin (27 Aralık) |
| `web:bilgiler.onayla` | Bilgiler | Onayla | Confirm | — | Kesin (27 Aralık) |
| `web:bilgiler.onaylaEtiketi` | Bilgiler | Onayla: {baslik} | Confirm: {baslik} | `{baslik}` | Kesin (27 Aralık) |
| `web:bilgiler.dengelensinEtiketi` | Bilgiler | {baslik} dengelensin | Balance {baslik} | `{baslik}` | Kesin (27 Aralık) |
| `web:bilgiler.kimlikBenzeriNedeni` | Bilgiler | Bu sütundaki her değer yalnızca bir kişide geçiyor; tabloda gösterilirse kişiler tanınabilir. Bu yüzden kapalı başladı. | Every value in this column belongs to only one person; showing it in the table could identify people, so it starts turned off. | — | Kesin (27 Aralık) |
| `web:bilgiler.apaGosterEtiketi` | Bilgiler | APA tablosunda göster | Show in APA table | — | Kesin (27 Aralık) |
| `web:bilgiler.cokSecenekBilgisi` | Bilgiler | “{sutun}” {n} farklı seçenek içeriyor. Bu kadar çok seçenek, öteki bilgilerin dengesini zayıflatabilir; az kişili seçenekleri birleştirmeyi düşünün. | “{sutun}” has {n} different categories. So many categories can weaken the balance of the other variables; consider merging small categories. | `{sutun}`, `{n}` | Kesin (27 Aralık) · **K5** |
| `web:bilgiler.sabitSutunAciklamasi` | Bilgiler | Herkeste aynı değer. | Same value for everyone. | — | Kesin (27 Aralık) |
| `web:bilgiler.bosSutunAciklamasi` | Bilgiler | Hiç değer yok; dengelemeye katılamaz. | No values; cannot be balanced. | — | Kesin (27 Aralık) |
| `web:bilgiler.kapaliCeliski` | Bilgiler | “{sutun}” sütununda bazı sayılar ondalık için nokta, bazıları virgül kullanıyor. Bu bilgi dengelenmiyor; APA tablosunda yer alması için ondalık ayırıcıyı seçin. Seçime uymayan sayılar boş sayılır. | In the “{sutun}” column some numbers use a point and others a comma as the decimal separator. This variable is not balanced; choose the decimal separator for it to appear in the APA table. Numbers that do not fit the choice count as empty. | `{sutun}` | Kesin (27 Aralık) |
| `web:bilgiler.rozetYeni` | Bilgiler | Yeni | New | — | Kesin (27 Aralık) |
| `web:bilgiler.rozetGozden` | Bilgiler | Gözden geçirin | Review | — | Kesin (27 Aralık) |
| `web:bilgiler.ondalikSorusu` | Bilgiler | {sutun} sütununda {ornek} yazıyor. Bu {binlik} {binlikEk}, yoksa {ondalik} {ondalikEk}? | The {sutun} column contains {ornek}. Is this {binlik} or {ondalik}? | `{sutun}`, `{ornek}`, `{binlik}`, `{binlikEk}`, `{ondalik}`, `{ondalikEk}` | Kesin (27 Aralık) |
| `web:bilgiler.ondalikGenel` | Bilgiler | [örnekli] {sutun} sütununda {ornek} yazıyor. Ondalık ayırıcı hangisi?<br>[örneksiz] {sutun} sütunundaki sayılarda ondalık ayırıcı hangisi? | [örnekli] The {sutun} column contains {ornek}. Which is the decimal separator?<br>[örneksiz] Which is the decimal separator for the numbers in the {sutun} column? | `{sutun}`, `{ornek}` | Kesin (27 Aralık) |
| `web:bilgiler.nokta` | Bilgiler | Nokta | Point | — | Kesin (27 Aralık) |
| `web:bilgiler.virgul` | Bilgiler | Virgül | Comma | — | Kesin (27 Aralık) |
| `web:bilgiler.ayiriciGrubu` | Bilgiler | {baslik} ondalık ayırıcı | {baslik} decimal separator | `{baslik}` | Kesin (27 Aralık) |
| `web:bilgiler.digerOnerisi` | Bilgiler | [hedefli] Az görülen {n} seçenek ({duzeyler}) “{hedef}” adıyla birlikte ele alınacak.<br>[hedefsiz] Az görülen {n} seçenek ({duzeyler}) ayrı tutulacak. | [hedefli] {n} rare categories ({duzeyler}) will be treated together as “{hedef}”.<br>[hedefsiz] {n} rare categories ({duzeyler}) will be kept separate. | `{n}`, `{duzeyler}`, `{hedef}` | Kesin (27 Aralık) · EN tekil–çoğul |
| `web:bilgiler.ayriTut` | Bilgiler | Ayrı tut | Keep separate | — | Kesin (27 Aralık) |
| `web:bilgiler.birlestir` | Bilgiler | Birleştir | Merge | — | Kesin (27 Aralık) |
| `web:bilgiler.sablonUygulandi` | Bilgiler | Önceki ayarlar uygulandı. | Previous settings applied. | — | Kesin (27 Aralık) |
| `web:bilgiler.sablonYeni` | Bilgiler | Bu dosyada **{yeni} yeni bilgi** var; gözden geçirip onaylayın. | This file has **{yeni} new variables**; review and confirm. | `{yeni}` | Kesin (27 Aralık) · EN tekil–çoğul |
| `web:bilgiler.sablonGozden` | Bilgiler | **{gozden} bilgiyi** gözden geçirip onaylayın. | Review and confirm **{gozden} variables**. | `{gozden}` | Kesin (27 Aralık) · EN tekil–çoğul |
| `web:bilgiler.sablonYeniVeGozden` | Bilgiler | Bu dosyada **{yeni} yeni bilgi** var ve **{gozden} bilgi** gözden geçirilmeli; onaylayın. | This file has **{yeni} new variables** and **{gozden} variables** to review; confirm them. | `{yeni}`, `{gozden}` | Kesin (27 Aralık) · EN tekil–çoğul |
| `web:bilgiler.sablonDosyadaYok` | Bilgiler | ␣{liste} bu dosyada yok, atlandı. | ␣Not in this file and skipped: {liste}. | `{liste}` | Kesin (27 Aralık) |
| `web:bilgiler.sablonDuzeyYok` | Bilgiler | [tek seçenek] ␣{sutun}: {liste} bu dosyada yok.<br>[çok seçenek] ␣{sutun}: {liste} bu dosyada yok. | [tek seçenek] ␣{sutun}: category not in this file: {liste}.<br>[çok seçenek] ␣{sutun}: categories not in this file: {liste}. | `{sutun}`, `{liste}` | Kesin (27 Aralık) · EN tekil–çoğul |
| `web:bilgiler.kimlikSorusu` | Bilgiler | Kişileri tanıtan sütun hangisi: “{sablondaki}” {sablondakiEk}, “{yeni}” {yeniEk}? | Which column identifies the participants: “{sablondaki}” or “{yeni}”? | `{sablondaki}`, `{sablondakiEk}`, `{yeni}`, `{yeniEk}` | Kesin (27 Aralık) |
| `web:bilgiler.kimlikEtiketi` | Bilgiler | Kişileri tanıtan sütun: | Column identifying participants: | — | Kesin (27 Aralık) |
| `web:bilgiler.kimlikDegistirEtiketi` | Bilgiler | Kişileri tanıtan sütunu değiştir | Change the column identifying participants | — | Kesin (27 Aralık) |
| `web:bilgiler.degistir` | Bilgiler | değiştir | change | — | Kesin (27 Aralık) |
| `web:bilgiler.kimlikYok` | Bilgiler | Kişileri tanıtan bir sütun bulunamadı; kişiler Excel satır numarasıyla tanınacak. | No column identifying participants was found; participants will be identified by their Excel row number. | — | Kesin (27 Aralık) |
| `web:bilgiler.kimlikSecEtiketi` | Bilgiler | Kişileri tanıtan sütunu seç | Choose the column identifying participants | — | Kesin (27 Aralık) |
| `web:bilgiler.sec` | Bilgiler | seç | choose | — | Kesin (27 Aralık) |
| `web:bilgiler.kimlikSecimi` | Bilgiler | Kişileri tanıtan sütun | Column identifying participants | — | Kesin (27 Aralık) |
| `web:bilgiler.kimlikYokSecenegi` | Bilgiler | Yok (Excel satır numarası) | None (Excel row number) | — | Kesin (27 Aralık) |

### 1.9 `denetim`

Yer: Bilgiler/Gruplar denetimi · model/durum.ts.

| Anahtar | Yer | TR (kesin, harfiyen) | EN (kesin) | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `web:denetim.onceDosya` | Bilgiler, Gruplar | Önce bir dosya seçin. | Choose a file first. | — | Kesin (27 Aralık) |
| `web:denetim.eslestiriliyor` | Bilgiler, Gruplar | Ayarlar eşleştiriliyor… | Matching the settings… | — | Kesin (27 Aralık) |
| `web:denetim.belirsizSecim` | Bilgiler, Gruplar | {baslik} sütunu için bir seçim yapın. | Make a choice for the {baslik} column. | `{baslik}` | Kesin (27 Aralık) |
| `web:denetim.celiskiOkunamiyor` | Bilgiler, Gruplar | {baslik} sütunundaki sayılar okunamıyor; bu bilgiyi kapatın ya da dosyayı düzeltin. | The numbers in the {baslik} column cannot be read; turn this variable off or fix the file. | `{baslik}` | Kesin (27 Aralık) |
| `web:denetim.gozdenOnayla` | Bilgiler, Gruplar | {n} bilgiyi gözden geçirip onaylayın. | Review and confirm {n} variables. | `{n}` | Kesin (27 Aralık) · EN tekil–çoğul |
| `web:denetim.yeniOnayla` | Bilgiler, Gruplar | Yeni {n} bilgiyi onaylayın. | Confirm {n} new variables. | `{n}` | Kesin (27 Aralık) · EN tekil–çoğul |
| `web:denetim.kimlikSecin` | Bilgiler, Gruplar | Kişileri tanıtan sütunu seçin. | Choose the column identifying participants. | — | Kesin (27 Aralık) |
| `web:denetim.enAzBir` | Bilgiler, Gruplar | En az bir bilgi seçin. | Choose at least one variable. | — | Kesin (27 Aralık) |
| `web:denetim.adBos` | Bilgiler, Gruplar | Grup adı boş olamaz. | A group name cannot be empty. | — | Kesin (27 Aralık) |
| `web:denetim.adYasak` | Bilgiler, Gruplar | Grup adı “{ad}” olamaz. | A group name cannot be “{ad}”. | `{ad}` | Kesin (27 Aralık) |
| `web:denetim.adlarAyni` | Bilgiler, Gruplar | İki grubun adı aynı olamaz. | The two groups cannot have the same name. | — | Kesin (27 Aralık) |
| `web:denetim.adUzun` | Bilgiler, Gruplar | Grup adı en çok {sinir} karakter olabilir. | A group name can be at most {sinir} characters. | `{sinir}` | Kesin (27 Aralık) |
| `web:denetim.sayiAz` | Bilgiler, Gruplar | Her grupta en az 2 kişi olmalı. | Each group needs at least 2 people. | — | Kesin (27 Aralık) |
| `web:denetim.sayiToplam` | Bilgiler, Gruplar | Toplam {kalan} kişiyi geçemez. | The total cannot exceed {kalan} people. | `{kalan}` | Kesin (27 Aralık) · EN tekil–çoğul |
| `web:denetim.tohumGecersiz` | Bilgiler, Gruplar | Başlangıç sayısı geçersiz. | The seed is invalid. | — | Kesin (27 Aralık) |

### 1.10 `uyari`

Yer: uyarılar (Bilgiler, Sonuç) · hatalar.ts, model/sonuc.ts.

| Anahtar | Yer | TR (kesin, harfiyen) | EN (kesin) | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `web:uyari.ve` | Bilgiler, Sonuç | ␣ve␣ | ␣and␣ | — | Kesin (27 Aralık) |
| `web:uyari.tirnak` | Bilgiler, Sonuç | “{s}” | “{s}” | `{s}` | Kesin (27 Aralık) · TR = EN |
| `web:uyari.satirKalan` | Bilgiler, Sonuç | {ilk} ve {kalan} satır daha | {ilk} and {kalan} more rows | `{ilk}`, `{kalan}` | Kesin (27 Aralık) · EN tekil–çoğul |
| `web:uyari.listeKalan` | Bilgiler, Sonuç | {ilk} ve {kalan} tane daha | {ilk} and {kalan} more | `{ilk}`, `{kalan}` | Kesin (27 Aralık) |
| `web:uyari.kimlikOrnegi` | Bilgiler, Sonuç | [tek satır] “{deger}” (satır {satirlar})<br>[çok satır] “{deger}” (satır {satirlar}) | [tek satır] “{deger}” (row {satirlar})<br>[çok satır] “{deger}” (rows {satirlar}) | `{deger}`, `{satirlar}` | Kesin (27 Aralık) · EN tekil–çoğul |
| `web:uyari.yinelenenKimlik` | Bilgiler, Sonuç | [kalan = 0] “{sutun}” sütununda aynı kimlik birden çok kez geçiyor: {ornekler}. Kimlikleri düzeltip dosyayı yeniden seçin.<br>[kalan > 0] “{sutun}” sütununda aynı kimlik birden çok kez geçiyor: {ornekler} ve {kalan} değer daha. Kimlikleri düzeltip dosyayı yeniden seçin. | [kalan = 0] The same ID appears more than once in the “{sutun}” column: {ornekler}. Fix the IDs and choose the file again.<br>[kalan > 0] The same ID appears more than once in the “{sutun}” column: {ornekler} and {kalan} more values. Fix the IDs and choose the file again. | `{sutun}`, `{ornekler}`, `{kalan}` | Kesin (27 Aralık) · EN tekil–çoğul |
| `web:uyari.sabitSutun` | Bilgiler, Sonuç | “{sutun}” sütununda herkeste aynı değer var; bu sütun dengelemeye bir şey katmaz. | Everyone has the same value in the “{sutun}” column; this column adds nothing to the balancing. | `{sutun}` | Kesin (27 Aralık) |
| `web:uyari.bosSutun` | Bilgiler, Sonuç | “{sutun}” sütununda hiç değer yok. | The “{sutun}” column has no values. | `{sutun}` | Kesin (27 Aralık) |
| `web:uyari.cokDuzeyli` | Bilgiler, Sonuç | “{sutun}” sütununda {n} farklı seçenek var. Bu kadar çok seçenek öteki bilgilerin dengesini zayıflatabilir; bu bilgiyi açmadan önce az kişili seçenekleri birleştirmeyi düşünün. | The “{sutun}” column has {n} different categories. So many categories can weaken the balance of the other variables; consider merging small categories before turning this variable on. | `{sutun}`, `{n}` | Kesin (27 Aralık) · **K5** |
| `web:uyari.nadirDuzey` | Bilgiler, Sonuç | “{sutun}” sütununda çok az kişide görülen seçenekler var: {liste}. Bunları birleştirmeyi düşünün. | The “{sutun}” column has categories that very few people have: {liste}. Consider merging them. | `{sutun}`, `{liste}` | Kesin (27 Aralık) |
| `web:uyari.birlesikHucre` | Bilgiler, Sonuç | [n = 1] Dosyada bir birleştirilmiş alan var. Birleştirilen alandaki değer, alanın kapsadığı bütün hücrelere yazıldı. Bu doğru değilse birleştirmeyi Excel'de kaldırıp her satıra kendi değerini yazın.<br>[n > 1] Dosyada {n} birleştirilmiş alan var. Birleştirilen alandaki değer, alanın kapsadığı bütün hücrelere yazıldı. Bu doğru değilse birleştirmeyi Excel'de kaldırıp her satıra kendi değerini yazın. | [n = 1] The file has one merged area. The value of a merged area was written into every cell it covers. If this is not right, unmerge the cells in Excel and write each row’s own value.<br>[n > 1] The file has {n} merged areas. The value of a merged area was written into every cell it covers. If this is not right, unmerge the cells in Excel and write each row’s own value. | `{n}` | Kesin (27 Aralık) · EN tekil–çoğul |
| `web:uyari.hataliHucre` | Bilgiler, Sonuç | [tek satır] “{sutun}” sütununda Excel hata değeri içeren hücreler eksik sayıldı (satır {satirlar}).<br>[çok satır] “{sutun}” sütununda Excel hata değeri içeren hücreler eksik sayıldı (satır {satirlar}). | [tek satır] Cells with Excel error values in the “{sutun}” column were counted as missing (row {satirlar}).<br>[çok satır] Cells with Excel error values in the “{sutun}” column were counted as missing (rows {satirlar}). | `{sutun}`, `{satirlar}` | Kesin (27 Aralık) · EN tekil–çoğul |
| `web:uyari.bosSatir` | Bilgiler, Sonuç | {n} boş satır atlandı. | {n} empty rows were skipped. | `{n}` | Kesin (27 Aralık) · EN tekil–çoğul |
| `web:uyari.yinelenenBaslik` | Bilgiler, Sonuç | “{baslik}” başlığı birden çok sütunda geçiyor; bu sütuna “{yeniAd}” adı verildi. | The header “{baslik}” appears in more than one column; this column was named “{yeniAd}”. | `{baslik}`, `{yeniAd}` | Kesin (27 Aralık) |
| `web:uyari.hataliBaslik` | Bilgiler, Sonuç | {sutun}. sütunun başlığı okunamadı; “{yeniAd}” adı verildi. | The header of column {sutun} could not be read; it was named “{yeniAd}”. | `{sutun}`, `{yeniAd}` | Kesin (27 Aralık) |
| `web:uyari.sayiOlmayanSatirlar` | Bilgiler, Sonuç | [tek satır] “{sutun}” sütununda sayı olmayan değerler eksik sayıldı (satır {satirlar}).<br>[çok satır] “{sutun}” sütununda sayı olmayan değerler eksik sayıldı (satır {satirlar}). | [tek satır] Values that are not numbers in the “{sutun}” column were counted as missing (row {satirlar}).<br>[çok satır] Values that are not numbers in the “{sutun}” column were counted as missing (rows {satirlar}). | `{sutun}`, `{satirlar}` | Kesin (27 Aralık) · EN tekil–çoğul |
| `web:uyari.sayiOlmayan` | Bilgiler, Sonuç | [tek değer, dışarıda değil] {n} kişide “{sutun}” yerine “{ornek}” yazıyor. Bu kişilerin “{sutun}” bilgisi boş sayılacak.<br>[çok değer, dışarıda] {n} kişide “{sutun}” yerine sayı olmayan bir değer yazıyor (örneğin “{ornek}”). Bu kişilerin “{sutun}” bilgisi boş sayılacak. Bilgisi eksik kişiler gruplara alınmayacağı için bu kişiler de dışarıda kalacak. | [tek değer, dışarıda değil] For {n} people, the “{sutun}” cell contains “{ornek}” instead of a number. Their “{sutun}” value will be counted as empty.<br>[çok değer, dışarıda] For {n} people, the “{sutun}” cell contains a value that is not a number (for example “{ornek}”). Their “{sutun}” value will be counted as empty. Because people with missing information are not assigned, these people will be left out too. | `{n}`, `{sutun}`, `{ornek}` | Kesin (27 Aralık) · EN tekil–çoğul |
| `web:uyari.eksikNedeniyleDisarida` | Bilgiler, Sonuç | [adlarla] {n} kişinin bazı bilgileri eksik olduğu için “{deney}” ya da “{kontrol}” grubuna alınmadı.<br>[adsız] {n} kişinin bazı bilgileri eksik olduğu için gruplara alınmadı. | [adlarla] {n} people with some missing information were not assigned to the “{deney}” or “{kontrol}” group.<br>[adsız] {n} people with some missing information were not assigned to a group. | `{n}`, `{deney}`, `{kontrol}` | Kesin (27 Aralık) · EN tekil–çoğul |
| `web:uyari.birlestirme` | Bilgiler, Sonuç | [tek, ortakla] {liste} seçeneğinde az kişi olduğu için “{ortak}” ile birlikte orantılı dağıtıldı.<br>[tek, ortaksız] {liste} seçeneğinde az kişi olduğu için bu seçenek “Az kişili seçenekler” adıyla ayrı olarak orantılı dağıtıldı.<br>[çok, ortaksız] {liste} seçeneklerinde az kişi olduğu için bu seçenekler “Az kişili seçenekler” adıyla birlikte orantılı dağıtıldı. | [tek, ortakla] Because few people have the category {liste}, it was distributed proportionally together with “{ortak}”.<br>[tek, ortaksız] Because few people have the category {liste}, this category was distributed proportionally on its own as “Small categories”.<br>[çok, ortaksız] Because few people have the categories {liste}, these categories were distributed proportionally together as “Small categories”. | `{liste}`, `{ortak}` | Kesin (27 Aralık) |
| `web:uyari.birlestirmeCoktu` | Bilgiler, Sonuç | Seçeneklerde gruplara bölünecek kadar kişi olmadığı için bu bilgi orantılı dağıtılamadı. | This variable could not be distributed proportionally because its categories do not have enough people to split between the groups. | — | Kesin (27 Aralık) |
| `web:uyari.tabakalamaKapali` | Bilgiler, Sonuç | [n = 0] Orantılı dağıtım yapılamadı: bazı seçenekler çok az kişide olduğu için gruplar bu bilgiye göre bölünemedi. Bu bilgi yine de diğerleriyle birlikte dengelendi. Orantılı dağıtım gerekiyorsa az kişili seçenekleri birleştirmeyi ya da “orantılı dağıt” kutusunu daha az bilgide işaretlemeyi deneyin.<br>[n = 1] {liste} bilgisine göre orantılı dağıtım yapılamadı: bazı seçenekler çok az kişide olduğu için gruplar bu bilgiye göre bölünemedi. Bu bilgi yine de diğerleriyle birlikte dengelendi. Orantılı dağıtım gerekiyorsa az kişili seçenekleri birleştirmeyi ya da “orantılı dağıt” kutusunu daha az bilgide işaretlemeyi deneyin.<br>[n > 1] {liste} bilgilerine göre orantılı dağıtım yapılamadı: bazı seçenekler çok az kişide olduğu için gruplar bu bilgilere göre bölünemedi. Bu bilgiler yine de diğerleriyle birlikte dengelendi. Orantılı dağıtım gerekiyorsa az kişili seçenekleri birleştirmeyi ya da “orantılı dağıt” kutusunu daha az bilgide işaretlemeyi deneyin. | [n = 0] Proportional distribution was not possible: some categories have so few people that the groups could not be split by this variable. This variable was still balanced together with the others. If you need proportional distribution, try merging small categories or ticking the “distribute proportionally” box for fewer variables.<br>[n = 1] Proportional distribution by {liste} was not possible: some categories have so few people that the groups could not be split by this variable. This variable was still balanced together with the others. If you need proportional distribution, try merging small categories or ticking the “distribute proportionally” box for fewer variables.<br>[n > 1] Proportional distribution by {liste} was not possible: some categories have so few people that the groups could not be split by these variables. These variables were still balanced together with the others. If you need proportional distribution, try merging small categories or ticking the “distribute proportionally” box for fewer variables. | `{liste}` | Kesin (27 Aralık) |
| `web:uyari.olcutYok` | Bilgiler, Sonuç | [orantili] Dengelenecek ek bir bilgi kalmadı. Gruplar seçtiğiniz bilgilere göre orantılı dağıtıldı; geri kalanı rastgele belirlendi. Seçtiğiniz bilgiler ya herkeste aynı ya da orantılı dağıtılan bilgilerle zaten belirleniyor. Başka bilgilerin de dengelenmesini istiyorsanız Bilgiler adımından ekleyin.<br>[rastgele] Dengelenecek bir bilgi kalmadığı için gruplar yalnızca rastgele oluşturuldu. Seçtiğiniz bilgiler ya herkeste aynı ya da orantılı dağıtılan bilgilerle zaten belirleniyor. Başka bilgilerin de dengelenmesini istiyorsanız Bilgiler adımından ekleyin.<br>[baglamsiz] Dengelenecek ek bir bilgi kalmadığı için gruplar ek bir denge araması yapılmadan oluşturuldu. Seçtiğiniz bilgiler ya herkeste aynı ya da orantılı dağıtılan bilgilerle zaten belirleniyor. Başka bilgilerin de dengelenmesini istiyorsanız Bilgiler adımından ekleyin. | [orantili] No further variable was left to balance. The groups were distributed proportionally by the variables you chose; the rest was decided at random. The variables you chose are either the same for everyone or already determined by the proportionally distributed variables. If you want other variables balanced too, add them on the Variables step.<br>[rastgele] No variable was left to balance, so the groups were formed at random only. The variables you chose are either the same for everyone or already determined by the proportionally distributed variables. If you want other variables balanced too, add them on the Variables step.<br>[baglamsiz] No further variable was left to balance, so the groups were formed without a further balance search. The variables you chose are either the same for everyone or already determined by the proportionally distributed variables. If you want other variables balanced too, add them on the Variables step. | — | Kesin (27 Aralık) |
| `web:uyari.rankDusuk` | Bilgiler, Sonuç | Seçtiğiniz bilgilerden bazıları birbirini tekrarlıyor: biri bilinince diğeri de biliniyor. Bunlar dengelemeye bir kez katıldı; bu sonucu etkilemez. İsterseniz tekrarlayan bilgilerden birini kapatabilirsiniz. | Some of the variables you chose repeat each other: knowing one tells you the other. They were used once in the balancing; this does not affect the result. If you like, you can turn one of the repeating variables off. | — | Kesin (27 Aralık) |
| `web:uyari.sonluOlmayanIstatistik` | Bilgiler, Sonuç | “{degisken}” için bir istatistik hesaplanamadı ve “—” gösterildi. | A statistic for “{degisken}” could not be computed and “—” was shown. | `{degisken}` | Kesin (27 Aralık) |
| `web:uyari.kullanilmayanSutunUyarilari` | Bilgiler, Sonuç | Kullanılmayan {sutunSayisi} sütunda {uyariSayisi} okuma uyarısı var. | {sutunSayisi} unused columns have {uyariSayisi} reading warnings. | `{sutunSayisi}`, `{uyariSayisi}` | Kesin (27 Aralık) · EN tekil–çoğul |
| `web:uyari.kapaliSutunAtlandi` | Bilgiler, Sonuç | “{sutun}” sütununun ondalık ayırıcısı belirlenemediği için bu sütun APA tablosuna alınmadı. Bilgiler adımında ayırıcıyı seçerseniz tabloya girer. | The “{sutun}” column was not included in the APA table because its decimal separator could not be determined. If you choose the separator on the Variables step, it will be included. | `{sutun}` | Kesin (27 Aralık) |

### 1.11 `sonuc`

Yer: Sonuç · ekranlar/Sonuc.tsx, model/sonuc.ts.

| Anahtar | Yer | TR (kesin, harfiyen) | EN (kesin) | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `web:sonuc.pNotu` | Sonuç | p-değerleri yalnızca betimleyicidir: bu yöntem dengeli atamaları seçtiği için büyük çıkma eğilimindedir ve tabakalamayı hesaba katmaz. Dengeyi SMD'ye bakarak değerlendirin. | p-values are descriptive only: this method selects balanced assignments, so they tend to be large, and it does not account for stratification. Judge the balance by the SMD. | — | Kesin (27 Aralık) |
| `web:sonuc.testAdlari.WelchT` | Sonuç | Welch t | Welch t | — | Kesin (27 Aralık) · TR = EN |
| `web:sonuc.testAdlari.KiKare` | Sonuç | Ki-kare | Chi-square | — | Kesin (27 Aralık) |
| `web:sonuc.testAdlari.FisherKesin` | Sonuç | Fisher kesin | Fisher exact | — | Kesin (27 Aralık) |
| `web:sonuc.testAdlari.Permutasyon` | Sonuç | Permütasyon | Permutation | — | Kesin (27 Aralık) |
| `web:sonuc.kucukFark` | Sonuç | ▲ Küçük fark | ▲ Small difference | — | Kesin (27 Aralık) |
| `web:sonuc.dengeli` | Sonuç | ● Dengeli | ● Balanced | — | Kesin (27 Aralık) |
| `web:sonuc.herkesteAyni` | Sonuç | — Herkeste aynı | — Same for everyone | — | Kesin (27 Aralık) |
| `web:sonuc.orantiliDagitildi` | Sonuç | ␣· orantılı dağıtıldı | ␣· distributed proportionally | — | Kesin (27 Aralık) |
| `web:sonuc.orantiliDagitilamadi` | Sonuç | · orantılı dağıtılamadı | · could not be distributed proportionally | — | Kesin (27 Aralık) |
| `web:sonuc.tabloBilgi` | Sonuç | Bilgi | Variable | — | Kesin (27 Aralık) |
| `web:sonuc.tabloSecenek` | Sonuç | Seçenek | Category | — | Kesin (27 Aralık) |
| `web:sonuc.tabloTest` | Sonuç | Test | Test | — | TR = EN · Kesin (27 Aralık) |
| `web:sonuc.tabloEksik` | Sonuç | eksik | missing | — | Kesin (27 Aralık) |
| `web:sonuc.grupSayilari` | Sonuç | {deneyAdi} {nT} kişi · {kontrolAdi} {nC} kişi | {deneyAdi} {nT} people · {kontrolAdi} {nC} people | `{deneyAdi}`, `{nT}`, `{kontrolAdi}`, `{nC}` | Kesin (27 Aralık) · EN tekil–çoğul |
| `web:sonuc.disarida` | Sonuç | ␣· gruba alınmayan {n} | ␣· {n} not assigned | `{n}` | Kesin (27 Aralık) |
| `web:sonuc.excelIndir` | Sonuç | Excel'i indir | Download Excel | — | Kesin (27 Aralık) |
| `web:sonuc.indirildi` | Sonuç | İndirildi. | Downloaded. | — | Kesin (27 Aralık) |
| `web:sonuc.sablonKaydet` | Sonuç | Bu ayarları sonraki çalışma için kaydet | Save these settings for the next study | — | Kesin (27 Aralık) |
| `web:sonuc.ayrintiliRapor` | Sonuç | Ayrıntılı denge raporu | Detailed balance report | — | Kesin (27 Aralık) |
| `web:sonuc.tablo` | Sonuç | Tablo | Table | — | Kesin (27 Aralık) |
| `web:sonuc.teknikOzet` | Sonuç | Teknik özet | Technical summary | — | Kesin (27 Aralık) |
| `web:sonuc.teknikOzetBas` | Sonuç | M = {m} · eşik a = {a} · r = {r} · p | M = {m} · threshold a = {a} · r = {r} · p | `{m}`, `{a}`, `{r}` | Kesin (27 Aralık) |
| `web:sonuc.teknikOzetSon` | Sonuç | ␣= {pA} (nominal) · {cekim} çekim · başlangıç sayısı␣ | ␣= {pA} (nominal) · {cekim} draws · seed␣ | `{pA}`, `{cekim}` | Kesin (27 Aralık) · EN tekil–çoğul |
| `web:sonuc.uyarilar` | Sonuç | Uyarılar | Warnings | — | Kesin (27 Aralık) |
| `web:sonuc.ayarlaraDon` | Sonuç | Ayarlara dön | Back to settings | — | Kesin (27 Aralık) |
| `web:sonuc.yeniDosya` | Sonuç | Yeni dosyayla başla | Start with a new file | — | Kesin (27 Aralık) |
| `web:sonuc.oneri` | Sonuç | Bu küçük fark çoğu çalışma için sorun değildir. Bu bilgi sizin için çok önemliyse, sonraki çalışmada “Her seçeneği gruplara orantılı dağıt” seçeneğini kullanın. | This small difference is not a problem for most studies. If this variable is very important to you, use “Distribute each category proportionally between the groups” in your next study. | — | Kesin (27 Aralık) |
| `web:sonuc.farkSayisal` | Sonuç | {grup} grubunda biraz daha yüksek. | Slightly higher in the {grup} group. | `{grup}` | Kesin (27 Aralık) |
| `web:sonuc.farkDuzey` | Sonuç | “{secenek}” seçeneği {grup} grubunda biraz daha fazla ({a} / {b}). | The category “{secenek}” is slightly more common in the {grup} group ({a} / {b}). | `{secenek}`, `{grup}`, `{a}`, `{b}` | Kesin (27 Aralık) |
| `web:sonuc.farkGosterge` | Sonuç | “{bilgi}” bilgisi boş olan kişiler {grup} grubunda biraz daha fazla ({a} / {b}). | People with an empty “{bilgi}” value are slightly more common in the {grup} group ({a} / {b}). | `{bilgi}`, `{grup}`, `{a}`, `{b}` | Kesin (27 Aralık) |
| `web:sonuc.olusturuldu` | Sonuç | ● Gruplar oluşturuldu | ● Groups created | — | Kesin (27 Aralık) |
| `web:sonuc.orantiliEkAramaYok` | Sonuç | Seçilen bilgiler orantılı dağıtıldı; ek denge araması yapılmadı. | The chosen variables were distributed proportionally; no further balance search was made. | — | Kesin (27 Aralık) |
| `web:sonuc.rastgele` | Sonuç | Gruplar rastgele oluşturuldu; dengelenecek bilgi bulunmadı. | The groups were formed at random; there was no variable to balance. | — | Kesin (27 Aralık) |
| `web:sonuc.gruplarDengeli` | Sonuç | ● Gruplar dengeli | ● Groups are balanced | — | Kesin (27 Aralık) |
| `web:sonuc.birFark` | Sonuç | ▲ Bir bilgide küçük fark var | ▲ Small difference on one variable | — | Kesin (27 Aralık) |
| `web:sonuc.cokFark` | Sonuç | ▲ {k} bilgide küçük fark var | ▲ Small difference on {k} variables | `{k}` | Kesin (27 Aralık) |
| `web:sonuc.eksikDokumu` | Sonuç | Eksik bilgi yüzünden {kisi} kişi (listenin {yuzde}) gruplara alınmadı: {liste}. | Because of missing information, {kisi} people ({yuzde} of the list) were not assigned: {liste}. | `{kisi}`, `{yuzde}`, `{liste}` | Kesin (27 Aralık) · EN tekil–çoğul |
| `web:sonuc.eksikDokumuKalan` | Sonuç | ve {n} bilgi daha | and {n} more variables | `{n}` | Kesin (27 Aralık) · EN tekil–çoğul |
| `web:sonuc.eksikDokumuCakisma` | Sonuç | Bir kişi birden fazla bilgide eksik olabilir. | A person may be counted under more than one variable. | — | Kesin (27 Aralık) |
| `web:sonuc.yuzde` | Sonuç | [y = 35] %35'i<br>[y = 50] %50'si | [y = 35] 35%<br>[y = 50] 50% | — | Kesin (27 Aralık) |
| `web:sonuc.yuzdeBirdenAz` | Sonuç | %1'inden azı | less than 1% | — | Kesin (27 Aralık) |
| `web:sonuc.yuzdeDoksanDokuzdanFazla` | Sonuç | %99'undan fazlası | more than 99% | — | Kesin (27 Aralık) |
| `web:sonuc.alfaEtiketi` | Sonuç | Anlamlılık düzeyi (α) | Significance level (α) | — | Kesin (27 Aralık) |
| `web:sonuc.alfa` | Sonuç | [alfa = 0.01] 0,01 | [alfa = 0.01] 0.01 | — | Kesin (27 Aralık) |
| `web:sonuc.alfaIndirmeNotu` | Sonuç | [alfa = 0.01] APA sayfaları α = 0,01 ile yazılır. | [alfa = 0.01] The APA sheets are written with α = 0.01. | — | Kesin (27 Aralık) |
| `web:sonuc.tekrarUyarisi` | Sonuç | Bu dosya için bu oturumda daha önce de gruplar oluşturdunuz. Her çalışma için tek bir sonuç kullanın; beğenileni seçmek sonuçları yanıltabilir. | You have already created groups for this file in this session. Use a single result per study; picking the one you like can make the results misleading. | — | Kesin (27 Aralık) |
| `web:sonuc.yeniDosyaSorusu` | Sonuç | Excel'i indirmediniz. Yine de yeni dosyaya geçilsin mi? | You have not downloaded the Excel file. Switch to a new file anyway? | — | Kesin (27 Aralık) |
| `web:sonuc.yeniDosyaSorusuAlfa` | Sonuç | [alfa = 0.01] α = 0,01 ile yazılan Excel'i indirmediniz. Yine de yeni dosyaya geçilsin mi? | [alfa = 0.01] You have not downloaded the Excel file written with α = 0.01. Switch to a new file anyway? | — | Kesin (27 Aralık) |

### 1.12 `yeniDosyaOnayi`

Yer: Sonuç, yeni dosya onayı · ui/YeniDosyaOnayi.tsx.

| Anahtar | Yer | TR (kesin, harfiyen) | EN (kesin) | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `web:yeniDosyaOnayi.gec` | Sonuç | Yeni dosyaya geç | Switch to a new file | — | Kesin (27 Aralık) |

### 1.13 `grafik`

Yer: Sonuç, denge grafiği · model/sonuc.ts.

| Anahtar | Yer | TR (kesin, harfiyen) | EN (kesin) | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `web:grafik.hepsiYakin` | Sonuç | Bütün bilgilerde iki grup birbirine çok yakın. | The two groups are very close on all variables. | — | Kesin (27 Aralık) |
| `web:grafik.disinda` | Sonuç | {ogeler} dışında bütün bilgilerde iki grup birbirine çok yakın. | The two groups are very close on all variables except {ogeler}. | `{ogeler}` | Kesin (27 Aralık) |
| `web:grafik.cokFark` | Sonuç | {k} bilgide gruplar arasında küçük fark var; ayrıntı aşağıda. | There is a small difference between the groups on {k} variables; details below. | `{k}` | Kesin (27 Aralık) · EN tekil–çoğul |
| `web:grafik.karsilastirmaYok` | Sonuç | Dengelenecek bilgi olmadığı için grafikte karşılaştırma yok. | There is nothing to compare in the chart because there is no variable to balance. | — | Kesin (27 Aralık) |
| `web:grafik.secenekSayisi` | Sonuç | {n} seçenek | {n} categories | `{n}` | Kesin (27 Aralık) · EN tekil–çoğul |
| `web:grafik.eksik` | Sonuç | eksik | missing | — | Kesin (27 Aralık) |
| `web:grafik.yonerge` | Sonuç | Nokta ortadaki çizgiye ne kadar yakınsa iki grup o bilgide o kadar benzer. Gölgeli alan: ihmal edilebilir fark. | The closer a dot is to the middle line, the more similar the two groups are on that variable. Shaded area: negligible difference. | — | Kesin (27 Aralık) |
| `web:grafik.serit` | Sonuç | ihmal edilebilir fark (±0,1) | negligible difference (±0.1) | — | Kesin (27 Aralık) |
| `web:grafik.eksenAdi` | Sonuç | Standartlaştırılmış ortalama farkı | Standardized mean difference | — | Kesin (27 Aralık) |
| `web:grafik.yon` | Sonuç | {grup} grubunda daha fazla | Higher in the {grup} group | `{grup}` | Kesin (27 Aralık) |
| `web:grafik.fark` | Sonuç | Fark | Difference | — | Kesin (27 Aralık) |
| `web:grafik.tabloBaglantisi` | Sonuç | Aynı bilgiler aşağıdaki tabloda | The same information in the table below | — | Kesin (27 Aralık) |
| `web:grafik.grafikAdi` | Sonuç | Denge grafiği | Balance chart | — | Kesin (27 Aralık) |
| `web:grafik.orantiliBilgiler` | Sonuç | Orantılı dağıtılan bilgiler | Proportionally distributed variables | — | Kesin (27 Aralık) |
| `web:grafik.ozetDegerleri` | Sonuç | ({deneyAdi} {deney} · {kontrolAdi} {kontrol}) | ({deneyAdi} {deney} · {kontrolAdi} {kontrol}) | `{deneyAdi}`, `{deney}`, `{kontrolAdi}`, `{kontrol}` | Kesin (27 Aralık) · TR = EN |
| `web:grafik.ozetGostergeEtiketi` | Sonuç | “{bilgi}” bilgisi boş olanlar | People with an empty “{bilgi}” value | `{bilgi}` | Kesin (27 Aralık) |
| `web:grafik.ozetYakin` | Sonuç | Grafikteki diğer {n} satırda iki grup birbirine çok yakın. | On the other {n} rows of the chart the two groups are very close. | `{n}` | Kesin (27 Aralık) · EN tekil–çoğul |
| `web:grafik.ozetKalan` | Sonuç | ve {n} satır daha (ayrıntılı grafikte) | and {n} more rows (in the detailed chart) | `{n}` | Kesin (27 Aralık) · EN tekil–çoğul |
| `web:grafik.ozetOrantili` | Sonuç | Orantılı dağıtılan bilgilerde, kişiler tam bölünemediği için kaçınılmaz küçük farklar kaldı; ayrıntılı grafikte görebilirsiniz. | Small unavoidable differences remain in the proportionally distributed variables because people could not be split exactly; you can see them in the detailed chart. | — | Kesin (27 Aralık) |
| `web:grafik.ayrintiliGrafik` | Sonuç | Ayrıntılı grafik | Detailed chart | — | Kesin (27 Aralık) |
| `web:grafik.isaretAciklamasi` | Sonuç | ▲ küçük fark (\|fark\| ≥ 0,1) | ▲ small difference (\|difference\| ≥ 0.1) | — | Kesin (27 Aralık) |
| `web:grafik.okunan` | Sonuç | [fark var] {ad}: küçük fark; fark {fark}; {yon}{degerler}.<br>[fark yok] {ad}: fark hesaplanamadı. | [fark var] {ad}: small difference; difference {fark}; {yon}{degerler}.<br>[fark yok] {ad}: difference could not be computed. | `{ad}`, `{fark}`, `{yon}`, `{degerler}` | Kesin (27 Aralık) |
| `web:grafik.okunanDegerler` | Sonuç | ␣({deneyAdi} {deney}, {kontrolAdi} {kontrol}) | ␣({deneyAdi} {deney}, {kontrolAdi} {kontrol}) | `{deneyAdi}`, `{deney}`, `{kontrolAdi}`, `{kontrol}` | Kesin (27 Aralık) · TR = EN |
| `web:grafik.okunanAyni` | Sonuç | iki grupta aynı | the same in both groups | — | Kesin (27 Aralık) |
| `web:grafik.degerYok` | Sonuç | değer yok | no value | — | Kesin (27 Aralık) |

### 1.14 `apaTablosu`

Yer: Sonuç, APA tablosu · ui/ApaTablosu.tsx.

| Anahtar | Yer | TR (kesin, harfiyen) | EN (kesin) | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `web:apaTablosu.baslik` | Sonuç | APA tablosu | APA table | — | Kesin (27 Aralık) · **K12** |
| `web:apaTablosu.dilGrubu` | Sonuç | Tablo dili ve ondalık ayırıcı | Table language and decimal separator | — | Kesin (27 Aralık) |
| `web:apaTablosu.trVirgul` | Sonuç | Türkçe, virgül | Turkish, comma | — | Kesin (27 Aralık) |
| `web:apaTablosu.trNokta` | Sonuç | Türkçe, nokta | Turkish, point | — | Kesin (27 Aralık) |
| `web:apaTablosu.en` | Sonuç | English | English | — | Kesin (27 Aralık) · TR = EN |
| `web:apaTablosu.kopyala` | Sonuç | Tabloyu kopyala | Copy table | — | Kesin (27 Aralık) |
| `web:apaTablosu.kopyalandi` | Sonuç | Tablo kopyalandı. | Table copied. | — | Kesin (27 Aralık) |
| `web:apaTablosu.secildi` | Sonuç | Tablo seçildi; {kisayol} ile kopyalayın. | Table selected; copy it with {kisayol}. | `{kisayol}` | Kesin (27 Aralık) |

### 1.15 `deger`

Yer: seçenek ve tabaka adları (Bilgiler, Sonuç) · model/duzey.ts. Çekirdeğin `deger.*` metinleriyle aynıdır.

| Anahtar | Yer | TR (kesin, harfiyen) | EN (kesin) | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `web:deger.diger` | Bilgiler, Sonuç | Diğer | Other | — | Kesin (27 Aralık) · **donmuş ad, atamayı etkiler** (K7) |
| `web:deger.eksik` | Bilgiler, Sonuç | Eksik | Missing | — | Kesin (27 Aralık) · **donmuş ad, atamayı etkiler** (K7) |
| `web:deger.dogru` | Bilgiler, Sonuç | DOĞRU | TRUE | — | Kesin (27 Aralık) · **donmuş ad, atamayı etkiler** (K7) |
| `web:deger.yanlis` | Bilgiler, Sonuç | YANLIŞ | FALSE | — | Kesin (27 Aralık) · **donmuş ad, atamayı etkiler** (K7) |
| `web:deger.azKisili` | Bilgiler, Sonuç | Az kişili seçenekler | Small categories | — | Kesin (27 Aralık) |
| `web:deger.azKisiliArti` | Bilgiler, Sonuç | Az kişili seçenekler + {etiket} | Small categories + {etiket} | `{etiket}` | Kesin (27 Aralık) |
| `web:deger.tumKatilimcilar` | Bilgiler, Sonuç | Tüm katılımcılar | All participants | — | Kesin (27 Aralık) |
| `web:deger.atanmadi` | Bilgiler, Sonuç | Atanmadı | Not assigned | — | Kesin (27 Aralık) |
| `web:deger.gosterge` | Bilgiler, Sonuç | Eksik: {baslik} | Missing: {baslik} | `{baslik}` | Kesin (28 Aralık) |

### 1.16 `lisansCercevesi`

Yer: Lisanslar penceresi ve lisans .txt · web/lisanslar/bildirim.ts.

| Anahtar | Yer | TR (kesin, harfiyen) | EN (kesin) | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `web:lisansCercevesi.gomuluEtiket` | Lisanslar, .txt | {kimlik} [{paket} {surum} içinde; {lisans}] | {kimlik} [in {paket} {surum}; {lisans}] | `{kimlik}`, `{paket}`, `{surum}`, `{lisans}` | Kesin (27 Aralık) |
| `web:lisansCercevesi.telifMetinde` | Lisanslar, .txt | (Telif satırları aşağıdaki lisans metninin içinde.) | (The copyright lines are in the license text below.) | — | Kesin (27 Aralık) |
| `web:lisansCercevesi.telifYok` | Lisanslar, .txt | (Lisans dosyasında telif satırı yok.) | (The license file has no copyright line.) | — | Kesin (27 Aralık) |
| `web:lisansCercevesi.bolum` | Lisanslar, .txt | {sira}. {lisans} ({bilesen} bileşen) | {sira}. {lisans} ({bilesen} components) | `{sira}`, `{lisans}`, `{bilesen}` | Kesin (27 Aralık) · EN tekil–çoğul |
| `web:lisansCercevesi.lisansMetni` | Lisanslar, .txt | Lisans metni: | License text: | — | Kesin (27 Aralık) |
| `web:lisansCercevesi.giris` | Lisanslar, .txt | Equiset {surum}: üçüncü taraf lisansları<br><br>equiset-v{surum}.html dosyasına kodu ya da çıktısı giren {bilesen} bileşenin telif<br>bildirimleri ve lisans metinleri. Aynı lisans metni bir kez yazılır; üstünde onu<br>kullanan bileşenler, her birinin kendi telif satırlarıyla listelenir. Köşeli<br>ayraçta bileşenin kaynağı ve beyan ettiği lisans vardır; seçenekli lisanslarda<br>bölüm başlığındaki seçilmiştir. wasm-bindgen'in ürettiği JavaScript,<br>wasm-bindgen'in bildirimi kapsamındadır. | Equiset {surum}: third-party licenses<br><br>Copyright notices and license texts of the {bilesen} components whose code or<br>output is part of equiset-v{surum}.html. Each license text is written once; above it<br>the components that use it are listed, each with its own copyright lines. The<br>square brackets give the component's source and declared license; for licenses<br>with a choice, the one in the section heading was chosen. The JavaScript<br>generated by wasm-bindgen is covered by wasm-bindgen's notice. | `{surum}`, `{bilesen}` | Kesin (27 Aralık) |
| `web:lisansCercevesi.rustStd` | Lisanslar, .txt | Rust standart kitaplığı | Rust standard library | — | Kesin (27 Aralık) |
| `web:lisansCercevesi.rustStdBolum` | Lisanslar, .txt | Rust standart kitaplığı, {yol} | Rust standard library, {yol} | `{yol}` | Kesin (27 Aralık) |
| `web:lisansCercevesi.yolsuzBolum` | Lisanslar, .txt | belgede yolu yazılmamış bölüm | section without a path in the document | — | Kesin (27 Aralık) |

## 2. Hata ve yönlendirme

`ESIK_ULASILAMAZ`'ın satırları bölüm 5'te. `PARAMETRELER_BIRDEN_COK`'ta sayfa adları `HataAlanlari.sayfalar` alanındadır;
`denenen` yalnızca `SAYFA_YOK`'ta kullanılır (K3).

### 2.1 `hataKutusu`

Yer: hata kutusu · ui/HataKutusu.tsx.

| Anahtar | Yer | TR (kesin, harfiyen) | EN (kesin) | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `web:hataKutusu.ayrinti` | hata kutusu | Ayrıntı | Details | — | Kesin (27 Aralık) |
| `web:hataKutusu.hataKodu` | hata kutusu | Hata kodu: {kod} | Error code: {kod} | `{kod}` | Kesin (27 Aralık) |

### 2.2 `hata.metinler` (genel iletiler)

Yer: hata kutusu · hatalar.ts.

| Anahtar | Yer | TR (kesin, harfiyen) | EN (kesin) | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `web:hata.metinler.OKUNAMADI` | hata kutusu | Dosya okunamadı. Dosyanın açılabilen bir Excel dosyası olduğunu denetleyip yeniden seçin. | The file could not be read. Check that it is an Excel file that opens, then choose it again. | — | Kesin (27 Aralık) |
| `web:hata.metinler.BOS_DOSYA` | hata kutusu | Dosya boş. İçinde veri olan bir dosya seçin. | The file is empty. Choose a file that contains data. | — | Kesin (27 Aralık) |
| `web:hata.metinler.YAZILAMADI` | hata kutusu | Sonuç dosyası oluşturulamadı. Yeniden deneyin; sorun sürerse sayfayı yenileyin. | The result file could not be created. Try again; if the problem persists, reload the page. | — | Kesin (27 Aralık) |
| `web:hata.metinler.SAYFA_YOK` | hata kutusu | Seçilen sayfa dosyada bulunamadı. Dosyayı yeniden seçip sayfayı listeden seçin. | The selected sheet was not found in the file. Choose the file again and pick the sheet from the list. | — | Kesin (27 Aralık) |
| `web:hata.metinler.BASLIK_SATIRI_GECERSIZ` | hata kutusu | Başlık satırı olarak seçilen satır sayfadaki verinin dışında kalıyor. Başlıkların bulunduğu satırı seçin. | The row chosen as the header row lies outside the data on the sheet. Choose the row that contains the headers. | — | Kesin (27 Aralık) |
| `web:hata.metinler.SUTUN_YAPILANDIRMASI_UYUMSUZ` | hata kutusu | Dosyadaki sütunlar ayarlarla uyuşmuyor; dosya ayarlar yapıldıktan sonra değişmiş olabilir. Dosyayı yeniden seçip ayarları denetleyin. | The columns in the file do not match the settings; the file may have changed after the settings were made. Choose the file again and check the settings. | — | Kesin (27 Aralık) |
| `web:hata.metinler.BIRDEN_FAZLA_KIMLIK` | hata kutusu | Birden fazla sütun kimlik olarak seçilmiş. Yalnızca bir sütunu kimlik olarak bırakın. | More than one column is set as the ID. Keep only one column as the ID. | — | Kesin (27 Aralık) |
| `web:hata.metinler.GRUP_BUYUKLUGU_ASIMI` | hata kutusu | İki grubun toplamı gruplara alınabilecek kişi sayısını aşıyor. Grup büyüklüklerini azaltın. | The two groups together are larger than the number of people who can be assigned. Make the groups smaller. | — | Kesin (27 Aralık) |
| `web:hata.metinler.GRUP_COK_KUCUK` | hata kutusu | Her grupta en az 2 kişi olmalı. Grup büyüklüklerini artırın. | Each group needs at least 2 people. Make the groups larger. | — | Kesin (27 Aralık) |
| `web:hata.metinler.AZAMI_CEKIM_ASILDI` | hata kutusu | Yeterince dengeli gruplar bulunamadı. Denge hassasiyetini “0,05” yapın. Sorun sürerse az kişili seçeneği ya da boş hücresi olan bilgileri kapatmayı deneyin. | No sufficiently balanced groups were found. Set the balance strictness to “0.05”. If the problem persists, try turning off variables that have small categories or empty cells. | — | Kesin (27 Aralık) |
| `web:hata.metinler.KABUL_YOK` | hata kutusu | Yeterince dengeli gruplar bulunamadı. Denge hassasiyetini “0,05” yapıp yeniden deneyin. | No sufficiently balanced groups were found. Set the balance strictness to “0.05” and try again. | — | Kesin (27 Aralık) |
| `web:hata.metinler.GECERSIZ_YAPILANDIRMA` | hata kutusu | Ayarlardan biri geçersiz. Başlangıç sayısını ve diğer ayarları denetleyin. | One of the settings is invalid. Check the seed and the other settings. | — | Kesin (27 Aralık) |
| `web:hata.metinler.ONDALIK_AYIRICI_CELISKI` | hata kutusu | Bir sütunda bazı sayılar ondalık için nokta, bazıları virgül kullanıyor; bu bilgiyi kapatın ya da dosyayı düzeltin. | In one column some numbers use a point and others a comma as the decimal separator; turn this variable off or fix the file. | — | Kesin (27 Aralık) |
| `web:hata.metinler.ONDALIK_AYIRICI_BELIRSIZ` | hata kutusu | Bir sütundaki sayılarda ondalık ayırıcının nokta mı virgül mü olduğu anlaşılamadı. Sütunun ayarından birini seçin. | For the numbers in one column it is unclear whether the decimal separator is a point or a comma. Choose one in the column’s setting. | — | Kesin (27 Aralık) |
| `web:hata.metinler.DEGISKEN_SAYISI_COK_FAZLA` | hata kutusu | Dengelenecek bilgi sayısı çok fazla. Bazı bilgileri kapatın ya da çok seçenekli sütunlarda az kişili seçenekleri birleştirin. | There are too many variables to balance. Turn some variables off or merge small categories in columns with many categories. | — | Kesin (27 Aralık) |
| `web:hata.metinler.MATRIS_COK_BUYUK` | hata kutusu | Veri bu araç için çok büyük. Kişi sayısını ya da dengelenecek bilgi sayısını azaltın. | The data is too large for this tool. Reduce the number of people or of variables to balance. | — | Kesin (27 Aralık) |
| `web:hata.metinler.HUCRE_COK_UZUN` | hata kutusu | Bir hücre Excel'in hücre sınırını (32.767 karakter) aşıyor. Hücreyi kısaltıp dosyayı yeniden seçin. | A cell exceeds Excel’s cell limit (32,767 characters). Shorten the cell and choose the file again. | — | Kesin (27 Aralık) |
| `web:hata.metinler.BICIM_SURUMU_YENI` | hata kutusu | Bu sonuç dosyası Equiset'in daha yeni bir sürümüyle oluşturulmuş. Equiset'in güncel sürümünü kullanın. | This result file was created with a newer version of Equiset. Use the current version of Equiset. | — | Kesin (27 Aralık) |
| `web:hata.metinler.PARAMETRELER_OKUNAMADI` | hata kutusu | Bu Excel dosyasında Equiset ayarları bulunamadı. | No Equiset settings were found in this Excel file. | — | Kesin (27 Aralık) |
| `web:hata.metinler.PARAMETRELER_BIRDEN_COK` | hata kutusu | Bu dosyada Equiset ayarları birden çok sayfada var. Yalnızca birini bırakıp öbürlerini silin ve dosyayı yeniden seçin. | This file has Equiset settings on more than one sheet. Keep only one of them, delete the others and choose the file again. | — | Kesin (27 Aralık) · **K3** |
| `web:hata.metinler.SABLON_SURUMU_YENI` | hata kutusu | Bu ayar dosyası Equiset'in daha yeni bir sürümüyle oluşturulmuş. Equiset'in güncel sürümünü kullanın. | This settings file was created with a newer version of Equiset. Use the current version of Equiset. | — | Kesin (27 Aralık) |
| `web:hata.metinler.SABLON_OKUNAMADI` | hata kutusu | Bu dosya bir Equiset ayar dosyası ya da sonuç dosyası olarak okunamadı. | This file could not be read as an Equiset settings file or result file. | — | Kesin (27 Aralık) |
| `web:hata.metinler.IC_HATA` | hata kutusu | Beklenmeyen bir iç hata oluştu. Sayfayı yenileyip yeniden deneyin; sorun sürerse alttaki kodla bildirin. | An unexpected internal error occurred. Reload the page and try again; if the problem persists, report it with the code below. | — | Kesin (27 Aralık) |
| `web:hata.metinler.GECERSIZ_DURUM` | hata kutusu | Gruplar oluşturulurken bir sorun çıktı. Gruplar oluşturmayı yeniden başlatın. | Something went wrong while creating the groups. Start creating the groups again. | — | Kesin (27 Aralık) |
| `web:hata.metinler.WORKER_ACILAMADI` | hata kutusu | Hesap motoru başlatılamadı. Sayfayı yenileyin; sorun sürerse tarayıcınızı güncelleyin. | The calculation engine could not be started. Reload the page; if the problem persists, update your browser. | — | Kesin (27 Aralık) |
| `web:hata.metinler.WORKER_HATASI` | hata kutusu | Hesap motoru beklenmedik biçimde durdu. Sayfayı yenileyip yeniden deneyin. | The calculation engine stopped unexpectedly. Reload the page and try again. | — | Kesin (27 Aralık) |
| `web:hata.metinler.BASLATMA_ZAMAN_ASIMI` | hata kutusu | Hesap motoru zamanında başlamadı. Sayfayı yenileyin. | The calculation engine did not start in time. Reload the page. | — | Kesin (27 Aralık) |
| `web:hata.metinler.ISTEMCI_KAPALI` | hata kutusu | Hesap motoru kapalı. Sayfayı yenileyin. | The calculation engine is closed. Reload the page. | — | Kesin (27 Aralık) |
| `web:hata.metinler.ILETI_GONDERILEMEDI` | hata kutusu | Dosya hesap motoruna gönderilemedi. Dosyayı yeniden seçin. | The file could not be sent to the calculation engine. Choose the file again. | — | Kesin (27 Aralık) |
| `web:hata.metinler.IS_SURUYOR` | hata kutusu | Gruplar zaten oluşturuluyor. Bitmesini bekleyin ya da iptal edin. | Groups are already being created. Wait for it to finish or cancel it. | — | Kesin (27 Aralık) |
| `web:hata.metinler.IPTAL_EDILDI` | hata kutusu | İptal edildi. Ayarları değiştirip yeniden deneyebilirsiniz. | Canceled. You can change the settings and try again. | — | Kesin (28 Aralık) |
| `web:hata.metinler.OKUMA_IPTAL_EDILDI` | hata kutusu | İptal edildi. | Canceled. | — | Kesin (28 Aralık) |
| `web:hata.metinler.ANALIZ_YOK` | hata kutusu | Dosyanın bilgileri hesap motorunda bulunamadı. Dosyayı yeniden seçin. | The file’s information was not found in the calculation engine. Choose the file again. | — | Kesin (27 Aralık) |
| `web:hata.metinler.WASM_BASLATILAMADI` | hata kutusu | Hesaplama modülü bu tarayıcıda başlatılamadı. Tarayıcınızı güncelleyip sayfayı yeniden açın. | The calculation module could not be started in this browser. Update your browser and open the page again. | — | Kesin (27 Aralık) |
| `web:hata.metinler.BILINMEYEN` | hata kutusu | Beklenmeyen bir hata oluştu. Sayfayı yenileyip yeniden deneyin. | An unexpected error occurred. Reload the page and try again. | — | Kesin (27 Aralık) |

### 2.3 `hata` (adlı ve sayılı iletiler)

Yer: hata kutusu · hatalar.ts; `core:hata.azami_cekim_05` çekirdekteki eşi (`crates/core/tests/esik.rs`,
`arayuz_metinleri_cekirdekle_ayni`).

| Anahtar | Yer | TR (kesin, harfiyen) | EN (kesin) | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `web:hata.hucreSatirSutun` | hata kutusu | {satir}. satırın {sutun} sütunundaki hücre Excel'in hücre sınırını (32.767 karakter) aşıyor. Hücreyi kısaltıp dosyayı yeniden seçin. | The cell in row {satir}, column {sutun} exceeds Excel’s cell limit (32,767 characters). Shorten the cell and choose the file again. | `{satir}`, `{sutun}` | Kesin (27 Aralık) |
| `web:hata.hucreSatir` | hata kutusu | {satir}. satırdaki bir hücre Excel'in hücre sınırını (32.767 karakter) aşıyor. Hücreyi kısaltıp dosyayı yeniden seçin. | A cell in row {satir} exceeds Excel’s cell limit (32,767 characters). Shorten the cell and choose the file again. | `{satir}` | Kesin (27 Aralık) |
| `web:hata.ondalikCeliski` | hata kutusu | “{sutun}” sütununda bazı sayılar ondalık için nokta, bazıları virgül kullanıyor; bu bilgiyi kapatın ya da dosyayı düzeltin. | In the “{sutun}” column some numbers use a point and others a comma as the decimal separator; turn this variable off or fix the file. | `{sutun}` | Kesin (27 Aralık) |
| `web:hata.ondalikBelirsiz` | hata kutusu | “{sutun}” sütunundaki sayıların nasıl okunacağı belirsiz; Bilgiler ekranında bu sütun için bir seçim yapın. | It is unclear how to read the numbers in the “{sutun}” column; make a choice for this column on the Variables screen. | `{sutun}` | Kesin (27 Aralık) |
| `web:hata.grupCokKucuk` | hata kutusu | Gruplar {nT} ve {nC} kişi olarak ayarlanmış; her grupta en az 2 kişi olmalı. Grup büyüklüklerini artırın. | The groups are set to {nT} people and {nC} people; each group needs at least 2 people. Make the groups larger. | `{nT}`, `{nC}` | Kesin (27 Aralık) · EN tekil–çoğul |
| `web:hata.grupBuyukluguAsimi` | hata kutusu | Gruplar {nT} ve {nC} kişi olarak ayarlanmış; toplam {toplam} kişi, gruplara alınabilecek {n} kişiyi aşıyor. Grup büyüklüklerini azaltın. | The groups are set to {nT} people and {nC} people; the total of {toplam} people is more than the {n} people who can be assigned. Make the groups smaller. | `{nT}`, `{nC}`, `{toplam}`, `{n}` | Kesin (27 Aralık) · EN tekil–çoğul |
| `web:hata.sayfaYok` | hata kutusu | “{trAd}” / “{enAd}” sayfası yok | Sheet “{enAd}” / “{trAd}” is missing | `{trAd}`, `{enAd}` | Kesin (27 Aralık) |
| `web:hata.azamiCekim05` | hata kutusu | Yeterince dengeli gruplar bulunamadı. Az kişili seçeneği ya da boş hücresi olan bilgileri kapatmayı deneyin. | No sufficiently balanced groups were found. Try turning off variables that have small categories or empty cells. | — | Kesin (27 Aralık) |
| `core:hata.azami_cekim_05` | yalnız test | Yeterince dengeli gruplar bulunamadı. Az kişili seçeneği ya da boş hücresi olan bilgileri kapatmayı deneyin. | No sufficiently balanced groups were found. Try turning off variables that have small categories or empty cells. | — | Kesin (27 Aralık) |
| `web:hata.parametrelerBirdenCok` | hata kutusu | Equiset ayarları birden çok sayfada var: {liste}. Yalnızca birini bırakıp öbürlerini silin ve dosyayı yeniden seçin. | This file has Equiset settings on more than one sheet: {liste}. Keep only one of them, delete the others and choose the file again. | `{liste}` | Kesin (27 Aralık) · **K3** |

### 2.4 `teknik` (Ayrıntı)

Yer: hata kutusu, Ayrıntı · wasm-client.ts, worker.ts.

| Anahtar | Yer | TR (kesin, harfiyen) | EN (kesin) | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `web:teknik.isIptal` | Ayrıntı | İş iptal edildi | Job canceled | — | Kesin (28 Aralık) |
| `web:teknik.atamaSuruyor` | Ayrıntı | Bir atama zaten çalışıyor | An assignment is already running | — | Kesin (27 Aralık) |
| `web:teknik.zamanAsimi` | Ayrıntı | Worker {ms} ms içinde hazır olmadı | Worker was not ready within {ms} ms | `{ms}` | Kesin (27 Aralık) |
| `web:teknik.kullanilamaz` | Ayrıntı | Worker kullanılamaz ({kod}): {ayrinti} | Worker unavailable ({kod}): {ayrinti} | `{kod}`, `{ayrinti}` | Kesin (27 Aralık) |
| `web:teknik.sonucCozulemedi` | Ayrıntı | Atama sonucu çözülemedi: {neden} | Assignment result could not be decoded: {neden} | `{neden}` | Kesin (27 Aralık) |
| `web:teknik.workerHatasi` | Ayrıntı | Worker hatası | Worker error | — | Kesin (27 Aralık) |
| `web:teknik.yanitCozulemedi` | Ayrıntı | messageerror: Worker yanıtı çözülemedi | messageerror: Worker response could not be decoded | — | Kesin (27 Aralık) |
| `web:teknik.analizYok` | Ayrıntı | Önce analizKur ile bir sayfa kurulmalı | A sheet must be set up with analizKur first | — | Kesin (27 Aralık) |

### 2.5 Çekirdek `ayrinti` (Ayrıntı)

Yer: hata kutusu, Ayrıntı · error.rs.

| Anahtar | Yer | TR (kesin, harfiyen) | EN (kesin) | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `core:ayrinti.sayfa` | Ayrıntı | sayfa: {s} | sheet: {s} | `{s}` | Kesin (27 Aralık) |
| `core:ayrinti.baslik_satiri` | Ayrıntı | satır: {satir}, son satır: {son_satir} | row: {satir}, last row: {son_satir} | `{satir}`, `{son_satir}` | Kesin (27 Aralık) |
| `core:ayrinti.sutunlar` | Ayrıntı | sütunlar: {adlar} | columns: {adlar} | `{adlar}` | Kesin (27 Aralık) |
| `core:ayrinti.surum` | Ayrıntı | sürüm: {surum}, desteklenen: {desteklenen} | version: {surum}, supported: {desteklenen} | `{surum}`, `{desteklenen}` | Kesin (27 Aralık) |
| `core:ayrinti.azami_cekim` | Ayrıntı | çekim: {cekim}, r: {r}, K: {k}, N: {n} | draws: {cekim}, r: {r}, K: {k}, N: {n} | `{cekim}`, `{r}`, `{k}`, `{n}` | Kesin (27 Aralık) |
| `core:ayrinti.ondalik_celiski` | Ayrıntı | sütun: {sutun}; nokta örnekleri: {nokta}; virgül örnekleri: {virgul} | column: {sutun}; examples with a point: {nokta}; examples with a comma: {virgul} | `{sutun}`, `{nokta}`, `{virgul}` | Kesin (27 Aralık) |
| `core:ayrinti.ondalik_belirsiz` | Ayrıntı | sütun: {sutun}; örnekler: {ornekler} | column: {sutun}; examples: {ornekler} | `{sutun}`, `{ornekler}` | Kesin (27 Aralık) |
| `core:ayrinti.degisken_sayisi` | Ayrıntı | kodlanmış değişken sayısı: {k}, sınır: {sinir}; çok seçenekli sütunlarda az kişili seçenekleri birleştirin | encoded variables: {k}, limit: {sinir}; merge small categories in columns with many categories | `{k}`, `{sinir}` | Kesin (27 Aralık) |
| `core:ayrinti.matris` | Ayrıntı | katılımcı: {n}, değişken: {k}; hücre sayısı en çok 10.000.000 olabilir | participants: {n}, variables: {k}; the number of cells can be at most 10,000,000 | `{n}`, `{k}` | Kesin (27 Aralık) |
| `core:ayrinti.hucre` | Ayrıntı | satır: {satir}, sütun: {sutun}, uzunluk: {uzunluk} | row: {satir}, column: {sutun}, length: {uzunluk} | `{satir}`, `{sutun}`, `{uzunluk}` | Kesin (27 Aralık) |
| `core:ayrinti.olusturma_zamani` | Ayrıntı | Oluşturulma zamanı geçerli aralıkta değil (1900–9999) | Creation time is outside the valid range (1900–9999) | — | Kesin (27 Aralık) |
| `core:ayrinti.kimlik_listede_yok` | Ayrıntı | Kişileri tanıtan sütun ({k}) sütun listesinde yok | The column identifying participants ({k}) is not in the column list | `{k}` | Kesin (27 Aralık) |
| `core:ayrinti.kimlik_dengelenemez` | Ayrıntı | {sutun}: kişileri tanıtan sütun dengelenemez | {sutun}: the column identifying participants cannot be balanced | `{sutun}` | Kesin (27 Aralık) |
| `core:ayrinti.kimlik_orantili_dagitilamaz` | Ayrıntı | {sutun}: kişileri tanıtan sütun orantılı dağıtılamaz | {sutun}: the column identifying participants cannot be distributed proportionally | `{sutun}` | Kesin (27 Aralık) |
| `core:ayrinti.orantili_secenekli_olmali` | Ayrıntı | {sutun}: orantılı dağıtılan bilgi seçenekli olmalı | {sutun}: a proportionally distributed variable must be categorical | `{sutun}` | Kesin (27 Aralık) |
| `core:ayrinti.orantili_dengelenmeli` | Ayrıntı | {sutun}: orantılı dağıtılan bilgi dengelenmeli | {sutun}: a proportionally distributed variable must be balanced | `{sutun}` | Kesin (27 Aralık) |
| `core:ayrinti.kullanilamaz_dengelenemez` | Ayrıntı | {sutun}: kullanılamaz bilgi dengelenemez | {sutun}: an unusable variable cannot be balanced | `{sutun}` | Kesin (27 Aralık) |
| `core:ayrinti.turu_bilinmeyen_dengelenemez` | Ayrıntı | {sutun}: türü bilinmeyen ya da kullanılamaz bilgi dengelenemez | {sutun}: a variable of unknown type or an unusable variable cannot be balanced | `{sutun}` | Kesin (27 Aralık) |
| `core:ayrinti.etiket_bos` | Ayrıntı | Grup etiketi boş olamaz | Group label cannot be empty | — | Kesin (27 Aralık) |
| `core:ayrinti.etiketler_ayni` | Ayrıntı | Grup etiketleri aynı olamaz | Group labels cannot be the same | — | Kesin (27 Aralık) |
| `core:ayrinti.etiket_cok_uzun` | Ayrıntı | Deney ‖ Kontrol ‖ {ad} grubu etiketi çok uzun ({birim} karakter); en çok {sinir} karakter olabilir | Treatment ‖ Control ‖ {ad} group label is too long ({birim} characters); it can be at most {sinir} characters | `{ad}`, `{birim}`, `{sinir}` | Kesin (27 Aralık) |
| `core:ayrinti.etiket_ayrilmis` | Ayrıntı | Grup etiketi "{deger}" olamaz (atanmayan katılımcılar için ayrılmıştır) | Group label cannot be "{deger}" (reserved for unassigned participants) | `{deger}` | Kesin (27 Aralık) |
| `core:ayrinti.duzey_cok_birlestirmede` | Ayrıntı | {sutun}: "{duzey}" düzeyi birden fazla birleştirmede ({onceki}, {hedef}) | {sutun}: category "{duzey}" is in more than one merge ({onceki}, {hedef}) | `{sutun}`, `{duzey}`, `{onceki}`, `{hedef}` | Kesin (27 Aralık) |
| `core:ayrinti.zincirleme_birlestirme` | Ayrıntı | {sutun}: zincirleme birleştirme; "{duzey}" hem hedef hem kaynak | {sutun}: chained merge; "{duzey}" is both a target and a source | `{sutun}`, `{duzey}` | Kesin (27 Aralık) |
| `core:ayrinti.duzey_veride_yok` | Ayrıntı | Birleştirilecek düzey veride yok: {duzey} | Category to merge is not in the data: {duzey} | `{duzey}` | Kesin (27 Aralık) |
| `core:ayrinti.tohum_gecersiz` | Ayrıntı | tohum geçersiz: {s} | invalid seed: {s} | `{s}` | Kesin (27 Aralık) |
| `core:ayrinti.baslik_yinelenmis` | Ayrıntı | başlık yinelenmiş: {baslik} | duplicate header: {baslik} | `{baslik}` | Kesin (27 Aralık) |
| `core:ayrinti.birden_fazla_kimlik` | Ayrıntı | birden fazla kimlik sütunu: {adlar} | more than one ID column: {adlar} | `{adlar}` | Kesin (27 Aralık) |
| `core:ayrinti.sablonda_birden_fazla_kimlik` | Ayrıntı | Şablonda birden fazla kimlik sütunu var: {adlar} | The template has more than one ID column: {adlar} | `{adlar}` | Kesin (27 Aralık) |
| `core:ayrinti.config_yok` | Ayrıntı | config yok | config is missing | — | Kesin (27 Aralık) |
| `core:ayrinti.sablon_surumu_yok` | Ayrıntı | sablon_surumu yok ya da sayı değil | sablon_surumu is missing or not a number | — | Kesin (27 Aralık) |
| `core:ayrinti.gecersiz_sablon_surumu` | Ayrıntı | geçersiz sablon_surumu: {surum} | invalid sablon_surumu: {surum} | `{surum}` | Kesin (27 Aralık) |
| `core:ayrinti.gecersiz_bicim_surumu` | Ayrıntı | geçersiz bicim_surumu: {surum} | invalid bicim_surumu: {surum} | `{surum}` | Kesin (27 Aralık) |
| `core:ayrinti.gecersiz_durum` | Ayrıntı | atama tamamlandı; yeni atama için yeni bir Atayici oluşturun | assignment finished; create a new allocator for a new assignment | — | Kesin (27 Aralık) |
| `core:ayrinti.parametreler_sayfasi_yok` | Ayrıntı | Equiset ayar sayfası bulunamadı: hiçbir sayfanın A sütununda hem {anahtar} hem {onek}… satırı yok (varsayılan adlar: {adlar}) | No Equiset settings sheet was found: no sheet has both a {anahtar} row and a {onek}… row in column A (default names: {adlar}) | `{anahtar}`, `{onek}`, `{adlar}` | Kesin (27 Aralık) · **K4** |
| `core:ayrinti.parametreler_birden_cok` | Ayrıntı | birden çok Equiset ayar sayfası: {adlar} | more than one Equiset settings sheet: {adlar} | `{adlar}` | Kesin (27 Aralık) · **K3** |
| `core:ayrinti.dosya_acilamadi` | Ayrıntı | dosya açılamadı: {e} | file could not be opened: {e} | `{e}` | Kesin (27 Aralık) |
| `core:ayrinti.sayfa_okunamadi` | Ayrıntı | "{ad}" sayfası okunamadı: {e} | sheet "{ad}" could not be read: {e} | `{ad}`, `{e}` | Kesin (27 Aralık) |
| `core:ayrinti.gecersiz_parca_adi` | Ayrıntı | geçersiz parça adı: {a} | invalid part name: {a} | `{a}` | Kesin (27 Aralık) |
| `core:ayrinti.parca_metin_degil` | Ayrıntı | {a} parçası metin değil | part {a} is not text | `{a}` | Kesin (27 Aralık) |
| `core:ayrinti.parca_yinelenmis` | Ayrıntı | {a} parçası yinelenmiş | part {a} is duplicated | `{a}` | Kesin (27 Aralık) |
| `core:ayrinti.parca_yok` | Ayrıntı | yapılandırma JSON'u parçası yok | no configuration JSON part | — | Kesin (27 Aralık) |
| `core:ayrinti.parca_eksik` | Ayrıntı | {ad} parçası eksik (kesintili numara) | part {ad} is missing (numbering has a gap) | `{ad}` | Kesin (27 Aralık) |
| `core:ayrinti.bicim_surumu_yok` | Ayrıntı | bicim_surumu yok ya da sayı değil | bicim_surumu is missing or not a number | — | Kesin (27 Aralık) |
| `core:ayrinti.tohum_serde` | Ayrıntı | geçersiz yapılandırma: tohum geçersiz: {s} | invalid configuration: invalid seed: {s} | `{s}` | Kesin (27 Aralık) |
| `core:ayrinti.duzey_bekleniyor` | Ayrıntı | metin ya da {"ozel": "diger" \| "eksik" \| "dogru" \| "yanlis"} | a string or {"ozel": "diger" \| "eksik" \| "dogru" \| "yanlis"} | — | Kesin (27 Aralık) |
| `core:ayrinti.birlestirme` | Ayrıntı | birleştirme | merge | — | Kesin (27 Aralık) |
| `core:ayrinti.sutun_sayisi_uyusmuyor` | Ayrıntı | sütun sayısı uyuşmuyor: yapılandırmada {yapilandirma}, sayfada {sayfa} | number of columns does not match: {yapilandirma} in the configuration, {sayfa} in the sheet | `{yapilandirma}`, `{sayfa}` | Kesin (27 Aralık) |
| `core:ayrinti.sutun_uyusmuyor` | Ayrıntı | {sira}. sütun: yapılandırmada "{yapilandirma}", dosyada "{dosya}" | column {sira}: "{yapilandirma}" in the configuration, "{dosya}" in the file | `{sira}`, `{yapilandirma}`, `{dosya}` | Kesin (27 Aralık) |
| `core:ayrinti.sonlu_degil` | Ayrıntı | (kök) ‖ sonlu olmayan sayı ({x}) yolu: {yer} | (root) ‖ non-finite number ({x}) at path: {yer} | `{x}`, `{yer}` | Kesin (27 Aralık) |
| `core:ayrinti.sonlu_degil_adli` | Ayrıntı | {ad}: {ileti} | {ad}: {ileti} | `{ad}`, `{ileti}` | Kesin (27 Aralık) · TR = EN |
| `core:ayrinti.sonuc_sonlu_degil` | Ayrıntı | sonuç: {ileti} | result: {ileti} | `{ileti}` | Kesin (27 Aralık) |
| `core:ayrinti.denge_sonlu_degil` | Ayrıntı | denge: sonlu olmayan değer: satirlar[{satir}].{yol} | balance: non-finite value: satirlar[{satir}].{yol} | `{satir}`, `{yol}` | Kesin (27 Aralık) |
| `core:ayrinti.ic_tabaka_kisi_tasti` | Ayrıntı | tabakalama: kişi sayısı taştı | stratification: person count overflow | — | Kesin (27 Aralık) · iç hata |
| `core:ayrinti.ic_tabaka_grup_buyuklugu` | Ayrıntı | tabakalama: grup büyüklükleri geçersiz | stratification: invalid group sizes | — | Kesin (27 Aralık) · iç hata |
| `core:ayrinti.ic_tabaka_anahtar_sayisi` | Ayrıntı | tabakalama: tabaka anahtarı sayısı kişi sayısıyla uyuşmuyor | stratification: number of stratum keys does not match number of persons | — | Kesin (27 Aralık) · iç hata |
| `core:ayrinti.ic_tabaka_sutunu_eksik` | Ayrıntı | tabakalama: tabaka sütunu eksik | stratification: stratum column missing | — | Kesin (27 Aralık) · iç hata |
| `core:ayrinti.ic_tabaka_degiskeni_yok` | Ayrıntı | tabakalama: tabaka değişkeni yok | stratification: stratum variable missing | — | Kesin (27 Aralık) · iç hata |
| `core:ayrinti.ic_tabaka_duzey_dizini` | Ayrıntı | tabakalama: düzey dizini aralık dışı | stratification: category index out of range | — | Kesin (27 Aralık) · iç hata |
| `core:ayrinti.ic_tabaka_ozgun_degil` | Ayrıntı | tabakalama: katılınan tabaka özgün değil | stratification: joined stratum is not an original stratum | — | Kesin (27 Aralık) · iç hata |
| `core:ayrinti.ic_tabaka_sayisi_tasti` | Ayrıntı | tabakalama: tabaka sayısı taştı | stratification: stratum count overflow | — | Kesin (27 Aralık) · iç hata |
| `core:ayrinti.ic_tabaka_dongu` | Ayrıntı | tabakalama: döngü ilerlemiyor | stratification: loop makes no progress | — | Kesin (27 Aralık) · iç hata |
| `core:ayrinti.ic_olcut_veri_boyutu` | Ayrıntı | ölçüt: veri boyutu planla uyuşmuyor | criterion: data size does not match the plan | — | Kesin (27 Aralık) · iç hata |
| `core:ayrinti.ic_olcut_tabaka_maskesi` | Ayrıntı | ölçüt: tabaka sütunu maskesi K ile uyuşmuyor | criterion: stratum column mask does not match K | — | Kesin (27 Aralık) · iç hata |
| `core:ayrinti.ic_olcut_yetersiz` | Ayrıntı | ölçüt: yetersiz katılımcı | criterion: too few participants | — | Kesin (27 Aralık) · iç hata |
| `core:ayrinti.ic_olcut_plan` | Ayrıntı | ölçüt: geçersiz tabaka planı | criterion: invalid stratum plan | — | Kesin (27 Aralık) · iç hata |
| `core:ayrinti.ic_denge_grup_sayisi` | Ayrıntı | denge: grup sayısı kişi sayısı değil | balance: number of groups is not the number of persons | — | Kesin (27 Aralık) · iç hata |
| `core:ayrinti.ic_denge_sutun_yok` | Ayrıntı | denge: değişken sütunu yapılandırmada yok | balance: variable column not in the configuration | — | Kesin (27 Aralık) · iç hata |
| `core:ayrinti.ic_kapali_atanmamis` | Ayrıntı | kapalı: düzeyi atanmamış kişi | not balanced: person without a category | — | Kesin (27 Aralık) · iç hata |
| `core:ayrinti.ic_ozdeger_boyut` | Ayrıntı | özdeğer ayrışımı: boyut uyuşmuyor | eigendecomposition: size mismatch | — | Kesin (27 Aralık) · iç hata |
| `core:ayrinti.ic_ozdeger_sonlu` | Ayrıntı | özdeğer ayrışımı: sonlu olmayan değer | eigendecomposition: non-finite value | — | Kesin (27 Aralık) · iç hata |
| `core:ayrinti.ic_ozdeger_yakinsamadi` | Ayrıntı | özdeğer ayrışımı yakınsamadı | eigendecomposition did not converge | — | Kesin (27 Aralık) · iç hata |
| `core:ayrinti.ic_tabaka_degeri_atanmamis` | Ayrıntı | Tabaka değeri atanmamış kişi | Person without a stratum value | — | Kesin (27 Aralık) · iç hata |
| `core:ayrinti.ic_kodlama_sutun_tasti` | Ayrıntı | kodlama: sütun sayısı taştı | encoding: column count overflow | — | Kesin (27 Aralık) · iç hata |
| `core:ayrinti.ic_kodlama_satir_tasti` | Ayrıntı | kodlama: satır sayısı taştı | encoding: row count overflow | — | Kesin (27 Aralık) · iç hata |

## 3. Excel

Makine için yazılan her şey dilden bağımsızdır: Parametreler'in A sütunundaki anahtarlar (`bicim_surumu`, `tohum`,
`yapilandirma_json_N` …) ve JSON alan adları bu tabloda yoktur, çevrilmez (spec §4.4). Sonuç dosyasının sayfa
adları, sütun başlıkları, açıklamaları, test adları ve hücre değerleri (3.3) dosyanın dilinde yazılır (`config.dil`;
Görev 13).

### 3.1 Sayfa adları

Yer: sonuç dosyası, sayfa adı · io/sonuc.rs, io/sayfa.rs. Okuyucu bir görevin sayfasını eşlemedeki ad, Türkçe ad,
İngilizce ad sırasıyla arar (spec §4.2).

| Anahtar | Yer | TR (kesin, harfiyen) | EN (kesin) | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `core:sayfa.atama` | sekme adı | Atama | Assignment | — | Kesin (27 Aralık) |
| `core:sayfa.denge` | sekme adı | Denge raporu | Balance report | — | Kesin (27 Aralık) |
| `core:sayfa.parametreler` | sekme adı | Parametreler | Parameters | — | Kesin (27 Aralık) |
| `core:sayfa.apa_tr` | sekme adı | APA Tablo | APA Tablo | — | Kesin (27 Aralık) · TR = EN · her dilde aynı |
| `core:sayfa.apa_en` | sekme adı | APA Table | APA Table | — | Kesin (27 Aralık) · TR = EN · her dilde aynı |

v0.5.0 analiz Excel'inin beş sayfa adı (`core:sayfa.ozet`, `ayrilma`, `analiz_denge`, `tabakalar`, `dagilim`) ve
`core:analiz.*` anahtarları analiz metin tablosundadır (`2026-12-21-v050-analiz-metinleri.md`; Görev 20d).

### 3.2 Atama sayfasının sütun başlıkları

Yer: sonuç dosyası · io/sonuc.rs. Eklenen sütunun adı girdi başlıklarıyla çakışırsa `excel.atama_eki` kullanılır
(K11; başlıklarla birlikte dosyanın dilinde, Görev 13). Çakışma da dosyanın dilindeki adlarla denetlenir.

| Anahtar | Yer | TR (kesin, harfiyen) | EN (kesin) | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `core:excel.satir_no` | Atama | Satır no | Row number | — | Kesin (27 Aralık) · **donmuş ad, okuyucu tanır** (K7) |
| `core:excel.grup` | Atama | Grup | Group | — | Kesin (27 Aralık) · **donmuş ad, okuyucu tanır** (K7) |
| `core:excel.tabaka` | Atama | Tabaka | Stratum | — | Kesin (27 Aralık) · **donmuş ad, okuyucu tanır** (K7) |
| `core:excel.neden` | Atama | Atanmama nedeni | Reason not assigned | — | Kesin (27 Aralık) · **donmuş ad, okuyucu tanır** (K7) |
| `core:excel.atama_eki` | Atama | {ad} (atama) ‖ {ad} (atama {n}) | {ad} (assignment) ‖ {ad} (assignment {n}) | `{ad}`, `{n}` | Kesin (27 Aralık) · **donmuş ad, okuyucu tanır** (K7) · **K11** |

### 3.3 Makine değerleri (hücreler)

Yer: sonuç dosyası, hücre değeri · io/sonuc.rs, strata.rs, levels.rs, balance.rs. Dosyada dosyanın dilindeki ad
yazılır; okuyucu iki dili de tanır (spec §4.3, `metin::TANINAN`).

| Anahtar | Yer | TR (kesin, harfiyen) | EN (kesin) | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `core:deger.atanmadi` | hücre | Atanmadı | Not assigned | — | Kesin (27 Aralık) · **donmuş ad, okuyucu tanır** (K7) |
| `core:deger.eksik_veri` | hücre | Eksik veri | Missing data | — | Kesin (27 Aralık) · **donmuş ad, okuyucu tanır** (K7) |
| `core:deger.secilmedi` | hücre | Rastgele seçilmedi | Left out at random | — | Kesin (27 Aralık) · **donmuş ad, okuyucu tanır** (K7) |
| `core:deger.tum_katilimcilar` | hücre | Tüm katılımcılar | All participants | — | Kesin (27 Aralık) · **donmuş ad, okuyucu tanır** (K7) |
| `core:deger.az_kisili` | hücre | Az kişili seçenekler | Small categories | — | Kesin (27 Aralık) · **donmuş ad, okuyucu tanır** (K7) |
| `core:deger.az_kisili_arti` | hücre | Az kişili seçenekler + {etiket} | Small categories + {etiket} | `{etiket}` | Kesin (27 Aralık) · **donmuş ad, okuyucu tanır** (K7) |
| `core:deger.diger` | hücre | Diğer | Other | — | Kesin (27 Aralık) · **donmuş ad, atamayı etkiler** (K7) |
| `core:deger.eksik` | hücre | Eksik | Missing | — | Kesin (27 Aralık) · **donmuş ad, atamayı etkiler** (K7) |
| `core:deger.dogru` | hücre | DOĞRU | TRUE | — | Kesin (27 Aralık) · **donmuş ad, atamayı etkiler** (K7) |
| `core:deger.yanlis` | hücre | YANLIŞ | FALSE | — | Kesin (27 Aralık) · **donmuş ad, atamayı etkiler** (K7) |
| `core:deger.gosterge` | hücre | Eksik: {baslik} | Missing: {baslik} | `{baslik}` | Kesin (27 Aralık) · **donmuş ad, okuyucu tanır** (K7) |

### 3.4 Denge raporu ve Parametreler: sütun başlıkları, test adları

Yer: sonuç dosyası · io/sonuc.rs.

| Anahtar | Yer | TR (kesin, harfiyen) | EN (kesin) | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `core:excel.anahtar` | Denge, Param. | Anahtar | Key | — | Kesin (27 Aralık) |
| `core:excel.ayar` | Denge, Param. | Ayar | Setting | — | Kesin (27 Aralık) |
| `core:excel.deger` | Denge, Param. | Değer | Value | — | Kesin (27 Aralık) |
| `core:excel.degisken` | Denge, Param. | Değişken | Variable | — | Kesin (27 Aralık) |
| `core:excel.duzey` | Denge, Param. | Düzey | Category | — | Kesin (27 Aralık) |
| `core:excel.deney` | Denge, Param. | Deney | Treatment | — | Kesin (27 Aralık) |
| `core:excel.kontrol` | Denge, Param. | Kontrol | Control | — | Kesin (27 Aralık) |
| `core:excel.smd_isareti` | Denge, Param. | \|SMD\| ≥ 0,1 | \|SMD\| ≥ 0.1 | — | Kesin (27 Aralık) |
| `core:excel.p_degeri` | Denge, Param. | p-değeri | p-value | — | Kesin (27 Aralık) |
| `core:excel.eksik_dk` | Denge, Param. | Eksik (D/K) | Missing (T/C) | — | Kesin (27 Aralık) |
| `core:excel.welch_t` | Denge, Param. | Welch t | Welch t | — | Kesin (27 Aralık) · TR = EN |
| `core:excel.ki_kare` | Denge, Param. | Ki-kare | Chi-square | — | Kesin (27 Aralık) |
| `core:excel.fisher_kesin` | Denge, Param. | Fisher kesin | Fisher exact | — | Kesin (27 Aralık) |
| `core:excel.permutasyon` | Denge, Param. | Permütasyon (10.000) | Permutation (10,000) | — | Kesin (27 Aralık) |
| `core:excel.kisaltma_soneki` | Denge, Param. | ␣… (kısaltıldı; tam değer yapılandırma JSON'unda) | ␣… (shortened; full value in the configuration JSON) | — | Kesin (27 Aralık) |
| `core:excel.eksik_gostergesi` | Denge, Param. | {baslik} (eksik göstergesi) | {baslik} (missing indicator) | `{baslik}` | Kesin (27 Aralık) |

### 3.5 Parametreler ve Denge raporu: Ayar sütunu (açıklamalar)

Yer: sonuç dosyası · io/sonuc.rs. B sütunundaki açıklamalar; A sütunundaki anahtarlar değişmez.

| Anahtar | Yer | TR (kesin, harfiyen) | EN (kesin) | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `core:excel.m` | Param., Denge | Dengesizlik ölçütü (M) | Imbalance criterion (M) | — | Kesin (27 Aralık) |
| `core:excel.a` | Param., Denge | Eşik (a) | Threshold (a) | — | Kesin (27 Aralık) |
| `core:excel.r` | Param., Denge | Ölçüt sıra sayısı (r) | Criterion rank (r) | — | Kesin (27 Aralık) |
| `core:excel.k` | Param., Denge | Değişken sütun sayısı (k) | Number of variable columns (k) | — | Kesin (27 Aralık) |
| `core:excel.p_a` | Param., Denge | Kabul olasılığı (nominal, χ² yaklaşımı) | Acceptance probability (nominal, χ² approximation) | — | Kesin (27 Aralık) |
| `core:excel.cekim` | Param., Denge | Çekim sayısı | Number of draws | — | Kesin (27 Aralık) |
| `core:excel.n_t` | Param., Denge | Deney grubu büyüklüğü | Treatment group size | — | Kesin (27 Aralık) |
| `core:excel.n_c` | Param., Denge | Kontrol grubu büyüklüğü | Control group size | — | Kesin (27 Aralık) |
| `core:excel.bicim_surumu` | Param., Denge | Biçim sürümü | Format version | — | Kesin (27 Aralık) |
| `core:excel.arac_surumu` | Param., Denge | Araç sürümü | Tool version | — | Kesin (27 Aralık) |
| `core:excel.dil` | Param., Denge | Dosyanın dili | File language | — | Kesin (27 Aralık) |
| `core:excel.sayfalar` | Param., Denge | Sayfa adları (görev → ad) | Sheet names (role → name) | — | Kesin (27 Aralık) |
| `core:excel.olusturma_zamani` | Param., Denge | Oluşturma zamanı (UTC) | Creation time (UTC) | — | Kesin (27 Aralık) |
| `core:excel.girdi_dosyasi` | Param., Denge | Girdi dosyası | Input file | — | Kesin (27 Aralık) |
| `core:excel.girdi_sayfasi` | Param., Denge | Girdi sayfası | Input sheet | — | Kesin (27 Aralık) |
| `core:excel.baslik_satiri` | Param., Denge | Başlık satırı | Header row | — | Kesin (27 Aralık) |
| `core:excel.girdi_sha256` | Param., Denge | Girdi dosyası SHA-256 | Input file SHA-256 | — | Kesin (27 Aralık) |
| `core:excel.veri_ozeti_toplam` | Param., Denge | Veri özeti (toplam) SHA-256 | Data digest (total) SHA-256 | — | Kesin (27 Aralık) |
| `core:excel.tohum` | Param., Denge | Başlangıç sayısı | Seed | — | Kesin (27 Aralık) |
| `core:excel.k_etkin_denge` | Param., Denge | Etkin değişken sütun sayısı (denge) | Effective number of variable columns (balance) | — | Kesin (27 Aralık) |
| `core:excel.r_denge` | Param., Denge | Ölçüt sıra sayısı (denge) | Criterion rank (balance) | — | Kesin (27 Aralık) |
| `core:excel.sabit_sutunlar` | Param., Denge | Sabit sütunlar | Constant columns | — | Kesin (27 Aralık) |
| `core:excel.eksik_ortalama` | Param., Denge | Eksik veri: ortalama ve eksik göstergesi | Missing data: mean and missing indicator | — | Kesin (27 Aralık) |
| `core:excel.eksik_disarida` | Param., Denge | Eksik veri: eksik satırlar dışarıda | Missing data: rows with missing values excluded | — | Kesin (27 Aralık) |
| `core:excel.n_toplam` | Param., Denge | Toplam satır sayısı | Total number of rows | — | Kesin (27 Aralık) |
| `core:excel.n_uygun` | Param., Denge | Uygun katılımcı sayısı | Number of eligible participants | — | Kesin (27 Aralık) |
| `core:excel.etiket_deney` | Param., Denge | Deney grubu etiketi | Treatment group label | — | Kesin (27 Aralık) |
| `core:excel.etiket_kontrol` | Param., Denge | Kontrol grubu etiketi | Control group label | — | Kesin (27 Aralık) |
| `core:excel.tabakalama_istenmedi` | Param., Denge | Tabakalama: istenmedi | Stratification: not requested | — | Kesin (27 Aralık) |
| `core:excel.tabakalama_devre_disi` | Param., Denge | Tabakalama: istendi, devre dışı kaldı | Stratification: requested but could not be applied | — | Kesin (27 Aralık) |
| `core:excel.tabakalama_etkin` | Param., Denge | Tabakalama: etkin | Stratification: active | — | Kesin (27 Aralık) |
| `core:excel.atama_basliklari` | Param., Denge | Atama sayfası başlıkları | Assignment sheet headers | — | Kesin (27 Aralık) |
| `core:excel.yapilandirma_parcasi` | Param., Denge | Yapılandırma JSON'u, parça {sira}/{sayi} — parçalar sırayla art arda birleştirilir | Configuration JSON, part {sira}/{sayi} — concatenate the parts in order | `{sira}`, `{sayi}` | Kesin (27 Aralık) |

## 4. APA

### 4.1 APA sayfaları

Yer: "APA Tablo"/"APA Table" sayfaları · apa/. TR ve EN metinler v0.3.1'de kesinleşti
(`2026-12-20-v031-metin-tablosu.md`, "Kararlar") ve değişmedi.

| Anahtar | Yer | TR (kesin, harfiyen) | EN (kesin) | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `core:apa.karar_baslik` | APA sayfaları | Karar | Decision | — | Kesin (27 Aralık) |
| `core:apa.karar_anlamli` | APA sayfaları | Fark anlamlı | Significant | — | Kesin (27 Aralık) |
| `core:apa.karar_anlamsiz` | APA sayfaları | Fark anlamlı değil | Not significant | — | Kesin (27 Aralık) |
| `core:apa.sayi_satiri` | APA sayfaları | , Ort. (SS) | , *M* (*SD*) | — | Kesin (27 Aralık) |
| `core:apa.not_eksik` | APA sayfaları | Özetler, ilgili bilgisi olan katılımcılarla hesaplanmıştır. | Summaries were computed from participants with available data. | — | Kesin (27 Aralık) |
| `core:apa.dipnot_kapali` | APA sayfaları | Bu değişkenler dengelemede kullanılmamıştır. | These variables were not used for balancing. | — | Kesin (27 Aralık) |
| `core:apa.not_p` | APA sayfaları | Gruplar yeniden rastgeleleme ile oluşturulduğu için *p* değerleri betimleyicidir; dengeyi SMD gösterir. Dengelenen değişkenlerde *p* değerleri yükselme eğilimindedir; dengelemede kullanılmayan değişkenlerde ise gerçek bir fark olmasa da testlerin yaklaşık *α* oranında anlamlı çıkması beklenir. | Because groups were formed by rerandomization, *p* values are descriptive; balance is shown by the SMD. For balanced variables, *p* values tend to be high; for variables not used for balancing, about *α* of the tests are expected to be significant even when there is no true difference. | — | Kesin (27 Aralık) |
| `core:apa.numara` | APA sayfaları | Tablo 1 | Table 1 | — | Kesin (27 Aralık) |
| `core:apa.baslik` | APA sayfaları | {deney} ve {kontrol} Gruplarının Başlangıç Özellikleri | Baseline Characteristics of the {deney} and {kontrol} Groups | `{deney}`, `{kontrol}` | Kesin (27 Aralık) |
| `core:apa.degisken` | APA sayfaları | Değişken | Variable | — | Kesin (27 Aralık) |
| `core:apa.eksik` | APA sayfaları | Eksik | Missing | — | Kesin (27 Aralık) |
| `core:apa.fisher` | APA sayfaları | Fisher kesin testi | Fisher's exact test | — | Kesin (27 Aralık) |
| `core:apa.permutasyon` | APA sayfaları | permütasyon | permutation | — | Kesin (27 Aralık) |
| `core:apa.not_etiketi` | APA sayfaları | Not. | Note. | — | Kesin (27 Aralık) |
| `core:apa.not_smd` | APA sayfaları | SMD = standartlaştırılmış ortalama farkı ( | SMD = standardized mean difference ( | — | Kesin (27 Aralık) |
| `core:apa.not_smd_yonu` | APA sayfaları | ␣SMD > 0: {deney} grubunda daha yüksek. | ␣SMD > 0 indicates higher values in the {deney} group. | `{deney}` | Kesin (27 Aralık) |
| `core:apa.not_testler` | APA sayfaları | ␣Sürekli değişkenler Welch *t* testiyle, kategorik değişkenler ki-kare testiyle karşılaştırılmıştır. | ␣Continuous variables were compared with Welch's *t* test and categorical variables with the chi-square test. | — | Kesin (27 Aralık) |
| `core:apa.not_fisher` | APA sayfaları | ␣Beklenen frekansı 5'in altında hücre bulunan 2 × 2 tablolarda Fisher kesin testi kullanılmıştır. | ␣Fisher's exact test was used for 2 × 2 tables with expected cell frequencies below 5. | — | Kesin (27 Aralık) |
| `core:apa.not_permutasyon` | APA sayfaları | ␣Büyük tablolarda *p* değeri {sayi} permütasyonla hesaplanmıştır. | ␣For larger tables, *p* values were computed with {sayi} permutations. | `{sayi}` | Kesin (27 Aralık) |
| `core:apa.not_orantili_yapilamadi` | APA sayfaları | ␣Orantılı dağıtım yapılamadı. | ␣Stratified allocation was not possible. | — | Kesin (27 Aralık) |
| `core:apa.not_atanmayan` | APA sayfaları | ␣Gruplara alınmayan {sayi} kişi tabloya dahil değildir. | ␣Participants not assigned to a group (*n* = {sayi}) are not included in the table. | `{sayi}` | Kesin (27 Aralık) |
| `core:apa.dipnot_tabaka` | APA sayfaları | Bu değişkenler tabakalama için kullanılmıştır; her tabakada katılımcılar gruplara, grup büyüklükleriyle orantılı olarak dağıtılmıştır (yuvarlama nedeniyle en fazla bir kişilik fark olabilir). | These variables were used for stratification; within each stratum, participants were allocated in proportion to group sizes (allowing a difference of at most one participant due to rounding). | — | Kesin (27 Aralık) |

## 5. `ESIK_ULASILAMAZ` (K1)

Yer: hata kutusu · hatalar.ts (yönlendirme, kod görünmez); çekirdeğin aynı metinleri `crates/core/src/metin/{tr,en}.rs`
`hata.*` (`crates/core/tests/esik.rs`, `arayuz_metinleri_cekirdekle_ayni`: beş satır ve liste cümlesi iki dilde arayüzün metniyle
aynı); Ayrıntı · error.rs.

**Seçim** (`web/src/hatalar.ts`, `ESIK_ULASILAMAZ` satırı; alanlar çekirdekten, `HataAlanlari`):

| Satır | Ne zaman | Anahtar |
|---|---|---|
| R0 | `sutun` ya da `gosterge` yok (yedek) | `hata.metinler.ESIK_ULASILAMAZ` / `hata.esik_genel` |
| R1 | `gosterge` = eksik göstergesi (sayı sütununda boş hücre; yalnız «Gruplara al») | `hata.esikEksik` / `hata.esik_eksik` |
| R2 | `gosterge` = "Eksik" seçeneği (seçenekli sütunda boş hücre; yalnız «Gruplara al») | `hata.esikEksikSecenek` / `hata.esik_eksik_secenek` |
| R3a | başka bir seçenek ve `p05_yeter` doğru | `hata.esikSecenekHassasiyet` / `hata.esik_secenek_hassasiyet` |
| R3b | başka bir seçenek, öteki durumlar | `hata.esikSecenek` / `hata.esik_secenek` |
| + liste | engelleyen başka bilgiler de var (`diger_sutunlar` boş değil); R1–R3'ün sonuna boşlukla eklenir | `hata.esikDiger` / `hata.esik_diger` |

Görev 12b (proje sahibi, 27 Aralık 2026): denetim ilk engelleyen bilgide durmaz; bütün 0/1 sütunların sınırı
hesaplanır. İleti ilk engelleyen bilgiyi (kodlanmış sütun sırasıyla) adıyla söyler ve satır onun türüne göre seçilir.
Öteki engelleyen bilgilerin başlıkları `diger_sutunlar`'dadır (`HataAlanlari`, `CoreError::EsikUlasilamaz`; sütun
sırasıyla, yinelenmeden; aynı bilginin başka bir seçeneği listeye girmez). Liste `hatalar.ts`'te tırnaklı adlarla
kurulur; on bilgiden uzunsa `uyari.listeKalan` ("ve {n} tane daha" / "and {n} more") ile kısalır.

`p05_yeter` (`HataAlanlari`, `CoreError::EsikUlasilamaz`): engelleyen bütün göstergelerin sınırı pₐ = 0,05'teki eşiği
aşmıyor (`esik::esik_denetle`; aynı karşılaştırma, `ki_kare_yuzdelik(0,05; r)`). Seçili hassasiyet zaten 0,05 ise
sınırlar o eşiği aştığı için yanlıştır; engelleyenlerden biri 0,05'te de engelliyorsa yanlıştır. Böylece "0,05" önerisi
yalnızca bütün engelleri kaldıracakken yazılır. Testler: `tests/esik.rs` `r3a_sinir_iki_esik_arasinda` (sınır 0,01'deki
eşiğin üstünde, 0,05'tekinin altında; 0,05'te atama denetimden geçer), `r3b_sinir_iki_esigin_de_ustunde`,
`iki_engelleyen_bilgi_listelenir`, `biri_05te_cozulur_obur_cozulmez_r3b`, `ayni_bilginin_seceneklerinde_liste_bos`;
satır seçimi ve liste cümlesi `web/src/hatalar.test.ts`.

| Anahtar | Yer | TR (kesin, harfiyen) | EN (kesin) | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `web:hata.metinler.ESIK_ULASILAMAZ` | hata kutusu | Bir bilgi yüzünden hiçbir atama istenen dengeye ulaşamaz: o bilgideki bazı kişiler iki gruba yeterince eşit bölünemiyor. Az kişili seçeneği ya da boş hücresi olan bilgileri kapatmayı deneyin. | No assignment can reach the required balance because of one variable: some people in it cannot be split evenly enough between the two groups. Try turning off variables that have small categories or empty cells. | — | Kesin (27 Aralık) · **K1** |
| `web:hata.esikEksik` | hata kutusu | “{sutun}” bilgisi boş olan kişiler iki gruba yeterince eşit bölünemediği için hiçbir atama istenen dengeye ulaşamaz. Boş hücreleri doldurun, «Bilgisi eksik kişiler» için «Gruplara alma»yı seçin ya da bu bilgiyi kapatın. | No assignment can reach the required balance: the people with an empty “{sutun}” value cannot be split evenly enough between the two groups. Fill in the empty cells, choose “Exclude” under “People with missing information”, or turn this variable off. | `{sutun}` | Kesin (27 Aralık) · **K1** |
| `web:hata.esikEksikSecenek` | hata kutusu | “{sutun}” bilgisi boş olan kişiler (“Eksik” seçeneği) iki gruba yeterince eşit bölünemediği için hiçbir atama istenen dengeye ulaşamaz. Boş hücreleri doldurun, «Bilgisi eksik kişiler» için «Gruplara alma»yı seçin ya da bu bilgiyi kapatın. | No assignment can reach the required balance: the people with an empty “{sutun}” value (the “Missing” category) cannot be split evenly enough between the two groups. Fill in the empty cells, choose “Exclude” under “People with missing information”, or turn this variable off. | `{sutun}` | Kesin (27 Aralık) · **K1** |
| `web:hata.esikSecenekHassasiyet` | hata kutusu | “{sutun}” bilgisinin “{secenek}” seçeneğindeki kişiler iki gruba yeterince eşit bölünemediği için hiçbir atama istenen dengeye ulaşamaz. Bu bilgi için «Her seçeneği gruplara orantılı dağıt»ı işaretleyin, denge hassasiyetini “0,05” yapın ya da bu bilgiyi kapatın. | No assignment can reach the required balance: the people in the “{secenek}” category of “{sutun}” cannot be split evenly enough between the two groups. Tick “Distribute each category proportionally between the groups” for this variable, set the balance strictness to “0.05”, or turn this variable off. | `{sutun}`, `{secenek}` | Kesin (27 Aralık) · **K1** |
| `web:hata.esikSecenek` | hata kutusu | “{sutun}” bilgisinin “{secenek}” seçeneğindeki kişiler iki gruba yeterince eşit bölünemediği için hiçbir atama istenen dengeye ulaşamaz. Bu bilgi için «Her seçeneği gruplara orantılı dağıt»ı işaretleyin ya da bu bilgiyi kapatın. | No assignment can reach the required balance: the people in the “{secenek}” category of “{sutun}” cannot be split evenly enough between the two groups. Tick “Distribute each category proportionally between the groups” for this variable, or turn this variable off. | `{sutun}`, `{secenek}` | Kesin (27 Aralık) · **K1** |
| `web:hata.esikDiger` | hata kutusu | Aynı sorun şu bilgilerde de var: {liste}. | The same problem also affects: {liste}. | `{liste}` | Kesin (27 Aralık) |
| `core:hata.esik_genel` | yalnız test | Bir bilgi yüzünden hiçbir atama istenen dengeye ulaşamaz: o bilgideki bazı kişiler iki gruba yeterince eşit bölünemiyor. Az kişili seçeneği ya da boş hücresi olan bilgileri kapatmayı deneyin. | No assignment can reach the required balance because of one variable: some people in it cannot be split evenly enough between the two groups. Try turning off variables that have small categories or empty cells. | — | Kesin (27 Aralık) · **K1** |
| `core:hata.esik_eksik` | yalnız test | “{sutun}” bilgisi boş olan kişiler iki gruba yeterince eşit bölünemediği için hiçbir atama istenen dengeye ulaşamaz. Boş hücreleri doldurun, «Bilgisi eksik kişiler» için «Gruplara alma»yı seçin ya da bu bilgiyi kapatın. | No assignment can reach the required balance: the people with an empty “{sutun}” value cannot be split evenly enough between the two groups. Fill in the empty cells, choose “Exclude” under “People with missing information”, or turn this variable off. | `{sutun}` | Kesin (27 Aralık) · **K1** |
| `core:hata.esik_eksik_secenek` | yalnız test | “{sutun}” bilgisi boş olan kişiler (“Eksik” seçeneği) iki gruba yeterince eşit bölünemediği için hiçbir atama istenen dengeye ulaşamaz. Boş hücreleri doldurun, «Bilgisi eksik kişiler» için «Gruplara alma»yı seçin ya da bu bilgiyi kapatın. | No assignment can reach the required balance: the people with an empty “{sutun}” value (the “Missing” category) cannot be split evenly enough between the two groups. Fill in the empty cells, choose “Exclude” under “People with missing information”, or turn this variable off. | `{sutun}` | Kesin (27 Aralık) · **K1** |
| `core:hata.esik_secenek_hassasiyet` | yalnız test | “{sutun}” bilgisinin “{secenek}” seçeneğindeki kişiler iki gruba yeterince eşit bölünemediği için hiçbir atama istenen dengeye ulaşamaz. Bu bilgi için «Her seçeneği gruplara orantılı dağıt»ı işaretleyin, denge hassasiyetini “0,05” yapın ya da bu bilgiyi kapatın. | No assignment can reach the required balance: the people in the “{secenek}” category of “{sutun}” cannot be split evenly enough between the two groups. Tick “Distribute each category proportionally between the groups” for this variable, set the balance strictness to “0.05”, or turn this variable off. | `{sutun}`, `{secenek}` | Kesin (27 Aralık) · **K1** |
| `core:hata.esik_secenek` | yalnız test | “{sutun}” bilgisinin “{secenek}” seçeneğindeki kişiler iki gruba yeterince eşit bölünemediği için hiçbir atama istenen dengeye ulaşamaz. Bu bilgi için «Her seçeneği gruplara orantılı dağıt»ı işaretleyin ya da bu bilgiyi kapatın. | No assignment can reach the required balance: the people in the “{secenek}” category of “{sutun}” cannot be split evenly enough between the two groups. Tick “Distribute each category proportionally between the groups” for this variable, or turn this variable off. | `{sutun}`, `{secenek}` | Kesin (27 Aralık) · **K1** |
| `core:hata.esik_diger` | yalnız test | Aynı sorun şu bilgilerde de var: {liste}. | The same problem also affects: {liste}. | `{liste}` | Kesin (27 Aralık) |
| `core:ayrinti.esik_ulasilamaz` | Ayrıntı | sütun: {sutun}; seçenek: {s}; sınır: {sinir}; a: {a} ‖ sütun: {sutun}; eksik göstergesi; sınır: {sinir}; a: {a} | column: {sutun}; category: {s}; bound: {sinir:.4}; a: {a:.4} ‖ column: {sutun}; missing indicator; bound: {sinir:.4}; a: {a:.4} | `{sutun}`, `{s}`, `{sinir}`, `{a}` | Kesin (27 Aralık) · **K1** |

## 6. Varsayılan grup adları (K6)

Yer: Gruplar, varsayılan adlar · model/durum.ts; çekirdekte `config::VARSAYILAN_ETIKETLER_TR`, `_EN`
(`crates/core/src/config.rs`), sonuç dosyasında grup adı olarak.

| Anahtar | Yer | TR (kesin, harfiyen) | EN (kesin) | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `web:grup.varsayilanDeney` | Gruplar | Deney | Treatment | — | Kesin (27 Aralık) · **K6** |
| `web:grup.varsayilanKontrol` | Gruplar | Kontrol | Control | — | Kesin (27 Aralık) · **K6** |
| `core:grup.varsayilan_deney` | Gruplar, dosya | Deney | Treatment | — | Kesin (27 Aralık) · **K6** |
| `core:grup.varsayilan_kontrol` | Gruplar, dosya | Kontrol | Control | — | Kesin (27 Aralık) · **K6** |

**Tek denetim.** `crates/core/tests/metin.rs`, `varsayilan_grup_adlari_arayuzle_ayni`: `web/src/metin/tr.ts` ve
`en.ts`'teki `varsayilanDeney` / `varsayilanKontrol` değerlerinin çekirdeğin `TR.grup` / `EN.grup` çiftiyle aynı
olduğunu denetler. Testlerdeki harfî çift sabitleri bu bağa geçti (`crates/wasm/tests/dil.rs`,
`web/src/model/durum.test.ts`). Excel'deki rol adları ("Treatment group size", "Missing (T/C)", Ayrıntı'daki
"Treatment") aynı terimi kullanır.

**Bilinen davranış** (proje sahibi, 26 Aralık 2026): elle yazılmış bir ad çifti bir dilin varsayılan çiftine birebir
eşitse varsayılan sayılır ve dil değişince diline uyar; atamadan sonra dil değişirse Sonuç'ta ve indirilen dosyada da.
Bunun için ayrı bir kural yoktur. Öteki adlar olduğu gibi kalır.

## 7. `docs/v040-istekler.md`'deki iki gözden geçirme notu (K8, K9)

Yer: Bilgiler · ekranlar/Bilgiler.tsx; Sonuç · ekranlar/Sonuc.tsx, model/sonuc.ts. Notlar: proje sahibi,
22 Aralık 2026; kesin metinler 27 Aralık 2026.

| Anahtar | Yer | TR (kesin, harfiyen) | EN (kesin) | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `web:bilgiler.tekDegerBos` | Bilgiler | “{sutun}” sütununda tek bir değer (“{deger}”) ve boş hücreler var. Boş hücreler eksik sayılır. Boşlar başka bir değer anlamına geliyorsa (örneğin “Hayır” ya da 0) bunu dosyaya açıkça yazın. | The “{sutun}” column has a single value (“{deger}”) and empty cells. Empty cells count as missing. If the empty cells mean another value (for example “No” or 0), write it in the file explicitly. | `{sutun}`, `{deger}` | Kesin (27 Aralık) · **K8** |
| `web:sonuc.eksikDokumuRastgele` | Sonuç | Öteki {n} kişi, grupların toplamı gruplara alınabilecek kişi sayısından az olduğu için rastgele seçimle dışarıda kaldı. | The other {n} people were left out by random selection because the two groups together are smaller than the number of people who could be assigned. | `{n}` | Kesin (27 Aralık) · **K9** · EN tekil–çoğul |

## 8. Metin kümelerinin dışındaki v0.3.1 metinleri

Analiz dışı: v0.5.0 analiz Excel'inin metinleri bu tabloda yoktur; kesin metinleri kendi tablosundadır
(`2026-12-21-v050-analiz-metinleri.md`, v050 dalı) ve Görev 20d'de `Metinler::analiz`'e girdi (o tablonun
"Karşılaştırma" bölümü; analiz dosyasının adı da orada, "Analiz dosyasının adı"). Bu bölüm
`Metinler` kümelerine girmemiş metinleri listeler; karşılaştırma betiği `dis:` satırlarına bakmaz. Atama sütunlarının
çakışma eki artık metin kümesindedir (`core:excel.atama_eki`, bölüm 3.2).

| Anahtar | Yer | TR (kesin) | EN (kesin) | Değişen yerler | Durum |
|---|---|---|---|---|---|
| `dis:parse.bos_baslik` | sütun adı (Bilgiler, dosya, yapılandırma) · crates/core/src/io/parse.rs | Sütun {harf} | Sütun {harf} (Türkçe kalır) | `{harf}` | Kesin (27 Aralık) · **K2** |
| `dis:parse.yinelenen_baslik` | sütun adı · io/parse.rs | {ad} ({n}) | {ad} ({n}) | `{ad}`, `{n}` | Kesin (27 Aralık) · TR = EN |
| `dis:sonuc.yok` | Denge raporu hücresi · io/sonuc.rs | — | — | — | Kesin (27 Aralık) · TR = EN |
| `dis:dosya_adi.sonuc` | indirilen sonuç dosyası · web/src/model/dosya-adi.ts | equiset-sonuc-{ad}-{yıl}-{ay}-{gün}.xlsx ‖ -alfa-{α} eki (α ≠ 0,05) | equiset-result-{ad}-{yıl}-{ay}-{gün}.xlsx ‖ -alpha-{α} | `{ad}`, `{α}` | Kesin (27 Aralık) · **K11** |
| `dis:dosya_adi.sablon` | indirilen şablon · dosya-adi.ts | equiset-ayarlar-{ad}.json | equiset-settings-{ad}.json | `{ad}` | Kesin (27 Aralık) · **K11** |
| `dis:dosya_adi.bos_ad` | temizlenmiş ad boşsa · dosya-adi.ts | liste | list | — | Kesin (27 Aralık) · **K11** |
| `dis:ornek.dosya_adi` | Dosya, örnek kart · ui/OrnekKarti.tsx | equiset-ornek.xlsx | equiset-sample.xlsx | — | Kesin (27 Aralık) |
| `dis:ornek.icerik` | örnek tablo ve dosya · testdata/equiset-ornek-satirlar.json, testdata/equiset-ornek.xlsx; EN: testdata/equiset-sample-satirlar.json, testdata/equiset-sample.xlsx | Sayfa Katılımcılar; başlıklar Kimlik, Yaş, Cinsiyet, Öğrenim, İl; değerler Kadın, Erkek, Lise, Lisans, Yüksek lisans, Doktora, İstanbul, İzmir, Ankara, Bursa, Antalya | Sayfa Participants; başlıklar ID, Age, Gender, Education, City; değerler Female, Male, High school, Bachelor's, Master's, Doctorate, Istanbul, Izmir, Ankara, Bursa, Antalya. Kimlikler ("K" ön eki), yaşlar, satırlar ve boş hücreler Türkçe dosyayla aynı | — | Kesin (27 Aralık) |

Dosya adları arayüzün dilinde kurulur (`sonucDosyaAdi`, `sablonDosyaAdi`, `adTemizle`; `dil` parametresi).

## 9. Kesin terim sözlüğü

Başlangıç v050 sözlüğüdür (`2026-12-21-v050-analiz-metinleri.md`, "Terim sözlüğü"); v0.3 arayüzünün terimleri eklendi.
Kesin (proje sahibi, 27 Aralık 2026). Sözlük İngilizce kılavuzun (Görev 16) ve kapı sınavı görev kâğıdının dayanağıdır.
Arayüz öğelerinin adları İngilizce metinlerde “…” içinde yazılır.

| Türkçe | English | Not |
|---|---|---|
| bilgi (dengelenen sütun) | variable | v050 |
| seçenek | category | v050; Excel'de ve Ayrıntı'da da ("Düzey" sütunu "Category") |
| seçenekli (sütun) / sayı (tür) | categorical / number | |
| kullanılamaz (tür) | unusable | |
| türü değiştir | change type | |
| dengelensin / dengelenir / dengelenmez | balance / balanced / not balanced | `bilgiler.dengelensinEtiketi`, `anahtarDurumu` |
| açık / kapalı (bilgi) | on / off | |
| her seçeneği gruplara orantılı dağıt (eski: "eşit dağıt", "birebir eşit dağıt") | distribute each category proportionally between the groups | v0.3.1 kararı (c) |
| orantılı dağıtıldı / orantılı dağıtılamadı | distributed proportionally / could not be distributed proportionally | APA Not'unda "Stratified allocation was not possible." |
| tabaka, tabakalama | stratum (çoğulu strata), stratification | v050 |
| denge hassasiyeti (pₐ) | balance strictness (pₐ) | |
| Bilgisi eksik kişiler | People with missing information | |
| Gruplara al / Gruplara alma | Include / Exclude | |
| eksik (değer) / Eksik (seçenek) | missing / Missing | Missing: donmuş ad (K7) |
| eksik göstergesi | missing indicator | |
| Diğer / Az kişili seçenekler | Other / Small categories | donmuş adlar (K7) |
| Atanmadı / Eksik veri / Rastgele seçilmedi | Not assigned / Missing data / Left out at random | donmuş adlar (K7) |
| şablon; ayar dosyası | template; settings file | TR'de ikisi de geçiyor ("Ayarları şablon olarak kaydet", "Bu ayar dosyası …") |
| önceki çalışmanın ayarları | settings from a previous study | "çalışma" araştırma çalışmasıdır |
| başlangıç sayısı (tohum) | seed | v050 "tohum → seed" |
| kişileri tanıtan sütun (kimlik) | column identifying participants (ID) | |
| başlık satırı / sayfa | header row / sheet | |
| grup adı; grup etiketi (Ayrıntı) | group name; group label | cümle içinde "the {grup} group" |
| Deney / Kontrol (varsayılan ad) | Treatment / Control | K6 |
| deney grubu / kontrol grubu (rol) | treatment group / control group | K6 |
| hüküm (Sonuç kartının başlığı: "Gruplar dengeli", "Bir bilgide küçük fark var") | verdict (iç terim; ekranda geçmez) | kılavuzda geçer |
| küçük fark / dengeli / ihmal edilebilir fark | small difference / balanced / negligible difference | |
| denge grafiği / Ayrıntılı grafik / Ayrıntılı denge raporu | balance chart / detailed chart / detailed balance report | |
| Denge raporu (sayfa) | Balance report | |
| standartlaştırılmış ortalama farkı (SMD) | standardized mean difference (SMD) | |
| anlamlılık düzeyi (α); anlamlı / anlamlı değil | significance level (α); significant / not significant | v050 |
| yeniden rastgeleleme | rerandomization | APA Not'u |
| dengesizlik ölçütü (M) / eşik (a) / kabul olasılığı | imbalance criterion (M) / threshold (a) / acceptance probability | |
| çekim / deneme | draw / attempt | |
| ondalık ayırıcı; nokta / virgül | decimal separator; point / comma | |
| birleştir / ayrı tut | merge / keep separate | |
| Ayrıntı / Hata kodu | Details / Error code | |
| hesap motoru / hesaplama modülü | calculation engine / calculation module | |
| hata / yönlendirme (ileti sınıfı) | error / guidance (iç terim) | spec §7 |
| lisans | license | ABD yazımı |
| kilitli satır (Bilgiler'de açılamayan boş ya da herkeste aynı sütun; `model/durum.ts` `kilitNedeni`) | locked row (iç terim) | Ekranda terim geçmez, yalnız açıklaması görünür: `bilgiler.sabitSutunAciklamasi`, `bilgiler.bosSutunAciklamasi` |

## 10. Karşılaştırma

Betik depo dışında, geçicidir: `.superpowers/sdd/2026-12-24-v040-ingilizce/kanit/task12/` (`tablo.py`,
`ts-dok.mjs`). Yöntem:
- TS: `web/src/metin/tr.ts` ve `en.ts` Node ile yüklenir, nesne düzleştirilir; işlevler "Nasıl okunur"daki kuralla
  çağrılır.
- Rust: anahtar listesi `metin/mod.rs`'teki `metin_yapilari!` tanımından; sabit metinler ve kalıpların dize sabitleri
  `metin/tr.rs`'ten okunur. Ayrıca derlenmiş `metin::alanlar(&TR)` çıktısıyla (depo dışında küçük bir program)
  anahtar kümesi ve sabit metinler denetlenir.
- İki yön: koddaki her anahtar tabloda tam bir kez ve TR metni harfiyen aynı; tablodaki her `core:`/`web:` anahtarı
  kodda var.

Sonuç (27 Aralık 2026, kesin metinler uygulandıktan sonra): kodda 497 anahtar (core 175, web 322), tabloda 497
satır; yinelenen 0, tabloda olup kodda olmayan 0, kodda olup tabloda olmayan 0, TR metni farklı 0; `alanlar()`
denetimi 0 sorun. **Fark: 0.**

Görev 12b'den sonra (27 Aralık 2026; iki yeni cümle, dört anahtar): kodda 501 anahtar (core 177, web 324), tabloda
501 satır; yinelenen 0, tabloda olup kodda olmayan 0, kodda olup tabloda olmayan 0, TR metni farklı 0, EN metni
farklı 0; `alanlar()` denetimi 0 sorun. **Fark (TR): 0. Fark (EN): 0.**

Görev 15'ten sonra (27 Aralık 2026; K12, bir anahtar: `web:apaTablosu.baslik`): kodda 502 anahtar (core 177, web
325), tabloda 502 satır; yinelenen 0, tabloda olup kodda olmayan 0, kodda olup tabloda olmayan 0, TR metni farklı 0,
EN metni farklı 0; `alanlar()` denetimi 0 sorun. **Fark (TR): 0. Fark (EN): 0.**

Görev 15 izlemesinden sonra (27 Aralık 2026; görünür yazı denetiminin izin listesi kararı, bir anahtar:
`web:sonuc.tabloTest`): kodda 503 anahtar (core 177, web 326), tabloda 503 satır; yinelenen 0, tabloda olup kodda
olmayan 0, kodda olup tabloda olmayan 0, TR metni farklı 0, EN metni farklı 0; `alanlar()` denetimi 0 sorun.
**Fark (TR): 0. Fark (EN): 0.**

## 11. Görev 13'e kalanlar

- Yapıldı (Görev 13): sonuç dosyasının sayfa adları, sütun başlıkları, Ayar sütunu, test adları ve çakışma eki
  (`ExcelMetinleri`, `SayfaAdlari`; bölüm 3.1, 3.2, 3.4, 3.5) dosyanın dilinde yazılır (`io/sonuc.rs`,
  `config.dil`). Türkçe dosya değişmedi (Türkçe altınlar aynı).
- v0.5.0'ın analiz okuyucusu Atama başlıklarını ve " (atama)" / " (assignment)" ekini iki dilde tanır (Görev 20 notu).

