using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Drawing;
using System.Drawing.Imaging;
using System.IO;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;
using Microsoft.Win32;

namespace DesktopStreamer {
  // Desktop capture and panel crop run independently. The capture worker owns
  // both native DIBs; the consumer sees only a fully published front buffer.
  sealed class WindowComposite : IDisposable {
    [StructLayout(LayoutKind.Sequential)]
    struct Rect { public int Left, Top, Right, Bottom; }
    [DllImport("user32.dll")] static extern IntPtr GetTopWindow(IntPtr h);
    [DllImport("user32.dll")] static extern IntPtr GetShellWindow();
    [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] static extern short GetAsyncKeyState(int key);
    [StructLayout(LayoutKind.Sequential)]
    struct GuiThreadInfo {
      public uint Size, Flags;
      public IntPtr Active, Focus, Capture, MenuOwner, MoveSize, Caret;
      public Rect CaretRect;
    }
    [DllImport("user32.dll")] static extern bool GetGUIThreadInfo(uint id, ref GuiThreadInfo info);
    [DllImport("user32.dll")] static extern IntPtr GetWindow(IntPtr h, uint cmd);
    [DllImport("user32.dll")] static extern bool PrintWindow(IntPtr h, IntPtr dc, uint flags);
    [StructLayout(LayoutKind.Sequential)]
    struct BitmapInfo {
      public uint Size; public int Width, Height; public ushort Planes, Bits;
      public uint Compression, ImageSize; public int XPels, YPels; public uint Used, Important;
    }
    [DllImport("gdi32.dll")] static extern IntPtr CreateCompatibleDC(IntPtr dc);
    [DllImport("gdi32.dll")] static extern IntPtr CreateDIBSection(IntPtr dc, ref BitmapInfo info, uint usage, out IntPtr pixels, IntPtr section, uint offset);
    [DllImport("gdi32.dll")] static extern IntPtr SelectObject(IntPtr dc, IntPtr obj);
    [DllImport("gdi32.dll")] static extern bool DeleteObject(IntPtr obj);
    [DllImport("gdi32.dll")] static extern bool DeleteDC(IntPtr dc);
    [DllImport("gdi32.dll")] static extern bool GdiFlush();
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
    [DllImport("user32.dll")] static extern bool IsWindow(IntPtr h);
    [DllImport("user32.dll")] static extern bool IsIconic(IntPtr h);
    [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr h, out Rect r);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr h, StringBuilder s, int size);
    [DllImport("user32.dll")] static extern bool GetWindowDisplayAffinity(IntPtr h, out uint affinity);
    [DllImport("dwmapi.dll")] static extern int DwmGetWindowAttribute(IntPtr h, uint attr, out Rect value, int size);
    [DllImport("dwmapi.dll")] static extern int DwmGetWindowAttribute(IntPtr h, uint attr, out int value, int size);
    [DllImport("user32.dll")] static extern uint GetSysColor(int index);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern bool SystemParametersInfo(uint action, uint param, StringBuilder value, uint flags);

    sealed class ShellBuffer : IDisposable {
      IntPtr dc, dib, original;
      public IntPtr Pixels { get; private set; }
      public int Width { get; }
      public int Height { get; }
      public Bitmap View { get; private set; }
      public ShellBuffer(int w, int h) {
        Width = w; Height = h;
        try {
          dc = CreateCompatibleDC(IntPtr.Zero);
          if (dc == IntPtr.Zero) throw new InvalidOperationException("Desktop memory DC failed.");
          var info = new BitmapInfo { Size = (uint)Marshal.SizeOf<BitmapInfo>(), Width = w, Height = -h, Planes = 1, Bits = 32 };
          dib = CreateDIBSection(dc, ref info, 0, out var pixels, IntPtr.Zero, 0);
          if (dib == IntPtr.Zero || pixels == IntPtr.Zero) throw new InvalidOperationException("Desktop bitmap allocation failed.");
          Pixels = pixels;
          original = SelectObject(dc, dib);
          if (original == IntPtr.Zero || original == new IntPtr(-1)) throw new InvalidOperationException("Desktop bitmap selection failed.");
          View = new Bitmap(w, h, checked(w * 4), PixelFormat.Format32bppRgb, Pixels);
        } catch { Dispose(); throw; }
      }
      public bool Capture(IntPtr hwnd) {
        bool ok = PrintWindow(hwnd, dc, 2);
        GdiFlush();
        return ok;
      }
      public void Dispose() {
        View?.Dispose(); View = null;
        if (dc != IntPtr.Zero && original != IntPtr.Zero && original != new IntPtr(-1)) SelectObject(dc, original);
        if (dib != IntPtr.Zero) DeleteObject(dib);
        if (dc != IntPtr.Zero) DeleteDC(dc);
        dc = dib = original = Pixels = IntPtr.Zero;
      }
    }

