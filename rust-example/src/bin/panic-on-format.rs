//! double ~~panic~~ acquire failure path

#![no_std]
#![no_main]

use core::hint;

use defmt::println;
use rcarv4h_rust_demo::mpu;

#[aarch32_rt::entry]
fn main() -> ! {
    mpu::enable();

    println!("before");
    println!("-> {} <-", PanicOnFormat);
    println!("after");

    loop {
        hint::spin_loop()
    }
}

struct PanicOnFormat;

impl defmt::Format for PanicOnFormat {
    fn format(&self, _fmt: defmt::Formatter) {
        panic!("nested acquire")
    }
}
