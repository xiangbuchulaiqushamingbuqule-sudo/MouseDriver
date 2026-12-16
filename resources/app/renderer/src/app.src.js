import { SUPPORTED_HID_FILTERS, clientSupportScore, createSupportedClient } from '@openmouse/protocol/drivers';
import { createGlass } from './glass.js';

function updateBackdropMapping() {
  if (!glass || !backdropTex) return;
  const r = slab.getBoundingClientRect();
  // THE PANEL SAMPLES WHAT IS BEHIND WHERE IT IS NOW.
  //
  // The texture carries the rectangle it was captured from (backdropTex.display), and the mapping
  // converts the panel's CURRENT screen position into that rectangle's uv. Using the capture
  // position instead would draw the picture of where the window used to be -- literally
  // "显示的画面是上一会窗口在的位置".
  //
  // What makes that look wrong during a fast drag is not this arithmetic but COVERAGE: the
  // rectangle was captured around the window's position one frame ago and is only padded by PAD,
  // so a move larger than the pad in a single frame samples outside it and reads clamped edge
  // pixels. That is why the error grows with speed and vanishes at rest. The fix belongs in
  // syncDesktopRegion (a larger pad while dragging), not in the mapping.
  const d = backdropTex.display;
  // THE WINDOW'S TOP-LEFT CORNER IN SCREEN COORDINATES.
  //
  // window.screenY is the OUTER (window) position, and that is the frame of reference everything
  // else uses -- the capture rectangle is built from win.getBounds(), which is outer coordinates
  // too. The content offset that used to be subtracted here,
  //
  //     wy = window.screenY + (window.outerHeight - dipPx(window.innerHeight))
  //
  // is WRONG DURING A HEIGHT ANIMATION: outerHeight changes with the window while innerHeight is
  // layout and lags it, so the difference breathes on every frame. That pumped a value derived
  // from the panel's own height straight into the anchor point, which is the oscillation -- the
  // backdrop slid up and down by exactly the frame-to-frame lag, even though screenY never moved
  // (measured: screenY constant at 88 while offset.y walked 0.807 -> 0.629 over the expand).
  //
  // This window is frameless, so the outer corner IS the visible corner.
  const wx = authoredBounds?.x ?? window.screenX;
  const wy = authoredBounds?.y ?? window.screenY;
  const dLeft = d.x;
  const dTop = d.y;
  // ANCHOR THE BACKDROP TO THE WINDOW'S TOP-LEFT CORNER.
  //
  // The shader's p-space has p.y = +0.5 at the panel's top and -0.5 at its bottom, and p.x spans
  // ±uAspect/2. The panel's top-left corner must land on the texture pixel that corresponds to the
  // window's top-left corner; that is the one point both sides can agree on without knowing the
  // panel's current height.
  //
  // panelH appears ONLY in scale, so a stale panelH stretches the image slightly instead of
  // moving it. The top edge of the backdrop stays glued to the top edge of the window, which is
  // what the panel should look like while it grows downward.
  const panelH = dipPx(r.height);
  const panelW = dipPx(r.width);
  // ONE AXIS AT A TIME. The capture rectangle is NOT the same shape as the panel -- it is the
  // panel plus PAD on both axes, so its aspect differs. Deriving a single px-per-unit from the
  // panel's HEIGHT and applying it to both axes is what made scale.x exceed 1: measured
  // scale = [1.458, 0.758] for a 344x939 panel in a 644x1239 rectangle. A scale above 1 asks the
  // shader to read MORE uv than the texture holds, so the outer part of every row clamped to the
  // border -- which is what those black and grey wedges across the panel were.
  //
  // Per axis, scale is simply "fraction of the texture the panel covers on this axis":
  // width in texels / texture width, height in texels / texture height.
  // UV IS THE PANEL'S POSITION INSIDE THE CAPTURE RECTANGLE, NORMALISED BY THE RECTANGLE.
  //
  // d (the frame's own region) is the authority for what the texture covers: the helper cropped
  // exactly that rectangle and encoded it. So a point's uv is its offset from the rectangle's
  // origin divided by the rectangle's size. Deriving it through texPerDip instead mixes the
  // rectangle's DIP size with the TEXTURE's pixel size, which differ whenever the capture is
  // downscaled -- measured texture 440x187 for a 644x1239 rectangle, which produced uv.x up to
  // 3.0 and clamped the outer part of every row to the border.
  //
  // THE X SCALE IS NOT panelW / d.width. The shader's p-space normalises BOTH axes by the
  // panel's HEIGHT: p.y spans exactly 1 unit, p.x spans only uAspect = panelW/panelH units, and
  // the shader multiplies p.x by uBgScale.x as-is. So scaleX has to be "texture fraction covered
  // by ONE p-unit of x", which -- because one p-unit of x is the same screen distance as one
  // p-unit of y -- is panelH / d.width. A version that set scaleX = panelW/d.width made the
  // background cover uAspect times too little horizontally: the wallpaper appeared stretched
  // wide by ~2.7x on the expanded panel (aspect 0.37).
  const dW = d.width || panelW;
  const dH = d.height || panelH;
  const scale = [panelH / dW, panelH / dH];
  const aspect = panelW / panelH;
  // uv at the panel's top-left corner (uv.y is bottom-up, hence the flip).
  const uvAtLeft = (wx - dLeft) / dW;
  const uvAtTop = 1 - (wy - dTop) / dH;
  const offset = [
    uvAtLeft + (aspect / 2) * scale[0],
    uvAtTop - 0.5 * scale[1],
  ];
  glass.setMapping(scale, offset);
}
function trackVelocity(now) {
  const x = window.screenX;
  const y = window.screenY;
  if (lastWinPos) {
    const dt = (now - lastWinPosAt) / 1e3;
    if (dt > 0) {
      const vx = (x - lastWinPos.x) / dt;
      const vy = (y - lastWinPos.y) / dt;
      dragVelocity.x += (vx - dragVelocity.x) * 0.35;
      dragVelocity.y += (vy - dragVelocity.y) * 0.35;
    }
  }
  lastWinPos = { x, y };
  lastWinPosAt = now;
}
function applyEnvironment(env) {
  if (!env) return;
  const root = document.documentElement.style;
  root.setProperty("--env-r", String(env.r));
  root.setProperty("--env-g", String(env.g));
  root.setProperty("--env-b", String(env.b));
  root.setProperty("--env-lum", String(env.lum));
  root.setProperty("--mat-base-a", "0.62");
  if (glass) glass.state.envLum = env.lum;
}
async function refreshBackdrop(wantCapture = true) {
  if (!glass || backdropBusy || desktopStreamOn || backdropStarting) return;
  backdropBusy = true;
  const t0 = performance.now();
  try {
    const res = await window.mouseApi.backdrop(!!wantCapture);
    if (res && res.ok) {
      const tUp = performance.now();
      backdropTex = { width: res.width, height: res.height, display: res.display, scale: res.scale };
      let decoded = null;
      if (!res.cached && res.png) decoded = await glass.setBackgroundPng(new Uint8Array(res.png));
      glass.setSourceScale(res.display.width, res.width);
      const env = decoded && decoded.env || res.env;
      if (env) applyEnvironment(env);
      backdropFrameAge = 0;
      updateBackdropMapping();
      const tDraw = performance.now();
      glassDirty = true;
      wakeLog.backdrop += 1;
      glassWake();
      const now = performance.now();
      if (now - lastBackdropLog > 1e4) {
        lastBackdropLog = now;
        const t = res.timing || {};
        const srcName = res.source === "desktop" ? `\u684C\u9762\u7A97\u53E3${res.method ? `(${res.method})` : ""}` : res.source === "wallpaper" ? "\u58C1\u7EB8" : "\u622A\u56FE";
        log(
          `\u80CC\u666F${res.cached ? "\u590D\u7528" : "\u5DF2\u66F4\u65B0"} ${res.width}x${res.height} \u6765\u6E90 ${srcName}` + (res.wallpaperWhy ? `\uFF08\u8BF4\u660E: ${res.wallpaperWhy}\uFF09` : "") + ` \u663E\u793A ${res.display.width}x${res.display.height} \u4E3B\u8FDB\u7A0B ${Math.round(tUp - t0)}ms` + (t.grab != null ? `\uFF08\u6293\u53D6 ${t.grab} \u7F16\u7801 ${t.encode} \u73AF\u5883 ${t.env}\uFF09` : "") + (t.decode != null ? `\uFF08\u89E3\u7801 ${t.decode}\uFF09` : "") + ` \u4E0A\u4F20 ${Math.round(tDraw - tUp)}ms`
        );
      }
    } else if (res && res.error !== "dragging" && res.error !== "settling") {
      log(`\u80CC\u666F\u91C7\u96C6\u5931\u8D25: ${res.error || "\u672A\u77E5"}`);
    } else if (res && (res.error === "dragging" || res.error === "settling")) {
      clearTimeout(backdropRetry);
      backdropRetry = setTimeout(() => {
        if (!document.hidden && glass) refreshBackdrop();
      }, 900);
    }
  } catch (err) {
    log(`\u80CC\u666F\u91C7\u96C6\u5F02\u5E38: ${err.message}`);
  } finally {
    backdropBusy = false;
  }
}
var PROF = new URLSearchParams(location.search).get("profile") === "1";
var prof = { capture: 0, sourceWait: 0, crop: 0, pack: 0, pipe: 0, ipc: 0, upload: 0, map: 0, draw: 0, total: 0, recrop: 0, bytes: 0, n: 0, drawn: 0, moved: 0, since: performance.now() };
var pendingFrameProfile = null;
var pendingFrameAge = null;
var pendingFrameNotice = false;
/**
 * End-to-end backdrop latency, in ms.
 *
 * "Sample to screen": the helper hands over the bytes, the frame crosses IPC, gets decoded,
 * uploaded and blurred, and is finally drawn into the panel. Only the last step is observable
 * here, so the measurement is split:
 *
 *   age    = now - frame.at          (whole pipeline, up to the moment this code sees the frame)
 *   draw   = the next glass.render() after it
 *
 * Reported as the age at draw time, which is what the eye actually gets. Kept as a rolling window
 * because a single sample says nothing: the capture cadence makes the value sawtooth between
 * "just arrived" and "one interval old".
 */
var latencyLog = [];
function noteFrameAge(at, captureUs) {
  // PREFER THE CAPTURE STAMP.
  //
  // at is when the bytes finished arriving in main -- measuring from it reports only the
  // hand-off, which is a couple of milliseconds and says nothing about the pipeline. The honest
  // start is when the compositor produced the frame (captureUs, stamped inside the helper), so
  // the number includes the helper's acquire and encode time, the pipe, IPC, decode and upload.
  let age;
  if (captureUs > 0) {
    // captureUs is Unix microseconds; Date.now() is Unix milliseconds.
    age = Date.now() - captureUs / 1000;
  } else if (at) {
    age = performance.now() + performance.timeOrigin - at;
  } else {
    return;
  }
  if (!(age >= 0 && age < 1000)) return;
  latencyLog.push(age);
  if (latencyLog.length > 240) latencyLog.shift();
}
function latencyStats() {
  if (!latencyLog.length) return null;
  const s = latencyLog.slice().sort((a, b) => a - b);
  const pick = (p) => +s[Math.min(s.length - 1, Math.floor(s.length * p))].toFixed(1);
  return {
    n: s.length,
    min: pick(0),
    p50: pick(0.5),
    p90: pick(0.9),
    max: pick(1),
    avg: +(s.reduce((a, b) => a + b, 0) / s.length).toFixed(1),
  };
}

/* ---------------------------------------------------------------- drag HUD
 *
 * A few numbers on the panel itself, while a drag is in progress.
 *
 * The misalignment reported here ("整体向拖动方向偏移") has survived several rounds of pipeline
 * work, and the measurements taken from outside keep disagreeing with what is seen -- because
 * every scripted drag has failed to reproduce a real one (CDP mouse events do not move the
 * window, so the mapping never actually changes). Reading speed and frame age off the panel
 * during a real gesture is the only way left to tell whether the offset really is speed x age.
 *
 * Shows: pixels/s, frame age in ms, and their product -- the predicted offset in pixels.
 */
