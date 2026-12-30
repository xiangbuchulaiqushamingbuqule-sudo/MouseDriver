// Adapted from @openmouse/protocol 0.92.0, drivers/logitech and fater (AGPL-3.0-or-later).
use super::*;
use hidapi::DeviceInfo;
use std::{cell::Cell, time::Instant};

pub(super) fn matches_interface(i: &DeviceInfo) -> bool {
    matches!(
        (i.vendor_id(), i.product_id(), i.usage_page(), i.usage()),
        (0x04d9, 0xa09f, 0xff00, _) | (0x046d, _, 0xff00, 2) | (0x046d, _, 0xff43, _)
    )
}
fn fater_get(cmd: u8) -> [u8; 9] {
    [0, cmd | 128, 0, 0, 0, 0, 0, 0, 127 - cmd]
}
fn fater_value(b: &[u8], cmd: u8) -> Option<u8> {
    let b = match b {
        [0, body @ ..] if body.len() == 8 => body,
        b if b.len() == 8 => b,
        _ => return None,
    };
    (b[0] == cmd | 128).then_some(b[2])
}
impl Device {
    pub(super) fn fater_read(&self) -> R<Status> {
        let query = |cmd| {
            self.hid.send_feature_report(&fater_get(cmd)).ok()?;
            let mut data = [0; 9];
            let n = self.hid.get_feature_report(&mut data).ok()?;
            fater_value(&data[..n], cmd)
        };
        let hz = query(3)
            .filter(|d| matches!(d, 1 | 2 | 4 | 8))
            .map(|d| 1000 / u16::from(d));
        let profile = query(4).filter(|p| (1..=8).contains(p));
        if hz.is_none() && profile.is_none() {
            return Err("Fater 未响应".into());
        }
        Ok(Status {
            vid: self.vid,
            pid: self.pid,
            model: "MCR-9000B".into(),
            hz: hz.unwrap_or_default(),
            rates: hz.into_iter().collect(),
            firmware: profile.map_or_else(|| "—".into(), |p| p.to_string()),
            ..Default::default()
        })
    }
}

