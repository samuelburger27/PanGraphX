use std::fmt::Debug;
use std::fmt::Display;

use super::word::{ENCODE, KmerWord, Spelled, decode_word, rev_comp_word};
use crate::core::core_types::Orientation;
use crate::error::{PanGraphXError, PanResult};

/// Largest supported k-mer size. A de Bruijn edge is stored as its (k+1)-mer,
/// which must fit in a `u128` (64 bases).
pub const MAX_K: usize = 63;

/// Checks that `k` is a supported k-mer size (`1..=MAX_K`).
///
/// # Errors
/// Returns `PanGraphXError::DeBruijn` if `k` is out of range.
pub fn validate_k(k: usize) -> PanResult<()> {
    if (1..=MAX_K).contains(&k) {
        Ok(())
    } else {
        Err(PanGraphXError::DeBruijn(format!(
            "k-mer size must be between 1 and {MAX_K}, got {k}"
        )))
    }
}

/// 2-bit code of a base; non-nucleotides are encoded as 'A'.
#[inline]
const fn encode_lossy(b: u8) -> u8 {
    ENCODE[b as usize] & 3
}

/// A DNA k-mer of 1 to [`MAX_K`] bases, packed 2 bits per base into a `u128`.
///
/// The de Bruijn construction itself stores bare words; this type is a
/// self-describing view of one k-mer, as [`DeBruijn::kmers`](crate::DeBruijn::kmers)
/// returns them.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Kmer {
    /// The bases, 2 bits each, first base in the most significant position.
    code: u128,
    /// The number of bases, in `1..=MAX_K`.
    k: usize,
}

impl Debug for Kmer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let bytes = self.to_bytes();
        write!(f, "Kmer({})", String::from_utf8_lossy(&bytes))
    }
}

impl Kmer {
    /// Creates a k-mer from its bases (e.g. `b"ACGT"`), in either case.
    ///
    /// The encoding is lossy: any byte other than `A`, `C`, `G` or `T` (such
    /// as `N` or another IUPAC code) is read as `A`.
    ///
    /// # Errors
    /// Returns [`PanGraphXError::DeBruijn`] if `bases` is empty or longer
    /// than [`MAX_K`].
    #[inline]
    pub fn from_bases(bases: &[u8]) -> PanResult<Self> {
        validate_k(bases.len())?;
        let mut code: u128 = 0;
        for &b in bases {
            code = (code << 2) | u128::from(encode_lossy(b));
        }
        Ok(Self::from_word(code, bases.len()))
    }

    /// Wraps a word of `k` bases; `k` must already be validated.
    pub(super) const fn from_word(code: u128, k: usize) -> Self {
        Self { code, k }
    }

    /// The number of bases.
    #[must_use]
    pub const fn k(&self) -> usize {
        self.k
    }

    /// The bases packed 2 bits each (`A = 0`, `C = 1`, `G = 2`, `T = 3`),
    /// first base in the most significant position of the lowest `2 * k`
    /// bits. Codes of the same `k` order like the sequences.
    #[must_use]
    pub const fn code(&self) -> u128 {
        self.code
    }

    /// Computes the reverse complement of the k-mer.
    ///
    /// This reverses the order of bases and complements each base (A <-> T, C <-> G).
    #[inline]
    #[must_use]
    pub fn rev_comp(&self) -> Self {
        Self {
            code: rev_comp_word(self.code, self.k),
            k: self.k,
        }
    }

    /// Returns the canonical representation of the k-mer.
    ///
    /// The canonical form is defined as the lexicographically smaller sequence
    /// between the forward k-mer and its reverse complement.
    #[inline]
    #[must_use]
    pub fn canonical(&self) -> Self {
        let rc = self.rev_comp();
        if self.code <= rc.code { *self } else { rc }
    }

    /// The k-mer's bases, as uppercase ASCII.
    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        decode_word(self.code, self.k)
    }
}

impl Display for Kmer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let bytes = self.to_bytes();
        write!(f, "{}", String::from_utf8_lossy(&bytes))
    }
}

/// A k-mer annotated with its orientation relative to its canonical form.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct OrientedKmer {
    /// The canonical form of the k-mer.
    pub kmer: Kmer,
    /// `Forward` if the k-mer is spelled as `kmer`, `Reverse` if as its
    /// reverse complement.
    pub direction: Orientation,
}

impl Debug for OrientedKmer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let bytes = self.to_bytes();
        write!(
            f,
            "OrientedKmer{{Sequence {}, Orientation {}}}",
            String::from_utf8_lossy(&bytes),
            self.direction
        )
    }
}

impl OrientedKmer {
    /// Constructs an `OrientedKmer` from a raw integer code.
    ///
    /// Determines if the provided code corresponds to the Forward or Reverse
    /// canonical direction.
    fn from_code(code: u128, k: usize) -> Self {
        let raw = Kmer::from_word(code, k);
        let canonical = raw.canonical();
        let direction = Orientation::from(canonical.code != raw.code);
        Self {
            kmer: canonical,
            direction,
        }
    }

