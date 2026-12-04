---
title: shippingCents takes the discounted cart total in cents
author: Alice Baker
agent: claude-code
created: 2026-12-01
task: task.free-shipping
paths:
  - path: src/shipping.js#L1-L3
    checksum: 1582c6d68885dee6
links:
  - specs/001-free-shipping/research.md
---
It takes what total() returns, so the free shipping threshold (5000 cents) applies after the discount, and shipping does not depend on the shape of cart lines. Below the threshold the charge is 499 cents. Considered taking lines and a discount and calling total(): couples shipping to the cart.
