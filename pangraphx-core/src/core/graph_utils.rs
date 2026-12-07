use super::core_types::{Orientation, Path};
use super::graph::CoreGraph;
use std::borrow::Cow;

impl CoreGraph {
    /// Return an iterator over the node sequences for the given path.
    /// The sequences are returned in the correct orientation
    /// (if orientation is Reverse, the reverse complement is returned).
    pub fn path_node_sequences<'a>(
        &'a self,
        path: &'a Path,
    ) -> impl Iterator<Item = Cow<'a, [u8]>> + 'a {
        path.steps.iter().map(move |step| {
            let node = &self.nodes()[step.node_id()];
            match step.orientation() {
                Orientation::Forward => Cow::Borrowed(node.sequence.as_slice()),
                Orientation::Reverse => {
                    Cow::Owned(oriented_bases(&node.sequence, Orientation::Reverse, 0).collect())
                }
            }
        })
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
pub(crate) const fn complement_base(b: u8) -> u8 {
    COMPLEMENT[b as usize]
}

/// Iterator over the bases of a node sequence read in a given orientation:
/// the sequence itself for `Forward`, its reverse complement for `Reverse`.
/// Unlike [`CoreGraph::path_node_sequences`] it never allocates.
pub(crate) struct OrientedBases<'a> {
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
pub(crate) fn oriented_bases(
    sequence: &[u8],
    orientation: Orientation,
    skip: usize,
) -> OrientedBases<'_> {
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
    fn test_complement_base_iupac() {
        let rc: Vec<u8> = oriented_bases(b"GaTtaCAnRyKmBdHvSw-", Orientation::Reverse, 0).collect();
        assert_eq!(rc, b"-wSbDhVkMrYnTGtaAtC");
    }
}
