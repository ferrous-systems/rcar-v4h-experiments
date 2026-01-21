//! Semihosting hello-world for Renesas R-Car V4H Real-Time Cores

#![no_std]
#![no_main]

mod gpio;
mod mpu;

/// The entry-point to the Rust application.
#[aarch32_rt::entry]
fn kmain() -> ! {
    mpu::enable();

    // delay
    for _ in 0..1_000_000 {
        aarch32_cpu::asm::nop();
    }

    let mut gpio = unsafe { gpio::GpioGroup::new_domain0_group7() };
    // Set GP7[0..=2] as GPIO (0), not Peripheral (1)
    gpio.modify_with_pmmr(gpio::LockedField::Gpsr, |w| w & !0b111);
    // Set GP7[0..=2] as outputs (1 = Output)
    gpio.modify_inoutsel(|w| w | 0b111);

    loop {
        // flip LEDs
        gpio.modify_outdt(|w| w ^ 0b111);
        // delay
        for _ in 0..100_000_000 {
            aarch32_cpu::asm::nop();
        }
    }
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}
