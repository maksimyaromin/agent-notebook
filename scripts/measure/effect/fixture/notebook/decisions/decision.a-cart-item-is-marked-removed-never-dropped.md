---
title: A cart item is marked removed, never dropped
author: Bob Carter
created: 2026-10-08
tags: checkout
paths:
  - src/cart.js
---
An item a customer takes out of a cart stays in cart.items with `removed: true`, and subtotalCents leaves it out.

The reminder email "still thinking about these?" is written from the removed items.