    sealed class ShellWorker : IDisposable {
      readonly object sync = new();
      readonly AutoResetEvent wake = new(false);
      readonly AutoResetEvent published = new(false);
      readonly Thread thread;
      readonly Stopwatch timer = Stopwatch.StartNew();
      IntPtr target;
      Rectangle targetBounds, frontBounds;
      int rate = 45;
      bool paused = true, stop;
      public volatile bool Failed;
      ShellBuffer front, back;
      long sequence, sourceStart, sourceReady;
      int attempts, successful;
      long lastReport;
      public ShellWorker() {
        thread = new Thread(Run) { IsBackground = true, Name = "Desktop source capture" };
        thread.Start();
      }
      public void Request(IntPtr hwnd, Rectangle bounds, int fps, bool pause) {
        lock (sync) {
          if (stop) return;
          fps = Math.Clamp(fps, 1, 90);
          if (target == hwnd && targetBounds == bounds && rate == fps && paused == pause) return;
          target = hwnd;
          targetBounds = bounds;
          rate = fps;
          paused = pause;
          wake.Set();
        }
      }
      void Run() {
        double next = 0;
        IntPtr previousTarget = IntPtr.Zero;
        Rectangle previousBounds = Rectangle.Empty;
        int previousRate = 0;
        bool wasPaused = true;
        try {
          while (true) {
            IntPtr hwnd;
            Rectangle bounds;
            bool park;
            int fps;
            lock (sync) {
              if (stop) return;
              hwnd = target; bounds = targetBounds; park = paused; fps = rate;
            }
            if (park || hwnd == IntPtr.Zero || bounds.Width <= 0 || bounds.Height <= 0) {
              wasPaused = true;
              wake.WaitOne();
              continue;
            }
            if (wasPaused || hwnd != previousTarget || bounds != previousBounds || fps != previousRate) {
              next = timer.Elapsed.TotalMilliseconds;
              previousTarget = hwnd; previousBounds = bounds; wasPaused = false;
              previousRate = fps;
            }
            double now = timer.Elapsed.TotalMilliseconds;
            if (now < next) {
              wake.WaitOne(Math.Max(1, (int)Math.Ceiling(next - now)));
              continue;
            }
            if (back == null || back.Width != bounds.Width || back.Height != bounds.Height) {
              back?.Dispose();
              back = new ShellBuffer(bounds.Width, bounds.Height);
            }
            long start = WallUs();
            bool ok = back.Capture(hwnd);
            long ready = WallUs();
            attempts++;
            lock (sync) {
              if (stop) return;
              // Discard a capture that completed after a pause or target change.
              if (ok && !paused && target == hwnd && targetBounds == bounds) {
                (front, back) = (back, front);
                frontBounds = bounds;
                sourceStart = start; sourceReady = ready;
                sequence++;
                successful++;
                published.Set();
              }
            }
            next = Math.Max(now + 1000.0 / fps, timer.Elapsed.TotalMilliseconds);
            if (!ok) next = timer.Elapsed.TotalMilliseconds + 500;
            if (timer.ElapsedMilliseconds - lastReport >= 1000) {
              if (Environment.GetEnvironmentVariable("MOUSE_PROFILE") == "1")
                Console.Error.WriteLine($"SOURCE samples={attempts} published={successful} elapsed={timer.ElapsedMilliseconds-lastReport}ms");
              attempts = successful = 0;
              lastReport = timer.ElapsedMilliseconds;
            }
          }
        } catch (Exception error) {
          Failed = true;
          Console.Error.WriteLine("Desktop source error: " + error.Message);
        } finally {
          lock (sync) {
            front?.Dispose(); back?.Dispose();
            front = back = null;
            stop = true;
          }
          wake.Dispose();
        }
      }
      // Read/copy the snapshot under the publication lock. PrintWindow never
      // holds this lock, so an application move is not blocked by capture.
      public bool Read(Rectangle area, Action<ShellBuffer, Rectangle, long, long, long> read) {
        lock (sync) {
          if (front == null) return false;
          if (!frontBounds.IntersectsWith(area)) return targetBounds.Contains(area) && !paused;
          read(front, frontBounds, sequence, sourceStart, sourceReady);
          return true;
        }
      }
      public bool WaitForFrame(int milliseconds) => published.WaitOne(milliseconds);
      public void WakeOutput() {
        lock (sync) {
          if (!stop) published.Set();
        }
      }
      public void Dispose() {
        lock (sync) {
          if (!stop) { stop = true; wake.Set(); }
        }
        // PrintWindow can be inside DWM during shutdown; the worker owns and
        // disposes its buffers itself, even if this bounded join times out.
        thread.Join(40);
        published.Dispose();
      }
    }

