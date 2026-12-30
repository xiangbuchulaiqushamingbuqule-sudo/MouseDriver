//! Decode HID short items into the collection and report layout used for
//! protocol selection. No control transfers are necessary to guess lengths.
use openmouse_native::{Collection, Direction, Field};

#[derive(Default, Clone, Copy)]
struct Globals {
    page: u16,
    id: u8,
    bits: u32,
    count: u32,
}

pub(super) fn parse(mut bytes: &[u8]) -> Option<Vec<Collection>> {
    let mut roots = Vec::new();
    let mut open = Vec::<Collection>::new();
    let mut stack = Vec::new();
    let mut g = Globals::default();
    let mut usage = None;
    while !bytes.is_empty() {
        let tag = bytes[0];
        bytes = &bytes[1..];
        if tag == 0xfe {
            let skip = usize::from(*bytes.first()?) + 2;
            bytes = bytes.get(skip..)?;
            continue;
        }
        let size = [0, 1, 2, 4][(tag & 3) as usize];
        let mut buf = [0; 4];
        buf[..size].copy_from_slice(bytes.get(..size)?);
        bytes = &bytes[size..];
        let x = u32::from_le_bytes(buf);
        match tag & 0xfc {
            0x04 => g.page = x as u16,
            0x74 => g.bits = x,
            0x84 => g.id = u8::try_from(x).ok()?,
            0x94 => g.count = x,
            0xa4 if stack.len() < 64 => stack.push(g),
            0xa4 => return None,
            0xb4 => g = stack.pop()?,
            0x08 | 0x18 if usage.is_none() => {
                usage = Some((if size == 4 { (x >> 16) as u16 } else { g.page }, x as u16))
            }
            0xa0 => {
                if open.len() >= 32 {
                    return None;
                }
                let (page, usage) = usage.unwrap_or((g.page, 0));
                open.push(Collection {
                    page,
                    usage,
                    kind: x as u8,
                    ..Default::default()
                });
            }
            0xc0 => {
                let item = open.pop()?;
                if let Some(parent) = open.last_mut() {
                    parent.children.push(item)
                } else {
                    roots.push(item)
                }
            }
            kind @ (0x80 | 0x90 | 0xb0) => {
                if g.bits.checked_mul(g.count)? > 65535 * 8 {
                    return None;
                }
                let direction = match kind {
                    0x80 => Direction::Input,
                    0x90 => Direction::Output,
                    _ => Direction::Feature,
                };
                open.last_mut()?.fields.push(Field {
                    direction,
                    id: g.id,
                    bits: g.bits,
                    count: g.count,
                    constant: x & 1 != 0,
                });
            }
            _ => (),
        }
        // Local items apply to exactly one main item, not every collection below it.
        if tag & 0x0c == 0 {
            usage = None
        }
    }
    if !open.is_empty() || roots.is_empty() {
        return None;
    }
    Some(roots)
}

/// Only an unnumbered collection proves the missing report ID. Windows
/// includes a leading zero byte in each maximum report length.
pub(super) fn restore_unnumbered(roots: &mut [Collection], direction: Direction, length: u16) {
    if length <= 1 {
        return;
    }
    let [root] = roots else { return };
    let mut unnumbered = false;
    let mut skip = false;
    root.visit(&mut |f| {
        unnumbered |= f.id == 0 && f.count > 0 && f.bits > 0;
        skip |= f.id != 0 || f.direction == direction;
    });
    if !unnumbered || skip {
        return;
    }
    root.fields.push(Field {
        direction,
        id: 0,
        bits: 8,
        count: u32::from(length - 1),
        constant: false,
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    const SAMPLE: &[u8] = &[
        0x06, 0x02, 0xff, 0x09, 2, 0xa1, 1, 0x85, 8, 0x75, 8, 0x95, 16, 0x81, 2, 0x91, 2, 0xa4,
        0x09, 3, 0xa1, 0, 0x85, 9, 0x75, 4, 0x95, 3, 0xb1, 2, 0x95, 1, 0xb1, 1, 0xc0, 0xb4, 0xb1,
        2, 0xc0,
    ];
    #[test]
    fn collections_lengths_and_stack() {
        let d = parse(SAMPLE).unwrap();
        let r = &d[0];
        assert_eq!((r.page, r.usage), (0xff02, 2));
        assert_eq!(r.children[0].usage, 3);
        for t in [Direction::Input, Direction::Output, Direction::Feature] {
            assert_eq!(r.bytes(t, 8), Some(16))
        }
        assert_eq!(r.bytes(Direction::Feature, 9), Some(2));
        assert_eq!(r.bytes(Direction::Output, 9), None);
    }
    #[test]
    fn only_restore_missing_unnumbered_features() {
        let mut d = parse(&[5, 1, 9, 2, 0xa1, 1, 0x75, 8, 0x95, 8, 0x81, 2, 0xc0]).unwrap();
        for value in [0, 1] {
            restore_unnumbered(&mut d, Direction::Feature, value);
            assert_eq!(d[0].bytes(Direction::Feature, 0), None);
        }
        let mut multi = [d[0].clone(), d[0].clone()];
        restore_unnumbered(&mut multi, Direction::Feature, 91);
        assert_eq!(multi[0].bytes(Direction::Feature, 0), None);
        d[0].fields[0].id = 10;
        restore_unnumbered(&mut d, Direction::Feature, 91);
        assert_eq!(d[0].bytes(Direction::Feature, 0), None);
        d[0].fields[0].id = 0;
        restore_unnumbered(&mut d, Direction::Feature, 91);
        restore_unnumbered(&mut d, Direction::Feature, 95);
        restore_unnumbered(&mut d, Direction::Output, 65);
        assert_eq!(d[0].bytes(Direction::Output, 0), Some(64));
        assert_eq!(d[0].bytes(Direction::Input, 0), Some(8));
        assert_eq!(d[0].bytes(Direction::Feature, 0), Some(90));
    }
    #[test]
    fn reject_malformed_descriptors() {
        for n in 0..SAMPLE.len() {
            assert!(parse(&SAMPLE[..n]).is_none())
        }
        assert!(parse(&[0xfe, 255, 0]).is_none());
        assert!(parse(&[0xb4]).is_none());
        assert!(parse(&[0xc0]).is_none());
    }
}
