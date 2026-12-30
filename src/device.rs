// Protocol definitions adapted from OpenMouse 0.92.0, AGPL-3.0-or-later.
#[path = "additional.rs"]
mod additional;
#[path = "mchose.rs"]
mod mchose;
#[path = "openmouse.rs"]
mod port;
#[path = "mchose_v3.rs"]
mod v3;
use hidapi::{HidApi, HidDevice};
pub use port::{Connected, Controls};
use serde_json::Value;
use std::{thread::sleep, time::Duration};
type R<T> = Result<T, String>;
#[derive(Clone, Debug, Default)]
pub struct Status {
    pub controls: Option<std::sync::Arc<Controls>>,
    pub model: String,
    pub vid: u16,
    pub pid: u16,
    pub wireless: bool,
    pub battery: Option<u8>,
    pub charging: bool,
    pub battery_offline: bool,
    pub firmware: String,
    pub dpi: u16,
    pub stages: Vec<u16>,
    pub active: usize,
    pub hz: u16,
    pub rates: Vec<u16>,
    pub max: u16,
}
impl Status {
    pub fn min_dpi(&self) -> u16 {
        if self.vid == 0x1532 {
            100
        } else if v3::supported(self.vid, self.pid) {
            200
        } else {
            50
        }
    }
    pub fn read_only(&self) -> bool {
        self.controls
            .as_ref()
            .map_or(self.vid != 0 && self.vid != 0x1532 && self.max == 0, |c| {
                !c.edit
            })
    }
}
pub enum Action {
    Connect,
    Disconnect,
    Select(usize),
    Set(usize, u16),
    Rate(u16),
    Dpi(u16, u16),
}
pub struct Device {
    logi: Option<additional::Logi>,
    hid: HidDevice,
    vid: u16,
    p: Value,
    pid: u16,
}
fn crc(b: &[u8]) -> u8 {
    b[3..89].iter().fold(0, |a, v| a ^ v)
}
fn report(tx: u8, class: u8, id: u8, len: u8, args: &[u8]) -> [u8; 91] {
    let mut b = [0; 91];
    b[2] = tx;
    b[6] = len;
    b[7] = class;
    b[8] = id;
    b[9..9 + args.len()].copy_from_slice(args);
    b[89] = crc(&b);
    b
}
const RAZER_TIMEOUT: &str = "鼠标未响应，请移动鼠标或检查电源";
fn decode(b: &[u8], class: u8, id: u8) -> R<Vec<u8>> {
    if b.len() == 91 && b[1] == 4 && b[7] == class && b[8] == id && b[89] == crc(b) {
        return Err(RAZER_TIMEOUT.into());
    }
    if b.len() != 91 || b[1] != 2 || b[7] != class || b[8] != id || b[89] != crc(b) || b[6] > 80 {
        return Err("无效 HID 应答".into());
    }
    Ok(b[9..9 + b[6] as usize].to_vec())
}
fn word(b: &[u8]) -> u16 {
    u16::from_be_bytes([b[0], b[1]])
}
fn table(b: &[u8]) -> R<(usize, Vec<u16>)> {
    if b.len() < 3
        || !(1..=5).contains(&b[2])
        || b[1] == 0
        || b[1] > b[2]
        || b.len() < 3 + 7 * b[2] as usize
    {
        return Err("档位数据无效".into());
    }
    Ok((
        (b[1] - 1) as usize,
        (0..b[2] as usize).map(|i| word(&b[4 + i * 7..])).collect(),
    ))
}
impl Device {
    fn direct(api: &HidApi, secondary: bool) -> R<(Self, Status)> {
        let profiles: Value = serde_json::from_str(include_str!("razer.json")).unwrap();
        let mut last = None;
        let mut candidates = api
            .device_list()
            .filter(|i| {
                if secondary {
                    additional::matches_interface(i)
                } else {
                    matches!(i.vendor_id(), 0x1532 | 0x3837 | 0x5253)
                }
            })
            .collect::<Vec<_>>();
        candidates.sort_by_key(|i| {
            (
                i.vendor_id() != 0x1532,
                additional::matches_interface(i),
                i.usage_page() != 0xff01,
                i.interface_number(),
            )
        });
        for info in candidates {
            let pid = info.product_id();
            let vid = info.vendor_id();
            let p = if vid == 0x1532 {
                profiles[pid.to_string()].clone()
            } else {
                Value::Null
            };
            if vid == 0x1532 {
                if p["transactionId"].as_u64().is_none() || !port::fits_razer_control(info.path()) {
                    continue;
                }
                if p["consumerControlInterface"] == true
                    && (info.usage_page(), info.usage()) != (12, 1)
                {
                    continue;
                }
            } else if !additional::matches_interface(info)
                && ((info.usage_page(), info.usage()) != (0xff01, 1) || pid == 0x1012)
            {
                continue;
            }
            let Ok(hid) = info.open_device(api) else {
                last.get_or_insert_with(|| "设备接口无法打开".to_string());
                continue;
            };
            let logi = if vid == 0x046d {
                match additional::Logi::probe(&hid, info) {
                    Ok(l) => Some(l),
                    Err(e) => {
                        last = Some(e);
                        continue;
                    }
                }
            } else {
                None
            };
            let dev = Self {
                hid,
                vid,
                p,
                pid,
                logi,
            };
            match dev.read() {
                Ok(st) => return Ok((dev, st)),
                Err(e) => last = Some(e),
            }
        }
        Err(last.unwrap_or_else(|| "未发现兼容设备".into()))
    }
    fn exchange(&self, tx: u8, c: u8, id: u8, len: u8, args: &[u8]) -> R<Vec<u8>> {
        let req = report(tx, c, id, len, args);
        self.hid
            .send_feature_report(&req)
            .map_err(|e| e.to_string())?;
        for _ in 0..4 {
            sleep(Duration::from_millis(100));
            let mut b = [0; 91];
            let n = self
                .hid
                .get_feature_report(&mut b)
                .map_err(|e| e.to_string())?;
            if b[1] == 1 {
                continue;
            }
            return decode(&b[..n], c, id);
        }
        Err("鼠标忙".into())
    }
    fn cmd(&self, c: u8, id: u8, len: u8, args: &[u8]) -> R<Vec<u8>> {
        let tx = self.p["transactionId"].as_u64().unwrap() as u8;
        let mut result = self.exchange(tx, c, id, len, args);
        // A stale receiver response can be retried only for getters.
        if id & 128 != 0 {
            for _ in 0..2 {
                if result.is_ok() {
                    break;
                }
                result = self.exchange(tx, c, id, len, args)
            }
        }
        result
    }
    fn storage(&self) -> R<u8> {
        if self.p["activeProfileStorage"] == true {
            return self
                .cmd(5, 0x84, 1, &[])?
                .first()
                .copied()
                .filter(|v| (1..=5).contains(v))
                .ok_or_else(|| "板载配置编号无效".into());
        }
        Ok(self.p["dpiStorageByte"].as_u64().unwrap_or(1) as u8)
    }
    pub fn read(&self) -> R<Status> {
        if let Some(l) = &self.logi {
            return l.read(&self.hid, self.pid);
        }
        if self.vid == 0x04d9 {
            return self.fater_read();
        }
        if self.vid != 0x1532 {
            if v3::supported(self.vid, self.pid) {
                return self.v3_read();
            }
            return self.mc_read();
        }
        let fw = self.cmd(0, 129, 2, &[])?;
        if fw.len() < 2 {
            return Err("固件未响应".into());
        }
        let p = &self.p;
        let mut s = Status {
            vid: self.vid,
            pid: self.pid,
            model: p["model"].as_str().unwrap_or("Razer").into(),
            wireless: p["wireless"] == true,
            firmware: format!("{}.{}", fw[0], fw[1]),
            max: p["maxDpi"].as_u64().unwrap_or(0) as u16,
            rates: serde_json::from_value(p["pollingRates"].clone()).unwrap_or_default(),
            ..Status::default()
        };
        if p["hasBattery"] != false {
            s.battery = self
                .cmd(7, 128, 2, &[])
                .ok()
                .and_then(|b| b.get(1).map(|v| ((*v as u16 * 100 + 127) / 255) as u8));
            s.charging = self
                .cmd(7, 132, 2, &[])
                .ok()
                .and_then(|b| b.get(1).copied())
                == Some(1);
        }
        let storage = self.storage()?;
        if let Ok(b) = self.cmd(4, 133, 7, &[storage]) {
            if b.len() >= 5 {
                s.dpi = word(&b[1..])
            }
        }
        if let Ok((i, v)) = self
            .cmd(
                4,
                134,
                38,
                &[if p["activeProfileStorage"] == true {
                    storage
                } else {
                    0
                }],
            )
            .and_then(|b| table(&b))
            .or_else(|_| self.cmd(4, 134, 38, &[storage]).and_then(|b| table(&b)))
        {
            s.active = i;
            if p["dpiViaStages"] == true {
                s.dpi = v[i];
            }
            s.stages = v
        }
        let high = p["highRatePolling"] == true;
        let rate = if high {
            self.cmd(0, 192, 2, &[0])
        } else {
            self.cmd(0, 133, 1, &[])
        };
        if let Some(n) = rate
            .ok()
            .and_then(|b| b.get(high as usize).copied())
            .filter(|n| *n != 0)
        {
            s.hz = if high { 8000 } else { 1000 } / n as u16
        }
        Ok(s)
    }
    pub fn write(&self, a: Action) -> R<()> {
        if matches!(self.vid, 0x046d | 0x04d9) {
            return Err("此设备暂时只支持读取".into());
        }
        if self.vid != 0x1532 {
            if v3::supported(self.vid, self.pid) {
                return self.v3_write(a);
            }
            return self.mc_write(a);
        }
        let fail = || "设备不支持或参数超出范围".to_string();
        match a {
            Action::Dpi(x, y) => {
                let max = self.p["maxDpi"].as_u64().unwrap_or(0);
                if x < 100 || y < 100 || x.max(y) as u64 > max {
                    return Err(fail());
                }
                let storage = self.storage()?;
                if self.p["dpiViaStages"] == true {
                    let (i, _) = table(&self.cmd(4, 134, 38, &[storage])?)?;
                    return self.write(Action::Set(i, x));
                }
                let [a, b] = x.to_be_bytes();
                let [c, d] = y.to_be_bytes();
                self.cmd(4, 5, 7, &[storage, a, b, c, d, 0, 0])?;
                let r = self.cmd(4, 133, 7, &[storage])?;
                if r.len() < 5 || word(&r[1..]) != x || word(&r[3..]) != y {
                    return Err("当前 DPI 校验失败".into());
                }
            }
            Action::Rate(hz) => {
                let rates: Vec<u16> =
                    serde_json::from_value(self.p["pollingRates"].clone()).map_err(|_| fail())?;
                let high = self.p["highRatePolling"] == true;
                let base = if high { 8000 } else { 1000 };
                if hz == 0 || !rates.contains(&hz) || base % hz != 0 {
                    return Err(fail());
                }
                let n = (base / hz) as u8;
                if high {
                    self.cmd(0, 64, 2, &[0, n])?;
                    if let Some(tx) = self.p["extendedPollingCommitTransactionId"].as_u64() {
                        self.exchange(tx as u8, 0, 64, 2, &[1, n])?;
                    }
                } else {
                    self.cmd(0, 5, 1, &[n])?;
                }
                sleep(Duration::from_millis(150));
                if self.read()?.hz != hz {
                    return Err("回报率验证失败".into());
                }
            }
            Action::Select(i) | Action::Set(i, _) => {
                let storage = self.storage()?;
                let mut b = self.cmd(4, 134, 38, &[storage])?;
                let (_, values) = table(&b)?;
                if i >= values.len() || b.len() != 38 {
                    return Err(fail());
                }
                b[0] = storage;
                if let Action::Set(_, v) = a {
                    if v < 100 || v as u64 > self.p["maxDpi"].as_u64().unwrap_or(0) {
                        return Err(fail());
                    }
                    for k in [4 + 7 * i, 6 + 7 * i] {
                        b[k..k + 2].copy_from_slice(&v.to_be_bytes())
                    }
                } else {
                    b[1] = 1 + i as u8
                }
                // Only transmit documented stage fields and zero the reserved bytes.
                let mut out = [0u8; 38];
                out[..3].copy_from_slice(&b[..3]);
                for idx in 0..values.len() {
                    let pos = 3 + 7 * idx;
                    out[pos] = idx as u8;
                    out[pos + 1..pos + 5].copy_from_slice(&b[pos + 1..pos + 5]);
                }
                self.cmd(4, 6, 38, &out)?;
                let (active, values) = table(&self.cmd(4, 134, 38, &[storage])?)?;
                if match a {
                    Action::Set(_, v) => values.get(i) != Some(&v),
                    _ => active != i,
                } {
                    return Err("档位验证失败".into());
                }
            }
            _ => return Err(fail()),
        }
        Ok(())
    }
}
#[test]
fn models_092() {
    let profiles: Value = serde_json::from_str(include_str!("razer.json")).unwrap();
    for pid in ["226", "227"] {
        let p = &profiles[pid];
        assert_eq!(p["activeProfileStorage"], true);
        assert_eq!(p["maxDpi"], 50000);
        assert!(p["transactionId"].as_u64().is_some());
    }
}
#[test]
fn reports() {
    let mut b = report(31, 7, 128, 2, &[]);
    assert_eq!(b[89], 0x85);
    b[1] = 4;
    assert_eq!(decode(&b, 7, 128).unwrap_err(), RAZER_TIMEOUT);
    assert_ne!(decode(&b, 7, 129).unwrap_err(), RAZER_TIMEOUT);
    b[1] = 2;
    assert_eq!(decode(&b, 7, 128).unwrap(), [0, 0]);
    b[10] = 1;
    assert!(decode(&b, 7, 128).is_err());
    assert_eq!(
        table(&[1, 1, 1, 0, 3, 32, 3, 32, 0, 0]).unwrap(),
        (0, vec![800])
    );
    assert!(table(&[1, 0, 9]).is_err())
}
