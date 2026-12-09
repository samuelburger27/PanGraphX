// The crate documentation is the README, so its examples run as doctests.
#![doc = include_str!("../README.md")]
#![warn(missing_docs)]

// The modules are private: the public API is what this file re-exports.
mod core;
mod de_bruijn_conversion;
mod error;
mod formats;
pub(crate) mod proto_gen;
mod traits;

/// Graph primitives: nodes, edges, paths and their identifiers.
pub use crate::core::core_types::{
    Edge, Node, NodeId, NodeLabel, NodeName, Nodes, Orientation, Path, PathName, Sequence, Step,
};
/// Graph statistics produced by [`CoreGraph::compute_stats`].
pub use crate::core::stats::{DegreeStats, GraphStats, LenStats, PathStats};
/// The two graph types and the unvalidated parts of a graph.
pub use crate::core::{
    graph::CoreGraph,
    graph_dto::{CoreGraphDTO, GraphParts},
};
/// de Bruijn graphs and their k-mers.
pub use crate::de_bruijn_conversion::{
    UnitigSequences,
    colored_dbg::ColoredDBG,
    de_bruijn_graph::{DbgEdge, DeBruijn},
    k_mers::{Kmer, MAX_K, OrientedKmer},
};
/// The error type and the result alias of every fallible API.
pub use crate::error::{PanGraphXError, PanResult};
/// The codec of each format, for use without [`GraphFormat`] dispatch.
pub use crate::formats::{FastgCodec, GBZCodec, GFACodec, ODGICodec, VGCodec};
/// The traits every codec implements.
pub use crate::traits::{GraphParser, GraphSerializer};

use std::fmt::Display;
use std::io::{Read, Seek};

/// Supported graph formats
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum GraphFormat {
    /// GBZ compressed graph format.
    GBZ,
    /// Graphical Fragment Assembly format.
    GFA,
    /// Variation Graph format.
    VG,
    /// FASTG graph format.
    FASTG,
    /// ODGI binary graph format.
    ODGI,
}

impl Display for GraphFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::GBZ => write!(f, "GBZ"),
            Self::GFA => write!(f, "GFA"),
            Self::VG => write!(f, "VG"),
            Self::FASTG => write!(f, "FASTG"),
            Self::ODGI => write!(f, "ODGI"),
        }
    }
}

impl GraphFormat {
    /// Returns an iterator over all supported formats.
    pub fn iter() -> impl Iterator<Item = Self> {
        [Self::GFA, Self::GBZ, Self::VG, Self::FASTG, Self::ODGI].into_iter()
    }

    /// Returns the conventional filename extension for this format.
    #[must_use]
    pub const fn get_extension(&self) -> &str {
        match self {
            Self::GBZ => "gbz",
            Self::GFA => "gfa",
            Self::VG => "vg",
            Self::FASTG => "fastg",
            Self::ODGI => "og",
        }
    }

    /// Resolves a format from a filename extension.
    ///
    /// Matching is case-insensitive.
    ///
    /// # Errors
    /// Returns an error if the extension does not correspond to a supported format.
    pub fn from_extension(extension: &str) -> PanResult<Self> {
        match extension.to_lowercase().as_str() {
            "gfa" => Ok(Self::GFA),
            "vg" => Ok(Self::VG),
            "gbz" => Ok(Self::GBZ),
            "fastg" => Ok(Self::FASTG),
            "og" => Ok(Self::ODGI),
            _ => Err(PanGraphXError::UnsupportedFormat),
        }
    }

    /// Returns a parser implementation for the selected format.
    #[must_use]
    pub fn get_parser<R: Read + Seek>(&self) -> Box<dyn GraphParser<R>> {
        match self {
            Self::GFA => Box::new(GFACodec),
            Self::VG => Box::new(VGCodec),
            Self::GBZ => Box::new(GBZCodec),
            Self::FASTG => Box::new(FastgCodec),
            Self::ODGI => Box::new(ODGICodec),
        }
    }

    /// Returns a serializer implementation for the selected format.
    #[must_use]
    pub fn get_serializer(&self) -> Box<dyn GraphSerializer> {
        match self {
            Self::GFA => Box::new(GFACodec),
            Self::VG => Box::new(VGCodec),
            Self::GBZ => Box::new(GBZCodec),
            Self::FASTG => Box::new(FastgCodec),
            Self::ODGI => Box::new(ODGICodec),
        }
    }

    /// Returns a one-sentence description of the format, for help texts.
    #[must_use]
    pub const fn get_description(&self) -> &str {
        match self {
            Self::GFA => {
                "Graphical Fragment Assembly (v1.0/v1.1): An interoperable, text-based standard for representing pangenome nodes, edges, and paths."
            }
            Self::VG => {
                "VG Protobuf: A serialized binary format used by the vg toolkit; supports rich metadata but can be storage-intensive."
            }
            Self::GBZ => "GBZ: A highly compressed format for large pangenomes.",
            Self::FASTG => {
                "FASTG: A text-based format designed to capture assembly ambiguities; largely superseded by GFA in modern workflows."
            }
            Self::ODGI => {
                "ODGI: A dynamic, memory-efficient binary format optimized for large-scale pangenome analysis and graph manipulation."
            }
        }
    }
}
