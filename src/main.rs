#![no_std]
#![no_main]

mod sbi;
mod console;
mod panic;
mod trap;

use core::arch::global_asm;

global_asm!(include_str!("entry.asm"));

#[unsafe(no_mangle)]
pub fn rust_main() -> !{
    println!("Hello RISC-V {:?}",0x55 + 0xaa);
    trap::init();
    unsafe{
    core::arch::asm!("ecall");
    }
    println!("Hello RISC-V {:?}",0x55 + 0xaa);
    sbi::shutdown();
}