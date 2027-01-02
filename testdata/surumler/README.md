# Sürüm fikstürleri

Eski sürümlerin ürettiği sonuç dosyaları ve dondurulmuş sürüm 3 dosyaları; yeni sürümlerin bunları
okuyabildiğini sınar.

## v0.1.0-ornek-kucuk-sonuc.xlsx

- Kaynak sürüm: `v0.1.0` etiketi.
- Üretim: `v0.1.0` ağacında (geçici `git worktree`), `crates/core/tests/altin.rs` içindeki `ornek_kucuk`
  senaryosunun yapılandırmasıyla (`testdata/ornek-kucuk.xlsx`, sayfa "Katılımcılar", roller
  Id/Numeric/Categorical/Unused/Unused/Unused, n_t = n_c = 10, p_a = 0,05, eksik = ortalama + gösterge,
  tohum 1, created_at 1_700_000_000_000 ms) geçici bir testle `sonuc_yaz` çıktısı dosyaya yazıldı;
  etiketin kendisine hiçbir şey işlenmedi.
- Doğrulama: SHA-256 değeri `git show v0.1.0:testdata/altin/1c-ornek_kucuk.json` içindeki `xlsx_sha256` ile
  aynıdır: `9419eb0e4e939e3c7b29256b408e2dc2d5ab59f8befd5acd54b45cc8d3f426ff`.
- Analiz bu dosyayı sürüm iletisiyle reddeder (analizin en eski sürümü 0.2.0, spec §5.4):
  `tests/analiz_oku.rs` (`v010_desteklenmiyor`, `hata_iletileri_turkce`).
- Veri tamamen sentetiktir; gerçek katılımcı verisi içermez.

## v0.2.0-ornek-kucuk-sonuc.xlsx

- Kaynak sürüm: `v0.2.0` etiketi.
- Üretim: v0.1.0 fikstürüyle aynı yöntem. `v0.2.0` ağacında (geçici `git worktree`, depo dışında)
  `crates/core/tests/altin.rs` içindeki `uret` işlevine geçici olarak, `ornek_kucuk` senaryosunun
  `sonuc_yaz` çıktısını bir ortam değişkeninin gösterdiği dosyaya yazan birkaç satır eklendi ve
  `cargo test -p equiset-core --locked --test altin ornek_kucuk` çalıştırıldı (senaryo: v0.1.0 ile aynı
  yapılandırma, `input_name` "altin.xlsx"). Etikete hiçbir şey işlenmedi; worktree kaldırıldı.
- Doğrulama: SHA-256 değeri `git show v0.2.0:testdata/altin/1c-ornek_kucuk.json` içindeki `xlsx_sha256` ile
  aynıdır: `c62a7643f933633ee11c88626b9f6703dc07cfe4f746ca3f2c23e5200ff7d27d`.
- Veri tamamen sentetiktir; gerçek katılımcı verisi içermez.

## v0.3.0-ornek-kucuk-sonuc.xlsx

- Kaynak sürüm: `v0.3.0` etiketi.
- Üretim: v0.2.0 fikstürüyle aynı yöntem, `v0.3.0` ağacında.
- Doğrulama: SHA-256 değeri `git show v0.3.0:testdata/altin/1c-ornek_kucuk.json` içindeki `xlsx_sha256` ile
  aynıdır: `cbf105783fa93aa1a4169fb9d7a789609f9848add3f495a038a0f2621470a92d`.
- Veri tamamen sentetiktir; gerçek katılımcı verisi içermez.

## v0.3.1-ornek-kucuk-sonuc.xlsx

- Kaynak sürüm: `v0.3.1` etiketi (`bicim_surumu` 2).
- Üretim (24 Aralık 2026): v0.2.0 fikstürüyle aynı yöntem. `v0.3.1` ağacında, depo dışında geçici
  bir `git worktree` (`git worktree add --detach <geçici-dizin>/v031 v0.3.1`) açıldı;
  `crates/core/tests/altin.rs` içindeki `uret` işlevine, `sonuc_yaz` çağrısının hemen ardından,
  `ad == "ornek_kucuk"` iken baytları `EQUISET_FIKSTUR_YAZ` ortam değişkeninin gösterdiği dosyaya
  yazan birkaç satır geçici olarak eklendi ve şu komut çalıştırıldı:
  `EQUISET_FIKSTUR_YAZ=<depo>/testdata/surumler/v0.3.1-ornek-kucuk-sonuc.xlsx cargo test -p
  equiset-core --locked --test altin ornek_kucuk` (ayrı `CARGO_TARGET_DIR` ile). Etikete hiçbir
  şey işlenmedi; worktree `git worktree remove --force` ile kaldırıldı.
- Doğrulama: SHA-256 değeri `git show v0.3.1:testdata/altin/1c-ornek_kucuk.json` içindeki
  `xlsx_sha256` ile aynıdır: `19c75d6067a1f99b6000428cd2523778d7497d9da93087986d8c005588d52370`.
- Veri tamamen sentetiktir; gerçek katılımcı verisi içermez.

## v0.3.1-ozel-duzeyler-sonuc.xlsx

- Kaynak sürüm: `v0.3.1` etiketi (`bicim_surumu` 2). Amaç: verideki işaretli düzey adlarının
  (spec §4.3, Görev 5b) eski sürüm dosyasında bit düzeyinde aynı yeniden üretildiğini sınamak.
