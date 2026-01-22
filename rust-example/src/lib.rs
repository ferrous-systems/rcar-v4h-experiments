#![no_std]

//! Common code for the White Hawk examples

pub mod gpio;
pub mod mpu;
pub mod uart;

/// Called when the application raises an unrecoverable `panic!`.
///
/// Prints the panic to the HSCIF UART and then spins.
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    use core::fmt::Write;
    use uart::Uart;
    _ = writeln!(Uart, "PANIC: {:?}", info);
    loop {
        core::hint::spin_loop();
    }
}
