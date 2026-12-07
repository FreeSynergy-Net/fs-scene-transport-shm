//! Pattern: Value Object – the checked layout of one buffer.

/// Largest block taken over: a full 8K picture is about 133 MB.
pub const MAX_BLOCK: u64 = 256 * 1024 * 1024;

/// Rows of a buffer that fit together, in bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rows {
    /// Bytes of the pixels of one row (`width * 4`).
    pub row: usize,
    /// Bytes from one row to the next.
    pub stride: usize,
    /// Rows.
    pub height: usize,
    /// Bytes of the block.
    pub size: usize,
}

impl Rows {
    /// The layout the creating side uses: rows without padding. `None` for an empty picture or one above [`MAX_BLOCK`].
    pub fn tight(width: u32, height: u32) -> Option<Self> {
        let stride = u64::from(width).checked_mul(4)?;
        let size = stride.checked_mul(u64::from(height))?;
        Self::checked(width, height, stride, size)
    }

    /// `None` if the numbers of a ticket do not fit the picture.
    pub fn checked(width: u32, height: u32, stride: u64, size: u64) -> Option<Self> {
        let row = u64::from(width).checked_mul(4)?;
        let all = stride.checked_mul(u64::from(height))?;
        if width == 0 || height == 0 || stride < row || size != all || size > MAX_BLOCK {
            return None;
        }
        Some(Self {
            row: usize::try_from(row).ok()?,
            stride: usize::try_from(stride).ok()?,
            height: usize::try_from(height).ok()?,
            size: usize::try_from(size).ok()?,
        })
    }
}
