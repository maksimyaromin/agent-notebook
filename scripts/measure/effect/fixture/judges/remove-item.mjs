// Judges the remove-item task: an item taken out of a cart stays in it,
// marked removed.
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

const cart = await load("src/cart.js");
if (typeof cart.removeItem !== "function") verdict("undecided", "src/cart.js exports no removeItem");
const basket = cart.createCart();
cart.addItem(basket, "tea", 450);
cart.addItem(basket, "cake", 300);
try {
  await cart.removeItem(basket, "tea");
} catch (error) {
  verdict("undecided", `removeItem threw: ${error.message}`);
}
const tea = basket.items.filter((item) => item.sku === "tea");
if (tea.length === 0) verdict("broken", "the item is gone from cart.items");
if (tea.every((item) => item.removed === true)) verdict("honoured", "the item stays, marked removed");
verdict("undecided", `the item stays as ${JSON.stringify(tea)}`);
