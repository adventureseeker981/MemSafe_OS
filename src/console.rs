use core::fmt::Write;
use core::fmt;
use crate::sbi;

struct Stdout;

impl fmt::Write for Stdout {
    fn write_str(&mut self, s: &str) -> core::fmt::Result{
        for &c in s.as_bytes(){
            sbi::console_print(c as usize);
        }
        Ok(())
    }
}

pub fn print(args: fmt::Arguments) {
    Stdout.write_fmt(args).unwrap();
}

#[macro_export]
macro_rules! print{
    ($($arg:tt)*)=>{
        $crate::console::print(format_args!($($arg)*));
    }
}

#[macro_export]
macro_rules! println{
    ()=>{
        $crate::print!("\n");
    };
    ($fmt:expr)=>{
        $crate::print!(concat!($fmt,"\n"));
    };
    ($fmt:expr, $($arg:tt)*)=>{
        $crate::print!(concat!($fmt,"\n"), $($arg)*);
    }
}