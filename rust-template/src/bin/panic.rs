#![no_std]
#![no_main]

use rcarv4h_rust_demo::mpu;

#[aarch32_rt::entry]
fn main() -> ! {
    mpu::enable();

    panic!("Panicking");
}
