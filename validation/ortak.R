# Ortak işlevler: CSV okuma, düz JSON yazma/okuma, Mahalanobis ölçütü.
# Yalnızca base + stats. Tasarım §5.6 ve Rust'ın kuralları birebir uygulanır.

# Betiğin bulunduğu dizin (Rscript ile çalıştırılırken).
betik_dizini <- function() {
  arg <- grep("^--file=", commandArgs(FALSE), value = TRUE)
  if (length(arg) == 0) stop("betik_dizini: --file bulunamadı")
  dirname(normalizePath(sub("^--file=", "", arg[1])))
}

# Sayı biçimi: 17 anlamlı basamak (çift duyarlıkta gidiş-dönüş).
sayi_metni <- function(x) sprintf("%.17g", x)

# Düz JSON: {"r_surumu": "...", "ozetler": {"dosya": "sha256"}, "degerler": {"anahtar": sayı}}
# Her girdi ayrı satırdadır (karsilastir.R satır satır okur).
json_yaz <- function(yol, ozetler, degerler) {
  ozet_s <- sprintf('    "%s": "%s"', names(ozetler), unlist(ozetler, use.names = FALSE))
  deger_s <- sprintf('    "%s": %s', names(degerler), vapply(degerler, sayi_metni, ""))
  govde <- c(
    "{",
    sprintf('  "r_surumu": "%s",', R.version.string),
    '  "ozetler": {',
    paste(ozet_s, collapse = ",\n"),
    "  },",
    '  "degerler": {',
    paste(deger_s, collapse = ",\n"),
    "  }",
    "}"
  )
  con <- file(yol, open = "wb")
  on.exit(close(con))
  writeLines(govde, con, sep = "\n", useBytes = TRUE)
}

# json_yaz çıktısını okur: list(ozetler = adlı karakter, degerler = adlı sayısal).
json_oku <- function(yol) {
  satirlar <- readLines(yol, warn = FALSE, encoding = "UTF-8")
  bolum <- ""
  ozetler <- character(0)
  degerler <- numeric(0)
  for (s in satirlar) {
    if (grepl('^  "ozetler": \\{', s)) { bolum <- "ozetler"; next }
    if (grepl('^  "degerler": \\{', s)) { bolum <- "degerler"; next }
    m <- regmatches(s, regexec('^    "([^"]+)": (.*?),?$', s, perl = TRUE))[[1]]
    if (length(m) != 3) next
    if (bolum == "ozetler") {
      ozetler[m[2]] <- gsub('"', "", m[3])
    } else if (bolum == "degerler") {
      degerler[m[2]] <- as.numeric(m[3])
    }
  }
  list(ozetler = ozetler, degerler = degerler)
}

# Dosyaların SHA-256 özetleri (yol -> özet), yollar `kok`a göre.
ozetle <- function(kok, yollar) {
  o <- tools::sha256sum(file.path(kok, yollar))
  stats::setNames(as.list(unname(o)), yollar)
}

# Senaryo girdisini okur.
senaryo_oku <- function(girdi_dizini, ad) {
  X <- as.matrix(read.csv(file.path(girdi_dizini, paste0(ad, "-matris.csv")), header = TRUE))
  dimnames(X) <- NULL
  tab <- read.csv(file.path(girdi_dizini, paste0(ad, "-tabaka.csv")), header = TRUE)$tabaka + 1L
  atama <- read.csv(file.path(girdi_dizini, paste0(ad, "-atama.csv")), header = TRUE,
                    stringsAsFactors = FALSE)$atama
  oz <- read.csv(file.path(girdi_dizini, paste0(ad, "-ozet.csv")), header = TRUE,
                 stringsAsFactors = FALSE)
  p_a <- as.numeric(oz$deger[oz$anahtar == "p_a"])
  maske <- rep(FALSE, ncol(X))
  maske[as.integer(oz$deger[oz$anahtar == "tabaka_sutunu"])] <- TRUE
  bosluk <- as.integer(oz$deger[oz$anahtar == "bosluk_denetimi"]) == 1L
  stopifnot(nrow(X) == length(tab), nrow(X) == length(atama))
  list(X = X, tab = tab, atama = atama, p_a = p_a, maske = maske, bosluk = bosluk)
}

# Özdeğerler üzerinden rank: lambda > 1e-10 * lambda_max (kesin büyüktür).
rank_say <- function(lam) {
  if (length(lam) == 0 || lam[1] <= 0) return(0L)
  sum(lam > 1e-10 * lam[1])
}

