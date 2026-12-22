use core::mem::offset_of;

use arbitrary_int::{u2, u4};
use bitbybit::bitfield;
use mmio::{Mmio, MmioRead, MmioReadWrite};

/// Mini UART MMIO
///
/// Bus address 0x7E21_5040 = physical address 0x3F21_5040.
pub const MINI_UART: Mmio<MiniUart> = Mmio(0x3F21_5040 as *mut MiniUart);

/// Mini UART Registers
#[derive(Mmio)]
#[repr(C)]
pub struct MiniUart {
    /// IO data register
    io: MiniUartIoRegister,

    /// Interrupt enable register
    ier: MiniUartEnableInterruptRegister,

    /// Interrupt identify register
    iir: MiniUartInterruptIdentifyRegister,

    /// Line control register
    lcr: MiniUartLineControlRegister,

    /// Modem control register
    mcr: MiniUartModemControlRegister,

    /// Line status register
    lsr: MiniUartLineStatusRegister,

    /// Modem status register
    msr: MiniUartModemStatusRegister,

    /// Scratch register
    scratch: MiniUartScratchRegister,

    /// Extra control register
    cntl: MiniUartExtraControlRegister,

    /// Extra status register
    stat: MiniUartExtraStatusRegister,

    /// Baud rate register
    baud: MiniUartBaudRateRegister,
}

const _: () = {
    // `assert_eq!()` doesn't work with const, see
    // https://github.com/rust-lang/rust/issues/119826
    assert!(offset_of!(MiniUart, io) == 0x0);
    assert!(offset_of!(MiniUart, ier) == 0x7E21_5044 - 0x7E21_5040);
    assert!(offset_of!(MiniUart, iir) == 0x7E21_5048 - 0x7E21_5040);
    assert!(offset_of!(MiniUart, lcr) == 0x7E21_504C - 0x7E21_5040);
    assert!(offset_of!(MiniUart, mcr) == 0x7E21_5050 - 0x7E21_5040);
    assert!(offset_of!(MiniUart, lsr) == 0x7E21_5054 - 0x7E21_5040);
    assert!(offset_of!(MiniUart, msr) == 0x7E21_5058 - 0x7E21_5040);
    assert!(offset_of!(MiniUart, scratch) == 0x7E21_505C - 0x7E21_5040);
    assert!(offset_of!(MiniUart, cntl) == 0x7E21_5060 - 0x7E21_5040);
    assert!(offset_of!(MiniUart, stat) == 0x7E21_5064 - 0x7E21_5040);
    assert!(offset_of!(MiniUart, baud) == 0x7E21_5068 - 0x7E21_5040);
};

/// AUX_MU_IO Register
///
/// Write and read data from UART FIFOs.
///
/// The Broadcom documentation mentions alternative functionality if the DLAB
/// bit is set. We enforce DLAB = 0, so we can safely ignore this behavior.
#[derive(MmioReadWrite)]
#[repr(C)]
#[bitfield(u32)]
pub struct MiniUartIoRegister {
    /// Data written is put into the transmit FIFO, data read is taken from the
    /// receive FIFO.
    #[bits(0..=7, rw)]
    data: u8,
}

/// AUX_MU_IER Register
///
/// Enable interrupts.
///
/// The Broadcom documentation mentions alternative functionality if the DLAB
/// bit is set. We enforce DLAB = 0, so we can safely ignore this behavior.
#[derive(MmioReadWrite)]
#[repr(C)]
#[bitfield(u32)]
pub struct MiniUartEnableInterruptRegister {
    /// Must be set to 0b11 to receive interrupts.
    #[bits(2..=3, rw)]
    enable_interrupts: u2,

    /// If set, generates interrupt if transmit FIFO is empty. If clear, no
    /// interrupts are generated.
    #[bit(1, rw)]
    enable_transmit_interrupts: bool,

    /// If set, generates interrupt if receive FIFO is not empty. If clear, no
    /// interrupts are generated.
    #[bit(0, rw)]
    enable_receive_interrupts: bool,
}

/// AUX_MU_IIR Register
///
/// Shows interrupt status.
#[derive(MmioReadWrite)]
#[repr(C)]
#[bitfield(u32)]
pub struct MiniUartInterruptIdentifyRegister {
    /// Reads interrupt ID, writes FIFO clear.
    ///
    /// Interrupt ID:
    /// - 0b00: No interrupts
    /// - 0b01: Transmit holding register empty
    /// - 0b10: Receiver holds valid byte
    ///
    /// Clear FIFO:
    /// - 0b01: Clears receive FIFO
    /// - 0b10: Clears transmit FIFO
    /// - 0b11: Clears both
    #[bits(1..=2, rw)]
    data: u2, // TODO: custom read and write functions

    /// Clear if interrupt is pending.
    #[bit(0, r)]
    no_interrupt: bool,
}

/// AUX_MU_LCR Register
///
/// Controls line data format.
///
/// The Broadcom documentation mentions alternative functionality if the DLAB
/// bit is set. We enforce DLAB = 0, so we can safely ignore this behavior.
#[derive(MmioReadWrite)]
#[repr(C)]
#[bitfield(u32)]
pub struct MiniUartLineControlRegister {
    /// If set, UART1_TX line is low. Indicates break condition if held for
    /// >=12 bits times.
    #[bit(6, rw)]
    break_: bool,

    /// UART mode:
    /// - 0b00: 7-bit mode
    /// - 0b11: 8-bit mode
    #[bits(0..=1, rw)]
    data_size: u2,
}

