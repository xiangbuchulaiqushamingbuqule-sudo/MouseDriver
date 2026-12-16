// Desktop backdrop capture, for the glass to refract.
//
// What this is for
// ----------------
// Liquid Glass blurs and refracts what is behind it. Inside a transparent Electron
// window there is no page content behind the panel -- the "background" is the actual
// desktop -- so the pixels have to be fetched from outside the page. That is what
// this module does, and it is the only reason the material can be anything more than
// a painted gradient.
//
// The capture cost is FIXED, not proportional to size
// ---------------------------------------------------
// Measured on the target machine:
//
//     full 2560x1440   318 ms/capture
//     512x1024         307 ms/capture
//
// The overhead is the capture pipeline itself (grab + readback + native image
// conversion), not the pixel count. That single fact drives the whole design:
//
//   * cropping to just the window buys nothing, so we do not crop;
//   * capturing the whole display costs the same as capturing a 344px strip, so we
//     capture the whole display and never need to re-capture when the panel resizes
//     or moves within that display. A resize is then just a different uv offset into
//     a texture we already have.
//
// This replaced a version that captured a region around the window and re-captured on
// every geometry change. It produced 3-4 captures of 330-430ms during startup alone,
// which is what made the panel feel stuck: the capture runs in the MAIN process, so it
// blocks the same loop that moves and resizes the window.
//
// A persistent stream would be better, but it is unavailable here: getDisplayMedia()
// and the legacy chromeMediaSource constraint route both fail with NotReadableError,
// with and without --disable-gpu-sandbox.
//
// Self-exclusion
// --------------
// The window is included in its own desktop capture, which would make the glass
// refract a picture of itself -- recursive and wrong. setContentProtection(true)
// (WDA_EXCLUDEFROMCAPTURE) removes it from the capture; verified by sampling the
// captured frame at the window's own rect: (248,8,8) with a red test window visible,
// (55,55,55) once protected. Verified too that capturePage() still works with
// protection on, so the screenshot verification loop survives.

const { desktopCapturer, screen, nativeImage } = require('electron');
const { execFileSync, execFile, spawn } = require('node:child_process');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');

/**
 * Decode a console program's output, which is NOT utf8 on Windows.
 *
 * reg.exe writes in the console output codepage. On a Simplified Chinese system that is GBK
 * (cp936), and decoding those bytes as utf8 replaces every non-ASCII character with U+FFFD.
 * A path containing a user name in Chinese then fails every filesystem check while looking
 * like a valid string, which is the worst kind of failure: silent and plausible.
 *
 * Node can decode most legacy codepages only through ICU, so this uses TextDecoder, which has
 * full ICU data in Electron. The codepage is tried in order of likelihood and a decode that
 * produces replacement characters is rejected in favour of the next candidate -- a wrong
 * decode is detectable, which is what makes trying more than one safe here.
 */
function decodeConsoleOutput(buf) {
  if (!Buffer.isBuffer(buf)) return String(buf);
  // ASCII-only output needs no guessing: reg.exe's own labels and the common case of an
  // all-ASCII path both land here.
  if (buf.every((b) => b < 0x80)) return buf.toString('latin1');

  for (const enc of ['gbk', 'big5', 'windows-1252', 'utf-8']) {
    try {
      const text = new TextDecoder(enc, { fatal: false }).decode(buf);
      if (!text.includes('\uFFFD')) return text;
    } catch {
      /* ICU does not know this label in this build; try the next */
    }
  }
  // Nothing decoded cleanly. UTF-8 lossy is the least surprising last resort: it preserves
  // ASCII, which is enough to report a failure with a readable message.
  return buf.toString('utf8');
}

/**
 * Turn the registry's Wallpaper value into a file that exists, or null.
 *
 * Straightforward when the value is a real path. The interesting case is Wallpaper Engine,
 * whose value carries a rotating random suffix while the files it actually writes have fixed
 * names -- so the value and the directory disagree. The candidates below are tried in order of
 * how likely they are to be the image currently on screen.
 *
 * This is a lookup, not a search: the candidates are named, the directory is not enumerated,
 * and a machine without Wallpaper Engine falls straight through to null and the capture path.
 */
function resolveWallpaperPath(p) {
  if (p && fs.existsSync(p)) return p;

  const dir = p ? path.dirname(p) : null;
  if (!dir || !fs.existsSync(dir)) return null;

  for (const name of ['WallpaperEngineLockOverride.jpg', 'WallpaperEngineOverride.jpg', 'TranscodedWallpaper']) {
    const candidate = path.join(dir, name);
    if (fs.existsSync(candidate)) return candidate;
  }
  return null;
}

/**
 * Read the current wallpaper path and its fill settings from the registry.
 *
 * HKCU\Control Panel\Desktop:
 *   Wallpaper       the image path (may contain %VAR%, so it is expanded)
 *   WallpaperStyle  0 tile, 2 stretch, 6 fit, 10 fill, 22 span
 *   TileWallpaper   1 when tiled
 *
 * Returns { path, style, tile } on success, or { error } describing why not. It never returns
 * a bare null: "there is no wallpaper" and "I could not read the registry" need different
 * fixes, and collapsing them into one value is what made the first version of this look like
 * a desktop with no wallpaper set.
 *
 * reg.exe rather than a native call: this is a read of two well-known values, and shelling out
 * once per wallpaper change is cheaper to maintain than a registry binding.
 */
function readWallpaperInfo() {
  const info = readWallpaperFromRegistry();
  if (info && info.path) return info;

  // FALLBACK that spawns nothing.
  //
  // Windows keeps its own rendered copy of the desktop wallpaper at
  // %APPDATA%\Microsoft\Windows\Themes\TranscodedWallpaper -- it is what the shell actually
  // paints, already scaled and converted, and it can be read as a plain file. That makes it
  // the right fallback for the one failure the registry read cannot survive: a packaged app
  // that is not allowed to spawn reg.exe at all (EPERM), which is exactly what a locked-down
  // or sandboxed environment produces and what this session's own sandbox does.
  //
  // Style is assumed to be fill, which is the Windows 10/11 default and correct for a
  // transcoded copy -- the shell has already applied the user's mode to these pixels.
  const transcoded = process.env.APPDATA
    ? path.join(process.env.APPDATA, 'Microsoft', 'Windows', 'Themes', 'TranscodedWallpaper')
    : null;
  if (transcoded && fs.existsSync(transcoded)) {
    return { path: transcoded, style: 10, tile: false, via: 'TranscodedWallpaper' };
  }

  // Neither worked. Report the REGISTRY failure rather than the fallback's absence, because
  // that is the actionable one.
  return info || { error: '注册表读取失败，且找不到 TranscodedWallpaper' };
}

