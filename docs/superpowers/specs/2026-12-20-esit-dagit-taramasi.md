# "Eşit dağıt" taraması (v031, salt okunur)

Kapsam dışı (tarihsel kayıt, değişmez; yalnızca sayı): docs/pilot-kaydi.md 1; plans/2026-12-10-faz1b 1; plans/2026-12-11-faz2b2 6; plans/2026-12-12-faz2c 1; plans/2026-12-14-v030 2; plans/2026-12-16-kullanim-kilavuzu 3; plans/2026-12-16-v031-tur 8; plans/2026-12-17-kilavuz-dizgi 1; specs/2026-12-11-faz2 9; specs/2026-12-14-v030 4; specs/2026-12-16-kullanim-kilavuzu 3; specs/2026-12-16-v031-tur 7; specs/2026-12-17-kilavuz-dizgi 1; specs/2026-12-20-grafik-secenekleri/secenekler.md 3; specs/2026-12-20-v031-metin-tablosu-olgular.md 39; specs/2026-12-20-v031-metin-tablosu.md 19; docs/v031-istekler.md 3; docs/v040-istekler.md 2.

Notlar:
- web/src/ui/LoveGrafigi.tsx ve web/src/ekranlar/Sonuc.tsx: eski ifade YOK (zaten "Orantılı dağıtılan bilgiler", "orantılı dağıtıldı/dağıtılamadı"). LoveGrafigi.tsx için bulgu yok.
- Çekirdek APA dipnotu (tablo.rs:500-501) zaten "orantılı olarak dağıtılmıştır" / "allocated in proportion"; değişmez. Yalnız Not cümlesi (tablo.rs:473-474) eski.
- Yanlış pozitif, listede yok: docs/faz2-kapi.md:12 ve web/e2e/bayt-esitligi.spec.ts dosya adı ("bayt eşitliği"); "birebir" geçen balance.rs, cell.rs, ozet.rs, eslestir.rs, hatalar.test.ts, validation/* ("birebir karşılaştırma" anlamı).
- Çalışma ağacında değişmiş dosyalar: web/e2e/sonuc.spec.ts (satır 427) ve web/src/model/sonuc.test.ts (satır 31). Bu iki satıra dokunmadan önce paralel değişiklikle çakışma denetlenmeli.
- Yama (kilavuz-metin-gorev24.patch) kullanim-kilavuzu.md, gondermeler.md ve typst.test.ts:810 için eski ifadeyi zaten dönüştürüyor. Yamada EKSİK: docs/kullanim-kilavuzu/gorseller/metinler.json (12 satır), typst.test.ts:455/468/473 (isteğe bağlı), gorseller.gorsel.ts:620 (5. adımda).

| file:line | mevcut metin (kısa) | sınıf | önerilen metin | kova |
|---|---|---|---|---|
| crates/core/examples/performans.rs:21 | `(tür, dengelensin, eşit dağıt)` | a | `(tür, dengelensin, orantılı dağıt)` | Görev 24b |
| crates/core/src/apa/tablo.rs:473 | `" Birebir eşit dağıtım yapılamadı."` | a | `" Orantılı dağıtım yapılamadı."` | Görev 24b (altın etkilenir) |
| crates/core/src/apa/tablo.rs:474 | `" Exact equal allocation was not possible."` | a | `" Stratified allocation was not possible."` (sahibin onaylı EN metni) | Görev 24b (altın etkilenir) |
| crates/core/src/config.rs:58 | `/// Seçenekleri gruplara eşit dağıtılır (tabaka)` | a | `/// Seçenekleri gruplara orantılı dağıtılır (tabaka)` | Görev 24b |
| crates/core/src/config.rs:142 | `eşit dağıtılan → Stratum` | a | `orantılı dağıtılan → Stratum` | Görev 24b |
| crates/core/src/config.rs:165 | `kişileri tanıtan sütun eşit dağıtılamaz` | a | `kişileri tanıtan sütun orantılı dağıtılamaz` | Görev 24b (hata iletisi; testle birlikte) |
| crates/core/src/config.rs:173 | `eşit dağıtılan bilgi seçenekli olmalı` | a | `orantılı dağıtılan bilgi seçenekli olmalı` | Görev 24b (hata iletisi) |
| crates/core/src/config.rs:178 | `eşit dağıtılan bilgi dengelenmeli` | a | `orantılı dağıtılan bilgi dengelenmeli` | Görev 24b (hata iletisi) |
| crates/core/src/sablon/oku.rs:77 | `dengelenmez ve eşit dağıtılmaz.` | a | `dengelenmez ve orantılı dağıtılmaz.` | Görev 24b |
| crates/core/src/sablon/oku.rs:87 | `eşit dağıtılan bilgi seçenekli olmalı` | a | `orantılı dağıtılan bilgi seçenekli olmalı` | Görev 24b (hata iletisi) |
| crates/core/src/sablon/oku.rs:93 | `eşit dağıtılan bilgi dengelenmeli` | a | `orantılı dağıtılan bilgi dengelenmeli` | Görev 24b (hata iletisi) |
| crates/core/tests/apa.rs:350 | `!not.contains("Birebir eşit dağıtım yapılamadı.")` | a | `"Orantılı dağıtım yapılamadı."` | Görev 24b |
| crates/core/tests/apa.rs:351 | `!not.contains("Exact equal allocation")` | a | `"Stratified allocation"` | Görev 24b |
| crates/core/tests/apa.rs:358 | `(TrVirgul, " Birebir eşit dağıtım yapılamadı.")` | a | `" Orantılı dağıtım yapılamadı."` | Görev 24b |
| crates/core/tests/apa.rs:359 | `(En, " Exact equal allocation was not possible.")` | a | `" Stratified allocation was not possible."` | Görev 24b |
| crates/core/tests/apa.rs:1259 | `"a" eşit dağıtıma bağlı değildir` | a | `"a" orantılı dağıtıma bağlı değildir` | Görev 24b |
| crates/core/tests/apa.rs:1260 | `eşit dağıtılanındır` (ve "eşit dağıtılandan önce") | a | `orantılı dağıtılanındır` / `orantılı dağıtılandan önce` | Görev 24b |
| crates/core/tests/apa.rs:1263 | `Kapalı bilgi (Boy) eşit dağıtılandan (Cinsiyet) önce.` | a | `... orantılı dağıtılandan ...` | Görev 24b |
| crates/core/tests/apa.rs:1268 | `Eşit dağıtılan (Il) kapalı bilgiden (Boy) önce.` | a | `Orantılı dağıtılan (Il) ...` | Görev 24b |
| crates/core/tests/ortak/mod.rs:9 | `Stratum → seçenek + açık + eşit dağıt.` | a | `... + orantılı dağıt.` | Görev 24b |
| crates/core/tests/sablon.rs:160 | `"kimlik eşit dağıtılamaz"` | a | `"kimlik orantılı dağıtılamaz"` | Görev 24b |
| crates/core/tests/sablon.rs:165 | `"eşit dağıt seçenek ister"` | a | `"orantılı dağıt seçenek ister"` | Görev 24b |
| crates/core/tests/sablon.rs:168 | `"eşit dağıt dengelensin ister"` | a | `"orantılı dağıt dengelensin ister"` | Görev 24b |
| crates/core/tests/sablon_eslestir.rs:287 | `(eşit dağıt dahil)` | a | `(orantılı dağıt dahil)` | Görev 24b |
| crates/core/tests/senaryolar/mod.rs:366 | `Il eşit dağıtılır (tabaka)` | a | `Il orantılı dağıtılır (tabaka)` | Görev 24b |
| crates/core/tests/senaryolar/mod.rs:368 | `Cinsiyet eşit dağıtılır (tabaka; ...)` | a | `Cinsiyet orantılı dağıtılır (tabaka; ...)` | Görev 24b |
| crates/core/tests/yapilandirma.rs:97 | `"Yaş: eşit dağıtılan bilgi seçenekli olmalı"` | a | `"Yaş: orantılı dağıtılan bilgi seçenekli olmalı"` | Görev 24b (config.rs:173 ile eş) |
| crates/core/tests/yapilandirma.rs:105 | `"Öğrenim düzeyi: eşit dağıtılan bilgi dengelenmeli"` | a | `"... orantılı dağıtılan bilgi dengelenmeli"` | Görev 24b |
| crates/core/tests/yapilandirma.rs:128 | `"Kimlik: kişileri tanıtan sütun eşit dağıtılamaz"` | a | `"... orantılı dağıtılamaz"` | Görev 24b |
| testdata/surumler/README.md:57 | `seçenek + dengelensin + eşit dağıt;` | a | `... + orantılı dağıt;` | Görev 24b |
| testdata/altin/1c-cokme.json:77 | `Exact equal allocation was not possible. Participants not assigned...` (EN Not) | a | `Stratified allocation was not possible.` | Görev 24b (altın yenileme; tek altın dosya) |
| testdata/altin/1c-cokme.json:160 | `Birebir eşit dağıtım yapılamadı. Gruplara alınmayan 20 kişi...` (TR Not) | a | `Orantılı dağıtım yapılamadı.` | Görev 24b (altın yenileme) |
| web/src/tipler/cekirdek/ColumnSpec.ts:17 | `Seçenekleri gruplara eşit dağıtılır (tabaka)` (config.rs:58 aynası) | a | `Seçenekleri gruplara orantılı dağıtılır (tabaka)` | arayüz (config.rs:58 ile birlikte) |
| web/src/model/kopyala.test.ts:56 | `gruplara birebir eşit dağıtılmıştır.` (dipnot fixture) | a | `Bu değişkenin her seçeneği gruplara orantılı dağıtılmıştır.` (gerçek dipnot tablo.rs:500'dedir; fixture yalnız tutarlılık için) | arayüz |
| web/src/model/kopyala.test.ts:119 | `ᵃ ... gruplara birebir eşit dağıtılmıştır.` | a | `ᵃ Bu değişkenin her seçeneği gruplara orantılı dağıtılmıştır.` (56 ile eş) | arayüz |
| web/src/model/durum.test.ts:378 | `eşit dağıtılan bir seçenek ... eşit dağıtılmaz.` | a | `orantılı dağıtılan ... orantılı dağıtılmaz.` | arayüz |
| web/src/model/durum.test.ts:682 | `(eşit dağıtma yok)` | a | `(orantılı dağıtım yok)` | arayüz |
| web/src/model/sonuc.test.ts:31 | `tabaka eşit dağıtılır.` | a | `tabaka orantılı dağıtılır.` | arayüz (DİKKAT: çalışma ağacında değişmiş dosya) |
| web/src/model/yapilandirma.test.ts:211 | `tür değiştir, eşit dağıt, kimlik yap` | a | `tür değiştir, orantılı dağıt, kimlik yap` | arayüz |
| web/src/model/yapilandirma.test.ts:239 | `Hepsi açık ve eşit dağıtılan bir durumun üstüne` | a | `... orantılı dağıtılan ...` | arayüz |
| web/e2e/bayt-esitligi.spec.ts:34 | `tabaka seçenek + eşit dağıt.` | a | `tabaka seçenek + orantılı dağıt.` | arayüz |
| web/e2e/bayt-esitligi.spec.ts:117 | `ad: 'tabakali-600, İl birebir eşit (Az kişili seçenekler)...'` | a | `'tabakali-600, İl orantılı dağıtım (Az kişili seçenekler), hassasiyet 0,01'` (test adı; ad başka yerde anahtarsa birlikte denetle) | arayüz |
| web/src/ekranlar/Gruplar.tsx:272 | `Eşit böl` (düğme) | b | kalır (kişiler gerçekten eşit bölünür) | arayüz |
| web/e2e/gruplar.spec.ts:141 | `name: 'Eşit böl'` | b | kalır | arayüz |
| web/e2e/gruplar.spec.ts:148 | `yöntem değişince yalnız "Eşit böl" yeniden kurar` | b | kalır | arayüz |
| web/e2e/kontrast.spec.ts:108 | `tek sayıdaki "Evet" gruplara eşit bölünemez` | b | kalır (tek sayı eşit bölünemez) | arayüz |
| web/e2e/sonuc.spec.ts:427 | `tek sayıdaki "Evet" iki gruba eşit bölünemez` | b | kalır | arayüz (DİKKAT: çalışma ağacında değişmiş dosya) |
| docs/kilavuz.md:313 | `her seçeneğinin gruplara eşit dağıtılıp dağıtılmadığı, yani tabaka olup olmadığı` | a | `her seçeneğinin gruplara orantılı dağıtılıp dağıtılmadığı, yani tabaka olup olmadığı` | yöntem kılavuzu |
| docs/kullanim-kilavuzu.md:75 | `... ve eşit dağıtma kutuları` (görsel alt metni) | a | `... ve orantılı dağıtma kutuları` | bekleyen yama (yamada var) |
| docs/kullanim-kilavuzu.md:83 | `④ [[Her seçeneği gruplara birebir eşit dağıt]]` | a | `④ [[Her seçeneği gruplara orantılı dağıt]]` | bekleyen yama (yamada var) |
| docs/kullanim-kilavuzu.md:86 | `... [[türü değiştir]] ve eşit dağıtma kutusudur` | a | `... ve orantılı dağıtma kutusudur` | bekleyen yama (yamada var) |
| docs/kullanim-kilavuzu.md:129 | `Tür Sayı olunca eşit dağıtma kutusu kaybolur` | a | `... orantılı dağıtma kutusu kaybolur` | bekleyen yama (yamada var) |
| docs/kullanim-kilavuzu.md:134 | `30 seçenek çıkar ve eşit dağıtma kutusu belirir` | a | `... ve orantılı dağıtma kutusu belirir` | bekleyen yama (yamada var) |
| docs/kullanim-kilavuzu.md:142 | `### 4.3 Her seçeneği gruplara birebir eşit dağıt` | a | `### 4.3 Her seçeneği gruplara orantılı dağıt` | bekleyen yama (yamada var) |
| docs/kullanim-kilavuzu.md:146 | `... Her seçeneği gruplara birebir eşit dağıt kutusu işaretli` (alt metin) | a | `... Her seçeneği gruplara orantılı dağıt kutusu işaretli` | bekleyen yama (yamada var) |
| docs/kullanim-kilavuzu.md:150 | `**"Birebir eşit" ne demek?** Etiket "birebir eşit" diyor, ama...` | a | `**"Orantılı" ne demek?** Program her seçeneği iki gruba **grupların büyüklüğüyle orantılı** böler. ...` ("İki grup eşit büyüklükteyse..." b, kalır) | bekleyen yama (yamada var, satır 78) |
| docs/kullanim-kilavuzu.md:158 | `Hiçbir öbek yeterince büyük değilse eşit dağıtım yapılamaz` | a | `... orantılı dağıtım yapılamaz` | bekleyen yama (yamada var) |
| docs/kullanim-kilavuzu.md:160 | `eşit dağıtılan bilgilerin yanında {{birebir eşit dağıtıldı}}` | a | `orantılı dağıtılan bilgilerin yanında {{orantılı dağıtıldı}}` | bekleyen yama (yamada var) |
| docs/kullanim-kilavuzu.md:234 | `**Eşit dağıtma kutuları:** [[Her seçeneği gruplara birebir eşit dağıt]]` | a | `**Orantılı dağıtma kutuları:** [[Her seçeneği gruplara orantılı dağıt]]` (typst.test.ts:810 ile eş) | bekleyen yama (yamada var) |
| docs/kullanim-kilavuzu.md:293 | `Eşit dağıtılan bilgilerde rozet yoktur; ... {{birebir eşit dağıtıldı}} ... [[Cinsiyet · birebir eşit dağıtıldı]]` | a | `Orantılı dağıtılan bilgilerde ... {{orantılı dağıtıldı}} ... [[Cinsiyet · orantılı dağıtıldı]]` | bekleyen yama (yamada var) |
| docs/kullanim-kilavuzu.md:305 | `“Her seçeneği gruplara birebir eşit dağıt” seçeneğini kullanın` | a | `“Her seçeneği gruplara orantılı dağıt” seçeneğini kullanın` (ekran metniyle eş) | bekleyen yama (yamada var) |
| docs/kullanim-kilavuzu.md:312 | `Seçenekli bir bilgiyse eşit dağıtma kutusunu işaretleyin` | a | `... orantılı dağıtma kutusunu işaretleyin` | bekleyen yama (yamada var) |
| docs/kullanim-kilavuzu.md:329 | `Eşit dağıtılan bilgiler en altta ... [[BİREBİR EŞİT DAĞITILAN BİLGİLER]]` | a | `Orantılı dağıtılan bilgiler ... [[ORANTILI DAĞITILAN BİLGİLER]]` (LoveGrafigi.tsx:245 "Orantılı dağıtılan bilgiler"in büyük harfli görünümü; arayüzdeki CSS büyük harfi `ORANTILI` yazar, İ/ı sorunu yok) | bekleyen yama (yamada var) |
| docs/kullanim-kilavuzu.md:343 | `Eşit dağıtılan bilgiler ve dengelemede kullanılmayan bilgiler, ... dipnotlarına bağlanır` | a | `Orantılı dağıtılan bilgiler ve ...` | bekleyen yama (yamada var) |
| docs/kullanim-kilavuzu.md:357 | `(örneğin eşit dağıtım yapılamadıysa)` | a | `(örneğin orantılı dağıtım yapılamadıysa)` | bekleyen yama (yamada var) |
| docs/kullanim-kilavuzu.md:365 | `Tabaka (eşit dağıtımdaki öbek)` | a | `Tabaka (orantılı dağıtımdaki öbek)` | bekleyen yama (yamada var) |
| docs/kullanim-kilavuzu.md:391 | `açık bilgiler, türleri, eşit dağıtma kutuları, ondalık...` | a | `... orantılı dağıtma kutuları, ...` | bekleyen yama (yamada var) |
| docs/kullanim-kilavuzu.md:442 | `**Birebir eşit dağıtım yapılamadı diyor.** Eşit dağıtmak istediğiniz ... Birebir eşitlik gerekiyorsa az kişili seçenekleri ...` | a | `**Orantılı dağıtım yapılamadı diyor.** Orantılı dağıtmak istediğiniz ... Orantılı dağıtım gerekiyorsa az kişili seçenekleri birleştirmeyi ya da “orantılı dağıt” kutusunu daha az bilgide işaretlemeyi deneyin.` (sahibin 2. kararı) | bekleyen yama (yamada var, satır 181) |
| docs/kullanim-kilavuzu.md:460 | `- **Birebir eşit dağıtım:** bir seçenekli bilginin ... orantılı paylaştırmak.` (sözlük) | a | `- **Orantılı dağıtım:** bir seçenekli bilginin her seçeneğini iki gruba grup büyüklükleriyle orantılı paylaştırmak. ...` | bekleyen yama (yamada var) |
| docs/kullanim-kilavuzu.md:16 | `iki gruba eşit bölmek için [[Eşit böl]]` | b | kalır | bekleyen yama (değişiklik yok) |
| docs/kullanim-kilavuzu.md:216 | `Eşit böl düğmesi` (alt metin) | b | kalır | bekleyen yama (değişiklik yok) |
| docs/kullanim-kilavuzu.md:223 | `③ [[Eşit böl]]: kişileri iki gruba eşit böler.` | b | kalır | bekleyen yama (değişiklik yok) |
| docs/kullanim-kilavuzu.md:235 | `[[Eşit böl]] bir kişiyi hiçbir gruba almaz` | b | kalır | bekleyen yama (değişiklik yok) |
| docs/kullanim-kilavuzu.md:440 | `sayıları yeniden eşit bölmek için [[Eşit böl]]` | b | kalır | bekleyen yama (değişiklik yok) |
| docs/kullanim-kilavuzu/gondermeler.md:12 | `(birebir eşit dağıtım)` | a | `(orantılı dağıtım)` | bekleyen yama (yamada var, satır 203) |
| docs/kullanim-kilavuzu/gondermeler.md:20 | `Sözlük, Birebir eşit dağıtım: ...` | a | `Sözlük, Orantılı dağıtım: ...` | bekleyen yama (yamada var, satır 212) |
| docs/kullanim-kilavuzu/gorseller/metinler.json:15, 19, 43, 47, 51, 55, 59, 63, 67, 71 (10 satır; satır başına 1-3 geçiş) | `Her seçeneği gruplara birebir eşit dağıt` (ekran metni beklentisi) | a | `Her seçeneği gruplara orantılı dağıt` (+ yardım satırı/anahtar yazıları 5. adımda yeni arayüzden yeniden üretilir) | bekleyen yama / 5. adım görsel üretimi (YAMADA YOK; elle değil, yeniden üretimle) |
| docs/kullanim-kilavuzu/gorseller/metinler.json:31 | `“... birebir eşit dağıt” ...`, `Cinsiyet · birebir eşit dağıtıldı`, `BİREBİR EŞİT DAĞITILAN BİLGİLER` | a | `“Her seçeneği gruplara orantılı dağıt”`, `Cinsiyet · orantılı dağıtıldı`, `ORANTILI DAĞITILAN BİLGİLER` | bekleyen yama / 5. adım görsel üretimi (YAMADA YOK) |
| docs/kullanim-kilavuzu/gorseller/metinler.json:35 | satır 31 ile aynı üç geçiş | a | satır 31 ile aynı | bekleyen yama / 5. adım görsel üretimi (YAMADA YOK) |
| docs/superpowers/plans/bekleyen/kilavuz-metin-gorev24.patch:70 (+) | `... gruplara, grup büyüklükleriyle orantılı dağıtılır (gruplar eşitse eşit sayıda; ...)` | b | kalır (gerçek eşitlik) | bekleyen yama |
| docs/superpowers/plans/bekleyen/kilavuz-metin-gorev24.patch:78 (+) | `İki grup eşit büyüklükteyse her seçenekten iki gruba aynı sayıda kişi düşer.` | b | kalır | bekleyen yama |
| docs/superpowers/plans/bekleyen/kilavuz-metin-gorev24.patch:147 (+, bağlam) | `"gruplar eşit" ya da "değil" diye karar vermeyin` | b | kalır (başka anlam: p değeriyle denklik) | bekleyen yama |
| web/kilavuz/gorseller.gorsel.ts:620 | `getByRole('checkbox', { name: 'Her seçeneği gruplara birebir eşit dağıt' })` | a | `'Her seçeneği gruplara orantılı dağıt'` | kılavuz aracı: v0.3.0 HTML'ini sürer, 5. adıma kadar eski etiket KASITLI kalır; 5. adımda yeni sürümle birlikte değişir |
| web/kilavuz/typst.test.ts:455 | `![Eşit dağıt kutusu alt metni](...bilgiler-esit-dagit.png "Adım 2: Eşit dağıt")` | a (isteğe bağlı, fixture) | `Orantılı dağıt kutusu alt metni` / `"Adım 2: Orantılı dağıt"` (dosya adı bilgiler-esit-dagit.png kalır) | kılavuz aracı (bekleyen yama ile birlikte, 5. adım) |
| web/kilavuz/typst.test.ts:468 | `"Adım 2: Eşit dağıt", ... alt-metni: "Eşit dağıt kutusu alt metni"` | a (isteğe bağlı, fixture) | 455 ile aynı | kılavuz aracı (5. adım) |
| web/kilavuz/typst.test.ts:473 | `'Eşit dağıt kutusu alt metni'` | a (isteğe bağlı, fixture) | `'Orantılı dağıt kutusu alt metni'` | kılavuz aracı (5. adım) |
| web/kilavuz/typst.test.ts:810 | `'Eşit dağıtma kutuları:'` | a | `'Orantılı dağıtma kutuları:'` | kılavuz aracı; yama zaten bu satırı değiştiriyor (patch 216-222) |
| web/kilavuz/gorsel-isaretleri.ts:47 | `role=button[name="Eşit böl"]` | b | kalır | kılavuz aracı |
| web/kilavuz/typst.test.ts:1276 | `Basın [[Eşit böl]]: iki, ...` (fixture) | b | kalır | kılavuz aracı |

## Sayımlar

Sınıfa göre (tablo satırı; metinler.json'daki 12 satır tek tek sayıldı): a (değişir) 84; b (kalır) 15; toplam 99.

Kovaya göre (a / b):
- Görev 24b (crates + testdata): 33 / 0. Altını etkileyen yalnız Not cümlesi: tablo.rs:473-474 ve 1c-cokme.json:77, 160. Gerisi yorum, hata iletisi ve test dizgisi.
- arayüz (web/src, web/e2e): 10 / 5. LoveGrafigi.tsx: 0 bulgu. Çalışma ağacında değişmiş: sonuc.test.ts:31 (a), sonuc.spec.ts:427 (b).
- yöntem kılavuzu (docs/kilavuz.md): 1 / 0.
- bekleyen yama (kullanim-kilavuzu.md, gondermeler.md, metinler.json, yamanın '+' satırları): 35 / 8. Dökümü: kullanim-kilavuzu.md 21 / 5; gondermeler.md 2 / 0; metinler.json 12 / 0 (yamada YOK); yama '+' satırları 0 / 3.
- kılavuz aracı (web/kilavuz): 5 / 2. gorseller.gorsel.ts:620 kasıtlı olarak eski etiketle kalır (5. adıma kadar).
