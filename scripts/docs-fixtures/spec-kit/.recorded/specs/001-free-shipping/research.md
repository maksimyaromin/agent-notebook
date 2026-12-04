# Research: Free Shipping

There were no open technical unknowns. Two design choices:

## Where the function lives

- **Decision**: a new module `src/shipping.js`.
- **Rationale**: shipping is a separate rule from cart totalling; `src/cart.js` stays unchanged.
- **Alternatives considered**: adding it to `src/cart.js` (fewer files, mixes two concerns).

## What the function takes

- **Decision**: the cart total in cents, after discount.
- **Rationale**: it is what `total()` already returns, so the threshold applies to the discounted
  total (FR-003) and the function does not depend on cart lines.
- **Alternatives considered**: taking lines and discount and calling `total()` (couples shipping to
  the cart's shape).
