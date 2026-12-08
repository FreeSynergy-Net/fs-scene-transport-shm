//! Pattern: Adapter – the shared block as a Linux `memfd`, mapped with `memmap2`.

use std::fs::File;
use std::io;
use std::os::fd::{FromRawFd, IntoRawFd, OwnedFd};

use memmap2::{MmapMut, MmapOptions, MmapRaw};
use rustix::fs::{MemfdFlags, SealFlags, fcntl_add_seals, fcntl_get_seals, memfd_create};
use rustix::io::Errno;

/// Whether this system has such a block.
pub const SUPPORTED: bool = true;

/// Name of the memory file, seen only in the system's own lists.
const NAME: &str = "fs-scene-frame";

/// The creating side: a block and its writable view.
pub struct Block {
    file: File,
    map: MmapMut,
}

/// A handle on its way to the other side; closed if it is dropped.
pub struct Handle(OwnedFd);

impl Handle {
    /// Give up ownership: whoever receives the number closes it.
    pub fn release(self) -> i64 {
        i64::from(self.0.into_raw_fd())
    }

    /// Take over the number of a ticket. `None` for a number that cannot be a handle of ours (0, 1, 2 are never taken).
    ///
    /// # Safety
    /// The caller owns this descriptor (the ticket moved it here) and takes it over exactly once.
    pub unsafe fn adopt(number: i64) -> Option<Self> {
        let fd = i32::try_from(number).ok().filter(|fd| *fd > 2)?;
        // SAFETY: promised by the caller.
        Some(Self(unsafe { OwnedFd::from_raw_fd(fd) }))
    }
}

/// A memory file that takes seals and can never be executed. Kernels before 6.3 do not know the second flag and say
/// `EINVAL`; they get the file without it.
fn sealable() -> rustix::io::Result<OwnedFd> {
    let flags = MemfdFlags::CLOEXEC | MemfdFlags::ALLOW_SEALING;
    match memfd_create(NAME, flags | MemfdFlags::NOEXEC_SEAL) {
        Err(Errno::INVAL) => memfd_create(NAME, flags),
        made => made,
    }
}

impl Block {
    /// A new block of `len` bytes, sealed: its size is fixed and nobody but this mapping can write to it.
    ///
    /// # Errors
    /// What the system says.
    pub fn new(len: usize) -> io::Result<Self> {
        let file = File::from(sealable()?);
        file.set_len(len as u64)?;
        // Nobody can shrink the file under a mapping.
        fcntl_add_seals(&file, SealFlags::SHRINK | SealFlags::GROW)?;
        // SAFETY: the size is sealed, so the mapping stays backed; the contract lets only one side touch a buffer at a time.
        let map = unsafe { MmapMut::map_mut(&file)? };
        // From here on a receiver can map only read-only and cannot add seals of its own.
        fcntl_add_seals(&file, SealFlags::FUTURE_WRITE | SealFlags::SEAL)?;
        Ok(Self { file, map })
    }

    /// Copy a picture in. `false`: the length is not that of the block, nothing was written.
    pub fn write(&mut self, bytes: &[u8]) -> bool {
        let fits = bytes.len() == self.map.len();
        if fits {
            self.map.copy_from_slice(bytes);
        }
        fits
    }

    /// A second handle to the same block, to hand over.
    ///
    /// # Errors
    /// What the system says.
    pub fn share(&self) -> io::Result<Handle> {
        Ok(Handle(self.file.try_clone()?.into()))
    }
}

/// The receiving side: a read-only view.
pub struct View(MmapRaw);

impl View {
    /// Check the block behind `handle` and map `len` bytes of it read-only. The handle is closed either way.
    ///
    /// # Errors
    /// The block is not sealed against shrinking and growing, is smaller than `len`, or cannot be mapped.
    pub fn open(handle: Handle, len: usize) -> io::Result<Self> {
        let file = File::from(handle.0);
        // A block that can shrink would turn a read into a fatal signal.
        if !fcntl_get_seals(&file)?.contains(SealFlags::SHRINK | SealFlags::GROW) {
            return Err(io::Error::other(
                "the block is not sealed against a change of size",
            ));
        }
        if file.metadata()?.len() < len as u64 {
            return Err(io::Error::other(
                "the block is smaller than the ticket says",
            ));
        }
        // A raw mapping: no reference to these bytes is ever made, the other process may write them.
        let map = MmapOptions::new().len(len).map_raw_read_only(&file)?;
        Ok(Self(map))
    }

    /// Bytes of the view.
    #[allow(clippy::len_without_is_empty)] // a block is never empty
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Copy `to.len()` bytes from `offset` on out of the block. `false`: they are not all inside it, nothing was written.
    pub fn copy_to(&self, offset: usize, to: &mut [u8]) -> bool {
        let fits = crate::volatile::inside(self.len(), offset, to.len());
        if fits {
            // SAFETY: the range is inside the mapping, which lives as long as `self` and whose size is sealed; `to` is a
            // Rust slice and so cannot be part of the mapping.
            unsafe { crate::volatile::copy(self.0.as_ptr().add(offset), to) };
        }
        fits
    }
}
