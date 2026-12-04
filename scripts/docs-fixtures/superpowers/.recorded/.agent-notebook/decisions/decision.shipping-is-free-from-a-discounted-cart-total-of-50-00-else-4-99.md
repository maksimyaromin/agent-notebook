---
title: Shipping is free from a discounted cart total of 50.00, else 4.99
author: Alice Baker
agent: claude-code
created: 2026-12-01
task: task.free-shipping
paths:
  - path: src/cart.js#L10-L12
    checksum: 1582c6d68885dee6
---
shippingCents takes the total after discount, in integer cents (the result of total()). Exactly 5000 ships free; below that the fee is 499. Reading 'cart total' as after discount was the agent's call; the user did not confirm it.
