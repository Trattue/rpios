use crate::io::{MmioDataRegister, MmioFlagRegister, MmioUart, UART};

pub fn read_char() -> char {
    while unsafe { UART.fr().value().read() } & (1 << 4) > 0 {}

    unsafe { UART.dr().value().read() as u8 as char }
}
