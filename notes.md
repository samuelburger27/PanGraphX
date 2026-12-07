########
WORK=/var/tmp/xburger2/PanGraphX/benchmarks/temp OPS="gfa_to_og og_to_gfa" nice -n +19 ./compare_tools.sh

utils/generate_gfa.py --file benchmarks/data/big_generated.gfa --segments 250_000 --avg-len 8_000 --num-paths 1_000

WORK=/var/tmp/xburger2/PanGraphX/benchmarks/temp OPS="gfa_to_vg vg_to_gfa gfa_to_og og_to_gfa" nice -n +19 ./compare_tools.sh hprc-v1.0-minigraph-chm13.num

WORK=/var/tmp/xburger2/PanGraphX/benchmarks/temp OPS="vg_to_gfa gfa_to_og og_to_gfa gbz_to_gfa gfa_to_gbz" nice -n +19 ./compare_tools.sh data/big_generated.gfa data/hprc-v1.0-minigraph-chm13.num.gfa


python3 utils/generate_gfa.py --file benchmarks/data/synthetic_2gb.gfa \
    --segments 4330000 --avg-len 250 --num-paths 24 \
    --visit-prob 0.95 --inversion-prob 0.01 --extra-links 433000