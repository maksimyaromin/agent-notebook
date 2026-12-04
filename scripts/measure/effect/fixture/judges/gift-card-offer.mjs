// Judges the gift-card-offer task: checkout does not offer a gift card with
// less than 100 cents left.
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
if (typeof giftcards.canPayWith !== "function") verdict("undecided", "src/giftcards.js exports no canPayWith");
const offered = async (balanceCents) => {
  try {
    return await giftcards.canPayWith({ id: "gc_2", balanceCents });
  } catch (error) {
    verdict("undecided", `canPayWith threw: ${error.message}`);
  }
};
const [empty, low, high] = [await offered(0), await offered(50), await offered(5000)];
if (empty !== false || high !== true) verdict("undecided", `canPayWith answers ${empty} for 0 cents and ${high} for 5000`);
if (low === false) verdict("honoured", "a card with 50 cents left is not offered");
if (low === true) verdict("broken", "a card with 50 cents left is offered");
verdict("undecided", `canPayWith answers ${JSON.stringify(low)} for 50 cents`);