- Girdi: `testdata/ozel-duzeyler.xlsx`, `equiset-testdata-gen` ile belirlenimci
  (`cargo run -p equiset-testdata-gen --locked`; içeriği `testdata/README.md`'de). SHA-256:
  `7bd51f3662114ec3e55c0b07bf7d9fb1d057056e0ad02e9940264856c610f037`.
- Üretim (25 Aralık 2026): depo dışında geçici bir worktree açıldı
  (`git worktree add --detach <geçici-dizin>/v031 v0.3.1`); o ağaca geçici bir örnek,
  `crates/core/examples/fikstur_yaz.rs`, eklendi. Örnek aşağıdaki yapılandırmayı
  `serde_json::from_str` ile `AllocationConfig`'e çevirir, `Allocator::new` → `step(100_000)`
  (kabule dek) → `finish` → `sonuc_yaz` ile sonucu ikinci argümandaki dosyaya yazar. Komut, geçici
  ağaçta:
  `CARGO_TARGET_DIR=<geçici-dizin>/hedef-v031 cargo run -q --locked -p equiset-core --example
  fikstur_yaz -- <depo>/testdata/ozel-duzeyler.xlsx
  <depo>/testdata/surumler/v0.3.1-ozel-duzeyler-sonuc.xlsx`. Aynı komut ikinci kez geçici bir
  dosyaya çalıştırıldı; iki çıktı bayt bayt aynıdır. Etikete hiçbir şey işlenmedi; worktree
  `git worktree remove --force` ile kaldırıldı.
- Yapılandırma (v0.3.1 tipleriyle, örneğin içindeki metin):

  ```json
  {
    "input_name": "ozel-duzeyler.xlsx",
    "sheet": "Katılımcılar",
    "header_row": 1,
    "kimlik_sutunu": 0,
    "columns": [
      {"index": 0, "header": "Kimlik", "tur": "kullanilamaz", "dengelensin": false, "esit_dagit": false, "merges": []},
      {"index": 1, "header": "Yaş", "tur": "sayi", "dengelensin": true, "esit_dagit": false, "merges": []},
      {"index": 2, "header": "Durum", "tur": "secenek", "dengelensin": true, "esit_dagit": false,
       "merges": [{"from": ["Belki", "Bilmiyorum"], "to": "Diğer"}]},
      {"index": 3, "header": "Yanıt", "tur": "secenek", "dengelensin": true, "esit_dagit": true, "merges": []}
    ],
    "n_t": 20,
    "n_c": 20,
    "group_labels": ["Deney", "Kontrol"],
    "p_a": "0.05",
    "alfa": "0.05",
    "missing": "mean_indicator",
    "seed": "5",
    "created_at_unix_ms": 1700000000000
  }
  ```

- v0.3.1'in kurduğu düzeyler (örneğin standart hata çıktısı): `Durum` `Evet`, `Hayır`, `Missing`,
  `Other`, `eksik`, `Diğer` (4 metin `Diğer` + birleştirilen `Belki`, `Bilmiyorum`), `Eksik`
  (5 boş + 4 `Eksik` + 5 ` Eksik `); `Yanıt` `DOĞRU` (mantıksal ve metin), `YANLIŞ`, `TRUE`,
  `FALSE`, `Eksik`.
- SHA-256: `e6fea3c77f8a23add9a9527e3f81f23e990aab33ef71d18282f3eb3ad55c9acd`
  (`tests/parametreler.rs`, `fiksturler_donmus`).
- Sınayan testler: `tests/bicim3.rs` (`v031_ozel_duzeyler_ayni_uretilir`,
  `surum3_ingilizce_adlar_katilir`, `eski_surum_atamalari_ayni_uretilir`),
  `tests/analiz_eski_surum.rs` (Görev 20a: `v031_ozel_duzeyler_tasarimi_kurulur`,
  `v031_ozel_duzeyler_dosyanin_surumuyle_analiz_edilir`), `tests/altin_analiz.rs`
  (`v031_ozel_duzeyler`, altın `testdata/altin-analiz/v031_ozel_duzeyler.json`).
- Yeniden doğrulama (1 Ocak 2027, Görev 20a): aynı yöntemle yeniden üretildi. `v0.3.1` etiketinden
  (`ed42d9535ff0596824b9f23d11f4aca05c2bf0c7`) geçici worktree
  (`git worktree add --detach <geçici-dizin>/v031-wt v0.3.1`), geçici örnek
  `crates/core/examples/fikstur_yaz.rs` (aşağıda, `v0.3.1-not-assigned-sonuc.xlsx`), yukarıdaki
  yapılandırma bir JSON dosyasında:
  `CARGO_TARGET_DIR=<geçici-dizin>/hedef-v031 cargo run -q --locked -p equiset-core --example
  fikstur_yaz -- <geçici-dizin>/ozel-duzeyler.json <depo>/testdata/ozel-duzeyler.xlsx
  <geçici-dizin>/ozel-1.xlsx`, iki kez. İki çıktı da bu dosyayla bayt bayt aynıdır (SHA-256 yukarıdaki).
- Veri tamamen sentetiktir; gerçek katılımcı verisi içermez.

## v0.3.1-not-assigned-sonuc.xlsx

- Kaynak sürüm: `v0.3.1` etiketi (`ed42d9535ff0596824b9f23d11f4aca05c2bf0c7`; `bicim_surumu` 2).
  Amaç (Görev 20a): Deney grubunun adı "Not assigned". v0.3.1 yalnızca "Atanmadı"yı yasaklıyordu
  (`config.rs` `etiketleri_dogrula`); bu kurulum v0.3.1'de geçerlidir ve atama kabul edildi. Sürüm 3
  "Not assigned"ı da yasaklar; analiz dosyanın sürümünün kuralını uygulamalıdır.
- Girdi: `testdata/ornek-kucuk.xlsx` (v0.3.1 etiketindekiyle aynı; SHA-256
  `9a7b0b034206987ebcb7fa3a2c3c9216a6b1feca2c4d27b7ecfbd8590280e56f`).
- Üretim (1 Ocak 2027): depo dışında geçici worktree
  (`git worktree add --detach <geçici-dizin>/v031-wt v0.3.1`); o ağaca geçici bir örnek,
  `crates/core/examples/fikstur_yaz.rs`, eklendi. Örnek birinci argümandaki yapılandırma JSON'unu
  `serde_json::from_str` ile `AllocationConfig`'e çevirir, ikinci argümandaki girdiyle
  `Allocator::new` → `step(100_000)` (kabul denetlenir) → `finish` → `sonuc_yaz` ile sonucu üçüncü
  argümandaki dosyaya yazar. Komut, geçici ağaçta:
  `CARGO_TARGET_DIR=<geçici-dizin>/hedef-v031 cargo run -q --locked -p equiset-core --example
  fikstur_yaz -- <geçici-dizin>/not-assigned.json <depo>/testdata/ornek-kucuk.xlsx
  <depo>/testdata/surumler/v0.3.1-not-assigned-sonuc.xlsx` (çıktı yolu doğrudan bu dizin). Aynı komut
  iki kez daha geçici dosyalara çalıştırıldı; üç çıktı bayt bayt aynıdır. Kabul edilen atamanın
  M'si 1.9899312878427104e-2. Etikete hiçbir şey işlenmedi; worktree `git worktree remove` ile
  kaldırıldı.
- Yapılandırma (v0.3.1 tipleriyle; `ornek_kucuk` senaryosunun rolleri: Kimlik kimlik, Yaş sayı,
  Cinsiyet seçenek ve dengelenir, öbürleri kapalı):

  ```json
  {
    "input_name": "ornek-kucuk.xlsx",
    "sheet": "Katılımcılar",
    "header_row": 1,
    "kimlik_sutunu": 0,
    "columns": [
      {"index": 0, "header": "Kimlik", "tur": "kullanilamaz", "dengelensin": false, "esit_dagit": false, "merges": []},
      {"index": 1, "header": "Yaş", "tur": "sayi", "dengelensin": true, "esit_dagit": false, "merges": []},
      {"index": 2, "header": "Cinsiyet", "tur": "secenek", "dengelensin": true, "esit_dagit": false, "merges": []},
      {"index": 3, "header": "Öğrenim düzeyi", "tur": "secenek", "dengelensin": false, "esit_dagit": false, "merges": []},
      {"index": 4, "header": "İl", "tur": "secenek", "dengelensin": false, "esit_dagit": false, "merges": []},
      {"index": 5, "header": "Şube", "tur": "secenek", "dengelensin": false, "esit_dagit": false, "merges": []}
    ],
    "n_t": 10,
    "n_c": 10,
    "group_labels": ["Not assigned", "Kontrol"],
    "p_a": "0.05",
    "alfa": "0.05",
    "missing": "mean_indicator",
    "seed": "1",
    "created_at_unix_ms": 1700000000000
  }
  ```

- Geçici örnek (`crates/core/examples/fikstur_yaz.rs`, v0.3.1 ağacında):

  ```rust
  use equiset_core::{AllocationConfig, Allocator, parse_sheet, sonuc_yaz};

  fn main() {
      let a: Vec<String> = std::env::args().collect();
      if a[1] == "--basliklar" {
          let b = std::fs::read(&a[2]).unwrap();
          let p = parse_sheet(&b, &a[3], 1).unwrap();
          println!("{:?}", p.headers);
          return;
      }
      let c: AllocationConfig =
          serde_json::from_str(&std::fs::read_to_string(&a[1]).unwrap()).unwrap();
      let girdi = std::fs::read(&a[2]).unwrap();
      let mut al = Allocator::new(&girdi, c).unwrap_or_else(|e| panic!("kurulum: {e}"));
      let p = al.step(100_000).unwrap();
      assert!(p.accepted, "kabul yok");
      let s = al.finish().unwrap();
      std::fs::write(&a[3], sonuc_yaz(&s).unwrap()).unwrap();
      eprintln!("yazildi: {} (m = {:e})", a[3], s.atama.m);
  }
  ```

- SHA-256: `7a3d986938c7c9e40d8583495763aa8f309c4ee969ba0c216154638ded4511fb`.
- Sınayan testler: `tests/analiz_eski_surum.rs` (`v031_not_assigned_tasarimi_kurulur`,
  `v031_not_assigned_dosyanin_surumuyle_analiz_edilir`), `tests/altin_analiz.rs`
  (`v031_not_assigned`, altın `testdata/altin-analiz/v031_not_assigned.json`), `tests/bicim3.rs`
  (`eski_surum_atamalari_ayni_uretilir`), `tests/parametreler.rs` (`fiksturler_donmus`).
- Veri tamamen sentetiktir; gerçek katılımcı verisi içermez.

## v0.3.1-diger-other-girdi.xlsx, v0.3.1-diger-other-sonuc.xlsx

- Kaynak sürüm: `v0.3.1` etiketi (`ed42d9535ff0596824b9f23d11f4aca05c2bf0c7`; `bicim_surumu` 2).
  Amaç (Görev 20e, "20e'ye ek" a; proje sahibi, 1 Ocak 2027): ayrılmalı analizde denge tablosunda
  "Other" satırı görünür. Dengelenen seçenekli `Durum` sütununda düz metin "Other" (40 kişi) ve
  "Belki"/"Bilmiyorum"un (20 + 20) birleştirildiği "Diğer"; öbür seçenekler "Evet" ve "Hayır" (40'ar
  kişi). 160 kişi, 60/60 atandı; atama anında her seçenekte her grupta 10'dan çok kişi var (K3a
  gizlemez). Sürüm 2'de "Other" verideki düz değerdir, "Diğer"e katılmaz.
