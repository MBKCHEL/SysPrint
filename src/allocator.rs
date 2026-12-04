use std::{
    alloc::{GlobalAlloc, System},
    fmt,
    sync::atomic::{AtomicUsize, Ordering::Relaxed}
};

static ALLOC_OP: AtomicUsize = AtomicUsize::new(0);
static DEALLOC_OP: AtomicUsize = AtomicUsize::new(0);
static REALLOC_OP: AtomicUsize = AtomicUsize::new(0);

pub struct Allocator;

unsafe impl GlobalAlloc for Allocator {
    unsafe fn alloc(&self, layout: std::alloc::Layout) -> *mut u8 {
        let ptr = unsafe {
            System::alloc(&System, layout)
        };
        ALLOC_OP.fetch_add(1, Relaxed);
        ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: std::alloc::Layout) {
        unsafe { System::dealloc(&System, ptr, layout) };
        DEALLOC_OP.fetch_add(1, Relaxed);
    }

    unsafe fn alloc_zeroed(&self, layout: std::alloc::Layout) -> *mut u8 {
        let ptr = unsafe {
            System::alloc_zeroed(&System, layout)
        };
        ALLOC_OP.fetch_add(1, Relaxed);
        ptr
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: std::alloc::Layout, new_size: usize) -> *mut u8 {
        let new_ptr = unsafe {
            System::realloc(&System, ptr, layout, new_size)
        };
        REALLOC_OP.fetch_add(1, Relaxed);
        new_ptr
    }
}

#[derive(Debug)]
pub struct Snapshot {
    alloc_op: usize,
    dealloc_op: usize,
    realloc_op: usize,
}

impl Snapshot {
    pub fn new() -> Self {
        let alloc_op = ALLOC_OP.load(Relaxed);
        let dealloc_op = DEALLOC_OP.load(Relaxed);
        let realloc_op = REALLOC_OP.load(Relaxed);

        Self { alloc_op, dealloc_op, realloc_op }
    }

    pub fn sub(&self, rhs: &Self) -> Self {
        Self {
            alloc_op: self.alloc_op - rhs.alloc_op,
            dealloc_op: self.dealloc_op - rhs.dealloc_op,
            realloc_op: self.realloc_op - rhs.realloc_op
        }
    }
}

impl fmt::Display for Snapshot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "\x1b[1mAllocator Snapshot\x1b[0m")?;
        writeln!(
            f, "Alloc Op: {alloc:<7} DeAlloc Op: {dealloc:<7} ReAlloc Op: {realloc:<7} ",
            alloc = self.alloc_op, dealloc = self.dealloc_op, realloc = self.realloc_op, 
        )
    }
}