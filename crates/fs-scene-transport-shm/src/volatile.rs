//! Pattern: Adapter – bytes another process may be writing, read into memory of this process.
//!
//! There is never a `&[u8]` over a shared block: a reference promises the compiler that the bytes stand still, and the other side
//! need not keep that promise. Every byte is read once, volatile. Such a copy may be torn (parts of two pictures); it is never
//! used as anything but pixels.

const WORD: usize = size_of::<usize>();

/// Fill `to` from `from`.
///
/// # Safety
/// `from` is valid for reads of `to.len()` bytes and does not overlap `to`.
pub(crate) unsafe fn copy(from: *const u8, to: &mut [u8]) {
    let head = from.align_offset(WORD).min(to.len());
    let (head, rest) = to.split_at_mut(head);
    let mut at = 0;
    for byte in head {
        // SAFETY: `at` stays below the length promised by the caller.
        *byte = unsafe { from.add(at).read_volatile() };
        at += 1;
    }
    let (words, tail) = rest.as_chunks_mut::<WORD>();
    for word in words {
        // The cast is aligned: the head ended on a word boundary.
        #[allow(clippy::cast_ptr_alignment)]
        // SAFETY: `at + WORD` stays within the length promised by the caller.
        let value = unsafe { from.add(at).cast::<usize>().read_volatile() };
        *word = value.to_ne_bytes();
        at += WORD;
    }
    for byte in tail {
        // SAFETY: `at` stays below the length promised by the caller.
        *byte = unsafe { from.add(at).read_volatile() };
        at += 1;
    }
}

/// `true` if `count` bytes from `offset` lie inside a block of `len` bytes.
pub(crate) fn inside(len: usize, offset: usize, count: usize) -> bool {
    offset.checked_add(count).is_some_and(|end| end <= len)
}
