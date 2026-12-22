#![allow(unsafe_op_in_unsafe_fn)]
#![allow(unused_variables)]
#![allow(unused_assignments)]
#![no_std]

use core::{ffi::CStr, panic::PanicInfo};

use crate::genesis::{
    F16_abs, F16_mul, F16_sin, F16_toInt, SYS_doVBlankProcess, VDP_clearText, VDP_drawText,
};

mod genesis;

#[unsafe(no_mangle)]
unsafe extern "C" fn rust_main(hard_reset: bool) -> ! {
    let mut x = FASTFIX16!(0);
    loop {
        x += FASTFIX16!(1);
        let pos = F16_toInt(F16_abs(F16_mul(F16_sin(x), FASTFIX16!(4)))) as u16;
        for y in 0..(pos + 3) {
            VDP_clearText(0, y, 40);
        }
        VDP_drawText(c"Hello SGDK From Rust!".as_ptr(), pos, pos);
        SYS_doVBlankProcess();
    }
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    unsafe {
        let cstr = match info.message().as_str() {
            Some(a) => CStr::from_bytes_with_nul_unchecked(a.as_bytes()),
            None => c"",
        };
        VDP_clearText(0, 0, 40);
        VDP_drawText(cstr.as_ptr(), 0, 0);
    }
    loop {}
}

#[unsafe(no_mangle)]
extern "C" fn abort() {
    loop {}
}
