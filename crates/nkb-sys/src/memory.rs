//! Giving memory the program is done with back to the system.
//!
//! An allocator keeps what was freed for the next time. That is right for a
//! program that keeps working, and wrong for one whose large window has just
//! closed and that then stands in a corner for hours: the system counts the
//! memory as used all that time.

/// Asks every heap of the program to give back the pages nothing stands in.
///
/// `HeapSetInformation` with `HeapOptimizeResources` and no heap named does it
/// for the caches of all of them, and `HeapCompact` for the free blocks of the
/// program's own (Microsoft Learn). Both are requests: a heap that has nothing
/// to give, or a Windows that does not know the first one, changes nothing, so
/// there is no answer to report.
#[cfg(windows)]
pub fn give_back_unused() {
    use windows_sys::Win32::System::Memory::{
        GetProcessHeap, HeapCompact, HeapOptimizeResources, HeapSetInformation,
    };
    use windows_sys::Win32::System::SystemServices::HEAP_OPTIMIZE_RESOURCES_INFORMATION;

    let request = HEAP_OPTIMIZE_RESOURCES_INFORMATION {
        Version: 1,
        Flags: 0,
    };
    // `request` lives through the call, which reads as many bytes as it is told
    // the structure has. The heap handed to the second call is the program's
    // own, which exists as long as the program does.
    unsafe {
        HeapSetInformation(
            std::ptr::null_mut(),
            HeapOptimizeResources,
            (&raw const request).cast(),
            size_of::<HEAP_OPTIMIZE_RESOURCES_INFORMATION>(),
        );
        HeapCompact(GetProcessHeap(), 0);
    }
}

/// Nothing to ask elsewhere: what the allocators of macOS and Linux keep after
/// the large window has not been measured to matter.
#[cfg(not(windows))]
pub fn give_back_unused() {}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    /// The heap is asked while it is in use, and everything in it stands.
    #[test]
    fn what_is_in_use_stays_when_the_rest_goes_back() {
        let kept: Vec<Vec<u8>> = (0..200u8).map(|n| vec![n; 4096]).collect();
        drop(vec![1u8; 32 * 1024 * 1024]);
        give_back_unused();
        give_back_unused();
        for (n, part) in kept.iter().enumerate() {
            assert!(part.iter().all(|byte| usize::from(*byte) == n), "{n}");
        }
    }
}
