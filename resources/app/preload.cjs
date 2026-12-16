// The only bridge between the panel and the shell.
const { contextBridge, ipcRenderer } = require('electron');

contextBridge.exposeInMainWorld('mouseApi', {
  // Native fallback transport (used only when WebHID cannot drive the device).
  connect: () => ipcRenderer.invoke('mouse:connect'),
  status: () => ipcRenderer.invoke('mouse:status'),
  setDpi: (dpi, dpiY) => ipcRenderer.invoke('mouse:setDpi', dpi, dpiY),
  setPolling: (hz) => ipcRenderer.invoke('mouse:setPolling', hz),
  // Per-stage writes. `setDpi` only reaches the ACTIVE stage, so the stage rows and the stage
  // chips need these to address the others.
  setDpiStageValue: (index, value) => ipcRenderer.invoke('mouse:setDpiStageValue', index, value),
  setActiveDpiStage: (index) => ipcRenderer.invoke('mouse:setActiveDpiStage', index),
  disconnect: () => ipcRenderer.invoke('mouse:disconnect'),
  describe: () => ipcRenderer.invoke('mouse:describe'),

  // Shell control, so the panel can grow in step with its own animation.
  setHeight: (height) => ipcRenderer.invoke('widget:setHeight', height),
  setCollapsedHeight: (height) => ipcRenderer.invoke('widget:setCollapsed', height),
  setExpandedHeight: (height) => ipcRenderer.invoke('widget:setExpanded', height),
  // Custom drag. The header cannot use -webkit-app-region: drag, because the OS
  // would own the window position and fight the edge clamp; see main.cjs.
  // No coordinates are passed: the main process reads the cursor itself.
  dragStart: () => ipcRenderer.invoke('widget:dragStart'),
  dragMove: (useSurface) => ipcRenderer.invoke('widget:dragMove', useSurface),
  dragEnd: () => ipcRenderer.invoke('widget:dragEnd'),
  // Test-only: a precise one-pixel move, for measuring how long the backdrop takes to catch up
  // after the window has already moved.
  moveBy: (dx, dy) => ipcRenderer.invoke('widget:moveBy', dx, dy),
  // The renderer measures the display's real refresh rate from rAF timestamps and reports it
  // here. screen.getDisplayNearestPoint().displayFrequency is NOT reliable: on this machine it
  // reports 120 for a panel that actually presents at 181Hz, so the capture rate was capped a
  // third below the display and the backdrop visibly stepped behind the window during a drag.
  reportRefreshHz: (hz) => ipcRenderer.invoke('widget:refreshHz', hz),
  close: () => ipcRenderer.invoke('widget:close'),
  info: () => ipcRenderer.invoke('widget:info'),

  // Persisted settings. The appearance sliders and the window position used to reset on every
  // launch; main owns the file because the position is needed before the window exists and the
  // renderer has no filesystem access.
  getSettings: () => ipcRenderer.invoke('settings:get'),
  patchSettings: (patch) => ipcRenderer.invoke('settings:patch', patch),
  // The startup entry as Windows actually has it, not as our settings file remembers it. They
  // can disagree -- a registry cleaner or a moved install changes one without the other -- so the
  // switch reads this rather than trusting the saved value.
  autoLaunchState: () => ipcRenderer.invoke('settings:autoLaunchState'),

  // Desktop pixels for the glass to refract. A PNG plus the p-space -> uv mapping; see
  // backdrop.cjs for why it is a snapshot, not a stream.
  //
  // `wantCapture` true asks for a real screen capture (the only source that shows an animated
  // wallpaper); false asks for whatever is cheapest and never blocks the main process.
  backdrop: (wantCapture) => ipcRenderer.invoke('glass:backdrop', !!wantCapture),

  // The resident desktop-frame streamer. It draws the desktop window itself -- no mouse
  // pointer, no windows above the panel -- and running it as a resident process rather than
  // one process per frame is what makes it fast enough to be live rather than still.
  startDesktopStream: () => ipcRenderer.invoke('glass:startDesktopStream'),
  nextDesktopFrame: (timeoutMs) => ipcRenderer.invoke('glass:nextDesktopFrame', timeoutMs),
  onFrameReady: (fn) => {
    const h = () => fn();
    ipcRenderer.on('glass:frameReady', h);
    return () => ipcRenderer.removeListener('glass:frameReady', h);
  },

  // The capture rectangle the frames actually cover, pushed by main in DIP.
  //
  // Main and the renderer used to derive this independently -- main from win.getBounds(), the
  // renderer from window.screenX/outerWidth -- and the two only agreed by accident at 100% scale.
  // The desktop streamer captures in PHYSICAL pixels, so at 125% the texture covered a rectangle
  // smaller than the one the renderer mapped it onto, and the shader stretched it: a uniform
  // 1.56x zoom, reported as "背景跟套了个放大镜一样". Pushing the answer removes the second
  // opinion entirely rather than trying to keep two derivations in step.
  onDesktopRegion: (fn) => {
    const h = (_e, rect) => fn(rect);
    ipcRenderer.on('glass:region', h);
    return () => ipcRenderer.removeListener('glass:region', h);
  },

  // Main owns the window position, so it is the authority on when the panel has
  // settled somewhere new and the backdrop has gone stale.
  onMoved: (fn) => {
    const h = () => fn();
    ipcRenderer.on('glass:moved', h);
    return () => ipcRenderer.removeListener('glass:moved', h);
  },

  // The rectangle the window was JUST placed at, sent before the window server has caught up.
  //
  // window.screenX/screenY lag setBounds by a frame or two. The shader needs the position the
  // panel is being drawn at, not the one the window server still reports, so main sends the
  // authored bounds on every write and the mapping uses that.
  surfaceReady: (epoch) => ipcRenderer.send('widget:surfaceReady', epoch),
  onBounds: (fn) => {
    const h = (_e, rect) => fn(rect);
    ipcRenderer.on('glass:bounds', h);
    return () => ipcRenderer.removeListener('glass:bounds', h);
  },

  // A fullscreen app took the screen, or gave it back.
  //
  // While frozen the helper produces no frames at all, so this is what tells the renderer to stop
  // pumping for a texture that cannot arrive. The panel keeps its last frame; the notification
  // exists to stop the polling, not to change what is drawn.
  onFrozen: (fn) => {
    const h = (_e, state) => fn(state);
    ipcRenderer.on('glass:frozen', h);
    return () => ipcRenderer.removeListener('glass:frozen', h);
  },

  // The desktop scale factor changed (the user edited the Windows scaling slider, or the panel
  // moved to a monitor with a different one). The shell has already resized and re-zoomed the
  // window by the time this fires; the renderer needs the number so its few DIP/CSS-px conversions
  // follow. Passing the value rather than letting the page derive it from outerWidth/innerWidth
  // avoids inheriting the window's integer DIP rounding.
  onScale: (fn) => {
    const h = (_e, scaleFactor) => fn(scaleFactor);
    ipcRenderer.on('widget:scale', h);
    return () => ipcRenderer.removeListener('widget:scale', h);
  },

  // The main process dropped the desktop stream and wants it back (sent on unlock, because a
  // helper started while the session was locked captured the secure desktop and is stuck). The
  // renderer re-runs its own start path so the region/scale handshake happens exactly as it does
  // on a cold start -- restarting from main would leave the renderer mapping a stale rectangle.
  onRestartStream: (fn) => {
    const h = () => fn();
    ipcRenderer.on('glass:restartStream', h);
    return () => ipcRenderer.removeListener('glass:restartStream', h);
  },

  // Send a line to run.log. The renderer's own log() writes only to the DOM box, and run.log
  // belongs to the main process -- without this channel a connection failure in the renderer
  // left no trace in the file at all. Fire-and-forget: a dropped log line must never
  // surface as an unhandled rejection in the panel.
  log: (text) => {
    ipcRenderer.invoke('log:line', text).catch(() => {});
  },
});