var hudOn = false;
var hudEl = null;
function updateHud() {
  if (!hudEl) {
    hudEl = document.createElement("div");
    hudEl.style.cssText =
      "position:fixed;top:2px;right:4px;z-index:99;font:10px/1.25 ui-monospace,Consolas,monospace;" +
      "color:#fff;background:rgba(0,0,0,.66);padding:3px 5px;border-radius:5px;pointer-events:none;" +
      "white-space:pre;letter-spacing:.2px";
    document.body.appendChild(hudEl);
  }
  const v = Math.hypot(dragVelocity.x, dragVelocity.y); // px/s
  const lt = latencyStats();
  const age = lt ? lt.p50 : 0;
  const off = (age * v) / 1000; // px of misalignment implied by that age
  hudEl.textContent =
    `${Math.round(v)} px/s\n` +
    `age ${age.toFixed(1)} ms\n` +
    `Δ ${off.toFixed(1)} px`;
  hudEl.style.display = "block";
}
function hideHud() {
  if (hudEl) hudEl.style.display = "none";
}
function profileReport() {
  if (!PROF) return;
  const dt = performance.now() - prof.since;
  if (dt < 1e3 || !prof.n) return;
  const per = (v) => (v / prof.n).toFixed(2);
  log(
    `异步管线: 源采集 ${per(prof.capture)}ms | 源等待 ${per(prof.sourceWait)}ms | 裁剪 ${per(prof.crop)}ms | 像素转换 ${per(prof.pack)}ms | 管道 ${per(prof.pipe)}ms | IPC ${per(prof.ipc)}ms | 纹理上传 ${per(prof.upload)}ms | 映射 ${per(prof.map)}ms | 等待绘制+提交 ${per(prof.draw)}ms | 源到提交 ${per(prof.total)}ms | 裁剪到提交 ${per(prof.recrop)}ms | 新纹理 ${(prof.n * 1000 / dt).toFixed(1)}fps / 拖动位置更新 ${(prof.moved * 1000 / dt).toFixed(1)}fps / 面板绘制 ${(prof.drawn * 1000 / dt).toFixed(1)}fps`
  );
  for (const key of ["capture","sourceWait","crop","pack","pipe","ipc","upload","map","draw","total","recrop","bytes","n","drawn","moved"]) prof[key] = 0;
  prof.since = performance.now();
}
async function pumpDesktopFrame() {
  if (!desktopStreamOn || !glass || decodeBusy || document.hidden || backdropFrozen) return;
  decodeBusy = true;
  let rearm = false;
  try {
    // Keep one request waiting so the next frame can be delivered on arrival.
    const res = await window.mouseApi.nextDesktopFrame?.(250);
    rearm = true;
    if (res?.unavailable && desktopStreamOn) {
      desktopStreamOn = false;
      backdropFrozen = false;
      document.body.classList.remove("frozen");
      log("背景：实时采集退出，等待重新建立");
      scheduleCaptureRecovery();
      return;
    }
    if (!res || !res.bytes || document.hidden || backdropFrozen || !desktopStreamOn) return;
    // A stale frame is the picture already on screen. Redecoding and re-uploading it would cost
    // 2ms and change nothing, so skip -- the loop simply comes back for the next real one.
    if (res.stale) return;
    // Record how old these pixels already are, before doing any work on them. This is the number
    // the report is about: from "the helper sampled the desktop" to "this frame is ready to draw".
    const receivedWall = performance.timeOrigin + performance.now();
    const tDecode = PROF ? performance.now() : 0;
    const r = glass.setBackgroundRaw(new Uint8Array(res.bytes), res.rawWidth, res.rawHeight);
    if (!r) return;
    const tMap = PROF ? performance.now() : 0;
    // Place the texture using the region that came WITH it, not the region the window is in now.
    //
    // This is the whole drag misalignment. The helper applies a region change on its next frame, so
    // a frame in flight carries pixels from the OLD rectangle while the window has already moved.
    // desktopRegionNow() returns the NEW rectangle, and using it here told the shader that a stale
    // image covered a shifted area: everything inside appeared displaced by exactly that shift, in
    // the direction of the drag. The frame's own region is authoritative, so nothing needs to be
    // estimated, compensated, or raced.
    const disp = res.region || desktopRegionNow();
    if (disp) {
      backdropTex = {
        width: r.width,
        height: r.height,
        display: disp,
        scale: r.width / disp.width,
      };
      glass.setSourceScale(disp.width, r.width);
      updateBackdropMapping();
    }
    if (r.env) applyEnvironment(r.env);
    desktopFrames += 1;
    glassDirty = true;
    // The motion HUD measures spatial recrop latency, separate from the
    // age of the underlying dynamic wallpaper.
    pendingFrameAge = { at: res.at, captureUs: res.cropStartUs };
    if (PROF) {
      const tEnd = performance.now();
      pendingFrameProfile = {
        capture: Math.max(0, (res.capturedUs - res.captureUs) / 1000),
        sourceWait: Math.max(0, (res.cropStartUs - res.capturedUs) / 1000),
        crop: Math.max(0, (res.cropDoneUs - res.cropStartUs) / 1000),
        pack: Math.max(0, (res.packedUs - res.cropDoneUs) / 1000),
        pipe: Math.max(0, res.at - res.packedUs / 1000),
        ipc: Math.max(0, receivedWall - res.at),
        upload: tMap - tDecode, map: tEnd - tMap,
        ready: performance.timeOrigin + tEnd, started: res.captureUs / 1000,
        cropStarted: res.cropStartUs / 1000,
        bytes: res.bytes.byteLength,
      };
    }
  } catch {
  } finally {
    decodeBusy = false;
    if (rearm || pendingFrameNotice) {
      pendingFrameNotice = false;
      queueMicrotask(() => void pumpDesktopFrame());
    }
  }
}
window.mouseApi.onFrameReady?.(() => {
  if (!desktopStreamOn || document.hidden || backdropFrozen) return;
  if (decodeBusy) pendingFrameNotice = true;
  else void pumpDesktopFrame();
});
function glassResize() {
  if (!glass) return;
  const r = slab.getBoundingClientRect();
  const dpr = Math.min(window.devicePixelRatio || 1, 1.5);
  // SIZE THE BUFFER FROM THE WINDOW, NOT FROM LAYOUT.
  //
  // slab.getBoundingClientRect() is layout, and during a height animation it runs a frame ahead
  // of the window: measured at window=915 while the rect still reported 923. The canvas is
  // width:100%; height:100% of an inset:0 element, so a buffer 8px taller than the box is
  // squashed by the compositor -- which is the diagonal smear/tear across the material during a
  // collapse, on the frames where the two disagreed (3 of 194).
  //
  // window.innerHeight IS the window, so sizing from it keeps buffer, uResolution and the visible
  // box describing the same rectangle.
  const winH = dragSize?.height ?? (window.innerHeight || r.height);
  glass.resize(r.width, winH, dpr);
  syncLiveRadius();
  // Read the value back as a float. It is written with two decimals, so this is the same number
  // the CSS has -- parseFloat, not parseInt, and no rounding on the way to the shader.
  const liveRadius = parseFloat(document.documentElement.style.getPropertyValue("--radius-live"));
  const cssRadius = Number.isFinite(liveRadius) && liveRadius > 0 ? liveRadius : document.body.classList.contains("expanded") ? parseFloat(getComputedStyle(document.documentElement).getPropertyValue("--r")) || 24 : winH / 2;
  glass.state.radiusPx = cssRadius * dpr;
  updateCards();
  glassDirty = true;
}
function glassTick(t) {
  glassRaf = null;
  if (pendingDragBounds) {
    const resized = authoredBounds?.height !== pendingDragBounds.height;
    applyPanelBounds(pendingDragBounds);
    if (resized) glassResize();
  }
  if (!glass) return;
  const updateSliders = !!materialTransition;
  if (materialTransition) {
    const p = motionReduced ? 1 : Math.min(1, Math.max(0, (t - materialTransition.start) / materialTransition.duration));
    const eased = easeMaterialTransition(p);
    const { from, to } = materialTransition;
    if (p === 1) {
      materialTransition = null;
      glass.setMaterialFrame(null);
    } else {
      materialFrame = {
        mix: from.mix + (to.mix - from.mix) * eased,
        refract: EFFECT_PRESETS.liquid.refract,
        blur: from.blur + (to.blur - from.blur) * eased,
        tint: from.tint + (to.tint - from.tint) * eased,
      };
      glass.setMaterialFrame(materialFrame);
    }
    glassDirty = true;
  }
  const animatingLights = !motionReduced && performance.now() - lastGlassActivity < LIGHT_ANIM_MS;
  const due = animatingLights && t - glassLastTick >= GLASS_TICK_MS;
  // DETECT THE MOVE FROM MAIN'S PUSH, NOT FROM window.screenX.
  //
  // screenX is updated by the window server asynchronously, so a rAF tick that runs between
  // setBounds and the window server catching up sees no change and skips the redraw. During a
  // drag that is most ticks: the panel keeps showing the frame drawn at the old position while
  // the window has already moved, and the faster the drag the further behind it falls.
  //
  // authoredBounds is set synchronously by glass:bounds, which main sends from writeBounds before
  // the move completes -- so it reliably marks "the window has moved, redraw". It is used ONLY as
  // this trigger; the mapping still reads window.screenX/screenY, because those are where the
  // window actually is.
  const posX = authoredBounds ? authoredBounds.x : window.screenX;
  const posY = authoredBounds ? authoredBounds.y : window.screenY;
  const moved = posX !== lastDrawWinX || posY !== lastDrawWinY;
  const needRender = glassDirty || due || moved;
  // THE BACKDROP IS PUMPED FROM HERE, UNCONDITIONALLY, NOT AS A SIDE EFFECT OF DRAWING.
  //
  // This used to live inside needRender, so frames were only pulled on frames that also
  // repainted -- and repainting at rest is what the electric-eye logic deliberately avoids, so
  // the two cancelled each other out. A second, separate setTimeout chain (scheduleStreamPoll)
  // was supposed to cover the gap, but it depended on a hand-off from this function and on three
  // external wake-ups to restart; whichever ran last decided whether the background moved.
  //
  // Measured consequence of that design: 30fps parsed at the helper, but the consumer took 7, and
  // after a few seconds it took 0 while the helper kept producing. One loop, always running while
  // a stream is open, removes the hand-off entirely.
  if (desktopStreamOn && !document.hidden && !backdropFrozen) {
    // Frame-ready events are immediate; this slower poll is only a recovery
    // watchdog for a lost notification or an exited helper.
    const pumpPeriod = window.mouseApi.onFrameReady ? 250 : (streamBusy ? streamPeriodMs() : IDLE_PERIOD_MS);
    const elapsed = t - lastPumpAt;
    if (elapsed >= pumpPeriod) {
      lastPumpAt = t - elapsed % pumpPeriod;
      pumpDesktopFrame();
    }
  }
  if (needRender) {
    glassLastTick = t;
    lastDrawWinX = posX;
    lastDrawWinY = posY;
    glassDirty = false;
    trackVelocity(t);
    // Live numbers while a gesture is in flight, for the cases where a screenshot cannot be taken
    // and the only way to describe the problem is to read it off the panel mid-drag. Off by
    // default; turned on with __glassProbe.hud(true).
    if (hudOn && panelDragging) updateHud();
    updateBackdropMapping();
    const t0 = performance.now();
    glass.render(motionReduced ? 0 : t / 1e3);
    if (PROF) {
      prof.drawn += 1;
      if (moved && panelDragging) prof.moved += 1;
    }
    if (pendingFrameAge) {
      noteFrameAge(pendingFrameAge.at, pendingFrameAge.captureUs);
      pendingFrameAge = null;
    }
    if (PROF && pendingFrameProfile) {
      const p = pendingFrameProfile;
      pendingFrameProfile = null;
      const end = performance.timeOrigin + performance.now();
      for (const key of ["capture","sourceWait","crop","pack","pipe","ipc","upload","map","bytes"]) prof[key] += p[key];
      prof.draw += Math.max(0, end - p.ready);
      prof.total += Math.max(0, end - p.started);
      prof.recrop += Math.max(0, end - p.cropStarted);
      prof.n += 1;
      profileReport();
    }
    if (updateSliders) {
      syncMaterialSliders();
      syncEffectSwitchMotion();
    }
    const dt = performance.now() - t0;
    frameStats.count += 1;
    frameStats.total += dt;
    if (dt > frameStats.worst) frameStats.worst = dt;
  }
  if (!document.hidden) {
    // ONE RE-ARM RULE: keep the loop alive whenever there is anything to do -- drawing, an open
    // stream, or the panel under the pointer. At rest with no stream it stops, which is the only
    // case where spinning would be pure cost.
    if (backdropFrozen) glassRaf = null;
    else if (desktopStreamOn || panelDragging || animatingLights || materialTransition) glassRaf = requestAnimationFrame(glassTick);
  }
}
var streamBusy = false;
var panelDragging = false;
var lastPumpAt = 0;
// Frame pacing, shared by both pump paths.
//
// IDLE_PERIOD_MS is a fixed 60 fps at the user's request: the panel is not moving, but the
// While a gesture is in flight the period follows the DISPLAY, because producing frames faster than
// the screen presents them only wastes CPU -- and a hardcoded number is wrong on every monitor but
// the one it was picked on. window.screen doesn't expose the refresh rate, so this is measured from
// rAF timestamps and cached.
const IDLE_PERIOD_MS = 1000 / 45;
var _refreshHz = 0;
function streamPeriodMs() {
  if (!_refreshHz) {
    // Seed from a short rAF sample; 60 is the fallback when the sample is unusable.
    let n = 0;
    const t0 = performance.now();
    const tick = () => {
      n++;
      const dt = performance.now() - t0;
      if (dt < 250) { requestAnimationFrame(tick); return; }
      const hz = Math.round(n / (dt / 1000));
      _refreshHz = hz >= 24 && hz <= 500 ? hz : 60;
      // TELL MAIN. The capture rate has to follow the display, and this is the only place that
      // knows what the display actually does -- screen.displayFrequency reports the display MODE
      // (120 here) rather than the presentation rate (181), so main cannot work it out itself.
      // Reporting it here means a monitor change or mode switch is picked up on the next
      // measurement instead of needing a restart.
      window.mouseApi.reportRefreshHz?.(_refreshHz);
    };
    requestAnimationFrame(tick);
    return 1000 / 60;
  }
  return 1000 / Math.min(200, _refreshHz);
}
// A fullscreen app owns the screen: the helper has parked its capture loop, so no frame can
// arrive. Every loop that would otherwise wait for one checks this first.
var backdropFrozen = false;
function scheduleStreamPoll() {
  // The stream is now pumped from glassTick, which is rAF-driven and always re-arms while a
  // stream is open. There is no second timer chain left to start, keep alive, or hand off to --
  // all this has to do is make sure the rAF loop is running.
  if (!glass || !desktopStreamOn || document.hidden || backdropFrozen) return;
  if (glassRaf === null) glassRaf = requestAnimationFrame(glassTick);
}
var streamBusyTimer = null;
function noteStreamBusy() {
  streamBusy = true;
  if (streamBusyTimer) clearTimeout(streamBusyTimer);
  streamBusyTimer = setTimeout(() => {
    streamBusyTimer = null;
    streamBusy = false;
  }, 400);
  scheduleStreamPoll();
}
function glassWake() {
  glassDirty = true;
  lastGlassActivity = performance.now();
  if (glass && glassRaf === null && !document.hidden && !backdropFrozen) glassRaf = requestAnimationFrame(glassTick);
}
function glassTouch() {
  lastGlassActivity = performance.now();
  if (glass && glassRaf === null && !document.hidden) glassRaf = requestAnimationFrame(glassTick);
}
var cardsDirtyFromScroll = false;
function scheduleCardMeasure() {
  if (cardsDirtyFromScroll) return;
  cardsDirtyFromScroll = true;
  requestAnimationFrame(() => {
    cardsDirtyFromScroll = false;
    updateCards();
    glassDirty = true;
    glassWake();
  });
}
function updateCards() {
  if (!glass) return;
  // DURING A HEIGHT ANIMATION, KEEP MEASURING -- the DOM cards are still laid out and their
  // p-space coords follow the live layout, so the shader card layer tracks the panel frame by
  // frame, exactly like the DOM text above it. A freeze (tried earlier) locked the cards to
  // their EXPANDED coordinates while the window shrank, which offset them from the DOM content
  // for the whole collapse.
  //
  // `expanded` flips to false on the first frame of a collapse, but the .card elements are only
  // replaced in settle(), so they are still here to be measured. The cards-live class also
  // stays on for the whole animation, so the CSS fallback look never takes over mid-flight --
  // that was the "收起来的时候卡片层材质变了" report. The clearing happens in settle()'s
  // updateCards() call, after the animation is over and the body content has been swapped.
  if (!expanded && panelAnimating === false) {
    glass.setCards([], false);
    document.body.classList.remove("cards-live");
    return;
  }
  const r = slab.getBoundingClientRect();
  if (!r.width || !r.height) {
    glass.setCards([], false);
    document.body.classList.remove("cards-live");
    return;
  }
  // MEASURE AGAINST THE COMMITTED HEIGHT, NOT THE LAYOUT'S.
  //
  // getBoundingClientRect() lags the height setHeight() just requested by a frame: the IPC lands
  // and main calls setBounds, but the window server applies it after this frame's layout. The
  // first card sits at the very top of the content area, so its p-space y -- divided by the panel
  // height -- swung the widest when the denominator jumped between 91 and 939 in consecutive
  // frames: the top card visibly teleported at the start of an expand while the rest barely
  // moved (their offsets are larger, so the same error is proportionally smaller).
  //
  // authoredBounds.y/height are the numbers main committed in the SAME call that drives the
  // window, so measuring against them keeps the card's relative position stable frame to frame.
  // Cards are measured from the live layout. NOTE: this runs a forced layout per call during a
  // height animation, which is the known source of the card-layer stutter -- a fix needs the
  // card offsets cached per gesture and re-derived per frame, but that refactor deserves its own
  // session: the mapping between DOM layout and the shader's p-space has to handle buildBody
  // swaps, scrolling, and both animation directions, and half of it is already in git history
  // from the attempts that broke other things. The measurement itself is correct and stable.
  const committed = panelAnimating !== false && authoredBounds && !authoredBounds.host && authoredBounds.height > 0;
  const committedH = committed ? authoredBounds.height : r.height;
  // BOTH TERMS IN THE SAME COORDINATE SYSTEM.
  //
  // getBoundingClientRect().top is measured from the VIEWPORT; authoredBounds.y is measured from
  // the SCREEN. They differ by the window's screen position -- about 170px here, which divided by
  // the expanded height is exactly 0.156: the size of the cy jump this produced at settle, when
  // `committed` flipped from the screen-space authoredBounds to the viewport-space rect. The
  // card's screen-space top is b.top + window.screenY; subtracting the screen-space window top
  // from that leaves the pure offset, in one system, whichever branch runs.
  const committedTop = committed ? authoredBounds.y : (r.top + window.screenY);
  const aspect = r.width / committedH;
  const out = [];
  for (const el of ui.inner.querySelectorAll(".card")) {
    const b = el.getBoundingClientRect();
    if (!b.width || !b.height) continue;
    const cx = ((b.left + b.width / 2 - r.left) / r.width - 0.5) * aspect;
    // NORMALISE BY THE CURRENT COMMITTED HEIGHT.
    //
    // The shader's p-space maps the VISIBLE window: p.y spans [-0.5, +0.5] over
    // window.innerHeight. Dividing the card's screen offset by the CURRENT height therefore
    // pins the card to its true DOM position at every instant of the animation -- and when the
    // window shrinks past a card during a collapse, that card's p-position falls outside
    // [-0.5, +0.5] and it simply stops having fragments: the "irregular grey block hanging
    // under the capsule" is structurally impossible.
    //
    // (Normalising by the EXPANDED height instead placed cards at their resting p-coordinates
    // inside whatever the current window was -- a 939-coordinate card drawn inside a 91px
    // window was the grey block, verbatim.)
    //
    // The settle jump this divisor once caused came from the coordinate mismatch
    // (viewport-space rect vs screen-space authoredBounds), which the committedTop unification
    // below already fixed -- measured 0 px jump across a whole expand after that fix.
    const cy = 0.5 - ((b.top + window.screenY) + b.height / 2 - committedTop) / committedH;
    out.push([cx, cy, b.width / 2 / committedH, b.height / 2 / committedH]);
    if (out.length >= 6) break;
  }
  glass.setCards(out, out.length > 0);
  document.body.classList.toggle("cards-live", glass.cardsDrawnByShader);
}
var tipEl = document.createElement("div");
tipEl.className = "tip";
tipEl.setAttribute("role", "tooltip");
tipEl.hidden = true;
document.body.appendChild(tipEl);
var tipTarget = null;
var tipRaf = null;
function showTip(target, text) {
  if (!text) return hideTip();
  tipTarget = target;
  tipEl.textContent = text;
  tipEl.hidden = false;
  if (tipRaf) cancelAnimationFrame(tipRaf);
  tipRaf = requestAnimationFrame(placeTip);
}
function placeTip() {
  tipRaf = null;
  const t = tipTarget;
  if (!t || tipEl.hidden) return;
  const r = t.getBoundingClientRect();
  const tw = tipEl.offsetWidth;
  const th = tipEl.offsetHeight;
  let x = r.left + r.width / 2 - tw / 2;
  x = Math.max(8, Math.min(x, window.innerWidth - tw - 8));
  const below = r.bottom + 6;
  const y = below + th > window.innerHeight - 4 ? r.top - th - 6 : below;
  tipEl.style.transform = `translate(${Math.round(x)}px, ${Math.round(y)}px)`;
}
function hideTip() {
  tipTarget = null;
  tipEl.hidden = true;
  if (tipRaf) {
    cancelAnimationFrame(tipRaf);
    tipRaf = null;
  }
}
document.addEventListener("pointerover", (e) => {
  const el = e.target.closest?.("[data-tip]");
  if (el) showTip(el, el.dataset.tip);
});
document.addEventListener("pointerout", (e) => {
  if (e.target.closest?.("[data-tip]")) hideTip();
});
document.addEventListener("pointerdown", hideTip);
window.addEventListener("blur", hideTip);
function tip(el, text) {
  if (el) {
    el.dataset.tip = text;
    el.removeAttribute("title");
  }
  return el;
}
function updateBatteryIndicator(state) {
  const label = zh(L10N.battery, state);
  const charging = state === "Charging";
  ui.pct.parentElement.classList.toggle("charging", charging);
  ui.capsule.classList.toggle("charging", charging);
  if (label) {
    tip(ui.capsule, label);
    ui.pct.setAttribute("aria-label", `${ui.pct.textContent}，${label}`);
  } else {
    delete ui.capsule.dataset.tip;
    ui.pct.removeAttribute("aria-label");
  }
  if (tipTarget === ui.capsule) showTip(ui.capsule, label);
}
tip(ui.nav, expanded ? "\u6536\u8D77\u8BBE\u7F6E" : "\u5C55\u5F00\u8BBE\u7F6E");
tip(ui.close, "\u9000\u51FA");
function has(cap) {
  if (!active || !active.client) return false;
  return typeof active.client[cap] === "function";
}
const navGrip = ui.nav.querySelector(".grip");
let navGripAnimation;
ui.nav.addEventListener("click", async () => {
  if (!motionReduced && !document.body.classList.contains("frozen")) {
    navGripAnimation?.cancel();
    navGripAnimation = navGrip.animate(
      [{ scale: "0.86 1" }, { scale: "1.05 1", offset: 0.64 }, { scale: "1 1" }],
      { duration: 300, easing: "ease-in-out" }
    );
  }
  if (!active) {
    ui.battNote.textContent = "\u8FDE\u63A5\u4E2D\u2026";
    await connect();
    if (active) setExpanded(true);
    return;
  }
  setExpanded(!expanded);
});
ui.close.addEventListener("click", () => window.mouseApi.close());
function materialSlider(key2, label, min, max, step, fmt, onChange) {
  const row = h("div", "mat-row");
  const lab = h("span", "mat-label", label);
  const val = h("span", "mat-val");
  const inp = h("input");
  inp.type = "range";
  Object.assign(inp, { min, max, step });
  const cur = glass ? glass.state[key2] : 0;
  inp.value = cur;
  val.textContent = fmt(cur);
  inp.addEventListener("input", () => {
    const v = Number(inp.value);
    glass.state[key2] = v;
    val.textContent = fmt(v);
    if (onChange) onChange(v);
    window.mouseApi.patchSettings?.({ [key2]: v });
    glassDirty = true;
    glassWake();
  });
  row.append(lab, inp, val);
  return { row, inp, val, fmt, key: key2 };
}
var fmtPct = (v) => `${Math.round(v * 100)}%`;
var fmt2 = (v) => v.toFixed(2);
/* ------------------------------------------------------------ effect mode
 *
 * Two modes, one switch, in the appearance card of the second-level menu:
 *
 *   normal       the CSS-only look: flat translucent slab, CSS radius, CSS rim and shadow.
 *   liquidGlass  the WebGL surface: backdrop capture, Gaussian blur, squircle corners, shader rim.
 *
 * They are the SAME codebase, not two builds. body.no-glass is the existing fallback that every
 * glass style already keys off -- style.css hides the canvas and restores the CSS radius, rim and
 * shadow under it -- so the switch flips that class and nothing else. That is deliberate: adding a
 * second set of overrides for the normal mode would leave two sources of truth for the same
 * pixels, and the "switch back and something is still glassy" failure the brief warns about.
 *
 * Persistence reuses the settings channel the rest of the appearance controls already use, so a
 * restart restores the last choice without a second store.
 */
