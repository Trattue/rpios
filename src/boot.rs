use core::arch::asm;

use crate::main;

mod start {
    use core::arch::naked_asm;

    #[unsafe(naked)]
    #[unsafe(link_section = ".init")]
    #[unsafe(no_mangle)]
    pub extern "C" fn _start() -> ! {
        naked_asm!(include_str!("boot.s"));
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn _start_rust() -> ! {
    unsafe { main() };
    loop {
        unsafe { asm!("wfe") };
    }
}
