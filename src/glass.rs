use std::{
    mem::zeroed,
    ptr::null_mut,
    sync::{
        atomic::{AtomicU32, Ordering},
        Arc, Mutex,
    },
    thread,
    time::{Duration, Instant},
};
use windows_sys::Win32::{Foundation::*, Graphics::Gdi::*, UI::WindowsAndMessaging::*};
#[link(name = "user32")]
extern "system" {
    fn PrintWindow(h: HWND, dc: HDC, flags: u32) -> i32;
}
pub struct Surface {
    pub dc: HDC,
    bmp: HBITMAP,
    old: HGDIOBJ,
    bits: *mut u32,
    pub w: i32,
    pub h: i32,
}
impl Surface {
    pub fn new(w: i32, h: i32) -> Option<Self> {
        unsafe {
            if w <= 0 || h <= 0 || w as i64 * h as i64 > 64000000 {
                return None;
            }
            let mut info: BITMAPINFO = zeroed();
            let header = &mut info.bmiHeader;
            header.biSize = size_of::<BITMAPINFOHEADER>() as u32;
            header.biWidth = w;
            header.biHeight = -h;
            header.biPlanes = 1;
            header.biBitCount = 32;
            let dc = CreateCompatibleDC(null_mut());
            if dc.is_null() {
                return None;
            }
            let mut bits = null_mut();
            let bmp = CreateDIBSection(dc, &info, 0, &mut bits, null_mut(), 0);
            if bmp.is_null() {
                DeleteDC(dc);
                return None;
            }
            let old = SelectObject(dc, bmp);
            Some(Self {
                dc,
                bmp,
                old,
                bits: bits.cast(),
                w,
                h,
            })
        }
    }
    pub fn pixels(&mut self) -> &mut [u32] {
        unsafe {
            GdiFlush();
            std::slice::from_raw_parts_mut(self.bits, (self.w * self.h) as usize)
        }
    }
}
impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            DeleteObject(self.bmp);
            DeleteDC(self.dc);
        }
    }
}
#[derive(Default)]
pub struct Frame {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub data: Vec<u32>,
    pub seq: u64,
    pub region: Option<(i32, i32, i32, i32)>,

