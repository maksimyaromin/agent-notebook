# Contract: `src/shipping.js`

`shippingCents(totalCents)` (named export)

- **Input**: the cart total in integer cents after discount, as returned by `total()`.
- **Output**: the shipping charge in integer cents: `0` when `totalCents >= 5000`, else `499`.
- Pure; invalid input is not checked (out of scope).
