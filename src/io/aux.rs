use core::mem::offset_of;

use bitbybit::bitfield;
use mmio::{Mmio, MmioRead, MmioReadWrite};

const AUX_BUS_ADDRESS: usize = 0x7E21_5000;
const AUX_PHYSICAL_ADDRESS: usize = 0x3F21_5000;

/// AUX Registers MMIO
///
/// Bus address 0x7E21_5000 = physical address 0x3F21_5000.
pub const AUX: Mmio<AuxiliaryPeripheralRegisters> =
    Mmio(AUX_PHYSICAL_ADDRESS as *mut AuxiliaryPeripheralRegisters);

/// AUX Registers
///
/// Control Mini UART, SPI1, SPI2 devices.
#[derive(Mmio)]
#[repr(C)]
pub struct AuxiliaryPeripheralRegisters {
    /// Interrupt status register
    irq: AuxiliaryInterruptQueueRegister,
    /// Auxiliary enable register
    enables: AuxiliaryEnableRegister,
}

const _: () = {
    // `assert_eq!()` doesn't work with const, see
    // https://github.com/rust-lang/rust/issues/119826
    assert!(offset_of!(AuxiliaryPeripheralRegisters, irq) == 0x7E21_5000 - AUX_BUS_ADDRESS);
    assert!(offset_of!(AuxiliaryPeripheralRegisters, enables) == 0x7E21_5004 - AUX_BUS_ADDRESS);
};

/// AUXIRQ Register
///
/// Check for pending interrupts.
#[derive(MmioRead)]
#[repr(C)]
#[bitfield(u32)]
pub struct AuxiliaryInterruptQueueRegister {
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
pub struct AuxiliaryEnableRegister {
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
