use core::mem::offset_of;

use arbitrary_int::{u2, u3, u6, u11};
use bitbybit::bitfield;
use mmio::{Mmio, MmioReadWrite};

pub const UART: Mmio<Uart> = Mmio(0x3F20_1000 as *mut Uart);

#[derive(Mmio)]
#[repr(C)]
pub struct Uart {
    dr: DataRegister,
    rsrecr: ReceiveStatusRegisterErrorClearRegister,
    _reserved1: [u8; 0x10],
    fr: FlagRegister,
    _reserved2: [u8; 0x4],
    _ilpr: u32,
    ibrd: IntegerBaudRateDivisorRegister,
    fbrd: FractionalBaudRateDivisorRegister,
    lcrh: LineControlRegister,
    cr: ControlRegister,
    ifls: InterruptFifoLevelSelectRegister,
    imsc: InterruptMaskSetClearRegister,
    ris: RawInterruptStatusRegister,
    mis: MaskedInterruptStatusRegister,
    icr: InterruptClearRegister,
    _dmacr: u32,
    _reserved3: [u8; 0x34],
    itcr: ItcrRegister,
    itip: ItipRegister,
    itop: ItopRegister,
    tdr: TestDataRegister,
}

const _: () = {
    // `assert_eq!()` doesn't work with const, see
    // https://github.com/rust-lang/rust/issues/119826
    assert!(offset_of!(Uart, dr) == 0x0);
    assert!(offset_of!(Uart, rsrecr) == 0x4);
    assert!(offset_of!(Uart, fr) == 0x18);
    assert!(offset_of!(Uart, _ilpr) == 0x20);
    assert!(offset_of!(Uart, ibrd) == 0x24);
    assert!(offset_of!(Uart, fbrd) == 0x28);
    assert!(offset_of!(Uart, lcrh) == 0x2c);
    assert!(offset_of!(Uart, cr) == 0x30);
    assert!(offset_of!(Uart, ifls) == 0x34);
    assert!(offset_of!(Uart, imsc) == 0x38);
    assert!(offset_of!(Uart, ris) == 0x3c);
    assert!(offset_of!(Uart, mis) == 0x40);
    assert!(offset_of!(Uart, icr) == 0x44);
    assert!(offset_of!(Uart, _dmacr) == 0x48);
    assert!(offset_of!(Uart, itcr) == 0x80);
    assert!(offset_of!(Uart, itip) == 0x84);
    assert!(offset_of!(Uart, itop) == 0x88);
    assert!(offset_of!(Uart, tdr) == 0x8c);
};

#[derive(MmioReadWrite)]
#[bitfield(u32)]
pub struct DataRegister {
    #[bit(11, rw)]
    oe: bool,
    #[bit(10, rw)]
    be: bool,
    #[bit(9, rw)]
    pe: bool,
    #[bit(8, rw)]
    fe: bool,
    #[bits(0..=7, rw)]
    data: u8,
}

#[derive(MmioReadWrite)]
#[bitfield(u32)]
pub struct ReceiveStatusRegisterErrorClearRegister {
    #[bit(3, rw)]
    oe: bool,
    #[bit(2, rw)]
    be: bool,
    #[bit(1, rw)]
    pe: bool,
    #[bit(0, rw)]
    fe: bool,
}

#[derive(MmioReadWrite)]
#[bitfield(u32)]
pub struct FlagRegister {
    #[bit(7, rw)]
    txfe: bool,
    #[bit(6, rw)]
    rxff: bool,
    #[bit(5, rw)]
    txff: bool,
    #[bit(4, rw)]
    rxfe: bool,
    #[bit(3, rw)]
    busy: bool,
    #[bit(0, rw)]
    cts: bool,
}

#[derive(MmioReadWrite)]
#[bitfield(u32)]
pub struct IntegerBaudRateDivisorRegister {
    #[bits(0..=15, rw)]
    ibrd: u16,
}

#[derive(MmioReadWrite)]
#[bitfield(u32)]
pub struct FractionalBaudRateDivisorRegister {
    #[bits(0..=5, rw)]
    fbrd: u6,
}

#[derive(MmioReadWrite)]
#[bitfield(u32)]
pub struct LineControlRegister {
    #[bit(7, rw)]
    sps: bool,
    #[bits(5..=6, rw)]
    wlen: u2,
    #[bit(4, rw)]
    fen: bool,
    #[bit(3, rw)]
    stp2: bool,
    #[bit(2, rw)]
    eps: bool,
    #[bit(1, rw)]
    pen: bool,
    #[bit(0, rw)]
    brk: bool,
}

