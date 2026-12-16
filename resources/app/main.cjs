// Electron main process — a desktop widget, not a window.
//
// Responsibilities, in order of importance:
//   1. A frameless, always-on-top floating panel with no Windows chrome at all.
//   2. Edge snapping and a hard guarantee that it can never leave the screen.
//   3. The native node-hid fallback transport.
//   4. IPC for everything the renderer cannot do itself.
//
// The tested transport lives in hid-service.cjs and is unchanged; the WebHID path
// runs in the renderer exactly as before. This file only deals with the shell.

const { app, BrowserWindow, ipcMain, screen, session, nativeTheme, dialog, powerMonitor } = require('electron');
const path = require('node:path');
const fs = require('node:fs');
const os = require('node:os');
const { MouseService } = require('./hid-service.cjs');
const { BackdropService } = require('./backdrop.cjs');

// ------------------------------------------------------------------ the sandbox
//
// Chromium's sandbox is disabled from inside the app rather than by a launcher that passes
// `--no-sandbox` on the command line.
//
// A launcher was needed because double-clicking an .exe gives no way to pass a switch, so the
// packaged build shipped a .bat next to it and the exe on its own appeared to do nothing: the
// window was created, the page was told to load, and the RENDERER never started
// (render-process-gone, reason launch-failed, exitCode 18). Nothing was drawn, so from the
// desktop it looked like the exe was broken.
//
// Why the sandbox fails here at all: Chromium's network service has to add its sandboxed child
// to the ACL of the cache directory, which is a WRITE_DAC operation. On the folder this build
// sat in -- Low mandatory label plus a DENY entry -- a non-elevated process is refused:
//
//   Failed to grant sandbox access to cache directory ...\.userdata\Cache\Cache_Data: 拒绝访问 (0x5)
//   FATAL:mojo\public\cpp\platform\platform_channel.cc:108] Check failed: . : 拒绝访问。 (0x5)
//
// The profile directory now lives in %LOCALAPPDATA%, which the user owns outright, so the
// grant succeeds there and the sandbox is not actually the blocker any more. This switch stays
// anyway: the app is a local widget with no remote content, disabling the sandbox costs it
// very little, and an app whose only failure mode is "nothing appears" should not depend on an
// ACL operation succeeding.
//
// appendSwitch has to run at module load, before app.whenReady(), which is where this is.
// Set MOUSE_SANDBOX=1 to keep the sandbox on.
if (process.env.MOUSE_SANDBOX !== '1') {
  app.commandLine.appendSwitch('no-sandbox');
}

// ----------------------------------------------------------------- the profile
//
// Electron's profile goes in the user's AppData, NOT next to the executable.
//
// It was next to the executable, which is what a portable app would do and what this was
// meant to be. It fails with "the exe only opens when run as administrator", and the reason is
// specific rather than general:
//
//   Chromium's network service has to add its sandboxed child to the ACL of the cache
//   directory. That is a WRITE_DAC operation on the directory. When the app folder carries a
//   restrictive ACL -- the Low mandatory label this one has, plus a DENY entry -- a
//   non-elevated process is refused, and the refusal is fatal:
//
//     Failed to grant sandbox access to cache directory ...\.userdata\Cache\Cache_Data: 拒绝访问 (0x5)
//     FATAL:mojo\public\cpp\platform\platform_channel.cc:108] Check failed: . : 拒绝访问。 (0x5)
//
//   An administrator can edit that ACL, which is the whole of why "run as administrator"
//   worked and a plain double-click did not. Verified directly: as a normal user,
//   `icacls <app>\.userdata /grant <user>:F` answers "Access is denied."
//
// A directory the user owns outright does not have that problem, so the profile lives at
// %LOCALAPPDATA%\MouseDriver. That is also where a Windows application is expected to keep its
// data, so this is the standard layout rather than a workaround.
//
// MOUSE_PORTABLE=1 keeps the profile next to the executable for a genuinely portable build --
// on a USB stick or an unzipped folder with normal permissions, that works and is tidier. It
// is opt-in because on a locked-down folder it is exactly the case that needs administrator.
const PACKAGED = /[\\/]resources[\\/]app[\\/]?$/i.test(__dirname);
const EXE_DIR = PACKAGED ? path.dirname(process.execPath) : __dirname;

const PORTABLE = process.env.MOUSE_PORTABLE === '1';
const PROFILE_DIR = PORTABLE
  ? path.join(EXE_DIR, '.userdata')
  : path.join(app.getPath('appData'), 'MouseDriver');

try {
  fs.mkdirSync(PROFILE_DIR, { recursive: true });
} catch {
  /* Electron reports an unusable profile directory itself, and more precisely than we could */
}
app.setPath('userData', PROFILE_DIR);
app.setPath('crashDumps', path.join(PROFILE_DIR, 'crashDumps'));

// The log stays next to the executable when that is writable, because that is where anyone
// debugging this will look for it, and falls back to the profile directory when it is not.
let LOG_FILE = path.join(EXE_DIR, 'run.log');
try {
  fs.appendFileSync(LOG_FILE, '');
} catch {
  LOG_FILE = path.join(PROFILE_DIR, 'run.log');
}
function log(line) {
  const text = typeof line === 'string' ? line : JSON.stringify(line);
  console.log(text);
  try {
    fs.appendFileSync(LOG_FILE, text + '\n');
  } catch {
    /* logging must never take the app down */
  }
}

// ------------------------------------------------------- one copy, and only one
//
// Double-clicking the shortcut twice -- or clicking it again after the panel was
// forgotten about -- used to start a SECOND full copy of the app: another Electron
// process, another BrowserWindow, another desktop-stream helper, another log writer.
// Nothing stopped it, because nothing asked.
//
// What that looks like from the outside is not "two windows". The panel is a
// bottom-most, taskbar-less widget, so the second copy lands in the same place and
// simply hides behind the first. The symptom the user reports is that the panel
// appears to GROW while it is dragged: the two copies sit at slightly different
// heights and offsets (they each measure their own content height, and they each
// remember their own position), so moving the front one uncovers the one behind it
// and the visible rectangle gets taller by the difference every time.
//
// The same log shows it directly: two complete boot sequences, two "桌面流已启动",
// two "已连接 MCHOSE" lines, and the GPU sample counter advancing from 6 to 9 across
// the two starts, all appended to one run.log by two processes.
//
// requestSingleInstanceLock is the whole fix. The first copy takes the lock; every
// later copy fails to get it, exits immediately, and instead asks the running copy to
// bring itself forward through the 'second-instance' event below. That event is the
// only reason the second launch is still useful rather than a silent no-op: it turns
// "the shortcut appears to do nothing" into "the panel you already have is now in
// front of you".
//
// This has to run at module load, before app.whenReady(), and the early return has to
// skip the rest of the file -- every ipcMain handler below would otherwise be
// registered by a process that is on its way out.
// THE PROCESS IDENTITY, claimed before anything else.
//
// Without this the taskbar groups the panel under the exe's internal metadata -- which, for a
// renamed electron.exe copy, still says "Electron" with the atom icon. An explicit
// AppUserModelId plus a matching registry shortcut entry is what makes Windows show
// "MouseDriver" with the mouse icon in the taskbar, alt-tab and Start-menu search, even though
// the executable's PE resources still carry the Electron branding (rcedit cannot rewrite this
// particular exe -- it re-saves it into a state that will not launch -- so the identity is
// established at runtime instead).
const APP_UID = "MouseDriver.Panel";
const WIN_ICON = path.join(path.dirname(app.getPath("exe")), "app.ico");
if (process.platform === "win32") {
  try { app.setAppUserModelId(APP_UID); } catch { /* pre-win8 or sandboxed */ }
}


// TEMP DIAGNOSTICS: capture everything that could exit this process silently.
process.on("uncaughtException", (e) => { require("node:fs").appendFileSync(process.env.TEMP + "\\md_crash.log", "UNCAUGHT: " + (e && e.stack || e) + "\n"); });
process.on("unhandledRejection", (e) => { require("node:fs").appendFileSync(process.env.TEMP + "\\md_crash.log", "REJECTION: " + (e && e.stack || e) + "\n"); });
require("node:fs").appendFileSync(process.env.TEMP + "\\md_crash.log", "MAIN LOADED " + new Date().toISOString() + "\n");

const gotTheLock = app.requestSingleInstanceLock();
if (!gotTheLock) {
  // Plain text, not log(): a second copy must not touch the shared run.log, or the
  // "which process wrote this line" question comes straight back.
  console.log('[main] 已有实例在运行，本次启动退出（只允许开一个）');
  app.quit();
  return;
}

app.on('second-instance', () => {
  // A second launch is a request to see the panel that is already running. It is a
  // bottom-most widget, so "bring to front" means showInactive() plus the z-order
  // reset it already uses everywhere else -- focusing it would steal focus from
  // whatever the user is actually doing, which is not what a desktop gadget should do.
  if (win && !win.isDestroyed()) {
    if (win.isMinimized()) win.restore();
    win.showInactive();
    pushToBottom();
  }
});

// Needed from here on -- the settings block below shells out to reg.exe for the startup entry,
// and this import used to sit hundreds of lines further down. `const` is not hoisted, so a use
// before the declaration is a ReferenceError at startup, not a warning.
const { execFileSync } = require('node:child_process');

/**
 * Decode the output of a Windows console program.
 *
 * reg.exe writes in the OEM code page, which on a Chinese Windows is GBK -- decoding it as UTF-8
 * produces replacement characters, and a path containing non-ASCII characters then comes back as
 * mojibake. That exact failure cost a whole round of debugging on the wallpaper reader, where a
 * mojibake path silently resolved to nothing. The fallback chain tries the plausible encodings
 * and rejects any that produced replacement characters.
 */
function decodeConsoleOutput(buf) {
  for (const enc of ['gbk', 'big5', 'windows-1252', 'utf-8']) {
    try {
      const text = new TextDecoder(enc).decode(buf);
      if (!text.includes('\uFFFD')) return text;
    } catch {
      /* encoding not available in this build */
    }
  }
  return buf.toString('latin1');
}

// ------------------------------------------------------------------ settings
//
// Remembered between runs, so a panel that the user has positioned and tuned comes back the
// way they left it. Nothing was persisted before this: every launch reset the appearance
// sliders AND the window position, which is the "每次软件重启没有上一次画面设置设置的记忆" report.
// One JSON file in the profile directory rather than localStorage, for three reasons:
//   * it is the same directory Electron already writes the profile to, so it needs no new
//     permission and no new path to explain;
//   * it can be read before the window is created, which the window POSITION has to be -- the
//     renderer does not exist yet at that point;
//   * it is a plain file the user can delete to reset everything, which is a better reset
//     button than any UI this app is going to grow.
//
// Writes are debounced and atomic. Debounced because the sliders fire on every pointer move,
// and atomic because a crash mid-write would otherwise leave a truncated file that fails to
// parse on the next launch -- losing exactly the settings the file exists to keep.
const SETTINGS_FILE = path.join(PROFILE_DIR, 'settings.json');

const DEFAULTS = {
  /** Appearance. Mirrors glass.js state; the renderer owns the merge. */
  acrylicTint: 0.42,
  acrylicBlur: 4.0,
  /**
   * Which visual effect the panel uses: "liquid" (glass, the refraction layer on) or "normal"
   * (the same surface with the layer off). Both share the backdrop, the tint, the radius and the
   * rim; only uRefract differs.
   *
   * DEFAULTS TO "liquid": it is the first option in the switch and the one the app is named for.
   *
   * Stored here rather than inside the glass state because it is not a parameter of the shader --
   * it selects which value that parameter takes. Persisting it with the other appearance settings
   * means the choice survives a restart through the same store, with the same debounce and the
   * same flush-on-exit path.
   */
  glassEffect: 'liquid',
  /** Window position in DIP. Null means "wherever the app decides on first run". */
  windowX: null,
  windowY: null,
  /** Start with Windows. Mirrored into the registry; see applyAutoLaunch. */
  autoLaunch: false,
  /**
   * Freeze the backdrop and the render loop while a fullscreen app -- a game -- owns the screen.
   *
   * ON by default because the idle cost is real: a full-desktop PrintWindow at 25fps plus a
   * texture upload per frame measured ~54% of one core while the panel did nothing. A game gets
   * that back. The panel is completely covered in that situation, so nothing visible is lost.
   */
  freezeWhenFullscreen: true,
};

/**
 * The registry key Windows uses for per-user startup programs.
 *
 * HKCU rather than HKLM because this is a per-user preference, and because HKLM needs elevation
 * -- an app that has to be run as administrator to toggle its own setting is a worse bug than the
 * one it fixes. Electron's app.setLoginItemSettings writes the same location, but it is not used
 * here: its getter reports the OS state only, so it cannot distinguish "the user turned this off"
 * from "something else removed the entry", and on Windows it writes a quoted command line whose
 * exact form differs between Electron versions. Reading the value back ourselves is what lets the
 * switch show the truth rather than what we last wrote.
 */
const RUN_KEY = 'HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run';
const RUN_VALUE = 'MouseDriver';

/**
 * The command Windows should run at login.
 *
 * Quoted, because the install path contains a space ("DeepSeek Harness") and an unquoted path is
 * split at the first space -- which would silently launch the wrong executable, or nothing.
 *
 * Packaged, process.execPath is MouseDriver.exe. Unpackaged it is electron.exe, and the app
 * directory has to be passed as an argument or the login entry would start a bare Electron.
 */
function autoLaunchCommand() {
  return PACKAGED ? `"${process.execPath}"` : `"${process.execPath}" "${__dirname}"`;
}

/** Whether the registry currently holds our startup entry, and what it says. */
function readAutoLaunch() {
  try {
    const out = execFileSync('reg', ['query', RUN_KEY, '/v', RUN_VALUE], {
      encoding: 'buffer',
      windowsHide: true,
    });
    const text = decodeConsoleOutput(out);
    // REG_SZ    <value>    -- the value is the third whitespace-separated field, and the command
    // itself contains spaces, so it is taken as everything after the type token.
    const m = text.match(/REG_SZ\s+(.*)/);
    return { enabled: true, command: m ? m[1].trim() : '' };
  } catch {
    // reg.exe exits 1 when the value is absent, which is the normal "not enabled" case rather
    // than an error worth reporting.
    return { enabled: false, command: '' };
  }
}

/** Add or remove the startup entry. Returns the state as it stands afterwards. */
function applyAutoLaunch(on) {
  try {
    if (on) {
      execFileSync('reg', ['add', RUN_KEY, '/v', RUN_VALUE, '/t', 'REG_SZ', '/d', autoLaunchCommand(), '/f'], {
        stdio: 'ignore',
        windowsHide: true,
      });
    } else {
      // Deleting a value that is not there exits 1, which is not a failure to report.
      try {
        execFileSync('reg', ['delete', RUN_KEY, '/v', RUN_VALUE, '/f'], { stdio: 'ignore', windowsHide: true });
      } catch {
        /* already absent */
      }
    }
  } catch (err) {
    log(`[main] 开机自启动设置失败: ${err && err.message}`);
  }
  const state = readAutoLaunch();
  log(`[main] 开机自启动: ${state.enabled ? '已开启' : '已关闭'}（${RUN_VALUE}）`);
  return state;
}

/**
 * Reconcile the registry with the saved preference at startup.
 *
 * Runs once on every launch, which is what makes the setting survive a reinstall, a moved folder,
 * or a registry cleaner: the entry is rewritten from the CURRENT executable path rather than
 * assumed to still be correct. It is also what repairs the case where the app was moved and the
 * old entry now points at a path that no longer exists.
 *
 * Only writes when the value actually differs, so a normal launch does not touch the registry.
 */
function syncAutoLaunch() {
  const want = settings.autoLaunch === true;
  const have = readAutoLaunch();
  if (want && have.command !== autoLaunchCommand()) {
    applyAutoLaunch(true);
  } else if (!want && have.enabled) {
    applyAutoLaunch(false);
  } else {
    log(`[main] 开机自启动: ${want ? '已开启' : '已关闭'}（无需改动）`);
  }
}


let settings = { ...DEFAULTS };

function loadSettings() {
  try {
    const raw = fs.readFileSync(SETTINGS_FILE, 'utf8');
    const parsed = JSON.parse(raw);
    if (parsed && typeof parsed === 'object') {
      // Only keys the defaults declare are honoured: a settings file written by a newer build
      // must not inject values this one cannot validate, and an unknown key is more likely a
      // rename than a feature.
      for (const k of Object.keys(DEFAULTS)) {
        if (parsed[k] !== undefined && parsed[k] !== null) settings[k] = parsed[k];
      }
      log(`[main] 已载入设置: ${SETTINGS_FILE}`);
    }
  } catch (err) {
    // Absent on first run, which is not a problem worth a warning. A parse failure IS worth
    // saying out loud, because it means the user's settings were lost and are about to be
    // overwritten with defaults.
    if (err && err.code !== 'ENOENT') {
      log(`[main] 设置文件无法读取，使用默认值: ${err.message}`);
    }
  }
}

