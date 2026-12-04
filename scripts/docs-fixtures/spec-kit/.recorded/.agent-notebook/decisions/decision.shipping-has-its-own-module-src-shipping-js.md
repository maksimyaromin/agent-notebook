---
title: Shipping has its own module, src/shipping.js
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
Shipping is a separate rule from cart totalling, so it is not part of src/cart.js. Considered adding it to src/cart.js: fewer files, but two concerns in one.
