# MouseDriver

MouseDriver 是一个 Windows x64 鼠标设置工具，通过 [OpenMouse 协议库](https://github.com/OpenMouse-Project/mouse-protocol) 连接兼容鼠标。在设备支持时，可以调 DPI 档位和回报率。

## 下载和使用

到本仓库的 **Releases** 下载 **MouseDriver-Setup-0.2.29.exe**，双击安装。只想试用的话，也可以下载 **MouseDriver-0.2.29-win-x64.zip**，完整解压后双击 **MouseDriver.exe**。

- 这是未做代码签名的个人项目。Windows 可能提示“未知发布者”；下载后可以先用本仓库发布页的 SHA-256 校验文件。不要为了运行它关闭系统安全功能。
- 鼠标能否识别、可调哪些项目，取决于型号、连接方式和固件。请勿把支持部分型号理解为支持所有同品牌鼠标。
- 液态玻璃界面在本机取样 Windows Explorer 桌面的壁纸和图标，不取样其他应用窗口。应用会在本机保存配置；解压版并不等于零残留。若已有旧版在运行，请先退出旧版再开新版。
- 鼠标连不上时，先检查数据线或接收器，退出可能占用设备的官方驱动，再重新连接。

## 从源码构建

需要 Windows x64、Node.js、.NET 8 SDK。运行/打包使用 Electron 44.7.0；生成可选安装包另外需要 NSIS 3 和 rcedit。所有命令从仓库根目录运行（PowerShell）。从 [Electron 官方发行页](https://github.com/electron/electron/releases/tag/v44.7.0) 下载 Windows x64 运行时并解压到独立文件夹。

```
npm ci --prefix resources/app --omit=dev --ignore-scripts
node build-renderer.mjs
node build-renderer.mjs --check
dotnet publish build/streamer/DxgiStreamer.csproj -c Release -p:Version=0.2.29 -p:DebugSymbols=false -p:DebugType=none -o build/published
node build/prepare.cjs . MouseDriver 0.2.29 C:/tools/rcedit.exe build/published/MouseDriver-DesktopStream.exe C:/tools/electron-win32-x64
```

替换上面的工具路径。打包用的完整文件会写到 **build/MouseDriver-build/payload**；该目录可以打成解压版 ZIP。若需要 NSIS 安装包，在 **build/MouseDriver-build** 运行 **makensis installer.nsi**。

浏览器侧协议代码对应 **@openmouse/protocol 0.83.0**。项目的可编辑渲染代码位于 **resources/app/renderer/src**，构建脚本会生成 **renderer/bundle.js**。协议原始 TypeScript 和构建脚本见 **third-party/openmouse-protocol-0.83.0-source.zip**；如要换用重编后的协议产物，可以用 **node build/rebuild-protocol.cjs <esbuild 0.25.12 的路径>** 更新展开后的浏览器协议片段，再运行 **node build-renderer.mjs**。

## 许可

MouseDriver 按 **AGPL-3.0-or-later** 分发；[完整许可证](LICENSE)、[变更记录](CHANGES.md)和[第三方声明](LICENSES.md)均随源码提供。OpenMouse 属于其原作者；MouseDriver 不是 OpenMouse 官方项目。运行时中的 Electron 和 Chromium 许可证另附。报告问题时请不要附带身份证明、电脑账户名、设备序列号或带个人信息的日志。

