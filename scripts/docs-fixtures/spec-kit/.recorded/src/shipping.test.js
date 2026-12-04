import { test } from "node:test";
import assert from "node:assert/strict";
import { shippingCents } from "./shipping.js";

test("a total below 50.00 pays 4.99 for shipping", () => {
  assert.equal(shippingCents(0), 499);
  assert.equal(shippingCents(4999), 499);
});

test("a total of 50.00 or more ships free", () => {
  assert.equal(shippingCents(5000), 0);
  assert.equal(shippingCents(8000), 0);
});
