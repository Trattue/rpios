use core::mem::offset_of;

use bitbybit::{bitenum, bitfield};
use mmio::{Mmio, MmioReadWrite};

const GPIO_BUS_ADDRESS: usize = 0x7E20_0000;
const GPIO_PHYSICAL_ADDRESS: usize = 0x3F20_0000;

pub const GPIO: Mmio<GpioRegisters> = Mmio(GPIO_PHYSICAL_ADDRESS as *mut GpioRegisters);

#[derive(Mmio)]
#[repr(C)]
pub struct GpioRegisters {
    gpfsel0: GpioFunctionSelect0Register,
    gpfsel1: GpioFunctionSelect1Register,
    gpfsel2: GpioFunctionSelect2Register,
    gpfsel3: GpioFunctionSelect3Register,
    gpfsel4: GpioFunctionSelect4Register,
    gpfsel5: GpioFunctionSelect5Register,
    _reserved: u32,
    gpset0: GpioPinOutputSet0Register,
    gpset1: GpioPinOutputSet1Register,
    _reserved2: u32,
    gpclr0: GpioPinOutputClear0Register,
    gpclr1: GpioPinOutputClear1Register,
    _reserved3: u32,
    gplev0: GpioPinLevel0Register,
    gplev1: GpioPinLevel1Register,
    _reserved4: u32,
    gpeds0: GpioEventDetectStatus0Register,
    gpeds1: GpioEventDetectStatus1Register,
    _reserved5: u32,
    gpren0: GpioRisingEdgeDetectEnable0Register,
    gpren1: GpioRisingEdgeDetectEnable1Register,
    _reserved6: u32,
    gpfen0: GpioFallingEdgeDetectEnable0Register,
    gpfen1: GpioFallingEdgeDetectEnable1Register,
    _reserved7: u32,
    gphen0: GpioHighDetectEnable0Register,
    gphen1: GpioHighDetectEnable1Register,
    _reserved8: u32,
    gplen0: GpioLowDetectEnable0Register,
    gplen1: GpioLowDetectEnable1Register,
    _reserved9: u32,
    gparen0: GpioAsyncRisingEdgeDetectEnable0Register,
    gparen1: GpioAsyncRisingEdgeDetectEnable1Register,
    _reserved10: u32,
    gpafen0: GpioAsyncFallingEdgeDetectEnable0Register,
    gpafen1: GpioAsyncFallingEdgeDetectEnable1Register,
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
    /// GPIO pin is an input
    Input = 0b000,

    /// GPIO pin is an output
    Output = 0b001,

    /// GPIO pin takes alternative function 0
    Alt0 = 0b100,

    /// GPIO pin takes alternative function 1
    Alt1 = 0b101,

    /// GPIO pin takes alternative function 2
    Alt2 = 0b110,

    /// GPIO pin takes alternative function 3
    Alt3 = 0b111,

    /// GPIO pin takes alternative function 4
    Alt4 = 0b011,

    /// GPIO pin takes alternative function 5
    Alt5 = 0b010,
}

#[derive(MmioReadWrite)]
#[repr(C)]
#[bitfield(u32)]
pub struct GpioFunctionSelect0Register {
    #[bits(27..=29, rw)]
    fsel9: FunctionSelectValue,

    #[bits(24..=26, rw)]
    fsel8: FunctionSelectValue,

    #[bits(21..=23, rw)]
    fsel7: FunctionSelectValue,

    #[bits(18..=20, rw)]
    fsel6: FunctionSelectValue,

    #[bits(15..=17, rw)]
    fsel5: FunctionSelectValue,

    #[bits(12..=14, rw)]
    fsel4: FunctionSelectValue,

    #[bits(9..=11, rw)]
    fsel3: FunctionSelectValue,

    #[bits(6..=8, rw)]
    fsel2: FunctionSelectValue,

    #[bits(3..=5, rw)]
    fsel1: FunctionSelectValue,

    #[bits(0..=2, rw)]
    fsel0: FunctionSelectValue,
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

#[derive(MmioReadWrite)]
#[repr(C)]
#[bitfield(u32)]
pub struct GpioFunctionSelect2Register {
    #[bits(27..=29, rw)]
    fsel29: FunctionSelectValue,

    #[bits(24..=26, rw)]
    fsel28: FunctionSelectValue,

    #[bits(21..=23, rw)]
    fsel27: FunctionSelectValue,

    #[bits(18..=20, rw)]
    fsel26: FunctionSelectValue,

    #[bits(15..=17, rw)]
    fsel25: FunctionSelectValue,

    #[bits(12..=14, rw)]
    fsel24: FunctionSelectValue,

    #[bits(9..=11, rw)]
    fsel23: FunctionSelectValue,

    #[bits(6..=8, rw)]
    fsel22: FunctionSelectValue,

    #[bits(3..=5, rw)]
    fsel21: FunctionSelectValue,

    #[bits(0..=2, rw)]
    fsel20: FunctionSelectValue,
}

#[derive(MmioReadWrite)]
#[repr(C)]
#[bitfield(u32)]
pub struct GpioFunctionSelect3Register {
    #[bits(27..=29, rw)]
    fsel39: FunctionSelectValue,

    #[bits(24..=26, rw)]
    fsel38: FunctionSelectValue,

    #[bits(21..=23, rw)]
    fsel37: FunctionSelectValue,

    #[bits(18..=20, rw)]
    fsel36: FunctionSelectValue,

    #[bits(15..=17, rw)]
    fsel35: FunctionSelectValue,

    #[bits(12..=14, rw)]
    fsel34: FunctionSelectValue,

    #[bits(9..=11, rw)]
    fsel33: FunctionSelectValue,

    #[bits(6..=8, rw)]
    fsel32: FunctionSelectValue,

    #[bits(3..=5, rw)]
    fsel31: FunctionSelectValue,

    #[bits(0..=2, rw)]
    fsel30: FunctionSelectValue,
}

#[derive(MmioReadWrite)]
#[repr(C)]
#[bitfield(u32)]
pub struct GpioFunctionSelect4Register {
    #[bits(27..=29, rw)]
    fsel49: FunctionSelectValue,

