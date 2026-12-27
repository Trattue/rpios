use core::mem::offset_of;

use bitbybit::{bitenum, bitfield};
use mmio::{Mmio, MmioReadWrite};

const GPIO_BUS_ADDRESS: usize = 0x7E20_0000;
const GPIO_PHYSICAL_ADDRESS: usize = 0x3F20_0000;

pub const GPIO: Mmio<GpioRegisters> = Mmio(GPIO_PHYSICAL_ADDRESS as *mut GpioRegisters);

#[derive(Mmio)]
#[repr(C)]
pub struct GpioRegisters {
    gpfsel0: u32,
    gpfsel1: GpioFunctionSelect1Register,
    gpfsel2: u32,
    gpfsel3: u32,
    gpfsel4: u32,
    gpfsel5: u32,
    _reserved: u32,
    gpset0: u32,
    gpset1: u32,
    _reserved2: u32,
    gpclr0: u32,
    gpclr1: u32,
    _reserved3: u32,
    gplev0: u32,
    gplev1: u32,
    _reserved4: u32,
    gpeds0: u32,
    gpeds1: u32,
    _reserved5: u32,
    gpren0: u32,
    gpren1: u32,
    _reserved6: u32,
    gpfen0: u32,
    gpfen1: u32,
    _reserved7: u32,
    gphen0: u32,
    gphen1: u32,
    _reserved8: u32,
    gplen0: u32,
    gplen1: u32,
    _reserved9: u32,
    gparen0: u32,
    gparen1: u32,
    _reserved10: u32,
    gpafen0: u32,
    gpafen1: u32,
    _reserved11: u32,
    gppud: GpioPullUpDownRegister,
    gppudclk0: GpioPullUpDownClock0Register,
    gppudclk1: GpioPullUpDownClock1Register,
}

const _: () = {
    // `assert_eq!()` doesn't work with const, see
    // https://github.com/rust-lang/rust/issues/119826
    assert!(offset_of!(GpioRegisters, gpfsel0) == 0x7E20_0000 - GPIO_BUS_ADDRESS);
    assert!(offset_of!(GpioRegisters, gpfsel1) == 0x7E20_0004 - GPIO_BUS_ADDRESS);
    assert!(offset_of!(GpioRegisters, gpfsel2) == 0x7E20_0008 - GPIO_BUS_ADDRESS);
    assert!(offset_of!(GpioRegisters, gpfsel3) == 0x7E20_000C - GPIO_BUS_ADDRESS);
    assert!(offset_of!(GpioRegisters, gpfsel4) == 0x7E20_0010 - GPIO_BUS_ADDRESS);
    assert!(offset_of!(GpioRegisters, gpfsel5) == 0x7E20_0014 - GPIO_BUS_ADDRESS);
    assert!(offset_of!(GpioRegisters, gpset0) == 0x7E20_001C - GPIO_BUS_ADDRESS);
    assert!(offset_of!(GpioRegisters, gpset1) == 0x7E20_0020 - GPIO_BUS_ADDRESS);
    assert!(offset_of!(GpioRegisters, gpclr0) == 0x7E20_0028 - GPIO_BUS_ADDRESS);
    assert!(offset_of!(GpioRegisters, gpclr1) == 0x7E20_002C - GPIO_BUS_ADDRESS);
    assert!(offset_of!(GpioRegisters, gplev0) == 0x7E20_0034 - GPIO_BUS_ADDRESS);
    assert!(offset_of!(GpioRegisters, gplev1) == 0x7E20_0038 - GPIO_BUS_ADDRESS);
    assert!(offset_of!(GpioRegisters, gpeds0) == 0x7E20_0040 - GPIO_BUS_ADDRESS);
    assert!(offset_of!(GpioRegisters, gpeds1) == 0x7E20_0044 - GPIO_BUS_ADDRESS);
    assert!(offset_of!(GpioRegisters, gpren0) == 0x7E20_004C - GPIO_BUS_ADDRESS);
    assert!(offset_of!(GpioRegisters, gpren1) == 0x7E20_0050 - GPIO_BUS_ADDRESS);
    assert!(offset_of!(GpioRegisters, gpfen0) == 0x7E20_0058 - GPIO_BUS_ADDRESS);
    assert!(offset_of!(GpioRegisters, gpfen1) == 0x7E20_005C - GPIO_BUS_ADDRESS);
    assert!(offset_of!(GpioRegisters, gphen0) == 0x7E20_0064 - GPIO_BUS_ADDRESS);
    assert!(offset_of!(GpioRegisters, gphen1) == 0x7E20_0068 - GPIO_BUS_ADDRESS);
    assert!(offset_of!(GpioRegisters, gplen0) == 0x7E20_0070 - GPIO_BUS_ADDRESS);
    assert!(offset_of!(GpioRegisters, gplen1) == 0x7E20_0074 - GPIO_BUS_ADDRESS);
    assert!(offset_of!(GpioRegisters, gparen0) == 0x7E20_007C - GPIO_BUS_ADDRESS);
    assert!(offset_of!(GpioRegisters, gparen1) == 0x7E20_0080 - GPIO_BUS_ADDRESS);
    assert!(offset_of!(GpioRegisters, gpafen0) == 0x7E20_0088 - GPIO_BUS_ADDRESS);
    assert!(offset_of!(GpioRegisters, gpafen1) == 0x7E20_008C - GPIO_BUS_ADDRESS);
    assert!(offset_of!(GpioRegisters, gppud) == 0x7E20_0094 - GPIO_BUS_ADDRESS);
    assert!(offset_of!(GpioRegisters, gppudclk0) == 0x7E20_0098 - GPIO_BUS_ADDRESS);
    assert!(offset_of!(GpioRegisters, gppudclk1) == 0x7E20_009C - GPIO_BUS_ADDRESS);
};