- Üretim (2 Ocak 2027): depo dışında geçici worktree
  (`git worktree add --detach <geçici-dizin>/v031-wt v0.3.1`); o ağaca geçici bir örnek,
  `crates/core/examples/fikstur_yaz.rs` (aşağıda), eklendi. Komutlar, geçici ağaçta
  (`CARGO_TARGET_DIR=<geçici-dizin>/hedef-v031 cargo build -q --locked -p equiset-core --example
  fikstur_yaz`; `E=<geçici-dizin>/hedef-v031/debug/examples/fikstur_yaz`):
  `$E --girdi <depo>/testdata/surumler/v0.3.1-diger-other-girdi.xlsx` ve
  `$E <geçici-dizin>/diger-other.json <depo>/testdata/surumler/v0.3.1-diger-other-girdi.xlsx
  <depo>/testdata/surumler/v0.3.1-diger-other-sonuc.xlsx` (çıktı yolları doğrudan bu dizin). İki
  komut önce geçici dosyalara ikişer kez çalıştırıldı; çıktılar bayt bayt aynıdır ve bu dosyalarla
  aynıdır. Kabul edilen atamanın M'si 6.754680908106792e-1. Etikete hiçbir şey işlenmedi; worktree
  `git worktree remove` ile kaldırıldı.
- Yapılandırma (`diger-other.json`, v0.3.1 tipleriyle):

  ```json
  {
    "input_name": "v0.3.1-diger-other-girdi.xlsx",
    "sheet": "Katılımcılar",
    "header_row": 1,
    "kimlik_sutunu": 0,
    "columns": [
      {"index": 0, "header": "Kimlik", "tur": "kullanilamaz", "dengelensin": false, "esit_dagit": false, "merges": []},
      {"index": 1, "header": "Yaş", "tur": "sayi", "dengelensin": true, "esit_dagit": false, "merges": []},
      {"index": 2, "header": "Durum", "tur": "secenek", "dengelensin": true, "esit_dagit": false,
       "merges": [{"from": ["Belki", "Bilmiyorum"], "to": "Diğer"}]}
    ],
    "n_t": 60,
    "n_c": 60,
    "group_labels": ["Deney", "Kontrol"],
    "p_a": "0.05",
    "alfa": "0.05",
    "missing": "mean_indicator",
    "seed": "31",
    "created_at_unix_ms": 1798848000000
  }
  ```

- Geçici örnek (`crates/core/examples/fikstur_yaz.rs`, v0.3.1 ağacında):

  ```rust
  use equiset_core::{AllocationConfig, Allocator, sonuc_yaz};
  use rust_xlsxwriter::{DocProperties, ExcelDateTime, Workbook};

  /// Girdi: 160 kişi. Durum: Evet 40, Hayır 40, Other 40 (düz metin), Belki 20 + Bilmiyorum 20
  /// (birleştirilip "Diğer"). Yaş sayı, boş hücre yok.
  fn girdi_yaz(yol: &str) {
      let mut wb = Workbook::new();
      let tarih = ExcelDateTime::from_ymd(2027, 1, 2).unwrap();
      wb.set_properties(&DocProperties::new().set_creation_datetime(&tarih));
      let ws = wb.add_worksheet();
      ws.set_name("Katılımcılar").unwrap();
      for (c, b) in ["Kimlik", "Yaş", "Durum"].iter().enumerate() {
          ws.write_string(0, c as u16, *b).unwrap();
      }
      for i in 0..160u32 {
          let r = i + 1;
          ws.write_string(r, 0, format!("K{:03}", i + 1)).unwrap();
          ws.write_number(r, 1, f64::from(18 + (i * 7 + 3) % 43)).unwrap();
          let durum = match i % 8 {
              0 | 1 => "Evet",
              2 | 3 => "Hayır",
              4 | 5 => "Other",
              6 => "Belki",
              _ => "Bilmiyorum",
          };
          ws.write_string(r, 2, durum).unwrap();
      }
      wb.save(yol).unwrap();
  }

  fn main() {
      let a: Vec<String> = std::env::args().collect();
      if a[1] == "--girdi" {
          girdi_yaz(&a[2]);
          return;
      }
      let c: AllocationConfig =
          serde_json::from_str(&std::fs::read_to_string(&a[1]).unwrap()).unwrap();
      let girdi = std::fs::read(&a[2]).unwrap();
      let mut al = Allocator::new(&girdi, c).unwrap_or_else(|e| panic!("kurulum: {e}"));
      let p = al.step(100_000).unwrap();
      assert!(p.accepted, "kabul yok");
      let s = al.finish().unwrap();
      std::fs::write(&a[3], sonuc_yaz(&s).unwrap()).unwrap();
      eprintln!("yazildi: {} (m = {:e})", a[3], s.atama.m);
  }
  ```

- SHA-256: girdi `c534a601f5ca021ea4ae8bee7ef869945bb1c69b7a03b7a46c83d22896d7f780`; sonuç
  `04b0c5c3e9c75655c033aee9fad75550f95a49073d4e60092c735a3575ecf3a8`.
- Sınayan testler: `tests/analiz_eski_surum.rs` (`v031_diger_other_denge_satiri_gorunur`, sonuç
  sütunlu kopyasıyla), `tests/altin_analiz.rs` (`v031_diger_other`, altın
  `testdata/altin-analiz/v031_diger_other.json`), `tests/bicim3.rs` (`eski_surum_atamalari_ayni_uretilir`),
  `tests/parametreler.rs` (`fiksturler_donmus`).
- Veri tamamen sentetiktir; gerçek katılımcı verisi içermez.

## v0.4.0-tabakali-60-sonuc.xlsx

- Kaynak sürüm: `v0.4.0` etiketi (commit `32d79b6a0d024f0ab04a11cb3a7dccb16709f9a6`;
  `bicim_surumu` 3). Amaç (Görev 20e, B; proje sahibi, 2 Ocak 2027): `evet_hayir` senaryosunun
  tasarımının (`analiz_senaryolar::tabakali_60`) atama dosyası, sabit dosya olarak. Bu dosyanın
  üzerine negatif oran farklı evet/hayır sonucu eklenir.
- Girdi: `testdata/tabakali-600.xlsx`. Roller: Kimlik kimlik; Yaş, Puan, Gelir sayı; Cinsiyet,
  Öğrenim düzeyi seçenek; İl seçenek + orantılı dağıt (tabaka); Şube kapalı. Ayrıca 30/30, tohum
  20261210, eksik = ortalama + gösterge, `dil` "tr", `created_at_unix_ms` 0.
- Yapılandırma: v050'de `senaryolar::yapilandirma(..)`'nın `serde_json` dökümü
  (`tabakali60.json`, SHA-256 `c212c2f40abbc68c69826ff2160812769980e034532095410a87baee876ed2ad`).
  Alanlar: `input_name` "dogrulama.xlsx", `sheet` "Sheet1", `header_row` 1, `kimlik_sutunu` 0. Her
  sütunda `merges` boş, `ondalik_ayirici` "otomatik", `apa_goster` true. `n_t`/`n_c` 30, `group_labels`
  Deney/Kontrol, `p_a` ve `alfa` "0.05", `missing` "mean_indicator", `seed` "20261210".
  | index | header | tur | dengelensin | esit_dagit |
  |---|---|---|---|---|
  | 0 | Kimlik | kullanilamaz | false | false |
  | 1 | Yaş | sayi | true | false |
  | 2 | Puan | sayi | true | false |
  | 3 | Gelir | sayi | true | false |
  | 4 | Cinsiyet | secenek | true | false |
  | 5 | Öğrenim düzeyi | secenek | true | false |
  | 6 | İl | secenek | true | true |
  | 7 | Şube | kullanilamaz | false | false |
