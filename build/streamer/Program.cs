// Cursor-free Windows Graphics Capture desktop frame streamer.
//
// Same stdout protocol as the GDI helper it replaces, so main.cjs and backdrop.cjs are unchanged:
//   READY <sw>x<sh> -> out <w>x<h> fps=<n> method=<m>
//   FRAME <bytes> <x> <y> <w> <h>\n<jpeg>\n
// stdin: REGION x y w h | FPS n | FREEZE 0|1
// argv:  --bench  measure in-process instead of streaming (see below)
//
// GPU frames are cropped to the panel region before readback and sent only when pixels or geometry change.
using System;
using System.Diagnostics;
using System.Drawing;
using System.Drawing.Imaging;
using System.IO;
using System.Threading;
using Vortice.Direct3D;
using Vortice.Direct3D11;
using Vortice.DXGI;

namespace DesktopStreamer {
  static class Program {
    static volatile bool running = true;
    static volatile bool frozen = false;
    const int MaxFps = 200;
    static volatile int fps = 45;
    sealed record CaptureRegion(int X, int Y, int Width, int Height);
    static volatile CaptureRegion requestedRegion;

    // FULLSCREEN WATCHDOG STATE.
    //
    // freezeDetection  the FEATURE switch (main sends FREEZE 1 at boot when the setting is on)
    // frozen           the live state: true while a fullscreen app owns the screen
    static volatile bool freezeDetection = true;

    [System.Runtime.InteropServices.DllImport("user32.dll")]
    static extern bool SetProcessDPIAware();
    [System.Runtime.InteropServices.DllImport("user32.dll")]
    static extern bool SetProcessDpiAwarenessContext(IntPtr context);