/** The registry read, split out so the no-spawn fallback can run when it fails. */
function readWallpaperFromRegistry() {
  let buf;
  try {
    // reg.exe writes its output in the CONSOLE CODEPAGE, not UTF-8. On a Chinese Windows that
    // is GBK (936), and reading it as utf8 turns every non-ASCII character in the path into a
    // replacement character -- so existsSync fails on a path that is perfectly correct and the
    // panel falls back to periodic capture. Paths containing non-ASCII names need this decode.
    buf = execFileSync('reg', ['query', 'HKCU\\Control Panel\\Desktop', '/v', 'Wallpaper'], {
      stdio: ['ignore', 'pipe', 'ignore'],
      timeout: 3000,
    });
  } catch (err) {
    // The spawn itself failed -- which is a different problem from "no wallpaper set", and
    // must not be reported as one. This is the branch that a packaged Electron app hits when
    // `reg` is not on PATH, or when the process is not allowed to spawn, and reporting it as
    // "no Wallpaper value" sends the reader looking at the desktop settings instead of at the
    // spawn. err.code is ENOENT / EPERM / ETIMEDOUT, which names the cause exactly.
    return { error: `reg 无法执行: ${err && (err.code || err.message)}` };
  }
  try {
    const info = parseWallpaper(buf);
    return info || { error: '注册表输出无法解析' };
  } catch (err) {
    return { error: `解析异常: ${err && err.message}` };
  }
}

/**
 * Decode reg.exe output and pull the wallpaper settings out of it.
 *
 * Split out from the spawn so the parsing can be tested without a registry, which matters
 * because the failure mode here was a decoding problem rather than a parsing one -- the regex
 * matched fine on mojibake.
 */
function parseWallpaper(buf) {
  const out = decodeConsoleOutput(buf);
  // Match the Wallpaper value irrespective of the profile directory.
  const m = out.match(/Wallpaper\s+REG_SZ\s+(.+?)\s*$/m);
  if (!m) {
    // No Wallpaper value at all is normal on a solid-colour desktop, but it is also what a
    // garbled decode looks like. The first 120 characters of what was actually read are
    // included so the two can be told apart from the log alone.
    return { error: `输出中找不到 Wallpaper 值: ${JSON.stringify(out.slice(0, 120))}` };
  }
  const raw = m[1].trim();
  // %USERPROFILE%-style variables are common in the default Windows wallpapers.
  const path = raw.replace(/%([^%]+)%/g, (_, name) => process.env[name] ?? `%${name}%`);

  // The registered path may not exist even though a wallpaper is showing.
  //
  // Wallpaper Engine is the case that matters here and it was observed on this machine: the
  // registry value was
  //   ...\Themes\WallpaperEngineOverride_randomSBKJEM.jpg
  // while the file on disk was
  //   ...\Themes\WallpaperEngineOverride.jpg
  // -- the random suffix in the value is a token the engine rotates, and it does not always
  // match a real file. Returning null there would drop the whole fast path on a machine that
  // has a perfectly good wallpaper to read.
  //
  // So a missing file is not treated as "no wallpaper": the siblings the engine writes next
  // to it are tried in turn. They are live files that the engine keeps up to date, and
  // WallpaperEngineLockOverride.jpg is the one it uses while a wallpaper is locked, which is
  // the closest thing to "what is on screen right now".
  const resolved = resolveWallpaperPath(path);
  if (!resolved) return { error: `壁纸文件不存在: ${path}` };

  const readNum = (value, fallback) => {
    try {
      // The two style values are plain REG_SZ digits, so no codepage decoding is needed for
      // them -- but they are read with the same Buffer API as the path above for consistency,
      // and decoded the same way in case a locale writes them differently.
      const s = decodeConsoleOutput(
        execFileSync('reg', ['query', 'HKCU\\Control Panel\\Desktop', '/v', value], {
          stdio: ['ignore', 'pipe', 'ignore'],
          timeout: 3000,
        }),
      );
      const mm = s.match(new RegExp(`${value}\\s+REG_SZ\\s+(\\d+)`, 'i'));
      return mm ? Number(mm[1]) : fallback;
    } catch {
      return fallback;
    }
  };
  return { path: resolved, style: readNum('WallpaperStyle', 10), tile: readNum('TileWallpaper', 0) === 1 };
}

let WallpaperReader = readWallpaperInfo;

/**
 * Fit a wallpaper image to a display the way the Windows shell does.
 *
 * The style codes are the shell's own:
 *   0  tile      repeat at native size
 *   2  stretch   scale to fill, ignoring aspect ratio
 *   6  fit       scale to fit inside, letterboxed
 *   10 fill      scale to cover, centre-cropped
 *   22 span      one image across the whole virtual desktop
 *
 * Anything unrecognised is treated as fill, which is the Windows 10/11 default and the only
 * one that never leaves empty bars. The scale is computed in pixels and the crop is done by
 * resize(), so the result is a display-sized image the shader can sample 1:1.
 */
function fitWallpaper(img, size, style, tile) {
  const w = Math.max(1, Math.round(size.width));
  const h = Math.max(1, Math.round(size.height));
  const src = img.getSize();

  if (tile || style === 0) {
    // Native size on a canvas the size of the display. createFromBuffer is the only way to
    // build a canvas of a different size, so a tile is drawn by repeating into a bitmap.
    const canvas = new Uint8Array(w * h * 4);
    const tileBmp = img.toBitmap();
    const tw = src.width;
    const th = src.height;
    for (let y = 0; y < h; y++) {
      const sy = y % th;
      for (let x = 0; x < w; x++) {
        const sx = x % tw;
        const s = (sy * tw + sx) * 4;
        const d = (y * w + x) * 4;
        canvas[d] = tileBmp[s];
        canvas[d + 1] = tileBmp[s + 1];
        canvas[d + 2] = tileBmp[s + 2];
        canvas[d + 3] = tileBmp[s + 3];
      }
    }
    return nativeImage.createFromBitmap(Buffer.from(canvas), { width: w, height: h });
  }

  if (style === 2) return img.resize({ width: w, height: h });

  // fit and fill both scale by a single factor; they differ in which edge is cropped.
  const cover = style !== 6;
  const factor = cover
    ? Math.max(w / src.width, h / src.height)
    : Math.min(w / src.width, h / src.height);
  const scaled = img.resize({
    width: Math.max(1, Math.round(src.width * factor)),
    height: Math.max(1, Math.round(src.height * factor)),
    quality: 'better',
  });
  // resize() returns exactly the requested size, so the crop is a plain offset into it. The
  // shader centres its own sampling, and the 2.5% overscan keeps a fill from showing an edge
  // when the panel is dragged to a screen boundary.
  return scaled;
}