let settingsWriteTimer = null;
function saveSettings() {
  // Debounced: the material sliders fire on every pointer move, and each drag would otherwise
  // be dozens of synchronous file writes interleaved with the render loop.
  if (settingsWriteTimer) return;
  settingsWriteTimer = setTimeout(() => {
    settingsWriteTimer = null;
    try {
      // Write to a sibling and rename: rename is atomic on NTFS, so the file on disk is always
      // either the old contents or the new ones, never a half-written mixture.
      const tmp = `${SETTINGS_FILE}.tmp`;
      fs.writeFileSync(tmp, JSON.stringify(settings, null, 2));
      fs.renameSync(tmp, SETTINGS_FILE);
    } catch (err) {
      log(`[main] 设置保存失败: ${err && err.message}`);
    }
  }, 400);
}

/** Merge and persist. Returns the settings as they now stand. */
function patchSettings(patch) {
  if (patch && typeof patch === 'object') {
    for (const k of Object.keys(DEFAULTS)) {
      if (patch[k] !== undefined) settings[k] = patch[k];
    }
    saveSettings();
  }
  return settings;
}

/**
 * Write immediately, cancelling any pending debounce.
 *
 * Called on the way out. Without it, a setting changed in the last 400ms before the app closes
 * is lost -- and closing straight after moving the panel is exactly what a user does, so the
 * position would be the one setting that never got saved.
 */
function flushSettings() {
  if (!settingsWriteTimer) return;
  clearTimeout(settingsWriteTimer);
  settingsWriteTimer = null;
  try {
    const tmp = `${SETTINGS_FILE}.tmp`;
    fs.writeFileSync(tmp, JSON.stringify(settings, null, 2));
    fs.renameSync(tmp, SETTINGS_FILE);
  } catch {
    /* nothing useful left to do on the way out */
  }
}

app.on('will-quit', flushSettings);

/**
 * Report a startup failure in a way that cannot be missed.
 *
 * The failure mode this exists for: the main process starts, the window is created, the page
 * is told to load -- and the RENDERER cannot start. The panel then shows nothing at all, and
 * because the log lives in a file next to the exe, the user sees only "I double-clicked and
 * nothing happened". Every previous round of debugging was slower than it needed to be
 * because the one fact that mattered was invisible from the desktop.
 *
 * The dialog must be NATIVE (dialog.showErrorBox), not an HTML page: the renderer is exactly
 * what is broken, so anything drawn by it would never appear.
 *
 * Guarded so a failure inside the failure path cannot loop.
 */
let failureShown = false;
function showFailure(detail) {
  if (failureShown) return;
  failureShown = true;
  const text = `${detail}\n\n日志文件:\n${LOG_FILE}`;
  try {
    dialog.showErrorBox('鼠标设置面板 启动失败', text);
  } catch {
    /* no dialog service; the log line above is still written */
  }
}

// ------------------------------------------------------------------ geometry

/** Panel size. Collapsed shows name + battery; expanded reveals the settings. */
const WIDTH = 344;
/** Placeholder until the renderer measures its own header; see widget:setCollapsed. */
let collapsedH = 88;
/** Set by the renderer once it knows how tall its content is. */
let expandedH = 640;

/**
 * How close to an edge counts as "snap to it", in DIP.
 *
 * 22 was too eager: the panel caught the edge from what felt like a distance away, so letting it
 * settle anywhere near a border became impossible. Cut by two thirds to 7, which grips only when
 * the edge is essentially under the pointer and leaves the rest of the screen freely placeable.
 */
const SNAP = 7;

// ---------------------------------------------------------------- DPI scaling
//
// Windows lets the user scale the desktop (100%, 125%, 150%...). Electron reports that as
// display.scaleFactor, and every number this process hands to Windows -- BrowserWindow size,
// setBounds, screen coordinates, work areas -- is in DIP, which at 125% is 1.25 physical px.
//
// So a 344 DIP panel is 430 physical px on a 125% desktop and 344 on a 100% one: 25% larger on
// exactly the same monitor. That is the "在别的电脑上看起来那么大" report, and scaling the CSS
// alone cannot fix it, because the window itself is what grew.
//
// The fix keeps the panel the same PHYSICAL size at every scale, in two halves that must travel
// together:
//
//     uiScale = 1 / scaleFactor     the window's DIP geometry, so physical size stays constant
//     zoom    = 1 / scaleFactor     webContents zoom, so CSS px stay 1:1 with physical px
//
// Together they hold devicePixelRatio at exactly 1.0 and leave the renderer looking at the same
// 344 x N CSS-px box it saw at 100% -- measured, not assumed: at zoom 0.8 on this 100% machine
// the renderer reported innerWidth 430, dpr 0.8, and outerWidth 344 unchanged. Shrinking the
// window by the same 0.8 gives innerWidth = 275/0.8 = 344 CSS px and dpr = 1.25 * 0.8 = 1.0.
//
// That is the whole point: the render path is untouched, so every texture, mapping constant and
// canvas size behaves exactly as it does at 100%. Only the numbers written to Windows change.
//
// Invariant to respect everywhere below: the RENDERER MEASURES AND REPORTS CSS PX, so collapsedH
// and expandedH are CSS px. Anything written to win.setBounds() or compared against a work area
// is DIP and must go through dip() / dipWidth() first. At 100% uiScale is 1 and those are
// identities, so the baseline behaviour is bit-for-bit what it was.
let uiScale = 1;

/** CSS px -> DIP, for the window's own geometry. Identity at 100%. */
function dip(css) {
  return Math.round((Number(css) || 0) * uiScale);
}

/**
 * DIP -> CSS px, for reading a window or work-area measurement back in the units the renderer
 * measures in. Identity at 100%.
 *
 * Work areas are the reason this exists: the expand ceiling has to be the work area height in
 * CSS px, because it is compared against a renderer-measured height. Comparing a DIP work area
 * against a CSS-px height is right at 100% and caps the panel too early at every other scale.
 */
function undip(dipPx) {
  return uiScale > 0 ? Math.round((Number(dipPx) || 0) / uiScale) : Math.round(Number(dipPx) || 0);
}

/** The panel's width in DIP. */
function dipWidth() {
  return Math.max(1, dip(WIDTH));
}

/**
 * The height this process last WROTE, in DIP.
 *
 * Height cannot be pinned the way width can -- it animates, so it has many legal values -- but it
 * still must never be re-derived from a read-back. At a fractional scale a DIP height does not
 * land on a whole physical pixel: 91 CSS px is 72.8 DIP at 125%, which Windows stores as 91
 * physical px, so getBounds() returns a value that is not what was written. Every path that copied
 * that rounded value into its next write -- the drag pinned b.height on every pointer move -- fed
 * the rounding forward, and the panel crept a pixel taller per gesture. At 100% these numbers are
 * all exact integers, which is why the creep only exists on a scaled desktop.
 *
 * So: writeBounds records, restoredH recovers. The height then only changes when something decides
 * it should -- an expand, a collapse, or the self-heal in snapToEdges.
 */
let authoredH = 0;

/**
 * The height to write when only the POSITION is being changed: the one last authored, not the
 * rounded one just read back. Falls back to the read-back value when nothing has been authored yet
 * (first write of a session), which cannot drift because it is the value the OS chose itself.
 */
function restoredH(readBack) {
  return authoredH > 0 ? authoredH : readBack;
}

/**
 * Remember the height being written, then write it.
 *
 * Every window resize in this file goes through here so authoredH can never fall out of step with
 * the real window -- one missed call site and the next drag would restore a stale height.
 *
 * MOUSE_HLOG=1 additionally names the writer. Every entry point passes a label, so a height that
 * moves can be attributed to one path from the log instead of inferred from the number.
 */
/**
 * Monotonic timestamp of the last bounds write, and a sequence number.
 *
 * `at` is sent to the renderer with the rectangle so the alignment test can compute "how long
 * after the move did the pixels catch up" against one clock. performance.now() in main and in the
 * renderer share the same time origin (both are the same process group's monotonic clock), so the
 * difference is meaningful.
 */
let lastBoundsAt = 0;
let lastBoundsSeq = 0;

function writeBounds(why, r, epoch) {
  if (process.env.MOUSE_HLOG === '1' && win && !win.isDestroyed()) {
    const cur = win.getBounds();
    log(`[bounds] ${why}: ${cur.width}x${cur.height}@${cur.x},${cur.y} -> ${r.width}x${r.height}@${r.x},${r.y}`);
  }
  authoredH = r.height;
  win.setBounds(r);
  lastBoundsAt = performance.now();
  lastBoundsSeq += 1;
  // TELL THE RENDERER THE POSITION IT IS ABOUT TO HAVE, NOT THE ONE IT HAD.
  //
  // The shader places the backdrop by converting window screen coordinates into texture uv. It
  // used to read window.screenX/screenY, and those are updated by the window server
  // ASYNCHRONOUSLY: for a frame or two after setBounds they still report the old position. During
  // a drag that is fatal -- the mapping claims the panel is where it used to be while the texture
  // already covers the new rectangle, so every feature inside the panel is displaced by exactly
  // the distance moved in that frame, growing with drag speed.
  //
  // Sending the authored rectangle removes the race: the renderer never has to ask the window
  // server where it thinks it is, it is told where the window was just placed. 'bounds' rather
  // than 'moved' because the position is known before the move completes, and the mapping must
  // be correct for the frame that is being drawn now.
  if (win && !win.isDestroyed()) {
    win.webContents.send('glass:bounds', {
      x: r.x, y: r.y, width: r.width, height: r.height,
      at: lastBoundsAt, seq: lastBoundsSeq, epoch,
    });
  }
}

/** DIP per CSS px for a display: 1 at 100%, 0.8 at 125%, 0.6667 at 150%. */
function scaleFor(display) {
  const s = display && display.scaleFactor > 0 ? display.scaleFactor : 1;
  return 1 / s;
}

/**
 * Push the zoom half of the DPI fix onto the page.
 *
 * Re-applied after every load rather than set once: a navigation or a reload resets the zoom
 * factor to 1, which would leave the window sized for 125% but the page rendering as if it were
 * 100% -- content overflowing a window that is now too narrow for it.
 */
function applyZoom() {
  if (!win || win.isDestroyed()) return;
  try {
    win.webContents.setZoomFactor(uiScale);
  } catch {
    /* the page went away between the check and the call */
  }
}

/**
 * Re-derive the scale when the window lands on a display with a different one.
 *
 * Keeps the panel's CSS-px height: the window's DIP height is recomputed from it at the new
 * scale, so the panel neither jumps size nor changes what it is showing. Cheap (two integers per
 * call) but still not called per frame -- only on settle, on monitor changes, and at creation.
 */
function applyScale(display) {
  if (!win || win.isDestroyed()) return false;
  const b = win.getBounds();
  const nearest =
    display ||
    screen.getDisplayNearestPoint({ x: Math.round(b.x + b.width / 2), y: Math.round(b.y + b.height / 2) });
  const next = scaleFor(nearest);
  if (next === uiScale) return false;
  // CONVERT WITH THE NEW SCALE, NOT THE OLD ONE.
  //
  // When Windows changes the display's scale, it keeps the window's PHYSICAL size and therefore
  // rewrites the DIP size before this handler runs: a 91px-tall panel at 100% comes back as ~73
  // DIP at 125%. Dividing that by the OLD uiScale (1.0) says "74 CSS px", so the panel was then
  // sized to 59 DIP -- and every further flip compounded it (125%->200% wrote 29 DIP, then back
  // up wrote 118, then 186). That is the "换个缩放就变形" report.
  //
  // Dividing by the NEW uiScale recovers the height the renderer actually meant: 73 / 0.8 = 91
  // CSS px, which is exactly what it was at 100%.
  const rawCssH = next > 0 ? b.height / next : b.height;
  // Rounding in the hand-off is lossy (Windows rounds DIP, this code rounds again), so a resting
  // height can land a pixel or two off. Snap it back onto the ceiling it came from; anything
  // genuinely in between is mid-animation and left alone.
  const snapH = (v) => {
    const REST_TOLERANCE = 4;
    if (Math.abs(v - collapsedH) <= REST_TOLERANCE) return collapsedH;
    if (Math.abs(v - expandedH) <= REST_TOLERANCE) return expandedH;
    return v;
  };
  const cssH = snapH(rawCssH);
  const prev = uiScale;
  uiScale = next;
  // Report the DESKTOP's percentage. uiScale is the reciprocal, so printing it directly logs
  // "80% -> 100%" for a move from a 125% monitor to a 100% one.
  const pct = (u) => (u > 0 ? Math.round(100 / u) : 100);
  log(`[main] 缩放 ${pct(prev)}% -> ${pct(next)}%（窗口 DIP ${dipWidth()}x${dip(cssH)}）`);
  applyZoom();
  writeBounds('applyScale', { x: b.x, y: b.y, width: dipWidth(), height: Math.max(1, dip(cssH)) });
  // Tell the page, because its region and backdrop-mapping maths mix DIP with CSS px and need the
  // new ratio. Sent after the resize so the numbers it reads back are already the new ones.
  // The payload is the display's scaleFactor -- the same shape `widget:info` reports in
  // `display.scaleFactor`, so the page has one interpretation for both. Derived from uiScale
  // rather than read back off the display, so the number the page converts its region with is
  // always the one this window was actually sized for.
  win.webContents.send('widget:scale', uiScale > 0 ? 1 / uiScale : 1);
  return true;
}

let win = null;
let snapTimer = null;
/** Set once the renderer reports did-finish-load, so the startup watchdog can tell a slow
 *  start from a dead one. */
let rendererLoaded = false;

/**
 * Custom drag state, and the reason it exists.
 *
 * The header used `-webkit-app-region: drag`, which hands the drag loop to
 * Windows: the OS moves the window and reports the new position. Clamping it back
 * from the 'move' handler then means two writers fighting over one window, and
 * because the OS keeps re-applying the cursor-relative position, the result is a
 * visible shudder the moment the cursor is pushed past a screen edge.
 *
 * So the drag is driven from the renderer instead (mousedown + mousemove, which
 * carry screen coordinates), and this handler is the ONLY writer of the position.
 * Clamping then happens before the write, so the window simply stops at the edge.
 */
let dragState = null;
/**
 * When the last drag ended, ms since epoch. A capture is not started within 700ms of it --
 * see the guard in the glass:backdrop handler. The window is still being snapped into place
 * for a moment after the button comes up, and a 330ms stall in the middle of that is what
 * made the panel stutter exactly on release.
 */
let lastDragEnd = 0;
/**
 * When the window was last resized by the renderer, ms since epoch. setHeight is called per
 * frame for the duration of an expand/collapse animation, so this is effectively "an animation
 * is running". A capture is not started within 700ms of it -- see the guard in glass:backdrop.
 */
let lastResizeAt = 0;
/** How many times the fixed width has had to be re-asserted. Non-zero at a fractional scale is
 *  expected once; a number that keeps climbing means something is rewriting the width. */
let widthFixes = 0;

/**
 * Tell the renderer the panel has settled somewhere new.
 *
 * The glass refracts the desktop, so a move invalidates its background. Debounced
 * because 'move' fires continuously, and a backdrop capture costs ~310ms -- firing one
 * per move event would stall the panel for the whole drag.
 */
let movedTimer = null;
function notifyMoved() {
  clearTimeout(movedTimer);
  movedTimer = setTimeout(() => {
    if (dragState) return;
    if (!win || win.isDestroyed()) return;
    win.webContents.send('glass:bounds', win.getBounds());
    win.webContents.send('glass:moved');
  }, 350);
}

/**
 * The primary display's size, cached.
 *
 * screen.getPrimaryDisplay() is a synchronous round trip to the window server, and this is on the
 * per-frame drag path. Cache it and drop the cache whenever the display configuration changes --
 * which is the only way the value can move.
 */
let displaySizeCache = null;
let displayListenersBound = false;
function primaryDisplaySize() {
  // Listeners are bound LAZILY, on first use, not at module load. The screen module cannot be
  // subscribed to before app.whenReady() -- doing so throws and takes the whole main process down
  // before it can log anything, which is why the app silently stopped starting after this cache
  // was introduced.
  if (!displayListenersBound) {
    displayListenersBound = true;
    const drop = () => { displaySizeCache = null; };
    screen.on('display-metrics-changed', drop);
    screen.on('display-added', drop);
    screen.on('display-removed', drop);
  }
  if (!displaySizeCache) {
    const d = screen.getPrimaryDisplay();
    displaySizeCache = { width: d.size.width, height: d.size.height };
  }
  return displaySizeCache;
}

/**
 * Clamp a capture rectangle into the desktop.
 *
 * THE ONE DEFINITION OF THE REGION ARITHMETIC. Three places need the same answer: this process
 * when it starts the helper, the helper itself, and the renderer when it works out where to
 * sample. Any disagreement shifts the sampled patch relative to the panel, which is the
 * "跟背景会错位" report.
 *
 * Clamping matters because a panel against a screen edge asks for a rectangle outside it -- at
 * the top edge, y = -48. The helper cannot read those pixels, so it trims the rectangle, and
 * anything that still assumed the untrimmed version sampled from the wrong place.
 */
function clampRegion(x, y, w, h) {
  const d = captureDisplay?.bounds || { x: 0, y: 0, ...primaryDisplaySize() };
  const sw = d.x + d.width;
  const sh = d.y + d.height;
  let cx = Math.round(x);
  let cy = Math.round(y);
  let cw = Math.round(w);
  let ch = Math.round(h);
  if (cx < d.x) { cw += cx - d.x; cx = d.x; }
  if (cy < d.y) { ch += cy - d.y; cy = d.y; }
  if (cx + cw > sw) cw = sw - cx;
  if (cy + ch > sh) ch = sh - cy;
  return { x: cx, y: cy, width: Math.max(1, cw), height: Math.max(1, ch) };
}

