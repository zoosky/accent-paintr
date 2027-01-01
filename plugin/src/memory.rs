//! Counts the memory in use, so that a script with too many lists gives an error with its line. Without it,
//! Accent would stop the plugin.

use std::{
    alloc::{GlobalAlloc, Layout, System},
    sync::atomic::{AtomicUsize, Ordering::Relaxed},
};

/// Accent gives a plugin 64 MiB. The picture still has to be written after the script.
const MOST: usize = 32 << 20;

static USED: AtomicUsize = AtomicUsize::new(0);

struct Counting;

#[global_allocator]
static MEMORY: Counting = Counting;

// SAFETY: this only counts, and leaves everything else to the system.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let memory = unsafe { System.alloc(layout) };
        if !memory.is_null() {
            USED.fetch_add(layout.size(), Relaxed);
        }
        memory
    }

    unsafe fn dealloc(&self, memory: *mut u8, layout: Layout) {
        unsafe { System.dealloc(memory, layout) };
        USED.fetch_sub(layout.size(), Relaxed);
    }

    unsafe fn realloc(&self, memory: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        let new = unsafe { System.realloc(memory, layout, size) };
        if !new.is_null() {
            USED.fetch_add(size, Relaxed);
            USED.fetch_sub(layout.size(), Relaxed);
        }
        new
    }
}

/// Whether a script has to stop.
pub fn is_full() -> bool {
    USED.load(Relaxed) > MOST
}
