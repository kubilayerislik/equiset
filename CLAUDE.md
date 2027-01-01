# Proje kuralları
- Rust çekirdeği (crates/core) saf Rust; WASM bağlamaları crates/wasm içinde.
- Arayüz TypeScript (web/); çıktı tek HTML dosyası, file:// ile açılmalı.
- Hiçbir ağ isteği yapılmaz.
- Aynı girdi + aynı tohum + aynı sürüm = bit düzeyinde aynı sonuç.
- Gerçek katılımcı verisi depoya girmez; testler sentetik veriyle yapılır.
- Arayüz metinleri Türkçe ve İngilizce.

# Çalışma kuralları (proje sahibi, 17 Aralık 2026)
- Şu işlemler proje sahibinin açık onayı olmadan yapılmaz: bir PR'ı main'e birleştirmek, main'e doğrudan push,
  etiket oluşturmak, push etmek ya da silmek, Release oluşturmak, yayımlamak ya da düzenlemek (dosyaları ve sürüm
  notu dahil). İstek tek mesajda yapılır: ne yapılacak, hangi commit ya da SHA, CI durumu ve çalıştırılacak
  komutlar. "Evet" denmeden işlem yapılmaz; "birleştirmeyi size bırakıyorum" onay sayılmaz. Her adım ayrı onay
  ister. Özellik dallarına push, PR açmak ve birleşmiş dalı silmek onaysız yapılabilir.
- Onaylanan her karar aynı turda plana ya da spec'e yazılır ve commit edilir; yalnızca oturum belleğinde kalmaz.

# Çalışma kuralları (proje sahibi, 20 Aralık 2026; v0.3.1 ile eklendi)
- **Kanca ve Claude ayarları onaysız commit edilmez.** `.claude/**` ve `scripts/kanca/**` altındaki her değişiklik,
  main'e birleştirme gibi, proje sahibinin açık onayı olmadan commit edilmez. Kural, canlı kancanın okuduğu çalışma
  klasöründeki değişikliği de kapsar.
  - Bu dosyalar her zaman ayrı bir klasörde ve dalda geliştirilir.
  - Betik, testlerde doğrudan çağrılarak sınanır.
  - Onay isteği tek mesajda yapılır; fark ve testler gösterilir.
- **Paralel çalışma.** İki uygulayıcı aynı anda çalışabilir, şu koşullarla:
  - Her biri kendi worktree'sinde ve kendi dalında çalışır. Worktree, işin dayandığı daldan açılır; main'den
    açılmaz.
  - Dosyaları ayrıktır. İki uygulayıcı birden altın dosyalara, kılavuz kaynağına, arayüz metin dosyalarına ya da aynı
    modüle dokunamaz. Başlamadan önce dosya listeleri proje sahibine gösterilir.
  - Her dalın kendi CI'ı ve kendi gözden geçirmesi vardır.
  - Onay soruları tek mesajda toplanır; her sorunun hangi dala ait olduğu yazılır.
- **CI kuralı.**
  - Her commit'ten önce yerelde tam test takımı çalıştırılır.
  - `crates/` altında ya da analiz kodunda değişiklik olan her commit'te, gönderimden önce tam yerel takım
    `EQUISET_YAVAS=1` ile (yavaş testler dahil) koşar. Yalnızca belge ve arayüz metni değişikliklerinde gerekmez
    (proje sahibi, 1 Ocak 2027; Görev 20'de bir yavaş test birleştirmede gözden kaçtı).
  - Her commit'ten sonra push edilir; CI beklenmeden devam edilebilir.
  - Kırmızı bir CI koşusu yeni kod push'unu durdurur; önce o düzeltilir. Ortam hatası nedeni adıyla yazılarak bir
    kez yeniden çalıştırılabilir; test hatası yeniden çalıştırmayla "düzeltilmez".
  - Bir görev ancak iki koşulla tamamlanır: son commit'in CI'ı yeşildir ve çözülmemiş kırmızı koşu kalmamıştır.
  - "Son commit", CI'ın koştuğu son commit'tir. Yalnızca `docs/superpowers/**` değiştiren commit'lerde CI koşmaz.
  - Altın dosya yenilemesi, main'e birleştirme, etiket ve Release öncesinde CI'ın yeşil olduğu okunur. "Yeşil",
    `gh run view <id> --json status,conclusion` çıktısında `completed` ve `success` demektir.
