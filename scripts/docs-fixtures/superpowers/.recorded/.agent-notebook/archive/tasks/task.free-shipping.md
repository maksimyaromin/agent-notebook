---
title: Free shipping
author: Alice Baker
agent: claude-code
assignee: Alice Baker
created: 2026-12-01
---
# Free shipping Implementation Plan

**Goal:** An order whose cart total reaches 50.00 ships free; a smaller order pays 4.99.

**Architecture:** One pure function beside `total()` in `src/cart.js`; the caller passes it the discounted total.

**Tech Stack:** Node ESM, `node --test`.

**Spec:** the design note of this task.

## Global Constraints
- Amounts are integer cents: threshold 5000, fee 499.
- One function and its test.

## Review Focus
- Exactly 5000 ships free; 4999 pays 499 (pinned by the test).
- A total brought under 5000 by a discount pays (the input is the output of `total()`).

### Task 1: shippingCents
**Files:** Modify `src/cart.js`; test `src/cart.test.js`.
**Interfaces:** Produces `shippingCents(totalCents: number): number`.

- [x] Write the failing test: `shippingCents(4999) === 499`, `shippingCents(5000) === 0`, `shippingCents(5001) === 0`
- [x] Run `node --test`; expect FAIL
- [x] Implement `shippingCents`
- [x] Run `node --test`; expect PASS
- [x] Commit
- 2026-12-01 Alice Baker/claude-code: Implemented and tested; awaiting final review
- 2026-12-01 Alice Baker/claude-code: done: shippingCents added and tested on branch free-shipping, kept unmerged; 'after discount' reading awaits the user's confirmation
- 2026-12-01 Alice Baker/claude-code: merging free-shipping into main locally, as the user asked; the 'after discount' reading is still unconfirmed
