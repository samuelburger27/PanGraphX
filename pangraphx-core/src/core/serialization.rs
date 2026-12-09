use crate::CoreGraphDTO;
use crate::GraphFormat;
use crate::PanResult;
use std::fs::File;
use std::io::{BufRead, BufReader, Seek, Write};
use std::path::Path;

impl CoreGraphDTO {
    /// Reads a graph in `format` from the file at `path`, buffered.
    ///
    /// # Errors
    /// Returns an error if the file cannot be opened or the graph cannot be parsed.
    pub fn load_from_file(path: impl AsRef<Path>, format: GraphFormat) -> PanResult<Self> {
        let file = File::open(path)?;
        let mut reader = BufReader::new(file);
        Self::load(&mut reader, format)
    }

    /// Reads a graph in `format` from `reader`. Some parsers read the input
    /// twice, hence `Seek`; wrap a `File` in a `BufReader`.
    ///
    /// # Errors
    /// Returns an error if the graph cannot be parsed from the reader.
    pub fn load<R: BufRead + Seek>(reader: &mut R, format: GraphFormat) -> PanResult<Self> {
        format.get_parser::<R>().parse(reader)
    }

    /// Writes the graph in `format` to the file at `path`, creating or
    /// truncating it.
    ///
    /// # Errors
    /// Returns an error if the file cannot be created or written, or the graph
    /// cannot be serialized.
    pub fn save_to_file(&self, path: impl AsRef<Path>, format: GraphFormat) -> PanResult<()> {
        let file = File::create(path)?;
        let mut writer = std::io::BufWriter::new(file);
        self.save(&mut writer, format)?;
        // Flush explicitly: dropping a `BufWriter` discards a failed flush,
        // so a write error on the last buffered bytes would go unreported.
        writer.flush()?;
        Ok(())
    }

    /// Writes the graph in `format` to `writer`. Wrap unbuffered writers in a
    /// `BufWriter`, and flush it afterwards.
    ///
    /// # Errors
    /// Returns an error if the graph cannot be serialized to the writer.
    pub fn save(&self, writer: &mut dyn Write, format: GraphFormat) -> PanResult<()> {
        format.get_serializer().serialize(self, writer)
    }
}

// Linux only: other systems have no `/dev/full`.
#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;

    /// `/dev/full` accepts the buffered writes and fails the flush, which
    /// must be reported.
    #[test]
    fn save_to_file_reports_a_failed_flush() {
        let graph = CoreGraphDTO::default();
        assert!(graph.save_to_file("/dev/full", GraphFormat::GFA).is_err());
    }
}