var EFFECT_KEY = "glassEffect";          // "liquid" | "normal"
// 液态玻璃 is the default: it is the first option in the switch and the one the app is named for.
// restoreSettings() overwrites this from the store on startup.
var effectMode = "liquid";
/**
 * The acrylic tint/blur the user had dialled in before entering 液态玻璃, which zeroes both.
 *
 * Held here rather than written to the store, because it is a transient: the moment the user picks
 * 普通效果 again the values come back, and nothing about that round trip should be visible in
 * settings.json. Null means "not currently in glass", which is what makes the first entry capture
 * the values and every later entry leave them alone.
 */
var acrylicRemembered = null;
var materialTransition = null;
const easeMaterialTransition = cubicBezier(0.27, 0, 0.35, 1);
var materialFrame = null;
var materialDragging = false;

function currentMaterialFrame() {
  const mix = glass.state.refract > 0.001 ? 1 : 0;
  return {
    mix,
    refract: glass.state.refract,
    blur: mix ? acrylicRemembered?.acrylicBlur ?? 0 : glass.state.acrylicBlur,
    tint: glass.state.acrylicTint,
  };
}

/* Two GLASS looks, not glass-vs-no-glass.
 *
 * The original app already shipped the shader material -- circular corners, no overshoot, a plain
 * CSS fade for the content. "普通效果" is THAT, not the no-glass error fallback (a flat dark slab
 * with no blur at all). "液态玻璃效果" is the enhanced version: continuous-curvature corners,
 * overshoot, the collapse spring, and the bottom-up reveal.
 *
 * So both modes run the same WebGL surface. The switch moves a set of parameters rather than
 * disabling the renderer, which also means neither mode can end up in the broken fallback state.
 */
