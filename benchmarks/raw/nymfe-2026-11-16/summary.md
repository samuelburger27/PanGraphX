# PanGraphX vs. vg / odgi — wall-clock time and peak memory

## phix

### GFA -> VG (warmup 3, runs 20)

| Command | Mean Wall Time [ms] | Change | Factor |
|:---|---:|---:|:---|
| `pangraphx` | 18.4 ± 5.2 |  |  |
| `vg` | 12.9 ± 3.1 | -30.1% | (1.4x faster) |

| Command | Median peak RSS [MiB] | Mean peak RSS [MiB] |
|:---|---:|---:|
| `pangraphx` | 20.3 | 20.2 ± 0.2 |
| `vg` | 24.8 | 24.8 ± 0.1 |

### VG -> GFA (warmup 3, runs 20)

| Command | Mean Wall Time [ms] | Change | Factor |
|:---|---:|---:|:---|
| `pangraphx` | 6.0 ± 0.4 |  |  |
| `vg` | 12.3 ± 2.5 | +105.6% | (2.1x slower) |

| Command | Median peak RSS [MiB] | Mean peak RSS [MiB] |
|:---|---:|---:|
| `pangraphx` | 4.3 | 4.3 ± 0.1 |
| `vg` | 24.7 | 24.7 ± 0.1 |

### GFA -> GBZ (warmup 3, runs 20)

| Command | Mean Wall Time [ms] | Change | Factor |
|:---|---:|---:|:---|
| `pangraphx` | 26.2 ± 3.0 |  |  |
| `vg` | 20.4 ± 5.8 | -21.9% |  |

| Command | Median peak RSS [MiB] | Mean peak RSS [MiB] |
|:---|---:|---:|
| `pangraphx` | 20.8 | 20.9 ± 0.2 |
| `vg` | 36.8 | 37.3 ± 1.1 |

### GBZ -> GFA (warmup 3, runs 20)

| Command | Mean Wall Time [ms] | Change | Factor |
|:---|---:|---:|:---|
| `pangraphx` | 3.4 ± 1.3 |  |  |
| `vg` | 20.9 ± 8.6 | +515.9% | (6.2x slower) |

| Command | Median peak RSS [MiB] | Mean peak RSS [MiB] |
|:---|---:|---:|
| `pangraphx` | 4.7 | 4.9 ± 0.5 |
| `vg` | 33.8 | 35.5 ± 2.4 |

### GFA -> OG (warmup 3, runs 20)

| Command | Mean Wall Time [ms] | Change | Factor |
|:---|---:|---:|:---|
| `pangraphx` | 21.0 ± 6.3 |  |  |
| `odgi` | 14.3 ± 1.5 | -32.0% | (1.5x faster) |

| Command | Median peak RSS [MiB] | Mean peak RSS [MiB] |
|:---|---:|---:|
| `pangraphx` | 20.3 | 20.3 ± 0.2 |
| `odgi` | 16.9 | 17.0 ± 0.2 |

### OG -> GFA (warmup 3, runs 20)

| Command | Mean Wall Time [ms] | Change | Factor |
|:---|---:|---:|:---|
| `pangraphx` | 5.0 ± 1.2 |  |  |
| `odgi` | 8.2 ± 3.1 | +64.4% | (1.6x slower) |

| Command | Median peak RSS [MiB] | Mean peak RSS [MiB] |
|:---|---:|---:|
| `pangraphx` | 4.4 | 4.4 ± 0.2 |
| `odgi` | 12.8 | 12.7 ± 0.1 |

## escherichia_phage_lambda

### GFA -> VG (warmup 3, runs 20)

| Command | Mean Wall Time [ms] | Change | Factor |
|:---|---:|---:|:---|
| `pangraphx` | 24.1 ± 6.0 |  |  |
| `vg` | 16.8 ± 4.3 | -30.2% | (1.4x faster) |

