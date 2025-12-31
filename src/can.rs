use alloc::format;
use alloc::string::String;

use embedded_can::{Frame, Id};
use log::info;

pub fn id_to_u32(id: Id) -> u32 {
    match id {
        Id::Standard(standard_id) => standard_id.as_raw() as u32,
        Id::Extended(extended_id) => extended_id.as_raw(),
    }
}

pub fn print_frame<T: Frame>(frame: &T) {
    let can_id = id_to_u32(frame.id());

    let data = frame.data();
    let mut data_string = String::with_capacity(data.len() * 3);

    for &byte in data {
        data_string.push_str(&format!("{byte:02X} "));
    }

    info!(
        "ID: {:#05x} DLC: {} Data: {data_string}",
        can_id,
        frame.dlc()
    );
}
