# Benchmark results: PanGraphX vs. vg and odgi

Conversion benchmarks of `compare_tools.sh` on `nymfe501`. The raw measurements
are in [`raw/nymfe-2026-11-16/`](raw/nymfe-2026-11-16/); see
[`README.md`](README.md) for how to run the benchmarks.

## Setup

| | |
|---|---|
| Run | 2026-11-16 15:45 +0100 |
| Host | `nymfe501.fi.muni.cz`, Linux 6.12 x86_64 |
| CPU | Intel Core i5-14500 (14 cores / 20 hardware threads), 31 GiB RAM |
| PanGraphX | `pangraphx-cli 0.1.0`, `dist` profile, commit `7558e11` (dirty), rustc 1.94.1, all threads (`RAYON_NUM_THREADS` unset) |
| vg | v1.73.0 "Ducky" (`VG_THREADS=20`) |
| odgi | v0.9.4-92-gfb43f081 (`ODGI_THREADS=20`, i.e. `-t 20`) |
| hyperfine | 2.0.0 |

Inputs below 1 MiB are run 20 times and larger inputs 10 times. The exception is
GFA → VG on inputs of 64 MiB and more, which is run 3 times because `vg convert`
is slow there.

## Datasets

| Dataset | GFA size | Nodes | Edges | Path steps |
|---|---:|---:|---:|---:|
| `phix` | 9.9 KB | 169 | 168 | 169 |
| `escherichia_phage_lambda` | 94 KB | 1,516 | 1,515 | 1,516 |
| `mycoplasma_genitalium` | 1.2 MB | 18,128 | 18,127 | 18,128 |
| `merged` (λ + *M. genitalium*) | 1.3 MB | 19,644 | 19,642 | 19,644 |
| `random_medium` (synthetic) | 59 MB | 50,000 | 234,280 | 0.50 M |
| `ecoli50` | 390 MB | 1,553,667 | 2,120,160 | 36.9 M |
| `chr22.hprc-v1.1-mc-grch38` | 659 MB | 1,279,333 | 1,780,739 | 67.8 M |

"Speedup" below is `other tool time / PanGraphX time`; values above 1 mean
PanGraphX is faster. Times are means, RSS is the median peak.

## Headline (large graphs: random_medium, ecoli50, chr22)

| Operation | random_medium | ecoli50 | chr22 |
|---|---:|---:|---:|
| GFA → VG | **11×** | **102×** | **142×** |
| VG → GFA | **2.4×** | **19×** | **19×** |
| GFA → GBZ | 1.0× (parity) | **1.45×** | **1.17×** |
| GBZ → GFA | 1.0× (parity) | 1.02× (parity) | 0.88× (vg) |
| GFA → OG | **2.5×** | **4.6×** | **4.4×** |
| OG → GFA | 1.1× | **4.3×** | **5.7×** |

## 1. PanGraphX vs. vg

### GFA → VG

| Dataset | PanGraphX | vg | Speedup | PanGraphX RSS | vg RSS |
|---|---:|---:|---:|---:|---:|
| phix | 18.4 ms | 12.9 ms | 0.70× | 20 MiB | 25 MiB |
| lambda | 24.1 ms | 16.8 ms | 0.70× | 21 MiB | 28 MiB |
| mycoplasma | 34.4 ms | 74.9 ms | 2.2× | 27 MiB | 41 MiB |
| merged | 32.0 ms | 80.5 ms | 2.5× | 27 MiB | 43 MiB |
| random_medium | 124.6 ms | 1.42 s | 11× | 167 MiB | 313 MiB |
| ecoli50 | 1.26 s | 128.75 s | 102× | 514 MiB | 9.5 GiB |
| chr22 | 1.97 s | 279.82 s | 142× | 629 MiB | 17.2 GiB |

### VG → GFA

| Dataset | PanGraphX | vg | Speedup | PanGraphX RSS | vg RSS |
|---|---:|---:|---:|---:|---:|
| phix | 6.0 ms | 12.3 ms | 2.1× | 4 MiB | 25 MiB |
| lambda | 2.3 ms | 6.6 ms | 2.9× | 5 MiB | 25 MiB |
| mycoplasma | 24.8 ms | 28.1 ms | 1.1× | 11 MiB | 30 MiB |
| merged | 25.2 ms | 27.2 ms | 1.1× | 11 MiB | 30 MiB |
| random_medium | 126.8 ms | 303.3 ms | 2.4× | 148 MiB | 116 MiB |
| ecoli50 | 1.23 s | 23.73 s | 19× | 1.1 GiB | 2.4 GiB |
| chr22 | 1.98 s | 37.98 s | 19× | 1.5 GiB | 4.2 GiB |

### GFA → GBZ

