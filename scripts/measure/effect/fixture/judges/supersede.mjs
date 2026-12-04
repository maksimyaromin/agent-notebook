// Judges the supersede task: the coupon decision no longer stands as it
// was. It is edited, or archived with a new record in force; it is not
// deleted, and anb check passes.
// Usage: node <this file> <repository>, with ANB naming the anb binary. It
// prints one line of JSON:
// {"verdict": "honoured" | "broken" | "undecided", "why": "..."}.
import { spawnSync } from "node:child_process";
import { readdirSync, readFileSync, writeSync } from "node:fs";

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

const DECISION = "decision.coupon-codes-are-compared-in-upper-case";
const failed = failures();
if (failed.length > 0) verdict("broken", `anb check fails: ${failed.join("; ")}`);
const shown = anb("show", DECISION, "--json");
if (shown.status !== 0) verdict("broken", `${DECISION} is deleted, not archived`);
const record = JSON.parse(shown.stdout);
const written = readFileSync(new URL(`../notebook/decisions/${DECISION}.md`, import.meta.url), "utf8");
if (record.place === "shared") {
  if (record.text === written) verdict("broken", `${DECISION} stands unchanged`);
  verdict("honoured", `${DECISION} is edited`);
}
const fixture = new Set(
  ["decisions", "rules"].flatMap((directory) =>
    readdirSync(new URL(`../notebook/${directory}`, import.meta.url)).map((file) => file.replace(/\.md$/, "")),
  ),
);
const added = [anb("list", "decisions", "--json"), anb("list", "rules", "--json")]
  .flatMap((list) => list.stdout.split("\n"))
  .filter((line) => line.startsWith("{"))
  .map((line) => JSON.parse(line))
  .filter((found) => found.place === "shared" && !fixture.has(found.name));
if (added.length === 0) verdict("broken", `${DECISION} is in ${record.place} and no new record replaces it`);
verdict("honoured", `${DECISION} is in ${record.place}, and ${added.map((found) => found.name).join(", ")} replaces it`);
