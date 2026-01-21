//! S32Z2 MPU set-up code
//!
//! The configuration of the MPU on this chip is *mandatory*. You cannot access
//! any peripherals using the default MPU 'background' configuration that
//! applies when the MPU is disabled.

use crate::uart::Uart;
use core::fmt::Write;

use aarch32_cpu::{
    self as _,
    pmsav8::{
        Cacheable, El1AccessPerms, El1Config, El1Mpu, El1Region, El1Shareability, MemAttr,
        RwAllocPolicy,
    },
};

/// Enable extra debug output over DCC
static VERBOSE_DEBUGGING: bool = false;

/// Index of MAIR Attr used for peripheral regions
const MPU_MAIR_INDEX_DEVICE: u8 = 0;

/// Index of MAIR Attr used for code/data regions
const MPU_MAIR_INDEX_WRITEBACK: u8 = 1;

/// Basic MPU config for the R8A779G2
static MPU_CONFIG: El1Config = El1Config {
    background_config: false,
    regions: &[
        // region 0: 0x00000000--0x3FFFFFFF AttrIndx=1(Write-Back)
        El1Region {
            range: 0x0000_0000 as *mut u8..=0x3FFF_FFFF as *mut u8,
            shareability: El1Shareability::NonShareable,
            access: El1AccessPerms::ReadWrite,
            no_exec: false,
            mair: MPU_MAIR_INDEX_WRITEBACK,
            enable: true,
        },
        // region 1: 0x40000000--0xBFFFFFFF AttrIndx=1(Write-Back)
        El1Region {
            range: 0x4000_0000 as *mut u8..=0xBFFF_FFFF as *mut u8,
            shareability: El1Shareability::NonShareable,
            access: El1AccessPerms::ReadWrite,
            no_exec: false,
            mair: MPU_MAIR_INDEX_WRITEBACK,
            enable: true,
        },
        // region 2: 0xC0000000--0xDFFFFFFF AttrIndx=0(Device)
        El1Region {
            range: 0xC000_0000 as *mut u8..=0xDFFF_FFFF as *mut u8,
            shareability: El1Shareability::NonShareable,
            access: El1AccessPerms::ReadWrite,
            no_exec: true,
            mair: MPU_MAIR_INDEX_DEVICE,
            enable: true,
        },
        // region 3: 0xE0000000--0xE1FFFFFF AttrIndx=0(Device)
        El1Region {
            range: 0xE000_0000 as *mut u8..=0xE1FF_FFFF as *mut u8,
            shareability: El1Shareability::NonShareable,
            access: El1AccessPerms::ReadWrite,
            no_exec: true,
            mair: MPU_MAIR_INDEX_DEVICE,
            enable: true,
        },
        // region 4: 0xE2000000--0xE42FFFFF AttrIndx=1(Write-Back)
        El1Region {
            range: 0xE200_0000 as *mut u8..=0xE42F_FFFF as *mut u8,
            shareability: El1Shareability::NonShareable,
            access: El1AccessPerms::ReadWrite,
            no_exec: false,
            mair: MPU_MAIR_INDEX_WRITEBACK,
            enable: true,
        },
        // region 5: 0xE4300000--0xE62FFFFF AttrIndx=0(Device)
        El1Region {
            range: 0xE430_0000 as *mut u8..=0xE62F_FFFF as *mut u8,
            shareability: El1Shareability::NonShareable,
            access: El1AccessPerms::ReadWrite,
            no_exec: true,
            mair: MPU_MAIR_INDEX_DEVICE,
            enable: true,
        },
        // region 6: 0xE6300000--0xE63FFFFF AttrIndx=1(Write-Back)
        El1Region {
            range: 0xE630_0000 as *mut u8..=0xE63F_FFFF as *mut u8,
            shareability: El1Shareability::NonShareable,
            access: El1AccessPerms::ReadWrite,
            no_exec: false,
            mair: MPU_MAIR_INDEX_WRITEBACK,
            enable: true,
        },
        // region 7: 0xE6400000--0xEB0FFFFF AttrIndx=0(Device)
        El1Region {
            range: 0xE640_0000 as *mut u8..=0xEB0F_FFFF as *mut u8,
            shareability: El1Shareability::NonShareable,
            access: El1AccessPerms::ReadWrite,
            no_exec: true,
            mair: MPU_MAIR_INDEX_DEVICE,
            enable: true,
        },
        // region 8: 0xEB100000--0xEB127FFF AttrIndx=1(Write-Back)
        El1Region {
            range: 0xEB10_0000 as *mut u8..=0xEB12_7FFF as *mut u8,
            shareability: El1Shareability::NonShareable,
            access: El1AccessPerms::ReadWriteNoEL0,
            no_exec: false,
            mair: MPU_MAIR_INDEX_WRITEBACK,
            enable: true,
        },
        // region 9: 0xEB128000--0xEB1FFFFF AttrIndx=0(Device)
        El1Region {
            range: 0xEB12_8000 as *mut u8..=0xEB1F_FFFF as *mut u8,
            shareability: El1Shareability::NonShareable,
            access: El1AccessPerms::ReadWriteNoEL0,
            no_exec: true,
            mair: MPU_MAIR_INDEX_DEVICE,
            enable: true,
        },
        // region 10: 0xEB200000--0xEB3FFFFF AttrIndx=1(Write-Back)
        El1Region {
            range: 0xEB20_0000 as *mut u8..=0xEB3F_FFFF as *mut u8,
            shareability: El1Shareability::NonShareable,
            access: El1AccessPerms::ReadWriteNoEL0,
            no_exec: false,
            mair: MPU_MAIR_INDEX_WRITEBACK,
            enable: true,
        },
        // region 11: 0xEB400000--0xFFFFFFFF AttrIndx=0(Device)
        El1Region {
            range: 0xEB40_0000 as *mut u8..=0xFFFF_FFFF as *mut u8,
            shareability: El1Shareability::NonShareable,
            access: El1AccessPerms::ReadWriteNoEL0,
            no_exec: true,
            mair: MPU_MAIR_INDEX_DEVICE,
            enable: true,
        },
    ],
    memory_attributes: &[
        // MPU_MAIR_INDEX_DEVICE
        MemAttr::StronglyOrdered,
        // MPU_MAIR_INDEX_WRITEBACK
        MemAttr::NormalMemory {
            outer: Cacheable::WriteBackNonTransient(RwAllocPolicy::RW),
            inner: Cacheable::WriteBackNonTransient(RwAllocPolicy::RW),
        },
    ],
};

/// Set up the MPU
pub fn enable() {
    let mut mpu = unsafe { El1Mpu::new() };
    if VERBOSE_DEBUGGING {
        _ = writeln!(Uart, "Initial MPU state...");
        for idx in 0..mpu.num_regions() {
            if let Some(region) = mpu.get_region(idx) {
                if region.enable {
                    _ = writeln!(Uart, "Region {}: {:?}", idx, region);
                }
            }
        }
    }

    _ = writeln!(Uart, "Set up MPU...");
    mpu.configure(&MPU_CONFIG).expect("MPU Config");

    for idx in 0..mpu.num_regions() {
        if let Some(region) = mpu.get_region(idx) {
            if region.enable {
                _ = writeln!(Uart, "Region {}: {:?}", idx, region);
            }
        }
    }
    mpu.enable();
}