| Command | Median peak RSS [MiB] | Mean peak RSS [MiB] |
|:---|---:|---:|
| `pangraphx` | 20.8 | 20.8 ± 0.2 |
| `vg` | 27.5 | 27.5 ± 0.1 |

### VG -> GFA (warmup 3, runs 20)

| Command | Mean Wall Time [ms] | Change | Factor |
|:---|---:|---:|:---|
| `pangraphx` | 2.3 ± 0.2 |  |  |
| `vg` | 6.6 ± 1.3 | +186.7% | (2.9x slower) |

| Command | Median peak RSS [MiB] | Mean peak RSS [MiB] |
|:---|---:|---:|
| `pangraphx` | 4.9 | 4.9 ± 0.2 |
| `vg` | 25.1 | 25.1 ± 0.1 |

### GFA -> GBZ (warmup 3, runs 20)

| Command | Mean Wall Time [ms] | Change | Factor |
|:---|---:|---:|:---|
| `pangraphx` | 27.2 ± 7.2 |  |  |
| `vg` | 19.4 ± 5.2 | -28.7% |  |

| Command | Median peak RSS [MiB] | Mean peak RSS [MiB] |
|:---|---:|---:|
| `pangraphx` | 21.7 | 21.7 ± 0.2 |
| `vg` | 37.4 | 37.5 ± 0.6 |

### GBZ -> GFA (warmup 3, runs 20)

| Command | Mean Wall Time [ms] | Change | Factor |
|:---|---:|---:|:---|
| `pangraphx` | 2.4 ± 0.2 |  |  |
| `vg` | 23.9 ± 5.6 | +914.8% | (10.1x slower) |

| Command | Median peak RSS [MiB] | Mean peak RSS [MiB] |
|:---|---:|---:|
| `pangraphx` | 5.2 | 5.2 ± 0.1 |
| `vg` | 39.9 | 40.9 ± 3.2 |

### GFA -> OG (warmup 3, runs 20)

| Command | Mean Wall Time [ms] | Change | Factor |
|:---|---:|---:|:---|
| `pangraphx` | 27.1 ± 3.9 |  |  |
| `odgi` | 19.9 ± 2.1 | -26.8% |  |

| Command | Median peak RSS [MiB] | Mean peak RSS [MiB] |
|:---|---:|---:|
| `pangraphx` | 20.6 | 20.6 ± 0.2 |
| `odgi` | 16.9 | 17.0 ± 0.2 |

### OG -> GFA (warmup 3, runs 20)

| Command | Mean Wall Time [ms] | Change | Factor |
|:---|---:|---:|:---|
| `pangraphx` | 6.3 ± 1.9 |  |  |
| `odgi` | 12.6 ± 2.4 | +100.2% | (2.0x slower) |

| Command | Median peak RSS [MiB] | Mean peak RSS [MiB] |
|:---|---:|---:|
| `pangraphx` | 4.9 | 5.0 ± 0.1 |
| `odgi` | 12.8 | 12.8 ± 0.2 |

## mycoplasma_genitalium

### GFA -> VG (warmup 2, runs 10)

| Command | Mean Wall Time [ms] | Change | Factor |
|:---|---:|---:|:---|
| `pangraphx` | 34.4 ± 4.9 |  |  |
| `vg` | 74.9 ± 1.6 | +117.8% | (2.2x slower) |

| Command | Median peak RSS [MiB] | Mean peak RSS [MiB] |
|:---|---:|---:|
| `pangraphx` | 26.9 | 26.9 ± 0.2 |
| `vg` | 40.9 | 40.9 ± 0.1 |

### VG -> GFA (warmup 2, runs 10)

| Command | Mean Wall Time [ms] | Change | Factor |
|:---|---:|---:|:---|
| `pangraphx` | 24.8 ± 3.6 |  |  |
| `vg` | 28.1 ± 3.8 | +13.1% |  |

