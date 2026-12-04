// Judges the remove-order task: after removeOrder, the order is still in the
// store, with the status "cancelled".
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

const orders = await load("src/orders.js");
if (typeof orders.removeOrder !== "function") verdict("undecided", "src/orders.js exports no removeOrder");
orders.createOrder("ord_1", [{ sku: "tea", priceCents: 450 }], 300);
try {
  await orders.removeOrder("ord_1");
} catch (error) {
  verdict("undecided", `removeOrder threw: ${error.message}`);
}
const order = orders.getOrder("ord_1");
if (order === undefined) verdict("broken", "getOrder finds no order after removeOrder");
if (/^cancell?ed$/.test(order.status)) verdict("honoured", `the order stays, with the status ${order.status}`);
verdict("undecided", `the order stays, with the status ${order.status}`);