#[bitenum(u3, exhaustive = true)]
pub enum FunctionSelectValue {
    Input = 0b000,
    Output = 0b001,
    Alt0 = 0b100,
    Alt1 = 0b101,
    Alt2 = 0b110,
    Alt3 = 0b111,
    Alt4 = 0b011,
    Alt5 = 0b010,
}

#[derive(MmioReadWrite)]
#[repr(C)]
#[bitfield(u32)]
pub struct GpioFunctionSelect1Register {
    #[bits(27..=29, rw)]
    fsel19: FunctionSelectValue,

    #[bits(24..=26, rw)]
    fsel18: FunctionSelectValue,

    #[bits(21..=23, rw)]
    fsel17: FunctionSelectValue,

    #[bits(18..=20, rw)]
    fsel16: FunctionSelectValue,

    #[bits(15..=17, rw)]
    fsel15: FunctionSelectValue,

    #[bits(12..=14, rw)]
    fsel14: FunctionSelectValue,

    #[bits(9..=11, rw)]
    fsel13: FunctionSelectValue,

    #[bits(6..=8, rw)]
    fsel12: FunctionSelectValue,

    #[bits(3..=5, rw)]
    fsel11: FunctionSelectValue,

    #[bits(0..=2, rw)]
    fsel10: FunctionSelectValue,
}

#[bitenum(u2)]
pub enum PullValue {
    Off = 0b00,
    Down = 0b01,
    Up = 0b10,
}

/// GPPUD Register
///
/// TODO
#[derive(MmioReadWrite)]
#[repr(C)]
#[bitfield(u32)]
pub struct GpioPullUpDownRegister {
    /// GPIO Pin Pull-up/down
    ///
    /// Values:
    /// - 0b00: Off
    /// - 0b01: Enable pull down control
    /// - 0b10: Enable pull up control
    #[bits(0..=1, rw)]
    pull_up_down: Option<PullValue>,
}

#[derive(MmioReadWrite)]
#[repr(C)]
#[bitfield(u32)]
pub struct GpioPullUpDownClock0Register {
    #[bit(31, rw)]
    pull_up_down_clock_31: bool,

    #[bit(30, rw)]
    pull_up_down_clock_30: bool,

    #[bit(29, rw)]
    pull_up_down_clock_29: bool,