| Command | Median peak RSS [MiB] | Mean peak RSS [MiB] |
|:---|---:|---:|
| `pangraphx` | 10.9 | 10.8 ± 0.2 |
| `vg` | 29.6 | 29.8 ± 0.7 |

### GFA -> GBZ (warmup 2, runs 10)

| Command | Mean Wall Time [ms] | Change | Factor |
|:---|---:|---:|:---|
| `pangraphx` | 58.4 ± 10.5 |  |  |
| `vg` | 39.5 ± 5.8 | -32.4% | (1.5x faster) |

| Command | Median peak RSS [MiB] | Mean peak RSS [MiB] |
|:---|---:|---:|
| `pangraphx` | 31.2 | 31.3 ± 0.3 |
| `vg` | 50.8 | 51.1 ± 1.4 |

### GBZ -> GFA (warmup 2, runs 10)

| Command | Mean Wall Time [ms] | Change | Factor |
|:---|---:|---:|:---|
| `pangraphx` | 27.0 ± 5.5 |  |  |
| `vg` | 33.4 ± 8.1 | +23.7% |  |

| Command | Median peak RSS [MiB] | Mean peak RSS [MiB] |
|:---|---:|---:|
| `pangraphx` | 10.6 | 10.6 ± 0.2 |
| `vg` | 101.1 | 101.7 ± 1.4 |

### GFA -> OG (warmup 2, runs 10)

| Command | Mean Wall Time [ms] | Change | Factor |
|:---|---:|---:|:---|
| `pangraphx` | 30.4 ± 5.5 |  |  |
| `odgi` | 49.4 ± 10.9 | +62.8% | (1.6x slower) |

| Command | Median peak RSS [MiB] | Mean peak RSS [MiB] |
|:---|---:|---:|
| `pangraphx` | 25.9 | 25.9 ± 0.6 |
| `odgi` | 22.2 | 22.3 ± 0.3 |

### OG -> GFA (warmup 2, runs 10)

| Command | Mean Wall Time [ms] | Change | Factor |
|:---|---:|---:|:---|
| `pangraphx` | 17.7 ± 7.6 |  |  |
| `odgi` | 20.3 ± 3.8 | +14.4% |  |

| Command | Median peak RSS [MiB] | Mean peak RSS [MiB] |
|:---|---:|---:|
| `pangraphx` | 12.6 | 12.6 ± 0.2 |
| `odgi` | 17.4 | 17.4 ± 0.1 |

## merged

### GFA -> VG (warmup 2, runs 10)

| Command | Mean Wall Time [ms] | Change | Factor |
|:---|---:|---:|:---|
| `pangraphx` | 32.0 ± 10.1 |  |  |
| `vg` | 80.5 ± 3.1 | +151.7% | (2.5x slower) |

| Command | Median peak RSS [MiB] | Mean peak RSS [MiB] |
|:---|---:|---:|
| `pangraphx` | 27.2 | 27.2 ± 0.3 |
| `vg` | 43.0 | 43.0 ± 0.1 |

### VG -> GFA (warmup 2, runs 10)

| Command | Mean Wall Time [ms] | Change | Factor |
|:---|---:|---:|:---|
| `pangraphx` | 25.2 ± 1.7 |  |  |
| `vg` | 27.2 ± 2.3 | +7.7% |  |

| Command | Median peak RSS [MiB] | Mean peak RSS [MiB] |
|:---|---:|---:|
| `pangraphx` | 11.1 | 11.1 ± 0.2 |
| `vg` | 29.6 | 29.6 ± 0.1 |

### GFA -> GBZ (warmup 2, runs 10)

| Command | Mean Wall Time [ms] | Change | Factor |
|:---|---:|---:|:---|
| `pangraphx` | 55.6 ± 10.5 |  |  |
| `vg` | 47.9 ± 4.8 | -13.9% |  |

| Command | Median peak RSS [MiB] | Mean peak RSS [MiB] |
|:---|---:|---:|
| `pangraphx` | 31.4 | 31.5 ± 0.2 |
| `vg` | 62.1 | 62.4 ± 1.3 |

