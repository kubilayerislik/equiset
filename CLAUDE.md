# Proje kuralları
- Rust çekirdeği (crates/core) saf Rust; WASM bağlamaları crates/wasm içinde.
- Arayüz TypeScript (web/); çıktı tek HTML dosyası, file:// ile açılmalı.
- Hiçbir ağ isteği yapılmaz.
- Aynı girdi + aynı tohum + aynı sürüm = bit düzeyinde aynı sonuç.
- Gerçek katılımcı verisi depoya girmez; testler sentetik veriyle yapılır.
- Arayüz metinleri Türkçe.