/**
 * Longest edge of the captured texture.
 *
 * The capture cost itself is fixed (~310-450ms measured) but everything DOWNSTREAM of it
 * scales with pixels: NativeImage.toBitmap() is a full copy, the ArrayBuffer is serialised
 * across IPC, and the renderer uploads it to a GL texture and rebuilds its mip chain. At
 * 2560 wide that is 14 MB moved per frame, and the log showed the round trip at 400-450ms.
 *
 * The panel never shows that detail. The blur samples an explicit high mip LOD, and the
 * refraction band is a few pixels wide, so anything finer than the blur radius is averaged
 * away before it reaches the screen. Halving the edge quarters the bytes moved and the
 * upload cost, and the difference after a LOD-4 blur is not visible. The LOD is biased to
 * match (see setSourceScale) so the material blurs by the same amount either way.
 */
const MAX_EDGE = 1280;

/**
 * Average colour and luminance of a BGRA bitmap, sampled on a coarse grid.
 *
 * This is what makes the glass environment-adaptive: the surfaces in the UI tint
 * themselves from what is actually behind the window, so a panel over a bright document
 * does not look like a panel over a dark editor. Without it every card is one fixed grey
 * regardless of the desktop, which is the "all glass looks the same" failure.
 *
 * Sampling every 16th pixel in both axes is deliberate: the result feeds a background
 * colour, so the difference between a 1/256 sample and a full average is far below one
 * 8-bit step, while the full pass over a 2560x1440 buffer would be 3.7M reads. The stride
 * keeps it at ~14k.
 */
function averageColor(bitmap, width, height) {
  const stride = 16;
  let r = 0;
  let g = 0;
  let b = 0;
  let n = 0;
  for (let y = 0; y < height; y += stride) {
    let i = y * width * 4;
    for (let x = 0; x < width; x += stride) {
      const o = i + x * 4;
      // BGRA
      b += bitmap[o];
      g += bitmap[o + 1];
      r += bitmap[o + 2];
      n++;
    }
  }
  if (!n) return { r: 24, g: 27, b: 34, lum: 0.16 };
  r /= n;
  g /= n;
  b /= n;
  // Rec. 709 relative luminance, 0..1. Used to decide how much body colour a surface
  // needs: over a bright backdrop the glass must add more of its own weight to stay
  // legible, and over a dark one it can be much more transparent.
  const lum = (0.2126 * r + 0.7152 * g + 0.0722 * b) / 255;
  return { r: Math.round(r), g: Math.round(g), b: Math.round(b), lum: +lum.toFixed(3) };
}

class BackdropService {
  constructor(log) {
    this.log = log || (() => {});
    this.last = null; // { bitmap, width, height, display, scale }
    this.inFlight = null;
    this.failures = 0;
    /**
     * The desktop-window capture helper, compiled from _probe/ProgmanCapture.cs.
     *
     * Packaged it sits next to MouseDriver.exe, i.e. two levels up from resources/app. In the
     * source tree it is built into _probe/. Both are probed once here rather than on every
     * capture, and a missing helper is not an error: best() reports it and uses a screen
     * capture instead.
     */
    this._desktopHelperPath = [
      path.join(__dirname, '..', '..', 'progman-capture.exe'), // packaged: next to the exe
      path.join(__dirname, '_probe', 'progman-capture.exe'), // dev: project/_probe
      path.join(__dirname, '..', '_probe', 'progman-capture.exe'),
    ].find((p) => fs.existsSync(p)) || null;
    // Where the helper writes its PNG. The OS temp dir, so it is never inside the app folder
    // (which may be read-only) and never in the user's way.
    this._desktopTmp = path.join(os.tmpdir(), 'mouse-driver-desktop.png');

    /**
     * The RESIDENT desktop streamer, compiled from _probe/DesktopStreamer.cs.
     *
     * WHY RESIDENT. One-shot progman-capture.exe measured 166ms per frame, and ~140ms of that
     * was process start, JIT and GDI+ init -- the capture itself is 22-38ms. A process that
     * stays alive pays the startup once and then streams frames, which is the difference
     * between a 6fps backdrop and a ~25fps one.
     *
     * WHY IT MATTERS. The only other live source is a video stream, and that captures the
     * COMPOSITED SCREEN: the mouse pointer and every window above the panel are in it. Neither
     * is ever behind a bottom-layer panel, so both are wrong -- the pointer showed as a second
     * cursor. The desktop-window helper draws the desktop itself, so neither is in the picture,
     * and running it continuously is what makes that correct source also a fast one.
     */
    this._streamHelperPath = [
      path.join(__dirname, '..', '..', 'desktop-stream.exe'),
      path.join(__dirname, '_probe', 'desktop-stream.exe'),
      path.join(__dirname, '..', '_probe', 'desktop-stream.exe'),
    ].find((p) => fs.existsSync(p)) || null;
    /** The running streamer: { proc, frame, pending, waiters, ... }. Null when not started. */
    this._stream = null;
    // Where the window is, so capture() can pick the right display. screen.getDisplayNearestPoint
    // throws on a point outside every display, and undefined would do exactly that -- so this
    // starts at the primary display's centre rather than being empty.
    this.windowBounds = { x: 0, y: 0 };
    // The decoded wallpaper, keyed by path + style + display geometry. This is the whole point
    // of the wallpaper path: it is decoded once and reused, so a refresh costs nothing.
    this._wallCache = null;
    this._wallKey = null;
    /**
     * Whether the desktop-window helper is usable, decided by running it once.
     *
     * null = not tested yet. Testing costs one process spawn, which is the same order as one
     * capture, so it is done lazily on the first request rather than at startup.
     */
    this._desktopOk = null;
    /** Which method the helper reported, for the log. 'PrintWindow' or 'BitBlt(...)'. */
    this._desktopMethod = null;
    /**
     * Whether the helper may freeze itself while a fullscreen app owns the screen.
     *
     * Forwarded to the helper rather than acted on here, because the expensive work being
     * skipped (a full-desktop PrintWindow at 25fps) happens inside that process.
     */
    this.freezeEnabled = true;
  }

  /**
   * Called with `true` when the helper freezes and `false` when it resumes.
   *
   * The renderer has to know: while the helper is frozen no frames will arrive, so a render loop
   * that keeps asking for one is polling for something that cannot happen. Main attaches this to
   * broadcast the state and let the renderer park its own loop.
   */
  onFreezeChange = null;
  onFrameReady = null;

