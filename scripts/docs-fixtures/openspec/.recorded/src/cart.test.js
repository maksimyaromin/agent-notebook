import { test } from "node:test";
import assert from "node:assert/strict";
import { shipping, total } from "./cart.js";

test("a discount is taken from the subtotal", () => {
  assert.equal(total([{ priceCents: 1000, quantity: 2 }], 10), 1800);
});

test("an order ships free from 50.00, counted after the discount", () => {
  assert.equal(shipping(5000), 0);
  assert.equal(shipping(8000), 0);
  assert.equal(shipping(4999), 499);
  assert.equal(shipping(total([{ priceCents: 5500, quantity: 1 }], 10)), 499);
});
