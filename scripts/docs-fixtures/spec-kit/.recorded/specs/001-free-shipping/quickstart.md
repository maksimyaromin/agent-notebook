# Quickstart: Free Shipping

**Prerequisite**: Node.js. Nothing to install.

Run `node --test` from the repository root. All tests pass, including those for shipping.

| Cart total (cents) | Expected charge (cents) |
|--------------------|-------------------------|
| 0 | 499 |
| 4999 | 499 |
| 5000 | 0 |
| 8000 | 0 |

See the [contract](contracts/shipping.md) and [data model](data-model.md).