# Ölçüt: Rust'tan bağımsız yazılmış, aynı kurallarla (tasarım §5.6).
#  - havuz sd (bölen N-1); havuzda bit düzeyinde sabit sütun: s_k = 0, dışarıda
#  - tabaka içinde bit düzeyinde sabit sütun S_s'ye tam 0 katkı verir (cov() yuvarlamasına güvenilmez)
#  - S_s bölen N_s - 1; V = sum w_s^2 (1/n_t + 1/n_c) S_s; Vt = D V D; esik: lambda > 1e-10 lambda_max
kriter_hesapla <- function(X, tab, atama, p_a, maske) {
  N <- nrow(X); K <- ncol(X)
  s_k <- numeric(K)
  for (j in seq_len(K)) {
    if (!all(X[, j] == X[1, j])) s_k[j] <- sd(X[, j])
  }
  d_ters <- ifelse(s_k > 0, 1 / s_k, 0)
  tab_say <- max(tab)
  # m_s = n_t,s + n_c,s
  n_t <- n_c <- integer(tab_say)
  for (s in seq_len(tab_say)) {
    n_t[s] <- sum(tab == s & atama == "T")
    n_c[s] <- sum(tab == s & atama == "C")
  }
  m_s <- n_t + n_c
  w_s <- m_s / sum(m_s)
  V <- matrix(0, K, K)
  etkin <- rep(FALSE, K)
  d <- numeric(K)
  for (s in seq_len(tab_say)) {
    idx <- which(tab == s)
    Xs <- X[idx, , drop = FALSE]
    degisken <- vapply(seq_len(K), function(j) {
      s_k[j] > 0 && any(Xs[, j] != Xs[1, j])
    }, logical(1))
    etkin <- etkin | degisken
    if (length(idx) >= 2) {
      Xc <- sweep(Xs, 2, colMeans(Xs))
      Xc[, !degisken] <- 0
      S <- crossprod(Xc) / (length(idx) - 1)
      V <- V + w_s[s]^2 * (1 / n_t[s] + 1 / n_c[s]) * S
    }
    d <- d + w_s[s] * (colMeans(X[tab == s & atama == "T", , drop = FALSE]) -
                       colMeans(X[tab == s & atama == "C", , drop = FALSE]))
  }
  V <- (V + t(V)) / 2
  Vt <- diag(d_ters, K) %*% V %*% diag(d_ters, K)
  dt <- d_ters * d

  sv <- svd(Vt)
  r <- rank_say(sv$d)
  ev <- eigen(Vt, symmetric = TRUE, only.values = TRUE)$values
  stopifnot(rank_say(sort(ev, decreasing = TRUE)) == r)
  M <- 0
  if (r > 0) {
    U <- sv$u[, seq_len(r), drop = FALSE]
    lam <- sv$d[seq_len(r)]
    z <- as.numeric(crossprod(U, dt))
    M <- sum(z^2 / lam)
  }
  # SVD'den bağımsız denetim: tam ranklı durumda (r = dışarıda kalmayan sütun sayısı)
  # stats::mahalanobis() doğrudan ölçeklenmiş d~ ve V~ üzerinde (solve() ile).
  M_mah <- NA_real_
  tut <- which(s_k > 0)
  if (length(tut) > 0 && r == length(tut)) {
    M_mah <- mahalanobis(matrix(dt[tut], nrow = 1), rep(0, length(tut)), Vt[tut, tut, drop = FALSE])
  }

  # Denge sütunlarına kısıtlı rank
  dg <- which(!maske)
  r_denge <- 0L
  if (length(dg) > 0) {
    ev_d <- sort(eigen(Vt[dg, dg, drop = FALSE], symmetric = TRUE, only.values = TRUE)$values,
                 decreasing = TRUE)
    r_denge <- rank_say(ev_d)
  }
  ev_s <- sort(ev, decreasing = TRUE)
  # Boşluk koşulu: sıfır sayılmayan en küçük özdeğer / en büyük >= 1e-7;
  # sıfır sayılanlar / en büyük <= 1e-13 (havuzda sabit sütunlar yapısal sıfırdır).
  bosluk_ok <- TRUE
  if (r > 0) {
    oran_say <- ev_s[r] / ev_s[1]
    oran_sifir <- if (r < K) max(abs(ev_s[(r + 1):K])) / ev_s[1] else 0
    bosluk_ok <- (oran_say >= 1e-7) && (oran_sifir <= 1e-13)
  } else {
    oran_say <- NA; oran_sifir <- NA
  }
  list(
    r = r, M = M, M_mah = M_mah, k_etkin = sum(etkin),
    k_etkin_denge = sum(etkin & !maske), r_denge = r_denge,
    a = if (r > 0) qchisq(p_a, r) else rep(NA_real_, length(p_a)),
    bosluk_ok = bosluk_ok, oran_say = oran_say, oran_sifir = oran_sifir
  )
}
