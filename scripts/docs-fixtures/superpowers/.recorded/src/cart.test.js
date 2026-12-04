import { test } from "node:test";
import assert from "node:assert/strict";
import { shippingCents, total } from "./cart.js";

test("a discount is taken from the subtotal", () => {
  assert.equal(total([{ priceCents: 1000, quantity: 2 }], 10), 1800);
});

test("shipping is free once the total reaches 50.00, and 4.99 below that", () => {
  assert.equal(shippingCents(4999), 499);
  assert.equal(shippingCents(5000), 0);
  assert.equal(shippingCents(5001), 0);
});
