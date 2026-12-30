// OpenMouse 0.92.0 MCHOSE inverted feature reports.
use super::*;
fn encode(tokens: &[u8], long: bool) -> [u8; 65] {
    let mut data = [0; 65];
    data[0] = if long { 18 } else { 17 };
    for i in 0..if long { 64 } else { 20 } {
        data[i + 1] = !tokens.get(i).copied().unwrap_or(0)
    }
    data
}
fn extended(id: u16) -> bool {
    matches!(id, 177 | 0x4016)
}
pub(super) fn named_id(profiles: &Value, name: &str) -> Option<u16> {
    let upper = name.to_ascii_uppercase();
    profiles
        .as_object()?
        .iter()
        .filter_map(|(k, p)| {
            let label = p["name"].as_str()?;
            upper
                .contains(&label.to_ascii_uppercase())
                .then_some((label.len(), k.parse::<u16>().ok()?))
        })
        .max()
        .map(|v| v.1)
}
// L7 receivers may keep replying with the last stored battery after disconnect.
fn offline_link(wireless: bool, id: Option<u16>, battery: Option<&[u8]>) -> bool {
    wireless
        && id.is_some_and(extended)
        && battery.is_some_and(|b| b.get(8).is_some_and(|flags| flags & 8 == 0))
}
fn battery_id(b: &[u8]) -> Option<u16> {
    if b.len() < 11 || !matches!(le(b, 0), 0x3837 | 0x5253) || b[9] > 100 {
        return None;
    }
    let id = le(b, 2);
    (id != 0).then_some(id)
}
fn le(b: &[u8], i: usize) -> u16 {
    u16::from_le_bytes([b[i], b[i + 1]])
}
fn edit(b: &mut [u8], a: &Action, s: &Status, extended: bool) -> R<Vec<u8>> {
    let link = if s.wireless { 2 } else { 1 };
    let err = || "不支持的配置".to_owned();
    if b.len() != 63 {
        return Err(err());
    }
    match *a {
        Action::Rate(r) => {
            let idx = s.rates.iter().position(|&n| n == r).ok_or_else(err)?;
            b[link] = (b[link] & 15) | (idx as u8) << 4
        }
        Action::Select(i) if i < s.stages.len() => b[link] = (b[link] & 240) | i as u8,
        Action::Set(i, v) if i < s.stages.len() && v >= 50 && v <= s.max => {
            b[4 + i * 2..6 + i * 2].copy_from_slice(&v.to_le_bytes());
            if extended {
                b[51 + i * 2..53 + i * 2].copy_from_slice(&v.to_le_bytes())
            }
        }
        _ => return Err(err()),
    }
    if extended && !matches!(a, Action::Rate(_)) {
        if !(1..=6).contains(&b[16]) || b[1] & 15 >= b[16] || b[2] & 15 >= b[16] {
            return Err(err());
        }
        let mut t = vec![64, b[1] & 15, b[2] & 15, b[3]];
        t.extend_from_slice(&b[4..17]);
        t.push(255);
        t.extend_from_slice(&b[51..]);
        Ok(t)
    } else {
        let mut t = vec![87];
        t.extend_from_slice(b);
        Ok(t)
    }
}
impl Device {
    fn mc_req(&self, cmd: u8) -> R<Vec<u8>> {
        let long = cmd == 0x67;
        let data = encode(&[cmd], long);
        let mut prev = None;
        for n in 0..20 {
            let size = if !long && (extended(self.pid) || n >= 10) {
                21
            } else {
                65
            };
            if self.hid.send_feature_report(&data[..size]).is_err() {
                continue;
            }
            sleep(Duration::from_millis(90));
            let mut reply = [0; 65];
            reply[0] = data[0];
            let Ok(count) = self.hid.get_feature_report(&mut reply[..size]) else {
                continue;
            };
            let skip = usize::from(reply[0] == data[0]);
            if count < skip + 2 || !reply[skip] != cmd {
                continue;
            }
            let b: Vec<_> = reply[skip + 1..count].iter().map(|v| !v).collect();
            let len = match cmd {
                3 => 7,
                6 => 11,
                4 => 1 + b[0] as usize,
                _ => 63,
            };
            if b.len() < len || b[..len].iter().all(|v| *v == 0) {
                continue;
            }
            if cmd == 6 {
                let Some(id) = battery_id(&b) else { continue };
                if extended(id) {
                    return Ok(b);
                }
            }
            if cmd == 4 && b[0] == 0 {
                continue;
            }
            if prev.as_deref() == Some(&b[..len]) {
                return Ok(b);
            }
            prev = Some(b[..len].to_vec());
        }
        Err("迈从设备没有稳定应答".into())
    }
    fn mc_status(&self) -> R<(Status, Vec<u8>, bool)> {
        let profiles: Value = serde_json::from_str(include_str!("mchose.json")).unwrap();
        let wireless = profiles[self.pid.to_string()].is_null();
        let batt = self.mc_req(6).ok();
        let reported = if wireless {
            batt.as_deref().and_then(battery_id).or_else(|| {
                if self.vid != 0x5253 {
                    return None;
                }
                let id = self.mc_req(3).ok()?;
                (id[0] != 0 && id[5] != 0 && le(&id, 1) == 0x5253 && le(&id, 3) == 177)
                    .then_some(177)
            })
        } else {
            Some(self.pid)
        };
        let name = self
            .hid
            .get_product_string()
            .ok()
            .flatten()
            .unwrap_or_default();
        let id = reported
            .filter(|i| !profiles[i.to_string()].is_null())
            .or_else(|| named_id(&profiles, &name));
        let p = &profiles[id.unwrap_or_default().to_string()];
        if id.is_none() && batt.is_none() {
            return Err("接收器未识别到鼠标".into());
        }
        let battery_offline = offline_link(wireless, id, batt.as_deref());
        let batt = batt.filter(|_| !battery_offline);
        let separate = id.is_some_and(extended);
        let b = self.mc_req(103)?;
        if !(50..=42000).contains(&le(&b, 4)) {
            return Err("无效 DPI 配置".into());
        }
        let link = b[if wireless { 2 } else { 1 }];
        let active = (link & 15) as usize;
        let count = if (1..=6).contains(&b[16]) && (separate || active < (b[16] as usize)) {
            b[16] as usize
        } else {
            6
        };
        if active >= count {
            return Err("档位越界".into());
        }
        let mut rates: Vec<u16> = serde_json::from_value(p["rates"].clone()).unwrap_or_default();
        if self.pid == 0x100a {
            rates.retain(|&x| x <= 1000)
        }
        let firmware = self
            .mc_req(4)
            .ok()
            .map(|r| String::from_utf8_lossy(&r[1..=r[0] as usize]).into_owned())
            .unwrap_or_default();
        Ok((
            Status {
                controls: None,
                vid: self.vid,
                pid: self.pid,
                model: p["name"]
                    .as_str()
                    .map(str::to_string)
                    .unwrap_or_else(|| format!("{:04X} · 只读", reported.unwrap_or_default())),
                wireless,
                firmware,
                battery: batt.as_ref().map(|r| r[9]).filter(|&v| v <= 100),
                battery_offline,
                charging: batt.is_some_and(|r| r[10] != 0),
                active,
                stages: (0..count).map(|i| le(&b, 4 + i * 2)).collect(),
                dpi: le(&b, 4 + active * 2),
                hz: rates.get((link >> 4) as usize).copied().unwrap_or_default(),
                rates,
                max: p["max"].as_u64().unwrap_or(0) as u16,
            },
            b,
            separate,
        ))
    }
    pub(super) fn mc_read(&self) -> R<Status> {
        self.mc_status().map(|v| v.0)
    }
    pub(super) fn mc_write(&self, a: Action) -> R<()> {
        let (s, mut b, extended) = self.mc_status()?;
        if s.max == 0 {
            return Err("未知型号仅支持读取".into());
        }
        let tokens = edit(&mut b, &a, &s, extended)?;
        self.hid
            .send_feature_report(&encode(&tokens, true))
            .map_err(|e| e.to_string())?;
        sleep(Duration::from_millis(400));
        let after = self.mc_read()?;
        if match a {
            Action::Select(i) => after.active == i,
            Action::Rate(v) => after.hz == v,
            Action::Set(i, v) => after.stages.get(i) == Some(&v),
            _ => false,
        } {
            if let Action::Set(i, _) = a {
                if after.active == i && after.stages.len() > 1 {
                    let away = (i + 1) % after.stages.len();
                    let result = self.mc_write(Action::Select(away));
                    sleep(Duration::from_millis(500));
                    let restore = self.mc_write(Action::Select(i));
                    restore.map_err(|_| "请检查设备当前档位，自动恢复失败".to_string())?;
                    result?;
                }
            }
            Ok(())
        } else {
            Err("设备写入验证失败".into())
        }
    }
}
#[test]
fn receiver_battery_requires_connected_link() {
    for id in [177, 0x4016] {
        let mut b = [0u8; 11];
        b[9] = 80;
        b[10] = 1;
        assert!(offline_link(true, Some(id), Some(&b)));
        assert!(!offline_link(false, Some(id), Some(&b)));
        b[8] = 8;
        assert!(!offline_link(true, Some(id), Some(&b)));
    }
    assert!(!offline_link(true, Some(17), Some(&[0; 11])));
}
#[test]
fn models_092() {
    let p: Value = serde_json::from_str(include_str!("mchose.json")).unwrap();
    assert_eq!(named_id(&p, "MCHOSE L7 Ultra+ Wireless"), Some(0x4016));
    assert!(extended(0x4016));
    assert_eq!(named_id(&p, "A7 Pro"), None);
    assert_eq!(
        battery_id(&[0x53, 0x52, 0x16, 0x40, 0, 0, 0, 0, 8, 97, 0]),
        Some(0x4016)
    );
    assert_eq!(battery_id(&[0; 11]), None);
}
#[test]
fn config() {
    let s = Status {
        wireless: true,
        max: 26000,
        stages: vec![800, 1200],
        ..Status::default()
    };
    let mut v = [0; 63];
    v[16] = 2;
    v[2] = 0x21;
    let t = edit(&mut v, &Action::Set(0, 1600), &s, true).unwrap();
    assert_eq!(&t[..6], &[64, 0, 1, 0, 64, 6]);
    assert_eq!(&t[18..20], &[64, 6]);
    assert_eq!(&encode(&[6], false)[..3], &[17, 249, 255]);
    assert!(edit(&mut v, &Action::Set(2, 600), &s, false).is_err())
}
