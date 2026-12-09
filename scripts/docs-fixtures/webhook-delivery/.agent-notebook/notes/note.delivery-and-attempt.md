---
title: Delivery and attempt
author: Imke Thornapple
created: 2026-12-01
---
A delivery is one event for one endpoint. An attempt is one HTTP request of that delivery. A delivery has at most six attempts: the first and five retries on the backoff.
