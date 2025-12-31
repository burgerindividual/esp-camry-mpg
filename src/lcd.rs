use esp_hal::delay::Delay;
use esp_hal::gpio::interconnect::PeripheralOutput;
use esp_hal::gpio::{self, Level, Output, OutputConfig, OutputPin};
use esp_hal::ram;

use crate::delay::CycleDelay;
use crate::register;

pub struct Lcd1602a {
    long_delay: Delay,
    short_delay: CycleDelay,
}

impl Lcd1602a {
    const RS_BIT: usize = 1 << 5;
    const ENABLE_BIT: usize = 1 << 4;
    const DATA_BITS: usize = 0b1111;

    pub fn new(
        rs_pin: impl OutputPin,
        e_pin: impl OutputPin,
        d4_pin: impl OutputPin,
        d5_pin: impl OutputPin,
        d6_pin: impl OutputPin,
        d7_pin: impl OutputPin,
        long_delay: Delay,
        short_delay: CycleDelay,
    ) -> Self {
        unsafe {
            // enable CPU GPIO outputs 0-5
            register::cpu_gpio_oen::write(0b11_1111);
        }

        bind_cpu_output_to_pin(gpio::OutputSignal::CPU_GPIO_OUT4, e_pin);
        bind_cpu_output_to_pin(gpio::OutputSignal::CPU_GPIO_OUT5, rs_pin);
        // character data can be in the low bits of the cpu gpio register
        bind_cpu_output_to_pin(gpio::OutputSignal::CPU_GPIO_OUT0, d4_pin);
        bind_cpu_output_to_pin(gpio::OutputSignal::CPU_GPIO_OUT1, d5_pin);
        bind_cpu_output_to_pin(gpio::OutputSignal::CPU_GPIO_OUT2, d6_pin);
        bind_cpu_output_to_pin(gpio::OutputSignal::CPU_GPIO_OUT3, d7_pin);

        let instance = Self {
            long_delay,
            short_delay,
        };

        instance.init();

        instance
    }

    pub fn init(&self) {
        // Init routine shown on figure 23 of the HD44780 datasheet
        self.long_delay.delay_millis(50);
        self.send_4_bits(0b0011);
        self.long_delay.delay_millis(5);
        self.send_4_bits(0b0011);
        self.long_delay.delay_millis(5);
        self.send_4_bits(0b0011);

        self.send_4_bits(0b0010);

        // function set command, defaults except use 2 lines
        self.send(0x20 | 0x08, SendMode::Command);

        // display control command, enable display
        // Cursor and blinking: 0x02 | 0x01
        self.send(0x08 | 0x04, SendMode::Command);

        // clear display command, takes a while
        self.send(0x01, SendMode::Command);
        self.long_delay.delay_millis(2);
    }

    #[ram]
    pub fn write_string(&self, string: &str) {
        // assert!(string.is_ascii());

        for &char in string.as_bytes() {
            self.send(char, SendMode::Data);
        }
    }

    #[ram]
    pub fn move_cursor(&self, location: u8) {
        assert!(location < 128, "Cursor location is out-of-bounds!");

        self.send(0x80 | location, SendMode::Command);
    }

    pub fn clear_screen(&self) {
        self.send(0x01, SendMode::Command);
        self.long_delay.delay_millis(2);
    }

    #[ram]
    pub fn send(&self, bits: u8, mode: SendMode) {
        unsafe {
            match mode {
                SendMode::Command => {
                    register::cpu_gpio_out::clear(Self::RS_BIT);
                }
                SendMode::Data => {
                    register::cpu_gpio_out::set(Self::RS_BIT);
                }
            }

            self.send_4_bits(bits >> 4);
            self.send_4_bits(bits & 0b1111);
        }
    }

    /// The top 4 bits of `bits` must be 0s
    #[ram]
    fn send_4_bits(&self, bits: u8) {
        unsafe {
            register::cpu_gpio_out::clear(Self::DATA_BITS);
            register::cpu_gpio_out::set(bits as usize);
            // register::cpu_gpio_out::write(data as usize);
            self.short_delay.delay_ns(1000);
            register::cpu_gpio_out::set(Self::ENABLE_BIT);
            self.short_delay.delay_ns(1000);
            register::cpu_gpio_out::clear(Self::ENABLE_BIT);
            self.long_delay.delay_micros(100);
        }
    }
}

pub enum SendMode {
    Command,
    Data,
}

fn bind_cpu_output_to_pin(cpu_gpio: gpio::OutputSignal, pin: impl OutputPin) {
    let gpio_pin = Output::new(pin, Level::Low, OutputConfig::default());
    gpio_pin.connect_peripheral_to_output(cpu_gpio);
}
