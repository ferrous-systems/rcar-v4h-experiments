//! Blinky LEDs for Renesas R-Car V4H Real-Time Cores on White Hawk

#![no_std]
#![no_main]

use core::fmt::Write;

use rcarv4h_rust_demo::{gpio, mpu, uart::Uart};

/// The entry-point to the Rust application.
#[aarch32_rt::entry]
fn main() -> ! {
    mpu::enable();

    _ = writeln!(Uart); // skip pass "=>" prompt in u-boot
    _ = writeln!(Uart, "Hello from Rust!");

    let mut gpio = unsafe { gpio::GpioGroup::new_domain0_group7() };
    // Set GP7[0..=2] as GPIO (0), not Peripheral (1)
    gpio.modify_with_pmmr(gpio::LockedField::Gpsr, |w| w & !0b111);
    // Set GP7[0..=2] as outputs (1 = Output)
    gpio.modify_inoutsel(|w| w | 0b111);

    loop {
        _ = writeln!(Uart, "Blink!");
        // flip LEDs
        gpio.modify_outdt(|w| w ^ 0b111);
        // delay
        for _ in 0..10_000_000 {
            aarch32_cpu::asm::nop();
        }
    }
}
