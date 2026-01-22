//! A racy UART driver for the HSCIF.
//!
//! This UART is also used by U-Boot running on the Cortex-A cluster.

use core::fmt;

pub struct Uart;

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

        fn write_byte(byte: u8) {
            unsafe {
                loop {
                    let scfsr = HSICF_SCFSR.read_volatile();
                    let tx_fifo_is_below_transmit_trigger = scfsr & SCFSR_TDFE != 0;
                    let transmission_has_ended = scfsr & SCFSR_TEND != 0;

                    if tx_fifo_is_below_transmit_trigger && transmission_has_ended {
                        // yes, this may lose data because of a race condition with the A cores; that's
                        // not great but it's memory safe
                        HSICF_SCFTDR.write_volatile(byte);
                        // clear flags
                        HSICF_SCFSR.write_volatile(scfsr & !(SCFSR_TDFE | SCFSR_TEND));

                        break;
                    } else {
                        core::hint::spin_loop();
                    }
                }
            }
        }

        // the serial part has already been initialized by the bootloader so no
        // lazy initialization needed
        for byte in s.as_bytes() {
            // SAFETY: this is strongly ordered memory; reads/writes are single-instructions (i.e.
            // no torn reads/writes); and race conditions are not unsafe in Rust
            if *byte == b'\n' {
                write_byte(b'\r');
            }
            write_byte(*byte);
        }

        Ok(())
    }
}
