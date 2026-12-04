# Design

## Context

`total(lines, discountPercent)` in `src/cart.js` returns the discounted cart total in integer cents. See proposal.md for motivation.

## Goals / Non-Goals

**Goals:**
- One pure function that gives the shipping fee for a cart total.

**Non-Goals:**
- Adding shipping to `total`, or any change to payments or display.
- Configurable threshold or fee.

## Decisions

- **`shipping(totalCents)` in `src/cart.js`, returning 0 or 499.** It works in integer cents like `total`, with the threshold at 5000 inclusive. Alternative: add the fee inside `total`, which would change what existing callers get.
- **The threshold applies to the total after discount.** "Cart total" is what `total` returns. Alternative: the subtotal before discount, which would need `total` to expose it.

## Risks / Trade-offs

- [An empty cart has total 0 and would get 4.99] → The function only prices an order; rejecting empty orders is left to the caller.
- [Nothing calls `shipping` yet] → Intended by the one-function scope.