    static long WallUs() => (DateTime.UtcNow.Ticks - DateTime.UnixEpoch.Ticks) / 10;
    readonly IntPtr panel;
    readonly uint panelPid;
    readonly Rectangle monitor;
    readonly Stopwatch clock = Stopwatch.StartNew();
    readonly ShellWorker worker;
    Bitmap wallpaper, outputFrame;
    string wallpaperKey;
    long nextWallpaperCheck, nextDesktopCheck;
    long nextMoveCheck, externalMoveUntil;
    IntPtr lastForeground, shellHandle;
    Rectangle lastForegroundBounds, shellBounds, lastRegion;
    bool externalMoving, shellPaused, disposed, announced;
    long lastSequence = -1;
    public long LastSourceStartUs { get; private set; }
    public long LastSourceReadyUs { get; private set; }
    public int Width => monitor.Width;
    public int Height => monitor.Height;
    public bool IsClosed => disposed || worker.Failed || !IsWindow(panel);
    public bool WaitForFrame(int milliseconds) => worker.WaitForFrame(milliseconds);
    public void WakeOutput() => worker.WakeOutput();

    public WindowComposite(IntPtr panel, Rectangle monitor) {
      if (panel == IntPtr.Zero || !IsWindow(panel)) throw new ArgumentException("A live panel window is required.");
      this.panel = panel; this.monitor = monitor;
      GetWindowThreadProcessId(panel, out panelPid);
      worker = new ShellWorker();
    }

    static Rectangle ToRectangle(Rect r) => Rectangle.FromLTRB(r.Left, r.Top, r.Right, r.Bottom);
    static string WindowClass(IntPtr h) {
      var text = new StringBuilder(128);
      GetClassName(h, text, text.Capacity);
      return text.ToString();
    }
    bool TryDesktop(IntPtr h, Rectangle area, out Rectangle bounds) {
      bounds = Rectangle.Empty;
      if (h == IntPtr.Zero || !IsWindowVisible(h) || GetWindow(h,5) == IntPtr.Zero ||
          (GetWindowDisplayAffinity(h,out uint affinity) && affinity != 0) || !GetWindowRect(h,out Rect raw)) return false;
      bounds = ToRectangle(raw);
      return bounds.Width > 0 && bounds.Height > 0 && bounds.IntersectsWith(area);
    }
    void FindDesktop(Rectangle area) {
      long now = clock.ElapsedMilliseconds;
      if (now < nextDesktopCheck && shellHandle != IntPtr.Zero && shellBounds.IntersectsWith(area)) return;
      nextDesktopCheck = now + 500;
      var h = GetShellWindow();
      if (TryDesktop(h,area,out var bounds)) { shellHandle = h; shellBounds = bounds; return; }
      // Fallback only to a desktop shell window; no application surfaces.
      var visited = new HashSet<IntPtr>();
      for (h = GetTopWindow(IntPtr.Zero); h != IntPtr.Zero && visited.Count < 1024 && visited.Add(h); h = GetWindow(h,2)) {
        var cls = WindowClass(h);
        if ((cls == "Progman" || cls == "WorkerW") && TryDesktop(h,area,out bounds)) {
          shellHandle = h; shellBounds = bounds; return;
        }
      }
      shellHandle = IntPtr.Zero;
      shellBounds = Rectangle.Empty;
    }

