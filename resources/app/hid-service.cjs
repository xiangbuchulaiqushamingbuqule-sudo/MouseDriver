/**
 * The transport + protocol layer, deliberately free of any Electron import so it
 * can be run and tested under plain Node.
 *
 * WHY node-hid AND NOT WEBHID:
 * WebHID would have been the obvious choice -- @openmouse/protocol's drivers take
 * a WebHID HIDDevice directly. It was abandoned after measuring it against the
 * real mouse, for three reasons:
 *   1. Chrome protects some vendor collections, and needs an enterprise policy or
 *      OpenMouse's native Bridge to get around it. node-hid has no such gate.
 *   2. The renderer needs no device permission prompt at all this way.
 *   3. Verified working end to end on a Razer Viper V3 Pro (see verify.cjs).
 *
 * FRAMING, measured on hardware rather than inferred:
 *   * Razer's control packet is 90 bytes (RAZER_PACKET_LENGTH) and the codec
 *     declares report id 0.
 *   * WRITE 91 bytes with the report id leading. Writing the bare 90 bytes is
 *     accepted by the API but never reaches the device -- the readback is then
 *     just your own buffer echoed back forever, which the driver reports as
 *     "the mouse stayed busy".
 *   * READ 91 bytes; byte 0 is the report id and must be stripped, because
 *     decodeRazerResponse insists on exactly 90.
 *   * The control interface is the one at usagePage 0x01 / usage 0x02 on MI_00.
 *     The same usage on MI_01 accepts writes and then rejects reads.
 */
const fs = require('node:fs');
const path = require('node:path');
const { pathToFileURL } = require('node:url');

// The drivers are written for a browser and reach for `window` in their timing
// helpers (e.g. `window.setTimeout`). Node has no window.
if (typeof globalThis.window === 'undefined') globalThis.window = globalThis;

/** pnpm's junction layout breaks node-hid's transitive require; recover from it. */
function loadNodeHid() {
  // The binding is resolved lazily inside HID.devices(), not at require() time,
  // so the probe has to actually touch the native layer to surface the failure.
  const probe = () => {
    const mod = require('node-hid');
    mod.devices();
    return mod;
  };

  try {
    return probe();
  } catch (err) {
    const store = path.join(__dirname, 'node_modules', '.pnpm');
    const dir = fs.existsSync(store)
      ? fs.readdirSync(store).find((n) => n.startsWith('node-hid@'))
      : null;
    if (!dir) throw err;
    process.env.NODE_PATH = path.join(store, dir, 'node_modules');
    require('node:module').Module._initPaths();
    return probe();
  }
}

// The native transport is OPTIONAL. If the binding will not load, this must not take the
// whole panel down with it: the WebHID path in the renderer is the primary one and needs no
// native build at all, and a user whose only symptom is "the app will not start" has no way
// to discover that a missing prebuilt binary was the cause.
//
// It used to be `const HID = loadNodeHid()` at module scope, unguarded, so a load failure
// threw out of require('./hid-service.cjs') inside main.cjs and killed the process before a
// window ever appeared.
let HID = null;
let hidLoadError = null;
try {
  HID = loadNodeHid();
} catch (err) {
  hidLoadError = err;
}

/** Why the native transport is unavailable, or null when it loaded. */
function nativeUnavailableReason() {
  if (!HID) return `原生 HID 绑定未加载: ${hidLoadError ? hidLoadError.message : '未知原因'}`;
  return null;
}

/**
 * Razer's control interface: vendorId + productId + usagePage 0x01 / usage 0x02.
 * Kept only as a preference hint for ordering candidates -- NOT as a filter, so
 * other vendors are not excluded.
 */
const PREFERRED_USAGE = { usagePage: 0x01, usage: 0x02 };

/** Upper bound for feature-report length discovery. HID reports never come close. */
const MAX_FEATURE_BYTES = 512;

class NodeHidWebHidDevice {
  constructor(info) {
    this.info = info;
    this.vendorId = info.vendorId;
    this.productId = info.productId;
    this.productName = info.product || '';
    this.collections = [
      {
        usagePage: info.usagePage,
        usage: info.usage,
        children: [],
        inputReports: [],
        outputReports: [],
        featureReports: [],
      },
    ];
    this.opened = false;
    this._hid = null;
    this._listeners = new Set();
    /** reportId -> bytes the OS wants, discovered on first use. See _featureLength. */
    this._lengths = new Map();
  }

