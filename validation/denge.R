# Denge raporu istatistikleri: SMD, Welch t, ki-kare, Fisher, permütasyon (referans).
# Kullanım: Rscript denge.R [cikti_dizini]   (çıktı dizini verilmezse validation/beklenen/)
# Girdi: girdiler/<ad>-ham.csv (kişi başına grup T/C/U ve gözlenen değerler; s: sayısal, k: kategorik).
# Anahtar: <senaryo>|<değişken>|<düzey ya da ->|<alan>. Tanımsız değerler (NA) yazılmaz (anahtar yok).
# Kapalı bilgiler (dengelenmeyen, APA tablosuna giren sütunlar) ham.csv'de dengelenenlerle aynı
# sütun biçimindedir (s:/k:) ve aynı formüllerle hesaplanır: dengelenenlerden tek fark, eksik
# hücrelerin ExcludeRows'ta bile kalması; "Eksik: <başlık>" satırı en az bir eksik varsa çıkar
# ve kategorikte "Eksik" bir düzeydir (teste girer).
# test kodu: 1 Welch t, 2 ki-kare, 3 Fisher kesin, 4 permütasyon. Test alanları <değişken>|-|... altındadır.
kok <- local({
  arg <- grep("^--file=", commandArgs(FALSE), value = TRUE)
  dirname(normalizePath(sub("^--file=", "", arg[1])))
})
source(file.path(kok, "ortak.R"))
args <- commandArgs(trailingOnly = TRUE)
cikti <- if (length(args) >= 1) args[1] else file.path(kok, "beklenen")
dir.create(cikti, showWarnings = FALSE, recursive = TRUE)

senaryolar <- c("tabakasiz", "tabakali", "tabakali_birlesik", "kotu_kosullu", "denge_seyrek", "denge_haric", "denge_kapali")
girdi <- file.path(kok, "girdiler")
B_PERM <- 1e6
degerler <- list()
ad <- ""
ekle <- function(anahtar, deger) {
  if (length(deger) == 1 && is.finite(deger)) degerler[[paste0(ad, "|", anahtar)]] <<- as.numeric(deger)
}

# Sayısal değişken: gt, gc gözlem vektörleri (NA = eksik).
sayisal <- function(isim, xt, xc) {
  ozet <- function(x) {
    g <- x[!is.na(x)]
    list(n = length(g), ort = if (length(g) > 0) mean(g) else NA_real_,
         ss = if (length(g) >= 2) sd(g) else NA_real_, g = g)
  }
  t <- ozet(xt); c <- ozet(xc)
  k <- function(alan) paste0(isim, "|-|", alan)
  ekle(k("n_t"), t$n); ekle(k("n_c"), c$n)
  ekle(k("ort_t"), t$ort); ekle(k("ort_c"), c$ort)
  ekle(k("ss_t"), t$ss); ekle(k("ss_c"), c$ss)
  ekle(k("eksik_t"), sum(is.na(xt))); ekle(k("eksik_c"), sum(is.na(xc)))
  if (!is.na(t$ss) && !is.na(c$ss)) {
    payda <- sqrt((t$ss^2 + c$ss^2) / 2)
    if (payda > 0) ekle(k("smd"), (t$ort - c$ort) / payda)
  }
  ekle(k("test"), 1)
  if (!is.na(t$ss) && !is.na(c$ss) && !(t$ss == 0 && c$ss == 0)) {
    r <- t.test(t$g, c$g, var.equal = FALSE)
    ekle(k("istatistik"), unname(r$statistic))
    ekle(k("df"), unname(r$parameter))
    ekle(k("p"), r$p.value)
  }
}

# Kategorik değişken: vt, vc düzey metinleri (T ve C kişileri); satirlar: raporlanan düzeyler.
# anahtar_duzey: anahtarda görünen düzey adı (gösterge satırında "-").
kategorik <- function(isim, vt, vc, satirlar, anahtar_duzey = satirlar) {
  nt <- length(vt); nc <- length(vc)
  for (i in seq_along(satirlar)) {
    lv <- satirlar[i]
    k <- function(alan) paste0(isim, "|", anahtar_duzey[i], "|", alan)
    st <- sum(vt == lv); sc <- sum(vc == lv)
    ekle(k("n_t"), nt); ekle(k("n_c"), nc)
    ekle(k("sayi_t"), st); ekle(k("sayi_c"), sc)
    if (nt > 0 && nc > 0) {
      pt <- st / nt; pc <- sc / nc
      payda <- sqrt((pt * (1 - pt) + pc * (1 - pc)) / 2)
      if (payda > 0) ekle(k("smd"), (pt - pc) / payda)
    }
  }
  kt <- function(alan) paste0(isim, "|-|", alan)
  tum <- sort(unique(c(vt, vc)))   # toplamı 0 olan düzeyler zaten yok
  if (length(tum) < 2 || nt == 0 || nc == 0) return(invisible())
  tab <- cbind(T = vapply(tum, function(l) sum(vt == l), 0),
               C = vapply(tum, function(l) sum(vc == l), 0))
  beklenen <- outer(rowSums(tab), colSums(tab)) / sum(tab)
  df <- length(tum) - 1
  if (!any(beklenen < 5)) {
    r <- chisq.test(tab, correct = FALSE)
    ekle(kt("test"), 2)
    ekle(kt("istatistik"), unname(r$statistic))
    ekle(kt("df"), unname(r$parameter))
    ekle(kt("p"), r$p.value)
  } else if (length(tum) == 2) {
    ekle(kt("test"), 3)
    ekle(kt("p"), fisher.test(tab)$p.value)
  } else {
    set.seed(1)
    r <- suppressWarnings(chisq.test(tab, simulate.p.value = TRUE, B = B_PERM))
    ekle(kt("test"), 4)
    ekle(kt("istatistik"), unname(r$statistic))
    ekle(kt("df"), df)
    ekle(kt("p"), r$p.value)
  }
}

for (ad in senaryolar) {
  h <- read.csv(file.path(girdi, paste0(ad, "-ham.csv")), header = TRUE, colClasses = "character",
                check.names = FALSE, na.strings = character(0), encoding = "UTF-8")
  g <- h$grup
  tc <- g != "U"
  for (j in seq_len(ncol(h))[-1]) {
    tur <- substr(names(h)[j], 1, 1)
    isim <- substring(names(h)[j], 3)
    ham <- h[[j]]
    if (tur == "s") {
      x <- suppressWarnings(as.numeric(ifelse(ham == "NA", NA, ham)))
      sayisal(isim, x[g == "T"], x[g == "C"])
      if (any(is.na(x))) {   # MissingIndicator: "Eksik: <başlık>" satırı
        z <- ifelse(is.na(x), "1", "0")
        kategorik(paste0("Eksik: ", isim), z[g == "T"], z[g == "C"], "1", "-")
      }
    } else {
      kategorik(isim, ham[g == "T"], ham[g == "C"], sort(unique(ham)))
    }
  }
  cat(sprintf("%-18s %d anahtar\n", ad, sum(startsWith(names(degerler), paste0(ad, "|")))))
}
yollar <- c(
  "ortak.R", "denge.R",
  unlist(lapply(senaryolar, function(a) file.path("girdiler", paste0(a, "-ham.csv"))))
)
json_yaz(file.path(cikti, "denge.json"), ozetle(kok, yollar), degerler)