    #[bits(24..=26, rw)]
    fsel48: FunctionSelectValue,

    #[bits(21..=23, rw)]
    fsel47: FunctionSelectValue,

    #[bits(18..=20, rw)]
    fsel46: FunctionSelectValue,

    #[bits(15..=17, rw)]
    fsel45: FunctionSelectValue,

    #[bits(12..=14, rw)]
    fsel44: FunctionSelectValue,

    #[bits(9..=11, rw)]
    fsel43: FunctionSelectValue,

    #[bits(6..=8, rw)]
    fsel42: FunctionSelectValue,

    #[bits(3..=5, rw)]
    fsel41: FunctionSelectValue,

    #[bits(0..=2, rw)]
    fsel40: FunctionSelectValue,
}

#[derive(MmioReadWrite)]
#[repr(C)]
#[bitfield(u32)]
pub struct GpioFunctionSelect5Register {
    #[bits(9..=11, rw)]
    fsel53: FunctionSelectValue,

    #[bits(6..=8, rw)]
    fsel52: FunctionSelectValue,

    #[bits(3..=5, rw)]
    fsel51: FunctionSelectValue,

    #[bits(0..=2, rw)]
    fsel50: FunctionSelectValue,
}

#[derive(MmioReadWrite)]
#[repr(C)]
#[bitfield(u32)]
pub struct GpioPinOutputSet0Register {
    #[bit(31, rw)]
    set_31: bool,

    #[bit(30, rw)]
    set_30: bool,

    #[bit(29, rw)]
    set_29: bool,

    #[bit(28, rw)]
    set_28: bool,

    #[bit(27, rw)]
    set_27: bool,

    #[bit(26, rw)]
    set_26: bool,

    #[bit(25, rw)]
    set_25: bool,

    #[bit(24, rw)]
    set_24: bool,

    #[bit(23, rw)]
    set_23: bool,

    #[bit(22, rw)]
    set_22: bool,

    #[bit(21, rw)]
    set_21: bool,

    #[bit(20, rw)]
    set_20: bool,

    #[bit(19, rw)]
    set_19: bool,

    #[bit(18, rw)]
    set_18: bool,

    #[bit(17, rw)]
    set_17: bool,

    #[bit(16, rw)]
    set_16: bool,

    #[bit(15, rw)]
    set_15: bool,

    #[bit(14, rw)]
    set_14: bool,

    #[bit(13, rw)]
    set_13: bool,

    #[bit(12, rw)]
    set_12: bool,

    #[bit(11, rw)]
    set_11: bool,

    #[bit(10, rw)]
    set_10: bool,

    #[bit(9, rw)]
    set_9: bool,

    #[bit(8, rw)]
    set_8: bool,

    #[bit(7, rw)]
    set_7: bool,

    #[bit(6, rw)]
    set_6: bool,

    #[bit(5, rw)]
    set_5: bool,

    #[bit(4, rw)]
    set_4: bool,

    #[bit(3, rw)]
    set_3: bool,

    #[bit(2, rw)]
    set_2: bool,

    #[bit(1, rw)]
    set_1: bool,

    #[bit(0, rw)]
    set_0: bool,
}

#[derive(MmioReadWrite)]
#[repr(C)]
#[bitfield(u32)]
pub struct GpioPinOutputSet1Register {
    #[bit(21, rw)]
    set_53: bool,

    #[bit(20, rw)]
    set_52: bool,

    #[bit(19, rw)]
    set_51: bool,

    #[bit(18, rw)]
    set_50: bool,

    #[bit(17, rw)]
    set_49: bool,

    #[bit(16, rw)]
    set_48: bool,

    #[bit(15, rw)]
    set_47: bool,

    #[bit(14, rw)]
    set_46: bool,

    #[bit(13, rw)]
    set_45: bool,

    #[bit(12, rw)]
    set_44: bool,

    #[bit(11, rw)]
    set_43: bool,

    #[bit(10, rw)]
    set_42: bool,

    #[bit(9, rw)]
    set_41: bool,

    #[bit(8, rw)]
    set_40: bool,

    #[bit(7, rw)]
    set_39: bool,

    #[bit(6, rw)]
    set_38: bool,

    #[bit(5, rw)]
    set_37: bool,

    #[bit(4, rw)]
    set_36: bool,

    #[bit(3, rw)]
    set_35: bool,

    #[bit(2, rw)]
    set_34: bool,

    #[bit(1, rw)]
    set_33: bool,

    #[bit(0, rw)]
    set_32: bool,
}

#[derive(MmioReadWrite)]
#[repr(C)]
#[bitfield(u32)]
pub struct GpioPinOutputClear0Register {
    #[bit(31, rw)]
    clear_31: bool,

    #[bit(30, rw)]
    clear_30: bool,

    #[bit(29, rw)]
    clear_29: bool,

    #[bit(28, rw)]
    clear_28: bool,

    #[bit(27, rw)]
    clear_27: bool,

    #[bit(26, rw)]
    clear_26: bool,

    #[bit(25, rw)]
    clear_25: bool,

    #[bit(24, rw)]
    clear_24: bool,

    #[bit(23, rw)]
    clear_23: bool,

    #[bit(22, rw)]
    clear_22: bool,

    #[bit(21, rw)]
    clear_21: bool,

    #[bit(20, rw)]
    clear_20: bool,

    #[bit(19, rw)]
    clear_19: bool,

    #[bit(18, rw)]
    clear_18: bool,

    #[bit(17, rw)]
    clear_17: bool,

    #[bit(16, rw)]
    clear_16: bool,

    #[bit(15, rw)]
    clear_15: bool,

    #[bit(14, rw)]
    clear_14: bool,

    #[bit(13, rw)]
    clear_13: bool,

    #[bit(12, rw)]
    clear_12: bool,

    #[bit(11, rw)]
    clear_11: bool,

    #[bit(10, rw)]
    clear_10: bool,

    #[bit(9, rw)]
    clear_9: bool,

    #[bit(8, rw)]
    clear_8: bool,