  /**
   * The open hidapi handle, or a clear error.
   *
   * `_hid` is null both before open() and after close(), and four call sites used it without
   * checking. They were reachable in practice, not theoretically: a driver that does not
   * recognise an interface throws out of open(), main's loop calls close() on it, and anything
   * still holding a reference -- an in-flight feature report, a driver retrying after a
   * timeout -- then dereferences null. The reported symptom was a bare
   *   [ipc] Cannot read properties of null (reading 'getFeatureReport')
   * with no indication of which interface, which is unactionable.
   */
  get hid() {
    if (!this._hid) throw new Error('HID 设备未打开（接口不匹配或已释放）');
    return this._hid;
  }

  /**
   * Windows needs an explicit buffer size for HidD_GetFeature, and WebHID never
   * asks the driver for one -- Chromium reads it from the HID report descriptor,
   * which neither node-hid 3.4 nor hidapi 0.15 exposes, and which is absent from
   * the registry and the PnP property store.
   *
   * So discover it: the call fails with ERROR_INVALID_PARAMETER below the report
   * size and succeeds at or above it, which makes the minimum working size a
   * binary search. Verified monotonic on a Razer Viper V3 Pro (90 fails, 91 works).
   */
  _featureLength(reportId) {
    if (this._lengths.has(reportId)) return this._lengths.get(reportId);

    try {
      this.hid.getFeatureReport(reportId, MAX_FEATURE_BYTES);
    } catch {
      // Device refuses reads at all (wrong interface, or it is asleep).
      this._lengths.set(reportId, null);
      return null;
    }

    let lo = 1;
    let hi = MAX_FEATURE_BYTES;
    while (lo < hi) {
      const mid = (lo + hi) >> 1;
      let ok = true;
      try {
        this.hid.getFeatureReport(reportId, mid);
      } catch {
        ok = false;
      }
      if (ok) hi = mid;
      else lo = mid + 1;
    }

    this._lengths.set(reportId, lo);
    return lo;
  }

  async open() {
    if (this.opened) return;
    if (!HID) throw new Error(nativeUnavailableReason());
    this._hid = new HID.HID(this.info.path);
    // hidapi puts the report id in byte 0 of every input report. WebHID splits it
    // out: the event carries `reportId` and `data` WITHOUT the id byte. Drivers
    // branch on event.reportId (e.g. the ATK driver drops any reply whose id does
    // not match), so passing data alone makes them ignore every reply and time out
    // with "the mouse did not answer".
    this._hid.on('data', (buf) => {
      const reportId = buf.length > 0 ? buf[0] : 0;
      const payload = buf.subarray(1);
      if (process.env.MOUSE_DEBUG_IO) {
        console.log(`      [io] IN  report ${reportId} (${buf.length}B) ${buf.subarray(0, 12).toString('hex')}`);
      }
      const view = new DataView(payload.buffer, payload.byteOffset, payload.byteLength);
      for (const cb of this._listeners) {
        try {
          cb({ reportId, data: view });
        } catch {
          /* a bad listener must not break the session */
        }
      }
    });
    this._hid.on('error', () => {});
    this.opened = true;
  }

  async close() {
    if (this._hid) {
      try {
        this._hid.close();
      } catch {
        /* already released */
      }
      this._hid = null;
    }
    this.opened = false;
  }

  _body(data) {
    if (data == null) return [];
    if (data instanceof ArrayBuffer) return [...new Uint8Array(data)];
    if (ArrayBuffer.isView(data)) return [...new Uint8Array(data.buffer, data.byteOffset, data.byteLength)];
    return [...data];
  }

  async sendFeatureReport(reportId, data) {
    this.hid.sendFeatureReport(Buffer.from([reportId, ...this._body(data)]));
  }

  async sendReport(reportId, data) {
    const buf = Buffer.from([reportId, ...this._body(data)]);
    if (process.env.MOUSE_DEBUG_IO) {
      console.log(`      [io] OUT report ${reportId} (${buf.length}B) ${buf.subarray(0, 12).toString('hex')}`);
    }
    this.hid.write(buf);
  }