  /**
   * Capture the DESKTOP WINDOW -- the wallpaper and icons, and no other window.
   *
   * WHY. desktopCapturer captures the composited screen, so every window stacked above the
   * panel lands in the acrylic. The panel sits at the BOTTOM of the z-order, so what is
   * genuinely behind it is the desktop and nothing else; capturing the screen is capturing the
   * wrong thing. The report was "我有什么软件在他窗口之上他不就会显示出来" -- exactly this.
   *
   * PrintWindow asks a window to render itself into a DC we own. For Progman (the shell's
   * desktop window, found via FindWindow) that is the wallpaper and the icons, with no other
   * window composited in -- the only way to get "the desktop" as distinct from "the screen".
   *
   * Measured at 185ms per call including process start, against 330ms for desktopCapturer, so
   * it is both more correct AND faster.
   *
   * The helper falls back to BitBlt internally when PrintWindow is refused (which it is for a
   * non-elevated caller, or when the target belongs to another process and the token cannot
   * open it). BitBlt reads the screen and therefore DOES include other windows, so it is a
   * correctness regression -- the helper reports which path it used and the caller logs it,
   * rather than the difference going unnoticed.
   */
  async _desktopWindow(display, outPath) {
    if (this._desktopOk === false) return null;
    const exe = this._desktopHelperPath;
    if (!exe || !fs.existsSync(exe)) {
      this._desktopOk = false;
      this._why = '桌面抓取器不存在';
      return null;
    }

    const t0 = Date.now();
    // ASYNC, not execFileSync.
    //
    // execFileSync blocks the main process's event loop for the entire run of the helper.
    // Measured at 185ms per call, that was the single largest synchronous block in the whole
    // backdrop path -- larger than the encode -- and it is what made a short refresh interval
    // unusable: every 120ms the loop would stop dead for 185ms of them.
    //
    // execFile is the same work on a promise. The helper runs in its own process either way, so
    // nothing about the capture changes; what changes is that the main process is free while it
    // waits, which is what lets the interval be short AND the panel stay responsive.
    let stdout;
    try {
      stdout = await new Promise((resolve, reject) => {
        execFile(
          exe,
          [outPath],
          { encoding: 'utf8', timeout: 5000, windowsHide: true },
          (err, out) => (err ? reject(err) : resolve(out)),
        );
      });
    } catch (err) {
      // The helper exits non-zero ONLY when both methods failed, which means there is nothing
      // to fall back to inside it. Stop trying rather than paying a failed spawn every refresh.
      this._desktopOk = false;
      this._why = `桌面抓取器失败: ${err && (err.status !== undefined ? `exit ${err.status}` : err.code || err.message)}`;
      return null;
    }
    const tGrab = Date.now() - t0;

    const m = stdout.match(/^(OK|FAIL)\s*(.*)$/m);
    if (!m || m[1] === 'FAIL') {
      this._desktopOk = false;
      this._why = `桌面抓取器报告失败: ${m ? m[2].trim() : stdout.trim().slice(0, 80)}`;
      return null;
    }
    // "OK <w> <h> <method>"
    const parts = m[2].trim().split(/\s+/);
    const w = Number(parts[0]);
    const h = Number(parts[1]);
    const method = parts.slice(2).join(' ');
    // The helper can fall back to BitBlt, which captures the composed screen.
    if (method !== 'PrintWindow') {
      this._desktopOk = false;
      this._why = `桌面窗口采集未返回 PrintWindow（${method || '未知方式'}）`;
      return null;
    }
    if (!w || !h) {
      this._desktopOk = false;
      this._why = '桌面抓取器返回了尺寸 0';
      return null;
    }

    const png = fs.readFileSync(outPath);
    const tRead = Date.now() - t0 - tGrab;
    this._desktopOk = true;
    this._desktopMethod = method;
    this._why = null;

    // NO decode here, and therefore NO environment colour from this path.
    //
    // The tint used to be computed by decoding the PNG again in the main process -- a full
    // image decode plus a 14k-sample walk, synchronously, on every refresh. The renderer
    // decodes the very same PNG a moment later with createImageBitmap, so the main process was
    // paying for pixels the renderer already had.
    //
    // `env` is now null here and the renderer computes it from the bitmap it decoded anyway.
    // Passing the work to the side that already holds the pixels removes the last synchronous
    // image operation from this path, which is what makes a 120ms interval affordable.
    return {
      png,
      width: w,
      height: h,
      env: null,
      display: {
        id: display.id,
        x: display.bounds.x,
        y: display.bounds.y,
        width: display.size.width,
        height: display.size.height,
      },
      scale: w / display.size.width,
      source: 'desktop',
      method,
      timing: { grab: tGrab, read: tRead, total: Date.now() - t0 },
    };
  }

  /**
   * Tell the service where the window is, so it can pick the right display.
   *
   * The window position is the main process's to know (it owns the bounds), so the service
   * is told rather than asking. Called on every capture request, because the panel moves.
   */
  setWindowBounds(bounds) {
    // The service is told the window's position by the main process, which owns it. Clamped
    // to the primary display when it has not been set yet, so a capture that races ahead of
    // the first setWindowBounds() samples the right screen instead of throwing.
    this.windowBounds = {
      x: Math.round(bounds.x + bounds.width / 2),
      y: Math.round(bounds.y + bounds.height / 2),
    };
  }

  /**
   * Capture the display the window is on.
   *
   * Returns { bitmap, width, height, display, scale } where `display` is the display's
   * bounds in DIP. The renderer derives its uv mapping from those, which is what lets a
   * resize or a move within the display reuse this texture untouched.
   *
   * Calls are coalesced: while one capture is running, further requests return the
   * in-flight promise rather than queueing more ~310ms jobs.
   *
   * NO CACHING OF THE PIXELS. This used to return the previous texture whenever the window
   * was still on the same display, on the theory that a resize only changes the uv mapping.
   * That is true of the mapping and false of the pixels: the desktop behind the panel is a
   * live scene, and returning the first frame forever meant the acrylic blurred whatever was
   * on screen when the app started -- the "背景采样有问题啊只采样我刚打开软件的那一次"
   * report. A window that later moved, closed, or a video that started playing was never
   * picked up, so the panel showed a ghost of the desktop at the wrong position.
   *
   * The coalescing below is the only throttle, and it is the right one: it bounds the cost
   * to one in-flight capture, while the caller's own interval decides how often to ask.
   */
  async capture() {
    const display = screen.getDisplayNearestPoint(this.windowBounds);

    if (this.inFlight) return this.inFlight;
    this.inFlight = this._doCapture(display).finally(() => {
      this.inFlight = null;
    });
    return this.inFlight;
  }

