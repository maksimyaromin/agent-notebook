---
title: The free shipping threshold applies to the cart total after discount
author: Alice Baker
agent: claude-code
created: 2026-12-01
task: task.add-free-shipping
paths:
  - path: src/cart.js#L10-L12
    checksum: 1badfc0be145427f
---
The cart total is what total returns. The subtotal before discount was rejected because total would have to expose it. The caller passes the result of total to shipping.
