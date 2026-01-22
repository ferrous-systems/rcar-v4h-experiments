//! A racy UART driver for the HSCIF.
//!
//! This UART is also used by U-Boot running on the Cortex-A cluster.

use core::cell::UnsafeCell;
use core::sync::atomic::{self, AtomicBool};

use critical_section::RestoreState;

#[defmt::global_logger]
struct Logger;

static UART: Uart = Uart::new();

struct Uart {
    cs_restore: UnsafeCell<RestoreState>,
    encoder: UnsafeCell<defmt::Encoder>,
    taken: AtomicBool,
}

impl Uart {
    const fn new() -> Self {
        Self {
            cs_restore: UnsafeCell::new(RestoreState::invalid()),
            encoder: UnsafeCell::new(defmt::Encoder::new()),
            taken: AtomicBool::new(false),
        }
    }

    fn acquire(&self) {
        // NOTE this won't stop FIQ but the handler is unsafe to implement so that's OK
        let restore = unsafe { critical_section::acquire() };

        if self.taken.load(atomic::Ordering::Relaxed) {
            panic!("defmt logger taken reentrantly")
        }

        self.taken.store(true, atomic::Ordering::Relaxed);

        // SAFETY: inside a critical section
        unsafe {
            self.cs_restore.get().write(restore);
            (*self.encoder.get()).start_frame(|encoded| {
                for byte in encoded {
                    write_byte(*byte)
                }
            })
        }
    }

    unsafe fn flush(&self) {
        // no action
    }

    unsafe fn release(&self) {
        if !self.taken.load(atomic::Ordering::Relaxed) {
            // release out of context
            return;
        }

        // SAFETY: inside a critical section
        unsafe {
            (*self.encoder.get()).end_frame(|encoded| {
                for byte in encoded {
                    write_byte(*byte)
                }
            })
        }

        self.taken.store(false, atomic::Ordering::Relaxed);
        unsafe {
            let restore = self.cs_restore.get().read();
            critical_section::release(restore);
        }
    }

    unsafe fn write(&self, bytes: &[u8]) {
        if !self.taken.load(atomic::Ordering::Relaxed) {
            // write out of critical section
            return;
        }

        // SAFETY: inside a critical section
        unsafe {
            (*self.encoder.get()).write(bytes, |encoded| {
                for byte in encoded {
                    write_byte(*byte)
                }
            })
        }
    }
}

unsafe impl defmt::Logger for Logger {
    fn acquire() {
        UART.acquire()
    }

    unsafe fn flush() {
        unsafe { UART.flush() }
    }

    unsafe fn release() {
        unsafe { UART.release() }
    }

    unsafe fn write(bytes: &[u8]) {
        unsafe { UART.write(bytes) }
    }
}

unsafe impl Sync for Uart {}

fn write_byte(byte: u8) {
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
