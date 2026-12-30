// Adapted from @openmouse/protocol 0.92.0 mchose/v3 and drivers/mchose/v3-hid.
use super::*;
use std::sync::OnceLock;
use std::time::Instant;
fn models() -> &'static Value {
    static V: OnceLock<Value> = OnceLock::new();
    V.get_or_init(|| serde_json::from_str(include_str!("mchose_v3.json")).unwrap())
}
fn receiver(pid: u16) -> bool {
    matches!(pid, 0x1014 | 0x1018 | 0x1016)
}
pub(super) fn supported(vid: u16, pid: u16) -> bool {
    vid == 0x3837 && (receiver(pid) || !models()[pid.to_string()].is_null())
}
fn packet(cmd: u16, args: &[u8]) -> R<[u8; 64]> {
    if args.len() > 55 {
        return Err("V3 数据过长".into());
    }
    let mut b = [0u8; 64];
    b[..6].copy_from_slice(&[77, 1, 1, args.len() as u8, cmd as u8, (cmd >> 8) as u8]);
    let end = 8 + args.len();
    b[8..end].copy_from_slice(args);
    b[end] = b[2..end].iter().fold(0, |a, v| a ^ v);
    Ok(b)
}
fn parse(b: &[u8], cmd: u16) -> Option<&[u8]> {
    if b.len() < 8 || b[0] != 77 || b[1] != 1 || le(b, 4) != cmd {
        return None;
    }
    let end = 8 + b[3] as usize;
    if end > b.len() || b[2] == 1 && b.get(end) != Some(&b[2..end].iter().fold(0, |a, v| a ^ v)) {
        return None;
    }
    Some(&b[8..end])
}
fn le(b: &[u8], i: usize) -> u16 {
    u16::from_le_bytes([b[i], b[i + 1]])
}
fn dpi_write(d: &[u8], action: &Action, max: u16) -> R<Vec<u8>> {
    if d.len() < 17 || d[1] != 0 || !(1..=6).contains(&d[2]) || d[3] >= d[2] || d[4] > 1 {
        return Err("V3 档位数据无效".into());
    }
    let mut v = d[..17].to_vec();
    match *action {
        Action::Select(i) if i < d[2] as usize => v[3] = i as u8,
        Action::Set(i, x) if i < d[2] as usize && (200..=max).contains(&x) => {
            v[5 + 2 * i..7 + 2 * i].copy_from_slice(&(((x + 25) / 50 * 50).min(max)).to_le_bytes())
        }
        _ => return Err("V3 档位超出范围".into()),
    }
    for i in 0..6 {
        let n = le(&v, 5 + 2 * i);
        if !(200..=max).contains(&n) || n % 50 != 0 {
            return Err("V3 其他档位无法安全保留".into());
        }
    }
    v[2..5].rotate_right(1);
    Ok(v)
}
fn rate_write(b: &[u8], wireless: bool, index: usize) -> R<Vec<u8>> {
    if b.len() < 9
        || b.len() > 55
        || index > 14
        || b[0] > 15
        || b[1] & 15 >= 6
        || b[3] > 60
        || b[7] > 20
        || b[8] > 20
        || !(-30..=30).contains(&(b[6] as i8))
    {
        return Err("V3 设置无效".into());
    }
    let mut out = b.to_vec();
    if out.len() == 9 {
        out.resize(19, 0);
    }
    let link = if wireless { 2 } else { 1 };
    out[link] = (b[link] & 15) | ((if index == 0 { 0 } else { index + 1 }) as u8) << 4;
    Ok(out)
}
impl Device {
    fn v3_send(&self, cmd: u16, args: &[u8]) -> R<()> {
        let b = packet(cmd, args)?;
        if self.hid.write(&b).map_err(|e| e.to_string())? != 64 {
            return Err("V3 发送不完整".into());
        }
        Ok(())
    }
    fn v3_get(&self, cmd: u16, args: &[u8]) -> R<Vec<u8>> {
        let mut busy = false;
        let mut tries = 0;
        while tries < 3 {
            self.v3_send(cmd, args)?;
            let start = Instant::now();
            loop {
                let left = 1500 - start.elapsed().as_millis() as i32;
                if left <= 0 {
                    tries += 1;
                    break;
                }
                let mut b = [0; 64];
                let n = self
                    .hid
                    .read_timeout(&mut b, left)
                    .map_err(|e| e.to_string())?;
                if n == 0 {
                    tries += 1;
                    break;
                }
                if n >= 6 && b[0] == 77 && b[2..6] == [0; 4] {
                    return Err("设备拒绝读取".into());
                }
                if let Some(data) = parse(&b[..n], cmd) {
                    if data != [255] {
                        return Ok(data.to_vec());
                    }
                    if busy {
                        return Err("接收器忙".into());
                    }
                    busy = true;
                    sleep(Duration::from_millis(30));
                    break;
                }
            }
        }
        Err("V3 接收器无应答".into())
    }
    fn v3_state(&self) -> R<(Status, Vec<u8>, Vec<u8>)> {
        let info = self.v3_get(0x900, &[])?;
        if info.len() < 14 {
            return Err("V3 设备信息无效".into());
        }
        let wireless = receiver(self.pid);
        let name = self
            .hid
            .get_product_string()
            .ok()
            .flatten()
            .unwrap_or_default();
        let id = mchose::named_id(models(), &name).unwrap_or(if wireless {
            le(&info, 2)
        } else {
            self.pid
        });
        let model = &models()[id.to_string()];
        let max = model["max"].as_u64().ok_or("未知 V3 设备")? as u16;
        let rates: Vec<u16> =
            serde_json::from_value(model["rates"].clone()).map_err(|e| e.to_string())?;
        let b = self.v3_get(2, &[])?;
        if b.len() < 9 {
            return Err("V3 配置无效".into());
        }
        let d = self.v3_get(3, &[b[0], 0])?;
        if d.len() < 17
            || d[0] != b[0]
            || d[1] != 0
            || d[2] > 6
            || d[3] >= if d[2] == 0 { 6 } else { d[2] }
        {
            return Err("V3 档位异常".into());
        }
        let count = if d[2] == 0 { 6 } else { d[2] as usize };
        let stages: Vec<_> = (0..count).map(|i| le(&d, 5 + i * 2)).collect();
        let active = d[3] as usize;
        let idx = (b[if wireless { 2 } else { 1 }] >> 4) as usize;
        let hz = rates
            .get(if idx > 1 { idx - 1 } else { idx })
            .copied()
            .unwrap_or_default();
        let status = Status {
            controls: None,
            model: model["name"].as_str().unwrap().into(),
            vid: self.vid,
            pid: self.pid,
            wireless,
            firmware: String::new(),
            battery: Some(info[12]).filter(|v| *v <= 100),
            charging: info[11] != 0,
            battery_offline: false,
            dpi: stages[active],
            stages,
            active,
            hz,
            rates,
            max,
        };
        Ok((status, b, d))
    }
    pub(super) fn v3_read(&self) -> R<Status> {
        let (mut s, _, _) = self.v3_state()?;
        s.firmware = self
            .v3_get(0x901, &[0])
            .ok()
            .filter(|v| v.len() >= 2)
            .map(|v| format!("{:x}", u16::from_be_bytes([v[0], v[1]])))
            .unwrap_or_default();
        Ok(s)
    }
    pub(super) fn v3_write(&self, a: Action) -> R<()> {
        let (s, b, d) = self.v3_state()?;
        let (cmd, v) = match a {
            Action::Rate(hz) => {
                let i = s
                    .rates
                    .iter()
                    .position(|v| *v == hz)
                    .ok_or("不支持此回报率")?;
                (0x102, rate_write(&b, s.wireless, i)?)
            }
            _ => (0x103, dpi_write(&d, &a, s.max)?),
        };
        self.v3_send(cmd, &v)?;
        sleep(Duration::from_millis(400));
        let (after, settings, table) = self.v3_state()?;
        if after.model != s.model
            || settings[0] != b[0]
            || match a {
                Action::Rate(h) => after.hz != h,
                Action::Select(i) => after.active != i,
                Action::Set(_, _) => table[5..17] != v[5..17],
                _ => true,
            }
        {
            return Err("V3 写入验证失败".into());
        }
        Ok(())
    }
}
#[test]
fn published_vectors() {
    let cases: Value = serde_json::from_str(include_str!("v3_vectors.json")).unwrap();
    for row in cases.as_array().unwrap() {
        let cmd = row["cmd"].as_u64().unwrap() as u16;
        let args: Vec<u8> = serde_json::from_value(row["args"].clone()).unwrap();
        let expected: Vec<u8> = serde_json::from_value(row["report"].clone()).unwrap();
        let mut b = packet(cmd, &args).unwrap();
        assert_eq!(b.as_slice(), expected);
        assert_eq!(parse(&b, cmd), Some(args.as_slice()));
        assert_eq!(parse(&b[..7], cmd), None);
        b[2 + 6 + args.len()] ^= 1;
        assert_eq!(parse(&b, cmd), None);
        if cmd == 259 {
            let mut data = args.clone();
            data[2..5].rotate_left(1);
            data[3] = 0;
            assert_eq!(dpi_write(&data, &Action::Select(1), 42000).unwrap(), args);
        }
    }
    assert!(supported(0x3837, 0x4031));
    assert!(!supported(0x5253, 0x4031));
    assert_eq!(
        rate_write(&[0, 1, 1, 0, 0, 0, 0, 0, 0], true, 2).unwrap()[2],
        49
    );
}
