# Analiz modu (v0.5.0) çıkarımının bağımsız uygulaması (Görev 9): τ̂, D_b, c_b, her zaman uç, p₊, p₋,
# p, kesin eşit kuyruklu aralık (kökler ve sayımla, ayrı ayrı), ayrılma p'si, grup özetleri, g, WWC
# sınıfları, histogram ve sayaçlar.
# Kullanım: Rscript analiz.R [cikti_dizini]   (çıktı dizini verilmezse validation/beklenen/)
# Girdi: girdiler/analiz_<ad>-{kisi,ozet}.csv ve analiz_<atama>-atama.csv (tasarım başına bir atama
# dosyası; <atama> -ozet.csv'dedir) (crates/core/examples/analiz_girdileri.rs).
# Anahtar: <senaryo>|<alan>. WWC sınır denetimleri wwc|<sıra>|<alan> altındadır. Çekirdeğin vermediği (None) değerin anahtarı yoktur; varlığı ayrıca
# *_var alanlarında 0/1 olarak yazılır.
#
# Kurallar (spec §5.1–§5.2, Karar 2, Karar 4; plan Görev 9 notları):
#  - τ = Σ m_s · (ȳ_T,s − ȳ_C,s) / Σ m_s, düşmeyen tabakalar üzerinden; bir grubunda sonucu olan kimse
#    yoksa tabaka düşer; hepsi düşerse tanımsız. m_s tabakada atanan kişi sayısıdır.
#  - c_b aynı istatistiğin gözlenen Deney göstergesine (1/0) uygulanmasıdır.
#  - Her zaman uç (genişletilmiş tanım, seçenek b): istatistik tanımsız ya da düşmeyen tabakalarda
#    sonucu olan herkes gözlenen grubunda. Karşılaştırma mantıksal (tam sayı) değerlerle yapılır.
#  - ε = max(1, max|y|) / 1e9, analiz örneğindeki y'ler üzerinden.
#  - p₊ = (1 + #{D − τ̂ ≥ −ε ya da her zaman uç}) / (B + 1); p₋ simetrik; p = min(1, 2 min(p₊, p₋)).
#  - Kökler (−a ∓ ε)/(1 − c), a = D − τ̂, bu sırayla. Aralık = { τ₀ : p(τ₀) > α }.
#  - Ayrılma testi: D yerine (Deney'de sonucu olmayan / Deney) − (Kontrol'de ... / Kontrol), c = 0,
#    τ₀ = 0, ε = 1e-9.
#  - WWC: genel = 100·(e_T + e_C)/(n_T + n_C), |fark| = 100·|e_T n_C − e_C n_T|/(n_T n_C);
#    Tablo C.1, komşu satırların küçük sınırı.
#  - Koruma kuralları: bir grupta 3'ten az kişi varsa grup özetleri ve g yok (K1); 10'dan az kişi
#    varsa histogram yok (K2) ve küçük örnek uyarısı açık (K5). Analiz örneğinde denge (K3) burada
#    denetlenmez.
# Betik kişi düzeyinde hiçbir değer yazdırmaz; JSON yalnızca çekirdeğin de verdiği toplu değerleri
# taşır.
kok <- local({
  arg <- grep("^--file=", commandArgs(FALSE), value = TRUE)
  dirname(normalizePath(sub("^--file=", "", arg[1])))
})
source(file.path(kok, "ortak.R"))
args <- commandArgs(trailingOnly = TRUE)
cikti <- if (length(args) >= 1) args[1] else file.path(kok, "beklenen")
dir.create(cikti, showWarnings = FALSE, recursive = TRUE)

senaryolar <- c("tabakasiz", "tabakali", "bos_tabaka", "kucuk", "genis_uc", "evet_hayir")
girdi <- file.path(kok, "girdiler")
KUCUK_GRUP <- 3
KUCUK_ORNEK <- 10
SINIF <- 40
AYRILMA_EPS <- 1e-9