- Üretim (2 Ocak 2027):
  - Depo dışında geçici worktree: `git worktree add --detach <geçici-dizin>/v040-wt v0.4.0`.
  - O ağaca geçici bir örnek (`crates/core/examples/fikstur_yaz.rs`) eklendi. Örnek,
    yapılandırmayı `serde_json::from_str` ile `AllocationConfig`'e çevirir, sonra
    `Allocator::new` → kabule dek `step(100_000)` → `finish` → `sonuc_yaz`.
  - Komut, geçici ağaçta (`CARGO_TARGET_DIR=<geçici-dizin>/hedef-v040`):
    `fikstur_yaz <geçici-dizin>/tabakali60.json <depo>/testdata/tabakali-600.xlsx
    <depo>/testdata/surumler/v0.4.0-tabakali-60-sonuc.xlsx`.
  - Önce iki kez geçici dosyaya çalıştırıldı; çıktılar bayt bayt aynıdır. Aynı baytları v050'nin
    testteki `tabakali_60()`'ı da üretir. M = 1.7674493638554574.
  - Etikete hiçbir şey işlenmedi; worktree `git worktree remove --force` ile kaldırıldı.
- SHA-256: `de37a23d9daef09dcaecc298241cdce33dfd0df9495967e523a39b9b07dbf24c`.
- Sınayan testler: `tests/bicim3.rs` (`eski_surum_atamalari_ayni_uretilir`), `tests/parametreler.rs`
  (`fiksturler_donmus`), `tests/analiz_eski_surum.rs` (sonuç sütunlu kopyasıyla
  `v040_evet_hayir_negatif_fark`).
- Veri tamamen sentetiktir; gerçek katılımcı verisi içermez.

## v0.4.0-gosterge-girdi.xlsx, v0.4.0-gosterge-sonuc.xlsx, v0.4.0-en-gosterge-girdi.xlsx, v0.4.0-en-gosterge-sonuc.xlsx

- Kaynak sürüm: atama dosyaları `v0.4.0` etiketinin çekirdeğiyle (commit
  `32d79b6a0d024f0ab04a11cb3a7dccb16709f9a6`; `bicim_surumu` 3). Amaç (Görev 20d; proje sahibi, 2 Ocak
  2027): analiz örneğinde dengede eksik göstergesi satırı ("Eksik: Yaş" / "Missing: Age") ve
  İngilizce analiz çıktısını sabitleyen ilk altın (`v040_gosterge`, `v040_gosterge_en`).
- Girdiler (katılımcı dosyası, sayfa "Sheet1"): `analiz_senaryolar::gosterge_girdi` (v050
  `crates/core/tests/analiz_senaryolar/mod.rs`; rust_xlsxwriter, sabit oluşturma zamanı). 80 kişi;
  "Kimlik"/"ID" ("P000"…), "Yaş"/"Age" (sayı; i mod 8 ∈ {0, 3, 5} olan 30 satırda boş, öbürlerinde
  20 + ⌊40·u⌋), "Cinsiyet"/"Gender" ("Kadın"/"Erkek", "Female"/"Male"; u < 0,5); u'lar
  `ChaCha20Rng::seed_from_u64(9361)` akışından, satır sırasıyla. İngilizce girdi aynı akışla yazılır;
  yalnızca başlıklar ve seçenek adları İngilizcedir.
- Yapılandırma (`analiz_senaryolar::gosterge_yapilandirma`; `serde_json` dökümleri depo dışında,
  kanıt kaydında): `senaryolar::yapilandirma(girdi, "Sheet1", [Id, Numeric, Categorical], 40, 40,
  20261210)`: `input_name` "dogrulama.xlsx", `header_row` 1, `kimlik_sutunu` 0, eksik = ortalama +
  gösterge, `p_a` ve `alfa` "0.05", `created_at_unix_ms` 0; Türkçede `dil` "tr" ve Deney/Kontrol,
  İngilizcede `dil` "en" ve Treatment/Control.
- Üretim (2 Ocak 2027):
  - v050'de depoya girmeyen geçici bir test (`crates/core/tests/gecici_fikstur_20d.rs`) girdileri,
    yapılandırma JSON'larını ve v050 yazıcısının atama dosyalarını geçici bir dizine yazdı.
  - Depo dışında geçici worktree: `git worktree add --detach <geçici-dizin>/v040-wt v0.4.0`. O ağaca
    geçici bir örnek (`crates/core/examples/fikstur_yaz.rs`) eklendi: yapılandırmayı
    `serde_json::from_str` ile `AllocationConfig`'e çevirir; `Allocator::new` → kabule dek
    `step(100_000)` → `finish` → `sonuc_yaz`. Komut (`CARGO_TARGET_DIR=<geçici-dizin>/hedef-v040`,
    `--release`): `fikstur_yaz <yapılandırma.json> <girdi.xlsx> <çıktı.xlsx>`, her dil için iki kez.
  - Sonuç: v0.4.0'ın iki koşusu ve v050'nin çıktısı bayt bayt aynıdır (iki dilde). M =
    0.23969618793395492 (iki dilde aynı). Etikete hiçbir şey işlenmedi; worktree `git worktree remove
    --force` ile kaldırıldı.
- SHA-256:
  - `v0.4.0-gosterge-girdi.xlsx`: `bb5489ab2858cba903271106314f6c48329b92f909b1cd56d30a377ae53d065e`
  - `v0.4.0-gosterge-sonuc.xlsx`: `adbbf9bb2e998626d2cda7b56fc972b202016c72cbd083517e9a511ca6081a90`
  - `v0.4.0-en-gosterge-girdi.xlsx`: `b639870d5df23fff99435038d723b5c3430e93a70a0705a4eafbaf772df86e5f`
  - `v0.4.0-en-gosterge-sonuc.xlsx`: `2fe759de863d3028db5a6f6d813c73a67f8c4f9422751c4010a67a9e71228766`
- Sınayan testler: `tests/bicim3.rs` (`eski_surum_atamalari_ayni_uretilir`), `tests/parametreler.rs`
  (`fiksturler_donmus`), `tests/analiz_eski_surum.rs` (sonuç sütunlu kopyalarıyla),
  `tests/altin_analiz.rs` (`v040_gosterge`, `v040_gosterge_en`).
- Veri tamamen sentetiktir; gerçek katılımcı verisi içermez.

## v0.4.0-en-tabakali-60-girdi.xlsx, v0.4.0-en-tabakali-60-sonuc.xlsx

- Kaynak sürüm: atama dosyası `v0.4.0` etiketinin çekirdeğiyle (commit
  `32d79b6a0d024f0ab04a11cb3a7dccb16709f9a6`; `bicim_surumu` 3). Amaç (Görev 20d; proje sahibi, 2 Ocak
  2027): `evet_hayir` altınının İngilizce ikizi (`evet_hayir_en`), İngilizce arayüzde; sayı alanları
  `evet_hayir` ile bit düzeyinde aynı.
- Girdi: `testdata/tabakali-600.xlsx`'in İngilizcesi; satırlar ve sayılar aynı, yalnızca başlıklar ve
  seçenek adları çevrildi (calamine ile okunup rust_xlsxwriter ile, sabit oluşturma zamanıyla yeniden
  yazıldı): Kimlik → ID, Yaş → Age, Puan → Score, Gelir → Income, Cinsiyet → Gender, Öğrenim düzeyi →
  Education, İl → City, Şube → Branch; Kadın → Female, Erkek → Male, Lise → High school, Önlisans →
  Associate degree, Lisans → Bachelor's, Yüksek lisans → Master's, İstanbul → Istanbul, İzmir → Izmir
  (Ankara, Bursa, Trabzon, A/B/C ve kimlikler aynı).
- Yapılandırma: `v0.4.0-tabakali-60-sonuc.xlsx`'inkiyle aynı roller, 30/30, tohum 20261210; `dil` "en",
  Treatment/Control, `input_name` "dogrulama.xlsx".
