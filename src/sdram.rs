//! 16MByte SDRAM peripheral on F469 discovery board

use crate::hal;
use crate::hal::{fmc::FmcExt, pac::FMC};
use core::mem;
use stm32_fmc::devices::is42s32400f_6;
use stm32_fmc::{AddressPinSet, PinsSdram, SdramPinSet};
use stm32f4xx_hal::rcc::Clocks;

// Re-export FMC alternate pin types for the sdram_pins! macro
#[doc(hidden)]
pub use crate::hal::gpio::alt::fmc as alt;
#[macro_export]
macro_rules! sdram_pins {
    ($c:expr, $d:expr, $e:expr, $f:expr, $g:expr, $h:expr, $i:expr) => {
        (
            // address
            alt::A0::from($f.pf0.internal_pull_up(true)),
            alt::A1::from($f.pf1.internal_pull_up(true)),
            alt::A2::from($f.pf2.internal_pull_up(true)),
            alt::A3::from($f.pf3.internal_pull_up(true)),
            alt::A4::from($f.pf4.internal_pull_up(true)),
            alt::A5::from($f.pf5.internal_pull_up(true)),
            alt::A6::from($f.pf12.internal_pull_up(true)),
            alt::A7::from($f.pf13.internal_pull_up(true)),
            alt::A8::from($f.pf14.internal_pull_up(true)),
            alt::A9::from($f.pf15.internal_pull_up(true)),
            alt::A10::from($g.pg0.internal_pull_up(true)),
            alt::A11::from($g.pg1.internal_pull_up(true)),
            // bank
            alt::Ba0::from($g.pg4.internal_pull_up(true)),
            alt::Ba1::from($g.pg5.internal_pull_up(true)),
            // data
            alt::D0::from($d.pd14.internal_pull_up(true)),
            alt::D1::from($d.pd15.internal_pull_up(true)),
            alt::D2::from($d.pd0.internal_pull_up(true)),
            alt::D3::from($d.pd1.internal_pull_up(true)),
            alt::D4::from($e.pe7.internal_pull_up(true)),
            alt::D5::from($e.pe8.internal_pull_up(true)),
            alt::D6::from($e.pe9.internal_pull_up(true)),
            alt::D7::from($e.pe10.internal_pull_up(true)),
            alt::D8::from($e.pe11.internal_pull_up(true)),
            alt::D9::from($e.pe12.internal_pull_up(true)),
            alt::D10::from($e.pe13.internal_pull_up(true)),
            alt::D11::from($e.pe14.internal_pull_up(true)),
            alt::D12::from($e.pe15.internal_pull_up(true)),
            alt::D13::from($d.pd8.internal_pull_up(true)),
            alt::D14::from($d.pd9.internal_pull_up(true)),
            alt::D15::from($d.pd10.internal_pull_up(true)),
            alt::D16::from($h.ph8.internal_pull_up(true)),
            alt::D17::from($h.ph9.internal_pull_up(true)),
            alt::D18::from($h.ph10.internal_pull_up(true)),
            alt::D19::from($h.ph11.internal_pull_up(true)),
            alt::D20::from($h.ph12.internal_pull_up(true)),
            alt::D21::from($h.ph13.internal_pull_up(true)),
            alt::D22::from($h.ph14.internal_pull_up(true)),
            alt::D23::from($h.ph15.internal_pull_up(true)),
            alt::D24::from($i.pi0.internal_pull_up(true)),
            alt::D25::from($i.pi1.internal_pull_up(true)),
            alt::D26::from($i.pi2.internal_pull_up(true)),
            alt::D27::from($i.pi3.internal_pull_up(true)),
            alt::D28::from($i.pi6.internal_pull_up(true)),
            alt::D29::from($i.pi7.internal_pull_up(true)),
            alt::D30::from($i.pi9.internal_pull_up(true)),
            alt::D31::from($i.pi10.internal_pull_up(true)),
            // NBL
            alt::Nbl0::from($e.pe0.internal_pull_up(true)),
            alt::Nbl1::from($e.pe1.internal_pull_up(true)),
            alt::Nbl2::from($i.pi4.internal_pull_up(true)),
            alt::Nbl3::from($i.pi5.internal_pull_up(true)),
            // Control
            alt::Sdcke0::from($h.ph2.internal_pull_up(true)),
            alt::Sdclk::from($g.pg8.internal_pull_up(true)),
            alt::Sdncas::from($g.pg15.internal_pull_up(true)),
            alt::Sdne0::from($h.ph3.internal_pull_up(true)),
            alt::Sdnras::from($f.pf11.internal_pull_up(true)),
            alt::Sdnwe::from($c.pc0.internal_pull_up(true)),
        )
    };
}
pub use sdram_pins;

