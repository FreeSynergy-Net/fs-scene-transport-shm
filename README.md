# FreeSynergy scene transport — pictures through shared memory

**A small building block that carries a finished 3D picture from the part that draws it to the part that shows it.**

A 3D engine and the program window are separate parts in FreeSynergy. The simplest way between them is a block of memory both can see: the engine writes a picture in, the window reads it. This library is that block, used by both sides, so there is one copy of the delicate code.

## What it can do today

- Linux: a sealed memory file whose size cannot change, that the receiver can only read and that cannot be executed (kernels from 6.3).
- Windows: a file mapping; the handle that is passed on carries read rights only.
- Checks the numbers a receiver is told (width, height, row length, size) before it maps anything.
- Other systems: it says that it has no shared memory there.

## What it will not do

No drawing, no engine, no window, no network. It moves bytes between two processes on one machine.

## Known limit

On Windows the block has no name and no access list, so a hostile receiver could ask Windows for a handle with more rights again. Closing this is open work before the two parts run as separate processes.

## For developers

- Crate `fs-scene-transport-shm`; transport name `cpu-shared`. The ticket is described at the top of `crates/fs-scene-transport-shm/src/lib.rs`.
- Types: `Block` (create, write, share), `Handle` (on its way), `View` (check, copy out), `Rows` (checked layout).
- Dependencies: `memmap2`, `rustix`, `windows-sys`. Tests need no graphics device.
- A library: no `Cargo.lock` is committed.

## Part of FreeSynergy

FreeSynergy is a family of programs that are free for everyone, forever, and that keep your data yours. Documentation and manifesto: [fs-documentation](https://github.com/FreeSynergy-Net/fs-documentation).

This repository is written with the help of AI (Claude by Anthropic).

Licence: MIT OR Apache-2.0.
