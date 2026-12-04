---
title: Free shipping design
author: Alice Baker
agent: claude-code
created: 2026-12-01
task: task.free-shipping
---
Intent: an order whose cart total reaches 50.00 ships free; a smaller order pays 4.99. One function and its test.

Non-goals: configurable rates, checkout wiring.

Approaches:
- A (picked): `shippingCents(totalCents)` in `src/cart.js`; one pure rule, the caller passes the result of `total()`.
- B: take lines and discount and call `total()` inside; ties shipping to the total's calculation.
- C: configurable threshold and fee; not asked for.

Agent's calls, not confirmed by the user (who said to take the recommended option): "cart total" is the total after discount; amounts are integer cents; exactly 5000 ships free.
