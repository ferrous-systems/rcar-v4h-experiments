#![no_std]

//! Common code for the White Hawk examples

use core::sync::atomic::{self, AtomicBool};

pub mod gpio;
pub mod mpu;
mod uart;

/// Called when the application raises an unrecoverable `panic!`.
///
/// Prints the panic to the defmt logger and then spins.
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    static PANICKING: AtomicBool = AtomicBool::new(false);

    if PANICKING
        .compare_exchange(
            false,
            true,
            atomic::Ordering::Relaxed,
            atomic::Ordering::Relaxed,
        )
        .is_ok()
    {
        defmt::error!("PANIC: {:?}", info);
    }

    loop {
        core::hint::spin_loop();
    }
}