# WWC Tablo C.1: genel ayrılma 0..65 için temkinli ve iyimser sınırlar (yüzde puanı); temkinli NA:
# sınır yok ("N/A"). Kaynak: tasarım belgesi docs/superpowers/specs/2026-12-18-v050-analiz-modu-design.md
# (main), §3 "WWC ayrılma sınırları", Tablo C.1 — What Works Clearinghouse, Procedures and Standards
# Handbook 5.0 (Aralık 2022 gözden geçirmesi), Appendix C, Table C.1, s. 150–151; PDF SHA-256
# e603da1684993273e8cc3a4f7ebd76060261ef61107b8db9776c99efcfaf07ea. Değerler spec'teki tablodan
# alınmıştır (çekirdekteki wwc.rs'den değil); 66 satırın spec ile aynı olduğu gözden geçirmede
# mekanik olarak denetlendi (Görev 9 gözden geçirmesi, `identical` TRUE).
WWC_TEMKINLI <- c(5.7, 5.8, 5.9, 5.9, 6.0, 6.1, 6.2, 6.3, 6.3, 6.3, 6.3, 6.2, 6.2, 6.1, 6.0, 5.9,
                  5.9, 5.8, 5.7, 5.5, 5.4, 5.3, 5.2, 5.1, 4.9, 4.8, 4.7, 4.5, 4.4, 4.3, 4.1, 4.0,
                  3.8, 3.6, 3.5, 3.3, 3.2, 3.1, 2.9, 2.8, 2.6, 2.5, 2.3, 2.1, 2.0, 1.8, 1.6, 1.5,
                  1.3, 1.2, 1.0, 0.9, 0.7, 0.6, 0.4, 0.3, 0.2, 0.0, rep(NA, 8))
WWC_IYIMSER <- c(10.0, 10.1, 10.2, 10.3, 10.4, 10.5, 10.7, 10.8, 10.9, 10.9, 10.9, 10.9, 10.9, 10.8,
                 10.8, 10.7, 10.6, 10.5, 10.3, 10.2, 10.0, 9.9, 9.7, 9.5, 9.4, 9.2, 9.0, 8.8, 8.6,
                 8.4, 8.2, 8.0, 7.8, 7.6, 7.4, 7.2, 7.0, 6.7, 6.5, 6.3, 6.0, 5.8, 5.6, 5.3, 5.1,
                 4.9, 4.6, 4.4, 4.2, 3.9, 3.7, 3.5, 3.2, 3.0, 2.8, 2.6, 2.3, 2.1, 1.9, 1.6, 1.4,
                 1.1, 0.9, 0.7, 0.5, 0.3)
stopifnot(length(WWC_TEMKINLI) == 66, length(WWC_IYIMSER) == 66)

# 1 yüksek, 0 düşük: c(temkinli, iyimser).
wwc <- function(genel, fark) {
  stopifnot(is.finite(genel), is.finite(fark), genel >= 0, genel <= 100, fark >= 0, fark <= 100)
  if (genel > 65) return(c(1, 1))
  satir <- c(floor(genel), min(ceiling(genel), 65)) + 1
  t_sinir <- if (anyNA(WWC_TEMKINLI[satir])) NA else min(WWC_TEMKINLI[satir])
  i_sinir <- min(WWC_IYIMSER[satir])
  c(if (!is.na(t_sinir) && fark <= t_sinir) 0 else 1, if (fark <= i_sinir) 0 else 1)
}

# Tabaka ağırlıklı fark, her atama (D'nin satırı) için. D: mantıksal B×N (Deney mi), v: kişi
# başına değer, var: sonucu var mı, tab: tabaka (0'dan), m_s: tabaka başına atanan, W: gözlenen.
# Toplama sırası çekirdekteki gibidir (tabaka sırası, tabaka içinde kişi sırası); Deney olmayan
# kişi için Deney toplamına 0 eklenir (x + 0 = x).
istatistik <- function(D, v, var, tab, m_s, W) {
  B <- nrow(D)
  pay <- numeric(B)
  payda <- numeric(B)
  dusen <- rep(FALSE, B)
  uc <- rep(TRUE, B)
  tut_s <- matrix(FALSE, B, length(m_s))
  for (s in seq_along(m_s)) {
    kisiler <- which(tab == s - 1 & var)
    top_t <- numeric(B); n_t <- numeric(B); top_c <- numeric(B); n_c <- numeric(B)
    esit <- rep(TRUE, B)
    for (p in kisiler) {
      d <- D[, p]
      top_t <- top_t + ifelse(d, v[p], 0)
      n_t <- n_t + d
      top_c <- top_c + ifelse(d, 0, v[p])
      n_c <- n_c + !d
      esit <- esit & (d == W[p])
    }
    tut <- n_t > 0 & n_c > 0
    fark <- top_t / n_t - top_c / n_c
    pay <- pay + ifelse(tut, m_s[s] * fark, 0)
    payda <- payda + ifelse(tut, m_s[s], 0)
    dusen <- dusen | !tut
    uc <- uc & (!tut | esit)
    tut_s[, s] <- tut
  }
  list(deger = ifelse(payda > 0, pay / payda, NA_real_), dusen = dusen, uc = uc, tut = tut_s)
}

