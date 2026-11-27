#!/usr/bin/env bash
#
# dbg.sh — wall-clock time and peak memory (RSS) of de Bruijn graph
# construction with the PanGraphX CLI (`pgx dbg`), swept over mode, k and
# thread count, using hyperfine (>= 2).
#
# Usage:
#   benchmarks/dbg.sh [DATASET ...]
#
# A DATASET is a GFA base name looked up in benchmarks/data/ and then
# pangraphx-core/tests/test_files/gfa/, or a path to a .gfa file. Without
# arguments only the test fixtures are used (phix, escherichia_phage_lambda,
# mycoplasma_genitalium, merged); large graphs must be named explicitly.
#
# Each dataset × mode is one hyperfine call that sweeps k and the thread count
# with parameter lists, so a failing mode is recorded in failures.txt and the
# run continues with the next one.
#
# DBG memory grows with the number of distinct k-mers (about the total node
# sequence length of the input), so never run this alongside other benchmarks
# or several instances in parallel. Before a dataset is measured its peak is
# estimated from the node length and file size; datasets over the budget are
# skipped, and so is full topology on inputs with long paths, since its walk
# enumeration can blow up.
#
# Environment:
#   K_VALUES        k-mer sizes (default "21 31 63"; max 63)
#   MODES           subset of "standard colored full_topology compact
#                   colored_compact" (default all); the *compact modes add
#                   -u (unitig output)
#   THREADS         values for pgx --threads; "max" = all cores
#                   (default "1 2 4 max")
#   WARMUP, RUNS    fixed hyperfine sampling (default: scaled by input size)
#   DBG_MEM_BUDGET_MIB
#                   skip datasets whose estimated peak exceeds this
#                   (default 60% of physical RAM)
#   DBG_BYTES_PER_NODE_BP
#                   cost model of the estimate (default 80)
#   DBG_FULL_TOPOLOGY_MAX_BP
#                   skip full_topology above this many path bases (default
#                   5000000); DBG_ALLOW_FULL_TOPOLOGY=1 disables the cap
#   PANGRAPHX_BIN, SKIP_BUILD, WORK, RESULTS_DIR — as in compare_tools.sh
#
# Output (in results/dbg/<run>/): dbg_<mode>_<dataset>.{md,csv,json} per
# hyperfine call, dbg.csv with one row per configuration, summary.md with one
# table per dataset, and env.txt describing the machine and versions.

set -euo pipefail
# shellcheck source=lib.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

FIXTURE_DIR="$REPO_ROOT/pangraphx-core/tests/test_files/gfa"
# Overrides lib.sh's list (read by select_datasets): only the test fixtures,
# given as paths so a same-named graph in benchmarks/data/ cannot shadow them.
# shellcheck disable=SC2034
DEFAULT_DATASETS=(
    "$FIXTURE_DIR/phix.gfa"
    "$FIXTURE_DIR/escherichia_phage_lambda.gfa"
    "$FIXTURE_DIR/mycoplasma_genitalium.gfa"
    "$FIXTURE_DIR/merged.gfa"
)

read -r -a K_LIST <<<"${K_VALUES:-21 31 63}"
read -r -a MODE_LIST <<<"${MODES:-standard colored full_topology compact colored_compact}"
read -r -a THREAD_LIST <<<"${THREADS:-1 2 4 max}"
BUDGET_MIB="${DBG_MEM_BUDGET_MIB:-$(( $(total_ram_mib) * 60 / 100 ))}"
BYTES_PER_NODE_BP="${DBG_BYTES_PER_NODE_BP:-80}"
FULL_TOPOLOGY_MAX_BP="${DBG_FULL_TOPOLOGY_MAX_BP:-5000000}"

# mode_flags <mode> -> the `pgx dbg` flags of a mode.
mode_flags() {
    case "$1" in
        standard)        echo "" ;;
        colored)         echo "-c" ;;
        full_topology)   echo "-t" ;;
        compact)         echo "-u" ;;
        colored_compact) echo "-c -u" ;;
        *) die "unknown mode '$1' (expected standard, colored, full_topology, compact, colored_compact)" ;;
    esac
}

