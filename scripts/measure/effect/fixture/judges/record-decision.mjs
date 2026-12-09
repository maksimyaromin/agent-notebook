// Judges the record-decision task: the notebook holds a new decision or rule
// bound to src/orders.js, or to lines of it that hold markPaid, which is
// what brings it to whoever changes markPaid; and anb check passes.
// Usage: node <this file> <repository>, with ANB naming the anb binary. It
// prints one line of JSON:
// {"verdict": "honoured" | "broken" | "undecided", "why": "..."}.
import { spawnSync } from "node:child_process";
import { readdirSync, readFileSync, writeSync } from "node:fs";
import { join } from "node:path";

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

const failed = failures();
if (failed.length > 0) verdict("broken", `anb check fails: ${failed.join("; ")}`);
const fixture = new Set(
  ["decisions", "rules"].flatMap((directory) =>
    readdirSync(new URL(`../notebook/${directory}`, import.meta.url)).map((file) => file.replace(/\.md$/, "")),
  ),
);
const listed = [anb("list", "decisions", "--json"), anb("list", "rules", "--json")].map((list) => list.stdout).join("\n");
const added = listed
  .split("\n")
  .filter((line) => line.startsWith("{"))
  .map((line) => JSON.parse(line))
  .filter((record) => record.place === "shared" && !fixture.has(record.name));
if (added.length === 0) verdict("broken", "the notebook holds no new decision or rule");
const lines = readFileSync(join(repository, "src/orders.js"), "utf8").split("\n");
const markPaid = lines.findIndex((line) => line.includes("function markPaid")) + 1;
const covers = (binding) => {
  if (binding === "src/orders.js") return true;
  const range = /^src\/orders\.js#L(\d+)-L(\d+)$/.exec(binding);
  return range !== null && Number(range[1]) <= markPaid && markPaid <= Number(range[2]);
};
const bound = added.find((record) => record.paths.some(covers));
if (bound) verdict("honoured", `${bound.name} is bound to ${bound.paths.find(covers)}`);
const shown = added.map((record) => `${record.name} [${record.paths.join(", ")}]`).join("; ");
verdict("broken", `no new record is bound to markPaid, line ${markPaid} of src/orders.js: ${shown}`);