    bool RefreshWallpaper() {
      if (wallpaper != null && clock.ElapsedMilliseconds < nextWallpaperCheck) return false;
      nextWallpaperCheck = clock.ElapsedMilliseconds + 5000;
      var path = new StringBuilder(32768);
      SystemParametersInfo(0x73, (uint)path.Capacity, path, 0);
      string file = path.ToString();
      if (!File.Exists(file)) file = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "Microsoft", "Windows", "Themes", "TranscodedWallpaper");
      uint color = GetSysColor(1);
      using var keyHandle = Registry.CurrentUser.OpenSubKey(@"Control Panel\Desktop");
      string style = keyHandle?.GetValue("WallpaperStyle")?.ToString() ?? "10";
      string key = file + "|" + (File.Exists(file) ? File.GetLastWriteTimeUtc(file).Ticks : 0) + "|" + color + "|" + style;
      if (wallpaper != null && key == wallpaperKey) return false;
      var bg = new Bitmap(Width, Height, PixelFormat.Format32bppArgb);
      using (var g = Graphics.FromImage(bg)) {
        g.Clear(Color.FromArgb((int)(color & 255), (int)((color >> 8) & 255), (int)((color >> 16) & 255)));
        try {
          if (File.Exists(file)) {
            using var img = Image.FromFile(file);
            double scale = style == "6" ? Math.Min((double)Width / img.Width, (double)Height / img.Height)
              : Math.Max((double)Width / img.Width, (double)Height / img.Height);
            int w = style == "2" ? Width : style == "0" ? img.Width : (int)Math.Round(img.Width * scale);
            int h = style == "2" ? Height : style == "0" ? img.Height : (int)Math.Round(img.Height * scale);
            g.DrawImage(img, (Width - w) / 2, (Height - h) / 2, w, h);
          }
        } catch { /* solid desktop color is safe if the file is unavailable */ }
      }
      wallpaper?.Dispose();
      wallpaper = bg;
      wallpaperKey = key;
      return true;
    }

    // Native move/resize is reported by the foreground thread. Some custom
    // title bars do not enter that loop, so also observe changes to the
    // foreground window rectangle while the left button is held. This reads
    // metadata only; it does not capture the application window.
    bool IsOtherWindowMoving() {
      long now = clock.ElapsedMilliseconds;
      if (now < nextMoveCheck) return externalMoving;
      nextMoveCheck = now + 20;
      var fg = GetForegroundWindow();
      GetWindowThreadProcessId(fg, out uint foregroundPid);
      if (fg == IntPtr.Zero || foregroundPid == panelPid || fg == GetShellWindow()) {
        externalMoveUntil = 0;
        lastForeground = IntPtr.Zero;
        return externalMoving = false;
      }
      var info = new GuiThreadInfo { Size = (uint)Marshal.SizeOf<GuiThreadInfo>() };
      bool nativeMove = GetGUIThreadInfo(0, ref info) && (info.Flags & 2) != 0 && info.MoveSize != panel;
      bool mouseDown = (GetAsyncKeyState(1) & 0x8000) != 0;
      if (GetWindowRect(fg, out Rect rect)) {
        var bounds = ToRectangle(rect);
        if (mouseDown && fg == lastForeground && bounds != lastForegroundBounds) externalMoveUntil = now + 150;
        else if (!mouseDown || fg != lastForeground) externalMoveUntil = 0;
        lastForeground = fg;
        lastForegroundBounds = bounds;
      } else if (!mouseDown) externalMoveUntil = 0;
      return externalMoving = nativeMove || (mouseDown && now < externalMoveUntil);
    }

    Bitmap GetOutput(Rectangle region, out bool resized) {
      resized = outputFrame == null || outputFrame.Width != region.Width || outputFrame.Height != region.Height;
      if (resized) {
        outputFrame?.Dispose();
        outputFrame = new Bitmap(region.Width, region.Height, PixelFormat.Format32bppRgb);
      }
      return outputFrame;
    }

    unsafe bool CopyDesktopCrop(ShellBuffer source, Rectangle bounds, Rectangle area, Bitmap frame, bool force) {
      int x = area.X - bounds.X, y = area.Y - bounds.Y;
      var data = frame.LockBits(new Rectangle(0,0,frame.Width,frame.Height), ImageLockMode.ReadWrite, PixelFormat.Format32bppRgb);
      bool changed = force;
      try {
        for (int row = 0; row < frame.Height; row++) {
          var src = new ReadOnlySpan<uint>((byte*)source.Pixels + ((long)(y+row)*source.Width+x)*4,frame.Width);
          var dst = new Span<uint>((byte*)data.Scan0+(long)row*data.Stride,frame.Width);
          if (force) { src.CopyTo(dst); continue; }
          if (src.SequenceEqual(dst)) continue;
          for (int col = 0; col < src.Length; col++) {
            if ((src[col]&0x00ffffffu)==(dst[col]&0x00ffffffu)) continue;
            dst[col]=src[col]; changed=true;
          }
        }
      } finally { frame.UnlockBits(data); }
      return changed;
    }

    Rectangle captureExtent;
    Rectangle captureShell;

    Rectangle CaptureExtent(Rectangle area, int fps) {
      // PrintWindow always starts at the shell origin. Keep a guard band
      // and grow in blocks so dragging does not allocate on every move.
      if (!shellBounds.Contains(area)) return shellBounds;
      int Extent(int edge, int limit) => Math.Min(limit, ((edge + 255 + 256) / 256) * 256);
      int width = Extent(area.Right - shellBounds.X, shellBounds.Width);
      int height = Extent(area.Bottom - shellBounds.Y, shellBounds.Height);
      if (fps > 30 && captureShell == shellBounds) {
        width = Math.Max(width, captureExtent.Width);
        height = Math.Max(height, captureExtent.Height);
      }
      captureShell = shellBounds;
      captureExtent = new Rectangle(shellBounds.X, shellBounds.Y, width, height);
      return captureExtent;
    }

    // Returns a borrowed output bitmap; the capture worker is never blocked
    // by raw encoding, pipes, or rendering (only the brief crop copy).
    public Bitmap Render(Rectangle region, int fps) {
      var area = new Rectangle(monitor.X+region.X,monitor.Y+region.Y,region.Width,region.Height);
      FindDesktop(area);
      bool pause = IsOtherWindowMoving();
      if (pause != shellPaused) {
        shellPaused = pause;
        Console.Error.WriteLine(pause ? "COMPOSITE desktop paused: external window move" : "COMPOSITE desktop resumed");
      }
      var extent = CaptureExtent(area, fps);
      worker.Request(shellHandle,extent,fps,pause);
      Bitmap result = null;
      bool frontCoversArea = false;
      bool available = worker.Read(area,(source,bounds,sequence,start,ready)=>{
        frontCoversArea = bounds.Contains(area);
        // A previous, smaller buffer must never be stretched over a new region.
        if (!frontCoversArea && shellBounds.Contains(area)) return;
        if (region == lastRegion && sequence == lastSequence) return;
        var frame = GetOutput(region,out bool resized);
        bool changed;
        if (frontCoversArea) {
          changed = CopyDesktopCrop(source,bounds,area,frame,resized || region != lastRegion || lastSequence < 0);
        } else {
          RefreshWallpaper();
          using var g = Graphics.FromImage(frame);
          g.DrawImage(wallpaper,new Rectangle(0,0,frame.Width,frame.Height),region,GraphicsUnit.Pixel);
          var clip = Rectangle.Intersect(area,bounds);
          g.DrawImage(source.View,new Rectangle(clip.X-area.X,clip.Y-area.Y,clip.Width,clip.Height),
            new Rectangle(clip.X-bounds.X,clip.Y-bounds.Y,clip.Width,clip.Height),GraphicsUnit.Pixel);
          changed = true;
        }
        lastRegion = region; lastSequence = sequence;
        if (changed) {
          LastSourceStartUs = start; LastSourceReadyUs = ready;
          result = frame;
        }
        if (!announced) {
          announced = true;
          Console.Error.WriteLine("COMPOSITE layers=0 shell=1 async-double-buffer");
        }
      });
      if (available) {
        // A complete shell frame supersedes the startup wallpaper. Release it
        // outside the worker lock, retaining it only for partial coverage.
        if (wallpaper != null && frontCoversArea) {
          wallpaper.Dispose();
          wallpaper = null;
          wallpaperKey = null;
        }
        return result;
      }
      // First frame before the worker completes, or desktop shell temporarily
      // unavailable. A wallpaper fallback never captures the entire screen.
      bool wallpaperChanged = RefreshWallpaper();
      if (!wallpaperChanged && region == lastRegion && lastSequence < 0) return null;
      result = GetOutput(region,out _);
      using (var g = Graphics.FromImage(result)) g.DrawImage(wallpaper,new Rectangle(0,0,result.Width,result.Height),region,GraphicsUnit.Pixel);
      lastRegion = region; lastSequence = -1;
      LastSourceStartUs = LastSourceReadyUs = WallUs();
      return result;
    }
    public void Dispose() {
      if (disposed) return;
      disposed = true;
      worker.Dispose();
      wallpaper?.Dispose();
      outputFrame?.Dispose();
    }
  }
}
