---
title: Free shipping is checked against the cart total after the discount
author: Alice Baker
agent: claude-code
created: 2026-12-01
paths:
  - path: src/cart.js#L10-L12
    checksum: 1c73d8f99ce490ed
links:
  - note.cart-total
  - note.free-shipping
  - note.spec-free-shipping-from-a-cart-total-of-50-00
---
The 50.00 threshold of **Free shipping** is compared with the **Cart total**, which is after the discount, so a 55.00 cart with 10% off (49.50) pays the **Shipping fee**. Free shipping is earned by what the shopper pays for the goods, not by their price before the discount. This is hard to reverse once customers have seen it.

## Considered Options

- **Subtotal before the discount**: a real option, under which the same cart would ship free. Rejected, because a discount that takes a cart below 50.00 is meant to bring back the **Shipping fee**.

## Consequences

`shippingFee` takes the amount it is given, so every caller must pass it the **Cart total** (what `total` returns), never the subtotal.