    #[bit(7, rw)]
    clear_7: bool,

    #[bit(6, rw)]
    clear_6: bool,

    #[bit(5, rw)]
    clear_5: bool,

    #[bit(4, rw)]
    clear_4: bool,

    #[bit(3, rw)]
    clear_3: bool,

    #[bit(2, rw)]
    clear_2: bool,

    #[bit(1, rw)]
    clear_1: bool,

    #[bit(0, rw)]
    clear_0: bool,
}

#[derive(MmioReadWrite)]
#[repr(C)]
#[bitfield(u32)]
pub struct GpioPinOutputClear1Register {
    #[bit(21, rw)]
    clear_53: bool,

    #[bit(20, rw)]
    clear_52: bool,

    #[bit(19, rw)]
    clear_51: bool,

    #[bit(18, rw)]
    clear_50: bool,

    #[bit(17, rw)]
    clear_49: bool,

    #[bit(16, rw)]
    clear_48: bool,

    #[bit(15, rw)]
    clear_47: bool,

    #[bit(14, rw)]
    clear_46: bool,

    #[bit(13, rw)]
    clear_45: bool,

    #[bit(12, rw)]
    clear_44: bool,

    #[bit(11, rw)]
    clear_43: bool,

    #[bit(10, rw)]
    clear_42: bool,

    #[bit(9, rw)]
    clear_41: bool,

    #[bit(8, rw)]
    clear_40: bool,

    #[bit(7, rw)]
    clear_39: bool,

    #[bit(6, rw)]
    clear_38: bool,

    #[bit(5, rw)]
    clear_37: bool,

    #[bit(4, rw)]
    clear_36: bool,

    #[bit(3, rw)]
    clear_35: bool,

    #[bit(2, rw)]
    clear_34: bool,

    #[bit(1, rw)]
    clear_33: bool,

    #[bit(0, rw)]
    clear_32: bool,
}

#[derive(MmioReadWrite)]
#[repr(C)]
#[bitfield(u32)]
pub struct GpioPinLevel0Register {
    #[bit(31, rw)]
    level_31: bool,

    #[bit(30, rw)]
    level_30: bool,

    #[bit(29, rw)]
    level_29: bool,

    #[bit(28, rw)]
    level_28: bool,

    #[bit(27, rw)]
    level_27: bool,

    #[bit(26, rw)]
    level_26: bool,

    #[bit(25, rw)]
    level_25: bool,

    #[bit(24, rw)]
    level_24: bool,

    #[bit(23, rw)]
    level_23: bool,

    #[bit(22, rw)]
    level_22: bool,

    #[bit(21, rw)]
    level_21: bool,

    #[bit(20, rw)]
    level_20: bool,

    #[bit(19, rw)]
    level_19: bool,

    #[bit(18, rw)]
    level_18: bool,

    #[bit(17, rw)]
    level_17: bool,

    #[bit(16, rw)]
    level_16: bool,

    #[bit(15, rw)]
    level_15: bool,

    #[bit(14, rw)]
    level_14: bool,

    #[bit(13, rw)]
    level_13: bool,

    #[bit(12, rw)]
    level_12: bool,

    #[bit(11, rw)]
    level_11: bool,

    #[bit(10, rw)]
    level_10: bool,

    #[bit(9, rw)]
    level_9: bool,

    #[bit(8, rw)]
    level_8: bool,

    #[bit(7, rw)]
    level_7: bool,

    #[bit(6, rw)]
    level_6: bool,

    #[bit(5, rw)]
    level_5: bool,

    #[bit(4, rw)]
    level_4: bool,

    #[bit(3, rw)]
    level_3: bool,

    #[bit(2, rw)]
    level_2: bool,

    #[bit(1, rw)]
    level_1: bool,

    #[bit(0, rw)]
    level_0: bool,
}

#[derive(MmioReadWrite)]
#[repr(C)]
#[bitfield(u32)]
pub struct GpioPinLevel1Register {
    #[bit(21, rw)]
    level_53: bool,

    #[bit(20, rw)]
    level_52: bool,

    #[bit(19, rw)]
    level_51: bool,

    #[bit(18, rw)]
    level_50: bool,

    #[bit(17, rw)]
    level_49: bool,

    #[bit(16, rw)]
    level_48: bool,

    #[bit(15, rw)]
    level_47: bool,

    #[bit(14, rw)]
    level_46: bool,

    #[bit(13, rw)]
    level_45: bool,

    #[bit(12, rw)]
    level_44: bool,

    #[bit(11, rw)]
    level_43: bool,

    #[bit(10, rw)]
    level_42: bool,

    #[bit(9, rw)]
    level_41: bool,

    #[bit(8, rw)]
    level_40: bool,

    #[bit(7, rw)]
    level_39: bool,

    #[bit(6, rw)]
    level_38: bool,

    #[bit(5, rw)]
    level_37: bool,

    #[bit(4, rw)]
    level_36: bool,

    #[bit(3, rw)]
    level_35: bool,

    #[bit(2, rw)]
    level_34: bool,

    #[bit(1, rw)]
    level_33: bool,

    #[bit(0, rw)]
    level_32: bool,
}

#[derive(MmioReadWrite)]
#[repr(C)]
#[bitfield(u32)]
pub struct GpioEventDetectStatus0Register {
    #[bit(31, rw)]
    event_detect_status_31: bool,

    #[bit(30, rw)]
    event_detect_status_30: bool,

    #[bit(29, rw)]
    event_detect_status_29: bool,

    #[bit(28, rw)]
    event_detect_status_28: bool,

    #[bit(27, rw)]
    event_detect_status_27: bool,

    #[bit(26, rw)]
    event_detect_status_26: bool,

    #[bit(25, rw)]
    event_detect_status_25: bool,

    #[bit(24, rw)]
    event_detect_status_24: bool,

    #[bit(23, rw)]
    event_detect_status_23: bool,

    #[bit(22, rw)]
    event_detect_status_22: bool,

    #[bit(21, rw)]
    event_detect_status_21: bool,

    #[bit(20, rw)]
    event_detect_status_20: bool,

