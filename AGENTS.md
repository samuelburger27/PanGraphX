# PanGraphX

Rust workspace (edition 2024) for converting, inspecting and transforming
pangenome graphs. Two crates:

- `pangraphx-core` — the library: graph model, format codecs, statistics, de Bruijn construction.
- `pangraphx-cli` — the `pgx` binary built on the library.

Supported formats: GFA 1.0 and 1.1 (walks are read, written as P lines), VG (protobuf), GBZ, ODGI (`.og`), FASTG.

## Git workflow

- **New feature or fix**: create a new branch from `main` whose name describes the request, and commit the work there.
- **Refining that work** (follow-ups, review fixes, tweaks): stay on the same branch and add commits to it.
- Commit with short, descriptive, imperative messages (e.g. `Reject VG node ids reused for different nodes`).
- **Never push.** Do not commit unrelated untracked files.

## Build, lint, test

```bash
cargo build --workspace
cargo build --profile dist                  # fat LTO, panic=abort → target/dist/pgx (benchmarks)
cargo fmt --all --check
cargo clippy --all-targets --all-features   # must be clean
cargo test --workspace                      # all tests
cargo test -p pangraphx-core --test test_gfa
cargo bench -p pangraphx-core -- --test     # smoke-run the criterion benches
```

- `rustc` warnings and clippy `pedantic`, `nursery` and `perf` are **deny** at workspace level. Fix lints rather than silencing them; when an `#[allow]` is justified, scope it tightly and say why in a comment.
- `pangraphx-core/build.rs` compiles `proto/vg.proto` with `prost-build`, so `protoc` must be installed.
- CI (`.github/workflows/ci.yml`): fmt, clippy, test, cross-validate (vg/odgi), bench compile, coverage, `cargo audit`.

## Layout

```
pangraphx-core/src/
  lib.rs                 GraphFormat enum (dispatch, extensions, descriptions) + re-exports
  error.rs               PanGraphXError (thiserror) and PanResult<T>
  traits.rs              GraphParser<R: Read + Seek>, GraphSerializer
  proto_gen.rs           generated VG protobuf types
  core/
    core_types.rs        NodeId, Sequence, Orientation, Node, Edge, Step, Path, Nodes
    graph_dto.rs         CoreGraphDTO (validated transfer object), GraphParts (its unvalidated fields)
    graph.rs             CoreGraph (mutable; ordered paths + name index, lazy per-node incident-edge index)
    graph_utils.rs       path sequence helpers
    serialization.rs     CoreGraphDTO::load/load_from_file/save/save_to_file
    stats.rs             CoreGraph::compute_stats → GraphStats (N50, components, degrees, paths)
  formats/               one directory per format: mod.rs (codec + trait impls delegating
                         to reader/writer, constants both sides use), reader, writer, tests.rs
    common/              helpers shared by several formats
      id_map.rs          external integer id → NodeId (dense table or hash map)
      chunked.rs         write_records: parallel, order-preserving record formatting
      names.rs           node name tables for the text writers
      text.rs            line_error / lossy for the text readers
    gfa/                 GFACodec; in-house streaming two-pass parser (reader/: blocks, segments,
                         records, walks, steps), parallel chunked writer
    vg/                  VGCodec; framing.rs (libvgio framing), reader/ (parallel decode, paths.rs),
                         writer.rs (chunked Graph messages)
    gbz/                 GBZCodec via the `gbz-construct` crate; writes GBZ version 2 for vg compatibility
    odgi/                ODGICodec; native .og reader/writer (no odgi dependency); encoding.rs
                         (packed vectors), reader/ (records, paths), writer/ (numbering, edges, steps)
    fastg/               FastgCodec; SPAdes/Bandage dialect, paths and overlaps dropped
  de_bruijn_conversion/
    de_bruijn_graph.rs   DeBruijn (paths or full topology), compaction to DTO
    colored_dbg.rs       ColoredDBG (input paths re-walked through the k-mers on output)
    output.rs            streaming GFA / FASTA unitig output from the tables
    extraction.rs        streaming path / bidirected-topology k-mer walkers
    word.rs              2-bit u64/u128 words, RollingWindow
    kmer_set.rs          sharded concurrent k-mer set
    compaction.rs        unitig construction
    k_mers.rs            public Kmer type, validate_k (1..=63)
pangraphx-cli/src/
  main.rs                logging, global options (--threads, -v/-q), dispatch, error printing
  cli/args_parser.rs     clap: convert, dbg, info, stats, format (alias formats)
  graph_io.rs            load/save with format resolution; `-` = stdin (spooled to a temp file) / stdout
  handle_*.rs            one handler per subcommand
```

