---
title: A log line never carries a money amount
author: Alice Baker
created: 2026-10-14
tags: logging, payments
---
A log line names the order by its id and leaves every amount out: no price, total or charge, in cents or in any other unit.

The logs are shipped to an analytics service that must hold no payment data. Support finds the amount from the order id.
