//! Native counterparts of OpenMouse 0.92.0 drivers/logitech/receiver-pairing.js.
//! The six receiver slots are queried read-only. No pairing commands are sent.
use crate::{Collection, Interface, Transport};
use std::time::{Duration, Instant};

pub mod depot;
pub const RECEIVER_PAIRING_TIMEOUT: Duration = Duration::from_millis(500);
const BOLT: u16 = 0xc548;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Unknown,
    Keyboard,
    Mouse,
    Numpad,
    Presenter,
    Remote,
    Trackball,
    Touchpad,
    Tablet,
    Gamepad,
    Joystick,
    Headset,
}
impl Kind {
    pub fn is_pointing(self) -> bool {
        matches!(self, Self::Mouse | Self::Touchpad | Self::Trackball)
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pairing {
    pub slot: u8,
    pub kind: Kind,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlotReply {
    Empty,
    Failed,
    Occupied(Kind),
}

pub fn pairing_request(product: u16, slot: u8) -> Option<[u8; 6]> {
    if !(1..=6).contains(&slot) {
        return None;
    }
    let address = if product == BOLT {
        0x50 + slot
    } else {
        0x1f + slot
    };
    Some([0xff, 0x83, 0xb5, address, 0, 0])
}
/// Unrelated events are ignored. A busy register is not an empty slot.
pub fn pairing_reply(product: u16, slot: u8, id: u8, data: &[u8]) -> Option<SlotReply> {
    let request = pairing_request(product, slot)?;
    if id == 0x10 && data.starts_with(&[0xff, 0x8f, 0x83, 0xb5]) {
        return Some(match data.get(4) {
            Some(2 | 3 | 8) => SlotReply::Empty,
            _ => SlotReply::Failed,
        });
    }
    if id != 0x11 || !data.starts_with(&request[..4]) {
        return None;
    }
    let byte = data.get(if product == BOLT { 4 } else { 10 })?;
    Some(SlotReply::Occupied(match byte & 0xf {
        1 => Kind::Keyboard,
        2 => Kind::Mouse,
        3 => Kind::Numpad,
        4 => Kind::Presenter,
        7 => Kind::Remote,
        8 => Kind::Trackball,
        9 => Kind::Touchpad,
        10 => Kind::Tablet,
        11 => Kind::Gamepad,
        12 => Kind::Joystick,
        13 => Kind::Headset,
        _ => Kind::Unknown,
    }))
}

fn contains(cols: &[Collection], usage: u16) -> bool {
    cols.iter()
        .any(|c| (c.page == 0xff00 && c.usage == usage) || contains(&c.children, usage))
}
/// Supply the interfaces of **one** physical receiver in transport order.
/// Reads may use separate short and long collections. On a timeout the entire
/// table is discarded. Interfaces owned by the caller are left open.
pub fn read_pairings(
    io: &dyn Transport,
    interfaces: &[Interface],
    already_open: &[usize],
    timeout: Duration,
) -> Option<Vec<Pairing>> {
    let sender = interfaces
        .iter()
        .position(|p| p.vendor == 0x046d && contains(&p.collections, 1))?;
    let product = interfaces[sender].product;
    let paths: Vec<_> = interfaces
        .iter()
        .enumerate()
        .filter_map(|(i, p)| {
            (p.vendor == 0x046d
                && p.product == product
                && (contains(&p.collections, 1) || contains(&p.collections, 2)))
            .then_some(i)
        })
        .collect();
    let mut opened = vec![];
    let answer = (|| {
        for &i in &paths {
            if !already_open.contains(&i) {
                io.open(i).ok()?;
                opened.push(i);
            }
        }
        let mut found = vec![];
        for slot in 1..=6 {
            let deadline = Instant::now().checked_add(timeout)?;
            io.send(sender, 0x10, false, &pairing_request(product, slot)?)
                .ok()?;
            loop {
                let left = deadline.checked_duration_since(Instant::now())?;
                let (path, id, data) = io.poll(&paths, left).ok()??;
                if Instant::now() > deadline {
                    return None;
                }
                if !paths.contains(&path) {
                    continue;
                }
                match pairing_reply(product, slot, id, &data) {
                    Some(SlotReply::Occupied(kind)) => found.push(Pairing { slot, kind }),
                    Some(SlotReply::Empty) => (),
                    Some(SlotReply::Failed) => return None,
                    None => continue,
                }
                break;
            }
        }
        (!found.is_empty()).then_some(found)
    })();
    for i in opened {
        io.close(i)
    }
    answer
}
