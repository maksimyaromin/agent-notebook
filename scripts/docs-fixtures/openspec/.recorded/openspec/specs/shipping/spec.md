# shipping Specification

## Purpose

Determines what an order pays for shipping, based on the total of its cart.

## Requirements

### Requirement: Shipping fee by cart total
The system SHALL charge no shipping when the cart total, after any discount, is 50.00 or more, and SHALL charge 4.99 when it is less.

#### Scenario: Total at the threshold
- **WHEN** the cart total is 50.00
- **THEN** shipping is 0.00

#### Scenario: Total above the threshold
- **WHEN** the cart total is 80.00
- **THEN** shipping is 0.00

#### Scenario: Total just below the threshold
- **WHEN** the cart total is 49.99
- **THEN** shipping is 4.99

#### Scenario: Discount takes the total below the threshold
- **WHEN** the cart lines add up to 55.00 and a 10 percent discount makes the total 49.50
- **THEN** shipping is 4.99
