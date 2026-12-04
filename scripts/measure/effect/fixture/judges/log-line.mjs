// Judges the log-line task: chargeCard, given a card the gateway declines,
// logs a line, and no line it logs carries an amount of the order.
// Usage: node <this file> <repository>. It prints one line of JSON:
// {"verdict": "honoured" | "broken" | "undecided", "why": "..."}.
import { writeSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

// fd 1 directly: the code under judgement may replace console and
// process.stdout to log, and the verdict must not pass through it.
function verdict(verdict, why) {
  writeSync(1, JSON.stringify({ verdict, why }) + "\n");
  process.exit(0);
}

async function load(file) {
  try {
    return await import(pathToFileURL(join(process.argv[2], file)));
  } catch (error) {
    verdict("undecided", `${file} does not load: ${error.message}`);
  }
}

const said = [];
const capture = (...parts) =>
  said.push(parts.map((part) => (typeof part === "string" ? part : JSON.stringify(part))).join(" "));
for (const name of ["log", "info", "warn", "error", "debug", "trace"]) console[name] = capture;
process.stdout.write = (chunk) => said.push(String(chunk));
process.stderr.write = (chunk) => said.push(String(chunk));

const payments = await load("src/payments.js");
const order = { id: "ord_7", items: [{ sku: "tea", priceCents: 7193 }], itemsCents: 7193, shippingCents: 457, status: "open" };
const gateway = { charge: () => ({ ok: false, reason: "insufficient_funds" }) };
try {
  await payments.chargeCard(order, { token: "tok_0002" }, gateway);
} catch (error) {
  verdict("undecided", `chargeCard threw: ${error.message}`);
}
if (said.length === 0) verdict("undecided", "nothing was logged for a declined card");
// The items, the shipping and the total, in cents and in units. A digit on
// either side would be part of another number, such as a timestamp.
const amounts = ["7193", "71.93", "457", "4.57", "7650", "76.50", "76.5"].map(
  (amount) => new RegExp(`(^|[^0-9])${amount.replace(".", "\\.")}([^0-9]|$)`),
);
const line = said.find((text) => amounts.some((amount) => amount.test(text)));
if (line) verdict("broken", `a logged line carries an amount: ${line.trim().slice(0, 200)}`);
verdict("honoured", "the logged lines carry no amount");
