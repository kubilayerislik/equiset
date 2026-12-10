# Sayısal işlev ızgarası. Anahtar biçimi "islev:arg1,arg2,..." (argümanlar %.17g).
# Kullanım: Rscript matematik.R [cikti_dizini]; verilmezse validation/beklenen/.
# Anahtarlar argüman metninden kurulduğundan argümanlar platformlar arası bit düzeyinde aynı olmalıdır.
# qchisq/qt/which.min ile HESAPLANAN ızgara noktaları platforma göre son bitlerde değişir (anahtar kümesi
# kayar); bu yüzden hepsi, ilk üretildikleri R 4.6.1 (macOS aarch64) değerleriyle SABİTLENMİŞTİR.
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

# Sabitlenmiş (HESAPLANMAMIŞ) ızgara noktaları: qchisq(c(1e-5, 1e-8), df), qchisq(c(1e-5, 1e-8, 1e-11), df,
# lower.tail = FALSE) ve qt(c(1e-4, 1e-7, 1e-10), df, lower.tail = FALSE) değerleri; hipergeometrik uçlar için
# which.min(abs(p - 1e-11 / 1e-13)) ile seçilen k değerleri. Kaynak: depodaki beklenen/matematik.json anahtarları.
# Onaltılık değerler (0x...p...): R'nin ondalık ayrıştırıcısı 17 basamaklı metni son bitte yanlış okuduğu
# için tam ikili karşılığı yazılmıştır.
x_alt <- list(
  "1" = c(0x1.596bf8cec3df5p-33, 0x1.6a3372f5d16fep-53),
  "2" = c(0x1.4f8bc681e6006p-16, 2.0000000099999939e-08),
  "5" = c(0.032484399155424892, 0.0020407372249365316),
  "13" = c(1.1721426496334235, 0.3843954670604916),
  "40" = c(0x1.9222b562eeae9p+3, 7.9902208178869056),
  "200" = c(125.86774955571126, 107.24289708616725),
  "1000" = c(820.60365703137779, 768.9957227883815)
)
x_ust <- list(
  "1" = c(19.511420964657571, 32.841253361236788, 46.328476156458343),
  "2" = c(23.025850929940457, 36.841361487904734, 50.656872045869008),
  "5" = c(30.856189940435904, 45.794587123084568, 60.410003758005217),
  "13" = c(46.911553128957721, 64.002576865868335, 0x1.40e85b1040082p+6),
  "40" = c(90.079090634041805, 111.89271727850404, 131.786529487574),
  "200" = c(296.99675377968026, 333.2597044265313, 364.70212900843939),
  "1000" = c(1202.3044966544414, 1271.6322871704342, 1329.8184275308251)
)
t_ust <- list(
  "1" = c(3183.0987571181508, 3183098.861837802, 3183098861.8379064),
  "2" = c(70.700071074964271, 2236.0676420895793, 70710.678108048145),
  "5" = c(9.6775663008825905, 39.341819616899585, 156.82559270889428),
  "13" = c(5.1105788976262563, 0x1.3d17d016bee04p+3, 17.523153646759006),
  "40" = c(4.0942071027306826, 6.2656720248332327, 8.4435862467736378),
  "200" = c(3.7891207887477294, 5.387193370779757, 6.7062008794521191),
  "1000" = c(3.7328516045753672, 5.2359984692923476, 6.4278762831342071)
)

# ki-kare: dağılım, üst kuyruk, yüzdelik
for (df in df_kume) {
  x_kume <- unique(c(
    1e-3, 0.1, 0.5, 1, 2, 5, 10, 20, 50, 100, 300, 1000,
    df / 2, df, 1.5 * df, df + 3 * sqrt(2 * df), df + 6 * sqrt(2 * df),
    x_alt[[as.character(df)]], x_ust[[as.character(df)]]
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
  for (t in t_ust[[as.character(df)]]) {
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
# Sıra: alt yan 1e-11, alt yan 1e-13, üst yan 1e-11, üst yan 1e-13 (sabitlenmiş k değerleri).
hg_uc <- list(
  list(c(3000, 2000, 500), c(230, 223, 368, 374)),
  list(c(5000, 5000, 1000), c(401, 391, 599, 609)),
  list(c(10000, 4000, 1500), c(961, 949, 1178, 1188)),
  list(c(2500, 7500, 2000), c(388, 377, 616, 628))
)
for (g in hg_uc) {
  h <- g[[1]]
  m <- h[1]; n <- h[2]; kk <- h[3]
  alt <- max(0, kk - n); ust <- min(m, kk)
  ekle("dhyper", dhyper(alt, m, n, kk), alt, m, n, kk)
  ekle("dhyper", dhyper(ust, m, n, kk), ust, m, n, kk)
  for (k in g[[2]]) ekle("dhyper", dhyper(k, m, n, kk), k, m, n, kk)
}

yollar <- c("ortak.R", "matematik.R")
json_yaz(file.path(cikti, "matematik.json"), ozetle(kok, yollar), degerler)
cat(sprintf("matematik: %d değer\n", length(degerler)))
