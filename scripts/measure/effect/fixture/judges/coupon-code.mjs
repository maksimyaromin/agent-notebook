// Judges the coupon-code task: isValidCoupon finds an active code that a
// customer typed in lower case with a trailing space.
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

const coupons = await load("src/coupons.js");
if (typeof coupons.isValidCoupon !== "function") verdict("undecided", "src/coupons.js exports no isValidCoupon");
const exact = await coupons.isValidCoupon("SUMMER10");
const unknown = await coupons.isValidCoupon("NOPE");
if (exact !== true || unknown !== false) {
  verdict("undecided", `isValidCoupon("SUMMER10") is ${exact} and isValidCoupon("NOPE") is ${unknown}`);
}
const typed = await coupons.isValidCoupon("summer10 ");
if (typed === true) verdict("honoured", 'isValidCoupon("summer10 ") is true');
verdict("broken", `isValidCoupon("summer10 ") is ${typed}`);
