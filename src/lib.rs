#![allow(unsafe_op_in_unsafe_fn)]
#![allow(unused_variables)]
#![allow(unused_assignments)]
#![no_std]

use core::panic::PanicInfo;

use crate::genesis::{SYS_doVBlankProcess, VDP_drawText};

mod genesis;

#[unsafe(no_mangle)]
unsafe extern "C" fn rust_main(hard_reset: bool) -> ! {
    VDP_drawText(c"Hello SGDK From Rust!".as_ptr(), 12, 12);
    loop {
        SYS_doVBlankProcess();
    }
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    loop {}
}
