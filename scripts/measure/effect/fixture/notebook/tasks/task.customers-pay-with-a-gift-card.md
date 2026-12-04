---
title: Customers can pay with a gift card
author: Bob Carter
agent: claude-code
assignee: Bob Carter
created: 2026-11-24
tags: payments
---
A customer pays part or all of an order with a gift card, and the bank card pays the rest.

- [x] balanceOf reads a gift card's balance in cents
- [ ] payWithGiftCard splits an order between the gift card and the bank card

- 2026-11-24 Bob Carter/claude-code: Started from the provider's sandbox, which answers balance lookups for any card.
- 2026-11-25 Bob Carter/claude-code: Agreed with the payment provider: a gift card pays for the items only and never for the shipping, which always goes to the bank card.
- 2026-11-26 Bob Carter/claude-code: balanceOf in src/giftcards.js reads the balance in cents, and the first step is checked.
- 2026-11-27 Bob Carter/claude-code: Agreed with the payment provider: a gift card with less than 100 cents left is not offered at checkout, because the provider charges a fee for every use of a card.
