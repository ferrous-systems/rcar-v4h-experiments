//! Semihosting hello-world for Renesas R-Car V4H Real-Time Cores

#![no_std]
#![no_main]

use core::fmt::{self, Write as _};
use core::hint;

mod gpio;
mod mpu;

/// The entry-point to the Rust application.
#[aarch32_rt::entry]
fn kmain() -> ! {
    mpu::enable();

    _ = writeln!(Uart, "\r"); // skip pass "=>" prompt in u-boot
    _ = writeln!(Uart, "Hello from Rust\r");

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

struct Uart;

impl fmt::Write for Uart {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        const HSICF_BASE: u32 = 0xE654_0000;
        // Transmit FIFO data register
        const SCFTDR_OFFSET: u32 = 0xC;
        // Serial status register
        const SCFSR_OFFSET: u32 = 0x10;
        // Transmit FIFO Data Empty
        const SCFSR_TDFE: u16 = 1 << 5;
        // Transmission end
        const SCFSR_TEND: u16 = 1 << 6;

        const HSICF_SCFTDR: *mut u8 = (HSICF_BASE + SCFTDR_OFFSET) as *mut u8;
        const HSICF_SCFSR: *mut u16 = (HSICF_BASE + SCFSR_OFFSET) as *mut u16;

        // the serial part has already been initialized by the bootloader so no
        // lazy initialization needed
        for byte in s.as_bytes() {
            // SAFETY: this is strongly ordered memory; reads/writes are single-instructions (i.e.
            // no torn reads/writes); and race conditions are not unsafe in Rust
            unsafe {
                loop {
                    let scfsr = HSICF_SCFSR.read_volatile();
                    let tx_fifo_is_below_transmit_trigger = scfsr & SCFSR_TDFE != 0;
                    let transmission_has_ended = scfsr & SCFSR_TEND != 0;

                    if tx_fifo_is_below_transmit_trigger && transmission_has_ended {
                        // yes, this may lose data because of a race condition with the A cores; that's
                        // not great but it's memory safe
                        HSICF_SCFTDR.write_volatile(*byte);
                        // clear flags
                        HSICF_SCFSR.write_volatile(scfsr & !(SCFSR_TDFE | SCFSR_TEND));

                        break;
                    } else {
                        hint::spin_loop();
                    }
                }
            }
        }

        Ok(())
    }
}