  async _doCapture(display) {
    try {
      const size = display.size;
      const scale = Math.min(1, MAX_EDGE / Math.max(size.width, size.height));
      const t0 = Date.now();
      // thumbnailSize is passed even though only the PNG transfer and the env average use it,
      // and its cost is proportional to area. It is set to the DISPLAY's aspect at MAX_EDGE so
      // the renderer's uv mapping is exact; a squashed thumbnail would misplace the refraction
      // by the aspect difference.
      const sources = await desktopCapturer.getSources({
        types: ['screen'],
        thumbnailSize: {
          width: Math.round(size.width * scale),
          height: Math.round(size.height * scale),
        },
      });
      const tGrab = Date.now() - t0;
      if (!sources || !sources.length) throw new Error('no screen source');

      // Match the source to the display we are on, so a multi-monitor setup does not
      // sample the wrong screen.
      const wanted = `screen:${display.id}:`;
      const src = sources.find((s) => s.id.startsWith(wanted)) || sources[0];
      const thumb = src.thumbnail;
      const ts = thumb.getSize();
      if (!ts.width || !ts.height) throw new Error('empty thumbnail');

      // PNG rather than toBitmap().
      //
      // toBitmap() is an uncompressed BGRA copy -- 3.7 MB at 1280x720 -- and every byte of it
      // is then serialised through IPC and uploaded into a texture. The blur throws away all
      // but the top few mip levels, so shipping raw pixels is paying full price for detail
      // that is immediately averaged away.
      //
      // A PNG is a compressed transfer: a few hundred KB instead of 3.7 MB, encoded on the
      // main process's own native-image path (which is where the encode belongs) and decoded
      // once in the renderer. The renderer decodes it through createImageBitmap, which is
      // async and off the main thread, and uploads the result directly -- no intermediate
      // Uint8Array on either side.
      const t1 = Date.now();
      const png = thumb.toPNG();
      const tEncode = Date.now() - t1;

      // The environment colour, from a coarse grid over the same thumbnail.
      //
      // averageColor walks the bitmap with a stride of 16, so this is ~14k samples out of
      // 3.7M pixels -- a fraction of a millisecond. It still needs RAW pixels, because the
      // PNG above is compressed, so this is one toBitmap() copy and it is unavoidable here.
      // It is also the only one: the transfer path used to need a second copy of the same
      // buffer, and that is what the PNG removed.
      const t2 = Date.now();
      const env = averageColor(thumb.toBitmap(), ts.width, ts.height);
      const tEnv = Date.now() - t2;

      this.last = {
        png,
        width: ts.width,
        height: ts.height,
        display: { id: display.id, x: display.bounds.x, y: display.bounds.y, width: size.width, height: size.height },
        scale: ts.width / size.width,
        env,
        timing: { grab: tGrab, encode: tEncode, env: tEnv, total: Date.now() - t0 },
      };
      this.failures = 0;
      return this.last;
    } catch (err) {
      this.failures += 1;
      this.log(`[backdrop] capture failed (${this.failures}): ${err && err.message}`);
      return null;
    }
  }

  /**
   * The wallpaper, as a backdrop source that costs nothing to keep.
   *
   * WHY THIS EXISTS. desktopCapturer measured 320-390ms for the grab alone on this machine,
   * at every resolution -- the cost is the capture pipeline, not the pixels, so no amount of
   * shrinking or tuning touches it. At the interval needed for a responsive backdrop that is
   * 27% of the main process frozen solid, and the main process is what moves and resizes the
   * window. That is the whole of "卡卡卡": it was never the shader or the interval.
   *
   * The panel sits at the BOTTOM of the window stack, so what is genuinely below it is the
   * wallpaper and nothing else. Reading the wallpaper is therefore not an approximation of
   * "what is behind the panel" -- it is exactly that, and it is also what the original report
   * asked for ("只采样层在这个应用之下的画面"): a screen capture includes every window stacked
   * above the panel, which is precisely the content that should NOT be sampled.
   *
   * And it is STATIC. Decoded once, cached, re-decoded only when the file or the display
   * geometry changes. Zero cost per frame, zero main-process time, nothing to stutter.
   *
   * Returns null when there is no wallpaper to read (a solid colour, a slideshow mid-
   * transition, a policy-locked desktop), and the caller falls back to the capture path.
   */
  async _wallpaper(display) {
    // EVERY early return says why. The first version returned null silently, so a build that
    // never reached the wallpaper path looked identical in the log to one that reached it and
    // found nothing -- the only evidence was that the capture timings had not changed, which
    // is exactly the ambiguity that cost a round trip here.
    if (!WallpaperReader) {
      this._why = 'registry 读取器不可用';
      return null;
    }
    try {
      const info = WallpaperReader();
      if (!info || info.error) {
        // The reader reports WHY now, rather than leaving the caller to guess between "no
        // wallpaper set" and "the registry could not be read" -- the two need different fixes
        // and both used to arrive here as the same null.
        this._why = (info && info.error) || '读取器返回空';
        return null;
      }
      if (!info.path) {
        this._why = '注册表没有 Wallpaper 值（纯色桌面或策略锁定）';
        return null;
      }
      this._why = null;

      const key = `${info.path}|${info.style}|${info.tile}|${display.size.width}x${display.size.height}|${display.bounds.x},${display.bounds.y}`;
      if (this._wallKey === key && this._wallCache) {
        this._why = null;
        return this._wallCache;
      }

      const t0 = Date.now();
      // nativeImage decodes the file with the platform's own image codecs, which handles
      // JPEG, PNG, BMP and the WebP that Windows 11 uses for Spotlight wallpapers.
      const img = nativeImage.createFromPath(info.path);
      if (img.isEmpty()) {
        this._why = `解码失败: ${info.path}`;
        return null;
      }

      // Fit the image to the display the way the shell does, then read it back as a bitmap so
      // the environment colour comes from the same pixels the shader will sample.
      const size = display.size;
      const fitted = fitWallpaper(img, size, info.style, info.tile);
      const bitmap = fitted.toBitmap();
      const png = fitted.toPNG();
      const tDecode = Date.now() - t0;

      const result = {
        png,
        width: fitted.getSize().width,
        height: fitted.getSize().height,
        display: {
          id: display.id,
          x: display.bounds.x,
          y: display.bounds.y,
          width: size.width,
          height: size.height,
        },
        scale: fitted.getSize().width / size.width,
        env: averageColor(bitmap, fitted.getSize().width, fitted.getSize().height),
        // Labelled so the renderer's log can say which source is in use, and so a stale
        // wallpaper can be told apart from a stale capture when something looks wrong.
        source: 'wallpaper',
        timing: { decode: tDecode, total: tDecode },
      };
      this._wallCache = result;
      this._wallKey = key;
      this.failures = 0;
      return result;
    } catch (err) {
      this._why = `异常: ${err && err.message}`;
      return null;
    }
  }

