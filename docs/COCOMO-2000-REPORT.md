# COCOMO II.2000 & COCOMO 81 Engineering Report — `yuy-ix` (`@YUY_IX`)

- **Repository:** https://github.com/cyberia-org/yuy-ix
- **Web Report (GitHub Pages):** https://cyberia-org.github.io/yuy-ix/cocomo.html
- **Reference:** [YouTube `@yuy_ix`](https://youtube.com/@yuy_ix)
- **Model:** COCOMO II.2000 Post-Architecture (Nominal, Classical Calibrated, AI-Tools Calibrated) & Basic COCOMO 81
- **Exchange Rate:** `85 INR = 1 USD` (loaded annual rate `$11,257.20/PM`, `152 hrs/PM`)
- **Excluded From SLOC:** `.git/`, `target/`, `pkg/`, `Cargo.lock`, `docs/COCOMO-2000-REPORT.md`, `web/cocomo.html`, binary assets (`web/assets/avatar.jpg`)

---

## 1. Source Lines of Code (SLOC) Breakdown

| Component / Language | Files | Total Lines | Blank | Comments | SLOC |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Web Frontend (`web/`) | 3 | 874 | 106 | 0 | **768** |
| Rust (`crates/*`) | 2 | 354 | 31 | 10 | **313** |
| Manifests, CI & Scripts | 5 | 90 | 10 | 0 | **80** |
| Markdown Docs (`README.md`) | 1 | 27 | 7 | 0 | **20** |
| Other Config (`.gitignore`, `LICENSE`) | 2 | 23 | 4 | 0 | **19** |
| **Code, Configs & Build Subtotal** | **10** | — | — | — | **1,161** |
| **All Tracked Text Total** | **13** | — | — | — | **1,200** |

---

## 2. COCOMO II.2000 & COCOMO 81 Estimates (USD & INR)

### A. Code, Configs & Build Only ($K = 1.161$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 1.161 | 2.81 | 426.7 | 3.70 | 0.76 | **$31,602** | **26,86,175** |
| Basic COCOMO 81 — Semi-Detached | 1.161 | 3.55 | 539.0 | 3.89 | 0.91 | **$39,918** | **33,92,991** |
| COCOMO II.2000 — Nominal | 1.161 | 3.46 | 526.6 | 5.45 | 0.64 | **$39,001** | **33,15,069** |
| COCOMO II.2000 — Classical Calibrated | 1.161 | 1.59 | 241.7 | 4.22 | 0.38 | **$17,901** | **15,21,582** |
| COCOMO II.2000 — AI-Tools Calibrated | 1.161 | 0.70 | 106.0 | 3.31 | 0.21 | **$7,853** | **6,67,546** |

### B. All Tracked Text ($K = 1.200$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 1.200 | 2.91 | 441.8 | 3.75 | 0.78 | **$32,718** | **27,80,999** |
| Basic COCOMO 81 — Semi-Detached | 1.200 | 3.68 | 559.3 | 3.94 | 0.93 | **$41,422** | **35,20,899** |
| COCOMO II.2000 — Nominal | 1.200 | 3.59 | 546.1 | 5.51 | 0.65 | **$40,444** | **34,37,734** |
| COCOMO II.2000 — Classical Calibrated | 1.200 | 1.64 | 250.0 | 4.27 | 0.39 | **$18,518** | **15,74,026** |
| COCOMO II.2000 — AI-Tools Calibrated | 1.200 | 0.72 | 109.5 | 3.34 | 0.22 | **$8,107** | **6,89,108** |

---

## 3. Executive Summary

| Key Metric | Code & Configs Only | All Tracked Text |
| :--- | ---: | ---: |
| **Codebase Size** | **1,161 SLOC** (`10` files) | **1,200 SLOC** (`13` files) |
| **COCOMO II.2000 — Nominal** | **3.46 PM** · 5.45 mo · **$39,001** (`33,15,069 INR`) | 3.59 PM · 5.51 mo · **$40,444** (`34,37,734 INR`) |
| **COCOMO II.2000 — Classical Calibrated** | **1.59 PM** · 4.22 mo · **$17,901** (`15,21,582 INR`) | 1.64 PM · 4.27 mo · **$18,518** (`15,74,026 INR`) |
| **COCOMO II.2000 — AI-Tools Calibrated** | **0.70 PM** · 3.31 mo · **$7,853** (`6,67,546 INR`) | 0.72 PM · 3.34 mo · **$8,107** (`6,89,108 INR`) |

---

## 4. Methodology & Calibration Equations

Post-Architecture equations (Boehm et al., 2000): `E = 2.94 · K^E_exp · EAF`, `T = 3.67 · E^F`, `P = E / T`, `Cost_USD = E · $11,257.20`, `Cost_INR = Cost_USD × 85`.

- **Nominal:** `ΣSF = 18.97`, `E_exp = 1.0997`, `F = 0.31794`, `EAF = 1.000000`
- **Classical Calibrated:** `ΣSF = 11.56`, `E_exp = 1.0256`, `F = 0.30312`, `EAF = 0.464095`
- **AI-Tools Calibrated:** `ΣSF = 5.22`, `E_exp = 0.9622`, `F = 0.29044`, `EAF = 0.205543` (`TOOL = Very High`)
