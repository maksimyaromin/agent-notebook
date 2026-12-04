---
title: A cart holds at most fifty items
author: Alice Baker
created: 2026-09-18
tags: checkout
paths:
  - path: src/cart.js#L7-L12
    checksum: 06cfc6064f96fac0
---
The payment provider refuses an order of more than fifty lines, so the cart refuses the fifty-first item.
