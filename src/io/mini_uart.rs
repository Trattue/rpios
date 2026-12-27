use core::{
    arch::asm,
    mem::offset_of,
    sync::atomic::{AtomicBool, Ordering},
};

use arbitrary_int::{u2, u4};
use bitbybit::{bitenum, bitfield};
use mmio::{Mmio, MmioRead, MmioReadWrite};

use crate::io::{
    aux::{AUX, MmioAuxiliaryPeripheralRegisters},
    gpio::{
        FunctionSelectValue, GPIO, GpioPullUpDownClock0Register, GpioPullUpDownRegister,
        MmioGpioRegisters, PullValue,
    },
};

const MINI_UART_BUS_ADDRESS: usize = 0x7E21_5040;
const MINI_UART_PHYSICAL_ADDRESS: usize = 0x3F21_5040;

/// Mini UART MMIO
pub const MINI_UART: Mmio<MiniUartRegisters> =
    Mmio(MINI_UART_PHYSICAL_ADDRESS as *mut MiniUartRegisters);

/// Mini UART Registers
#[derive(Mmio)]
#[repr(C)]
pub struct MiniUartRegisters {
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
    assert!(offset_of!(MiniUartRegisters, io) == 0x7E21_5040 - MINI_UART_BUS_ADDRESS);
    assert!(offset_of!(MiniUartRegisters, ier) == 0x7E21_5044 - MINI_UART_BUS_ADDRESS);
    assert!(offset_of!(MiniUartRegisters, iir) == 0x7E21_5048 - MINI_UART_BUS_ADDRESS);
    assert!(offset_of!(MiniUartRegisters, lcr) == 0x7E21_504C - MINI_UART_BUS_ADDRESS);
    assert!(offset_of!(MiniUartRegisters, mcr) == 0x7E21_5050 - MINI_UART_BUS_ADDRESS);
    assert!(offset_of!(MiniUartRegisters, lsr) == 0x7E21_5054 - MINI_UART_BUS_ADDRESS);
    assert!(offset_of!(MiniUartRegisters, msr) == 0x7E21_5058 - MINI_UART_BUS_ADDRESS);
    assert!(offset_of!(MiniUartRegisters, scratch) == 0x7E21_505C - MINI_UART_BUS_ADDRESS);
    assert!(offset_of!(MiniUartRegisters, cntl) == 0x7E21_5060 - MINI_UART_BUS_ADDRESS);
    assert!(offset_of!(MiniUartRegisters, stat) == 0x7E21_5064 - MINI_UART_BUS_ADDRESS);
    assert!(offset_of!(MiniUartRegisters, baud) == 0x7E21_5068 - MINI_UART_BUS_ADDRESS);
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
    /// Data written is put into the transmit FIFO.
    #[bits(0..=7, w)]
    transmit_data: u8,

    /// Data read is taken from the receive FIFO.
    ///
    /// Warning: Reading pops from the receive FIFO!
    #[bits(0..=7, r)]
    receive_data: u8,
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

#[bitenum(u2)]
pub enum InterruptIdValue {
    NoInterrupts = 0b00,
    TransmitHoldingRegisterEmpty = 0b01,
    ReceiverHoldsValidByte = 0b10,
}

#[bitenum(u2)]
pub enum ClearFifoValue {
    ReceiveFifo = 0b01,
    TransmitFifo = 0b10,
    Both = 0b11,
}

/// AUX_MU_IIR Register
///
/// Shows interrupt status.
#[derive(MmioReadWrite)]
#[repr(C)]
#[bitfield(u32)]
pub struct MiniUartInterruptIdentifyRegister {
    /// Reads interrupt ID
    #[bits(1..=2, r)]
    interrupt_id: Option<InterruptIdValue>,

    /// Writes FIFO clear
    ///
    /// Clear FIFO:
    /// - 0b01: Clears receive FIFO
    /// - 0b10: Clears transmit FIFO
    /// - 0b11: Clears both
    #[bits(1..=2, w)]
    clear_fifo: Option<ClearFifoValue>,

    /// Clear if interrupt is pending.
    #[bit(0, r)]
    no_interrupt: bool,
}

#[bitenum(u2)]
pub enum DataSizeValue {
    Bits7 = 0b00,
    Bits8 = 0b11,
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
    // TODO: we don't consider DLAB here. Make sure it is set to 0 at UART init
    /// If set, UART1_TX line is low. Indicates break condition if held for
    /// >=12 bits times.
    #[bit(6, rw)]
    break_: bool,

