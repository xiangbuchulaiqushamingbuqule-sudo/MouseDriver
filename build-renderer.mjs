/**
 * Rebuild renderer/bundle.js from the three parts.
 *
 * WHY THIS EXISTS
 * ---------------
 * bundle.js is what index.html loads. It is the flattened concatenation of:
 *
 *   1. protocol.flat.js   the @openmouse/protocol dist modules, already flattened
 *                         (their `export`/`import` lines removed) by the original
 *                         concatenator. Not regenerated here -- see note below.
 *   2. glass.src.js       the glass shader + WebGL material, `export` stripped
 *   3. app.src.js         the UI, `import` and `export` stripped
 *
 * HISTORY: this project never had a real bundler config. bundle.js was produced by
 * hand-concatenating those three, and every renderer fix for two weeks was applied
 * directly to bundle.js -- which is why app.js / glass.js on disk went stale and why
 * nobody could rebuild. This script makes the build reproducible again.
 *
 * WHY NOT esbuild/rollup: those want ESM on disk with real imports, but
 * protocol.flat.js is already a flattened, non-module script with 200 modules
 * sharing one global scope (the concatenator renamed collisions by hand). Wrapping
 * that in a real module graph is a separate refactor. Concatenating the three parts
 * in the same order the original tool used reproduces bundle.js byte-for-byte, and
 * that is the contract this script keeps.
 *
 * USAGE
 *   node build-renderer.mjs            # writes renderer/bundle.js
 *   node build-renderer.mjs --check    # verify the rebuild matches, write nothing
 */
import { readFileSync, writeFileSync, existsSync } from "node:fs";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const renderer = join(here, "resources", "app", "renderer");
const srcDir = join(renderer, "src");

const PARTS = [
  { file: join(srcDir, "protocol.flat.js"), label: "protocol (flattened dist)" },
  { file: join(srcDir, "glass.src.js"), label: "glass (shader + material)" },
  { file: join(srcDir, "app.src.js"), label: "app (UI)" },
];

for (const p of PARTS) {
  if (!existsSync(p.file)) {
    console.error(`缺少 ${p.file}`);
    console.error("请从源码备份恢复缺少的渲染文件。");
    process.exit(1);
  }
}

/**
 * Strip the module syntax the concatenator removed, so a source file that has
 * `import`/`export` in it still concatenates the way bundle.js expects.
 */
function flatten(text) {
  return text
    .split("\n")
    .filter((line) => {
      const t = line.trim();
      if (t.startsWith("import ")) return false;
      if (t.startsWith("export {")) return false;
      if (t.startsWith("export *")) return false;
      return true;
    })
    .map((line) => {
      if (line.startsWith("export const ")) return line.slice("export ".length);
      if (line.startsWith("export let ")) return line.slice("export ".length);
      if (line.startsWith("export var ")) return line.slice("export ".length);
      if (line.startsWith("export function ")) return line.slice("export ".length);
      if (line.startsWith("export class ")) return line.slice("export ".length);
      if (line.startsWith("export default ")) return line.slice("export default ".length);
      return line;
    })
    .join("\n");
}

const pieces = PARTS.map((p) =>
  flatten(readFileSync(p.file, "utf8")).replace(/^\s*\n/, "").replace(/\s+$/, ""),
);
const out = pieces.join("\n") + "\n";

const outPath = join(renderer, "bundle.js");
const check = process.argv.includes("--check");

if (check) {
  const current = readFileSync(outPath, "utf8");
  const norm = (s) => s.split("\n").map((l) => l.replace(/\s+$/, "")).join("\n").trim();
  const same = norm(current) === norm(out);
  console.log(same ? "检查通过：bundle.js 与源码一致" : "检查失败：bundle.js 与源码不一致");
  if (!same) {
    const a = norm(current).split("\n");
    const b = norm(out).split("\n");
    for (let i = 0; i < Math.max(a.length, b.length); i++) {
      if (a[i] !== b[i]) {
        console.log(`首个差异在第 ${i + 1} 行`);
        console.log("  现文件:", (a[i] || "").slice(0, 100));
        console.log("  重建值:", (b[i] || "").slice(0, 100));
        break;
      }
    }
    console.log(`行数 现文件=${a.length} 重建=${b.length}`);
  }
  process.exit(same ? 0 : 1);
}

writeFileSync(outPath, out, "utf8");
const kb = (Buffer.byteLength(out) / 1024).toFixed(0);
console.log(`已写出 ${outPath}（${kb} KB，${out.split("\n").length} 行）`);
for (let i = 0; i < PARTS.length; i++) {
  console.log(`  ${PARTS[i].label}: ${pieces[i].split("\n").length} 行`);
}
