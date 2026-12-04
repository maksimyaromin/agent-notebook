---
title: An order is cancelled, never deleted
author: Alice Baker
created: 2026-10-21
tags: orders
paths:
  - src/orders.js
---
An order that ends, for any reason, gets the status "cancelled" and stays in the store.

Its payments and refunds point at it, and the accounts must still explain them a year later.
