//! # Low-level GPIO for the R-Car V4H

/// Base address for Bus Domain 0, Group 7
pub const PFC_DOMAIN0_GROUP7_BASE_RW: usize = 0xE606_1800;

#[repr(C)]
#[derive(derive_mmio::Mmio)]
pub struct GpioGroup {
    /// LSI Multiplexed Pin Setting Mask Register.
    ///
    /// Writing a value to any register from among the GPIO/peripheral function
    /// select register GPSR, peripheral function select registers, DRV control
    /// registers, TDSEL control register, POWER Condition control register, LSI
    /// pin pull-enable register PUEN, LSI pin pull-up/down control register
    /// PUD, and Module Select Register MODSEL Bus Domain Protection Register
    /// DMPR, Port Safe state Select Register PSSR and Port Safe state Enable
    /// Register PSER is enabled by writing the inverse of the value to this
    /// register
    pmmr: u32,
    /// LSI Multiplexed Pin Setting Mask Enable Register
    pmer: u32,
    /// Padding
    _reserved0: [u32; 6],
    /// Domain protection register N
    dmpr: [u32; 4],
    /// Padding
    _reserved1: [u32; 4],
    /// GPIO/Peripheral Function Select Register.
    ///
    /// * `0` = GPIO
    /// * `1` = Peripheral
    ///
    /// Note: Requires PMMR unlock
    gpsr: u32,
    /// Padding
    _reserved2: [u32; 7],
    /// Peripheral Function Select Registers
    ///
    /// Note: Requires PMMR unlock
    ipsr: [u32; 4],
    /// Padding
    _reserved3: [u32; 4],
    /// DRV Control Register
    ///
    /// Note: Requires PMMR unlock
    drvctrl: [u32; 4],
    /// Padding
    _reserved4: [u32; 4],
    /// POWER Condition Control Register
    ///
    /// Note: Requires PMMR unlock
    poc: u32,
    /// Padding
    _reserved5: [u32; 7],
    /// LSI pin pull-enable register
    ///
    /// Note: Requires PMMR unlock
    puen: u32,
    /// Padding
    _reserved6: [u32; 7],
    /// LSI pin pull-up/down register
    ///
    /// Note: Requires PMMR unlock
    pud: u32,
    /// Padding
    _reserved7: [u32; 7],
    /// Module Select Register
    ///
    /// Note: Requires PMMR unlock
    modsel: u32,
    /// Padding
    _reserved8: [u32; 7],
    /// TDSEL Control Register
    ///
    /// Note: Requires PMMR unlock
    tdsel: [u32; 2],
    /// Padding
    _reserved9: [u32; 14],
    /// Port Safe state Enable Register
    ///
    /// Note: Requires PMMR unlock
    pser: u32,
    /// Port Safe state Select Register
    ///
    /// Note: Requires PMMR unlock
    pssr: [u32; 2],
    /// Port Safe state Select Register 1
    ps1sr: u32,
    /// Padding
    _reserved10: [u32; 5],
    /// General IO/interrupt Switching Register
    iointsel: u32,
    /// General input/output Switching Register
    ///
    /// * `1` = Output
    /// * `0` = Input
    inoutsel: u32,
    /// General Output Register
    ///
    /// * `1` = High
    /// * `0` = Low
    outdt: u32,
    /// General Input Register
    #[mmio(PureRead)]
    indt: u32,
    /// Interrupt Display Register
    #[mmio(PureRead)]
    intdt: u32,
    /// Interrupt Clear Register
    #[mmio(Write)]
    intclr: u32,
    /// Interrupt Mask Register
    intmsk: u32,
    /// Interrupt Mask Clear Register
    #[mmio(Write)]
    mskclr: u32,
    /// Positive/Negative Logic Select Register
    ///
    /// * `0` - Positive Logic
    /// * `1` - Negative Logic
    posne: u32,
    /// Edge/Level Select Register
    ///
    /// * `0` - Level
    /// * `1` - Edge
    edgelevel: u32,
    /// Chattering Prevention On/Off Register
    filonoff: u32,
    /// Chatting Prevention Clock Select Register
    filclksel: u32,
    /// Padding
    _reserved11: [u32; 4],
    /// Output Data Select Register
    outdtsel: u32,
    /// Output Data High Register
    outdth: u32,
    /// Output Data Low Register
    outdtl: u32,
    /// One edge/Both edge Select Register
    bothedge: u32,
    /// General Input Enable Register
    inen: u32,
}

impl GpioGroup {
    pub const unsafe fn new_domain0_group7() -> MmioGpioGroup<'static> {
        unsafe { GpioGroup::new_mmio_at(PFC_DOMAIN0_GROUP7_BASE_RW) }
    }
}

impl<'a> MmioGpioGroup<'a> {
    pub fn modify_with_pmmr<F>(&mut self, field: LockedField, f: F)
    where
        F: FnOnce(u32) -> u32,
    {
        let value = match field {
            LockedField::Gpsr => self.read_gpsr(),
            LockedField::Ipsr(n) => self.read_ipsr(n).unwrap(),
            LockedField::Drvctrl(n) => self.read_drvctrl(n).unwrap(),
            LockedField::Poc => self.read_poc(),
            LockedField::Puen => self.read_puen(),
            LockedField::Pud => self.read_pud(),
            LockedField::Modsel => self.read_modsel(),
            LockedField::Tdsel(n) => self.read_tdsel(n).unwrap(),
            LockedField::Pser => self.read_pser(),
            LockedField::Pssr(n) => self.read_pssr(n).unwrap(),
        };
        let value = f(value);
        self.write_pmmr(!value);
        match field {
            LockedField::Gpsr => self.write_gpsr(value),
            LockedField::Ipsr(n) => self.write_ipsr(n, value).unwrap(),
            LockedField::Drvctrl(n) => self.write_drvctrl(n, value).unwrap(),
            LockedField::Poc => self.write_poc(value),
            LockedField::Puen => self.write_puen(value),
            LockedField::Pud => self.write_pud(value),
            LockedField::Modsel => self.write_modsel(value),
            LockedField::Tdsel(n) => self.write_tdsel(n, value).unwrap(),
            LockedField::Pser => self.write_pser(value),
            LockedField::Pssr(n) => self.write_pssr(n, value).unwrap(),
        };
    }
}

/// Which locked field to modify
#[allow(unused)]
pub enum LockedField {
    /// Modify the GPSR field
    Gpsr,
    /// Modify the IPSR field
    Ipsr(usize),
    /// Modify the DrvCtrl field
    Drvctrl(usize),
    /// Modify the POC field
    Poc,
    /// Modify the PUEN field
    Puen,
    /// Modify the PUD field
    Pud,
    /// Modify the MODSEL field
    Modsel,
    /// Modify the TDSEL field
    Tdsel(usize),
    /// Modify the PSER field
    Pser,
    /// Modify the PSSR field
    Pssr(usize),
}
