use alloc::string::ToString;

use crate::lcd::Lcd1602a;
use crate::mpg::MPG;

// TODO: max update rate
pub struct DisplayController {
    lcd: Lcd1602a,
    last_mpg: MPG,
}

impl DisplayController {
    pub fn new(lcd: Lcd1602a) -> Self {
        let initial_mpg = MPG::UNDEFINED;
        
        lcd.clear_screen();
        lcd.write_string("MPG: ");
        lcd.write_string(&initial_mpg.to_string());

        Self {
            lcd,
            last_mpg: initial_mpg,
        }
    }

    pub fn update(&mut self, mpg: MPG) {
        if mpg != self.last_mpg {
            self.lcd.move_cursor(5);
            self.lcd.write_string(&mpg.to_string());

            self.last_mpg = mpg;
        }
    }
}
