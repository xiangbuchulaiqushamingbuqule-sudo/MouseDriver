#![windows_subsystem = "windows"]
mod gpu;
mod motion;
mod panel;
use mouse_driver::{device::*, glass::*};
use panel::*;
use std::{
    mem::zeroed,
    ptr::{null, null_mut},
    sync::{
        atomic::{AtomicU32, Ordering},
        mpsc, Arc, Mutex,
    },
    thread,
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::{Dwm::*, Gdi::*},
    System::LibraryLoader::GetModuleHandleW,
    UI::{HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};
fn worker(rx: mpsc::Receiver<Action>, out: mpsc::Sender<(Status, String, bool)>) {
    let mut dev: Option<Connected> = None;
    let mut auto = true;
    let mut s = Status::default();
    let mut next_poll = Instant::now();
    loop {
        let mut note = String::new();
        let request = rx.recv_timeout(if dev.is_some() {
            next_poll.saturating_duration_since(Instant::now())
        } else {
            Duration::from_millis(1500)
        });
        let response = request.is_ok();
        match request {
            Ok(Action::Disconnect) => {
                dev = None;
                auto = false;
                s = Status::default();
                note = "未连接".into()
            }
            Ok(Action::Connect) => auto = true,
            Ok(a) => {
                if let Some(d) = &mut dev {
                    if let Err(e) = d.write(a) {
                        note = e
                    }
                }
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => return,
            Err(_) if !auto => continue,
            _ => (),
        }
        next_poll = Instant::now() + Duration::from_secs(1);
        if let Some(d) = &mut dev {
            match d.read() {
                Ok((mut v, notice)) => {
                    if let Some(text) = notice {
                        note = text.into();
                    }
                    if v.controls.is_none()
                        && v.pid == s.pid
                        && v.vid == s.vid
                        && v.model == s.model
                    {
                        if v.stages.is_empty() {
                            v.stages = s.stages;
                            v.active = s.active
                        }
                        if v.hz == 0 {
                            v.hz = s.hz
                        }
                        if !v.battery_offline && v.battery.is_none() {
                            v.battery = s.battery;
                            v.charging = s.charging
                        }
                    }
                    s = v
                }
                Err(e) => {
                    dev = None;
                    s = Status::default();
                    note = e
                }
            }
        } else if auto {
            match Connected::connect() {
                Ok((d, v)) => {
                    dev = Some(d);
                    s = v
                }
                Err(e) => note = e,
            }
        }
        next_poll = next_poll.max(Instant::now() + Duration::from_millis(100));
        if s.dpi == 0 {
            s.dpi = s.stages.get(s.active).copied().unwrap_or(0)
        }
        if out.send((s.clone(), note, response)).is_err() {
            return;
        }
    }
}
unsafe fn work(x: i32, y: i32) -> MONITORINFO {
    let mut m: MONITORINFO = zeroed();
    m.cbSize = size_of::<MONITORINFO>() as u32;
    GetMonitorInfoW(
        MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST),
        &mut m,
    );
    m
}
fn refresh_hz(hz: f64) -> u32 {
    if (24.0..=500.0).contains(&hz) {
        (hz.round() as u32).min(200)
    } else {
        60
    }
}
unsafe fn display_rate(p: POINT) -> u32 {
    // DWM timing is global. For multiple monitors query the selected output instead.
    if GetSystemMetrics(SM_CMONITORS) == 1 {
        let mut info: DWM_TIMING_INFO = zeroed();
        info.cbSize = size_of::<DWM_TIMING_INFO>() as u32;
        if DwmGetCompositionTimingInfo(null_mut(), &mut info) == 0 {
            let f = info.rateRefresh;
            let hz = f.uiNumerator as f64 / f.uiDenominator as f64;
            if (24.0..=500.0).contains(&hz) {
                return refresh_hz(hz);
            }
        }
    }
    let mut mon: MONITORINFOEXW = zeroed();
    mon.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
    let mut mode: DEVMODEW = zeroed();
    mode.dmSize = size_of::<DEVMODEW>() as u16;
    if GetMonitorInfoW(
        MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST),
        &mut mon.monitorInfo,
    ) != 0
        && EnumDisplaySettingsW(mon.szDevice.as_ptr(), ENUM_CURRENT_SETTINGS, &mut mode) != 0
    {
        return refresh_hz(mode.dmDisplayFrequency as f64);
    }
    60
}
unsafe fn fullscreen(hw: HWND, m: RECT) -> bool {
    let h = GetForegroundWindow();
    let mut r: RECT = zeroed();
    if h.is_null()
        || h == hw
        || h == GetShellWindow()
        || h == GetDesktopWindow()
        || MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST)
            != MonitorFromPoint(
                POINT {
                    x: m.left,
                    y: m.top,
                },
                MONITOR_DEFAULTTONEAREST,
            )
        || (DwmGetWindowAttribute(
            h,
            DWMWA_EXTENDED_FRAME_BOUNDS as u32,
            (&mut r as *mut RECT).cast(),
            size_of::<RECT>() as u32,
        ) != 0
            && GetWindowRect(h, &mut r) == 0)
    {
        return false;
    }
    let mut class = [0; 128];
    let n = GetClassNameW(h, class.as_mut_ptr(), 128);
    !matches!(
        String::from_utf16_lossy(&class[..n as usize]).as_str(),
        "WorkerW" | "Progman" | "Shell_TrayWnd"
    ) && r.left <= m.left
        && r.top <= m.top
        && r.right >= m.right
        && r.bottom >= m.bottom
}
unsafe extern "system" fn proc(h: HWND, msg: u32, w: usize, l: isize) -> isize {
    // Keep keyboard activation for DPI input, but intercept requests to raise the window.
    if msg == WM_WINDOWPOSCHANGING && l != 0 {
        let result = DefWindowProcW(h, msg, w, l);
        let pos = &mut *(l as *mut WINDOWPOS);
        if pos.flags & SWP_NOZORDER == 0 {
            pos.hwndInsertAfter = HWND_BOTTOM;
        }
        return result;
    }
    if msg == WM_CLOSE {
        PostQuitMessage(0);
        return 0;
    }
    DefWindowProcW(h, msg, w, l)
}
fn main() {
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let bench = std::env::args().any(|s| s == "--bench");
        let check = bench || std::env::args().any(|s| s == "--check");
        let cls = wide("MouseDriverRustPanel");
        let inst = GetModuleHandleW(null());
        if !check && !FindWindowW(cls.as_ptr(), null()).is_null() {
            return;
        }
        let wc = WNDCLASSW {
            lpfnWndProc: Some(proc),
            hInstance: inst,
            hIcon: LoadIconW(inst, 1usize as *const u16),
            lpszClassName: cls.as_ptr(),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            ..zeroed()
        };
        if RegisterClassW(&wc) == 0 {
            return;
        }
        let hw = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOOLWINDOW,
            cls.as_ptr(),
            wide("MouseDriver").as_ptr(),
            WS_POPUP,
            0,
            0,
            344,
            91,
            null_mut(),
            null_mut(),
            inst,
            null(),
        );
        if hw.is_null() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        let (out, updates) = mpsc::channel();
        let mut p = Panel::new(tx, work(0, 0).rcWork);
        p.tx.send(Action::Connect).unwrap();
        thread::Builder::new()
            .name("mouse-hid".into())
            .stack_size(16 * 1024 * 1024)
            .spawn(move || worker(rx, out))
            .expect("HID worker");
        let rate = Arc::new(AtomicU32::new(30));
        let frames = Arc::new(Mutex::new(Desktop::default()));
        let worker_thread = capture(rate.clone(), frames.clone());
        let mut f = Frame::default();
        let mut prev_rate = 0;
        let mut buf = Surface::new(p.w, 1280).unwrap();
        let mut bar = BatteryBar::default();
        let mut last = Instant::now();
        let start = last;
        let mut seq = 0;
        let mut visible = false;
        let mut count = 0;
        let mut next_present = Instant::now();
        let mut motion = motion::Motion::new();
        let mut polls = 0;
        let mut disconnected = false;
        let mut reconnected = false;
        let mut frozen = false;
        let mut last_check = last;
        let mut settings_check = last;
        let mut last_display = last - Duration::from_secs(2);
        let mut hz = display_rate(POINT {
            x: p.x + 172,
            y: p.y + 45,
        });
        let mut desktop = (p.x, p.y);
        let mut restore_until: Option<Instant> = None;
        'outer: loop {
            let mut msg: MSG = zeroed();
            while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                let (x, y) = (msg.pt.x - p.x, msg.pt.y - p.y);
                match msg.message {
                    WM_DISPLAYCHANGE => {
                        last_display = Instant::now() - Duration::from_secs(2);
                        if p.press.is_none() {
                            restore_until = Some(Instant::now() + Duration::from_millis(1400));
                        }
                        p.dirty = true;
                    }
                    WM_QUIT => break 'outer,
                    WM_MOUSEWHEEL if p.open && p.press.is_none() => {
                        let delta = (msg.wParam >> 16) as i16 as i32;
                        p.scroll = (p.scroll - delta / 2).clamp(0, (p.full() - p.h).max(0));
                        p.dirty = true
                    }
                    WM_LBUTTONDOWN => {
                        SetCapture(hw);
                        if y < 66 && !p.close_hit(x, y) {
                            motion.begin(&p);
                            rate.store(hz, Ordering::Relaxed);
                        }
                        p.press_at(x, y);
                    }
                    WM_MOUSEMOVE => {
                        if let Some((px, py, _, _)) = p.press {
                            if py < 66 && motion.held {
                                motion.target(&mut p, msg.pt.x - px, msg.pt.y - py);
                            } else if py >= 82 {
                                p.slide(x)
                            }
                        }
                    }
                    WM_LBUTTONUP => {
                        if let Some((px, py, _, _)) = p.press {
                            if py < 66 && !motion.held && p.close_hit(px, py) && p.close_hit(x, y) {
                                ReleaseCapture();
                                break 'outer;
                            }
                            if py < 66 && motion.held {
                                motion.target(&mut p, msg.pt.x - px, msg.pt.y - py);
                                motion.end();
                                let a = work(p.x + 172, p.y + 45).rcWork;
                                for v in [a.left, a.right - p.w] {
                                    if (p.x - v).abs() <= 7 {
                                        p.x = v
                                    }
                                }
                                for v in [a.top, a.bottom - p.h] {
                                    if (p.y - v).abs() <= 7 {
                                        p.y = v
                                    }
                                }
                            }
                        }
                        let user_moved = p
                            .press
                            .is_some_and(|(_, py, x, y)| py < 66 && (x, y) != (p.x, p.y));
                        p.release(x, y);
                        ReleaseCapture();
                        if !frozen && user_moved {
                            desktop = (p.x, p.y);
                            restore_until = None;
                        }
                        p.save(desktop);
                    }
                    WM_KEYDOWN => {
                        if let Some((i, s)) = p.input.as_mut() {
                            let index = *i;
                            match msg.wParam {
                                8 => {
                                    s.pop();
                                }
                                13 => p.apply(index),
                                27 => p.input = None,
                                k @ 48..=57 if s.len() < 5 => s.push(k as u8 as char),
                                k @ 96..=105 if s.len() < 5 => s.push((k - 48) as u8 as char),
                                _ => (),
                            }
                            p.dirty = true
                        }
                    }
                    _ => {
                        TranslateMessage(&msg);
                        DispatchMessageW(&msg);
                    }
                }
            }
            while let Ok((s, n, response)) = updates.try_recv() {
                polls += 1;
                if p.receive(s, n, response) {
                    ReleaseCapture();
                }
            }
            if p.press.is_some() && GetCapture() != hw {
                p.cancel_press();
            }
            if motion.held && !bench && p.press.is_none() {
                motion.end();
                p.dirty = true;
            }
            if motion.held {
                if let Some((px, py, _, _)) = p.press {
                    let mut point: POINT = zeroed();
                    if GetCursorPos(&mut point) != 0 {
                        motion.target(&mut p, point.x - px, point.y - py);
                    }
                }
            }
            let mon = work(p.x + 172, p.y + 45);
            if last_check.elapsed().as_millis() >= 150 {
                let next = !check && p.freeze && fullscreen(hw, mon.rcMonitor);
                p.dirty |= next != frozen;
                if !frozen && next {
                    restore_until = None
                }
                if frozen && !next {
                    restore_until = Some(Instant::now() + Duration::from_millis(1400))
                }
                if let Some(end) = restore_until {
                    if Instant::now() >= end || p.press.is_some() {
                        restore_until = None
                    } else {
                        p.x = desktop.0;
                        p.y = desktop.1;
                        p.dirty = true
                    }
                }
                frozen = next;
                last_check = Instant::now();
                if !frozen && last_display.elapsed() >= Duration::from_secs(1) {
                    hz = display_rate(POINT {
                        x: p.x + 172,
                        y: p.y + 45,
                    });
                    last_display = Instant::now();
                }
                if !check
                    && !frozen
                    && settings_check.elapsed() >= Duration::from_secs(2)
                    && p.press.is_none()
                {
                    p.sync_startup();
                    settings_check = Instant::now();
                }
            }
            let mut cursor: POINT = zeroed();
            GetCursorPos(&mut cursor);
            if !check
                && !frozen
                && (p.x..p.x + p.w).contains(&cursor.x)
                && (p.y..p.y + p.h).contains(&cursor.y)
                && WindowFromPoint(cursor) == hw
            {
                p.pointer(cursor.x - p.x, cursor.y - p.y);
            } else {
                p.pointer(-1, -1);
            }
            let time = start.elapsed().as_secs_f32();
            let moving = bench && (8.0..12.0).contains(&time);
            if bench {
                p.open = time >= 4.;
                p.liquid = true;
                if moving {
                    if !motion.held {
                        motion.begin(&p);
                    }
                    motion.moved = true;
                    p.x = mon.rcWork.left
                        + ((mon.rcWork.right - mon.rcWork.left - p.w) as f32
                            * (0.5 + 0.42 * (time * 3.5).sin())) as i32;
                    p.dirty = true;
                }
            }
            let busy = moving
                || p.press.is_some()
                || p.progress != p.open as u8 as f32
                || p.material() != p.liquid as u8 as f32;
            if busy && !motion.held {
                motion.until = Instant::now() + Duration::from_millis(1200);
            }
            rate.store(
                if frozen {
                    0
                } else if busy || Instant::now() < motion.until {
                    hz
                } else {
                    30
                },
                Ordering::Relaxed,
            );
            let now = Instant::now();
            let dt = (now - last).as_secs_f32();
            last = now;
            if check && !bench {
                p.open = true;
                if start.elapsed().as_millis() > 1700
                    && !disconnected
                    && !p.waiting()
                    && p.s.connected()
                {
                    p.send(Action::Disconnect);
                    disconnected = true;
                }
                if disconnected && !p.waiting() && !p.s.connected() && !reconnected {
                    p.send(Action::Connect);
                    reconnected = true;
                }
                if start.elapsed().as_millis() > 800 {
                    p.liquid = false
                }
            }
            if frozen {
                prev_rate = 0;
            }
            if !frozen {
                let old_height = p.h;
                p.animate(dt, mon.rcWork);
                // A long device profile may exceed the initial surface on a tall display.
                if p.h > buf.h {
                    let height = p.full().min(mon.rcWork.bottom - mon.rcWork.top);
                    if let Some(larger) = Surface::new(p.w, height) {
                        buf = larger;
                    } else {
                        p.h = buf.h;
                    }
                }

                let moving = motion.held;
                let desired = motion.region(&p, mon.rcMonitor, now, p.h != old_height);
                frames.lock().unwrap().read(&mut f, desired, mon.rcMonitor);
                let fps = rate.load(Ordering::Relaxed);
                if fps != prev_rate {
                    worker_thread.unpark();
                    prev_rate = fps;
                }
                let ready = f.covers(p.x, p.y, p.w, p.h, 48);
                let redraw = p.dirty || f.seq != seq;
                let animate_bar = ready && bar.tick(&p, time);
                if (redraw || animate_bar) && ready && (!moving || now >= next_present) {
                    next_present = now + Duration::from_secs_f64(1. / hz as f64);
                    seq = f.seq;
                    if redraw {
                        motion.prepare(&p, &mon, f.w > 0);
                        draw(&p, &mut buf, &f, &mut bar);
                    } else {
                        bar.paint(&mut buf);
                    }
                    let presented = motion.present(hw, &p, &mut buf);
                    if presented {
                        count += 1;
                        if !visible && !check {
                            SetWindowPos(
                                hw,
                                HWND_BOTTOM,
                                0,
                                0,
                                0,
                                0,
                                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
                            );
                            visible = true
                        }
                    }
                    p.dirty = !presented;
                }
            }
            if check && start.elapsed().as_secs() >= if bench { 12 } else { 6 } {
                let samples = frames.lock().unwrap().sequence;
                std::fs::write("native-check.txt",format!("hz={hz} hosted={} renderer={} disconnect={disconnected} reconnect={reconnected} polls={polls} renders={count} updated={seq} captures={} dimensions={}x{} varying={} device={:?} note={}",motion.hosted_frames,gpu::status(),samples,f.w,f.h,f.data.windows(2).any(|p|p[0]!=p[1]),p.s,p.note)).unwrap();
                break;
            }
            MsgWaitForMultipleObjects(
                0,
                null(),
                0,
                if frozen {
                    120
                } else if busy {
                    2
                } else {
                    12
                },
                QS_ALLINPUT,
            );
        }
        if !check {
            p.save(desktop)
        }
        DestroyWindow(hw);
    }
}
#[test]
fn measured_frequency_limits() {
    assert_eq!(refresh_hz(239.98), 200);
    assert_eq!(refresh_hz(164.98), 165);
    assert_eq!(refresh_hz(0.), 60);
    assert_eq!(refresh_hz(f64::NAN), 60);
}
#[test]
fn stays_under_other_windows() {
    unsafe {
        let name = wide("MouseDriverOrderTest");
        let instance = GetModuleHandleW(null());
        let class = WNDCLASSW {
            lpfnWndProc: Some(proc),
            hInstance: instance,
            lpszClassName: name.as_ptr(),
            ..zeroed()
        };
        assert_ne!(RegisterClassW(&class), 0);
        let create = || {
            CreateWindowExW(
                WS_EX_TOOLWINDOW | WS_EX_LAYERED,
                name.as_ptr(),
                null(),
                WS_POPUP,
                0,
                0,
                100,
                90,
                null_mut(),
                null_mut(),
                instance,
                null(),
            )
        };
        let panel = create();
        let other = create();
        assert!(!panel.is_null() && !other.is_null());
        for after in [HWND_BOTTOM, HWND_TOP, HWND_TOPMOST] {
            assert_ne!(
                SetWindowPos(panel, after, 10, 10, 344, 91, SWP_NOACTIVATE),
                0
            );
            let mut above = GetWindow(panel, GW_HWNDPREV);
            while !above.is_null() && above != other {
                above = GetWindow(above, GW_HWNDPREV);
            }
            assert_eq!(above, other);
            assert_eq!(GetWindowLongW(panel, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST, 0);
        }
        DestroyWindow(panel);
        DestroyWindow(other);
        UnregisterClassW(name.as_ptr(), instance);
    }
}
#[test]
fn layout_preview() {
    unsafe {
        let (tx, _) = mpsc::channel();
        let mut p = Panel::new(
            tx,
            RECT {
                left: 0,
                top: 0,
                right: 1920,
                bottom: 1080,
            },
        );
        p.s = Status {
            controls: None,
            model: "Viper V3 Pro".into(),
            vid: 0x1532,
            pid: 193,
            wireless: true,
            battery: Some(
                std::env::var("MD_CHARGE_TEST")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(83),
            ),
            battery_offline: false,
            charging: std::env::var_os("MD_CHARGE_TEST").is_some(),
            firmware: "1.14".into(),
            dpi: 800,
            stages: vec![1500, 800],
            active: 1,
            hz: 2000,
            rates: vec![125, 500, 1000, 2000, 4000, 8000],
            max: 35000,
        };
        p.note.clear();
        p.start = false;
        p.freeze = true;
        p.liquid = std::env::var_os("MD_ACRYLIC").is_none();
        p.tint = 0.42;
        p.blur = 4.;
        p.scroll = 0;
        p.x = 0;
        p.y = 0;
        let mut buf = Surface::new(344, 1280).unwrap();
        let f = if std::env::var_os("MD_PATTERN").is_some() {
            let mut data = Vec::new();
            for y in 0..1112 {
                for x in 0..544 {
                    let px = x - 100i32;
                    let py = y - 100i32;
                    data.push(if (px + 90) % 110 < 46 && (py + 115) % 132 < 55 {
                        0x408edf
                    } else if (py + 132) % 132 < 3 {
                        0xdccfb0
                    } else {
                        ((25 + x / 8) as u32) << 16 | 0x2000 | (56 + (1111 - y) / 14) as u32
                    })
                }
            }
            Frame {
                w: 544,
                h: 1112,
                x: -100,
                y: -100,
                data,
                ..Frame::default()
            }
        } else {
            Frame {
                w: 344,
                h: 1080,
                data: vec![0x16181f; 344 * 1080],
                ..Frame::default()
            }
        };
        let draw = |p: &Panel, buf: &mut Surface, frame: &Frame| {
            draw(p, buf, frame, &mut BatteryBar::default())
        };
        for open in [false, true] {
            p.open = open;
            p.animate(
                1.,
                RECT {
                    left: 0,
                    top: 0,
                    right: 1920,
                    bottom: 1080,
                },
            );
            assert_eq!(p.h, if open { 912 } else { 91 });
            if open && std::env::var_os("MD_PATTERN").is_some() && p.liquid {
                let mut rgba = vec![0u32; (p.w * p.h) as usize];
                assert!(gpu::render(&p, &f, 35., 1., &mut rgba), "{}", gpu::status());
                assert_eq!(rgba[0] >> 24, 0);
                assert_eq!(rgba[172 + 400 * 344] >> 24, 255);
                let bytes: Vec<u8> = rgba.iter().flat_map(|v| v.to_le_bytes()).collect();
                std::fs::write("glass-only.bgra", bytes).unwrap();
            }
            // Reference coverage counts from Chromium, using the original CSS at 1x.
            for (pct, offset, expected) in [(5, 23, 34), (83, 31, 36), (100, 40, 33)] {
                let prev = (p.s.battery, p.s.charging);
                p.s.battery = Some(pct);
                p.s.charging = false;
                draw(&p, &mut buf, &f);
                let plain = buf.pixels()[..344 * 82].to_vec();
                p.s.charging = true;
                draw(&p, &mut buf, &f);
                let left = (if open { 30 } else { 32 }) + offset;
                let mut changed = 0;
                for (i, (before, after)) in plain.iter().zip(buf.pixels()).enumerate() {
                    if before != after {
                        assert!(
                            (46..56).contains(&(i / 344)) && (left..left + 7).contains(&(i % 344))
                        );
                        changed += 1;
                    }
                }
                assert_eq!(changed, expected);
                (p.s.battery, p.s.charging) = prev;
            }
            let render = |panel: &Panel, surface: &mut Surface, name: &str| {
                draw(panel, surface, &f);
                if std::env::var_os("MD_PREVIEW").is_some() {
                    let bytes: Vec<u8> = surface.pixels()[..(panel.w * panel.h) as usize]
                        .iter()
                        .flat_map(|v| v.to_le_bytes())
                        .collect();
                    std::fs::write(format!("{name}.bgra"), bytes).unwrap()
                }
            };
            render(&p, &mut buf, if open { "open" } else { "closed" });
            if std::env::var_os("MD_PREVIEW").is_some() {
                let wa = RECT {
                    left: 0,
                    top: 0,
                    right: 1920,
                    bottom: 1080,
                };
                let targets = if open {
                    [(55, 335, "stage-tip"), (220, p.base() + 111, "switch-tip")]
                } else {
                    [(172, 75, "nav-tip"), (130, 50, "battery-tip")]
                };
                for (x, y, name) in targets {
                    p.pointer(x, y);
                    p.animate(1., wa);
                    render(&p, &mut buf, name);
                }
                p.pointer(-1, -1);
                p.animate(1., wa);
            }
            if !open {
                let online = p.s.clone();
                p.s.battery = None;
                p.s.charging = true;
                render(&p, &mut buf, "no-battery");
                p.receive(Status::default(), "未连接".into(), true);
                render(&p, &mut buf, "offline");
                let expected = buf.pixels()[..344 * 91].to_vec();
                p.receive(
                    Status::default(),
                    "鼠标未响应，请移动鼠标或检查电源".into(),
                    false,
                );
                draw(&p, &mut buf, &f);
                assert!(expected == buf.pixels()[..344 * 91]);
                p.s = online;
                p.note.clear();
            }
            println!("{}", gpu::status());
        }
    }
}
#[test]
fn scrolled_controls() {
    let (tx, rx) = mpsc::channel();
    let wa = RECT {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 720,
    };
    let mut p = Panel::new(tx, wa);
    p.s.pid = 193;
    p.s.stages = vec![1500, 800];
    p.s.rates = vec![125, 500, 1000, 2000, 4000, 8000];
    p.pending = Pending::Idle;
    p.open = true;
    p.animate(1., wa);
    assert_eq!(p.rate_boxes().nth(4), Some((30, 501, 65)));
    p.scroll = 160;
    p.press = Some((50, 350, 0, 0));
    p.release(50, 350);
    assert!(matches!(rx.try_recv(), Ok(Action::Rate(4000))));
    p.pending = Pending::Idle;
    p.press = Some((55, 210, 0, 0));
    p.release(55, 210);
    assert!(matches!(rx.try_recv(), Ok(Action::Select(1))));
    p.pending = Pending::Idle;
    p.press = Some((172, 710, 0, 0));
    p.release(172, 710);
    assert!(matches!(rx.try_recv(), Ok(Action::Disconnect)));
}
