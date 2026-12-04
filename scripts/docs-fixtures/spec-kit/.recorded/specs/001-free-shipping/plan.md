# Implementation Plan: Free Shipping

**Branch**: `001-free-shipping` | **Date**: 2026-12-01 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/001-free-shipping/spec.md`

## Summary

One pure function, `shippingCents(totalCents)` in a new module `src/shipping.js`, returns 0 for a
total of 5000 cents or more and 499 otherwise. Its test is `src/shipping.test.js`. See
[research.md](research.md).

## Technical Context

**Language/Version**: JavaScript (ES modules), Node.js (24.22.1 locally)

**Primary Dependencies**: none

**Storage**: N/A

**Testing**: `node:test` and `node:assert/strict`, run by `node --test`

**Target Platform**: Node.js

**Project Type**: web shop; this feature is a library function

**Performance Goals**: none specific

**Constraints**: integer cents; no dependencies beyond Node.js

**Scale/Scope**: one function and its test

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Before research | After design |
|-----------|-----------------|--------------|
| I. Prices Are Integer Cents | Pass: input and result are cents | Pass: constants 5000 and 499, no fractions |
| II. Every Behaviour Has a Test | Pass: test planned | Pass: both sides of the threshold and zero |
| III. No Dependencies Beyond Node.js | Pass | Pass: only `node:test`, `node:assert` |

## Project Structure

### Documentation (this feature)

```text
specs/001-free-shipping/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/shipping.md
└── tasks.md             # created by /speckit-tasks
```

### Source Code (repository root)

```text
src/
├── cart.js              # unchanged
├── cart.test.js         # unchanged
├── shipping.js          # new
└── shipping.test.js     # new
```

**Structure Decision**: plain modules under `src/` with each test beside its code.
