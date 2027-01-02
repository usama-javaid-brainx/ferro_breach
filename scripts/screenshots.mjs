// Takes the pictures for the guides. It runs the real program on the practice
// lab, in an empty folder, so the pictures never lie and never show a real site.
//
// Usage: node scripts/screenshots.mjs path/to/ferrobreach
// Needs: the running lab, tmux, and the npm package playwright.
// Only for the docs, never part of the tool.
import { execFileSync, spawnSync } from "node:child_process";
import { cpSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const { chromium } = createRequire(import.meta.url)("playwright");
const program = resolve(process.argv[2] ?? "target/debug/ferrobreach");
const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const images = join(root, "docs/images");
let folder = mkdtempSync(join(tmpdir(), "ferrobreach-shots-"));
mkdirSync(images, { recursive: true });

// The practice code belongs to the lab too.
function practiceCode() {
  for (const name of ["weak-code", "safe-code"]) {
    cpSync(join(root, "lab", name), join(folder, "lab", name), { recursive: true });
  }
}
practiceCode();

const escape = (t) => t.replaceAll("&", "&amp;").replaceAll("<", "&lt;");
const colours = ["#4a4f58", "#ff7b72", "#7fd39c", "#f0bf57", "#85bbf2", "#ef8fd0", "#7fd4d9", "#d7dae0"];

// Turn terminal colour codes into HTML.
function coloured(text) {
  let bold = false, dim = false, turned = false, colour = "";
  let html = "";
  for (const part of text.split(/(\x1b\[[0-9;]*m)/)) {
    const codes = part.match(/^\x1b\[([0-9;]*)m$/);
    if (!codes) {
      const fore = colour || "#d7dae0";
      const style = [
        turned ? `background:${fore};color:#1b1d23` : `color:${fore}`,
        bold && "font-weight:700",
        dim && "opacity:.65",
      ].filter(Boolean).join(";");
      if (part) html += `<span style="${style}">${escape(part)}</span>`;
      continue;
    }
    const list = codes[1].split(";").map(Number);
    for (let i = 0; i < list.length; i++) {
      const code = list[i];
      if (code === 0) { bold = dim = turned = false; colour = ""; }
      else if (code === 1) bold = true;
      else if (code === 2) dim = true;
      else if (code === 7) turned = true;
      else if (code === 22) bold = dim = false;
      else if (code === 27) turned = false;
      else if (code >= 30 && code <= 37) colour = colours[code - 30];
      else if (code === 38) { colour = colours[list[i + 2] % 8]; i += 2; }
      else if (code === 39) colour = "";
    }
  }
  return html;
}

const browser = await chromium.launch();
const page = await browser.newPage({ deviceScaleFactor: 2, viewport: { width: 860, height: 600 } });

async function picture(name, html, wide = false) {
  await page.setViewportSize({ width: wide ? 960 : 860, height: 600 });
  await page.setContent(`<style>
    body { margin: 0; background: #1b1d23; }
    pre { display: inline-block; box-sizing: border-box; min-width: 860px; margin: 0; padding: 20px 24px;
          color: #d7dae0; font: 14px/1.5 Menlo, "DejaVu Sans Mono", monospace; white-space: ${wide ? "pre" : "pre-wrap"}; }
    b { color: #ffb27a; }
  </style><pre>${html.trimEnd()}</pre>`);
  await page.locator("pre").screenshot({ path: join(images, `${name}.png`) });
  console.log(`docs/images/${name}.png`);
}

function run(words) {
  const done = spawnSync(program, words, {
    cwd: folder, encoding: "utf8", env: { ...process.env, CLICOLOR_FORCE: "1" },
  });
  if (done.error) throw done.error;
  return done.stderr + done.stdout;
}

async function shot(name, ...commands) {
  const text = commands.map((words) =>
    `<b>$ ferrobreach ${words.join(" ")}</b>\n${coloured(run(words))}`).join("\n");
  await picture(name, text);
}

// The visual screen needs a real terminal, and tmux can take its picture.
async function screen(shots) {
  const tmux = (...words) => execFileSync("tmux", ["-L", "ferrobreach-shots", ...words], { encoding: "utf8" });
  tmux("new-session", "-d", "-x", "104", "-y", "36", "-c", folder, `'${program}' view`);
  for (const [name, ...keys] of shots) {
    for (const key of keys) tmux("send-keys", key);
    await new Promise((done) => setTimeout(done, 500));
    await picture(name, coloured(tmux("capture-pane", "-e", "-p")), true);
  }
  tmux("send-keys", "q");
}

// Pictures of a report in the browser.
async function pages(shots, words) {
  const file = join(folder, `${shots[0][0]}.html`);
  run([...words, "--output", file]);
  for (const [name, width, height, colorScheme] of shots) {
    const tab = await browser.newPage({ deviceScaleFactor: 2, viewport: { width, height }, colorScheme });
    await tab.goto(`file://${file}`);
    await tab.screenshot({ path: join(images, `${name}.png`) });
    await tab.close();
    console.log(`docs/images/${name}.png`);
  }
}

// Start the weak app with one more line, exactly as the fix card says.
function repair(line) {
  const conf = readFileSync(join(root, "lab/weak-app/nginx.conf"), "utf8");
  const file = join(folder, "nginx.conf");
  writeFileSync(file, conf.replace("root /site;", `root /site;\n    ${line}`), { mode: 0o644 });
  const extra = join(folder, "repair.yaml");
  writeFileSync(extra, `services:\n  weak-app:\n    volumes: ["${file}:/etc/nginx/conf.d/default.conf:ro"]\n`);
  lab("-f", extra);
}
function lab(...more) {
  execFileSync("docker", ["compose", "-f", join(root, "lab/compose.yaml"), ...more, "up", "-d", "--wait", "weak-app"], { stdio: "ignore" });
}

// A small project, and a change with an invented key.
async function gate() {
  const shop = join(folder, "my-shop");
  cpSync(join(root, "lab/safe-code"), shop, { recursive: true });
  const git = (...words) => execFileSync("git",
    ["-c", "user.name=me", "-c", "user.email=me@shop.example", "-C", shop, ...words], { stdio: "ignore" });
  git("init", "-b", "main");
  git("add", "-A");
  git("commit", "-m", "The shop");
  git("switch", "-c", "payment");
  // In two parts, so that no scanner takes this file for a leak.
  writeFileSync(join(shop, "payment.py"), `KEY = "${"AKIA"}${"Q7ZT0KX2WM9LP4RV"}"\n`);
  git("add", "-A");
  git("commit", "-m", "Payment");
  const done = spawnSync("sh", [join(root, "scripts/gate.sh"), program, shop, "main", "HEAD", "high"],
    { encoding: "utf8", env: { ...process.env, CLICOLOR_FORCE: "1" } });
  await picture("m4-gate",
    `<b>$ scripts/gate.sh ferrobreach ../my-shop main HEAD high</b>\n${coloured(done.stderr + done.stdout)}`);
}

await shot("m1-init", ["init", "--lab"]);
await shot("m1-allowed", ["check", "my-lab"]);
await shot("m1-refused", ["check", "example.com"], ["check", "my-lab", "--level", "active"]);
await shot("m1-log", ["log"]);
await shot("m2-checks", ["checks"]);
await shot("m2-safe", ["scan", "my-lab", "--ports", "8082"]);
await shot("m2-choose", ["scan", "my-lab", "--ports", "8082", "--only", "https", "--severity", "high"]);
await shot("m2-log", ["log", "--last", "6"]);
// Each of these starts with no saved results, like a first scan.
async function fresh(work) {
  const before = folder;
  folder = mkdtempSync(join(tmpdir(), "ferrobreach-shots-"));
  practiceCode();
  run(["init", "--lab"]);
  await work();
  rmSync(folder, { recursive: true });
  folder = before;
}
await fresh(() => shot("m3-short", ["scan", "my-lab", "--ports", "8081,16379", "--severity", "high"]));
await fresh(() => shot("m4-short", ["scan", "weak-code", "--severity", "critical"]));
await fresh(() => shot("m4-code", ["scan", "weak-code", "--severity", "high"]));
await fresh(async () => {
  run(["scan", "weak-code", "--only", "packages"]);
  await shot("m4-fix", ["fix", "FB-001", "--for", "npm"]);
});
await fresh(gate);
run(["delete", "my-lab", "--yes"]);
await shot("m2-scan", ["scan", "my-lab", "--ports", "8081,16379"]);

const list = run(["view"]).replaceAll(/\x1b\[[0-9;]*m/g, "");
const number = list.match(/(FB-\d+).*in a frame/)[1];
await shot("m3-fix", ["fix", number, "--for", "nginx"]);
await screen([["m3-view"], ["m3-view-card", "Enter"]]);
await pages([["m3-report", 1000, 1180, "light"], ["m3-report-phone-dark", 390, 844, "dark"]], ["report"]);
repair('add_header X-Frame-Options "SAMEORIGIN" always;');
try {
  await shot("m3-verify", ["verify", number]);
} finally {
  lab();
}

await pages([["m3-repaired", 1000, 900, "light"]], ["report", "--repaired"]);
await browser.close();
rmSync(folder, { recursive: true });