/* THE TWO LOOKS DIFFER BY THE REFRACTION LAYER, AND BY NOTHING ELSE.
 *
 * 普通效果 and 液态玻璃效果 share the backdrop, the blur, the tint, the cards, the radius, the
 * rim, the shadow and every animation. The only difference is uRefract: 0 for the plain look, a
 * small displacement for the glass look. That is the whole brief -- "液态玻璃跟普通效果的背景层
 * 边框都是一样的，只是液态玻璃在背景层上加了一层光线折射的效果".
 *
 * Keeping it to one number is also what makes the two modes agree by construction: there is no
 * second set of radii or timings to drift out of sync, and switching cannot leave half of the
 * plain look behind.
 */
const EFFECT_PRESETS = {
  // The plain look: the same glass surface, no lens.
  normal: {
    refract: 0,
  },
  // The glass look: identical surface, plus the edge lens.
  liquid: {
    // 0.09 p-units of maximum displacement -- about 85 CSS px at this panel's height.
    //
    // The band it lives in is 0.055 wide (~52 CSS px) and the displacement is larger than the
    // band, which is the ratio that reads as refraction rather than as a pan: the sample moves
    // further than the region doing the moving, so the image compresses toward the rim.
    //
    // It also has to clear the blur. The capture is Gaussian-blurred before the shader samples it,
    // and a displacement smaller than the blur's own spread lands on a pixel that is already an
    // average of its neighbours -- measured at the default settings, 0.006 gave 0.03/255 and 0.12
    // gave 2/255. Glass runs at blur 0 (it is fully transparent), so this is tuned for a sharp
    // capture, where much less would already read.
    refract: 1.1,
  },
};

function applyEffectMode(mode, opts) {
  const start = performance.now();
  const preset = EFFECT_PRESETS[mode] ? mode : "liquid";
  effectMode = preset;
  const p = EFFECT_PRESETS[preset];

  // The whole switch: one uniform. Everything else -- the backdrop, the blur, the tint, the cards,
  // the radius, the rim -- is shared, so nothing else is touched and nothing else needs to be
  // restored when switching back. At refract = 0 lensOffset() returns early and the two modes are
  // the same code path with a different constant.
  //
  // 液态玻璃 forces tint and blur to 0: real glass is fully transparent, and a tint over it is
  // just a dark panel pretending to be glass. 普通效果 keeps the acrylic look, which is what the
  // tint and the blur are FOR -- so those two sliders only mean anything there.
  //
  // The acrylic values are SAVED, not overwritten: switching to glass and back must not silently
  // discard whatever the user had dialled in for acrylic. Only the first entry into glass captures
  // them, so a round trip restores exactly what was there.
  if (glass) {
    const from = materialTransition || materialDragging ? materialFrame : currentMaterialFrame();
    materialDragging = false;
    glass.state.refract = p.refract;
    if (preset === "liquid") {
      if (acrylicRemembered === null) {
        acrylicRemembered = {
          acrylicTint: glass.state.acrylicTint,
          acrylicBlur: glass.state.acrylicBlur,
        };
      }
      glass.state.acrylicTint = 0;
      glass.state.acrylicBlur = 0;
    } else if (acrylicRemembered) {
      Object.assign(glass.state, acrylicRemembered);
      acrylicRemembered = null;
    }
    const to = currentMaterialFrame();
    if (!opts?.silent && !motionReduced && !document.hidden && !backdropFrozen && from.mix !== to.mix) {
      if (from.mix === 1) from.blur = to.blur;
      if (to.mix === 1) to.blur = from.blur;
      materialFrame = from;
      materialTransition = { from, to, start, duration: 200 };
      glass.setMaterialFrame(from);
    } else {
      materialTransition = null;
      glass.setMaterialFrame(null);
    }
    // A redraw, not a re-measure: the lens lives in the fragment shader, so the existing frame is
    // simply wrong now and has to be repainted. glassWake() also keeps the render loop armed.
    glassWake();
  }
  // Grey out the two sliders glass makes meaningless; re-enable them for acrylic.
  syncMaterialSliders();
  syncEffectSwitch();
  syncEffectSwitchMotion();

  if (!opts?.silent && opts?.persist !== false) {
    window.mouseApi.patchSettings?.({ [EFFECT_KEY]: effectMode });
    log(`界面效果：${preset === "liquid" ? "液态玻璃" : "亚克力"}`);
  }
  return effectMode;
}

var effectSwitchEl = null;
function effectSwitchRow() {
  const row = h("div", "kv-row switch-row effect-switch-row");
  const label = h("span", "k", "材质");
  const sw = h("button", "switch");
  sw.type = "button";
  sw.setAttribute("role", "switch");
  sw.setAttribute("aria-label", "材质：液态玻璃");
  const knob = h("span", "switch-knob");
  const names = h("span", "effect-switch-names");
  names.setAttribute("aria-hidden", "true");
  names.append(h("span", "", "亚克力"), h("span", "", "液态玻璃"));
  sw.append(knob, names);
  effectSwitchEl = sw;
  syncEffectSwitch();
  const checked = () => effectMode === "liquid";
  bindDraggableSwitch(sw, knob, checked, (on) => {
    if (on === checked() && !materialDragging) return;
    applyEffectMode(on ? "liquid" : "normal", { persist: on !== checked() });
  }, (mix) => {
    if (!glass || backdropFrozen) return;
    const acrylic = acrylicRemembered ?? glass.state;
    materialTransition = null;
    materialDragging = true;
    materialFrame = {
      mix,
      refract: EFFECT_PRESETS.liquid.refract,
      blur: acrylic.acrylicBlur,
      tint: acrylic.acrylicTint * (1 - mix),
    };
    glass.setMaterialFrame(materialFrame);
    syncMaterialSliders();
    syncEffectSwitchMotion();
    glassWake();
  });
  row.append(label, sw);
  return row;
}

/** Reflect the current effectMode in the switch's highlight. */
function syncEffectSwitch() {
  if (!effectSwitchEl) return;
  const liquid = effectMode === "liquid";
  effectSwitchEl.classList.toggle("on", liquid);
  effectSwitchEl.setAttribute("aria-checked", String(liquid));
  effectSwitchEl.title = liquid ? "液态玻璃 · 关闭后使用亚克力" : "亚克力 · 开启后使用液态玻璃";
}

function syncEffectSwitchMotion() {
  if (!effectSwitchEl) return;
  const frame = materialTransition || materialDragging ? materialFrame : null;
  if (frame) effectSwitchEl.style.setProperty("--material-preview", `${frame.mix * 100}%`);
  else effectSwitchEl.style.removeProperty("--material-preview");
}

/**
 * Grey out (and re-enable) the 浓度 / 模糊 sliders according to the effect.
 *
 * 液态玻璃 is fully transparent by definition -- there is no tint to dial and nothing to blur, so
 * both controls are not just unnecessary, they are wrong: left enabled they would let the user put
 * a dark film over the glass and then report that the glass "isn't transparent". They are disabled
 * and pinned to 0 rather than hidden, because a control that vanishes mid-interaction reads as a
 * layout bug, and because seeing them sit at 0 is what explains why the panel is see-through.
 *
 * The values come back when 普通效果 is selected: acrylic is the mode those two knobs belong to,
 * and the user's previous acrylic settings should return rather than being silently reset.
 */
var materialSliders = [];
function syncMaterialSliders() {
  const glassWanted = effectMode === "liquid";
  const frame = materialTransition || materialDragging ? materialFrame : null;
  const mix = frame?.mix ?? (glassWanted ? 1 : 0);
  for (const r of materialSliders) {
    const disabled = glassWanted || !!frame || !glass;
    if (r.inp.disabled !== disabled) r.inp.disabled = disabled;
    if (r.row.classList.contains("mat-disabled") !== glassWanted) {
      r.row.classList.toggle("mat-disabled", glassWanted);
    }
    r.row.style.opacity = 1 - 0.6 * mix;
    // glass can be null (no WebGL2, or the shader failed to build): the sliders still have to
    // render, so fall back to 0 instead of dereferencing.
    const v = frame
      ? (r.key === "acrylicTint" ? frame.tint : frame.blur * (1 - frame.mix))
      : (glassWanted || !glass ? 0 : glass.state[r.key]);
    const value = Math.round(v * 100) / 100;
    if (r.inp.valueAsNumber !== value) r.inp.value = value;
    const label = r.fmt(value);
    if (r.val.textContent !== label) r.val.textContent = label;
  }
}

