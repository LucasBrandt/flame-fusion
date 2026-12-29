use std::ops::{Deref, DerefMut};

pub struct DropGuard<T, F: FnOnce(T)> {
    inner: Option<T>,
    f: Option<F>,
}

impl<T, F: FnOnce(T)> DropGuard<T, F> {
    pub fn new(inner: T, f: F) -> DropGuard<T, F> {
        DropGuard { inner: Some(inner), f: Some(f) }
    }

    pub fn dismiss(guard: DropGuard<T, F>) -> T {
        let mut guard = guard;
        let inner = guard.inner.take().unwrap();
        let f = guard.f.take();
        drop(f);
        inner
    }
}

impl<T, F: FnOnce(T)> Deref for DropGuard<T, F> {
    type Target = T;
    fn deref(&self) -> &T {
        self.inner.as_ref().unwrap()
    }
}

impl<T, F: FnOnce(T)> DerefMut for DropGuard<T, F> {
    fn deref_mut(&mut self) -> &mut T {
        self.inner.as_mut().unwrap()
    }
}

impl<T, F: FnOnce(T)> Drop for DropGuard<T, F> {
    fn drop(&mut self) {
        if let (Some(x), Some(f)) = (self.inner.take(), self.f.take()) {
            f(x);
        }
    }
}
