use crate::io::mini_uart::{MINI_UART, MmioMiniUartRegisters};

pub struct UartSerial;

impl core::fmt::Write for UartSerial {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        for c in s.chars() {
            while !MINI_UART.lsr().read().transmitter_empty() {}

            self.write_char(c)?;
        }

        Ok(())
    }

    fn write_char(&mut self, c: char) -> core::fmt::Result {
        let io = MINI_UART.io().read().with_data(c as u8);
        MINI_UART.io().write(io);

        // Fix for enter in QEMU terminal not creating newline.
        // TODO: move this hack to a console trait
        if c == '\r' {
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
    () => ($crate::print!("\r\n"));
    ($($arg:tt)*) => ($crate::print!("{}\r\n", format_args!($($arg)*)));
}

pub fn read_char() -> char {
    while !MINI_UART.lsr().read().data_ready() {}

    MINI_UART.io().read().data() as char
}
