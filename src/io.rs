pub mod print;
pub mod read;

pub const UART: *mut Uart = 0x3F20_1000 as *mut Uart;

#[repr(C)]
pub struct Uart {
    dr: DataRegister, // Offset 0x00
    _reserved: [u8; 0x14],
    fr: FlagRegister, // Offset 0x04
}

trait MmioUart {
    unsafe fn dr(self) -> *mut DataRegister;
    unsafe fn fr(self) -> *mut FlagRegister;
}

impl MmioUart for *mut Uart {
    unsafe fn dr(self) -> *mut DataRegister {
        unsafe { &raw mut (*self).dr }
    }

    unsafe fn fr(self) -> *mut FlagRegister {
        unsafe { &raw mut (*self).fr }
    }
}

#[repr(C)]
pub struct DataRegister {
    value: u32,
}

trait MmioDataRegister {
    unsafe fn value(self) -> u32;
    unsafe fn set_value(self, value: u32);
}

impl MmioDataRegister for *mut DataRegister {
    unsafe fn value(self) -> u32 {
        let ptr = unsafe { &raw const (*self).value };
        unsafe { ptr.read_volatile() }
    }

    unsafe fn set_value(self, value: u32) {
        let ptr = unsafe { &raw mut (*self).value };
        unsafe { ptr.write_volatile(value) }
    }
}

#[repr(C)]
pub struct FlagRegister {
    value: u32,
}

trait MmioFlagRegister {
    unsafe fn value(self) -> u32;
}

impl MmioFlagRegister for *mut FlagRegister {
    unsafe fn value(self) -> u32 {
        let ptr = unsafe { &raw const (*self).value };
        unsafe { ptr.read_volatile() }
    }
}
