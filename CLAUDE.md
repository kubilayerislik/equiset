# Proje kuralları
- Rust çekirdeği (crates/core) saf Rust; WASM bağlamaları crates/wasm içinde.
- Arayüz TypeScript (web/); çıktı tek HTML dosyası, file:// ile açılmalı.
- Hiçbir ağ isteği yapılmaz.
- Aynı girdi + aynı tohum + aynı sürüm = bit düzeyinde aynı sonuç.
- Gerçek katılımcı verisi depoya girmez; testler sentetik veriyle yapılır.
- Arayüz metinleri Türkçe.

# Çalışma kuralları (proje sahibi, 17 Aralık 2026)
- Şu işlemler proje sahibinin açık onayı olmadan yapılmaz: bir PR'ı main'e birleştirmek, main'e doğrudan push,
  etiket oluşturmak, push etmek ya da silmek, Release oluşturmak, yayımlamak ya da düzenlemek (dosyaları ve sürüm
  notu dahil). İstek tek mesajda yapılır: ne yapılacak, hangi commit ya da SHA, CI durumu ve çalıştırılacak
  komutlar. "Evet" denmeden işlem yapılmaz; "birleştirmeyi size bırakıyorum" onay sayılmaz. Her adım ayrı onay
  ister. Özellik dallarına push, PR açmak ve birleşmiş dalı silmek onaysız yapılabilir.
- Onaylanan her karar aynı turda plana ya da spec'e yazılır ve commit edilir; yalnızca oturum belleğinde kalmaz.