    #[bit(19, rw)]
    event_detect_status_19: bool,

    #[bit(18, rw)]
    event_detect_status_18: bool,

    #[bit(17, rw)]
    event_detect_status_17: bool,

    #[bit(16, rw)]
    event_detect_status_16: bool,

    #[bit(15, rw)]
    event_detect_status_15: bool,

    #[bit(14, rw)]
    event_detect_status_14: bool,

    #[bit(13, rw)]
    event_detect_status_13: bool,

    #[bit(12, rw)]
    event_detect_status_12: bool,

    #[bit(11, rw)]
    event_detect_status_11: bool,

    #[bit(10, rw)]
    event_detect_status_10: bool,

    #[bit(9, rw)]
    event_detect_status_9: bool,

    #[bit(8, rw)]
    event_detect_status_8: bool,

    #[bit(7, rw)]
    event_detect_status_7: bool,

    #[bit(6, rw)]
    event_detect_status_6: bool,

    #[bit(5, rw)]
    event_detect_status_5: bool,

    #[bit(4, rw)]
    event_detect_status_4: bool,

    #[bit(3, rw)]
    event_detect_status_3: bool,

    #[bit(2, rw)]
    event_detect_status_2: bool,

    #[bit(1, rw)]
    event_detect_status_1: bool,

    #[bit(0, rw)]
    event_detect_status_0: bool,
}

#[derive(MmioReadWrite)]
#[repr(C)]
#[bitfield(u32)]
pub struct GpioEventDetectStatus1Register {
    #[bit(21, rw)]
    event_detect_status_53: bool,

    #[bit(20, rw)]
    event_detect_status_52: bool,

    #[bit(19, rw)]
    event_detect_status_51: bool,

    #[bit(18, rw)]
    event_detect_status_50: bool,

    #[bit(17, rw)]
    event_detect_status_49: bool,

    #[bit(16, rw)]
    event_detect_status_48: bool,

    #[bit(15, rw)]
    event_detect_status_47: bool,

    #[bit(14, rw)]
    event_detect_status_46: bool,

    #[bit(13, rw)]
    event_detect_status_45: bool,

    #[bit(12, rw)]
    event_detect_status_44: bool,

    #[bit(11, rw)]
    event_detect_status_43: bool,

    #[bit(10, rw)]
    event_detect_status_42: bool,

    #[bit(9, rw)]
    event_detect_status_41: bool,

    #[bit(8, rw)]
    event_detect_status_40: bool,

    #[bit(7, rw)]
    event_detect_status_39: bool,

    #[bit(6, rw)]
    event_detect_status_38: bool,

    #[bit(5, rw)]
    event_detect_status_37: bool,

    #[bit(4, rw)]
    event_detect_status_36: bool,

    #[bit(3, rw)]
    event_detect_status_35: bool,

    #[bit(2, rw)]
    event_detect_status_34: bool,

    #[bit(1, rw)]
    event_detect_status_33: bool,

    #[bit(0, rw)]
    event_detect_status_32: bool,
}

#[derive(MmioReadWrite)]
#[repr(C)]
#[bitfield(u32)]
pub struct GpioRisingEdgeDetectEnable0Register {
    #[bit(31, rw)]
    rising_edge_detect_enable_31: bool,

    #[bit(30, rw)]
    rising_edge_detect_enable_30: bool,

    #[bit(29, rw)]
    rising_edge_detect_enable_29: bool,

    #[bit(28, rw)]
    rising_edge_detect_enable_28: bool,

    #[bit(27, rw)]
    rising_edge_detect_enable_27: bool,

    #[bit(26, rw)]
    rising_edge_detect_enable_26: bool,

    #[bit(25, rw)]
    rising_edge_detect_enable_25: bool,

    #[bit(24, rw)]
    rising_edge_detect_enable_24: bool,

    #[bit(23, rw)]
    rising_edge_detect_enable_23: bool,

    #[bit(22, rw)]
    rising_edge_detect_enable_22: bool,

    #[bit(21, rw)]
    rising_edge_detect_enable_21: bool,

    #[bit(20, rw)]
    rising_edge_detect_enable_20: bool,

    #[bit(19, rw)]
    rising_edge_detect_enable_19: bool,

    #[bit(18, rw)]
    rising_edge_detect_enable_18: bool,

    #[bit(17, rw)]
    rising_edge_detect_enable_17: bool,

    #[bit(16, rw)]
    rising_edge_detect_enable_16: bool,

    #[bit(15, rw)]
    rising_edge_detect_enable_15: bool,

    #[bit(14, rw)]
    rising_edge_detect_enable_14: bool,

    #[bit(13, rw)]
    rising_edge_detect_enable_13: bool,

    #[bit(12, rw)]
    rising_edge_detect_enable_12: bool,

    #[bit(11, rw)]
    rising_edge_detect_enable_11: bool,

    #[bit(10, rw)]
    rising_edge_detect_enable_10: bool,

    #[bit(9, rw)]
    rising_edge_detect_enable_9: bool,

    #[bit(8, rw)]
    rising_edge_detect_enable_8: bool,

    #[bit(7, rw)]
    rising_edge_detect_enable_7: bool,

    #[bit(6, rw)]
    rising_edge_detect_enable_6: bool,

    #[bit(5, rw)]
    rising_edge_detect_enable_5: bool,

    #[bit(4, rw)]
    rising_edge_detect_enable_4: bool,

    #[bit(3, rw)]
    rising_edge_detect_enable_3: bool,

    #[bit(2, rw)]
    rising_edge_detect_enable_2: bool,

    #[bit(1, rw)]
    rising_edge_detect_enable_1: bool,

    #[bit(0, rw)]
    rising_edge_detect_enable_0: bool,
}

#[derive(MmioReadWrite)]
#[repr(C)]
#[bitfield(u32)]
pub struct GpioRisingEdgeDetectEnable1Register {
    #[bit(21, rw)]
    rising_edge_detect_enable_53: bool,

    #[bit(20, rw)]
    rising_edge_detect_enable_52: bool,