  /**
   * WebHID hands the driver the bare report; node-hid returns the report-id byte
   * in front of it for devices that use numbered reports. Detect rather than
   * assume: the OS echoes the requested id back in byte 0, so byte 0 matching the
   * id we asked for is the signal that a leading id byte is present and must go.
   *
   * Verified on the Razer Viper V3 Pro: length 91, byte 0 = 0 = the requested id,
   * payload 90 bytes -- which is exactly what decodeRazerResponse demands.
   */
  async receiveFeatureReport(reportId) {
    const length = this._featureLength(reportId);
    if (!length) throw new Error('设备不接受 feature report 读取（接口不对或鼠标休眠中）');

    const res = this.hid.getFeatureReport(reportId, length);
    const bytes = Array.isArray(res) ? Uint8Array.from(res) : new Uint8Array(res);
    const payload = bytes[0] === reportId ? bytes.subarray(1) : bytes;
    return new DataView(payload.buffer, payload.byteOffset, payload.byteLength);
  }

  addEventListener(type, cb) {
    if (type === 'inputreport') this._listeners.add(cb);
  }

  removeEventListener(type, cb) {
    this._listeners.delete(cb);
  }
}

const withTimeout = (promise, ms, label) =>
  Promise.race([
    promise,
    new Promise((_, reject) => setTimeout(() => reject(new Error(`${label} 超时 (${ms}ms)`)), ms)),
  ]);

/** Razer reply statuses, turned into something a user can act on. */
const RAZER_STATUS_MEANING = {
  0x01: '设备正忙，请稍后重试',
  0x02: '成功',
  0x03: '设备拒绝了该命令（此型号可能不支持）',
  0x04: '鼠标处于休眠/链路空闲状态 —— 移动一下鼠标把它唤醒，再点一次连接',
  0x05: '该命令不被此设备支持',
};

function friendlyError(message) {
  const m = /returned status 0x([0-9a-f]{2})/i.exec(message || '');
  if (m) {
    const meaning = RAZER_STATUS_MEANING[parseInt(m[1], 16)];
    if (meaning) return `${message}（${meaning}）`;
  }
  return message;
}

/**
 * Every connected HID interface whose vendor the library has a driver for, best
 * candidate first.
 *
 * This used to be hardcoded to Razer (0x1532), which silently capped the whole
 * app at one brand even though @openmouse/protocol ships ~45 vendor drivers.
 * Now the vendor list comes from the library's own SUPPORTED_HID_FILTERS, so the
 * set widens automatically whenever the dependency is upgraded.
 *
 * Ordering is a heuristic, not a filter: control channels are usually the
 * lowest-numbered interface on the preferred usage, and interfaces that accept
 * feature reports at all are tried before ones that do not.
 */
/**
 * Interfaces to try, ordered by likelihood of being the control channel.
 *
 * TWO WAYS IN, NOT ONE. The first is the library's vendor-id list. The second matches on the
 * CONFIGURATION CHANNEL instead, which is what actually identifies a MCHOSE-family mouse:
 *
 *   usagePage 0xff01 / usage 0x0001
 *
 * That distinction matters because MCHOSE ships the same firmware protocol on at least two
 * different USB stacks. Their own-branded receivers report vendor id 0x3837; mice built on a
 * RealTek receiver report 0x5253 and are absent from the library's table entirely -- including
 * the A7 Ultra, which answers the MCHOSE command set perfectly (verified: it returns its
 * firmware string "5.0.7.0" through the inverted-command protocol the library implements).
 *
 * Matching on the channel rather than the vendor id means one rule covers the whole family,
 * present and future, instead of a whitelist that grows with every SKU.
 */
const MCHOSE_CONFIG_USAGE_PAGE = 0xff01;
const MCHOSE_CONFIG_USAGE = 0x0001;

/**
 * Build a MCHOSE client for a device the library declined on vendor-id grounds.
 *
 * Returns null unless the device really does expose the MCHOSE configuration collection, so this
 * cannot claim an unrelated mouse that happens to share a usage page. The class itself is the
 * library's own -- only `isSupported`'s vendor-id test is skipped, because that test is a
 * whitelist and this device speaks the protocol without being on it.
 *
 * The vendor id must still look like a mouse receiver: 0x5253 is RealTek, the chip MCHOSE uses in
 * its RealTek-based receivers. Anything else is left alone rather than guessed at.
 */
