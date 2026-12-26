//! Two save slots per calculator, written in turn, so that losing power during a write never
//! loses both.

use alloc::vec::Vec;

const MAGIC: &[u8; 4] = b"SCS1";

fn crc32(bytes: &[u8]) -> u32 {
    !bytes.iter().fold(!0, |crc, &b| {
        (0..8).fold(crc ^ u32::from(b), |c, _| {
            c >> 1 ^ (0xedb8_8320 & (c & 1).wrapping_neg())
        })
    })
}

/// The contents of a slot file.
pub fn pack(sequence: u32, data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len() + 12);
    out.extend(MAGIC);
    out.extend(sequence.to_le_bytes());
    out.extend(data);
    out.extend(crc32(&out).to_le_bytes());
    out
}

/// The sequence number and data of an undamaged slot file.
pub fn unpack(file: &[u8]) -> Option<(u32, &[u8])> {
    let (body, sum) = file.split_last_chunk::<4>()?;
    if crc32(body) != u32::from_le_bytes(*sum) {
        return None;
    }
    let (sequence, data) = body.strip_prefix(MAGIC)?.split_first_chunk::<4>()?;
    Some((u32::from_le_bytes(*sequence), data))
}

/// The slot to load, and the slot and sequence number to write next.
pub fn plan(slots: [Option<&[u8]>; 2]) -> (Option<usize>, usize, u32) {
    let sequences = slots.map(|file| file.and_then(unpack).map(|(sequence, _)| sequence));
    let newest = match sequences {
        [None, None] => return (None, 0, 1),
        [Some(a), Some(b)] => usize::from(b > a),
        [Some(_), None] => 0,
        [None, Some(_)] => 1,
    };
    (Some(newest), 1 - newest, sequences[newest].unwrap() + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_damaged_slot_falls_back_to_the_older_one() {
        assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
        let (old, new) = (pack(1, b"old"), pack(2, b"new"));
        assert_eq!(unpack(&new), Some((2, &b"new"[..])));
        assert_eq!(plan([None, None]), (None, 0, 1));
        assert_eq!(plan([Some(&old), Some(&new)]), (Some(1), 0, 3));
        for end in 0..new.len() {
            assert_eq!(plan([Some(&old), Some(&new[..end])]), (Some(0), 1, 2));
        }
    }
}
