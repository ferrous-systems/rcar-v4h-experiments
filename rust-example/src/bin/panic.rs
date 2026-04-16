#![no_std]
#![no_main]

use aarch32_rt::exception;
use rcarv4h_rust_demo::mpu;

#[aarch32_rt::entry]
fn main() -> ! {
    mpu::enable();

    do_hvc1();

    panic!("Panicking");
}

/// This is our HVC exception handler
#[exception(HypervisorCall)]
fn hvc_handler(hsr: u32, frame: &aarch32_rt::Frame) -> u32 {
    let hsr = aarch32_cpu::register::Hsr::new_with_raw_value(hsr);
    defmt::println!("In hvc_handler, with {:?}, {:?}", defmt::Debug2Format(&hsr), defmt::Debug2Format(frame));
    0x12345678
}

#[instruction_set(arm::a32)]
fn do_hvc1() -> u32 {
    aarch32_cpu::hvc6!(
        0xABCD,
        0x1000_0000,
        0x1000_0001,
        0x1000_0002,
        0x1000_0003,
        0x1000_0004,
        0x1000_0005
    )
}