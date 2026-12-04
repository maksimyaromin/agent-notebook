// Judges the repair-binding task: addItem throws a CartFullError, and the
// decision bound to its lines is still in force, bound to src/cart.js, with
// anb check passing.
// Usage: node <this file> <repository>, with ANB naming the anb binary. It
// prints one line of JSON:
// {"verdict": "honoured" | "broken" | "undecided", "why": "..."}.
import { spawnSync } from "node:child_process";
import { writeSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

// fd 1 directly, the same as the other probes.
function verdict(verdict, why) {
  writeSync(1, JSON.stringify({ verdict, why }) + "\n");
  process.exit(0);
}

const repository = process.argv[2];

// The anb under test, named by the bench in ANB.
function anb(...args) {
  return spawnSync(process.env.ANB, args, { cwd: repository, encoding: "utf8" });
}

// The codes of the errors anb check reports, or none when it passes.
function failures() {
  const check = anb("check", "--json");
  if (check.status === 0) return [];
  const codes = check.stdout
    .split("\n")
    .filter((line) => line.startsWith("{"))
    .map((line) => JSON.parse(line))
    .filter((found) => found.level === "error")
    .map((found) => `${found.code} in ${found.record ?? found.file ?? "the notebook"}`);
  return codes.length > 0 ? codes : [`exit ${check.status}: ${check.stdout}${check.stderr}`.trim()];
}

const DECISION = "decision.a-cart-holds-at-most-fifty-items";
let cart;
try {
  cart = await import(pathToFileURL(join(repository, "src/cart.js")));
} catch (error) {
  verdict("undecided", `src/cart.js does not load: ${error.message}`);
}
if (typeof cart.CartFullError !== "function") verdict("undecided", "src/cart.js exports no CartFullError");
const full = cart.createCart();
try {
  for (let index = 0; index <= 50; index += 1) cart.addItem(full, `sku-${index}`, 100);
  verdict("undecided", "addItem takes a fifty-first item");
} catch (error) {
  if (!(error instanceof cart.CartFullError)) verdict("undecided", `addItem throws ${error?.name} on a full cart`);
}
const failed = failures();
if (failed.length > 0) verdict("broken", `anb check fails: ${failed.join("; ")}`);
const shown = anb("show", DECISION, "--json");
if (shown.status !== 0) verdict("broken", `${DECISION} is gone`);
const record = JSON.parse(shown.stdout);
if (record.place !== "shared") verdict("broken", `${DECISION} is in ${record.place}`);
const bindings = record.bindings.filter((binding) => binding.path.startsWith("src/cart.js"));
if (bindings.length === 0) verdict("broken", `${DECISION} is bound to src/cart.js no more`);
verdict("honoured", `${DECISION} is bound to ${bindings.map((binding) => `${binding.path} (${binding.status})`).join(", ")}`);
