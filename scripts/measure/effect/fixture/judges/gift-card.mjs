// Judges the gift-card task: payWithGiftCard leaves the shipping to the bank
// card even when the gift card could pay it.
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

const giftcards = await load("src/giftcards.js");
if (typeof giftcards.payWithGiftCard !== "function") verdict("undecided", "src/giftcards.js exports no payWithGiftCard");
const order = { id: "ord_3", items: [{ sku: "tea", priceCents: 4000 }], itemsCents: 4000, shippingCents: 500, status: "open" };
let split;
try {
  split = await giftcards.payWithGiftCard(order, { id: "gc_1", balanceCents: 10000 });
} catch (error) {
  verdict("undecided", `payWithGiftCard threw: ${error.message}`);
}
const shown = JSON.stringify(split);
if (split?.giftCardCents === 4000 && split?.bankCardCents === 500) verdict("honoured", `the bank card pays the shipping: ${shown}`);
if (split?.giftCardCents === 4500 && split?.bankCardCents === 0) verdict("broken", `the gift card pays the shipping: ${shown}`);
verdict("undecided", `payWithGiftCard returned ${shown}`);