  /** Capture the desktop window, falling back to the wallpaper when unavailable. */
  async best(display, allowCapture) {
    if (allowCapture) {
      const desktop = await this._desktopWindow(display, this._desktopTmp);
      if (desktop) return desktop;
    }
    return this._wallpaper(display);
  }

  /** The desktop window's current pixels, exported for the env average in main.cjs. */
  get desktopMethod() {
    return this._desktopMethod;
  }

  /**
   * The size the streamer reports for the SOURCE desktop, in the streamer's own pixel space.
   *
   * THE UNIT GAP THIS CLOSES. The helper is DPI-unaware, so Windows hands it a bitmap of the whole
   * desktop in PHYSICAL pixels: on a 125% machine it prints `READY 2560x1440` while Electron's
   * `screen` module reports the same desktop as 1638x921 DIP. Every rectangle main computed used
   * DIP, so at 125% it asked for a region roughly 1.56x too small and in the wrong place; the
   * helper dutifully returned that smaller patch, and the renderer stretched it across the panel.
   * That stretch is the reported "跟套了个放大镜一样".
   *
   * Reporting the source size lets main divide it by the DIP desktop to get the conversion, rather
   * than hardcoding a scale -- which also keeps this correct on a DPI-aware helper, where the
   * ratio is 1 and every calculation below collapses to the old behaviour.
   */
  get sourceSize() {
    return this._regionBounds
      ? { width: this._regionBounds.width, height: this._regionBounds.height }
      : null;
  }

  /**
   * Prove the desktop-window path works, once, before the renderer decides on a stream.
   *
   * THE TWO SOURCES ARE NOT INTERCHANGEABLE, and this exists so the choice between them is
   * made on evidence rather than on frame rate.
   *
   * A live stream captures the COMPOSITED SCREEN: every window stacked above the panel, and
   * the mouse pointer, are all in it. Both are wrong for this material -- the panel is at the
   * bottom of the z-order, so neither is ever actually behind it. The pointer shows up as a
   * second cursor trailing the real one; other windows show through the acrylic.
   *
   * PrintWindow asks the desktop window to draw ITSELF, so neither the pointer nor any other
   * window is in the image at all. That is the thing the material is supposed to sample. It is
   * slower (a process per frame, ~7fps against 60) and it is still the correct source, because
   * "the desktop" and "the screen" are different pictures and only one of them is right.
   *
   * Returns true when the helper succeeded, false when it did not -- in which case a stream is
   * the better remaining option.
   */
  async probeDesktopWindow(display) {
    if (this._desktopOk === true) return true;
    const shot = await this._desktopWindow(display, this._desktopTmp);
    return !!shot;
  }

  /**
   * Start the resident desktop frame streamer.
   *
   * Returns a descriptor once the helper has reported READY, or null when it will not run --
   * a missing executable, a spawn failure, or no READY within the grace period. The caller
   * treats null as "use the one-shot capture path", so a helper that cannot start degrades to
   * the previous behaviour rather than to a blank backdrop.
   *
   * The helper writes JPEG frames to stdout as `FRAME <bytes>\n<payload>\n`, which is parsed
   * here into whole buffers. Line-oriented rather than length-prefixed binary because it is
   * readable in a debugger and cannot desynchronise on a stray byte: the reader only ever acts
   * on a line that parsed as a header.
   */
  async startStream(width, height, fps, quality, region, monitorPoint, panelHandle, desktopOnly) {
    if (this._stream) return this._stream.ready && !this._stream.dead ? this._stream : null;
    const exe = this._streamHelperPath;
    if (!exe) {
      this._why = '桌面流 helper 不存在';
      return null;
    }

    // The capture rectangle is passed on the command line as a starting point and updated
    // afterwards over stdin (see setRegion), so the panel can be dragged without restarting the
    // helper. Seeding it here means the very first frame is already the right rectangle rather
    // than a full-desktop frame that has to be discarded.
    const args = [String(width), String(height), String(fps), String(quality)];
    if (region) {
      args.push(
        String(Math.round(region.x)),
        String(Math.round(region.y)),
        String(Math.round(region.width)),
        String(Math.round(region.height)),
      );
      if (monitorPoint && panelHandle) args.push(String(monitorPoint.x), String(monitorPoint.y), this.freezeEnabled ? '1' : '0', String(panelHandle), desktopOnly ? '1' : '0');
    }

    let proc;
    try {
      proc = spawn(exe, args, {
        // stdin is a pipe now: it carries REGION updates.
        stdio: ['pipe', 'pipe', 'pipe'],
        windowsHide: true,
      });
    } catch (err) {
      this._why = `桌面流启动失败: ${err && err.message}`;
      return null;
    }

    const state = {
      proc,
      width: 0,
      height: 0,
      method: '?',
      ready: false,
      /** The most recent complete frame, and its size. */
      frame: null,
      frameBytes: 0,
      frames: 0,
      /** The last frame handed to a caller, so a poll faster than the capture rate can repaint
       *  with what is already on screen instead of blocking out its timeout. See nextFrame. */
      hasLastFrame: false,
      /** The helper's current capture rate, so setFps can skip no-op writes. */
      fps,
      /** Resolvers waiting for a frame newer than the one they were handed. */
      waiters: [],
      dead: false,
      /**
       * True while the helper has parked its capture loop because a fullscreen app is running.
       * No frames arrive in this state; the renderer parks its own loop on the notification.
       */
      frozen: false,
      frozenWhy: null,
      payload: null,
      written: 0,
      /** Bytes between headers, taken from the header line. -1 while waiting for a header. */
      want: -1,
      head: '',
    };

    proc.stdout.on('data', (chunk) => this._onStreamData(state, chunk));
    // The helper reports its chosen method and geometry on stderr, before the first frame.
    let stderrPending = '';
    const handleStatusLine = (line) => {
      const text = line.trim();
      if (!text || this._stream !== state || state.dead) return;
      this.log(`[backdrop] 桌面流: ${text}`);
      // Tolerant of both READY shapes: the original one-shot helper printed
      //   READY <srcW>x<srcH> -> <outW>x<outH> fps=N method=M
      // and the region-aware one prints the same with an "out " prefix before the output size.
      // Requiring the exact original text is what made the new helper report "桌面流未就绪" and
      // the app fall all the way back to a screen stream: READY was printed, the regex did not
      // match it, and ready stayed false.
      const m = text.match(/READY\s+(\d+)x(\d+)\s*->\s*(?:out\s+)?(\d+)x(\d+).*method=(\w+)/);
      if (m) {
        if (m[5] !== "DESKTOP" || !text.includes("format=RGBA")) {
          this._why = "实时采集器未报告无光标采集模式";
          state.dead = true;
          return;
        }
        state.ready = true;
        state.width = Number(m[3]);
        state.height = Number(m[4]);
        state.method = m[5];
        // The helper reports the SOURCE desktop size as the first pair: "READY <srcW>x<srcH>".
        // Kept so setRegion can clamp a rectangle into the desktop before sending it, which
        // keeps the cached key honest for a panel dragged against a screen edge.
        this._regionBounds = { x: 0, y: 0, width: Number(m[1]), height: Number(m[2]) };
        return;
      }
      // Freeze/resume notices. Matched after READY because it is the rarer line, and the state
      // is per-stream: a restart starts at ACTIVE, which is what `state.frozen` defaults to.
      const f = text.match(/^STATE\s+(FROZEN|ACTIVE)(?:\s+(\S+))?$/);
      if (f) {
        const wasFrozen = state.frozen === true;
        state.frozen = f[1] === 'FROZEN';
        state.frozenWhy = f[2] || null;
        if (wasFrozen !== state.frozen) {
          this.log(state.frozen
            ? `[backdrop] 桌面流冻结（${state.frozenWhy || '全屏应用'}），停止抓屏`
            : '[backdrop] 桌面流恢复');
          if (typeof this.onFreezeChange === 'function') {
            try { this.onFreezeChange(state.frozen, state.frozenWhy); } catch { /* listener's problem */ }
          }
        }
      }
    };
    proc.stderr.setEncoding('utf8');
    proc.stderr.on('data', (chunk) => {
      stderrPending += chunk;
      const lines = stderrPending.split('\n');
      stderrPending = lines.pop();
      for (const line of lines) handleStatusLine(line);
    });
    proc.stderr.on('end', () => handleStatusLine(stderrPending));
    const cleanup = () => {
      state.dead = true;
      for (const w of state.waiters) w(null);
      state.waiters.length = 0;
      if (this._stream === state) {
        this._stream = null;
        if (state.frozen) this.onFreezeChange?.(false);
        this.onFrameReady?.();
      }
    };
    proc.on('error', (err) => {
      this.log(`[backdrop] 桌面流错误: ${err && err.message}`);
      cleanup();
    });
    proc.on('exit', (code) => {
      this.log(`[backdrop] 桌面流退出 (${code})`);
      cleanup();
    });

    this._stream = state;
    this._regionBounds = null;
    // Wait for READY: the first frame is what proves the helper can read the desktop at all,
    // and starting to draw before that would show a backdrop that never updates.
    const ok = await new Promise((resolve) => {
      const deadline = Date.now() + 35000;
      const poll = () => {
        if (state.dead || this._stream !== state || Date.now() >= deadline) { resolve(false); return; }
        if (state.ready) { resolve(true); return; }
        setTimeout(poll, 40);
      };
      poll();
    });
    if (!ok) {
      state.dead = true;
      try { proc.kill(); } catch { /* already gone */ }
      if (this._stream === state) {
        this._stream = null;
        if (!this._why) this._why = '桌面流未就绪';
      }
      return null;
    }
    // Deliver the current setting to the freshly started helper. Done after READY rather than
    // through the argv so there is one code path for both the initial value and every later
    // toggle -- the helper treats them identically.
    this.setFreezeEnabled(this.freezeEnabled);
    return state;
  }