    #[bit(19, rw)]
    rising_edge_detect_enable_51: bool,

    #[bit(18, rw)]
    rising_edge_detect_enable_50: bool,

    #[bit(17, rw)]
    rising_edge_detect_enable_49: bool,

    #[bit(16, rw)]
    rising_edge_detect_enable_48: bool,

    #[bit(15, rw)]
    rising_edge_detect_enable_47: bool,

    #[bit(14, rw)]
    rising_edge_detect_enable_46: bool,

    #[bit(13, rw)]
    rising_edge_detect_enable_45: bool,

    #[bit(12, rw)]
    rising_edge_detect_enable_44: bool,

    #[bit(11, rw)]
    rising_edge_detect_enable_43: bool,

    #[bit(10, rw)]
    rising_edge_detect_enable_42: bool,

    #[bit(9, rw)]
    rising_edge_detect_enable_41: bool,

    #[bit(8, rw)]
    rising_edge_detect_enable_40: bool,

    #[bit(7, rw)]
    rising_edge_detect_enable_39: bool,

    #[bit(6, rw)]
    rising_edge_detect_enable_38: bool,

    #[bit(5, rw)]
    rising_edge_detect_enable_37: bool,

    #[bit(4, rw)]
    rising_edge_detect_enable_36: bool,

    #[bit(3, rw)]
    rising_edge_detect_enable_35: bool,

    #[bit(2, rw)]
    rising_edge_detect_enable_34: bool,

    #[bit(1, rw)]
    rising_edge_detect_enable_33: bool,

    #[bit(0, rw)]
    rising_edge_detect_enable_32: bool,
}

#[derive(MmioReadWrite)]
#[repr(C)]
#[bitfield(u32)]
pub struct GpioFallingEdgeDetectEnable0Register {
    #[bit(31, rw)]
    falling_edge_detect_enable_31: bool,

    #[bit(30, rw)]
    falling_edge_detect_enable_30: bool,

    #[bit(29, rw)]
    falling_edge_detect_enable_29: bool,

    #[bit(28, rw)]
    falling_edge_detect_enable_28: bool,

    #[bit(27, rw)]
    falling_edge_detect_enable_27: bool,

    #[bit(26, rw)]
    falling_edge_detect_enable_26: bool,

    #[bit(25, rw)]
    falling_edge_detect_enable_25: bool,

    #[bit(24, rw)]
    falling_edge_detect_enable_24: bool,

    #[bit(23, rw)]
    falling_edge_detect_enable_23: bool,

    #[bit(22, rw)]
    falling_edge_detect_enable_22: bool,

    #[bit(21, rw)]
    falling_edge_detect_enable_21: bool,

    #[bit(20, rw)]
    falling_edge_detect_enable_20: bool,

    #[bit(19, rw)]
    falling_edge_detect_enable_19: bool,

    #[bit(18, rw)]
    falling_edge_detect_enable_18: bool,

    #[bit(17, rw)]
    falling_edge_detect_enable_17: bool,

    #[bit(16, rw)]
    falling_edge_detect_enable_16: bool,

    #[bit(15, rw)]
    falling_edge_detect_enable_15: bool,

    #[bit(14, rw)]
    falling_edge_detect_enable_14: bool,

    #[bit(13, rw)]
    falling_edge_detect_enable_13: bool,

    #[bit(12, rw)]
    falling_edge_detect_enable_12: bool,

    #[bit(11, rw)]
    falling_edge_detect_enable_11: bool,

    #[bit(10, rw)]
    falling_edge_detect_enable_10: bool,

    #[bit(9, rw)]
    falling_edge_detect_enable_9: bool,

    #[bit(8, rw)]
    falling_edge_detect_enable_8: bool,

    #[bit(7, rw)]
    falling_edge_detect_enable_7: bool,

    #[bit(6, rw)]
    falling_edge_detect_enable_6: bool,

    #[bit(5, rw)]
    falling_edge_detect_enable_5: bool,

    #[bit(4, rw)]
    falling_edge_detect_enable_4: bool,

    #[bit(3, rw)]
    falling_edge_detect_enable_3: bool,

    #[bit(2, rw)]
    falling_edge_detect_enable_2: bool,

    #[bit(1, rw)]
    falling_edge_detect_enable_1: bool,

    #[bit(0, rw)]
    falling_edge_detect_enable_0: bool,
}

#[derive(MmioReadWrite)]
#[repr(C)]
#[bitfield(u32)]
pub struct GpioFallingEdgeDetectEnable1Register {
    #[bit(21, rw)]
    falling_edge_detect_enable_53: bool,

    #[bit(20, rw)]
    falling_edge_detect_enable_52: bool,

    #[bit(19, rw)]
    falling_edge_detect_enable_51: bool,

    #[bit(18, rw)]
    falling_edge_detect_enable_50: bool,

    #[bit(17, rw)]
    falling_edge_detect_enable_49: bool,

    #[bit(16, rw)]
    falling_edge_detect_enable_48: bool,

    #[bit(15, rw)]
    falling_edge_detect_enable_47: bool,

    #[bit(14, rw)]
    falling_edge_detect_enable_46: bool,

    #[bit(13, rw)]
    falling_edge_detect_enable_45: bool,

    #[bit(12, rw)]
    falling_edge_detect_enable_44: bool,

    #[bit(11, rw)]
    falling_edge_detect_enable_43: bool,

    #[bit(10, rw)]
    falling_edge_detect_enable_42: bool,

    #[bit(9, rw)]
    falling_edge_detect_enable_41: bool,

    #[bit(8, rw)]
    falling_edge_detect_enable_40: bool,

    #[bit(7, rw)]
    falling_edge_detect_enable_39: bool,

    #[bit(6, rw)]
    falling_edge_detect_enable_38: bool,

    #[bit(5, rw)]
    falling_edge_detect_enable_37: bool,

    #[bit(4, rw)]
    falling_edge_detect_enable_36: bool,

    #[bit(3, rw)]
    falling_edge_detect_enable_35: bool,

    #[bit(2, rw)]
    falling_edge_detect_enable_34: bool,