    [System.Runtime.InteropServices.DllImport("user32.dll")]
    static extern IntPtr GetForegroundWindow();
    [System.Runtime.InteropServices.DllImport("user32.dll")]
    static extern IntPtr GetShellWindow();
    [System.Runtime.InteropServices.DllImport("user32.dll")]
    static extern IntPtr GetDesktopWindow();
    [System.Runtime.InteropServices.DllImport("user32.dll")]
    static extern bool GetWindowRect(IntPtr h, out RECT r);
    [System.Runtime.InteropServices.DllImport("dwmapi.dll")]
    static extern int DwmGetWindowAttribute(IntPtr h, uint attribute, out RECT r, uint size);
    [System.Runtime.InteropServices.DllImport("user32.dll")]
    static extern IntPtr MonitorFromWindow(IntPtr h, uint flags);
    [System.Runtime.InteropServices.DllImport("user32.dll")]
    static extern IntPtr MonitorFromPoint(POINT point, uint flags);
    [System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
    struct POINT { public int X, Y; }
    [System.Runtime.InteropServices.DllImport("user32.dll", EntryPoint = "GetMonitorInfoW")]
    static extern bool GetMonitorInfo(IntPtr mon, ref MONITORINFO mi);

    [System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
    struct RECT { public int Left, Top, Right, Bottom; }
    [System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
    struct MONITORINFO { public int cbSize; public RECT rcMonitor, rcWork; public uint dwFlags; }

    /// True when the foreground window exactly covers its monitor -- the standard heuristic for
    /// "a fullscreen app owns the screen": true exclusive fullscreen reports its window rect as
    /// the monitor rect, and so do borderless-fullscreen games. The shell and the desktop do not
    /// (GetShellWindow guard), and normal maximised windows sit inside the WORK area, not the
    /// monitor bounds, so a maximised browser does not trip it.
    static bool IsFullScreenAppRunning(IntPtr captureMonitor) {
      try {
        IntPtr fg = GetForegroundWindow();
        if (fg == IntPtr.Zero || fg == GetShellWindow() || fg == GetDesktopWindow()) return false;
        // Visible bounds exclude the invisible resize border of maximized windows.
        if (DwmGetWindowAttribute(fg, 9, out RECT r, (uint)System.Runtime.InteropServices.Marshal.SizeOf<RECT>()) != 0 &&
            !GetWindowRect(fg, out r)) return false;
        IntPtr mon = MonitorFromWindow(fg, 2);          // MONITOR_DEFAULTTONEAREST
        if (mon == IntPtr.Zero || mon != captureMonitor) return false;
        MONITORINFO mi = new MONITORINFO();
        mi.cbSize = System.Runtime.InteropServices.Marshal.SizeOf(typeof(MONITORINFO));
        if (!GetMonitorInfo(mon, ref mi)) return false;
        return r.Left <= mi.rcMonitor.Left && r.Top <= mi.rcMonitor.Top &&
               r.Right >= mi.rcMonitor.Right && r.Bottom >= mi.rcMonitor.Bottom;
      } catch { return false; }
    }

    // RAISE THE TIMER RESOLUTION FOR THE LIFE OF THIS PROCESS.
    //
    // The pacing loop sleeps for the bulk of each frame interval and spins only the last ~2ms.
    // That only works if Thread.Sleep(n) actually sleeps about n: Windows' default timer
    // granularity is 15.6ms, so Thread.Sleep(6) naps for 15.6ms and overshoots a 16.7ms frame
    // -- measured as the stream dropping from 51fps to 40fps when the pacing was first changed.
    // timeBeginPeriod(1) brings the granularity down to 1ms, which makes the coarse nap accurate
    // AND keeps the spin window small. Paired with timeEndPeriod at exit; both are process-wide
    // and harmless if the process dies (the OS reclaims them).
    [System.Runtime.InteropServices.DllImport("winmm.dll", EntryPoint = "timeBeginPeriod")]
    static extern uint TimeBeginPeriod(uint ms);
    [System.Runtime.InteropServices.DllImport("winmm.dll", EntryPoint = "timeEndPeriod")]
    static extern uint TimeEndPeriod(uint ms);

    static int Main(string[] args) {
      try { return Run(args); }
      catch (Exception error) {
        Console.Error.WriteLine("Desktop capture unavailable: " + error.Message);
        return 3;
      }
    }

    static int Run(string[] args) {
      try { if (!SetProcessDpiAwarenessContext(new IntPtr(-4))) SetProcessDPIAware(); }
      catch { try { SetProcessDPIAware(); } catch { } }
      // 1ms timer granularity, so the pacing loop's Thread.Sleep(n) naps for about n instead of
      // rounding up to the 15.6ms default. Released in the finally at the bottom of Main.
      bool timerRaised = false;
      try { timerRaised = TimeBeginPeriod(1) == 0; } catch { }

      // --bench runs the loop for a few seconds and prints its own numbers.
      //
      // Measuring through a parent pipe is unreliable: if the parent does not drain stdout the child
      // blocks on write and looks like it stopped after one frame, which is exactly what every earlier
      // measurement showed.
      bool bench = Array.IndexOf(args, "--bench") >= 0;
      // JPEG is retained only for comparative diagnostics. The normal stream
      // is uncompressed, bottom-up RGBA, directly uploadable to WebGL.
      bool raw = Array.IndexOf(args, "--jpeg-probe") < 0;
      if (!bench) {
        // Interactive windows and recording should win scheduling contention.
        try { using var self = Process.GetCurrentProcess(); self.PriorityClass = ProcessPriorityClass.BelowNormal; }
        catch { }
      }

      // argv is <outW> <outH> <fps> <quality> [<x> <y> <w> <h>], the same order the GDI helper took.
      //
      // These were being ignored: the fields kept their defaults, so the streamer always ran at
      // 25 fps over the whole desktop regardless of what the app asked for. The region was still
      // applied later over stdin, which is why it worked at all -- but the frame rate never did.
      if (args.Length > 2 && int.TryParse(args[2], out var argFps) && argFps >= 1 && argFps <= MaxFps) {
        fps = argFps;
      }
      int seedX = 0, seedY = 0, seedW = 0, seedH = 0;
      if (args.Length >= 8) {
        int.TryParse(args[4], out seedX);
        int.TryParse(args[5], out seedY);
        int.TryParse(args[6], out seedW);
        int.TryParse(args[7], out seedH);
      }

      IntPtr targetMonitor = IntPtr.Zero;
      if (args.Length >= 10 && int.TryParse(args[8], out int mx) && int.TryParse(args[9], out int my))
        targetMonitor = MonitorFromPoint(new POINT { X = mx, Y = my }, 2);
      if (targetMonitor == IntPtr.Zero) targetMonitor = MonitorFromPoint(new POINT { X = 0, Y = 0 }, 1);
      if (args.Length >= 11) freezeDetection = args[10] == "1";
      var monitorInfo = new MONITORINFO { cbSize = System.Runtime.InteropServices.Marshal.SizeOf<MONITORINFO>() };
      if (!GetMonitorInfo(targetMonitor, ref monitorInfo)) { Console.Error.WriteLine("no display output"); return 2; }
      var coordinates = monitorInfo.rcMonitor;
      var monitorBounds = Rectangle.FromLTRB(coordinates.Left, coordinates.Top, coordinates.Right, coordinates.Bottom);
      IntPtr panel = args.Length >= 12 && long.TryParse(args[11], out long hwnd) ? new IntPtr(hwnd) : IntPtr.Zero;
      if (!bench && panel == IntPtr.Zero) { Console.Error.WriteLine("Missing panel handle"); return 2; }
      frozen = !bench && freezeDetection && IsFullScreenAppRunning(targetMonitor);
      // Normal operation is strictly desktop-only. No Direct3D device,
      // monitor capture, or individual application-window sessions.
      var capture = bench || frozen ? null : new WindowComposite(panel, monitorBounds);
      int sw = monitorBounds.Width;
      int sh = monitorBounds.Height;
      int x = Math.Clamp(seedX, 0, sw - 1), y = Math.Clamp(seedY, 0, sh - 1);
      requestedRegion = seedW > 0 && seedH > 0
        ? new CaptureRegion(x, y, Math.Min(seedW, sw - x), Math.Min(seedH, sh - y))
        : new CaptureRegion(0, 0, sw, sh);

      // The normal RGBA stream needs no JPEG codec or encoding buffer.
      bool needsJpeg = bench || !raw;
      var codec = needsJpeg ? Array.Find(ImageCodecInfo.GetImageEncoders(), c => c.FormatID == ImageFormat.Jpeg.Guid) : null;
      using var ep = needsJpeg ? new EncoderParameters(1) : null;
      if (needsJpeg) ep.Param[0] = new EncoderParameter(Encoder.Quality, 95L);
      using var ms = needsJpeg ? new MemoryStream(1 << 20) : null;
      var stdout = Console.OpenStandardOutput();

      ID3D11Texture2D staging = null;
      int stageW = 0, stageH = 0;
      Bitmap bmp = null;
      int allocW = 0, allocH = 0;

      if (bench) {
        FeatureLevel[] levels = { FeatureLevel.Level_11_0 };
        D3D11.D3D11CreateDevice(IntPtr.Zero, DriverType.Hardware,
          DeviceCreationFlags.BgraSupport, levels, out var device, out var ctx).CheckError();
        using var output = FindOutput(targetMonitor);
        if (output == null) return 2;
        // Time the three stages separately at the panel's real region size.
        using var dup = output.DuplicateOutput(device);
        RunBench(dup, device, ctx, ref staging, ref stageW, ref stageH, ref bmp, ref allocW, ref allocH,
          codec, ep, ms, sw, sh);
        return 0;
      }

      Console.Error.WriteLine($"READY {sw}x{sh} -> out {sw}x{sh} fps={fps} method=DESKTOP mode=DESKTOP_ONLY format={(raw ? "RGBA" : "JPEG")}");
      if (frozen) Console.Error.WriteLine("STATE FROZEN fullscreen");
      Console.Error.Flush();

      var stdin = new Thread(() => {
        string line;
        while ((line = Console.In.ReadLine()) != null) {
          var p = line.Split(new[] { ' ' }, StringSplitOptions.RemoveEmptyEntries);
          if (p.Length == 2 && p[0] == "FPS") {
            if (int.TryParse(p[1], out var nf) && nf >= 1 && nf <= MaxFps) {
              fps = nf;
              capture?.WakeOutput();
              Console.Error.WriteLine("FPS -> " + nf);
              Console.Error.Flush();
            }
          } else if (p.Length == 2 && p[0] == "FREEZE") {
            // FREEZE 1: main turned the 全屏游戏时冻结 setting ON -- arm the watchdog.
            // The capture loop owns the state transition and emits its notification.
            freezeDetection = p[1] == "1";
          } else if (p.Length == 5 && p[0] == "REGION") {
            if (int.TryParse(p[1], out var nx) && int.TryParse(p[2], out var ny) &&
                int.TryParse(p[3], out var nw) && int.TryParse(p[4], out var nh) && nw > 0 && nh > 0) {
              if (nx < 0) { nw += nx; nx = 0; }
              if (ny < 0) { nh += ny; ny = 0; }
              if (nx + nw > sw) nw = sw - nx;
              if (ny + nh > sh) nh = sh - ny;
              if (nw > 0 && nh > 0) {
                requestedRegion = new CaptureRegion(nx, ny, nw, nh);
              }
            }
          }
        }
        running = false;
      });
      stdin.IsBackground = true;
      stdin.Start();

      var clock = Stopwatch.StartNew();
      double nextSample = 0;
      int previousRate = 0;
      long lastFsCheck = -100;
      byte[] rawBuffer = null;
      try {
        while (running) {
          if ((!freezeDetection && frozen) || clock.ElapsedMilliseconds - lastFsCheck >= 50) {
            lastFsCheck = clock.ElapsedMilliseconds;
            bool fullscreen = freezeDetection && IsFullScreenAppRunning(targetMonitor);
            if (fullscreen != frozen) {
              frozen = fullscreen;
              if (frozen) {
                capture?.Dispose();
                capture = null;
              }
              Console.Error.WriteLine(frozen ? "STATE FROZEN fullscreen" : "STATE ACTIVE");
              Console.Error.Flush();
              if (!frozen) {
                // Restart through the parent, which measures the new resolution.
                return 0;
              }
            }
          }
          if (frozen) { Thread.Sleep(20); continue; }
          if (capture == null || capture.IsClosed) return 4;

          int rate = fps;
          double now = clock.Elapsed.TotalMilliseconds;
          if (rate != previousRate) { previousRate = rate; nextSample = now; }
          if (now < nextSample) {
            // A completed desktop snapshot can wake this loop immediately.
            // The periodic timeout remains for region changes during a drag.
            if (!capture.WaitForFrame(Math.Clamp((int)Math.Floor(nextSample - now), 1, 20))) continue;
            if (rate != fps) continue;
            now = clock.Elapsed.TotalMilliseconds;
          }
          double period = 1000.0 / rate;
          nextSample = now + period;

          var region = requestedRegion;
          int cw = region.Width, ch = region.Height;
          long stamp = WallUs();
          var composite = capture.Render(new Rectangle(region.X, region.Y, cw, ch), rate);
          if (composite == null) continue;
          long captured = WallUs();
          byte[] payload;
          int length;
          if (raw) {
            length = checked(cw * ch * 4);
            if (rawBuffer == null || rawBuffer.Length != length) rawBuffer = new byte[length];
            PackRgba(composite, rawBuffer);
            payload = rawBuffer;
          } else {
            ms.SetLength(0);
            composite.Save(ms, codec, ep);
            payload = ms.GetBuffer();
            length = (int)ms.Length;
          }
          long packed = WallUs();
          var header = System.Text.Encoding.ASCII.GetBytes(
            $"FRAME {length} {region.X} {region.Y} {cw} {ch} {capture.LastSourceStartUs} {capture.LastSourceReadyUs} {stamp} {captured} {packed}\n");
          stdout.Write(header);
          stdout.Write(payload, 0, length);
          stdout.WriteByte((byte)'\n');
        }
        return running ? 4 : 0;
      } catch (Exception error) {
        Console.Error.WriteLine("Desktop frame error: " + error.Message);
        return 4;
      } finally {
        capture?.Dispose();
        staging?.Dispose();
        bmp?.Dispose();
        if (timerRaised) TimeEndPeriod(1);
      }
    }

    static long WallUs() => (DateTime.UtcNow.Ticks - DateTime.UnixEpoch.Ticks) / 10;

    // The desktop bitmap is BGRX, top-down. Flip the rows during the same
    // pass that swaps B/R; typed WebGL uploads do not perform Y-flipping.
    static unsafe void PackRgba(Bitmap source, byte[] bytes) {
      int w = source.Width, h = source.Height;
      var data = source.LockBits(new Rectangle(0, 0, w, h), ImageLockMode.ReadOnly, PixelFormat.Format32bppRgb);
      try {
        fixed (byte* output = bytes) {
          for (int y = 0; y < h; y++) {
            var src = (uint*)((byte*)data.Scan0 + (long)y * data.Stride);
            var dst = (uint*)(output + (long)(h - 1 - y) * w * 4);
            for (int x = 0; x < w; x++) {
              uint v = src[x];
              dst[x] = 0xff000000u | ((v & 0xffu) << 16) | (v & 0xff00u) | ((v >> 16) & 0xffu);
            }
          }
        }
      } finally { source.UnlockBits(data); }
    }

    /** Select the output for the requested monitor. */
    static IDXGIOutput1 FindOutput(IntPtr monitor) {
      try {
        using var factory = DXGI.CreateDXGIFactory1<IDXGIFactory1>();
        for (uint a = 0; a < 8; a++) {
          if (factory.EnumAdapters1(a, out var ad).Failure) break;
          using (ad) {
            for (uint i = 0; ad.EnumOutputs(i, out var candidate).Success; i++) {
              using (candidate) {
                if (monitor == IntPtr.Zero || candidate.Description.Monitor == monitor)
                  return candidate.QueryInterface<IDXGIOutput1>();
              }
            }
          }
        }
      } catch { }
      return null;
    }

    /// Measure the three stages at the panel's real region size, without a pipe in the way.
    static void RunBench(IDXGIOutputDuplication dup, ID3D11Device device, ID3D11DeviceContext ctx,
        ref ID3D11Texture2D staging, ref int stageW, ref int stageH,
        ref Bitmap bmp, ref int allocW, ref int allocH,
        ImageCodecInfo codec, EncoderParameters ep, MemoryStream ms, int sw, int sh) {
      int cw = 392, ch = 688, cx = 1000, cy = 300;
      Console.WriteLine($"bench: region {cw}x{ch}");

      var proc = Process.GetCurrentProcess();
      proc.Refresh();
      var cpu0 = proc.TotalProcessorTime;
      var sw2 = Stopwatch.StartNew();
      int frames = 0, timeouts = 0;
      double acqMs = 0, copyMs = 0, mapMs = 0, jpegMs = 0;

      int target = 25;
      var envT = Environment.GetEnvironmentVariable("BENCH_FPS");
      if (!string.IsNullOrEmpty(envT) && int.TryParse(envT, out var tv) && tv > 0) target = tv;
      Console.WriteLine($"bench: target {target} fps");
      while (sw2.Elapsed.TotalSeconds < 5) {
        var t0 = sw2.Elapsed.TotalMilliseconds;
        IDXGIResource res = null;
        var hr = dup.AcquireNextFrame(8, out _, out res);
        acqMs += sw2.Elapsed.TotalMilliseconds - t0;
        if (hr.Failure) { timeouts++; continue; }
        frames++;

        using (res) {
          using var tex = res.QueryInterface<ID3D11Texture2D>();
          if (staging == null || stageW != cw || stageH != ch) {
            staging?.Dispose();
            staging = device.CreateTexture2D(new Texture2DDescription {
              Width = (uint)cw, Height = (uint)ch, MipLevels = 1, ArraySize = 1,
              Format = Format.B8G8R8A8_UNorm, SampleDescription = new SampleDescription(1, 0),
              Usage = ResourceUsage.Staging, BindFlags = BindFlags.None,
              CPUAccessFlags = CpuAccessFlags.Read,
            });
            stageW = cw; stageH = ch;
          }
          var c0 = sw2.Elapsed.TotalMilliseconds;
          ctx.CopySubresourceRegion(staging, 0, 0, 0, 0, tex, 0,
            new Vortice.Mathematics.Box(cx, cy, 0, cx + cw, cy + ch, 1));
          copyMs += sw2.Elapsed.TotalMilliseconds - c0;
        }
        dup.ReleaseFrame();

        ctx.Flush();
        var m0 = sw2.Elapsed.TotalMilliseconds;
        var mapped = ctx.Map(staging, 0, MapMode.Read, Vortice.Direct3D11.MapFlags.None);
        if (bmp == null) { bmp = new Bitmap(cw, ch, PixelFormat.Format32bppArgb); allocW = cw; allocH = ch; }
        var data = bmp.LockBits(new Rectangle(0, 0, cw, ch), ImageLockMode.WriteOnly, PixelFormat.Format32bppArgb);
        unsafe {
          byte* s0 = (byte*)mapped.DataPointer;
          byte* d0 = (byte*)data.Scan0;
          int ss = (int)mapped.RowPitch, ds = data.Stride;
          for (int y = 0; y < ch; y++)
            Buffer.MemoryCopy(s0 + (long)y * ss, d0 + (long)y * ds, ds, (long)cw * 4);
        }
        bmp.UnlockBits(data);
        ctx.Unmap(staging, 0);
        mapMs += sw2.Elapsed.TotalMilliseconds - m0;

        var j0 = sw2.Elapsed.TotalMilliseconds;
        ms.SetLength(0);
        bmp.Save(ms, codec, ep);
        jpegMs += sw2.Elapsed.TotalMilliseconds - j0;

        int periodMs = 1000 / target;
        int spent = (int)(sw2.Elapsed.TotalMilliseconds % periodMs);
        if (spent < periodMs) Thread.Sleep(periodMs - spent);
      }
      sw2.Stop();
      proc.Refresh();
      var cpu = proc.TotalProcessorTime - cpu0;

      Console.WriteLine($"  frames {frames}, timeouts {timeouts}  ({frames / sw2.Elapsed.TotalSeconds:F1} fps)");
      if (frames > 0) {
        Console.WriteLine($"  acquire  {acqMs / (frames + timeouts):F2} ms/call");
        Console.WriteLine($"  copy     {copyMs / frames:F2} ms");
        Console.WriteLine($"  map+row  {mapMs / frames:F2} ms");
        Console.WriteLine($"  jpeg     {jpegMs / frames:F2} ms");
      }
      Console.WriteLine($"  CPU      {cpu.TotalMilliseconds / sw2.Elapsed.TotalMilliseconds * 100:F1}% of one core");
      Console.WriteLine($"  memory   {proc.WorkingSet64 / 1024.0 / 1024.0:F0} MB");
    }
  }
}