/// GPIO pins remaining after SDRAM pin extraction, for use by SDIO (and optionally touch).
/// These pins are NOT used by the SDRAM interface.
pub struct SdramRemainders {
    pub pc1: hal::gpio::PC1<hal::gpio::Input>,
    pub pc8: hal::gpio::PC8<hal::gpio::Input>,
    pub pc9: hal::gpio::PC9<hal::gpio::Input>,
    pub pc10: hal::gpio::PC10<hal::gpio::Input>,
    pub pc11: hal::gpio::PC11<hal::gpio::Input>,
    pub pc12: hal::gpio::PC12<hal::gpio::Input>,
    pub pd2: hal::gpio::PD2<hal::gpio::Input>,
}

/// Split GPIO ports into SDRAM pins and remaining pins (for SDIO, etc.).
/// Returns (sdram_pins_tuple, SdramRemainders, PH7).
pub fn split_sdram_pins(
    gpioc: hal::gpio::gpioc::Parts,
    gpiod: hal::gpio::gpiod::Parts,
    gpioe: hal::gpio::gpioe::Parts,
    gpiof: hal::gpio::gpiof::Parts,
    gpiog: hal::gpio::gpiog::Parts,
    gpioh: hal::gpio::gpioh::Parts,
    gpioi: hal::gpio::gpioi::Parts,
) -> (
    (
        alt::A0, alt::A1, alt::A2, alt::A3, alt::A4, alt::A5,
        alt::A6, alt::A7, alt::A8, alt::A9, alt::A10, alt::A11,
        alt::Ba0, alt::Ba1,
        alt::D0, alt::D1, alt::D2, alt::D3, alt::D4, alt::D5,
        alt::D6, alt::D7, alt::D8, alt::D9, alt::D10, alt::D11,
        alt::D12, alt::D13, alt::D14, alt::D15, alt::D16, alt::D17,
        alt::D18, alt::D19, alt::D20, alt::D21, alt::D22, alt::D23,
        alt::D24, alt::D25, alt::D26, alt::D27, alt::D28, alt::D29,
        alt::D30, alt::D31,
        alt::Nbl0, alt::Nbl1, alt::Nbl2, alt::Nbl3,
        alt::Sdcke0, alt::Sdclk, alt::Sdncas, alt::Sdne0, alt::Sdnras, alt::Sdnwe,
    ),
    SdramRemainders,
    hal::gpio::PH7<hal::gpio::Input>,
) {
    let remainders = SdramRemainders {
        pc1: gpioc.pc1.into_pull_down_input(),
        pc8: gpioc.pc8.into_floating_input(),
        pc9: gpioc.pc9.into_floating_input(),
        pc10: gpioc.pc10.into_floating_input(),
        pc11: gpioc.pc11.into_floating_input(),
        pc12: gpioc.pc12.into_floating_input(),
        pd2: gpiod.pd2.into_floating_input(),
    };
    let ph7 = gpioh.ph7.into_floating_input();
    let sdram_pins = (
        alt::A0::from(gpiof.pf0.internal_pull_up(true)),
        alt::A1::from(gpiof.pf1.internal_pull_up(true)),
        alt::A2::from(gpiof.pf2.internal_pull_up(true)),
        alt::A3::from(gpiof.pf3.internal_pull_up(true)),
        alt::A4::from(gpiof.pf4.internal_pull_up(true)),
        alt::A5::from(gpiof.pf5.internal_pull_up(true)),
        alt::A6::from(gpiof.pf12.internal_pull_up(true)),
        alt::A7::from(gpiof.pf13.internal_pull_up(true)),
        alt::A8::from(gpiof.pf14.internal_pull_up(true)),
        alt::A9::from(gpiof.pf15.internal_pull_up(true)),
        alt::A10::from(gpiog.pg0.internal_pull_up(true)),
        alt::A11::from(gpiog.pg1.internal_pull_up(true)),
        alt::Ba0::from(gpiog.pg4.internal_pull_up(true)),
        alt::Ba1::from(gpiog.pg5.internal_pull_up(true)),
        alt::D0::from(gpiod.pd14.internal_pull_up(true)),
        alt::D1::from(gpiod.pd15.internal_pull_up(true)),
        alt::D2::from(gpiod.pd0.internal_pull_up(true)),
        alt::D3::from(gpiod.pd1.internal_pull_up(true)),
        alt::D4::from(gpioe.pe7.internal_pull_up(true)),
        alt::D5::from(gpioe.pe8.internal_pull_up(true)),
        alt::D6::from(gpioe.pe9.internal_pull_up(true)),
        alt::D7::from(gpioe.pe10.internal_pull_up(true)),
        alt::D8::from(gpioe.pe11.internal_pull_up(true)),
        alt::D9::from(gpioe.pe12.internal_pull_up(true)),
        alt::D10::from(gpioe.pe13.internal_pull_up(true)),
        alt::D11::from(gpioe.pe14.internal_pull_up(true)),
        alt::D12::from(gpioe.pe15.internal_pull_up(true)),
        alt::D13::from(gpiod.pd8.internal_pull_up(true)),
        alt::D14::from(gpiod.pd9.internal_pull_up(true)),
        alt::D15::from(gpiod.pd10.internal_pull_up(true)),
        alt::D16::from(gpioh.ph8.internal_pull_up(true)),
        alt::D17::from(gpioh.ph9.internal_pull_up(true)),
        alt::D18::from(gpioh.ph10.internal_pull_up(true)),
        alt::D19::from(gpioh.ph11.internal_pull_up(true)),
        alt::D20::from(gpioh.ph12.internal_pull_up(true)),
        alt::D21::from(gpioh.ph13.internal_pull_up(true)),
        alt::D22::from(gpioh.ph14.internal_pull_up(true)),
        alt::D23::from(gpioh.ph15.internal_pull_up(true)),
        alt::D24::from(gpioi.pi0.internal_pull_up(true)),
        alt::D25::from(gpioi.pi1.internal_pull_up(true)),
        alt::D26::from(gpioi.pi2.internal_pull_up(true)),
        alt::D27::from(gpioi.pi3.internal_pull_up(true)),
        alt::D28::from(gpioi.pi6.internal_pull_up(true)),
        alt::D29::from(gpioi.pi7.internal_pull_up(true)),
        alt::D30::from(gpioi.pi9.internal_pull_up(true)),
        alt::D31::from(gpioi.pi10.internal_pull_up(true)),
        alt::Nbl0::from(gpioe.pe0.internal_pull_up(true)),
        alt::Nbl1::from(gpioe.pe1.internal_pull_up(true)),
        alt::Nbl2::from(gpioi.pi4.internal_pull_up(true)),
        alt::Nbl3::from(gpioi.pi5.internal_pull_up(true)),
        alt::Sdcke0::from(gpioh.ph2.internal_pull_up(true)),
        alt::Sdclk::from(gpiog.pg8.internal_pull_up(true)),
        alt::Sdncas::from(gpiog.pg15.internal_pull_up(true)),
        alt::Sdne0::from(gpioh.ph3.internal_pull_up(true)),
        alt::Sdnras::from(gpiof.pf11.internal_pull_up(true)),
        alt::Sdnwe::from(gpioc.pc0.internal_pull_up(true)),
    );
    (sdram_pins, remainders, ph7)
}

pub struct Sdram {
    pub mem: *mut u32,
    pub words: usize,
}

impl Sdram {
    pub fn new<BANK: SdramPinSet, ADDR: AddressPinSet, PINS: PinsSdram<BANK, ADDR>>(
        fmc: FMC,
        pins: PINS,
        clocks: &Clocks,
        delay: &mut hal::timer::SysDelay,
    ) -> Self {
        Self {
            mem: fmc
                .sdram(pins, is42s32400f_6::Is42s32400f6 {}, clocks)
                .init(delay),
            words: 16 * 1024 * 1024 / mem::size_of::<u32>(),
        }
    }
}