Other directories: `docs/odgi_format.md` (ODGI binary layout), `utils/` (fixture and tool scripts), `benchmarks/` (see its README), `pangraphx-core/benches/` (criterion), `temp/` (gitignored scratch).

## Data model

- `NodeId = usize` is the node's index in `Nodes`. A `Node` holds only its `sequence` (the id is not stored), so use `enumerate` when you need ids; `write_records` passes each item's index.
- Original node names live in the optional `node_name_map: HashMap<NodeId, NodeName>`; nodes without an entry are named by their id. `CoreGraphDTO::node_label(id)` returns either as a borrowed `NodeLabel` (no allocation; `Display`, compares with `&str`).
- `Sequence`, `NodeName`, `PathName` are `Vec<u8>`.
- `Edge { from_node, from_orient, to_node, to_orient, overlap }`. `a+ → b+` and `b- → a-` are the same link (`Edge::is_link` and `CoreGraph::has_edge` match both forms).
- `Step` packs a node and orientation into a `u32` (`id << 1 | is_reverse`). Build with `Step::new` (fails with `NodeIdTooLarge` above `Step::MAX_NODE_ID` = 2^31 − 1).
- `Path { name, steps, overlaps }`.
- `CoreGraphDTO` is what parsers return and serializers take. Its fields are private: build it with `CoreGraphDTO::try_from(GraphParts { .. })`, which rejects edges or steps to missing nodes, names for missing nodes and duplicate path names (`PanGraphXError::InvalidGraph`). Read it through `nodes()`/`edges()`/`paths()`/`node_name_map()`; to edit, take it apart with `GraphParts::from(dto)` and `try_from` again. Code holding a DTO may index nodes directly.
- `CoreGraph` is the mutable form (built with `CoreGraph::new(dto)`, back with `CoreGraphDTO::from`, which keeps path order). Its fields are private and every edit method keeps it valid and its indices in sync.

## Format notes

- **IDs**: VG and ODGI keep node ids only when every name is a distinct, positive, canonically written integer; otherwise nodes are numbered `1..=n`. `common/id_map.rs` is shared by VG, GBZ and numeric GFA names.
- **Fidelity**: VG drops per-step path overlaps; GBZ keeps only what its paths imply (no overlaps, no off-path nodes, no off-path or repeated edges); ODGI drops overlaps and repeated edges; FASTG drops paths, overlaps and repeated edges.
- **GFA walks**: `W` lines become paths named as vg names them (`gfa/reader/walks.rs::walk_path_name`, checked against vg 1.73); the writer emits P lines only. odgi ignores W lines and GBZ keeps only a walk's subrange start, so the `walks` fixture has only a VG reference file.
- **ODGI**: the `.og` layout is odgi-internal and unversioned. `docs/odgi_format.md` documents it; `utils/dump_odgi.py` dumps a file.
- **GBZ**: unlike `vg gbwt`, we do not chop nodes to 1024 bp, and all paths are written as generic paths.

## de Bruijn construction

- Nodes are distinct canonical k-mers, edges distinct canonical (k+1)-mers, stored as sorted 2-bit tables; node id = rank, so output is independent of thread count. `k ≤ 31` uses `u64` words, `k ≤ 63` uses `u128`.
- Modes: paths (default), full topology (`-t`, every walk of the bidirected graph), colored (`-c`, keeps paths); `-u/--compact` merges non-branching chains into unitigs.
- Memory is the constraint: keep per-k-mer state to a few bytes and never materialize per-path k-mer vectors. Output is dominated by uncompacted node count.
- Output: `dbg` writes GFA (or FASTA unitigs with `-u`) straight from the tables (`write_gfa`, `into_unitig_sequences` + `UnitigSequences::write_fasta`); other formats are rejected since they drop the `k − 1` overlaps. Only compacted graphs go through a `CoreGraphDTO`.
- Colored paths are never stored: `ColoredDBG` keeps the input graph and the end k-mers of each gap-free segment, and every consumer re-walks the paths with `walk_segments`, so all passes agree on segmentation.

## Code style