degerler <- list()
ad <- ""
atama_dosyalari <- character(0)
ekle <- function(anahtar, deger) {
  stopifnot(length(deger) == 1, is.finite(deger))
  degerler[[paste0(ad, "|", anahtar)]] <<- as.numeric(deger)
}

for (ad in senaryolar) {
  kisi <- read.csv(file.path(girdi, paste0("analiz_", ad, "-kisi.csv")),
                   colClasses = c("integer", "character", "numeric"))
  oz <- read.csv(file.path(girdi, paste0("analiz_", ad, "-ozet.csv")), stringsAsFactors = FALSE)
  S <- as.integer(oz$deger[oz$anahtar == "tabaka_sayisi"])
  alfa <- as.numeric(oz$deger[oz$anahtar == "alfa"])
  tur <- oz$deger[oz$anahtar == "tur"]
  stopifnot(tur %in% c("sayi", "evet_hayir"))
  sayi_sonucu <- tur == "sayi"
  atama_adi <- oz$deger[oz$anahtar == "atama"]
  satirlar <- readLines(file.path(girdi, paste0("analiz_", atama_adi, "-atama.csv")))[-1]
  B <- length(satirlar)
  stopifnot(B == as.integer(oz$deger[oz$anahtar == "b"]))
  N <- nrow(kisi)
  D <- do.call(rbind, strsplit(satirlar, "", fixed = TRUE)) == "1"
  stopifnot(identical(dim(D), c(B, N)))

  tab <- kisi$tabaka
  W <- kisi$grup == "T"
  y <- kisi$y
  var <- !is.na(y)
  if (!sayi_sonucu) stopifnot(all(y[var] %in% c(0, 1)))
  ekle("alfa", alfa)
  ekle("fark_turu", if (sayi_sonucu) 1 else 2)
  m_s <- vapply(seq_len(S), function(s) sum(tab == s - 1), numeric(1))
  # Her referans ataması tabakada gözlenen grup sayılarını korur.
  for (s in seq_len(S)) stopifnot(all(rowSums(D[, tab == s - 1, drop = FALSE]) == sum(W & tab == s - 1)))

  # Gözlenen istatistik ve analiz örneği.
  Wm <- matrix(W, nrow = 1)
  g0 <- istatistik(Wm, ifelse(var, y, 0), var, tab, m_s, W)
  tau_var <- !is.na(g0$deger)
  analiz <- var & tau_var & g0$tut[1, tab + 1]

  # Referans atamaları: D_b(Y), c_b, her zaman uç.
  st_y <- istatistik(D, ifelse(var, y, 0), var, tab, m_s, W)
  st_w <- istatistik(D, as.numeric(W), var, tab, m_s, W)
  stopifnot(identical(is.na(st_y$deger), is.na(st_w$deger)), identical(st_y$uc, st_w$uc))
  d_b <- st_y$deger
  c_b <- st_w$deger
  uc <- st_y$uc
  tanimsiz <- sum(is.na(d_b))
  ayni <- sum(!is.na(d_b) & uc)
  A <- tanimsiz + ayni
  stopifnot(all(is.na(d_b) == (is.na(d_b) & uc)))  # tanımsız ⇒ her zaman uç
  stopifnot(all(c_b[!uc] < 1), all(c_b[!is.na(c_b) & uc] == 1))
  ekle("her_zaman_uc_tanimsiz", tanimsiz)
  ekle("her_zaman_uc_ayni_bolunme", ayni)
  # Eski tanım (düzeltme turu 1, a): tanımsız ya da sonucu olan herkes, bütün tabakalarda, gözlenen
  # grubunda. Çekirdek bunu vermez; Rust testi aynı sayıyı CSV'den kendisi sayar ve yeni A ile
  # karşılaştırır.
  ayni_eski <- rep(TRUE, B)
  for (p in which(var)) ayni_eski <- ayni_eski & (D[, p] == W[p])
  ekle("eski_tanim_a", sum(is.na(d_b) | ayni_eski))
  ekle("en_kucuk_p", min(1, 2 * ((1 + A) / (B + 1))))
  ekle("dusen_cekilis", sum(st_y$dusen))
  ekle("farkli_atama", length(unique(satirlar)))
  ekle("b", B)

  # Sayımlar.
  ekle("atanan_deney", sum(W)); ekle("atanan_kontrol", sum(!W))
  ekle("sonuclu_deney", sum(W & var)); ekle("sonuclu_kontrol", sum(!W & var))
  n_d <- sum(W & analiz); n_k <- sum(!W & analiz)
  ekle("analize_giren_deney", n_d); ekle("analize_giren_kontrol", n_k)
  en_kucuk_grup <- min(n_d, n_k)
  ekle("kucuk_ornek_uyarisi", as.numeric(en_kucuk_grup < KUCUK_ORNEK))

  # Tabakalar: m_s, tasarım ağırlığı, gözlenen atamada düştü mü.
  for (s in seq_len(S)) {
    ekle(sprintf("tabaka_%d_m_s", s - 1), m_s[s])
    ekle(sprintf("tabaka_%d_w_s", s - 1), m_s[s] / sum(m_s))
    ekle(sprintf("tabaka_%d_dustu", s - 1), as.numeric(!tau_var || !g0$tut[1, s]))
    ts <- tab == s - 1
    ekle(sprintf("tabaka_%d_atanan_deney", s - 1), sum(ts & W))
    ekle(sprintf("tabaka_%d_atanan_kontrol", s - 1), sum(ts & !W))
    ekle(sprintf("tabaka_%d_sonuclu_deney", s - 1), sum(ts & W & var))
    ekle(sprintf("tabaka_%d_sonuclu_kontrol", s - 1), sum(ts & !W & var))
  }

  # Ayrılma (ağırlıksız, bütün tabakalar).
  eksik_oran <- function(M) {
    n_t <- M %*% rep(1, N); e_t <- M %*% as.numeric(!var)
    n_c <- (!M) %*% rep(1, N); e_c <- (!M) %*% as.numeric(!var)
    as.numeric(e_t / n_t - e_c / n_c)
  }
  ayr_b <- eksik_oran(D)
  ayr0 <- eksik_oran(Wm)
  ekle("ayrilma_genel", (N - sum(var)) / N)
  ekle("ayrilma_fark", ayr0)
  ga <- ayr_b - ayr0
  pa_arti <- (1 + sum(ga >= -AYRILMA_EPS)) / (B + 1)
  pa_eksi <- (1 + sum(ga <= AYRILMA_EPS)) / (B + 1)
  ekle("ayrilma_p_arti", pa_arti); ekle("ayrilma_p_eksi", pa_eksi)
  ekle("ayrilma_p", min(1, 2 * min(pa_arti, pa_eksi)))
  e_t <- sum(W & !var); e_c <- sum(!W & !var); n_t <- sum(W); n_c <- sum(!W)
  sinif <- wwc(100 * (e_t + e_c) / (n_t + n_c), 100 * abs(e_t * n_c - e_c * n_t) / (n_t * n_c))
  ekle("wwc_temkinli", sinif[1]); ekle("wwc_iyimser", sinif[2])

  ekle("tau_var", as.numeric(tau_var))
  if (tau_var) {
    tau_hat <- g0$deger
    ekle("tau", tau_hat)
    eps <- max(1, max(abs(y[analiz]))) / 1e9
    tanimli <- !is.na(d_b) & !uc
    g <- d_b[tanimli] - tau_hat
    n_arti <- 1 + A + sum(g >= -eps)
    n_eksi <- 1 + A + sum(g <= eps)
    p_arti <- n_arti / (B + 1); p_eksi <- n_eksi / (B + 1)
    p <- min(1, 2 * min(p_arti, p_eksi))
    ekle("p_arti", p_arti); ekle("p_eksi", p_eksi); ekle("p", p)
    ekle("anlamli", as.numeric(p <= alfa))
    pt <- min(p_arti, p_eksi)
    se <- 2 * sqrt(pt * (1 - pt) / B)
    ekle("mc_se", se)
    ekle("duyarli", as.numeric(abs(p - alfa) < 2 * se))

    # Aralık (yalnızca sayı sonucunda; evet/hayır sonuçta verilmez, spec §4.1 madde 5).
    # (1) Kökler: alt = sıralı r⁺'ların k. en küçüğü, üst = sıralı r⁻'ların k. en büyüğü.
    a <- d_b[tanimli] - tau_hat
    cc <- c_b[tanimli]
    r_arti <- (-a - eps) / (1 - cc)
    r_eksi <- (-a + eps) / (1 - cc)
    if (!sayi_sonucu) {
      # anahtar yok
    } else if (min(1, 2 * ((1 + A) / (B + 1))) > alfa) {
      ekle("aralik_tur", 2)
    } else {
      ekle("aralik_tur", 1)
      n_yildiz <- 0:(B + 1)
      n_yildiz <- n_yildiz[pmin(1, 2 * (n_yildiz / (B + 1))) > alfa][1]
      k <- n_yildiz - (1 + A)
      stopifnot(k >= 1, k <= length(r_arti))
      alt <- sort(r_arti)[k]
      ust <- sort(r_eksi, decreasing = TRUE)[k]
      ekle("aralik_alt", alt); ekle("aralik_ust", ust)
      # (2) Sayım: p(τ₀) kök karşılaştırmasıyla sayılır; sınır, p > α olan en küçük r⁺ ve en büyük
      # r⁻'dır (n₊ yalnızca r⁺'larda, n₋ yalnızca r⁻'larda değişir).
      sa <- sort(r_arti); se_ <- sort(r_eksi); L <- length(r_arti)
      p_say <- function(x) {
        n1 <- 1 + A + findInterval(x, sa)
        n2 <- 1 + A + (L - findInterval(x, se_, left.open = TRUE))
        pmin(1, 2 * (pmin(n1, n2) / (B + 1)))
      }
      alt_s <- min(r_arti[p_say(r_arti) > alfa])
      ust_s <- max(r_eksi[p_say(r_eksi) > alfa])
      ekle("aralik_alt_sayim", alt_s); ekle("aralik_ust_sayim", ust_s)
      stopifnot(alt_s == alt, ust_s == ust, p_say(0) == p, (p <= alfa) == !(alt <= 0 && 0 <= ust))
    }

    # Grup özetleri (K1) ve g.
    ekle("gruplar_var", as.numeric(en_kucuk_grup >= KUCUK_GRUP))
    if (en_kucuk_grup >= KUCUK_GRUP) {
      kalan <- which(g0$tut[1, ])
      agirlikli <- function(grup) {
        o <- vapply(kalan, function(s) {
          sec <- analiz & tab == s - 1 & W == grup
          m_s[s] * (sum(y[sec]) / sum(sec))
        }, numeric(1))
        sum(o) / sum(m_s[kalan])
      }
      ss_d <- sd(y[analiz & W]); ss_k <- sd(y[analiz & !W])
      ekle("deney_n", n_d); ekle("kontrol_n", n_k)
      ekle("deney_ortalama", agirlikli(TRUE)); ekle("kontrol_ortalama", agirlikli(FALSE))
      ekle("deney_ss", ss_d); ekle("kontrol_ss", ss_k)
      df <- n_d + n_k - 2
      sd_p <- sqrt(((n_d - 1) * ss_d^2 + (n_k - 1) * ss_k^2) / df)
      # g yalnızca sayı sonucunda ve SD_p > 0 iken.
      g_var <- sayi_sonucu && sd_p > 0
      ekle("g_var", as.numeric(g_var))
      if (g_var) ekle("g", (1 - 3 / (4 * df - 1)) * tau_hat / sd_p)
    }

    # Histogram (K2): 41 sınır, D_b'lerin ve τ̂'nın en küçüğünden en büyüğüne; sınıf k
    # [sınır k, sınır k + 1), son sınıf kapalı.
    ekle("histogram_var", as.numeric(en_kucuk_grup >= KUCUK_ORNEK))
    if (en_kucuk_grup >= KUCUK_ORNEK) {
      x <- d_b[!is.na(d_b)]
      lo <- min(x, tau_hat); hi <- max(x, tau_hat)
      w <- (hi - lo) / SINIF
      sinir <- c(lo + w * (0:(SINIF - 1)), hi)
      sinif_no <- findInterval(x, sinir[2:SINIF]) + 1
      siklik <- tabulate(sinif_no, SINIF)
      stopifnot(sum(siklik) == length(x))
      for (j in seq_along(sinir)) ekle(sprintf("histogram_sinir_%02d", j - 1), sinir[j])
      for (j in seq_along(siklik)) ekle(sprintf("histogram_siklik_%02d", j - 1), siklik[j])
      ekle("histogram_tanimsiz", tanimsiz)
      ekle("histogram_gozlenen", tau_hat)
    }
  }
  atama_dosyalari <- union(atama_dosyalari, atama_adi)
  cat(sprintf("%-12s B = %d, A = %d (tanımsız %d), p = %s, %d anahtar\n", ad, B, A, tanimsiz,
              if (tau_var) format(degerler[[paste0(ad, "|p")]]) else "-",
              sum(startsWith(names(degerler), paste0(ad, "|")))))
}

