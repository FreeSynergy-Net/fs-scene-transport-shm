//! Pattern: Adapter – one shared-memory block behind the same four types on every operating system, chosen at compile time.
//!
//! This is the ONE place that describes the ticket of transport [`CPU_SHARED`]; the exporting half (engine adapter) and the
//! importing half (host adapter) cite it.
//!
//! # The ticket
//! ONE handle, an operating system shared-memory block (Linux: a `memfd`; Windows: a file mapping), and the fields
//! [`FIELD_STRIDE`] (bytes from one row to the next) and [`FIELD_SIZE`] (bytes of the block). Width, height and format stand
//! in the spec of the swap set. Rows run top to bottom. The receiver of a ticket closes its handle and maps the block once
//! per swap set.
//!
//! # What the importer checks ([`Rows::checked`], [`View::open`])
//! `stride >= width * 4`, `size == stride * height` without overflow, `size <=` [`MAX_BLOCK`]. Linux: the block is sealed
//! against shrinking and growing and `fstat` says at least `size` bytes. Windows: a view of exactly `size` bytes maps. The
//! importer maps read-only. In split mode the engine process is the less trusted side.
//!
//! # What the receiver may do
//! Read, with [`View::copy_to`] into memory of its own. A view is never lent out as a slice: the creator of the block may
//! write at any time, whatever the contract says. Linux: the block is sealed, a writable mapping, a write and a further seal are refused. Windows: the shared
//! handle has the read right only (limit: see `Block::share`).
//!
//! Types: [`Block`] (create and write), [`Handle`] (a handle on its way), [`View`] (check and read), [`Rows`] (the layout).

#![deny(missing_docs)]
#![warn(clippy::pedantic)]
#![allow(clippy::must_use_candidate)]

mod rows;
#[cfg(any(target_os = "linux", target_os = "android", windows))]
mod volatile;

#[cfg(any(target_os = "linux", target_os = "android"))]
mod memfd;
#[cfg(any(target_os = "linux", target_os = "android"))]
pub use memfd::{Block, Handle, SUPPORTED, View};

#[cfg(windows)]
mod file_mapping;
#[cfg(windows)]
pub use file_mapping::{Block, Handle, SUPPORTED, View};

#[cfg(not(any(target_os = "linux", target_os = "android", windows)))]
mod absent;
#[cfg(not(any(target_os = "linux", target_os = "android", windows)))]
pub use absent::{Block, Handle, SUPPORTED, View};

pub use rows::{MAX_BLOCK, Rows};

/// Name of the transport.
pub const CPU_SHARED: &str = "cpu-shared";
/// Ticket field: bytes from one row to the next.
pub const FIELD_STRIDE: &str = "stride";
/// Ticket field: bytes of the block.
pub const FIELD_SIZE: &str = "size";