async function mchoseFallbackClient(device) {
  const REALTEK_VID = 0x5253;
  if (device.vendorId !== REALTEK_VID) return null;
  const hasChannel = (collections) =>
    (collections || []).some(
      (c) =>
        (c.usagePage === MCHOSE_CONFIG_USAGE_PAGE && c.usage === MCHOSE_CONFIG_USAGE) ||
        hasChannel(c.children),
    );
  if (!hasChannel(device.collections)) return null;
  const Ctor = await mchoseClientCtor();
  if (!Ctor) return null;
  try {
    return new Ctor(device);
  } catch {
    return null;
  }
}

/** The library's MCHOSE client class, loaded lazily and only when needed. */
let mchoseCtorCache;
function mchoseClientCtor() {
  if (mchoseCtorCache !== undefined) return mchoseCtorCache;
  mchoseCtorCache = null;
  try {
    const url = pathToFileURL(
      path.join(__dirname, 'node_modules', '@openmouse', 'protocol', 'dist', 'drivers', 'mchose', 'hid.js'),
    ).href;
    // The module is ESM; this runs inside an async connect(), so a dynamic import is fine.
    mchoseCtorCache = import(url).then((m) => m.MchoseHidClient || null);
  } catch {
    mchoseCtorCache = null;
  }
  return mchoseCtorCache;
}

function candidates(vendorIds) {
  if (!HID) throw new Error(nativeUnavailableReason());
  const all = HID.devices().filter((d) => {
    if (d.vendorId === undefined) return false;
    if (vendorIds.has(d.vendorId)) return true;
    // Same protocol, different USB vendor id: accept it on the strength of the config channel.
    return d.usagePage === MCHOSE_CONFIG_USAGE_PAGE && d.usage === MCHOSE_CONFIG_USAGE;
  });

  const interfaceOf = (d) => {
    const m = /MI_(\d+)/.exec(d.path || '');
    return m ? Number(m[1]) : 0;
  };
  const onPreferredUsage = (d) => d.usagePage === PREFERRED_USAGE.usagePage && d.usage === PREFERRED_USAGE.usage;
  // The MCHOSE config channel is a stronger hint than the generic preferred usage, because it is
  // specific to a protocol this app knows how to drive.
  const onMchoseChannel = (d) => d.usagePage === MCHOSE_CONFIG_USAGE_PAGE && d.usage === MCHOSE_CONFIG_USAGE;

  return all.slice().sort((a, b) => {
    if (onMchoseChannel(a) !== onMchoseChannel(b)) return onMchoseChannel(a) ? -1 : 1;
    if (onPreferredUsage(a) !== onPreferredUsage(b)) return onPreferredUsage(a) ? -1 : 1;
    if (interfaceOf(a) !== interfaceOf(b)) return interfaceOf(a) - interfaceOf(b);
    return (a.productId || 0) - (b.productId || 0);
  });
}

class MouseService {
  constructor() {
    this.client = null;
    this.device = null;
    this.info = null;
    this.protocol = null;
    this._vendorIds = null;
  }

  async _proto() {
    if (!this.protocol) {
      this.protocol = await import(
        pathToFileURL(path.join(__dirname, 'node_modules', '@openmouse', 'protocol', 'dist', 'drivers', 'index.js')).href
      );
    }
    return this.protocol;
  }

  /** Every vendor id the library ships a driver for, taken from its own filters. */
  async _supportedVendorIds() {
    if (this._vendorIds) return this._vendorIds;
    const proto = await this._proto();
    const ids = new Set();
    for (const f of proto.SUPPORTED_HID_FILTERS || []) {
      if (f && f.vendorId !== undefined) ids.add(f.vendorId);
    }
    this._vendorIds = ids;
    return ids;
  }