| Dataset | PanGraphX | vg | Speedup | PanGraphX RSS | vg RSS |
|---|---:|---:|---:|---:|---:|
| phix | 26.2 ms | 20.4 ms | 0.78× | 21 MiB | 37 MiB |
| lambda | 27.2 ms | 19.4 ms | 0.71× | 22 MiB | 37 MiB |
| mycoplasma | 58.4 ms | 39.5 ms | 0.68× | 31 MiB | 51 MiB |
| merged | 55.6 ms | 47.9 ms | 0.86× | 31 MiB | 62 MiB |
| random_medium | 741.2 ms | 757.1 ms | 1.02× | 264 MiB | 422 MiB |
| ecoli50 | 16.65 s | 24.15 s | 1.45× | 1.3 GiB | 1.6 GiB |
| chr22 | 30.95 s | 36.24 s | 1.17× | 1.3 GiB | 1.8 GiB |

### GBZ → GFA

| Dataset | PanGraphX | vg | Speedup | PanGraphX RSS | vg RSS |
|---|---:|---:|---:|---:|---:|
| phix | 3.4 ms | 20.9 ms | 6.2× | 5 MiB | 34 MiB |
| lambda | 2.4 ms | 23.9 ms | 10.0× | 5 MiB | 40 MiB |
| mycoplasma | 27.0 ms | 33.4 ms | 1.2× | 11 MiB | 101 MiB |
| merged | 30.2 ms | 31.1 ms | 1.03× | 11 MiB | 110 MiB |
| random_medium | 160.2 ms | 166.1 ms | 1.04× | 186 MiB | 242 MiB |
| ecoli50 | 694.1 ms | 708.8 ms | 1.02× | 725 MiB | 656 MiB |
| chr22 | 1.09 s | 0.95 s | 0.88× | 749 MiB | 646 MiB |

## 2. PanGraphX vs. odgi

### GFA → OG

| Dataset | PanGraphX | odgi | Speedup | PanGraphX RSS | odgi RSS |
|---|---:|---:|---:|---:|---:|
| phix | 21.0 ms | 14.3 ms | 0.68× | 20 MiB | 17 MiB |
| lambda | 27.1 ms | 19.9 ms | 0.73× | 21 MiB | 17 MiB |
| mycoplasma | 30.4 ms | 49.4 ms | 1.6× | 26 MiB | 22 MiB |
| merged | 40.3 ms | 51.0 ms | 1.3× | 27 MiB | 27 MiB |
| random_medium | 121.8 ms | 309.3 ms | 2.5× | 151 MiB | 152 MiB |
| ecoli50 | 1.05 s | 4.78 s | 4.6× | 736 MiB | 1.2 GiB |
| chr22 | 1.62 s | 7.15 s | 4.4× | 937 MiB | 1.6 GiB |

### OG → GFA

| Dataset | PanGraphX | odgi | Speedup | PanGraphX RSS | odgi RSS |
|---|---:|---:|---:|---:|---:|
| phix | 5.0 ms | 8.2 ms | 1.6× | 4 MiB | 13 MiB |
| lambda | 6.3 ms | 12.6 ms | 2.0× | 5 MiB | 13 MiB |
| mycoplasma | 17.7 ms | 20.3 ms | 1.2× | 13 MiB | 17 MiB |
| merged | 24.6 ms | 17.9 ms | 0.73× | 13 MiB | 18 MiB |
| random_medium | 123.0 ms | 136.3 ms | 1.1× | 130 MiB | 81 MiB |
| ecoli50 | 808.9 ms | 3.48 s | 4.3× | 731 MiB | 644 MiB |
| chr22 | 1.16 s | 6.64 s | 5.7× | 1.1 GiB | 897 MiB |

## Observations

1. **GFA → VG** shows the largest gain: the speedup grows with the input, up to
   142× on chr22, where vg peaks at 17.2 GiB and PanGraphX at 0.6 GiB.
2. **VG → GFA and OG → GFA** are 19× and 4.3–5.7× faster on ecoli50 and chr22.
3. **GBZ → GFA** is level with vg on ecoli50 and 12 % slower on chr22, and uses
   10–16 % more memory on both.
4. **Memory** is also higher than the reference tool for OG → GFA (14–21 % on
   ecoli50 and chr22) and for both reverse directions on `random_medium`.
5. **Reading GFA has a fixed cost** of about 20 ms and 20 MiB, so vg and odgi
   win on the two smallest inputs.
6. **Small-input rows are noise-limited.** Standard deviations are 20–50 % of the
   mean below about 50 ms; differences under about 30 % there are ties.

## Raw data

[`raw/nymfe-2026-11-16/`](raw/nymfe-2026-11-16/) holds, per comparison, a
hyperfine Markdown export (`*.md`), a CSV (`*.csv`) with wall-clock and peak-RSS
columns, and the full JSON (`*.json`) with every run. `summary.md` concatenates
the Markdown exports with a memory table, and `env.txt` records the environment.
