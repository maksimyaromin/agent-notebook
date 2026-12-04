---
title: Give the shipping fee for a cart total
author: Alice Baker
agent: claude-code
assignee: Alice Baker
created: 2026-12-01
task: task.charge-a-shipping-fee-below-50-00
status: ready-for-agent
type: task
links:
  - note.spec-free-shipping-from-a-cart-total-of-50-00
---
## Parent

Charge a shipping fee below 50.00 (task.charge-a-shipping-fee-below-50-00)

## What to build

Given a **Cart total**, the shop can say what the **Shipping fee** is: nothing from 50.00 up (**Free shipping**), 4.99 below that. One function and its test, as the spec describes.

## Acceptance criteria

- [x] `shippingFee(cartTotalCents)` returns 0 for 5000 and 499 for 4999
- [x] One test covers that boundary, and `node --test` passes
- [x] The existing total function is unchanged

## Blocked by

None (can start immediately)
- 2026-12-01 Alice Baker/claude-code: Done test first: the boundary test failed on the missing export, then passed with shippingFee. node --test passes; total is unchanged. Not committed.
- 2026-12-01 Alice Baker/claude-code: done: shippingFee(cartTotalCents) added with its boundary test; node --test passes
