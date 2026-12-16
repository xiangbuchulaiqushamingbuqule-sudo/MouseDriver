const fs = require('node:fs');
const path = require('node:path');
const { execFileSync } = require('node:child_process');

// Pass the path to esbuild 0.25.12 as the first argument.
const root = path.resolve(__dirname, '..');
const target = path.join(root, 'resources/app/renderer/src/protocol.flat.js');
const entry = 'drivers-entry.mjs';
const marker = '// glass.js\nvar VERT = ';
const previous = fs.readFileSync(target, 'utf8').replaceAll('\r\n', '\n');
const boundary = previous.indexOf(marker);
if (boundary < 0) throw new Error('Glass shader boundary not found');

const output = execFileSync(path.resolve(process.argv[2]), [
  entry, '--bundle', '--platform=browser', '--format=iife', '--target=chrome130',
  '--global-name=openMouseDrivers', '--keep-names', '--legal-comments=inline',
], { cwd: __dirname, encoding: 'utf8', maxBuffer: 16 * 1024 * 1024 });
const bundled = output.replace(/^([ \t]*\/\/ )\.\.\/resources\/app\/node_modules\/@openmouse\/protocol\//gm, '$1protocol/');
fs.writeFileSync(target,
  '// Bundled from @openmouse/protocol 0.83.0 (AGPL-3.0-or-later).\n' +
  bundled.trimEnd() +
  '\nvar { SUPPORTED_HID_FILTERS, clientSupportScore, createSupportedClient } = openMouseDrivers;\n\n' +
  previous.slice(boundary));
