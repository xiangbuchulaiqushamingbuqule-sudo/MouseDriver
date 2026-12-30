//! Native Windows adapter for OpenMouse protocols. HidApi and all connections
//! live on the existing worker. Never combine reports of two physical devices.
use super::*;
use openmouse_native::{
    Candidate, Change, Direction, Field, Input, Interface, Session, Transport, ENTRIES, VENDORS,
};
use std::{
    cell::{Cell, RefCell},
    ffi::CString,
    rc::Rc,
    time::Instant,
};
#[path = "hid_descriptor.rs"]
mod descriptor;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Physical(u16, u16, u32, u16, u16, [u8; 8]);
struct Endpoint {
    info: Interface,
    path: CString,
    number: i32,
    caps: ReportLengths,
    input_handle: RefCell<Option<std::fs::File>>,
    physical: Option<Physical>,
    handle: RefCell<Option<HidDevice>>,
    reports: Vec<Field>,
}
impl Endpoint {
    fn protected(&self) -> bool {
        matches!((self.info.page, self.info.usage), (1, 1 | 2 | 6 | 7))
    }
    fn size(&self, dir: Direction, id: u8) -> Option<usize> {
        let bits = self
            .reports
            .iter()
            .filter(|r| r.direction == dir && r.id == id)
            .map(|r| u64::from(r.bits) * u64::from(r.count))
            .sum::<u64>();
        let size = bits.div_ceil(8);
        (1..=65534).contains(&size).then_some(size as usize)
    }
    fn maximum(&self, dir: Direction) -> usize {
        let declared = self
            .reports
            .iter()
            .filter(|r| r.direction == dir)
            .filter_map(|r| self.size(dir, r.id))
            .max()
            .unwrap_or(0);
        if declared == 0 {
            return 0;
        }
        let capacity = match dir {
            Direction::Input => self.caps.input,
            Direction::Output => self.caps.output,
            Direction::Feature => self.caps.feature,
        };
        declared.max(usize::from(capacity.saturating_sub(1)))
    }
    fn open(&self, api: &HidApi) -> R<()> {
        let mut slot = self.handle.borrow_mut();
        if slot.is_none() {
            *slot = Some(api.open_path(&self.path).map_err(|e| e.to_string())?);
        }
        Ok(())
    }
    fn with<T>(&self, api: &HidApi, f: impl FnOnce(&HidDevice) -> R<T>) -> R<T> {
        self.open(api)?;
        f(self.handle.borrow().as_ref().unwrap())
    }
}
fn unique_report(ports: &[Endpoint], dir: Direction, id: u8) -> R<(&Endpoint, usize)> {
    let mut matches = ports.iter().filter_map(|p| p.size(dir, id).map(|s| (p, s)));
    let result = matches
        .next()
        .ok_or_else(|| format!("HID 报告 {id} 未声明"))?;
    if matches.next().is_some() {
        return Err("多个接口声明了相同的报告编号".into());
    }
    Ok(result)
}

// Several upstream matchers are VID/PID-only. An input-only collection
// that happens to appear first is not a usable control interface.
fn control_rank(entry: &str, ports: &[Endpoint]) -> Option<u8> {
    if entry == "DeluxHidClient" && delux_config(ports) {
        return Some(3);
    }
    if entry.starts_with("SteelSeries") {
        let (p, _) = unique_report(ports, Direction::Output, 0).ok()?;
        if p.protected() {
            return None;
        }
        // Interface numbers documented by the corresponding OpenMouse
        // families. Prefer them without requiring a particular order on USB.
        let preference = match entry {
            "SteelSeriesRival3HidClient"
            | "SteelSeriesRival3WirelessHidClient"
            | "SteelSeriesAerox3HidClient"
            | "SteelSeriesAerox3WirelessHidClient"
            | "SteelSeriesAerox5HidClient"
            | "SteelSeriesAerox5WirelessHidClient"
            | "SteelSeriesAerox9WirelessHidClient"
            | "SteelSeriesPrimeMiniWirelessHidClient" => Some(3),
            "SteelSeriesRival100HidClient"
            | "SteelSeriesRival110HidClient"
            | "SteelSeriesRival300HidClient"
            | "SteelSeriesRival650HidClient"
            | "SteelSeriesRival600HidClient"
            | "SteelSeriesRival310HidClient"
            | "SteelSeriesPrimePlusHidClient"
            | "SteelSeriesSenseiTenHidClient"
            | "SteelSeriesSensei310HidClient"
            | "SteelSeriesSenseiRawHidClient" => Some(0),
            _ => None,
        };
        return Some(if preference == Some(p.number) { 3 } else { 2 });
    }
    if entry == "RazerHidClient" {
        let (_, len) = unique_report(ports, Direction::Feature, 0).ok()?;
        return (len >= 90).then_some(3);
    }
    let has_command = ports.iter().any(|p| {
        p.maximum(Direction::Feature) > 0 || (!p.protected() && p.maximum(Direction::Output) > 0)
    });
    Some(if has_command { 2 } else { 1 })
}

