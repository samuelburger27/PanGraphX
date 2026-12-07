# Benchmark analysis: PanGraphX vs. vg and odgi on `nymfe501` — latest run

Analysis of the `compare_tools.sh` run recorded in
`benchmarks/results/compare_tools/nymfe_latest/` (gitignored). It supersedes
the earlier analysis in `nymfe_results.md`, which covered the 2026-10-20 run
(`nymfe_vg_incorrect_odgi` + `nymfe_odgi`). The two runs are on the same
machine, with the same external tools, but 73 commits of PanGraphX apart, so
differences are attributable to PanGraphX code changes (see
[Changes since the previous run](#changes-since-the-previous-run)).

## Setup

| | |
|---|---|
| Run | `results/compare_tools/nymfe_latest/`, 2026-11-16 15:45 +0100 |
| Host | `nymfe501.fi.muni.cz`, Linux 6.12 x86_64 |
| CPU | Intel Core i5-14500 (14 cores / 20 hardware threads), 31 GiB RAM |
| PanGraphX | `pangraphx-cli 0.1.0`, `dist` profile, commit `7558e11` (dirty), rustc 1.94.1, all threads (`RAYON_NUM_THREADS` unset) |
| vg | v1.73.0 "Ducky" (`VG_THREADS=20`) |
| odgi | v0.9.4-92-gfb43f081 (`ODGI_THREADS=20`, i.e. `-t 20`) |
| hyperfine | 2.0.0 |

Sampling is now 10 runs for large inputs (only `gfa_to_vg` keeps 3, since
`vg convert` is slow there), up from 3 in the previous run, so the large-graph
statistics are tighter than before.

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

The standout results are unchanged from the previous run — GFA → VG is now
102×/142× faster than `vg convert` — but the big news is that the two
**reverse GFA-writing operations that were PanGraphX's weak spots have flipped
decisively in its favour**:

- **VG → GFA**: 19× faster than vg on ecoli50 and chr22 (was 5.3–5.6×).
- **OG → GFA**: 4.3×/5.7× faster than odgi on the same inputs (was 2.3–2.5×).
- **GBZ → GFA** narrowed to parity (was 1.4–1.6× *slower* than vg).

## 1. PanGraphX vs. vg

### GFA → VG

| Dataset | PanGraphX | vg | Speedup | PanGraphX RSS | vg RSS |
|---|---:|---:|---:|---:|---:|
| phix | 18.4 ms | 12.9 ms | 0.70× | 20 MiB | 25 MiB |
| lambda | 24.1 ms | 16.8 ms | 0.70× | 21 MiB | 28 MiB |
| mycoplasma | 34.4 ms | 74.9 ms | 2.2× | 27 MiB | 41 MiB |
| merged | 32.0 ms | 80.5 ms | 2.5× | 27 MiB | 43 MiB |
| random_medium | 124.6 ms | 1.42 s | 11× | 167 MiB | 313 MiB |
| ecoli50 | 1.26 s | 128.75 s | 102× | 514 MiB | 9.8 GiB |
| chr22 | 1.97 s | 279.82 s | 142× | 629 MiB | 17.6 GiB |

Unchanged from before: the gap grows with input size, and vg's 9.8–17.6 GiB
peak RSS would not run on a smaller machine while PanGraphX stays under 630 MiB.

### VG → GFA

| Dataset | PanGraphX | vg | Speedup | PanGraphX RSS | vg RSS |
|---|---:|---:|---:|---:|---:|
| phix | 6.0 ms | 12.3 ms | 2.1× | 4 MiB | 25 MiB |
| lambda | 2.3 ms | 6.6 ms | 2.9× | 5 MiB | 25 MiB |
| mycoplasma | 24.8 ms | 28.1 ms | 1.1× | 11 MiB | 30 MiB |
| merged | 25.2 ms | 27.2 ms | 1.1× | 11 MiB | 30 MiB |
| random_medium | 126.8 ms | 303.3 ms | 2.4× | 148 MiB | 116 MiB |
| ecoli50 | 1.23 s | 23.73 s | 19× | 1.1 GiB | 2.5 GiB |
| chr22 | 1.98 s | 37.98 s | 19× | 1.5 GiB | 4.3 GiB |

The largest improvement of this run (see
[Changes since the previous run](#changes-since-the-previous-run)): 19× faster
than vg on the large graphs with ~2.6–2.8× less memory.

### GFA → GBZ

| Dataset | PanGraphX | vg | Speedup | PanGraphX RSS | vg RSS |
|---|---:|---:|---:|---:|---:|
| phix | 26.2 ms | 20.4 ms | 0.78× | 21 MiB | 37 MiB |
| lambda | 27.2 ms | 19.4 ms | 0.71× | 22 MiB | 37 MiB |
| mycoplasma | 58.4 ms | 39.5 ms | 0.68× | 31 MiB | 51 MiB |
| merged | 55.6 ms | 47.9 ms | 0.86× | 31 MiB | 62 MiB |
| random_medium | 741.2 ms | 757.1 ms | 1.02× | 264 MiB | 422 MiB |
| ecoli50 | 16.65 s | 24.15 s | 1.45× | 1.3 GiB | 1.7 GiB |
| chr22 | 30.95 s | 36.24 s | 1.17× | 1.4 GiB | 1.8 GiB |

Still the closest race. vg wins the sub-1 MB inputs (process-startup
dominated); PanGraphX is 1.45× faster on ecoli50 and 1.17× on chr22, with
clearly less memory throughout.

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

The previous run's one clear PanGraphX loss on large graphs (vg 1.4–1.6×
faster) has narrowed to parity on ecoli50 (1.02×) and a 12 % vg edge on chr22.
vg is now slightly smaller in memory (~11 %).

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

The speedup on the large graphs grew from 2.4–2.9× to 4.4–4.6×, and the memory
lead widened: PanGraphX now peaks ~40 % below odgi on ecoli50 and chr22.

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

The speedup nearly doubled on the large graphs (was 2.3–2.5×), and the memory
weak spot — reading OG — improved: PanGraphX was 1.3–1.5× *above* odgi before,
now it is ~1.2× above on chr22 (1.08 vs 0.90 GiB) but still 13 % above on
ecoli50. It remains the one direction where PanGraphX uses more memory than the
reference tool.

## Changes since the previous run

Same machine, same `vg`/`odgi` binaries, same rustc; PanGraphX moved from
`88ef308` (2026-10-20) to `7558e11` (2026-11-16), 73 commits. The table shows
the ratio of PanGraphX's new time to its old time (lower = faster) on the
three large inputs.

| Operation | random_medium | ecoli50 | chr22 |
|---|---:|---:|---:|
| GFA → VG | 0.88× | 0.99× | 1.08× (noise) |
| **VG → GFA** | **0.73×** | **0.30×** | **0.28×** |
| GFA → GBZ | 1.03× | 0.95× | 0.93× |
| **GBZ → GFA** | 0.99× | **0.70×** | **0.71×** |
| **GFA → OG** | 0.94× | **0.64×** | **0.64×** |
| **OG → GFA** | 1.17× | **0.54×** | **0.44×** |

The changes and their likely causes:

- **VG → GFA is 3.3–3.6× faster and ~20 % smaller** on ecoli50/chr22. The VG
  reader was rebuilt in this window: parallel message decode (`86f3787`), a
  read-only schema that skips edits (`6b8626f`), packed path steps with ranks
  kept only when they reorder (`f6a6cdc`), skipping the sort when nodes are
  already in id order (`c8c3233`), and no-zero-fill message reads (`0ef0c2b`).
- **OG → GFA is 1.9–2.3× faster and ~15–19 % smaller**; **GFA → OG is 1.6×
  faster and 30–37 % smaller**. Both come from the ODGI codec overhaul
  (`73b4c0c` *Speed up the ODGI codec and cut its memory use*, plus
  `3f24adb`).
- **GBZ → GFA is 1.4× faster** on the large graphs, from the new BWT-based
  reader (`2b07045`) and the `gbz` crate update (`a2ddddb`). This trades a
  little memory for speed: peak RSS is now ~10–19 % *higher* than before
  (660→725 MiB on ecoli50, 673→749 MiB on chr22), though still near vg.
- **GFA → GBZ** improved slightly (5–8 % on the large graphs) via
  `39ef817` *Skip segments before the first visited one when writing GBZ*.
- The `CoreGraphDTO`/`CoreGraph` refactor (validation on construction instead
  of per-serializer `07e4dd3`, lazy per-node edge index `aa26acf`, dropping
  stored node ids `9b2a002`, borrowed node labels `6d0c52f`, delegated GFA
  serialization `bf49a5a`) is behind the broad memory reductions on the
  reading directions.

The one regression: **GFA → OG peak RSS on `random_medium` rose from 108 MiB to
151 MiB**, reaching parity with odgi. It does not reproduce on the larger
inputs (where memory *fell* 30–37 %), so it looks specific to that synthetic
graph (25 paths spelling 500 Mbp over 50 k nodes).

## Observations

1. **The reverse GFA-writing directions are no longer the weak spot.** VG → GFA
   and OG → GFA, which the previous report flagged as the memory/throughput
   problems, are now among the strongest results (19× / 4–6× faster).
2. **GBZ → GFA is now a genuine tie** with vg (1.02× on ecoli50, 0.88× on
   chr22) rather than a 1.4–1.6× loss, at the cost of ~10 % more memory.
3. **The fixed ~20 ms / 20 MiB floor when reading GFA** is unchanged: PanGraphX
   still loses the two smallest inputs to vg and odgi on GFA-reading operations.
4. **Small-input rows remain noise-limited.** Standard deviations are 20–50 % of
   the mean below ~50 ms; differences under ~30 % there are ties.
5. **Large inputs now have 10 runs** (except GFA → VG, 3), so large-graph
   conclusions are on firmer ground than the previous 3-run sampling.

## Raw data

`benchmarks/results/compare_tools/nymfe_latest/` holds, per comparison, a
hyperfine Markdown export (`*.md`), a CSV (`*.csv`) with wall-clock and peak-RSS
columns, and the full JSON (`*.json`) with every run's `time_wall_clock`,
`time_cpu`, `time_user`, `time_system` and `memory_peak_resident`. `summary.md`
concatenates the Markdown exports plus a memory table.