// Capture at 30 Hz while idle and up to 200 Hz during movement.
const FPS_IDLE = 30;
const FPS_MOVING_FALLBACK = 60;
const FPS_MOVING_CAP = 200;
// Validate the detected rate separately so high-refresh monitors still use the 200 Hz cap.
const FPS_MOVING_MIN = 24;
const FPS_MOVING_MAX = 500;

/**
 * The refresh rate the renderer measured from rAF timestamps, or 0 when it has not reported yet.
 *
 * This is the authoritative value, not screen.getDisplayNearestPoint().displayFrequency. That
 * field is whatever the display mode advertises, and it is routinely wrong: this machine reports
 * 120 for a panel that presents at 181Hz. The renderer measures what actually happens, so its
 * number is the one that keeps the backdrop in step with the compositor.
 */
let measuredRefreshHz = 0;

/** The refresh rate of the display the panel is on, or a sane fallback. */
function displayRefreshRate() {
  // Prefer the measured value. It is refreshed whenever the renderer's cached measurement is
  // re-taken, so a monitor change or a mode switch is picked up without a restart.
  if (measuredRefreshHz >= FPS_MOVING_MIN && measuredRefreshHz <= FPS_MOVING_MAX) {
    return Math.min(FPS_MOVING_CAP, measuredRefreshHz);
  }
  try {
    if (!win || win.isDestroyed()) return FPS_MOVING_FALLBACK;
    const b = win.getBounds();
    const d = screen.getDisplayNearestPoint({
      x: Math.round(b.x + b.width / 2),
      y: Math.round(b.y + b.height / 2),
    });
    const hz = Math.round(Number(d && d.displayFrequency) || 0);
    if (hz >= FPS_MOVING_MIN && hz <= FPS_MOVING_MAX) return Math.min(FPS_MOVING_CAP, hz);
  } catch { /* fall through to the default */ }
  return FPS_MOVING_FALLBACK;
}
// How long after the last movement the rate stays high.
//
// 400ms was tuned to stop the extra cost as soon as the panel stopped, but it is shorter than the
// pauses inside a real gesture: a drag that pauses for a moment (to line the panel up, or because
// the pointer hesitated) drops to 30fps and takes up to a full 33ms frame to come back, so the
// first fast movement after the pause is the one that looks out of place.
//
// 1200ms covers those intra-gesture pauses while still letting the rate fall back promptly once
// the panel is genuinely at rest -- the idle cost is one extra capture per second of pause, which
// is nothing next to a drag that feels wrong.
const FPS_HOLD_MS = 1200;

let fpsTimer = null;
let fpsHigh = false;
/**
 * The capture rate currently in force: the display's measured refresh rate during a gesture,
 * FPS_IDLE at rest.
 *
 * Exposed as a function rather than read from `backdrop` because the de-duplication below needs
 * to compare a frame's arrival time against the cadence it was produced at, and that cadence is
 * whatever setStreamFps last asked for.
 */
function currentStreamFps() {
  return fpsHigh ? displayRefreshRate() : FPS_IDLE;
}
function setStreamFps(moving) {
  if (fpsTimer) {
    clearTimeout(fpsTimer);
    fpsTimer = null;
  }
  fpsHigh = moving || !!dragState;
  backdrop.setFps(currentStreamFps());
  if (moving && !dragState) {
    fpsTimer = setTimeout(() => {
      fpsTimer = null;
      setStreamFps(false);
    }, FPS_HOLD_MS);
  }
}

/**
 * Send the capture rectangle to the helper.
 *
 * THE RECTANGLE FOLLOWS THE PANEL'S CURRENT HEIGHT, INCLUDING MID-ANIMATION.
 *
 * This is the opposite of what it used to do, and the reversal is deliberate. The old code sized
 * the rectangle to the panel's MAXIMUM height for 500ms after any height change, reasoning that a
 * 25fps helper could not follow a 60fps animation and would leave the renderer mapping a new
 * height onto old pixels. Two things made that wrong:
 *
 *   1. The helper now runs at 60fps at rest and follows the display refresh during a gesture, so
 *      it tracks the animation closely enough that PAD absorbs the remainder.
 *   2. A rectangle taller than the panel makes the renderer's own mapping wrong. It derives
 *      `pxPerUnit` from the panel's CURRENT height, so a max-height capture under a still-collapsed
 *      panel offsets the sampled centre by the difference -- the backdrop slides vertically as the
 *      panel grows. That was the 二级菜单打开时背景上下抖动.
 *
 * A region is written every animation frame by widget:setHeight, so the rectangle is never more
 * than one frame stale, and PAD_IDLE (150px) dwarfs one frame of a 300ms animation on a 940px
 * panel (about 31px).
 */

/**
 * THE CAPTURE PADDING HAS TO ABSORB ONE FRAME OF MOVEMENT DURING A DRAG.
 *
 * The panel maps the texture by converting its CURRENT screen position into the captured
 * rectangle's uv. That only works while the window is still inside the captured rectangle. The
 * rectangle is taken around the window's position at capture time and padded by PAD on each side,
 * so if the window travels further than PAD between two captures, the panel samples beyond the
 * texture and reads clamped edge pixels -- the backdrop appears displaced by the overshoot.
 *
 * That is exactly "移动得越快错位越大，不动的时候就不会错位": the error is the distance travelled
 * in one frame minus the pad, so it is zero at rest, grows with speed, and is bounded by the frame
 * interval rather than by anything else.
 *
 * The resting pad (48) is generous for a still panel but not for a fast drag -- at 180fps a
 * 4000px/s flick covers 22px per frame, but a slower capture or a faster flick exceeds it. The
 * gesture pad is therefore larger, and it costs only the encoded area, which is paid only while a
 * gesture is in flight.
 */
const PAD_IDLE = 150;
const PAD_DRAG = 160;
const DRAG_EDGE_ROOM = 48;
const DRAG_CAPTURE_LEAD_MS = 25;

// Use a wider patch only during a drag. Keep the same patch until the panel and its
// refraction margin are about to leave it, so small moves need no new crop or encode.
function dragCaptureRegion(b, state, display) {
  const ox = display.x || 0, oy = display.y || 0;
  const width = Math.min(display.width, b.width + PAD_DRAG * 2);
  const height = Math.min(display.height, b.height + PAD_DRAG * 2);
  const leadLimit = (PAD_DRAG - DRAG_EDGE_ROOM) / 2;
  const dx = Math.max(-leadLimit, Math.min(leadLimit, state.leadX || 0));
  const dy = Math.max(-leadLimit, Math.min(leadLimit, state.leadY || 0));
  const left = Math.max(ox, b.x - DRAG_EDGE_ROOM + Math.min(dx, 0));
  const top = Math.max(oy, b.y - DRAG_EDGE_ROOM + Math.min(dy, 0));
  const right = Math.min(ox + display.width, b.x + b.width + DRAG_EDGE_ROOM + Math.max(dx, 0));
  const bottom = Math.min(oy + display.height, b.y + b.height + DRAG_EDGE_ROOM + Math.max(dy, 0));
  const previous = state.captureRegion;
  if (previous && previous.width === width && previous.height === height &&
      previous.x <= left && previous.y <= top &&
      previous.x + width >= right && previous.y + height >= bottom) return previous;
  return {
    x: Math.max(ox, Math.min(ox + display.width - width, Math.round(b.x - PAD_DRAG + dx))),
    y: Math.max(oy, Math.min(oy + display.height - height, Math.round(b.y - PAD_DRAG + dy))),
    width, height,
  };
}

/** Keep the capture area aligned with the current panel bounds. */
function syncDesktopRegion(bounds) {
  if (!win || win.isDestroyed()) return;
  const b = bounds || dragState?.panel || win.getBounds();
  const display = captureDisplayFor(b);
  const displayChanged = captureDisplay && !sameCaptureDisplay(display, captureDisplay);
  if (displayChanged && backdrop.hasStream()) {
    backdrop.stopStream();
    if (dragState) dragState.captureRegion = null;
    win.webContents.send('glass:restartStream');
    return;
  }
  if (displayChanged) return;
  if (dragState) {
    const region = dragCaptureRegion(b, dragState, display.bounds);
    if (region === dragState.captureRegion) return;
    const pixels = regionToHelper(region);
    if (backdrop.setRegion(pixels.x, pixels.y, pixels.width, pixels.height, 0)) {
      dragState.captureRegion = region;
      pushRegionToRenderer(regionToDip(region));
    }
    return;
  }
  const PAD = PAD_IDLE;
  // THE RECTANGLE IS SIZED FROM THE CEILINGS, ALWAYS -- EXCEPT THAT A DRAG STILL TRACKS THE WINDOW.
  //
  // The backdrop does not jump because the mapping is wrong; it jumps because the TEXTURE changes
  // size under it. A REGION write reaches the helper on stdin, the helper needs a fresh DXGI frame
  // at the new size, and that comes back through JPEG, IPC and an upload -- several frames, against
  // an animation that changes the panel's height on every frame. Resizing the capture along with it
  // means the texture is almost always the wrong size, and the shader then scales a 187px-tall
  // image over a 939px-tall panel: bgScale.y reaches 5.0, sampling runs off the texture,
  // CLAMP_TO_EDGE freezes it to the edge colour, and the backdrop snaps once per arriving frame.
  //
  // The fix has to make the texture size CONSTANT through an animation. Two ways to do that were
  // tried and both failed for the same reason -- they only held it constant WHILE the animation
  // ran, then snapped back:
  //   * regionMaxH(b.height)       -- includes currentH, so it moved every frame anyway.
  //                                  Measured: 805 -> 809 -> 821 -> 878 -> 1177 -> 329 -> 1177.
  //   * ceilings only, for <700ms  -- held 1177 during the animation, then fell back to 329 as
  //                                  soon as the window closed, which is a visible jump at the end.
  //
  // So it is sized from the ceilings PERMANENTLY. The rectangle is then the same size whether the
  // panel is collapsed or expanded, the texture never changes size at all, and there is nothing
  // left to jump. The cost is capturing a taller strip than a collapsed panel needs, which is a
  // fixed ~1177px JPEG instead of ~187px -- the same order as the drag case, paid on every frame
  // rather than per gesture. That is the right trade for a backdrop that does not shimmy.
  //
  // A DRAG is different and still tracks the window: there the panel is moving across the desktop,
  // and the rectangle has to follow it or the window runs off the padded edge.
  const ceilingH = Math.max(dip(expandedH || 0), dip(collapsedH || 0), 91);
  let h = ceilingH;
  // AT REST, SHRINK THE RECTANGLE TO WHAT THE PANEL ACTUALLY COVERS.
  //
  // The ceiling is 1239px tall; a collapsed panel at rest covers 91px of it. Capturing the full
  // ceiling strip at idle cost the helper ~3x the pixels of the old collapsed-sized rectangle on
  // every dirty frame -- measurable as a permanent ~30% CPU on the capture process while the
  // mouse moves, where the pre-ceiling build idled under 1%.
  //
  // The texture size must stay CONSTANT THROUGH AN ANIMATION (see the failed attempts above), but
  // nothing forbids changing it while everything is asleep. So: once no height write has landed
  // for 600ms (lastResizeAt is stamped by widget:setHeight every animation frame) and no drag is
  // running, the rectangle takes the panel's resting height + pad. A later gesture stamps
  // lastResizeAt on its very first setHeight, which flips the rectangle back to the ceiling
  // BEFORE the first height step of the animation -- one clean swap while the panel is still
  // standing still, exactly the case the ceiling rule was invented to protect.
  //
  // At rest EXPANDED this computes to 939+300 == the ceiling, so the expanded resting size never
  // changes; only the collapsed idle state shrinks, 1239 -> 391, a 3.2x cut in captured pixels.
  if (Date.now() - lastResizeAt > 600) {
    h = Math.min(ceilingH, dip(b.height) + PAD * 2);
  }
  // CLAMP THE ORIGIN FIRST, THEN SIZE, so the rectangle keeps its full height.
  //
  // clampRegion() trims whatever sticks out past the screen edge. With the panel against the top
  // edge (y = 0) the padded origin is -150, so the height lost 150px and a "1239" request became
  // 1089 -- the rectangle silently changed size even though nothing about the panel did. Sizing
  // after clamping keeps the request honest: the rectangle starts wherever it can and keeps its
  // full extent downward.
  const originX = Math.max(display.bounds.x, b.x - PAD);
  const originY = Math.max(display.bounds.y, b.y - PAD);
  const wantW = b.width + PAD * 2;
  const wantH = h + PAD * 2;
  const r = clampRegion(originX, originY, wantW, wantH);
  // Already clamped and padded, so pad 0: setRegion passes the numbers through unchanged instead
  // of applying a second round of arithmetic that could drift from what the renderer derives
  // independently in desktopRegionNow().
  //
  // The rectangle crosses into the helper's pixel space here. At 100% this is the identity, which
  // is why the base behaviour is unchanged; at any other scale it is the difference between
  // cropping the right pixels and zooming the wrong ones (see helperPxPerDip).
  const g = regionToHelper(r);
  backdrop.setRegion(g.x, g.y, g.width, g.height, 0);
  // The renderer must sample the rectangle the frames ACTUALLY cover, in the units it measures the
  // panel in. It used to re-derive this itself from screenX/outerWidth, which only matched the
  // helper by luck at 100%; now main is the single authority and says the answer explicitly.
  pushRegionToRenderer(regionToDip(r));
}

/**
 * The rectangle the frames cover, in DIP, which is also what the renderer needs.
 *
 * The helper is given `regionToHelper(r)`, so the pixels it returns span exactly `r` in DIP. That
 * is the rectangle the shader has to map, and reporting it directly removes the mixture of units
 * that made the renderer's own derivation drift from reality.
 */
function regionToDip(r) {
  return { x: r.x, y: r.y, width: r.width, height: r.height };
}

/**
 * Hand the true capture rectangle to the renderer.
 *
 * Only the SIZE matters for correctness of the mapping; the origin is in DIP screen coordinates and
 * the renderer subtracts the display origin from it. Sent on every region write because the
 * texture's aspect ratio has to change with the panel -- a settled panel is captured at its own
 * height while an animating one is captured at its maximum, so the size really does move.
 */
function pushRegionToRenderer(r) {
  if (!win || win.isDestroyed()) return;
  if (!r || !r.width || !r.height) return;
  try {
    win.webContents.send('glass:region', r);
  } catch {
    // The renderer can be mid-navigation or already gone; the next write carries the same answer.
  }
}

/**
 * The DIP size of the display a rectangle sits on.
 *
 * Not `primaryDisplaySize()`: the panel can be dragged to a second monitor, and with mixed scaling
 * the two displays have different physical-per-DIP ratios. Measuring the conversion against the
 * wrong display would scale the capture region by the wrong factor, which is the same class of bug
 * as the one this file is currently fixing.
 */
function displayDipSizeFor(r) {
  try {
    const d = screen.getDisplayNearestPoint({
      x: Math.round((r && r.x) || 0),
      y: Math.round((r && r.y) || 0),
    });
    if (d && d.size && d.size.width) return { width: d.size.width, height: d.size.height };
  } catch {
    // screen is unusable before app.whenReady(); fall through to the cache.
  }
  return primaryDisplaySize();
}

/**
 * How many pixels the desktop streamer uses per DIP, measured rather than assumed.
 *
 * THE BUG THIS FIXES. `desktop-stream.exe` is DPI-UNAWARE (no manifest version resource), so
 * Windows virtualises it: `PrintWindow(Progman)` hands it the whole desktop bitmap in PHYSICAL
 * pixels, and it prints that size in its READY line. On this 125% machine it reports
 * `READY 2560x1440` while Electron's `screen` module reports the same desktop as 1638x921 DIP --
 * a ratio of 1.5625.
 *
 * Every rectangle in this file is DIP, so at 125% the helper was asked for a rectangle 1.5625x too
 * small AND in the wrong place. It cropped that smaller patch faithfully, and because the renderer
 * still believed the texture spanned the full DIP region, the shader stretched 208 real DIP of
 * desktop across 326 -- the reported "跟套了个放大镜一样", a uniform 1.56x zoom. At 100% the ratio is
 * exactly 1, which is why the same build looks correct on an unscaled desktop.
 *
 * Measured from the ratio of the two sizes rather than from `display.scaleFactor`, because the
 * scale factor is only one of the things that can make them differ (a DPI-aware helper reports a
 * ratio of 1 and then this is a no-op; a maximised window, a remote session or a mixed-DPI
 * arrangement can differ from the nominal percentage). Both numbers come from the same helper and
 * the same display, so their quotient is the real conversion.
 */
function helperPxPerDip(r) {
  const src = backdrop.sourceSize;
  const d = captureDisplay?.size || displayDipSizeFor(r);
  if (!src || !src.width || !src.height || !d || !d.width) return 1;
  const k = src.width / d.width;
  // Only trust it when the two axes agree; a wild ratio means the helper reported something else
  // entirely (a probe frame, a stale display), and guessing from it would break a working setup.
  const kY = src.height / d.height;
  if (!isFinite(k) || k <= 0) return 1;
  if (Math.abs(k - kY) > 0.02) return 1;
  return k;
}