  /**
   * Register a model the library does not know, so its polling rates resolve.
   *
   * THE LIBRARY LOOKS THE MODEL UP BY ID AND BY NAME, AND THE A7 ULTRA MATCHES NEITHER.
   *
   * `mchoseFindProduct()` checks the id from the battery reply against MCHOSE_PRODUCTS (which
   * lists only the A7 V2 family: 0x4018, 0x4023, 0x4019, 0x4021), then falls back to
   * substring-matching the product name against those same entries. A first-generation A7 Ultra
   * reports id 0x11 and is named "MCHOSE A7 Ultra", which does not contain "A7 V2 Ultra", so it
   * resolves to null.
   *
   * Null is harmless for most of the status -- DPI stages, battery, profile and buttons all read
   * fine because they come straight from the config blob. What breaks is the POLLING RATE:
   * `linkRates(product)` returns an empty array without a product, so `rates[rateIndex]` yields 0
   * even though the config reports `wirelessRateIndex = 3`.
   *
   * The entry is added to our own copy at run time rather than by editing the package, which any
   * dependency update would discard. The figures are measured from this device: DPI stages top out
   * at 42000, and the 8000Hz rate list makes index 3 = 2000Hz, matching what the mouse reports.
   */
  async registerExtraProducts() {
    if (this._extrasRegistered) return;
    this._extrasRegistered = true;
    try {
      const mod = await import(
        pathToFileURL(
          path.join(__dirname, 'node_modules', '@openmouse', 'protocol', 'dist', 'mchose', 'index.js'),
        ).href
      );
      const table = mod.MCHOSE_PRODUCTS;
      if (!Array.isArray(table)) return;
      const extras = [
        { name: 'A7 Ultra', productId: 0x0011, dpiMax: 42000, liftOffDistances: [0.7, 1, 2], maxPollingRate: 8000 },
      ];
      for (const p of extras) {
        if (!table.some((e) => e.productId === p.productId)) table.push(p);
      }
    } catch {
      /* without this the polling rate reads 0; everything else still works */
    }
  }

  /** Interfaces the OS exposes, for diagnostics. */
  listDevices() {
    if (!HID) throw new Error(nativeUnavailableReason());
    return HID.devices().map((d) => ({
      vendorId: d.vendorId,
      productId: d.productId,
      product: d.product || '',
      manufacturer: d.manufacturer || '',
      usagePage: d.usagePage,
      usage: d.usage,
      interface: d.interface,
      path: d.path,
    }));
  }

  /**
   * Which driver, if any, would claim each connected interface. Lets the UI (and
   * the detect script) answer "is my mouse supported" without connecting.
   */
  async survey() {
    const proto = await this._proto();
    const vendorIds = await this._supportedVendorIds();
    const rows = [];
    for (const info of candidates(vendorIds)) {
      const device = new NodeHidWebHidDevice(info);
      let client = null;
      let error = null;
      try {
        client = proto.createSupportedClient(device);
      } catch (err) {
        error = err.message;
      }
      rows.push({
        vendorId: info.vendorId,
        productId: info.productId,
        product: info.product || '',
        interface: (info.path.match(/MI_(\d+)/) || [])[1] ?? '-',
        usagePage: info.usagePage,
        usage: info.usage,
        driver: client ? client.constructor.name : null,
        brand: client ? proto.deviceBrand(client) : null,
        error,
      });
    }
    return rows;
  }

