use alloc::format;
use alloc::string::{String, ToString};

use log::info;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct MPG(u16);

impl MPG {
    pub const UNDEFINED: Self = Self(u16::MAX);
    pub const MAX_VALUE: u16 = 9999;

    pub fn calculate(injection_volume: u16, engine_rpm: u16, vehicle_speed: u16) -> Self {
        const COMBINED_SCALER: u64 = 8029316;

        let numerator: u64 = vehicle_speed as u64 * COMBINED_SCALER;
        let denominator: u64 = (injection_volume as u32 * engine_rpm as u32) as u64;

        let result = if let Some(quotient) = numerator.checked_div(denominator) {
            quotient.min(Self::MAX_VALUE as u64) as u16
        } else {
            Self::MAX_VALUE
        };

        Self(result)
    }
}

impl ToString for MPG {
    fn to_string(&self) -> String {
        if *self == Self::UNDEFINED {
            "-----".to_string()
        } else {
            // pad to width of 4 with spaces, width of 3 with 0s
            let mut string = format!("{:>4}", format!("{:03}", self.0));
            string.insert(string.len() - 2, '.');
            string
        }
    }
}