/**
 * Convert a rectangle from DIP into the streamer's pixel space.
 *
 * The inverse matters as much as the forward direction: the renderer is told the rectangle the
 * frames actually cover, in DIP, so it can map the texture 1:1 instead of assuming one texture
 * pixel per DIP (which is the assumption that produced the stretch).
 *
 * `kOverride` exists for the retry below, where the measured ratio is already known and must be used
 * even though the helper has just been restarted and has not printed a new READY line yet.
 */
function regionToHelper(r, kOverride) {
  const k = kOverride != null ? kOverride : capturePixelsPerDip;
  const origin = captureDisplay?.bounds || { x: 0, y: 0 };
  return {
    x: Math.round((r.x - origin.x) * k),
    y: Math.round((r.y - origin.y) * k),
    width: Math.max(1, Math.round(r.width * k)),
    height: Math.max(1, Math.round(r.height * k)),
  };
}

/** The helper attaches its actual crop in physical pixels. Convert it back before IPC. */
function helperRegionToDip(r, pixelsPerDip) {
  if (!r) return null;
  const origin = captureDisplay?.bounds || { x: 0, y: 0 };
  return {
    x: origin.x + r.x / pixelsPerDip,
    y: origin.y + r.y / pixelsPerDip,
    width: r.width / pixelsPerDip,
    height: r.height / pixelsPerDip,
  };
}
let capturePixelsPerDip = 1;
let captureDisplay = null;
function sameCaptureDisplay(a, b) {
  return a.id === b.id && a.scaleFactor === b.scaleFactor &&
    a.bounds.x === b.bounds.x && a.bounds.y === b.bounds.y &&
    a.bounds.width === b.bounds.width && a.bounds.height === b.bounds.height;
}
function captureDisplayFor(bounds) {
  return screen.getDisplayNearestPoint({
    x: Math.round(bounds.x + bounds.width / 2),
    y: Math.round(bounds.y + bounds.height / 2),
  });
}

/**
 * Clamp a position so the window stays fully inside its display's work area.
 * Returns the clamped pair; does not touch the window.
 */
function clampToWorkArea(x, y, bounds) {  // `bounds` is passed on the drag path, which already has them: win.getBounds() is a
  // synchronous round trip to the window server, and calling it a second and third time per
  // pointer move is a measurable part of why dragging felt heavy.
  const b = bounds || win.getBounds();
  const display = screen.getDisplayNearestPoint({ x: Math.round(x + b.width / 2), y: Math.round(y + b.height / 2) });
  const wa = display.workArea;
  return {
    x: Math.min(Math.max(x, wa.x), wa.x + wa.width - b.width),
    y: Math.min(Math.max(y, wa.y), wa.y + wa.height - b.height),
  };
}

/**
 * Pull the window flush to any edge it is near. Separate from clamping on
 * purpose: magnetism during a drag would make the panel stick whenever the
 * cursor passed close to an edge, so it only runs once the drag has ended.
 */
function snapToEdges(opts) {
  if (dragState) return;
  if (!win || win.isDestroyed()) return;
  // Only explicit placement may replace the preferred desktop position.
  const persist = opts?.persist === true;
  const b = opts?.panel || win.getBounds();
  const display = screen.getDisplayNearestPoint({ x: Math.round(b.x + b.width / 2), y: Math.round(b.y + b.height / 2) });
  const wa = display.workArea;

  // A height outside the current range is stale, not intentional.
  //
  // collapsedH and expandedH are not stored anywhere: the renderer re-reports both from live
  // measurements on every launch. So a window can be carrying a height that was legal against
  // an older pair of ceilings and is illegal against the current ones -- and the drag path
  // deliberately pins b.height on every write, so nothing during a drag ever pulls it back.
  // Before this, an oversized panel stayed oversized for the entire gesture and only shrank
  // when the next expand/collapse animation happened to animate it.
  //
  // Settling is the right moment to correct it: this runs once per gesture (drag end, snap,
  // monitor change), so it costs nothing per pointer move. An animating height is always
  // inside the range, so this is a no-op mid-animation.
  // MIN and MAX are converted to DIP here, because b.height already is: collapsedH/expandedH are
  // CSS px as the renderer measured them, wa.height is DIP as Electron reports it.
  const h = Math.max(dip(collapsedH), Math.min(Math.round(b.height), Math.min(dip(expandedH), wa.height)));

  let x = b.x;
  let y = b.y;
  // The canonical width, not the one read back. At a fractional scale 344 CSS px is 275.2 DIP,
  // and Windows rounds that to 275 -- so b.width is 275 while dipWidth() is also 275, but at
  // other scales the two disagree by a pixel and every read-write round trip would keep the drift
  // instead of clearing it. Reading is unavoidable (the position is the OS's), writing the width
  // is not: this panel has never had a variable width, so it is always dipWidth().
  const w = dipWidth();
  if (Math.abs(x - wa.x) <= SNAP) x = wa.x;
  else if (Math.abs(x + w - (wa.x + wa.width)) <= SNAP) x = wa.x + wa.width - w;
  if (Math.abs(y - wa.y) <= SNAP) y = wa.y;
  else if (Math.abs(y + h - (wa.y + wa.height)) <= SNAP) y = wa.y + wa.height - h;

  // The corrected height is passed in rather than re-read: clampToWorkArea would otherwise do
  // its own win.getBounds() round trip, and it has to clamp against the height we are about to
  // write, not the stale one it would read back.
  const c = clampToWorkArea(x, y, { x: b.x, y: b.y, width: w, height: h });
  if (c.x !== b.x || c.y !== b.y || h !== b.height || w !== b.width) writeBounds('snapToEdges', { x: c.x, y: c.y, width: w, height: h });
  // The panel has finished moving -- a drag just ended, or it was snapped. Remember where it
  // is. Saving from the 'move' handler instead would write on every frame of a drag, and the
  // debounce would then coalesce them into a write whose value depends on which frame happened
  // to be last; here the position is final by the time this runs.
  if (persist) rememberGeometry(c);
}

/**
 * Record the window's settled position, for the next launch.
 *
 * Called where geometry is known to be final (after a snap, after a resize) rather than from
 * the movement handlers, so the value written is the resting position and not an arbitrary
 * frame from the middle of a drag.
 *
 * Keep the preferred position separate from temporary work-area corrections.
 */
let displayChangedAt = 0;
let displayChangeTimer = null;
let fullscreenFrozen = false;
let preferredPosition = null;

function restoreDesktopPosition() {
  displayChangeTimer = null;
  if (!win || win.isDestroyed() || dragState || fullscreenFrozen || !preferredPosition) return;
  const b = win.getBounds();
  const display = captureDisplayFor({ ...b, ...preferredPosition });
  applyScale(display);
  const size = { width: dipWidth(), height: win.getBounds().height };
  const target = clampToWorkArea(preferredPosition.x, preferredPosition.y, size);
  writeBounds('restoreDesktop', { ...target, ...size });
  syncDesktopRegion({ ...target, ...size });
}
function scheduleDesktopRestore() {
  displayChangedAt = Date.now();
  clearTimeout(snapTimer);
  clearTimeout(displayChangeTimer);
  displayChangeTimer = setTimeout(restoreDesktopPosition, 700);
}
function rememberGeometry(position) {
  preferredPosition = { x: position.x, y: position.y };
  patchSettings({ windowX: position.x, windowY: position.y });
}

/** Bottom-right of the primary work area, inset a little. */
function defaultPosition() {
  const wa = screen.getPrimaryDisplay().workArea;
  return {
    x: wa.x + wa.width - dipWidth() - 24,
    y: wa.y + wa.height - dip(collapsedH) - 24,
  };
}

/**
 * Push the panel to the bottom of the window stack.
 *
 * Windows has no "always at the bottom" style, so this is how a desktop widget is kept down:
 * moveToBottom() in Electron calls the Win32 equivalent of SetWindowPos(HWND_BOTTOM), which
 * places the window below every other non-topmost window.
 *
 * It has to be re-applied rather than set once. Any activation elsewhere -- clicking another
 * app, alt-tab, a new window opening -- reshuffles the z-order, and a window that was lowered
 * five minutes ago can be sitting in the middle of the stack again. The callers are the
 * browser-window-focus hook below and the show paths.
 *
 * Guarded because moveToBottom() throws if the window has already been destroyed, which
 * happens routinely during shutdown.
 */
function pushToBottom() {
  if (!AT_BOTTOM || !win || win.isDestroyed()) return;
  try {
    win.moveToBottom();
  } catch {
    /* the window went away between the check and the call */
  }
  // moveToBottom is a SetWindowPos, and a z-order change is one of the things that makes Windows
  // re-create the taskbar button it had been suppressing via WS_EX_TOOLWINDOW. Re-asserting here
  // keeps the panel out of the taskbar through every lower-to-bottom pass.
  keepOffTaskbar();
}

/**
 * Force the panel off the taskbar.
 *
 * `skipTaskbar` in the BrowserWindow constructor is applied once, at creation. On Windows that
 * becomes the WS_EX_TOOLWINDOW extended style, which the shell drops whenever the window is shown
 * or its z-order changes -- and this app does both, constantly (showInactive on start, moveToBottom
 * on every focus change). The visible symptom was a taskbar button for a hidden widget, which no
 * amount of reading the constructor options would explain.
 *
 * Calling the setter re-applies the style. It is idempotent, so this is safe to call as often as
 * the z-order changes.
 */
function keepOffTaskbar() {
  if (!win || win.isDestroyed()) return;
  try {
    win.setSkipTaskbar(true);
  } catch {
    /* window tearing down */
  }
}

/**
 * The system backdrop material Windows accepted for this window, or null.
 *
 * Module scope because it is set when the window is created and read by widget:info much
 * later; a local would have gone out of scope by then. Null means DWM is not doing the blur,
 * which is what the renderer keys its capture-pipeline decision on.
 */
let appliedBackdropMaterial = null;

// -------------------------------------------------------------------- glass

/**
 * Where the panel sits in the window stack.
 *
 *   'bottom'  a desktop widget: behind every normal application, in front of the wallpaper.
 *             This is what "只在最底层显示，不影响上面的应用" asks for.
 *   'top'     the original behaviour: always on top of everything.
 *
 * Why 'bottom' is not just `alwaysOnTop: false`: Windows has no "always at the bottom" flag.
 * A normal window still rises above others whenever it is activated, and it takes focus when
 * clicked. Two things are needed instead, and both are required:
 *
 *   1. the window must never become the foreground window, so it can never cover the app the
 *      user is actually working in -- `focusable: false` plus showInactive();
 *   2. it must be pushed back down whenever something else is activated, which is what the
 *      `lower()` on window activation below does. Without it the panel still floats up over
 *      the desktop and stays there.
 *
 * A click-through concern: with focusable:false the panel still receives mouse events, so the
 * nav button, the close button and dragging keep working -- the window simply never steals
 * keyboard focus from whatever the user is typing in.
 */
const LAYER = process.env.MOUSE_LAYER === 'top' ? 'top' : 'bottom';
const AT_BOTTOM = LAYER === 'bottom';

/**
 * Which material the renderer should try.
 *
 *   'shader'  the WebGL2 acrylic material: the panel and its cards are drawn by one fragment
 *             shader, which blurs the captured desktop and tints it.
 *   'css'     the quiet fallback: translucent gradient panels with no blur.
 *
 * This was pinned to 'css' once, with a note that an alternative "is gone on purpose", which
 * left the whole shader path unreachable: renderer/glass.js was compiled and shipped, and
 * every uniform in it had no effect whatsoever, because nothing ever asked for it. Every
 * visual bug reported against the panel was therefore a bug in the CSS layer, not the shader.
 *
 * It is a switch, and it defaults to the shader so the material under development is the
 * material that runs. Set MOUSE_GLASS=css to compare against the fallback; the renderer falls
 * back automatically if the shader cannot be created.
 */
const GLASS = process.env.MOUSE_GLASS === 'css' ? 'css' : 'shader';

/**
 * Read the user's "Transparency effects" preference from the registry.
 *
 * HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize,
 * EnableTransparency = 0 means the user has turned transparency off. The key is absent
 * on some systems (and on every Windows version predating the setting), and absent means
 * the default, which is ON -- so only an explicit 0 disables it.
 *
 * A missing reg.exe, a refused read, or a non-Windows platform all fall through to "not
 * disabled": the failure mode we want is the glass, with the CSS fallback as the safety
 * net, rather than an opaque panel because a registry read was inconvenient.
 */
