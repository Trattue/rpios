#![no_std]
#![no_main]

use core::{arch::asm, panic::PanicInfo};

mod boot;
mod print;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    println!("Kernel {}", _info);
    loop {
        unsafe { asm!("wfe") };
    }
}

unsafe fn main() {
    println!("Hello World!");
    panic!();
}
