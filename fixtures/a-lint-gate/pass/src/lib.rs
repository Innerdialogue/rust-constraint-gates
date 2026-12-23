//! Lint-gate fixture (passing side): a small, fully documented, safe buffer reader.
//!
//! The crate manifest turns three rustc lints into hard gates via `[lints.rust]`:
//! `unsafe_code = "forbid"`, `missing_docs = "deny"`, `unused_must_use = "deny"`.

/// A borrowed view over a byte buffer with bounds-checked reads.
#[derive(Debug, Clone, Copy)]
pub struct Buffer<'a> {
    bytes: &'a [u8],
}

impl<'a> Buffer<'a> {
    /// Wraps `bytes` without copying.
    pub fn new(bytes: &'a [u8]) -> Self {
        Buffer { bytes }
    }

    /// Returns the byte at `index`, or `None` if it is out of range.
    pub fn get(&self, index: usize) -> Option<u8> {
        self.bytes.get(index).copied()
    }

    /// Returns the number of bytes in the buffer.
    #[must_use]
    pub fn len(&self) -> usize {
        self.bytes.len()
    }

    /// Returns `true` if the buffer contains no bytes.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }

    /// Returns the sum of every byte, widened to avoid overflow.
    #[must_use]
    pub fn checksum(&self) -> u32 {
        self.bytes.iter().map(|&b| u32::from(b)).sum()
    }
}

/// Returns the checksum of `bytes`, using the `#[must_use]` result.
pub fn checksum_of(bytes: &[u8]) -> u32 {
    let buffer = Buffer::new(bytes);
    let _ = buffer.len();
    buffer.checksum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_in_range_and_rejects_out_of_range() {
        let buffer = Buffer::new(&[10, 20, 30]);
        assert_eq!(buffer.get(1), Some(20));
        assert_eq!(buffer.get(3), None);
    }

    #[test]
    fn reports_length_and_emptiness() {
        assert_eq!(Buffer::new(&[1, 2]).len(), 2);
        assert!(Buffer::new(&[]).is_empty());
        assert!(!Buffer::new(&[1]).is_empty());
    }

    #[test]
    fn checksum_matches_manual_sum() {
        assert_eq!(checksum_of(&[1, 2, 250]), 253);
        assert_eq!(checksum_of(&[]), 0);
    }
}