// Passive clients (some SteelSeries mice, for example) can keep returning
// cached values indefinitely. Reopen just the collection metadata to check
// for removal without sending a command, waking the mouse or enumerating USB.
fn check_present(path: &std::ffi::CStr) -> R<()> {
    use std::os::windows::fs::OpenOptionsExt;
    let path = path.to_str().map_err(|_| "HID 路径无效")?;
    match std::fs::OpenOptions::new().access_mode(0).open(path) {
        Ok(_) => Ok(()),
        Err(e) if matches!(e.raw_os_error(), Some(2 | 3 | 6 | 21 | 31 | 433 | 1167)) => {
            Err("设备已移除".into())
        }
        // A sharing violation or an ACL is not a disconnect. The live
        // transport will report an access error if it is also affected.
        Err(_) => Ok(()),
    }
}
struct Bus {
    api: Rc<HidApi>,
    ports: Vec<Endpoint>,
    next: Cell<usize>,
}
#[derive(Clone)]
struct Adapter(Rc<Bus>);
impl Bus {
    fn endpoints(&self, index: usize) -> R<&[Endpoint]> {
        if index == self.ports.len() && self.ports.len() > 1 {
            return Ok(&self.ports);
        }
        self.ports
            .get(index..=index)
            .ok_or_else(|| "HID 接口无效".into())
    }
    fn route(&self, index: usize, dir: Direction, id: u8) -> R<(&Endpoint, usize)> {
        unique_report(self.endpoints(index)?, dir, id)
    }
    fn descriptions(&self) -> Vec<Interface> {
        let mut result = self
            .ports
            .iter()
            .map(|p| p.info.clone())
            .collect::<Vec<_>>();
        // Some composite receivers require a service collection and a command
        // collection on the same WebHID device. Keep each original path too.
        if result.len() > 1 {
            let mut composite = result[0].clone();
            composite.collections = result.iter().flat_map(|p| p.collections.clone()).collect();
            result.push(composite);
        }
        for (i, desc) in result.iter_mut().enumerate() {
            if self.endpoints(i).is_ok_and(delux_config) {
                // OpenMouse uses an empty collection list specifically for
                // native Delux transports with access to both config reports.
                desc.collections.clear();
            }
        }
        result
    }
}
fn delux_model(vendor: u16, product: u16, name: &str) -> bool {
    // The FA60 receiver is shared with the X11 family. Keep the upstream
    // brand boundary so a generic receiver cannot inherit Delux settings.
    vendor == 0x1d57
        && (product == 0xfa71
            || (matches!(product, 0xfa55 | 0xfa60)
                && name
                    .split(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '_'))
                    .any(|word| word.eq_ignore_ascii_case("delux"))))
}
fn delux_config(ports: &[Endpoint]) -> bool {
    ports
        .first()
        .is_some_and(|p| delux_model(p.info.vendor, p.info.product, &p.info.name))
        && unique_report(ports, Direction::Feature, 4).is_ok_and(|(_, n)| n >= 55)
        && unique_report(ports, Direction::Feature, 6).is_ok_and(|(_, n)| n >= 8)
}
fn delux_empty_config(vendor: u16, product: u16, page: u16, name: &str, max_len: u16) -> bool {
    // Windows can omit every Constant field of the 0x0b config collection.
    // Only the M600 Pro wired channel is documented with this exact shape.
    product == 0xfa71 && page == 0x0b && max_len >= 56 && delux_model(vendor, product, name)
}
impl Transport for Adapter {
    fn open(&self, i: usize) -> R<()> {
        let ports = self.0.endpoints(i)?;
        if ports.len() == 1 {
            ports[0].open(&self.0.api)?;
        }
        Ok(())
    }
    fn close(&self, i: usize) {
        if let Ok(ports) = self.0.endpoints(i) {
            for port in ports {
                port.handle.borrow_mut().take();
                port.input_handle.borrow_mut().take();
            }
        }
    }
    fn send(&self, i: usize, id: u8, feature: bool, data: &[u8]) -> R<()> {
        let dir = if feature {
            Direction::Feature
        } else {
            Direction::Output
        };
        let (port, len) = self.0.route(i, dir, id)?;
        if data
            .get(len..)
            .is_some_and(|tail| tail.iter().any(|x| *x != 0))
        {
            return Err("HID 数据超出设备声明的长度".into());
        }
        let mut report = Vec::with_capacity(len + 1);
        report.push(id);
        report.extend(&data[..data.len().min(len)]);
        port.with(&self.0.api, |h| {
            if feature {
                return h.send_feature_report(&report).map_err(|e| e.to_string());
            }
            // The Windows backend pads shorter packets and returns zero on synchronous success.
            match h.write(&report).map_err(|e| e.to_string())? {
                n if n != 0 && n < report.len() => Err("HID 输出不完整".into()),
                _ => Ok(()),
            }
        })
    }
    fn feature(&self, i: usize, id: u8) -> R<Vec<u8>> {
        let (port, len) = self.0.route(i, Direction::Feature, id)?;
        let mut buf = vec![0; port.maximum(Direction::Feature) + 1];
        buf[0] = id;
        let n = port.with(&self.0.api, |h| {
            h.get_feature_report(&mut buf).map_err(|e| e.to_string())
        })?;
        if n == 0 || n > buf.len() || (id == 0 && buf[0] != 0) {
            return Err("HID 特征报告无效".into());
        }
        // Some devices (including Thermaltake) return an opcode instead
        // of echoing the requested feature number. Preserve the exact prefix.
        Ok(buf[usize::from(id == 0)..n.min(len + 1)].to_vec())
    }
    fn input_supported(&self, i: usize) -> bool {
        // Only the Microsoft and Rapoo protocols use synchronous input.
        // Their notification collections alone do not provide this method.
        let Some(port) = self.0.endpoints(i).ok().and_then(|p| p.first()) else {
            return false;
        };
        let id = match port.info.vendor {
            0x045e => 0x27,
            0x24ae => 0xba,
            _ => return false,
        };
        self.0
            .route(i, Direction::Input, id)
            .is_ok_and(|(p, _)| !p.protected())
    }
    fn input(&self, i: usize, id: u8) -> R<Vec<u8>> {
        use std::os::windows::io::AsRawHandle;
        use windows_sys::Win32::Devices::HumanInterfaceDevice::HidD_GetInputReport;
        let (port, len) = self.0.route(i, Direction::Input, id)?;
        if port.protected() {
            return Err("系统保留的输入接口".into());
        }
        let mut handle = port.input_handle.borrow_mut();
        if handle.is_none() {
            let path = port.path.to_str().map_err(|_| "HID 路径无效")?;
            *handle = Some(std::fs::File::open(path).map_err(|e| e.to_string())?);
        }
        let file = handle.as_ref().unwrap();
        let mut buf = vec![0u8; port.maximum(Direction::Input) + 1];
        buf[0] = id;
        // HIDP_CAPS requires a buffer at least as large as the largest report.
        // The file and buffer both outlive this blocking call.
        if unsafe {
            HidD_GetInputReport(
                file.as_raw_handle(),
                buf.as_mut_ptr().cast(),
                buf.len() as u32,
            )
        } == 0
        {
            let err = std::io::Error::last_os_error();
            handle.take();
            return Err(err.to_string());
        }
        if buf[0] != id {
            return Err("HID 输入报告编号不匹配".into());
        }
        Ok(buf[usize::from(id == 0)..=len].to_vec())
    }
    fn poll(&self, devices: &[usize], timeout: Duration) -> R<Option<Input>> {
        let bus = &self.0;
        let end = Instant::now() + timeout;
        let mut streams = Vec::new();
        for &i in devices {
            for p in bus.endpoints(i)? {
                // HIDClass reserves the raw mouse and keyboard streams.
                // Their feature requests remain available.
                if p.protected() {
                    continue;
                }
                let max = p.maximum(Direction::Input);
                if max > 0 {
                    streams.push((i, p, max))
                }
            }
        }
        if streams.is_empty() {
            if !timeout.is_zero() {
                sleep(timeout)
            }
            return Ok(None);
        }
        let mut buf = vec![0; 1 + streams.iter().map(|x| x.2).max().unwrap()];
        loop {
            let start = bus.next.get() % streams.len();
            for step in 0..streams.len() {
                let idx = (start + step) % streams.len();
                let (i, p, _) = streams[idx];
                let remaining = end.saturating_duration_since(Instant::now());
                let ms = if step == 0 && !remaining.is_zero() {
                    (remaining.as_millis() as i32).clamp(1, if streams.len() > 1 { 2 } else { 25 })
                } else {
                    0
                };
                let n = p.with(&bus.api, |h| {
                    h.read_timeout(&mut buf, ms).map_err(|e| e.to_string())
                })?;
                if n == 0 {
                    continue;
                }
                bus.next.set(idx + 1);
                // hidapi already strips the extra zero byte from unnumbered input.
                let (id, skip) = if p.size(Direction::Input, 0).is_some() {
                    (0, 0)
                } else {
                    (buf[0], 1)
                };
                if let Some(len) = p.size(Direction::Input, id) {
                    return Ok(Some((i, id, buf[skip..n.min(skip + len)].to_vec())));
                }
            }
            if Instant::now() >= end {
                return Ok(None);
            }
            bus.next.set(start + 1);
        }
    }
}
#[derive(Debug, Default, Clone, Copy)]
struct ReportLengths {
    input: u16,
    output: u16,
    feature: u16,
}
// Windows can expose constant-only reports that hidapi cannot
// reconstruct from the value and button capabilities of this collection.
pub(super) fn fits_razer_control(path: &std::ffi::CStr) -> bool {
    native_lengths(path).is_none_or(|caps| caps.feature >= 91)
}
fn native_lengths(path: &std::ffi::CStr) -> Option<ReportLengths> {
    use std::os::windows::{fs::OpenOptionsExt, io::AsRawHandle};
    use windows_sys::Win32::Devices::HumanInterfaceDevice::{
        HidD_FreePreparsedData, HidD_GetPreparsedData, HidP_GetCaps, HIDP_CAPS, HIDP_STATUS_SUCCESS,
    };
    let file = std::fs::OpenOptions::new()
        .access_mode(0)
        .open(path.to_str().ok()?)
        .ok()?;
    let mut prep = 0;
    // SAFETY: the handle remains open for the entire query and the preparsed
    // allocation is freed on both success and failure of HidP_GetCaps.
    unsafe {
        if HidD_GetPreparsedData(file.as_raw_handle(), &mut prep) == 0 {
            return None;
        }
        let mut caps: HIDP_CAPS = std::mem::zeroed();
        let rc = HidP_GetCaps(prep, &mut caps);
        HidD_FreePreparsedData(prep);
        (rc == HIDP_STATUS_SUCCESS).then_some(ReportLengths {
            input: caps.InputReportByteLength,
            output: caps.OutputReportByteLength,
            feature: caps.FeatureReportByteLength,
        })
    }
}
fn enumerate(api: Rc<HidApi>) -> Vec<Rc<Bus>> {
    let mut groups: Vec<Vec<Endpoint>> = vec![];
    let mut raw = vec![0; 65536];
    for info in api.device_list() {
        let (vendor, product, page, usage) = (
            info.vendor_id(),
            info.product_id(),
            info.usage_page(),
            info.usage(),
        );
        if VENDORS.binary_search(&vendor).is_err() || matches!((page, usage), (1, 6 | 7)) {
            continue;
        }
        let Ok(h) = info.open_device(&api) else {
            continue;
        };
        let caps = native_lengths(info.path()).unwrap_or_default();
        let name = info.product_string().unwrap_or_default().to_owned();
        let special = delux_empty_config(vendor, product, page, &name, caps.feature);
        let decoded = h
            .get_report_descriptor(&mut raw)
            .ok()
            .and_then(|n| descriptor::parse(&raw[..n]));
        let mut collections = match decoded {
            Some(list) => list,
            None if special => vec![openmouse_native::Collection {
                page,
                usage,
                kind: 1,
                ..Default::default()
            }],
            None => continue,
        };
        descriptor::restore_unnumbered(&mut collections, Direction::Feature, caps.feature);
        descriptor::restore_unnumbered(&mut collections, Direction::Output, caps.output);
        let physical = h
            .get_container_id()
            .ok()
            .map(|g| Physical(vendor, product, g.data1, g.data2, g.data3, g.data4))
            .filter(|g| *g != Physical(vendor, product, 0, 0, 0, [0; 8]));
        let mut reports = vec![];
        for col in &collections {
            col.visit(&mut |f| reports.push(f.clone()))
        }
        if reports.is_empty() && special {
            for (id, count) in [(4, 55), (6, 8)] {
                reports.push(Field {
                    direction: Direction::Feature,
                    id,
                    bits: 8,
                    count,
                    constant: false,
                });
            }
        }
        if reports.is_empty() {
            continue;
        }
        let port = Endpoint {
            physical,
            info: Interface {
                vendor,
                product,
                page,
                usage,
                name,
                collections,
            },
            reports,
            path: info.path().to_owned(),
            number: info.interface_number(),
            caps,
            input_handle: RefCell::new(None),
            handle: RefCell::new(None),
        };
        if let Some(group) = groups
            .iter_mut()
            .find(|g| physical.is_some() && g[0].physical == physical)
        {
            group.push(port)
        } else {
            groups.push(vec![port])
        }
    }
    groups
        .into_iter()
        .map(|ports| {
            Rc::new(Bus {
                api: api.clone(),
                ports,
                next: Cell::new(0),
            })
        })
        .collect()
}