    pub desktop: Option<(i32, i32, i32, i32)>,
}
impl Frame {
    // Include the source pixels used by the refraction/blur pass. Only the
    // real desktop boundary may clamp sampling, never an interior crop edge.
    pub fn covers(&self, x: i32, y: i32, w: i32, h: i32, pad: i32) -> bool {
        let Some((l, t, r, b)) = self.desktop else {
            return self.w == 0;
        };
        self.x <= (x - pad).max(l)
            && self.y <= (y - pad).max(t)
            && self.x + self.w >= (x + w + pad).min(r)
            && self.y + self.h >= (y + h + pad).min(b)
    }
    pub fn get(&self, x: i32, y: i32) -> u32 {
        if self.w == 0 {
            return 0x354153;
        }
        let i = (y - self.y).clamp(0, self.h - 1) * self.w + (x - self.x).clamp(0, self.w - 1);
        self.data[i as usize] & 0xffffff
    }
}
type Region = (i32, i32, i32, i32);
struct Published(Surface);
// Only the capture thread uses the DC. GdiFlush precedes publication;
// swapping the front/back buffers and reading their bits share one mutex.
unsafe impl Send for Published {}
#[derive(Default)]
pub struct Desktop {
    front: Option<Published>,
    origin: (i32, i32),
    bounds: Region,
    request: Region,
    monitor: Region,
    pub sequence: u64,
    last: u64,
    wall: Option<Published>,
    wall_bounds: Region,
}
impl Desktop {
    pub fn read(&mut self, f: &mut Frame, region: Region, monitor: RECT) {
        self.request = region;
        self.monitor = (monitor.left, monitor.top, monitor.right, monitor.bottom);
        if self.last == self.sequence && f.region == Some(region) && f.desktop == Some(self.monitor)
        {
            return;
        }
        let (x, y, w, h) = region;
        let (l, t) = self.origin;
        let full = self
            .front
            .as_ref()
            .is_some_and(|s| x >= l && y >= t && x + w <= l + s.0.w && y + h <= t + s.0.h);
        let (a, b, c, d) = self.bounds;
        if !full && self.front.is_some() && x >= a && y >= b && x + w <= c && y + h <= d {
            return;
        }
        let wallpaper = self
            .wall
            .as_mut()
            .filter(|_| self.wall_bounds == self.monitor);
        if !full && wallpaper.is_none() {
            return;
        }
        let mut changed = f.region != Some(region);
        let n = (w * h) as usize;
        if f.data.capacity() > n * 3 {
            f.data = vec![0; n];
            changed = true;
        } else {
            f.data.resize(n, 0);
        }
        let source = self.front.as_mut().map(|s| {
            let (w, h) = (s.0.w, s.0.h);
            (w, h, s.0.pixels())
        });
        let wall = wallpaper.map(|s| s.0.pixels());
        for (j, row) in f.data.chunks_exact_mut(w as usize).enumerate() {
            let yy = y + j as i32;
            if !full {
                if let Some(bg) = &wall {
                    let k = ((yy - monitor.top) * (monitor.right - monitor.left) + x - monitor.left)
                        as usize;
                    if let Some(s) = bg.get(k..k + w as usize) {
                        if s != row {
                            row.copy_from_slice(s);
                            changed = true;
                        }
                    }
                }
            }
            if let Some((sw, sh, pixels)) = &source {
                let left = x.max(l);
                let right = (x + w).min(l + sw);
                if yy >= t && yy < t + sh && right > left {
                    let k = ((yy - t) * sw + left - l) as usize;
                    let dst = &mut row[(left - x) as usize..(right - x) as usize];
                    let src = &pixels[k..k + dst.len()];
                    if src != dst {
                        dst.copy_from_slice(src);
                        changed = true;
                    }
                }
            }
        }
        f.region = Some(region);
        f.desktop = Some(self.monitor);
        (f.x, f.y, f.w, f.h) = region;
        self.last = self.sequence;
        f.seq += changed as u64;
    }
}
unsafe fn shell_for(area: Region) -> (HWND, Region) {
    let valid = |h: HWND| {
        let mut r: RECT = zeroed();
        let mut affinity = 0;
        if h.is_null()
            || IsWindowVisible(h) == 0
            || GetWindow(h, GW_CHILD).is_null()
            || (GetWindowDisplayAffinity(h, &mut affinity) != 0 && affinity != 0)
            || GetWindowRect(h, &mut r) == 0
        {
            return None;
        }
        (r.right > area.0
            && r.bottom > area.1
            && r.left < area.0 + area.2
            && r.top < area.1 + area.3)
            .then_some((h, (r.left, r.top, r.right, r.bottom)))
    };
    if let Some(v) = valid(GetShellWindow()) {
        return v;
    }
    let mut h = GetTopWindow(null_mut());
    for _ in 0..1024 {
        if h.is_null() {
            break;
        }
        let mut name = [0u16; 128];
        let n = GetClassNameW(h, name.as_mut_ptr(), 128);
        if matches!(
            String::from_utf16_lossy(&name[..n as usize]).as_str(),
            "WorkerW" | "Progman"
        ) {
            if let Some(v) = valid(h) {
                return v;
            }
        }
        h = GetWindow(h, GW_HWNDNEXT);
    }
    (null_mut(), (0, 0, 0, 0))
}
#[derive(Default)]
struct External {
    last: Option<(usize, Region)>,
    until: Option<Instant>,
}
impl External {
    unsafe fn moving(&mut self) -> bool {
        let h = GetForegroundWindow();
        let mut pid = 0;
        GetWindowThreadProcessId(h, &mut pid);
        if h.is_null() || h == GetShellWindow() || pid == std::process::id() {
            *self = Self::default();
            return false;
        }
        let mut info: GUITHREADINFO = zeroed();
        info.cbSize = size_of::<GUITHREADINFO>() as u32;
        let native = GetGUIThreadInfo(0, &mut info) != 0 && info.flags & 2 != 0;
        let down = windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState(1) < 0;
        let mut r = zeroed();
        let now = Instant::now();
        if GetWindowRect(h, &mut r) != 0 {
            let pos = (r.left, r.top, r.right, r.bottom);
            if let Some((prev, old)) = self.last {
                if !down || prev != h as usize {
                    self.until = None
                } else if old != pos {
                    self.until = Some(now + Duration::from_millis(150));
                }
            }
            self.last = Some((h as usize, pos));
        }
        native || (down && self.until.is_some_and(|t| now < t))
    }
}
fn extent(area: Region, b: Region, old: (i32, i32)) -> (i32, i32) {
    let (x, y, w, h) = area;
    let (l, t, r, d) = b;
    if x < l || y < t || x + w > r || y + h > d {
        return (r - l, d - t);
    }
    let block = |v: i32, max: i32, prev: i32| (((v + 511) / 256) * 256).max(prev).min(max);
    (
        block(x + w - l, r - l, old.0),
        block(y + h - t, d - t, old.1),
    )
}
pub fn capture(rate: Arc<AtomicU32>, desktop: Arc<Mutex<Desktop>>) -> thread::Thread {
    thread::spawn(move || unsafe {
        let mut back: Option<Published> = None;
        let mut ext = External::default();
        let mut last_check = None;
        let mut paused = false;
        let mut target = (null_mut(), (0, 0, 0, 0));
        let mut until = Instant::now();
        let mut next_wall = Instant::now();
        let mut old = (0, 0);
        let mut last_monitor = (0, 0, 0, 0);
        loop {
            let start = Instant::now();
            let fps = rate.load(Ordering::Relaxed);
            let (area, monitor) = {
                let d = desktop.lock().unwrap();
                (d.request, d.monitor)
            };
            if fps == 0 || area.2 == 0 {
                thread::park_timeout(Duration::from_millis(80));
                continue;
            }
            if last_check.is_none_or(|v| start.duration_since(v) >= Duration::from_millis(20)) {
                paused = ext.moving();
                last_check = Some(start);
            }
            if start >= until || monitor != last_monitor {
                let next = shell_for(area);
                if next != target {
                    old = (0, 0);
                }
                target = next;
                until = start + Duration::from_millis(500);
            }
            let (shell, b) = target;
            let (w, h) = extent(area, b, if fps > 30 { old } else { (0, 0) });
            old = (w, h);
            let mut ok = false;
            if !paused && !shell.is_null() {
                if back.as_ref().map(|s| (s.0.w, s.0.h)) != Some((w, h)) {
                    back = Surface::new(w, h).map(Published);
                }
                if let Some(s) = &mut back {
                    if PrintWindow(shell, s.0.dc, 2) != 0 {
                        GdiFlush();
                        let mut d = desktop.lock().unwrap();
                        if rate.load(Ordering::Relaxed) != 0
                            && d.monitor == monitor
                            && extent(d.request, b, (w, h)) == (w, h)
                        {
                            std::mem::swap(&mut d.front, &mut back);
                            d.origin = (b.0, b.1);
                            d.bounds = b;
                            d.sequence += 1;
                        }
                        ok = true;
                    }
                }
            }
            let partial =
                area.0 < b.0 || area.1 < b.1 || area.0 + area.2 > b.2 || area.1 + area.3 > b.3;
            if (!ok || partial)
                && (start >= next_wall || monitor != last_monitor)
                && (!paused || desktop.lock().unwrap().front.is_none())
            {
                let wall = wallpaper(monitor);
                let mut d = desktop.lock().unwrap();
                if !ok && !paused {
                    d.front = None;
                    d.bounds = (0, 0, 0, 0);
                }
                d.wall = wall.map(Published);
                d.wall_bounds = monitor;
                d.sequence += 1;
                next_wall = start + Duration::from_secs(5);
            } else if ok && !partial {
                desktop.lock().unwrap().wall = None;
                next_wall = start;
            }
            last_monitor = monitor;
            let period = if paused {
                Duration::from_millis(20)
            } else if !ok {
                Duration::from_millis(500)
            } else {
                Duration::from_secs_f64(1. / fps as f64)
            };
            thread::park_timeout(period.saturating_sub(start.elapsed()));
        }
    })
    .thread()
    .clone()
}
unsafe fn wallpaper((l, t, r, b): Region) -> Option<Surface> {
    use windows_sys::Win32::{Graphics::GdiPlus::*, System::Registry::*};
    let (w, h) = (r - l, b - t);
    let mut buf = Surface::new(w, h)?;
    let c = GetSysColor(1);
    buf.pixels()
        .fill(((c & 255) << 16) | (c & 65280) | (c >> 16));
    let mut path = [0u16; 32768];
    SystemParametersInfoW(0x73, path.len() as u32, path.as_mut_ptr().cast(), 0);
    let mut file = std::path::PathBuf::from(String::from_utf16_lossy(
        &path[..path.iter().position(|c| *c == 0).unwrap_or(path.len())],
    ));
    if !file.is_file() {
        file = std::path::PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default())
            .join("Microsoft/Windows/Themes/TranscodedWallpaper");
    }
    if !file.is_file() {
        return Some(buf);
    }
    let wide = |v: &str| v.encode_utf16().chain(Some(0)).collect::<Vec<_>>();
    let mut style = [0u16; 16];
    let mut size = 32;
    RegGetValueW(
        HKEY_CURRENT_USER,
        wide("Control Panel\\Desktop").as_ptr(),
        wide("WallpaperStyle").as_ptr(),
        RRF_RT_REG_SZ,
        null_mut(),
        style.as_mut_ptr().cast(),
        &mut size,
    );
    let mut token = 0;
    let mut init: GdiplusStartupInput = zeroed();
    init.GdiplusVersion = 1;
    if GdiplusStartup(&mut token, &init, null_mut()) == 0 {
        let mut image = null_mut();
        if GdipLoadImageFromFile(wide(&file.to_string_lossy()).as_ptr(), &mut image) == 0 {
            let (mut iw, mut ih) = (0, 0);
            GdipGetImageWidth(image, &mut iw);
            GdipGetImageHeight(image, &mut ih);
            let mut g = null_mut();
            if iw > 0 && ih > 0 && GdipCreateFromHDC(buf.dc, &mut g) == 0 {
                let (sx, sy) = (w as f64 / iw as f64, h as f64 / ih as f64);
                let scale = if style[0] == 54 {
                    sx.min(sy)
                } else {
                    sx.max(sy)
                };
                let (dw, dh) = match style[0] {
                    48 => (iw as i32, ih as i32),
                    50 => (w, h),
                    _ => (
                        (iw as f64 * scale).round() as i32,
                        (ih as f64 * scale).round() as i32,
                    ),
                };
                GdipDrawImageRectI(g, image, (w - dw) / 2, (h - dh) / 2, dw, dh);
                GdipDeleteGraphics(g);
            }
            GdipDisposeImage(image);
        }
        GdiplusShutdown(token);
    }
    GdiFlush();
    Some(buf)
}
pub fn mix(a: u32, b: u32, k: u32) -> u32 {
    let t = 256 - k;
    ((((a & 0xff00ff) * t + (b & 0xff00ff) * k) >> 8) & 0xff00ff)
        | ((((a & 0xff00) * t + (b & 0xff00) * k) >> 8) & 0xff00)
}
pub fn blur(data: &mut [u32], w: usize, h: usize, sigma: f32) {
    let r = (2.5 * sigma).ceil() as usize;
    if r == 0 {
        return;
    }
    let mut tmp = vec![0; w * h];
    let weights: Vec<f32> = (0..=r)
        .map(|i| (-0.5 * (i * i) as f32 / (sigma * sigma)).exp())
        .collect();
    let norm = 2. * weights.iter().sum::<f32>() - 1.;
    for pass in 0..2 {
        let (src, dst): (&[u32], &mut [u32]) = if pass == 0 {
            (data, &mut tmp)
        } else {
            (&tmp, data)
        };
        let (step, n) = if pass == 0 { (1, w) } else { (w, h) };
        for i in 0..w * h {
            let pos = i / step % n;
            let mut sum = [0.; 3];
            for j in 0..=r * 2 {
                let p = src[i - pos * step + (pos + j).saturating_sub(r).min(n - 1) * step];
                let k = weights[j.abs_diff(r)];
                for c in 0..3 {
                    sum[c] += ((p >> (8 * c)) & 255) as f32 * k
                }
            }
            dst[i] = (sum[0] / norm + 0.5) as u32
                | (((sum[1] / norm + 0.5) as u32) << 8)
                | (((sum[2] / norm + 0.5) as u32) << 16);
        }
    }
}
fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn normal(x: f32, z: f32) -> (f32, f32) {
    let a = x * x.abs() / 0.8;
    let b = z * z.abs();
    let n = (a * a + b * b).sqrt();
    (a / n, b / n)
}
fn refract((x, z): (f32, f32), (a, b): (f32, f32), eta: f32) -> (f32, f32) {
    let d = x * a + z * b;
    let k = 1. - eta * eta * (1. - d * d);
    if k < 0. {
        return (0., 0.);
    }
    let f = eta * d + k.sqrt();
    (eta * x - f * a, eta * z - f * b)
}
// The original cubic cross-section. Lengths here are in half-thickness units.
fn section(depth: f32) -> (f32, f32, f32) {
    let x = 1. - depth;
    let z = (1. - x * x * x).max(0.).cbrt();
    let (slope, nz) = normal(x, z);
    let x = x.min(0.925);
    let z = (1. - x * x * x).cbrt();
    let ray = refract((0., -1.), normal(x, z), 1. / 1.52);
    let sx = ray.0 / 0.8;
    let sz = ray.1;
    let mut hi = (-1. - z) / sz;
    let mut lo = 0.;
    let mut inward = (0., 1.);
    if x + hi * sx > 0. {
        for _ in 0..12 {
            let mid = (lo + hi) * 0.5;
            let u = (x + mid * sx).max(0.);
            let v = (z + mid * sz).abs();
            if u * u * u + v * v * v > 1. {
                hi = mid
            } else {
                lo = mid
            }
        }
        hi = (hi + lo) * 0.5;
        let n = normal(x + hi * sx, z + hi * sz);
        inward = (-n.0, -n.1)
    }
    let exit = refract(ray, inward, 1.52);
    (
        hi * sx * 0.8 + exit.0 * (z + hi * sz + 1.12).max(0.) / (-exit.1).max(0.02),
        slope,
        nz,
    )
}
fn luma(c: u32) -> f32 {
    (0.2126 * ((c >> 16) & 255) as f32
        + 0.7152 * ((c >> 8) & 255) as f32
        + 0.0722 * (c & 255) as f32)
        / 255.
}
pub fn scaled(c: u32, m: f32) -> u32 {
    let y = luma(c) * 255.;
    let f = |n: u32| (y + (((c >> n) & 255) as f32 - y) * m).clamp(0., 255.) as u32;
    f(16) << 16 | f(8) << 8 | f(0)
}
// Filter the surrounding desktop before cropping to the panel. Adjacent
// filter resolutions overlap so dragging the slider does not snap between levels.
fn backdrop_level(f: &Frame, x: i32, y: i32, w: i32, h: i32, sigma: f32, step: i32) -> Vec<u32> {
    let pad = (sigma * 2.5 / step as f32).ceil() as i32 + 1;
    let width = (w + step - 1) / step + 2 * pad + 1;
    let height = (h + step - 1) / step + 2 * pad + 1;
    let mut small = Vec::with_capacity((width * height) as usize);
    for j in 0..height {
        for i in 0..width {
            let mut sums = [0u32; 3];
            let xx = x + (i - pad) * step;
            let yy = y + (j - pad) * step;
            for v in 0..step {
                for u in 0..step {
                    let c = f.get(xx + u, yy + v);
                    sums[0] += c & 255;
                    sums[1] += (c >> 8) & 255;
                    sums[2] += (c >> 16) & 255
                }
            }
            let n = (step * step) as u32;
            let avg = |i: usize| (sums[i] + n / 2) / n;
            small.push(avg(0) | (avg(1) << 8) | (avg(2) << 16));
        }
    }
    let residual = (sigma * sigma - ((step * step - 1) as f32 / 4.))
        .max(0.)
        .sqrt()
        / step as f32;
    blur(&mut small, width as usize, height as usize, residual);
    let mut out = Vec::with_capacity((w * h) as usize);
    let axis = |v: i32| {
        let t = (v as f32 + 0.5) / step as f32 - 0.5 + pad as f32;
        (t as usize, (t.fract() * 256.) as u32)
    };
    let stride = width as usize;
    for j in 0..h {
        let (row, a) = axis(j);
        for i in 0..w {
            let (col, b) = axis(i);
            let pos = row * stride + col;
            let sample = |k: usize| mix(small[k], small[k + 1], b);
            out.push(mix(sample(pos), sample(pos + stride), a));
        }
    }
    out
}
fn acrylic(f: &Frame, x: i32, y: i32, w: i32, h: i32, sigma: f32) -> Vec<u32> {
    let lod = (sigma / 3.).max(1.).log2().min(4.);
    let step = 1 << lod.floor() as i32;
    let mut a = backdrop_level(f, x, y, w, h, sigma, step);
    let blend = (256. * smooth(0.5, 1., lod.fract())) as u32;
    if blend != 0 {
        let b = backdrop_level(f, x, y, w, h, sigma, step * 2);
        for (dst, src) in a.iter_mut().zip(b) {
            *dst = mix(*dst, src, blend)
        }
    }
    a
}
pub fn paint(
    out: &mut [u32],
    w: i32,
    h: i32,
    x: i32,
    y: i32,
    f: &Frame,
    glass: f32,
    tint: f32,
    soft: f32,
    radius: f32,
) {
    let normal = if glass < 1. {
        acrylic(f, x, y, w, h, soft.clamp(0., 8.) * 90. / 8.)
    } else {
        Vec::new()
    };
    let half = (w.min(h) as f32 * 0.17).min(40.) * 1.375;
    let lut: Vec<_> = (0..=512).map(|i| section(i as f32 / 512.)).collect();
    let size = smooth(96., 440., h as f32);
    let env = (0..256)
        .map(|n| luma(f.get(x + n % 16 * w / 16, y + n / 16 * h / 16)))
        .sum::<f32>()
        / 256.;
    let ambient = smooth(0.10, 0.90, env);
    let rad = radius.min(h as f32 / 2.);
    for j in 0..h {
        for i in 0..w {
            let dx = i as f32 + 0.5 - w as f32 / 2.;
            let dy = j as f32 + 0.5 - h as f32 / 2.;
            let a = dx.abs() - w as f32 / 2. + rad;
            let b = dy.abs() - h as f32 / 2. + rad;
            let len = (a.max(0.).powi(2) + b.max(0.).powi(2)).sqrt();
            let d = rad - len - a.max(b).min(0.);
            let (nx, ny) = if len > 0. {
                (dx.signum() * a.max(0.) / len, dy.signum() * b.max(0.) / len)
            } else if a > b {
                (dx.signum(), 0.)
            } else {
                (0., dy.signum())
            };
            let depth = (d / (0.8 * half)).clamp(0., 1.);
            let mut rgb = f.get(x + i, y + j);
            let mut shine = 0.;
            let mut shade = 0.;
            if glass > 0. && depth < 1. {
                let (offset, slope, nz) = lut[(depth * 512.).round() as usize];
                let shift = offset * half * glass;
                let scatter = (shift * 0.085).clamp(-1.65, 1.65);
                let sample = |u: f32, v: f32| {
                    let px = nx * u - ny * v;
                    let py = ny * u + nx * v;
                    let xx = x + i + px.floor() as i32;
                    let yy = y + j + py.floor() as i32;
                    let k = ((px - px.floor()) * 256.) as u32;
                    mix(
                        mix(f.get(xx, yy), f.get(xx + 1, yy), k),
                        mix(f.get(xx, yy + 1), f.get(xx + 1, yy + 1), k),
                        ((py - py.floor()) * 256.) as u32,
                    )
                };
                let split = (sample(shift - scatter, 0.) & 0xff0000)
                    | (sample(shift, 0.) & 0xff00)
                    | (sample(shift + scatter, 0.) & 255);
                let reflected = mix(
                    sample(half * 0.52, half * 0.24),
                    sample(half * 0.52, -half * 0.24),
                    128,
                );
                rgb = mix(
                    reflected,
                    split,
                    (256. * smooth(0.4, (0.08 * half).max(2.5), d)) as u32,
                );
                let incoming = luma(reflected);
                let light = smooth(0.12, 0.89, incoming);
                let peak = smooth(0.025, 0.46, incoming - env);
                let contact = smooth(0.05, 1., d) * (1. - smooth(1.25, 3., d));
                let rim = contact * (0.055 + 0.075 * ambient + 0.15 * light + 0.20 * peak);
                let curve = slope
                    * smooth(0.035, 0.20, depth)
                    * (0.035 * ambient + 0.16 * light + 0.43 * peak);
                let refl = rim + curve + 0.12441 * (1. - nz).powi(5);
                shine = refl / (1. + 0.75 * refl);
                shade = slope * smooth(0.12, 0.34, depth) * (0.045 + 0.11 * (1. - light))
                    + smooth(0.8, 2.6, d)
                        * (1. - smooth(0.17, 0.42, depth))
                        * (0.045 + 0.09 * light);
            }
            if glass < 1. {
                rgb = mix(normal[(j * w + i) as usize], rgb, (glass * 256.) as u32)
            }
            let light = luma(rgb);
            let density =
                (0.024 + (0.086 + 0.10 * size) * smooth(0.27, 0.95, light)) * (0.68 + 0.32 * depth);
            let face = smooth(0.55, 1., depth)
                * smooth(0.30, 0.92, light)
                * (0.035 + 0.14 * smooth(0.03, 0.45, light - env));
            shine += face / (1. + 1.2 * face);
            let base = mix(
                scaled(rgb, 1. + 0.45 * (1. - glass)),
                0x17181c,
                (((0.09 + 0.91 * tint) * (1. - glass) + glass * density) * 256.).clamp(0., 256.)
                    as u32,
            );
            out[(j * w + i) as usize] = mix(
                mix(base, 0, (shade * glass * 256.) as u32),
                0xffffff,
                (shine * glass * 256.).min(166.) as u32,
            );
        }
    }
    blur(out, w as usize, h as usize, glass * 0.55);
}
#[test]
fn crop_must_include_lens_margin() {
    let f = Frame {
        x: -900,
        y: 0,
        w: 800,
        h: 650,
        desktop: Some((-1920, 0, 0, 1080)),
        ..Frame::default()
    };
    assert!(f.covers(-750, 0, 344, 91, 100));
    assert!(!f.covers(-450, 0, 344, 91, 100));
    assert!(!f.covers(-1850, 100, 344, 91, 100));
}
#[test]
fn acrylic_strength() {
    let f = Frame {
        w: 512,
        h: 128,
        data: (0..512 * 128)
            .map(|i| if i % 512 >= 256 { 0xffffff } else { 0 })
            .collect(),
        ..Frame::default()
    };
    let mut last = 0;
    for v in 0..=32 {
        let buf = acrylic(&f, 231, 50, 50, 1, v as f32 * 90. / 32.);
        let c = (buf[4] & 255) as i32;
        assert!(c >= last - 2, "sigma step {v}: {last} -> {c}");
        last = c;
        if v == 0 {
            assert_eq!(buf[24], 0);
            assert_eq!(buf[25], 0xffffff)
        }
        if v == 16 {
            assert!((75..=90).contains(&c))
        }
    }
}
#[test]
fn colors() {
    assert_eq!(mix(0x123456, 0xffffff, 0), 0x123456);
    assert_eq!(mix(0, 0xaabbcc, 256), 0xaabbcc)
}

#[test]
fn recrop_front_buffer_at_new_position() {
    let mut s = Surface::new(512, 256).unwrap();
    for (i, p) in s.pixels().iter_mut().enumerate() {
        *p = i as u32;
    }
    let mut d = Desktop {
        front: Some(Published(s)),
        origin: (-1024, 0),
        bounds: (-1024, 0, 0, 256),
        sequence: 1,
        ..Desktop::default()
    };
    let mut f = Frame::default();
    let screen = RECT {
        left: -1024,
        top: 0,
        right: 0,
        bottom: 256,
    };
    d.read(&mut f, (-1000, 0, 100, 100), screen);
    assert_eq!(f.get(-1000, 0), 24);
    d.read(&mut f, (-800, 0, 100, 100), screen);
    assert_eq!(f.get(-800, 0), 224);
    let seq = f.seq;
    d.read(&mut f, (-800, 0, 100, 100), screen);
    assert_eq!(f.seq, seq);
    d.read(&mut f, (-700, 0, 100, 100), screen);
    d.read(&mut f, (-200, 0, 100, 100), screen);
    assert_eq!(f.x, -700);
    assert_eq!(
        extent((0, 0, 400, 90), (0, 0, 1920, 1080), (0, 0)),
        (768, 512)
    );
}