// Report 0x11 carries 16 payload bytes. Ignore unrelated notifications and late responses.
struct Link {
    slot: u8,
    seq: Cell<u8>,
}
fn payload(b: &[u8], header: &[u8]) -> Option<[u8; 16]> {
    if b.len() != 20 || !b.starts_with(header) {
        return None;
    }
    b[4..].try_into().ok()
}
impl Link {
    fn request(&self, h: &HidDevice, index: u8, function: u8, args: &[u8]) -> Option<[u8; 16]> {
        let id = self.seq.get() % 15 + 1;
        self.seq.set(id);
        let mut req = [0; 20];
        req[..4].copy_from_slice(&[17, self.slot, index, function | id]);
        req[4..4 + args.len()].copy_from_slice(args);
        if h.write(&req).ok()? != 20 {
            return None;
        }
        let start = Instant::now();
        let mut b = [0; 64];
        while start.elapsed() < Duration::from_millis(120) {
            let n = h
                .read_timeout(&mut b, (120i32 - start.elapsed().as_millis() as i32).max(1))
                .ok()?;
            if n == 0 || b[..n].starts_with(&[17, self.slot, 255, index, function | id]) {
                return None;
            }
            if let Some(v) = payload(&b[..n], &req[..4]) {
                return Some(v);
            }
        }
        None
    }
}
pub(super) struct Logi {
    link: Link,
    model: String,
    wireless: bool,
    firmware: String,
    dpi: (u8, u8),
    battery: (u8, u8),
    rate: (u8, u8),
}
impl Logi {
    pub(super) fn probe(h: &HidDevice, i: &DeviceInfo) -> R<Self> {
        let slots: &[u8] = match i.product_id() {
            0xc548 => &[1, 2, 3, 4, 5, 6],
            0xc500..=0xc5ff => &[1, 255],
            _ => &[255, 1],
        };
        for &slot in slots {
            let link = Link {
                slot,
                seq: Cell::new(0),
            };
            let feature = |f: u16| link.request(h, 0, 0, &f.to_be_bytes()).map_or(0, |r| r[0]);
            let ext = feature(0x2202);
            let dpi = if ext != 0 {
                (ext, 0x50)
            } else {
                (feature(0x2201), 0x20)
            };
            if dpi.0 == 0 {
                continue;
            }
            let name = feature(5);
            let mut bytes = Vec::new();
            if name != 0 {
                if let Some(len) = link.request(h, name, 0, &[]).map(|r| r[0].min(96)) {
                    for off in (0..len).step_by(16) {
                        if let Some(chunk) = link.request(h, name, 16, &[off]) {
                            bytes.extend_from_slice(&chunk[..usize::from((len - off).min(16))])
                        } else {
                            bytes.clear();
                            break;
                        }
                    }
                }
            }
            let model = String::from_utf8_lossy(&bytes);
            let model = if model.is_empty() {
                i.product_string().unwrap_or("HID++")
            } else {
                &model
            };
            let fw = feature(3);
            let firmware = (fw != 0)
                .then(|| link.request(h, fw, 16, &[0]))
                .flatten()
                .map_or_else(
                    || "—".into(),
                    |v| format!("{:02X}.{:02X}.{:04X}", v[4], v[5], word(&v[6..])),
                );
            let unified = feature(0x1004);
            let battery = if unified != 0 {
                (unified, 16)
            } else {
                (feature(0x1000), 0)
            };
            let fast = feature(0x8061);
            let rate = if fast != 0 {
                (fast, 32)
            } else {
                (feature(0x8060), 16)
            };
            return Ok(Self {
                link,
                model: model.trim_start_matches("Logitech ").into(),
                wireless: slot != 255 || i.usage_page() == 0xff43,
                firmware,
                dpi,
                battery,
                rate,
            });
        }
        Err("未找到支持 DPI 查询的罗技鼠标".into())
    }
    pub(super) fn read(&self, h: &HidDevice, pid: u16) -> R<Status> {
        let get = |(index, function), arg| {
            if index == 0 {
                None
            } else {
                self.link.request(h, index, function, &[arg])
            }
        };
        let d = get(self.dpi, 0).ok_or("罗技鼠标未响应")?;
        let dpi = word(&d[1..]);
        if dpi == 0 || d[0] != 0 {
            return Err("罗技 DPI 响应异常".into());
        }
        let b = get(self.battery, 0);
        let hz = get(self.rate, u8::from(self.rate.1 == 32 && self.wireless))
            .and_then(|v| rate_hz(self.rate.1, v[0]));
        Ok(Status {
            vid: 0x046d,
            pid,
            model: self.model.clone(),
            wireless: self.wireless,
            firmware: self.firmware.clone(),
            dpi,
            battery: b.map(|v| v[0]).filter(|p| *p <= 100),
            charging: b.is_some_and(|v| matches!(v[2], 1 | 2) || self.battery.1 == 0 && v[2] == 4),
            hz: hz.unwrap_or_default(),
            rates: hz.into_iter().collect(),
            ..Default::default()
        })
    }
}
fn rate_hz(function: u8, v: u8) -> Option<u16> {
    if function == 32 {
        [125, 250, 500, 1000, 2000, 4000, 8000]
            .get(v as usize)
            .copied()
    } else {
        1000u16.checked_div(v.into())
    }
}
#[test]
fn fater_frames() {
    assert_eq!(fater_get(3), [0, 131, 0, 0, 0, 0, 0, 0, 124]);
    assert_eq!(fater_value(&[0, 132, 0, 7, 0, 0, 0, 0, 0], 4), Some(7));
    assert_eq!(fater_value(&[131, 0, 4, 0, 0, 0, 0, 0], 3), Some(4));
    assert_eq!(fater_value(&[131, 0, 4, 0, 0, 0, 0, 0], 4), None);
    assert_eq!(fater_value(&[], 3), None);
}
#[test]
fn hidpp_replies() {
    let mut b = [0; 20];
    b[..7].copy_from_slice(&[17, 1, 5, 33, 0, 6, 64]);
    let header = &b[..4];
    assert_eq!(word(&payload(&b, header).unwrap()[1..]), 1600);
    assert!(payload(&b[..7], header).is_none());
    assert!(payload(&b, &[17, 1, 5, 34]).is_none());
    assert_eq!(rate_hz(32, 6), Some(8000));
    assert_eq!(rate_hz(32, 7), None);
    assert_eq!(rate_hz(16, 0), None);
    assert_eq!(rate_hz(16, 4), Some(250));
}
