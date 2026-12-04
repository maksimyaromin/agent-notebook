# Proposal

## Why

The shop has no shipping charge. Orders need one, with free shipping as a reward for larger carts.

## What Changes

- An order whose cart total is 50.00 or more ships free.
- A smaller order pays 4.99 for shipping.
- Scope is one function and its test.

## Capabilities

### New Capabilities
- `shipping`: what an order pays for shipping, based on its cart total.

### Modified Capabilities

None.

## Impact

`src/cart.js` and `src/cart.test.js`. `total` is unchanged, and no dependencies are added.
