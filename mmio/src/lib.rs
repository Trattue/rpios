#![cfg_attr(not(test), no_std)]

pub use mmio_macro::{Mmio, MmioRead, MmioReadWrite, MmioWrite};

pub trait MmioReadable {
    unsafe fn read(ptr: *const Self) -> Self;
}

pub trait MmioWriteable {
    unsafe fn write(ptr: *mut Self, val: Self);
}

#[repr(transparent)]
pub struct Mmio<T>(pub *mut T);

impl<T: MmioReadable> Mmio<T> {
    pub fn read(self) -> T {
        unsafe { T::read(self.0) }
    }
}

impl<T: MmioWriteable> Mmio<T> {
    pub fn write(self, val: T) {
        unsafe {
            T::write(self.0, val);
        }
    }
}