  async connect() {
    if (this.client) return this.readStatus();

    const proto = await this._proto();
    const vendorIds = await this._supportedVendorIds();
    // Before any status read: the polling rate resolves through this table, and the first
    // readStatus() happens inside the loop below.
    await this.registerExtraProducts();
    // A wireless mouse that has gone idle answers Razer status 0x04 (timeout)
    // rather than 0x02 (success). The first command after idle often fails and
    // the next one lands, so a couple of passes is the difference between a
    // working app and one that only works if you happen to move the mouse first.
    const ATTEMPTS = 3;

    for (let attempt = 1; attempt <= ATTEMPTS; attempt++) {
      for (const info of candidates(vendorIds)) {
        const device = new NodeHidWebHidDevice(info);
        let client = null;
        try {
          client = proto.createSupportedClient(device);
        } catch {
          continue; // a driver threw on this shape; not ours
        }
        // THE LIBRARY REFUSES A KNOWN PROTOCOL ON AN UNKNOWN VENDOR ID.
        //
        // MchoseHidClient.isSupported requires device.vendorId === 0x3837 (MCHOSE's own id), so
        // a mouse built on a RealTek receiver -- vendor id 0x5253 -- is never claimed, even though
        // it exposes the same 0xff01/0x0001 configuration collection and answers the same
        // inverted-command protocol. Verified on an A7 Ultra: it returns its firmware string
        // "5.0.7.0" and its config blob through exactly this command set.
        //
        // Rather than patch the library (which would be overwritten on any dependency update),
        // the client is constructed directly when the channel matches but the vendor id does not.
        // It is the same class the library would have picked; only the gate is bypassed.
        if (!client) client = await mchoseFallbackClient(device);
        if (!client) continue;

        try {
          await withTimeout(client.open(), 5000, 'open');
          const status = await withTimeout(client.readStatus(), 15000, 'readStatus');
          this.client = client;
          this.device = device;
          this.info = info;
          this.lastError = null;
          return status;
        } catch (err) {
          try {
            await client.close();
          } catch {
            /* nothing to release */
          }
          // Keep the FIRST failure: the best-scoring candidate is tried first, so
          // its error is the informative one. Later interfaces fail for reasons
          // that do not apply to the device the user actually has.
          if (!this.lastError) this.lastError = friendlyError(err.message);
        }
      }

      if (attempt < ATTEMPTS) await new Promise((r) => setTimeout(r, 1200));
    }

    // Nothing claimed the device. Say what was actually seen, so an unsupported
    // mouse is diagnosable instead of just "failed".
    if (!this.lastError) {
      // detect.cjs was removed with the other hardware test scripts, so the message no longer
      // points at it -- a hint that names a file which is not there is worse than no hint.
      const seen = HID
        ? HID.devices()
            .filter((d) => d.vendorId !== undefined)
            .map((d) => `${'0x' + d.vendorId.toString(16).padStart(4, '0').toUpperCase()}:${'0x' + d.productId.toString(16).padStart(4, '0').toUpperCase()}`)
        : [];
      const unique = [...new Set(seen)];
      throw new Error(
        `没有驱动能认领已连接的设备。本机 HID 设备的 VID:PID 有：${unique.join(', ') || '(原生通道不可用)'}`,
      );
    }

    throw new Error(this.lastError);
  }

  async readStatus() {
    if (!this.client) throw new Error('尚未连接设备');
    const st = await withTimeout(this.client.readStatus(), 15000, 'readStatus');
    // Remembered so setDpiStageValue can decide whether a reload nudge is needed without paying
    // for another full status read first. The stage count cannot change while connected.
    if (st) {
      if (Number.isInteger(st.activeDpiStage)) this._lastActiveStage = st.activeDpiStage;
      if (Array.isArray(st.dpiStages) && st.dpiStages.length) this._lastStageCount = st.dpiStages.length;
    }
    return st;
  }

  async setDpi(dpi, dpiY) {
    if (!this.client) throw new Error('尚未连接设备');
    await withTimeout(this.client.setDpi(dpi, dpiY ?? dpi), 15000, 'setDpi');
    return null;
  }

  /**
   * Write methods no longer re-read the status before returning.
   *
   * The driver's own write already waits for the mouse to commit (WRITE_SETTLE_MS, 400ms) and
   * verifies the value internally. Reading the WHOLE status again afterwards doubled the latency
   * for no extra certainty -- and the renderer was then reading it a third time. Each read walks
   * every command the driver knows, with up to 20 polls of 90ms between attempts, so the panel
   * visibly lagged the hardware: the mouse changed instantly and the display caught up a second
   * later.
   *
   * The renderer now applies an optimistic update and refreshes in the background, so the round
   * trip does not gate the UI.
   */
  async setPollingRate(hz) {
    if (!this.client) throw new Error('尚未连接设备');
    await withTimeout(this.client.setPollingRate(hz), 15000, 'setPollingRate');
    return null;
  }

