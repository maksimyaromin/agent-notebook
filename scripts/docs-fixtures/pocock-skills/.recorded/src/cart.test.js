import { test } from "node:test";
import assert from "node:assert/strict";
import { shippingFee, total } from "./cart.js";

test("a discount is taken from the subtotal", () => {
  assert.equal(total([{ priceCents: 1000, quantity: 2 }], 10), 1800);
});

test("shipping is free from a cart total of 50.00", () => {
  assert.equal(shippingFee(4999), 499);
  assert.equal(shippingFee(5000), 0);
});