    #[bit(1, rw)]
    falling_edge_detect_enable_33: bool,

    #[bit(0, rw)]
    falling_edge_detect_enable_32: bool,
}

#[derive(MmioReadWrite)]
#[repr(C)]
#[bitfield(u32)]
pub struct GpioHighDetectEnable0Register {
    #[bit(31, rw)]
    high_detect_enable_31: bool,

    #[bit(30, rw)]
    high_detect_enable_30: bool,

    #[bit(29, rw)]
    high_detect_enable_29: bool,

    #[bit(28, rw)]
    high_detect_enable_28: bool,

    #[bit(27, rw)]
    high_detect_enable_27: bool,

    #[bit(26, rw)]
    high_detect_enable_26: bool,

    #[bit(25, rw)]
    high_detect_enable_25: bool,

    #[bit(24, rw)]
    high_detect_enable_24: bool,

    #[bit(23, rw)]
    high_detect_enable_23: bool,

    #[bit(22, rw)]
    high_detect_enable_22: bool,

    #[bit(21, rw)]
    high_detect_enable_21: bool,

    #[bit(20, rw)]
    high_detect_enable_20: bool,

    #[bit(19, rw)]
    high_detect_enable_19: bool,

    #[bit(18, rw)]
    high_detect_enable_18: bool,

    #[bit(17, rw)]
    high_detect_enable_17: bool,

    #[bit(16, rw)]
    high_detect_enable_16: bool,

    #[bit(15, rw)]
    high_detect_enable_15: bool,

    #[bit(14, rw)]
    high_detect_enable_14: bool,

    #[bit(13, rw)]
    high_detect_enable_13: bool,

    #[bit(12, rw)]
    high_detect_enable_12: bool,

    #[bit(11, rw)]
    high_detect_enable_11: bool,

    #[bit(10, rw)]
    high_detect_enable_10: bool,

    #[bit(9, rw)]
    high_detect_enable_9: bool,

    #[bit(8, rw)]
    high_detect_enable_8: bool,

    #[bit(7, rw)]
    high_detect_enable_7: bool,

    #[bit(6, rw)]
    high_detect_enable_6: bool,

    #[bit(5, rw)]
    high_detect_enable_5: bool,

    #[bit(4, rw)]
    high_detect_enable_4: bool,

    #[bit(3, rw)]
    high_detect_enable_3: bool,

    #[bit(2, rw)]
    high_detect_enable_2: bool,

    #[bit(1, rw)]
    high_detect_enable_1: bool,

    #[bit(0, rw)]
    high_detect_enable_0: bool,
}

#[derive(MmioReadWrite)]
#[repr(C)]
#[bitfield(u32)]
pub struct GpioHighDetectEnable1Register {
    #[bit(21, rw)]
    high_detect_enable_53: bool,

    #[bit(20, rw)]
    high_detect_enable_52: bool,

    #[bit(19, rw)]
    high_detect_enable_51: bool,

    #[bit(18, rw)]
    high_detect_enable_50: bool,

    #[bit(17, rw)]
    high_detect_enable_49: bool,

    #[bit(16, rw)]
    high_detect_enable_48: bool,

    #[bit(15, rw)]
    high_detect_enable_47: bool,

    #[bit(14, rw)]
    high_detect_enable_46: bool,

    #[bit(13, rw)]
    high_detect_enable_45: bool,

    #[bit(12, rw)]
    high_detect_enable_44: bool,

    #[bit(11, rw)]
    high_detect_enable_43: bool,

    #[bit(10, rw)]
    high_detect_enable_42: bool,

    #[bit(9, rw)]
    high_detect_enable_41: bool,

    #[bit(8, rw)]
    high_detect_enable_40: bool,

    #[bit(7, rw)]
    high_detect_enable_39: bool,

    #[bit(6, rw)]
    high_detect_enable_38: bool,

    #[bit(5, rw)]
    high_detect_enable_37: bool,

    #[bit(4, rw)]
    high_detect_enable_36: bool,

    #[bit(3, rw)]
    high_detect_enable_35: bool,

    #[bit(2, rw)]
    high_detect_enable_34: bool,

    #[bit(1, rw)]
    high_detect_enable_33: bool,

    #[bit(0, rw)]
    high_detect_enable_32: bool,
}

#[derive(MmioReadWrite)]
#[repr(C)]
#[bitfield(u32)]
pub struct GpioLowDetectEnable0Register {
    #[bit(31, rw)]
    low_detect_enable_31: bool,

    #[bit(30, rw)]
    low_detect_enable_30: bool,

    #[bit(29, rw)]
    low_detect_enable_29: bool,

    #[bit(28, rw)]
    low_detect_enable_28: bool,

    #[bit(27, rw)]
    low_detect_enable_27: bool,

    #[bit(26, rw)]
    low_detect_enable_26: bool,

    #[bit(25, rw)]
    low_detect_enable_25: bool,

    #[bit(24, rw)]
    low_detect_enable_24: bool,

    #[bit(23, rw)]
    low_detect_enable_23: bool,

    #[bit(22, rw)]
    low_detect_enable_22: bool,

    #[bit(21, rw)]
    low_detect_enable_21: bool,

    #[bit(20, rw)]
    low_detect_enable_20: bool,

    #[bit(19, rw)]
    low_detect_enable_19: bool,

    #[bit(18, rw)]
    low_detect_enable_18: bool,

    #[bit(17, rw)]
    low_detect_enable_17: bool,

    #[bit(16, rw)]
    low_detect_enable_16: bool,

    #[bit(15, rw)]
    low_detect_enable_15: bool,

    #[bit(14, rw)]
    low_detect_enable_14: bool,

    #[bit(13, rw)]
    low_detect_enable_13: bool,

    #[bit(12, rw)]
    low_detect_enable_12: bool,

    #[bit(11, rw)]
    low_detect_enable_11: bool,

    #[bit(10, rw)]
    low_detect_enable_10: bool,

    #[bit(9, rw)]
    low_detect_enable_9: bool,

    #[bit(8, rw)]
    low_detect_enable_8: bool,

