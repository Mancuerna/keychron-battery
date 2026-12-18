use hidapi::{HidApi, HidDevice};
use std::time::{Duration, Instant};

const KEYCHRON: u16 = 0x3434;
const RECEIVERS: [u16; 3] = [0xd05a, 0xd028, 0xd026];
const MICE: [u16; 3] = [0xd09d, 0xd049, 0xd064];
const TIMEOUT: Duration = Duration::from_millis(850);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reading {
    pub product: u16,
    pub wireless: bool,
    pub percent: u8,
    pub charging: bool,
}

impl Reading {
    pub fn model(self) -> &'static str {
        match self.product {
            0xd09d => "Keychron G6 HE 8K",
            0xd049 => "Keychron M6 8K",
            _ => "Keychron M6",
        }
    }

    pub fn description(self) -> String {
        let link = if self.wireless { "2,4 GHz" } else { "USB" };
        let charge = if self.charging { " · Cargando" } else { "" };
        format!("{} · {} %{} · {}", self.model(), self.percent, charge, link)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Missing,
    Asleep,
    Busy,
    Timeout,
    Invalid,
    Unsupported,
}

impl Error {
    pub fn description(self) -> &'static str {
        match self {
            Self::Missing => "Conecta el receptor o el ratón por USB",
            Self::Asleep => "Ratón en reposo o desconectado",
            Self::Busy => "No se pudo acceder al dispositivo HID",
            Self::Timeout => "Sin respuesta · Mueve el ratón y actualiza",
            Self::Invalid => "Lectura de batería no válida",
            Self::Unsupported => "Modelo de ratón no compatible",
        }
    }
}

type Report = [u8; 64];

// Windows includes the report ID at offset 0. Only these two read commands
// are used, even when the device also supports configuration or flashing.
#[derive(Clone, Copy)]
enum Query {
    Receiver,
    Mouse,
}

impl Query {
    fn ids(self) -> (u8, u8, u8) {
        match self {
            Self::Receiver => (0xb5, 0xb6, 0x03),
            Self::Mouse => (0xb3, 0xb4, 0x06),
        }
    }

    fn send(self, device: &HidDevice) -> Result<Report, Error> {
        let (output, input, command) = self.ids();
        let mut request = [0; 64];
        request[..2].copy_from_slice(&[output, command]);
        if device.write(&request).map_err(|_| Error::Busy)? != request.len() {
            return Err(Error::Busy);
        }

        let deadline = Instant::now() + TIMEOUT;
        loop {
            let left = deadline
                .saturating_duration_since(Instant::now())
                .as_millis() as i32;
            if left == 0 {
                return Err(Error::Timeout);
            }
            let mut data = [0; 64];
            let n = device
                .read_timeout(&mut data, left)
                .map_err(|_| Error::Busy)?;
            if n == 0 {
                return Err(Error::Timeout);
            }
            // Ignore unrelated notifications from the same collection.
            if n >= 2 && data[..2] == [input, command] {
                if n < 21 {
                    return Err(Error::Invalid);
                }
                return Ok(data);
            }
        }
    }
}

fn paired_mouse(report: &Report) -> Result<u16, Error> {
    let mut error = Error::Asleep;
    for slot in report[3..18].as_chunks::<5>().0 {
        let vid = u16::from_le_bytes([slot[0], slot[1]]);
        let pid = u16::from_le_bytes([slot[2], slot[3]]);
        if slot[4] == 1 && vid == KEYCHRON {
            if MICE.contains(&pid) {
                return Ok(pid);
            }
            error = Error::Unsupported;
        }
    }
    Err(error)
}

fn decode(data: &Report, product: u16, wireless: bool) -> Result<Reading, Error> {
    let percent = data[20] & 0x7f;
    if percent > 100 || data[2..].iter().all(|&b| b == 0) {
        return Err(Error::Invalid);
    }
    Ok(Reading {
        product,
        wireless,
        percent,
        charging: data[20] & 0x80 != 0,
    })
}

fn query(device: &HidDevice, pid: u16) -> Result<Reading, Error> {
    let wireless = RECEIVERS.contains(&pid);
    let product = if wireless {
        paired_mouse(&Query::Receiver.send(device)?)?
    } else {
        pid
    };
    decode(&Query::Mouse.send(device)?, product, wireless)
}

pub fn read() -> Result<Reading, Error> {
    let api = HidApi::new().map_err(|_| Error::Busy)?;
    let mut last_error = Error::Missing;
    // Prefer a directly attached mouse while charging, even with its dongle present.
    for pid in MICE.into_iter().chain(RECEIVERS) {
        for info in api.device_list().filter(|d| {
            d.vendor_id() == KEYCHRON
                && d.product_id() == pid
                && d.usage_page() == 0xffc1
                && d.usage() == 1
        }) {
            match info
                .open_device(&api)
                .map_err(|_| Error::Busy)
                .and_then(|d| query(&d, pid))
            {
                Ok(value) => return Ok(value),
                Err(e) => last_error = e,
            }
        }
    }
    Err(last_error)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turbolink_capture() {
        let mut state = [0; 64];
        state[..8].copy_from_slice(&[0xb6, 3, 1, 0x34, 0x34, 0x9d, 0xd0, 1]);
        let product = paired_mouse(&state).unwrap();
        assert_eq!(product, 0xd09d);
        let mut data = [0; 64];
        data[..21].copy_from_slice(&[
            0xb4, 6, 0, 32, 32, 0, 64, 6, 32, 3, 120, 5, 128, 12, 0, 0, 1, 1, 4, 10, 54,
        ]);
        let r = decode(&data, product, true).unwrap();
        assert_eq!(r.description(), "Keychron G6 HE 8K · 54 % · 2,4 GHz");
    }

    #[test]
    fn skips_offline_and_unknown_slots() {
        let mut data = [0; 64];
        data[3..8].copy_from_slice(&[0x34, 0x34, 0x9d, 0xd0, 0]);
        assert_eq!(paired_mouse(&data), Err(Error::Asleep));
        data[8..13].copy_from_slice(&[0x34, 0x34, 0x44, 0x44, 1]);
        assert_eq!(paired_mouse(&data), Err(Error::Unsupported));
        data[13..18].copy_from_slice(&[0x34, 0x34, 0x64, 0xd0, 1]);
        assert_eq!(paired_mouse(&data), Ok(0xd064));
    }

    #[test]
    fn separates_charge_flag_and_rejects_bad_levels() {
        let mut data = [0; 64];
        assert_eq!(decode(&data, 0xd09d, false), Err(Error::Invalid));
        data[3] = 32;
        for value in 0..=255 {
            data[20] = value;
            let result = decode(&data, 0xd09d, false);
            if value & 127 > 100 {
                assert_eq!(result, Err(Error::Invalid));
            } else {
                let r = result.unwrap();
                assert_eq!(r.charging, value >= 128);
                assert_eq!(r.percent, value % 128);
            }
        }
    }
}
