use crate::core::graph_dto::CoreGraphDTO;
use crate::error::PanResult;
use std::io::{Read, Seek, Write};

/// Reads a graph in one format.
///
/// Every format's codec implements it; [`GraphFormat::get_parser`](crate::GraphFormat::get_parser)
/// picks one at run time. Parsers take a seekable reader because some read
/// their input twice (the GFA parser makes two passes).
pub trait GraphParser<R: Read + Seek> {
    /// Parses a whole graph from `reader`.
    ///
    /// # Errors
    /// Returns an error if the reader contains invalid or unsupported data.
    fn parse(&self, reader: &mut R) -> PanResult<CoreGraphDTO>;
}

/// Writes a graph in one format.
///
/// Every format's codec implements it;
/// [`GraphFormat::get_serializer`](crate::GraphFormat::get_serializer) picks
/// one at run time. What a format cannot store is dropped; see the
/// [`GraphFormat`](crate::GraphFormat) variants.
pub trait GraphSerializer {
    /// Writes `graph` to `writer`. The graph is valid by construction, so
    /// serializers may index its nodes directly. The writer is not flushed.
    ///
    /// # Errors
    /// Returns an error if the graph cannot be stored in the format or
    /// writing fails.
    fn serialize(&self, graph: &CoreGraphDTO, writer: &mut dyn Write) -> PanResult<()>;
}