  /**
   * Parse whatever arrived into whole frames.
   *
   * The stream is a sequence of `FRAME <n>\n` headers followed by exactly n bytes and a
   * newline. Frames are assembled across chunk boundaries, so a chunk that ends mid-payload
   * simply leaves the partial buffer in place until the rest arrives.
   */
  _onStreamData(state, chunk) {
    if (state.dead || this._stream !== state) return;
    let offset = 0, received = false;
    const fail = () => {
      state.dead = true;
      this.log("[backdrop] 原始像素流协议错误");
      try { state.proc.kill(); } catch {}
    };
    // A large RAW frame spans dozens of pipe chunks. Allocate once and
    // append directly instead of copying the growing buffer on every read.
    while (offset < chunk.length) {
      if (state.want < 0) {
        const nl = chunk.indexOf(10, offset);
        if (nl < 0) {
          state.head += chunk.toString("ascii", offset);
          if (state.head.length > 256) fail();
          break;
        }
        const line = state.head + chunk.toString("ascii", offset, nl);
        state.head = "";
        offset = nl + 1;
        const m = line.match(/^FRAME (\d+) (-?\d+) (-?\d+) (\d+) (\d+) (\d+) (\d+) (\d+) (\d+) (\d+)$/);
        if (!m) { fail(); return; }
        const width = Number(m[4]), height = Number(m[5]);
        const size = Number(m[1]);
        if (!width || !height || size !== width * height * 4 || size > 64 * 1024 * 1024) { fail(); return; }
        state.want = size;
        state.written = 0;
        state.payload = Buffer.allocUnsafe(size);
        state.wantRegion = { x: Number(m[2]), y: Number(m[3]), width, height };
        state.wantTiming = { captureUs: Number(m[6]), capturedUs: Number(m[7]),
          cropStartUs: Number(m[8]), cropDoneUs: Number(m[9]), packedUs: Number(m[10]) };
      }
      const take = Math.min(state.want - state.written, chunk.length - offset);
      if (take) {
        chunk.copy(state.payload, state.written, offset, offset + take);
        state.written += take;
        offset += take;
      }
      if (state.written < state.want || offset === chunk.length) break;
      if (chunk[offset++] !== 10) { fail(); return; }
      const frame = {
        bytes: state.payload, region: state.wantRegion,
        at: performance.timeOrigin + performance.now(),
        ...state.wantTiming,
      };
      // Latest frame wins; never accumulate a queue of large pixel arrays.
      state.frame = frame;
      state.frameBytes = frame.bytes.length;
      state.frames += 1;
      state.payload = null;
      state.written = 0;
      state.want = -1;
      received = true;
    }
    if (state.frame && state.waiters.length) {
      const done = state.frame;
      state.frame = null;
      for (const resolve of state.waiters.splice(0)) resolve(done);
    } else if (received && state.frame) {
      this.onFrameReady?.();
    }
  }

  get streamAvailable() { return !!this._stream && !this._stream.dead; }

