//! double acquire failure path

#![no_std]
#![no_main]

use core::hint;

use defmt::println;
use rcarv4h_rust_demo::mpu;

#[aarch32_rt::entry]
fn main() -> ! {
    mpu::enable();

    println!("before");
    println!("-> {} <-", PrintOnFormat);
    println!("after");

    loop {
        hint::spin_loop()
    }
}

struct PrintOnFormat;

impl defmt::Format for PrintOnFormat {
    fn format(&self, _fmt: defmt::Formatter) {
        println!("nested acquire")
    }
}