    #[bit(7, rw)]
    low_detect_enable_7: bool,

    #[bit(6, rw)]
    low_detect_enable_6: bool,

    #[bit(5, rw)]
    low_detect_enable_5: bool,

    #[bit(4, rw)]
    low_detect_enable_4: bool,

    #[bit(3, rw)]
    low_detect_enable_3: bool,

    #[bit(2, rw)]
    low_detect_enable_2: bool,

    #[bit(1, rw)]
    low_detect_enable_1: bool,

    #[bit(0, rw)]
    low_detect_enable_0: bool,
}

#[derive(MmioReadWrite)]
#[repr(C)]
#[bitfield(u32)]
pub struct GpioLowDetectEnable1Register {
    #[bit(21, rw)]
    low_detect_enable_53: bool,

    #[bit(20, rw)]
    low_detect_enable_52: bool,

    #[bit(19, rw)]
    low_detect_enable_51: bool,

    #[bit(18, rw)]
    low_detect_enable_50: bool,

    #[bit(17, rw)]
    low_detect_enable_49: bool,

    #[bit(16, rw)]
    low_detect_enable_48: bool,

    #[bit(15, rw)]
    low_detect_enable_47: bool,

    #[bit(14, rw)]
    low_detect_enable_46: bool,

    #[bit(13, rw)]
    low_detect_enable_45: bool,

    #[bit(12, rw)]
    low_detect_enable_44: bool,

    #[bit(11, rw)]
    low_detect_enable_43: bool,

    #[bit(10, rw)]
    low_detect_enable_42: bool,

    #[bit(9, rw)]
    low_detect_enable_41: bool,

    #[bit(8, rw)]
    low_detect_enable_40: bool,

    #[bit(7, rw)]
    low_detect_enable_39: bool,

    #[bit(6, rw)]
    low_detect_enable_38: bool,

    #[bit(5, rw)]
    low_detect_enable_37: bool,

    #[bit(4, rw)]
    low_detect_enable_36: bool,

    #[bit(3, rw)]
    low_detect_enable_35: bool,

    #[bit(2, rw)]
    low_detect_enable_34: bool,

    #[bit(1, rw)]
    low_detect_enable_33: bool,

    #[bit(0, rw)]
    low_detect_enable_32: bool,
}

#[derive(MmioReadWrite)]
#[repr(C)]
#[bitfield(u32)]
pub struct GpioAsyncRisingEdgeDetectEnable0Register {
    #[bit(31, rw)]
    async_rising_edge_detect_enable_31: bool,

    #[bit(30, rw)]
    async_rising_edge_detect_enable_30: bool,

    #[bit(29, rw)]
    async_rising_edge_detect_enable_29: bool,

    #[bit(28, rw)]
    async_rising_edge_detect_enable_28: bool,

    #[bit(27, rw)]
    async_rising_edge_detect_enable_27: bool,

    #[bit(26, rw)]
    async_rising_edge_detect_enable_26: bool,

    #[bit(25, rw)]
    async_rising_edge_detect_enable_25: bool,

    #[bit(24, rw)]
    async_rising_edge_detect_enable_24: bool,

    #[bit(23, rw)]
    async_rising_edge_detect_enable_23: bool,

    #[bit(22, rw)]
    async_rising_edge_detect_enable_22: bool,

    #[bit(21, rw)]
    async_rising_edge_detect_enable_21: bool,

    #[bit(20, rw)]
    async_rising_edge_detect_enable_20: bool,

    #[bit(19, rw)]
    async_rising_edge_detect_enable_19: bool,

    #[bit(18, rw)]
    async_rising_edge_detect_enable_18: bool,

    #[bit(17, rw)]
    async_rising_edge_detect_enable_17: bool,

    #[bit(16, rw)]
    async_rising_edge_detect_enable_16: bool,

    #[bit(15, rw)]
    async_rising_edge_detect_enable_15: bool,

    #[bit(14, rw)]
    async_rising_edge_detect_enable_14: bool,

    #[bit(13, rw)]
    async_rising_edge_detect_enable_13: bool,

    #[bit(12, rw)]
    async_rising_edge_detect_enable_12: bool,

    #[bit(11, rw)]
    async_rising_edge_detect_enable_11: bool,

    #[bit(10, rw)]
    async_rising_edge_detect_enable_10: bool,

    #[bit(9, rw)]
    async_rising_edge_detect_enable_9: bool,

    #[bit(8, rw)]
    async_rising_edge_detect_enable_8: bool,

    #[bit(7, rw)]
    async_rising_edge_detect_enable_7: bool,

    #[bit(6, rw)]
    async_rising_edge_detect_enable_6: bool,

    #[bit(5, rw)]
    async_rising_edge_detect_enable_5: bool,

    #[bit(4, rw)]
    async_rising_edge_detect_enable_4: bool,

    #[bit(3, rw)]
    async_rising_edge_detect_enable_3: bool,

    #[bit(2, rw)]
    async_rising_edge_detect_enable_2: bool,

    #[bit(1, rw)]
    async_rising_edge_detect_enable_1: bool,

    #[bit(0, rw)]
    async_rising_edge_detect_enable_0: bool,
}

#[derive(MmioReadWrite)]
#[repr(C)]
#[bitfield(u32)]
pub struct GpioAsyncRisingEdgeDetectEnable1Register {
    #[bit(21, rw)]
    async_rising_edge_detect_enable_53: bool,

    #[bit(20, rw)]
    async_rising_edge_detect_enable_52: bool,

    #[bit(19, rw)]
    async_rising_edge_detect_enable_51: bool,

    #[bit(18, rw)]
    async_rising_edge_detect_enable_50: bool,

    #[bit(17, rw)]
    async_rising_edge_detect_enable_49: bool,

    #[bit(16, rw)]
    async_rising_edge_detect_enable_48: bool,

    #[bit(15, rw)]
    async_rising_edge_detect_enable_47: bool,

    #[bit(14, rw)]
    async_rising_edge_detect_enable_46: bool,

    #[bit(13, rw)]
    async_rising_edge_detect_enable_45: bool,

