const fs = require('node:fs');
const path = require('node:path');
const assert = require('node:assert/strict');
const { execFileSync } = require('node:child_process');
const [source, name, version, rcedit, streamer, runtime] = process.argv.slice(2);
const stage = __dirname;
const build = path.join(stage, name + '-build');
const payload = path.join(build, 'payload');
const app = 'resources/app';
const mainExe = name + '.exe';
const helpers = [
  ['desktop-stream.exe', name + '-DesktopStream.exe', name + ' 桌面采集'],
];

function copy(from, to = from, root = source) {
  const destination = path.join(payload, to);
  fs.mkdirSync(path.dirname(destination), { recursive: true });
  fs.cpSync(path.join(root, from), destination, { recursive: true, filter: (file) => !/\.(?:map|pdb|pfx|p12|pem|key|log)$/i.test(file) });
}

function write(file, content) {
  fs.writeFileSync(path.join(payload, file), content);
}

function read(file) {
  return fs.readFileSync(path.join(source, file), 'utf8');
}

function stamp(exe, description) {
  execFileSync(rcedit, [
    path.join(payload, exe), '--set-icon', path.join(build, 'app.ico'),
    '--set-version-string', 'ProductName', name,
    '--set-version-string', 'FileDescription', description,
    '--set-version-string', 'InternalName', exe,
    '--set-version-string', 'OriginalFilename', exe,
    '--set-version-string', 'CompanyName', name,
    '--set-file-version', version + '.0',
    '--set-product-version', version + '.0',
  ], { stdio: 'inherit' });
}

assert(/^[A-Za-z0-9\u3400-\u9fff _-]+$/.test(name), 'Invalid Windows product name');
assert(/^\d+\.\d+\.\d+$/.test(version), 'Invalid product version');
fs.mkdirSync(build, { recursive: true });
for (const file of ['app.ico', 'wizard-header.bmp', 'wizard-side.bmp']) {
  fs.copyFileSync(path.join(stage, file), path.join(build, file));
}
execFileSync(process.execPath, [path.join(source, 'build-renderer.mjs'), '--check'], { stdio: 'inherit' });
for (const file of [
  'chrome_100_percent.pak', 'chrome_200_percent.pak', 'd3dcompiler_47.dll',
  'dxcompiler.dll', 'dxil.dll', 'ffmpeg.dll', 'icudtl.dat', 'libEGL.dll',
  'libGLESv2.dll', 'resources.pak', 'snapshot_blob.bin', 'v8_context_snapshot.bin',
  'vk_swiftshader.dll', 'vk_swiftshader_icd.json', 'vulkan-1.dll',
  'locales/zh-CN.pak', 'locales/en-US.pak',
]) {
  if (['libEGL.dll', 'libGLESv2.dll'].includes(file) && !fs.existsSync(path.join(runtime, file))) continue;
  copy(file, file, runtime);
}
for (const file of ['COPYING', 'LICENSE', 'LICENSE.electron.txt', 'LICENSES.chromium.html', 'LICENSES.md', 'README.md', 'CHANGES.md', 'third-party/notices']) copy(file);
for (const file of ['main.cjs', 'preload.cjs', 'backdrop.cjs', 'hid-service.cjs', 'package.json', 'renderer']) {
  copy(app + '/' + file);
}
for (const dep of ['@openmouse/protocol', 'node-hid', 'node-addon-api', 'pkg-prebuilds']) {
  copy(app + '/node_modules/' + dep);
}

copy(fs.existsSync(path.join(runtime, 'electron.exe')) ? 'electron.exe' : 'MouseDriver.exe', mainExe, runtime);
fs.copyFileSync(streamer, path.join(payload, helpers[0][1]));
const streamerSource = path.join(payload, 'src/DxgiStreamer');
fs.mkdirSync(streamerSource, { recursive: true });
for (const file of ['DxgiStreamer.csproj', 'Program.cs', 'WindowComposite.cs']) {
  fs.copyFileSync(path.join(stage, 'streamer', file), path.join(streamerSource, file));
}
fs.copyFileSync(path.join(build, 'app.ico'), path.join(streamerSource, 'app.ico'));
const mainFile = app + '/main.cjs';
let main = read(mainFile)
  .replace("path.join(app.getPath('appData'), 'MouseDriver')", "path.join(app.getPath('appData'), " + JSON.stringify(name) + ")")
  .replace('const APP_UID = "MouseDriver.Panel";', 'const APP_UID = ' + JSON.stringify(name + '.Panel') + ';')
  .replace("const RUN_VALUE = 'MouseDriver';", 'const RUN_VALUE = ' + JSON.stringify(name) + ';');
for (const [before, after] of helpers) main = main.replaceAll(before, after);
write(mainFile, main);
const backdropFile = app + '/backdrop.cjs';
let backdrop = read(backdropFile);
for (const [before, after] of helpers) backdrop = backdrop.replaceAll(before, after);
write(backdropFile, backdrop);
const manifest = JSON.parse(read(app + '/package.json'));
manifest.productName = name;
manifest.version = version;
write(app + '/package.json', JSON.stringify(manifest, null, 2) + '\n');
const index = app + '/renderer/index.html';
write(index, read(index).replace('<title>Mouse</title>', '<title>' + name + '</title>'));

stamp(mainExe, name);
const installer = read('_installer/MouseDriver.nsi').replace(/^\uFEFF/, '')
  .replaceAll('MouseDriver', name)
  .replaceAll('0.2.5', version)
  .replace('SetCompressor /SOLID lzma', 'SetCompressor zlib')
  .replace(/^SetCompressorDictSize .*\r?$/m, '')
  .replace('  WriteUninstaller "$INSTDIR\\uninstall.exe"', [
    '  ; Remove the superseded helper binaries on an in-place upgrade.',
    '  Delete "$INSTDIR\\desktop-stream.exe"',
    '  Delete "$INSTDIR\\progman-capture.exe"',
    '  Delete "$INSTDIR\\MouseDriver-WallpaperCapture.exe"',
    '  WriteUninstaller "$INSTDIR\\uninstall.exe"',
  ].join('\r\n'))
  .replace(/^\s*nsExec::Exec 'taskkill \/IM desktop-stream\.exe \/F'\r?\n\s*Pop \$0\r?$/gm, '')
  .replace('  RMDir /r "$INSTDIR\\src"', '  RMDir /r "$INSTDIR\\src"\r\n  RMDir /r "$INSTDIR\\third-party"')
  .replace('  Delete "$INSTDIR\\run.log"', '  Delete "$INSTDIR\\run.log"\r\n  Delete "$INSTDIR\\app.ico"\r\n  Delete "$INSTDIR\\build-renderer.mjs"\r\n  Delete "$INSTDIR\\package-app.mjs"');
fs.writeFileSync(path.join(build, 'installer.nsi'), '\uFEFF' + installer);
