import { test } from "node:test";
import assert from "node:assert/strict";
import { total } from "./cart.js";

test("a discount is taken from the subtotal", () => {
  assert.equal(total([{ priceCents: 1000, quantity: 2 }], 10), 1800);
});
