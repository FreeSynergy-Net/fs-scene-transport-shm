//! Pattern: Null Object – a system without a shared block here yet: the transport is not offered.

use std::io;

/// Whether this system has such a block.
pub const SUPPORTED: bool = false;

fn absent() -> io::Error {
    io::Error::other("no shared memory on this system")
}

/// Never exists here.
pub struct Block(std::convert::Infallible);
/// Never exists here.
pub struct Handle(std::convert::Infallible);
/// Never exists here.
pub struct View(std::convert::Infallible);

impl Block {
    /// # Errors
    /// Always.
    pub fn new(_: usize) -> io::Result<Self> {
        Err(absent())
    }

    /// Cannot be called.
    pub fn write(&mut self, _: &[u8]) -> bool {
        match self.0 {}
    }

    /// Cannot be called.
    ///
    /// # Errors
    /// Cannot be called.
    pub fn share(&self) -> io::Result<Handle> {
        match self.0 {}
    }
}

impl Handle {
    /// Cannot be called.
    pub fn release(self) -> i64 {
        match self.0 {}
    }

    /// # Safety
    /// Nothing is taken over here.
    pub unsafe fn adopt(_: i64) -> Option<Self> {
        None
    }
}

impl View {
    /// # Errors
    /// Always.
    pub fn open(handle: Handle, _: usize) -> io::Result<Self> {
        match handle.0 {}
    }

    /// Cannot be called.
    #[allow(clippy::len_without_is_empty)]
    pub fn len(&self) -> usize {
        match self.0 {}
    }

    /// Cannot be called.
    pub fn copy_to(&self, _: usize, _: &mut [u8]) -> bool {
        match self.0 {}
    }
}
