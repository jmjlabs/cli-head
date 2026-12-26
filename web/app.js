import init, { run_head } from "./pkg/cli_head.js";

const statusEl = document.getElementById("wasmStatus");
const terminalEl = document.getElementById("terminalOut");
const cmdBadge = document.getElementById("cmdBadge");
const modeEl = document.getElementById("modeSel");
const countEl = document.getElementById("countInput");
const inputEl = document.getElementById("inputText");
let ready = false;

function run() {
  if (!ready) return;
  const n = Math.max(0, Number(countEl.value) || 0);
  const byBytes = modeEl.value === "bytes";
  cmdBadge.textContent = byBytes ? `cli-head -c ${n}` : `cli-head -n ${n}`;
  terminalEl.textContent = run_head(inputEl.value, n, byBytes);
}

modeEl.addEventListener("change", run);
countEl.addEventListener("input", run);
inputEl.addEventListener("input", run);
document.getElementById("runBtn").addEventListener("click", run);

init().then(() => {
  ready = true;
  statusEl.textContent = "Rust WASM Ready";
  statusEl.classList.add("ready");
  run();
}).catch((err) => {
  statusEl.textContent = "WASM Load Error";
  terminalEl.textContent = String(err);
});
