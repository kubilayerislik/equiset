# Equiset method guide (draft)

This guide is written for researchers who will use Equiset. It uses methodological language, but every concept is explained within this file and its source is given. The numbers and decisions are the same as in `docs/plan.md`.

Methodological recommendations that are not in the plan are given in quote blocks headed "Recommendation — to be reviewed". These blocks are recommendations awaiting the project owner's approval; they are not binding until approved.

Formulas use the following notation: T the treatment group, C the control group, n_T and n_C the group sizes, N the number of people in the pool, K the number of columns that enter the balance criterion.

The Turkish original of this guide is `docs/kilavuz.md`. Names of interface elements are given as they appear in the English interface, in “…”.

---

## 1. What the tool does and does not do

**What it does.** Equiset splits an Excel file that contains a participant list (xlsx, xls, xlsb or ods) into a treatment group and a control group. The split is made by stratified rerandomization: random assignments are repeated until the first assignment that meets a balance criterion set in advance is found. The result is downloaded as an Excel file with five sheets (Assignment, Balance report, Parameters, APA Tablo, APA Table). After the experiment, an outcome column can be added to the same file and a randomization test can be run in analysis mode (v0.5.0).

**Your data does not leave your computer.** Equiset is a single HTML file (`equiset-v<version>.html`). Double-click it and it opens in the browser without an internet connection. It makes no network requests; your file is processed only in the browser's memory and is not sent anywhere.

**Same input, same result.** The same file, the same seed and the same Equiset version always produce a bit-for-bit identical assignment. To reproduce an old assignment you therefore need the HTML file of the version that produced it.

**Scope of v1.**

- Two groups (treatment and control). The group sizes are entered separately; their total may be smaller than the number of participants, in which case the rest are chosen at random and marked "Not assigned".
- Stratification by one or more categorical columns.
- Balance report: for each variable, the group means or shares, the SMD and the p-value.
- Post-experiment analysis: randomization test and confidence interval (v0.5.0).

**What it does not do (v1).**

- There are no more than two groups, no command-line version, no server, no user accounts and no central registry.
- Variables cannot be given importance weights.
- It does not try to make the selected subset represent the whole list; only the balance between treatment and control is measured.
- No covariate-adjusted analysis (regression) is performed.

These are candidates for v2.

---

## 2. Basic concepts

### 2.1 Random assignment

In random assignment, the group each participant joins is decided not by the researcher but by a chance mechanism defined in advance. This has two consequences. First, the groups are similar on average on all characteristics, measured and unmeasured; a difference seen later between the groups can be attributed, apart from chance, only to the intervention. Second, because the assignment mechanism is known, inference can be based directly on that mechanism (randomization test, see 2.11) (Fisher, 1935; Imbens and Rubin, 2015).

The words "on average" matter: in a single random assignment, especially with small samples or many variables, the groups can by chance differ noticeably on some variables.

### 2.2 Rerandomization

Rerandomization solves this problem at the assignment stage. First a balance criterion and a threshold are set. Then random assignments are drawn; the first draw that meets the criterion is accepted. The accepted assignment is still random: it was chosen by chance from the set of assignments that meet the criterion. But because the assignments in this set are balanced, chance differences between the groups shrink and the effect estimate becomes more precise (Morgan and Rubin, 2012).

There is one condition: **the criterion and the threshold are set before running and are not changed afterwards.** The analysis must also take the same criterion into account; this is why Equiset offers, in analysis mode, a randomization test that uses the same criterion (see 2.11). A classical t-test can be conservative in this design, that is, give results that are wider than necessary (Morgan and Rubin, 2012).

### 2.3 Mahalanobis distance

Equiset scores each draw with a single number: the Mahalanobis distance of the difference between the treatment and control means (Mahalanobis, 1936; Morgan and Rubin, 2012). Without stratification the criterion has its classical form:

    M = (x̄_T − x̄_C)ᵀ [ (1/n_T + 1/n_C) · S ]⁺ (x̄_T − x̄_C)

Here x̄_T and x̄_C are the vectors of the means of the K variables in the treatment and control groups; S is the K × K covariance matrix computed over all participants in the pool, and it is computed once. (1/n_T + 1/n_C) · S is the covariance matrix of the vector of mean differences under random assignment; ⁺ denotes the pseudoinverse.

**With stratified assignment.** When stratification is used, the difference and the covariance are computed according to the design:

    d = Σ_s w_s (x̄_T,s − x̄_C,s),   w_s = m_s / m
    V = Σ_s w_s² (1/n_T,s + 1/n_C,s) · S_s
    M = dᵀ V⁺ d

m_s is the number of treatment plus control participants in the stratum, m = n_T + n_C, and S_s is the within-stratum covariance matrix computed from all people in the stratum. V is the true covariance of d under stratified random drawing; this is why M is correctly scaled under stratified assignment as well. With a single stratum, this formula reduces to the classical form above.

**Why a single number?** M divides the mean difference on each variable by the spread expected for that difference under random assignment, and adds them up taking the relationships between the variables into account. This has three consequences:

- It does not depend on units: entering age in years or in months does not change M.
- Correlated variables are not counted twice: for example, if age and seniority are strongly related, a difference in the same direction on both is largely counted as a single difference.
- No variable is favored: when the variables are approximately normally distributed, the criterion reduces the variance of the mean difference of every variable by the same proportion (Morgan and Rubin, 2012). Giving variables importance weights is not within the scope of v1.

M ≥ 0; if the groups are exactly equal in their means, M = 0.

**Building the variable matrix.** Numeric columns are taken as they are. A categorical column with L categories is turned into L − 1 dummy (0/1) columns. The total number of columns is K. For rare categories seen in fewer than 5% of people, Equiset suggests merging them under "Other"; categorical variables with many categories increase K and make acceptance harder. A category in the data written exactly as "Diğer" (the Turkish name) counts as the same category as the merge target; in v0.4.0 files a category written exactly as "Other" does too. In files of v0.3.1 and earlier only the Turkish name is recognized, so that old assignments are reproduced unchanged.

**Stratification variables stay in the criterion.** The dummies of the stratification variables are not removed from the variable list. In ordinary strata these variables are constant within the stratum; they form zero directions in d and in V, and the pseudoinverse leaves them out by itself. In the merged "Small categories" stratum (2.6), however, these dummies vary within the stratum and the criterion balances them as well.

