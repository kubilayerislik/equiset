# Depodaki beklenen JSON'ları yeni üretilenlerle karşılaştırır.
# Kullanım: Rscript karsilastir.R [yeni_dizin]
# yeni_dizin verilmezse betikler geçici bir dizine yazdırılır. Özetler (ozetler) birebir karşılaştırılır.
# Platformlar/R sürümleri arası son basamak farkına izin vermek için değerler anahtara göre toleranslıdır:
#   *.bosluk_oran_sifir   : gürültü düzeyinde (atılan özdeğer oranı); eski ve yeni ikisi de <= 1e-12 ise geçer
#                           (ya da ikisi de tam 0).
#   kotu_kosullu.*        : göreli 1e-6 (Rust testindeki aynı senaryo toleransı).
#   *|p (denge.json)      : eski ve yeni ikisi de < 1e-12 ise geçer (sahibin olasılık kuralı); aksi halde göreli 1e-12.
#                           Permütasyon p'si R içinde set.seed(1) ile belirlenimcidir, bu yüzden 1e-12.
#   diğer her şey         : göreli 1e-12, |x - y| <= 1e-12 * |y| (y = 0 ise x = 0).
# Anahtar kümeleri ya da sıraları farklıysa yalnız eskide/yalnız yenide olan anahtarlar yazdırılır. Fark varsa çıkış kodu 1.
kok <- local({
  arg <- grep("^--file=", commandArgs(FALSE), value = TRUE)
  dirname(normalizePath(sub("^--file=", "", arg[1])))
})
source(file.path(kok, "ortak.R"))
args <- commandArgs(trailingOnly = TRUE)
yeni <- if (length(args) >= 1) args[1] else {
  d <- tempfile("equiset-dogrulama-")
  dir.create(d)
  for (b in c("kriter.R", "matematik.R", "denge.R", "analiz.R")) {
    durum <- system2(file.path(R.home("bin"), "Rscript"), c(shQuote(file.path(kok, b)), shQuote(d)),
                     stdout = FALSE)
    if (durum != 0) stop(sprintf("%s çalışmadı", b))
  }
  d
}

hata <- 0
for (dosya in c("kriter.json", "matematik.json", "denge.json", "analiz.json")) {
  eski <- json_oku(file.path(kok, "beklenen", dosya))
  yeni_j <- json_oku(file.path(yeni, dosya))
  if (!identical(eski$ozetler, yeni_j$ozetler)) {
    cat(sprintf("%s: özetler farklı\n", dosya))
    hata <- hata + 1
  }
  if (!identical(names(eski$degerler), names(yeni_j$degerler))) {
    cat(sprintf("%s: anahtar kümesi farklı\n", dosya))
    for (a in setdiff(names(eski$degerler), names(yeni_j$degerler))) cat(sprintf("  yalnız eskide: %s\n", a))
    for (a in setdiff(names(yeni_j$degerler), names(eski$degerler))) cat(sprintf("  yalnız yenide: %s\n", a))
    hata <- hata + 1
    next
  }
  x <- eski$degerler
  y <- yeni_j$degerler
  anahtar <- names(x)
  gurultu <- grepl("\\.bosluk_oran_sifir$", anahtar)
  kotu <- grepl("^kotu_kosullu\\.", anahtar) & !gurultu
  goreli <- ifelse(kotu, 1e-6, 1e-12)
  kucuk_p <- grepl("\\|p$", anahtar) & x < 1e-12 & y < 1e-12
  fark <- ifelse(gurultu, !((x == 0 & y == 0) | (abs(x) <= 1e-12 & abs(y) <= 1e-12)),
                 ifelse(kucuk_p, FALSE, abs(x - y) > goreli * abs(y)))
  for (a in names(eski$degerler)[fark]) {
    cat(sprintf("%s: %s eski=%.17g yeni=%.17g\n", dosya, a, eski$degerler[a], yeni_j$degerler[a]))
    hata <- hata + 1
  }
  cat(sprintf("%s: %d değer karşılaştırıldı\n", dosya, length(eski$degerler)))
}
if (hata > 0) quit(status = 1)
cat("karşılaştırma tamam\n")
