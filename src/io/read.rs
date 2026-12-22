use crate::io::mini_uart::{MINI_UART, MmioMiniUart};

pub fn read_char() -> char {
    while !MINI_UART.lsr().read().data_ready() {}

    MINI_UART.io().read().data() as char
}