**Pseudoinverse and rank.** V cannot always be inverted: constant columns, dummies that are linear combinations of each other, or variables that are constant within strata form zero directions in V. Equiset therefore always uses the Moore–Penrose pseudoinverse, V⁺. Singular values of V smaller than 1e-10 times the largest are treated as zero; the number of the remaining ones is the rank of V, r = rank(V) ≤ K. The RANK_DUSUK warning reports only linear dependencies among balance variables outside the strata; it is for information only, M is always computed correctly (with the pseudoinverse); dependencies involving stratum dummies come from the design and produce no warning.

### 2.4 The distribution of M and the threshold a

Under random assignment, if the sample is large enough and the difference vector is approximately normally distributed, M approximately follows a chi-square distribution with r degrees of freedom, χ²(r) (Morgan and Rubin, 2012). The degrees of freedom are not the number of variables K but the rank r of V: in the zero directions of V the difference is also zero and adds nothing to M. The acceptance threshold a is the p_a quantile of this distribution:

    a = the p_a quantile of the χ²(r) distribution,  that is  P(χ²(r) ≤ a) = p_a

A draw is accepted if M ≤ a; otherwise a new draw is made. a and r are written to the Parameters sheet.

**The actual acceptance rate.** χ²(r) is an approximation; with small samples or sparse dummy columns the actual acceptance rate can deviate from p_a. With 0/1 columns that contain only a few 1s (missing indicators, small categories) it can stay far below p_a. In some designs no assignment can be accepted at all, because of the inequality M ≥ d_j² / V_jj: if such a column cannot be split between the two groups in exact proportion, d_j cannot be zero and puts a floor under M. For example, without stratification, with equal groups and everyone assigned, a single empty cell puts a floor of 1 under M, while the threshold a is below 1 for r ≤ 8 at p_a = 0.001 and for r ≤ 6 at p_a = 0.01. In an example with 60 people (two groups of 30, everyone assigned), three empty cells put a floor of about 0.345 under M: no assignment was accepted at 0.001 or 0.01, and about 1% of draws were accepted at 0.05. Equiset's validation tests check, by measuring with at least 200 acceptances, that the acceptance rate stays within ±20% of p_a in the stratified and unstratified scenarios they test; this holds only for those scenarios. This deviation does not affect the validity of the randomization test: analysis mode reads the same threshold a from the Parameters sheet and imitates the assignment process exactly (2.11).

### 2.5 The acceptance probability p_a

p_a is the probability that a random draw meets the criterion. Equiset offers three options: 0.05, 0.01 and 0.001; 0.01 is preselected. Because every draw is independent, the number of draws needed until a draw is accepted is 1 / p_a on average: 20 draws for p_a = 0.05, 100 for p_a = 0.01 and 1,000 for p_a = 0.001. The choice is discussed in Section 3.

The smaller p_a, the more balanced the accepted assignments. Morgan and Rubin (2012) show that, when the variables are normally distributed, the variance of each variable's mean difference shrinks relative to random assignment by the following factor:

    v_a = P(χ²(r + 2) ≤ a) / P(χ²(r) ≤ a)
    percentage reduction in variance = 100 · (1 − v_a)

If R² is the share of the outcome's variance explained by the balance variables, the variance of the effect estimate also shrinks by 100 · (1 − v_a) · R² percent (Morgan and Rubin, 2012).

**Pre-check and maximum number of draws.** Before drawing, Equiset (since v0.4.0) looks at the 0/1 columns (missing indicators and the dummy columns of categorical variables): if the floor described in 2.4 makes it certain that no assignment can be accepted, it reports this without drawing, naming the variable (`ESIK_ULASILAMAZ`). In stratified designs the check applies only to columns that vary within one stratum and are constant in the other strata; the stratification columns are not checked. The check is not made if the criterion is numerically unstable: if the pseudoinverse described in 2.3 has treated a direction as zero because of a near-linear dependency, or if the smallest retained singular value of V is less than 10⁻⁴ times the largest. Where the check is not made or its result is not certain, Equiset makes at most 1,000,000 draws; if this limit is exceeded, the job stops and an error with a suggestion is shown. If the χ²(r) approximation holds, the limit is not expected to be reached (even with p_a = 0.001, 1,000 draws are enough on average); exceeding it means that the actual acceptance rate is far below p_a: for example, the sample is very small relative to K, or there are 0/1 columns with only a few 1s (see 2.4).

### 2.6 Stratification and proportional allocation

One or more categorical columns can be chosen as strata. Every combination of the chosen stratification columns is a stratum (for example "Female × Ankara"). In every stratum the groups are allocated proportionally. Equiset finds the quotas in two stages; N is the total number of participants, N_s the number of participants in stratum s, and m = n_T + n_C the total number of people to assign.

1. **Merging small strata.** Strata with N_s × min(n_T, n_C) / N < 1, that is, strata in which proportionally not even one person would fall to the smaller arm, are merged into a single "Small categories" stratum. If this stratum is also small, it is merged with the smallest ordinary stratum. If only one stratum is left in the end, stratification is switched off and a warning is given.
2. **Stage 1, the number of people to assign per stratum.** If m < N, m_s is found from the proportion m × N_s / N by the largest remainder method; if m = N, m_s = N_s.
3. **Stage 2, treatment and control.** n_T,s is found from the proportion n_T × m_s / m by the largest remainder method; n_C,s = m_s − n_T,s.
4. Ties are broken at random using the seed. If one of the arms in a stratum is left with 0, the stratum is treated as small and the procedure returns to step 1.

In the largest remainder method, the whole parts are given first and the remaining people are distributed one by one to the strata with the largest fractional parts. This rule guarantees three things: because n_T × m_s / m ≤ m_s, no stratum gets a quota larger than its number of people; the group totals add up exactly; and in every stratum each arm deviates from the proportion by less than one person. The merges made are written to the Parameters sheet and to the warnings.

In each draw, the participants within each stratum are shuffled with the Fisher–Yates method; the first n_T,s people join the treatment group, the next n_C,s people join the control group, and the rest become "Not assigned". Rerandomization works on top of this stratified draw: stratification guarantees balance on the stratification variables exactly; the Mahalanobis criterion improves the balance on the other variables.

