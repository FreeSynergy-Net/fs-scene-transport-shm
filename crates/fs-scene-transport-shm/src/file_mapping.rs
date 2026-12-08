//! Pattern: Adapter – the shared block as a Windows file mapping backed by the page file.

use std::io;
use std::os::windows::io::{AsRawHandle, FromRawHandle, IntoRawHandle, OwnedHandle};

use windows_sys::Win32::Foundation::{DuplicateHandle, INVALID_HANDLE_VALUE};
use windows_sys::Win32::System::Memory::{
    CreateFileMappingW, FILE_MAP_ALL_ACCESS, FILE_MAP_READ, MEMORY_MAPPED_VIEW_ADDRESS,
    MapViewOfFile, PAGE_READWRITE, UnmapViewOfFile,
};
use windows_sys::Win32::System::Threading::GetCurrentProcess;

/// Whether this system has such a block.
pub const SUPPORTED: bool = true;

/// One mapped view and the mapping it belongs to.
struct Mapped {
    mapping: OwnedHandle,
    view: MEMORY_MAPPED_VIEW_ADDRESS,
    len: usize,
}

// SAFETY: the view is a plain memory range, used through `&self`/`&mut self` of its one owner and unmapped once.
unsafe impl Send for Mapped {}

impl Mapped {
    fn over(mapping: OwnedHandle, access: u32, len: usize) -> io::Result<Self> {
        // SAFETY: Windows refuses a view longer than the mapping; the view is checked for null and unmapped once, in `drop`.
        let view = unsafe { MapViewOfFile(mapping.as_raw_handle(), access, 0, 0, len) };
        if view.Value.is_null() {
            return Err(io::Error::last_os_error());
        }
        Ok(Self { mapping, view, len })
    }
}

impl Drop for Mapped {
    fn drop(&mut self) {
        // SAFETY: the view came from `MapViewOfFile` and is unmapped only here.
        unsafe { UnmapViewOfFile(self.view) };
    }
}

/// The creating side: a block and its writable view.
pub struct Block(Mapped);

/// A handle on its way to the other side; closed if it is dropped.
pub struct Handle(OwnedHandle);

impl Handle {
    /// Give up ownership: whoever receives the number closes it.
    pub fn release(self) -> i64 {
        self.0.into_raw_handle() as i64
    }

    /// Take over the number of a ticket. `None` for a number that cannot be a handle.
    ///
    /// # Safety
    /// The caller owns this handle (the ticket moved it here) and takes it over exactly once.
    pub unsafe fn adopt(number: i64) -> Option<Self> {
        let address = usize::try_from(number).ok().filter(|n| *n != 0)?;
        let raw = std::ptr::with_exposed_provenance_mut(address);
        // SAFETY: promised by the caller.
        Some(Self(unsafe { OwnedHandle::from_raw_handle(raw) }))
    }
}

impl Block {
    /// A new block of `len` bytes.
    ///
    /// # Errors
    /// What the system says.
    pub fn new(len: usize) -> io::Result<Self> {
        let size = len as u64;
        let half = |bits: u64| u32::try_from(bits).map_err(io::Error::other);
        let (high, low) = (half(size >> 32)?, half(size & u64::from(u32::MAX))?);
        // SAFETY: an unnamed mapping of the page file; no pointer argument is read (both are null).
        let raw = unsafe {
            CreateFileMappingW(
                INVALID_HANDLE_VALUE,
                std::ptr::null(),
                PAGE_READWRITE,
                high,
                low,
                std::ptr::null(),
            )
        };
        if raw.is_null() {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: `raw` is a new handle that nobody else owns.
        let mapping = unsafe { OwnedHandle::from_raw_handle(raw) };
        Mapped::over(mapping, FILE_MAP_ALL_ACCESS, len).map(Self)
    }

    /// Copy a picture in. `false`: the length is not that of the block, nothing was written.
    pub fn write(&mut self, bytes: &[u8]) -> bool {
        let fits = bytes.len() == self.0.len;
        if fits {
            // SAFETY: the view is `len` bytes long and cannot overlap a Rust slice; one side touches a buffer at a time.
            unsafe {
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), self.0.view.Value.cast(), self.0.len);
            }
        }
        fits
    }

    /// A second handle to the same block, to hand over. It carries the right to read and no other.
    ///
    /// The block has no name and no access list, so Windows does not stop a hostile receiver from duplicating the
    /// handle into a stronger one; the reduced right guards against mistakes, not against such a receiver.
    ///
    /// # Errors
    /// What the system says.
    pub fn share(&self) -> io::Result<Handle> {
        let mut copy = std::ptr::null_mut();
        // SAFETY: the pseudo handle of this process needs no closing; the source handle is live while `self` is, and
        // `copy` is a valid place for the new one. Not inheritable, and no option that would keep the source rights.
        let done = unsafe {
            let process = GetCurrentProcess();
            let source = self.0.mapping.as_raw_handle();
            DuplicateHandle(process, source, process, &raw mut copy, FILE_MAP_READ, 0, 0)
        };
        if done == 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: a new handle that nobody else owns.
        Ok(Handle(unsafe { OwnedHandle::from_raw_handle(copy) }))
    }
}

/// The receiving side: a read-only view.
pub struct View(Mapped);

impl View {
    /// Map `len` bytes of the block behind `handle` read-only. The handle is closed with the view.
    ///
    /// # Errors
    /// The block is smaller than `len` or cannot be mapped.
    pub fn open(handle: Handle, len: usize) -> io::Result<Self> {
        Mapped::over(handle.0, FILE_MAP_READ, len).map(Self)
    }

    /// Bytes of the view.
    #[allow(clippy::len_without_is_empty)] // a block is never empty
    pub fn len(&self) -> usize {
        self.0.len
    }

    /// Copy `to.len()` bytes from `offset` on out of the block. `false`: they are not all inside it, nothing was written.
    pub fn copy_to(&self, offset: usize, to: &mut [u8]) -> bool {
        let fits = crate::volatile::inside(self.0.len, offset, to.len());
        if fits {
            let from = self.0.view.Value.cast::<u8>().cast_const();
            // SAFETY: the range is inside the view of `len` readable bytes, which lives as long as `self`; `to` is a Rust
            // slice and so cannot be part of the view.
            unsafe { crate::volatile::copy(from.add(offset), to) };
        }
        fits
    }
}
