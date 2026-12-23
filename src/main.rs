#![no_std]
#![no_main]

use core::{arch::asm, panic::PanicInfo};

use crate::io::{mini_uart::init_uart, uart_serial::read_char};

mod boot;
mod io;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    println!("Kernel {}", _info);
    loop {
        unsafe { asm!("wfe") };
    }
}

unsafe fn main() {
    init_uart();

    println!("Hello World!");
    loop {
        print!("{}", read_char());
    }
}
