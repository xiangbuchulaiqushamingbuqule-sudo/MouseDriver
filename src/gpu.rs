//! Windows OpenGL renderer. One context bound to the panel's UI thread.
//! Shader sources are the original 0.2.29 fragment programs adapted for desktop GLSL.
use crate::panel::Panel;
use mouse_driver::glass::Frame;
use std::{
    cell::RefCell,
    ffi::{CStr, CString},
    mem::zeroed,
    ptr::{null, null_mut},
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::{Gdi::*, OpenGL::*},
    System::LibraryLoader::*,
    UI::WindowsAndMessaging::*,
};

const VERT:&str="#version 330 core
out vec2 vUv;
void main(){vec2 p=vec2((gl_VertexID<<1)&2, gl_VertexID&2);vUv=p;gl_Position=vec4(p*2.0-1.0,0.,1.);}";
struct Context {
    window: HWND,
    dc: HDC,
    rc: HGLRC,
}
impl Drop for Context {
    fn drop(&mut self) {
        unsafe {
            if !self.rc.is_null() {
                wglMakeCurrent(null_mut(), null_mut());
                wglDeleteContext(self.rc);
            }
            if !self.dc.is_null() {
                ReleaseDC(self.window, self.dc);
            }
            if !self.window.is_null() {
                DestroyWindow(self.window);
            }
        }
    }
}
impl Context {
    unsafe fn new() -> Result<Self, String> {
        let class: Vec<u16> = "MDNativeGL\0".encode_utf16().collect();
        let inst = GetModuleHandleW(null());
        let wc = WNDCLASSW {
            style: CS_OWNDC,
            lpfnWndProc: Some(DefWindowProcW),
            hInstance: inst,
            lpszClassName: class.as_ptr(),
            ..zeroed()
        };
        RegisterClassW(&wc);
        let window = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            class.as_ptr(),
            null(),
            WS_POPUP,
            0,
            0,
            1,
            1,
            null_mut(),
            null_mut(),
            inst,
            null(),
        );
        if window.is_null() {
            return Err("GL window unavailable".into());
        }
        let dc = GetDC(window);
        let mut ctx = Self {
            window,
            dc,
            rc: null_mut(),
        };
        let fmt = PIXELFORMATDESCRIPTOR {
            nSize: size_of::<PIXELFORMATDESCRIPTOR>() as u16,
            nVersion: 1,
            dwFlags: PFD_DRAW_TO_WINDOW | PFD_SUPPORT_OPENGL | PFD_DOUBLEBUFFER,
            iPixelType: PFD_TYPE_RGBA,
            cColorBits: 32,
            cAlphaBits: 8,
            ..zeroed()
        };
        let n = ChoosePixelFormat(dc, &fmt);
        if n == 0 || SetPixelFormat(dc, n, &fmt) == 0 {
            return Err("No hardware pixel format".into());
        }
        ctx.rc = wglCreateContext(dc);
        if ctx.rc.is_null() || wglMakeCurrent(dc, ctx.rc) == 0 {
            return Err("OpenGL initialization failed".into());
        }
        let lib = GetModuleHandleA(c"opengl32.dll".as_ptr().cast());
        gl::load_with(|s| {
            let name = CString::new(s).unwrap();
            let p = wglGetProcAddress(name.as_ptr().cast());
            let addr = p.map(|f| f as usize).unwrap_or(0);
            if addr > 3 && addr != usize::MAX {
                addr as *const _
            } else {
                GetProcAddress(lib, name.as_ptr().cast()).map_or(null(), |f| f as *const _)
            }
        });
        let mut major = 0;
        let mut minor = 0;
        gl::GetIntegerv(gl::MAJOR_VERSION, &mut major);
        gl::GetIntegerv(gl::MINOR_VERSION, &mut minor);
        if (major, minor) < (3, 3) || !gl::GenVertexArrays::is_loaded() {
            return Err("OpenGL 3.3 required".into());
        }
        Ok(ctx)
    }
}
unsafe fn link(src: &str) -> Result<u32, String> {
    let program = gl::CreateProgram();
    for (kind, code) in [(gl::VERTEX_SHADER, VERT), (gl::FRAGMENT_SHADER, src)] {
        let sh = gl::CreateShader(kind);
        gl::ShaderSource(sh, 1, &code.as_ptr().cast(), &(code.len() as i32));
        gl::CompileShader(sh);
        let mut ok = 0;
        gl::GetShaderiv(sh, gl::COMPILE_STATUS, &mut ok);
        if ok == 0 {
            let mut log = [0u8; 4096];
            gl::GetShaderInfoLog(sh, 4095, null_mut(), log.as_mut_ptr().cast());
            return Err(String::from_utf8_lossy(&log).trim_end_matches('\0').into());
        }
        gl::AttachShader(program, sh);
        gl::DeleteShader(sh);
    }
    gl::LinkProgram(program);
    let mut ok = 0;
    gl::GetProgramiv(program, gl::LINK_STATUS, &mut ok);
    if ok == 0 {
        let mut log = [0u8; 4096];
        gl::GetProgramInfoLog(program, 4095, null_mut(), log.as_mut_ptr().cast());
        return Err(String::from_utf8_lossy(&log).trim_end_matches('\0').into());
    }
    Ok(program)
}
#[derive(Default)]
struct Texture {
    id: u32,
    w: i32,
    h: i32,
}
impl Texture {
    unsafe fn resize(&mut self, w: i32, h: i32) {
        if self.id == 0 {
            gl::GenTextures(1, &mut self.id);
            gl::BindTexture(gl::TEXTURE_2D, self.id);
            for (k, v) in [
                (gl::TEXTURE_MIN_FILTER, gl::LINEAR),
                (gl::TEXTURE_MAG_FILTER, gl::LINEAR),
                (gl::TEXTURE_WRAP_S, gl::CLAMP_TO_EDGE),
                (gl::TEXTURE_WRAP_T, gl::CLAMP_TO_EDGE),
            ] {
                gl::TexParameteri(gl::TEXTURE_2D, k, v as i32)
            }
        }
        if self.w != w || self.h != h {
            gl::BindTexture(gl::TEXTURE_2D, self.id);
            gl::TexImage2D(
                gl::TEXTURE_2D,
                0,
                gl::RGBA8 as i32,
                w,
                h,
                0,
                gl::BGRA,
                gl::UNSIGNED_BYTE,
                null(),
            );
            self.w = w;
            self.h = h
        }
    }
}
struct Gpu {
    _ctx: Context,
    panel: u32,
    gauss: u32,
    tex: [Texture; 6],
    label: String,
    key: Option<(u64, i32, i32, i32, i32)>,
    filtered: [f32; 3],
    lum: f32,
    count: u64,
}
macro_rules! loc {
    ($p:expr,$name:literal) => {
        gl::GetUniformLocation($p, concat!($name, "\0").as_ptr().cast())
    };
}
impl Gpu {
    unsafe fn new() -> Result<Self, String> {
        if std::env::args_os().any(|s| s == "--cpu") {
            return Err("CPU mode requested".into());
        }
        let ctx = Context::new()?;
        let label = CStr::from_ptr(gl::GetString(gl::RENDERER).cast())
            .to_string_lossy()
            .into_owned();
        let panel = link(include_str!("panel.frag"))?;
        let gauss = link(include_str!("gaussian.frag"))?;
        let (mut vao, mut fb) = (0, 0);
        gl::GenVertexArrays(1, &mut vao);
        gl::BindVertexArray(vao);
        gl::GenFramebuffers(1, &mut fb);
        gl::BindFramebuffer(gl::FRAMEBUFFER, fb);
        gl::Disable(gl::BLEND);
        gl::Disable(gl::DITHER);
        Ok(Self {
            _ctx: ctx,
            panel,
            gauss,
            tex: Default::default(),
            label,
            key: None,
            filtered: [-1.; 3],
            lum: 0.5,
            count: 0,
        })
    }
    unsafe fn target(&mut self, slot: usize, w: i32, h: i32) -> Result<(), String> {
        self.tex[slot].resize(w, h);
        gl::FramebufferTexture2D(
            gl::FRAMEBUFFER,
            gl::COLOR_ATTACHMENT0,
            gl::TEXTURE_2D,
            self.tex[slot].id,
            0,
        );
        if gl::CheckFramebufferStatus(gl::FRAMEBUFFER) != gl::FRAMEBUFFER_COMPLETE {
            return Err("Incomplete framebuffer".into());
        }
        gl::Viewport(0, 0, w, h);
        Ok(())
    }
    unsafe fn filter(&mut self, channel: usize, sigma: f32) -> Result<u32, String> {
        if sigma <= 0. {
            return Ok(self.tex[0].id);
        }
        let dest = channel + 2;
        if self.filtered[channel] == sigma {
            return Ok(self.tex[dest].id);
        }
        let (w, h) = (self.tex[0].w, self.tex[0].h);
        let g = self.gauss;
        gl::UseProgram(g);
        gl::Uniform1f(loc!(g, "uRadius"), 3. * sigma);
        gl::Uniform1f(loc!(g, "uSigma"), sigma.max(0.02));
        for (src, out, dx, dy) in [(0, 1, 1. / w as f32, 0.), (1, dest, 0., 1. / h as f32)] {
            self.target(out, w, h)?;
            gl::BindTexture(gl::TEXTURE_2D, self.tex[src].id);
            gl::Uniform2f(loc!(g, "uStep"), dx, dy);
            gl::DrawArrays(gl::TRIANGLES, 0, 3)
        }
        self.filtered[channel] = sigma;
        Ok(self.tex[dest].id)
    }
    unsafe fn draw(
        &mut self,
        p: &Panel,
        f: &Frame,
        r: f32,
        m: f32,
        out: &mut [u32],
    ) -> Result<(), String> {
        let (w, h) = (p.w, p.h);
        let (wf, hf) = (w as f32, h as f32);
        // Use a bounded slice even when the drag cache contains a full monitor.
        let pad = if m >= 1. { 100 } else { 160 };
        let tw = (w + 2 * pad).min(f.w);
        let th = (h + 2 * pad).min(f.h);
        let left = (p.x - f.x - pad).clamp(0, f.w - tw);
        let top = (p.y - f.y - pad).clamp(0, f.h - th);
        let key = (f.seq, left, top, tw, th);
        gl::ActiveTexture(gl::TEXTURE0);
        if self.key != Some(key) {
            self.tex[0].resize(tw, th);
            gl::BindTexture(gl::TEXTURE_2D, self.tex[0].id);
            gl::PixelStorei(gl::UNPACK_ROW_LENGTH, f.w);
            gl::TexSubImage2D(
                gl::TEXTURE_2D,
                0,
                0,
                0,
                tw,
                th,
                gl::BGRA,
                gl::UNSIGNED_BYTE,
                f.data[(top * f.w + left) as usize..].as_ptr().cast(),
            );
            gl::PixelStorei(gl::UNPACK_ROW_LENGTH, 0);
            self.key = Some(key);
            self.filtered = [-1.; 3];
            self.lum = (0..1024)
                .map(|i| {
                    let c = f.data
                        [((top + (i / 32) * th / 32) * f.w + left + (i % 32) * tw / 32) as usize];
                    (c & 255) as f32 * 0.0722
                        + ((c >> 8) & 255) as f32 * 0.7152
                        + ((c >> 16) & 255) as f32 * 0.2126
                })
                .sum::<f32>()
                / (255. * 1024.);
        }
        let mut cards = Vec::<[f32; 4]>::new();
        if h > 91 && p.s.connected() {
            let mut card = |y: i32, height: i32| {
                // CSS section headings have a 16.5px line box; preserve half pixels.
                let half_px = if y == p.sensitivity() {
                    0.
                } else if y == p.base() {
                    -1.
                } else {
                    -0.5
                };
                let center = (y + 22 - p.scroll) as f32 + half_px + height as f32 * 0.5;
                cards.push([0., 0.5 - center / hf, 154. / hf, height as f32 * 0.5 / hf])
            };
            card(86, p.device_height());
            if p.rows() > 0 {
                card(p.sensitivity(), 14 + 36 * p.rows())
            }
            if !p.s.rates.is_empty() {
                card(p.performance(), p.rate_height())
            }
            card(p.base(), 154);
            card(p.base() + 190, 80);
        }
        let plain = if m < 1. {
            self.filter(2, p.blur * 90. / 8.)?
        } else {
            self.tex[0].id
        };
        let liquid = if m > 0. { self.filter(0, 0.55)? } else { plain };
        let card = if m > 0. && !cards.is_empty() {
            self.filter(1, 1.30)?
        } else {
            liquid
        };
        self.target(5, w, h)?;
        for (i, id) in [liquid, card, plain].iter().enumerate() {
            gl::ActiveTexture(gl::TEXTURE0 + i as u32);
            gl::BindTexture(gl::TEXTURE_2D, *id)
        }
        let g = self.panel;
        gl::UseProgram(g);
        gl::Uniform1i(loc!(g, "uBgCard"), 1);
        gl::Uniform1i(loc!(g, "uBgNormal"), 2);
        gl::Uniform2f(loc!(g, "uResolution"), wf, hf);
        gl::Uniform2f(loc!(g, "uBgScale"), hf / tw as f32, -hf / th as f32);
        gl::Uniform2f(
            loc!(g, "uBgOffset"),
            ((p.x - f.x - left) as f32 + wf * 0.5) / tw as f32,
            ((p.y - f.y - top) as f32 + hf * 0.5) / th as f32,
        );
        gl::Uniform3f(loc!(g, "uBody"), 0.09, 0.095, 0.11);
        gl::Uniform1i(loc!(g, "uCardCount"), cards.len() as i32);
        if !cards.is_empty() {
            gl::Uniform4fv(
                loc!(g, "uCards[0]"),
                cards.len() as i32,
                cards.as_ptr().cast(),
            )
        }
        macro_rules! val {
            ($name:literal,$v:expr) => {
                gl::Uniform1f(loc!(g, $name), $v)
            };
        }
        val!("uAspect", wf / hf);
        val!("uRadiusPx", r);
        val!("uSquircle", 1.);
        val!("uCardRadiusPx", 14.);
        val!("uDevicePixelRatio", 1.);
        val!("uCardsEnabled", (!cards.is_empty()) as u8 as f32);
        val!("uReveal", p.reveal());
        val!("uBgValid", 1.);
        val!("uRefract", 1.1 * m);
        val!("uMaterialMix", m);
        val!("uZRadius", 40.);
        val!("uEnvLum", self.lum);
        val!("uSaturation", 1.45);
        val!("uNoise", 0.012);
        val!("uDensity", p.tint * (1. - m));
        val!("uBlurTaps", 1.);
        // Discarded corner fragments must not retain a previous silhouette.
        gl::ClearColor(0., 0., 0., 0.);
        gl::Clear(gl::COLOR_BUFFER_BIT);
        gl::DrawArrays(gl::TRIANGLES, 0, 3);
        gl::ReadPixels(
            0,
            0,
            w,
            h,
            gl::BGRA,
            gl::UNSIGNED_BYTE,
            out.as_mut_ptr().cast(),
        );
        let err = gl::GetError();
        if err != 0 {
            return Err(format!("OpenGL error {err:x}"));
        }
        for j in 0..h as usize / 2 {
            let (a, b) = out.split_at_mut((h as usize - j - 1) * w as usize);
            a[j * w as usize..][..w as usize].swap_with_slice(&mut b[..w as usize]);
        }
        self.count += 1;
        Ok(())
    }
}
thread_local! {static GPU:RefCell<Result<Gpu,String>>=RefCell::new(unsafe{Gpu::new()});}
pub fn status() -> String {
    GPU.with(|v| match &*v.borrow() {
        Ok(g) => format!("{} frames={}", g.label, g.count),
        Err(e) => format!("CPU fallback: {e}"),
    })
}
pub fn render(p: &Panel, f: &Frame, r: f32, m: f32, out: &mut [u32]) -> bool {
    if f.w <= 0
        || f.h <= 0
        || f.data.len() != f.w as usize * f.h as usize
        || out.len() != p.w as usize * p.h as usize
    {
        return false;
    }
    GPU.with(|v| {
        let mut state = v.borrow_mut();
        let Ok(g) = &mut *state else { return false };
        if let Err(e) = unsafe { g.draw(p, f, r, m, out) } {
            *state = Err(e);
            return false;
        }
        true
    })
}