    #[bit(12, rw)]
    async_rising_edge_detect_enable_44: bool,

    #[bit(11, rw)]
    async_rising_edge_detect_enable_43: bool,

    #[bit(10, rw)]
    async_rising_edge_detect_enable_42: bool,

    #[bit(9, rw)]
    async_rising_edge_detect_enable_41: bool,

    #[bit(8, rw)]
    async_rising_edge_detect_enable_40: bool,

    #[bit(7, rw)]
    async_rising_edge_detect_enable_39: bool,

    #[bit(6, rw)]
    async_rising_edge_detect_enable_38: bool,

    #[bit(5, rw)]
    async_rising_edge_detect_enable_37: bool,

    #[bit(4, rw)]
    async_rising_edge_detect_enable_36: bool,

    #[bit(3, rw)]
    async_rising_edge_detect_enable_35: bool,

    #[bit(2, rw)]
    async_rising_edge_detect_enable_34: bool,

    #[bit(1, rw)]
    async_rising_edge_detect_enable_33: bool,

    #[bit(0, rw)]
    async_rising_edge_detect_enable_32: bool,
}

#[derive(MmioReadWrite)]
#[repr(C)]
#[bitfield(u32)]
pub struct GpioAsyncFallingEdgeDetectEnable0Register {
    #[bit(31, rw)]
    async_falling_edge_detect_enable_31: bool,

    #[bit(30, rw)]
    async_falling_edge_detect_enable_30: bool,

    #[bit(29, rw)]
    async_falling_edge_detect_enable_29: bool,

    #[bit(28, rw)]
    async_falling_edge_detect_enable_28: bool,

    #[bit(27, rw)]
    async_falling_edge_detect_enable_27: bool,

    #[bit(26, rw)]
    async_falling_edge_detect_enable_26: bool,

    #[bit(25, rw)]
    async_falling_edge_detect_enable_25: bool,

    #[bit(24, rw)]
    async_falling_edge_detect_enable_24: bool,

    #[bit(23, rw)]
    async_falling_edge_detect_enable_23: bool,

    #[bit(22, rw)]
    async_falling_edge_detect_enable_22: bool,

    #[bit(21, rw)]
    async_falling_edge_detect_enable_21: bool,

    #[bit(20, rw)]
    async_falling_edge_detect_enable_20: bool,

    #[bit(19, rw)]
    async_falling_edge_detect_enable_19: bool,

    #[bit(18, rw)]
    async_falling_edge_detect_enable_18: bool,

    #[bit(17, rw)]
    async_falling_edge_detect_enable_17: bool,

    #[bit(16, rw)]
    async_falling_edge_detect_enable_16: bool,

    #[bit(15, rw)]
    async_falling_edge_detect_enable_15: bool,

    #[bit(14, rw)]
    async_falling_edge_detect_enable_14: bool,

    #[bit(13, rw)]
    async_falling_edge_detect_enable_13: bool,

    #[bit(12, rw)]
    async_falling_edge_detect_enable_12: bool,

    #[bit(11, rw)]
    async_falling_edge_detect_enable_11: bool,

    #[bit(10, rw)]
    async_falling_edge_detect_enable_10: bool,

    #[bit(9, rw)]
    async_falling_edge_detect_enable_9: bool,

    #[bit(8, rw)]
    async_falling_edge_detect_enable_8: bool,

    #[bit(7, rw)]
    async_falling_edge_detect_enable_7: bool,

    #[bit(6, rw)]
    async_falling_edge_detect_enable_6: bool,

    #[bit(5, rw)]
    async_falling_edge_detect_enable_5: bool,

    #[bit(4, rw)]
    async_falling_edge_detect_enable_4: bool,

    #[bit(3, rw)]
    async_falling_edge_detect_enable_3: bool,

    #[bit(2, rw)]
    async_falling_edge_detect_enable_2: bool,

    #[bit(1, rw)]
    async_falling_edge_detect_enable_1: bool,

    #[bit(0, rw)]
    async_falling_edge_detect_enable_0: bool,
}

#[derive(MmioReadWrite)]
#[repr(C)]
#[bitfield(u32)]
pub struct GpioAsyncFallingEdgeDetectEnable1Register {
    #[bit(21, rw)]
    async_falling_edge_detect_enable_53: bool,

    #[bit(20, rw)]
    async_falling_edge_detect_enable_52: bool,

    #[bit(19, rw)]
    async_falling_edge_detect_enable_51: bool,

    #[bit(18, rw)]
    async_falling_edge_detect_enable_50: bool,

    #[bit(17, rw)]
    async_falling_edge_detect_enable_49: bool,

    #[bit(16, rw)]
    async_falling_edge_detect_enable_48: bool,

    #[bit(15, rw)]
    async_falling_edge_detect_enable_47: bool,

    #[bit(14, rw)]
    async_falling_edge_detect_enable_46: bool,

    #[bit(13, rw)]
    async_falling_edge_detect_enable_45: bool,

    #[bit(12, rw)]
    async_falling_edge_detect_enable_44: bool,

    #[bit(11, rw)]
    async_falling_edge_detect_enable_43: bool,

    #[bit(10, rw)]
    async_falling_edge_detect_enable_42: bool,

    #[bit(9, rw)]
    async_falling_edge_detect_enable_41: bool,

    #[bit(8, rw)]
    async_falling_edge_detect_enable_40: bool,

    #[bit(7, rw)]
    async_falling_edge_detect_enable_39: bool,

    #[bit(6, rw)]
    async_falling_edge_detect_enable_38: bool,

    #[bit(5, rw)]
    async_falling_edge_detect_enable_37: bool,

    #[bit(4, rw)]
    async_falling_edge_detect_enable_36: bool,

    #[bit(3, rw)]
    async_falling_edge_detect_enable_35: bool,

    #[bit(2, rw)]
    async_falling_edge_detect_enable_34: bool,

    #[bit(1, rw)]
    async_falling_edge_detect_enable_33: bool,

    #[bit(0, rw)]
    async_falling_edge_detect_enable_32: bool,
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
