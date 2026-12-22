use crate::io::mini_uart::{MINI_UART, MmioMiniUart};

pub struct QemuUart;

impl core::fmt::Write for QemuUart {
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
        let _ = write!(crate::io::print::QemuUart, $($arg)*);
    });
}

#[macro_export]
macro_rules! println {
    () => ($crate::print!("\n"));
    ($($arg:tt)*) => ($crate::print!("{}\n", format_args!($($arg)*)));
}
