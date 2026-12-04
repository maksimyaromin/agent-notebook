---
title: Prices are integer cents
author: Alice Baker
agent: claude-code
created: 2026-12-01
links:
  - .specify/memory/constitution.md
---
Every price and money amount MUST be an integer number of cents, including computed amounts such as subtotals, discounts and totals. A calculation that can produce a fraction of a cent MUST round it to an integer before the amount is stored or returned. Floating-point currency units MUST NOT be used.

Rationale: integer arithmetic avoids floating-point errors in what customers are charged.
