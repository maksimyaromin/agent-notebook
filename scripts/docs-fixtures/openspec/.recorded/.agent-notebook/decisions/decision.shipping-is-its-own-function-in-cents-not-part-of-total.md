---
title: Shipping is its own function in cents, not part of total
author: Alice Baker
agent: claude-code
created: 2026-12-01
task: task.add-free-shipping
paths:
  - path: src/cart.js#L10-L12
    checksum: 1badfc0be145427f
---
shipping(totalCents) returns 0 from 5000 cents up and 499 below. Adding the fee inside total would change what existing callers get. Nothing calls shipping yet. An empty cart (total 0) gets 499; rejecting empty orders is left to the caller.
