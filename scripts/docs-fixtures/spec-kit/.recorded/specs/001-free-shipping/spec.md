# Feature Specification: Free Shipping

**Feature Branch**: `001-free-shipping`

**Created**: 2026-12-01

**Status**: Implemented

**Input**: User description: "Free shipping: an order whose cart total reaches 50.00 ships free, and a smaller order pays 4.99 for shipping. Keep it to one function and its test."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Shipping charge for an order (Priority: P1)

A shopper's order is charged for shipping according to its cart total: nothing from 50.00 up,
4.99 below that.

**Why this priority**: It is the whole feature and determines what the shopper pays.

**Independent Test**: Ask for the shipping charge of cart totals below, at and above 50.00.

**Acceptance Scenarios**:

1. **Given** a cart total of 49.99, **When** shipping is determined, **Then** the charge is 4.99.
2. **Given** a cart total of 50.00, **When** shipping is determined, **Then** the charge is 0.00.
3. **Given** a cart total of 80.00, **When** shipping is determined, **Then** the charge is 0.00.

### Edge Cases

- A total of exactly 50.00 ships free.
- A discount that takes a cart from 50.00 or more to below 50.00 means shipping is charged.
- A total of 0.00 is a smaller order and is charged 4.99.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The shop MUST charge 0.00 for shipping when the cart total is 50.00 or more.
- **FR-002**: The shop MUST charge 4.99 for shipping when the cart total is less than 50.00.
- **FR-003**: The cart total compared with 50.00 MUST be the total after any discount, without
  shipping.
- **FR-004**: The cart total and the shipping charge MUST be whole numbers of cents (5000 is the
  free shipping threshold, 499 the charge).

### Scope

- The feature is one function that gives the shipping charge, and its test. This limit was set in
  the request.
- Adding the charge to an order total, displaying it and taking payment are out of scope.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 100% of orders with a cart total of 50.00 or more are charged no shipping.
- **SC-002**: 100% of orders with a cart total below 50.00 are charged exactly 4.99.

## Assumptions

- "Cart total" means what the shop's cart already calls the total: item prices times quantities,
  less the discount.
- There is one currency and one shipping option; destination, weight and taxes do not matter.
- The cart total is never negative; checking for invalid input is out of scope.
- An empty cart is not treated specially.
