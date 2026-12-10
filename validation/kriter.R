# Karar 1 ölçütü: r, M, k_etkin, a ve boşluk koşulu. Kullanım: Rscript kriter.R [cikti_dizini]
# Çıktı dizini verilmezse validation/beklenen/ yazılır.
kok <- local({
  arg <- grep("^--file=", commandArgs(FALSE), value = TRUE)
  dirname(normalizePath(sub("^--file=", "", arg[1])))
})
source(file.path(kok, "ortak.R"))
args <- commandArgs(trailingOnly = TRUE)
cikti <- if (length(args) >= 1) args[1] else file.path(kok, "beklenen")
dir.create(cikti, showWarnings = FALSE, recursive = TRUE)

senaryolar <- c("tabakasiz", "tabakali", "tabakali_birlesik", "kotu_kosullu")
girdi <- file.path(kok, "girdiler")
degerler <- list()
for (ad in senaryolar) {
  g <- senaryo_oku(girdi, ad)
  h <- kriter_hesapla(g$X, g$tab, g$atama, g$p_a, g$maske)
  ekle <- function(anahtar, deger) degerler[[paste0(ad, ".", anahtar)]] <<- deger
  ekle("r", h$r)
  ekle("M", h$M)
  ekle("k_etkin", h$k_etkin)
  ekle("r_denge", h$r_denge)
  ekle("k_etkin_denge", h$k_etkin_denge)
  for (i in seq_along(g$p_a)) {
    if (h$r > 0) ekle(paste0("a_", format(g$p_a[i])), h$a[i])
  }
  if (!is.na(h$M_mah)) ekle("M_mahalanobis", h$M_mah)
  # oran_say: sıfır sayılmayan en küçük özdeğer / en büyük; oran_sifir: sıfır sayılanların en büyüğü / en büyük.
  if (h$r > 0) {
    ekle("bosluk_oran_say", h$oran_say)
    ekle("bosluk_oran_sifir", h$oran_sifir)
  }
  if (g$bosluk) ekle("bosluk_tamam", as.integer(h$bosluk_ok))
  cat(sprintf("%-17s r=%d r_denge=%d k_etkin=%d k_etkin_denge=%d M=%.12g bosluk=%s\n",
              ad, h$r, h$r_denge, h$k_etkin, h$k_etkin_denge, h$M,
              if (g$bosluk) as.character(h$bosluk_ok) else "-"))
}
yollar <- c(
  "ortak.R", "kriter.R",
  unlist(lapply(senaryolar, function(a) file.path("girdiler", paste0(a, c("-matris", "-tabaka", "-atama", "-ozet"), ".csv"))))
)
json_yaz(file.path(cikti, "kriter.json"), ozetle(kok, yollar), degerler)