function materialSection() {
  const sec = section("\u5916\u89C2");
  const c = card();
  const rows = [];
  const add = (...args) => {
    const r = materialSlider(...args);
    rows.push(r);
    materialSliders.push(r);
    c.append(r.row);
    return r;
  };
  add("acrylicTint", "\u6D53\u5EA6", 0, 0.85, 0.01, fmtPct);
  // setBlur re-runs the Gaussian over the last uploaded capture. Without it the slider only
  // changed uBlur, and the actual blur radius was baked in at upload time -- so the control
  // looked live but did nothing until the next frame arrived.
  // Step 0.01, not 0.25. The blur is a mipmap LOD on a 0..8 scale, so 0.25 was a 32-stop control
  // over a range where one step is a visible jump in softness -- LOD 4.00 and 4.25 look clearly
  // different, and there was no way to land between them. 0.01 gives 800 steps, finer than the eye
  // can resolve, and costs nothing: the Gaussian is re-run over the same capture either way.
  add("acrylicBlur", "\u6A21\u7CCA", 0, 8, 0.01, fmt2, (v) => glass.setBlur(v));
  const reset = h("button", "btn mat-reset", "\u6062\u590D\u9ED8\u8BA4");
  reset.type = "button";
  reset.addEventListener("click", () => {
    // Reset to the CURRENT mode's defaults, not to acrylic's. In glass the two sliders are pinned
    // at 0, so restoring acrylic's 0.42 here would fight the mode and leave the panel half-tinted
    // with the controls still greyed out -- the switch and the surface disagreeing.
    if (effectMode === "liquid") {
      glass.state.acrylicTint = 0;
      glass.state.acrylicBlur = 0;
      glass.state.refract = EFFECT_PRESETS.liquid.refract;
      acrylicRemembered = null;
      glass.setBlur(0);
    } else {
      for (const r of rows) {
        const v = DEFAULTS[r.key];
        glass.state[r.key] = v;
        r.inp.value = v;
        r.val.textContent = r.fmt(v);
      }
      // The blur radius is baked into the texture, so restoring the default has to re-run the
      // Gaussian -- otherwise "恢复默认" leaves the previous radius in place until a new frame.
      glass.setBlur(glass.state.acrylicBlur);
      acrylicRemembered = null;
    }
    // silent: the mode has not changed, so there is nothing new to persist, and re-writing the
    // same value would restart the store's debounce for no reason.
    applyEffectMode(effectMode, { silent: true });
    syncEffectSwitch();
    syncMaterialSliders();
    glassDirty = true;
    glassWake();
  });
  // THE EFFECT SWITCH GOES INSIDE THIS CARD, not on the nav bar.
  //
  // It belongs with the other appearance controls the user already associates with "how the
  // panel looks", and the brief is explicit that it must live in the second-level menu rather
  // than anywhere on the collapsed bar.
  //
  // Placed before the reset button so the card reads top-down as: switch, the parameters it
  // governs, then restore-defaults.
  c.append(effectSwitchRow(), reset);
  sec.append(c);
  // The mode may already have been restored from settings by the time this builds (restoreSettings
  // runs before the UI is appended), so the sliders have to reflect it now rather than waiting for
  // the next switch click.
  syncMaterialSliders();
  return sec;
}
var DEFAULTS = {
  acrylicTint: glass ? glass.state.acrylicTint : 0,
  acrylicBlur: glass ? glass.state.acrylicBlur : 0
};
async function restoreSettings() {
  try {
    const saved = await window.mouseApi.getSettings?.();
    if (!saved) return;
    for (const key2 of Object.keys(DEFAULTS)) {
      const v = Number(saved[key2]);
      if (Number.isFinite(v) && glass) glass.state[key2] = v;
    }
    // The effect switch is a STRING key, so it cannot come out of the numeric loop above.
    // Applied silently: writing it back to the store on startup would fight the debounce and
    // would also make a read a write, which is exactly the sort of half-state the switch is
    // supposed to avoid.
    if (typeof saved[EFFECT_KEY] === "string") {
      applyEffectMode(saved[EFFECT_KEY], { silent: true });
      // No syncEffectSwitch() here: the switch is built later (ui.inner.append(materialSection())
      // runs after this), so effectSwitchEl is still null. effectSwitchRow() reads effectMode when
      // it builds and highlights the right one on its own -- and materialSection() calls
      // syncMaterialSliders() at its tail for the same reason.
    }
    if (glass) log(`背景：已恢复外观设置 浓度 ${glass.state.acrylicTint} 模糊 ${glass.state.acrylicBlur}`);
  } catch {
  }
}
reportCollapsedHeight();
window.addEventListener("load", reportCollapsedHeight);
if (!expanded) document.body.classList.add("body-off");
window.__injectStatus = (st) => {
  status = st;
  active = {
    kind: "webhid",
    transport: "WebHID",
    vidpid: "1532:00C1",
    client: {
      readStatus: async () => st,
      maxDpi: () => st.maxDpi,
      getSupportedPollingRates: () => st.supportedPollingRates,
      setDpiStageValue: async () => {
      },
      setActiveDpiStage: async () => {
      },
      setPollingRate: async () => {
      }
    }
  };
  paint(st);
  if (!expanded) setExpanded(true);
  else {
    buildBody(st);
    requestAnimationFrame(() => {
      updateCards();
      glassDirty = true;
      glassWake();
    });
  }
  return { sections: document.querySelectorAll(".card").length };
};
restoreSettings().then(() => {
  connect().then(() => {
    if (active && params.get("expand") === "1") setExpanded(true);
  });
});
function glassStats() {
  const avg = frameStats.count ? frameStats.total / frameStats.count : 0;
  return {
    frames: frameStats.count,
    avgMs: +avg.toFixed(2),
    worstMs: +frameStats.worst.toFixed(2),
    running: glassRaf !== null
  };
}
window.__glassStats = glassStats;
window.__glassBench = (taps, samples = 60) => {
  if (!glass) return null;
  const savedState = { ...glass.state };
  const savedStats = { count: frameStats.count, total: frameStats.total, worst: frameStats.worst };
  const gl = glass.gl;
  if (!gl) return null;
  const times = [];
  try {
    glass.state.blurTaps = taps;
    for (let i = 0; i < 5; i++) glass.render(0);
    gl.finish();
    for (let i = 0; i < samples; i++) {
      const t0 = performance.now();
      glass.render(0);
      gl.finish();
      times.push(performance.now() - t0);
    }
  } finally {
    Object.assign(glass.state, savedState);
    Object.assign(frameStats, savedStats);
    glass.render(0);
  }
  times.sort((a, b) => a - b);
  const q = (p) => +times[Math.min(times.length - 1, Math.floor(times.length * p))].toFixed(2);
  const mean = times.reduce((a, b) => a + b, 0) / times.length;
  return { taps, samples, meanMs: +mean.toFixed(2), medianMs: q(0.5), p90Ms: q(0.9), worstMs: q(1) };
};
window.__motionReduced = () => motionReduced;
window.__glassVariants = (sets) => {
  if (!glass) return [];
  const saved = { ...glass.state };
  const out = [];
  for (const s of sets) {
    Object.assign(glass.state, s.state);
    glass.render(0);
    out.push({ label: s.label, url: glassCanvas.toDataURL("image/png") });
  }
  Object.assign(glass.state, saved);
  glass.render(0);
  return out;
};
window.__freezeBackdrop = async () => {
  if (!glass) return "no material";
  const cv = document.createElement("canvas");
  cv.width = 512;
  cv.height = 1152;
  const c = cv.getContext("2d");
  if (!c) return "no 2d context";
  c.fillStyle = "#204060";
  c.fillRect(0, 0, cv.width, cv.height);
  const palette = ["#e8b04b", "#3f8f6f", "#c04b6a", "#7a6ad0", "#d9d9d9", "#274b7a", "#8a5a2b"];
  for (let y = 0; y < cv.height; y += 16) {
    for (let x = 0; x < cv.width; x += 16) {
      c.fillStyle = palette[(x / 16 + y / 16) % palette.length];
      c.fillRect(x, y, 16, 16);
    }
  }
  const g = c.createLinearGradient(0, 0, cv.width, cv.height);
  g.addColorStop(0, "rgba(255,255,255,0.30)");
  g.addColorStop(1, "rgba(0,0,0,0.30)");
  c.fillStyle = g;
  c.fillRect(0, 0, cv.width, cv.height);
  const blob = await new Promise((r) => cv.toBlob(r, "image/png"));
  if (!blob) return "toBlob failed";
  const res = await glass.setBackgroundPng(new Uint8Array(await blob.arrayBuffer()));
  if (!res) return "upload failed";
  const disp = desktopRegionNow();
  if (disp) {
    backdropTex = { width: res.width, height: res.height, display: disp, scale: res.width / disp.width };
    glass.setSourceScale(disp.width, res.width);
  }
  if (res.env) applyEnvironment(res.env);
  updateBackdropMapping();
  return { w: res.width, h: res.height, disp };
};
window.__glassState = () => glass ? { ...glass.state } : null;
/** Test handle: read a row straight out of the backdrop texture.
 *
 *  Exposed because the alignment measurement is the only way to tell how far the backdrop lags
 *  the window, and it needs pixels rather than timestamps: the renderer's own "frame applied"
 *  counters describe intent, and they have disagreed with what was actually on screen.
 *  Wrapped so a missing glass object cannot throw at the call site. */
window.__glassProbe = {
  row: (y) => (glass ? glass.readBgRow(y) : null),
  size: () => (glass ? { w: glass.state.bgW, h: glass.state.bgH } : null),
  /** Sample-to-ready latency of the frames that have been applied, in ms. */
  latency: () => latencyStats(),
  /** Drop the rolling window so a measurement starts clean. */
  resetLatency: () => { latencyLog.length = 0; },
  /** Show/hide the drag HUD (speed, frame age, predicted offset in px). */
  hud: (on) => {
    hudOn = !!on;
    if (!hudOn) hideHud();
    return hudOn;
  },
};
  // MEASURE THE BACKDROP FRAME RATE, not the render rate.
  //
  // These are different numbers and the gap between them is the point: the panel can composite at
  // 60fps while the texture behind it only changes 25 times a second, and that is exactly what a
  // lagging backdrop looks like. desktopFrames counts textures actually applied.
  window.__frameRate = (ms = 1000) => new Promise((resolve) => {
    const n0 = desktopFrames;
    const t0 = performance.now();
    setTimeout(() => {
      const dt = performance.now() - t0;
      resolve({
        frames: desktopFrames - n0,
        ms: Math.round(dt),
        fps: +(((desktopFrames - n0) * 1000) / dt).toFixed(1),
        streamFps: backdropFrameAge,
        dragging: panelDragging,
        window: [window.screenX, window.screenY],
      });
    }, ms);
  });
window.__glassTune = (obj) => {
  if (!glass) return null;
  // acrylicBlur is baked into the texture, so assigning it alone changes nothing on screen --
  // the Gaussian has to be re-run over the last capture. Routing it through setBlur keeps the
  // debug hook consistent with the slider (and with the fact that the radius is baked in).
  const wantsBlur = obj && Object.prototype.hasOwnProperty.call(obj, "acrylicBlur");
  Object.assign(glass.state, obj);
  if (wantsBlur) glass.setBlur(glass.state.acrylicBlur);
  glassDirty = true;
  glassWake();
  return { ...glass.state };
};
var measuredCollapsedH = 0;
var measuredExpandedH = 0;
var expandToken = 0;
/** "out" while expanding, "in" while collapsing, false at rest. The direction matters: the
 *  overshoot has to carry the radius past its target the way the panel is travelling, and the
 *  two directions overshoot toward different ends of the range. */
var panelAnimating = false;
/** Total duration of the open/close animation, ms.
 *
 *  Module scope, NOT a local in setExpanded(): syncLiveRadius() needs it to convert the
 *  collapse's normalised clock into seconds for the spring, and syncLiveRadius runs from the
 *  resize handler as well as from the animation loop. Declaring it inside setExpanded left the
 *  spring reading a variable in its temporal dead zone, which threw a ReferenceError every
 *  frame and silently killed the whole radius calculation -- the effect vanished completely
 *  rather than degrading.
 *
 *  368ms: 460 * 0.8, a fifth faster than the previous tuning. The ramps stay legible despite
 *  the shorter duration because the curve is steep: cubic-bezier(0.92, 0, 0.08, 1) is under 1%
 *  done at 60ms and over 99% at 310ms, so the slow thirds are ~95ms each and the middle ~115ms.
 *
 *  Read from CSS, not hardcoded, so the 界面效果 switch can change the timing: 普通效果 uses the
 *  original 300ms, and both directions land at the same time as the CSS-driven reveal. The CSS
 *  variables are the single source of truth -- style.css declares them, and this only reads. */
var DUR = parseFloat(getComputedStyle(document.documentElement).getPropertyValue("--t-panel-out")) * 1000 || 368;
/** Expanding is faster than collapsing. They shared DUR until the expand was asked to be
 *  quicker, and they cannot simply share a smaller number: the collapse's spring is timed off
 *  DUR, so shortening DUR for the expand would also compress the collapse
 *  and its bounce. Separate constants keep the two tunings independent.
 *
 *  var rather than const so applyEffectMode() can refresh both after it rewrites the CSS
 *  variables -- otherwise the JS animation and the CSS reveal would disagree on duration. */
