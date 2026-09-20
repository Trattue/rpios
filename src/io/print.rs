use crate::io::uart::{MmioUart, UART};

pub struct QemuUart;

impl core::fmt::Write for QemuUart {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        while UART.fr().read().txff() {}

        for c in s.chars() {
            let dr = UART.dr().read().with_data(c as u8);
            UART.dr().write(dr);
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
