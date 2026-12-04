<!--
Sync Impact Report
- Version change: none (unfilled template) → 1.0.0
- Principles added:
  - I. Prices Are Integer Cents
  - II. Every Behaviour Has a Test
  - III. No Dependencies Beyond Node.js
- Added sections: Core Principles, Governance
- Removed sections: the template's two optional sections and two extra principle slots
  (no content was supplied for them)
- Follow-up TODOs: none
-->

# Shop Constitution

## Core Principles

### I. Prices Are Integer Cents

Every price and money amount MUST be an integer number of cents, including computed amounts such as
subtotals, discounts and totals. A calculation that can produce a fraction of a cent MUST round it
to an integer before the amount is stored or returned. Floating-point currency units MUST NOT be
used.

Rationale: integer arithmetic avoids floating-point errors in what customers are charged.

### II. Every Behaviour Has a Test

Every behaviour MUST have a test that `node --test` runs. A change that adds or alters a behaviour
MUST add or update its test in the same change, and `node --test` MUST pass before it is merged.

Rationale: a behaviour without a test can break unnoticed.

### III. No Dependencies Beyond Node.js

The shop MUST use only what Node.js itself provides. Third-party packages MUST NOT be added, whether
for runtime, development or testing.

Rationale: a small shop stays simpler to run, audit and maintain with nothing to install.

## Governance

This constitution takes precedence over other practices in this repository.

- **Amendments**: a change to this file states its reason and updates the version and the date of
  last amendment. The matching rule in `.agent-notebook/` MUST be updated in the same change.
- **Versioning**: semantic versioning. MAJOR removes or redefines a principle, MINOR adds a
  principle or materially expands guidance, PATCH clarifies wording.
- **Compliance**: every plan and review MUST check the change against each principle.

**Version**: 1.0.0 | **Ratified**: 2026-12-01 | **Last Amended**: 2026-12-01