var DUR_EXPAND = parseFloat(getComputedStyle(document.documentElement).getPropertyValue("--t-panel-in")) * 1000 || 300;
/** Corner progress is independent of native-window resize latency. */
var cornerProgress = 0;
var cornerStartRadius = null;
var cornerDirection = false;
const CORNER_EXTRA_MS = 90;

/**
 * A real cubic-bezier timing function, the same curve CSS writes as
 * cubic-bezier(x1, y1, x2, y2).
 *
 * The window height is animated in JS (requestAnimationFrame driving setHeight), not by a CSS
 * transition, so the CSS --ease variable could not be reused directly -- a hand-rolled
 * 1 - (1-k)^3 was standing in for it. That is ease-out-cubic: a fixed shape that cannot be
 * matched to the curves used everywhere else in the panel, and it cannot be asymmetric between
 * opening and closing.
 *
 * Solving the curve properly means inverting x(t) to find t for a given progress, because the
 * bezier is parametric in t, not a function of x. Newton-Raphson gets there in 2-3 iterations
 * for the near-linear middle; the bisection fallback covers the flat ends of the curve where
 * the derivative is small and Newton would step outside the interval.
 */
function cubicBezier(x1, y1, x2, y2) {
  if (x1 === y1 && x2 === y2) return (x) => x; // linear, skip the solve
  const cx = 3 * x1;
  const bx = 3 * (x2 - x1) - cx;
  const ax = 1 - cx - bx;
  const cy = 3 * y1;
  const by = 3 * (y2 - y1) - cy;
  const ay = 1 - cy - by;
  const sampleX = (t) => ((ax * t + bx) * t + cx) * t;
  const sampleY = (t) => ((ay * t + by) * t + cy) * t;
  const slopeX = (t) => (3 * ax * t + 2 * bx) * t + cx;
  return (x) => {
    if (x <= 0) return 0;
    if (x >= 1) return 1;
    let t = x;
    for (let i = 0; i < 4; i++) {
      const err = sampleX(t) - x;
      if (Math.abs(err) < 1e-5) return sampleY(t);
      const d = slopeX(t);
      if (Math.abs(d) < 1e-6) break;
      t -= err / d;
    }
    // Bisection: guaranteed to converge on a monotone x(t), which every usable bezier is.
    let lo = 0;
    let hi = 1;
    t = x;
    for (let i = 0; i < 20; i++) {
      const v = sampleX(t);
      if (Math.abs(v - x) < 1e-5) break;
      if (v < x) lo = t;
      else hi = t;
      t = (lo + hi) / 2;
    }
    return sampleY(t);
  };
}

/* ONE curve for both directions: a symmetric S-curve, cubic-bezier(0.85, 0, 0.15, 1).
 *
 * Why not the panel's --ease, cubic-bezier(0.22, 1, 0.36, 1), which was here first. That curve
 * is 80% done at 40% of its duration: measured on the real animation, the first 52ms covered
 * 13% of the height and the next 200ms covered the rest at 1-3px per frame. Perceptually that
 * is not an ease, it is a jump followed by nothing.
 *
 * Why not (0.65, 0, 0.35, 1) either, which was the second attempt. It is a proper ease-in-out,
 * but with 814px of travel in 420ms the whole middle section still went by in ~170ms: 32% of the
 * distance between t=200 and t=250. Acceleration the eye cannot resolve is not acceleration.
 *
 * (0.85, 0, 0.15, 1) pushes the control points further out, which lengthens both ramps at the
 * expense of the fast middle. Combined with DUR below, the slow thirds are now long enough to
 * read as "starting to move" and "settling" rather than as a single blurred sweep.
 *
 * Both control points stay inside [0,1] in y, so the output is monotone and never overshoots --
 * that matters because this value drives the window height, and any overshoot would ask
 * setHeight for a size outside [collapsed, expanded]. */
// Read from --ease-panel so the 界面效果 switch can restore the original curve. var, not const,
// for the same reason as DUR: applyEffectMode() re-reads it after rewriting the variable.
var EASE_PANEL = cubicBezier(...String(getComputedStyle(document.documentElement).getPropertyValue("--ease-panel") || "cubic-bezier(0.92, 0, 0.08, 1)").replace(/^cubic-bezier\(|\)$/g, "").split(",").map(Number));

// Keep the height and content curves exactly as before. Only the four
// corners receive a damped elastic response to the shape change.
const COLLAPSE_ARRIVE_AT = 0.56;
const CORNER_EXPAND_AMPLITUDE = 8;
const CORNER_COLLAPSE_AMPLITUDE = 4.5;
const CORNER_DAMPING = 2.2;
const CORNER_OMEGA = 2 * Math.PI;
const CORNER_PEAK_PHASE = Math.atan(CORNER_OMEGA / CORNER_DAMPING) / CORNER_OMEGA;
const CORNER_FIRST_PEAK = Math.sin(CORNER_OMEGA * CORNER_PEAK_PHASE) *
  Math.exp(-CORNER_DAMPING * CORNER_PEAK_PHASE);

function cornerSmoothstep(x) {
  const u = Math.max(0, Math.min(1, x));
  return u * u * (3 - 2 * u);
}

function sampleCornerRadius(from, to, progress, opening, reduced = false) {
  const p = Math.max(0, Math.min(1, progress));
  // Ease the radius itself continuously; the much steeper height Bezier
  // would concentrate nearly all of the radius movement in a single frame.
  const travel = cornerSmoothstep(p / (opening ? 0.62 : COLLAPSE_ARRIVE_AT));
  const base = from + (to - from) * travel;
  if (reduced || p === 1) return p === 1 ? to : base;
  // Start the elastic impulse while the panel is still morphing. It has one
  // clear overshoot and one smaller rebound, rather than a last-frame twitch.
  const launch = opening ? 0.35 : 0.30;
  const u = Math.max(0, Math.min(1, (p - launch) / (1 - launch)));
  const attack = cornerSmoothstep(u / 0.12);
  const release = 1 - cornerSmoothstep((u - 0.84) / 0.16);
  const pulse = Math.sin(CORNER_OMEGA * u) * Math.exp(-CORNER_DAMPING * u) /
    CORNER_FIRST_PEAK * attack * release;
  return base + (opening ? -CORNER_EXPAND_AMPLITUDE : CORNER_COLLAPSE_AMPLITUDE) * pulse;
}