    #[bit(28, rw)]
    pull_up_down_clock_28: bool,

    #[bit(27, rw)]
    pull_up_down_clock_27: bool,

    #[bit(26, rw)]
    pull_up_down_clock_26: bool,

    #[bit(25, rw)]
    pull_up_down_clock_25: bool,

    #[bit(24, rw)]
    pull_up_down_clock_24: bool,

    #[bit(23, rw)]
    pull_up_down_clock_23: bool,

    #[bit(22, rw)]
    pull_up_down_clock_22: bool,

    #[bit(21, rw)]
    pull_up_down_clock_21: bool,

    #[bit(20, rw)]
    pull_up_down_clock_20: bool,

    #[bit(19, rw)]
    pull_up_down_clock_19: bool,

    #[bit(18, rw)]
    pull_up_down_clock_18: bool,

    #[bit(17, rw)]
    pull_up_down_clock_17: bool,

    #[bit(16, rw)]
    pull_up_down_clock_16: bool,

    #[bit(15, rw)]
    pull_up_down_clock_15: bool,

    #[bit(14, rw)]
    pull_up_down_clock_14: bool,

    #[bit(13, rw)]
    pull_up_down_clock_13: bool,

    #[bit(12, rw)]
    pull_up_down_clock_12: bool,

    #[bit(11, rw)]
    pull_up_down_clock_11: bool,

    #[bit(10, rw)]
    pull_up_down_clock_10: bool,

    #[bit(9, rw)]
    pull_up_down_clock_9: bool,

    #[bit(8, rw)]
    pull_up_down_clock_8: bool,

    #[bit(7, rw)]
    pull_up_down_clock_7: bool,

    #[bit(6, rw)]
    pull_up_down_clock_6: bool,

    #[bit(5, rw)]
    pull_up_down_clock_5: bool,

    #[bit(4, rw)]
    pull_up_down_clock_4: bool,

    #[bit(3, rw)]
    pull_up_down_clock_3: bool,

    #[bit(2, rw)]
    pull_up_down_clock_2: bool,

    #[bit(1, rw)]
    pull_up_down_clock_1: bool,

    #[bit(0, rw)]
    pull_up_down_clock_0: bool,
}

#[derive(MmioReadWrite)]
#[repr(C)]
#[bitfield(u32)]
pub struct GpioPullUpDownClock1Register {
    #[bit(21, rw)]
    pull_up_down_clock_53: bool,

    #[bit(20, rw)]
    pull_up_down_clock_52: bool,

    #[bit(19, rw)]
    pull_up_down_clock_51: bool,

    #[bit(18, rw)]
    pull_up_down_clock_50: bool,

    #[bit(17, rw)]
    pull_up_down_clock_49: bool,

    #[bit(16, rw)]
    pull_up_down_clock_48: bool,

    #[bit(15, rw)]
    pull_up_down_clock_47: bool,

    #[bit(14, rw)]
    pull_up_down_clock_46: bool,

    #[bit(13, rw)]
    pull_up_down_clock_45: bool,

    #[bit(12, rw)]
    pull_up_down_clock_44: bool,

    #[bit(11, rw)]
    pull_up_down_clock_43: bool,

    #[bit(10, rw)]
    pull_up_down_clock_42: bool,

    #[bit(9, rw)]
    pull_up_down_clock_41: bool,

    #[bit(8, rw)]
    pull_up_down_clock_40: bool,

    #[bit(7, rw)]
    pull_up_down_clock_39: bool,

    #[bit(6, rw)]
    pull_up_down_clock_38: bool,

    #[bit(5, rw)]
    pull_up_down_clock_37: bool,

    #[bit(4, rw)]
    pull_up_down_clock_36: bool,

    #[bit(3, rw)]
    pull_up_down_clock_35: bool,

    #[bit(2, rw)]
    pull_up_down_clock_34: bool,

    #[bit(1, rw)]
    pull_up_down_clock_33: bool,

    #[bit(0, rw)]
    pull_up_down_clock_32: bool,
}
