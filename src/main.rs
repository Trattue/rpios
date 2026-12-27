#![no_std]
#![no_main]

use core::{arch::asm, panic::PanicInfo, sync::atomic::Ordering};

use crate::io::{
    mini_uart::{UART_READY, init_uart},
    uart_serial::{UartSerial, read_byte},
};

mod boot;
mod io;

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    if UART_READY.load(Ordering::Relaxed) {
        println!("Kernel {}", info);
    }
    loop {
        unsafe { asm!("wfe") };
    }
}

fn main() {
    init_uart();

    println!("Hello World! 世界好！");
    loop {
        UartSerial.write_byte(read_byte()).unwrap();
    }
}