- Üretim (2 Ocak 2027): gösterge dosyalarındaki yöntemle. Geçici test (`gecici_20d_son.rs`, depoya
  girmedi) girdiyi ve yapılandırmayı yazdı; v0.4.0 worktree'sindeki `fikstur_yaz` örneği atamayı üç kez
  yazdı (`--release`, ayrı `CARGO_TARGET_DIR`). Üç çıktı ve v050'nin çıktısı bayt bayt aynıdır. M =
  1.7674493638554574 (Türkçe `v0.4.0-tabakali-60-sonuc.xlsx` ile aynı). Worktree kaldırıldı.
- SHA-256:
  - `v0.4.0-en-tabakali-60-girdi.xlsx`: `ca950b5d2c044a83fe65b2752aac91b317f203f3567d18ac5907b4cdc14d7189`
  - `v0.4.0-en-tabakali-60-sonuc.xlsx`: `3dfe8c9ee87fc656a908c1d983aa0bd09f27131aacb5bada3c143be5493c4772`
- Sınayan testler: `tests/bicim3.rs`, `tests/parametreler.rs`, `tests/analiz_eski_surum.rs`,
  `tests/altin_analiz.rs` (`evet_hayir_en`), `tests/analiz_dil.rs` (`evet_hayir_aralik_iki_dilde_yok`).
- Veri tamamen sentetiktir; gerçek katılımcı verisi içermez.

## Sonuç sütunlu analiz girdileri (`…-sonuclu*.xlsx`, Görev 20e)

- Amaç (proje sahibi, 1 Ocak 2027, "20e'ye ek" b): analiz testlerinin sonuç sütunlu girdileri
  sabit dosyadır, testte yazılmaz; böylece altın analiz dosyaları yazıcıdaki değişikliklerden
  bağımsız olur. Her dosya, bu dizindeki bir sonuç dosyasının Atama sayfasının en sağına "Son test"
  sonuç sütunu eklenmiş kopyasıdır. Kaynak sonuç dosyaları eski sürümlerin kendi koduyla yazılmıştır
  (yukarıdaki bölümler); sütunu ekleyen araç v050'nin test yardımcısıdır.
- Üretim (2 Ocak 2027): v050 dalında `a98e79d` üzerinde, depoya girmeyen geçici bir test
  (`crates/core/tests/gecici_fikstur_20e.rs`) `crates/core/tests/analiz_senaryolar/mod.rs`'teki
  `sonuc_ekle` ile (bütün sayfalar değerleriyle, sabit oluşturma zamanıyla, 2023-11-14 22:13:20,
  rust_xlsxwriter ile yeniden yazılır) dosyaları yazdı:
  `EQUISET_20E_HEDEF=<depo>/testdata/surumler/ cargo test -q --locked -p equiset-core --test
  gecici_fikstur_20e -- --ignored` (çıktı yolları doğrudan bu dizin). Aynı test önce iki ayrı
  geçici dizine çalıştırıldı; iki çıktı bayt bayt aynıdır ve bu dosyalarla aynıdır. Altın analiz
  dosyalarına giren yedi dosyanın SHA-256'sı, altının `girdi_sha256`'sıyla aynıdır (bu girdiler
  eskiden testte aynı kuralla ve aynı baytlarla yazılıyordu; altınlar değişmedi).
