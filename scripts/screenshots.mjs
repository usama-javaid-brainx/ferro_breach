// Takes the terminal pictures for docs/USAGE-GUIDE.md.
// It runs the real program in an empty folder, so the pictures never lie.
//
// Usage: node scripts/screenshots.mjs path/to/ferrobreach
// Needs: npm package playwright. Only for the docs, never part of the tool.
import { spawnSync } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const { chromium } = createRequire(import.meta.url)("playwright");
const program = resolve(process.argv[2] ?? "target/debug/ferrobreach");
const images = join(dirname(fileURLToPath(import.meta.url)), "../docs/images");
const folder = mkdtempSync(join(tmpdir(), "ferrobreach-shots-"));

const shots = [
  ["m1-init", [["init", "--lab"]]],
  ["m1-allowed", [["check", "my-lab"]]],
  ["m1-refused", [["check", "example.com"], ["check", "my-lab", "--level", "active"]]],
  ["m1-log", [["log"]]],
  // These need the practice lab.
  ["m2-checks", [["checks"]]],
  ["m2-scan", [["scan", "my-lab", "--ports", "8081,16379"]]],
  ["m2-safe", [["scan", "my-lab", "--ports", "8082"]]],
  ["m2-choose", [["scan", "my-lab", "--only", "https", "--severity", "high"]]],
  ["m2-log", [["log", "--last", "6"]]],
];

const escape = (t) => t.replaceAll("&", "&amp;").replaceAll("<", "&lt;");
const browser = await chromium.launch();
const page = await browser.newPage({ deviceScaleFactor: 2, viewport: { width: 860, height: 600 } });

for (const [name, commands] of shots) {
  const text = commands.map((words) => {
    const run = spawnSync(program, words, { cwd: folder, encoding: "utf8" });
    if (run.error) throw run.error;
    return `<b>$ ferrobreach ${words.join(" ")}</b>\n${escape(run.stderr + run.stdout)}`;
  }).join("\n");
  await page.setContent(`<style>
    body { margin: 0; background: #1b1d23; }
    pre { display: inline-block; box-sizing: border-box; width: 860px; margin: 0; padding: 20px 24px;
          color: #d7dae0; font: 14px/1.6 Menlo, "DejaVu Sans Mono", monospace; white-space: pre-wrap; }
    b { color: #ffb27a; }
  </style><pre>${text.trimEnd()}</pre>`);
  await page.locator("pre").screenshot({ path: join(images, `${name}.png`) });
  console.log(`docs/images/${name}.png`);
}
await browser.close();
rmSync(folder, { recursive: true });
