# Java renderer comparison

Latency includes only PDFs passing per-conversion validation. Pairwise ratios also require both engines to pass fixture geometry, font, pagination and content checks across all configured forks. A dash marks unavailable or ineligible data. Positive reductions and gains favor VeloxPDF.

All configured warm groups completed.

## Single-worker warm results

| Fixture | Engine | Mean ms | P50 | P95 | P99 | PDF/s | Peak MiB | Steady MiB | CPU ms/attempt | Bytes | Failed / tried |
|---|---|---|---|---|---|---|---|---|---|---|---|
| invoice | VeloxPDF | 7.50 | 7.41 | 8.98 | 11.74 | 133.16 | 130.04 | 127.52 | 5.86 | 8,303.00 | 0/72 |
| complex | VeloxPDF | 22.20 | 21.00 | 30.23 | 37.41 | 45.02 | 145.61 | 138.15 | 13.89 | 24,266.00 | 0/72 |
| report10 | VeloxPDF | 19.14 | 18.50 | 25.10 | 26.37 | 52.20 | 152.37 | 150.23 | 12.80 | 18,294.00 | 0/72 |
| document100 | VeloxPDF | 147.01 | 146.45 | 175.78 | 189.11 | 6.80 | 217.19 | 193.36 | 89.84 | 112,455.00 | 0/72 |
| catalog | VeloxPDF | — | — | — | — | 0.00 | 209.16 | 199.68 | 14.76 | — | 72/72 |
| layout | VeloxPDF | 5.49 | 5.51 | 6.57 | 8.61 | 181.90 | 204.21 | 200.15 | 3.26 | 7,104.00 | 0/72 |
| languages | VeloxPDF | 10.02 | 9.68 | 13.09 | 15.64 | 99.70 | 244.38 | 225.89 | 9.33 | 18,802.00 | 0/72 |
| invoice | Playwright | 28.14 | 26.54 | 43.77 | 46.83 | 35.52 | 438.21 | 430.20 | 9.33 | 7,234.00 | 0/72 |
| complex | Playwright | 46.08 | 46.30 | 58.49 | 66.67 | 21.70 | 514.71 | 495.25 | 8.46 | 25,159.00 | 0/72 |
| report10 | Playwright | 39.27 | 38.10 | 49.65 | 61.68 | 25.45 | 681.47 | 646.34 | 1.30 | 17,499.00 | 0/72 |
| document100 | Playwright | 159.50 | 150.43 | 198.35 | 308.19 | 6.27 | 1,444.09 | 1,322.02 | 108.94 | 114,269.00 | 0/72 |
| catalog | Playwright | 38.85 | 38.35 | 43.06 | 48.57 | 25.73 | 1,386.34 | 1,363.77 | 1.09 | 21,466.00 | 0/72 |
| layout | Playwright | 20.27 | 19.99 | 23.66 | 25.11 | 49.31 | 1,391.91 | 1,384.66 | 5.64 | 5,970.00 | 0/72 |
| languages | Playwright | — | — | — | — | 0.00 | 1,438.25 | 1,398.57 | 20.18 | — | 72/72 |
| invoice | OpenHTMLtoPDF | 23.19 | 22.11 | 31.34 | 36.84 | 43.11 | 154.24 | 147.53 | 10.20 | 6,792.00 | 0/72 |
| complex | OpenHTMLtoPDF | 31.63 | 31.20 | 38.55 | 44.53 | 31.60 | 221.82 | 212.21 | 40.58 | 23,189.00 | 0/72 |
| report10 | OpenHTMLtoPDF | 56.29 | 53.97 | 70.39 | 99.82 | 17.76 | 291.05 | 267.12 | 52.73 | 17,164.00 | 0/72 |
| document100 | OpenHTMLtoPDF | 122.77 | 121.86 | 156.94 | 203.02 | 8.14 | 405.71 | 345.10 | 72.05 | 113,228.00 | 0/72 |
| catalog | OpenHTMLtoPDF | 29.26 | 28.86 | 37.11 | 48.43 | 34.16 | 356.20 | 330.05 | 17.58 | 21,322.00 | 0/72 |
| layout | OpenHTMLtoPDF | 8.19 | 8.01 | 10.46 | 11.36 | 121.95 | 361.40 | 337.59 | 7.16 | 5,460.00 | 0/72 |
| languages | OpenHTMLtoPDF | — | — | — | — | 0.00 | 433.96 | 423.66 | 21.27 | — | 72/72 |
| invoice | iText pdfHTML | 75.95 | 73.57 | 96.82 | 105.14 | 13.16 | 240.97 | 228.77 | 48.39 | 10,038.00 | 0/72 |
| complex | iText pdfHTML | 89.10 | 87.98 | 117.56 | 125.53 | 11.22 | 301.84 | 271.32 | 106.77 | 25,922.00 | 0/72 |
| report10 | iText pdfHTML | 120.01 | 121.05 | 152.45 | 171.70 | 8.33 | 373.54 | 300.64 | 135.20 | 18,206.00 | 0/72 |
| document100 | iText pdfHTML | 400.58 | 382.11 | 522.61 | 562.61 | 2.50 | 345.36 | 331.62 | 258.25 | 94,794.00 | 0/72 |
| catalog | iText pdfHTML | 61.86 | 60.13 | 77.02 | 98.53 | 16.16 | 344.88 | 325.85 | 36.89 | 25,117.00 | 0/72 |
| layout | iText pdfHTML | 70.62 | 69.17 | 94.01 | 103.46 | 14.16 | 392.13 | 358.21 | 85.50 | 8,750.00 | 0/72 |
| languages | iText pdfHTML | — | — | — | — | 0.00 | 386.15 | 354.83 | 61.85 | — | 72/72 |