### 2.7 Standardized mean difference (SMD) and the 0.1 threshold

The primary measure of the balance report is the SMD. For a numeric variable:

    SMD = (mean_T − mean_C) / √( (s_T² + s_C²) / 2 )

For each category of a categorical variable, where p_T and p_C are the shares of people in that category in the groups:

    SMD = (p_T − p_C) / √( ( p_T(1 − p_T) + p_C(1 − p_C) ) / 2 )

The SMD gives the difference in units of the pooled standard deviation; it does not depend on the sample size. This makes variables in different units and studies of different sizes comparable (Austin, 2009).

Equiset flags variables with |SMD| ≥ 0.1 in the report. 0.1 is a warning threshold widely used in balance diagnostics (Austin, 2009). **This threshold is not an acceptance criterion:** whether an assignment is accepted depends only on the condition M ≤ a. Seeing a flagged variable is not a reason to run the assignment again (see Section 5).

### 2.8 The secondary role of the p-value in the balance report

The report also gives a p-value for each variable: Welch's t-test for numeric variables and the chi-square test for categorical ones. If there are cells with an expected frequency below 5, Fisher's exact test is used for 2×2 tables and a permutation p-value for larger tables.

In the report, the p-value is shown after the SMD, as secondary information. There are two reasons for this. First, because the assignment is random, the null hypothesis "the groups come from the same population" is true by design; what the test examines is already known (Senn, 1994). Second, the p-value depends on the sample size: in a large sample a trivial difference can be significant, and in a small sample an important difference can be non-significant. **p > 0.05 is not evidence of equality** (Altman and Bland, 1995).

### 2.9 Seed and reproducibility

All randomness in Equiset comes from a ChaCha-based pseudorandom number generator started with a 64-bit seed. By default the seed is generated automatically from the browser's secure random source (`crypto.getRandomValues`); it can be changed by hand.

The same file, the same settings, the same seed and the same Equiset version always produce a bit-for-bit identical assignment. If the generator, the encoding or the criterion changes in a version, the same seed may give a different assignment; such changes are stated explicitly in the release notes, and the HTML files of earlier versions are kept in the archive. The chosen p_a, the missing data method, the seed and the run time are written to the Parameters sheet.

Reproducibility is for auditing: someone else can verify that the assignment was really produced with these settings and this seed. Trying different assignments by changing the seed, however, is forbidden (see Section 5).

### 2.10 Missing data

If there are missing values in the balance variables, the user chooses one of two methods for each assignment: mean + missing indicator (default) or excluding rows with missing values. Details are in Section 4.

### 2.11 Randomization test (analysis mode)

The randomization test computes the p-value not from a distributional assumption but from the assignment mechanism itself (Fisher, 1935; Imbens and Rubin, 2015). Under the sharp null hypothesis (the intervention has no effect on any participant), each participant's outcome would be the same whichever group they were assigned to. The observed outcomes can therefore be regrouped according to other assignments the same mechanism could have produced, and one can see how extreme the observed effect is in this distribution.

