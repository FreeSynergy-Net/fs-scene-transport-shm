//! The whole way without a GPU: create, share, release, adopt, write, read; and what is refused.
//! One test function, so no other test reuses a descriptor number while this one looks at it.

use fs_scene_transport_shm::{Block, Handle, Rows, SUPPORTED, View};

/// What `View::copy_to` hands out and refuses.
fn copied_out(block: &mut Block, view: &View) {
    let mut picture: [u8; 32] = std::array::from_fn(|i| u8::try_from(i).expect("small"));
    assert!(block.write(&picture));
    assert_eq!(view.len(), 32);
    // Every start and length, so that the ends off a machine word are read too.
    for start in 0..=32 {
        for end in start..=32 {
            let mut copy = vec![0xff; end - start];
            assert!(view.copy_to(start, &mut copy));
            assert_eq!(copy, picture[start..end], "{start}..{end}");
        }
    }
    picture.fill(0xff);
    for start in [1, 33, usize::MAX] {
        assert!(!view.copy_to(start, &mut picture), "outside the block");
    }
    assert_eq!(picture, [0xff; 32], "nothing was written");
}

#[test]
fn create_share_adopt_write_read_and_refusals() {
    assert_eq!(
        Rows::checked(4, 2, 16, 32).map(|r| (r.row, r.size)),
        Some((16, 32))
    );
    for (width, height, stride, size) in [
        (4, 2, 8, 16),
        (4, 2, 16, 31),
        (0, 2, 16, 32),
        (4, 2, u64::MAX, 32),
        (4, u32::MAX, 1 << 40, 32),
    ] {
        assert_eq!(Rows::checked(width, height, stride, size), None);
    }
    assert_eq!(Rows::tight(4, 2), Rows::checked(4, 2, 16, 32));
    for (width, height) in [(0, 2), (4, 0), (u32::MAX, u32::MAX), (1 << 16, 1 << 16)] {
        assert_eq!(Rows::tight(width, height), None);
    }
    if !SUPPORTED {
        return;
    }
    let mut block = Block::new(32).expect("block");
    let number = block.share().expect("share").release();
    // SAFETY: released just above, taken once.
    let handle = unsafe { Handle::adopt(number) }.expect("a handle");
    let view = View::open(handle, 32).expect("view");
    assert!(!block.write(&[1; 31]), "wrong length");
    assert!(block.write(&[7; 32]));
    copied_out(&mut block, &view);
    assert!(
        View::open(block.share().expect("share"), 33_000).is_err(),
        "too small"
    );
    // SAFETY: neither number is a handle, so nothing is taken over.
    assert!(unsafe { Handle::adopt(0) }.is_none() && unsafe { Handle::adopt(-1) }.is_none());

    #[cfg(windows)]
    {
        use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
        use windows_sys::Win32::System::Memory::{FILE_MAP_READ, FILE_MAP_WRITE, MapViewOfFile};

        let number = block.share().expect("share").release();
        let address = usize::try_from(number).expect("a handle value");
        // SAFETY: released just above, taken once.
        let shared =
            unsafe { OwnedHandle::from_raw_handle(std::ptr::with_exposed_provenance_mut(address)) };
        // SAFETY: only asks for views; they are checked for null, never used, and end with the test process.
        let (read, write) = unsafe {
            (
                MapViewOfFile(shared.as_raw_handle(), FILE_MAP_READ, 0, 0, 32),
                MapViewOfFile(shared.as_raw_handle(), FILE_MAP_WRITE, 0, 0, 32),
            )
        };
        let why = std::io::Error::last_os_error().kind();
        assert!(!read.Value.is_null(), "the handle is good for reading");
        assert!(write.Value.is_null(), "a receiver cannot map for writing");
        assert_eq!(why, std::io::ErrorKind::PermissionDenied);
    }

    #[cfg(target_os = "linux")]
    {
        use std::io::{ErrorKind, Write};
        use std::os::fd::IntoRawFd;
        let shared = block.share().expect("share").release();
        let path = format!("/proc/self/fd/{shared}");
        // Open for reading AND writing: only then is a writable mapping refused by the seal and not by the open mode.
        let mut open_rw = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(&path)
            .expect("the block opens for reading and writing");
        // SAFETY: a mapping that is expected to fail and is never used.
        let writable = unsafe { memmap2::MmapMut::map_mut(&open_rw) };
        assert_eq!(
            writable.err().map(|e| e.kind()),
            Some(ErrorKind::PermissionDenied),
            "a receiver cannot map for writing"
        );
        assert_eq!(
            open_rw.write(&[0]).err().map(|e| e.kind()),
            Some(ErrorKind::PermissionDenied),
            "nor write"
        );
        assert_eq!(
            rustix::fs::fcntl_add_seals(&open_rw, rustix::fs::SealFlags::WRITE),
            Err(rustix::io::Errno::PERM),
            "nor add a seal"
        );
        // SAFETY: released above, taken once.
        drop(unsafe { Handle::adopt(shared) });

        let flags = rustix::fs::MemfdFlags::CLOEXEC;
        let unsealed = std::fs::File::from(rustix::fs::memfd_create("open", flags).expect("memfd"));
        unsealed.set_len(32).expect("length");
        // SAFETY: given up here, taken once.
        let handle = unsafe { Handle::adopt(i64::from(unsealed.into_raw_fd())) }.expect("handle");
        assert!(View::open(handle, 32).is_err(), "not sealed");

        let number = block.share().expect("share").release();
        let path = format!("/proc/self/fd/{number}");
        // SAFETY: released just above, taken once.
        drop(unsafe { Handle::adopt(number) });
        assert!(std::fs::read_link(&path).is_err(), "closed on drop");
    }
}