## Cold invoice

| Engine | Median launch → first PDF (ms) | Validated / launched |
|---|---|---|
| VeloxPDF | 764.30 | 3/3 |
| Playwright | 11,843.95 | 3/3 |
| OpenHTMLtoPDF | 1,153.87 | 3/3 |
| iText pdfHTML | 1,347.24 | 3/3 |

## Concurrency

| Engine | Workers | PDF/s | P95 ms | Peak MiB | Failed / tried |
|---|---|---|---|---|---|
| VeloxPDF | 1 | 133.16 | 8.98 | 130.04 | 0/72 |
| VeloxPDF | 4 | 397.66 | 12.80 | 148.58 | 0/72 |
| VeloxPDF | 8 | 507.08 | 18.04 | 176.35 | 0/72 |
| VeloxPDF | 16 | 808.24 | 21.86 | 203.68 | 0/96 |
| Playwright | 1 | 35.52 | 43.77 | 438.21 | 0/72 |
| Playwright | 4 | 104.40 | 52.90 | 1,343.86 | 0/72 |
| Playwright | 8 | 90.02 | 139.45 | 2,561.14 | 0/72 |
| Playwright | 16 | 104.16 | 245.23 | 4,747.47 | 0/96 |
| OpenHTMLtoPDF | 1 | 43.11 | 31.34 | 154.24 | 0/72 |
| OpenHTMLtoPDF | 4 | 111.61 | 39.70 | 326.04 | 0/72 |
| OpenHTMLtoPDF | 8 | 158.98 | 63.25 | 393.07 | 0/72 |
| OpenHTMLtoPDF | 16 | 194.95 | 120.52 | 507.63 | 0/96 |
| iText pdfHTML | 1 | 13.16 | 96.82 | 240.97 | 0/72 |
| iText pdfHTML | 4 | 40.96 | 138.71 | 524.75 | 0/72 |
| iText pdfHTML | 8 | 41.35 | 252.29 | 902.81 | 0/72 |
| iText pdfHTML | 16 | 44.00 | 455.19 | 990.26 | 0/96 |

## Quality-qualified VeloxPDF comparisons