In rerandomization, "the same mechanism" means assignments that are acceptable with the same strata and the same threshold a. In analysis mode Equiset generates B = 10,000 acceptable assignments (B is fixed) and computes an equal-tailed two-sided p-value:

    p₊ = (1 + #{ τ_b ≥ τ̂ }) / (B + 1),   p₋ = (1 + #{ τ_b ≤ τ̂ }) / (B + 1)
    p = min(1, 2 · min(p₊, p₋))

where τ̂ is the observed mean difference and τ_b the difference in the b-th assignment. Because this test imitates the assignment process exactly, it is valid under rerandomization as well (Morgan and Rubin, 2012). The 95% confidence interval is found by inverting the test under the constant additive effect assumption (the assumption that the effect is the same τ0 for every participant). Analysis mode will come with v0.5.0; this section will be documented in detail in that version.

---

## 3. Choosing p_a

### 3.1 Options

| p_a | Average number of draws | Approximate draws needed in the analysis (B = 10,000) |
| --- | --- | --- |
| 0.05 | 20 | 200,000 |
| 0.01 (preselected) | 100 | 1,000,000 |
| 0.001 | 1,000 | 10,000,000 |

The average number of draws is 1 / p_a. This is an average; in a single run, acceptance may come earlier or later. Because analysis mode needs B acceptable assignments, it makes about B / p_a draws. If the actual acceptance rate is below p_a, more draws are needed (see 2.4).

### 3.2 The trade-off between balance and computation time

The smaller p_a, the more balanced the accepted assignment, but the number of draws needed for both the assignment and the analysis grows by the same factor. The gain in balance, on the other hand, grows more and more slowly. With the formula in 2.5, the percentage reduction in the variance of the mean difference when the variables are normally distributed is (Morgan and Rubin, 2012):

| r | p_a = 0.05 | p_a = 0.01 | p_a = 0.001 |
| --- | --- | --- | --- |
| 5 | 84.3% | 92.2% | 97.0% |
| 10 | 69.0% | 79.4% | 87.9% |
| 15 | 59.8% | 70.5% | 80.0% |
| 20 | 53.6% | 64.0% | 73.8% |
| 30 | 45.5% | 55.2% | 64.8% |

(The values are computed from the formula 100 · (1 − v_a). r is the degrees of freedom of the criterion; if the variables are linearly independent and not constant within strata, r = K.) For example, with r = 15, moving from 0.05 to 0.01 multiplies the number of draws by 5 and brings an additional reduction of about 11 points; moving from 0.01 to 0.001 multiplies the number of draws by 10 and brings about 9.5 points. The table also shows that, as r grows, the same p_a gives less balance on each variable (Morgan and Rubin, 2012).

> **Recommendation — to be reviewed:** Because of this trade-off between K and balance, leaving out of the criterion variables that are not expected to predict the outcome, and merging rare categories, increases the balance on the variables that do predict the outcome. Removing a variable that predicts the outcome from the criterion, on the other hand, loses the R² gain it provides (because the variance reduction in the effect estimate is 100 · (1 − v_a) · R²; Morgan and Rubin, 2012). Which variables predict the outcome should be decided before the assignment, based on earlier studies or theory.

At the assignment stage, time is usually not a problem: with 1,000 participants and 15 variables the assignment finishes in a few seconds. The real load is in the analysis: with p_a = 0.001 the analysis needs 10 million draws and can take a long time (there is a progress bar and a cancel button).

### 3.3 p_a cannot be changed in the analysis

p_a is part of the design: it determines the set of acceptable assignments. To be valid, the randomization test must draw from the same set as the p_a used in the assignment. This is why analysis mode reads p_a from the Parameters sheet and does not allow it to be changed. B is fixed too.

### 3.4 Why is the default 0.01?

> **Recommendation — to be reviewed:** 0.01 is the middle point that gives most of the gain in balance at a reasonable computational cost. According to Morgan and Rubin's (2012) variance reduction formula (the table in 3.2), 0.01 gives, for typical values of K, most of the reduction that 0.001 gives; 0.001 multiplies the assignment and analysis load by 10 for an additional reduction of about 5–10 points (10,000,000 instead of 1,000,000 draws for B = 10,000). Li, Ding and Rubin (2018) also study the gain of rerandomization asymptotically as a function of p_a and show that the additional gain decreases as p_a gets smaller. Recommendation: 0.05 if K is small (below about 10) or a long computation in the analysis is not acceptable; 0.001 in studies where the balance variables strongly predict the outcome and the analysis time is not a problem; 0.01 otherwise. In every case the choice is made before running and its rationale is written in the preregistration (see 5.2). The limits for K are not in the source; they are the author's recommendation.

---

## 4. Missing data methods

If there are missing values in the balance variables, the user chooses one of two methods for each assignment. The chosen method is written to the Parameters sheet and analysis mode reads it from there. This section concerns only missingness in variables measured **before the assignment** (demographic, baseline); participants whose outcome is missing during the experiment (dropouts) are the subject of analysis mode.

### 4.1 Mean + missing indicator (default)

- **Numeric column:** the mean of the column is written into the missing cell, and a separate "missing" indicator column (1 if missing, 0 otherwise) is added for the column.
- **Categorical column:** "Missing" becomes a separate category and is turned into a dummy column like the other categories. A category in the data written exactly as "Eksik" (the Turkish name) counts as the same category as the empty cells' "Missing" category; in v0.4.0 files a category written exactly as "Missing" does too. In files of v0.3.1 and earlier only the Turkish name is recognized, so that old assignments are reproduced unchanged.

**Consequence for the sample.** No one is left out; all participants are assigned. The indicator columns enter the balance criterion, that is, K grows; but in return the missingness pattern is also balanced between the groups: for example, the people whose income is missing are spread over the two groups in similar shares.

**Consequence for generalizability.** The experimental sample is the whole initial list; the results can be generalized to this list. Mean imputation is only a computational device for balancing the assignment; it should not be reported as an estimate of the participant's true value.

**Why is it valid?** Rerandomization remains valid with any balance criterion built on variables measured before the assignment and fixed before running; as long as the analysis takes the same criterion into account (see 2.11), inference is correct (Morgan and Rubin, 2012). How missing values are coded is part of the criterion: it affects not validity but only how much balance is gained. At the analysis stage, too, mean imputation and the missing indicator for missing baseline variables in randomized experiments are recommended, unlike in observational studies, as methods that do not bias the effect estimate (White and Thompson, 2005; Groenwold et al., 2012).

### 4.2 Excluding rows with missing values

A participant with a missing value in any of the balance variables is not assigned and is marked "Not assigned". The assignment is made among the people with complete data.

**Consequence for the sample.** The number of people entering the experiment decreases. If the missingness is spread over several variables, the loss can be larger than expected: 5% missingness in each of 10 variables means a loss of up to about 40% (1 − 0.95¹⁰ ≈ 0.40 if the missingness is independent). The treatment and control sizes must fit into the remaining number of people.

**Consequence for generalizability.** The group comparison remains valid thanks to random assignment (the exclusion is made before the assignment, independently of the group), but the results can be generalized only to **people with complete data**. If missingness is related to the participants' characteristics (for example, if those who did not report their income come from a particular group), the experimental sample differs systematically from the target list.

### 4.3 Which one when?

> **Recommendation — to be reviewed:** The default method (mean + missing indicator) suits most studies, because it leaves no one out and is among the simple methods recommended for missingness in baseline variables in randomized experiments (White and Thompson, 2005; Groenwold et al., 2012). Exclusion should be considered only in the following cases: (a) the missing variable is part of the eligibility criteria (for example, a person whose age is unknown cannot enter the study anyway under the eligibility criteria); or (b) missingness is very small (a few people) and growing K with indicator columns is not wanted. In both cases the number and characteristics of the people left out should be reported. Which method to use is chosen after the missingness pattern in the data has been seen but before the assignment is run, and it is written in the preregistration; the method is not changed and the assignment rerun after the assignment has been seen (see Section 5). "A few people" as a limit is not in the source; it is the author's recommendation.

---

## 5. The "run once per study" rule

### 5.1 The rule and its rationale

**For each study the assignment is run once and the resulting assignment is used.** Rerunning an assignment you do not like with a new seed or with a small change in the settings is forbidden.

The rationale is as follows. The validity of rerandomization rests on the acceptance criterion being fixed before running (Morgan and Rubin, 2012). If the researcher looks at the assignment, says "this didn't work" and runs it again, the acceptance criterion actually used is no longer M ≤ a but "M ≤ a **and** the researcher likes it". This has two consequences:

1. **Selection bias.** The researcher's preference may rest on what they know about the participants: for example, wanting certain people to be in the treatment group. This is exactly the bias random assignment tries to prevent; this is why it matters that the assignment cannot be predicted in advance and is protected from the researcher's influence (Schulz and Grimes, 2002).
2. **Invalid inference.** The randomization test assumes that the assignment was chosen only by the criterion M ≤ a. If an additional, unwritten criterion comes into play, the true distribution of assignments is unknown; the p-value and the confidence interval in analysis mode are no longer correct.

Seeing a variable flagged with |SMD| ≥ 0.1 in the balance report is not a reason to rerun either: the SMD is not an acceptance criterion. If tighter balance is wanted on a variable, this should be considered before running.

> **Recommendation — to be reviewed:** If tighter balance is wanted on a particular variable, that variable (if categorical) can be made a stratum before running, or a smaller p_a can be chosen. Stratification guarantees balance on the stratification variable exactly (see 2.6); a smaller p_a increases the balance on all variables (see 3.2). This decision is also written in the preregistration (see 5.2). Source to be added.

### 5.2 Fix the settings before running

Before running, fix the following in writing: the input file, the type of each column (number or categories), whether it is balanced and whether it is a stratum, the ID column, the group sizes, p_a, the missing data method and the merges of rare categories. Equiset allows the settings to be saved as a JSON template; this template can be kept as the record of the fixed settings.

> **Recommendation — to be reviewed:** The settings and the JSON template should be placed in a preregistration platform (for example OSF) or in a dated internal record before the assignment is run. Preregistration is the established way of documenting that analysis and design decisions were made before the data were seen (Nosek, Ebersole, DeHaven and Mellor, 2018). The seed need not be written in the preregistration; an automatically generated seed is recorded on the Parameters sheet.

### 5.3 The record on the Parameters sheet

The seed and the run time of each run are written to the Parameters sheet; the chosen p_a and the missing data method are there too. This makes it possible to check later which assignment was produced when and with which settings. A copy of the original result file should be kept unchanged (for analysis mode, the outcome column is added to another copy).

### 5.4 When a mistake is made

A genuine mistake is a problem that can be identified without looking at the content of the assignment: the wrong file or sheet was chosen, a column's type was set wrongly, the group sizes were entered wrongly, people who do not meet the eligibility criteria were left in the list. "The mean age in one group came out too high" is not a mistake.

> **Recommendation — to be reviewed:** (1) If a genuine mistake is noticed, the mistake is corrected and the assignment is run once more with the corrected settings; the result of the second run is used. No setting other than the correction is changed. (2) If the assignment was accidentally run twice with the same settings (for example, the window was closed before the result was saved), the result of the first run is used if it is available; otherwise it is reproduced with the same seed (the same file, settings, seed and version give the same assignment). If the seed of the first run is not known, the result of the second run is used and the situation is reported. (3) In every case the result files of all runs are kept without deleting them, and the article or report states clearly how many runs were made, why, their dates and their seeds. This rests on the principle of reporting the randomization method and deviations from the plan in detail in the reporting of randomized trials (Schulz, Altman and Moher, 2010). (4) No reassignment is made after the participants have been told their groups or after the intervention has started; if the mistake is noticed after this point, the assignment is kept as it is and the mistake is reported. These four steps do not appear in the source in this form; they are recommendations the author derived from the CONSORT principles.

---

## 6. The result file and the Parameters sheet

Each run produces a single Excel file with five sheets: **Assignment**, **Balance report**, **Parameters**, **APA Tablo** and **APA Table**. Excel is enough to open and check the file; there is no need to load it back into Equiset. The same input, the same settings, the same seed, the same α and the same Equiset version give the same file every time.

The file is written in the language of the interface at the moment you download it: in the English interface the sheets are named Assignment, Balance report and Parameters, and in the Turkish interface Atama, Denge raporu and Parametreler. The two APA sheets keep their names in both languages. The assignment is the same in both languages.

**The file name.** The name of the downloaded file has the form `equiset-result-<file name>-<date>.xlsx` (Turkish interface: `equiset-sonuc-<file name>-<date>.xlsx`): `<file name>` is the name of the input file without its extension and cleaned of characters that cannot be used in file names, `<date>` is the day the groups were created (local time, YYYY-MM-DD). If a significance level (α) other than 0.05 was chosen for the APA table, α is added to the end of the name, with a point as the decimal separator: for α 0.01, `equiset-result-<file name>-<date>-alpha-0.01.xlsx`, for α 0.001, `equiset-result-<file name>-<date>-alpha-0.001.xlsx`. For α 0.05 there is no suffix. This way, files of the same run downloaded with different α can be told apart by their names. A file downloaded with a suffixed name can also be loaded as settings from a previous study; its α is read from the Parameters sheet, not from the name. The name of the template (`equiset-settings-<file name>.json`) does not change with α.

> **Important:** Do not open the result file in Excel and save it. Excel rewrites the file; it can change critical values stored as text (seed, a, M, digests) and the formatting of the sheets. Archive an unchanged copy of the original file; use a separate copy for inspecting and editing. **The Parameters sheet is the audit record of the run**; it must stay as it is in the archived file.

### 6.1 Assignment sheet

The Assignment sheet is the sheet of your input file: all columns in their original order and every participant row in its original order (except empty rows). Four columns are added on the right:

| Column | Meaning |
| --- | --- |
| **Row number** | The participant's Excel row number in the input file. |
| **Group** | The label of the assigned group (by default the treatment and control labels you wrote in the settings) or **Not assigned**. |
| **Stratum** | The label of the stratum the participant was assigned in. "All participants" if stratification was not used or came down to a single stratum; empty for people not assigned because of missing data (people "Left out at random" keep their stratum label). |
| **Reason not assigned** | For people not assigned, the reason; empty for people assigned (see below). |

If these names clash with a header in your input file, "(assignment)" is added to the name of the added column (for example "Group (assignment)"; if that is taken too, "Group (assignment 2)"). In a Turkish file the names are Satır no, Grup, Tabaka and Atanmama nedeni, and the suffix is "(atama)". The actual names are written on the Parameters sheet.

**Reasons for not being assigned**

- **Missing data:** while the missing data method is "rows with missing values excluded", a person whose value is missing in a balanced column (missing values in columns that are not balanced do not leave anyone out). This person joins no group; the Group column says "Not assigned".
- **Left out at random:** a person who was eligible but was left out at random because the total of the group sizes is smaller than the number of eligible people (n_T + n_C < number of eligible people).

**Cells are written back as they are.** Text stays text (values such as "012" or "3,5" are not turned into numbers), numbers are written as numbers, logical values as logical values and dates as dates. The value written is the same as the value read; this way, when the Assignment sheet of the result file is read again with the same column settings, it gives the same encoding as the original input. In merged cells the copied value is written, in cells with formulas the last calculated value; error cells are written empty (both count as missing). Values that Excel cannot store as numbers (e.g. 1E+400) give an "invalid cell" warning and are written as text; because the original text cannot be obtained from the reader, the text has the form `inf`, `-inf` or `NaN`. Text starting with "=" stays text and does not turn into a formula.

### 6.2 Balance report sheet

The top of the sheet holds general rows: M (the imbalance criterion of the accepted assignment), the threshold a, the rank r of the criterion, the number of variable columns k, p_a, the number of draws and the group sizes n_T and n_C. M is the value computed during the assignment; the report does not recompute it. **p_a is nominal:** it rests on the χ² approximation, and with small or unequal groups the acceptance rate actually achieved can differ from it (see 2.4).

In the table below there is one row for each balance variable (and for each category of a categorical variable). The columns are: Variable, Category, Treatment, Control, SMD, |SMD| ≥ 0.1, p-value, Test and Missing (T/C).

- **Treatment and Control:** for numeric variables "mean (standard deviation)"; for categorical variables the share of each category. Only observed values are used; values filled in with the mean do not appear in the report. Missing data are shown in the "Missing (T/C)" column as treatment/control counts. If the missing data method is mean and missing indicator, there is also, for each numeric column with missing values, a binary variable row named "Missing: <column>"; in categorical columns missing values already appear as a category named "Missing".
- **SMD (primary balance measure):** the standardized mean difference between the two groups, (mean_T − mean_C) / √((s_T² + s_C²)/2). For categorical variables the same difference is applied to the shares of each category. Rows with |SMD| ≥ 0.1 are marked with ✓; this mark is information only, not an acceptance criterion, and cannot be a reason to rerun (see 5.1).
- **p-value (secondary, descriptive):** one test is applied per variable, and the p-value is shown only on the row of the first category. The test is chosen as follows: Welch t for a numeric variable; Pearson chi-square without Yates correction for a categorical variable; if there are cells with an expected frequency below 5, the two-sided Fisher exact test for a 2 × 2 table; for larger tables, a permutation test that keeps the margins fixed (10,000 permutations; p = (1 + b) / (1 + 10,000); b is the number of permutations whose chi-square statistic is not smaller than the observed one). The Test column says which one was used. In undefined cases (for example zero variance in both groups, or when only one of the categories is filled) the SMD or the p-value is shown as "—". Categories whose total over the two groups is zero do not enter the test.

> **A warning about p-values.** Because rerandomization selects balanced assignments, the p-values in the balance report tend to be large, and they do not take stratification into account; look at the SMD for balance, the p-values are descriptive. Also, p > 0.05 is not evidence that the groups are equal (Altman and Bland, 1995); and a small p-value is not a reason to repeat the run (see 5.1).

### 6.3 Parameters sheet

The Parameters sheet contains everything needed to audit and reproduce the assignment. It has three columns: **Key** (machine name, fixed ASCII), **Setting** (description in the file's language) and **Value**. In the key/value rows every value is a text cell (columns such as index, n_s, m_s, n_t, n_c and target in the subtables are number cells); this is deliberate: Excel truncates numbers longer than 15 digits and turns very large integers (the seed) into numbers and corrupts them, whereas a text cell keeps the value as it is. Empty values are shown as "-".

The main rows are:

- **Version and input:** format version, Equiset version, creation time (UTC; it comes from the settings, not from the tool's clock), the name of the input file, its sheet, header row and SHA-256 digest, and also per-column and total data digests computed from the parsed values of the columns used. By comparing the digest of the input file with that of your own copy, you can verify that the same file was used.
- **Criterion and assignment:** seed, p_a (nominal), a and M (with 17 significant digits, for example in the form 1.2345678901234567e0, with a point as the decimal separator), k, r, the effective k and r for balance, constant columns, missing data method, n_T, n_C, the total and eligible number of participants, the group labels, the number of draws.
- **Stratification status:** one of three states is written: *not requested* (no stratification column was chosen), *requested but could not be applied* (a stratification column was chosen, but stratification was not applied because only one stratum was left after the strata were merged) and *active*. The sizes and quotas of the strata and the merged small strata are written in the table.
- **Column names of the Assignment sheet:** the actual names used for Row number, Group, Stratum and Reason not assigned (with a suffix if there was a clash).
- **Column settings:** in the configuration JSON at the end of the sheet there are four separate fields for each column: its type (`tur`: `sayi` number, `secenek` categories or `kullanilamaz` unusable), whether it is balanced (`dengelensin`), whether each of its categories is distributed proportionally between the groups, that is, whether it is a stratum (`esit_dagit`; can only be on for a balanced column with categories), and whether a column that is not balanced is shown in the APA table (`apa_goster`; always `true` for a balanced column and for the ID). The column identifying participants is also written in the `kimlik_sutunu` field; this column is not balanced and does not enter the APA table. The significance level of the APA table is in the `alfa` field.
- **Variables:** for each balanced column, its place in the criterion (`rol`: `numeric`, `categorical`, `stratum`; derived from the fields above), its decimal separator, the order of its categories, the reference category, the mean used for filling in, and the merges of rare categories.
- **Warnings:** all warnings produced during the run, with their codes. The warnings produced while the file was read come first (invalid cell, duplicate header, merged cell and so on), followed by the encoding and assignment warnings. The reading warnings of the columns used (the ID column, the balanced columns and the columns that are not balanced but enter the APA table) are written in full; the reading warnings of the other columns are summarized in a single row (`KULLANILMAYAN_SUTUN_UYARILARI`: how many warnings, how many columns). Rationale: the result file is the audit record of the assignment; a cell misread in a column that is used can affect the assignment, and its trace must stay in the file.
- **Configuration (JSON):** at the end of the sheet, the machine record that contains all information needed for reproduction. If necessary it is split into ordered parts so as not to exceed Excel's cell limit; the parts are joined by appending them in order. This is the record that analysis mode (v0.5.0) reads.

**Shortened cells.** Very long cells shown for reading (for example a list containing many warnings) are cut after 30,000 UTF-16 units (approximately characters) and end with "… (shortened; full value in the configuration JSON)". The full, uncut value is always in the JSON record.

**A note on p_a.** On the Parameters and Balance report sheets p_a is called "nominal": the acceptance threshold is derived from the χ² approximation, and the approximation may not hold exactly with small or unequal groups, or with 0/1 columns that contain only a few 1s (see 2.4).

### 6.4 The version needed for reproduction

To reproduce an old assignment you need the `equiset-v<version>.html` file that produced it (see 2.9). The version that produced the assignment is written on the Parameters sheet of the result file. The HTML file of every version is kept on the Releases page on GitHub, under that version.

### 6.5 Verifying with SHA-256

Each version is published together with the SHA-256 digest of its HTML file. You can check that your copy has not changed by computing its digest and comparing it with the published one: on Windows, type `certutil -hashfile equiset-v0.4.0.html SHA256` in the Command Prompt; on macOS, type `shasum -a 256 equiset-v0.4.0.html` in Terminal. The value shown must be the same as the published digest (older versions of Windows may print it in capital letters with spaces in between; ignore these when comparing). With the same command you can also compute the digest of your input file and compare it with the value on the Parameters sheet.

### 6.6 APA table

After the Parameters sheet the result file contains two more sheets: **APA Tablo** (Turkish, decimal comma) and **APA Table** (English, decimal point). Both are balance tables in APA 7 style: only three horizontal rules, the symbols *M*, *SD*, *n*, *N*, *t* and *p* in italics. The same table also appears on screen in the “Detailed balance report” section of the Result screen.

- **Columns that enter the table:** all number and category columns except the ID column, including those that are not balanced. Those that are not balanced are marked with a footnote; they do not appear on the Balance report sheet or in the balance chart. Date columns, and columns that are not read as numbers and have more than 20 different values, enter the table only when they are balanced; when they are not balanced their type is “unusable”. Empty columns, columns with the same value for everyone, and number columns whose decimal separator could not be determined and that are not balanced never enter the table.
- **The “Show in APA table” box:** it is on every number and category row that is not balanced (off) on the Variables screen. A column whose box is cleared does not enter the table, the data digests on the Parameters sheet or the reading warnings written in full; it does not affect the assignment. Balanced variables are always in the table, the column identifying participants never. Columns that look like ID numbers (all filled cells are whole numbers without decimals, all different from each other and each at least 9 digits long, leading zeros included: national ID number, phone number, long student number) start turned off and their boxes come cleared; the row gives the reason. The rule is cautious: real amounts with 5–6 digits, such as income, are not caught. In the same way, if in a column whose suggested type is categories all filled cells are different, that is, each category belongs to only one person (full name, e-mail, phone written as "+90 …"), the column is again treated as ID-like: it starts turned off, its box comes cleared and the row gives the reason; this way participants' names do not appear row by row in a table meant for publication. This second rule needs at least two filled cells; a column with a single filled cell, or a column made of a single value and empty cells, is not affected. In a small list a real characteristic can also have all values different (for example three people, three different branches); that column also starts turned off and hidden in the table, because a column whose every category belongs to one person produces meaningless one-person rows in the table and makes the person identifiable. The user can turn it on if they wish. Turning the column on or ticking the box overrides the suggestion. The choice is written to the template and to the Parameters sheet (`apa_goster`); a template or result file opens with the choice it saved. In old files without this field, columns are shown.
- **Significance level (α) and the Decision column:** α is chosen above the table on the Result screen: 0.05 (default), 0.01 or 0.001. The Decision column compares the unrounded *p* value with α. α changes only the APA tables; the assignment, M, a, the Balance report and the chart stay the same. The downloaded Excel file is written with the chosen α, and α goes into the JSON record on the Parameters sheet and into the template.
- **Language choice:** on screen one of “Turkish, comma”, “Turkish, point” and “English” is chosen. The table opens in the language of the interface (“English” in the English interface, “Turkish, comma” in the Turkish interface); if you have not chosen a format yourself, it follows the interface when the language changes. The choice affects only the screen and copying; it does not change the two sheets in the Excel file.
- **Group names in the APA sheets:** if the group names are the default pair (Treatment/Control or the Turkish Deney/Kontrol), each APA sheet uses its own language's pair regardless of the file's language: Deney/Kontrol in “APA Tablo”, Treatment/Control in “APA Table”, in the title, the column headers and the note. Names you gave yourself stay as they are on both sheets. The preview on screen and “Copy table” follow the same rule.
- **Copy table:** the button puts the table on the clipboard with its formatting; when pasted into Word, italics and rules are kept. If the browser does not allow writing to the clipboard, a fallback runs: the table is selected and copied with the browser's copy command; if that fails too, the table is left selected and can be copied with Ctrl+C / Cmd+C.
- **Writing *p*:** three decimals are written (a *p* that would look equal to α after rounding is written with up to six decimals until it differs from α, so that it does not contradict the Decision; if it still looks equal with six decimals and *p* is smaller than α, an inequality is written, e.g. "< .05"); below 1 the leading zero is not written (e.g. ".049", ".735"). Values below .001 are written "< .001", and a value that rounds to 1 at three decimals is written "1.000" (in the Turkish comma format ",049", "< ,001", "1,000"). ".000" is never written; an undefined value becomes "—".
- **Writing the SMD:** three decimals (e.g. "0.049", "−0.074"); the same text appears in the APA table and in the detailed table on the Result screen; the Difference column of the chart writes the same text without a sign (see 6.7). *t*, χ², *M* and *SD* are written with two decimals, percentages with one.
- **The note:** below the table it explains the abbreviations and tests. The sentence "SMD > 0 indicates higher values in the {treatment} group" says that the SMD is computed everywhere as treatment minus control and its sign is not flipped. If stratification is active, a stratum footnote is added as well: "These variables were used for stratification; within each stratum, participants were allocated in proportion to group sizes (allowing a difference of at most one participant due to rounding)."

### 6.7 Reading the balance chart

The chart in the detailed balance report is designed to be read on its own.

- **Title sentence:** the sentence above the chart is the same as the verdict on the Result card (e.g. the groups are balanced, or there is a small difference).
- **Middle line and dot:** the dot on each row shows the SMD. If the dot is close to the middle line, the groups are similar on that variable.
- **Shaded band:** the ±0.1 band on both sides of the middle line is the zone of negligible difference; dots inside the band mean a negligible difference.
- **Direction (mirrored chart):** the two halves of the chart are in the same direction as the treatment and control columns next to it. Because the SMD is treatment minus control, positive values are drawn to the left and negative values to the right. The left half means "Higher in the {treatment} group", the right half "Higher in the {control} group". The axis labels have no sign (0.2 · 0.1 · 0 · 0.1 · 0.2). The Difference column next to the chart has no sign either: it gives the size of the difference (e.g. "0.170"), and the side the dot is on shows the direction. The signed SMD (e.g. "−0.170") stays in the APA table and in the detailed table.
- **Value columns:** on the right of the row, the Difference and the treatment and control values are written in the same order as in the APA table.
- **The ▲ mark:** shows a row with |SMD| ≥ 0.1. This mark is information only; it cannot be a reason to rerun (see 5.1). The ▲ mark is set according to the unrounded value; this is why a row without ▲ can show a difference of '0.100'.

---

## 7. Steps of use

The screens are described step by step in the user guide: [Equiset user guide](https://github.com/kubilayerislik/equiset/releases/tag/v0.4.0). The headings of the wizard steps:

1. **File**
2. **Variables** (“Which variables should be balanced?”)
3. **Groups** (group names and numbers of people; Advanced: balance strictness, people with missing information, seed)
4. **Creating**
5. **Result**

**The sample card on the File step.** Before a file is chosen, a small sample table headed “Your file should look like this” is shown. The card recalls three rules: headers in the first row, one person per row, one variable per column. The “Download the sample file” button downloads an `equiset-sample.xlsx` file with the same structure (in the Turkish interface `equiset-ornek.xlsx`; no network request is made, the file is inside the page). The data in the sample file are made up; it can be used to try out the tool.

Balance strictness: 0.05, 0.01 (default) or 0.001; this value is the acceptance threshold of the draw (p_a) and should not be confused with the p values in the table. The smaller the value, the more similar the groups, and the assignment may take longer. On screen the heading is written “Balance strictness (pₐ)”; the explanation below the options changes with the chosen value: for 0.05 “Looks for an assignment as balanced as the most balanced 5% of random assignments.”, for 0.01 “1%”, for 0.001 “0.1%”.

Names in the interface: p_a is chosen as “Balance strictness” (the options are written only as numbers: 0.05, 0.01, 0.001; 0.01 is preselected); the missing data method as “Include” (missing indicator, default) or “Exclude” (rows with missing values are left out) under “People with missing information”; the seed as “Seed”; stratification as “Distribute each category proportionally between the groups”; whether a column is balanced is set with the switch on the Variables step, its type (number or categories) with “change type”, and the ID column with “Column identifying participants”. Turning the switch off does not change the type of number and category columns; the column stays in the APA table with its type. Date columns, and columns that are not read as numbers and have more than 20 different values, count as categories only while they are on; when turned off their type becomes “unusable” again. Empty columns and columns with the same value for everyone cannot be turned on.

**Analysis mode** will come with v0.5.0.

**ISO 8601 date texts.** Cells stored in Excel as real dates count directly as dates. In some files a date cell is read as ISO 8601 text; of these texts, the core accepts only the following two forms as dates:

- `YYYY-MM-DD`, for example `2025-01-01` and `2024-02-29`.
- `YYYY-MM-DDTHH:MM:SS` and, with optional fractional seconds, `YYYY-MM-DDTHH:MM:SS.fff`, for example `2025-01-01T12:00:00` and `2025-01-01T12:00:00.5`. There is a letter `T` between the date and the time.

The year has four digits; month, day, hour, minute and second have two each; the separators must be `-`, `:` and `T`. If there is a space at the start or end of the text, the text does not count as a date. Days that do not exist in the calendar (`2025-02-30`, 29 February in a year that is not a leap year), invalid months such as `2025-13-01` and invalid times such as `25:00:00` are not accepted. Excel's non-existent day `1900-02-29` is not accepted either; the year 1900 does not count as a leap year.

Every ISO date text that does not follow these rules (a time without seconds such as `2025-01-01T12:00`, single-digit month and day such as `2025-1-1`, texts with a space at the start or end, texts with a time zone suffix such as `2025-01-01T12:00:00Z`) does not count as a date; it is treated as trimmed **text**. This reading applies only to cells read as ISO 8601 date text; spellings such as `01.01.2025` or `2025/01/01` in plain text cells already count as text, not as dates.

For **opening problems and workarounds**, see the “Frequently asked questions and troubleshooting” section of the user guide (Appendix A).

---

## 8. References

- Altman, D. G. and Bland, J. M. (1995). Absence of evidence is not evidence of absence. *BMJ*, 311, 485.
- Austin, P. C. (2009). Balance diagnostics for comparing the distribution of baseline covariates between treatment groups in propensity-score matched samples. *Statistics in Medicine*, 28(25), 3083–3107.
- Fisher, R. A. (1935). *The Design of Experiments*. Edinburgh: Oliver and Boyd.
- Groenwold, R. H. H., White, I. R., Donders, A. R. T., Carpenter, J. R., Altman, D. G. and Moons, K. G. M. (2012). Missing covariate data in clinical research: when and when not to use the missing-indicator method for analysis. *CMAJ*, 184(11), 1265–1269.
- Imbens, G. W. and Rubin, D. B. (2015). *Causal Inference for Statistics, Social, and Biomedical Sciences: An Introduction*. Cambridge: Cambridge University Press.
- Li, X., Ding, P. and Rubin, D. B. (2018). Asymptotic theory of rerandomization in treatment-control experiments. *Proceedings of the National Academy of Sciences*, 115(37), 9157–9162. https://arxiv.org/abs/1604.00698
- Mahalanobis, P. C. (1936). On the generalised distance in statistics. *Proceedings of the National Institute of Sciences of India*, 2(1), 49–55.
- Morgan, K. L. and Rubin, D. B. (2012). Rerandomization to improve covariate balance in experiments. *The Annals of Statistics*, 40(2), 1263–1282. https://arxiv.org/abs/1207.5625
- Nosek, B. A., Ebersole, C. R., DeHaven, A. C. and Mellor, D. T. (2018). The preregistration revolution. *Proceedings of the National Academy of Sciences*, 115(11), 2600–2606.
- Schulz, K. F., Altman, D. G. and Moher, D. (2010). CONSORT 2010 Statement: updated guidelines for reporting parallel group randomised trials. *BMJ*, 340, c332.
- Schulz, K. F. and Grimes, D. A. (2002). Allocation concealment in randomised trials: defending against deciphering. *The Lancet*, 359(9306), 614–618.
- Senn, S. (1994). Testing for baseline balance in clinical trials. *Statistics in Medicine*, 13(17), 1715–1726.
- White, I. R. and Thompson, S. G. (2005). Adjusting for partially missing baseline measurements in randomized trials. *Statistics in Medicine*, 24(7), 993–1007.
