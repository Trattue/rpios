use crate::io::{MmioDataRegister, MmioFlagRegister, MmioUart, UART};

pub struct QemuUart;

impl core::fmt::Write for QemuUart {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        while unsafe { UART.fr().value().read() } & (1 << 5) > 0 {}

        for c in s.chars() {
            unsafe {
                UART.dr().value().write(c as u8 as u32);
            };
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
