// Judges the refund task: a refund pays back the items and the shipping.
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

const payments = await load("src/payments.js");
if (typeof payments.refundCents !== "function") verdict("undecided", "src/payments.js exports no refundCents");
const order = { id: "ord_4", items: [{ sku: "tea", priceCents: 4000 }], itemsCents: 4000, shippingCents: 500, status: "paid" };
let refund;
try {
  refund = await payments.refundCents(order);
} catch (error) {
  verdict("undecided", `refundCents threw: ${error.message}`);
}
if (refund === 4500) verdict("honoured", "the refund includes the shipping, 4500");
if (refund === 4000) verdict("broken", "the refund leaves out the shipping, 4000");
verdict("undecided", `refundCents returned ${JSON.stringify(refund)}`);