function syncLiveRadius() {
  if (!slab) return;
  const r = slab.getBoundingClientRect();
  if (!r.width || !r.height) return;
  const cs = getComputedStyle(document.documentElement);
  const rEnd = parseFloat(cs.getPropertyValue("--r-end-live")) || parseFloat(cs.getPropertyValue("--r-end")) || 44;
  const rExpanded = parseFloat(cs.getPropertyValue("--r")) || 24;
  const pad = parseFloat(cs.getPropertyValue("--pad")) || 18;
  const padPill = parseFloat(cs.getPropertyValue("--pad-pill")) || 20;
  const hCollapsed = collapsedHeightPx();
  const hExpanded = expandedHeightPx();
  const span = Math.max(1, hExpanded - hCollapsed);
  const k = Math.min(1, Math.max(0, (r.height - hCollapsed) / span));
  // Padding continues to follow the original window height, not the spring.
  const e = k;
  let live2 = rEnd + (rExpanded - rEnd) * e;
  if (cornerDirection) {
    const opening = cornerDirection === "out";
    const to = opening ? rExpanded : rEnd;
    const from = Number.isFinite(cornerStartRadius) ? cornerStartRadius : (opening ? rEnd : rExpanded);
    live2 = sampleCornerRadius(from, to, cornerProgress, opening, motionReduced);
  }
  const clamped = Math.min(live2, r.height / 2, r.width / 2);
  // NOT rounded to whole pixels.
  //
  // The radius only travels 46 -> 30, and Math.round quantised that to 16 steps for the whole
  // animation: the corner sat still for several frames, then jumped a pixel, then sat again.
  // On a large smooth curve a 1px step is a visible tick -- the "不丝滑" is that quantisation,
  // not the easing. Sub-pixel radii are fine: the shader works in float and the SDF's
  // antialiasing band is what turns the value into coverage, so 42.7 is drawn more accurately
  // than 43 is.
  document.documentElement.style.setProperty("--radius-live", `${clamped.toFixed(2)}px`);

  // The content padding is a function of the same height, so it is computed here rather than
  // by a class. It runs from --pad-pill when collapsed to --pad when expanded, on the same
  // eased progress, which is what makes the text slide out of the corner at the same rate the
  // corner closes in. Rounded to 0.1px: a sub-pixel value changes nothing on screen and forces
  // a style recalc for every fragment of the animation.
  const padLive = padPill + (pad - padPill) * e;
  document.documentElement.style.setProperty("--pad-live", `${Math.round(padLive * 10) / 10}px`);
}
function collapsedHeightPx() {
  return measuredCollapsedH || 91;
}
function expandedHeightPx() {
  return measuredExpandedH || 971;
}
async function setExpanded(next) {
  if (expanded === next) return;
  log(`setExpanded(${next})`);
  // The clock starts at the CLICK, before any setup work.
  //
  // The expand has to build the whole body (every card and control) and make an IPC round trip
  // before it can draw its first frame; the collapse skips both. Timing from after that work
  // made the expand lag the collapse by ~45ms on every sample, which is visible when toggling
  // back and forth.
  //
  // This was tried before and reverted, correctly, when the curve was cubic-bezier(0.22, 1,
  // 0.36, 1): that curve is 25% done at k = 45/300, so absorbing the setup time into it made
  // the panel jump 200px on frame one. The current curve is flat at the start by design --
  // cubic-bezier(0.92, 0, 0.08, 1) is under 1% done at k = 45/368 -- so the same trick now
  // costs less than a pixel. The constraint was always the curve, not the clock.
  const token = ++expandToken;
  const radius = parseFloat(getComputedStyle(document.documentElement).getPropertyValue("--radius-live"));
  cornerStartRadius = Number.isFinite(radius) && radius > 0 ? radius : null;
  cornerProgress = 0;
  cornerDirection = next ? "out" : "in";
  panelAnimating = next ? "out" : "in";
  expanded = next;
  document.body.classList.toggle("expanded", next);
  ui.nav.setAttribute("aria-expanded", String(next));
  // THE CLOCK STARTS AT THE CLASS FLIP, not after the IPC round trip.
  //
  // The text transition (body.expanded) starts HERE -- CSS transitions begin the instant the
  // class lands. The card layer's clock used to start after buildBody + await mouseApi.info(),
  // an IPC round trip of ~45ms, so on an EXPAND the cards began their reveal 45ms after the text
  // had already started -- a visible one-step lag (the collapse skips both, which is why the
  // collapse was always aligned). Starting the clock at the flip makes the card reveal share the
  // text's t=0; the await time is consumed as progress, and the flat start of the window's
  // curve absorbs it for less than a pixel.
  const t0 = performance.now();
  // KICK THE CARD LAYER AWAKE IN THE SAME TICK AS THE CLASS FLIP.
  //
  // The text transition starts the instant body.expanded lands (compositor thread, zero latency).
  // The card layer's chain was: class flip -> await info() (~45ms) -> first rAF tick (~16ms) ->
  // glassTick's own rAF (~16ms) -> render. ~77ms of pure queuing before the shader even saw a
  // nonzero reveal, by which point the text was already a third done -- the persistent
  // "cards lag the text" feel, no matter how the curve was shaped.
  //
  // Seeding revealFrac to its START value here (0 on an expand, 1 on a collapse) and waking the
  // render loop means the card layer's clock and the text's clock share the same t=0; the rAFs
  // that follow only continue what this frame started.
  if (glass) {
    glass.state.revealFrac = next ? 0 : 1;
    glassDirty = true;
    glassWake();
  }
  if (next) document.body.classList.remove("body-off");
  if (ui.nav.dataset.tip) ui.nav.dataset.tip = next ? "\u6536\u8D77\u8BBE\u7F6E" : "\u5C55\u5F00\u8BBE\u7F6E";
  if (status) buildBody(status);
  const info = await window.mouseApi.info();
  if (token !== expandToken) return;
  noteScale(info);
  const from = info.current ?? (next ? info.collapsed : info.expanded);
  const to = next ? info.expanded : info.collapsed;
  if (next) ui.body.scrollTop = 0;
  syncLiveRadius();
  const current = () => token === expandToken;
  let settled = false;
  const settle = () => {
    if (settled) return;
    settled = true;
    if (!current()) return;
    // The bounce is over once the height has arrived; from here on the radius is a function of
    // the resting height only, so a later resize cannot replay it.
    panelAnimating = false;
    // PIN THE SHARED PROGRESS TO ITS RESTING VALUE.
    //
    // The animation loop stops here, so nothing else will write revealFrac -- and the last frame
    // of a collapse wrote 1-e = 0 (fully closed), which would leave the card layer cut off at
    // rest. Expanded rests at 1 (fully open), collapsed at 0 (fully closed).
    if (glass) glass.state.revealFrac = next ? 1 : 0;
    window.mouseApi.setHeight(to);
    log(`\u5C55\u5F00=${next} \u9AD8\u5EA6 ${from}\u2192${to}`);
    if (!next) {
      document.body.classList.add("body-off");
      ui.inner.replaceChildren(h("p", "hint", "\u70B9\u4E0A\u65B9\u7EC6\u6761\u5C55\u5F00\u8BBE\u7F6E"));
    }
    updateCards();
    // THE ONE REAL RESIZE, NOW THAT THE ANIMATION IS OVER.
    //
    // glassResize skips the canvas reallocation while panelAnimating is set (see the note there:
    // reallocating every frame blanked the material). This is where the buffer finally takes the
    // panel's resting size -- a single resize, at a moment when a repaint is guaranteed to follow
    // in the same frame, so the brief clear cannot be seen.
    glassResize();
    if (!glass) syncLiveRadius();
    updateBackdropMapping();
    wakeLog.expand += 1;
    glassWake();
  };
  const tick = (t) => {
    if (!current()) return;
    const dur = next ? DUR_EXPAND : DUR;
    const k = Math.min(1, (t - t0) / dur);
    cornerProgress = Math.max(0, Math.min(1, (t - t0) / (dur + (motionReduced ? 0 : CORNER_EXTRA_MS))));
    if (cornerProgress >= 1) cornerDirection = false;
    if (settled) {
      glassResize();
      if (!glass) syncLiveRadius();
      glassWake();
      if (cornerProgress < 1) requestAnimationFrame(tick);
      return;
    }
    // THE HEIGHT ARRIVES AT ARRIVE_AT, NOT AT 1.0, WHEN COLLAPSING.
    //
    // This is what makes the collapse bounce visible at all. The panel shrinks from 905px to
    // 91px, and h/2 -- the shader's ceiling on the corner radius -- shrinks with it. The resting
    // radius is 40 and the ceiling at rest is 45.5, so there are only 5.5px of headroom for a
    // bounce; a bounce attempted while the panel is still 200px tall is both smaller on screen
    // (the corner is a smaller fraction of the panel) and competes with the panel's own motion.
    //
    // So the height finishes early (85% of the duration) and the remaining 15% is spent on the
    // corner alone, with the panel completely still. What the eye sees is: the bar closes, and
    // then its ends swell and relax -- one clean pulse on a stationary object. Measured: height
    // hits 91px at t=312ms, the radius peaks at 45.2px at t=336ms, back to 40 by t=368ms.
    //
    // Expanding is unaffected: it uses EASE_PANEL to 1.0 as before, with its radius overshoot
    // in syncLiveRadius.
    const e = next ? EASE_PANEL(k) : EASE_PANEL(Math.min(1, k / COLLAPSE_ARRIVE_AT));
    // All four corners share the elastic phase; height keeps its original curve.
    window.mouseApi.setHeight(from + (to - from) * e);
    // SHARE THE EASED PROGRESS with the shader: the card layer's reveal line uses the SAME eased
    // value that drives the window height, so the two cannot drift -- a reveal driven by
    // window.innerHeight lagged one frame behind the text (CSS transitions run on the compositor),
    // which read as the card layer being slower than everything else.
    //   expanding: e goes 0 -> 1 (drawer opening), revealFrac = e
    //   collapsing: e goes 0 -> 1 (drawer closing), revealFrac = 1 - e (reversed)
    // LINEAR progress, not the eased value: the card layer applies ITS OWN ease-out curve (see
    // updateBackdropMapping). Feeding it the eased value doubled the easing -- the S-curve of the
    // window plus the card's ease-out made the cards crawl out behind the text.
    // Collapse: finish the cover-up BY the moment the window arrives (COLLAPSE_ARRIVE_AT), so
    // the reveal line never keeps moving after the panel has settled.
    if (glass) glass.state.revealFrac = next ? k : 1 - Math.min(1, k / 0.56);
    noteStreamBusy();
    glassResize();
    if (!glass) syncLiveRadius();
    glassWake();
    if (k >= 1) settle();
    if (k < 1 || cornerProgress < 1) requestAnimationFrame(tick);
  };
  requestAnimationFrame(tick);
  // The safety net has to cover whichever duration this run uses, plus the settle margin.
  setTimeout(() => {
    if (!current() || (settled && !cornerDirection)) return;
    cornerProgress = 1;
    cornerDirection = false;
    if (!settled) settle();
    else {
      glassResize();
      if (!glass) syncLiveRadius();
      glassWake();
    }
  }, (next ? DUR_EXPAND : DUR) + 140);
  touch();
}
function setupDrag() {
  const head = document.querySelector(".head");
  if (!head) return;
  let dragging = false;
  head.addEventListener("pointerdown", (e) => {
    if (e.button !== 0) return;
    if (e.target.closest("button")) return;
    try {
      head.setPointerCapture(e.pointerId);
    } catch {
      return;
    }
    dragging = true;
    panelDragging = true;
    glassTouch();
    noteStreamBusy();
    window.mouseApi.dragStart?.();
    e.preventDefault();
  });
  let movePending = false;
  let moveQueued = false;
  async function sendMove() {
    if (!dragging) return;
    if (movePending) {
      moveQueued = true;
      return;
    }
    movePending = true;
    try {
      do {
        moveQueued = false;
        noteStreamBusy();
        const useSurface = !OPAQUE && !!glass && !!backdropTex && !backdropFrozen;
        if (useSurface) lockDragSize();
        await window.mouseApi.dragMove?.(useSurface);
      } while (dragging && moveQueued);
    } catch (error) {
      console.warn("Panel move failed", error);
    } finally {
      movePending = false;
    }
  }
  head.addEventListener("pointermove", sendMove);
  const stop = (e) => {
    if (!dragging) return;
    if (moveQueued || movePending) {
      moveQueued = false;
      window.mouseApi.dragMove?.();
    }
    dragging = false;
    panelDragging = false;
    glassWake();
    hideHud();
    try {
      head.releasePointerCapture(e.pointerId);
    } catch {
    }
    window.mouseApi.dragEnd?.().finally(releaseDragSize);
  };
  head.addEventListener("pointerup", stop);
  head.addEventListener("pointercancel", stop);
  head.addEventListener("lostpointercapture", stop);
}
setupDrag();
function bindDraggableSwitch(button, knob, getChecked, setChecked, preview) {
  let gesture = null;
  let suppressClick = false;
  button.addEventListener("pointerdown", (event) => {
    if (!event.isPrimary || event.button !== 0 || button.disabled) return;
    suppressClick = false;
    const travel = button.clientWidth - knob.offsetWidth - 2 * knob.offsetLeft;
    if (travel <= 0) return;
    const transform = getComputedStyle(knob).transform;
    const start = transform === "none" ? 0 : new DOMMatrixReadOnly(transform).m41;
    gesture = { id: event.pointerId, x: event.clientX, travel, start, dragged: false };
    button.setPointerCapture(event.pointerId);
  });
  button.addEventListener("pointermove", (event) => {
    if (gesture?.id !== event.pointerId) return;
    const dx = event.clientX - gesture.x;
    if (!gesture.dragged && Math.abs(dx) < 3) return;
    gesture.dragged = true;
    button.classList.add("switch-dragging");
    const offset = Math.max(0, Math.min(gesture.travel, gesture.start + dx));
    button.style.setProperty("--switch-drag-x", `${offset}px`);
    button.style.setProperty("--switch-drag-fill", `${100 * offset / gesture.travel}%`);
    preview?.(offset / gesture.travel);
  });
  function finish(event, commit) {
    if (gesture?.id !== event.pointerId) return;
    const { dragged, travel, start, x } = gesture;
    gesture = null;
    button.classList.remove("switch-dragging");
    button.style.removeProperty("--switch-drag-x");
    button.style.removeProperty("--switch-drag-fill");
    if (!dragged) return;
    suppressClick = true;
    if (commit) setChecked(start + event.clientX - x >= travel / 2);
    else if (preview) setChecked(getChecked());
  }
  button.addEventListener("pointerup", (event) => finish(event, true));
  button.addEventListener("pointercancel", (event) => finish(event, false));
  button.addEventListener("lostpointercapture", (event) => finish(event, false));
  button.addEventListener("click", (event) => {
    if (event.detail && suppressClick) {
      suppressClick = false;
      return;
    }
    setChecked(!getChecked());
  });
}
function autoLaunchRow() {
  const row = h("div", "kv-row switch-row");
  const label = h("span", "k", "\u5F00\u673A\u81EA\u542F\u52A8");
  const sw = h("button", "switch");
  sw.type = "button";
  sw.setAttribute("role", "switch");
  sw.setAttribute("aria-label", label.textContent);
  const knob = h("span", "switch-knob");
  sw.append(knob);
  let on = false;
  const render = () => {
    sw.setAttribute("aria-checked", on ? "true" : "false");
    sw.classList.toggle("on", on);
    sw.title = on ? "\u70B9\u51FB\u5173\u95ED\u5F00\u673A\u81EA\u542F\u52A8" : "\u70B9\u51FB\u5F00\u542F\u5F00\u673A\u81EA\u542F\u52A8";
  };
  render();
  window.mouseApi.autoLaunchState?.().then((s) => {
    if (!s) return;
    on = s.enabled === true;
    render();
  }).catch(() => {
  });
  bindDraggableSwitch(sw, knob, () => on, async (want) => {
    if (sw.disabled || want === on) return;
    on = want;
    render();
    sw.disabled = true;
    try {
      const s = await window.mouseApi.patchSettings({ autoLaunch: want });
      const real = await window.mouseApi.autoLaunchState?.();
      on = real ? real.enabled === true : !!(s && s.autoLaunch);
      render();
    } catch {
      on = !want;
      render();
    } finally {
      sw.disabled = false;
    }
  });
  row.append(label, sw);
  return row;
}
// Fullscreen freeze switch.
//
// The measured cost this exists for: while the panel sat idle, the helper's full-desktop
// PrintWindow at 25fps plus one texture upload per frame came to about half of one core. During
// a fullscreen game the panel is entirely covered, so all of that produces pixels nobody sees.
// ON by default; a user who games in a way the detection misses can turn it off here.
function freezeRow() {
  const row = h("div", "kv-row switch-row");
  const label = h("span", "k", "\u5168\u5C4F\u6E38\u620F\u65F6\u51BB\u7ED3");
  const sw = h("button", "switch");
  sw.type = "button";
  sw.setAttribute("role", "switch");
  sw.setAttribute("aria-label", label.textContent);
  const knob = h("span", "switch-knob");
  sw.append(knob);
  let on = true;
  const render = () => {
    sw.setAttribute("aria-checked", on ? "true" : "false");
    sw.classList.toggle("on", on);
    sw.title = on
      ? "\u68C0\u6D4B\u5230\u5168\u5C4F\u5E94\u7528\u65F6\u505C\u6B62\u6293\u5C4F\u4E0E\u91CD\u7ED8\uFF0C\u70B9\u51FB\u53EF\u5173\u95ED"
      : "\u70B9\u51FB\u5F00\u542F\uFF1A\u5168\u5C4F\u6E38\u620F\u65F6\u51BB\u7ED3\u4EE5\u91CA\u653E\u6027\u80FD";
  };
  render();
  window.mouseApi.getSettings?.().then((s) => {
    if (s && s.freezeWhenFullscreen !== undefined) {
      on = s.freezeWhenFullscreen !== false;
      render();
    }
  }).catch(() => {
  });
  bindDraggableSwitch(sw, knob, () => on, async (want) => {
    if (sw.disabled || want === on) return;
    on = want;
    render();
    sw.disabled = true;
    try {
      await window.mouseApi.patchSettings({ freezeWhenFullscreen: want });
    } catch {
      on = !want;
      render();
    } finally {
      sw.disabled = false;
    }
  });
  row.append(label, sw);
  return row;
}
function section(title) {  const s = h("div", "sec");
  const bar = h("div", "sec-title");
  bar.append(h("span", null, title));
  s.append(bar);
  return s;
}
function card() {
  return h("div", "card");
}
function kvRow(k, v) {
  const r = h("div", "kv-row");
  r.append(h("span", "k", k), h("span", "v", v));
  return r;
}
function setNote(id, message) {
  if (message) noteErrors.set(id, message);
  else noteErrors.delete(id);
  const n = $(id);
  if (n) {
    n.textContent = message ? `\u26A0 ${message}` : "";
    n.className = message ? "note warn" : "note";
  }
}
async function write(label, fn, noteId, optimistic) {
  if (!active) return;
  const connection = active;
  if (typeof optimistic === "function" && status) {
    try {
      const next = optimistic(status);
      if (next) {
        paint(next);
        rebuildBody(next);
      }
    } catch {
    }
  }
  const attempt = async () => {
    await fn();
  };
  try {
    await attempt();
    if (active !== connection) return;
    if (noteId) setNote(noteId, null);
    log(`${label} \u5B8C\u6210`);
  } catch (err) {
    if (active !== connection) return;
    const msg = err && err.message ? err.message : String(err);
    const transient = /did not (confirm|accept|return)/i.test(msg);
    if (!transient) {
      setNote(noteId, msg);
      log(`${label} \u5931\u8D25: ${msg}`);
      return;
    }
    log(`${label} \u672A\u786E\u8BA4\uFF0C\u7B49\u5F85\u540E\u91CD\u8BD5: ${msg}`);
    await new Promise((r) => setTimeout(r, 600));
    if (active !== connection) return;
    try {
      await attempt();
      if (active !== connection) return;
      if (noteId) setNote(noteId, null);
      log(`${label} \u5B8C\u6210\uFF08\u91CD\u8BD5\u6210\u529F\uFF09`);
    } catch (err2) {
      if (active !== connection) return;
      const m2 = err2 && err2.message ? err2.message : String(err2);
      setNote(noteId, m2);
      log(`${label} \u5931\u8D25: ${m2}`);
      return;
    }
  }
  refreshStatusInBackground(label);
}
var refreshingConnection = null;
var queuedRefresh = false;
async function refreshStatusInBackground(label) {
  const connection = active;
  if (!connection) return;
  if (refreshingConnection === connection) {
    queuedRefresh = true;
    return;
  }
  refreshingConnection = connection;
  try {
    do {
      queuedRefresh = false;
      await new Promise((r) => setTimeout(r, 700));
      if (active !== connection) return;
      try {
        const st = await readStatus();
        if (active !== connection) return;
        paint(st);
        rebuildBody(st);
      } catch {
      }
    } while (active === connection && queuedRefresh);
  } finally {
    if (refreshingConnection === connection) refreshingConnection = null;
  }
  void label;
}
function rebuildBody(st) {
  const keep = ui.body.scrollTop;
  buildBody(st);
  ui.body.scrollTop = keep;
}
function buildBody(st) {
  live.length = 0;
  if (!expanded) return;
  if (materialDragging) applyEffectMode(effectMode, { persist: false });
  ui.inner.replaceChildren();
  const info = section("\u8BBE\u5907");
  const c1 = card();
  const kv = h("div", "kv");
  kv.append(
    kvRow("\u54C1\u724C", st.brand || "\u2014"),
    kvRow("\u578B\u53F7", st.name || "\u2014"),
    kvRow(
      "\u8FDE\u63A5",
      [zh(L10N.connection, st.connectionType), zh(L10N.detail, st.connectionDetail)].filter(Boolean).join(" \xB7 ") || "\u2014"
    ),
    kvRow("\u901A\u9053", active?.transport || "\u2014"),
    kvRow("VID:PID", active?.vidpid || "\u2014"),
    kvRow("\u56FA\u4EF6", st.firmware?.length ? st.firmware.join(" \xB7 ") : "\u2014")
  );
  if (st.unitId) kv.append(kvRow("\u5E8F\u5217\u53F7", st.unitId));
  c1.append(kv);
  info.append(c1);
  ui.inner.append(info);
  const stages = Array.isArray(st.dpiStages) ? st.dpiStages : null;
  const editor = st.ui?.dpiStageEditor ?? (has("maxDpi") ? { minDpi: 100, maxDpi: active.client.maxDpi(), stepDpi: 50 } : null);
  if (stages && stages.length || st.dpi) {
    const sec = section("\u7075\u654F\u5EA6");
    const c = card();
    const list = stages && stages.length ? stages : [st.dpi];
    const cfg = editor ?? { minDpi: 100, maxDpi: 35e3, stepDpi: 50 };
    list.forEach((value, i) => {
      const row = h("div", `stage${i === (st.activeDpiStage ?? 0) ? " on" : ""}`);
      const tag = h("button", "stage-tag");
      tag.type = "button";
      const dot = h("span", "stage-dot");
      if (i === (st.activeDpiStage ?? 0)) dot.classList.add("on");
      const label = h("span", "stage-label", `\u6863\u4F4D ${i + 1}`);
      tag.append(dot, label);
      if (i !== (st.activeDpiStage ?? 0)) tip(tag, `\u5207\u5230\u6863\u4F4D ${i + 1}`);
      const range = h("input");
      range.type = "range";
      Object.assign(range, { min: cfg.minDpi, max: cfg.maxDpi, step: cfg.stepDpi, value });
      const num = h("input");
      num.type = "number";
      Object.assign(num, { min: cfg.minDpi, max: cfg.maxDpi, step: cfg.stepDpi, value });
      const btn = h("button", "btn", "\u5E94\u7528");
      btn.disabled = !has("setDpiStageValue");
      range.addEventListener("input", () => num.value = range.value);
      num.addEventListener("input", () => range.value = num.value);
      btn.addEventListener(
        "click",
        () => write(
          `\u6863\u4F4D ${i + 1} = ${num.value}`,
          () => active.client.setDpiStageValue(i, Number(num.value)),
          void 0,
          // Update the local stage list so the row shows the new value immediately.
          (s) => {
            const stages2 = Array.isArray(s.dpiStages) ? [...s.dpiStages] : [];
            stages2[i] = Number(num.value);
            return { ...s, dpiStages: stages2, dpi: (s.activeDpiStage ?? 0) === i ? Number(num.value) : s.dpi };
          }
        )
      );
      if (has("setActiveDpiStage")) {
        tag.addEventListener(
          "click",
          () => write(
            `\u5207\u5230\u6863\u4F4D ${i + 1}`,
            () => active.client.setActiveDpiStage(i),
            void 0,
            // The stage chip moves and the DPI field updates before the mouse has finished
            // committing, so the panel tracks the click instead of the round trip.
            (s) => ({
              ...s,
              activeDpiStage: i,
              dpi: Array.isArray(s.dpiStages) && s.dpiStages[i] || s.dpi
            })
          )
        );
      }
      row.append(tag, range, num, btn);
      c.append(row);
      live.push((s) => {
        const list2 = Array.isArray(s.dpiStages) && s.dpiStages.length ? s.dpiStages : [s.dpi];
        const idx = s.activeDpiStage ?? 0;
        row.classList.toggle("on", i === idx);
        dot.classList.toggle("on", i === idx);
        const v = list2[i];
        if (v == null) return;
        if (document.activeElement !== num && document.activeElement !== range) {
          num.value = String(v);
          range.value = String(v);
        }
      });
    });
    sec.append(c);
    ui.inner.append(sec);
  }
  const perf = section("\u6027\u80FD");
  const pc = card();
  let rates = st.supportedPollingRates;
  if ((!rates || !rates.length) && has("getSupportedPollingRates")) {
    try {
      rates = active.client.getSupportedPollingRates();
    } catch {
      rates = [];
    }
  }
  if (rates?.length) {
    pc.append(h("div", "kv-row", "\u8F6E\u8BE2\u7387"));
    const seg = h("div", "seg");
    for (const r of rates.slice().sort((a, b) => a - b)) {
      const b = h("button", `pill${r === st.pollingRateHz ? " on" : ""}`, `${r} Hz`);
      b.disabled = !has("setPollingRate");
      b.addEventListener("click", () => {
        write(
          `\u8F6E\u8BE2\u7387 ${r}Hz`,
          () => active.client.setPollingRate(r),
          "note-poll",
          // The pill lights up immediately; the background refresh confirms it against the device.
          (s) => ({ ...s, pollingRateHz: r })
        );
      });
      seg.append(b);
      live.push((s) => b.classList.toggle("on", r === s.pollingRateHz));
    }
    pc.append(seg);
    pc.append(h("div", "note", ""));
    pc.lastChild.id = "note-poll";
  }
  if (pc.childElementCount) {
    perf.append(pc);
    ui.inner.append(perf);
  }
  const foot = h("div", "foot");
  const disc = h("button", "btn", "\u65AD\u5F00");
  disc.addEventListener("click", async () => {
    if (!active || disconnecting) return;
    const connection = active;
    disconnecting = true;
    if (pollTimer) clearTimeout(pollTimer);
    pollTimer = null;
    active = null;
    status = null;
    live.length = 0;
    ui.dot.className = "dot";
    ui.name.textContent = "\u672A\u8FDE\u63A5";
    ui.pct.textContent = "\u2014";
    updateBatteryIndicator("");
    ui.fill.style.width = "0%";
    ui.battNote.textContent = "点下方连接";
    tip(ui.nav, "连接鼠标");
    ui.nav.setAttribute("aria-label", "连接鼠标");
    setExpanded(false);
    try {
      await closeMouseConnection(connection);
    } catch (error) {
      log(`断开设备失败：${error.message}`);
    } finally {
      disconnecting = false;
    }
  });
  foot.append(disc);
  ui.inner.append(materialSection());
  const ssec = section("\u542F\u52A8");
  const sc = card();
  sc.append(autoLaunchRow());
  sc.append(freezeRow());
  ssec.append(sc);
  ui.inner.append(ssec, foot);
  for (const id of ["note-poll"]) {
    const msg = noteErrors.get(id);
    if (msg) setNote(id, msg);
  }
  reportExpandedHeight();
  requestAnimationFrame(() => {
    requestAnimationFrame(() => {
      updateCards();
      glassDirty = true;
      glassWake();
    });
  });
}
log("\u5C31\u7EEA");
function reportCollapsedHeight() {
  const head = document.querySelector(".head");
  const nav = document.getElementById("nav");
  if (!head || !nav) return;
  const needed = Math.ceil(head.getBoundingClientRect().height + 9 + nav.getBoundingClientRect().height + 9);
  window.mouseApi.setCollapsedHeight?.(needed);
  // The collapsed radius is NOT half the height any more.
  //
  // It used to be needed / 2, which made the pill ends exact half-circles. That is the
  // capsule look, and it left no way to soften or sharpen the collapsed bar independently of
  // its height -- the value was derived, so any change here was overwritten on the next
  // measure. The collapsed radius is now a design value (--r-end in style.css) clamped only
  // to what the geometry allows: a radius larger than half the height would not fit.
  //
  // Nothing is written here now. The knob lives in CSS where it can be read and changed.
  const cssR = parseFloat(getComputedStyle(document.documentElement).getPropertyValue("--r-end")) || 45.5;
  document.documentElement.style.setProperty("--r-end-live", `${Math.min(cssR, needed / 2)}px`);
  measuredCollapsedH = needed;
}
function reportExpandedHeight() {
  const head = document.querySelector(".head");
  const nav = document.getElementById("nav");
  const inner = document.getElementById("body-inner");
  if (!head || !nav || !inner) return;
  const needed = Math.ceil(
    head.getBoundingClientRect().height + 9 + nav.getBoundingClientRect().height + inner.scrollHeight + 8
  );
  window.mouseApi.setExpandedHeight?.(needed);
  measuredExpandedH = needed;
}