- **Library errors**: return `PanResult<T>`. Add variants to `PanGraphXError` in `error.rs`; convert external errors (I/O, protobuf, gbz) into them. Malformed input is `Parse` with enough context (e.g. line number) to locate it.
- **No panics in the library**: no `unwrap`/`expect`/unchecked indexing on untrusted data; validate and return an error. Tests may unwrap.
- **CLI errors**: `anyhow::Result` in handlers with `.context(...)`; `main.rs` prints the chain. Usage errors go through clap.
- **Logging**: `log` macros (`debug!`, `info!`, `warn!`). Logs go to stderr; the CLI shows `info` (progress) by default, `-q` / `-v` change that and `RUST_LOG` overrides. stdout is for data only (`println!` only for actual CLI output), since `-o -` writes graphs there.
- **Public API**: every module of `pangraphx-core` is private; the public API is what `lib.rs` re-exports, so export new public items there. `lib.rs` warns on `missing_docs` (denied with the other warnings), and the crate docs are `pangraphx-core/README.md`, whose examples run as doctests.
- **Module visibility**: since the modules are private, `pub` items in them are crate-visible; use `pub` rather than `pub(crate)` (clippy's `redundant_pub_crate`). Inside `formats/<name>/`, share items between sibling files with `pub(super)`. Unit tests that need internals of several submodules go in `<name>/tests.rs`.
- **Safety**: safe Rust; any `unsafe` needs a measured reason and a `// SAFETY:` comment.
- **Performance**: large inputs (e.g. HPRC chr22) are the target. Stream I/O, avoid per-element allocation in hot loops, parallelize with `rayon`, and keep output deterministic.
- Match surrounding code: doc comments on public items (`# Errors` sections where clippy asks), module-level `//!` docs describing the algorithm or format.

## Adding a format

1. Add `formats/<name>/` with a codec struct in `mod.rs` implementing `GraphParser` and/or `GraphSerializer` by delegating to `reader.rs` / `writer.rs` (split further into submodules when they grow; shared helpers go to `formats/common/`).
2. Export it from `formats/mod.rs` and re-export the codec from `lib.rs`.
3. Register it in `GraphFormat` (`lib.rs`): variant, `iter`, `Display`, extension mapping, parser/serializer, description.
4. Add a `Fidelity` constant in `tests/common/mod.rs`, round-trip tests, and fixtures.

## Testing

- Integration tests live in `pangraphx-core/tests/` (one `test_<format>.rs` per format, plus stats, graph manipulation, DBG oracle) and `pangraphx-cli/tests/cli.rs`.
- Compare graphs with `tests/common` (`canonical(graph, Fidelity::X)` + `assert_same` / `assert_equivalent`), not the name-based `CoreGraphDTO::eq_by_node_names` that the VG/ODGI unit tests use. Writer tests round-trip in memory (`common::round_trip`).
- Fixtures: `tests/test_files/gfa/` is the source of truth. `vg/`, `gbz/`, `og/` and `MANIFEST.tsv` are written by real `vg`/`odgi` via `utils/generate_test_files.sh` — never by PanGraphX — and are checked tool-free by `test_reference_files.rs`. `utils/generate_gfa.py` generates synthetic GFA.
- DBG changes: `test_dbg_oracle.rs` checks construction against a naive oracle.
- After changing the VG, GBZ or ODGI codecs run
  `cargo test --release -p pangraphx-core --test cross_validation`
  with `vg` and `odgi` on `PATH` (or `PANGRAPHX_VG` / `PANGRAPHX_ODGI`). Missing tools print `SKIPPED`; `PANGRAPHX_REQUIRE_EXTERNAL=1` makes that a failure. Pinned versions are in `utils/install_external_tools.sh`.

## Benchmarks

- Criterion suites in `pangraphx-core/benches/`: `formats`, `de_bruijn`, `parallel`, `dbg_memory`.
- `benchmarks/compare_tools.sh` (time + peak RSS vs vg/odgi via hyperfine), `benchmarks/dbg.sh` (`pgx dbg` time + peak RSS over mode × k × threads via hyperfine; test fixtures by default), `benchmarks/setup_ubuntu.sh` (fresh machine setup); helpers in `lib.sh`/`ops.sh`. Details in `benchmarks/README.md`.
- Large graphs go to gitignored `benchmarks/data/` via `utils/download_gfa.sh`.
- Use the `dist` build for timing. **Never run DBG benchmarks in parallel** — memory grows with the number of distinct k-mers.
