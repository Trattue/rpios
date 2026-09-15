#![cfg_attr(not(test), no_std)]

pub use mmio_macro::Mmio;

use core::marker::Sized;

#[repr(transparent)]
pub struct Mmio<T>(pub *mut T);

pub trait MmioValue: Sized {
    unsafe fn read(ptr: *const Self) -> Self;
    unsafe fn write(ptr: *mut Self, val: Self);
}

macro_rules! impl_mmio_value {
    ($($ty:ty),*) => {
        $(
            impl MmioValue for $ty {
                unsafe fn read(ptr: *const Self) -> Self { unsafe { ptr.read_volatile() } }
                unsafe fn write(ptr: *mut Self, val: Self) { unsafe { ptr.write_volatile(val) } }
            }
        )*
    };
}

impl_mmio_value!(u8, u16, u32, u64, i8, i16, i32, i64, bool, char);

impl<T: MmioValue> Mmio<T> {
    pub fn read(self) -> T {
        unsafe { T::read(self.0) }
    }

    pub fn write(self, val: T) {
        unsafe { T::write(self.0, val) };
    }
}