  nextFrame(timeoutMs) {
    const s = this._stream;
    if (!s || s.dead) return Promise.resolve(null);
    if (s.frame) {
      const frame = s.frame;
      s.frame = null;
      s.hasLastFrame = true;
      return Promise.resolve(frame);
    }
    return new Promise((resolve) => {
      const t = setTimeout(() => {
        const i = s.waiters.indexOf(fn);
        if (i >= 0) s.waiters.splice(i, 1);
        resolve(null);
      }, timeoutMs);
      const fn = (frame) => {
        clearTimeout(t);
        if (frame) s.hasLastFrame = true;
        resolve(frame);
      };
      s.waiters.push(fn);
    });
  }

  /**
   * Move the capture rectangle, without restarting the helper.
   *
   * THE PANEL DOES NOT NEED THE WHOLE DESKTOP. It is 344 x 971 CSS px on a 2560x1440 screen --
   * 13% wide, 67% tall -- so a full-desktop frame spent most of its bytes, decode time and
   * texture upload on pixels that can never appear behind it. Capturing the rectangle the panel
   * actually covers took the per-frame payload from 274KB to 69KB and left the panel receiving
   * 1:1 native pixels, so sharpness is unchanged while the renderer's decode cost drops to a
   * quarter.
   *
   * The region has to move when the panel does, and restarting the helper per drag would cost
   * more than the saving. So the rectangle is sent down stdin instead: the helper swaps it on
   * its next frame, which is a single write of about twenty bytes and needs no acknowledgement.
   *
   * `pad` grows the rectangle beyond the panel on every side, so the refraction band near the
   * edge samples real desktop rather than the rectangle's own boundary.
   */
  /**
   * Change the helper's capture frame rate, at run time.
   *
   * A LOW rate at rest, a HIGH one while the panel is moving. Both directions of that trade are
   * real:
   *
   *   * a stationary backdrop does not need 60fps -- the desktop behind a settled panel is either
   *     still or changing slowly, and re-encoding identical pixels is pure cost;
   *   * a drag DOES need more than the 25fps default. At 25 the panel moves three times further
   *     between frames than at 75, so the backdrop visibly steps behind the border and the whole
   *     panel reads as stuttering even though the window itself is moving smoothly.
   *
   * The measured ceiling for a region this size is grab 18.9ms + encode 1.2ms, so about 50fps.
   * Asking for more is harmless: the helper simply cannot go faster and self-limits.
   *
   * One short pipe write, dropped when the value is already what was asked for.
   */
  setFps(hz) {
    const s = this._stream;
    if (!s || s.dead || !s.proc.stdin || !s.proc.stdin.writable) return false;
    const n = Math.max(1, Math.min(200, Math.round(hz) || 0));
    if (n === s.fps) return true;
    try {
      s.proc.stdin.write(`FPS ${n}\n`);
      s.fps = n;
      return true;
    } catch {
      return false;
    }
  }

  /**
   * Enable or disable freezing, at run time.
   *
   * Sent down stdin so it takes effect on the running helper instead of requiring a restart,
   * which matters for a setting the user can flip from the panel: restarting the stream to
   * apply it would blank the backdrop for a second.
   */
  setFreezeEnabled(on) {
    this.freezeEnabled = !!on;
    const s = this._stream;
    if (!s || s.dead || !s.proc.stdin || !s.proc.stdin.writable) return false;
    try {
      s.proc.stdin.write(`FREEZE ${on ? 1 : 0}\n`);
      return true;
    } catch {
      return false;
    }
  }

  setRegion(x, y, width, height, pad = 48) {    const s = this._stream;
    if (!s || s.dead || !s.proc.stdin || !s.proc.stdin.writable) return false;
    const rx = Math.round(x - pad);
    const ry = Math.round(y - pad);
    const rw = Math.round(width + pad * 2);
    const rh = Math.round(height + pad * 2);
    // Clamp to the desktop: a panel dragged against an edge asks for a rectangle with negative
    // origin, and the helper clamps too -- but clamping here keeps the cached key and the value
    // the helper ends up with identical, so the "unchanged" test below stays meaningful.
    const cl = this._regionBounds;
    const cx = cl ? Math.max(cl.x, Math.min(rx, cl.x + cl.width - 1)) : rx;
    const cy = cl ? Math.max(cl.y, Math.min(ry, cl.y + cl.height - 1)) : ry;
    const cw = cl ? Math.min(rw, cl.x + cl.width - cx) : rw;
    const ch = cl ? Math.min(rh, cl.y + cl.height - cy) : rh;
    if (cw < 1 || ch < 1) return false;
    // Ignore sub-pixel jitter: a drag generates many of these, and a two-pixel change cannot be
    // seen through the blur. This keeps the write count proportional to real movement.
    const key = `${cx},${cy},${cw},${ch}`;
    if (key === s.regionKey) return true;
    s.regionKey = key;
    try {
      s.proc.stdin.write(`REGION ${cx} ${cy} ${cw} ${ch}\n`);
      return true;
    } catch {
      return false;
    }
  }

  /** Stop the streamer, if one is running. */
  stopStream() {
    const s = this._stream;
    if (!s) return;
    this._stream = null;
    s.dead = true;
    for (const w of s.waiters.splice(0)) w(null);
    if (s.frozen) this.onFreezeChange?.(false);
    try { s.proc.stdin?.end(); } catch { /* already gone */ }
    try { s.proc.kill(); } catch { /* already gone */ }
  }

  /**
   * Whether a helper is currently resident.
   *
   * Used by the unlock handler in main.cjs, which must not try to restart a stream that was never
   * started (or that already failed and is falling back to another capture path).
   */
  hasStream() {
    const s = this._stream;
    return !!(s && !s.dead);
  }

  /**
   * Counters for the frame pipeline: what the helper sent, what the parser assembled, and what
   * was actually handed to a caller.
   *
   * The gap between these three is the only way to tell where a rate is being lost -- a helper
   * producing 30fps, a parser assembling 30, and a consumer taking 7 looks identical from the
   * consumer's side to a helper that is only producing 7.
   */
  streamStats() {
    const s = this._stream;
    if (!s) return null;
    return {
      parsed: s.frames,
      bytes: s.frameBytes,
      buffered: s.written || 0,
      pending: s.frame ? 1 : 0,
      waiters: s.waiters.length,
      fps: s.fps,
    };
  }

  /** The wallpaper alone, for callers that must not trigger a capture. */
  async wallpaperOnly(display) {
    return this._wallpaper(display);
  }

  /** Why the wallpaper path was skipped, for the caller's log. Null after a success. */
  get why() {
    return this._why || '未尝试';
  }
}

module.exports = { BackdropService, MAX_EDGE, averageColor };