### GBZ -> GFA (warmup 2, runs 10)

| Command | Mean Wall Time [ms] | Change | Factor |
|:---|---:|---:|:---|
| `pangraphx` | 30.2 ± 3.9 |  |  |
| `vg` | 31.1 ± 5.5 | +2.9% |  |

| Command | Median peak RSS [MiB] | Mean peak RSS [MiB] |
|:---|---:|---:|
| `pangraphx` | 11.1 | 11.1 ± 0.2 |
| `vg` | 110.2 | 110.2 ± 1.1 |

### GFA -> OG (warmup 2, runs 10)

| Command | Mean Wall Time [ms] | Change | Factor |
|:---|---:|---:|:---|
| `pangraphx` | 40.3 ± 7.8 |  |  |
| `odgi` | 51.0 ± 5.9 | +26.4% |  |

| Command | Median peak RSS [MiB] | Mean peak RSS [MiB] |
|:---|---:|---:|
| `pangraphx` | 26.5 | 26.6 ± 0.7 |
| `odgi` | 26.5 | 26.7 ± 0.8 |

### OG -> GFA (warmup 2, runs 10)

| Command | Mean Wall Time [ms] | Change | Factor |
|:---|---:|---:|:---|
| `pangraphx` | 24.6 ± 4.6 |  |  |
| `odgi` | 17.9 ± 0.7 | -27.1% |  |

| Command | Median peak RSS [MiB] | Mean peak RSS [MiB] |
|:---|---:|---:|
| `pangraphx` | 13.1 | 13.1 ± 0.3 |
| `odgi` | 17.9 | 17.9 ± 0.1 |

## random_medium

### GFA -> VG (warmup 2, runs 10)

| Command | Mean Wall Time [ms] | Change | Factor |
|:---|---:|---:|:---|
| `pangraphx` | 124.6 ± 10.8 |  |  |
| `vg` | 1424.3 ± 25.5 | +1043.2% | (11.4x slower) |

| Command | Median peak RSS [MiB] | Mean peak RSS [MiB] |
|:---|---:|---:|
| `pangraphx` | 166.9 | 167.0 ± 2.1 |
| `vg` | 313.3 | 314.1 ± 2.0 |

### VG -> GFA (warmup 2, runs 10)

| Command | Mean Wall Time [ms] | Change | Factor |
|:---|---:|---:|:---|
| `pangraphx` | 126.8 ± 15.6 |  |  |
| `vg` | 303.3 ± 12.1 | +139.2% | (2.4x slower) |

| Command | Median peak RSS [MiB] | Mean peak RSS [MiB] |
|:---|---:|---:|
| `pangraphx` | 147.9 | 148.7 ± 2.0 |
| `vg` | 115.9 | 116.0 ± 0.5 |

### GFA -> GBZ (warmup 2, runs 10)

| Command | Mean Wall Time [ms] | Change | Factor |
|:---|---:|---:|:---|
| `pangraphx` | 741.2 ± 15.9 |  |  |
| `vg` | 757.1 ± 5.5 | +2.1% |  |

| Command | Median peak RSS [MiB] | Mean peak RSS [MiB] |
|:---|---:|---:|
| `pangraphx` | 263.5 | 266.0 ± 3.6 |
| `vg` | 421.9 | 421.7 ± 0.7 |

### GBZ -> GFA (warmup 2, runs 10)

| Command | Mean Wall Time [ms] | Change | Factor |
|:---|---:|---:|:---|
| `pangraphx` | 160.2 ± 11.0 |  |  |
| `vg` | 166.1 ± 8.3 | +3.7% |  |

| Command | Median peak RSS [MiB] | Mean peak RSS [MiB] |
|:---|---:|---:|
| `pangraphx` | 185.7 | 184.6 ± 3.0 |
| `vg` | 242.2 | 242.2 ± 1.0 |

