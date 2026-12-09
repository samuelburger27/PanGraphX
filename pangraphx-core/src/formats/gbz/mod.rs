//! GBZ codec, built on the `gbz-construct` crate.
//!
//! `reader` loads a GBZ and converts its segments (or nodes), the canonical
//! edges and the paths with their metadata names. `writer` builds the GBWT of
//! the paths and writes GBZ version 2, which vg can read. Only what the paths
//! imply is kept: no overlaps, no off-path or repeated edges.

mod flat_bwt;
mod reader;
mod writer;

#[cfg(test)]
mod tests;

use crate::core::core_types::Orientation;
use crate::core::graph_dto::CoreGraphDTO;
use crate::error::PanResult;
use crate::traits::{GraphParser, GraphSerializer};
use gbz_construct::Orientation as GbzOrientation;
use std::io::{Read, Seek, Write};

/// Codec for the GBZ format (GBWT paths plus the node sequences); see
/// [`GraphFormat::GBZ`](crate::GraphFormat::GBZ) for what it keeps.
pub struct GBZCodec;

impl<R: Read + Seek> GraphParser<R> for GBZCodec {
    fn parse(&self, reader: &mut R) -> PanResult<CoreGraphDTO> {
        reader::parse(reader)
    }
}

impl GraphSerializer for GBZCodec {
    fn serialize(&self, graph: &CoreGraphDTO, writer: &mut dyn Write) -> PanResult<()> {
        writer::write(graph, writer)
    }
}

// Plain functions rather than `From` impls: a trait impl between our type
// and a dependency's would make `gbz_construct` part of the public API.

/// Our orientation for a GBZ orientation.
pub(super) const fn from_gbz(o: GbzOrientation) -> Orientation {
    match o {
        GbzOrientation::Forward => Orientation::Forward,
        GbzOrientation::Reverse => Orientation::Reverse,
    }
}

/// The GBZ orientation for one of ours.
pub(super) const fn to_gbz(o: Orientation) -> GbzOrientation {
    match o {
        Orientation::Forward => GbzOrientation::Forward,
        Orientation::Reverse => GbzOrientation::Reverse,
    }
}
