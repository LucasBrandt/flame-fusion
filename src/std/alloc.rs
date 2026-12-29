use std::fmt;
use std::ptr::{self, NonNull};

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct AllocError;

impl std::error::Error for AllocError {}

impl fmt::Display for AllocError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("memory allocation failed")
    }
}

pub unsafe trait Allocator {
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError>;

    fn allocate_zeroed(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        let p = self.allocate(layout)?;
        unsafe { (p.as_ptr() as *mut u8).write_bytes(0, p.len()) }
        Ok(p)
    }

    unsafe fn deallocate(&self, p: NonNull<u8>, layout: Layout);

    unsafe fn grow(&self, p: NonNull<u8>, old_layout: Layout, new_layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        debug_assert!(new_layout.size() >= old_layout.size(), "`new_layout.size()` must be greater than or equal to `old_layout.size()`");
        let q = self.allocate(new_layout)?;
        unsafe {
            ptr::copy_nonoverlapping(p.as_ptr(), q.as_ptr() as *mut u8, old_layout.size());
            self.deallocate(p, old_layout);
        }
        Ok(q)
    }

    unsafe fn grow_zeroed(&self, p: NonNull<u8>, old_layout: Layout, new_layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        debug_assert!(new_layout.size() >= old_layout.size(), "`new_layout.size()` must be greater than or equal to `old_layout.size()`");
        let q = self.allocate_zeroed(new_layout)?;
        unsafe {
            ptr::copy_nonoverlapping(p.as_ptr(), q.as_ptr() as *mut u8, old_layout.size());
            self.deallocate(p, old_layout);
        }
        Ok(q)
    }

    unsafe fn shrink(&self, p: NonNull<u8>, old_layout: Layout, new_layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        debug_assert!(new_layout.size() <= old_layout.size(), "`new_layout.size()` must be smaller than or equal to `old_layout.size()`");
        let q = self.allocate(new_layout)?;
        unsafe {
            ptr::copy_nonoverlapping(p.as_ptr(), q.as_ptr() as *mut u8, new_layout.size());
            self.deallocate(p, old_layout);
        }
        Ok(q)
    }
}

macro_rules! through {
    ($($to:ty),*) => {
        $(unsafe impl<A: Allocator + ?Sized> Allocator for $to {
            fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
                (**self).allocate(layout)
            }

            fn allocate_zeroed(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
                (**self).allocate_zeroed(layout)
            }

            unsafe fn deallocate(&self, p: NonNull<u8>, layout: Layout) {
                (**self).deallocate(p, layout)
            }

            unsafe fn grow(&self, p: NonNull<u8>, old_layout: Layout, new_layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
                (**self).grow(p, old_layout, new_layout)
            }

            unsafe fn grow_zeroed(&self, p: NonNull<u8>, old_layout: Layout, new_layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
                (**self).grow_zeroed(p, old_layout, new_layout)
            }

            unsafe fn shrink(&self, p: NonNull<u8>, old_layout: Layout, new_layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
                (**self).shrink(p, old_layout, new_layout)
            }
        })*
    };
}

through!(&A, &mut A, Box<A>, Rc<A>, Arc<A>);

macro_rules! of_ruby {
    ($($to:ident),*) => {
        $(unsafe impl Allocator for $to {
            #[rb("Rust.allocate($1)")]
            fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError>;
            #[rb("Rust.dealloc($1)")]
            unsafe fn deallocate(&self, p: NonNull<u8>, layout: Layout);
            #[rb("Rust.allocate_zeroed($1)")]
            fn allocate_zeroed(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError>;
            #[rb("Rust.regrow($1, $3)")]
            unsafe fn grow(&self, p: NonNull<u8>, old_layout: Layout, new_layout: Layout) -> Result<NonNull<[u8]>, AllocError>;
            #[rb("Rust.regrow($1, $3)")]
            unsafe fn shrink(&self, p: NonNull<u8>, old_layout: Layout, new_layout: Layout) -> Result<NonNull<[u8]>, AllocError>;
        })*
    };
}

of_ruby!(Global, System);
