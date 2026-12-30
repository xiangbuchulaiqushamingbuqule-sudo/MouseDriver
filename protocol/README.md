# OpenMouse native protocol sources

This crate adapts the 132 registered OpenMouse 0.92.0 clients for the Windows MouseDriver panel. The protocol definitions, product tables, algorithms and fixtures are derived from @openmouse/protocol 0.92.0 under AGPL-3.0-or-later. See ../COPYING and ../OpenMouse-LICENSE.

The checked-in Rust modules in src/translated are the protocol source used by Cargo. Each file identifies the corresponding upstream module and function locations. The panel links the compiled functions directly. There is no script loader, bytecode, JavaScript interpreter, browser or Node dependency at runtime or in the Cargo build.

- src/client.rs selects the client and adapts the panel's status, DPI, stage and rate operations.
- src/hid.rs defines the byte-level transport, reports and interface metadata.
- src/collections.rs and src/value.rs preserve byte views, integer conversions and the product data model.
- src/events.rs handles queued transfers, reports, callbacks and deadlines on the device worker.
- tests/catalog.json contains synthetic descriptors and their expected upstream match results. tests/probes.json contains reference first requests. Null bytes mark variable fields. Null rows have no first transfer on that fixture.

- src/logitech.rs and src/logitech/depot.rs cover receiver pairing-table reads and offline depot parsing. The generic block transport has no hardware implementation. The application offers no firmware action.
- tests/traces.json covers the first full status for each of the 132 registry entries. 116 are based on upstream test doubles, 10 use synthetic responses, and 6 are passive catalog cases. Each sample exercises one configuration.
- tests/commands.json checks the first transfer for 294 panel actions, including required reads before writes. tests/sequences.json covers all 132 live refreshes and the same 294 actions through the next status read. The 426 sequences contain 20,449 transfers and 20 deliberate refusals. 114 groups are based on test doubles and 18 are synthetic.
- tests/variants.json contains 250 additional scenarios for 58 entries from the upstream tests. tests/interfaces.json covers a failed Incott open probe, a numbered Microsoft synchronous report and a Classic Intellimouse input event. Redragon and WLMouse use separate command and notification or display paths. Each packet records its interface index in the optional fifth field, defaulting to zero.

Run `cargo test -p openmouse-native --release --locked` from the repository root. Fixtures are offline and cannot establish compatibility with all physical devices. To check the Windows path on a connected, awake 1532:00c1 Viper V3 Pro, the optional `cargo test -p mouse-driver --lib --release --locked -- native_viper_read_only --ignored --nocapture` uses only guarded Razer queries.

## Source and verification

The reference is OpenMouse-Project/mouse-protocol, npm version 0.92.0, revision `da38edb512abda0cabde626f6f60c0aab914e8ae`. The scenario source field identifies a test file under src/drivers or an offline model. OpenMouse test doubles sometimes omit descriptor fields, shorten retry delays, or call readStatus without open. The replay supplies WebHID collection arrays, the model’s actual control descriptor, and the normal open/identity query. The Incott identity-loss test answers the initial probe, then stops answering identity reads. A separate fixture covers a failed initial probe. The Pro and Classic Intellimouse paths use distinct PIDs and write lengths.

Use Node 26 and the unmodified unpacked package for an independent replay. From the project root, replace the package path in these commands. No operating system HID handles are opened by the replay tool.

```powershell
$package = 'path/to/unpacked/package'
node tools/replay.mjs $package protocol/tests/traces.json
node tools/replay.mjs $package protocol/tests/variants.json
node tools/replay.mjs $package protocol/tests/interfaces.json
node tools/replay.mjs $package protocol/tests/sequences.json
```

To regenerate the first transfer list, pass an output file as the third argument after the package and traces.json. Compare that file to tests/commands.json. Variable bytes such as the CompX handshake nonce, software ID and time fields are validated separately. The generated Rust sources and test fixtures are included for ordinary Cargo builds.

## Maintaining the port

Only to update the Rust protocol sources or regenerate the test vectors, use Node 26, acorn 8.15.0 and the unmodified unpacked npm package @openmouse/protocol@0.92.0. From the repository root, with acorn available to Node, run the following commands with the package path substituted.

```
node tools/translate.mjs <unpacked-package>
node tools/fixtures.mjs <unpacked-package>
node tools/probe.mjs <unpacked-package>
cargo fmt --all
cargo test --workspace --release --locked
```

Do not expose new HID operations by name from the UI. Check request shape, response validation and interface routing before enabling a control. The registration table includes keyboard and receiver-specific entries. The mouse panel only exposes its existing operations.
