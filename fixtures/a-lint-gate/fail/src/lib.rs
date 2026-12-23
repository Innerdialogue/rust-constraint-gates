//! Lint-gate fixture (failing side): the same buffer reader after three
//! violations of the crate's `[lints.rust]` gates were introduced.
//!
//! 1. `unsafe_code = "forbid"`: an `unsafe` block reads through a raw pointer.
//! 2. `missing_docs = "deny"`: a public function has no doc comment.
//! 3. `unused_must_use = "deny"`: a `#[must_use]` result is discarded.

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

    /// Returns the byte at `index` through a raw pointer, or `None` if out of range.
    pub fn get(&self, index: usize) -> Option<u8> {
        if index < self.bytes.len() {
            // Violation 1: forbidden by `unsafe_code = "forbid"`.
            Some(unsafe { *self.bytes.as_ptr().add(index) })
        } else {
            None
        }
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

// Violation 2: public item without documentation.
pub fn checksum_of(bytes: &[u8]) -> u32 {
    let buffer = Buffer::new(bytes);
    // Violation 3: the `#[must_use]` result of `len` is discarded.
    buffer.len();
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
}
