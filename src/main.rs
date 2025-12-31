#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]

use embedded_can::Frame;
use esp_backtrace as _;
use esp_hal::clock::{Clock, CpuClock};
use esp_hal::delay::Delay;
use esp_hal::main;
use esp_hal::time::{Duration, Instant};
use esp_hal::twai::filter::DualStandardFilter;
use esp_hal::twai::{
    BaudRate, ErrorKind, EspTwaiError, EspTwaiFrame, StandardId, TwaiConfiguration, TwaiMode,
};
use log::{error, warn};
use nb::block;

use crate::delay::CycleDelay;
use crate::display::DisplayController;
use crate::lcd::Lcd1602a;
use crate::mpg::MPG;

mod can;
mod delay;
mod display;
mod lcd;
mod mpg;
mod register;
mod ring;

extern crate alloc;

esp_bootloader_esp_idf::esp_app_desc!();

const CPU_CLOCK_SPEED: CpuClock = CpuClock::_160MHz;
const REQUEST_TIMEOUT: Duration = Duration::from_millis(500);
const MIN_TIME_BETWEEN_FRAMES: Duration = Duration::from_millis(25);
// const RPM_SCALE: f32 = 0.7811858316221766; // (about 25/32)

#[main]
fn main() -> ! {
    esp_println::logger::init_logger_from_env();

    let config = esp_hal::Config::default().with_cpu_clock(CPU_CLOCK_SPEED);
    let peripherals = esp_hal::init(config);

    esp_alloc::heap_allocator!(#[esp_hal::ram(reclaimed)] size: 65536);

    let long_delay = Delay::new();
    let short_delay = CycleDelay::new(CPU_CLOCK_SPEED.frequency().as_hz());

    let lcd = Lcd1602a::new(
        peripherals.GPIO4,
        peripherals.GPIO6,
        peripherals.GPIO10,
        peripherals.GPIO11,
        peripherals.GPIO2,
        peripherals.GPIO3,
        long_delay,
        short_delay,
    );

    let mut display = DisplayController::new(lcd);

    let mut can_config = TwaiConfiguration::new(
        peripherals.TWAI1,
        peripherals.GPIO23,
        peripherals.GPIO22,
        BaudRate::B500K,
        TwaiMode::Normal,
    );
    can_config.set_filter(DualStandardFilter::new(
        b"11111101000", // 0x7E8
        b"x",
        b"00010000",    // 0x10 is the start of all responses to the query we make
        b"0x01xxx0100", // combination of 0x2C4 and 0x0B4
        b"x",
    ));

    let mut can = can_config.start();

    let request_frame = EspTwaiFrame::new(
        StandardId::new(0x7E0).unwrap(),
        &[0x02, 0x21, 0xF3, 0xAA, 0xAA, 0xAA, 0xAA, 0xAA],
    )
    .unwrap();
    let cancel_request_frame = EspTwaiFrame::new(
        StandardId::new(0x7E0).unwrap(),
        &[0x32, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
    )
    .unwrap();

    // idx 0 is latest, idx 1 is older
    let mut last_2_injection_volumes: [Option<u16>; 2] = [None; 2];
    let mut last_engine_rpm: Option<u16> = None;
    let mut last_vehicle_speed: Option<u16> = None;

    let mut needs_mpg_update = false;

    let mut last_sent_frame_time = Instant::EPOCH;
    let mut request_state = RequestState::CancelSent;

    loop {
        // wait for next message here thru blocking?
        let messages = can.num_available_messages();
        for _ in 0..messages {
            match block!(can.receive()) {
                Ok(rx_frame) => {
                    let can_id = can::id_to_u32(rx_frame.id());

                    let data = rx_frame.data();

                    match can_id {
                        0x0B4 => {
                            let raw_vehicle_speed =
                                u16::from_be_bytes(data[5..7].try_into().unwrap());
                            last_vehicle_speed = Some(raw_vehicle_speed);
                        }
                        0x2C4 => {
                            let raw_engine_rpm = u16::from_be_bytes(data[0..2].try_into().unwrap());
                            last_engine_rpm = Some(raw_engine_rpm);
                        }
                        0x7E8 => {
                            if data[0..4] == [0x10, 0x10, 0x61, 0xF3] {
                                let raw_injector_volume =
                                    u16::from_be_bytes(data[4..6].try_into().unwrap());

                                last_2_injection_volumes[1] = last_2_injection_volumes[0];
                                last_2_injection_volumes[0] = Some(raw_injector_volume);

                                needs_mpg_update =
                                    last_2_injection_volumes[0] != last_2_injection_volumes[1];

                                request_state = RequestState::ResponseRecieved;
                            }
                        }
                        _ => {
                            // ignore everything else
                        }
                    }
                }
                Err(EspTwaiError::EmbeddedHAL(ErrorKind::Overrun)) => {
                    print_twai_err(EspTwaiError::EmbeddedHAL(ErrorKind::Overrun));
                    warn!("Clearing RX FIFO");
                    can.clear_receive_fifo();
                }
                Err(err) => print_twai_err(err),
            }
        }

        match request_state {
            RequestState::RequestSent => {
                // if we haven't gotten a response in the timeout, send another request
                if (Instant::now() - last_sent_frame_time) > REQUEST_TIMEOUT {
                    if let Err(err) = block!(can.transmit(&request_frame)) {
                        print_twai_err(err);
                    }
                    last_sent_frame_time = Instant::now();
                    display.update(MPG::UNDEFINED);
                }
            }
            RequestState::ResponseRecieved => {
                // limit frame send speed
                if (Instant::now() - last_sent_frame_time) > MIN_TIME_BETWEEN_FRAMES {
                    if let Err(err) = block!(can.transmit(&cancel_request_frame)) {
                        print_twai_err(err);
                    }
                    last_sent_frame_time = Instant::now();
                    request_state = RequestState::CancelSent;
                }
            }
            RequestState::CancelSent => {
                // limit frame send speed
                if (Instant::now() - last_sent_frame_time) > MIN_TIME_BETWEEN_FRAMES {
                    if let Err(err) = block!(can.transmit(&request_frame)) {
                        print_twai_err(err);
                    }
                    last_sent_frame_time = Instant::now();
                    request_state = RequestState::RequestSent;
                }
            }
        }

        if needs_mpg_update {
            if let (Some(injection_volume), Some(engine_rpm), Some(vehicle_speed)) = (
                last_2_injection_volumes[0],
                last_engine_rpm,
                last_vehicle_speed,
            ) {
                let mpg = MPG::calculate(injection_volume, engine_rpm, vehicle_speed);
                display.update(mpg);

                needs_mpg_update = false;
            }
        }
    }
}

fn print_twai_err(err: EspTwaiError) {
    match err {
        EspTwaiError::BusOff => error!("TWAI peripheral has entered a bus-off state."),
        EspTwaiError::NonCompliantDlc(dlc) => {
            error!("The received frame contains an invalid DLC ({dlc}).")
        }
        EspTwaiError::EmbeddedHAL(error_kind) => error!("{error_kind}"),
    }
}

enum RequestState {
    RequestSent,
    ResponseRecieved,
    CancelSent,
}
