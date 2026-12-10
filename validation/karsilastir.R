# Depodaki beklenen JSON'ları yeni üretilenlerle karşılaştırır.
# Kullanım: Rscript karsilastir.R [yeni_dizin]
# yeni_dizin verilmezse betikler geçici bir dizine yazdırılır. Özetler birebir, değerler göreli 1e-12 (y = 0 ise x = 0)
# (R sürümleri arası son basamak farkına izin). Fark varsa çıkış kodu 1.
kok <- local({
  arg <- grep("^--file=", commandArgs(FALSE), value = TRUE)
  dirname(normalizePath(sub("^--file=", "", arg[1])))
})
source(file.path(kok, "ortak.R"))
args <- commandArgs(trailingOnly = TRUE)
yeni <- if (length(args) >= 1) args[1] else {
  d <- tempfile("equiset-dogrulama-")
  dir.create(d)
  for (b in c("kriter.R", "matematik.R")) {
    durum <- system2(file.path(R.home("bin"), "Rscript"), c(shQuote(file.path(kok, b)), shQuote(d)),
                     stdout = FALSE)
    if (durum != 0) stop(sprintf("%s çalışmadı", b))
  }
  d
}

hata <- 0
for (dosya in c("kriter.json", "matematik.json")) {
  eski <- json_oku(file.path(kok, "beklenen", dosya))
  yeni_j <- json_oku(file.path(yeni, dosya))
  if (!identical(eski$ozetler, yeni_j$ozetler)) {
    cat(sprintf("%s: özetler farklı\n", dosya))
    hata <- hata + 1
  }
  if (!identical(names(eski$degerler), names(yeni_j$degerler))) {
    cat(sprintf("%s: anahtar kümesi farklı\n", dosya))
    hata <- hata + 1
    next
  }
  fark <- abs(eski$degerler - yeni_j$degerler) > 1e-12 * abs(yeni_j$degerler)
  for (a in names(eski$degerler)[fark]) {
    cat(sprintf("%s: %s eski=%.17g yeni=%.17g\n", dosya, a, eski$degerler[a], yeni_j$degerler[a]))
    hata <- hata + 1
  }
  cat(sprintf("%s: %d değer karşılaştırıldı\n", dosya, length(eski$degerler)))
}
if (hata > 0) quit(status = 1)
cat("karşılaştırma tamam\n")
