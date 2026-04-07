#![no_std]

//! Common code for the White Hawk examples

use core::ptr::NonNull;
use core::sync::atomic::{AtomicBool, Ordering::Relaxed};

use aarch32_cpu::generic_timer::{El1VirtualTimer, GenericTimer};
use arm_gic::{
    UniqueMmioPointer,
    gicv3::{GicCpuInterface, GicV3},
};

pub mod gpio;
pub mod mpu;
mod uart;

/// Offset from PERIPHBASE for GIC Distributor
pub const GICD_BASE_OFFSET: usize = 0x0000_0000;

/// Offset from PERIPHBASE for the first GIC Redistributor
pub const GICR_BASE_OFFSET: usize = 0x0010_0000;

pub struct Peripherals {
    pub gic: GicV3<'static>,
    pub virtual_timer: El1VirtualTimer,
}

/// Initialise the CPU and get the peripherals
pub fn init() -> Peripherals {
    static FREE: AtomicBool = AtomicBool::new(true);

    mpu::enable();

    assert!(FREE.swap(false, Relaxed), "Peripherals already taken");

    defmt::debug!(
        "Rust running at {:?}",
        aarch32_cpu::register::Cpsr::read().mode()
    );

    // Get the GIC address by reading CBAR
    let periphbase = aarch32_cpu::register::ImpCbar::read().periphbase();
    defmt::debug!("Found PERIPHBASE 0x{:08x}", periphbase);
    let gicd_base = periphbase.wrapping_byte_add(GICD_BASE_OFFSET);
    let gicr_base = periphbase.wrapping_byte_add(GICR_BASE_OFFSET);

    // Initialise the GIC.
    defmt::debug!(
        "Creating GIC driver @ {:08x} / {:08x}",
        gicd_base,
        gicr_base
    );
    let gicd = unsafe { UniqueMmioPointer::new(NonNull::new(gicd_base.cast()).unwrap()) };
    let gicr_base = NonNull::new(gicr_base.cast()).unwrap();
    let mut gic: GicV3 = unsafe { GicV3::new(gicd, gicr_base, 1, false) };
    defmt::debug!("Calling gic.setup(0)");
    gic.setup(0);
    GicCpuInterface::set_priority_mask(0x80);

    Peripherals {
        gic,
        virtual_timer: unsafe { El1VirtualTimer::new() },
    }
}

/// Called when the application raises an unrecoverable `panic!`.
///
/// Prints the panic to the defmt logger and then spins.
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    static PANICKING: AtomicBool = AtomicBool::new(false);

    if PANICKING
        .compare_exchange(false, true, Relaxed, Relaxed)
        .is_ok()
    {
        defmt::error!("PANIC: {:?}", info);
    }

    loop {
        core::hint::spin_loop();
    }
}

// Custom start-up code for R-Car V4H Cortex-R52 cores
//
// Replaces the equivalent routine in aarch32-rt, as we need to do extra things:
//
// * Configures the Frequency register for the Generic Timer to 8 MHz
#[cfg(target_arch = "arm")]
core::arch::global_asm!(
    r#"
    .section .text.startup
    .align 0

    .global _start
    _start:
        // Load Generic Timer frequency register before we leave EL2.
        // Experimentally we have determined the timer is running at 8 MHz
        ldr     r0, =16000000
        mcr     p15, 0, r0, c14, c0, 0
        b       _default_start
    "#
);

/// Get the current uptime in microseconds.
///
/// Assumes a 16 MHz tick.
pub fn uptime_us() -> u64 {
    let vgt = unsafe { El1VirtualTimer::new() };
    vgt.counter() / 16
}

defmt::timestamp!("{=u64:tus}", uptime_us());
