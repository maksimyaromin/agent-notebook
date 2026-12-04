# Data Model: Free Shipping

No stored entities.

| Value | Type | Rule |
|-------|------|------|
| Cart total | integer cents, 0 or more | after discount, without shipping |
| Shipping charge | integer cents | 0 if cart total >= 5000, otherwise 499 |
