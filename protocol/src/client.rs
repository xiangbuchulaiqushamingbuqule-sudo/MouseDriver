use super::*;
use serde_json::{json, Value};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Candidate {
    pub interface: usize,
    pub driver: usize,
    pub score: i32,
}
#[derive(Clone, Debug, Default)]
pub struct Status {
    pub data: Value,
    pub select: bool,
    pub edit: bool,
    /// Device exposes a DPI table but accepts only a change to the live value.
    pub current_only: bool,
    pub rate: bool,
    pub dpi_options: Vec<u16>,
}
#[derive(Debug, Clone, Copy)]
pub enum Change {
    Select(usize),
    Set(usize, u16),
    Dpi(u16),
    Rate(u16),
}
pub struct Session {
    ctx: Ctx,
    registry: Vec<V>,
    client: V,
    driver: Option<usize>,
    last: Option<Status>,
    options: Option<Vec<u16>>,
}
impl Session {
    pub fn new(io: Box<dyn Transport>, interfaces: &[Interface]) -> Result<Self, String> {
        let ctx = Ctx::new(io);
        for info in interfaces {
            ctx.attach(info);
        }
        let registry = translated::registry(&ctx)
            .and_then(|v| ctx.items(v))
            .map_err(|v| ctx.string(v))?;
        if registry.len() != ENTRIES.len() {
            return Err("Registry length mismatch".into());
        }
        Ok(Self {
            ctx,
            registry,
            client: U,
            driver: None,
            last: None,
            options: None,
        })
    }
    pub fn supports(&self, driver: usize, interface: usize) -> Result<Option<i32>, String> {
        let c = &self.ctx;
        let entry = arg(&self.registry, driver);
        let device = arg(&c.devices.borrow(), interface);
        if entry.undef() || device.undef() {
            return Err("Invalid device or driver".into());
        }
        let supported = c
            .method(entry, S("supports"), &[device])
            .map_err(|v| c.string(v))?;
        if !c.truth(supported) {
            return Ok(None);
        }
        let score = c
            .method(entry, S("score"), &[device])
            .map_err(|v| c.string(v))?;
        Ok(Some(c.int(score)))
    }
    pub fn candidates(&self) -> Result<Vec<Candidate>, String> {
        let c = &self.ctx;
        c.begin(Duration::from_secs(10));
        let mut out = vec![];
        for interface in 0..c.devices.borrow().len() {
            let device = arg(&c.devices.borrow(), interface);
            let vendor = c.int(c.get(device, S("vendorId")).map_err(|v| c.string(v))?) as u16;
            let shortlist = VENDORS
                .binary_search(&vendor)
                .ok()
                .map(|i| translated::BY_VENDOR[i]);
            for driver in 0..self.registry.len() {
                if shortlist.is_some_and(|ids| ids.binary_search(&driver).is_err()) {
                    continue;
                }
                if let Some(score) = self.supports(driver, interface)? {
                    out.push(Candidate {
                        interface,
                        driver,
                        score,
                    });
                    break;
                }
            }
        }
        out.sort_by_key(|x| std::cmp::Reverse(x.score));
        self.finish(Ok(out))
    }
    fn finish<T>(&self, r: Result<T, String>) -> Result<T, String> {
        let c = &self.ctx;
        c.collect(&[self.client]);
        if let Some(f) = c.faults.borrow().first() {
            return Err(f.clone());
        }
        r
    }
    pub fn bind(&mut self, target: Candidate) -> Result<(), String> {
        if self.driver.is_some() {
            return Err("Already connected".into());
        }
        let c = &self.ctx;
        c.begin(Duration::from_secs(5));
        let driver = target.driver;
        if self.supports(driver, target.interface)?.is_none() {
            return Err("Incompatible device".into());
        }
        let device = arg(&c.devices.borrow(), target.interface);
        let client = c
            .method(self.registry[driver], S("create"), &[device])
            .map_err(|v| c.string(v))?;
        self.client = client;
        self.driver = Some(driver);
        self.finish(Ok(()))
    }
    pub fn driver(&self) -> Option<usize> {
        self.driver
    }
    pub fn has_method(&self, name: &'static str) -> bool {
        let c = &self.ctx;
        c.get(self.client, S(name))
            .is_ok_and(|f| c.typeof_(f) == "function")
    }
    /// Matches the capability check in OpenMouse drivers/magnetic.js.
    pub fn has_magnetic_buttons(&self) -> bool {
        self.has_method("setMagneticTriggerPoint") && self.has_method("setMagneticRapidTrigger")
    }
    fn invoke(&self, name: &'static str, a: &[V]) -> Result<V, String> {
        let c = &self.ctx;
        let r = c.method(self.client, S(name), a).and_then(|p| c.wait(p));
        r.map_err(|v| c.string(v))
    }
    pub fn open(&self) -> Result<(), String> {
        self.ctx.begin(Duration::from_secs(15));
        let r = self.invoke("open", &[]).map(|_| ());
        self.finish(r)
    }
    pub fn close(&mut self) {
        self.ctx.begin(Duration::from_secs(2));
        if !self.client.undef() && self.ctx.depth.get() == 0 && self.has_method("close") {
            let _ = self.invoke("close", &[]);
        }
        for i in 0..self.ctx.devices.borrow().len() {
            self.ctx.io.close(i)
        }
        self.client = U;
        self.driver = None;
        self.last = None;
        self.options = None;
    }
    pub fn read(&mut self) -> Result<Status, String> {
        let c = &self.ctx;
        c.begin(Duration::from_secs(15));
        let r = self.read_inner();
        let result = self.finish(r);
        self.last = result.as_ref().ok().cloned();
        result
    }
    fn read_inner(&mut self) -> Result<Status, String> {
        let driver = self.driver.ok_or("Driver not selected")?;
        let c = &self.ctx;
        // Drain queued unsolicited input before requesting live values.
        for _ in 0..32 {
            if !c.pump(Duration::ZERO).map_err(|v| c.string(v))? {
                break;
            }
        }
        let live = self.last.is_some() && ENTRIES[driver].1 != "AttackSharkHidClient";
        // Razer's optional asymmetric lift-off probe re-sends the current
        // tracking settings. Keep that flag unknown when polling this panel.
        if ENTRIES[driver].1 == "RazerHidClient" {
            c.set(self.client, S("asymmetricKnown"), B(true))
                .map_err(|v| c.string(v))?;
        }
        let raw = self.invoke("readStatus", &[B(live)])?;
        if raw.nil() {
            return Err("Empty device status".into());
        }
        let mut data = json!({});
        for key in [
            "brand",
            "name",
            "batteryPercent",
            "batteryState",
            "dpi",
            "dpiY",
            "dpiStages",
            "dpiStagesY",
            "activeDpiStage",
            "supportedPollingRates",
            "pollingRateHz",
            "firmware",
            "connectionType",
            "connectionDetail",
            "unitId",
            "activeProfile",
        ] {
            let val = c.get(raw, S(key)).map_err(|v| c.string(v))?;
            if !val.undef() {
                data[key] = c.export(val, 5)
            }
        }
        let ui = c.get(raw, S("ui")).map_err(|v| c.string(v))?;
        if !ui.nil() {
            for key in [
                "receiverOnly",
                "settingsReady",
                "valuesVerified",
                "dpiStageEditor",
                "hidePollingCard",
                "pollingReadOnly",
                "hideSingleDpi",
                "family",
                "statusNote",
            ] {
                let val = c.get(ui, S(key)).map_err(|v| c.string(v))?;
                if !val.undef() {
                    data["ui"][key] = c.export(val, 5)
                }
            }
        }
        if data["brand"].as_str().is_none_or(str::is_empty) {
            data["brand"] = json!(ENTRIES[driver].0)
        }
        let ready = data["ui"]["receiverOnly"] != true && data["ui"]["settingsReady"] != false;
        let table = data["dpiStages"].as_array().is_some_and(|v| !v.is_empty());
        let single = data["dpi"].as_u64().is_some_and(|d| d > 0);
        let select = ready && table && self.has_method("setActiveDpiStage");
        let by_stage = table
            && (self.has_method("setDpiStageValue")
                || self.has_method("setDpiStageAxes")
                || self.has_method("setDpiForStage")
                || self.has_method("setDpiForSlot"));
        // In a fixed preset table (e.g. X13), setDpi only selects an existing
        // stage. Only enable live edits when that operation really edits DPI.
        let live_edit = ready && single && !select && self.has_method("setDpi");
        let current_only = table && !by_stage && live_edit;
        let edit = (ready && by_stage) || live_edit;
        if ENTRIES[driver].1 == "WallhackMouseHidClient" {
            // M-001 implements a continuous integer range, with no option list.
            data["ui"]["dpiStageEditor"] = json!({"minDpi":100,"maxDpi":30000,"stepDpi":1});
        }
        let rate = ready
            && data["ui"]["pollingReadOnly"] != true
            && data["ui"]["hidePollingCard"] != true
            && self.has_method("setPollingRate")
            && data["supportedPollingRates"]
                .as_array()
                .is_some_and(|v| !v.is_empty());
        if edit && self.options.is_none() && self.has_method("getDpiOptions") {
            let mut options = vec![];
            if let Ok(v) = self.invoke("getDpiOptions", &[]) {
                if let Ok(items) = c.items(v) {
                    for x in items {
                        if let D(n) = x {
                            if n.fract() == 0. && (1.0..=65535.0).contains(&n) {
                                options.push(n as u16)
                            }
                        }
                    }
                }
            }
            options.sort_unstable();
            options.dedup();
            self.options = Some(options)
        }
        Ok(Status {
            data,
            select,
            edit,
            current_only,
            rate,
            dpi_options: self.options.clone().unwrap_or_default(),
        })
    }
    pub fn change(&mut self, command: Change) -> Result<(), String> {
        let c = &self.ctx;
        c.begin(Duration::from_secs(15));
        let r = self.change_inner(command);
        self.last = None;
        self.finish(r)
    }
    fn change_inner(&self, command: Change) -> Result<(), String> {
        let c = &self.ctx;
        let s = self.last.as_ref().ok_or("请先读取设备状态")?;
        let d = &s.data;
        let table = d["dpiStages"].as_array().map_or(0, Vec::len);
        let driver = self.driver.ok_or("Driver not selected")?;
        let valid = |index: usize, dpi: u16| {
            let e = &d["ui"]["dpiStageEditor"];
            let l = &e["stageLimits"][index.to_string()];
            let u = if l.is_object() { l } else { e };
            let x = u64::from(dpi);
            if x == 0 {
                return false;
            }
            if let Some(choices) = u["dpiValues"].as_array() {
                return choices.iter().any(|v| v.as_u64() == Some(x));
            }
            if let (Some(min), Some(max)) = (u["minDpi"].as_u64(), u["maxDpi"].as_u64()) {
                return (min..=max).contains(&x)
                    && (x - min) % u["stepDpi"].as_u64().unwrap_or(1).max(1) == 0;
            }
            !s.dpi_options.is_empty() && s.dpi_options.binary_search(&dpi).is_ok()
        };
        match command {
            Change::Select(i) if s.select && i < table => {
                self.invoke("setActiveDpiStage", &[D(i as f64)])?;
            }
            Change::Rate(hz)
                if s.rate
                    && hz > 0
                    && d["supportedPollingRates"]
                        .as_array()
                        .is_some_and(|a| a.iter().any(|v| v == hz)) =>
            {
                self.invoke("setPollingRate", &[D(hz as f64)])?;
            }
            Change::Dpi(value) if s.edit && (table == 0 || s.current_only) && valid(0, value) => {
                self.invoke("setDpi", &[D(value as f64)])?;
            }
            Change::Set(i, value) if s.edit && !s.current_only && i < table && valid(i, value) => {
                let stage = D(i as f64);
                let dpi = D(value as f64);
                if self.has_method("setDpiStageValue") {
                    let preset = match ENTRIES[driver].1 {
                        "SteelSeriesRival3Gen2HidClient"
                        | "SteelSeriesRival3WirelessV2HidClient"
                        | "SteelSeriesAerox3WirelessGen2HidClient" => {
                            c.obj(&[(S("x"), dpi), (S("y"), dpi)])
                        }
                        _ => dpi,
                    };
                    self.invoke("setDpiStageValue", &[stage, preset])?;
                } else if self.has_method("setDpiStageAxes") {
                    self.invoke("setDpiStageAxes", &[stage, dpi, dpi])?;
                } else {
                    let method = if self.has_method("setDpiForStage") {
                        "setDpiForStage"
                    } else {
                        "setDpiForSlot"
                    };
                    self.invoke(method, &[dpi, dpi, stage])?;
                }
            }
            _ => return Err("该设备不支持这项操作或参数超出范围".into()),
        }
        Ok(())
    }
}
impl Drop for Session {
    fn drop(&mut self) {
        if self.driver.is_some() {
            self.close()
        }
    }
}