  /**
   * Write one DPI stage, and/or make it the active one.
   *
   * These are separate driver calls -- `setDpiStageValue` changes the value stored in stage `i`,
   * `setActiveDpiStage` selects which stage the mouse is currently using -- but the UI needs both
   * and the shell had no way to reach either. Only `setDpi` was exposed, which writes the CURRENT
   * stage and cannot address the others, so the per-stage Apply button and the stage chips were
   * both inert on this transport.
   *
   * Both are checked for existence first: not every driver implements the stage editor (the
   * capability is advertised per device via `ui.dpiStageEditor`), and calling a missing method
   * would throw a TypeError rather than a useful message.
   */
  async setDpiStageValue(index, value) {
    if (!this.client) throw new Error('尚未连接设备');
    if (typeof this.client.setDpiStageValue !== 'function') {
      throw new Error('此设备不支持按档写入 DPI');
    }
    // THE MOUSE DOES NOT APPLY THE NEW VALUE TO ITS ACTIVE STAGE ON ITS OWN.
    //
    // On this firmware (A7 Ultra, RealTek receiver), writing the stage table updates what is
    // STORED but not what is currently in effect: the sensitivity keeps the old value until the
    // active stage is re-selected, at which point the mouse reloads the table and the new DPI
    // takes hold. That is exactly why the user had to switch to another stage and back -- the
    // panel showed the new number straight away (the config really had changed) while the mouse
    // went on moving at the old rate.
    //
    // So when the written stage is the ACTIVE one, the mouse is nudged: switch away and back.
    // The nudge is skipped when writing an inactive stage -- nothing is in effect for it -- and on
    // a single-stage mouse, where there is nowhere to nudge through.
    //
    // The pre-read is deliberately the CHEAP path: the cached product already knows how many
    // stages exist, so the common case needs no extra round trip. Only when the stage count is
    // unknown does this fall back to a full status read.
    let active = Number.isInteger(this._lastActiveStage) ? this._lastActiveStage : null;
    let total = this._lastStageCount || 0;
    if (active === null || !total) {
      const before = await this.readStatus().catch(() => null);
      if (before) {
        active = Number.isInteger(before.activeDpiStage) ? before.activeDpiStage : null;
        total = Array.isArray(before.dpiStages) ? before.dpiStages.length : 0;
      }
    }

    await withTimeout(this.client.setDpiStageValue(index, value), 15000, 'setDpiStageValue');
    console.log(
      `[hid] setDpiStageValue(${index}, ${value}) 写入完成；active=${active} total=${total}`,
    );

    if (
      active !== null &&
      index === active &&
      total > 1 &&
      typeof this.client.setActiveDpiStage === 'function'
    ) {
      const away = (active + 1) % total;
      try {
        console.log(`[hid] 重载档位: ${active} -> ${away} -> ${active}`);
        await withTimeout(this.client.setActiveDpiStage(away), 15000, 'setActiveDpiStage(reload)');
        // The firmware needs a moment between the two switches. Without this pause the second
        // command lands while the first is still being committed and the reload is a no-op --
        // which is exactly what a manual click does NOT suffer from, because a human leaves a
        // second or two between them.
        await new Promise((r) => setTimeout(r, 500));
        await withTimeout(this.client.setActiveDpiStage(active), 15000, 'setActiveDpiStage(restore)');
        console.log('[hid] 重载完成');
      } catch (err) {
        console.log(`[hid] 重载失败: ${err && err.message}`);
      }
    } else if (index !== active) {
      console.log('[hid] 写入的不是当前档位，无需重载');
    } else if (total <= 1) {
      console.log('[hid] 只有一档，无需重载');
    }
    return null;
  }

  async setActiveDpiStage(index) {
    if (!this.client) throw new Error('尚未连接设备');
    if (typeof this.client.setActiveDpiStage !== 'function') {
      throw new Error('此设备不支持切换 DPI 档位');
    }
    await withTimeout(this.client.setActiveDpiStage(index), 15000, 'setActiveDpiStage');
    // Kept in step with the device so setDpiStageValue knows which stage is live.
    this._lastActiveStage = index;
    return null;
  }

  async disconnect() {
    if (this.client) {
      try {
        await this.client.close();
      } catch {
        /* already gone */
      }
    }
    this.client = null;
    this.device = null;
    this.info = null;
  }

  /** What the UI shows in the header. */
  describe() {
    if (!this.info) return null;
    const hex = (n) => '0x' + Number(n).toString(16).padStart(4, '0').toUpperCase();
    return {
      vendorId: this.info.vendorId,
      productId: this.info.productId,
      productName: this.info.product || '',
      vidpid: `${hex(this.info.vendorId)}:${hex(this.info.productId)}`,
      clientName: this.client ? this.client.constructor.name : '',
    };
  }
}

module.exports = { MouseService, NodeHidWebHidDevice, loadNodeHid };
