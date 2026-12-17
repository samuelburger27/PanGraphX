# pangraphx-core

The library behind [PanGraphX](https://github.com/samuelburger27/PanGraphX): a fast,
parallel Rust crate for reading, writing and transforming pangenome graphs.

- Parse and serialize **every** supported format through one API — GFA 1.0/1.1, VG (protobuf), GBZ, ODGI (`.og`) and FASTG
- Two graph types: the validated transfer object `CoreGraphDTO` (what parsers return and serializers take) and the mutable, indexed `CoreGraph`
- Graph statistics (N50, connected components, degree and path-length distributions)
- de Bruijn graphs (`DeBruijn`, colored `ColoredDBG`) for k = 1–63, optionally compacted into unitigs

Building requires `protoc` (the VG protobuf schema is compiled at build time).
Everything public is exported from the crate root.

## Usage

```toml
[dependencies]
pangraphx-core = "0.2"
```

```rust,no_run
use pangraphx_core::{CoreGraph, CoreGraphDTO, DeBruijn, GraphFormat};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Convert GFA to GBZ
    let graph = CoreGraphDTO::load_from_file("graph.gfa", GraphFormat::GFA)?;
    graph.save_to_file("graph.gbz", GraphFormat::GBZ)?;

    // Statistics
    let graph = CoreGraph::new(graph);
    let stats = graph.compute_stats();
    println!("{} nodes, N50 {} bp", stats.node_count, stats.node_len.n50);

    // de Bruijn graph with k = 31, compacted into unitigs
    let dbg = DeBruijn::from_directed_graph(CoreGraphDTO::from(graph), 31)?;
    dbg.into_compacted_dto()?.save_to_file("unitigs.gfa", GraphFormat::GFA)?;
    Ok(())
}
```

## Supported formats

Every format is both parsed and serialized. Format selection goes through
[`GraphFormat`], which also maps extensions (`from_extension`) and returns the
codec for either direction (`get_parser` / `get_serializer`).

| Format | Extension | Read | Write | Notes |
|---|---|---|---|---|
| GFA 1.0 / 1.1 | `.gfa` | ✓ | ✓ | `W` lines become paths with vg-style names and are written as `P` lines; `C`/`J` lines are ignored |
| VG (protobuf) | `.vg` | ✓ | ✓ | Per-step path overlaps are dropped |
| GBZ | `.gbz` | ✓ | ✓ | Keeps only what its paths imply (no overlaps, off-path or repeated edges); nodes are not chopped to 1024 bp |
| ODGI | `.og` | ✓ | ✓ | Native reader/writer (no `odgi` dependency); overlaps are dropped, repeated edges kept once |
| FASTG | `.fastg` | ✓ | ✓ | `SPAdes` dialect; paths and overlaps are dropped, repeated edges kept once |

VG and ODGI preserve node ids only when every node name is a distinct, positive,
canonically written integer; otherwise nodes are renumbered `1..=n`.

## Graph types

### `CoreGraphDTO`

The transfer object: parsers produce it and serializers consume it. It is
always valid — every edge and path step refers to an existing node, every node
name belongs to a node, and path names are unique — so code holding one may
index its nodes directly.

- Read it through `nodes()`, `edges()`, `paths()` and `node_name_map()`. A
  node's id ([`NodeId`]) is its index in `nodes()`.
- `node_label(id)` gives a node's original name, or its id if it has none,
  without allocating.
- Build one from [`GraphParts`] with `CoreGraphDTO::try_from`, which returns
  [`PanGraphXError::InvalidGraph`] for a dangling reference or a duplicate path
  name. To edit one, take it apart with `GraphParts::from` and validate again.
- `load_from_file` / `save_to_file` for paths, `load` / `save` for streams.

```rust
use pangraphx_core::{CoreGraphDTO, Edge, GraphParts, Nodes, Orientation, Path, Step};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let graph = CoreGraphDTO::try_from(GraphParts {
        nodes: Nodes::from_seq(vec![b"ACGT".to_vec(), b"TTA".to_vec()]),
        edges: vec![Edge {
            from_node: 0, from_orient: Orientation::Forward,
            to_node: 1,   to_orient: Orientation::Forward,
            overlap: 0,
        }],
        paths: vec![Path {
            name: b"path1".to_vec(),
            steps: vec![
                Step::new(0, Orientation::Forward)?,
                Step::new(1, Orientation::Forward)?,
            ],
            overlaps: vec![],
        }],
        node_name_map: None,
    })?;

    assert_eq!(graph.nodes().len(), 2);
    assert_eq!(graph.node_label(1), "1");
    Ok(())
}
```

### `CoreGraph`

The mutable form, built with `CoreGraph::new(dto)` and converted back with
`CoreGraphDTO::from(graph)`, which keeps the path order. Every edit method
keeps the graph valid. On top of the data it keeps a path-name index and a
per-node index of incident edges, built on the first lookup that needs it.

```rust
use pangraphx_core::{CoreGraph, CoreGraphDTO, Edge, Orientation, Path, Step};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut graph = CoreGraph::new(CoreGraphDTO::default());
    let a = graph.add_node(b"ACGT".to_vec(), None);
    let b = graph.add_node(b"TGCA".to_vec(), Some(b"second".to_vec()));

    graph.add_edge(Edge {
        from_node: a, from_orient: Orientation::Forward,
        to_node: b,   to_orient: Orientation::Forward,
        overlap: 0,
    })?;

    graph.add_path(Path {
        name: b"path1".to_vec(),
        steps: vec![Step::new(a, Orientation::Forward)?],
        overlaps: vec![],
    })?;

    // `a+ -> b+` is the same link as `b- -> a-`.
    assert!(graph.has_edge(b, Orientation::Reverse, a, Orientation::Reverse));
    assert_eq!(graph.get_outgoing_edges(a)?.len(), 1);
    assert_eq!(graph.get_path(b"path1")?.steps.len(), 1);

    let graph = CoreGraphDTO::from(graph);
    assert_eq!(graph.node_label(b), "second");
    Ok(())
}
```

## Parsing and serialization

Everything reads from a seekable stream and writes to a `Write` stream, so
large graphs are streamed rather than buffered whole.

```rust,no_run
use std::fs::File;
use std::io::{BufReader, BufWriter, Write};
use pangraphx_core::{CoreGraphDTO, GraphFormat, GraphParser};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // From/to a file by path
    let graph = CoreGraphDTO::load_from_file("graph.gfa", GraphFormat::GFA)?;
    graph.save_to_file("graph.vg", GraphFormat::VG)?;

    // From/to arbitrary streams
    let mut input = BufReader::new(File::open("graph.gfa")?);
    let graph = CoreGraphDTO::load(&mut input, GraphFormat::GFA)?;
    let mut output = BufWriter::new(File::create("graph.gbz")?);
    graph.save(&mut output, GraphFormat::GBZ)?;
    output.flush()?;

    // Or pick the codec directly
    let parser = GraphFormat::GFA.get_parser();
    let mut input = BufReader::new(File::open("graph.gfa")?);
    let _graph = parser.parse(&mut input)?;
    Ok(())
}
```

The codecs ([`GFACodec`], [`VGCodec`], [`GBZCodec`], [`ODGICodec`],
[`FastgCodec`]) can also be used directly. They implement the [`GraphParser`]
and [`GraphSerializer`] traits, which your own formats can implement too.
Resolve a format from a filename extension with
`GraphFormat::from_extension("gfa")`.

## Performance

`PanGraphX` is built for large graphs (e.g. HPRC chr22): streaming I/O, an
in-house two-pass GFA parser, a parallel chunked GFA writer, sharded concurrent
k-mer sets, and `rayon` parallelism throughout. End-to-end conversions measured
via the CLI on HPRC v1.1 chr22 (659 MB GFA, 1.28 M nodes):

| Conversion | vs. | `PanGraphX` | reference | Speedup |
|---|---|---:|---:|---:|
| GFA → VG | `vg convert` | **2.0 s** / 0.6 GiB | 279.8 s / 17.2 GiB | **142×** (28× less memory) |
| VG → GFA | `vg convert` | **2.0 s** / 1.5 GiB | 38.0 s / 4.2 GiB | **19×** |
| GFA → OG | `odgi build` | **1.6 s** / 0.9 GiB | 7.2 s / 1.6 GiB | **4.4×** |
| OG → GFA | `odgi view` | **1.2 s** / 1.1 GiB | 6.6 s / 0.9 GiB | **5.7×** |
| GFA → GBZ | `vg gbwt` | **30.9 s** / 1.3 GiB | 36.2 s / 1.8 GiB | **1.17×** |

Mean wall-clock time / median peak RSS over 10 runs (3 for GFA → VG) against
vg v1.73.0 and odgi v0.9.4, all threads. Full results and reproduction:
[`benchmarks/RESULTS.md`](https://github.com/samuelburger27/PanGraphX/blob/main/benchmarks/RESULTS.md).

Work runs on the global `rayon` thread pool; to limit the threads, call the
library inside `rayon::ThreadPool::install`.

## Statistics

[`CoreGraph::compute_stats`] returns a [`GraphStats`] summary:

- `node_count`, `edge_count`, `path_count`
- `node_len`: min / max / mean / total / **N50** of node sequence lengths
- `component_count` and `largest_component` (weakly connected)
- `isolated_nodes`, plus start- and end-side degree summaries (independent of how links are stored) and a total-degree histogram
- `path_len`: path lengths in base pairs (overlap-adjusted) and in steps

## de Bruijn graphs

Build a node-centric de Bruijn graph of order `k` from 1 to 63 ([`MAX_K`];
k-mers are 2-bit packed into `u64` for k ≤ 31, `u128` for k ≤ 63):

- [`DeBruijn::from_directed_graph`] — k-mers of the sequences spelled by the graph's paths
- [`DeBruijn::from_directed_graph_full_topology`] — every walk of the bidirected graph, ignoring the paths
- [`ColoredDBG::from_directed_graph`] — like the first, but keeps each input path as a walk through the k-mers

Nodes are distinct canonical k-mers, edges distinct canonical (k+1)-mers; node
ids follow the sorted 2-bit codes, so output is deterministic regardless of
thread count.

- `write_gfa(writer)` writes the k-mer graph (for `ColoredDBG`, with its
  paths) straight from the tables, without building a `CoreGraphDTO`;
- `DeBruijn::into_unitig_sequences()` compacts the graph into
  [`UnitigSequences`], whose `write_fasta(writer)` writes one FASTA record per
  unitig;
- `into_compacted_dto()` merges non-branching chains into unitigs;
- `CoreGraphDTO::try_from` converts the k-mer graph to a `CoreGraphDTO`, which
  costs about 8× the memory of the tables.

`ColoredDBG` does not store its paths, which hold one step per path base: it
keeps the input graph and walks the paths again whenever they are written,
converted or compacted.

## Errors

Every fallible function returns [`PanResult<T>`](PanResult), whose error is
[`PanGraphXError`].

## License

MIT
