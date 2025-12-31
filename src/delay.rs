use esp_hal::ram;

use crate::register::{self, mpcer, mpcmr};

/// CPU cycle performance counter as a delay provider
#[derive(Copy, Clone)]
pub struct CycleDelay {
    /// The clock speed of the core, in Hertz
    ticks_second: u32,
}

impl CycleDelay {
    /// Constructs the delay provider.
    /// `ticks_second` should be the clock speed of the core, in Hertz
    pub fn new(ticks_second: u32) -> Self {
        // make sure cpu cycle counter is initialized
        unsafe {
            mpcer::set(0b00000001);
            mpcmr::set(0b01);
        }

        Self { ticks_second }
    }
}

impl CycleDelay {
    #[inline]
    pub fn delay_ns(&self, ns: u32) {
        let start_cycle_count = register::mpccr::read() as u32;
        let delay_cycles = (((ns as u64) * (self.ticks_second as u64)) / 1_000_000_000u64) as u32;
        while ((register::mpccr::read() as u32).wrapping_sub(start_cycle_count)) <= delay_cycles {}
    }
}
