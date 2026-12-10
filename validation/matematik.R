# Sayısal işlev ızgarası. Anahtar biçimi "islev:arg1,arg2,..." (argümanlar %.17g).
# Kullanım: Rscript matematik.R [cikti_dizini]; verilmezse validation/beklenen/.
kok <- local({
  arg <- grep("^--file=", commandArgs(FALSE), value = TRUE)
  dirname(normalizePath(sub("^--file=", "", arg[1])))
})
source(file.path(kok, "ortak.R"))
args <- commandArgs(trailingOnly = TRUE)
cikti <- if (length(args) >= 1) args[1] else file.path(kok, "beklenen")
dir.create(cikti, showWarnings = FALSE, recursive = TRUE)

degerler <- list()
ekle <- function(islev, deger, ...) {
  if (!is.finite(deger)) return(invisible())
  a <- vapply(list(...), sayi_metni, "")
  degerler[[paste0(islev, ":", paste(a, collapse = ","))]] <<- deger
}

df_kume <- c(1, 2, 5, 13, 40, 200, 1000)
p_kume <- c(1e-10, 1e-6, 0.001, 0.01, 0.05, 0.5, 0.95, 1 - 1e-10)

# ki-kare: dağılım, üst kuyruk, yüzdelik
for (df in df_kume) {
  x_kume <- unique(c(
    1e-3, 0.1, 0.5, 1, 2, 5, 10, 20, 50, 100, 300, 1000,
    df / 2, df, 1.5 * df, df + 3 * sqrt(2 * df), df + 6 * sqrt(2 * df),
    qchisq(c(1e-5, 1e-8), df), qchisq(c(1e-5, 1e-8, 1e-11), df, lower.tail = FALSE)
  ))
  for (x in x_kume) {
    ekle("pchisq", pchisq(x, df), x, df)
    ekle("pchisq_ust", pchisq(x, df, lower.tail = FALSE), x, df)
  }
  for (p in p_kume) ekle("qchisq", qchisq(p, df), p, df)
}

# t (iki yönlü): 2 * pt(-|t|, df)
t_kume <- c(1e-9, 1e-7, 1e-3, 0.1, 0.5, 1, 2, 3, 5, 10, 20, 40, 50, 100)
for (df in df_kume) {
  for (t in t_kume) ekle("pt2", 2 * pt(-t, df), t, df)
  for (t in qt(c(1e-4, 1e-7, 1e-10), df, lower.tail = FALSE)) {
    ekle("pt2", 2 * pt(-t, df), t, df)
  }
}

# df = 1 (Cauchy), çok büyük |t|: t^2 + df yuvarlamayla t^2'ye eşit olur (t_iki_yonlu_p regresyonu)
for (t in c(1e6, 1e7, 1e8, 3183098861.8379064, 1e9, 1e10, 1e12)) ekle("pt2", 2 * pt(-t, 1), t, 1)

# beta: pbeta(x, a, b)
ab <- list(c(0.5, 0.5), c(1, 1), c(0.5, 6.5), c(2, 5), c(6.5, 0.5), c(20, 20), c(100, 0.5),
           c(0.5, 100), c(2.5, 3.5), c(500, 500), c(13, 0.5), c(20, 0.5), c(100, 50.5))
x_beta <- c(1e-12, 1e-9, 1e-6, 0.001, 0.01, 0.1, 0.3, 0.5, 0.7, 0.9, 0.99, 1 - 1e-6, 1 - 1e-9,
            1 - 1e-12)
for (p in ab) for (x in x_beta) ekle("pbeta", pbeta(x, p[1], p[2]), x, p[1], p[2])

# gama: pgamma(x, a), alt ve üst kuyruk
a_kume <- c(0.5, 1, 2.5, 6.5, 20, 100, 500)
for (a in a_kume) {
  x_g <- unique(c(1e-6, 0.01, 0.1, 0.5, 1, 2, 5, 10, 20, 50, 100, 300, 600, a - sqrt(a), a, a + sqrt(a),
                  a + 5 * sqrt(a)))
  x_g <- x_g[x_g > 0]
  for (x in x_g) {
    ekle("pgamma", pgamma(x, a), x, a)
    ekle("pgamma_ust", pgamma(x, a, lower.tail = FALSE), x, a)
  }
}

# lgamma
for (x in c(1e-3, 0.1, 0.5, 1, 1.5, 2, 3.7, 10, 50.5, 100, 1000, 1e4, 1e5, 1e6)) {
  ekle("lgamma", lgamma(x), x)
}

# dhyper(k, m, n, kk): m beyaz, n siyah, kk çekiliş; binlerle sayılan nüfuslar
hg <- list(c(3000, 2000, 500), c(5000, 5000, 1000), c(1200, 800, 300), c(30, 20, 10), c(7, 3, 5),
           c(2500, 7500, 2000), c(10000, 4000, 1500))
for (h in hg) {
  m <- h[1]; n <- h[2]; kk <- h[3]
  ort <- round(kk * m / (m + n))
  for (k in unique(pmax(0, c(ort - 60, ort - 20, ort - 5, ort, ort + 5, ort + 20, ort + 60)))) {
    if (k <= min(m, kk) && kk - k <= n) ekle("dhyper", dhyper(k, m, n, kk), k, m, n, kk)
  }
}

# Aşırı hipergeometrik tablolar: destek kenarları ve olasılığın ~1e-11 olduğu uçlar
for (h in list(c(3000, 2000, 500), c(5000, 5000, 1000), c(10000, 4000, 1500), c(2500, 7500, 2000))) {
  m <- h[1]; n <- h[2]; kk <- h[3]
  alt <- max(0, kk - n); ust <- min(m, kk)
  ks <- alt:ust
  p <- dhyper(ks, m, n, kk)
  ekle("dhyper", dhyper(alt, m, n, kk), alt, m, n, kk)
  ekle("dhyper", dhyper(ust, m, n, kk), ust, m, n, kk)
  ort <- which.max(p)
  for (yan in list(1:ort, ort:length(ks))) {
    i <- yan[which.min(abs(p[yan] - 1e-11))]
    ekle("dhyper", p[i], ks[i], m, n, kk)
    i <- yan[which.min(abs(p[yan] - 1e-13))]
    ekle("dhyper", p[i], ks[i], m, n, kk)
  }
}

yollar <- c("ortak.R", "matematik.R")
json_yaz(file.path(cikti, "matematik.json"), ozetle(kok, yollar), degerler)
cat(sprintf("matematik: %d değer\n", length(degerler)))
