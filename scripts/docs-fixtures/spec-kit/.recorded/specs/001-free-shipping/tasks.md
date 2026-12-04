---
description: "Task list for free shipping"
---

# Tasks: Free Shipping

**Input**: Design documents from `/specs/001-free-shipping/`

**Tests**: required by the constitution (principle II) and the request.

No setup or foundational phase is needed: `src/` and `node --test` already exist.

## Phase 3: User Story 1 - Shipping charge for an order (Priority: P1) 🎯 MVP

**Goal**: the shipping charge for a cart total.

**Independent Test**: `node --test` checks totals below, at and above 5000 cents.

- [X] T001 [US1] Write failing tests in `src/shipping.test.js` with `node:test` and `node:assert/strict`, covering the table in `quickstart.md`
- [X] T002 [US1] Implement the named export `shippingCents(totalCents)` in `src/shipping.js` per `contracts/shipping.md`, with the fields of `data-model.md` Value.Cart total and Value.Shipping charge

**Checkpoint**: the story works and is tested.

## Final Phase: Polish & Cross-Cutting Concerns

- [X] T003 Run `node --test` from the repository root and check the results against `specs/001-free-shipping/quickstart.md`
- [X] T004 Record the two decisions of `specs/001-free-shipping/research.md` with `anb add decision ... --path`, bound to lines of `src/shipping.js`, in `.agent-notebook/decisions/`
- [X] T005 Close the feature's notebook task with `anb close --outcome` in `.agent-notebook/tasks/`

## Dependencies & Execution Order

T001 → T002 → T003 → T004 → T005. No parallel opportunities: each task depends on the one before.

## Implementation Strategy

User Story 1 is the whole feature; deliver it in one increment.
