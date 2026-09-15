use mmio::Mmio;

pub mod print;
pub mod read;

pub const UART: Mmio<Uart> = Mmio(0x3F20_1000 as *mut Uart);

#[derive(Mmio)]
#[repr(C)]
pub struct Uart {
    dr: DataRegister,
    _reserved: [u8; 0x14],
    fr: FlagRegister,
}

#[derive(Mmio)]
#[repr(C)]
pub struct DataRegister {
    value: u32,
}

#[derive(Mmio)]
#[repr(C)]
pub struct FlagRegister {
    value: u32,
}