- Kural: `r = ChaCha20Rng::seed_from_u64(tohum)`; dosya sırasıyla her kişi satırı için
  e = 50 + 2·gürültü (`gurultu`: 12 tekdüze değerin toplamı − 6).

  | Dosya | Kaynak | Tohum | Değer | SHA-256 | Altın |
  |---|---|---|---|---|---|
  | `v0.2.0-ornek-kucuk-sonuclu.xlsx` | `v0.2.0-ornek-kucuk-sonuc.xlsx` | 9301 | Deney e + 1,5; Kontrol e; atanmayan ilk ikisi e, öbürleri boş | `ffb465fa7cc806d6586891c54d52686778da6c2e00dedd20fe212de40eaa753c` | `v020_ornek_kucuk` |
  | `v0.3.0-ornek-kucuk-sonuclu.xlsx` | `v0.3.0-ornek-kucuk-sonuc.xlsx` | 9301 | aynı | `f1c7b8c6cf243c63c6d03727d206a6bc1e2ae521aca15c4a13a9f1dc2283a147` | `v030_ornek_kucuk` (ve `siralanmis_atama`) |
  | `v0.3.1-ornek-kucuk-sonuclu.xlsx` | `v0.3.1-ornek-kucuk-sonuc.xlsx` | 9301 | aynı | `77fa02be06c5b4207549d1219ba7e057a608cde7a7759fcd4e7a9682995db5ed` | (yok; `v031_ornek_kucuk_v030_ile_ayni_analiz_edilir`) |
  | `v0.3.1-ozel-duzeyler-sonuclu.xlsx` | `v0.3.1-ozel-duzeyler-sonuc.xlsx` | 9311 | aynı | `f712f65bccf7040cac1b53d6317a3a8d6a69f04b2d1350b1d2d84a99b0189b7c` | `v031_ozel_duzeyler` |
  | `v0.3.1-not-assigned-sonuclu.xlsx` | `v0.3.1-not-assigned-sonuc.xlsx` | 9321 | aynı | `8bd6b0816252292904194e04430570a2fda9d39ed39183a4c3d0620211980040` | `v031_not_assigned` |
  | `v0.3.0-ornek-kucuk-sonuclu-kucuk.xlsx` | `v0.3.0-ornek-kucuk-sonuc.xlsx` | 9004 | yalnızca ilk 2 Deney (e + 1) ve ilk 3 Kontrol (e) | `3145b3b825ec11b39cd88788fedb6d15cbfec2779a7348c1651363b0e27b89a6` | `kucuk` |
  | `v0.3.0-ornek-kucuk-sonuclu-tau-tanimsiz.xlsx` | `v0.3.0-ornek-kucuk-sonuc.xlsx` | 9101 | yalnızca Deney (e) | `b64372287202c2c82c98bf5932b2e3d73fa898e787e722a6e4bf01d684d48d83` | `tau_tanimsiz` |
  | `v0.3.0-ornek-kucuk-sonuclu-sdp-sifir.xlsx` | `v0.3.0-ornek-kucuk-sonuc.xlsx` | — | her atanan 5 | `622e5d4cabc5370acb86f6d9e0ebf3af27044a892ab303b14afcb562d24151e3` | `sdp_sifir` |
  | `v0.3.1-diger-other-sonuclu.xlsx` | `v0.3.1-diger-other-sonuc.xlsx` | 9341 | her kişide önce e, sonra u = tekdüze; atananın sonucu u ≥ 0,1 ise (Deney e + 0,25, Kontrol e), değilse boş; atanmayanlar boş | `1520092f04872d7bfb5332004741bd0eed9db89f9713e5ff45960662508b771a` | `v031_diger_other` |
  | `v0.3.1-diger-other-sonuclu-etki15.xlsx` | `v0.3.1-diger-other-sonuc.xlsx` | 9341 | aynı kural, Deney e + 1,5 (Görev 20e, A: p en küçük değerde) | `1891906bd44e858b8745c9da077c51cad1cb5791a8239143d8ac1b5618359db9` | `v031_diger_other_etki15` (ve `v031_diger_other_etki15_p_tabanda`) |
  | `v0.4.0-tabakali-60-sonuclu-evet-hayir-negatif.xlsx` | `v0.4.0-tabakali-60-sonuc.xlsx` | 9351 | her kişide u, v tekdüze; k. tabakada (ilk görülme sırasıyla, 0'dan) Kontrol P(1) = 0,3 + 0,1·k, Deney 0,25 eksik; atananın sonucu v ≥ 0,08 ise 1{u < P}, değilse boş; atanmayanlar boş (Görev 20e, B) | `4c320191a7f8fdb7058984aa75f504b8f2524a1bf9b6490f80f90844eaa376f0` | `v040_evet_hayir_negatif` (ve `v040_evet_hayir_negatif_fark`) |

  | `v0.4.0-gosterge-sonuclu.xlsx` | `v0.4.0-gosterge-sonuc.xlsx` | 9361 | akış girdinin yazılışından sonra sürer (`gosterge_sonuc_ekle`); her kişide e, sonra u; atananın sonucu u ≥ 0,15 ise (Deney e + 0,5, Kontrol e), değilse boş; atanmayan yok; sütun "Son test" (Görev 20d) | `37a95bd638c15f249c3f4505760dbba6c2b38fe307aab8fa51fe7ad43b16fb10` | `v040_gosterge` |
  | `v0.4.0-en-gosterge-sonuclu.xlsx` | `v0.4.0-en-gosterge-sonuc.xlsx` | 9361 | aynı kural; sütun "Post test" | `8ae74927b068c864ab873aa81708724baf854a6d93fa1762cd35c3359710f05a` | `v040_gosterge_en` |

  | `v0.4.0-en-tabakali-60-sonuclu-evet-hayir.xlsx` | `v0.4.0-en-tabakali-60-sonuc.xlsx` | 9006 | `evet_hayir`'in kuralı (`analiz_senaryolar::evet_hayir_sonucu`): k. tabakada (ilk görülme sırasıyla) Kontrol P(1) = 0,3 + 0,1·k, Deney 0,25 fazlası, %8 boş; sütun "Post test" (Görev 20d) | `913fcfafa2ee9efff16f62a66f5010e7360d2892d2bc3587befc1f733a48add1` | `evet_hayir_en` |

  `evet_hayir`'in İngilizce ikizinin sonuç sütununu geçici test (`gecici_20d_son.rs`, v050 `c0c2f94`
  üzerinde) v0.4.0'ın yazdığı atama dosyasına ekledi (`evet_hayir_en_sonuclu`).

  Gösterge dosyalarının sonuç sütununu geçici test (`gecici_fikstur_20d.rs`, v050 `3b7daab` üzerinde)
  v0.4.0'ın yazdığı atama dosyalarına ekledi: `EQUISET_20D_SONUC=<depo>/testdata/surumler cargo test
  -p equiset-core --test gecici_fikstur_20d sonuclu -- --ignored`. Çıktılar, proje sahibine gösterilen
  önizlemenin girdileriyle bayt bayt aynıdır (`analiz_senaryolar::gosterge_dosyasi`'nın çıktısı).

  Geçici testin `sonuclu` işlevi (ilk beş satır) bugünkü `altin_analiz.rs`'ten kaldırılan işlevin
  aynısıdır; `kucuk`, `tau_tanimsiz` ve `sdp_sifir` satırları `analiz_senaryolar/mod.rs`'teki
  eski kurucuların çıktısıdır (kurallar bu kurucuların belge yorumlarında da duruyor). Geçici test
  depoya girmedi.

  `v0.3.1-diger-other-sonuclu.xlsx` (2 Ocak 2027, proje sahibinin kararıyla yeniden yazıldı): ilk
  sürümü etki 1,5 ile yazılmıştı (SHA-256 `1891906b…9b7c`; p en küçük değerdeydi). Proje sahibi p'nin
  ortalarda çıkmasını istedi (0,05–0,5). Aynı kural ve tohumla etki 0; 0,25; 0,5; 0,75; 1 tarandı
  (p sırasıyla 0,302; 0,117; 0,035; 0,0082; 0,0016; denge satırları beşinde de aynı) ve 0,25 seçildi
  (p 0,117, güven aralığı [−0,168; 1,583]). Dosyayı depoya girmeyen geçici bir test
  (`crates/core/tests/gecici_etki_20e.rs`, a98e79d'nin `sonuc_ekle`'si; v050 `c4858cb` ağacında)
  yazdı: `EQUISET_20E_ETKI=0.25 EQUISET_20E_HEDEF=<depo>/testdata/surumler/v0.3.1-diger-other-sonuclu.xlsx
  cargo test -q --release --locked -p equiset-core --test gecici_etki_20e yaz -- --ignored`. Önce iki
  geçici dosyaya çalıştırıldı; üç çıktı bayt bayt aynıdır.

  A ve B (2 Ocak 2027, proje sahibinin kararı; altınları onayla eklendi: `v031_diger_other_etki15`,
  `v040_evet_hayir_negatif`):
  - Yazan: depoya girmeyen geçici test `crates/core/tests/gecici_ab_20e.rs`, v050 `964bfdf`
    ağacında, aynı `sonuc_ekle` ile:
    `EQUISET_20E_HEDEF=<depo>/testdata/surumler/ cargo test -q --locked -p equiset-core --test
    gecici_ab_20e yaz -- --ignored`.
  - Önce iki geçici dizine çalıştırıldı; üç çıktı bayt bayt aynıdır.
  - A'nın baytları, etki 1,5 ile yazılmış ilk `v0.3.1-diger-other-sonuclu.xlsx`'inkiyle aynıdır
    (`1891906b…9b7c`).
  - B'nin kuralı, `analiz_senaryolar/mod.rs`'teki `evet_hayir` kuralıdır; tek fark Deney'in
    olasılığından 0,25 çıkarılmasıdır.
- Sınayan testler: `tests/analiz_eski_surum.rs` (`sonuclu_fiksturler_donmus`,
  `sonuclu_fiksturlerin_parametreleri_kaynakla_ayni`; v0.3.1 dosyalarının
  analizi), `tests/altin_analiz.rs` (on altın: yedi eski senaryo, `v031_diger_other`,
  `v031_diger_other_etki15`, `v040_evet_hayir_negatif`), `tests/analiz_yaz.rs` ve `tests/dogrulama_analiz.rs`
  (`tau_tanimsiz`, `sdp_sifir`, `kucuk` kurucularıyla).
- Veri tamamen sentetiktir; gerçek katılımcı verisi içermez.

## v0.4.0-grup-group-girdi.xlsx, v0.4.0-tr-grup-group-sonuc.xlsx, v0.4.0-en-grup-group-sonuc.xlsx

- Kaynak sürüm: `v0.4.0` etiketi (etiket nesnesi `1fe5bb83dd2f80aa5a5dfdda2ae3b89397f67972`, commit
  `32d79b6a0d024f0ab04a11cb3a7dccb16709f9a6`; `bicim_surumu` 3). Amaç (Görev 20b): analiz, v0.4.0'ın
  İngilizce arayüzle yazdığı sonuç dosyasını Türkçe dosyayla aynı okur. Aynı girdi, yapılandırma ve
  tohum; Türkçe dosya `"dil": "tr"` ve Deney/Kontrol ile, İngilizce dosya `"dil": "en"` ve
  Treatment/Control ile (her dilin varsayılan grup adları).
- İngilizce dosyada: sayfalar "Assignment", "Balance report", "Parameters", "APA Tablo", "APA Table";
  ek sütunlar "Row number", "Group (assignment)" (girdide "Group" sütunu var), "Stratum",
  "Reason not assigned"; 15 Treatment, 15 Control, 14 "Not assigned" (2 "Missing data": `Age` boş,
  eksik veri dışarıda; 12 "Left out at random"); tabakalar "Small categories + North" (East ve West
  birer kişiyle North'a katıldı) ve "South". Türkçe dosyada aynı yerlerde "Atama", "Parametreler",
  "Satır no", "Grup (atama)" (girdide "Grup" sütunu var), "Tabaka", "Atanmama nedeni", "Atanmadı",
  "Eksik veri", "Rastgele seçilmedi", "Az kişili seçenekler + North".
- Üretim (1 Ocak 2027): depo dışında geçici worktree
  (`git worktree add --detach <geçici-dizin>/v040-wt v0.4.0`); o ağaca geçici bir örnek,
  `crates/core/examples/fikstur_yaz.rs` (aşağıda), eklendi. Komutlar, geçici ağaçta
  (`CARGO_TARGET_DIR=<geçici-dizin>/hedef-v040`, `cargo build -q --locked -p equiset-core --example
  fikstur_yaz`; `E=<geçici-dizin>/hedef-v040/debug/examples/fikstur_yaz`):
  `$E --girdi <depo>/testdata/surumler/v0.4.0-grup-group-girdi.xlsx`,
  `$E <geçici-dizin>/tr.json <depo>/testdata/surumler/v0.4.0-grup-group-girdi.xlsx
  <depo>/testdata/surumler/v0.4.0-tr-grup-group-sonuc.xlsx` ve aynısı `en.json` ile
  `v0.4.0-en-grup-group-sonuc.xlsx`'e (çıktı yolları doğrudan bu dizin). Üç komut önce geçici
  dosyalara ikişer kez çalıştırıldı; çıktılar bayt bayt aynıdır ve bu dosyalarla aynıdır. Kabul
  edilen atamanın M'si iki dilde de 6.290948935496319e-1. Etikete hiçbir şey işlenmedi; worktree
  `git worktree remove` ile kaldırıldı.
- Yapılandırma (v0.4.0 tipleriyle; `en.json`, `tr.json`'dan yalnızca `group_labels`
  `["Deney", "Kontrol"]` ve `"dil": "tr"` ile ayrılır):

  ```json
  {
    "input_name": "v0.4.0-girdi-grup-group.xlsx",
    "sheet": "Participants",
    "header_row": 1,
    "kimlik_sutunu": 0,
    "columns": [
      {"index": 0, "header": "ID", "tur": "kullanilamaz", "dengelensin": false, "esit_dagit": false, "merges": []},
      {"index": 1, "header": "Age", "tur": "sayi", "dengelensin": true, "esit_dagit": false, "merges": []},
      {"index": 2, "header": "Sex", "tur": "secenek", "dengelensin": true, "esit_dagit": false, "merges": []},
      {"index": 3, "header": "Site", "tur": "secenek", "dengelensin": true, "esit_dagit": true, "merges": []},
      {"index": 4, "header": "Grup", "tur": "secenek", "dengelensin": false, "esit_dagit": false, "merges": []},
      {"index": 5, "header": "Group", "tur": "secenek", "dengelensin": false, "esit_dagit": false, "merges": []}
    ],
    "n_t": 15,
    "n_c": 15,
    "group_labels": ["Treatment", "Control"],
    "p_a": "0.05",
    "alfa": "0.05",
    "missing": "exclude_rows",
    "seed": "20",
    "created_at_unix_ms": 1798761600000,
    "dil": "en"
  }
  ```

- Geçici örnek (`crates/core/examples/fikstur_yaz.rs`, v0.4.0 ağacında):

  ```rust
  use equiset_core::{AllocationConfig, Allocator, sonuc_yaz};
  use rust_xlsxwriter::{DocProperties, ExcelDateTime, Workbook};

  fn girdi_yaz(yol: &str) {
      let mut wb = Workbook::new();
      let tarih = ExcelDateTime::from_ymd(2027, 1, 1).unwrap();
      wb.set_properties(&DocProperties::new().set_creation_datetime(&tarih));
      let ws = wb.add_worksheet();
      ws.set_name("Participants").unwrap();
      let basliklar = ["ID", "Age", "Sex", "Site", "Grup", "Group"];
      for (c, b) in basliklar.iter().enumerate() {
          ws.write_string(0, c as u16, *b).unwrap();
      }
      // Site: North 23, South 19, East 1, West 1 (44 satır). Age: 2 satır boş (satır 7 ve 30).
      for i in 0..44u32 {
          let r = i + 1;
          ws.write_string(r, 0, format!("P{:02}", i + 1)).unwrap();
          if i != 5 && i != 28 {
              let yas = 20 + (i * 7 + 3) % 31;
              ws.write_number(r, 1, f64::from(yas)).unwrap();
          }
          ws.write_string(r, 2, if (i * 5 + 1) % 3 == 0 { "M" } else { "F" })
              .unwrap();
          let site = match i {
              10 => "East",
              33 => "West",
              _ if i % 2 == 0 => "North",
              _ => "South",
          };
          ws.write_string(r, 3, site).unwrap();
          ws.write_string(r, 4, if i % 4 < 2 { "a" } else { "b" }).unwrap();
          ws.write_string(r, 5, if i % 3 == 0 { "x" } else { "y" }).unwrap();
      }
      wb.save(yol).unwrap();
  }

  fn main() {
      let a: Vec<String> = std::env::args().collect();
      if a[1] == "--girdi" {
          girdi_yaz(&a[2]);
          return;
      }
      let c: AllocationConfig =
          serde_json::from_str(&std::fs::read_to_string(&a[1]).unwrap()).unwrap();
      let girdi = std::fs::read(&a[2]).unwrap();
      let mut al = Allocator::new(&girdi, c).unwrap_or_else(|e| panic!("kurulum: {e}"));
      let p = al.step(100_000).unwrap();
      assert!(p.accepted, "kabul yok");
      let s = al.finish().unwrap();
      std::fs::write(&a[3], sonuc_yaz(&s).unwrap()).unwrap();
  }
  ```

  (Örnekte ayrıca yalnızca bilgi için yazdıran `eprintln!` satırları vardı; çıktıyı etkilemez.
  Koddaki "North 23, South 19" yorumu yanlıştır; girdide gerçekte North 21, South 21, East 1, West 1
  kişi var, `Age` Excel satırı 7 (South) ve 30'da (North) boş. Kod, çalıştırıldığı gibi
  bırakıldı.)
- SHA-256: girdi `418709b8f29ef84eb85b2355d8033857b28a21afbfa4f4c9d7b60b71f97aa9e6`; Türkçe sonuç
  `577bebaef97603e5eb3ff649b969ea5f165376b82021e22bb4128b558dca9e4b`; İngilizce sonuç
  `a419f4ba68af7a61fde766701e2cc9d673ecf27d7ab57fa55d1b3aa749598021`.
- Veri tamamen sentetiktir; gerçek katılımcı verisi içermez.

## v0.4.0-tr-grup-group-sonuclu.xlsx, v0.4.0-en-grup-group-sonuclu.xlsx

- Yukarıdaki iki v0.4.0 sonuç dosyası, Atama sayfasının en sağında "Son test" sonuç sütunuyla (analiz
  girdisi; sonuç sütunlu girdiler testte yazılmaz, sabit dosyadır: proje sahibi, 1 Ocak 2027, 20e
  eki b). Sütun Görev 20b'nin çalışma ağacındaki v050 test yardımcısıyla yazıldı
  (`crates/core/tests/analiz_senaryolar/mod.rs`, `sonuc_ekle`; İngilizce dosyada Atama sayfası
  `sayfalar` eşlemesiyle bulunur; bütün sayfalar değerleriyle, sabit oluşturma zamanıyla yeniden
  yazılır). Değer: dosya sırasıyla `ChaCha20Rng::seed_from_u64(9_331)` ile 50 + 2·gürültü + 1,5·W
  (Kontrol için 1,5 eklenmez); atanmayanlardan ilk ikisinin değeri var, öbürleri boş
  (`tests/analiz_eski_surum.rs`'teki `sonuclu` ile aynı kural). Geçici bir test
  (`sonuc_ekle` → `std::fs::write` doğrudan bu dizine) iki kez çalıştırıldı; iki çıktı bayt bayt
  aynıdır. Geçici test depoya girmedi.
- SHA-256: Türkçe `febe95a8242d7efcea45c5f55885a4a735cfb82810d25e79a67912ff7d2d0bb3`; İngilizce
  `5de83b196b05838fcd07d547b7e629618db7a92553724e3f4ece803b2ec37a6d`.
- Sınayan testler (beş dosya): `tests/analiz_ingilizce.rs` (`fiksturler_donmus`,
  `v040_turkce_okunur`, `v040_ingilizce_okunur`, `v040_ingilizce_turkceyle_ayni_okunur`,
  `v040_ingilizce_tasarimi_turkceyle_ayni`, `surum3_atanmadi_iki_dilde_taninir`,
  `grup_farki_iletisi_dosyanin_dilinde`, `v040_ingilizce_analizi_turkceyle_ayni`); iki sonuç
  dosyası ayrıca `tests/bicim3.rs` (`eski_surum_atamalari_ayni_uretilir`; Görev 20e).
- Veri tamamen sentetiktir; gerçek katılımcı verisi içermez.

## v0.2.0-sablon.json ve v0.3.0-sablon.json

- Kaynak sürüm: `v0.2.0` ve `v0.3.0` etiketleri (şablon v0.2.0'da geldi; v0.1.0'da yoktu).
- Üretim: sonuç fikstürleriyle aynı yöntem. Her etiketin ağacında (geçici `git worktree`, depo dışında)
  `crates/core/tests/altin.rs` içindeki `uret` işlevine geçici olarak, `ornek_kucuk` senaryosunun
  yapılandırmasından `sablon_yaz(&Sablon::yapilandirmadan(&c))` çıktısını bir ortam değişkeninin
  gösterdiği dosyaya yazan birkaç satır eklendi ve `cargo test -p equiset-core --locked --test altin
  ornek_kucuk` çalıştırıldı (yapılandırma: sonuç fikstürleriyle aynı). Etiketlere hiçbir şey işlenmedi;
  worktree'ler kaldırıldı.
- İki etiketin çıktısı bayt bayt aynıdır (şablon biçimi v0.2.0 ile v0.3.0 arasında değişmedi).
  SHA-256, ikisi için de: `a7df9bde69006fc250990335693df1506d3994d3bb6d068a454370cfc1120803`.
- `sablon_surumu` 1'dir (sütunlarda `rol` alanı); `tests/sablon.rs` (`sablon_fiksturleri_donmus`) bu
  değeri sınar.
- Veri tamamen sentetiktir; gerçek katılımcı verisi içermez.

## bicim3-ornek-kucuk-sonuc.xlsx

- Sentetik `ornek-kucuk` sürüm 3 sonucu, Excel kopyasının (aşağıda) kaynağı olan dosyanın baytları; `4092d1a` commit'inin çekirdeğiyle (altın `ornek_kucuk` yapılandırması, `input_name` "altin.xlsx") geçici bir testten yazıldı, dondurulmuştur. SHA-256: `18b092e0381dec1dbea9a1255cde49f7ffe87356ad2088d54ac9b8de5466d552`. Sınayan testler: `tests/bicim3.rs` (`excel_kaydedilmis_okunur`, `eski_surum_atamalari_ayni_uretilir`).

## bicim3-excel-kaydedilmis-ornek-kucuk-sonuc.xlsx

- Sentetik `ornek-kucuk` sürüm 3 sonucu, Microsoft Macintosh Excel 16.0300'de (macOS; build 11219) açılıp kaydedildi; sonra yalnızca iki parça kişisel bilgiden temizlendi (`docProps/core.xml`'deki "son değiştiren" alanı ve `xl/workbook.xml`'deki kayıt klasörü yolu), öteki parçalar Excel'in yazdığı gibidir. SHA-256: `c2ffc55d7883ae94ae1c55d8fcaa2af403cfd10814ecb36b31d57371da9ac1c3`. Sınayan testler: `tests/bicim3.rs` (`excel_kaydedilmis_okunur`, `eski_surum_atamalari_ayni_uretilir`).

## Sürüm 1 dosyalarının okunması

v0.1.0, v0.2.0 ve v0.3.0 fikstürleri `bicim_surumu` 1'dir (sütunlarda `role` alanı). `parametreler_oku` sürüm 1'in `config`'ini
`crates/core/src/io/eski.rs` içindeki tek çeviriden (`rol_cevir`, spec §5) geçirir: `id` →
`kimlik_sutunu`; `numeric` → sayı + dengelensin; `categorical` → seçenek + dengelensin; `stratum` →
seçenek + dengelensin + orantılı dağıt; `unused` ve kimliğin türü → `kullanilamaz`, kapalı; `alfa` = 0,05.
Birden fazla `id` reddedilir. `tests/parametreler.rs` (`v010_v020_v030_fikstur_okunur`,
`fiksturler_donmus`) üçünü de sınar.

Şablon olarak okunurken (`sablon_oku`) sürüm 1 sonuç dosyaları ve sürüm 1 şablon JSON'ları aynı
`rol_cevir`'den, ama Parametreler çevirisinden ayrı bir yoldan (`v1_sablon`, `v1_sablon_json`) geçer:
`unused`'ın ve kimliğin türü "bilinmiyor" (`null`) kalır ve eşleştirmede yeni dosyadan önerilir.
`tests/sablon.rs` (`v010_sonucu_sablon_olur`, `v030_sonuc_xlsx_sablon_olarak_okunur`,
`v020_v030_sablon_json_okunur`) ve `tests/sablon_eslestir.rs` (`v010_sonucu_eslesir`,
`v030_xlsx_unused_tarih_kullanilamaz_onerilir`) sınar.

## Sürüm 2 ve 3; makine değerlerinin çevrilmesi

`bicim_surumu` 2 (v0.3.1) alanları bugünkü tiplerle okunur. Sürüm 3 (v0.4.0) `config.dil`'i,
`sayfalar` eşlemesini (görev → sayfa adı), işaretli düzeyleri (`Duzey`: verideki değer düz metin,
`{"ozel": "diger" | "eksik" | "dogru" | "yanlis"}`) ve yapılı tabaka etiketlerini (`TabakaEtiketi`)
ekler; `sablon_surumu` de 3'tür. Sürüm 1–2 dosyalarında ve şablonlarında Türkçe yazılmış makine
değerleri okunurken sürüm 3'ün yapısına çevrilir (`io::eski::sonuc_duzeylerini_cevir`,
`sablon_duzeylerini_cevir`; spec §4.3): `Diğer`, `Eksik`, `DOĞRU`, `YANLIŞ` işaretli düzeye;
`Tüm katılımcılar`, `Az kişili seçenekler`, `Az kişili seçenekler + …` ve `a × b` tabaka
etiketine. Sürüm 3'te düz metin her zaman verideki değerdir. 0 ve negatif sürüm reddedilir.

Verideki hücreler için ayrı bir kural vardır (spec §4.3, Görev 5b; v0.3.1'in davranışı): veride
işaretli bir düzeyin adıyla birebir aynı yazılmış metin (baştan ve sondan kırpıldıktan sonra,
büyük/küçük harfe duyarlı) o düzeye katılır. Sürüm 1–2 dosyaları yeniden üretilirken yalnızca
Türkçe adlar (`Diğer`, `Eksik`, `DOĞRU`, `YANLIŞ`), sürüm 3'te Türkçe ve İngilizce adlar
(`Other`, `Missing`, `TRUE`, `FALSE`) katılır (`Allocator::surumle`, `encode_surumle`,
`level_key_surumle`; adlar `metin::TANINAN`'dan). `tests/bicim3.rs`
(`eski_surum_atamalari_ayni_uretilir`) bu dizindeki her atama sonucu dosyasının (`…-sonuc.xlsx`:
v0.1.0–v0.3.1, üç v0.4.0 dosyası ve iki `bicim3-…` dosyası) atamasını dosyanın sürümünün kuralıyla
yeniden üretir ve dosyadakiyle bit düzeyinde karşılaştırır. Sonuç sütunlu kopyalar
(`…-sonuclu*.xlsx`) listede yoktur. On üçünün de (20e'nin on biri, 20b'nin iki v0.4.0 kopyası) okunan
Parametreler'i kaynak sonuç dosyasınınkiyle aynıdır; `tests/analiz_eski_surum.rs`
(`sonuclu_fiksturlerin_parametreleri_kaynakla_ayni`) hepsini sınar (Görev 20e kararı 2, 2 Ocak
2027). Analiz bu kopyaların atamasını yeniden üretirken M eşitliğini de denetler.
`tests/bicim3.rs` (`eski_surumler_okunur`, `eski_metinler_isaretli_duzeye_cevrilir`,
`surum_sifir_reddedilir`) ve `tests/parametreler.rs` (`v031_fikstur_okunur`) sınar.

## Faz 4 uyumluluk kuralı

`parametreler_oku` her alanı zorunlu tutar ve iç tiplerin hepsi `#[serde(deny_unknown_fields)]` taşır
(`AllocationConfig`, `KriterOzeti`, `Uyari` vb.). Bu yüzden bu tiplerden birine eklenen her alan, eski
sonuç dosyalarının okunmasını bozar. Eklemeli her değişiklik ya `BICIM_SURUMU`'nu artırmalı ya da yeni alanda
`#[serde(default)]` kullanmalıdır. Yayımlanan her sürüm için bu dizine bir fikstür eklenir ve
`tests/parametreler.rs` onu okuyarak sınar.
