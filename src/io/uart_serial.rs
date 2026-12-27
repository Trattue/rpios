use core::fmt::{Result, Write};

use crate::io::mini_uart::{MINI_UART, MiniUartIoRegister, MmioMiniUartRegisters};

pub struct UartSerial;

impl Write for UartSerial {
    fn write_str(&mut self, s: &str) -> Result {
        for b in s.bytes() {
            self.write_byte(b)?;
        }

        Ok(())
    }
}

impl UartSerial {
    pub fn write_byte(&mut self, b: u8) -> Result {
        while !MINI_UART.lsr().read().transmitter_not_full() {}

        // Reading pops from the receive FIFO, so we should only write to the
        // register
        let io = MiniUartIoRegister::ZERO.with_transmit_data(b);
        MINI_UART.io().write(io);

        // Fix for enter in QEMU terminal not creating newline.
        // TODO: move this hack to a console trait
        if b == b'\r' {
            self.write_char('\n')?;
        }

        Ok(())
    }
}

#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => ({
        use core::fmt::Write;
        let _ = write!(crate::io::uart_serial::UartSerial, $($arg)*);
    });
}

#[macro_export]
macro_rules! println {
    // write_char() will create \r\n from this
    // TODO: make this not so hacky
    () => ($crate::print!("\r"));
    ($($arg:tt)*) => ($crate::print!("{}\r", format_args!($($arg)*)));
}

pub fn read_byte() -> u8 {
    while !MINI_UART.lsr().read().data_ready() {}
    MINI_UART.io().read().receive_data()
}