// The device page may show the unit ID, but --check must not record it.
#[derive(Default, Clone)]
struct UnitId(String);
impl std::fmt::Debug for UnitId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("[redacted]")
    }
}

#[derive(Default, Debug, Clone)]
pub struct Controls {
    pub brand: String,
    pub connection: String,
    unit_id: UnitId,
    battery_state: String,
    pub select: bool,
    pub edit: bool,
    pub rate: bool,
    pub current_only: bool,
    pub separate_current_row: bool,
    pub assumed: bool,
    choices: Vec<u16>,
    editor: Value,
}
fn u16_value(n: &Value) -> u16 {
    n.as_u64()
        .and_then(|n| n.try_into().ok())
        .unwrap_or_default()
}
fn numbers(n: &Value) -> Vec<u16> {
    n.as_array()
        .into_iter()
        .flatten()
        .take(4096)
        .map(u16_value)
        .collect()
}
impl Controls {
    fn limits(&self, index: usize) -> &Value {
        let stage = &self.editor["stageLimits"][index.to_string()];
        if stage.is_object() {
            stage
        } else {
            &self.editor
        }
    }
    fn range(&self, index: usize) -> (u16, u16, u16) {
        let e = self.limits(index);
        if let Some(values) = e["dpiValues"].as_array().filter(|a| !a.is_empty()) {
            return (u16_value(&values[0]), u16_value(values.last().unwrap()), 1);
        }
        let (min, max) = (u16_value(&e["minDpi"]), u16_value(&e["maxDpi"]));
        if min > 0 && max >= min {
            return (min, max, u16_value(&e["stepDpi"]).max(1));
        }
        (
            self.choices.first().copied().unwrap_or(0),
            self.choices.last().copied().unwrap_or(0),
            1,
        )
    }
    fn choose(&self, index: usize, t: f32) -> u16 {
        let (min, max, step) = self.range(index);
        let target = min as f32 + (max.saturating_sub(min)) as f32 * t.clamp(0., 1.);
        let limits = self.limits(index);
        if let Some(values) = limits["dpiValues"].as_array().filter(|a| !a.is_empty()) {
            return values
                .iter()
                .map(u16_value)
                .min_by_key(|v| v.abs_diff(target.round() as u16))
                .unwrap_or(0);
        }
        if !limits["minDpi"].is_number() && !self.choices.is_empty() {
            return self
                .choices
                .iter()
                .copied()
                .min_by_key(|v| v.abs_diff(target.round() as u16))
                .unwrap_or(0);
        }
        (min as f32 + ((target - min as f32) / step as f32).round() * step as f32).min(max as f32)
            as u16
    }
}
fn convert(s: openmouse_native::Status, vid: u16, pid: u16) -> Status {
    let d = s.data;
    let string = |key: &str| d[key].as_str().unwrap_or("").trim().to_owned();
    let brand = string("brand");
    let name = string("name");
    let model = name
        .get(..brand.len())
        .filter(|p| p.eq_ignore_ascii_case(&brand))
        .and_then(|_| name[brand.len()..].strip_prefix(' '))
        .unwrap_or(&name);
    let connection = string("connectionType");
    let wireless = matches!(
        connection.as_str(),
        "Wireless" | "Bluetooth" | "2.4 GHz" | "Dongle"
    ) || connection.to_ascii_lowercase().contains("wireless");
    let link = match connection.as_str() {
        "wireless" => "无线",
        "wired" => "有线",
        other => other,
    };
    let detail = string("connectionDetail");
    let detail = match detail.as_str() {
        "HyperSpeed" => "HyperSpeed 接收器",
        "Bluetooth" => "蓝牙",
        other => other,
    };
    let connection = if link.is_empty() {
        detail.to_owned()
    } else if detail.is_empty() || link == detail {
        link.to_owned()
    } else {
        format!("{link} · {detail}")
    };
    let receiver = d["ui"]["receiverOnly"] == true;
    let fw = if vid == 0x04d9 && pid == 0xa09f {
        d["activeProfile"]
            .as_u64()
            .map(|p| p.to_string())
            .unwrap_or_default()
    } else if let Some(a) = d["firmware"].as_array() {
        a.iter()
            .filter_map(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(" · ")
    } else {
        string("firmware")
    };
    let hz = u16_value(&d["pollingRateHz"]);
    let mut rates = numbers(&d["supportedPollingRates"]);
    rates.retain(|v| *v != 0);
    rates.sort_unstable();
    rates.dedup();
    if !s.rate {
        rates.clear()
    }
    if rates.is_empty() && hz != 0 {
        rates.push(hz)
    }
    let mut stages = numbers(&d["dpiStages"]);
    if stages.len() > 64 || stages.contains(&0) {
        stages.clear()
    }
    let dpi = u16_value(&d["dpi"]);
    let reported = d["activeDpiStage"]
        .as_u64()
        .and_then(|n| usize::try_from(n).ok())
        .filter(|&i| i < stages.len());
    // A live value need not correspond to any saved preset (RAWM). Do not
    // relabel a saved preset as the active one or overwrite its stored value.
    let separate_current_row = s.current_only && reported.is_none() && dpi > 0;
    let active = if separate_current_row {
        stages.push(dpi);
        stages.len() - 1
    } else if stages.is_empty() {
        0
    } else {
        reported.unwrap_or(usize::MAX)
    };
    let mut controls = Controls {
        brand,
        connection,
        unit_id: UnitId(string("unitId")),
        battery_state: string("batteryState"),
        select: s.select,
        edit: s.edit,
        rate: s.rate,
        current_only: s.current_only,
        separate_current_row,
        assumed: d["ui"]["valuesVerified"] == false,
        choices: s.dpi_options,
        editor: d["ui"]["dpiStageEditor"].clone(),
    };
    let max = (0..stages.len().max(1))
        .map(|i| controls.range(i).1)
        .max()
        .unwrap_or(0);
    controls.edit &= max > 0;
    Status {
        vid,
        pid,
        model: if model.is_empty() {
            format!("{pid:04X}")
        } else {
            model.to_owned()
        },
        wireless,
        battery: d["batteryPercent"]
            .as_u64()
            .filter(|x| *x <= 100)
            .map(|n| n as u8),
        charging: matches!(
            controls.battery_state.as_str(),
            "Charging" | "Charging slowly" | "Almost full"
        ),
        battery_offline: receiver,
        firmware: fw,
        dpi,
        stages,
        active,
        hz,
        rates,
        max,
        controls: Some(std::sync::Arc::new(controls)),
    }
}
impl Status {
    pub fn unit_id(&self) -> Option<&str> {
        let id = self.controls.as_ref()?.unit_id.0.as_str();
        (!id.is_empty()).then_some(id)
    }
    pub fn battery_hint(&self) -> Option<&'static str> {
        if self.battery_offline || !self.connected() || self.battery? > 100 {
            return None;
        }
        match self.controls.as_ref().map(|c| c.battery_state.as_str()) {
            Some("Full") => Some("已充满"),
            Some("Discharging") => Some("放电中"),
            _ if self.charging => Some("充电中"),
            None => Some("放电中"),
            _ => None,
        }
    }
    pub fn connected(&self) -> bool {
        self.pid != 0 || self.controls.is_some()
    }
    pub fn brand(&self) -> &str {
        self.controls
            .as_ref()
            .map(|c| c.brand.as_str())
            .unwrap_or(match self.vid {
                0x1532 => "Razer",
                0x046d => "Logitech",
                0x04d9 => "Fater",
                _ => "MCHOSE",
            })
    }
    pub fn link(&self) -> &str {
        if let Some(c) = &self.controls {
            if !c.connection.is_empty() {
                return &c.connection;
            }
        }
        if !self.wireless {
            "Wired"
        } else if self.vid == 0x1532 && self.pid == 193 {
            "Wireless · HyperSpeed Receiver"
        } else {
            "Wireless"
        }
    }
    pub fn can_edit(&self, index: usize) -> bool {
        if index >= self.stages.len().max(1) {
            return false;
        }
        self.controls.as_ref().map_or(!self.read_only(), |c| {
            c.edit && (!c.current_only || self.active == index) && c.range(index).1 > 0
        })
    }
    pub fn assumed(&self) -> bool {
        self.controls.as_ref().is_some_and(|c| c.assumed)
    }
    pub fn current_only(&self) -> bool {
        self.controls.as_ref().is_some_and(|c| c.current_only)
    }
    pub fn allows(&self, a: &Action) -> bool {
        if matches!(a, Action::Connect | Action::Disconnect) {
            return true;
        }
        let Some(c) = &self.controls else {
            return !self.read_only();
        };
        match a {
            Action::Select(i) => c.select && *i < self.stages.len(),
            Action::Rate(hz) => c.rate && self.rates.contains(hz),
            Action::Set(i, _) => !c.current_only && self.can_edit(*i) && *i < self.stages.len(),
            Action::Dpi(_, _) => c.edit && (c.current_only || self.stages.is_empty()),
            _ => false,
        }
    }
    pub fn dpi_range(&self, index: usize) -> (u16, u16) {
        if let Some(c) = &self.controls {
            let (m, n, _) = c.range(index);
            if n > 0 {
                return (m, n);
            }
        }
        (
            self.min_dpi(),
            self.max.max(if self.read_only() { 42000 } else { 0 }),
        )
    }
    pub fn slider(&self, index: usize, t: f32) -> u16 {
        if let Some(c) = &self.controls {
            return c.choose(index, t);
        }
        let min = self.min_dpi() as f32;
        let n = min + (self.max as f32 - min) * t.clamp(0., 1.);
        ((n / 50.).round() * 50.).clamp(min, self.max.max(self.min_dpi()) as f32) as u16
    }
}
pub struct Connected(Backend);
enum Backend {
    Direct(Device),
    Catalog {
        session: Box<Session>,
        path: CString,
        vid: u16,
        pid: u16,
        expected: Option<Change>,
    },
}
fn confirmation_note(st: &Status, request: Option<Change>) -> Option<&'static str> {
    let cmd = request?;
    if st.assumed() {
        Some("设备不支持回读，显示参考值")
    } else if !confirmed(st, cmd) {
        Some("设备未确认，已显示实际值")
    } else {
        None
    }
}
fn confirmed(st: &Status, change: Change) -> bool {
    match change {
        Change::Select(i) => st.active == i && i < st.stages.len(),
        Change::Set(i, v) => st.stages.get(i) == Some(&v),
        Change::Dpi(x) => st.dpi == x,
        Change::Rate(h) => st.hz == h,
    }
}
impl Connected {
    pub fn connect() -> R<(Self, Status)> {
        let api = Rc::new(HidApi::new().map_err(|e| e.to_string())?);
        // Preserve the tested low-latency paths and use the registry for all other devices.
        let mut error = match Device::direct(&api, false) {
            Ok((d, s)) => return Ok((Self(Backend::Direct(d)), s)),
            Err(e) => e,
        };
        let mut targets = Vec::new();
        for bus in enumerate(api.clone()) {
            let discovery = Session::new(Box::new(Adapter(bus.clone())), &bus.descriptions())?;
            for candidate in discovery.candidates()? {
                let entry = ENTRIES[candidate.driver].1;
                let accessory = matches!(
                    entry,
                    "WootingHidClient"
                        | "WallhackKeyboardHidClient"
                        | "AjazzAk820HidClient"
                        | "MchoseDockHidClient"
                );
                let Some(rank) = control_rank(entry, bus.endpoints(candidate.interface)?) else {
                    continue;
                };
                // Prefer a physical path. A composite is useful when no
                // single collection matches or when it gains the command path.
                let combined = candidate.interface == bus.ports.len();
                if combined
                    && targets.iter().any(
                        |(other, c, _, r, _): &(Rc<Bus>, Candidate, bool, u8, bool)| {
                            Rc::ptr_eq(other, &bus) && c.driver == candidate.driver && *r >= rank
                        },
                    )
                {
                    continue;
                }
                targets.push((bus.clone(), candidate, accessory, rank, combined));
            }
        }
        targets.sort_by_key(|(_, target, accessory, rank, combined)| {
            (
                *accessory,
                std::cmp::Reverse(target.score),
                std::cmp::Reverse(*rank),
                *combined,
            )
        });
        for (bus, target, _, _, _) in targets {
            let mut desc = bus.descriptions();
            if target.interface < bus.ports.len() {
                // Do not count the composite a second time during sibling discovery.
                desc.truncate(bus.ports.len());
            }
            let info = &desc[target.interface];
            let (vid, pid) = (info.vendor, info.product);
            let path = bus.endpoints(target.interface)?[0].path.clone();
            let mut session = Session::new(Box::new(Adapter(bus)), &desc)?;
            match session
                .bind(target)
                .and_then(|_| session.open())
                .and_then(|_| session.read())
            {
                Ok(s) => {
                    let status = convert(s, vid, pid);
                    return Ok((
                        Self(Backend::Catalog {
                            session: Box::new(session),
                            path,
                            vid,
                            pid,
                            expected: None,
                        }),
                        status,
                    ));
                }
                Err(e)
                    if ENTRIES[target.driver].1.starts_with("Razer")
                        && e.contains("returned status 0x04") =>
                {
                    error = RAZER_TIMEOUT.into()
                }
                Err(e) => error = format!("{} · {e}", ENTRIES[target.driver].0),
            }
        }
        match Device::direct(&api, true) {
            Ok((d, s)) => Ok((Self(Backend::Direct(d)), s)),
            Err(_) => Err(error),
        }
    }
    pub fn read(&mut self) -> R<(Status, Option<&'static str>)> {
        match &mut self.0 {
            Backend::Direct(d) => d.read().map(|s| (s, None)),
            Backend::Catalog {
                session,
                path,
                vid,
                pid,
                expected,
            } => {
                check_present(path)?;
                let st = convert(session.read()?, *vid, *pid);
                let note = confirmation_note(&st, expected.take());
                Ok((st, note))
            }
        }
    }
    pub fn write(&mut self, a: Action) -> R<()> {
        match &mut self.0 {
            Backend::Direct(d) => d.write(a),
            Backend::Catalog {
                session, expected, ..
            } => {
                let cmd = match a {
                    Action::Select(i) => Change::Select(i),
                    Action::Set(i, d) => Change::Set(i, d),
                    Action::Rate(h) => Change::Rate(h),
                    Action::Dpi(x, y) if x == y => Change::Dpi(x),
                    _ => return Err("不支持的设备操作".into()),
                };
                session.change(cmd)?;
                *expected = Some(cmd);
                Ok(())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn windows_control_routes_respect_type_size_and_device() {
        let fake = |number: i32, dir: Direction, id: u8, n: u32| Endpoint {
            info: Interface {
                page: 0xff01,
                ..Default::default()
            },
            path: CString::default(),
            physical: None,
            number,
            handle: RefCell::new(None),
            input_handle: RefCell::new(None),
            caps: ReportLengths::default(),
            reports: vec![Field {
                direction: dir,
                id,
                bits: 8,
                count: n,
                constant: false,
            }],
        };
        let input = fake(0, Direction::Input, 0, 64);
        let primary = fake(3, Direction::Output, 0, 64);
        let duplicate = fake(2, Direction::Output, 0, 64);
        let name = "SteelSeriesAerox3HidClient";
        assert_eq!(control_rank(name, std::slice::from_ref(&input)), None);
        assert_eq!(control_rank(name, std::slice::from_ref(&primary)), Some(3));
        assert_eq!(
            control_rank(name, std::slice::from_ref(&duplicate)),
            Some(2)
        );
        let parts = [input, primary, duplicate];
        assert!(unique_report(&parts, Direction::Output, 0).is_err());
        assert_eq!(
            unique_report(&parts[..2], Direction::Output, 0)
                .unwrap()
                .0
                .number,
            3
        );
        assert_eq!(
            unique_report(&parts, Direction::Input, 0).unwrap().0.number,
            0
        );
        let mut feature = fake(0, Direction::Feature, 0, 90);
        feature.caps.feature = 96;
        feature.info.page = 1;
        feature.info.usage = 2;
        assert!(feature.protected());
        assert_eq!(feature.size(Direction::Feature, 0), Some(90));
        assert_eq!(feature.maximum(Direction::Feature), 95);
        assert_eq!(control_rank("RazerHidClient", &[feature]), Some(3));
        assert_eq!(
            control_rank("RazerHidClient", &[fake(1, Direction::Feature, 0, 20)]),
            None
        );
        let mut cfg = fake(1, Direction::Feature, 4, 55);
        cfg.info.vendor = 0x1d57;
        cfg.info.product = 0xfa60;
        cfg.info.name = "2.4G Wireless Device".into();
        cfg.reports.push(Field {
            direction: Direction::Feature,
            id: 6,
            bits: 8,
            count: 8,
            constant: false,
        });
        assert!(!delux_config(std::slice::from_ref(&cfg)));
        cfg.info.name = "DELUX M800 Mini".into();
        assert!(delux_config(std::slice::from_ref(&cfg)));
        cfg.reports.pop();
        assert!(!delux_config(&[cfg]));
        assert!(!delux_empty_config(0x1d57, 0xfa60, 11, "DELUX", 56));
        assert!(!delux_empty_config(0x1d57, 0xfa71, 11, "", 55));
        assert!(delux_empty_config(0x1d57, 0xfa71, 11, "", 56));
    }
    #[test]
    fn passive_devices_require_a_present_path() {
        let present = CString::new(std::env::current_exe().unwrap().to_str().unwrap()).unwrap();
        assert!(check_present(&present).is_ok());
        let missing = CString::new("nonexistent-device-for-mousedriver-test/removed").unwrap();
        assert!(check_present(&missing).is_err());
    }
    #[test]
    fn device_details_preserve_receiver_data_and_keep_ids_out_of_logs() {
        let s = convert(
            openmouse_native::Status {
                data: json!({
                    "brand":"Sample", "name":"Sample Mouse", "unitId":"unit-for-test",
                    "connectionType":"Wireless", "connectionDetail":"2.4 GHz receiver",
                    "batteryPercent":100, "batteryState":"Full",
                    "firmware":["Mouse 1.30", "", "Receiver 1.01"],
                    "supportedPollingRates":[1000,500,500,125]
                }),
                rate: true,
                ..Default::default()
            },
            42,
            7,
        );
        assert_eq!(s.link(), "Wireless · 2.4 GHz receiver");
        assert_eq!(s.firmware, "Mouse 1.30 · Receiver 1.01");
        assert_eq!(s.rates, [125, 500, 1000]);
        assert_eq!(s.unit_id(), Some("unit-for-test"));
        assert!(!format!("{s:?}").contains("unit-for-test"));
        assert_eq!(s.battery_hint(), Some("已充满"));
    }
    #[test]
    fn adapt_stage_limits_and_readonly_actions() {
        let s = convert(
            openmouse_native::Status {
                data: json!({"brand":"Example","name":"Example Test","dpi":400,"dpiStages":[400,1600],
     "activeDpiStage":0,"batteryPercent":100,"batteryState":"Charging slowly","connectionType":"Wireless",
     "supportedPollingRates":[125,500,1000],"pollingRateHz":500,
     "ui":{"dpiStageEditor":{"minDpi":100,"maxDpi":1600,"stepDpi":100,
     "stageLimits":{"1":{"minDpi":400,"maxDpi":800,"stepDpi":200}}}}}),
                select: true,
                rate: false,
                edit: true,
                ..Default::default()
            },
            0x25a7,
            0xfa7b,
        );
        assert_eq!(s.model, "Test");
        assert_eq!(s.brand(), "Example");
        assert_eq!(s.link(), "Wireless");
        assert_eq!(s.battery, Some(100));
        assert!(s.charging);
        assert_eq!(s.slider(0, 0.), 100);
        assert_eq!(s.slider(1, 0.5), 600);
        assert_eq!(s.dpi_range(1), (400, 800));
        assert_eq!(s.rates, [500]);
        assert!(!s.allows(&Action::Rate(500)));
        assert!(s.allows(&Action::Select(1)));
        assert!(!s.allows(&Action::Select(2)));
        assert!(confirmed(&s, Change::Set(1, 1600)));
        assert!(!confirmed(&s, Change::Select(1)));
    }
    #[test]
    fn select_fixed_dpi_but_do_not_edit() {
        let s = convert(
            openmouse_native::Status {
                data: json!({"name":"Model","brand":"Redgear","dpiStages":[400,800,1600],"dpi":800,
               "activeDpiStage":1,"batteryPercent":255,"connectionType":"Wired"}),
                select: true,
                rate: true,
                edit: false,
                ..Default::default()
            },
            0x1b80,
            0xb412,
        );
        assert!(s.read_only());
        assert!(s.allows(&Action::Select(1)));
        assert!(!s.allows(&Action::Set(1, 1200)));
        assert!(!s.allows(&Action::Rate(1000)));
        assert_eq!(s.battery, None);
    }
    #[test]
    fn dpi_slider_snaps_to_discrete_sensor_values() {
        let s = convert(
            openmouse_native::Status {
                data: json!({"name":"Model","brand":"Example","dpi":800,"batteryPercent":0}),
                dpi_options: vec![200, 400, 800, 1600, 3200],
                edit: true,
                ..Default::default()
            },
            0,
            0,
        );
        assert!(s.connected());
        assert_eq!(s.slider(0, 0.07), 400);
        assert_eq!(s.dpi_range(0), (200, 3200));
        assert_eq!(s.battery, Some(0));
        assert!(s.allows(&Action::Dpi(400, 400)));
        assert!(!s.allows(&Action::Set(0, 400)));
    }
    #[test]
    fn active_only_edit_does_not_rewrite_a_preset() {
        for active in [json!(1), Value::Null] {
            let mut st = openmouse_native::Status {
                current_only: true,
                edit: true,
                dpi_options: vec![400, 800, 1600],
                data: json!({"name":"Example","dpi":800,"dpiStages":[400,800],
                    "ui":{"valuesVerified":false}}),
                ..Default::default()
            };
            st.data["activeDpiStage"] = active.clone();
            let s = convert(st, 0x1915, 0x2328);
            assert_eq!(&s.stages[..2], &[400, 800]);
            assert_eq!(s.active, if active.is_null() { 2 } else { 1 });
            assert_eq!(s.stages.len(), s.active + 1);
            assert!(s.can_edit(s.active));
            assert!(!s.can_edit(0));
            assert!(!s.can_edit(s.stages.len()));
            assert!(!s.allows(&Action::Set(s.active, 1600)));
            assert!(!s.allows(&Action::Select(0)));
            assert!(s.allows(&Action::Dpi(1600, 1600)));
            assert!(s.assumed());
            assert!(confirmation_note(&s, Some(Change::Dpi(800))).is_some());
        }
    }
    #[test]
    fn differing_readback_leaves_the_actual_state_connected() {
        let s = convert(
            openmouse_native::Status {
                data: json!({"name":"Example","dpi":800,"pollingRateHz":500}),
                ..Default::default()
            },
            1,
            2,
        );
        assert!(confirmation_note(&s, Some(Change::Rate(1000))).is_some());
        assert_eq!(confirmation_note(&s, Some(Change::Rate(500))), None);
        assert_eq!(confirmation_note(&s, None), None);
        assert!(s.connected());
        assert_eq!(s.hz, 500);
    }
    #[test]
    #[ignore = "requires a 1532:00c1 Viper V3 Pro, read commands only"]
    fn native_viper_read_only() {
        // Guard at the physical transport, even if a future driver changes its
        // startup sequence. No writes to device settings are allowed here.
        struct ReadOnly(Adapter);
        impl Transport for ReadOnly {
            fn open(&self, i: usize) -> R<()> {
                self.0.open(i)
            }
            fn close(&self, i: usize) {
                self.0.close(i)
            }
            fn send(&self, i: usize, id: u8, feature: bool, body: &[u8]) -> R<()> {
                assert!(feature && id == 0 && body.len() == 90);
                if body[7] & 0x80 == 0 {
                    return Err("refused a non-query Razer command".into());
                }
                self.0.send(i, id, feature, body)
            }
            fn feature(&self, i: usize, id: u8) -> R<Vec<u8>> {
                self.0.feature(i, id)
            }
            fn poll(&self, ports: &[usize], wait: Duration) -> R<Option<Input>> {
                self.0.poll(ports, wait)
            }
        }
        let api = Rc::new(HidApi::new().unwrap());
        let mut last = String::from("No matching control interface");
        for group in enumerate(api) {
            if (group.ports[0].info.vendor, group.ports[0].info.product) != (0x1532, 0x00c1) {
                continue;
            }
            let desc = group.descriptions();
            let interfaces = &desc[..group.ports.len()];
            let registry =
                Session::new(Box::new(ReadOnly(Adapter(group.clone()))), interfaces).unwrap();
            let now = Instant::now();
            let found = registry.candidates().unwrap();
            eprintln!(
                "Discovery: {:?} for {} interfaces",
                now.elapsed(),
                interfaces.len()
            );
            drop(registry);
            for target in found {
                if ENTRIES[target.driver].1 != "RazerHidClient" {
                    continue;
                }
                let port = &group.ports[target.interface];
                eprintln!(
                    "Interface {:04X}:{:04X} feature 0 = {:?}",
                    port.info.page,
                    port.info.usage,
                    port.size(Direction::Feature, 0)
                );
                if port.size(Direction::Feature, 0).is_none_or(|len| len < 90) {
                    continue;
                }
                let mut session =
                    Session::new(Box::new(ReadOnly(Adapter(group.clone()))), interfaces).unwrap();
                let first = Instant::now();
                match session
                    .bind(target)
                    .and_then(|_| session.open())
                    .and_then(|_| session.read())
                {
                    Ok(s) => {
                        let first_duration = first.elapsed();
                        let st = convert(s, 0x1532, 0x00c1);
                        assert_eq!(st.brand(), "Razer");
                        assert!(st.dpi > 0);
                        let next = Instant::now();
                        let next_st = convert(session.read().unwrap(), 0x1532, 0x00c1);
                        assert_eq!(st.model, next_st.model);
                        assert!(next_st.dpi > 0);
                        eprintln!(
                            "{} first {:?} next {:?}, battery={:?}, DPI {}, {} stages, {} Hz",
                            st.model,
                            first_duration,
                            next.elapsed(),
                            next_st.battery,
                            next_st.dpi,
                            next_st.stages.len(),
                            next_st.hz
                        );
                        session.close();
                        return;
                    }
                    Err(e) => last = e,
                }
            }
        }
        panic!("{last}");
    }
    #[test]
    fn enumerate_without_sending() {
        // Explicit opt-in. Checks only HID descriptors on the local computer.
        if std::env::var_os("MOUSEDRIVER_TEST_DESCRIPTOR").is_none() {
            return;
        }
        let api = Rc::new(HidApi::new().unwrap());
        let mut total = 0;
        for group in enumerate(api) {
            let interfaces = group.descriptions();
            let session = Session::new(Box::new(Adapter(group.clone())), &interfaces).unwrap();
            let matches = session.candidates().unwrap();
            total += matches.len();
            for m in matches {
                let interface = &interfaces[m.interface];
                eprintln!(
                    "Device {:04X}:{:04X}, {:04X}:{:04X}, driver {}, score {}",
                    interface.vendor,
                    interface.product,
                    interface.page,
                    interface.usage,
                    ENTRIES[m.driver].1,
                    m.score
                );
            }
        }
        assert!(total > 0);
    }
}