#[derive(MmioReadWrite)]
#[bitfield(u32)]
pub struct ControlRegister {
    #[bit(15, rw)]
    ctsen: bool,
    #[bit(14, rw)]
    rtsen: bool,
    #[bit(11, rw)]
    rts: bool,
    #[bit(9, rw)]
    rxe: bool,
    #[bit(8, rw)]
    txe: bool,
    #[bit(7, rw)]
    lbe: bool,
    #[bit(0, rw)]
    uarten: bool,
}

#[derive(MmioReadWrite)]
#[bitfield(u32)]
pub struct InterruptFifoLevelSelectRegister {
    #[bits(3..=5, rw)]
    rxiflsel: u3,
    #[bits(0..=2, rw)]
    txiflsel: u3,
}

#[derive(MmioReadWrite)]
#[bitfield(u32)]
pub struct InterruptMaskSetClearRegister {
    #[bit(10, rw)]
    oeim: bool,
    #[bit(9, rw)]
    beim: bool,
    #[bit(8, rw)]
    peim: bool,
    #[bit(7, rw)]
    feim: bool,
    #[bit(6, rw)]
    rtim: bool,
    #[bit(5, rw)]
    txim: bool,
    #[bit(4, rw)]
    rxim: bool,
    #[bit(1, rw)]
    ctsmim: bool,
}

#[derive(MmioReadWrite)]
#[bitfield(u32)]
pub struct RawInterruptStatusRegister {
    #[bit(10, rw)]
    oeris: bool,
    #[bit(9, rw)]
    beris: bool,
    #[bit(8, rw)]
    peris: bool,
    #[bit(7, rw)]
    feris: bool,
    #[bit(6, rw)]
    rtris: bool,
    #[bit(5, rw)]
    txris: bool,
    #[bit(4, rw)]
    rxris: bool,
    #[bit(1, rw)]
    ctsrmis: bool,
}

#[derive(MmioReadWrite)]
#[bitfield(u32)]
pub struct MaskedInterruptStatusRegister {
    #[bit(10, rw)]
    oemis: bool,
    #[bit(9, rw)]
    bemis: bool,
    #[bit(8, rw)]
    pemis: bool,
    #[bit(7, rw)]
    femis: bool,
    #[bit(6, rw)]
    rtmis: bool,
    #[bit(5, rw)]
    txmis: bool,
    #[bit(4, rw)]
    rxmis: bool,
    #[bit(1, rw)]
    ctsmmis: bool,
}

#[derive(MmioReadWrite)]
#[bitfield(u32)]
pub struct InterruptClearRegister {
    #[bit(10, rw)]
    oeic: bool,
    #[bit(9, rw)]
    beic: bool,
    #[bit(8, rw)]
    peic: bool,
    #[bit(7, rw)]
    feic: bool,
    #[bit(6, rw)]
    rtic: bool,
    #[bit(5, rw)]
    txic: bool,
    #[bit(4, rw)]
    rxic: bool,
    #[bit(1, rw)]
    ctsmic: bool,
}

#[derive(MmioReadWrite)]
#[bitfield(u32)]
pub struct ItcrRegister {
    #[bit(1, rw)]
    itcr1: bool,
    #[bit(0, rw)]
    itcr0: bool,
}

#[derive(MmioReadWrite)]
#[bitfield(u32)]
pub struct ItipRegister {
    #[bit(3, rw)]
    itip3: bool,
    #[bit(0, rw)]
    itip0: bool,
}

#[derive(MmioReadWrite)]
#[bitfield(u32)]
pub struct ItopRegister {
    #[bit(11, rw)]
    itop11: bool,
    #[bit(10, rw)]
    itop10: bool,
    #[bit(9, rw)]
    itop9: bool,
    #[bit(8, rw)]
    itop8: bool,
    #[bit(7, rw)]
    itop7: bool,
    #[bit(6, rw)]
    itip6: bool,
    #[bit(3, rw)]
    itip3: bool,
    #[bit(0, rw)]
    itip0: bool,
}

#[derive(MmioReadWrite)]
#[bitfield(u32)]
pub struct TestDataRegister {
    #[bits(0..=10, rw)]
    tdr10_0: u11,
}

// TODO: fetch this from the GPU instead of hard coding in config.txt -> mailbox
const UART_CLK: u32 = 48000000;
const BAUD_RATE: u32 = 115200;