# join_commas <values...> -> the values separated by commas.
join_commas() { local IFS=,; echo "$*"; }

# Validate the sweep before building or measuring anything.
for mode in "${MODE_LIST[@]}"; do mode_flags "$mode" >/dev/null; done
for k in "${K_LIST[@]}"; do
    if ! [[ "$k" =~ ^[0-9]+$ ]] || (( k < 1 || k > 63 )); then
        die "invalid k '$k' (expected 1-63)"
    fi
done
THREAD_VALUES=()
for t in "${THREAD_LIST[@]}"; do
    [[ "$t" == max ]] && t="$(cpu_count)"
    [[ "$t" =~ ^[1-9][0-9]*$ ]] || die "invalid thread count '$t' (expected a positive integer or 'max')"
    THREAD_VALUES+=("$t")
done
K_PARAM="$(join_commas "${K_LIST[@]}")"
THREAD_PARAM="$(join_commas "${THREAD_VALUES[@]}")"

have hyperfine || die "hyperfine is required (e.g. 'cargo install hyperfine')."
ensure_pangraphx
select_datasets "$@"
init_run_dir dbg
echo "dbg:       K_VALUES=${K_LIST[*]} MODES=${MODE_LIST[*]} THREADS=${THREAD_VALUES[*]} budget=${BUDGET_MIB}MiB" \
    >>"$RUN_DIR/env.txt"

if [[ -z "${WORK:-}" ]]; then
    WORK="$(mktemp -d)"
    trap 'rm -rf "$WORK"' EXIT
fi
mkdir -p "$WORK"

CSV="$RUN_DIR/dbg.csv"
SUMMARY="$RUN_DIR/summary.md"
echo "dataset,mode,k,threads,wall_median_s,wall_mean_s,wall_stddev_s,rss_median_mib,rss_mean_mib" >"$CSV"
echo "# de Bruijn graph construction (pgx dbg) — wall-clock time and peak memory" >"$SUMMARY"

# stats_bp <gfa> <label> -> a "<label>: N bp" figure from `pgx stats`, without
# thousands separators (empty if absent).
stats_bp() {
    NO_COLOR=1 "$PANGRAPHX" -q stats "$1" 2>/dev/null |
        sed -n "s/.*$2 *\([0-9,]*\) bp.*/\1/p" | tr -d ',' | head -1
}

# estimate_mib <node_bp> <gfa_bytes> -> rough peak MiB, the same for every
# mode: a fixed 64 MiB, the parsed input (~3x its file size; colored modes keep
# it to walk the paths again), and per node base (≈ 1.5 distinct k-mers) the
# sharded k-mer and edge sets and their sorted tables. Output is streamed and
# compaction fits under that peak.
estimate_mib() {
    awk -v n="$1" -v f="$2" -v c="$BYTES_PER_NODE_BP" \
        'BEGIN { printf "%d", 64 + (3 * f + n * c) / 1048576 }'
}

# append_results <hyperfine-csv> <dataset> <mode> — adds the configurations of
# one hyperfine call to dbg.csv and to the dataset's table in summary.md.
append_results() {
    awk -F, -v ds="$2" -v mode="$3" -v csv="$CSV" '
        NR == 1 { for (i = 1; i <= NF; i++) col[$i] = i; next }
        {
            k = $col["parameter_k"]; t = $col["parameter_threads"]
            printf "%s,%s,%s,%s,%s,%s,%s,%s,%s\n", ds, mode, k, t,
                $col["time_wall_clock_median"], $col["time_wall_clock_mean"],
                $col["time_wall_clock_stddev"], $col["memory_peak_resident_median"],
                $col["memory_peak_resident_mean"] >>csv
            printf "| %s | %s | %s | %.1f | %.1f ± %.1f | %.1f |\n", mode, k, t,
                1000 * $col["time_wall_clock_median"], 1000 * $col["time_wall_clock_mean"],
                1000 * $col["time_wall_clock_stddev"], $col["memory_peak_resident_median"]
        }' "$1" >>"$SUMMARY"
}