/// AUX_MU_MCR Register
///
/// Controls modem signals.
#[derive(MmioReadWrite)]
#[repr(C)]
#[bitfield(u32)]
pub struct MiniUartModemControlRegister {
    /// If clear, UART1_RTS is high; if set, UART1_RTS is low. Ignored if RTS
    /// is used for auto-flow control.
    #[bit(1, rw)]
    request_to_send_low: bool,
}

/// AUX_MU_LSR Register
///
/// Shows data status.
#[derive(MmioRead)]
#[repr(C)]
#[bitfield(u32)]
pub struct MiniUartLineStatusRegister {
    /// Whether the transmitter is idle and transmit FIFO is empty.
    #[bit(6, r)]
    transmitter_idle: bool,

    /// Whether the transmitter can accept >=1 byte.
    #[bit(5, r)]
    transmitter_empty: bool,

    /// Whether the there was a receiver overrun (character arrived while
    /// receive FIFO was full).
    ///
    /// Warning: This bit is cleared if the register is read! Use the Extra
    /// Status register for a non-destructive read.
    #[bit(1, r)]
    receiver_overrun: bool,

    /// Whether the receive FIFO holds >=1 symbol.
    #[bit(0, r)]
    data_ready: bool,
}

/// AUX_MU_MSR Register
///
/// Shows modem status.
#[derive(MmioRead)]
#[repr(C)]
#[bitfield(u32)]
pub struct MiniUartModemStatusRegister {
    /// If clear, UART1_CTS is high; if set, UART1_CTS is low.
    #[bit(1, r)]
    clear_to_send_low: bool,
}

/// AUX_MU_SCRATCH Register
///
/// Single byte storage.
#[derive(MmioReadWrite)]
#[repr(C)]
#[bitfield(u32)]
pub struct MiniUartScratchRegister {
    /// Single byte scratch space.
    #[bits(0..=7, rw)]
    scratch: u8,
}

/// AUX_MU_CNTL Register
///
/// Access to extra features not found on a normal 16550 UART.
#[derive(MmioReadWrite)]
#[repr(C)]
#[bitfield(u32)]
pub struct MiniUartExtraControlRegister {
    /// If set, CTS auto flow assert level is low.
    #[bit(7, rw)]
    ignore_clear_to_send_assert_level: bool,

    /// If set, RTS auto flow assert level is low.
    #[bit(6, rw)]
    ignore_ready_to_send_assert_level: bool,

    /// Configure at what receiver FIFO level RTS is de-asserted in auto-flow
    /// mode.
    ///
    /// Values:
    /// - 0b00: Receive FIFO has 3 empty spaces left
    /// - 0b01: Receive FIFO has 2 empty spaces left
    /// - 0b10: Receive FIFO has 1 empty spaces left
    /// - 0b11: Receive FIFO has 4 empty spaces left
    #[bits(4..=5, rw)]
    ready_to_send_auto_flow_evel: u2,

    /// Enables transmit auto flow-control using CTS. If set, the transmitter
    /// stops if the CTS line is de-asserted.
    #[bit(3, rw)]
    enable_transmit_auto_flow_control: bool,

    /// Enables rreceive auto flow-control using RTS. If set, the RTS line will
    /// de-assert if receive FIFO reaches the auto-flow level. RTS will behave
    /// as RTR (ready to receive).
    #[bit(2, rw)]
    enable_receive_auto_flow_control: bool,

    /// Whether the Mini UART transmitter is enabled. If disabled, the
    /// transmitter will send no new symbols.
    #[bit(1, rw)]
    transmitter_enable: bool,

    /// Whether the Mini UART receiver is enabled. If disabled, the receiver
    /// will accept no new symbols.
    #[bit(0, rw)]
    receiver_enable: bool,
}

/// AUX_MU_STAT Register
///
/// Information about internal status not found on a normal 16550 UART.
#[derive(MmioReadWrite)]
#[repr(C)]
#[bitfield(u32)]
pub struct MiniUartExtraStatusRegister {
    /// How many symbols are stored in the transmit FIFO. Value in range of
    /// 0-8.
    #[bits(24..=27, r)]
    transmit_fifo_fill_level: u4,

    /// How many symbols are stored in the receive FIFO. Value in range of 0-8.
    #[bits(16..=19, r)]
    receive_fifo_fill_level: u4,

    /// Whether the transmitter is idle and the transmit FIFO is empty.
    #[bit(9, r)]
    transmitter_done: bool,

    /// Whether the transmitter FIFO is empty.
    #[bit(8, r)]
    transmit_fifo_empty: bool,

    /// Status of the UART1_CTS line.
    #[bit(7, r)]
    clear_to_send: bool,

    /// Status of the UART1_RTS line.
    #[bit(6, r)]
    ready_to_send: bool,

    /// Whether the transmitter FIFO is full.
    #[bit(5, r)]
    transmit_fifo_full: bool,

    /// Whether the there was a receiver overrun (character arrived while
    /// receive FIFO was full). Non-destructive version of the line status
    /// register.
    #[bit(4, r)]
    receiver_overrun: bool,

    /// Whether the transmitter is idle.
    #[bit(3, r)]
    transmitter_idle: bool,

    /// Whether the receiver is idle.
    #[bit(2, r)]
    receiver_idle: bool,

    /// Whether the transmitter FIFO can accept >=1 symbol.
    #[bit(1, r)]
    space_available: bool,

    /// Whether the receive FIFO contains >=1 symbol.
    #[bit(0, r)]
    symbol_available: bool,
}

/// AUX_MU_BAUD Register
///
/// Access to baud rate counter.
#[derive(MmioReadWrite)]
#[repr(C)]
#[bitfield(u32)]
pub struct MiniUartBaudRateRegister {
    /// Baud rate counter
    #[bits(0..=15, rw)]
    baud_rate: u16,
}

fn init_uart() {
    todo!()
}