    /// Creates an oriented k-mer from its bases, as spelled; see
    /// [`Kmer::from_bases`] for how bases are read.
    ///
    /// # Errors
    /// Returns [`PanGraphXError::DeBruijn`] if `bases` is empty or longer
    /// than [`MAX_K`].
    #[inline]
    pub fn from_bases(bases: &[u8]) -> PanResult<Self> {
        let raw = Kmer::from_bases(bases)?;
        Ok(Self::from_code(raw.code, raw.k))
    }

    /// Builds the view of an internal spelled word.
    pub(crate) fn from_spelled<W: KmerWord>(spelled: Spelled<W>, k: usize) -> Self {
        Self {
            kmer: Kmer::from_word(spelled.canonical().to_u128(), k),
            direction: spelled.orientation(),
        }
    }

    /// The k-mer's bases as spelled, i.e. `kmer` in `direction`.
    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        if self.direction == Orientation::Forward {
            self.kmer.to_bytes()
        } else {
            self.kmer.rev_comp().to_bytes()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_k() {
        assert!(validate_k(0).is_err());
        assert!(validate_k(1).is_ok());
        assert!(validate_k(MAX_K).is_ok());
        assert!(validate_k(MAX_K + 1).is_err());
    }

    // --- Kmer Struct Tests ---

    #[test]
    fn test_kmer_round_trip() {
        let seq = b"ACGTACGT";
        let kmer = Kmer::from_bases(seq).unwrap();
        let output = kmer.to_bytes();
        assert_eq!(output, seq, "Round trip encoding/decoding failed");
    }

    #[test]
    fn test_kmer_rev_comp() {
        // Sequence: TTCG (T=3, T=3, C=1, G=2)
        // RC:       CGAA (C=1, G=2, A=0, A=0)
        let seq = b"TTCG";
        let kmer = Kmer::from_bases(seq).unwrap();
        let rc = kmer.rev_comp();

        assert_eq!(rc.to_bytes(), b"CGAA");
    }

    #[test]
    fn test_canonicalization() {
        // Case 1: Forward is smaller
        // AAAA (00000000) vs TTTT (11111111)
        let kmer_fwd = Kmer::from_bases(b"AAAA").unwrap();
        assert_eq!(kmer_fwd.canonical().to_bytes(), b"AAAA");

        // Case 2: Reverse is smaller
        // TTTT vs AAAA
        let kmer_rev = Kmer::from_bases(b"TTTT").unwrap();
        assert_eq!(kmer_rev.canonical().to_bytes(), b"AAAA");

        // Case 3: Mixed
        // TGCA (T=3, G=2, C=1, A=0) -> RC = TGCA
        // This is a palindrome
        let palindrome = Kmer::from_bases(b"TGCA").unwrap();
        assert_eq!(palindrome.canonical().to_bytes(), b"TGCA");
    }

    #[test]
    fn test_kmer_length_limits() {
        assert!(Kmer::from_bases(b"").is_err());
        assert!(Kmer::from_bases(&[b'C'; MAX_K + 1]).is_err());
        assert!(Kmer::from_bases(&[b'C'; 70]).is_err());

        let bases: Vec<u8> = b"ACGT".iter().copied().cycle().take(MAX_K).collect();
        let kmer = Kmer::from_bases(&bases).unwrap();
        assert_eq!(kmer.k(), MAX_K);
        assert_eq!(kmer.to_bytes(), bases);
        assert_eq!(kmer.rev_comp().rev_comp(), kmer);
    }

    #[test]
    fn test_kmer_code_layout() {
        // First base in the most significant position: C=01, A=00, T=11.
        assert_eq!(Kmer::from_bases(b"CAT").unwrap().code(), 0b01_00_11);
        // Lossy: non-ACGT bytes read as A; lowercase as uppercase.
        assert_eq!(Kmer::from_bases(b"cNt").unwrap().to_bytes(), b"CAT");
    }

    // --- OrientedKmer Tests ---

    #[test]
    fn test_oriented_kmer_length_limits() {
        assert!(OrientedKmer::from_bases(&[b'A'; 64]).is_err());
        assert!(OrientedKmer::from_bases(&[b'A'; MAX_K]).is_ok());
    }

    #[test]
    fn test_orientation_detection() {
        // "AAAA" is canonical (smaller than TTTT), so it should be Forward
        let ok_fwd = OrientedKmer::from_bases(b"AAAA").unwrap();
        assert_eq!(ok_fwd.direction, Orientation::Forward);
        assert_eq!(ok_fwd.kmer.to_bytes(), b"AAAA");

        // "TTTT" is NOT canonical (larger than AAAA), so it should be Reverse
        // The stored kmer should be the canonical one (AAAA)
        let ok_rev = OrientedKmer::from_bases(b"TTTT").unwrap();
        assert_eq!(ok_rev.direction, Orientation::Reverse);
        assert_eq!(ok_rev.kmer.to_bytes(), b"AAAA");
    }
}