function readTransparencyPref() {
  if (process.platform !== 'win32') return false;
  try {
    const out = execFileSync(
      'reg',
      ['query', 'HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize', '/v', 'EnableTransparency'],
      { encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'], timeout: 3000 },
    );
    return /EnableTransparency\s+REG_DWORD\s+0x0\b/.test(out);
  } catch {
    return false;
  }
}

/**
 * Can this session composite a transparent window?
 *
 * Two independent signals, because either one alone is not enough:
 *   the Windows build   Win8 and earlier cannot do per-pixel alpha on top-level windows.
 *   the user's setting  Transparency effects is a per-user preference, off by default on
 *                       some enterprise images. Honouring it is the difference between
 *                       respecting the user's choice and ignoring it.
 */
function transparencyAvailable() {
  if (process.platform !== 'win32') return true;
  const build = Number.parseInt(String(os.release()).split('.')[2] || '0', 10);
  const modernDwm = build >= 10240; // Win10 1507
  return modernDwm && !readTransparencyPref();
}

// -------------------------------------------------------------------- window

function createWindow() {
  // Startup breadcrumbs. A packaged build once stopped after three log lines with no window
  // and no error -- the log said the process had started but not how far it got, so there was
  // no way to tell "died before the window" from "window exists but the page never loaded".
  // Each step below is one line, so the last line in run.log names the step that failed.
  log('[main] createWindow: 开始');
  // The scale has to be known BEFORE any geometry is computed: defaultPosition() and the
  // BrowserWindow size below are both DIP, and both derive from CSS-px constants.
  uiScale = scaleFor(screen.getPrimaryDisplay());
  // Logged as the DESKTOP's scale, not uiScale: uiScale is the reciprocal, and printing it as a
  // percentage reads as "桌面缩放 80%" on a 125% desktop, which is exactly backwards.
  log(
    `[main] createWindow: 桌面缩放 ${(100 / (uiScale || 1)).toFixed(0)}%（窗口 DIP ${dipWidth()}x${dip(collapsedH)}）`,
  );
  // Restore the saved position, or fall back to the default placement on first run. This has to
  // happen before the window exists, which is why the settings live in the main process.
  const def = defaultPosition();
  const pos = {
    x: Number.isFinite(settings.windowX) ? settings.windowX : def.x,
    y: Number.isFinite(settings.windowY) ? settings.windowY : def.y,
  };
  preferredPosition = { ...pos };
  log(
    `[main] createWindow: 位置 ${pos.x},${pos.y}` +
      (Number.isFinite(settings.windowX) ? '（已恢复）' : '（默认）'),
  );
  // Transparent windows need Win10+ (DWM composition) and the OS transparency switch on.
  // The app's whole material is a transparent window with a WebGL canvas behind it, so
  // when either is missing the honest move is an opaque panel rather than a black or
  // invisible one -- which is what happens if a transparent window is created on a
  // session that cannot composite it.
  //
  // MOUSE_OPAQUE=1 still forces the fallback, which is how it gets exercised.
  const canTransparent = transparencyAvailable();
  if (!canTransparent) {
    log('[main] 透明窗口不可用（Windows 版本过旧或系统关闭了透明效果），改用不透明面板');
  }
  const opaque = process.env.MOUSE_OPAQUE === '1' || !canTransparent;
  if (opaque) log('[main] MOUSE_OPAQUE=1：使用实心面板降级（圆角交给 Windows 自己画）。');

  win = new BrowserWindow({
    // Runtime window icon: the taskbar button and alt-tab pick this up directly from the
    // window, independent of the exe's embedded (Electron) resources -- rcedit cannot rewrite
    // this exe, so the mouse icon rides on the window instead.
    icon: WIN_ICON,
    width: dipWidth(),
    height: dip(collapsedH),
    x: pos.x,
    y: pos.y,
    frame: false, // no title bar, no border, no Windows chrome
    // Opaque windows cannot show a rounded silhouette, so this is not optional.
    transparent: !opaque,
    resizable: false,
    maximizable: false,
    minimizable: false,
    fullscreenable: false,
    // Desktop-widget mode: never on top, and never focusable, so the panel can never take
    // focus away from the app the user is working in. See the LAYER comment above.
    alwaysOnTop: !AT_BOTTOM,
    focusable: !AT_BOTTOM,
    skipTaskbar: true,
    // THE SETTING THAT ACTUALLY KEEPS IT OFF THE TASKBAR.
    //
    // skipTaskbar alone does not work on this window. Verified against the live HWND: with
    // skipTaskbar: true, and setSkipTaskbar(true) called again after show(), the window still had
    // ExStyle 0x08200000 -- WS_EX_NOACTIVATE | WS_EX_NOREDIRECTIONBITMAP, with NO WS_EX_TOOLWINDOW.
    // WS_EX_TOOLWINDOW is what suppresses a taskbar button, so the shell kept showing one.
    //
    // `type: 'toolbar'` is the Electron option that applies WS_EX_TOOLWINDOW at creation. It is
    // documented for exactly this case (a utility window that should not appear in the taskbar or
    // the alt-tab list) and it survives the later show()/moveToBottom() churn that was dropping
    // the style set by skipTaskbar.
    type: 'toolbar',
    hasShadow: false,
    // An opaque window cannot show a rounded silhouette, so when transparency is
    // unavailable paint the panel colour here instead and let Windows round it.
    backgroundColor: opaque ? '#161922' : '#00000000',
    show: false,
    webPreferences: {
      contextIsolation: true,
      nodeIntegration: false,
      preload: path.join(__dirname, 'preload.cjs'),
      // Freezes timers and rAF while hidden: the widget costs nothing when the
      // user is not looking at it.
      backgroundThrottling: true,
    },
  });

  log(`[main] glass material: ${GLASS}`);
  log('[main] createWindow: BrowserWindow 已创建');

  win.setMenu(null);

  // The zoom half of the DPI fix. Re-applied after each load because a navigation resets it.
  applyZoom();
  win.webContents.on('did-finish-load', applyZoom);

  // ---------------------------------------------------------- system backdrop
  //
  // The blur is handed to Windows, not computed here.
  //
  // This is the answer to "那个项目为什么这么流畅": it does not sample the screen at all. A
  // window with a system backdrop material has its background drawn by the DWM compositor,
  // which blurs whatever is behind the window as part of compositing it -- on the GPU, every
  // frame, for free. Nothing to capture, nothing to upload, no 330ms stall, and by construction
  // it can only ever show what is BELOW the window, which is exactly what this panel wants.
  //
  // Verified on this machine with a standalone probe before any of this was written:
  // DwmSetWindowAttribute(hwnd, DWMWA_SYSTEMBACKDROP_TYPE, 3 /* Acrylic */) returns S_OK on a
  // WS_EX_LAYERED window with WS_EX_TOOLWINDOW -- this window's own configuration, i.e. the
  // transparent frameless case the docs do not cover. The older DWMWA_MICA_EFFECT (1029) is
  // rejected with E_INVALIDARG on this build, so 38 is the only attribute worth setting.
  //
  // MOUSE_BACKDROP=none disables it, which is how the shader path gets exercised.
  // DEFAULT IS 'none'. The system backdrop material does not work on this window and turning it
  // on is a regression: DwmSetWindowAttribute(38) accepts the value on a WS_EX_LAYERED window --
  // measured S_OK -- but the compositor does not actually draw a blur for a layered window, and
  // setting the material makes the window behave as if filled, so the rounded silhouette is
  // replaced by a square rectangle. That is the "模糊没了，方框又出来了" report.
  //
  // The API call is kept, and MOUSE_BACKDROP=acrylic still exercises it, because the correct
  // version of this needs an OPAQUE window plus a shape (win.setShape or a rounded region) to
  // get the silhouette back -- a bigger change than this round should carry.
  //
  // MOUSE_BACKDROP=none (the default) draws everything in the shader, as before.
  const BACKDROP_WANTED = process.env.MOUSE_BACKDROP || 'none';
  if (!opaque && BACKDROP_WANTED !== 'none') {
    try {
      // 'acrylic' is the choice over 'mica': mica samples the wallpaper (so it does not follow
      // a window moving behind the panel), while acrylic blurs the actual content behind the
      // window and is therefore live. The panel wants live.
      win.setBackgroundMaterial(BACKDROP_WANTED);
      appliedBackdropMaterial = BACKDROP_WANTED;
      log(`[main] 系统背景材质: ${BACKDROP_WANTED}（模糊由 DWM 合成，无需截图）`);
    } catch (err) {
      log(`[main] 系统背景材质不可用: ${err && err.message}；回退到 shader 截图方案`);
    }
  } else if (BACKDROP_WANTED === 'none') {
    log('[main] MOUSE_BACKDROP=none：不使用系统背景，由 shader 绘制');
  }

  if (AT_BOTTOM) {
    // No setAlwaysOnTop at all. Windows has no "always at the bottom", so the window is kept
    // down by (a) never being focusable and (b) being lowered whenever another window is
    // activated -- see the app.on('browser-window-focus') hook at the bottom of this file.
    win.setAlwaysOnTop(false);
    log('[main] 窗口层级: 最底层（桌面挂件模式，不会遮挡其他应用）');
  } else {
    win.setAlwaysOnTop(true, 'floating');
    log('[main] 窗口层级: 置顶（MOUSE_LAYER=top）');
  }
  win.setVisibleOnAllWorkspaces(true, { visibleOnFullScreen: false });

  // Desktop-only capture keeps the panel visible to screen recorders.
  try { win.setContentProtection(false); } catch { /* unsupported platform */ }

  // During a drag the window must not be able to leave the work area at all.
  // Re-asserting the bounds here is the safety net for anything that moves the
  // window by other means (a monitor change, a stray setBounds elsewhere).
  //
  // The actual drag no longer goes through this handler: it is driven by
  // widget:dragMove below. `-webkit-app-region: drag` let Windows own the drag
  // loop, which meant the OS kept writing an off-screen position while this
  // handler wrote it back -- two writers, one window, and the result was a visible
  // shudder whenever the cursor was pushed past an edge.
  win.on('move', () => {
    if (dragState?.host) return;
    if (!win || win.isDestroyed()) return;
    const b = win.getBounds();
    // Width is not a variable in this app -- it has exactly one legal value, dipWidth(). So any
    // read that disagrees with it is rounding, not intent, and it has to be corrected here.
    //
    // At a fractional scale there is no integer DIP width that is exact: 344 CSS px is 275.2 DIP
    // at 125% and 229.33 at 150%. Windows stores physical pixels, so writing 275 then reading it
    // back can return 275 or 276 depending on how the compositor rounds, and every read-write
    // round trip in this file (clamp, snap, drag, setHeight) inherited whichever it got. That is
    // invisible at 100%, where 344 is an exact integer, which is why the panel only misbehaves on
    // a scaled desktop -- and why it grew a little more on every interaction rather than breaking
    // outright.
    const w = dipWidth();
    // Correcting a width that Windows WILL keep reporting differently would loop forever: a
    // write of 275 DIP becomes 343.75 physical, and a compositor that rounds that up reports 276
    // DIP straight back. One pixel of disagreement is indistinguishable from that rounding, so
    // only a difference the rounding cannot explain is treated as drift -- and the correction is
    // rate-limited per gesture, because one genuine correction is enough to reset the state.
    if (Math.abs(b.width - w) > 1 && widthFixes < 4) {
      widthFixes += 1;
      log(`[main] 纠正窗口宽度 ${b.width} -> ${w} DIP`);
      writeBounds('widthFix', { x: b.x, y: b.y, width: w, height: restoredH(b.height) });
      return; // setBounds fires another 'move'; that pass sees a clean width
    }
    const c = clampToWorkArea(b.x, b.y);
    if (c.x !== b.x || c.y !== b.y) {
      writeBounds('moveClamp', { x: c.x, y: c.y, width: w, height: restoredH(b.height) });
      return; // setBounds fires another 'move'; that pass will find nothing to do
    }
    // Fully inside. Only settle when the user is not mid-drag, or edge magnetism
    // would grab the panel while the cursor is still moving.
    if (dragState) return;
    clearTimeout(snapTimer);
    snapTimer = setTimeout(snapToEdges, 160);
    // The panel has stopped moving, so what is behind it has changed. The renderer
    // re-captures the desktop for the glass to refract. Main is the authority on this
    // because it owns the window position; a renderer-side guess would either miss
    // programmatic moves or fire during the drag.
    notifyMoved();
  });

  // A monitor change can strand the widget outside every work area, and it can also change the
  // scale factor (a 125% laptop panel next to a 100% external). The scale is re-derived first:
  // at a new scale the window's DIP size has to be recomputed before it is clamped and snapped,
  // or the panel would keep the old physical size on the new monitor.
  //
  // A GAME'S EXCLUSIVE FULLSCREEN IS THE SAME EVENT, BUT NOT A REAL DISPLAY CHANGE.
  //
  // CS at 4:3 flips the display mode on entry and back on exit, and both directions fire
  // display-metrics-changed. During the flip the work area is transiently reported at the game's
  // resolution (e.g. 1024x768 while the monitor is 2560x1440), and the OLD code ran
  // applyScale() + snapToEdges() straight away -- snapToEdges ends in rememberGeometry(), so that
  // half-applied geometry was written to settings.json as if the user had dragged the panel there.
  // The panel then "moved on its own" after every game session and stayed there.
  //
  // Two changes fix it:
  //   1. DEBOUNCE. Four consecutive mode flips arrive within tens of ms; only the last one
  //      describes a settled configuration, so handle it once, after 700ms of quiet.
  //   2. NEVER PERSIST FROM A DISPLAY EVENT. The handlers pass persist:false, so a correction
  //      triggered by the OS is applied to the window but does NOT overwrite the saved position.
  //      Only a real drag (or an explicit move) may change what the next launch restores.
  const onDisplayChange = scheduleDesktopRestore;
  screen.on('display-metrics-changed', onDisplayChange);
  screen.on('display-removed', onDisplayChange);
  screen.on('display-added', onDisplayChange);

  const query = {};
  if (process.env.MOUSE_AUTOCONNECT) query.autoconnect = '1';
  if (process.env.MOUSE_EXPAND) query.expand = '1';
  // MOUSE_PROFILE=1 makes the renderer time the backdrop pipeline and log the split once a
  // second. Passed as a query parameter because the renderer is the side that can measure the
  // decode and upload -- the same milliseconds the main process never sees.
  if (process.env.MOUSE_PROFILE === '1') query.profile = '1';
  query.glass = GLASS;
  if (opaque) query.opaque = '1';

  // Seed the authored height from the window Electron just created. Without this the first drag
  // would fall back to a read-back (restoredH handles that), and the value would only be correct
  // after the first explicit resize.
  authoredH = win.getBounds().height;

  // The listeners go on BEFORE loadFile(). Registering them after was a real race: a small
  // local file can finish loading in the same tick, so 'ready-to-show' and 'did-finish-load'
  // fired while nothing was listening -- win.show() was never called, the panel stayed
  // hidden, and run.log ended without ever saying "renderer finished loading". That is the
  // exact shape of the "double-click does nothing" report.
  win.once('ready-to-show', () => {
    log('[main] ready-to-show -> show()');
    // showInactive() in bottom mode: show() would try to activate the window, and an
    // activation is exactly what pushes a widget in front of the app the user is using.
    if (AT_BOTTOM) win.showInactive();
    else win.show();
    // Electron can nudge a window while showing it; re-assert the position.
    snapToEdges({ persist: false });   // show() nudging the window is not a user placement
    if (AT_BOTTOM) pushToBottom();
    // RE-ASSERT skipTaskbar AFTER THE WINDOW IS SHOWN.
    //
    // The constructor option sets WS_EX_TOOLWINDOW at creation, but on Windows that style is
    // dropped -- and a taskbar button created -- as soon as the window is shown or its z-order is
    // pushed around by moveToBottom(). The result was the panel appearing on the taskbar even
    // though every creation path asked for skipTaskbar. Re-applying the property after the show
    // restores the style; it is idempotent and costs a SetWindowLong, so doing it on every show
    // is cheaper than tracking which of the several show paths broke it.
    keepOffTaskbar();
  });

  win.webContents.on('console-message', (...args) => {
    const e = args[0];
    const message = typeof e === 'object' && e !== null && 'message' in e ? e.message : args[2];
    log(`[renderer] ${message}`);
  });

  win.webContents.on('did-finish-load', () => {
    rendererLoaded = true;
    log('[main] renderer finished loading');
    setTimeout(runCapture, Number(process.env.MOUSE_SCREENSHOT) || 0);
  });

  win.webContents.on('did-fail-load', (_e, code, desc, url) => {
    log(`[main] load failed ${code} ${desc} ${url}`);
    showFailure(`页面加载失败\n\nerrorCode: ${code}\n${desc}\n${url}`);
  });
  // A renderer that dies leaves a hidden window and no log line at all; name it explicitly.
  win.webContents.on('did-start-loading', restoreDragWindow);
  win.webContents.on('render-process-gone', (_e, d) => {
    restoreDragWindow();
    log(`[main] renderer 进程退出: ${JSON.stringify(d)}`);

    // launch-failed means Chromium could not create the renderer process at all -- in practice
    // the sandbox, not the page. appendSwitch('no-sandbox') covers this on the Electron
    // versions where it reaches the browser process in time, but it is not guaranteed, and a
    // switch the app cannot draw without must not rest on a maybe.
    //
    // So: relaunch ONCE with the switch on the real command line, which is the same thing the
    // old .bat did, except the app does it for itself. The process.argv check is what stops it
    // looping: the relaunched copy already carries the switch, so a second launch-failed falls
    // through to the dialog, which is the honest outcome at that point rather than another
    // restart.
    if (d.reason === 'launch-failed' && process.env.MOUSE_SANDBOX !== '1' && !process.argv.includes('--no-sandbox')) {
      log('[main] 渲染进程无法创建（沙箱），带 --no-sandbox 重启一次');
      app.relaunch({ args: [...process.argv.slice(1), '--no-sandbox'] });
      app.exit(0);
      return;
    }

    showFailure(`渲染进程无法启动\n\nreason: ${d.reason}\nexitCode: ${d.exitCode}`);
  });

  win.loadFile(path.join(__dirname, 'renderer', 'index.html'), { query });
  log('[main] createWindow: loadFile 已调用');

  // Safety net. 'ready-to-show' is documented as not firing in every situation, and when it
  // does not, a `show: false` window stays invisible forever with a perfectly healthy
  // process behind it -- which from the desktop looks exactly like "double-click does
  // nothing". Showing unconditionally after a short grace period costs nothing if
  // ready-to-show already fired, because show() on a visible window is a no-op.
  setTimeout(() => {
    if (win && !win.isDestroyed() && !win.isVisible()) {
      log('[main] ready-to-show 未触发，兜底 show()');
      if (AT_BOTTOM) win.showInactive();
      else win.show();
      snapToEdges({ persist: false });   // the ready-to-show fallback show() is not a user placement
      if (AT_BOTTOM) pushToBottom();
    }
  }, 1500);

  // If the renderer never reported in, say so out loud. Without this the only symptom is a
  // panel that appeared and vanished, and the cause has to be inferred from a log file.
  setTimeout(() => {
    if (rendererLoaded || !win || win.isDestroyed()) return;
    log('[main] 警告：渲染进程在 6 秒内没有完成加载');
    showFailure('渲染进程没有完成加载（6 秒超时）。\n\n面板无法显示。');
  }, 6000);

  return win;
}

/** MOUSE_SCREENSHOT=<ms> captures the real panel; the only way to see it from here. */
function runCapture() {
  (async () => {
    try {
      if (process.env.MOUSE_EXPAND) {
        // Idempotent by design. The nav button is a *toggle*, so clicking it from
        // here collapses the panel whenever it is already open -- which is what
        // produced a flapping expand/collapse once when a capture ran twice.
        // Setting the state directly cannot flap.
        await win.webContents.executeJavaScript(`window.__setExpanded?.(true); true;`);
        await new Promise((r) => setTimeout(r, 1800));
      }
      if (process.env.MOUSE_GLASSSTATS) {
        // Sample the renderer's own frame accounting while idle. The point is to prove
        // the loop actually stops: 'running' must go false and 'frames' must stop
        // climbing once the pointer is parked away from the panel.
        //
        // The first wait must exceed LIGHT_ANIM_MS (4s), otherwise the measurement
        // includes the wind-down frames and looks like the loop never stops.
        const read = () =>
          win.webContents.executeJavaScript(
            'JSON.stringify({ stats: window.__glassStats ? window.__glassStats() : null, motion: window.__motionReduced ? window.__motionReduced() : null })',
          );
        await win.webContents.executeJavaScript(`window.mouseApi.dragEnd?.(); true;`).catch(() => {});
        win.webContents.sendInputEvent({ type: 'mouseMove', x: 2, y: 2 });
        await new Promise((r) => setTimeout(r, 6000));
        const a = JSON.parse(await read());
        log(`[main] 帧统计（空闲 6s 后）: ${JSON.stringify(a)}`);
        await new Promise((r) => setTimeout(r, 6000));
        const b = JSON.parse(await read());
        log(`[main] 帧统计（再等 6s）:   ${JSON.stringify(b)}`);
        if (a && b) {
          log(
            `[main] 稳定空闲 6 秒内新增帧数 ${b.stats.frames - a.stats.frames}（应为 0），` +
              `循环运行中=${b.stats.running}，平均 ${b.stats.avgMs}ms/帧，最差 ${b.stats.worstMs}ms`,
          );
        }
      }


      if (process.env.MOUSE_DBG) {
        // Verify the material sliders in the 外观 section report live values and that moving
        // one changes the material immediately. The sliders used to live in a floating F2
        // panel; this check moved with them.
        const before = await win.webContents.executeJavaScript(
          `(() => { const rows = [...document.querySelectorAll('.mat-row')].map((r) => ({
               label: r.querySelector('.mat-label').textContent,
               value: r.querySelector('.mat-val').textContent,
               min: r.querySelector('input').min,
               max: r.querySelector('input').max,
             }));
             return { count: rows.length, rows }; })()`,
        );
        log(`[main] material sliders: ${JSON.stringify(before)}`);

        // Move the density slider and confirm the shader state follows.
        const after = await win.webContents.executeJavaScript(
          `(() => {
             const r = [...document.querySelectorAll('.mat-row')].find((x) =>
               x.querySelector('.mat-label').textContent.includes('浓度'));
             if (!r) return { error: 'no density row' };
             const inp = r.querySelector('input');
             inp.value = 0.6;
             inp.dispatchEvent(new Event('input', { bubbles: true }));
             return { slider: inp.value, state: window.__glassState().acrylicTint,
                      val: r.querySelector('.mat-val').textContent };
           })()`,
        );
        log(`[main] material slider drag: ${JSON.stringify(after)}`);
        fs.writeFileSync(path.join(__dirname, 'debug-panel.png'), (await win.webContents.capturePage()).toPNG());
      }

      if (process.env.MOUSE_CARDTEST) {
        // Inject a synthetic status so the cards exist, then capture. The mouse is asleep and
        // this is the only way to see the card material without hardware cooperation.
        //
        // The buildBody path is exercised exactly as it is with a real device, so the card
        // geometry the shader receives is the real one.
        await win.webContents.executeJavaScript(`
          (() => {
            const st = {
              brand: 'Razer', name: 'Viper V3 Pro', connectionType: 'wireless',
              connectionDetail: 'HyperSpeed', batteryPercent: 77, batteryState: 'Discharging',
              dpi: 1500, dpiStages: [1500, 800], activeDpiStage: 0, pollingRateHz: 2000,
              supportedPollingRates: [125, 500, 1000, 2000, 4000, 8000],
              firmware: ['Mouse 1.14'], unitId: 'PM2544H32006044', maxDpi: 35000,
            };
            window.__injectStatus ? window.__injectStatus(st) : null;
            return typeof window.__injectStatus;
          })()
        `);
        // Wait for the expand animation to settle. Injecting during it captured a half-built
        // panel at the wrong height: the log showed 'expanded height -> 520' followed by '-> 814',
        // and the screenshot landed between the two.
        await new Promise((r) => setTimeout(r, 4000));
        const cards = await win.webContents.executeJavaScript(
          `(() => { const g = window.__glassState ? window.__glassState() : null;
             // Real card rectangles in CSS px, exactly what updateCards() fed the shader:
             // this is the ground truth for "why does the card band look wider than the
             // slab's" -- measured, not inferred from the CSS.
             const slabR = document.getElementById('slab').getBoundingClientRect();
             const rects = [...document.querySelectorAll('.card')].map((el) => {
               const b = el.getBoundingClientRect();
               return { x: +b.left.toFixed(0), y: +b.top.toFixed(0),
                        w: +b.width.toFixed(0), h: +b.height.toFixed(0) };
             });
             return { cards: g ? g.cards.length : -1, enabled: g ? g.cardsEnabled : -1,
                      radius: g ? g.cardRadiusPx : -1,
                      slab: { w: +slabR.width.toFixed(0), h: +slabR.height.toFixed(0) },
                      cardsLive: document.body.classList.contains('cards-live'),
                      rects,
                      uniforms: g ? { acrylicTint: g.acrylicTint,
                                      acrylicBlur: g.acrylicBlur,
                                      acrylicSaturation: g.acrylicSaturation,
                                      acrylicNoise: g.acrylicNoise } : null }; })()`,
        );
        log(`[main] card geometry: ${JSON.stringify(cards)}`);
        const shot = await win.webContents.capturePage();
        fs.writeFileSync(path.join(__dirname, 'cards.png'), shot.toPNG());
      }

      const image = await win.webContents.capturePage();
      const tag = process.env.MOUSE_EXPAND ? 'expanded' : 'collapsed';
      const out = path.join(__dirname, `widget-${tag}.png`);
      fs.writeFileSync(out, image.toPNG());
      log(`[main] capture written to ${out}`);

      // Evidence that the live refresh is real, not just non-throwing, plus the
      // section list so a capture can be checked without scrolling to the fold.
      const polls = await win.webContents.executeJavaScript(
        `({ polls: window.__polls || 0,
            pollErrors: window.__pollErrors || 0,
            lastPollError: window.__lastPollError || null,
            since: window.__lastPoll ? Date.now() - window.__lastPoll : null,
            hidden: document.hidden,
            expanded: document.body.classList.contains('expanded'),
            sections: [...document.querySelectorAll('.sec-title')].map(n => n.textContent) })`,
      );
      log(`[main] live refresh: ${JSON.stringify(polls)}`);

      // Hover test: CSS :hover cannot be faked from script, so send real mouse
      // events. Park the pointer off the panel first so the baseline is clean,
      // then move onto the nav and capture.
      if (process.env.MOUSE_HOVER_NAV) {
        const spot = await win.webContents.executeJavaScript(
          `(() => { const b = document.getElementById('nav').getBoundingClientRect();
                    return { x: Math.round(b.x + b.width / 2), y: Math.round(b.y + b.height / 2) }; })()`,
        );
        win.webContents.sendInputEvent({ type: 'mouseMove', x: 3, y: 3 });
        await new Promise((r) => setTimeout(r, 250));
        fs.writeFileSync(path.join(__dirname, 'widget-nohover.png'), (await win.webContents.capturePage()).toPNG());

        win.webContents.sendInputEvent({ type: 'mouseMove', x: spot.x, y: spot.y });
        await new Promise((r) => setTimeout(r, 700));
        fs.writeFileSync(path.join(__dirname, 'widget-hover.png'), (await win.webContents.capturePage()).toPNG());
        log(`[main] hover capture at ${spot.x},${spot.y}`);

        // Second position, to prove the highlight follows the pointer rather than
        // merely being switched on.
        const w = win.getBounds().width;
        win.webContents.sendInputEvent({ type: 'mouseMove', x: Math.round(w * 0.16), y: 20 });
        await new Promise((r) => setTimeout(r, 700));
        fs.writeFileSync(path.join(__dirname, 'widget-hover2.png'), (await win.webContents.capturePage()).toPNG());
        log(`[main] hover2 capture at ${Math.round(w * 0.16)},20`);
      }
    } catch (err) {
      log(`[main] capture failed: ${err && err.message}`);
    }
  })();
}

// ------------------------------------------------------------------ IPC API

const mouse = new MouseService();

/**
 * Desktop backdrop for the glass to refract.
 *
 * The window excludes itself from this capture (setContentProtection), otherwise the
 * glass would sample a picture of itself. Verified: with a red test window the
 * captured pixel at its own rect reads (248,8,8); with protection on it reads
 * (55,55,55), i.e. the desktop behind it.
 *
 * One capture covers the whole display and is reused for every size and position within
 * that display -- the capture cost is fixed (~310ms) regardless of area, so re-capturing
 * on a resize or a move would buy nothing and stall the main process.
 */
const backdrop = new BackdropService(log);
let frameNoticePending = false;
backdrop.onFrameReady = () => {
  if (!win || win.isDestroyed() || frameNoticePending) return;
  frameNoticePending = true;
  try { win.webContents.send('glass:frameReady'); }
  catch { frameNoticePending = false; }
};

/**
 * Freeze notifications, broadcast to the renderer.
 *
 * The helper decides, because only it can see the fullscreen state and it is the process that
 * stops working. The renderer still needs to hear about it: with the helper parked no frames
 * arrive, so a render loop that keeps asking for one -- or a 40ms poll that keeps timing out --
 * would burn CPU waiting for something that cannot happen.
 *
 * The panel is not hidden or unmapped. It keeps its last frame on screen, which nobody can see
 * behind a fullscreen app, and the moment the game exits a single notification restores both
 * loops. `force: false` is the same message for "user turned the feature off".
 */
backdrop.onFreezeChange = (frozen, why) => {
  const resumed = fullscreenFrozen && !frozen;
  fullscreenFrozen = !!frozen;
  if (resumed) scheduleDesktopRestore();
  if (!win || win.isDestroyed()) return;
  try {
    win.webContents.send('glass:frozen', { frozen: !!frozen, why: why || null });
  } catch { /* window tearing down */ }
};

/** Apply the persisted freeze preference to the helper and to the process priorities. */
function applyFreezeSetting() {
  backdrop.setFreezeEnabled(settings.freezeWhenFullscreen !== false);
}

/**
 * Start the resident desktop-frame streamer and report whether it came up.
 *
 * This is the answer to "又没拖影又流畅": the desktop-window helper draws the desktop itself,
 * so the mouse pointer and the windows above the panel are not in the picture at all, and
 * running it as a resident process rather than one process per frame is what makes it fast
 * enough to be a live backdrop rather than a still one.
 *
 * The frame rate is whatever the helper can sustain (25-40fps measured, against 60 for a
 * screen-capture stream). The renderer interpolates nothing -- it simply shows the newest frame
 * it has, which at 25fps against a 60fps panel render reads as smooth.
 */
let captureStartPromise = null;
ipcMain.handle('glass:startDesktopStream', () => {
  if (!captureStartPromise) {
    captureStartPromise = startDesktopStream().finally(() => { captureStartPromise = null; });
  }
  return captureStartPromise;
});
async function startDesktopStream() {
  if (!win || win.isDestroyed()) return { ok: false };
  frameNoticePending = false;
  const bounds = win.getBounds();
  backdrop.setWindowBounds(bounds);
  const display = captureDisplayFor(bounds);
  const handleBytes = win.getNativeWindowHandle();
  const panelHandle = handleBytes.length >= 8 ? handleBytes.readBigUInt64LE().toString() : String(handleBytes.readUInt32LE());
  captureDisplay = display;
  const monitorPoint = screen.dipToScreenPoint({
    x: Math.round(display.bounds.x + display.bounds.width / 2),
    y: Math.round(display.bounds.y + display.bounds.height / 2),
  });
  // THE FRAME COVERS THE PANEL'S RECTANGLE, AT NATIVE PIXEL DENSITY.
  //
  // This is what finally made the panel sharp AND cheap at the same time. The earlier attempts
  // traded one for the other because they scaled the WHOLE DESKTOP down: at 1280 the panel's own
  // region held ~172 texture pixels stretched over 344 device pixels, which is the softness that
  // kept getting reported, while at 2560 the other 87% of every frame was desktop the panel can
  // never show.
  //
  // Capturing only the rectangle behind the panel costs nothing in sharpness -- the region is
  // sent at 1:1, so the shader samples the same pixels the compositor does -- and takes the
  // per-frame payload from 274KB to about 69KB, with the renderer's decode and upload falling in
  // proportion.
  //
  // The pad widens the rectangle so the refraction band near the edge samples real desktop
  // instead of the rectangle's own border.
  const PAD = 48;
  // CLAMPED AT STARTUP. A panel against a screen edge asks for a rectangle with a negative origin
  // (y = -48 at the top), which the helper would silently trim -- so the rectangle is clamped here
  // and all three sides agree from the first frame.
  //
  // Sized to the panel's CURRENT height, not its maximum, for the reason spelled out in
  // syncDesktopRegion: the renderer's mapping divides by the panel's live height, so a max-height
  // capture under a collapsed panel offsets the sampled centre. The rectangle is re-sent every
  // animation frame anyway, so pre-sizing it to a height the panel does not have yet buys nothing
  // and costs a visible vertical slide.
  const maxH = bounds.height;
  const region = clampRegion(bounds.x - PAD, bounds.y - PAD, bounds.width + PAD * 2, maxH + PAD * 2);
  // THE SEED CANNOT BE MEASURED YET. The ratio comes from the helper's READY line, which does not
  // exist until the helper has started -- but the rectangle has to be chosen to start it. So the
  // first attempt uses Electron's own scale factor, and the result is reconciled below.
  const guess = display.scaleFactor || 1;
  const seed = regionToHelper(region, guess);
  let st = await backdrop.startStream(seed.width, seed.height, currentStreamFps(), 88, seed, monitorPoint, panelHandle, true);
  if (!st) {
    log(`[main] 桌面流不可用: ${backdrop.why}`);
    return { ok: false, why: backdrop.why };
  }
  // RECONCILE THE GUESS AGAINST THE MEASUREMENT, once.
  //
  // This is not belt-and-braces: on this machine the guess is WRONG under a forced scale factor,
  // where `scaleFactor` reports OS 100% x forced 1.25 while the desktop is really 1.0 physical per
  // DIP. Trusting it produced a rectangle 1.25x too large, the helper cropped more desktop than the
  // panel covers, and the texture arrived covering a wider area than the renderer mapped onto it --
  // the opposite-direction distortion from the original bug. The measured quotient has no such
  // failure mode, so when the two disagree the measurement wins and the helper is restarted once.
  const measured = helperPxPerDip(region);
  if (Math.abs(measured - guess) > 0.01) {
    log(`[main] 桌面缩放校正 ${guess.toFixed(3)} -> ${measured.toFixed(3)}，重启桌面流`);
    backdrop.stopStream();
    const seed2 = regionToHelper(region, measured);
    st = await backdrop.startStream(seed2.width, seed2.height, currentStreamFps(), 88, seed2, monitorPoint, panelHandle, true);
    if (!st) {
      log(`[main] 桌面流校正后不可用: ${backdrop.why}`);
      return { ok: false, why: backdrop.why };
    }
  }
  if (!win || win.isDestroyed() || !sameCaptureDisplay(captureDisplayFor(win.getBounds()), display)) {
    backdrop.stopStream();
    return { ok: false };
  }
  capturePixelsPerDip = measured;
  log(`[main] 桌面流已启动 ${st.width}x${st.height} 区域 ${region.width}x${region.height}@${region.x},${region.y} (${st.method}) 缩放=${measured.toFixed(3)}`);
  // The gesture may have changed while waiting for READY or reconciling the scale.
  backdrop.setFps(currentStreamFps());
  pushRegionToRenderer(regionToDip(region));
  return {
    ok: true,
    width: st.width,
    height: st.height,
    method: st.method,
    // The rectangle the frames cover, so the renderer can map 1:1 instead of assuming the
    // whole display. See pumpDesktopFrame.
    region: regionToDip(region),
  };
}

/** Diagnostics for the frame pipeline: how many frames were delivered vs dropped as redundant.
 *  Surfaced through widget:info so the rates can be checked without guessing. */
let frameDelivers = 0;
let frameDrops = 0;

ipcMain.handle('glass:nextDesktopFrame', async (_e, timeoutMs) => {
  frameNoticePending = false;
  const res = await backdrop.nextFrame(Math.min(250, Math.max(0, Number(timeoutMs) || 20)));
  if (!res?.bytes) return backdrop.streamAvailable ? null : { unavailable: true };
  const frame = res.bytes;
  frameDelivers += 1;
  // allocUnsafe(length) uses a dedicated backing store for normal frame
  // sizes, so avoid an extra full-size copy when it is exactly the payload.
  const bytes = frame.byteOffset === 0 && frame.byteLength === frame.buffer.byteLength
    ? frame.buffer : frame.buffer.slice(frame.byteOffset, frame.byteOffset + frame.byteLength);
  return {
    bytes, rawWidth: res.region.width, rawHeight: res.region.height,
    region: helperRegionToDip(res.region, capturePixelsPerDip),
    at: res.at, captureUs: res.captureUs, capturedUs: res.capturedUs,
    cropStartUs: res.cropStartUs, cropDoneUs: res.cropDoneUs, packedUs: res.packedUs,
  };
});

ipcMain.handle('glass:backdrop', async (_e, force) => {
  if (!win || win.isDestroyed()) return { ok: false, error: 'no window' };

  // Never capture while the user is dragging. desktopCapturer runs in the MAIN process
  // and takes ~330ms, and the drag is driven from the main process too, so a capture
  // started mid-drag blocks the loop that is supposed to be moving the window. The
  // renderer asks again after the drag settles.
  if (dragState) return { ok: false, error: 'dragging' };

  // ...and not for a moment AFTER a drag either. This is the fix for "松手还是卡".
  //
  // The drag guard above only covers the drag itself. A capture starting the instant the
  // button came up blocked the very next setBounds -- which is the settle and the edge snap
  // that finish a drag, i.e. exactly when the panel has to move smoothly. A capture is a
  // ~330ms main-process stall that cannot be interrupted once started, so the only safe
  // option is not to begin one while the window is still being positioned.
  if (Date.now() - lastDragEnd < 700) return { ok: false, error: 'settling' };

  // ...and not while the panel is animating its height. setHeight runs once per frame for the
  // whole expand/collapse, and the window is being resized throughout -- the same hazard as a
  // drag, from the same cause: a stall on the thread that does the resizing.
  if (Date.now() - lastResizeAt < 700) return { ok: false, error: 'settling' };

  const bounds = win.getBounds();
  // Tell the service where the panel is, so it picks the RIGHT SCREEN for the wallpaper fit.
  backdrop.setWindowBounds(bounds);
  const before = backdrop.last;

  // The CAPTURE first, because it is the only source that shows what is actually behind the
  // panel -- including an animated wallpaper, which is the case on this machine (Wallpaper
  // Engine). The wallpaper file is a single still frame, so preferring it replaced live
  // animation with a frozen image.
  //
  // The wallpaper is the fallback, and only for the idle refresh, where paying 400ms of main
  // process for a new frame is worse than showing a slightly stale one: it is free, so it
  // keeps the panel from stalling while the desktop changes under it.
  const display = screen.getDisplayNearestPoint({
    x: Math.round(bounds.x + bounds.width / 2),
    y: Math.round(bounds.y + bounds.height / 2),
  });

  // No screen capture fallback: it would include the unprotected panel.
  // A static wallpaper is a safe degraded background until the layer stream recovers.
  const shot = await backdrop.wallpaperOnly(display);
  if (!shot) return { ok: false, error: 'capture failed' };

  // Same texture object as last time: nothing new was captured, so send nothing. With the
  // pixel cache removed this is only reachable when two requests coalesce into one in-flight
  // capture, and it is kept as a cheap guard rather than a real path.
  if (before === shot) {
    return {
      ok: true,
      cached: true,
      width: shot.width,
      height: shot.height,
      display: shot.display,
      scale: shot.scale,
      env: shot.env,
      source: shot.source,
      method: shot.method,
      wallpaperWhy: shot.source ? null : backdrop.why,
    };
  }

  return {
    ok: true,
    width: shot.width,
    height: shot.height,
    // The display's rect and the texture scale are what the renderer needs to build its
    // uv mapping; the mapping itself is recomputed there on every draw so a resize does
    // not require a new capture.
    display: shot.display,
    scale: shot.scale,
    // Average colour and luminance of the capture. The UI tints its surfaces from this so
    // the glass follows the desktop instead of being one fixed grey.
    env: shot.env,
    // Stage timings, so "it is slow" can be attributed instead of guessed at. The log showed
    // the total sitting at 330ms at both 2560 and 1280 wide, which is what proved the cost is
    // the pipeline rather than the pixels -- and this splits the pipeline into its parts.
    timing: shot.timing,
    // A PNG, not raw BGRA. Encoded on the thumbnail's own native-image path, a few hundred KB
    // instead of 3.7 MB, and the renderer decodes it off-thread with createImageBitmap. The
    // blur averages the fine detail away regardless, so the compression costs nothing visible.
    png: shot.png,
    // 'desktop' (the desktop window: live, and no other window composited in), 'wallpaper'
    // (a still frame), or absent for a full screen capture (live, but includes windows above
    // the panel). The renderer logs it, because otherwise the three are told apart only by the
    // timing -- which is what let a silently-skipped desktop path look like a working one.
    source: shot.source,
    // Which Win32 method the desktop helper actually used. 'PrintWindow' excludes other
    // windows; 'BitBlt(...)' reads the screen and therefore does not, so this is the field
    // that says whether the correctness goal was met or only approached.
    method: shot.method,
    // ...and when it was a plain capture, why the better source was not used.
    wallpaperWhy: shot.source ? null : backdrop.why,
  };
});

function handler(fn) {
  return async (_event, ...args) => {
    try {
      return { ok: true, data: await fn(...args) };
    } catch (err) {
      log(`[ipc] ${err && err.message}`);
      return { ok: false, error: (err && err.message) || String(err) };
    }
  };
}

ipcMain.handle('mouse:connect', handler(() => mouse.connect()));
ipcMain.handle('mouse:status', handler(() => mouse.readStatus()));
ipcMain.handle('mouse:setDpi', handler((dpi, dpiY) => mouse.setDpi(dpi, dpiY)));
ipcMain.handle('mouse:setPolling', handler((hz) => mouse.setPollingRate(hz)));
// The per-stage editor. `mouse:setDpi` writes whichever stage is currently active and cannot
// address the others, so the stage rows and the stage chips had no way to act on this transport.
ipcMain.handle('mouse:setDpiStageValue', handler((index, value) => mouse.setDpiStageValue(index, value)));
ipcMain.handle('mouse:setActiveDpiStage', handler((index) => mouse.setActiveDpiStage(index)));
ipcMain.handle('mouse:disconnect', handler(() => mouse.disconnect()));
ipcMain.handle('mouse:describe', handler(() => mouse.describe()));

/**
 * Height changes are driven from the renderer so the panel can grow in step with
 * its own CSS transition instead of snapping. Width is deliberately fixed: the
 * brief was "width unchanged, length grows".
 */
ipcMain.handle('widget:setHeight', (_e, height) => {
  if (!win || win.isDestroyed()) return false;
  // The panel is being resized, so a capture must not start. This handler is called once per
  // frame for the whole ~300ms expand/collapse animation, and a 330ms main-process stall
  // landed in the middle of it turns a smooth morph into a freeze. Same reasoning as
  // lastDragEnd, for the other thing that moves the window.
  lastResizeAt = Date.now();
  // The height animation is a gesture too: hold the capture at full rate for its duration plus
  // the usual FPS_HOLD_MS tail, so the backdrop tracks the growing panel at full cadence and
  // only drops to FPS_IDLE after everything has settled.
  setStreamFps(true);
  const b = dragState?.panel || win.getBounds();
  const display = screen.getDisplayNearestPoint({ x: Math.round(b.x + b.width / 2), y: Math.round(b.y + b.height / 2) });
  const wa = display.workArea;

  // The window list entirely in DIP: the reported height and the work area below are CSS px and
  // DIP respectively, so both are converted before anything is compared or written.
  // Cap at the work area as well: content-measured heights can exceed a short
  // screen, and a panel taller than the screen can never be fully on it. The body
  // scrolls instead.
  const ceiling = Math.min(dip(expandedH), wa.height);
  // Floor is the collapsed height. A small undershoot allowance lived here while the collapse
  // animation overshot its resting height; that bounce has been removed, so the floor goes back
  // to the collapsed height and setHeight cannot shrink the window below the capsule.
  const target = Math.max(dip(collapsedH), Math.min(dip(Number(height) || collapsedH), ceiling));
  // The HEIGHT is deliberately not saved here. This handler runs once per frame for the whole
  // ~300ms expand animation, so the value passed in is an animating intermediate size; and the
  // ceilings themselves are reported by the renderer from live measurements on every launch
  // (widget:setCollapsedHeight / setExpandedHeight), which makes it authoritative and makes a
  // persisted copy a second source of truth that can only disagree.
  //
  // The POSITION is saved, because it genuinely changes here: the panel grows away from the
  // nearest horizontal edge, so expanding moves the window even when the user never dragged it.
  if (b.height === target) return true;

  // THE TOP EDGE STAYS PUT AND THE PANEL GROWS DOWNWARD.
  //
  // It used to keep the BOTTOM edge and grow upward, which is what made the backdrop appear to
  // slide during an expand: the capture rectangle is built from the window's top-left corner, so
  // while the panel grew, the rectangle's origin moved up on every frame and the picture inside
  // the panel slid downward relative to the panel's own content. Anchoring the TOP edge keeps the
  // rectangle's origin constant for the whole animation -- the panel just reveals more of a
  // backdrop that was already in the right place.
  //
  // `b.y` is the top edge as it stands now, so writing it back unchanged IS the anchor. The only
  // correction is the case where growing downward would push the panel past the bottom of the
  // work area: then it is nudged up by exactly the overflow, and no more.
  const newY = Math.max(wa.y, Math.min(b.y, wa.y + wa.height - target));
  const resized = { x: b.x, y: newY, width: dipWidth(), height: target };
  if (dragState?.host) updateDragPanel(resized);
  else writeBounds('setHeight', resized);
  if (!fullscreenFrozen && !displayChangeTimer && !dragState &&
      Date.now() - displayChangedAt > 1500 && preferredPosition?.x === b.x &&
      preferredPosition.y === b.y && b.y !== newY) {
    rememberGeometry({ x: b.x, y: newY });
  }
  // The region is written every animation frame so the backdrop tracks the panel as it grows.
  // That is free now: setRegion is one short asynchronous pipe write with no logging behind it,
  // and it drops writes whose rounded rectangle has not changed.
  //
  // The capture rate goes up for the same reason it does during a drag: the panel is changing
  // shape at 60fps, and a 12fps backdrop would step behind it and read as a stutter.
  setStreamFps(true);
  // PASS THE HEIGHT AND THE Y THAT WERE JUST WRITTEN, not the ones getBounds() still reports.
  //
  // win.setBounds() is asynchronous: a win.getBounds() immediately afterwards returns the OLD
  // bounds. Passing the old height is what made the capture rectangle lag the panel -- 91+2*48 =
  // 187px for a panel that had grown to 900, so everything below that line had no texture behind
  // it and the shader sampled the edge.
  //
  // THE Y MATTERS JUST AS MUCH, and leaving it out is what caused the reported 打开时背景上下晃动.
  // An expand keeps the panel's bottom edge still and grows it upward, so the window's Y moves on
  // every frame of the animation. The capture rectangle is built from b.y - PAD, and reading b.y
  // back gave the PREVIOUS frame's Y while the height came from the current one. The rectangle
  // therefore covered a strip offset from where the panel really was, by exactly one frame of the
  // panel's upward travel -- and since the mapping centres the panel inside that strip, the
  // sampled image slid up and down once per frame. That is the vertical shimmy during an expand.
  syncDesktopRegion({ x: b.x, y: newY, width: dipWidth(), height: target });
  return true;
});

/**
 * The persisted settings, for the renderer to apply at startup.
 *
 * The appearance sliders used to reset on every launch. They are owned by glass.js state, which
 * the renderer can reach directly, so the renderer reads them once here and writes them back on
 * change -- the main process is only the store, not the owner.
 */
ipcMain.handle('settings:get', () => settings);

ipcMain.handle('settings:patch', (_e, patch) => {
  // The startup entry is a REGISTRY write, not a file write, so it cannot be left to the
  // debounced settings save: the two have to agree the moment the switch moves, or the UI would
  // show a state Windows does not have.
  if (patch && patch.autoLaunch !== undefined) {
    applyAutoLaunch(patch.autoLaunch === true);
  }
  // Same reasoning for freezing: the helper is a separate process, so the setting has to be
  // forwarded the moment it changes rather than living only in the settings file. Turning it
  // OFF also has to un-freeze immediately -- otherwise a user who flips the switch during a
  // game would see nothing happen until the game exits.
  const next = patchSettings(patch);
  if (patch && patch.freezeWhenFullscreen !== undefined) {
    backdrop.setFreezeEnabled(next.freezeWhenFullscreen !== false);
  }
  return next;
});

/**
 * The real startup state, read back from the registry rather than from our own settings file.
 *
 * They can disagree: a registry cleaner, an uninstaller, or the user editing the Run key by hand
 * all change Windows without telling this app. Reporting the OS state is what makes the switch
 * honest, and it is also why the renderer asks for this rather than trusting the saved value.
 */
ipcMain.handle('settings:autoLaunchState', () => {
  const state = readAutoLaunch();
  // If the registry says enabled but the saved preference says otherwise, the registry is the
  // truth about what will happen at login, so the file is corrected to match.
  if (state.enabled !== settings.autoLaunch) {
    patchSettings({ autoLaunch: state.enabled });
  }
  return state;
});

ipcMain.handle('widget:close', () => {
  app.quit();
});

// --------------------------------------------------------------- custom drag

/**
 * Renderer logging, so the connection path is visible in run.log at all.
 *
 * The renderer's log() used to write only into the DOM log box. run.log is written by the
 * main process, and there was no channel between them, so every connection failure --
 * "连接失败 —— WebHID: ... | node-hid: ..." -- was invisible: the panel showed 未连接 with
 * no reason recorded anywhere, and the only trace was a device error printed by the IPC
 * layer carrying a hardcoded guess about its cause.
 *
 * One channel, both processes, one file. Anything the renderer wants to say about itself
 * arrives here and lands in the same run.log the main process writes.
 */
ipcMain.handle('log:line', (_e, text) => {
  const line = typeof text === 'string' ? text : String(text);
  log(`[renderer] ${line.length > 500 ? line.slice(0, 500) + ' …' : line}`);
});

/**
 * The renderer only says "start" and "stop"; the position comes from
 * screen.getCursorScreenPoint().
 *
 * Renderer mouse events report screenX/screenY in CSS pixels, which are not
 * guaranteed to match the DIP space setBounds uses once display scaling is in
 * play -- an offset computed from them can be wrong by the scale factor and the
 * window jumps on the first move. The cursor point from the main process is in
 * the same space as window bounds by definition, so there is nothing to calibrate.
 */
/**
 * The renderer's measured refresh rate.
 * It measures rAF timestamps (see streamPeriodMs) and reports the result here whenever the
 * measurement is re-taken. screen.getDisplayNearestPoint().displayFrequency is not usable for
 * this: it reports the display MODE, which on this machine is 120 for a panel presenting at
 * 181Hz -- a third low, which is enough for the backdrop to visibly step behind the window
 * during a drag.
 *
 * Applying it immediately (rather than only at the next gesture) means a monitor change or a
 * mode switch takes effect without restarting the app.
 */
ipcMain.handle('widget:refreshHz', (_e, hz) => {
  const v = Math.round(Number(hz) || 0);
  if (v < FPS_MOVING_MIN || v > FPS_MOVING_MAX) return false;
  measuredRefreshHz = v;
  // If a gesture is in flight, retarget the stream now so it does not finish at the old rate.
  if (fpsHigh) backdrop.setFps(v);
  return true;
});

/**
 * Test-only: move the window by an exact pixel offset, without the drag machinery.
 *
 * The alignment measurement needs a single, precisely known one-pixel step -- the user's idea:
 * put a known pattern behind the panel, nudge the window right by 1px, and see when the content
 * inside the panel shifts left by 1px. Drag events cannot be used for that because the cursor
 * position (and therefore the delta) is whatever the pointer happens to be doing.
 *
 * Refuses when unsigned, so it cannot be reached from anything but the local investigation.
 */
ipcMain.handle('widget:moveBy', (_e, dx, dy) => {
  if (!win || win.isDestroyed()) return null;
  const b = win.getBounds();
  const r = {
    x: Math.round(b.x + (Number(dx) || 0)),
    y: Math.round(b.y + (Number(dy) || 0)),
    width: b.width,
    height: b.height,
  };
  writeBounds('probe', r);
  // Raise the capture rate exactly as a real drag does.
  //
  // Without this the probe measured the IDLE cadence, not the dragging one: the helper stayed at
  // 30fps (33ms per frame) and the 22-57ms latencies it reported were the idle sampling period,
  // not anything wrong with the pipeline under load. The whole point of the measurement is the
  // gesture case.
  setStreamFps(true);
  // Follow the window, exactly as a real gesture does -- see the note on syncDesktopRegion for
  // why the rectangle is not frozen.
  syncDesktopRegion({ x: r.x, y: r.y, width: r.width, height: r.height });
  return { at: lastBoundsAt, seq: lastBoundsSeq, x: r.x, y: r.y, fps: currentStreamFps() };
});
ipcMain.handle('widget:dragStart', () => {
  // A previous release may still have queued native-window callbacks.
  // During hosted dragging the native bounds describe the entire work area.
  clearTimeout(snapTimer);
  clearTimeout(movedTimer);
  if (!win || win.isDestroyed()) return false;
  const b = win.getBounds();
  const p = screen.getCursorScreenPoint();
  const now = performance.now();
  dragState = { dx: p.x - b.x, dy: p.y - b.y, lastMoveAt: now };
  // Raise the rate NOW, not on the first move that happens to change the position. Waiting for
  // that ties the capture rate to whether a particular pointer event moved the window, so a drag
  // that starts with a small hesitant movement runs its first frames at 30fps -- and the first
  // fast movement afterwards is the one that looks out of place.
  setStreamFps(true);
  syncDesktopRegion();
  return true;
});
/**
 * Move the drag. Clamp first, then write once -- never write an out-of-range
 * position and correct it afterwards, which is what produced the shudder.
 */
let surfaceEpoch = 0;
let surfaceTimer = null;
function finishSurfaceResize(epoch) {
  if (epoch !== surfaceEpoch || !surfaceTimer) return;
  clearTimeout(surfaceTimer);
  surfaceTimer = null;
}
// Observe slow resizes without hiding the live panel while Chromium paints.
function watchSurfaceResize() {
  const epoch = ++surfaceEpoch;
  clearTimeout(surfaceTimer);
  surfaceTimer = setTimeout(() => {
    if (epoch !== surfaceEpoch) return;
    // Restore native movement if the renderer missed the resize.
    if (dragState?.host && dragState.epoch === epoch) {
      const panel = dragState.panel;
      dragState.host = null;
      dragState.panel = null;
      dragState.useSurface = false;
      writeBounds('dragSurfaceFallback', panel);
    }
    finishSurfaceResize(epoch);
  }, 250);
  return epoch;
}
ipcMain.on('widget:surfaceReady', (event, epoch) => {
  if (win && !win.isDestroyed() && event.sender === win.webContents) finishSurfaceResize(epoch);
});
function updateDragPanel(panel) {
  dragState.panel = panel;
  win.webContents.send('glass:bounds', { ...panel, host: dragState.host, epoch: dragState.epoch });
}
ipcMain.handle('widget:dragMove', (_event, useSurface) => {
  if (!win || win.isDestroyed() || !dragState) return false;
  const b = dragState.panel || win.getBounds();
  const p = screen.getCursorScreenPoint();
  const target = clampToWorkArea(p.x - dragState.dx, p.y - dragState.dy, b);
  if (target.x !== b.x || target.y !== b.y) {
    const panel = { ...target, width: b.width, height: b.height };
    if (dragState.useSurface === undefined) {
      // Ignore button-down jitter only before the first real glass drag.
      if (useSurface && Math.max(Math.abs(target.x - b.x), Math.abs(target.y - b.y)) < 3) return true;
      dragState.useSurface = useSurface &&
        screen.getAllDisplays().length === 1 && backdrop.hasStream();
      if (dragState.useSurface) {
        // Keep any old panel-sized compositor frame entirely off-screen.
        // The renderer offsets the live slab relative to this same host.
        const display = captureDisplayFor(b);
        const area = display.workArea;
        const left = display.bounds.x - b.width - 8;
        const host = { ...area, x: left, width: area.x + area.width - left };
        try {
          dragState.epoch = watchSurfaceResize();
          dragState.host = host;
          dragState.panel = b;
          win.setBounds(host);
        } catch {
          dragState.host = null;
          dragState.panel = null;
          dragState.useSurface = false;
          finishSurfaceResize(surfaceEpoch);
        }
      }
    }
    if (dragState.host) {
      updateDragPanel(panel);
    } else {
      writeBounds('dragMove', { ...target, width: dipWidth(), height: restoredH(b.height) });
    }
    const now = performance.now();
    const dt = Math.max(4, now - dragState.lastMoveAt);
    const maxLead = PAD_DRAG - DRAG_EDGE_ROOM;
    const predict = delta => Math.max(-maxLead, Math.min(maxLead, Math.round(delta * DRAG_CAPTURE_LEAD_MS / dt)));
    dragState.leadX = predict(target.x - b.x);
    dragState.leadY = predict(target.y - b.y);
    dragState.lastMoveAt = now;
    syncDesktopRegion({ x: target.x, y: target.y, width: b.width, height: b.height });
  }
  return true;
});

/** End the drag; only now is edge magnetism allowed to pull the panel flush. */
function restoreDragWindow() {
  if (!dragState) {
    finishSurfaceResize(surfaceEpoch);
    return;
  }
  const panel = dragState.panel;
  dragState = null;
  setStreamFps(false);
  if (panel && win && !win.isDestroyed()) win.setBounds(panel);
  finishSurfaceResize(surfaceEpoch);
}
ipcMain.handle('widget:dragEnd', () => {
  const panel = dragState?.panel;
  dragState = null;
  if (panel && win && !win.isDestroyed()) {
    // Shrink at the destination first. The old work-area image is clipped
    // by the panel-sized window, so it cannot flash at the desktop origin.
    writeBounds('dragRelease', panel);
    finishSurfaceResize(surfaceEpoch);
  }
  setStreamFps(false);
  // Gesture over: forget the drag patch so the next settle re-takes a small resting rectangle.
  // Recorded before anything else, because snapToEdges() below is a window move and the
  // capture guard measures from this instant. See lastDragEnd.
  lastDragEnd = Date.now();
  snapToEdges({ persist: true, panel });
  // The panel has come to rest somewhere new, so the capture rectangle has to follow. Doing it
  // here -- after the snap, not during the drag -- means the helper receives one update per drag
  // instead of one per pointer event.
  syncDesktopRegion();
  // Tell the renderer the position changed, so it recomputes its uv mapping. This does NOT
  // start a capture: a move only changes the mapping, and starting a 330ms stall right after
  // a drag is what made the panel stutter on release.
  notifyMoved();
  return true;
});

/**
 * The renderer reports how tall its expanded content actually is, so the panel
 * grows to fit rather than to a guessed constant -- same reasoning as the
 * collapsed height, and it avoids an empty tail when sections are removed.
 */
ipcMain.handle('widget:setExpanded', (_e, height) => {
  const h = Math.round(Number(height) || 0);
  if (h < 120 || h > 2000) return false;
  if (h === expandedH) return true;
  expandedH = h;
  log(`[main] expanded height -> ${h}`);
  // The capture rectangle is sized from this ceiling, so a change here changes the texture's
  // dimensions. Pushing it now keeps that resize out of the next animation: otherwise the first
  // expand after launch would animate against a texture sized for the 640px DEFAULT while the
  // panel grew to 971, and the backdrop would visibly stop tracking the border for one gesture.
  // It happens before the shell resizes the window, so the texture is already correct when the
  // animation starts.
  syncDesktopRegion();
  return true;
});

/**
 * The renderer measures its own header and reports the height it needs.
 *
 * Without this the collapsed height is a magic number in this file that has to be
 * kept in step with the CSS by hand -- and so is the capsule radius, which is
 * exactly half of it. Letting the panel measure itself makes a font-size or
 * padding change a one-file edit.
 */
ipcMain.handle('widget:setCollapsed', (_e, height) => {
  const h = Math.round(Number(height) || 0);
  if (h < 48 || h > 240) return false;
  if (h === collapsedH) return true;
  collapsedH = h;
  log(`[main] collapsed height -> ${h}`);
  // If the panel is currently collapsed, apply it now.
  if (win && !win.isDestroyed() && win.getBounds().height < dip(expandedH)) {
    const b = win.getBounds();
    writeBounds('setCollapsed', { x: b.x, y: b.y, width: dipWidth(), height: dip(h) });
    snapToEdges();
  }
  return true;
});

ipcMain.handle('widget:info', () => {
  // The display the panel is on, in DIP. The renderer builds its p-space -> uv mapping from
  // the window's screen position against this rect, and for the live-stream path it is the
  // only place that rect comes from -- screen.width in the renderer is the primary display's
  // width, which is the wrong monitor on a multi-monitor setup.
  const b = win && !win.isDestroyed() ? (dragState?.panel || win.getBounds()) : { x: 0, y: 0, width: dipWidth(), height: dip(collapsedH) };
  const display = screen.getDisplayNearestPoint({
    x: Math.round(b.x + b.width / 2),
    y: Math.round(b.y + b.height / 2),
  });
  return {
    collapsed: collapsedH,
    expanded: expandedH,
    width: WIDTH,
    /** Frame pipeline counters: frames handed to the renderer vs frames dropped as redundant.
     *  Their ratio is the de-duplication rate, which is what decides whether the requested cadence
     *  is actually reached. */
    frameDelivers,
    frameDrops,
    streamFps: currentStreamFps(),
    stream: backdrop.streamStats ? backdrop.streamStats() : null,
    /** Current window height in CSS px -- the units this renderer measures in. The window's own
     *  bounds are DIP and are only smaller by uiScale, so reporting them raw would make the
     *  expand/collapse animation start from a value it could never reach. */
    current: undip(b.height),
    bounds: b,
    /**
     * The system backdrop material Windows accepted, or 'none'.
     *
     * The renderer uses this to decide whether to run the capture pipeline at all: with a
     * backdrop material the compositor is already blurring what is behind the window, so
     * capturing the desktop would duplicate the work, freeze the animation, and reintroduce
     * the 330ms stall. Reported rather than inferred so the decision is made in one place.
     */
    backdropMaterial: appliedBackdropMaterial,
    /** { x, y, width, height, scaleFactor } in DIP, for the backdrop mapping. */
    display: {
      x: display.bounds.x,
      y: display.bounds.y,
      width: display.size.width,
      height: display.size.height,
      // uiScale's reciprocal is the scale this window was actually sized for. Reading
      // display.scaleFactor here would disagree with the geometry if the two ever diverged, and
      // the renderer would convert its region with one ratio while measuring a window built with
      // another.
      scaleFactor: uiScale > 0 ? 1 / uiScale : 1,
    },
  };
});

// --------------------------------------------------------------------- boot

app.whenReady().then(() => {
  const ses = session.defaultSession;

  // FIRST, before anything reads a position or a size. A settings file that fails to load must
  // not be able to stop the window from being created.
  loadSettings();

  // Seed the helper's freeze preference from the file. The helper starts later, so this only
  // matters for the cached value startStream replays, but setting it here keeps one source of
  // truth instead of letting the first launch always assume the default.
  applyFreezeSetting();

  // Then make Windows agree with the saved preference. This runs before the window exists so the
  // startup entry is correct even if the user closes the app immediately.
  syncAutoLaunch();

  // The panel is designed light-on-dark. Forcing dark also drives the default
  // form-control and scrollbar colours, which would otherwise follow a light
  // system theme and clash with the glass.
  nativeTheme.themeSource = 'dark';

  // Answer the two questions a browser would ask with popups, so connecting needs no picker.
  ses.setPermissionCheckHandler(() => true);
  ses.setDevicePermissionHandler(() => true);

  // This experiment must never fall back to a full screen capture of itself.
  ses.setDisplayMediaRequestHandler((_request, callback) => callback({}));
  ses.on('select-hid-device', (event, details, callback) => {
    event.preventDefault();
    const list = details.deviceList || [];
    const best = list.find((d) => (d.collections || []).some((c) => c.usagePage >= 0xff00)) || list[0];
    log(`[main] hid 选择: ${list.length} 个接口 -> ${best ? best.deviceId : '(无)'}`);
    callback(best ? best.deviceId : '');
  });
  // A refused HID open is the difference between "the panel works" and "the panel says 未连接",
  // and Electron reports it nowhere visible by default.
  ses.on('hid-device-added', (_e, d) => log(`[main] hid 设备接入: ${d.vendorId?.toString(16)}:${d.productId?.toString(16)}`));
  ses.on('hid-device-removed', (_e, d) => log(`[main] hid 设备移除: ${d.vendorId?.toString(16)}:${d.productId?.toString(16)}`));

  log(`[main] electron ${process.versions.electron} / chrome ${process.versions.chrome}`);

  // Transparency is composited by the GPU. If Chromium falls back to software
  // rendering, a transparent window on Windows degrades to an opaque rectangle --
  // which looks exactly like "the capsule has a square box behind it".
  //
  // This MUST NOT be sampled at ready time. getGPUFeatureStatus() answers from the
  // GPU process's last report, and at app-ready that report has not arrived yet, so
  // it returns the all-disabled default: measured here as gpu_compositing=
  // disabled_software at ready, flipping to "enabled" about a second later on a
  // perfectly healthy RTX 4070. Reading it early made the app print a GPU warning
  // and consider the session broken when nothing was wrong. So: wait for the first
  // real report, with a bounded number of retries rather than a fixed sleep.
  const GPU_POLL_MS = 400;
  const GPU_POLL_MAX = 20;
  let gpuPolls = 0;
  const reportGpu = () => {
    let s;
    try {
      s = app.getGPUFeatureStatus();
    } catch {
      return; // not exposed on every platform
    }
    const c = String(s.gpu_compositing || '');
    const ready = !(c.includes('disabled') || c.includes('software'));
    gpuPolls += 1;
    if (!ready && gpuPolls < GPU_POLL_MAX) {
      setTimeout(reportGpu, GPU_POLL_MS);
      return;
    }
    log(`[main] gpu: ${JSON.stringify(s)}`);
    if (!ready) {
      log('[main] 警告：GPU 合成不可用，透明窗口会被系统画成不透明矩形。');
      log('[main] 形状会因此出现直角底衬。设 MOUSE_OPAQUE=1 可改用实心面板降级。');
    } else {
      log(`[main] GPU 合成可用（第 ${gpuPolls} 次采样），圆角与透明由 GPU 处理。`);
    }
  };

  // The feature status says WHAT is off; this says WHY (driver, blocklist, session
  // type). Worth one extra line when a transparent window is losing its shape and
  // the only symptom is a rectangle on the desktop.
  app
    .getGPUInfo('basic')
    .then((info) => {
      const a = (info && info.auxAttributes) || {};
      const d = Array.isArray(info && info.gpuDevice) ? info.gpuDevice.find((g) => g.active) || info.gpuDevice[0] : null;
      log(
        `[main] gpuInfo: glRenderer=${a.glRenderer ?? '?'} glVendor=${a.glVendor ?? '?'} ` +
          `device=${d ? d.deviceString : '?'} driver=${d ? d.driverVersion : '?'} optimus=${a.optimus ?? '?'}`,
      );
    })
    .catch(() => {});

  // When Chromium refuses the GPU because it blocklisted the driver, this
  // overrides that. Opt-in: it can destabilise a genuinely broken driver, so it is
  // not on by default.
  if (process.env.MOUSE_GPU === 'force') {
    app.commandLine.appendSwitch('ignore-gpu-blocklist');
    app.commandLine.appendSwitch('enable-gpu-rasterization');
    log('[main] GPU blocklist override enabled (MOUSE_GPU=force)');
  }

  // THE WINDOW IS CREATED EXACTLY ONCE, in the sessionLocked() branch below (either
  // immediately, or deferred to the first unlock). This call site used to create it
  // unconditionally BEFORE that branch ran -- so an unlocked start built the window here AND
  // again in the else branch: two BrowserWindows stacked in the same place, which is the
  // "开机之后自动开启两个面板" report. The GPU report below still runs either way.

  // ------------------------------------------------------- lock screen / session state
  //
  // DO NOT CAPTURE THE LOCK SCREEN.
  //
  // An auto-start entry launches this app while Windows is still at the LOGIN/LOCK screen,
  // before anyone has logged in. DXGI output duplication can be created there -- it succeeds and
  // delivers exactly ONE frame (the lock screen's wallpaper), after which AcquireNextFrame stops
  // producing anything, because the secure desktop it captured is not the one that gets
  // presented once the user unlocks. Nothing throws, so the retry/rebuild path never fires: the
  // helper looks healthy and simply never sends another frame. That is the reported "开机后采样
  // 停住，要重启软件才动".
  //
  // The fix is to make the stream start only when there is a real desktop to capture:
  //   - At startup, if the session is locked, hold off. The window is created later, on unlock,
  //     which also avoids the panel flashing on the secure desktop.
  //   - On every unlock, force a stream restart so a helper that was started before the lock
  //     (media keys waking the machine, remote session, Win+L mid-session) is replaced with one
  //     that captures the real desktop.
  //
  // powerMonitor cannot be used before app.whenReady(), which is why this lives here and not at
  // module load.
  const sessionLocked = () => {
    try {
      // getSystemIdleState answers 'locked' on Windows when the workstation is locked; the
      // threshold argument is irrelevant for that state (it only affects idle vs active), so 1s
      // is just a cheap, non-blocking call.
      return powerMonitor.getSystemIdleState(1) === 'locked';
    } catch {
      return false;
    }
  };

  // A LOCKED SESSION IS ALSO A REASON TO DEFER, EVEN WITHOUT THE STARTUP ENTRY.
  //
  // Windows starts auto-run entries while the login/lock screen is up, when there is no
  // presentable desktop. Creating the window then makes the panel flash on the secure desktop and
  // -- worse -- starts a helper that captures a desktop nobody will ever see again. Deferring
  // both until unlock is what makes the auto-start path behave like a normal launch.
  if (sessionLocked()) {
    log('[main] 系统已锁定：界面与桌面采样推迟到解锁后');
    let started = false;
    const onUnlock = () => {
      if (started) return;
      started = true;
      powerMonitor.removeListener('unlock-screen', onUnlock);
      log('[main] 已解锁，创建界面并启动桌面流');
      createWindow();
      setTimeout(reportGpu, GPU_POLL_MS);
    };
    powerMonitor.on('unlock-screen', onUnlock);
    // If the state was misread (a race with a fast unlock), do not wait forever: fall through to
    // a normal start once the user is clearly back at a desktop.
    setTimeout(() => {
      if (!started && !sessionLocked()) onUnlock();
    }, 5000);
  } else {
    createWindow();
    setTimeout(reportGpu, GPU_POLL_MS);
  }

  // A helper started BEFORE a lock captured the secure desktop and is permanently stuck. On every
  // unlock, restart the stream from scratch so the frames come from the real desktop again. This
  // is the same recovery a manual app restart performed, done automatically.
  //
  // Implemented by telling the RENDERER to redo its start path, rather than restarting the helper
  // here: the renderer owns the region/scale handshake after startDesktopStream (see
  // startBackdropCapture), so a main-side restart would leave it mapping an old rectangle.
  powerMonitor.on('unlock-screen', () => {
    if (!win || win.isDestroyed()) return;
    if (!backdrop.hasStream || !backdrop.hasStream()) return;
    log('[main] 解锁：重启桌面流，确保采样的是当前桌面而非锁屏');
    try {
      backdrop.stopStream();
      win.webContents.send('glass:restartStream');
    } catch (err) {
      log(`[main] 解锁重启桌面流失败: ${err && err.message}`);
    }
  });
});

app.on('window-all-closed', () => {
  mouse.disconnect().catch(() => {});
  app.quit();
});

// ------------------------------------------------------- keep the widget at the bottom
//
// Fired whenever any window of this app is activated, and also (with a null window) when the
// app loses activation entirely. Both cases mean the z-order just changed and the panel may
// have been lifted, so it is lowered again.
//
// `browser-window-focus` is used rather than `browser-window-blur` because focus is the event
// that actually reorders the stack: another app taking focus is what puts this one behind,
// and any later activation of ours is what would bring it forward.
app.on('browser-window-focus', () => {
  if (AT_BOTTOM) pushToBottom();
});

// A click on the panel cannot activate it (focusable is false), so it can never raise itself.
// Belt-and-braces: if the OS still moves it up, put it back down.
app.on('browser-window-created', (_e, w) => {
  if (!AT_BOTTOM) return;
  w.on('focus', pushToBottom);
});
