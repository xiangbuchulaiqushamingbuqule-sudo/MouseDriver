use mouse_driver::{device::*, glass::*};
use serde_json::{json, Value};
use std::{fs, path::PathBuf, sync::mpsc::Sender};
use windows_sys::Win32::{Foundation::*, Graphics::Gdi::*};
#[path = "battery.rs"]
mod battery;
pub use battery::BatteryBar;

pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
fn config() -> PathBuf {
    PathBuf::from(std::env::var_os("APPDATA").unwrap())
        .join("MouseDriver-Rust")
        .join("settings.json")
}
const APPROVAL: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
const ENTRY: &str = "MouseDriver-Rust";
fn disabled(data: &[u8]) -> bool {
    matches!(data.first(), Some(1 | 3 | 7))
}
fn approval() -> Option<bool> {
    use windows_sys::Win32::System::Registry::*;
    let mut bytes = [0u8; 32];
    let mut len = bytes.len() as u32;
    let result = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            wide(APPROVAL).as_ptr(),
            wide(ENTRY).as_ptr(),
            RRF_RT_REG_BINARY,
            std::ptr::null_mut(),
            bytes.as_mut_ptr().cast(),
            &mut len,
        )
    };
    match result {
        0 => Some(!disabled(&bytes[..len as usize])),
        2 => Some(true),
        _ => None,
    }
}
fn startup_enabled() -> Option<bool> {
    use windows_sys::Win32::System::Registry::*;
    let mut data = [0u16; 4096];
    let mut bytes = size_of_val(&data) as u32;
    let code = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            wide(r"Software\Microsoft\Windows\CurrentVersion\Run").as_ptr(),
            wide("MouseDriver-Rust").as_ptr(),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            data.as_mut_ptr().cast(),
            &mut bytes,
        )
    };
    match code {
        2 => Some(false),
        0 => {
            let value = String::from_utf16_lossy(&data[..(bytes as usize / 2).saturating_sub(1)]);
            let path = value
                .strip_suffix(" --cpu")
                .unwrap_or(&value)
                .trim_matches('"');
            if !std::path::Path::new(path).is_file() {
                Some(false)
            } else {
                approval()
            }
        }
        _ => None,
    }
}
fn autorun(on: bool) -> bool {
    unsafe {
        use windows_sys::Win32::System::Registry::*;
        let mut key = std::ptr::null_mut();
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            wide("Software\\Microsoft\\Windows\\CurrentVersion\\Run").as_ptr(),
            0,
            KEY_SET_VALUE,
            &mut key,
        ) != 0
        {
            return false;
        }
        let name = wide("MouseDriver-Rust");
        let result = if on {
            let mode = if std::env::args_os().any(|s| s == "--cpu") {
                " --cpu"
            } else {
                ""
            };
            let cmd = wide(&format!(
                "\"{}\"{}",
                std::env::current_exe().unwrap().display(),
                mode
            ));
            RegSetValueExW(
                key,
                name.as_ptr(),
                0,
                REG_SZ,
                cmd.as_ptr().cast(),
                (cmd.len() * 2) as u32,
            )
        } else {
            RegDeleteValueW(key, name.as_ptr())
        };
        RegCloseKey(key);
        if !on {
            return result == 0 || result == 2;
        }
        if result != 0 {
            return false;
        }
        // Only an explicit click on Enable can reset our own disabled entry.
        if approval() == Some(false) {
            let r = RegDeleteKeyValueW(HKEY_CURRENT_USER, wide(APPROVAL).as_ptr(), name.as_ptr());
            if r != 0 && r != 2 {
                return false;
            }
        }
        startup_enabled() == Some(true)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pending {
    Idle,
    Startup,
    Connect,
    Disconnect,
    Change,
}

// The header has two sources of information: the device itself and the
// battery row. Operation and transport messages never become device names.
struct Header {
    title: String,
    level: Option<u8>,
    hint: &'static str,
    bar: (i32, i32, i32),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Switch {
    Startup,
    Freeze,
    Material,
}
impl Switch {
    fn travel(self) -> f32 {
        if self == Self::Material {
            72.
        } else {
            20.
        }
    }
}

struct Knob {
    position: f32,
    from: f32,
    target: bool,
    elapsed: f32,
}
impl Knob {
    fn new(on: bool) -> Self {
        let position = on as u8 as f32;
        Self {
            position,
            from: position,
            target: on,
            elapsed: 1.,
        }
    }
    fn preview(&mut self, value: f32) {
        self.position = value.clamp(0., 1.);
        self.from = self.position;
        self.elapsed = 0.;
    }
    fn animate(&mut self, on: bool, dt: f32, material: bool) -> bool {
        if self.target != on {
            self.from = self.position;
            self.target = on;
            self.elapsed = 0.;
        }
        let end = on as u8 as f32;
        if self.position == end {
            return false;
        }
        self.elapsed = (self.elapsed + dt / if material { 0.2 } else { 0.3 }).min(1.);
        self.position = if self.elapsed == 1. {
            end
        } else {
            let t = if material {
                bezier(self.elapsed, 0.27, 0., 0.35, 1.)
            } else {
                bezier(self.elapsed, 0.22, 1., 0.36, 1.)
            };
            self.from + (end - self.from) * t
        };
        true
    }
}

struct SwitchPress {
    which: Switch,
    origin: f32,
    dragged: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Hover {
    Close,
    Battery,
    Navigation,
    Stage(usize),
    Switch(Switch),
}

pub struct Panel {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub s: Status,
    pub note: String,
    pub tx: Sender<Action>,
    pub open: bool,
    pub freeze: bool,
    pub start: bool,
    pub liquid: bool,
    pub tint: f32,
    pub blur: f32,
    pub progress: f32,
    pub pending: Pending,
    pub scroll: i32,
    knobs: [Knob; 3],
    cursor: (i32, i32),
    close_alpha: f32,
    grip_hover: f32,
    grip_press: f32,
    grip_click: f32,
    hover: Option<Hover>,
    tip_time: Option<f32>,
    phase: f32,
    body_phase: f32,
    tracking: Option<SwitchPress>,
    pub press: Option<(i32, i32, i32, i32)>,
    pub draft: Option<(usize, u16)>,
    pub dirty: bool,
    pub input: Option<(usize, String)>,
}
impl Panel {
    pub fn new(tx: Sender<Action>, wa: RECT) -> Self {
        let v: Value = fs::read(config())
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        let start = startup_enabled().unwrap_or_else(|| v["start"].as_bool().unwrap_or(false));
        let freeze = v["freeze"].as_bool().unwrap_or(true);
        let liquid = v["liquid"].as_bool().unwrap_or(true);
        Self {
            x: v["x"].as_i64().unwrap_or((wa.right - 368) as i64) as i32,
            y: v["y"].as_i64().unwrap_or((wa.top + 28) as i64) as i32,
            w: 344,
            h: 91,
            s: Status::default(),
            note: String::new(),
            tx,
            open: false,
            freeze,
            start,
            liquid,
            tint: v["tint"].as_f64().unwrap_or(0.42).clamp(0., 0.85) as f32,
            blur: v["blur"].as_f64().unwrap_or(4.).clamp(0., 8.) as f32,
            progress: 0.,
            pending: Pending::Startup,
            scroll: 0,
            knobs: [Knob::new(start), Knob::new(freeze), Knob::new(liquid)],
            cursor: (-1, -1),
            close_alpha: 0.,
            grip_hover: 0.,
            grip_press: 0.,
            grip_click: 1.,
            hover: None,
            tip_time: None,
            phase: 0.,
            body_phase: 0.,
            tracking: None,
            press: None,
            draft: None,
            dirty: true,
            input: None,
        }
    }
    pub fn waiting(&self) -> bool {
        self.pending != Pending::Idle
    }
    fn battery_level(&self) -> Option<u8> {
        self.s
            .battery
            .filter(|&v| self.s.connected() && !self.s.battery_offline && v <= 100)
    }
    fn header(&self, pad: i32) -> Header {
        let s = &self.s;
        if !s.connected() {
            return Header {
                title: "未连接".to_owned(),
                level: None,
                hint: if matches!(self.pending, Pending::Startup | Pending::Connect) {
                    "连接中…"
                } else {
                    "点下方连接"
                },
                bar: (59 + pad, 43, 192 - 2 * pad),
            };
        }
        let brand = s.brand().trim();
        let model = s.model.trim();
        let title = if brand.is_empty()
            || model
                .get(..brand.len())
                .is_some_and(|prefix| prefix.eq_ignore_ascii_case(brand))
        {
            model.to_owned()
        } else if model.is_empty() {
            brand.to_owned()
        } else {
            format!("{brand} {model}")
        };
        let level = self.battery_level();
        Header {
            title: if title.is_empty() {
                format!("{:04X}:{:04X}", s.vid, s.pid)
            } else {
                title
            },
            level,
            hint: if level.is_some() {
                ""
            } else {
                "无电量数据"
            },
            bar: (
                82 + pad,
                46,
                (if level.is_some() { 233 } else { 174 }) - 2 * pad,
            ),
        }
    }
    // Only the response to the current command may finish it. An older
    // background read can still be queued when the user clicks Disconnect.
    pub fn receive(&mut self, s: Status, note: String, response: bool) -> bool {
        if self.waiting() && !response {
            return false;
        }
        let changed = self.s.pid != s.pid || self.s.vid != s.vid || self.s.model != s.model;
        let cancel = changed && self.press.is_some_and(|(_, y, _, _)| y >= 66);
        if changed {
            self.draft = None;
            self.input = None;
            if cancel {
                self.cancel_press();
            }
        }
        if !s.connected() {
            self.open = false;
            self.scroll = 0;
        } else if self.pending == Pending::Connect {
            self.open = true;
        }
        self.pending = Pending::Idle;
        self.s = s;
        self.note = note;
        self.dirty = true;
        cancel
    }
    pub fn sync_startup(&mut self) {
        if let Some(on) = startup_enabled() {
            if on != self.start {
                self.start = on;
                self.dirty = true;
            }
        }
    }
    pub fn reveal(&self) -> f32 {
        (1. - (self.phase / 0.6).clamp(0., 1.)).powi(4) - 0.5
    }
    pub fn save(&self, preferred: (i32, i32)) {
        let path = config();
        let tmp = path.with_extension("tmp");
        let _ = fs::create_dir_all(path.parent().unwrap());
        let body = json!({"x":preferred.0,"y":preferred.1,"freeze":self.freeze,"start":self.start,"liquid":self.liquid,"blur":self.blur,"tint":self.tint});
        if fs::write(&tmp, body.to_string()).is_ok() {
            let _ = fs::rename(tmp, path);
        }
    }

    pub fn rows(&self) -> i32 {
        self.s.stages.len().max((self.s.dpi != 0) as usize) as i32
    }
    pub fn device_height(&self) -> i32 {
        if self.s.unit_id().is_some() {
            190
        } else {
            166
        }
    }
    pub fn sensitivity(&self) -> i32 {
        86 + 22 + self.device_height() + 14
    }
    fn stage_at(&self, y: i32) -> Option<usize> {
        let offset = y - self.sensitivity() - 33;
        (offset >= 0 && offset < 36 * self.rows() && offset % 36 < 28)
            .then(|| (offset / 36) as usize)
    }
    fn preview_dpi(&self, index: usize) -> u16 {
        self.input
            .as_ref()
            .filter(|(i, _)| *i == index)
            .and_then(|(_, text)| text.parse().ok())
            .or_else(|| self.draft.filter(|(i, _)| *i == index).map(|(_, v)| v))
            .or_else(|| self.s.stages.get(index).copied())
            .unwrap_or(self.s.dpi)
    }
    pub fn performance(&self) -> i32 {
        self.sensitivity()
            + if self.rows() == 0 {
                0
            } else {
                51 + 36 * self.rows()
            }
    }
    pub fn rate_boxes(&self) -> impl Iterator<Item = (i32, i32, i32)> + '_ {
        let mut x = 30;
        let mut y = self.performance() + 58;
        self.s.rates.iter().map(move |&hz| {
            let w = if hz < 1000 { 59 } else { 65 };
            if x + w > 314 {
                x = 30;
                y += 32
            }
            let b = (x, y, w);
            x += w + 6;
            b
        })
    }
    pub fn rate_height(&self) -> i32 {
        self.rate_boxes()
            .last()
            .map(|v| v.1 - self.performance() + 15)
            .unwrap_or(0)
    }
    pub fn base(&self) -> i32 {
        self.performance()
            + if self.s.rates.is_empty() {
                0
            } else {
                37 + self.rate_height()
            }
    }
    pub fn full(&self) -> i32 {
        self.base() + 359
    }

    fn pad(&self) -> i32 {
        (2. * (1. - self.progress)).round() as i32
    }
    pub fn close_hit(&self, x: i32, y: i32) -> bool {
        let left = 304 - self.pad();
        (left..left + 22).contains(&x) && (9..31).contains(&y)
    }
    fn nav_top(&self) -> i32 {
        if self.s.connected() {
            70
        } else {
            68
        }
    }
    fn hover_at(&self, x: i32, y: i32) -> Option<Hover> {
        if self.close_hit(x, y) {
            return Some(Hover::Close);
        }
        if (self.nav_top()..self.nav_top() + 12).contains(&y) {
            return Some(Hover::Navigation);
        }
        if (46..57).contains(&y)
            && (82 + self.pad()..315 - self.pad()).contains(&x)
            && self.s.battery_hint().is_some()
        {
            return Some(Hover::Battery);
        }
        if !self.open || y < 82 {
            return None;
        }
        let y = y + self.scroll;
        if let Some(i) = self.stage_at(y) {
            return ((30..98).contains(&x)
                && i != self.s.active
                && self.s.allows(&Action::Select(i)))
            .then_some(Hover::Stage(i));
        }
        self.switch_at(x, y).map(Hover::Switch)
    }
    fn tooltip(&self) -> Option<(i32, i32, i32, String)> {
        if self.tip_time? <= 0. {
            return None;
        }
        let top = self.base() - self.scroll;
        Some(match self.hover? {
            Hover::Close => (315 - self.pad(), 9, 22, "退出".into()),
            Hover::Battery => (
                if self.h <= 91 { 235 } else { 199 },
                46,
                11,
                self.s.battery_hint()?.into(),
            ),
            Hover::Navigation => {
                let text = if !self.s.connected() {
                    "连接鼠标"
                } else if self.open {
                    "收起设置"
                } else {
                    "展开设置"
                };
                (172, self.nav_top(), 12, text.into())
            }
            Hover::Stage(i) => (
                64,
                self.sensitivity() + 37 + 36 * i as i32 - self.scroll,
                21,
                format!("切到档位 {}", i + 1),
            ),
            Hover::Switch(Switch::Material) => (
                239,
                top + 95,
                30,
                if self.liquid {
                    "液态玻璃 · 关闭后使用亚克力"
                } else {
                    "亚克力 · 开启后使用液态玻璃"
                }
                .into(),
            ),
            Hover::Switch(Switch::Startup) => (
                292,
                top + 223,
                24,
                if self.start {
                    "点击关闭开机自启动"
                } else {
                    "点击开启开机自启动"
                }
                .into(),
            ),
            Hover::Switch(Switch::Freeze) => (
                292,
                top + 257,
                24,
                if self.freeze {
                    "全屏时暂停采集和重绘，点击可关闭"
                } else {
                    "点击开启全屏游戏时冻结"
                }
                .into(),
            ),
        })
    }
    pub fn press_at(&mut self, x: i32, y: i32) {
        self.press = Some((x, y, self.x, self.y));
        self.tip_time = None;
        self.dirty = true;
        if y >= 82 {
            self.slide(x);
        }
    }
    pub fn pointer(&mut self, x: i32, y: i32) {
        let next = if (0..self.w).contains(&x) && (0..self.h).contains(&y) {
            (x, y)
        } else {
            (-1, -1)
        };
        let hover = self.hover_at(next.0, next.1);
        if self.hover != hover {
            self.hover = hover;
            self.tip_time = hover.filter(|_| self.press.is_none()).map(|h| {
                if matches!(h, Hover::Switch(_)) {
                    -0.45
                } else {
                    0.
                }
            });
            self.dirty = true;
        }
        self.dirty |= self.cursor != next && self.open && (next.1 >= 82 || self.cursor.1 >= 82);
        self.cursor = next;
    }
    fn grip_scale(&self) -> f32 {
        if self.grip_click >= 1. {
            return 1. - 0.14 * bezier(self.grip_press, 0.22, 1., 0.36, 1.);
        }
        let t = bezier(self.grip_click, 0.42, 0., 0.58, 1.);
        if t <= 0.64 {
            0.86 + 0.19 * (t / 0.64)
        } else {
            1.05 - 0.05 * ((t - 0.64) / 0.36)
        }
    }
    pub fn animate(&mut self, dt: f32, wa: RECT) {
        let step = |v: f32, on: bool| {
            if on {
                (v + dt / 0.3).min(1.)
            } else {
                (v - dt / 0.3).max(0.)
            }
        };
        let (x, y) = self.cursor;
        let close = self.close_hit(x, y);
        if let Some(t) = &mut self.tip_time {
            if *t < 0.14 {
                *t = (*t + dt).min(0.14);
                self.dirty |= *t > 0.;
            }
        }
        if self.grip_click < 1. {
            self.grip_click = (self.grip_click + dt / 0.3).min(1.);
            self.dirty = true;
        }
        let down = self.press.is_some_and(|(_, y, _, _)| (66..82).contains(&y));
        for (v, on, duration) in [
            (&mut self.close_alpha, close, 0.18),
            (
                &mut self.grip_hover,
                self.hover == Some(Hover::Navigation),
                0.40,
            ),
            (&mut self.grip_press, down, 0.15),
        ] {
            let old = *v;
            *v = (*v + if on { dt / duration } else { -dt / duration }).clamp(0., 1.);
            self.dirty |= *v != old;
        }
        let p = if self.open {
            step(self.progress, true)
        } else {
            (self.progress - dt / 0.368).max(0.)
        };
        for (which, on) in [
            (Switch::Startup, self.start),
            (Switch::Freeze, self.freeze),
            (Switch::Material, self.liquid),
        ] {
            if !self.tracking.as_ref().is_some_and(|t| t.which == which) {
                self.dirty |= self.knobs[which as usize].animate(on, dt, which == Switch::Material);
            }
        }
        self.dirty |= self.progress != p;
        self.progress = p;
        // Original panel cubic-bezier(.92,0,.08,1). Invert the x component first.
        let phase = if self.open {
            (self.phase + dt / 0.3).min(1.)
        } else {
            (self.phase - dt / (0.368 * 0.56)).max(0.)
        };
        self.dirty |= phase != self.phase;
        self.phase = phase;
        let body = (self.body_phase + if self.open { dt / 0.24 } else { -dt / 0.24 }).clamp(0., 1.);
        self.dirty |= self.body_phase != body;
        self.body_phase = body;
        let ease = bezier(phase, 0.92, 0., 0.08, 1.);
        self.h = (91 + ((self.full() - 91) as f32 * ease).round() as i32).min(wa.bottom - wa.top);
        self.scroll = self.scroll.clamp(0, (self.full() - self.h).max(0));
        self.x = self.x.clamp(wa.left, (wa.right - self.w).max(wa.left));
        self.y = self.y.clamp(wa.top, (wa.bottom - self.h).max(wa.top));
    }
    pub fn send(&mut self, a: Action) {
        if self.waiting() {
            return;
        }
        if !self.s.allows(&a) {
            self.note = "此项仅支持读取".into();
            return;
        }
        if matches!(a, Action::Disconnect) {
            self.open = false;
            self.scroll = 0;
            self.s = Status::default();
            self.input = None;
            self.draft = None;
        }
        // The worker owns the confirmed state. Its response replaces this preview on success or failure.
        match &a {
            Action::Select(i) => {
                if let Some(&dpi) = self.s.stages.get(*i) {
                    self.s.active = *i;
                    self.s.dpi = dpi
                }
            }
            Action::Set(i, dpi) => {
                if let Some(v) = self.s.stages.get_mut(*i) {
                    *v = *dpi;
                    if self.s.active == *i {
                        self.s.dpi = *dpi
                    }
                }
            }
            Action::Rate(hz) => self.s.hz = *hz,
            Action::Dpi(x, _) => {
                self.s.dpi = *x;
                self.draft = None
            }
            _ => {}
        }
        self.dirty = true;
        self.pending = match a {
            Action::Connect => Pending::Connect,
            Action::Disconnect => Pending::Disconnect,
            _ => Pending::Change,
        };
        self.note.clear();
        if self.tx.send(a).is_err() {
            self.pending = Pending::Idle;
            self.s = Status::default();
            self.open = false;
            self.note = "设备服务已停止".into();
        }
    }
    pub fn material(&self) -> f32 {
        self.knobs[Switch::Material as usize].position
    }
    fn switch_at(&self, x: i32, y: i32) -> Option<Switch> {
        match y - self.base() {
            95..=124 if (164..314).contains(&x) => Some(Switch::Material),
            223..=246 if (270..314).contains(&x) => Some(Switch::Startup),
            257..=280 if (270..314).contains(&x) => Some(Switch::Freeze),
            _ => None,
        }
    }
    pub fn cancel_press(&mut self) {
        self.press = None;
        self.tracking = None;
        self.dirty = true;
    }
    pub fn slide(&mut self, x: i32) {
        let Some((px, py, _, _)) = self.press else {
            return;
        };
        if !self.open || py < 82 {
            return;
        }
        let py = py + self.scroll;
        if self.tracking.is_none() {
            self.tracking = self.switch_at(px, py).map(|which| SwitchPress {
                which,
                origin: self.knobs[which as usize].position,
                dragged: false,
            });
        }
        if let Some(track) = &mut self.tracking {
            let dx = x - px;
            track.dragged |= dx.abs() >= 3;
            if track.dragged {
                self.knobs[track.which as usize]
                    .preview(track.origin + dx as f32 / track.which.travel());
            }
        } else if let Some(i) = self.stage_at(py).filter(|_| (108..188).contains(&px)) {
            if self.s.max == 0 || !self.s.can_edit(i) {
                return;
            }
            self.draft = Some((i, self.s.slider(i, (x - 117) as f32 / 62.)));
            self.input = None;
        } else if !self.liquid && (102..264).contains(&px) {
            let t = ((x - 108) as f32 / 150.).clamp(0., 1.);
            match py - self.base() {
                38..=62 => self.tint = (t * 85.).round() / 100.,
                63..=88 => self.blur = (t * 800.).round() / 100.,
                _ => (),
            }
        }
        self.dirty = true;
    }
    pub fn release(&mut self, x: i32, y: i32) {
        if self.tracking.is_some() {
            self.slide(x);
        }
        let Some((px, py, _, _)) = self.press.take() else {
            return;
        };
        self.dirty = true;
        let b = self.base();
        if let Some(track) = self.tracking.take() {
            if !track.dragged && self.switch_at(x, y + self.scroll) != Some(track.which) {
                return;
            }
            let on = |current: bool| {
                if track.dragged {
                    self.knobs[track.which as usize].position >= 0.5
                } else {
                    !current
                }
            };
            match track.which {
                Switch::Material => self.liquid = on(self.liquid),
                Switch::Freeze => self.freeze = on(self.freeze),
                Switch::Startup => {
                    let next = on(self.start);
                    if next != self.start {
                        if autorun(next) {
                            self.start = next;
                        } else {
                            self.note = "启动项设置失败".into();
                        }
                    }
                }
            }
            return;
        }
        let drag = (px - x).abs() > 4;
        if (py - y).abs() > 20 {
            return;
        }
        if py < 66 {
            return;
        }
        if py < 82 {
            if !(0..self.w).contains(&x) || !(66..82).contains(&y) {
                return;
            }
            self.grip_click = 0.;
            if !self.s.connected() {
                self.send(Action::Connect);
                return;
            }
            if !self.open && self.h == 91 {
                self.scroll = 0;
            }
            self.open = !self.open;
            return;
        }
        if !self.open {
            return;
        }
        let py = py + self.scroll;
        if !drag {
            let rate = self.rate_boxes().position(|(left, top, width)| {
                (left..left + width).contains(&px) && (top..top + 26).contains(&py)
            });
            if let Some(i) = rate {
                self.send(Action::Rate(self.s.rates[i]));
                return;
            }
        }
        if let Some(i) = self.stage_at(py) {
            if !self.s.stages.is_empty() && (30..98).contains(&px) {
                self.send(Action::Select(i));
                return;
            }
            if !self.s.can_edit(i) {
                self.note = "此项仅支持读取".into();
                return;
            }
            if (198..260).contains(&px) {
                self.input = Some((i, String::new()))
            } else if (268..314).contains(&px) {
                self.apply(i)
            }
        } else {
            match py - b {
                137..=164 if (30..314).contains(&px) && !drag && !self.liquid => {
                    self.tint = 0.42;
                    self.blur = 4.;
                }
                307..=334 if (30..314).contains(&px) && !drag => {
                    if self.s.connected() {
                        self.send(Action::Disconnect)
                    } else {
                        self.send(Action::Connect)
                    }
                }
                _ => (),
            }
        }
    }
    pub fn apply(&mut self, i: usize) {
        if self.waiting() {
            return;
        }
        if self.s.stages.is_empty() && (self.s.vid == 0x1532 || self.s.controls.is_some()) {
            if let Some((_, v)) = self.draft {
                if self.input.is_none() {
                    self.send(Action::Dpi(v, v));
                    return;
                }
            }
            if let Some((_, v)) = &self.input {
                let n = v.parse().unwrap_or(0);
                let (min, max) = self.s.dpi_range(0);
                if n < min || n > max {
                    self.note = "DPI 超出范围".into();
                    return;
                }
                self.input = None;
                self.send(Action::Dpi(n, n))
            }
            return;
        }
        let Some(&current) = self.s.stages.get(i) else {
            return;
        };
        let n = if let Some((_, v)) = self.input.as_ref().filter(|(j, _)| *j == i) {
            v.parse().unwrap_or(0)
        } else {
            self.draft
                .filter(|(j, _)| *j == i)
                .map(|(_, v)| v)
                .unwrap_or(current)
        };
        let (min, max) = self.s.dpi_range(i);
        if n < min || n > max {
            self.note = "DPI 超出范围".into();
            return;
        }
        self.input = None;
        self.draft = None;
        if self.s.current_only() {
            if self.s.can_edit(i) {
                self.send(Action::Dpi(n, n))
            }
        } else {
            self.send(Action::Set(i, n))
        }
    }
}
#[derive(Hash, Eq, PartialEq)]
struct LabelKey {
    text: String,
    style: u8,
    width: i32,
    align: u32,
}
struct Ink {
    alpha: Vec<u8>,
    shadow: Vec<u8>,
}
thread_local! {static LABELS:std::cell::RefCell<std::collections::HashMap<LabelKey,Ink>>=Default::default();}
struct Canvas<'a> {
    buf: &'a mut Surface,
    cursor: (i32, i32),
    font: HFONT,
    small: HFONT,
    hint: HFONT,
    pct: HFONT,
    bold: HFONT,
}
impl Canvas<'_> {
    fn pill(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32, k: u32) {
        self.rect(x, y, w, h, h.min(w) as f32 / 2., color, k)
    }
    fn control(&mut self, x: i32, y: i32, w: i32, h: i32, on: bool) {
        if on {
            self.rect(x, y, w, h, 8., 0xdce6f8, 256)
        } else {
            self.rect(x, y, w, h, 8., 0xe8edf7, 49);
            self.rect(
                x + 1,
                y + 1,
                w - 2,
                h - 2,
                7.,
                if x != 198
                    && self.cursor.1 >= 82
                    && (x..x + w).contains(&self.cursor.0)
                    && (y..y + h).contains(&self.cursor.1)
                {
                    0x3b414c
                } else {
                    0x21242b
                },
                215,
            )
        }
    }
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, r: f32, color: u32, k: u32) {
        let stride = self.buf.w;
        let bottom = self.buf.h.min(y + h);
        let data = self.buf.pixels();
        for row in y.max(0)..bottom {
            for col in x.max(0)..(x + w).min(stride) {
                let a = ((col - x) as f32 + 0.5 - w as f32 / 2.).abs() - w as f32 / 2. + r;
                let b = ((row - y) as f32 + 0.5 - h as f32 / 2.).abs() - h as f32 / 2. + r;
                let f = (r + 0.5 - (a.max(0.).powi(2) + b.max(0.).powi(2)).sqrt()).clamp(0., 1.);
                let v = &mut data[(row * stride + col) as usize];
                *v = mix(*v, color, (k as f32 * f) as u32)
            }
        }
    }
    fn bolt(&mut self, x: i32, percent: u8) {
        // Chromium alpha coverage from 0.2.29 .battery-bolt at 1x. Tabular
        // numerals place each digit count at a different subpixel offset.
        const COVERAGE: [[u8; 70]; 3] = [
            [
                0, 0, 0, 74, 12, 0, 0, 0, 0, 28, 239, 0, 0, 0, 0, 0, 201, 246, 0, 0, 0, 0, 134,
                255, 247, 128, 128, 97, 67, 255, 255, 255, 255, 255, 55, 169, 192, 201, 255, 255,
                130, 0, 0, 0, 56, 255, 206, 0, 0, 0, 0, 90, 244, 33, 0, 0, 0, 0, 124, 96, 0, 0, 0,
                0, 0, 85, 0, 0, 0, 0,
            ],
            [
                0, 0, 0, 17, 72, 0, 0, 0, 0, 0, 180, 84, 0, 0, 0, 0, 102, 255, 74, 0, 0, 0, 41,
                255, 255, 161, 128, 128, 0, 211, 255, 255, 255, 255, 162, 90, 192, 192, 244, 255,
                221, 11, 0, 0, 0, 228, 255, 49, 0, 0, 0, 8, 255, 116, 0, 0, 0, 0, 40, 187, 0, 0, 0,
                0, 0, 56, 20, 0, 0, 0,
            ],
            [
                0, 0, 0, 84, 0, 0, 0, 0, 0, 83, 170, 0, 0, 0, 0, 29, 242, 158, 0, 0, 0, 0, 195,
                255, 203, 128, 128, 53, 121, 255, 255, 255, 255, 217, 8, 186, 192, 223, 255, 255,
                48, 0, 0, 0, 144, 255, 116, 0, 0, 0, 0, 178, 193, 0, 0, 0, 0, 0, 197, 24, 0, 0, 0,
                0, 0, 67, 0, 0, 0, 0,
            ],
        ];
        let (index, offset) = match percent {
            0..=9 => (0, 23),
            10..=99 => (1, 31),
            _ => (2, 40),
        };
        let stride = self.buf.w;
        let data = self.buf.pixels();
        for (i, &v) in COVERAGE[index].iter().enumerate() {
            let pos = ((46 + i as i32 / 7) * stride + x + offset + i as i32 % 7) as usize;
            data[pos] = mix(data[pos], 0xd1e0ff, v as u32 + u32::from(v >= 128));
        }
    }
    // Blend the whole overlay, including the label, only while it fades in or out.
    fn overlay(&mut self, x: i32, y: i32, w: i32, opacity: f32, draw: impl FnOnce(&mut Self)) {
        if opacity <= 0. {
            return;
        }
        if opacity >= 1. {
            draw(self);
            return;
        }
        let stride = self.buf.w as usize;
        let x = x as usize;
        let w = w as usize;
        let rows = y as usize..(y + 26) as usize;
        let pixels = self.buf.pixels();
        let mut before = Vec::with_capacity(w * 26);
        for row in rows.clone() {
            let first = row * stride + x;
            before.extend_from_slice(&pixels[first..first + w]);
        }
        draw(self);
        let pixels = self.buf.pixels();
        let alpha = (opacity * 256.) as u32;
        for (row, original) in rows.zip(before.chunks_exact(w)) {
            let first = row * stride + x;
            for (dst, &src) in pixels[first..first + w].iter_mut().zip(original) {
                *dst = mix(src, *dst, alpha);
            }
        }
    }
    fn text(&mut self, x: i32, y: i32, w: i32, t: &str, bold: bool, align: u32) {
        self.label(
            x,
            y,
            w,
            t,
            if bold { self.bold } else { self.font },
            0xf6f7f9,
            align,
        )
    }
    fn label(&mut self, x: i32, y: i32, w: i32, t: &str, font: HFONT, rgb: u32, align: u32) {
        if t.is_empty() || y + 26 <= 0 || y >= self.buf.h {
            return;
        }
        let style = if font == self.bold {
            1
        } else if font == self.pct {
            2
        } else if font == self.small {
            3
        } else if font == self.hint {
            4
        } else {
            0
        };
        let key = LabelKey {
            text: t.into(),
            style,
            width: w,
            align,
        };
        LABELS.with(|cache| {
            let mut map = cache.borrow_mut();
            if map.len() > 256 {
                map.clear()
            }
            let ink = map.entry(key).or_insert_with(|| unsafe {
                let mut layer = Surface::new(w * 3, 78).unwrap();
                layer.pixels().fill(0);
                let dc = layer.dc;
                let old = SelectObject(dc, font);
                SetTextColor(dc, 0xffffff);
                SetBkMode(dc, TRANSPARENT as i32);
                let mut r = RECT {
                    left: 0,
                    top: 0,
                    right: w * 3,
                    bottom: 78,
                };
                DrawTextW(
                    dc,
                    wide(t).as_ptr(),
                    -1,
                    &mut r,
                    DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX | DT_END_ELLIPSIS | align,
                );
                SelectObject(dc, old);
                let data = layer.pixels();
                let mut alpha = Vec::with_capacity((w * 26) as usize);
                for row in 0..26 {
                    for col in 0..w {
                        let mut coverage = 0;
                        for j in 0..3 {
                            let start = ((row * 3 + j) * w * 3 + col * 3) as usize;
                            for &v in &data[start..start + 3] {
                                coverage += v & 255;
                            }
                        }
                        alpha.push(((coverage as f32 / 2295.).powf(0.70) * 255.).round() as u8);
                    }
                }
                let mut shadow: Vec<_> = alpha.iter().map(|a| *a as u32).collect();
                blur(&mut shadow, w as usize, 26, 1.35);
                Ink {
                    alpha,
                    shadow: shadow.into_iter().map(|a| a as u8).collect(),
                }
            });
            let stride = self.buf.w;
            let end = (self.buf.h - y).min(26);
            let data = self.buf.pixels();
            for row in (-y).max(0)..end {
                for col in 0..w {
                    let k = (row * w + col) as usize;
                    let a = ink.alpha[k] as u32;
                    let shadow = if rgb == 0x202631 || row == 0 {
                        0
                    } else {
                        (ink.shadow[k - w as usize] as u32 * 5 / 4).min(165)
                    };
                    if shadow + a == 0 {
                        continue;
                    }
                    let pixel = &mut data[((y + row) * stride + x + col) as usize];
                    *pixel = mix(mix(*pixel, 0, shadow), rgb, a);
                }
            }
        })
    }
}
// CSS timing functions specify time on the x axis, not the curve parameter.
fn bezier(x: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    if x <= 0. || x >= 1. {
        return x.clamp(0., 1.);
    }
    let sample = |t: f32, a, b| {
        let u = 1. - t;
        3. * u * t * (a * u + b * t) + t * t * t
    };
    let (mut lo, mut hi) = (0., 1.);
    for _ in 0..16 {
        let t = (lo + hi) * 0.5;
        if sample(t, x1, x2) < x {
            lo = t
        } else {
            hi = t
        }
    }
    sample(lo, y1, y2)
}
pub unsafe fn draw(
    p: &Panel,
    buf: &mut Surface,
    source: impl std::ops::Deref<Target = Frame>,
    bar: &mut BatteryBar,
) {
    let f = &*source;
    let (w, h) = (p.w, p.h);
    let m = p.material();
    let t = if p.open { p.progress } else { 1. - p.progress };
    let smooth = |x: f32| {
        let v = x.clamp(0., 1.);
        v * v * (3. - 2. * v)
    };
    let launch = if p.open { 0.35 } else { 0.3 };
    let u = ((t - launch) / (1. - launch)).clamp(0., 1.);
    let pulse = (std::f32::consts::TAU * u).sin()
        * (-2.2 * u).exp()
        * smooth(u / 0.12)
        * (1. - smooth((u - 0.84) / 0.16))
        / 0.612;
    let r = if p.open {
        40. - 5. * smooth(t / 0.62) - 8. * pulse
    } else {
        35. + 5. * smooth(t / 0.56) + 4.5 * pulse
    };
    let gpu = crate::gpu::render(p, f, r, m, &mut buf.pixels()[..(w * h) as usize]);
    // Release the capture lock before drawing controls or calling the compositor.
    let fallback = if gpu {
        drop(source);
        None
    } else {
        Some(source)
    };
    let mask = if gpu {
        buf.pixels()[..(w * h) as usize]
            .iter()
            .map(|v| (v >> 24) as u8)
            .collect::<Vec<_>>()
    } else {
        Vec::new()
    };
    if let Some(f) = fallback.as_deref() {
        paint(
            &mut buf.pixels()[..(w * h) as usize],
            w,
            h,
            p.x,
            p.y,
            f,
            m,
            p.tint,
            p.blur,
            r,
        );
    }
    let font = |size, weight, face: &str| {
        CreateFontW(
            size * 3,
            0,
            0,
            0,
            weight,
            0,
            0,
            0,
            1,
            0,
            0,
            4,
            0,
            wide(face).as_ptr(),
        )
    };
    let mut c = Canvas {
        cursor: p.cursor,
        buf,
        font: font(-12, 550, "Segoe UI Variable Text"),
        small: font(-11, 650, "Segoe UI Variable Text"),
        hint: font(-11, 400, "Microsoft YaHei UI"),
        pct: font(-15, 650, "Segoe UI Variable Text"),
        bold: font(-17, 650, "Segoe UI Variable Text"),
    };
    let s = &p.s;
    let connected = s.connected();
    let pad = p.pad();
    let header = p.header(pad);
    let x = 30 + pad;
    c.pill(x - 14, 15, 11, 11, 0x91d6b3, if connected { 54 } else { 0 });
    c.pill(
        x - 12,
        17,
        7,
        7,
        if connected { 0x91d6b3 } else { 0x989faa },
        256,
    );
    let brand = s.brand();
    c.label(x, 7, 266 - 2 * pad, &header.title, c.bold, 0xf6f7f9, 0);
    let close = 304 - pad;
    c.overlay(
        close,
        6,
        22,
        bezier(p.close_alpha, 0.25, 0.1, 0.25, 1.),
        |c| {
            c.pill(close, 9, 22, 22, 0x854048, 255);
            c.text(close, 6, 22, "×", true, 1);
        },
    );
    let battery = header
        .level
        .map(|v| format!("{}%", v))
        .unwrap_or("—".to_owned());
    c.label(
        x,
        if connected { 38 } else { 35 },
        48,
        &battery,
        if connected { c.pct } else { c.font },
        0xf6f7f9,
        0,
    );
    if connected && s.charging {
        if let Some(percent) = header.level {
            c.bolt(x, percent);
        }
    }
    let (bx, by, bw) = header.bar;
    c.pill(bx, by, bw, 11, 0xe8edf7, 49);
    c.pill(bx + 1, by + 1, bw - 2, 9, 0x101216, 212);
    if !header.hint.is_empty() {
        c.label(259 - pad, by - 8, 56, header.hint, c.hint, 0xc4c9d1, 2)
    }
    if let Some(level) = header.level {
        bar.capture(c.buf, bx, bw, level);
    }
    let hover = bezier(p.grip_hover, 0.22, 1., 0.36, 1.);
    let grip = ((36. + 22. * smooth(p.progress) + 28. * hover * (1. - p.progress)) * p.grip_scale())
        .round() as i32;
    let grip_y = p.nav_top() + 5;
    c.pill(172 - grip / 2, grip_y + 1, grip, 4, 0, 60);
    c.pill(
        172 - grip / 2,
        grip_y,
        grip,
        3,
        mix(
            mix(0xa8b1be, 0xb8c0cc, (p.progress * 256.) as u32),
            0xe0e6ef,
            (256. * smooth(2. * p.grip_hover)) as u32,
        ),
        256,
    );
    if h > 91 && connected {
        let fade = 1. - bezier(p.body_phase, 0.16, 1., 0.30, 1.);
        let scroll = p.scroll + (6. * fade).round() as i32;
        let first = if fade > 0.0001 { 82 } else { (h - 64).max(82) };
        let background = c.buf.pixels()[(first * w) as usize..(h * w) as usize].to_vec();
        let head = c.buf.pixels()[..(82 * w) as usize].to_vec();
        let section = |c: &mut Canvas, y: i32, title: &str, size: i32| {
            c.label(30, y - 5, 284, title, c.small, 0xf6f7f9, 0);
            if gpu {
                return;
            }
            let top = (y + 22).max(82);
            let end = (y + 22 + size).min(h);
            if end <= top {
                return;
            }
            let Some(f) = fallback.as_deref() else { return };
            // Nested surfaces sample the original desktop, independently of the wall lens.
            let pixels = c.buf.pixels();
            let mut back = Vec::new();
            if m > 0. {
                back.reserve(((end - top + 8) * w) as usize);
                for j in top - 4..end + 4 {
                    for i in 0..w {
                        back.push(f.get(p.x + i, p.y + j));
                    }
                }
                blur(&mut back, w as usize, (end - top + 8) as usize, 1.30);
            }
            let amount = (m * 256.) as u32;
            let density = (0.11 * m + (1. - m) * (p.tint * 1.72).min(1.)) * 256.;
            for row in top..end {
                let dy = (row - y - 22) as f32 + 0.5 - size as f32 / 2.;
                let ay = (dy.abs() - size as f32 / 2. + 14.).max(0.);
                for col in 18..326 {
                    let dx = col as f32 + 0.5 - 172.;
                    let ax = (dx.abs() - 140.).max(0.);
                    let dist = (ax * ax + ay * ay).sqrt();
                    let depth = 14. - dist;
                    if depth <= 0. {
                        continue;
                    }
                    let i = (row * w + col) as usize;
                    let mut color = pixels[i];
                    if m > 0. {
                        color = mix(
                            color,
                            scaled(back[((row - top + 4) * w + col) as usize], 1.45),
                            amount,
                        )
                    }
                    color = mix(color, 0x17181c, density as u32);
                    if depth < 3.2 {
                        let normal = (-0.22 * ax * dx.signum() - 0.94 * ay * dy.signum()) / dist;
                        let t = (depth / (2.5 + 0.7 * m)).min(1.);
                        let rim = 1. - t * t * (3. - 2. * t);
                        let lighting = (0.085 + 0.135 * normal.max(0.)) * (1. - 0.13 * m)
                            - 0.018 * (-normal).max(0.);
                        let v = (rim * lighting * 255.) as u32;
                        color = ((color >> 16) + v).min(255) << 16
                            | (((color >> 8) & 255) + v).min(255) << 8
                            | ((color & 255) + v).min(255);
                    }
                    pixels[i] = mix(pixels[i], color, ((depth / 1.2).min(1.) * 256.) as u32)
                }
            }
        };
        section(&mut c, 86 - scroll, "设备", p.device_height());
        let hardware_id = format!("{:04X}:{:04X}", s.vid, s.pid);
        for (i, (k, v)) in [
            ("品牌", brand),
            ("型号", s.model.as_str()),
            ("连接", s.link()),
            ("通道", "HID"),
            ("VID:PID", hardware_id.as_str()),
            (
                if s.vid == 0x04d9 && s.pid == 0xa09f {
                    "配置编号"
                } else {
                    "固件"
                },
                s.firmware.as_str(),
            ),
        ]
        .into_iter()
        .chain(s.unit_id().map(|id| ("序列号", id)))
        .enumerate()
        {
            let y = 119 + 24 * i as i32 - scroll;
            if i != 0 {
                c.rect(30, y, 284, 1, 0., 0xebf0f9, 31)
            }
            c.label(30, y - 1, 70, k, c.font, 0xc4c9d1, 0);
            c.text(
                100,
                y - 1,
                214,
                if v.is_empty() { "—" } else { v },
                false,
                2,
            )
        }
        if p.rows() > 0 {
            let title = if s.assumed() {
                "灵敏度 · 参考值"
            } else {
                "灵敏度"
            };
            section(&mut c, p.sensitivity() - scroll, title, 14 + 36 * p.rows());
            for i in 0..p.rows() as usize {
                let y = p.sensitivity() + 33 + i as i32 * 36 - scroll;
                let active = s.active == i;
                let n = p.preview_dpi(i);
                c.control(30, y + 4, 68, 21, active);
                if active {
                    c.pill(37, y + 11, 6, 6, 0x435e87, 256)
                }
                let label = if active && s.controls.as_ref().is_some_and(|c| c.separate_current_row)
                {
                    "当前".to_owned()
                } else {
                    format!("档位 {}", i + 1)
                };
                c.label(
                    47,
                    y + 1,
                    48,
                    &label,
                    c.small,
                    if active { 0x202631 } else { 0xf6f7f9 },
                    0,
                );
                let (min, max) = s.dpi_range(i);
                let t = (n.saturating_sub(min) as f32 / max.saturating_sub(min).max(1) as f32)
                    .clamp(0., 1.);
                c.pill(109, y + 10, 78, 8, 0x888888, 256);
                c.pill(110, y + 11, 76, 6, 0x3b3b3b, 256);
                c.pill(109, y + 10, (8. + 62. * t) as i32, 8, 0xdce6f8, 256);
                c.pill(109 + (62. * t) as i32, y + 6, 16, 16, 0xdce6f8, 256);
                let text = p
                    .input
                    .as_ref()
                    .filter(|(j, _)| *j == i)
                    .map(|(_, v)| format!("{v}|"))
                    .unwrap_or(n.to_string());
                c.control(198, y + 1, 62, 26, false);
                c.text(205, y + 1, 52, &text, false, 0);
                c.control(268, y, 46, 28, false);
                c.text(
                    268,
                    y + 1,
                    46,
                    if s.can_edit(i) { "应用" } else { "只读" },
                    false,
                    1,
                );
            }
        }
        let perf = p.performance() - scroll;
        if !s.rates.is_empty() {
            let title = if s.assumed() {
                "性能 · 参考值"
            } else {
                "性能"
            };
            section(&mut c, perf, title, p.rate_height());
            c.text(30, perf + 29, 284, "轮询率", false, 0);
            for (i, (x, y, width)) in p.rate_boxes().enumerate() {
                let active = s.rates[i] == s.hz;
                c.control(x, y - scroll, width, 26, active);
                c.label(
                    x,
                    y - scroll,
                    width,
                    &format!("{} Hz", s.rates[i]),
                    c.font,
                    if active { 0x202631 } else { 0xf6f7f9 },
                    1,
                );
            }
        }
        let b = p.base() - scroll;
        section(&mut c, b, "外观", 154);
        if !p.note.is_empty() {
            c.label(82, b - 5, 232, &p.note, c.font, 0xf2bd76, 2)
        }
        for (i, label, value, t) in [
            (
                0,
                "浓度",
                format!("{:.0}%", p.tint * 100. * (1. - m)),
                p.tint / 0.85,
            ),
            (1, "模糊", format!("{:.2}", p.blur * (1. - m)), p.blur / 8.),
        ] {
            let y = b + 50 + 26 * i;
            let dim = mix(0xc4c9d1, 0x676971, (m * 256.) as u32);
            c.label(30, y - 13, 62, label, c.font, dim, 0);
            c.label(269, y - 13, 45, &value, c.font, dim, 2);
            c.pill(102, y - 2, 162, 4, 0xdce6f8, (80. - 53. * m) as u32);
            c.pill(
                102 + (150. * t.clamp(0., 1.) * (1. - m)) as i32,
                y - 6,
                12,
                12,
                mix(0xdce6f8, 0x646971, (m * 256.) as u32),
                256,
            );
        }
        c.label(30, b + 97, 96, "材质", c.font, 0xc4c9d1, 0);
        c.pill(164, b + 95, 150, 30, 0xe8edf7, 49);
        c.pill(165, b + 96, 148, 28, 0x181d26, 160);
        let sx = 167 + (72. * m).round() as i32;
        let amount = (256. * m) as u32;
        let pixels = c.buf.pixels();
        for j in 0..24 {
            if !(0..h).contains(&(b + 98 + j as i32)) {
                continue;
            }
            let k = j * 256 / 23;
            let tint = mix(
                mix(0x69717c, 0x4d5460, k),
                mix(0x9cdaff, 0x4da7eb, k),
                amount,
            );
            let opacity = (256. - m * (159. + 25. * j as f32 / 23.)) as u32;
            for i in 0..72 {
                let dx = ((i as f32 - 35.5).abs() - 24.).max(0.);
                let d = 12.5 - dx.hypot(j as f32 - 11.5);
                if d <= 0. {
                    continue;
                }
                let dst = &mut pixels[((b + 98 + j as i32) * w + sx + i) as usize];
                let fill = mix(*dst, tint, opacity);
                let edge = mix(*dst, mix(0x818996, 0xb9e4ff, amount), 256 - amount / 4);
                *dst = mix(
                    *dst,
                    mix(edge, fill, ((d - 1.).clamp(0., 1.) * 256.) as u32),
                    (d.min(1.) * 256.) as u32,
                );
            }
        }
        c.label(167, b + 97, 72, "亚克力", c.small, 0xf6f7f9, 1);
        c.label(239, b + 97, 72, "液态玻璃", c.small, 0xf6f7f9, 1);
        c.control(30, b + 137, 284, 28, false);
        c.text(30, b + 138, 284, "恢复默认", false, 1);
        section(&mut c, b + 190, "启动", 80);
        for (i, label) in [(0, "开机自启动"), (1, "全屏游戏时冻结")] {
            let y = b + 223 + 34 * i;
            let t = p.knobs[i as usize].position;
            c.pill(
                270,
                y,
                44,
                24,
                mix(0x50555e, 0xdce6f8, (t * 256.) as u32),
                256,
            );
            c.label(30, y - 1, 222, label, c.font, 0xc4c9d1, 0);
            c.pill(
                271,
                y + 1,
                42,
                22,
                mix(0x292d35, 0xdce6f8, (t * 256.) as u32),
                256,
            );
            c.pill(
                273 + (20. * t) as i32,
                y + 3,
                18,
                18,
                mix(0xa5adba, 0x394558, (t * 256.) as u32),
                256,
            );
        }
        c.control(30, b + 307, 284, 28, false);
        c.text(30, b + 308, 284, "断开", false, 1);
        let out = c.buf.pixels();
        for y in first..h {
            let k = ((1. - fade) * (1. - m * (1. - ((h - y) as f32 / 64.).min(1.))) * 256.).round()
                as u32;
            if k < 256 {
                for col in 0..w {
                    let i = (y * w + col) as usize;
                    out[i] = mix(background[i - (first * w) as usize], out[i], k);
                }
            }
        }
        out[..(82 * w) as usize].copy_from_slice(&head);
    }
    if let Some((center, top, height, text)) = p.tooltip() {
        let width = (text
            .chars()
            .map(|ch| if ch.is_ascii() { 7 } else { 11 })
            .sum::<i32>()
            + 20)
            .min(240);
        let x = (center - width / 2).clamp(8, w - width - 8);
        let below = top + height + 6;
        // In a collapsed panel a slightly smaller gap keeps the battery tip
        // below the bar instead of covering the end of the device name.
        let y = if below + 26 <= h - 2 { below } else { top - 32 }.clamp(4, h - 30);
        let opacity = bezier(p.tip_time.unwrap_or(0.) / 0.14, 0.22, 1., 0.36, 1.);
        c.overlay(x, y, width, opacity, |c| {
            c.rect(x, y, width, 26, 8., 0xe8edf7, 55);
            c.rect(x + 1, y + 1, width - 2, 24, 7., 0x21242b, 248);
            c.label(x + 8, y, width - 16, &text, c.hint, 0xf6f7f9, 1);
        });
    }
    DeleteObject(c.small);
    DeleteObject(c.hint);
    DeleteObject(c.pct);
    DeleteObject(c.font);
    DeleteObject(c.bold);
    let data = c.buf.pixels();
    if gpu {
        for (v, a) in data.iter_mut().zip(mask) {
            let rgb = *v & 0xffffff;
            *v = if a == 255 {
                rgb | 0xff000000
            } else {
                mix(0, rgb, a as u32) | ((a as u32) << 24)
            };
        }
    } else {
        for j in 0..h {
            for i in 0..w {
                let a = ((i as f32 + 0.5 - w as f32 / 2.).abs() - w as f32 / 2. + r).max(0.);
                let b = ((j as f32 + 0.5 - h as f32 / 2.).abs() - h as f32 / 2. + r).max(0.);
                let d = r + 0.5 - (a * a + b * b).sqrt();
                let v = &mut data[(j * w + i) as usize];
                let alpha = (255. * d.clamp(0., 1.)) as u32;
                let rgb = if d < 1.5 {
                    mix(*v, 0xffffff, 70)
                } else {
                    *v & 0xffffff
                };
                *v = if alpha == 255 {
                    rgb | 0xff000000
                } else {
                    mix(0, rgb, alpha) | (alpha << 24)
                };
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn area() -> RECT {
        RECT {
            left: -1920,
            top: 0,
            right: 0,
            bottom: 1080,
        }
    }
    #[test]
    fn failed_connections_never_replace_the_device_title() {
        let (tx, rx) = std::sync::mpsc::channel();
        let mut p = Panel::new(tx, area());
        assert_eq!(p.header(2).title, "未连接");
        assert_eq!(p.header(2).hint, "连接中…");
        for error in [
            "鼠标未响应，请移动鼠标或检查电源",
            "未发现兼容设备",
            "HID error 0x04",
        ] {
            p.receive(Status::default(), error.into(), true);
            let header = p.header(2);
            assert_eq!(header.title, "未连接");
            assert_eq!(header.hint, "点下方连接");
            assert_eq!(header.level, None);
            assert_eq!(p.note, error);
            assert!(!p.open);
            p.press = Some((172, 74, 0, 0));
            p.release(172, 74);
            assert!(matches!(rx.try_recv(), Ok(Action::Connect)));
        }
        p.receive(
            Status {
                pid: 193,
                vid: 0x1532,
                model: "Razer Viper V3 Pro".into(),
                ..Status::default()
            },
            String::new(),
            true,
        );
        assert!(p.open);
        assert_eq!(p.header(0).title, "Razer Viper V3 Pro");
        assert_eq!(p.header(0).hint, "无电量数据");
        p.s.battery = Some(0);
        assert_eq!(p.header(0).level, Some(0));
        assert_eq!(p.header(0).hint, "");
        p.s.battery_offline = true;
        assert_eq!(p.header(0).level, None);
        assert_eq!(p.header(0).hint, "无电量数据");
    }
    #[test]
    fn disconnect_drops_state_and_blocks_duplicate() {
        let (tx, rx) = std::sync::mpsc::channel();
        let mut p = Panel::new(tx, area());
        p.pending = Pending::Idle;
        p.s.pid = 193;
        p.s.battery = Some(88);
        p.open = true;
        let stale = p.s.clone();
        p.send(Action::Disconnect);
        p.send(Action::Connect);
        p.receive(stale, String::new(), false);
        assert!(!p.open);
        assert_eq!(p.header(2).title, "未连接");
        assert_eq!(p.header(2).hint, "点下方连接");
        assert_eq!(p.s.pid, 0);
        assert!(p.s.battery.is_none());
        assert!(matches!(rx.try_recv(), Ok(Action::Disconnect)));
        assert!(rx.try_recv().is_err());
        p.receive(Status::default(), "未连接".into(), true);
        assert_eq!(p.header(2).hint, "点下方连接");
        assert!(!p.waiting());
    }
    #[test]
    fn startup_connects_collapsed_and_leaves_a_header_drag_alone() {
        let (tx, _) = std::sync::mpsc::channel();
        let mut p = Panel::new(tx, area());
        p.press = Some((105, 20, 0, 0));
        let status = Status {
            pid: 193,
            vid: 0x1532,
            model: "Viper V3 Pro".into(),
            battery: Some(68),
            ..Status::default()
        };
        assert!(!p.receive(status, String::new(), true));
        assert!(p.press.is_some());
        assert!(!p.open);
        assert_eq!(p.header(2).title, "Razer Viper V3 Pro");
        p.open = true;
        p.press = Some((110, 332, 0, 0));
        assert!(p.receive(Status::default(), "设备已移除".into(), false));
        assert!(p.press.is_none());
        assert!(!p.open);
        assert_eq!(p.header(2).title, "未连接");
    }
    #[test]
    fn navigation_tips_dismiss_on_press_and_quick_clicks_rebound() {
        let (tx, rx) = std::sync::mpsc::channel();
        let mut p = Panel::new(tx, area());
        p.receive(Status::default(), "未发现兼容设备".into(), true);
        p.pointer(172, 74);
        p.animate(0.2, area());
        assert_eq!(p.tooltip().unwrap().3, "连接鼠标");
        p.press_at(172, 74);
        p.release(172, 74);
        assert!(matches!(rx.try_recv(), Ok(Action::Connect)));
        assert!(p.tooltip().is_none());
        assert!(p.grip_scale() < 1.);
        p.animate(0.18, area());
        assert!(p.grip_scale() > 1.);
        p.animate(0.12, area());
        assert_eq!(p.grip_scale(), 1.);
        p.receive(
            Status {
                pid: 193,
                vid: 0x1532,
                battery: Some(75),
                ..Status::default()
            },
            String::new(),
            true,
        );
        p.pointer(120, 50);
        p.animate(0.3, area());
        assert_eq!(p.tooltip().unwrap().3, "放电中");
        p.s.charging = true;
        assert_eq!(p.tooltip().unwrap().3, "充电中");
        p.pointer(172, 74);
        p.animate(0.14, area());
        assert_eq!(p.tooltip().unwrap().3, "收起设置");
        p.pointer(-1, -1);
        assert!(p.tooltip().is_none());
    }
    #[test]
    fn expand_and_reverse() {
        let (tx, _) = std::sync::mpsc::channel();
        let mut p = Panel::new(tx, area());
        p.x = -2;
        p.y = 1000;
        p.open = true;
        p.animate(0.15, area());
        assert!(p.h > 91 && p.y + p.h <= 1080 && p.x + p.w <= 0);
        p.open = false;
        p.animate(0.19, area());
        assert_eq!(p.h, 91);
    }
    #[test]
    fn reverse_without_jump() {
        let (tx, _) = std::sync::mpsc::channel();
        let mut p = Panel::new(tx, area());
        p.open = true;
        p.animate(0.15, area());
        let h = p.h;
        p.open = false;
        p.animate(0., area());
        assert_eq!(p.h, h);
        assert!(!p.close_hit(339, 15));
        assert!(p.close_hit(315, 15));
    }
    #[test]
    fn immediate_settings_and_reveal() {
        let (tx, rx) = std::sync::mpsc::channel();
        let mut p = Panel::new(tx, area());
        p.pending = Pending::Idle;
        p.s.stages = vec![400, 800];
        p.send(Action::Select(1));
        assert_eq!((p.s.active, p.s.dpi), (1, 800));
        assert!(matches!(rx.recv().unwrap(), Action::Select(1)));
        p.pending = Pending::Idle;
        p.send(Action::Rate(2000));
        assert_eq!(p.s.hz, 2000);
        assert_eq!(p.reveal(), 0.5);
        p.open = true;
        p.animate(0.09, area());
        assert!((p.reveal() + 0.4375).abs() < 0.001);
        p.animate(0.1, area());
        assert_eq!(p.reveal(), -0.5);
    }
    #[test]
    fn disabled_startup_is_not_enabled() {
        for state in [1, 3, 7] {
            assert!(disabled(&[state, 0, 0, 0]));
        }
        for state in [0, 2, 6] {
            assert!(!disabled(&[state, 0, 0, 0]));
        }
        assert!(!disabled(&[]));
    }
    #[test]
    fn material_drag() {
        let (tx, _) = std::sync::mpsc::channel();
        let mut p = Panel::new(tx, area());
        p.open = true;
        p.liquid = true;
        p.animate(1., area());
        let y = p.base() + 110;
        p.press = Some((275, y, 0, 0));
        p.slide(239);
        p.animate(0.01, area());
        assert_eq!(p.material(), 0.5);
        p.release(185, y);
        p.animate(0.3, area());
        assert!(!p.liquid);
        assert_eq!(p.material(), 0.);
    }
    #[test]
    fn switches_use_pointer_travel_and_cancel_without_changing_settings() {
        let (tx, _) = std::sync::mpsc::channel();
        let mut p = Panel::new(tx, area());
        p.open = true;
        p.freeze = false;
        p.liquid = false;
        p.animate(1., area());
        let y = p.base() + 269;
        p.press = Some((304, y, 0, 0));
        p.slide(304);
        p.slide(309);
        assert_eq!(p.knobs[Switch::Freeze as usize].position, 0.25);
        p.release(309, y);
        assert!(!p.freeze);
        p.animate(0.3, area());
        p.press = Some((275, y, 0, 0));
        p.slide(287);
        p.release(287, y + 29);
        assert!(p.freeze);
        let y = p.base() + 110;
        p.press = Some((169, y, 0, 0));
        p.slide(205);
        assert_eq!(p.material(), 0.5);
        p.cancel_press();
        p.animate(0.2, area());
        assert!(!p.liquid);
        assert_eq!(p.material(), 0.);
    }
    #[test]
    fn reset_keeps_the_material_and_click_transition_takes_200ms() {
        let (tx, _) = std::sync::mpsc::channel();
        let mut p = Panel::new(tx, area());
        p.open = true;
        p.liquid = false;
        p.animate(1., area());
        let y = p.base() + 150;
        p.tint = 0.77;
        p.blur = 1.5;
        p.press = Some((142, y, 0, 0));
        p.release(142, y);
        assert_eq!((p.liquid, p.tint, p.blur), (false, 0.42, 4.));
        let y = p.base() + 110;
        p.press = Some((295, y, 0, 0));
        p.slide(295);
        p.release(295, y);
        assert!(p.liquid);
        p.animate(0.1, area());
        assert!(p.material() > 0. && p.material() < 1.);
        p.animate(0.1, area());
        assert_eq!(p.material(), 1.);
    }
    #[test]
    fn invalid_dpi_is_not_sent() {
        let (tx, rx) = std::sync::mpsc::channel();
        let mut p = Panel::new(tx, area());
        p.pending = Pending::Idle;
        p.s.stages = vec![800];
        p.s.max = 35000;
        p.input = Some((0, "35001".into()));
        p.apply(0);
        assert!(rx.try_recv().is_err());
        p.input = Some((0, "900".into()));
        assert_eq!(p.preview_dpi(0), 900);
        assert_eq!(p.s.stages, [800]);
        assert!(rx.try_recv().is_err());
        p.apply(0);
        assert!(matches!(rx.try_recv(), Ok(Action::Set(0, 900))));
    }
}
