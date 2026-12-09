//! The error type of the crate.

use thiserror::Error;

/// Everything that can go wrong in `pangraphx-core`.
#[derive(Error, Debug)]
#[non_exhaustive]
pub enum PanGraphXError {
    /// Reading or writing a stream or file failed.
    #[error("I/O Error: {0}")]
    Io(#[from] std::io::Error),

    /// The input is not valid in its format; the message locates the problem
    /// (e.g. by line number).
    #[error("Parse Error: {0}")]
    Parse(String),

    /// The graph cannot be written in the requested format (e.g. GBZ needs
    /// at least one path step).
    #[error("Serialization Error: {0}")]
    Serialize(String),

    /// A graph or an edit would break the graph's invariants: a reference to
    /// a missing node, edge or path, or a duplicate path name.
    #[error("Invalid graph: {0}")]
    InvalidGraph(String),

    /// de Bruijn construction failed, e.g. for an unsupported k.
    #[error("de Bruijn Error: {0}")]
    DeBruijn(String),

    /// A node id is too large to be stored in a [`Step`](crate::Step).
    #[error("Node ID {node_id} exceeds the maximum supported node ID {max}")]
    NodeIdTooLarge {
        /// The id that does not fit.
        node_id: usize,
        /// The largest id that fits, [`Step::MAX_NODE_ID`](crate::Step::MAX_NODE_ID).
        max: usize,
    },

    /// The name or extension does not match any [`GraphFormat`](crate::GraphFormat).
    #[error("Format not supported")]
    UnsupportedFormat,

    /// Any other error.
    #[error("Other Error: {0}")]
    Other(String),
}

/// The result type of every fallible function in the crate.
pub type PanResult<T> = std::result::Result<T, PanGraphXError>;
