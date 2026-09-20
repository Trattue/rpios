use crate::io::uart::{MmioUart, UART};

pub fn read_char() -> char {
    while UART.fr().read().rxfe() {}

    UART.dr().read().data() as char
}
