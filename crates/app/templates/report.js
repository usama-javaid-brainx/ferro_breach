// Filters, search and copy buttons. The page also works without this script.
"use strict";

const findings = [...document.querySelectorAll(".finding")];
const search = document.getElementById("search");
const filters = [...document.querySelectorAll("[data-filter]")];
const nothing = document.getElementById("nothing");
let severity = "all";

function show() {
  const word = search.value.trim().toLowerCase();
  let count = 0;
  for (const finding of findings) {
    const fits = (severity === "all" || finding.dataset.severity === severity)
      && finding.textContent.toLowerCase().includes(word);
    finding.hidden = !fits;
    if (fits) count += 1;
  }
  nothing.hidden = count > 0;
  for (const button of filters) {
    button.setAttribute("aria-pressed", String(button.dataset.filter === severity));
  }
}

for (const button of filters) {
  button.addEventListener("click", () => {
    severity = button.dataset.filter;
    show();
  });
}
if (search) {
  document.querySelector(".tools").hidden = false;
  search.addEventListener("input", show);
  document.addEventListener("keydown", (event) => {
    if (event.key === "/" && document.activeElement !== search) {
      event.preventDefault();
      search.focus();
    }
  });
}

// Show one technology at a time, and remember it for the next problem.
function choose(name) {
  for (const how of document.querySelectorAll(".hows")) {
    const cards = [...how.querySelectorAll(".how")];
    const wanted = cards.find((card) => card.dataset.with === name);
    if (!wanted && how.dataset.ready) continue;
    how.dataset.ready = "yes";
    for (const card of cards) card.hidden = card !== (wanted ?? cards[0]);
    for (const tab of how.querySelectorAll(".tab")) {
      tab.setAttribute("aria-pressed", String(tab.dataset.with === (wanted ?? cards[0]).dataset.with));
    }
  }
}
for (const tabs of document.querySelectorAll(".tabs")) tabs.hidden = false;
for (const tab of document.querySelectorAll(".tab")) {
  tab.addEventListener("click", () => choose(tab.dataset.with));
}
choose("");

for (const box of document.querySelectorAll(".code")) {
  const button = document.createElement("button");
  button.type = "button";
  button.textContent = "Copy";
  button.addEventListener("click", async () => {
    const text = box.querySelector("code").textContent;
    try {
      await navigator.clipboard.writeText(text);
      button.textContent = "Copied";
    } catch {
      getSelection().selectAllChildren(box.querySelector("code"));
      button.textContent = "Selected, now press copy";
    }
    setTimeout(() => { button.textContent = "Copy"; }, 2000);
  });
  box.append(button);
}

// On paper, everything is open.
addEventListener("beforeprint", () => {
  for (const finding of findings) finding.open = true;
  for (const how of document.querySelectorAll(".how")) how.hidden = false;
});
addEventListener("afterprint", () => choose(""));
