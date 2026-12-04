---
title: Free shipping
author: Alice Baker
agent: claude-code
assignee: Alice Baker
created: 2026-12-01
links:
  - specs/001-free-shipping/
---
- 2026-12-01 Alice Baker/claude-code: Planned (specs/001-free-shipping/plan.md). To record as decisions once the code exists, bound to it: shipping lives in its own module src/shipping.js; shippingCents takes the discounted cart total in cents (research.md).
- 2026-12-01 Alice Baker/claude-code: Done: shippingCents in src/shipping.js with its test src/shipping.test.js; node --test passes (3 tests). Nothing calls it yet: adding the charge to an order total was out of scope.
