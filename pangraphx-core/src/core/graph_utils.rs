use super::core_types::Orientation;
use super::graph::CoreGraph;
use crate::error::PanResult;
use std::borrow::Cow;

impl CoreGraph {
    /// Returns the sequences of the nodes the path `path_name` visits, in
    /// order, each read in its step's orientation: the stored sequence for
    /// `Forward`, its reverse complement for `Reverse` (the only case that
    /// allocates). Overlaps between steps are not trimmed.
    ///
    /// # Errors
    /// Returns [`PanGraphXError::InvalidGraph`](crate::PanGraphXError::InvalidGraph)
    /// if the graph has no path of that name.
    pub fn path_node_sequences(
        &self,
        path_name: &[u8],
    ) -> PanResult<impl Iterator<Item = Cow<'_, [u8]>> + '_> {
        let path = self.get_path(path_name)?;
        // A path stored in the graph only visits existing nodes.
        Ok(path.steps.iter().map(move |step| {
            let node = &self.nodes()[step.node_id()];
            match step.orientation() {
                Orientation::Forward => Cow::Borrowed(node.sequence.as_slice()),
                Orientation::Reverse => {
                    Cow::Owned(oriented_bases(&node.sequence, Orientation::Reverse, 0).collect())
                }
            }
        }))
    }
}

/// Complement of every byte: IUPAC nucleotide codes (`ACGT`, `N` and the
/// ambiguity codes `RYSWKMBDHV`) are complemented preserving case, any other
/// byte maps to itself.
const COMPLEMENT: [u8; 256] = {
    let mut table = [0u8; 256];
    let mut b: u8 = 0;
    loop {
        table[b as usize] = b;
        if b == u8::MAX {
            break;
        }
        b += 1;
    }
    let from = b"ACGTRYSWKMBDHVN";
    let to = b"TGCAYRSWMKVHDBN";
    let mut j = 0;
    while j < from.len() {
        table[from[j] as usize] = to[j];
        table[from[j].to_ascii_lowercase() as usize] = to[j].to_ascii_lowercase();
        j += 1;
    }
    table
};

/// Complements a single nucleotide (IUPAC codes included), preserving case.
/// Any other byte is returned unchanged.
#[must_use]
pub const fn complement_base(b: u8) -> u8 {
    COMPLEMENT[b as usize]
}

/// Iterator over the bases of a node sequence read in a given orientation:
/// the sequence itself for `Forward`, its reverse complement for `Reverse`.
/// Unlike [`CoreGraph::path_node_sequences`] it never allocates.
pub struct OrientedBases<'a> {
    bases: std::slice::Iter<'a, u8>,
    reverse: bool,
}

impl Iterator for OrientedBases<'_> {
    type Item = u8;

    #[inline]
    fn next(&mut self) -> Option<u8> {
        if self.reverse {
            self.bases.next_back().map(|&b| complement_base(b))
        } else {
            self.bases.next().copied()
        }
    }
}

/// Returns the bases of `sequence` read in `orientation`, skipping the first
/// `skip` of them (the overlap with the previous node of a walk).
pub fn oriented_bases(sequence: &[u8], orientation: Orientation, skip: usize) -> OrientedBases<'_> {
    let skip = skip.min(sequence.len());
    let bases = match orientation {
        Orientation::Forward => &sequence[skip..],
        Orientation::Reverse => &sequence[..sequence.len() - skip],
    };
    OrientedBases {
        bases: bases.iter(),
        reverse: orientation == Orientation::Reverse,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_oriented_bases() {
        let seq = b"AACGT";
        let fwd: Vec<u8> = oriented_bases(seq, Orientation::Forward, 0).collect();
        assert_eq!(fwd, b"AACGT");
        let rev: Vec<u8> = oriented_bases(seq, Orientation::Reverse, 0).collect();
        assert_eq!(rev, b"ACGTT");
        let rev_skip: Vec<u8> = oriented_bases(seq, Orientation::Reverse, 2).collect();
        assert_eq!(rev_skip, b"GTT");
        assert_eq!(oriented_bases(seq, Orientation::Forward, 9).next(), None);
    }

    #[test]
    fn test_path_node_sequences() {
        use crate::{CoreGraphDTO, Path, Step};
        let mut graph = CoreGraph::new(CoreGraphDTO::default());
        let a = graph.add_node(b"AAC".to_vec(), None);
        let b = graph.add_node(b"GTT".to_vec(), None);
        graph
            .add_path(Path {
                name: b"p".to_vec(),
                steps: vec![
                    Step::new(a, Orientation::Forward).unwrap(),
                    Step::new(b, Orientation::Reverse).unwrap(),
                ],
                overlaps: vec![],
            })
            .unwrap();
        let seqs: Vec<Vec<u8>> = graph
            .path_node_sequences(b"p")
            .unwrap()
            .map(Cow::into_owned)
            .collect();
        assert_eq!(seqs, [b"AAC".to_vec(), b"AAC".to_vec()]);
        assert!(graph.path_node_sequences(b"missing").is_err());
    }

    #[test]
    fn test_complement_base_iupac() {
        let rc: Vec<u8> = oriented_bases(b"GaTtaCAnRyKmBdHvSw-", Orientation::Reverse, 0).collect();
        assert_eq!(rc, b"-wSbDhVkMrYnTGtaAtC");
    }
}