| Fixture | Workers | Competitor | P50 speedup × | Peak RAM reduction % | Throughput gain % |
|---|---|---|---|---|---|
| invoice | 1 | Playwright | 3.58 | 70.32 | 274.92 |
| invoice | 4 | Playwright | 3.84 | 88.94 | 280.89 |
| invoice | 8 | Playwright | 5.40 | 93.11 | 463.31 |
| invoice | 16 | Playwright | 7.89 | 95.71 | 675.98 |
| complex | 1 | Playwright | 2.21 | 71.71 | 107.51 |
| report10 | 1 | Playwright | 2.06 | 77.64 | 105.07 |
| document100 | 1 | Playwright | 1.03 | 84.96 | 8.50 |
| catalog | 1 | Playwright | — | — | — |
| layout | 1 | Playwright | 3.63 | 85.33 | 268.87 |
| languages | 1 | Playwright | — | — | — |
| invoice | 1 | OpenHTMLtoPDF | 2.98 | 15.69 | 208.89 |
| invoice | 4 | OpenHTMLtoPDF | 3.70 | 54.43 | 256.31 |
| invoice | 8 | OpenHTMLtoPDF | 2.27 | 55.14 | 218.96 |
| invoice | 16 | OpenHTMLtoPDF | 3.72 | 59.88 | 314.59 |
| complex | 1 | OpenHTMLtoPDF | 1.49 | 34.36 | 42.45 |
| report10 | 1 | OpenHTMLtoPDF | 2.92 | 47.65 | 193.91 |
| document100 | 1 | OpenHTMLtoPDF | 0.83 | 46.47 | -16.49 |
| catalog | 1 | OpenHTMLtoPDF | — | — | — |
| layout | 1 | OpenHTMLtoPDF | — | — | — |
| languages | 1 | OpenHTMLtoPDF | — | — | — |
| invoice | 1 | iText pdfHTML | 9.93 | 46.03 | 911.51 |
| invoice | 4 | iText pdfHTML | 10.04 | 71.69 | 870.84 |
| invoice | 8 | iText pdfHTML | 11.89 | 80.47 | 1,126.22 |
| invoice | 16 | iText pdfHTML | 21.02 | 79.43 | 1,737.06 |
| complex | 1 | iText pdfHTML | 4.19 | 51.76 | 301.17 |
| report10 | 1 | iText pdfHTML | 6.54 | 59.21 | 526.53 |
| document100 | 1 | iText pdfHTML | 2.61 | 37.11 | 172.48 |
| catalog | 1 | iText pdfHTML | — | — | — |
| layout | 1 | iText pdfHTML | — | — | — |
| languages | 1 | iText pdfHTML | — | — | — |

## Rendering compatibility

| Fixture | VeloxPDF | Playwright | OpenHTMLtoPDF | iText pdfHTML |
|---|---|---|---|---|
| invoice | Pass | Pass | Pass | Pass |
| complex | Pass | Pass | Pass | Pass |
| report10 | Pass | Pass | Pass | Pass |
| document100 | Pass | Pass | Pass | Pass |
| catalog | Latin face, image count, page text, pagination 11/3, timed validation | Pass | Pass | Pass |
| layout | Pass | Pass | flex columns, grid columns | flex columns |
| languages | Pass | Arabic face, timed validation | page text, timed validation | timed validation |

## Sustained invoice workload

| Engine | Fork | Attempts | Sec between batch ends | First → last working set (MiB) | Growth MiB | First → last P50 (ms) | Failed |
|---|---|---|---|---|---|---|---|
| VeloxPDF | 1 | 7032 | 59.91 | 226.46 → 217.28 | -9.18 | 6.07 → 6.11 | 0 |
| VeloxPDF | 2 | 7440 | 59.99 | 219.89 → 229.04 | 9.15 | 6.03 → 5.40 | 0 |
| VeloxPDF | 3 | 7008 | 59.94 | 223.38 → 229.95 | 6.56 | 6.29 → 5.95 | 0 |
| Playwright | 1 | 1812 | 59.78 | 1,412.87 → 1,435.19 | 22.32 | 28.19 → 32.61 | 0 |
| Playwright | 2 | 1980 | 59.81 | 1,395.95 → 1,401.24 | 5.29 | 27.15 → 28.67 | 0 |
| Playwright | 3 | 1632 | 60.27 | 1,414.10 → 1,473.48 | 59.38 | 28.47 → 41.49 | 0 |
| OpenHTMLtoPDF | 1 | 6336 | 59.84 | 399.56 → 406.72 | 7.16 | 7.44 → 6.24 | 0 |
| OpenHTMLtoPDF | 2 | 6636 | 59.82 | 349.93 → 378.34 | 28.41 | 7.21 → 6.28 | 0 |
| OpenHTMLtoPDF | 3 | 6456 | 59.88 | 365.48 → 370.42 | 4.94 | 7.02 → 6.34 | 0 |
| iText pdfHTML | 1 | 972 | 59.63 | 373.58 → 375.62 | 2.04 | 54.41 → 57.95 | 0 |
| iText pdfHTML | 2 | 948 | 59.43 | 358.80 → 380.96 | 22.16 | 65.49 → 56.02 | 0 |
| iText pdfHTML | 3 | 996 | 59.46 | 330.15 → 322.71 | -7.45 | 56.94 → 58.17 | 0 |

## JMH single-worker invoice cross-check

| Engine | Mean ms | P50 | P95 | P99 |
|---|---|---|---|---|
| VeloxPDF | 6.23 | 6.08 | 8.05 | 10.65 |
| Playwright | 27.78 | 26.18 | 38.38 | 61.75 |
| iText pdfHTML | 76.52 | 75.24 | 101.58 | 126.75 |
| OpenHTMLtoPDF | 8.74 | 8.52 | 11.54 | 13.23 |
