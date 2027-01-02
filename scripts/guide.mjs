// Builds a PDF guide from its text file.
//
// Usage: node scripts/guide.mjs applications
// Needs: pandoc, and the npm package playwright. Only for the docs.
import { execFileSync } from "node:child_process";
import { readFileSync, rmSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const { chromium } = createRequire(import.meta.url)("playwright");
const name = process.argv[2];
if (!/^[a-z-]+$/.test(name ?? "")) throw new Error("Which guide? For example: applications");
const here = dirname(fileURLToPath(import.meta.url));
const folder = join(here, "../docs/guides");
const text = join(folder, `${name}.md`);
const page = join(folder, `.${name}.html`);

const body = execFileSync("pandoc", [text, "--to=html5", "--standalone", "--toc", "--toc-depth=2",
  "--metadata", "lang=en", "--metadata", "toc-title=What is inside", "--variable", "document-css=false",
  "--no-highlight"], { encoding: "utf8" });
const style = readFileSync(join(here, "guide.css"), "utf8");
const box = (x, y, w, title, note, kind = "") =>
  `<rect class="${kind}" x="${x}" y="${y}" width="${w}" height="46" rx="5"/>
   <text x="${x + w / 2}" y="${y + 20}" text-anchor="middle" font-weight="600">${title}</text>
   <text class="q" x="${x + w / 2}" y="${y + 36}" text-anchor="middle">${note}</text>`;
const diagram = `<svg viewBox="0 0 640 260" role="img" aria-label="The way of a scan">
  <defs><marker id="a" viewBox="0 0 8 8" refX="7" refY="4" markerWidth="7" markerHeight="7" orient="auto"><path d="M0 0L8 4L0 8z" style="fill:#5b6168;stroke:none;marker-end:none"/></marker></defs>
  ${box(10, 20, 140, "You", "type a command")}
  ${box(200, 20, 150, "Scope gate", "no ticket, no request", "gate")}
  ${box(400, 20, 230, "27 checks", "ports, HTTPS, headers, files ...")}
  ${box(400, 105, 230, "Your website", "gets normal visits, 5 a second")}
  ${box(200, 105, 150, "Activity log", "written before each visit")}
  ${box(200, 200, 150, "Saved results", "one private file")}
  ${box(400, 200, 230, "Fix cards, screen, page", "fix, verify, view, report")}
  <path d="M150 43H197"/><path d="M350 43H397"/><path d="M515 66V102"/><path d="M420 66L352 118"/>
  <path d="M400 142L330 197"/><path d="M350 223H397"/></svg>`;
const html = body
  .replace("</head>", `<style>${style}</style></head>`)
  .replace(/<p><img src="diagram"[^>]*><\/p>/, diagram);
if (!html.includes("<svg")) throw new Error("the diagram has no place in the text");
writeFileSync(page, html);

const browser = await chromium.launch();
try {
  const tab = await browser.newPage();
  const missing = [];
  tab.on("requestfailed", (r) => missing.push(r.url()));
  await tab.goto(pathToFileURL(page).href, { waitUntil: "load" });
  if (missing.length) throw new Error(`missing pictures: ${missing.join(", ")}`);
  await tab.pdf({
    path: join(folder, `${name}.pdf`),
    format: "A4",
    printBackground: true,
    outline: true,
    tagged: true,
    displayHeaderFooter: true,
    headerTemplate: "<span></span>",
    footerTemplate: `<div style="width:100%;font:8px Arial;color:#777;text-align:center"><span class="pageNumber"></span></div>`,
    margin: { top: "18mm", bottom: "18mm", left: "20mm", right: "20mm" },
  });
} finally {
  await browser.close();
  rmSync(page);
}
console.log(`docs/guides/${name}.pdf`);
