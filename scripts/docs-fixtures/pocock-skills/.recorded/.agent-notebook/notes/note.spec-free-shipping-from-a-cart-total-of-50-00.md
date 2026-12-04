---
title: "Spec: free shipping from a cart total of 50.00"
author: Alice Baker
agent: claude-code
created: 2026-12-01
task: task.charge-a-shipping-fee-below-50-00
links:
  - note.cart-total
  - note.shipping-fee
  - note.free-shipping
---
## Problem Statement

A shopper's order has no **Shipping fee** rule: the shop can price a cart, but it cannot say what shipping costs or when it is free.

## Solution

An order whose **Cart total** reaches 50.00 has **Free shipping**. A smaller order pays a **Shipping fee** of 4.99.

## User Stories

1. As a shopper, I want free shipping when my cart total is above 50.00, so that a larger order costs me nothing extra to receive.
2. As a shopper, I want free shipping when my cart total is exactly 50.00, so that reaching the advertised amount is enough.
3. As a shopper with a cart total of 49.99 or less, I want the shipping fee to be exactly 4.99, so that I know what I will pay.
4. As a shopper using a discount, I want the threshold applied to what I pay for the goods, so that the rule follows my cart total.
5. As the shop owner, I want a discount that takes a cart below 50.00 to bring back the shipping fee, so that free shipping is earned by the discounted amount.
6. As the shop owner, I want the shipping fee left out of the cart total, so that the fee never helps an order reach the threshold.
7. As a developer, I want one function that answers the shipping fee for a cart total, so that every caller applies the same rule.

## Implementation Decisions

- One new function, `shippingFee(cartTotalCents)`, in the cart module.
- It takes the **Cart total** in integer cents, after the discount, as the existing total function returns it.
- It returns the **Shipping fee** in integer cents: 0 when the argument is 5000 or more, otherwise 499.
- A cart total of 0 (empty cart or 100% discount) returns 499, with no special case.
- It does not add the fee to the cart total, and the existing total function does not change.

## Testing Decisions

- One seam: the new function, called directly. A good test checks the fee returned for a cart total, not how it is computed.
- One test for the boundary: 4999 gives 499 and 5000 gives 0.
- Prior art: the cart module's discount test, run with `node --test`.

## Out of Scope

- Adding the fee to an order's payable amount, checkout, payments and display.
- Whether an empty cart can be ordered.
- Input validation.
- Configurable threshold or fee, other currencies, destinations or shipping methods.

## Further Notes

Applying the threshold after the discount was the recommended answer, taken because the requester answered no questions in the design session. Applying it before the discount would change the glossary terms and this spec.
