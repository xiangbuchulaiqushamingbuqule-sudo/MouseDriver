use crate::panel::Panel;
use mouse_driver::glass::Surface;
use std::time::{Duration, Instant};
use windows_sys::Win32::{Foundation::*, Graphics::Gdi::*, UI::WindowsAndMessaging::*};

type Region = (i32, i32, i32, i32);
const PAD: i32 = 160;
const EDGE: i32 = 48;

pub struct Motion {
    previous: Option<Region>,
    last: (i32, i32, Instant),
    lead: (i32, i32),
    resized: Option<Instant>,
    pub moved: bool,
    pub held: bool,
    pub until: Instant,
    pub host: Option<Host>,
    failed: bool,
    pub hosted_frames: u64,
}
impl Motion {
    pub fn new() -> Self {
        let now = Instant::now();
        Self {
            previous: None,
            last: (0, 0, now),
            lead: (0, 0),
            resized: None,
            moved: false,
            held: false,
            until: now,
            host: None,
            failed: false,
            hosted_frames: 0,
        }
    }
    pub fn begin(&mut self, p: &Panel) {
        self.last = (p.x, p.y, Instant::now());
        self.held = true;
        self.moved = false;
        self.failed = false;
        self.previous = None;
        self.lead = (0, 0);
    }
    pub fn end(&mut self) {
        self.held = false;
        self.moved = false;
        self.previous = None;
        self.host = None;
        self.until = Instant::now();
    }
    pub fn target(&mut self, p: &mut Panel, x: i32, y: i32) {
        if !self.moved && (x - p.x).abs().max((y - p.y).abs()) < 3 {
            return;
        }
        if (x, y) != (p.x, p.y) {
            self.moved = true;
            p.x = x;
            p.y = y;
            p.dirty = true;
        }
    }
    pub fn region(&mut self, p: &Panel, d: RECT, now: Instant, resizing: bool) -> Region {
        if resizing {
            self.resized = Some(now);
        }
        let (x, y, w, h) = (p.x, p.y, p.w, p.h);
        if !self.held {
            let ceiling = p.full().max(91);
            let high = self
                .resized
                .is_some_and(|t| now.duration_since(t) < Duration::from_millis(600));
            let height = if high { ceiling } else { ceiling.min(h + 300) };
            let l = d.left.max(x - 150);
            let t = d.top.max(y - 150);
            return (
                l,
                t,
                (w + 300).min(d.right - l).max(1),
                (height + 300).min(d.bottom - t).max(1),
            );
        }
        let (lx, ly, then) = self.last;
        if (x, y) != (lx, ly) {
            let dt = (now.saturating_duration_since(then).as_secs_f64() * 1000.).max(4.);
            let predict = |v: i32| ((v as f64 * 25. / dt + 0.5).floor() as i32).clamp(-112, 112);
            self.lead = (predict(x - lx), predict(y - ly));
            self.last = (x, y, now);
        }
        let axis = |v: i32, n: i32, a: i32, b: i32, lead: i32| {
            let shift = lead.clamp(-56, 56);
            let len = (n + 2 * PAD).min(b - a);
            (
                (v - PAD + shift).clamp(a, b - len),
                len,
                (v - EDGE + shift.min(0)).max(a),
                (v + n + EDGE + shift.max(0)).min(b),
            )
        };
        let (l, cw, left, right) = axis(x, w, d.left, d.right, self.lead.0);
        let (t, ch, top, bottom) = axis(y, h, d.top, d.bottom, self.lead.1);
        if let Some(old @ (a, b, c, e)) = self.previous {
            if c == cw
                && e == ch
                && a >= d.left
                && b >= d.top
                && a + c <= d.right
                && b + e <= d.bottom
                && a <= left
                && b <= top
                && a + c >= right
                && b + e >= bottom
            {
                return old;
            }
        }
        let r = (l, t, cw, ch);
        self.previous = Some(r);
        r
    }
    pub unsafe fn prepare(&mut self, p: &Panel, m: &MONITORINFO, live: bool) {
        if !self.held || !self.moved || !live || GetSystemMetrics(SM_CMONITORS) != 1 {
            self.host = None;
            return;
        }
        let left = m.rcMonitor.left - p.w - 8;
        let a = m.rcWork;
        let bounds = (left, a.top, a.right - left, a.bottom - a.top);
        if self.host.as_ref().is_some_and(|h| h.bounds != bounds) {
            self.host = None;
        }
        if self.host.is_none() && !self.failed {
            self.host = Host::new(bounds);
            self.failed = self.host.is_none();
        }
    }
    pub unsafe fn present(&mut self, hw: HWND, p: &Panel, buf: &mut Surface) -> bool {
        let panel = (p.x, p.y, p.w, p.h);
        if let Some(host) = self.host.as_mut() {
            if host.compose(panel, buf) && submit(hw, host.bounds, host.surface.dc) {
                self.hosted_frames += 1;
                return true;
            }
            self.failed = true;
            self.host = None;
        }
        submit(hw, panel, buf.dc)
    }
}
unsafe fn submit(hw: HWND, (x, y, cx, cy): Region, dc: HDC) -> bool {
    UpdateLayeredWindow(
        hw,
        std::ptr::null_mut(),
        &POINT { x, y },
        &SIZE { cx, cy },
        dc,
        &POINT { x: 0, y: 0 },
        0,
        &BLENDFUNCTION {
            BlendOp: 0,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: 1,
        },
        ULW_ALPHA,
    ) != 0
}
pub struct Host {
    bounds: Region,
    surface: Surface,
    old: Option<Region>,
}
impl Host {
    fn new(bounds: Region) -> Option<Self> {
        let mut surface = Surface::new(bounds.2, bounds.3)?;
        surface.pixels().fill(0);
        Some(Self {
            bounds,
            surface,
            old: None,
        })
    }
    // Clear and replace the entire premultiplied panel before one atomic submission.
    fn compose(&mut self, (x, y, w, h): Region, src: &mut Surface) -> bool {
        let (l, t, stride, height) = self.bounds;
        let (a, b) = (x - l, y - t);
        if a < 0 || b < 0 || a + w > stride || b + h > height || w != src.w || h > src.h {
            return false;
        }
        let pixels = self.surface.pixels();
        if let Some((ox, oy, ow, oh)) = self.old {
            for j in oy..oy + oh {
                let k = (j * stride + ox) as usize;
                pixels[k..k + ow as usize].fill(0);
            }
        }
        let data = src.pixels();
        for j in 0..h {
            let k = ((j + b) * stride + a) as usize;
            pixels[k..k + w as usize]
                .copy_from_slice(&data[(j * w) as usize..((j + 1) * w) as usize]);
        }
        self.old = Some((a, b, w, h));
        true
    }
}
#[test]
fn rapid_reversal_clears_old_pixels() {
    let mut host = Host::new((-352, 0, 2272, 1080)).unwrap();
    let mut src = Surface::new(344, 912).unwrap();
    src.pixels().fill(0xff123456);
    for (x, y, h) in [
        (0, 0, 91),
        (1576, 989, 91),
        (12, 14, 912),
        (18, 15, 91),
        (0, 0, 91),
    ] {
        assert!(host.compose((x, y, 344, h), &mut src));
        for (idx, pixel) in host.surface.pixels().iter().enumerate() {
            let i = (idx % 2272) as i32 - 352;
            let j = (idx / 2272) as i32;
            assert_eq!(
                *pixel,
                if (x..x + 344).contains(&i) && (y..y + h).contains(&j) {
                    0xff123456
                } else {
                    0
                }
            );
        }
    }
}

#[test]
fn predictive_patch_reuse_release_and_jitter() {
    let area = RECT {
        left: -1920,
        top: 0,
        right: 0,
        bottom: 1080,
    };
    let mut p = Panel::new(std::sync::mpsc::channel().0, area);
    p.x = -1400;
    p.y = 400;
    p.h = 91;
    let mut m = Motion::new();
    m.begin(&p);
    let start = m.last.2;
    let first = m.region(&p, area, start, false);
    assert_eq!(first, (-1560, 240, 664, 411));
    m.target(&mut p, -1398, 401);
    assert!(!m.moved);
    m.target(&mut p, -1390, 400);
    assert_eq!(
        m.region(&p, area, start + Duration::from_millis(10), false),
        first
    );
    m.target(&mut p, -1200, 400);
    assert_eq!(
        m.region(&p, area, start + Duration::from_millis(20), false)
            .0,
        -1304
    );
    m.end();
    assert_eq!(m.region(&p, area, start, false).0, -1350);
}
