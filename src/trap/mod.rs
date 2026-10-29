

use core::arch::global_asm;
use crate::println;
global_asm!(include_str!("trap.S"));

use riscv::{self, register::{
    scause::{self,Trap, Exception},  stval, stvec::{self, TrapMode},
}};

#[repr(C)]
pub struct TrapContext{
    gen_pps_reg: [usize; 32],
    s_status_csr: usize,
    sepc_csr: usize
}

pub fn init(){
    unsafe extern "C" {
        fn __alltraps();
    }
    unsafe{
        stvec::write(__alltraps as *const () as usize, TrapMode::Direct);
    }
}

fn instruction_len(pc: usize) -> usize {
    let low_half = unsafe{ core::ptr::read_volatile(pc as *const u16 )};
    if low_half & 0b11 == 0b11{
        4
    }
    else{
        2
    }
}

#[unsafe(no_mangle)]
pub fn trap_handler(cx: &mut TrapContext) -> &mut TrapContext {
    let scause = scause::read().cause();
    let stval = stval::read();
    match scause{
        Trap::Exception(Exception::Breakpoint) =>{ 
            println!("Trap::Exception(Breakpoint) at sepc:{:#x}, scause:{:?}, stval:{:#x}",cx.sepc_csr, scause, stval);
            cx.sepc_csr += instruction_len(cx.sepc_csr)
        },
        _ => {
            println!("{:#?}123",scause);
            println!("{:#?}456",stval);
            println!("{:#?}789",cx.sepc_csr);
            cx.sepc_csr += instruction_len(cx.sepc_csr);
        },
    }   
    cx
}