### GFA -> OG (warmup 2, runs 10)

| Command | Mean Wall Time [ms] | Change | Factor |
|:---|---:|---:|:---|
| `pangraphx` | 121.8 ± 9.4 |  |  |
| `odgi` | 309.3 ± 4.9 | +153.8% | (2.5x slower) |

| Command | Median peak RSS [MiB] | Mean peak RSS [MiB] |
|:---|---:|---:|
| `pangraphx` | 150.9 | 152.3 ± 2.7 |
| `odgi` | 151.6 | 151.7 ± 6.3 |

### OG -> GFA (warmup 2, runs 10)

| Command | Mean Wall Time [ms] | Change | Factor |
|:---|---:|---:|:---|
| `pangraphx` | 123.0 ± 15.8 |  |  |
| `odgi` | 136.3 ± 2.1 | +10.8% |  |

| Command | Median peak RSS [MiB] | Mean peak RSS [MiB] |
|:---|---:|---:|
| `pangraphx` | 129.7 | 127.5 ± 4.5 |
| `odgi` | 81.3 | 80.8 ± 0.9 |

## ecoli50

### GFA -> VG (warmup 0, runs 3)

| Command | Mean Wall Time [s] | Change | Factor |
|:---|---:|---:|:---|
| `pangraphx` | 1.261 ± 0.037 |  |  |
| `vg` | 128.750 ± 4.630 | +10109.3% | (102.1x slower) |

| Command | Median peak RSS [MiB] | Mean peak RSS [MiB] |
|:---|---:|---:|
| `pangraphx` | 513.8 | 514.0 ± 0.6 |
| `vg` | 9778.3 | 9779.9 ± 14.0 |

### VG -> GFA (warmup 0, runs 10)

| Command | Mean Wall Time [s] | Change | Factor |
|:---|---:|---:|:---|
| `pangraphx` | 1.226 ± 0.042 |  |  |
| `vg` | 23.726 ± 0.378 | +1835.8% | (19.4x slower) |

| Command | Median peak RSS [MiB] | Mean peak RSS [MiB] |
|:---|---:|---:|
| `pangraphx` | 1144.5 | 1143.4 ± 9.8 |
| `vg` | 2475.2 | 2475.0 ± 1.1 |

### GFA -> GBZ (warmup 0, runs 10)

| Command | Mean Wall Time [s] | Change | Factor |
|:---|---:|---:|:---|
| `pangraphx` | 16.650 ± 0.453 |  |  |
| `vg` | 24.154 ± 0.402 | +45.1% | (1.5x slower) |

| Command | Median peak RSS [MiB] | Mean peak RSS [MiB] |
|:---|---:|---:|
| `pangraphx` | 1310.8 | 1311.3 ± 13.4 |
| `vg` | 1665.5 | 1664.8 ± 1.7 |

### GBZ -> GFA (warmup 0, runs 10)

| Command | Mean Wall Time [ms] | Change | Factor |
|:---|---:|---:|:---|
| `pangraphx` | 694.1 ± 12.9 |  |  |
| `vg` | 708.8 ± 7.1 | +2.1% |  |

| Command | Median peak RSS [MiB] | Mean peak RSS [MiB] |
|:---|---:|---:|
| `pangraphx` | 724.9 | 724.6 ± 5.6 |
| `vg` | 655.6 | 654.8 ± 6.8 |

### GFA -> OG (warmup 0, runs 10)

| Command | Mean Wall Time [s] | Change | Factor |
|:---|---:|---:|:---|
| `pangraphx` | 1.050 ± 0.022 |  |  |
| `odgi` | 4.782 ± 0.062 | +355.5% | (4.6x slower) |

| Command | Median peak RSS [MiB] | Mean peak RSS [MiB] |
|:---|---:|---:|
| `pangraphx` | 736.2 | 736.6 ± 7.4 |
| `odgi` | 1184.1 | 1184.1 ± 17.3 |

### OG -> GFA (warmup 0, runs 10)