# WWC sınır satırları (düzeltme turu 1, c): genel ayrılma 22, 23, 44, 45, 57, 58, 65, 66. Her sınırın
# (temkinli ve iyimser) bir puan altı, tam üstü ve bir puan üstü (0,1 puan adımla; negatif fark
# atlanır). Kişi sayıları n_T = n_C = 2000 tam sayılarıdır; yüzdeler çekirdekteki gibi tam sayı pay ve
# paydadan tek bölmeyle hesaplanır: genel = 100(e_T + e_C)/(n_T + n_C) = (e_T + e_C)/40,
# |fark| = 100|e_T n_C − e_C n_T|/(n_T n_C) = |e_T − e_C|/20. Rust testi aynı sayılarla çekirdeğin
# wwc_siniflandir'ını çağırır. R burada ayrıca beklenen sınıfı tablodan bağımsız olarak denetler:
# sınırda ya da altında düşük, üstünde yüksek; sınırı olmayanda yüksek.
ad <- "wwc"
n_wwc <- 2000
sira <- 0
for (genel in c(22, 23, 44, 45, 57, 58, 65, 66)) {
  satir <- genel + 1
  sinirlar <- if (genel <= 65) {
    list(temkinli = WWC_TEMKINLI[satir], iyimser = WWC_IYIMSER[satir])
  } else {
    list(temkinli = NA, iyimser = NA)
  }
  noktalar <- c()
  for (s in sinirlar) if (!is.na(s)) noktalar <- c(noktalar, s - 0.1, s, s + 0.1)
  if (length(noktalar) == 0 || anyNA(unlist(sinirlar))) noktalar <- c(noktalar, 0, 0.3, 1.9, 5)
  noktalar <- sort(unique(round(noktalar[noktalar >= 0], 1)))
  for (f in noktalar) {
    toplam <- genel * 40          # e_T + e_C
    fark <- round(f * 20)         # e_T − e_C
    stopifnot((toplam + fark) %% 2 == 0)
    e_t <- (toplam + fark) / 2; e_c <- (toplam - fark) / 2
    stopifnot(e_t <= n_wwc, e_c >= 0)
    g_yuzde <- 100 * (e_t + e_c) / (n_wwc + n_wwc)
    f_yuzde <- 100 * abs(e_t * n_wwc - e_c * n_wwc) / (n_wwc * n_wwc)
    stopifnot(g_yuzde == genel, f_yuzde == f)
    sinif <- wwc(g_yuzde, f_yuzde)
    beklenen <- vapply(sinirlar, function(s) if (!is.na(s) && f <= s) 0 else 1, numeric(1))
    stopifnot(all(sinif == beklenen))
    k <- sprintf("%02d", sira)
    ekle(paste0(k, "|e_t"), e_t); ekle(paste0(k, "|e_c"), e_c)
    ekle(paste0(k, "|n_t"), n_wwc); ekle(paste0(k, "|n_c"), n_wwc)
    ekle(paste0(k, "|temkinli"), sinif[1]); ekle(paste0(k, "|iyimser"), sinif[2])
    sira <- sira + 1
  }
}
cat(sprintf("wwc          %d sınır noktası\n", sira))

yollar <- c(
  "ortak.R", "analiz.R",
  unlist(lapply(senaryolar, function(a) {
    file.path("girdiler", paste0("analiz_", a, c("-kisi.csv", "-ozet.csv")))
  })),
  file.path("girdiler", paste0("analiz_", atama_dosyalari, "-atama.csv"))
)
json_yaz(file.path(cikti, "analiz.json"), ozetle(kok, yollar), degerler)
