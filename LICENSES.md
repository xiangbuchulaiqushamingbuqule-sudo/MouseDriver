# MouseDriver 许可

MouseDriver 按 GNU Affero General Public License v3.0 或更高版本（AGPL-3.0-or-later）分发。完整许可证见 COPYING。修改说明见 CHANGES.md。

- OpenMouse 项目的 `@openmouse/protocol` 0.83.0 使用 AGPL-3.0-or-later。npm 发布对应的源码提交为 `bddd6c2af7a1a22c38e24dc2a15a2cac08121bf9`，源码和原始 npm 包放在仓库及源码 ZIP 的 `third-party` 中。
- Electron 的 MIT 许可保存在 LICENSE.electron.txt，Chromium 的第三方声明保存在 LICENSES.chromium.html。
- node-hid、node-addon-api、pkg-prebuilds 的上游许可及声明随各包保留。桌面采集程序使用 .NET、Vortice 和 SharpGen。相关声明见 `third-party/notices`。
- `third-party` 还包含 node-hid 3.4.0 的对应源码（提交 `d3660efb37c15f20e2f50e38f4304592d27d985f`），以及其 HIDAPI 子模块的对应源码（提交 `d6b2a974608dec3b76fb1e36c189f22b9cf3650c`）。重新编译 node-hid 时，将 HIDAPI 源码解压到 node-hid 源码树的 `hidapi` 目录。
- Vortice.Windows、Vortice.Mathematics 和 SharpGen 的对应源码快照也在 `third-party` 中。各版本与提交号可查阅 `third-party/notices` 中的 NuGet 清单。
- 独立运行时来源为 [Electron 44.7.0](https://github.com/electron/electron/releases/tag/v44.7.0) 和 [.NET 8.0.32](https://github.com/dotnet/runtime/tree/b9a49e4a6d3a444a3685e318c74a7892d01873f7)。System.Drawing.Common 8.0.0 的源码来自 [dotnet/winforms](https://github.com/dotnet/winforms/tree/e4ede9b8979b9d2b1b1d4383f30a791414f0625b)。