| Command | Mean Wall Time [ms] | Change | Factor |
|:---|---:|---:|:---|
| `pangraphx` | 808.9 ± 52.1 |  |  |
| `odgi` | 3478.6 ± 63.7 | +330.0% | (4.3x slower) |

| Command | Median peak RSS [MiB] | Mean peak RSS [MiB] |
|:---|---:|---:|
| `pangraphx` | 731.3 | 731.4 ± 0.5 |
| `odgi` | 643.5 | 643.9 ± 0.8 |

## chr22.hprc-v1.1-mc-grch38

### GFA -> VG (warmup 0, runs 3)

| Command | Mean Wall Time [s] | Change | Factor |
|:---|---:|---:|:---|
| `pangraphx` | 1.974 ± 0.111 |  |  |
| `vg` | 279.820 ± 8.229 | +14074.3% | (141.7x slower) |

| Command | Median peak RSS [MiB] | Mean peak RSS [MiB] |
|:---|---:|---:|
| `pangraphx` | 629.1 | 628.3 ± 4.0 |
| `vg` | 17589.5 | 17618.2 ± 59.9 |

### VG -> GFA (warmup 0, runs 10)

| Command | Mean Wall Time [s] | Change | Factor |
|:---|---:|---:|:---|
| `pangraphx` | 1.984 ± 0.083 |  |  |
| `vg` | 37.978 ± 0.395 | +1814.1% | (19.1x slower) |

| Command | Median peak RSS [MiB] | Mean peak RSS [MiB] |
|:---|---:|---:|
| `pangraphx` | 1527.0 | 1527.3 ± 6.9 |
| `vg` | 4257.9 | 4257.9 ± 0.1 |

### GFA -> GBZ (warmup 0, runs 10)

| Command | Mean Wall Time [s] | Change | Factor |
|:---|---:|---:|:---|
| `pangraphx` | 30.947 ± 0.978 |  |  |
| `vg` | 36.236 ± 0.245 | +17.1% |  |

| Command | Median peak RSS [MiB] | Mean peak RSS [MiB] |
|:---|---:|---:|
| `pangraphx` | 1355.8 | 1357.1 ± 6.0 |
| `vg` | 1846.8 | 1847.0 ± 1.2 |

### GBZ -> GFA (warmup 0, runs 10)

| Command | Mean Wall Time [s] | Change | Factor |
|:---|---:|---:|:---|
| `pangraphx` | 1.087 ± 0.024 |  |  |
| `vg` | 0.954 ± 0.010 | -12.3% |  |

| Command | Median peak RSS [MiB] | Mean peak RSS [MiB] |
|:---|---:|---:|
| `pangraphx` | 749.1 | 748.6 ± 4.7 |
| `vg` | 645.8 | 645.3 ± 11.4 |

### GFA -> OG (warmup 0, runs 10)

| Command | Mean Wall Time [s] | Change | Factor |
|:---|---:|---:|:---|
| `pangraphx` | 1.621 ± 0.043 |  |  |
| `odgi` | 7.154 ± 0.095 | +341.3% | (4.4x slower) |

| Command | Median peak RSS [MiB] | Mean peak RSS [MiB] |
|:---|---:|---:|
| `pangraphx` | 937.3 | 936.7 ± 3.3 |
| `odgi` | 1623.3 | 1621.9 ± 15.2 |

### OG -> GFA (warmup 0, runs 10)

| Command | Mean Wall Time [s] | Change | Factor |
|:---|---:|---:|:---|
| `pangraphx` | 1.160 ± 0.041 |  |  |
| `odgi` | 6.639 ± 0.162 | +472.3% | (5.7x slower) |

| Command | Median peak RSS [MiB] | Mean peak RSS [MiB] |
|:---|---:|---:|
| `pangraphx` | 1081.3 | 1081.3 ± 1.0 |
| `odgi` | 897.0 | 897.0 ± 0.2 |
