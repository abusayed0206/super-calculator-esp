//! The touch controller, a GT911 or a chip with the same registers. Only one finger is used.

use esp_hal::{i2c::master::I2c, Blocking};

const STATUS: u16 = 0x814e;
/// It answers at one of these, depending on a pin during its start.
const ADDRESSES: [u8; 2] = [0x5d, 0x14];

pub struct Touch {
    address: u8,
    last: Option<(i32, i32)>,
}

impl Touch {
    pub fn find(bus: &mut I2c<Blocking>) -> Option<Self> {
        let mut id = [0; 4];
        let address = ADDRESSES
            .into_iter()
            .find(|&a| bus.write_read(a, &0x8140u16.to_be_bytes(), &mut id).is_ok())?;
        log::info!("touch controller {id:?} at {address:#x}");
        Some(Self {
            address,
            last: None,
        })
    }

    /// Where the finger is. Between two reports of the controller this is the last place.
    pub fn read(&mut self, bus: &mut I2c<Blocking>) -> Option<(i32, i32)> {
        let mut status = [0];
        let asked = bus.write_read(self.address, &STATUS.to_be_bytes(), &mut status);
        if asked.is_err() || status[0] & 0x80 == 0 {
            return self.last;
        }
        let mut point = [0; 5];
        self.last = None;
        if matches!(status[0] & 15, 1..=5)
            && bus
                .write_read(self.address, &(STATUS + 1).to_be_bytes(), &mut point)
                .is_ok()
        {
            // The first byte is the number of the finger.
            let [_, x0, x1, y0, y1] = point;
            let (x, y) = (u16::from_le_bytes([x0, x1]), u16::from_le_bytes([y0, y1]));
            self.last = Some((x.into(), y.into()));
        }
        let [high, low] = STATUS.to_be_bytes();
        let _ = bus.write(self.address, &[high, low, 0]);
        self.last
    }
}
