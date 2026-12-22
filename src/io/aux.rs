use core::mem::offset_of;

use bitbybit::bitfield;
use mmio::{Mmio, MmioRead, MmioReadWrite};

/// AUX Registers MMIO
///
/// Bus address 0x7E21_5000 = physical address 0x3F21_5000.
pub const AUX: Mmio<AuxiliaryPeripherals> = Mmio(0x3F21_5000 as *mut AuxiliaryPeripherals);

/// AUX Registers
///
/// Control Mini UART, SPI1, SPI2 devices.
#[derive(Mmio)]
#[repr(C)]
pub struct AuxiliaryPeripherals {
    /// Interrupt status register
    irq: AuxiliaryInterruptQueue,
    /// Auxiliary enable register
    enables: AuxiliaryEnable,
}

const _: () = {
    // `assert_eq!()` doesn't work with const, see
    // https://github.com/rust-lang/rust/issues/119826
    assert!(offset_of!(AuxiliaryPeripherals, irq) == 0x0);
    assert!(offset_of!(AuxiliaryPeripherals, enables) == 0x4);
};

/// AUXIRQ Register
///
/// Check for pending interrupts.
#[derive(MmioRead)]
#[repr(C)]
#[bitfield(u32)]
pub struct AuxiliaryInterruptQueue {
    /// Whether the SPI2 module has an interrupt pending.
    #[bit(2, r)]
    spi_2_irq: bool,

    /// Whether the SPI1 module has an interrupt pending.
    #[bit(1, r)]
    spi_1_irq: bool,

    /// Whether the Mini UART module has an interrupt pending.
    #[bit(0, r)]
    mini_uart_irq: bool,
}

/// AUXENB Register
///
/// Enable the auxiliary modules (Mini UART, SPI1, SPI2).
#[derive(MmioReadWrite)]
#[repr(C)]
#[bitfield(u32)]
pub struct AuxiliaryEnable {
    /// Enables the SPI2 module.
    #[bit(2, rw)]
    spi_2_enable: bool,

    /// Enables the SPI1 module.
    #[bit(1, rw)]
    spi_1_enable: bool,

    /// Enables the Mini UART module.
    #[bit(0, rw)]
    mini_uart_enable: bool,
}