    /// UART mode
    #[bits(0..=1, rw)]
    data_size: Option<DataSizeValue>,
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
    transmitter_not_full: bool,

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
    #[bit(5, r)]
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

#[bitenum(u2, exhaustive = true)]
pub enum RtsAutoFlowLevelValue {
    LeftSpaces3 = 0b00,
    LeftSpaces2 = 0b01,
    LeftSpaces1 = 0b10,
    LeftSpaces4 = 0b11,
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
    #[bits(4..=5, rw)]
    ready_to_send_auto_flow_level: RtsAutoFlowLevelValue,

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
#[derive(MmioRead)]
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

pub static UART_READY: AtomicBool = AtomicBool::new(false);

pub fn init_uart() {
    gpio_setup();
    unsafe { asm!("dsb sy") }; // TODO double check this
    mini_uart_setup();
    UART_READY.store(true, Ordering::Relaxed);
}

fn gpio_setup() {
    // Pull up GPIO15. By default, it is low, but UART idles on high -> we
    // would receive null bytes if nothing is connected.
    let gppud = GpioPullUpDownRegister::ZERO.with_pull_up_down(PullValue::Up);
    GPIO.gppud().write(gppud);
    wait_cycles(3000); // TODO use system clock and change to 150
    let gppudclk0 = GpioPullUpDownClock0Register::ZERO.with_pull_up_down_clock_15(true);
    GPIO.gppudclk0().write(gppudclk0);
    wait_cycles(3000); // TODO use system clock and change to 150
    let gppud = GpioPullUpDownRegister::ZERO.with_pull_up_down(PullValue::Off);
    GPIO.gppud().write(gppud);
    let gppudclk0 = GpioPullUpDownClock0Register::ZERO.with_pull_up_down_clock_15(false);
    GPIO.gppudclk0().write(gppudclk0);

    // Set GPIO14 to TXD1 (ALT5) and GPIO15 to RXD1 (ALT5).
    let gpfsel1 = GPIO
        .gpfsel1()
        .read()
        .with_fsel14(FunctionSelectValue::Alt5)
        .with_fsel15(FunctionSelectValue::Alt5);
    GPIO.gpfsel1().write(gpfsel1);
}

#[inline(always)]
fn wait_cycles(n: usize) {
    // TODO use System Timer at 0x3F00_3000 instead
    for _ in 0..n {
        unsafe { asm!("nop") };
    }
}

// TODO: Explicitly set some registers to 0, e.g. ier and mcr
// TODO: set other values in lcr, iir, baud, cntl to 0
fn mini_uart_setup() {
    // Enable Mini UART
    let enables = AUX.enables().read().with_mini_uart_enable(true);
    AUX.enables().write(enables);

    // Wait for transmission to finish, then disable receiver and transmitter,
    // wait until idle, clear FIFOs.
    if MINI_UART.cntl().read().transmitter_enable() {
        while !MINI_UART.stat().read().transmitter_done() {
            // TODO Check if empty loops is still present in assembly
        }
    }
    let cntl = MINI_UART
        .cntl()
        .read()
        .with_receiver_enable(false)
        .with_transmitter_enable(false);
    MINI_UART.cntl().write(cntl);
    let mut stat = MINI_UART.stat().read();
    while !stat.transmitter_idle() || !stat.receiver_idle() {
        stat = MINI_UART.stat().read();
    }
    let iir = MiniUartInterruptIdentifyRegister::ZERO.with_clear_fifo(ClearFifoValue::Both);
    MINI_UART.iir().write(iir);

    // 8-bit mode
    let lcr = MINI_UART.lcr().read().with_data_size(DataSizeValue::Bits8);
    MINI_UART.lcr().write(lcr);

    // Target baud rate: 115200
    //
    // We know that the core clock is locked to 250MHz due to enable_uart and
    // not using force_turbo.
    //
    // 115200 = 250000000 / (8 * (x + 1))
    // x = round(250000000 / 115200 / 8 - 1) = round(271,27 - 1) = 270
    let baud = MINI_UART.baud().read().with_baud_rate(270);
    MINI_UART.baud().write(baud);

    // Re-enable receiver and transmitter
    let cntl = MINI_UART
        .cntl()
        .read()
        .with_receiver_enable(true)
        .with_transmitter_enable(true);
    MINI_UART.cntl().write(cntl);
}