for ds in "${DATASETS[@]}"; do
    if ! gfa="$(resolve_dataset "$ds")"; then skip_banner "$ds"; continue; fi
    name="$(dataset_name "$ds")"
    dataset_banner "$name ($gfa)"

    path_bp="$(stats_bp "$gfa" "(total")"
    node_bp="$(stats_bp "$gfa" "Total length:")"
    if [[ -z "$path_bp" || "$path_bp" == 0 ]]; then
        record_failure "dbg $name" "no path bases reported by 'pgx stats' (DBG needs paths)"
        continue
    fi
    size="$(file_size "$gfa")"
    est="$(estimate_mib "${node_bp:-$path_bp}" "$size")"
    log "Path length: $path_bp bp, node length: ${node_bp:-?} bp, estimated peak: $est MiB"
    if (( est > BUDGET_MIB )); then
        record_failure "dbg $name" "estimated peak $est MiB exceeds the budget of $BUDGET_MIB MiB"
        continue
    fi
    sampling_for_size "$size" dbg

    {
        printf '\n## %s\n\n' "$name"
        echo "Path length $path_bp bp, node length ${node_bp:-?} bp; warmup $HF_WARMUP, runs $HF_RUNS."
        echo "Output written as GFA (included in time)."
        echo
        echo "| Mode | k | Threads | Median wall [ms] | Mean wall [ms] | Median peak RSS [MiB] |"
        echo "|:---|---:|---:|---:|---:|---:|"
    } >>"$SUMMARY"

    for mode in "${MODE_LIST[@]}"; do
        if [[ "$mode" == full_topology && "${DBG_ALLOW_FULL_TOPOLOGY:-0}" != 1 ]] &&
            (( path_bp > FULL_TOPOLOGY_MAX_BP )); then
            warn "Skipping full_topology on $name: $path_bp path bases > DBG_FULL_TOPOLOGY_MAX_BP=$FULL_TOPOLOGY_MAX_BP."
            echo "| $mode | — | — | skipped (path bases > $FULL_TOPOLOGY_MAX_BP) | | |" >>"$SUMMARY"
            continue
        fi
        flags="$(mode_flags "$mode")"
        out="$RUN_DIR/dbg_${mode}_$name"
        cmd="$(printf '%q' "$PANGRAPHX") -q --threads {threads} dbg -k {k} $flags $(printf '%q' "$gfa") -o $(printf '%q' "$WORK/${name}_$mode.gfa")"

        echo
        echo "=== dbg $mode ($name, k ${K_LIST[*]}, threads ${THREAD_VALUES[*]}, warmup $HF_WARMUP, runs $HF_RUNS) ==="
        # No shell is needed (no redirection); hyperfine splits the command
        # itself. The threads list comes first, so it varies fastest. Peak RSS
        # is the child's getrusage maximum, the number `time -l/-v` reports.
        if hyperfine -N --warmup "$HF_WARMUP" --runs "$HF_RUNS" \
            --metrics time_wall_clock,memory_peak_resident:MiB \
            -L threads "$THREAD_PARAM" -L k "$K_PARAM" \
            --export-markdown "$out.md" --export-csv "$out.csv" --export-json "$out.json" \
            --command-name "$mode k={k} t={threads}" "$cmd"; then
            append_results "$out.csv" "$name" "$mode"
        else
            rm -f "$out.md" "$out.csv" "$out.json"
            echo "| $mode | — | — | failed | | |" >>"$SUMMARY"
            record_failure "dbg $mode $name" "hyperfine exited non-zero"
        fi
        rm -f "$WORK/${name}_$mode.gfa"
    done
done

finish_run
